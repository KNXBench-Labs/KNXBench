//! Measures per-definition axis-query budget reuse with fictional product data.
use knx_productdb::dynamic::TextProjectionBudget;
use knx_productdb::parameter_layout::load;
use knx_productdb::query::parameter_grid_axis_captions;
use knx_productdb::{ingest_file, open_and_migrate, Connection};

/// Build one synthetic program whose `Dynamic` declares `blocks` literal
/// `Layout="Table"` blocks with `rows` rows and `columns` columns each.
fn synthetic_source(blocks: usize, rows: usize, columns: usize) -> String {
    let mut dynamic = String::new();
    for b in 0..blocks {
        dynamic.push_str(&format!(
            r#"<ParameterBlock Id="PB-{b:04}" Text="Block {b}" Layout="Table"><Rows>"#
        ));
        for r in 0..rows {
            dynamic.push_str(&format!(r#"<Row Id="PB-{b:04}_R-{r:04}" Text="Row {r}"/>"#));
        }
        dynamic.push_str("</Rows><Columns>");
        for c in 0..columns {
            dynamic.push_str(&format!(
                r#"<Column Id="PB-{b:04}_C-{c:04}" Text="Col {c}" Width="1%"/>"#
            ));
        }
        dynamic.push_str(&format!(
            r#"</Columns><ParameterRefRef RefId="P-1_R-1" Cell="1,1"/></ParameterBlock>"#
        ));
    }
    let parameters = r#"<Parameter Id="P-1" Text="Fictional" ParameterType="PT-1" Value="0"/>"#;
    let refs = r#"<ParameterRef Id="P-1_R-1" RefId="P-1"/>"#;
    format!(
        r#"<KNX xmlns="http://knx.org/xml/project/11"><ManufacturerData><Manufacturer RefId="M-1"><ApplicationPrograms><ApplicationProgram Id="A-1" Name="Synthetic" ApplicationVersion="1" MaskVersion="MV-0701"><Static>
<ParameterTypes><ParameterType Id="PT-1"><TypeRestriction SizeInBit="8" Base="Value"><Enumeration Id="E-0" Value="0" Text="Off"/></TypeRestriction></ParameterType></ParameterTypes>
<Parameters>{parameters}</Parameters><ParameterRefs>{refs}</ParameterRefs>
</Static><Dynamic>{dynamic}</Dynamic>
</ApplicationProgram></ApplicationPrograms></Manufacturer></ManufacturerData></KNX>"#
    )
}

fn fixture(blocks: usize, rows: usize, columns: usize) -> (tempfile::TempDir, Connection) {
    let dir = tempfile::tempdir().unwrap();
    let conn = open_and_migrate(&dir.path().join("catalogue.sqlite")).unwrap();
    ingest_file(
        &conn,
        "M-1/A-1.xml",
        synthetic_source(blocks, rows, columns).as_bytes(),
    )
    .unwrap();
    (dir, conn)
}

/// Count SQLite VM steps (one per executed opcode) over one axis resolution.
struct VmSteps<'a> {
    conn: &'a Connection,
    steps: Box<usize>,
}
impl<'a> VmSteps<'a> {
    fn install(conn: &'a Connection) -> Self {
        unsafe extern "C" fn tick(context: *mut std::ffi::c_void) -> i32 {
            // SAFETY: SQLite calls synchronously; the owned box stays pinned.
            unsafe { *context.cast::<usize>() += 1 };
            0
        }
        let mut guard = Self {
            conn,
            steps: Box::new(0),
        };
        // SAFETY: the guard owns the context until it detaches the callback.
        unsafe {
            rusqlite::ffi::sqlite3_progress_handler(
                conn.handle(),
                1,
                Some(tick),
                (&mut *guard.steps as *mut usize).cast(),
            );
        }
        guard
    }
}
impl Drop for VmSteps<'_> {
    fn drop(&mut self) {
        // SAFETY: unregister before the boxed callback context is freed.
        unsafe {
            rusqlite::ffi::sqlite3_progress_handler(
                self.conn.handle(),
                0,
                None,
                std::ptr::null_mut(),
            );
        }
    }
}

/// One measurement: `blocks` blocks, `rows`+`columns` axes each, every axis
/// translated in `languages` languages. Returns (axes, languages, vm steps,
/// wall nanoseconds).
fn measure(
    blocks: usize,
    rows: usize,
    columns: usize,
    languages: usize,
) -> (usize, usize, usize, u128) {
    let (_dir, conn) = fixture(blocks, rows, columns);
    // One translated row per axis per language, plus unrelated noise rows.
    let languages_list: Vec<String> = (0..languages).map(|l| format!("lang-{l:03}")).collect();
    {
        let tx = conn.unchecked_transaction().unwrap();
        for b in 0..blocks {
            for r in 0..rows {
                for lang in &languages_list {
                    tx.execute(
                        "INSERT INTO translation(scope,scope_id,ref_id,language,attribute_name,text) VALUES('Program','A-1',?1,?2,'Text',?3)",
                        rusqlite::params![format!("PB-{b:04}_R-{r:04}"), lang, format!("Zeile {r} {lang}")],
                    )
                    .unwrap();
                }
            }
            for c in 0..columns {
                for lang in &languages_list {
                    tx.execute(
                        "INSERT INTO translation(scope,scope_id,ref_id,language,attribute_name,text) VALUES('Program','A-1',?1,?2,'Text',?3)",
                        rusqlite::params![format!("PB-{b:04}_C-{c:04}"), lang, format!("Spalte {c} {lang}")],
                    )
                    .unwrap();
                }
            }
        }
        for i in 0..(blocks * 4) {
            tx.execute(
                "INSERT INTO translation(scope,scope_id,ref_id,language,attribute_name,text) VALUES('Program','A-1',?1,'zz-noise','Text','noise')",
                rusqlite::params![format!("Noise-{i:06}")],
            )
            .unwrap();
        }
        tx.commit().unwrap();
    }
    let layout = load(&conn, "A-1").unwrap();
    let axes = blocks * (rows + columns);
    let guard = VmSteps::install(&conn);
    let start = std::time::Instant::now();
    let selected = parameter_grid_axis_captions(
        &conn,
        "A-1",
        &layout,
        "",
        Some("lang-000"),
        &mut TextProjectionBudget::default(),
    )
    .unwrap();
    let elapsed = start.elapsed();
    let steps = *guard.steps;
    drop(guard);
    assert_eq!(selected.texts.len(), axes, "every bound axis translates");
    (axes, languages, steps, elapsed.as_nanos())
}

fn main() {
    println!("axes,languages,vm_steps,wall_ns,steps_per_axis");
    for (blocks, rows, columns, languages) in [
        (1, 50, 50, 4),
        (10, 10, 10, 4),
        (50, 2, 2, 4),
        (100, 1, 1, 8),
        (1, 500, 500, 4),
        (100, 10, 10, 8),
        (200, 5, 5, 8),
        (1000, 1, 1, 8),
        (2000, 1, 1, 8),
    ] {
        let (axes, langs, steps, nanos) = measure(blocks, rows, columns, languages);
        println!(
            "{axes},{langs},{steps},{nanos},{:.2}",
            steps as f64 / axes.max(1) as f64
        );
    }
}
