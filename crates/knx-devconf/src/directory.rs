//! Object directories: strict, versioned, declarative lists of communication objects (ADR-0195).

use crate::json::{self, fields, Json};
use crate::{LoadError, MAX_MODULE_BYTES};
use sha2::{Digest, Sha256};
use std::collections::HashMap;

/// The directory format this engine reads.
pub const DIRECTORY_FORMAT: &str = "knxbench-object-directory";
/// The directory format version this engine reads.
pub const DIRECTORY_FORMAT_VERSION: i64 = 1;
/// Most entries a directory may declare.
pub const MAX_ENTRIES: usize = 4096;
/// Largest object number an entry may carry.
pub const MAX_INDEX: i64 = 65_535;
/// The standard KNX object size classes in bits (1..8 bit, 2, 3, 4, 6, 8, 10 and 14 bytes).
pub const SIZE_CLASSES: [u16; 15] = [1, 2, 3, 4, 5, 6, 7, 8, 16, 24, 32, 48, 64, 80, 112];

/// How a binding may use an object, derived from the entry's flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    ReadOnly,
    WriteOnly,
    ReadWrite,
}

impl Direction {
    /// The name modules compare against.
    pub fn as_str(self) -> &'static str {
        match self {
            Direction::ReadOnly => "read_only",
            Direction::WriteOnly => "write_only",
            Direction::ReadWrite => "read_write",
        }
    }

    /// The fixed derivation: only `R` and `W` decide; `C`, `T` and `U` never change it.
    ///
    /// | flags without W, with R | `read_only`  |
    /// | flags without R, with W | `write_only` |
    /// | R and W, neither, or no flags member | `read_write` |
    pub fn from_flags(flags: Option<&str>) -> Direction {
        let has = |c: char| flags.is_some_and(|f| f.contains(c));
        match (has('R'), has('W')) {
            (true, false) => Direction::ReadOnly,
            (false, true) => Direction::WriteOnly,
            _ => Direction::ReadWrite,
        }
    }
}

/// One communication object of a directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub key: String,
    pub index: i64,
    pub size_bits: u16,
    /// The flags exactly as written, if any.
    pub flags: Option<String>,
    pub direction: Direction,
    /// `main[.sub]` or `none`.
    pub dpt: String,
    pub title: String,
    pub deprecated_by: Option<String>,
}

/// A loaded, checked object directory.
#[derive(Debug)]
pub struct Directory {
    id: String,
    version: String,
    title: String,
    sha256: String,
    entries: Vec<Entry>,
    by_key: HashMap<String, usize>,
    by_index: HashMap<i64, usize>,
    warnings: Vec<String>,
}

/// Whether `key` is a valid entry key: 1..64 bytes, `[a-z0-9]` then `[a-z0-9._-]`.
pub(crate) fn valid_key(key: &str) -> bool {
    let bytes = key.as_bytes();
    (1..=64).contains(&bytes.len())
        && (bytes[0].is_ascii_lowercase() || bytes[0].is_ascii_digit())
        && bytes.iter().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(*b, b'.' | b'_' | b'-')
        })
}

fn valid_dpt(dpt: &str) -> bool {
    if dpt == "none" {
        return true;
    }
    let digits = |s: &str, max: usize, lead_zero: bool| {
        (1..=max).contains(&s.len())
            && s.bytes().all(|b| b.is_ascii_digit())
            && (lead_zero || !s.starts_with('0'))
    };
    match dpt.split_once('.') {
        Some((main, sub)) => digits(main, 3, false) && digits(sub, 4, true),
        None => digits(dpt, 3, false),
    }
}

fn valid_flags(flags: &str) -> bool {
    let mut seen = String::new();
    !flags.is_empty()
        && flags.chars().all(|c| {
            let fresh = "CRWTU".contains(c) && !seen.contains(c);
            seen.push(c);
            fresh
        })
}

fn valid_size(bits: i64) -> Option<u16> {
    u16::try_from(bits)
        .ok()
        .filter(|b| SIZE_CLASSES.contains(b))
}

impl Directory {
    /// Loads and checks a directory package; any problem refuses the whole directory.
    pub fn load(bytes: &[u8]) -> Result<Directory, LoadError> {
        let json = json::parse(bytes, MAX_MODULE_BYTES)
            .map_err(|e| LoadError(format!("directory: {e}")))?;
        Self::from_json(&json, bytes).map_err(LoadError)
    }

