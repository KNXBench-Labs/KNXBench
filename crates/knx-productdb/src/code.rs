//! Download data of an application program, read on demand from its source blob.
//!
//! This implements ADR-0044.
//!
//! The ingest keeps each program's XML verbatim in `source_file` but models
//! none of what a download needs (KNOWN_LIMITATIONS §7): the absolute code
//! segments with their base images, the placement of the three group
//! tables, the load procedures and the program's `Options`. This module
//! reads exactly those, for one program, from `ApplicationProgram/Static`.
//! Relative source segments are retained separately in `ProgramCode::relative_segments`;
//! their offsets are never treated as absolute image addresses. The original
//! source blob remains authoritative for unsupported structures.
//! Write admission also retains bounded root/module customer-adjustable declarations;
//! module executable data is not translated and all marker values stay uninterpreted.
//!
//! Load-procedure steps this module does not model are not dropped. A step
//! with an unknown name, an unknown attribute, or any child element becomes
//! [`LoadStep::Unmodelled`], carrying its name and attributes. Anything that
//! writes to hardware must refuse a procedure that contains one.
//!
//! `AbsoluteSegment/Mask` is returned as bytes and not interpreted: no KNX
//! PDF defines it (ADR-0044).
//!
//! A program imported from a legacy EX-IM database (ADR-0094) has no XML.
//! Its code comes from the stored payload's `s19_block` rows
//! ([`crate::legacy::legacy_program_code`]) and its parameter placements
//! from the database, in the same types.

mod customer_adjustable;
mod relative;

pub use customer_adjustable::{
    CustomerAdjustableContext, CustomerAdjustableCounts, CustomerAdjustableDeclarations,
};
use customer_adjustable::{CustomerAdjustableContext as CustomerContext, Occurrence};
pub use relative::RelativeSegment;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine as _;
use quick_xml::events::Event;
use quick_xml::Reader;
use rusqlite::{Connection, OptionalExtension};

use crate::xml::{attrs, local_name, Attrs};
use crate::ProductDbError;

/// One `Static/Code/AbsoluteSegment`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbsoluteSegment {
    /// `@Id`.
    pub id: String,
    /// `@Address`, the segment's first memory address.
    pub address: u32,
    /// `@Size` in octets.
    pub size: u32,
    /// `Data`, decoded. Its length equals `size`.
    pub data: Option<Vec<u8>>,
    /// `Mask`, decoded and uninterpreted. Its length equals `size`.
    pub mask: Option<Vec<u8>>,
    /// Every other attribute (`MemoryType`, `UserMemory`, …), verbatim.
    pub other: BTreeMap<String, String>,
}

/// Where one of the group tables lives: `Static/{AddressTable,
/// AssociationTable,ComObjectTable}`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TablePlacement {
    /// `@CodeSegment`, a segment id.
    pub code_segment: Option<String>,
    /// `@Offset` into that segment.
    pub offset: Option<u32>,
    /// `@MaxEntries`.
    pub max_entries: Option<u32>,
}

/// One step of a load procedure, in document order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadStep {
    /// `LdCtrlConnect`.
    Connect,
    /// `LdCtrlDisconnect`.
    Disconnect,
    /// `LdCtrlRestart`.
    Restart,
    /// `LdCtrlCompareProp`: compare a property with inline data.
    CompareProp {
        /// `@ObjIdx`.
        object_index: u8,
        /// `@PropId`.
        property_id: u8,
        /// `@InlineData`, decoded from hex.
        data: Vec<u8>,
    },
    /// `LdCtrlDelay`: wait `@MilliSeconds` before the next step.
    Delay {
        /// `@MilliSeconds`.
        milliseconds: u16,
    },
    /// `LdCtrlWriteProp` with `@InlineData`, `@Verify="false"` and neither
    /// `@Count` nor `@AppliesTo`: write a fixed value to a property. Every
    /// other shape (parameter-filled `@Count`, `@Verify="true"`) stays
    /// [`LoadStep::Unmodelled`].
    WriteProp {
        /// `@ObjIdx`.
        object_index: u8,
        /// `@PropId`.
        property_id: u8,
        /// `@InlineData`, decoded from hex.
        data: Vec<u8>,
    },
    /// `LdCtrlMasterReset` with `@EraseCode` and `@ChannelNumber`; an
    /// `@AppliesTo` must name `full`.
    MasterReset {
        /// `@EraseCode`.
        erase_code: u8,
        /// `@ChannelNumber`.
        channel: u8,
    },
    /// `LdCtrlDeclarePropDesc`: the description the next parameter-filled
    /// write of this property relies on instead of reading one; an
    /// `@AppliesTo` must name `full`.
    DeclarePropDesc {
        /// `@ObjIdx`.
        object_index: u8,
        /// `@PropId`.
        property_id: u8,
        /// `@PropType`, verbatim, for example `PDT_UNSIGNED_CHAR`.
        property_type: String,
        /// `@MaxElements`.
        max_elements: u16,
        /// `@ReadAccess`.
        read_access: u8,
        /// `@WriteAccess`.
        write_access: u8,
        /// `@Writable`.
        writable: bool,
    },
    /// `LdCtrlWriteProp` with `@Verify="false"` and either `@Count` or neither
    /// `@Count` nor `@InlineData`: write the parameters placed in the
    /// property; an `@AppliesTo` must name `full`. An `@InlineData` it also
    /// carries is kept for the planner to judge (ADR-0162).
    WriteParameterProp {
        /// `@ObjIdx`.
        object_index: u8,
        /// `@PropId`.
        property_id: u8,
        /// `@Count`: how many elements, from index 1; `None` when absent,
        /// so the declared `MaxElements` decides (ADR-0167).
        count: Option<u16>,
        /// `@InlineData`, decoded from hex, when present.
        inline_data: Option<Vec<u8>>,
    },
    /// `LdCtrlUnload`.
    Unload {
        /// `@LsmIdx`.
        lsm: u8,
    },
    /// `LdCtrlLoad`.
    Load {
        /// `@LsmIdx`.
        lsm: u8,
    },
    /// `LdCtrlLoadCompleted`.
    LoadCompleted {
        /// `@LsmIdx`.
        lsm: u8,
    },
    /// `LdCtrlAbsSegment`: allocate an absolute segment.
    AbsSegment {
        /// `@LsmIdx`.
        lsm: u8,
        /// `@SegType`.
        segment_type: u8,
        /// `@Address`.
        address: u16,
        /// `@Size`.
        size: u16,
        /// `@Access`.
        access: u8,
        /// `@MemType`.
        memory_type: u8,
        /// `@SegFlags`.
        flags: u8,
    },
    /// `LdCtrlTaskSegment`.
    TaskSegment {
        /// `@LsmIdx`.
        lsm: u8,
        /// `@Address`.
        address: u16,
    },
    /// `LdCtrlTaskCtrl1`: the interface objects' address and count.
    TaskCtrl1 {
        /// `@LsmIdx`.
        lsm: u8,
        /// `@Address`.
        address: u16,
        /// `@Count`.
        count: u8,
    },
    /// `LdCtrlTaskCtrl2`: callback, communication-object table and segment pointers.
    TaskCtrl2 {
        /// `@LsmIdx`; retained independently of the pointer fields.
        lsm: u8,
        /// `@Callback`.
        callback: u16,
        /// `@Address`.
        address: u16,
        /// `@Seg0`.
        segment_0: u16,
        /// `@Seg1`.
        segment_1: u16,
    },
    /// Anything else, kept by name so that it can be refused by name.
    Unmodelled {
        /// The element's local name.
        name: String,
        /// Its attributes, verbatim.
        attributes: BTreeMap<String, String>,
        /// Whether it had child elements, which are not modelled either.
        has_children: bool,
    },
}

/// One `LoadProcedure`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LoadProcedure {
    /// `@MergeId`, present on procedures merged into a mask procedure.
    pub merge_id: Option<String>,
    /// The steps, in document order.
    pub steps: Vec<LoadStep>,
}

impl LoadProcedure {
    /// The steps nothing can execute yet.
    pub fn unmodelled(&self) -> impl Iterator<Item = &LoadStep> {
        self.steps
            .iter()
            .filter(|step| matches!(step, LoadStep::Unmodelled { .. }))
    }
}

/// Where a `Property` element puts a value: `@ObjectIndex`, `@PropertyId`,
/// `@Offset`, `@BitOffset`, verbatim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropertyPlacement {
    /// `@ObjectIndex`.
    pub object_index: u8,
    /// `@PropertyId`.
    pub property_id: u8,
    /// `@Offset` into the property's value, in octets.
    pub offset: u32,
    /// `@BitOffset`, 0–7.
    pub bit_offset: u8,
}

/// Where a `Memory` element puts a value: `@CodeSegment`, `@Offset`,
/// `@BitOffset`, verbatim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryPlacement {
    /// `@CodeSegment`, a segment id.
    pub code_segment: String,
    /// `@Offset` into that segment, in octets.
    pub offset: u32,
    /// `@BitOffset`, 0–7.
    pub bit_offset: u8,
}

