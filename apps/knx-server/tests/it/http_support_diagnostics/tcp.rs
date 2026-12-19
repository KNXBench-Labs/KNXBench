//! Explicit-TCP support diagnose over the strict sibling route, with a real loopback TCP peer.

use super::*;
use crate::http_device_compare::link_adoption::tcp::peer;
use knx_net::{TunnelAckWait, TunnelTransport};
use std::time::Duration;

const DIAGNOSE_TCP: &str = "/api/support/diagnose/tcp";
const UNOPENED: fn() -> Value = || {
    json!({"requestedTransport":"tcp","actualTransport":null,
        "assignedAddress":null,"skippedFramesBeforeDisconnect":null})
};

type Selections = Arc<std::sync::Mutex<Vec<TunnelTransport>>>;

/// Refuses every connect after recording which transport the route selected.
struct Selected(Selections);
impl GatewayConnector for Selected {
    fn connect_tunnel(
        &self,
        _: SocketAddrV4,
    ) -> Pin<Box<dyn Future<Output = Result<Box<dyn BusTunnel>, BusSessionError>> + Send + '_>>
    {
        // The unchanged legacy route connects through the plain (UDP) seam.
        self.0.lock().unwrap().push(TunnelTransport::Udp);
        Box::pin(async {
            Err(BusSessionError::Transport(BusError::Protocol(
                "synthetic connect refusal".into(),
            )))
        })
    }
    fn connect_tunnel_recorded_with_transport(
        &self,
        _: SocketAddrV4,
        _: TunnelAckWait,
        _: Option<knx_net::wire_tap::WireTap>,
        transport: TunnelTransport,
    ) -> Pin<Box<dyn Future<Output = Result<Box<dyn BusTunnel>, BusSessionError>> + Send + '_>>
    {
        self.0.lock().unwrap().push(transport);
        Box::pin(async {
            Err(BusSessionError::Transport(BusError::Protocol(
                "synthetic connect refusal".into(),
            )))
        })
    }
    fn discover(
        &self,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<DiscoveredGateway>, BusSessionError>> + Send + '_>>
    {
        panic!("no discovery")
    }
}

struct Tcp {
    _dir: tempfile::TempDir,
    state: Arc<knx_server::AppState>,
    app: axum::Router,
    device: Arc<SimulatedDevice>,
}

fn tcp_harness(connector: Box<dyn GatewayConnector>) -> Tcp {
    let dir = tempfile::tempdir().unwrap();
    let device = Arc::new(SimulatedDevice::with_config_at(
        "1.1.67".parse().unwrap(),
        SimulatorConfig {
            mask_version: 0x0025,
            ..Default::default()
        },
    ));
    device.preset_property(0, 12, &[0, 1]);
    device.preset_property(0, 78, &[0, 1, 0, 0, 0, 0x5b]);
    let state = Arc::new(knx_server::AppState {
        connector,
        ..knx_server::AppState::new(dir.path().into())
    });
    let mut p = Project::new(Language("en".into()));
    p.devices.insert(DeviceInstance {
        id: DeviceId(7),
        source: SourceRef {
            path: "PRIVATE_PATH".into(),
            ets_id: "PRIVATE_SOURCE".into(),
        },
        name: "CUSTOMER_SECRET".into(),
        description: Some("PRIVATE_DESCRIPTION".into()),
        address: Some("1.1.67".parse().unwrap()),
        product_ref: "PRIVATE_PRODUCT".into(),
        program_ref: "PRIVATE_PROGRAM".into(),
        commissioning: Default::default(),
        visibility_calculated: true,
        com_objects: vec![],
        binary_data: vec![],
    });
    *state.project.lock().unwrap() = Some(p);
    let app = knx_server::app(state.clone(), None);
    Tcp {
        _dir: dir,
        state,
        app,
        device,
    }
}

fn binding_of(state: &knx_server::AppState) -> Value {
    json!({
        "serverIncarnation": state.server_incarnation,
        "projectIncarnation": state.project_incarnation.load(Ordering::SeqCst),
        "revision": state.project_revision.load(Ordering::SeqCst),
    })
}

fn binding(h: &Tcp) -> Value {
    binding_of(&h.state)
}

async fn preview_with(h: &Tcp, input: Value) -> Value {
    let (status, p) = send(
        &h.app,
        "/api/support/preview",
        json!({"deviceId": 7, "context": binding(h), "input": input}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{p}");
    p
}

async fn preview(h: &Tcp) -> Value {
    preview_with(h, json!({"mask": 37})).await
}

fn tcp_body(h: &Tcp, token: &Value, gateway: &str) -> Value {
    json!({"token": token, "gateway": gateway, "consent": true, "binding": binding(h)})
}

async fn refusal(h: &Tcp, body: Value, status: StatusCode, error: &str) -> Value {
    let (actual, answer) = send(&h.app, DIAGNOSE_TCP, body).await;
    assert_eq!(actual, status, "{error}: {answer}");
    assert_eq!(answer["error"], error, "{answer}");
    assert_eq!(answer["connection"], UNOPENED(), "{answer}");
    answer
}

async fn legacy_preview(h: &Harness) -> Value {
    let (status, p) = send(
        &h.app,
        "/api/support/preview",
        json!({"deviceId": 7, "context": context(&h.state), "input": {"mask": 37}}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{p}");
    p
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn strict_tcp_diagnose_reads_over_one_tcp_tunnel_and_reports_connection_facts() {
    let h = tcp_harness(Box::new(knx_server::RealConnector::default()));
    let p = preview(&h).await;
    let device = h.device.clone();
    let (gateway, worker, trap) = peer::gateway(250, move |p| {
        p.simulate(&device, false, |_| false);
    });
    let (status, answer) = send(
        &h.app,
        DIAGNOSE_TCP,
        tcp_body(&h, &p["token"], &gateway.to_string()),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    worker.join().unwrap();
    peer::no_retry(&trap);
    assert_eq!(
        answer["connection"],
        json!({"requestedTransport":"tcp","actualTransport":"tcp",
            "assignedAddress":"1.1.250","skippedFramesBeforeDisconnect":0}),
        "{answer}"
    );
    // The legacy Preview keys are intact; `connection` is the only addition.
    let mut keys: Vec<_> = answer.as_object().unwrap().keys().cloned().collect();
    keys.sort();
    assert_eq!(
        keys,
        [
            "connection",
            "deadlineSeconds",
            "digest",
            "localAddress",
            "mask",
            "profile",
            "reads",
            "report",
            "summary",
            "token"
        ]
    );
    assert_eq!(answer["token"], p["token"]);
    assert_eq!(answer["localAddress"], "1.1.67");
    assert_eq!(answer["mask"], 37);
    assert_eq!(answer["deadlineSeconds"], 30);
    let live: Vec<_> = answer["report"]["facts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| f["field"] == "hardwareType" && f["origin"] == "live")
        .collect();
    assert_eq!(live.len(), 1, "{answer}");
    assert_eq!(live[0]["value"], "00010000005B");
    // The TCP recording carries the requested transport and the sampled connection note.
    assert!(h.state.recordings.wait_until_idle(Duration::from_secs(10)));
    let recordings = h.state.recordings.list().unwrap();
    assert_eq!(recordings.len(), 1, "{recordings:?}");
    let text = String::from_utf8(h.state.recordings.read(&recordings[0].id).unwrap()).unwrap();
    let lines: Vec<Value> = text
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(
        lines[0]["settings"]["requestedTransport"], "tcp",
        "{}",
        lines[0]
    );
    let noted = lines
        .iter()
        .find(|line| line["name"] == "connection")
        .unwrap_or_else(|| panic!("no connection note in {text}"));
    assert_eq!(
        noted["data"],
        json!({"requestedTransport":"tcp","actualTransport":"tcp",
            "assignedAddress":"1.1.250","skippedFramesBeforeDisconnect":0}),
        "{noted}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn tcp_diagnose_error_after_the_tunnel_opened_carries_the_sampled_facts() {
    let h = tcp_harness(Box::new(knx_server::RealConnector::default()));
    // The preview expects mask 0x0012 while the device answers 0x0025.
    let p = preview_with(&h, json!({"mask": 18})).await;
    assert_eq!(p["mask"], 18, "{p}");
    let device = h.device.clone();
    let (gateway, worker, trap) = peer::gateway(250, move |p| {
        p.simulate(&device, false, |_| false);
    });
    let (status, answer) = send(
        &h.app,
        DIAGNOSE_TCP,
        tcp_body(&h, &p["token"], &gateway.to_string()),
    )
    .await;
    worker.join().unwrap();
    peer::no_retry(&trap);
    assert_eq!(status, StatusCode::CONFLICT, "{answer}");
    assert_eq!(
        answer,
        json!({"error":"support-live-identity-mismatch","connection":{
            "requestedTransport":"tcp","actualTransport":"tcp",
            "assignedAddress":"1.1.250","skippedFramesBeforeDisconnect":0}}),
        "{answer}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn refused_tcp_connect_answers_502_unopened_without_udp_attempt_and_legacy_stays_udp() {
    let selections: Selections = Default::default();
    let h = tcp_harness(Box::new(Selected(selections.clone())));
    let p = preview(&h).await;
    let (status, answer) = send(
        &h.app,
        DIAGNOSE_TCP,
        tcp_body(&h, &p["token"], "192.0.2.10:3671"),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_GATEWAY, "{answer}");
    assert_eq!(
        answer,
        json!({"error":"support-gateway-unavailable","connection":{
            "requestedTransport":"tcp","actualTransport":null,
            "assignedAddress":null,"skippedFramesBeforeDisconnect":null}}),
        "{answer}"
    );
    assert_eq!(*selections.lock().unwrap(), [TunnelTransport::Tcp]);
    assert!(h.device.seen().is_empty(), "no frame may reach the device");

    let (status, legacy) = send(
        &h.app,
        "/api/support/diagnose",
        json!({"token": p["token"], "gateway": "192.0.2.10:3671", "consent": true}),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_GATEWAY, "{legacy}");
    assert_eq!(legacy, json!({"error":"support-gateway-unavailable"}));
    assert!(
        legacy.get("connection").is_none(),
        "legacy error body unchanged: {legacy}"
    );
    assert_eq!(
        *selections.lock().unwrap(),
        [TunnelTransport::Tcp, TunnelTransport::Udp]
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn strict_refusals_carry_unopened_facts_and_keep_the_validation_order() {
    let selections: Selections = Default::default();
    let h = tcp_harness(Box::new(Selected(selections.clone())));
    let p = preview(&h).await;
    let valid = tcp_body(&h, &p["token"], "192.0.2.10:3671");

    // Unknown fields and a missing binding are rejected by the extractor before the handler.
    for body in [
        {
            let mut b = valid.clone();
            b["transport"] = json!("tcp");
            b
        },
        {
            let mut b = valid.clone();
            b["binding"]["extra"] = json!(1);
            b
        },
        {
            let mut b = valid.clone();
            b.as_object_mut().unwrap().remove("binding");
            b
        },
    ] {
        let (status, answer) = send(&h.app, DIAGNOSE_TCP, body).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{answer}");
    }

    // Each binding field is checked; a stale or foreign binding is refused before
    // consent, snapshot and gateway parsing.
    for (field, value) in [
        ("serverIncarnation", json!("someone-else")),
        ("projectIncarnation", json!(999)),
        ("revision", json!(999)),
    ] {
        let mut ordered = valid.clone();
        ordered["binding"][field] = value;
        ordered["consent"] = json!(false);
        ordered["token"] = json!("no-such-token");
        ordered["gateway"] = json!("not a gateway");
        refusal(&h, ordered, StatusCode::CONFLICT, "support-context-changed").await;
    }
    let mut no_consent = valid.clone();
    no_consent["consent"] = json!(false);
    refusal(
        &h,
        no_consent,
        StatusCode::BAD_REQUEST,
        "support-live-consent-required",
    )
    .await;

    let mut bad_gateway = valid.clone();
    bad_gateway["gateway"] = json!("not a gateway");
    refusal(
        &h,
        bad_gateway,
        StatusCode::BAD_REQUEST,
        "support-invalid-gateway",
    )
    .await;

    // fresh(): the project target changed under the same binding.
    {
        let mut project = h.state.project.lock().unwrap();
        project
            .as_mut()
            .unwrap()
            .devices
            .get_mut(DeviceId(7))
            .unwrap()
            .address = Some("1.1.68".parse().unwrap());
    }
    refusal(
        &h,
        valid.clone(),
        StatusCode::CONFLICT,
        "support-context-changed-preview-again",
    )
    .await;
    {
        let mut project = h.state.project.lock().unwrap();
        project
            .as_mut()
            .unwrap()
            .devices
            .get_mut(DeviceId(7))
            .unwrap()
            .address = Some("1.1.67".parse().unwrap());
    }

    let reservation = h.state.address_programming.lock().await;
    refusal(
        &h,
        valid.clone(),
        StatusCode::CONFLICT,
        "support-gateway-busy",
    )
    .await;
    drop(reservation);

    // A newer preview replaces the slot; the old token is refused before fresh().
    let newer = preview(&h).await;
    refusal(
        &h,
        valid.clone(),
        StatusCode::CONFLICT,
        "support-preview-replaced",
    )
    .await;

    // Stop admission runs first, even with a stale binding, no consent and a bad gateway.
    h.state.stop_admission.close();
    let mut stopping = tcp_body(&h, &newer["token"], "not a gateway");
    stopping["consent"] = json!(false);
    stopping["binding"]["revision"] = json!(999);
    let answer = refusal(
        &h,
        stopping,
        StatusCode::SERVICE_UNAVAILABLE,
        "the server is stopping; nothing was started and nothing was sent",
    )
    .await;
    assert_eq!(answer["kind"], "serverStopping", "{answer}");
    assert_eq!(answer.as_object().unwrap().len(), 3, "{answer}");

    assert!(
        selections.lock().unwrap().is_empty(),
        "refusals open no tunnel"
    );
    assert!(h.device.seen().is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn udp_only_connector_never_satisfies_tcp_and_legacy_answers_and_recording_stay_unchanged() {
    let h = harness("1.1.67");
    let p = legacy_preview(&h).await;
    let (status, refused) = send(
        &h.app,
        DIAGNOSE_TCP,
        json!({"token": p["token"], "gateway": "192.0.2.10:3671", "consent": true,
            "binding": binding_of(&h.state)}),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_GATEWAY, "{refused}");
    assert_eq!(
        refused,
        json!({"error":"support-gateway-unavailable","connection":{
            "requestedTransport":"tcp","actualTransport":null,
            "assignedAddress":null,"skippedFramesBeforeDisconnect":null}}),
        "{refused}"
    );
    assert_eq!(
        h.calls.load(Ordering::SeqCst),
        0,
        "a connector that would answer UDP must not satisfy the TCP route"
    );
    assert!(h.device.seen().is_empty());

    let legacy = harness("1.1.67");
    let p = legacy_preview(&legacy).await;
    let (status, answer) = send(
        &legacy.app,
        "/api/support/diagnose",
        json!({"token": p["token"], "gateway": "192.0.2.10:3671", "consent": true}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let mut keys: Vec<_> = answer.as_object().unwrap().keys().cloned().collect();
    keys.sort();
    assert_eq!(
        keys,
        [
            "deadlineSeconds",
            "digest",
            "localAddress",
            "mask",
            "profile",
            "reads",
            "report",
            "summary",
            "token"
        ],
        "legacy success response must not gain any key: {answer}"
    );
    assert_eq!(legacy.calls.load(Ordering::SeqCst), 1);
    // The legacy recording has no requested transport and no connection note.
    assert!(legacy
        .state
        .recordings
        .wait_until_idle(Duration::from_secs(10)));
    let recordings = legacy.state.recordings.list().unwrap();
    assert_eq!(recordings.len(), 1, "{recordings:?}");
    let text = String::from_utf8(legacy.state.recordings.read(&recordings[0].id).unwrap()).unwrap();
    let lines: Vec<Value> = text
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert!(
        lines[0]["settings"].get("requestedTransport").is_none(),
        "{}",
        lines[0]
    );
    assert!(
        lines.iter().all(|line| line["name"] != "connection"),
        "{text}"
    );
    assert!(!text.contains("\"actualTransport\""));
    assert!(!text.contains("\"assignedAddress\""));
}