    fn from_json(json: &Json, bytes: &[u8]) -> Result<Directory, String> {
        let f = fields(
            json,
            "",
            &[
                "format",
                "format_version",
                "id",
                "version",
                "title",
                "entries",
            ],
            &[],
        )?;
        if f.str("format")? != DIRECTORY_FORMAT {
            return Err(format!(
                "/format: not an object directory (expected \"{DIRECTORY_FORMAT}\")"
            ));
        }
        let format_version = f.int("format_version", i64::MIN, i64::MAX)?;
        if format_version != DIRECTORY_FORMAT_VERSION {
            return Err(format!(
                "/format_version: unsupported version {format_version}; this KNXBench reads version {DIRECTORY_FORMAT_VERSION}"
            ));
        }
        let id = f.str("id")?;
        if !crate::valid_module_id(id) {
            return Err(format!("/id: \"{id}\" is not a valid directory id"));
        }
        let version = f.str("version")?;
        if !crate::valid_version(version) {
            return Err(format!("/version: \"{version}\" is not MAJOR.MINOR.PATCH"));
        }
        let title = f.str("title")?;
        if !crate::schema::printable(title, 80) {
            return Err("/title: must be 1..80 printable characters".into());
        }
        let Json::Array(raw) = f.req("entries") else {
            return Err("/entries: expected an array".into());
        };
        if raw.is_empty() || raw.len() > MAX_ENTRIES {
            return Err(format!("/entries: 1..{MAX_ENTRIES} entries are required"));
        }
        let mut entries: Vec<Entry> = Vec::with_capacity(raw.len());
        let mut by_key = HashMap::new();
        let mut indexes: HashMap<i64, usize> = HashMap::new();
        let mut warnings = Vec::new();
        for (i, item) in raw.iter().enumerate() {
            let entry = load_entry(item, &format!("/entries/{i}"))?;
            if let Some(first) = by_key.insert(entry.key.clone(), i) {
                return Err(format!(
                    "/entries/{i}/key: key \"{}\" is already used by entry {first}",
                    entry.key
                ));
            }
            if let Some(first) = indexes.insert(entry.index, i) {
                return Err(format!(
                    "/entries/{i}/index: index {} is already used by entry {first}",
                    entry.index
                ));
            }
            if entry.dpt == "none" {
                warnings.push(format!(
                    "/entries/{i}/dpt: \"{}\" has no DPT; bindings need an explicit encoding",
                    entry.key
                ));
            }
            entries.push(entry);
        }
        for (i, entry) in entries.iter().enumerate() {
            let mut cursor = entry;
            let mut steps = 0;
            while let Some(next) = &cursor.deprecated_by {
                let Some(&at) = by_key.get(next) else {
                    return Err(format!(
                        "/entries/{i}/deprecated_by: no entry with key \"{next}\""
                    ));
                };
                steps += 1;
                if next == &entry.key || steps > entries.len() {
                    return Err(format!(
                        "/entries/{i}/deprecated_by: \"{}\" is deprecated in a cycle",
                        entry.key
                    ));
                }
                cursor = &entries[at];
            }
        }
        Ok(Directory {
            id: id.to_owned(),
            version: version.to_owned(),
            title: title.to_owned(),
            sha256: format!("{:x}", Sha256::digest(bytes)),
            entries,
            by_key,
            by_index: indexes,
            warnings,
        })
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn version(&self) -> &str {
        &self.version
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    /// SHA-256 of the exact package bytes, lowercase hex.
    pub fn sha256(&self) -> &str {
        &self.sha256
    }

    /// All entries in file order, for display.
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// The entry with this key.
    pub fn entry(&self, key: &str) -> Option<&Entry> {
        self.by_key.get(key).map(|&i| &self.entries[i])
    }

    /// The entry with this object number (reverse of `index`).
    pub fn entry_by_index(&self, index: i64) -> Option<&Entry> {
        self.by_index.get(&index).map(|&i| &self.entries[i])
    }

    /// Load-time warnings (one per entry without a DPT), as `path: message`.
    pub fn warnings(&self) -> &[String] {
        &self.warnings
    }
}

fn load_entry(json: &Json, path: &str) -> Result<Entry, String> {
    let f = fields(
        json,
        path,
        &["key", "index", "size_bits", "dpt", "title"],
        &["flags", "deprecated_by"],
    )?;
    let key = f.str("key")?;
    if !valid_key(key) {
        return Err(format!(
            "{}: \"{key}\" is not a valid key (1..64 of [a-z0-9] then [a-z0-9._-])",
            f.at("key")
        ));
    }
    let index = f.int("index", 0, MAX_INDEX)?;
    let bits = f.int("size_bits", i64::MIN, i64::MAX)?;
    let size_bits = valid_size(bits).ok_or_else(|| {
        format!(
            "{}: {bits} is not a KNX object size class (1..8, 16, 24, 32, 48, 64, 80, 112 bits)",
            f.at("size_bits")
        )
    })?;
    let flags = f.opt_str("flags")?;
    if flags.is_some_and(|flags| !valid_flags(flags)) {
        return Err(format!(
            "{}: flags are 1..5 distinct letters of C R W T U",
            f.at("flags")
        ));
    }
    let dpt = f.str("dpt")?;
    if !valid_dpt(dpt) {
        return Err(format!(
            "{}: \"{dpt}\" is not main[.sub] digits or \"none\"",
            f.at("dpt")
        ));
    }
    let title = f.str("title")?;
    if !crate::schema::printable(title, 80) {
        return Err(format!(
            "{}: title must be 1..80 printable characters",
            f.at("title")
        ));
    }
    let deprecated_by = f.opt_str("deprecated_by")?;
    if deprecated_by.is_some_and(|k| !valid_key(k)) {
        return Err(format!("{}: not a valid key", f.at("deprecated_by")));
    }
    Ok(Entry {
        key: key.to_owned(),
        index,
        size_bits,
        flags: flags.map(str::to_owned),
        direction: Direction::from_flags(flags),
        dpt: dpt.to_owned(),
        title: title.to_owned(),
        deprecated_by: deprecated_by.map(str::to_owned),
    })
}

/// A parsed `version_range`: `>=LOW <HIGH` with two full versions, `LOW < HIGH`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct VersionRange {
    pub text: String,
    low: (u32, u32, u32),
    high: (u32, u32, u32),
}

pub(crate) fn parse_version(version: &str) -> Option<(u32, u32, u32)> {
    if !crate::valid_version(version) {
        return None;
    }
    let mut parts = version.split('.').map(|p| p.parse::<u32>().ok());
    Some((parts.next()??, parts.next()??, parts.next()??))
}

impl VersionRange {
    pub fn parse(text: &str) -> Result<VersionRange, String> {
        let bad = || {
            format!(
                "\"{text}\" is not a version range; the form is \">=MAJOR.MINOR.PATCH <MAJOR.MINOR.PATCH\" with the lower version below the upper"
            )
        };
        let (low, high) = text.split_once(' ').ok_or_else(bad)?;
        let low = low
            .strip_prefix(">=")
            .and_then(parse_version)
            .ok_or_else(bad)?;
        let high = high
            .strip_prefix('<')
            .and_then(parse_version)
            .ok_or_else(bad)?;
        if low >= high {
            return Err(bad());
        }
        Ok(VersionRange {
            text: text.to_owned(),
            low,
            high,
        })
    }

