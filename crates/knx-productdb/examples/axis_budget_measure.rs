//! Measures per-definition axis-query budget reuse with fictional product data.
use knx_productdb::dynamic::TextProjectionBudget;
use knx_productdb::parameter_layout::load;
use knx_productdb::query::parameter_grid_axis_captions;
use knx_productdb::{ingest_file, open_and_migrate, Connection};

/// Build one synthetic program: a program tree plus `modules` module trees,
/// each declaring `blocks` literal `Layout="Table"` blocks with `rows` rows
/// and `columns` columns. Axis ids are prefixed per scope so no id is shared
/// across trees (a non-program tree must be document-unique to bind).
fn synthetic_source(modules: usize, blocks: usize, rows: usize, columns: usize) -> String {
    let block_xml = |scope: &str, b: usize| {
        let mut dynamic = format!(
            r#"<ParameterBlock Id="{scope}PB-{b:04}" Text="Block {b}" Layout="Table"><Rows>"#
        );
        for r in 0..rows {
            dynamic.push_str(&format!(
                r#"<Row Id="{scope}PB-{b:04}_R-{r:04}" Text="Row {r}"/>"#
            ));
        }
        dynamic.push_str("</Rows><Columns>");
        for c in 0..columns {
            dynamic.push_str(&format!(
                r#"<Column Id="{scope}PB-{b:04}_C-{c:04}" Text="Col {c}" Width="1%"/>"#
            ));
        }
        dynamic.push_str(&format!(
            r#"</Columns><ParameterRefRef RefId="{scope}P-1_R-1" Cell="1,1"/></ParameterBlock>"#
        ));
        dynamic
    };
    let mut program_dynamic = String::new();
    for b in 0..blocks {
        program_dynamic.push_str(&block_xml("", b));
    }
    let mut module_defs = String::new();
    for m in 0..modules {
        let scope = format!("MD-{m:03}_");
        let mut dynamic = String::new();
        for b in 0..blocks {
            dynamic.push_str(&block_xml(&scope, b));
        }
        module_defs.push_str(&format!(
            r#"<ModuleDef Id="MD-{m:03}" Name="Fictional module {m}"><Static><Parameters><Parameter Id="{scope}P-1" Text="Fictional" ParameterType="PT-1" Value="0"/></Parameters><ParameterRefs><ParameterRef Id="{scope}P-1_R-1" RefId="{scope}P-1"/></ParameterRefs></Static><Dynamic>{dynamic}</Dynamic></ModuleDef>"#
        ));
    }
    format!(
        r#"<KNX xmlns="http://knx.org/xml/project/11"><ManufacturerData><Manufacturer RefId="M-1"><ApplicationPrograms><ApplicationProgram Id="A-1" Name="Synthetic" ApplicationVersion="1" MaskVersion="MV-0701"><Static>
<ParameterTypes><ParameterType Id="PT-1"><TypeRestriction SizeInBit="8" Base="Value"><Enumeration Id="E-0" Value="0" Text="Off"/></TypeRestriction></ParameterType></ParameterTypes>
<Parameters><Parameter Id="P-1" Text="Fictional" ParameterType="PT-1" Value="0"/></Parameters><ParameterRefs><ParameterRef Id="P-1_R-1" RefId="P-1"/></ParameterRefs>
</Static><ModuleDefs>{module_defs}</ModuleDefs><Dynamic>{program_dynamic}</Dynamic>
</ApplicationProgram></ApplicationPrograms></Manufacturer></ManufacturerData></KNX>"#
    )
}