/// Where one `Static/Parameters` parameter lives, as the product file
/// states it. Nothing here is combined or interpreted: a union member keeps
/// the union's placement and its own offsets apart, because no PDF says how
/// they combine (docs/RESEARCH.md §19.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParameterPlacement {
    /// `Parameter/Memory`.
    Memory(MemoryPlacement),
    /// A `Union/Parameter`: the union's `Memory`, and the member's own
    /// `@Offset` and `@BitOffset`.
    UnionMember {
        /// `Union/Memory`.
        union: MemoryPlacement,
        /// The member's `@Offset`.
        offset: u32,
        /// The member's `@BitOffset`.
        bit_offset: u8,
    },
    /// `Parameter/Property`: bits of an interface-object property's value,
    /// counted from the first octet of element 1, which a parameter-filled
    /// `LdCtrlWriteProp` writes (ADR-0161).
    Property(PropertyPlacement),
    /// A `ModuleDef/Static` parameter's `Memory` carrying `BaseOffset`: the
    /// absolute octet is the bound argument's value plus `@Offset`, per
    /// instantiation (owner-accepted WP-07 witness, ADR-0189; inference —
    /// not hardware-verified).
    ModuleMemory {
        /// `Memory/@CodeSegment`.
        code_segment: String,
        /// `Memory/@Offset`, relative to the base offset argument.
        offset: u32,
        /// `Memory/@BitOffset` (0–7).
        bit_offset: u8,
        /// `Memory/@BaseOffset`: the name of the `ModuleDef/Arguments`
        /// argument whose bound value is the base octet.
        base_offset_arg: String,
    },
    /// Anything else (a `Union/Property` placement, attributes that do not
    /// parse), kept by name so that it can be refused by name.
    Unmodelled {
        /// What was found, for example `Property` or `Union/Property`.
        name: String,
        /// Its attributes, verbatim.
        attributes: BTreeMap<String, String>,
    },
}

/// Everything a download of one program needs from its product file.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProgramCode {
    /// `ApplicationProgram/@Id`.
    pub program_id: String,
    /// `@LoadProcedureStyle`.
    pub load_procedure_style: Option<String>,
    /// `@MaskVersion`.
    pub mask_version: Option<String>,
    /// The absolute segments, in document order.
    pub segments: Vec<AbsoluteSegment>,
    /// Relative source segments in their own document order, never absolute addresses.
    pub relative_segments: Vec<RelativeSegment>,
    /// `Static/AddressTable`.
    pub address_table: Option<TablePlacement>,
    /// `Static/AssociationTable`.
    pub association_table: Option<TablePlacement>,
    /// `Static/ComObjectTable`.
    pub com_object_table: Option<TablePlacement>,
    /// The load procedures, in document order.
    pub load_procedures: Vec<LoadProcedure>,
    /// `Static/Options` attributes, verbatim.
    pub options: BTreeMap<String, String>,
    /// Presence in any own Static/Options, retained before last-map replacement.
    /// Values remain opaque in the original XML.
    pub has_download_invisible_parameters: bool,
    /// Presence of source `Static/FixupList`, even an empty declaration.
    /// Contents remain in the original XML; no fixup semantics are inferred.
    pub has_fixup_list: bool,
    /// Ids of the root Static parameters and Union members that carry
    /// `LegacyPatchAlways`, whatever its value. Original XML is retained.
    pub legacy_patch_always: BTreeSet<String>,
    /// Module parameters and union members that carry `LegacyPatchAlways`.
    /// An absent Id does not erase the declaration. System B checks these separately.
    pub module_legacy_patch_always: BTreeSet<Option<String>>,
    /// Ordered declarations in the bounded regular-write policy scope, with private raw evidence.
    pub customer_adjustable: CustomerAdjustableDeclarations,
    /// `Static/Extension/@EtsDownloadPlugin`, the GUID of the vendor
    /// plug-in ETS runs for a download, when the program declares one. An
    /// empty attribute names no plug-in and stays `None`. KNXBench never
    /// runs it and cannot reproduce what it writes, so no download of such a
    /// program is offered (KL-006, [`crate::download_plan::check_download_plugin`]).
    pub download_plugin: Option<String>,
    /// `Static/Parameters` placements by parameter id. A parameter with
    /// no placement (it lives nowhere in memory) has no entry.
    pub parameters: BTreeMap<String, ParameterPlacement>,
    /// `ModuleDef/Static/ComObjects/ComObject/@BaseNumber` by `ComObject/@Id`: the
    /// argument whose bound value plus the local `@Number` is the object number.
    pub module_object_bases: BTreeMap<String, String>,
    /// `Static/ParameterTypes/ParameterType/TypeTime/@Unit` by parameter
    /// type id, verbatim; `None` where a `TypeTime` declares no unit. The
    /// database stores no unit column (ADR-0041), and a time value's
    /// encoding depends on it (ADR-0162).
    pub time_units: BTreeMap<String, Option<String>>,
    /// `Static/ParameterTypes/ParameterType/TypeFloat/@Encoding` by parameter
    /// type id, verbatim; `None` where a `TypeFloat` declares none. The
    /// database stores no encoding column, and the octets depend on it
    /// (ADR-0169).
    pub float_encodings: BTreeMap<String, Option<String>>,
    /// Every `ApplicationProgram` attribute, verbatim (`ApplicationNumber`,
    /// `ApplicationVersion`, `PeiType`, ...).
    pub program_attributes: BTreeMap<String, String>,
}

impl ProgramCode {
    /// Whether any root parameter carries `LegacyPatchAlways`.
    pub fn has_legacy_patch_always(&self) -> bool {
        !self.legacy_patch_always.is_empty()
    }

    /// The segment with this id.
    pub fn segment(&self, id: &str) -> Option<&AbsoluteSegment> {
        self.segments.iter().find(|segment| segment.id == id)
    }
}

/// Why a program's code could not be read.
#[derive(Debug)]
pub enum CodeError {
    /// The database failed.
    Database(ProductDbError),
    /// The program row names a source file the database does not hold.
    MissingSource {
        /// The program.
        program_id: String,
        /// The missing blob's hash.
        sha256: String,
    },
    /// The source holds something this module will not guess about.
    Malformed {
        /// The program.
        program_id: String,
        /// What is wrong, naming the element.
        cause: String,
    },
    /// The program came from a legacy EX-IM product database (ADR-0094)
    /// and its stored payload does not yield its code.
    Legacy {
        /// The program.
        program_id: String,
        /// Why, naming the table and row.
        cause: String,
    },
}

impl std::error::Error for CodeError {}

impl fmt::Display for CodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CodeError::Database(error) => write!(f, "{error}"),
            CodeError::MissingSource { program_id, sha256 } => write!(
                f,
                "{program_id}: its source file {sha256} is not in the product database"
            ),
            CodeError::Malformed { program_id, cause } => write!(f, "{program_id}: {cause}"),
            CodeError::Legacy { program_id, cause } => write!(
                f,
                "{program_id}: imported from a legacy ETS3 product database, whose download data is unreadable: {cause}"
            ),
        }
    }
}

impl From<ProductDbError> for CodeError {
    fn from(error: ProductDbError) -> Self {
        CodeError::Database(error)
    }
}

impl From<rusqlite::Error> for CodeError {
    fn from(error: rusqlite::Error) -> Self {
        CodeError::Database(ProductDbError::Sqlite(error))
    }
}