    pub fn contains(&self, version: &str) -> bool {
        parse_version(version).is_some_and(|v| self.low <= v && v < self.high)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn direction_depends_on_r_and_w_only() {
        let d = |f| Direction::from_flags(f);
        assert_eq!(d(None), Direction::ReadWrite);
        assert_eq!(d(Some("CRWTU")), Direction::ReadWrite);
        assert_eq!(d(Some("CTU")), Direction::ReadWrite);
        assert_eq!(d(Some("CRT")), Direction::ReadOnly);
        assert_eq!(d(Some("RU")), Direction::ReadOnly);
        assert_eq!(d(Some("CW")), Direction::WriteOnly);
    }

    #[test]
    fn dpt_flags_and_size_forms() {
        for ok in ["1", "1.001", "3.007", "999.9999", "none"] {
            assert!(valid_dpt(ok), "{ok}");
        }
        for bad in [
            "", "0", "01.001", "1.", ".1", "1.00001", "1000", "None", "1.a",
        ] {
            assert!(!valid_dpt(bad), "{bad}");
        }
        assert!(valid_flags("CRWTU") && valid_flags("WC"));
        assert!(!valid_flags("") && !valid_flags("CC") && !valid_flags("X") && !valid_flags("c"));
        for bits in [1, 8, 16, 24, 32, 48, 64, 80, 112] {
            assert!(valid_size(bits).is_some(), "{bits}");
        }
        for bits in [0, 9, 12, 15, 40, 96, 113, -1, 65_537] {
            assert!(valid_size(bits).is_none(), "{bits}");
        }
    }

    #[test]
    fn version_ranges_are_strict() {
        let range = VersionRange::parse(">=1.2.0 <2.0.0").unwrap();
        assert!(range.contains("1.2.0") && range.contains("1.9.9"));
        assert!(!range.contains("1.1.9") && !range.contains("2.0.0"));
        for bad in [
            "",
            "^1.2",
            ">=1.2.0",
            ">=1.2.0  <2.0.0",
            ">=1.2 <2.0.0",
            "<2.0.0 >=1.2.0",
            ">=2.0.0 <2.0.0",
            ">= 1.2.0 <2.0.0",
            ">=1.2.0 <2.0.0 ",
            ">=01.2.0 <2.0.0",
        ] {
            assert!(VersionRange::parse(bad).is_err(), "{bad:?}");
        }
    }
}
