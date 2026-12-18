//! `/api/device-compare`: what a download would change on a device, read only.
//!
//! The same plan `/api/device-download/plan` shows (the open project, the
//! product database, an optional CP §3.9.2.4 partial selection), then
//! `knx_net`'s `compare_with_plan`: a read-only management session that
//! reads exactly the regions the plan would write and the load states of
//! the machines it touches. It is `knx device compare` over HTTP.
//!
//! It cannot write: the session has no authorisation, the request has no
//! phrase and no key field, and no access key is sent. A device that
//! protects its memory against reading at the free level refuses, and the
//! error says so; no key is ever guessed.
//!
//! It holds the gateway's one tunnel while it reads, so it takes the same
//! locks as `serial_address_routes::find`: the address programming by
//! `try_lock`, then the monitor, then the scan, after checking that no
//! download is starting or running. It never waits on the download's lock,
//! and it holds nothing a download start holds while that start waits, so
//! no wait can form a cycle (ADR-0045 §4).

use std::net::SocketAddrV4;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

use axum::extract::{DefaultBodyLimit, Extension, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

use knx_core::commissioning::partial_memory_download::PartialDownloadParts;
use knx_net::commissioning::memory_download::{CompareError, ReadBackError};
use knx_net::SessionError;

use crate::device_download::TunnelTransport;
use crate::device_download_routes::{parse_target, PartialDto};
use knx_app::operation_recording::{OperationKind, OperationStart};
use knx_net::TunnelAckWait;

use crate::errors::ApiError;
use crate::SharedState;

mod adoption;
mod read;

pub fn device_compare_routes() -> Router<SharedState> {
    Router::new()
        .route("/api/device-compare", post(compare))
        .route("/api/device-compare/tcp", post(compare_tcp))
        .route("/api/device-compare/preview", post(adoption::preview))
        .route("/api/device-compare/apply", post(adoption::apply))
        .layer(DefaultBodyLimit::max(16 * 1024))
        .layer(Extension(Arc::new(Mutex::new(
            adoption::Retained::default(),
        ))))
        .layer(axum::middleware::map_response(
            |mut response: Response| async move {
                response
                    .headers_mut()
                    .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
                response
            },
        ))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CompareRequest {
    address: String,
    gateway: String,
    #[serde(default)]
    partial: Option<PartialDto>,
    #[serde(default)]
    binding: Option<ComparisonBinding>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ComparisonBinding {
    server_incarnation: String,
    project_incarnation: u64,
    device_id: u32,
    comparison_revision: u64,
}

fn binding_at(
    state: &SharedState,
    target: knx_core::IndividualAddress,
) -> Option<ComparisonBinding> {
    let guard = state.project.lock().expect("state mutex poisoned");
    let project = guard.as_ref()?;
    let device = knx_app::programming_state::sole_device_at(project, target)?;
    let stack = state.command_stack.lock().expect("state mutex poisoned");
    Some(ComparisonBinding {
        server_incarnation: state.server_incarnation.clone(),
        project_incarnation: state.project_incarnation.load(Ordering::Relaxed),
        device_id: device.0,
        comparison_revision: stack.comparison_revision(device),
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DecodedDto {
    index: usize,
    /// Presentation hint only; App validates the entire selection again.
    adoptable: bool,
    kind: &'static str,
    label: String,
    address: u32,
    project: Option<String>,
    device: Option<String>,
    reason: Option<String>,
}

fn decoded(rows: &[knx_productdb::image_comparison::ComparisonRow]) -> Vec<DecodedDto> {
    rows.iter()
        .enumerate()
        .map(|(index, row)| DecodedDto {
            index,
            adoptable: knx_app::comparison_adoption::adoption_hint(row),
            kind: row.kind,
            label: row.label.clone(),
            address: row.address,
            project: row.project.clone(),
            device: row.device.clone(),
            reason: row.reason.clone(),
        })
        .collect()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LoadStateDto {
    machine: String,
    state: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ChangeDto {
    /// The first address of the run.
    address: u16,
    /// The segment the run lies in, when the image names one.
    segment: Option<String>,
    /// What the device holds there now.
    device: Vec<u8>,
    /// What a download would write there.
    project: Vec<u8>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CompareResponse {
    address: String,
    device_name: String,
    program_id: String,
    /// Always `false`: this route reads only. Stated, not implied.
    written: bool,
    /// `true` when this compared a CP §3.9.2.4 partial download.
    partial: bool,
    mask: u16,
    manufacturer: u16,
    load_states: Vec<LoadStateDto>,
    /// Octets read, every one a download would write.
    octets: usize,
    /// Octets a download would change.
    differing_octets: usize,
    /// `true` when the device holds every octet a download would write.
    same: bool,
    changes: Vec<ChangeDto>,
    #[serde(flatten)]
    binding: ComparisonBinding,
    /// Content changed during the read: do not present an old plan as current.
    outdated: bool,
    decoded: Vec<DecodedDto>,
    observation_token: Option<String>,
    observation_expires_in_seconds: Option<u64>,
}

// The sibling requires a binding; the legacy request shape remains unchanged.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct TcpCompareRequest {
    address: String,
    gateway: String,
    #[serde(default)]
    partial: Option<PartialDto>,
    binding: ComparisonBinding,
}

/// Transport facts of one explicit-TCP run; also the device-diagnostics `connection` view.
/// `pub` because the download session exposes them on its public accessor.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComparisonConnection {
    requested_transport: &'static str,
    actual_transport: Option<String>,
    assigned_address: Option<String>,
    skipped_frames_before_disconnect: Option<u64>,
}

impl ComparisonConnection {
    /// Sampled from the real handle; call before disconnecting it.
    pub(crate) fn sampled(
        requested: knx_net::TunnelTransport,
        tunnel: &dyn crate::bus::BusTunnel,
    ) -> Self {
        Self {
            requested_transport: requested.as_str(),
            actual_transport: Some(tunnel.transport().as_str().to_owned()),
            assigned_address: Some(tunnel.assigned_address().to_string()),
            skipped_frames_before_disconnect: Some(tunnel.skipped_frames()),
        }
    }

    /// No tunnel existed: every fact is unavailable, not zero.
    pub(crate) fn unopened() -> Self {
        Self {
            requested_transport: "tcp",
            actual_transport: None,
            assigned_address: None,
            skipped_frames_before_disconnect: None,
        }
    }
}

// Keep the error vocabulary/status, adding route-specific evidence only on TCP.
async fn tcp_error(error: ApiError, connection: ComparisonConnection) -> Response {
    let response = error.into_response();
    let (parts, body) = response.into_parts();
    let annotated = async {
        let bytes = axum::body::to_bytes(body, 16 * 1024).await.ok()?;
        let mut body: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
        body["connection"] = serde_json::to_value(connection).ok()?;
        Some(body)
    }
    .await;
    match annotated {
        Some(body) => (parts, Json(body)).into_response(),
        // An unreadable error body must not panic the route; report it as an internal error.
        None => ApiError::internal("comparison error body could not carry connection facts")
            .into_response(),
    }
}

async fn compare_tcp(
    State(state): State<SharedState>,
    Extension(sessions): Extension<adoption::Sessions>,
    headers: HeaderMap,
    Json(body): Json<TcpCompareRequest>,
) -> Response {
    let body = CompareRequest {
        address: body.address,
        gateway: body.gateway,
        partial: body.partial,
        binding: Some(body.binding),
    };
    match compare_with_transport(
        state,
        sessions,
        headers,
        body,
        knx_net::TunnelTransport::Tcp,
    )
    .await
    {
        Ok(response) => response,
        Err(error) => tcp_error(error, ComparisonConnection::unopened()).await,
    }
}

async fn compare(
    State(state): State<SharedState>,
    Extension(sessions): Extension<adoption::Sessions>,
    headers: HeaderMap,
    Json(body): Json<CompareRequest>,
) -> Result<Response, ApiError> {
    compare_with_transport(
        state,
        sessions,
        headers,
        body,
        knx_net::TunnelTransport::Udp,
    )
    .await
}

async fn compare_with_transport(
    state: SharedState,
    sessions: adoption::Sessions,
    headers: HeaderMap,
    body: CompareRequest,
    transport: knx_net::TunnelTransport,
) -> Result<Response, ApiError> {
    // Goal A3: no new tunnel once a stop has begun (KL-163).
    state.stop_admission.admit()?;
    let gateway: SocketAddrV4 = body
        .gateway
        .parse()
        .map_err(|_| ApiError::bad_request("gateway is not a host:port IPv4 address"))?;
    let target = parse_target(&body.address)?;
    let partial = body.partial.map(PartialDownloadParts::from);
    let expected = body.binding;
    // Project waits run off the runtime workers (#36); bus I/O stays here.
    let prepared = {
        let state = Arc::clone(&state);
        crate::routes::off_runtime(move || {
            read::Read::prepare(&state, target, partial, expected.as_ref())
        })
        .await??
    };
    let binding = prepared.binding.clone();
    let device_name = prepared.name.clone();
    let (browser, cookie) = adoption::browser(&headers)?;

    let Ok(programming) = state.address_programming.try_lock() else {
        return Err(crate::tunnel_holder::gateway_busy(
            crate::tunnel_holder::TunnelHolder::Connecting {
                session: "managementOperation",
            },
            "the gateway is in use by an individual-address programming",
        ));
    };
    if let Some(holder) = crate::tunnel_holder::download_holder(&state) {
        return Err(crate::tunnel_holder::gateway_busy(
            holder,
            "a download to a device is running: the gateway serves one tunnel",
        ));
    }
    if let Some(holder) = programming
        .as_ref()
        .and_then(crate::tunnel_holder::programming_holder_of)
    {
        return Err(crate::tunnel_holder::gateway_busy(
            holder,
            "an individual-address programming is running: the gateway serves one tunnel",
        ));
    }
    let monitor = state.bus_session.lock().await;
    if let Some(existing) = monitor.as_ref() {
        return Err(crate::tunnel_holder::gateway_busy(
            crate::tunnel_holder::monitor_holder_of(existing),
            "stop the bus monitor first: the gateway serves one tunnel",
        ));
    }
    let scan = state.line_scan_session.lock().await;
    if let Some(holder) = scan.as_ref().and_then(crate::tunnel_holder::scan_holder_of) {
        return Err(crate::tunnel_holder::gateway_busy(
            holder,
            "a line scan is running: the gateway serves one tunnel",
        ));
    }

    // The reservations above stay with this request while it waits.
    let (prepared, current) = {
        let state = Arc::clone(&state);
        crate::routes::off_runtime(move || {
            let current = prepared.is_current(&state);
            (prepared, current)
        })
        .await?
    };
    if !current {
        return Err(read::stale());
    }
    // Register only after validation and gateway-conflict checks. A dropped
    // request leaves `unknown`, never a fabricated successful comparison.
    let activity = state
        .one_shot_activity
        .start("deviceCompare", Some(target.to_string()));
    let recorder = crate::operation_recordings::start(
        &state,
        OperationStart::new(OperationKind::Compare)
            .target(serde_json::json!({ "individualAddress": target.to_string() }))
            .gateway(gateway)
            .settings(crate::operation_recordings::tunnel_settings_with_transport(
                TunnelAckWait::Standard,
                &state.device_download_timing,
                transport,
            )),
    );
    let tunnel = match crate::operation_recordings::connect_with_transport(
        &state,
        gateway,
        TunnelAckWait::Standard,
        &recorder,
        transport,
    )
    .await
    {
        Ok(tunnel) => tunnel,
        Err(e) => {
            crate::operation_recordings::finish_error(&recorder, &e, serde_json::Value::Null);
            activity.finish("failed");
            return Err(crate::tunnel_holder::gateway_connect_failed(gateway, &e));
        }
    };
    let compared = prepared
        .observe(
            &TunnelTransport(tunnel.as_ref()),
            state.device_download_timing,
        )
        .await;
    // Sample while the real handle still exists, independently of optional recording.
    let connection = ComparisonConnection::sampled(transport, tunnel.as_ref());
    recorder.note(
        "connection",
        serde_json::to_value(&connection).unwrap_or_default(),
    );
    let _ = tunnel.disconnect().await;
    if let Err(error) = &compared {
        crate::operation_recordings::finish_failed(
            &recorder,
            format!("{error:?}"),
            serde_json::Value::Null,
        );
    }
    activity.finish(if compared.is_ok() {
        "finished"
    } else {
        "failed"
    });
    drop(scan);
    drop(monitor);
    drop(programming);
    let observed = match compared {
        Ok(observed) => observed,
        Err(error) if transport == knx_net::TunnelTransport::Tcp => {
            return Ok(tcp_error(error, connection).await)
        }
        Err(error) => return Err(error),
    };
    // One blocking job from here on: the project waits leave the runtime, and a
    // client that goes away cannot cut recording from retention (#36).
    let response = {
        let state = Arc::clone(&state);
        crate::routes::off_runtime(move || -> Result<CompareResponse, ApiError> {
            let outdated = !observed.is_current(&state, target, &binding);
            let decoded = decoded(observed.rows());
            let segments = &observed.image().segments;
            let compared = observed.comparison();
            let changes = compared
                .changes
                .iter()
                .map(|change| ChangeDto {
                    address: change.address,
                    segment: segments
                        .iter()
                        .find(|segment| {
                            let start = segment.address;
                            let end = start + segment.octets.len() as u32;
                            (start..end).contains(&u32::from(change.address))
                        })
                        .map(|segment| segment.id.clone()),
                    device: change.device.clone(),
                    project: change.planned.clone(),
                })
                .collect();
            let mut response = CompareResponse {
                address: target.to_string(),
                device_name,
                program_id: observed.program_id().to_owned(),
                written: false,
                partial: matches!(&observed, read::Observation::Partial { .. }),
                mask: compared.held.mask.0,
                manufacturer: compared.held.manufacturer,
                load_states: compared
                    .held
                    .load_states
                    .iter()
                    .map(|(machine, state)| LoadStateDto {
                        machine: machine.to_string(),
                        state: state.to_string(),
                    })
                    .collect(),
                octets: compared.held.octets(),
                differing_octets: compared.differing_octets(),
                same: compared.is_same(),
                changes,
                binding,
                outdated,
                decoded,
                observation_token: None,
                observation_expires_in_seconds: None,
            };
            // Every compared octet, device and project side, for the recording.
            recorder.note(
                "comparison",
                serde_json::to_value(&response).unwrap_or_default(),
            );
            recorder.finish(knx_app::operation_recording::RecordedOutcome::succeeded(
                serde_json::json!({ "same": response.same, "differingOctets": response.differing_octets }),
            ));
            // Retain only genuine full reads, under current project ownership. A late
            // result cannot evict the new project's evidence or acquire a fresh token.
            if let read::Observation::Full(observation) = observed {
                let project = state.project.lock().expect("state mutex poisoned");
                let stack = state.command_stack.lock().expect("state mutex poisoned");
                if project
                    .as_ref()
                    .is_some_and(|p| observation.is_current(p, &stack, &adoption::scope(&state)))
                {
                    response.observation_token = Some(
                        sessions
                            .lock()
                            .expect("comparison mutex poisoned")
                            .observe(browser, *observation)?,
                    );
                    response.observation_expires_in_seconds = Some(600);
                } else {
                    response.outdated = true;
                }
            }
            Ok(response)
        })
        .await
    };
    let response = match response.and_then(|result| result) {
        Ok(response) => response,
        Err(error) if transport == knx_net::TunnelTransport::Tcp => {
            return Ok(tcp_error(error, connection).await)
        }
        Err(error) => return Err(error),
    };
    let mut response = if transport == knx_net::TunnelTransport::Tcp {
        #[derive(Serialize)]
        struct TcpResponse {
            #[serde(flatten)]
            comparison: CompareResponse,
            connection: ComparisonConnection,
        }
        Json(TcpResponse {
            comparison: response,
            connection,
        })
        .into_response()
    } else {
        Json(response).into_response()
    };
    if let Some(cookie) = cookie {
        response.headers_mut().insert(header::SET_COOKIE, cookie);
    }
    Ok(response)
}

fn compare_error(error: CompareError) -> ApiError {
    let kind = match &error {
        CompareError::ApplicationMismatch { .. } => "deviceCompareWrongApplication",
        CompareError::Session(
            SessionError::NoAnswer { .. } | SessionError::ConnectionReleased { .. },
        )
        | CompareError::Read(ReadBackError::Session(
            SessionError::NoAnswer { .. } | SessionError::ConnectionReleased { .. },
        )) => "deviceCompareNoAnswer",
        _ => "deviceCompareNotComparable",
    };
    ApiError::with_kind(StatusCode::BAD_GATEWAY, kind, error.to_string())
}