/// Reads `program_id`'s code from the database's stored source file.
/// `Ok(None)` means the database does not know the program.
pub fn load_program_code(
    conn: &Connection,
    program_id: &str,
) -> Result<Option<ProgramCode>, CodeError> {
    let sha256: Option<String> = conn
        .query_row(
            "SELECT source_sha256 FROM application_program WHERE id = ?1",
            [program_id],
            |row| row.get(0),
        )
        .optional()?;
    let Some(sha256) = sha256 else {
        return Ok(None);
    };
    let legacy: Option<(String, String)> = conn
        .query_row(
            "SELECT payload_sha256, exim_program_id FROM legacy_program WHERE program_id = ?1",
            [program_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    if let Some((payload_sha256, exim_program_id)) = legacy {
        return crate::legacy::load_legacy_program_code(
            conn,
            program_id,
            &payload_sha256,
            &exim_program_id,
        )
        .map(Some);
    }
    let Some(bytes) = crate::load_source_file(conn, &sha256)? else {
        return Err(CodeError::MissingSource {
            program_id: program_id.to_string(),
            sha256,
        });
    };
    parse_program_code(&sha256, &bytes, program_id)
}

/// Reads `program_id`'s code from one application-program XML file.
/// `Ok(None)` means the file has no such program.
pub fn parse_program_code(
    source_path: &str,
    bytes: &[u8],
    program_id: &str,
) -> Result<Option<ProgramCode>, CodeError> {
    let mut parser = Parser {
        reader: Reader::from_reader(bytes),
        source_path,
        program_id,
    };
    parser.find_program()
}

struct Parser<'a> {
    reader: Reader<&'a [u8]>,
    source_path: &'a str,
    program_id: &'a str,
}

/// What an element event carries, owned, so the reader can move on.
pub(super) struct Element {
    name: String,
    attributes: Attrs,
    empty: bool,
}

impl<'a> Parser<'a> {
    fn malformed(&self, cause: impl Into<String>) -> CodeError {
        CodeError::Malformed {
            program_id: self.program_id.to_string(),
            cause: cause.into(),
        }
    }

    /// The next event that matters: an element opening, an element closing
    /// (`None` inside `Some`), or the end of the file (`None`). Text,
    /// comments and processing instructions between elements are skipped.
    fn next(&mut self) -> Result<Option<Option<Element>>, CodeError> {
        loop {
            let event = self
                .reader
                .read_event()
                .map_err(|e| self.malformed(e.to_string()))?;
            let (start, empty) = match event {
                Event::Start(start) => (start, false),
                Event::Empty(start) => (start, true),
                Event::End(_) => return Ok(Some(None)),
                Event::Eof => return Ok(None),
                _ => continue,
            };
            let name = local_name(&start);
            let attributes = attrs(&start, self.source_path)?;
            return Ok(Some(Some(Element {
                name,
                attributes,
                empty,
            })));
        }
    }

    /// Like [`Self::next`], but the end of the file is an error: it is only
    /// called inside an element that has not closed yet.
    ///
    /// A closing tag (`End`) yields `Ok(None)`: the event is already read
    /// (consumed here), and `None` tells the caller "your element has
    /// closed". `skip` treats `None` as "one level closed" and `skip`
    /// of an `Empty` element is a no-op, so a subtree is consumed exactly
    /// when its start (or empty) element plus all descendants plus the
    /// matching end tag have been read.
    fn next_inside(&mut self, parent: &str) -> Result<Option<Element>, CodeError> {
        self.next()?
            .ok_or_else(|| self.malformed(format!("the file ends inside <{parent}>")))
    }

    fn skip(&mut self, element: &Element) -> Result<(), CodeError> {
        if element.empty {
            return Ok(());
        }
        // `skip_subtree` matches the raw name; every element this parser
        // skips is read by local name, so skip by depth instead.
        let mut depth = 1usize;
        while depth > 0 {
            match self.next_inside(&element.name)? {
                Some(child) if !child.empty => depth += 1,
                Some(_) => {}
                None => depth -= 1,
            }
        }
        Ok(())
    }

    fn find_program(&mut self) -> Result<Option<ProgramCode>, CodeError> {
        // Walks every element: the program is nested several levels down,
        // and a program with another id holds nothing this search reacts to.
        while let Some(event) = self.next()? {
            let Some(element) = event else { continue };
            if element.name == "ApplicationProgram"
                && element.attributes.get("Id") == Some(self.program_id)
            {
                return self.read_program(&element).map(Some);
            }
        }
        Ok(None)
    }

    fn read_program(&mut self, program: &Element) -> Result<ProgramCode, CodeError> {
        let mut code = ProgramCode {
            program_id: self.program_id.to_string(),
            load_procedure_style: program
                .attributes
                .get("LoadProcedureStyle")
                .map(str::to_string),
            mask_version: program.attributes.get("MaskVersion").map(str::to_string),
            program_attributes: verbatim(&program.attributes),
            ..ProgramCode::default()
        };
        if program.empty {
            return Ok(code);
        }
        let mut ordinal = 0;
        while let Some(child) = self.next_inside("ApplicationProgram")? {
            ordinal += 1;
            if child.name == "Static" && !child.empty {
                self.read_static(&mut code, &[Occurrence::Static(ordinal)])?;
            } else if child.name == "ModuleDefs" {
                self.read_customer_modules(&child, &mut code, &[Occurrence::ModuleDefs(ordinal)])?;
            } else {
                self.skip(&child)?;
            }
        }
        Ok(code)
    }

    fn read_static(
        &mut self,
        code: &mut ProgramCode,
        path: &[Occurrence],
    ) -> Result<(), CodeError> {
        let mut ordinal = 0;
        while let Some(child) = self.next_inside("Static")? {
            ordinal += 1;
            let mut child_path = path.to_vec();
            match child.name.as_str() {
                "Code" if !child.empty => self.read_code(code)?,
                "AddressTable" => {
                    code.address_table = Some(self.placement(&child)?);
                    self.skip(&child)?;
                }
                "AssociationTable" => {
                    code.association_table = Some(self.placement(&child)?);
                    self.skip(&child)?;
                }
                "ComObjectTable" => {
                    code.com_object_table = Some(self.placement(&child)?);
                    self.skip(&child)?;
                }
                "Options" => {
                    child_path.push(Occurrence::Options(ordinal));
                    code.customer_adjustable.observe(
                        &child,
                        CustomerContext::RootOptions,
                        &child_path,
                    );
                    code.has_download_invisible_parameters |= child
                        .attributes
                        .evidence_value("DownloadInvisibleParameters")
                        .is_some();
                    code.options = verbatim(&child.attributes);
                    self.skip(&child)?;
                }
                "FixupList" => {
                    code.has_fixup_list = true;
                    self.skip(&child)?;
                }
                "Extension" => {
                    let declared = child
                        .attributes
                        .get("EtsDownloadPlugin")
                        .map(str::trim)
                        .filter(|plugin| !plugin.is_empty());
                    if code.download_plugin.is_none() {
                        code.download_plugin = declared.map(str::to_string);
                    }
                    self.skip(&child)?;
                }
                "LoadProcedures" if !child.empty => self.read_procedures(code)?,
                "ParameterTypes" if !child.empty => self.read_time_units(code)?,
                "Parameters" if !child.empty => {
                    child_path.push(Occurrence::Parameters(ordinal));
                    self.read_parameters(code, &child_path)?;
                }
                "ModuleDefs" => {
                    child_path.push(Occurrence::ModuleDefs(ordinal));
                    self.read_customer_modules(&child, code, &child_path)?;
                }
                _ => self.skip(&child)?,
            }
        }
        Ok(())
    }

    fn read_code(&mut self, code: &mut ProgramCode) -> Result<(), CodeError> {
        let mut ids: BTreeSet<String> = code
            .segments
            .iter()
            .map(|s| s.id.clone())
            .chain(code.relative_segments.iter().map(|s| s.id.clone()))
            .collect();
        while let Some(child) = self.next_inside("Code")? {
            if matches!(child.name.as_str(), "AbsoluteSegment" | "RelativeSegment")
                && child
                    .attributes
                    .get("Id")
                    .is_some_and(|id| !ids.insert(id.into()))
            {
                return Err(self.malformed("Code has duplicate segment Id"));
            }
            if child.name == "AbsoluteSegment" {
                let segment = self.read_segment(&child)?;
                code.segments.push(segment);
            } else if child.name == "RelativeSegment" {
                let segment = self.read_relative_segment(&child)?;
                code.relative_segments.push(segment);
            } else {
                self.skip(&child)?;
            }
        }
        Ok(())
    }

    fn read_segment(&mut self, element: &Element) -> Result<AbsoluteSegment, CodeError> {
        let a = &element.attributes;
        let id = a
            .get("Id")
            .ok_or_else(|| self.malformed("an AbsoluteSegment has no Id"))?
            .to_string();
        let number = |name: &str| -> Result<u32, CodeError> {
            let text = a
                .get(name)
                .ok_or_else(|| self.malformed(format!("AbsoluteSegment {id} has no {name}")))?;
            text.parse()
                .map_err(|_| self.malformed(format!("AbsoluteSegment {id} has {name}={text:?}")))
        };
        let address = number("Address")?;
        let size = number("Size")?;
        let other = verbatim(a)
            .into_iter()
            .filter(|(name, _)| !matches!(name.as_str(), "Id" | "Address" | "Size"))
            .collect();
        let mut segment = AbsoluteSegment {
            id,
            address,
            size,
            data: None,
            mask: None,
            other,
        };
        if element.empty {
            return Ok(segment);
        }
        while let Some(child) = self.next_inside("AbsoluteSegment")? {
            let slot = match child.name.as_str() {
                "Data" => &mut segment.data,
                "Mask" => &mut segment.mask,
                _ => {
                    self.skip(&child)?;
                    continue;
                }
            };
            *slot = Some(self.read_segment_blob(
                "AbsoluteSegment",
                &segment.id,
                segment.size,
                &child,
            )?);
        }
        Ok(segment)
    }

    fn read_segment_blob(
        &mut self,
        kind: &str,
        id: &str,
        size: u32,
        child: &Element,
    ) -> Result<Vec<u8>, CodeError> {
        let text = if child.empty {
            String::new()
        } else {
            self.text_of(&child.name)?
        };
        let compact: String = text.chars().filter(|c| !c.is_ascii_whitespace()).collect();
        let decoded = BASE64.decode(compact.as_bytes()).map_err(|e| {
            self.malformed(format!("{kind} {id}: {} is not base64: {e}", child.name))
        })?;
        // A relative segment may ship a prefix; the allocation fills the rest.
        let short_ok = kind == "RelativeSegment" && decoded.len() as u64 <= u64::from(size);
        if decoded.len() as u64 != u64::from(size) && !short_ok {
            return Err(self.malformed(format!(
                "{kind} {id}: {} decodes to {} octets, Size is {size}",
                child.name,
                decoded.len()
            )));
        }
        Ok(decoded)
    }

    /// The text content of a leaf element, up to its end tag. A child
    /// element or an entity reference is refused: base64 needs neither.
    fn text_of(&mut self, name: &str) -> Result<String, CodeError> {
        let mut text = String::new();
        loop {
            match self
                .reader
                .read_event()
                .map_err(|e| self.malformed(e.to_string()))?
            {
                Event::Text(chunk) => text.push_str(&chunk.xml10_content()),
                Event::CData(chunk) => text.push_str(&chunk.xml10_content()),
                Event::End(_) => return Ok(text),
                Event::Comment(_) | Event::PI(_) => {}
                Event::Eof => return Err(self.malformed(format!("the file ends inside <{name}>"))),
                other => {
                    return Err(
                        self.malformed(format!("<{name}> holds {other:?}, not only base64 text"))
                    )
                }
            }
        }
    }

    fn placement(&self, element: &Element) -> Result<TablePlacement, CodeError> {
        let a = &element.attributes;
        let number = |name: &str| -> Result<Option<u32>, CodeError> {
            a.get(name)
                .map(|text| {
                    text.parse().map_err(|_| {
                        self.malformed(format!("{} has {name}={text:?}", element.name))
                    })
                })
                .transpose()
        };
        Ok(TablePlacement {
            code_segment: a.get("CodeSegment").map(str::to_string),
            offset: number("Offset")?,
            max_entries: number("MaxEntries")?,
        })
    }

    fn read_parameters(
        &mut self,
        code: &mut ProgramCode,
        path: &[Occurrence],
    ) -> Result<(), CodeError> {
        let mut ordinal = 0;
        while let Some(child) = self.next_inside("Parameters")? {
            ordinal += 1;
            let mut child_path = path.to_vec();
            match child.name.as_str() {
                "Parameter" => {
                    child_path.push(Occurrence::Parameter(ordinal));
                    code.customer_adjustable.observe(
                        &child,
                        CustomerContext::RootParameter,
                        &child_path,
                    );
                    let id = self.parameter_id(&child)?;
                    if child
                        .attributes
                        .evidence_value("LegacyPatchAlways")
                        .is_some()
                    {
                        code.legacy_patch_always.insert(id.clone());
                    }
                    if let Some(placement) = self.parameter_placement(&child)? {
                        code.parameters.insert(id, placement);
                    }
                }
                "Union" if !child.empty => {
                    child_path.push(Occurrence::Union(ordinal));
                    self.read_union(code, &child_path)?;
                }
                _ => self.skip(&child)?,
            }
        }
        Ok(())
    }

    /// The `@Unit` of every `ParameterType` whose type child is `TypeTime`,
    /// and the `@Encoding` of every one whose type child is `TypeFloat`.
    fn read_time_units(&mut self, code: &mut ProgramCode) -> Result<(), CodeError> {
        while let Some(child) = self.next_inside("ParameterTypes")? {
            if child.name != "ParameterType" || child.empty {
                self.skip(&child)?;
                continue;
            }
            let id = child.attributes.get("Id").map(str::to_string);
            while let Some(kind) = self.next_inside("ParameterType")? {
                match (&id, kind.name.as_str()) {
                    (Some(id), "TypeTime") => {
                        let unit = kind.attributes.get("Unit").map(str::to_string);
                        code.time_units.insert(id.clone(), unit);
                    }
                    (Some(id), "TypeFloat") => {
                        let encoding = kind.attributes.get("Encoding").map(str::to_string);
                        code.float_encodings.insert(id.clone(), encoding);
                    }
                    _ => {}
                }
                self.skip(&kind)?;
            }
        }
        Ok(())
    }

    fn parameter_id(&self, element: &Element) -> Result<String, CodeError> {
        element
            .attributes
            .get("Id")
            .map(str::to_string)
            .ok_or_else(|| self.malformed(format!("a <{}> has no Id", element.name)))
    }

    /// The placement a `Parameter` element's children give it; `None` when
    /// it has none. The first `Memory` or `Property` child decides.
    fn parameter_placement(
        &mut self,
        element: &Element,
    ) -> Result<Option<ParameterPlacement>, CodeError> {
        let mut placement = None;
        if element.empty {
            return Ok(placement);
        }
        while let Some(child) = self.next_inside(&element.name)? {
            if placement.is_none() && matches!(child.name.as_str(), "Memory" | "Property") {
                placement = Some(
                    match (memory_placement(&child), property_placement(&child)) {
                        (Some(memory), _) => ParameterPlacement::Memory(memory),
                        (None, Some(property)) => ParameterPlacement::Property(property),
                        (None, None) => unmodelled_placement(&child.name, &child),
                    },
                );
            }
            self.skip(&child)?;
        }
        Ok(placement)
    }

    /// A `Union`: its placement and its members, in either order.
    fn read_union(&mut self, code: &mut ProgramCode, path: &[Occurrence]) -> Result<(), CodeError> {
        let mut union: Option<Element> = None;
        let mut members: Vec<Element> = Vec::new();
        let mut ordinal = 0;
        while let Some(child) = self.next_inside("Union")? {
            ordinal += 1;
            match child.name.as_str() {
                "Memory" | "Property" if union.is_none() => {
                    self.skip(&child)?;
                    union = Some(child);
                }
                "Parameter" => {
                    if child
                        .attributes
                        .evidence_value("LegacyPatchAlways")
                        .is_some()
                    {
                        code.legacy_patch_always.insert(self.parameter_id(&child)?);
                    }
                    let mut child_path = path.to_vec();
                    child_path.push(Occurrence::Parameter(ordinal));
                    code.customer_adjustable.observe(
                        &child,
                        CustomerContext::RootUnionParameter,
                        &child_path,
                    );
                    // A member's own children are not placements: its
                    // position is the union's plus its own attributes.
                    self.skip(&child)?;
                    members.push(child);
                }
                _ => self.skip(&child)?,
            }
        }
        for member in members {
            let id = self.parameter_id(&member)?;
            let placement = match &union {
                None => unmodelled_placement("Union/Parameter", &member),
                Some(element) => match (memory_placement(element), member_offsets(&member)) {
                    (Some(memory), Some((offset, bit_offset))) => ParameterPlacement::UnionMember {
                        union: memory,
                        offset,
                        bit_offset,
                    },
                    (None, _) => unmodelled_placement(&format!("Union/{}", element.name), element),
                    (Some(_), None) => unmodelled_placement("Union/Parameter", &member),
                },
            };
            code.parameters.insert(id, placement);
        }
        Ok(())
    }

    fn read_procedures(&mut self, code: &mut ProgramCode) -> Result<(), CodeError> {
        while let Some(child) = self.next_inside("LoadProcedures")? {
            if child.name != "LoadProcedure" {
                self.skip(&child)?;
                continue;
            }
            let mut procedure = LoadProcedure {
                merge_id: child.attributes.get("MergeId").map(str::to_string),
                steps: Vec::new(),
            };
            if !child.empty {
                while let Some(step) = self.next_inside("LoadProcedure")? {
                    let has_children = !step.empty;
                    if has_children {
                        self.skip(&step)?;
                    }
                    procedure.steps.push(self.step(&step, has_children)?);
                }
            }
            code.load_procedures.push(procedure);
        }
        Ok(())
    }

    fn step(&self, element: &Element, has_children: bool) -> Result<LoadStep, CodeError> {
        let a = &element.attributes;
        let name = element.name.as_str();
        if let Some(step) = self.property_step(element, has_children)? {
            return Ok(step);
        }
        let known: &[&str] = match name {
            "LdCtrlConnect" | "LdCtrlDisconnect" | "LdCtrlRestart" => &[],
            "LdCtrlDelay" => &["MilliSeconds"],
            "LdCtrlCompareProp" => &["ObjIdx", "PropId", "InlineData"],
            "LdCtrlWriteProp" => &["ObjIdx", "PropId", "Verify", "InlineData"],
            "LdCtrlUnload" | "LdCtrlLoad" | "LdCtrlLoadCompleted" => &["LsmIdx"],
            "LdCtrlAbsSegment" => &[
                "LsmIdx", "SegType", "Address", "Size", "Access", "MemType", "SegFlags",
            ],
            "LdCtrlTaskSegment" => &["LsmIdx", "Address"],
            "LdCtrlTaskCtrl1" => &["LsmIdx", "Address", "Count"],
            "LdCtrlTaskCtrl2" => &["LsmIdx", "Callback", "Address", "Seg0", "Seg1"],
            _ => return Ok(unmodelled(element, has_children)),
        };
        let exact = a.names().all(|attribute| known.contains(&attribute))
            && known.iter().all(|attribute| a.get(attribute).is_some());
        // Only the observed fixed-value write; a verified one is unobserved.
        let unverified_write = name != "LdCtrlWriteProp" || a.get("Verify") == Some("false");
        if has_children || !exact || !unverified_write {
            return Ok(unmodelled(element, has_children));
        }
        let octet = |attribute: &str| -> Result<u8, CodeError> { self.field(name, a, attribute) };
        let word = |attribute: &str| -> Result<u16, CodeError> { self.field(name, a, attribute) };
        Ok(match name {
            "LdCtrlConnect" => LoadStep::Connect,
            "LdCtrlDisconnect" => LoadStep::Disconnect,
            "LdCtrlRestart" => LoadStep::Restart,
            "LdCtrlDelay" => LoadStep::Delay {
                milliseconds: word("MilliSeconds")?,
            },
            "LdCtrlCompareProp" => LoadStep::CompareProp {
                object_index: octet("ObjIdx")?,
                property_id: octet("PropId")?,
                data: self.hex(name, a.get("InlineData").unwrap_or_default())?,
            },
            "LdCtrlWriteProp" => LoadStep::WriteProp {
                object_index: octet("ObjIdx")?,
                property_id: octet("PropId")?,
                data: self.hex(name, a.get("InlineData").unwrap_or_default())?,
            },
            "LdCtrlUnload" => LoadStep::Unload {
                lsm: octet("LsmIdx")?,
            },
            "LdCtrlLoad" => LoadStep::Load {
                lsm: octet("LsmIdx")?,
            },
            "LdCtrlLoadCompleted" => LoadStep::LoadCompleted {
                lsm: octet("LsmIdx")?,
            },
            "LdCtrlAbsSegment" => LoadStep::AbsSegment {
                lsm: octet("LsmIdx")?,
                segment_type: octet("SegType")?,
                address: word("Address")?,
                size: word("Size")?,
                access: octet("Access")?,
                memory_type: octet("MemType")?,
                flags: octet("SegFlags")?,
            },
            "LdCtrlTaskCtrl1" => LoadStep::TaskCtrl1 {
                lsm: octet("LsmIdx")?,
                address: word("Address")?,
                count: octet("Count")?,
            },
            "LdCtrlTaskCtrl2" => LoadStep::TaskCtrl2 {
                lsm: octet("LsmIdx")?,
                callback: word("Callback")?,
                address: word("Address")?,
                segment_0: word("Seg0")?,
                segment_1: word("Seg1")?,
            },
            _ => LoadStep::TaskSegment {
                lsm: octet("LsmIdx")?,
                address: word("Address")?,
            },
        })
    }

    /// The steps that may carry `@AppliesTo` (ADR-0161): a master reset, a
    /// declared property description and a parameter-filled property write.
    /// `None` for every other element. Any other shape, or an `@AppliesTo`
    /// that leaves the complete download out, is [`LoadStep::Unmodelled`].
    fn property_step(
        &self,
        element: &Element,
        has_children: bool,
    ) -> Result<Option<LoadStep>, CodeError> {
        let a = &element.attributes;
        let name = element.name.as_str();
        let known: &[&str] = match name {
            "LdCtrlMasterReset" => &["EraseCode", "ChannelNumber"],
            "LdCtrlDeclarePropDesc" => &[
                "ObjIdx",
                "PropId",
                "PropType",
                "MaxElements",
                "ReadAccess",
                "WriteAccess",
                "Writable",
            ],
            "LdCtrlWriteProp" if a.get("Count").is_some() => {
                if a.get("InlineData").is_some() {
                    &["ObjIdx", "PropId", "Count", "Verify", "InlineData"]
                } else {
                    &["ObjIdx", "PropId", "Count", "Verify"]
                }
            }
            // Neither `Count` nor `InlineData`: filled by parameters over the
            // declared elements (ADR-0167).
            "LdCtrlWriteProp" if a.get("InlineData").is_none() => &["ObjIdx", "PropId", "Verify"],
            _ => return Ok(None),
        };
        let exact = a
            .names()
            .all(|attribute| attribute == "AppliesTo" || known.contains(&attribute))
            && known.iter().all(|attribute| a.get(attribute).is_some());
        let in_full_download = a
            .get("AppliesTo")
            .is_none_or(|applies| applies.split(',').any(|part| part.trim() == "full"));
        let writable = match a.get("Writable") {
            None | Some("true") => Some(true),
            Some("false") => Some(false),
            Some(_) => None,
        };
        let unverified_write = name != "LdCtrlWriteProp" || a.get("Verify") == Some("false");
        if has_children || !exact || !in_full_download || !unverified_write || writable.is_none() {
            return Ok(Some(unmodelled(element, has_children)));
        }
        let octet = |attribute: &str| -> Result<u8, CodeError> { self.field(name, a, attribute) };
        let word = |attribute: &str| -> Result<u16, CodeError> { self.field(name, a, attribute) };
        Ok(Some(match name {
            "LdCtrlMasterReset" => LoadStep::MasterReset {
                erase_code: octet("EraseCode")?,
                channel: octet("ChannelNumber")?,
            },
            "LdCtrlDeclarePropDesc" => LoadStep::DeclarePropDesc {
                object_index: octet("ObjIdx")?,
                property_id: octet("PropId")?,
                property_type: a.get("PropType").unwrap_or_default().to_string(),
                max_elements: word("MaxElements")?,
                read_access: octet("ReadAccess")?,
                write_access: octet("WriteAccess")?,
                writable: writable == Some(true),
            },
            _ => LoadStep::WriteParameterProp {
                object_index: octet("ObjIdx")?,
                property_id: octet("PropId")?,
                count: a.get("Count").map(|_| word("Count")).transpose()?,
                inline_data: a
                    .get("InlineData")
                    .map(|text| self.hex(name, text))
                    .transpose()?,
            },
        }))
    }

    fn field<T: std::str::FromStr>(
        &self,
        step: &str,
        a: &Attrs,
        attribute: &str,
    ) -> Result<T, CodeError> {
        let text = a.get(attribute).unwrap_or_default();
        text.parse()
            .map_err(|_| self.malformed(format!("<{step}> has {attribute}={text:?}")))
    }

    fn hex(&self, step: &str, text: &str) -> Result<Vec<u8>, CodeError> {
        let bad = || self.malformed(format!("<{step}> has InlineData={text:?}, not hex octets"));
        // An odd length leaves a one-character tail, which `get(i..i + 2)`
        // refuses, so the pair check covers it.
        (0..text.len())
            .step_by(2)
            .map(|i| {
                text.get(i..i + 2)
                    .and_then(|pair| u8::from_str_radix(pair, 16).ok())
                    .ok_or_else(bad)
            })
            .collect()
    }
}

fn verbatim(attributes: &Attrs) -> BTreeMap<String, String> {
    attributes
        .names()
        .filter_map(|name| {
            attributes
                .evidence_value(name)
                .map(|value| (name.to_string(), value.to_string()))
        })
        .collect()
}

/// A `Memory` element's placement, or `None` if it is not a `Memory` with
/// a segment, an octet offset and a bit offset of 0–7
/// (*Project Schema23* §1.1.3.17: `BitOffset_t` is 0–7).
pub(super) fn memory_placement(element: &Element) -> Option<MemoryPlacement> {
    let a = &element.attributes;
    if element.name != "Memory" {
        return None;
    }
    let bit_offset: u8 = a.get("BitOffset")?.parse().ok()?;
    (bit_offset <= 7).then_some(())?;
    Some(MemoryPlacement {
        code_segment: a.get("CodeSegment")?.to_string(),
        offset: a.get("Offset")?.parse().ok()?,
        bit_offset,
    })
}

/// A `Memory` carrying `BaseOffset` inside a `ModuleDef/Static`: the base
/// octet comes from the named bound argument, per instantiation, so the
/// placement stays relative until the image builder resolves it
/// (ADR-0189; inference — not hardware-verified).
pub(super) fn module_memory_placement(element: &Element) -> Option<ParameterPlacement> {
    let a = &element.attributes;
    if element.name != "Memory" {
        return None;
    }
    let base_offset_arg = a.get("BaseOffset")?.to_string();
    let bit_offset: u8 = a.get("BitOffset")?.parse().ok()?;
    (bit_offset <= 7).then_some(())?;
    Some(ParameterPlacement::ModuleMemory {
        code_segment: a.get("CodeSegment")?.to_string(),
        offset: a.get("Offset")?.parse().ok()?,
        bit_offset,
        base_offset_arg,
    })
}

/// A `Property` element's placement, or `None` if it is not a `Property`
/// with an object index, a property id, an octet offset and a bit offset of
/// 0–7.
pub(super) fn property_placement(element: &Element) -> Option<PropertyPlacement> {
    let a = &element.attributes;
    if element.name != "Property" {
        return None;
    }
    let bit_offset: u8 = a.get("BitOffset")?.parse().ok()?;
    (bit_offset <= 7).then_some(())?;
    Some(PropertyPlacement {
        object_index: a.get("ObjectIndex")?.parse().ok()?,
        property_id: a.get("PropertyId")?.parse().ok()?,
        offset: a.get("Offset")?.parse().ok()?,
        bit_offset,
    })
}

/// A union member's own `@Offset` and `@BitOffset`, both required.
fn member_offsets(member: &Element) -> Option<(u32, u8)> {
    let a = &member.attributes;
    let bit_offset: u8 = a.get("BitOffset")?.parse().ok()?;
    (bit_offset <= 7).then_some(())?;
    Some((a.get("Offset")?.parse().ok()?, bit_offset))
}

pub(super) fn unmodelled_placement(name: &str, element: &Element) -> ParameterPlacement {
    ParameterPlacement::Unmodelled {
        name: name.to_string(),
        attributes: verbatim(&element.attributes),
    }
}

fn unmodelled(element: &Element, has_children: bool) -> LoadStep {
    LoadStep::Unmodelled {
        name: element.name.clone(),
        attributes: verbatim(&element.attributes),
        has_children,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "M-0001_A-0001-01-0000";

    fn program(static_body: &str) -> String {
        format!(
            r#"<?xml version="1.0" encoding="utf-8"?>
<KNX xmlns="http://knx.org/xml/project/11">
  <ManufacturerData>
    <Manufacturer RefId="M-0001">
      <ApplicationPrograms>
        <ApplicationProgram Id="{ID}" MaskVersion="MV-0701" LoadProcedureStyle="ProductProcedure">
          <Static>{static_body}</Static>
          <Dynamic><Channel Id="CH"><LoadProcedures><LdCtrlConnect /></LoadProcedures></Channel></Dynamic>
        </ApplicationProgram>
      </ApplicationPrograms>
    </Manufacturer>
  </ManufacturerData>
</KNX>"#
        )
    }

    fn parse(static_body: &str) -> Result<Option<ProgramCode>, CodeError> {
        parse_program_code("t.xml", program(static_body).as_bytes(), ID)
    }

    fn parsed(static_body: &str) -> ProgramCode {
        parse(static_body)
            .expect("valid")
            .expect("the program exists")
    }

    fn malformed(static_body: &str) -> String {
        match parse(static_body) {
            Err(CodeError::Malformed { cause, .. }) => cause,
            other => panic!("expected Malformed, got {other:?}"),
        }
    }

    #[test]
    fn segments_decode_data_and_mask_and_keep_other_attributes() {
        let code = parsed(
            r#"<Code>
                <AbsoluteSegment Id="S1" Address="16384" Size="3" MemoryType="EEPROM">
                  <Data>AQID</Data>
                  <Mask>/wAA</Mask>
                </AbsoluteSegment>
                <AbsoluteSegment Id="S2" Address="1792" Size="152" />
              </Code>"#,
        );
        assert_eq!(code.program_id, ID);
        assert_eq!(code.mask_version.as_deref(), Some("MV-0701"));
        assert_eq!(
            code.load_procedure_style.as_deref(),
            Some("ProductProcedure")
        );
        assert_eq!(
            code.program_attributes.get("Id").map(String::as_str),
            Some(ID),
            "every attribute, verbatim"
        );
        assert_eq!(code.segments.len(), 2);
        let s1 = code.segment("S1").expect("S1");
        assert_eq!((s1.address, s1.size), (16384, 3));
        assert_eq!(s1.data.as_deref(), Some(&[1u8, 2, 3][..]));
        assert_eq!(s1.mask.as_deref(), Some(&[0xFFu8, 0, 0][..]));
        assert_eq!(
            s1.other.get("MemoryType").map(String::as_str),
            Some("EEPROM")
        );
        let s2 = code.segment("S2").expect("S2");
        assert_eq!((s2.address, s2.size, s2.data.is_none()), (1792, 152, true));
    }

    #[test]
    fn base64_may_be_wrapped_across_lines() {
        let code = parsed(
            "<Code><AbsoluteSegment Id=\"S\" Address=\"0\" Size=\"3\"><Data>\n  AQ\n  ID\n</Data></AbsoluteSegment></Code>",
        );
        assert_eq!(code.segments[0].data.as_deref(), Some(&[1u8, 2, 3][..]));
    }

    #[test]
    fn data_of_the_wrong_length_is_refused_not_padded() {
        let cause = malformed(
            r#"<Code><AbsoluteSegment Id="S" Address="0" Size="4"><Data>AQID</Data></AbsoluteSegment></Code>"#,
        );
        assert!(
            cause.contains("S") && cause.contains('3') && cause.contains('4'),
            "{cause}"
        );
    }

    #[test]
    fn a_mask_of_the_wrong_length_is_refused() {
        let cause = malformed(
            r#"<Code><AbsoluteSegment Id="S" Address="0" Size="3"><Mask>/w==</Mask></AbsoluteSegment></Code>"#,
        );
        assert!(cause.contains("Mask"), "{cause}");
    }

    #[test]
    fn bad_base64_is_refused() {
        let cause = malformed(
            r#"<Code><AbsoluteSegment Id="S" Address="0" Size="3"><Data>!!!!</Data></AbsoluteSegment></Code>"#,
        );
        assert!(cause.contains("Data"), "{cause}");
    }

    #[test]
    fn a_segment_without_size_is_refused() {
        let cause = malformed(r#"<Code><AbsoluteSegment Id="S" Address="0" /></Code>"#);
        assert!(cause.contains("Size"), "{cause}");
    }

    #[test]
    fn table_placements_and_options_are_read() {
        let code = parsed(
            r#"<Options LegacyAllowPartialDownloadIfAp2Mismatch="true" />
               <AddressTable CodeSegment="A" Offset="0" MaxEntries="255" />
               <AssociationTable CodeSegment="B" Offset="1" MaxEntries="254" />
               <ComObjectTable CodeSegment="C" Offset="2" />"#,
        );
        assert_eq!(
            code.address_table,
            Some(TablePlacement {
                code_segment: Some("A".into()),
                offset: Some(0),
                max_entries: Some(255)
            })
        );
        assert_eq!(
            code.association_table.as_ref().and_then(|t| t.max_entries),
            Some(254)
        );
        assert_eq!(
            code.com_object_table,
            Some(TablePlacement {
                code_segment: Some("C".into()),
                offset: Some(2),
                max_entries: None
            })
        );
        assert_eq!(
            code.options
                .get("LegacyAllowPartialDownloadIfAp2Mismatch")
                .map(String::as_str),
            Some("true")
        );
    }

    #[test]
    fn invisible_declaration_presence_survives_later_empty_root_options() {
        for value in ["", "None", "Background", "DefaultValue", "private-marker"] {
            let code = parsed(&format!(
                r#"<Options DownloadInvisibleParameters="{value}" /><Options />"#
            ));
            assert!(code.has_download_invisible_parameters);
            assert!(
                code.options.is_empty(),
                "the verbatim map keeps its existing semantics"
            );
        }
        let qualified = parsed(
            r#"<Options xmlns:q="urn:synthetic" q:DownloadInvisibleParameters="None" /><Options />"#,
        );
        assert!(!qualified.has_download_invisible_parameters);
    }

    #[test]
    fn a_declared_download_plugin_is_read_from_static_extension() {
        let code = parsed(
            r#"<Extension EtsDownloadPlugin="{0000-F006}" RequiresExternalSoftware="0">
                 <Baggage RefId="M-0001_BG-plugin.dll" />
               </Extension>
               <Options />"#,
        );
        assert_eq!(code.download_plugin.as_deref(), Some("{0000-F006}"));
        // The children are skipped, not mistaken for the rest of Static.
        assert_eq!(code.options, BTreeMap::new());
    }

    #[test]
    fn no_or_an_empty_plugin_declaration_names_no_plugin() {
        for body in [
            "",
            r#"<Extension RequiresExternalSoftware="1" />"#,
            r#"<Extension EtsDownloadPlugin="  " />"#,
        ] {
            assert_eq!(parsed(body).download_plugin, None, "{body}");
        }
    }

    #[test]
    fn a_module_defs_extension_is_not_the_programs() {
        let xml = program("").replace(
            "</ApplicationProgram>",
            r#"<ModuleDefs><ModuleDef Id="MD"><Static><Extension EtsDownloadPlugin="{X}" /></Static></ModuleDef></ModuleDefs></ApplicationProgram>"#,
        );
        let code = parse_program_code("t.xml", xml.as_bytes(), ID)
            .unwrap()
            .unwrap();
        assert_eq!(code.download_plugin, None);
    }

    #[test]
    fn a_missing_table_stays_missing() {
        let code = parsed("");
        assert_eq!(code.address_table, None);
        assert_eq!(code.com_object_table, None);
        assert!(code.load_procedures.is_empty());
    }

    #[test]
    fn modelled_steps_are_typed_in_document_order() {
        let code = parsed(
            r#"<LoadProcedures><LoadProcedure>
                 <LdCtrlConnect />
                 <LdCtrlCompareProp ObjIdx="0" PropId="78" InlineData="0000000001270000" />
                 <LdCtrlUnload LsmIdx="1" />
                 <LdCtrlLoad LsmIdx="1" />
                 <LdCtrlAbsSegment LsmIdx="1" SegType="0" Address="16384" Size="513" Access="255" MemType="3" SegFlags="128" />
                 <LdCtrlTaskSegment LsmIdx="1" Address="16384" />
                 <LdCtrlLoadCompleted LsmIdx="1" />
                 <LdCtrlRestart />
                 <LdCtrlDisconnect />
               </LoadProcedure></LoadProcedures>"#,
        );
        assert_eq!(code.load_procedures.len(), 1);
        assert_eq!(
            code.load_procedures[0].steps,
            vec![
                LoadStep::Connect,
                LoadStep::CompareProp {
                    object_index: 0,
                    property_id: 78,
                    data: vec![0, 0, 0, 0, 1, 0x27, 0, 0]
                },
                LoadStep::Unload { lsm: 1 },
                LoadStep::Load { lsm: 1 },
                LoadStep::AbsSegment {
                    lsm: 1,
                    segment_type: 0,
                    address: 16384,
                    size: 513,
                    access: 255,
                    memory_type: 3,
                    flags: 128
                },
                LoadStep::TaskSegment {
                    lsm: 1,
                    address: 16384
                },
                LoadStep::LoadCompleted { lsm: 1 },
                LoadStep::Restart,
                LoadStep::Disconnect,
            ]
        );
        assert_eq!(code.load_procedures[0].unmodelled().count(), 0);
    }

    /// `M-006A_A-0702-10-7779`'s task control step (MP §3.31.2 segment
    /// type 4).
    #[test]
    fn a_task_control_1_step_reads_its_address_and_count() {
        let code = parsed(
            r#"<LoadProcedures><LoadProcedure>
                 <LdCtrlTaskCtrl1 LsmIdx="3" Address="16463" Count="1" />
               </LoadProcedure></LoadProcedures>"#,
        );
        assert_eq!(
            code.load_procedures[0].steps,
            vec![LoadStep::TaskCtrl1 {
                lsm: 3,
                address: 16463,
                count: 1
            }]
        );
    }

    #[test]
    fn task_control_2_is_not_an_opaque_step() {
        let code = parsed(
            r#"<LoadProcedures><LoadProcedure>
                 <LdCtrlConnect />
                 <LdCtrlTaskCtrl2 LsmIdx="3" Callback="4660" Address="22136" Seg0="39612" Seg1="57072" />
                 <LdCtrlDisconnect />
               </LoadProcedure></LoadProcedures>"#,
        );
        let procedure = &code.load_procedures[0];
        assert_eq!(procedure.steps.len(), 3);
        assert_eq!(procedure.steps[0], LoadStep::Connect);
        assert_eq!(procedure.steps[2], LoadStep::Disconnect);
        assert_eq!(
            procedure.steps[1],
            LoadStep::TaskCtrl2 {
                lsm: 3,
                callback: 0x1234,
                address: 0x5678,
                segment_0: 0x9ABC,
                segment_1: 0xDEF0,
            }
        );
        assert_eq!(procedure.unmodelled().count(), 0, "{:?}", procedure.steps);
    }

    #[test]
    fn task_control_2_preserves_missing_extra_and_nested_shapes() {
        let cases = [
            r#"<LdCtrlTaskCtrl2 LsmIdx="3" Callback="0" Address="0" Seg0="0" />"#,
            r#"<LdCtrlTaskCtrl2 LsmIdx="3" Callback="0" Address="0" Seg0="0" Seg1="0" Extra="keep" />"#,
            r#"<LdCtrlTaskCtrl2 LsmIdx="3" Callback="0" Address="0" Seg0="0" Seg1="0"><OnError Cause="keep" /></LdCtrlTaskCtrl2>"#,
        ];
        for (index, step) in cases.iter().enumerate() {
            let code = parsed(&format!(
                "<LoadProcedures><LoadProcedure>{step}</LoadProcedure></LoadProcedures>"
            ));
            let LoadStep::Unmodelled {
                name,
                attributes,
                has_children,
            } = &code.load_procedures[0].steps[0]
            else {
                panic!("unexpected typed shape: {step}");
            };
            assert_eq!(name, "LdCtrlTaskCtrl2");
            assert_eq!(attributes.get("LsmIdx").map(String::as_str), Some("3"));
            assert_eq!(*has_children, index == 2);
            if index == 1 {
                assert_eq!(attributes.get("Extra").map(String::as_str), Some("keep"));
            }
        }
    }

    #[test]
    fn task_control_2_rejects_malformed_and_out_of_range_fields() {
        for (attribute, value) in [
            ("LsmIdx", "256"),
            ("Callback", "65536"),
            ("Address", "65536"),
            ("Seg0", "65536"),
            ("Seg1", "65536"),
            ("Address", "-1"),
            ("Callback", "0x1234"),
            ("Seg0", ""),
        ] {
            let step =
                r#"<LdCtrlTaskCtrl2 LsmIdx="3" Callback="0" Address="0" Seg0="0" Seg1="0" />"#;
            let original = if attribute == "LsmIdx" { "3" } else { "0" };
            let step = step.replace(
                &format!(r#"{attribute}="{original}""#),
                &format!(r#"{attribute}="{value}""#),
            );
            let cause = malformed(&format!(
                "<LoadProcedures><LoadProcedure>{step}</LoadProcedure></LoadProcedures>"
            ));
            assert!(cause.contains(attribute), "{cause}");
        }
    }

    #[test]
    fn task_control_2_accepts_zero_and_maximum_words_without_swapping_them() {
        let code = parsed(
            r#"<LoadProcedures><LoadProcedure>
                 <LdCtrlTaskCtrl2 LsmIdx="255" Callback="0" Address="65535" Seg0="65535" Seg1="0" />
               </LoadProcedure></LoadProcedures>"#,
        );
        assert_eq!(
            code.load_procedures[0].steps,
            vec![LoadStep::TaskCtrl2 {
                lsm: 255,
                callback: 0,
                address: u16::MAX,
                segment_0: u16::MAX,
                segment_1: 0,
            }]
        );
    }

    #[test]
    fn an_unknown_step_is_kept_by_name_with_its_attributes() {
        let code = parsed(
            r#"<LoadProcedures><LoadProcedure MergeId="2">
                 <LdCtrlWriteProp ObjIdx="3" PropId="13" Verify="true" />
               </LoadProcedure></LoadProcedures>"#,
        );
        let procedure = &code.load_procedures[0];
        assert_eq!(procedure.merge_id.as_deref(), Some("2"));
        let LoadStep::Unmodelled {
            name,
            attributes,
            has_children,
        } = &procedure.steps[0]
        else {
            panic!("{:?}", procedure.steps[0]);
        };
        assert_eq!(name, "LdCtrlWriteProp");
        assert_eq!(attributes.get("PropId").map(String::as_str), Some("13"));
        assert!(!has_children);
    }

    /// Only the observed fixed-value shape is read; `Verify="true"` and a fixed
    /// value with `AppliesTo` stay unmodelled by name; a parameter-filled `Count`
    /// is its own step (ADR-0161).
    #[test]
    fn a_fixed_unverified_property_write_is_read_and_every_other_shape_is_not() {
        let code = parsed(
            r#"<LoadProcedures><LoadProcedure>
                 <LdCtrlWriteProp ObjIdx="5" PropId="51" Verify="false" InlineData="0100" />
                 <LdCtrlWriteProp ObjIdx="5" PropId="51" Verify="true" InlineData="01" />
                 <LdCtrlWriteProp ObjIdx="6" PropId="52" Count="2" Verify="false" AppliesTo="full,par" />
                 <LdCtrlWriteProp ObjIdx="5" PropId="51" Verify="false" InlineData="01" AppliesTo="full" />
                 <LdCtrlDelay MilliSeconds="10" />
               </LoadProcedure></LoadProcedures>"#,
        );
        let steps = &code.load_procedures[0].steps;
        assert_eq!(steps[4], LoadStep::Delay { milliseconds: 10 });
        let steps = &steps[..4];
        assert_eq!(
            steps[0],
            LoadStep::WriteProp {
                object_index: 5,
                property_id: 51,
                data: vec![1, 0]
            }
        );
        assert_eq!(
            steps[2],
            LoadStep::WriteParameterProp {
                object_index: 6,
                property_id: 52,
                count: Some(2),
                inline_data: None,
            }
        );
        for step in [&steps[1], &steps[3]] {
            assert!(
                matches!(step, LoadStep::Unmodelled { name, .. } if name == "LdCtrlWriteProp"),
                "{step:?}"
            );
        }
    }

    #[test]
    fn a_known_step_with_an_unknown_attribute_is_unmodelled() {
        let code = parsed(
            r#"<LoadProcedures><LoadProcedure>
                 <LdCtrlCompareProp ObjIdx="0" PropId="78" InlineData="00" ObjType="0" />
               </LoadProcedure></LoadProcedures>"#,
        );
        assert!(matches!(
            &code.load_procedures[0].steps[0],
            LoadStep::Unmodelled { name, attributes, .. }
                if name == "LdCtrlCompareProp" && attributes.contains_key("ObjType")
        ));
    }

    #[test]
    fn a_known_step_with_children_is_unmodelled_and_the_next_step_still_reads() {
        let code = parsed(
            r#"<LoadProcedures><LoadProcedure>
                 <LdCtrlCompareProp ObjIdx="0" PropId="78" InlineData="00"><OnError Cause="x" /></LdCtrlCompareProp>
                 <LdCtrlRestart />
               </LoadProcedure></LoadProcedures>"#,
        );
        let steps = &code.load_procedures[0].steps;
        assert!(matches!(
            &steps[0],
            LoadStep::Unmodelled { name, has_children: true, .. } if name == "LdCtrlCompareProp"
        ));
        assert_eq!(steps[1], LoadStep::Restart);
        assert_eq!(steps.len(), 2);
    }

    #[test]
    fn a_choose_inside_a_procedure_is_unmodelled() {
        let code = parsed(
            r#"<LoadProcedures><LoadProcedure>
                 <choose ParamRefId="P"><when test="1"><LdCtrlRestart /></when></choose>
                 <LdCtrlDisconnect />
               </LoadProcedure></LoadProcedures>"#,
        );
        let steps = &code.load_procedures[0].steps;
        assert!(
            matches!(&steps[0], LoadStep::Unmodelled { name, has_children: true, .. } if name == "choose")
        );
        assert_eq!(steps[1], LoadStep::Disconnect);
        assert_eq!(steps.len(), 2);
    }

    #[test]
    fn a_step_value_out_of_range_is_refused() {
        let cause = malformed(
            r#"<LoadProcedures><LoadProcedure><LdCtrlLoad LsmIdx="256" /></LoadProcedure></LoadProcedures>"#,
        );
        assert!(
            cause.contains("LdCtrlLoad") && cause.contains("LsmIdx"),
            "{cause}"
        );
    }

    #[test]
    fn odd_inline_hex_is_refused() {
        let cause = malformed(
            r#"<LoadProcedures><LoadProcedure><LdCtrlCompareProp ObjIdx="0" PropId="78" InlineData="012" /></LoadProcedure></LoadProcedures>"#,
        );
        assert!(cause.contains("InlineData"), "{cause}");
    }

    #[test]
    fn another_program_in_the_same_file_is_not_read() {
        let xml = program(r#"<Code><AbsoluteSegment Id="S" Address="0" Size="1" /></Code>"#);
        assert_eq!(
            parse_program_code("t.xml", xml.as_bytes(), "M-0001_A-9999").expect("valid"),
            None
        );
    }

    #[test]
    fn an_earlier_program_with_another_id_is_skipped_whole() {
        let earlier = r#"<ApplicationProgram Id="M-0001_A-OTHER"><Static><Code><AbsoluteSegment Id="X" Address="9" Size="1" /></Code></Static></ApplicationProgram>"#;
        let xml = program(r#"<Code><AbsoluteSegment Id="S" Address="0" Size="1" /></Code>"#)
            .replace(
                "<ApplicationPrograms>",
                &format!("<ApplicationPrograms>{earlier}"),
            );
        let code = parse_program_code("t.xml", xml.as_bytes(), ID)
            .expect("valid")
            .expect("found");
        let ids: Vec<&str> = code.segments.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(ids, vec!["S"]);
    }

    #[test]
    fn code_outside_static_is_not_read() {
        let xml = program(r#"<Code><AbsoluteSegment Id="S" Address="0" Size="1" /></Code>"#).replace(
            "<Dynamic>",
            r#"<Elsewhere><Code><AbsoluteSegment Id="X" Address="9" Size="1" /></Code></Elsewhere><Dynamic>"#,
        );
        let code = parse_program_code("t.xml", xml.as_bytes(), ID)
            .expect("valid")
            .expect("found");
        assert_eq!(code.segments.len(), 1);
    }

    #[test]
    fn a_module_defs_static_is_not_mistaken_for_the_programs() {
        let code = parsed(
            r#"<Code><AbsoluteSegment Id="S" Address="0" Size="1" /></Code>
               <ModuleDefs><ModuleDef Id="MD"><Static><Code><AbsoluteSegment Id="X" Address="9" Size="1" /></Code></Static></ModuleDef></ModuleDefs>"#,
        );
        assert_eq!(code.segments.len(), 1);
        assert_eq!(code.segments[0].id, "S");
    }

    #[test]
    fn truncated_xml_is_an_error() {
        let xml = program("<Code>");
        let cut = &xml.as_bytes()[..xml.find("<Code>").expect("present") + 6];
        assert!(matches!(
            parse_program_code("t.xml", cut, ID),
            Err(CodeError::Malformed { .. })
        ));
    }

    const PARAMETERS: &str = r#"<Parameters>
          <Parameter Id="P-1" ParameterType="T"><Memory CodeSegment="S" Offset="7" BitOffset="3" /></Parameter>
          <Parameter Id="P-2" ParameterType="T" />
          <Parameter Id="P-3" ParameterType="T"><Property ObjectIndex="1" PropertyId="2" Offset="0" BitOffset="0" /></Parameter>
          <Union SizeInBit="16">
            <Memory CodeSegment="S" Offset="264" BitOffset="0" />
            <Parameter Id="UP-1" ParameterType="T" Offset="0" BitOffset="0" />
            <Parameter Id="UP-2" ParameterType="T" Offset="1" BitOffset="5" />
          </Union>
          <Union SizeInBit="8">
            <Parameter Id="UP-3" ParameterType="T" Offset="0" BitOffset="0" />
            <Memory CodeSegment="S" Offset="9" BitOffset="0" />
          </Union>
          <Union SizeInBit="8">
            <Property ObjectIndex="1" PropertyId="2" Offset="0" BitOffset="0" />
            <Parameter Id="UP-4" ParameterType="T" Offset="0" BitOffset="0" />
          </Union>
          <Parameter Id="P-4" ParameterType="T"><Memory CodeSegment="S" Offset="x" BitOffset="0" /></Parameter>
        </Parameters>"#;

    fn memory(offset: u32, bit_offset: u8) -> MemoryPlacement {
        MemoryPlacement {
            code_segment: "S".to_string(),
            offset,
            bit_offset,
        }
    }

    #[test]
    fn parameter_placements_are_read_verbatim() {
        let parameters = parsed(PARAMETERS).parameters;
        assert_eq!(
            parameters.get("P-1"),
            Some(&ParameterPlacement::Memory(memory(7, 3)))
        );
        assert_eq!(parameters.get("P-2"), None, "no placement, no entry");
        assert_eq!(
            parameters.get("UP-2"),
            Some(&ParameterPlacement::UnionMember {
                union: memory(264, 0),
                offset: 1,
                bit_offset: 5,
            })
        );
        assert_eq!(
            parameters.get("UP-1"),
            Some(&ParameterPlacement::UnionMember {
                union: memory(264, 0),
                offset: 0,
                bit_offset: 0,
            })
        );
    }

    #[test]
    fn a_unions_memory_may_follow_its_members() {
        assert_eq!(
            parsed(PARAMETERS).parameters.get("UP-3"),
            Some(&ParameterPlacement::UnionMember {
                union: memory(9, 0),
                offset: 0,
                bit_offset: 0,
            })
        );
    }

    #[test]
    fn union_property_placements_and_unparsable_ones_are_kept_as_unmodelled() {
        let parameters = parsed(PARAMETERS).parameters;
        let name = |id: &str| match parameters.get(id) {
            Some(ParameterPlacement::Unmodelled { name, attributes }) => {
                (name.clone(), attributes.get("Offset").cloned())
            }
            other => panic!("{id}: expected Unmodelled, got {other:?}"),
        };
        assert_eq!(
            parameters.get("P-3"),
            Some(&ParameterPlacement::Property(PropertyPlacement {
                object_index: 1,
                property_id: 2,
                offset: 0,
                bit_offset: 0,
            }))
        );
        let bad = parsed(
            r#"<Parameters><Parameter Id="P-5" ParameterType="T"><Property ObjectIndex="1" PropertyId="2" Offset="0" BitOffset="8" /></Parameter></Parameters>"#,
        )
        .parameters;
        assert!(matches!(
            bad.get("P-5"),
            Some(ParameterPlacement::Unmodelled { name, .. }) if name == "Property"
        ));
        assert_eq!(
            name("UP-4"),
            ("Union/Property".to_string(), Some("0".to_string()))
        );
        assert_eq!(name("P-4"), ("Memory".to_string(), Some("x".to_string())));
    }

    #[test]
    fn master_resets_declared_descriptions_and_parameter_writes_are_read_when_in_full() {
        let steps = |body: &str| {
            parsed(&format!(
                "<LoadProcedures><LoadProcedure>{body}</LoadProcedure></LoadProcedures>"
            ))
            .load_procedures
            .remove(0)
            .steps
        };
        let read = steps(concat!(
            r#"<LdCtrlMasterReset AppliesTo="full,grp" EraseCode="6" ChannelNumber="0" />"#,
            r#"<LdCtrlDeclarePropDesc ObjIdx="8" PropId="52" PropType="PDT_UNSIGNED_CHAR" MaxElements="16" ReadAccess="0" WriteAccess="0" Writable="true" AppliesTo="full,par" />"#,
            r#"<LdCtrlWriteProp ObjIdx="8" PropId="52" Count="17" Verify="false" AppliesTo="full,par" />"#,
        ));
        assert_eq!(
            read,
            vec![
                LoadStep::MasterReset {
                    erase_code: 6,
                    channel: 0
                },
                LoadStep::DeclarePropDesc {
                    object_index: 8,
                    property_id: 52,
                    property_type: "PDT_UNSIGNED_CHAR".into(),
                    max_elements: 16,
                    read_access: 0,
                    write_access: 0,
                    writable: true,
                },
                LoadStep::WriteParameterProp {
                    object_index: 8,
                    property_id: 52,
                    count: Some(17),
                    inline_data: None,
                },
            ]
        );
        // `Count` with `InlineData` (ADR-0162): the octets are kept for the planner.
        assert_eq!(
            steps(
                r#"<LdCtrlWriteProp ObjIdx="6" PropId="52" Count="6" Verify="false" InlineData="00000000000000000000" AppliesTo="full,par" />"#
            ),
            vec![LoadStep::WriteParameterProp {
                object_index: 6,
                property_id: 52,
                count: Some(6),
                inline_data: Some(vec![0; 10]),
            }]
        );
        // Neither `Count` nor `InlineData` (ADR-0167): the declared elements decide.
        assert_eq!(
            steps(
                r#"<LdCtrlWriteProp ObjIdx="11" PropId="52" Verify="false" AppliesTo="full,par" />"#
            ),
            vec![LoadStep::WriteParameterProp {
                object_index: 11,
                property_id: 52,
                count: None,
                inline_data: None,
            }]
        );
        // Without `AppliesTo` it belongs to every download, as for the `Count`
        // form; the planner still requires a declaration and parameters.
        assert_eq!(
            steps(r#"<LdCtrlWriteProp ObjIdx="11" PropId="52" Verify="false" />"#),
            vec![LoadStep::WriteParameterProp {
                object_index: 11,
                property_id: 52,
                count: None,
                inline_data: None,
            }]
        );
        // Outside the complete download, verified, or an unknown attribute:
        // kept by name, so the planner refuses it by name.
        for unmodelled in [
            r#"<LdCtrlMasterReset AppliesTo="par" EraseCode="5" ChannelNumber="0" />"#,
            r#"<LdCtrlWriteProp ObjIdx="8" PropId="52" Count="1" Verify="true" />"#,
            r#"<LdCtrlWriteProp ObjIdx="6" PropId="52" Count="6" Verify="true" InlineData="00" AppliesTo="full,par" />"#,
            r#"<LdCtrlWriteProp ObjIdx="6" PropId="52" Count="6" Verify="false" InlineData="00" AppliesTo="par" />"#,
            r#"<LdCtrlWriteProp ObjIdx="11" PropId="52" AppliesTo="full,par" />"#,
            r#"<LdCtrlWriteProp ObjIdx="11" PropId="52" Verify="false" AppliesTo="grp" />"#,
            r#"<LdCtrlMasterReset EraseCode="5" ChannelNumber="0" Other="1" />"#,
            r#"<LdCtrlDeclarePropDesc ObjIdx="8" PropId="52" PropType="PDT_UNSIGNED_CHAR" MaxElements="1" ReadAccess="0" WriteAccess="0" Writable="maybe" />"#,
        ] {
            assert!(
                matches!(steps(unmodelled).as_slice(), [LoadStep::Unmodelled { .. }]),
                "{unmodelled}"
            );
        }
    }

    #[test]
    fn time_units_are_read_per_parameter_type_and_nothing_else_is() {
        let code = parsed(
            r#"<ParameterTypes>
                 <ParameterType Id="PT-T"><TypeTime SizeInBit="16" Unit="HundredMilliseconds" minInclusive="0" maxInclusive="63000" UIHint="Duration_hhmmss" /></ParameterType>
                 <ParameterType Id="PT-P"><TypeTime SizeInBit="32" Unit="PackedSecondsAndMilliseconds" minInclusive="0" maxInclusive="1" /></ParameterType>
                 <ParameterType Id="PT-U"><TypeTime SizeInBit="8" minInclusive="0" maxInclusive="9" /></ParameterType>
                 <ParameterType Id="PT-N"><TypeNumber SizeInBit="16" Type="unsignedInt" minInclusive="0" maxInclusive="9" /></ParameterType>
                 <ParameterType Id="PT-E"><TypeRestriction Base="Value" SizeInBit="8"><Enumeration Id="PT-E_EN-0" Value="0" /></TypeRestriction></ParameterType>
                 <ParameterType Id="PT-F"><TypeFloat Encoding="DPT 9" minInclusive="-50" maxInclusive="600" /></ParameterType>
                 <ParameterType Id="PT-G"><TypeFloat minInclusive="0" maxInclusive="1" /></ParameterType>
               </ParameterTypes>
               <Options ParameterByteOrder="LittleEndian" />"#,
        );
        assert_eq!(
            code.float_encodings,
            BTreeMap::from([
                ("PT-F".to_string(), Some("DPT 9".to_string())),
                ("PT-G".to_string(), None),
            ])
        );
        assert_eq!(
            code.time_units,
            BTreeMap::from([
                (
                    "PT-P".to_string(),
                    Some("PackedSecondsAndMilliseconds".to_string())
                ),
                ("PT-T".to_string(), Some("HundredMilliseconds".to_string())),
                ("PT-U".to_string(), None),
            ])
        );
        // The walk ends where the ParameterTypes end: what follows is still read.
        assert_eq!(code.options["ParameterByteOrder"], "LittleEndian");
    }

    #[test]
    fn a_union_member_without_offsets_is_unmodelled() {
        let parameters = parsed(
            r#"<Parameters><Union SizeInBit="8"><Memory CodeSegment="S" Offset="0" BitOffset="0" />
               <Parameter Id="UP-9" ParameterType="T" /></Union></Parameters>"#,
        )
        .parameters;
        assert!(matches!(
            parameters.get("UP-9"),
            Some(ParameterPlacement::Unmodelled { name, .. }) if name == "Union/Parameter"
        ));
    }

    #[test]
    fn a_bit_offset_above_seven_is_unmodelled() {
        let parameters = parsed(
            r#"<Parameters><Parameter Id="P-9" ParameterType="T"><Memory CodeSegment="S" Offset="0" BitOffset="8" /></Parameter></Parameters>"#,
        )
        .parameters;
        assert!(matches!(
            parameters.get("P-9"),
            Some(ParameterPlacement::Unmodelled { .. })
        ));
    }

    #[test]
    fn a_parameter_without_an_id_is_refused() {
        assert!(
            malformed(r#"<Parameters><Parameter ParameterType="T" /></Parameters>"#)
                .contains("Parameter")
        );
    }
}
