//! Adapts device configuration profile previews to confirmed authenticated HTTP edits.

use crate::{domain, errors::ApiError, SharedState};
use axum::{
    extract::{DefaultBodyLimit, Path, State},
    routing::{get, post},
    Json, Router,
};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use knx_app::devconf_edit::{self as edit, DevconfEditError, DevconfRevision};
use knx_core::DeviceId;
use knx_store::project_history::NativeSnapshot;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    sync::{atomic::Ordering, Arc, Mutex},
    time::{Duration, Instant},
};

const PREVIEW_TTL: Duration = Duration::from_secs(300);

struct Pending {
    token: String,
    created: Instant,
    plan: edit::DevconfEditPreview,
}

struct ApiState {
    app: SharedState,
    pending: Mutex<Option<Pending>>,
}
type Api = Arc<ApiState>;

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ProfileDraft {
    device: u32,
    module_id: String,
    module_version: String,
    module_sha256: String,
    /// Base64url (no padding) encoded module document bytes.
    document_b64: String,
}
impl ProfileDraft {
    fn normalized(&self) -> Result<edit::DevconfDraft, ApiError> {
        let document = URL_SAFE_NO_PAD.decode(&self.document_b64).map_err(|_| {
            ApiError::refused("devconfInvalid", "Profile document is not valid base64url")
        })?;
        Ok(edit::DevconfDraft {
            device: DeviceId(self.device),
            module_id: self.module_id.clone(),
            module_version: self.module_version.clone(),
            module_sha256: self.module_sha256.clone(),
            document,
        })
    }
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
enum Action {
    Set { draft: ProfileDraft },
    Remove { device: u32 },
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PreviewRequest {
    server_incarnation: String,
    project_incarnation: u64,
    snapshot_revision: u64,
    action: Action,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ApplyRequest {
    token: String,
    confirmed: bool,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CancelRequest {
    token: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProfileView {
    device: u32,
    module_id: String,
    module_version: String,
    module_sha256: String,
    document_bytes: usize,
    /// Lowercase hex SHA-256 of the stored document bytes: content identity, not length.
    document_sha256: String,
}
impl From<&knx_core::devconf::DeviceConfigProfile> for ProfileView {
    fn from(profile: &knx_core::devconf::DeviceConfigProfile) -> Self {
        Self {
            device: profile.device().0,
            module_id: profile.module_id().into(),
            module_version: profile.module_version().into(),
            module_sha256: profile.module_sha256().into(),
            document_bytes: profile.document().len(),
            document_sha256: format!("{:x}", Sha256::digest(profile.document())),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct View {
    profiles: Vec<ProfileView>,
    server_incarnation: String,
    project_incarnation: u64,
    snapshot_revision: u64,
    persistence: &'static str,
}

/// One device's stored document, bound to the snapshot it was read from.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DocumentView {
    #[serde(flatten)]
    profile: ProfileView,
    /// Base64url (no padding) of the exact stored bytes, never reformatted.
    document_b64: String,
    /// Why the stored bytes would not be admitted as a new document today (opaque
    /// historical or foreign bytes are preserved, not discarded); `None` if strict JSON.
    document_error: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DeviceView {
    device: u32,
    profile: Option<DocumentView>,
    server_incarnation: String,
    project_incarnation: u64,
    snapshot_revision: u64,
    persistence: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PreviewView {
    token: String,
    action: Action,
    previous: Option<ProfileView>,
    no_op: bool,
    expires_in_seconds: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ApplyView {
    changed: bool,
    native_generation: Option<i64>,
    snapshot_revision: u64,
    persistence: &'static str,
}

fn conflict() -> ApiError {
    ApiError::conflict(
        "devconfStale",
        "Profile preview no longer matches the open project; refresh and preview again",
    )
}
fn error(error: DevconfEditError) -> ApiError {
    match error {
        DevconfEditError::Conflict => conflict(),
        DevconfEditError::InvalidRevision => conflict(),
        DevconfEditError::Persistence(_) => ApiError::refused(
            "devconfPersistenceFailed",
            "Profile edit was not applied because native recovery persistence failed",
        ),
        DevconfEditError::Document(reason) => ApiError::refused(
            "devconfDocumentInvalid",
            format!("Profile document is not strict JSON: {reason}"),
        ),
        DevconfEditError::Profile(_) | DevconfEditError::Command(_) => ApiError::refused(
            "devconfInvalid",
            "Profile edit refused; check the device, module identity and document bytes",
        ),
    }
}
fn persistence(native: bool) -> &'static str {
    if native {
        "native-working-history"
    } else {
        "session-only"
    }
}
fn snapshot(state: &SharedState, project: &knx_core::Project) -> NativeSnapshot {
    NativeSnapshot {
        project: project.clone(),
        opaque: state.opaque.lock().expect("state mutex poisoned").clone(),
        manufacturer_refs: state
            .manufacturer_refs
            .lock()
            .expect("state mutex poisoned")
            .clone(),
    }
}
fn revision(state: &SharedState) -> DevconfRevision {
    DevconfRevision {
        project_incarnation: format!(
            "{}:{}",
            state.server_incarnation,
            state.project_incarnation.load(Ordering::Relaxed)
        ),
        generation: domain::current_project_revision(state),
    }
}

fn read_blocking(state: &SharedState) -> Result<Json<View>, ApiError> {
    let lock = state.project.lock().expect("state mutex poisoned");
    let project = lock
        .as_ref()
        .ok_or_else(|| ApiError::bad_request("No project open"))?;
    Ok(Json(View {
        profiles: project
            .devices
            .config_profiles()
            .map(ProfileView::from)
            .collect(),
        server_incarnation: state.server_incarnation.clone(),
        project_incarnation: state.project_incarnation.load(Ordering::Relaxed),
        snapshot_revision: domain::current_project_revision(state),
        persistence: persistence(state.store_path.known().is_some()),
    }))
}

fn read_device_blocking(state: &SharedState, device: u32) -> Result<Json<DeviceView>, ApiError> {
    let lock = state.project.lock().expect("state mutex poisoned");
    let project = lock
        .as_ref()
        .ok_or_else(|| ApiError::bad_request("No project open"))?;
    if project.devices.get(DeviceId(device)).is_none() {
        return Err(ApiError::with_kind(
            axum::http::StatusCode::NOT_FOUND,
            "devconfDeviceNotFound",
            "Device not found in the open project",
        ));
    }
    let profile = project
        .devices
        .config_profile(DeviceId(device))
        .map(|stored| DocumentView {
            profile: ProfileView::from(stored),
            document_b64: URL_SAFE_NO_PAD.encode(stored.document()),
            document_error: edit::check_document(stored.document()).err(),
        });
    Ok(Json(DeviceView {
        device,
        profile,
        server_incarnation: state.server_incarnation.clone(),
        project_incarnation: state.project_incarnation.load(Ordering::Relaxed),
        snapshot_revision: domain::current_project_revision(state),
        persistence: persistence(state.store_path.known().is_some()),
    }))
}

async fn read_device(
    State(api): State<Api>,
    Path(device): Path<u32>,
) -> Result<Json<DeviceView>, ApiError> {
    crate::routes::off_runtime(move || read_device_blocking(&api.app, device)).await?
}

async fn read(State(api): State<Api>) -> Result<Json<View>, ApiError> {
    crate::routes::off_runtime(move || read_blocking(&api.app)).await?
}

async fn preview(
    State(api): State<Api>,
    Json(request): Json<PreviewRequest>,
) -> Result<Json<PreviewView>, ApiError> {
    crate::routes::off_runtime(move || {
        let state = &api.app;
        let lock = state.project.lock().expect("state mutex poisoned");
        let project = lock
            .as_ref()
            .ok_or_else(|| ApiError::bad_request("No project open"))?;
        if request.server_incarnation != state.server_incarnation
            || request.project_incarnation != state.project_incarnation.load(Ordering::Relaxed)
            || request.snapshot_revision != domain::current_project_revision(state)
        {
            return Err(conflict());
        }
        let plan = match &request.action {
            Action::Set { draft } => edit::preview_devconf_edit(
                &snapshot(state, project),
                &revision(state),
                &draft.normalized()?,
            ),
            Action::Remove { device } => edit::preview_devconf_removal(
                &snapshot(state, project),
                &revision(state),
                DeviceId(*device),
            ),
        }
        .map_err(error)?;
        let previous = match &request.action {
            Action::Set { draft } => project
                .devices
                .config_profile(DeviceId(draft.device))
                .map(ProfileView::from),
            Action::Remove { device } => project
                .devices
                .config_profile(DeviceId(*device))
                .map(ProfileView::from),
        };
        let mut random = [0_u8; 24];
        getrandom::fill(&mut random)
            .map_err(|_| ApiError::internal("Unable to allocate profile preview identity"))?;
        let token = URL_SAFE_NO_PAD.encode(random);
        let response = PreviewView {
            token: token.clone(),
            action: request.action,
            previous,
            no_op: plan.is_no_op(),
            expires_in_seconds: PREVIEW_TTL.as_secs(),
        };
        *api.pending.lock().expect("preview mutex poisoned") = Some(Pending {
            token,
            created: Instant::now(),
            plan,
        });
        Ok(Json(response))
    })
    .await?
}

async fn apply(
    State(api): State<Api>,
    Json(request): Json<ApplyRequest>,
) -> Result<Json<ApplyView>, ApiError> {
    crate::routes::off_runtime(move || {
        if !request.confirmed {
            return Err(ApiError::refused(
                "devconfConfirmationRequired",
                "Confirm the displayed profile change before applying",
            ));
        }
        let state = &api.app;
        let mut lock = state.project.lock().expect("state mutex poisoned");
        let project = lock
            .as_mut()
            .ok_or_else(|| ApiError::bad_request("No project open"))?;
        let mut pending = api.pending.lock().expect("preview mutex poisoned");
        let plan = pending.as_ref().ok_or_else(conflict)?;
        if plan.token != request.token || plan.created.elapsed() >= PREVIEW_TTL {
            return Err(conflict());
        }
        let mut candidate = snapshot(state, project);
        let mut stack = state.command_stack.lock().expect("state mutex poisoned");
        let path = state.store_path.lock_unless_saving()?;
        let mut generation = state
            .history_generation
            .lock()
            .expect("state mutex poisoned");
        let target = path.as_deref().map(|path| edit::DevconfNativeTarget {
            path,
            history_generation: *generation,
        });
        let outcome = edit::apply_devconf_edit(
            &mut candidate,
            &mut stack,
            &revision(state),
            &plan.plan,
            target,
        )
        .map_err(error)?;
        if outcome.changed {
            *project = candidate.project;
            if let Some(next) = outcome.native_generation {
                *generation = next;
            }
            domain::next_project_revision(state);
        }
        *pending = None;
        Ok(Json(ApplyView {
            changed: outcome.changed,
            native_generation: outcome.native_generation,
            snapshot_revision: domain::current_project_revision(state),
            persistence: persistence(path.is_some()),
        }))
    })
    .await?
}

async fn cancel(
    State(api): State<Api>,
    Json(request): Json<CancelRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let mut pending = api.pending.lock().expect("preview mutex poisoned");
    let plan = pending.as_ref().ok_or_else(conflict)?;
    if plan.token != request.token {
        return Err(conflict());
    }
    *pending = None;
    Ok(Json(serde_json::json!({"cancelled":true})))
}

pub fn router(app: SharedState) -> Router<SharedState> {
    Router::new()
        .route("/api/project/device-config-profiles", get(read))
        .route(
            "/api/project/device-config-profiles/devices/{device}",
            get(read_device),
        )
        .route("/api/project/device-config-profiles/preview", post(preview))
        .route("/api/project/device-config-profiles/apply", post(apply))
        .route("/api/project/device-config-profiles/cancel", post(cancel))
        .layer(DefaultBodyLimit::max(2 * 1024 * 1024))
        .with_state(Arc::new(ApiState {
            app,
            pending: Mutex::new(None),
        }))
        .merge(validate_router())
}

/// Largest request body of the stateless validate route: including base64url members and JSON overhead.
const VALIDATE_BODY_LIMIT: usize = 3 * 1024 * 1024;

fn validate_router() -> Router<SharedState> {
    Router::new()
        .route("/api/devconf/validate", post(validate))
        .layer(DefaultBodyLimit::max(VALIDATE_BODY_LIMIT))
}

/// Stateless validation request; every member is base64url (no padding) of the raw file bytes.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ValidateRequest {
    module_b64: String,
    document_b64: String,
    #[serde(default)]
    directory_b64: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FindingView {
    class: &'static str,
    path: String,
    rule: Option<String>,
    message: String,
    /// Directory object number of a `resolved` row; `None` for every other class.
    index: Option<i64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SummaryView {
    invalid: usize,
    unresolved: usize,
    warnings: usize,
    resolved: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DirectoryIdentity {
    id: String,
    version: String,
    sha256: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ValidateView {
    valid: bool,
    module_id: String,
    module_version: String,
    /// Whether the module declares `requires_directory` (keys can only be resolved with one).
    requires_directory: bool,
    directory: Option<DirectoryIdentity>,
    summary: SummaryView,
    findings: Vec<FindingView>,
    /// Findings and resolved rows counted in `summary` but not listed.
    omitted: usize,
}

fn decode_capped(
    name: &'static str,
    value: &str,
    cap: usize,
    kind: &'static str,
) -> Result<Vec<u8>, ApiError> {
    if value.len() > cap.div_ceil(3) * 4 {
        return Err(ApiError::with_kind(
            axum::http::StatusCode::PAYLOAD_TOO_LARGE,
            "devconfTooLarge",
            format!("The {name} exceeds {cap} bytes"),
        ));
    }
    let bytes = URL_SAFE_NO_PAD
        .decode(value)
        .map_err(|_| ApiError::refused(kind, format!("The {name} is not valid base64url")))?;
    if bytes.len() > cap {
        return Err(ApiError::with_kind(
            axum::http::StatusCode::PAYLOAD_TOO_LARGE,
            "devconfTooLarge",
            format!("The {name} exceeds {cap} bytes"),
        ));
    }
    Ok(bytes)
}

/// Pure check of supplied bytes: no project, filesystem, bus or device is read or changed.
fn validate_blocking(request: ValidateRequest) -> Result<ValidateView, ApiError> {
    use knx_devconf::{Directory, Module, MAX_DOCUMENT_BYTES, MAX_FINDINGS, MAX_MODULE_BYTES};
    let module_bytes = decode_capped(
        "module",
        &request.module_b64,
        MAX_MODULE_BYTES,
        "devconfModuleInvalid",
    )?;
    let document = decode_capped(
        "document",
        &request.document_b64,
        MAX_DOCUMENT_BYTES,
        "devconfDocumentInvalid",
    )?;
    let directory_bytes = request
        .directory_b64
        .as_deref()
        .map(|value| {
            decode_capped(
                "directory",
                value,
                MAX_MODULE_BYTES,
                "devconfDirectoryInvalid",
            )
        })
        .transpose()?;
    let module = Module::load(&module_bytes)
        .map_err(|e| ApiError::refused("devconfModuleInvalid", e.to_string()))?;
    let directory = directory_bytes
        .as_deref()
        .map(Directory::load)
        .transpose()
        .map_err(|e| ApiError::refused("devconfDirectoryInvalid", e.to_string()))?;
    if let Some(dir) = &directory {
        match module.requires_directory() {
            None => {
                return Err(ApiError::refused(
                    "devconfDirectoryMismatch",
                    "The module declares no requires_directory; a directory does not apply",
                ))
            }
            Some(_) if !module.directory_identity_matches(dir) => {
                return Err(ApiError::refused(
                    "devconfDirectoryMismatch",
                    format!(
                        "The module requires another directory id than \"{}\"",
                        dir.id()
                    ),
                ))
            }
            Some(_) => {}
        }
    }
    let (validation, resolved) = module
        .validate_with_resolved(&document, directory.as_ref())
        .map_err(|e| ApiError::refused("devconfEngine", e.to_string()))?;
    let summary = validation.summary();
    let valid = validation.is_valid();
    // Keep diagnostic slots before spending the report budget on successful lookups.
    let listed_resolved = resolved
        .len()
        .min(MAX_FINDINGS.saturating_sub(validation.findings.len()));
    Ok(ValidateView {
        valid,
        module_id: module.id().to_owned(),
        module_version: module.version().to_owned(),
        requires_directory: module.requires_directory().is_some(),
        directory: directory.as_ref().map(|dir| DirectoryIdentity {
            id: dir.id().to_owned(),
            version: dir.version().to_owned(),
            sha256: dir.sha256().to_owned(),
        }),
        summary: SummaryView {
            invalid: summary.invalid,
            unresolved: summary.unresolved,
            warnings: summary.warnings,
            resolved: summary.resolved,
        },
        omitted: validation.omitted
            + validation.omitted_unresolved
            + validation.omitted_warnings
            + (summary.resolved - listed_resolved),
        findings: validation
            .findings
            .into_iter()
            .map(|f| FindingView {
                class: f.kind.class(),
                path: f.path,
                rule: f.rule,
                message: f.message,
                index: None,
            })
            .chain(
                resolved
                    .into_iter()
                    .take(listed_resolved)
                    .map(|row| FindingView {
                        class: "resolved",
                        path: row.path,
                        rule: None,
                        message: row.key,
                        index: Some(row.index),
                    }),
            )
            .collect(),
    })
}

async fn validate(Json(request): Json<ValidateRequest>) -> Result<Json<ValidateView>, ApiError> {
    crate::routes::off_runtime(move || validate_blocking(request).map(Json)).await?
}