/// One fixture with `modules` module definitions plus the program tree, each
/// with `blocks` blocks of `rows`+`columns` axes, and one translated row per
/// axis per language for every scope, plus unrelated noise rows.
fn fixture(
    modules: usize,
    blocks: usize,
    rows: usize,
    columns: usize,
    languages: usize,
) -> (tempfile::TempDir, Connection) {
    let dir = tempfile::tempdir().unwrap();
    let conn = open_and_migrate(&dir.path().join("catalogue.sqlite")).unwrap();
    ingest_file(
        &conn,
        "M-1/A-1.xml",
        synthetic_source(modules, blocks, rows, columns).as_bytes(),
    )
    .unwrap();
    let languages_list: Vec<String> = (0..languages).map(|l| format!("lang-{l:03}")).collect();
    {
        let tx = conn.unchecked_transaction().unwrap();
        let mut scopes: Vec<String> = vec![String::new()];
        for m in 0..modules {
            scopes.push(format!("MD-{m:03}_"));
        }
        for scope in &scopes {
            for b in 0..blocks {
                for r in 0..rows {
                    for lang in &languages_list {
                        tx.execute(
                            "INSERT INTO translation(scope,scope_id,ref_id,language,attribute_name,text) VALUES('Program','A-1',?1,?2,'Text',?3)",
                            rusqlite::params![
                                format!("{scope}PB-{b:04}_R-{r:04}"),
                                lang,
                                format!("Zeile {r} {lang}")
                            ],
                        )
                        .unwrap();
                    }
                }
                for c in 0..columns {
                    for lang in &languages_list {
                        tx.execute(
                            "INSERT INTO translation(scope,scope_id,ref_id,language,attribute_name,text) VALUES('Program','A-1',?1,?2,'Text',?3)",
                            rusqlite::params![
                                format!("{scope}PB-{b:04}_C-{c:04}"),
                                lang,
                                format!("Spalte {c} {lang}")
                            ],
                        )
                        .unwrap();
                    }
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

/// One single-definition measurement: `blocks` blocks, `rows`+`columns` axes
/// each, every axis translated in `languages` languages. Returns (axes,
/// languages, vm steps, wall nanoseconds).
fn measure_single(
    blocks: usize,
    rows: usize,
    columns: usize,
    languages: usize,
) -> (usize, usize, usize, u128) {
    let (_dir, conn) = fixture(0, blocks, rows, columns, languages);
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

/// The multi-definition case with one call per DISTINCT definition (the
/// dedupe-free lower bound): `""` for the program tree first, then each
/// module definition once, sharing one sticky `TextProjectionBudget`,
/// exactly as `CaptionFills` does.
/// Returns per-definition (axes, vm steps, wall nanoseconds) and the total.
fn measure_multi(
    modules: usize,
    blocks: usize,
    rows: usize,
    columns: usize,
    languages: usize,
) -> (Vec<(usize, usize, u128)>, usize, u128) {
    let (_dir, conn) = fixture(modules, blocks, rows, columns, languages);
    let layout = load(&conn, "A-1").unwrap();
    let mut budget = TextProjectionBudget::default();
    let mut definitions: Vec<String> = vec![String::new()];
    for m in 0..modules {
        definitions.push(format!("MD-{m:03}"));
    }
    let mut per_definition = Vec::new();
    let mut total_steps = 0usize;
    let mut total_nanos = 0u128;
    for definition in &definitions {
        let guard = VmSteps::install(&conn);
        let start = std::time::Instant::now();
        let selected = parameter_grid_axis_captions(
            &conn,
            "A-1",
            &layout,
            definition,
            Some("lang-000"),
            &mut budget,
        )
        .unwrap();
        let elapsed = start.elapsed();
        let steps = *guard.steps;
        drop(guard);
        let axes = blocks * (rows + columns);
        assert_eq!(
            selected.texts.len(),
            axes,
            "every bound axis of {definition} translates"
        );
        total_steps += steps;
        total_nanos += elapsed.as_nanos();
        per_definition.push((axes, steps, elapsed.as_nanos()));
    }
    (per_definition, total_steps, total_nanos)
}

/// The faithful per-SECTION caller model of the real server call path
/// (`apps/knx-server/src/domain.rs`): `load_grid_axes("")` once up front, then
/// one `load_grid_axes` PER SECTION — no dedupe — so sections sharing a
/// definition (or unscoped sections) repeat the call against the same sticky
/// `TextProjectionBudget`. Here `sections_per_definition` synthetic sections
/// exist per definition, so the number of calls is
/// `1 + sections_per_definition * (modules + 1)`.
/// Returns (calls per definition, per-call (axes, vm steps, wall ns), totals).
fn measure_sections(
    modules: usize,
    sections_per_definition: usize,
    blocks: usize,
    rows: usize,
    columns: usize,
    languages: usize,
) -> (usize, Vec<(usize, usize, u128)>, usize, u128) {
    let (_dir, conn) = fixture(modules, blocks, rows, columns, languages);
    let layout = load(&conn, "A-1").unwrap();
    let mut budget = TextProjectionBudget::default();
    let mut definitions: Vec<String> = vec![String::new()];
    for m in 0..modules {
        definitions.push(format!("MD-{m:03}"));
    }
    let mut calls_per_definition = Vec::new();
    let mut total_steps = 0usize;
    let mut total_nanos = 0u128;
    for definition in &definitions {
        let mut def_calls = Vec::new();
        for _section in 0..sections_per_definition {
            let guard = VmSteps::install(&conn);
            let start = std::time::Instant::now();
            let selected = parameter_grid_axis_captions(
                &conn,
                "A-1",
                &layout,
                definition,
                Some("lang-000"),
                &mut budget,
            )
            .unwrap();
            let elapsed = start.elapsed();
            let steps = *guard.steps;
            drop(guard);
            let axes = blocks * (rows + columns);
            assert_eq!(
                selected.texts.len(),
                axes,
                "every bound axis of {definition} translates"
            );
            total_steps += steps;
            total_nanos += elapsed.as_nanos();
            def_calls.push((axes, steps, elapsed.as_nanos()));
        }
        calls_per_definition.push(def_calls);
    }
    // One up-front "" call plus one per section per definition: the real
    // server issues the "" call before the section loop, and unscoped
    // sections pass "" again inside the loop, so "" is called
    // 1 + sections_per_definition times and each module def likewise.
    let guard = VmSteps::install(&conn);
    let start = std::time::Instant::now();
    let selected =
        parameter_grid_axis_captions(&conn, "A-1", &layout, "", Some("lang-000"), &mut budget)
            .unwrap();
    let elapsed = start.elapsed();
    let steps = *guard.steps;
    drop(guard);
    assert_eq!(selected.texts.len(), blocks * (rows + columns));
    total_steps += steps;
    total_nanos += elapsed.as_nanos();
    let total_calls: usize = calls_per_definition
        .iter()
        .map(|calls| calls.len())
        .sum::<usize>()
        + 1;
    (
        total_calls,
        calls_per_definition.into_iter().flatten().collect(),
        total_steps,
        total_nanos,
    )
}

/// Clean wall time of the same per-definition loop WITHOUT the progress
/// handler installed, so the number is not inflated by the per-step callback.
fn measure_multi_clean_wall(
    modules: usize,
    blocks: usize,
    rows: usize,
    columns: usize,
    languages: usize,
) -> u128 {
    let (_dir, conn) = fixture(modules, blocks, rows, columns, languages);
    let layout = load(&conn, "A-1").unwrap();
    let mut budget = TextProjectionBudget::default();
    let mut definitions: Vec<String> = vec![String::new()];
    for m in 0..modules {
        definitions.push(format!("MD-{m:03}"));
    }
    let start = std::time::Instant::now();
    for definition in &definitions {
        parameter_grid_axis_captions(
            &conn,
            "A-1",
            &layout,
            definition,
            Some("lang-000"),
            &mut budget,
        )
        .unwrap();
    }
    start.elapsed().as_nanos()
}

fn main() {
    println!("== single-definition (one call, fresh budget) ==");
    println!("axes,languages,vm_steps,wall_ns,steps_per_axis");
    let mut singles: Vec<(usize, usize, usize, u128)> = Vec::new();
    for (blocks, rows, columns, languages) in [
        (1, 50, 50, 1),
        (1, 50, 50, 4),
        (10, 10, 10, 4),
        (50, 2, 2, 4),
        (100, 1, 1, 8),
        (1, 500, 500, 4),
        (100, 10, 10, 8),
        (200, 5, 5, 8),
        (1000, 1, 1, 8),
        (1000, 1, 1, 4),
        (2000, 1, 1, 8),
    ] {
        let (axes, langs, steps, nanos) = measure_single(blocks, rows, columns, languages);
        singles.push((axes, langs, steps, nanos));
        println!(
            "{axes},{langs},{steps},{nanos},{:.2}",
            steps as f64 / axes.max(1) as f64
        );
    }
    // Per-axis slope computed from two measured axis counts (smallest and
    // largest single-definition runs), not from a hardcoded constant.
    let (a0, _, s0, _) = singles
        .iter()
        .min_by_key(|(a, _, _, _)| *a)
        .copied()
        .unwrap();
    let (a1, _, s1, _) = singles
        .iter()
        .max_by_key(|(a, _, _, _)| *a)
        .copied()
        .unwrap();
    let per_axis_slope = (s1 - s0) as f64 / (a1 - a0) as f64;
    println!(
        "slope_from_measurement: axes {a0}->{a1}, steps {s0}->{s1}, {:.3} steps/axis",
        per_axis_slope
    );
    println!();
    println!("== multi-definition (one call per distinct definition, shared budget) ==");
    println!("definitions,axes_per_def,per_def_vm_steps,total_vm_steps,total_wall_ns,fixed_overhead_steps,steps_per_axis_total");
    for (modules, blocks, rows, columns, languages) in [
        (0, 10, 10, 10, 4),   // 1 definition, 200 axes
        (3, 10, 10, 10, 4),   // 4 definitions, 200 axes each
        (15, 10, 10, 10, 4),  // 16 definitions, 200 axes each
        (0, 1, 50, 50, 4),    // 1 definition, 100 axes
        (3, 1, 50, 50, 4),    // 4 definitions, 100 axes each
        (15, 1, 50, 50, 4),   // 16 definitions, 100 axes each
        (0, 1, 500, 500, 4),  // 1 definition, 1000 axes
        (3, 1, 500, 500, 4),  // 4 definitions, 1000 axes each
        (15, 1, 500, 500, 4), // 16 definitions, 1000 axes each
    ] {
        let definitions = modules + 1;
        let (per_def, total_steps, total_nanos) =
            measure_multi(modules, blocks, rows, columns, languages);
        let axes_per_def = per_def[0].0;
        let total_axes: usize = per_def.iter().map(|(a, _, _)| a).sum();
        // Fixed per-call overhead = total steps minus the measured per-axis
        // slope times total axes; with identical per-definition axis counts
        // this attributes total - slope * axes to the per-call intercept.
        let fixed = total_steps as f64 - per_axis_slope * total_axes as f64;
        let per_def_steps: Vec<String> = per_def.iter().map(|(_, s, _)| s.to_string()).collect();
        println!(
            "{definitions},{axes_per_def},[{}],{total_steps},{total_nanos},{fixed:.0},{:.2}",
            per_def_steps.join(";"),
            total_steps as f64 / total_axes.max(1) as f64
        );
    }
    println!();
    println!("== per-section repeated calls (faithful server model: '' once up front + one call PER SECTION, no dedupe) ==");
    println!("sections_per_def,definitions,total_calls,per_call_vm_steps,total_vm_steps,total_wall_ns,steps_per_call");
    for (modules, sections_per_def, blocks, rows, columns, languages) in [
        (0, 1, 10, 10, 10, 4),  // 1 def, 1 section: up-front '' + section '' = 2 calls
        (0, 4, 10, 10, 10, 4),  // 4 sections per definition
        (0, 16, 10, 10, 10, 4), // 16 sections per definition
        (3, 4, 10, 10, 10, 4),  // 4 defs x 4 sections
        (3, 16, 1, 50, 50, 4),  // 4 defs x 16 sections, 100 axes each
        (15, 16, 1, 50, 50, 4), // 16 defs x 16 sections, 100 axes each
    ] {
        let (total_calls, per_call, total_steps, total_nanos) =
            measure_sections(modules, sections_per_def, blocks, rows, columns, languages);
        let definitions = modules + 1;
        let per_call_steps: Vec<String> = per_call.iter().map(|(_, s, _)| s.to_string()).collect();
        println!(
            "{sections_per_def},{definitions},{total_calls},[{}],{total_steps},{total_nanos},{:.2}",
            per_call_steps.join(";"),
            total_steps as f64 / total_calls.max(1) as f64
        );
    }
    println!();
    println!("== clean wall time WITHOUT progress handler (multi-definition loop) ==");
    println!("definitions,axes_per_def,clean_wall_ns");
    for (modules, blocks, rows, columns, languages) in [
        (0, 10, 10, 10, 4),
        (15, 10, 10, 10, 4),
        (15, 1, 500, 500, 4), // 16 definitions x 1000 axes = 16000 axes
    ] {
        let nanos = measure_multi_clean_wall(modules, blocks, rows, columns, languages);
        println!("{},{},{}", modules + 1, blocks * (rows + columns), nanos);
    }
}
