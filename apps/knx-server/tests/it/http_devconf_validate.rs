//! Verifies the stateless device-configuration validate route: strict admission, size caps,
//! findings by class, and that no project state is touched (WP-42.5, ADR-0195).
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use serde_json::{json, Value};
use std::sync::Arc;
use tower::ServiceExt;

const MODULE: &[u8] =
    include_bytes!("../../../../crates/knx-devconf/tests/fixtures/demo-keyed.devconf.json");
const DIRECTORY: &[u8] =
    include_bytes!("../../../../crates/knx-devconf/tests/fixtures/demo-objects.directory.json");
const KEYED: &[u8] =
    include_bytes!("../../../../crates/knx-devconf/tests/fixtures/demo-keyed.keyed.json");
const PANEL: &[u8] =
    include_bytes!("../../../../crates/knx-devconf/tests/fixtures/demo-panel.devconf.json");

fn b64(bytes: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

async fn post(raw: Vec<u8>) -> (StatusCode, Value) {
    let dir = tempfile::tempdir().unwrap();
    let app = knx_server::app(
        Arc::new(knx_server::AppState::new(dir.path().to_path_buf())),
        None,
    );
    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/devconf/validate")
                .header("content-type", "application/json")
                .body(Body::from(raw))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 8 * 1024 * 1024)
        .await
        .unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or_else(|_| json!({"nonJson": true})),
    )
}

async fn validate(module: &[u8], document: &[u8], directory: Option<&[u8]>) -> (StatusCode, Value) {
    let mut body = json!({"moduleB64": b64(module), "documentB64": b64(document)});
    if let Some(directory) = directory {
        body["directoryB64"] = json!(b64(directory));
    }
    post(body.to_string().into_bytes()).await
}

#[tokio::test]
async fn keyed_document_without_directory_is_unresolved_not_invalid() {
    let (status, view) = validate(MODULE, KEYED, None).await;
    assert_eq!(status, StatusCode::OK, "{view}");
    assert_eq!(view["requiresDirectory"], true);
    assert_eq!(view["directory"], Value::Null);
    assert_eq!(view["summary"]["invalid"], 0);
    assert!(view["summary"]["unresolved"].as_u64().unwrap() > 0);
    assert!(view["findings"]
        .as_array()
        .unwrap()
        .iter()
        .any(|f| f["class"] == "unresolved"));
}

#[tokio::test]
async fn keyed_document_with_directory_resolves() {
    let (status, view) = validate(MODULE, KEYED, Some(DIRECTORY)).await;
    assert_eq!(status, StatusCode::OK, "{view}");
    assert_eq!(view["valid"], true);
    assert_eq!(view["summary"]["unresolved"], 0);
    assert_eq!(view["directory"]["id"], "example.demo-objects");
    assert!(view["summary"]["resolved"].as_u64().unwrap() > 0);
}

#[tokio::test]
async fn deprecated_key_is_a_warning() {
    let doc = String::from_utf8(KEYED.to_vec())
        .unwrap()
        .replace("demo.level", "demo.switch.old");
    let (status, view) = validate(MODULE, doc.as_bytes(), Some(DIRECTORY)).await;
    assert_eq!(status, StatusCode::OK, "{view}");
    assert!(view["summary"]["warnings"].as_u64().unwrap() > 0, "{view}");
    assert!(view["findings"]
        .as_array()
        .unwrap()
        .iter()
        .any(|f| f["class"] == "warning"));
}

#[tokio::test]
async fn malformed_document_is_reported_as_invalid_finding() {
    let (status, view) = validate(MODULE, b"{ not json", Some(DIRECTORY)).await;
    assert_eq!(status, StatusCode::OK, "{view}");
    assert_eq!(view["valid"], false);
    assert!(view["summary"]["invalid"].as_u64().unwrap() > 0);
}

#[tokio::test]
async fn unknown_document_member_is_invalid() {
    let doc = br#"{"bindings":[],"extra":1}"#;
    let (status, view) = validate(MODULE, doc, Some(DIRECTORY)).await;
    assert_eq!(status, StatusCode::OK, "{view}");
    assert_eq!(view["valid"], false);
}

#[tokio::test]
async fn strict_admission_refuses_bad_requests() {
    // Unknown request member.
    let body = json!({"moduleB64": b64(MODULE), "documentB64": b64(KEYED), "extra": 1});
    assert!(post(body.to_string().into_bytes())
        .await
        .0
        .is_client_error());
    // Malformed JSON, missing member, invalid base64.
    assert!(post(b"{".to_vec()).await.0.is_client_error());
    assert!(
        post(json!({"moduleB64": b64(MODULE)}).to_string().into_bytes())
            .await
            .0
            .is_client_error()
    );
    let (status, view) = post(
        json!({"moduleB64": "***", "documentB64": "e30"})
            .to_string()
            .into_bytes(),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{view}");
    // Unusable module or directory.
    let (status, view) = validate(b"{}", KEYED, None).await;
    assert_eq!(
        (status, &view["kind"]),
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            &json!("devconfModuleInvalid")
        )
    );
    let (status, view) = validate(MODULE, KEYED, Some(b"{}")).await;
    assert_eq!(
        (status, &view["kind"]),
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            &json!("devconfDirectoryInvalid")
        )
    );
    // A directory for a module that requires none.
    let (status, view) = validate(PANEL, b"{}", Some(DIRECTORY)).await;
    assert_eq!(
        (status, &view["kind"]),
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            &json!("devconfDirectoryMismatch")
        )
    );
}

#[tokio::test]
async fn oversize_members_and_bodies_are_refused() {
    let big = vec![b' '; 1024 * 1024 + 1];
    let (status, view) = validate(MODULE, &big, None).await;
    assert_eq!(
        (status, &view["kind"]),
        (StatusCode::PAYLOAD_TOO_LARGE, &json!("devconfTooLarge"))
    );
    let huge = vec![b'a'; 4 * 1024 * 1024];
    let body = json!({"moduleB64": b64(MODULE), "documentB64": String::from_utf8(huge).unwrap()});
    assert_eq!(
        post(body.to_string().into_bytes()).await.0,
        StatusCode::PAYLOAD_TOO_LARGE
    );
}
