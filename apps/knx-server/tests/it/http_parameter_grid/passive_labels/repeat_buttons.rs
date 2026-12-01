//! WP-05: a Button inside a `Repeat` stays outside the panel's passive labels.

use super::*;

const GRID: &str = r#"<Rows><Row Id="R"/></Rows><Columns><Column Id="C1" Width="50%"/><Column Id="C2" Width="50%"/></Columns>"#;

/// The program's own Dynamic holds a plain Button and, as a sibling, a `Repeat`
/// wrapping a second Button.
fn repeat_in_program_program() -> String {
    ONLY.replacen(
        "</ParameterBlock>",
        r#"<Repeat Id="RP-1"><Button Id="B-REP" Text="Fictional repeated label" Cell="1,2"/></Repeat></ParameterBlock>"#,
        1,
    )
}

/// `MD-1` is instantiated once; its Dynamic holds a plain Button and a `Repeat`
/// wrapping a second Button.
fn repeat_in_module_program() -> String {
    let def = format!(
        r#"<ModuleDefs><ModuleDef Id="MD-1" Name="First"><Static/><Dynamic><ParameterBlock Id="MD-1_PB" Layout="Grid">{GRID}<Button Id="MD-1_B" Text="Module source" Cell="1,2"/><Repeat Id="MD-1_RP"><Button Id="MD-1_B-REP" Text="Module repeated label" Cell="1,2"/></Repeat></ParameterBlock></Dynamic></ModuleDef></ModuleDefs>"#
    );
    let module = r#"<Module Id="MOD-1_M-1" RefId="MD-1"/>"#;
    ONLY.replacen("</Dynamic>", &format!("{module}</Dynamic>{def}"), 1)
}

fn buttons(dto: &Value) -> Vec<(Value, String, Value)> {
    dto["sections"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|section| {
            section["passiveLabels"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|l| l["kind"] == "buttonLiteral")
                .map(|l| {
                    (
                        section["scope"].clone(),
                        l["text"].as_str().unwrap().to_owned(),
                        l.get("textFill").cloned().unwrap_or(Value::Null),
                    )
                })
        })
        .collect()
}

/// A `Repeat`-wrapped program Button yields no `buttonLiteral` label, while its
/// non-Repeat sibling still does — even when the Repeat Button's id carries a
/// translation row, which must neither leak nor panic.
#[tokio::test]
async fn a_repeat_wrapped_program_button_yields_no_label_and_no_translation_leak() {
    let translate = "INSERT INTO translation (scope,scope_id,language,ref_id,attribute_name,text) VALUES\n ('Program','A-FIX','de-DE','B-REP','Text','Wiederholte übersetzt'),\n ('Program','A-FIX','de-DE','B-ONLY','Text','Programm übersetzt')";
    let (_dir, state) = state_with(&repeat_in_program_program(), Some(translate));
    let dto = panel_at(&state, &format!("{PARAMETERS}?language=de-DE")).await;
    let found = buttons(&dto);
    let texts: Vec<&str> = found.iter().map(|(_, t, _)| t.as_str()).collect();
    assert_eq!(texts, ["Programm übersetzt"], "{dto}");
    assert!(found.iter().all(|(_, _, fill)| fill.is_null()), "{found:?}");
}

/// A Button inside a `Repeat` inside a `ModuleDef`'s Dynamic yields no label for
/// the module scope either, while the module's non-Repeat Button still labels.
#[tokio::test]
async fn a_repeat_wrapped_module_button_yields_no_label_but_the_plain_module_button_does() {
    let (_dir, state) = state_with(&repeat_in_module_program(), None);
    let dto = panel_at(&state, PARAMETERS).await;
    let found = buttons(&dto);
    let texts: Vec<&str> = found.iter().map(|(_, t, _)| t.as_str()).collect();
    assert_eq!(texts, ["Fictional source label", "Module source"], "{dto}");
    let module: Vec<_> = found
        .iter()
        .filter(|(scope, _, _)| !scope.is_null())
        .collect();
    assert_eq!(module.len(), 1, "{found:?}");
    assert_eq!(module[0].1, "Module source");
}

/// The boundary is honest: the unexpanded `Repeat` is named by the panel's own
/// existing `unrecognizedNode` diagnostic, so the absence above is explained, not
/// silent.
#[tokio::test]
async fn the_repeat_boundary_is_named_by_the_existing_unrecognized_node_diagnostic() {
    let (_dir, state) = state_with(&repeat_in_program_program(), None);
    let dto = panel_at(&state, PARAMETERS).await;
    let kinds: Vec<&str> = dto["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["kind"].as_str().unwrap())
        .collect();
    assert!(
        kinds.contains(&"unrecognizedNode"),
        "expected an unrecognizedNode diagnostic, got {kinds:?}: {dto}"
    );
    let details: Vec<&str> = dto["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|d| d["kind"] == "unrecognizedNode")
        .map(|d| d["detail"].as_str().unwrap())
        .collect();
    assert!(
        details.iter().any(|d| d.contains("Repeat")),
        "expected the diagnostic to name Repeat, got {details:?}: {dto}"
    );
}
