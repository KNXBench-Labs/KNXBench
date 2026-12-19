//! Explicit-TCP System-2 start and recover over the synthetic mounted fixture.
use super::*;
use std::sync::atomic::AtomicU64;

type Calls = Arc<Mutex<Vec<(knx_net::TunnelTransport, knx_net::TunnelAckWait)>>>;

const UNOPENED: fn() -> Value = || {
    json!({
        "requestedTransport": "tcp",
        "actualTransport": null,
        "assignedAddress": null,
        "skippedFramesBeforeDisconnect": null
    })
};

fn sampled(skipped: u64, assigned: &str) -> Value {
    json!({
        "requestedTransport": "tcp",
        "actualTransport": "tcp",
        "assignedAddress": assigned,
        "skippedFramesBeforeDisconnect": skipped
    })
}

fn binding_json(state: &crate::SharedState) -> Value {
    json!({
        "serverIncarnation": state.server_incarnation,
        "projectIncarnation": state.project_incarnation.load(Ordering::SeqCst),
        "revision": state.project_revision.load(Ordering::SeqCst),
    })
}

fn start_tcp_body(preview: &Value, binding: Value) -> Value {
    let mut body = start(preview);
    body.as_object_mut()
        .unwrap()
        .insert("binding".into(), binding);
    body
}

fn recover_tcp_body(operation_id: &str, phrases: &Value, binding: Option<Value>) -> Value {
    let mut body = json!({
        "operationId": operation_id,
        "gateway": GATEWAY,
        "recoveryConfirmation": phrases["recoveryPhrase"],
        "downloadConfirmation": phrases["downloadPhrase"],
        "releaseConfirmation": phrases["releasePhrase"],
    });
    if let Some(binding) = binding {
        body["binding"] = binding;
    }
    body
}

fn tcp_refusal() -> crate::BusSessionError {
    crate::BusSessionError::Transport(knx_net::BusError::Protocol(
        "synthetic TCP connect refusal".into(),
    ))
}

struct ObservedConnector {
    hardware: Arc<Hardware>,
    calls: Calls,
    skipped: Arc<AtomicU64>,
    disconnects: Arc<AtomicUsize>,
    refuse_tcp: bool,
}

impl ObservedConnector {
    fn open(
        &self,
        gateway: SocketAddrV4,
        transport: knx_net::TunnelTransport,
    ) -> Result<Box<dyn crate::BusTunnel>, crate::BusSessionError> {
        assert_eq!(gateway, GATEWAY.parse::<SocketAddrV4>().unwrap());
        if transport == knx_net::TunnelTransport::Tcp && self.refuse_tcp {
            return Err(tcp_refusal());
        }
        Ok(Box::new(ObservedTunnel {
            inner: Tunnel(self.hardware.clone()),
            transport,
            skipped: self.skipped.clone(),
            disconnects: self.disconnects.clone(),
        }))
    }
}

impl crate::GatewayConnector for ObservedConnector {
    #[allow(clippy::type_complexity)]
    fn connect_tunnel(
        &self,
        gateway: SocketAddrV4,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<Box<dyn crate::BusTunnel>, crate::BusSessionError>>
                + Send
                + '_,
        >,
    > {
        self.calls.lock().unwrap().push((
            knx_net::TunnelTransport::Udp,
            knx_net::TunnelAckWait::Standard,
        ));
        let opened = self.open(gateway, knx_net::TunnelTransport::Udp);
        Box::pin(async move { opened })
    }
    #[allow(clippy::type_complexity)]
    fn connect_tunnel_with_ack_wait(
        &self,
        gateway: SocketAddrV4,
        wait: knx_net::TunnelAckWait,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<Box<dyn crate::BusTunnel>, crate::BusSessionError>>
                + Send
                + '_,
        >,
    > {
        self.calls
            .lock()
            .unwrap()
            .push((knx_net::TunnelTransport::Udp, wait));
        let opened = self.open(gateway, knx_net::TunnelTransport::Udp);
        Box::pin(async move { opened })
    }
    #[allow(clippy::type_complexity)]
    fn connect_tunnel_with_transport(
        &self,
        gateway: SocketAddrV4,
        transport: knx_net::TunnelTransport,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<Box<dyn crate::BusTunnel>, crate::BusSessionError>>
                + Send
                + '_,
        >,
    > {
        self.calls
            .lock()
            .unwrap()
            .push((transport, knx_net::TunnelAckWait::Standard));
        let opened = self.open(gateway, transport);
        Box::pin(async move { opened })
    }
    #[allow(clippy::type_complexity)]
    fn connect_tunnel_recorded(
        &self,
        gateway: SocketAddrV4,
        wait: knx_net::TunnelAckWait,
        _tap: Option<knx_net::wire_tap::WireTap>,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<Box<dyn crate::BusTunnel>, crate::BusSessionError>>
                + Send
                + '_,
        >,
    > {
        self.calls
            .lock()
            .unwrap()
            .push((knx_net::TunnelTransport::Udp, wait));
        let opened = self.open(gateway, knx_net::TunnelTransport::Udp);
        Box::pin(async move { opened })
    }
    #[allow(clippy::type_complexity)]
    fn connect_tunnel_recorded_with_transport(
        &self,
        gateway: SocketAddrV4,
        wait: knx_net::TunnelAckWait,
        _tap: Option<knx_net::wire_tap::WireTap>,
        transport: knx_net::TunnelTransport,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<Box<dyn crate::BusTunnel>, crate::BusSessionError>>
                + Send
                + '_,
        >,
    > {
        self.calls.lock().unwrap().push((transport, wait));
        let opened = self.open(gateway, transport);
        Box::pin(async move { opened })
    }
    #[allow(clippy::type_complexity)]
    fn discover(
        &self,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<Vec<knx_net::DiscoveredGateway>, crate::BusSessionError>>
                + Send
                + '_,
        >,
    > {
        Box::pin(async { panic!("System-2 TCP fixture never discovers a gateway") })
    }
}

struct ObservedTunnel {
    inner: Tunnel,
    transport: knx_net::TunnelTransport,
    skipped: Arc<AtomicU64>,
    disconnects: Arc<AtomicUsize>,
}

impl crate::BusTunnel for ObservedTunnel {
    fn diagnostics_are_simulated(&self) -> bool {
        crate::BusTunnel::diagnostics_are_simulated(&self.inner)
    }
    fn transport(&self) -> knx_net::TunnelTransport {
        self.transport
    }
    fn skipped_frames(&self) -> u64 {
        self.skipped.load(Ordering::SeqCst)
    }
    fn assigned_address(&self) -> IndividualAddress {
        crate::BusTunnel::assigned_address(&self.inner)
    }
    fn subscribe(&self) -> broadcast::Receiver<TunnelEvent> {
        crate::BusTunnel::subscribe(&self.inner)
    }
    fn send(
        &self,
        destination: Destination,
        service: ApplicationService,
    ) -> Pin<Box<dyn Future<Output = Result<(), crate::BusSessionError>> + Send + '_>> {
        crate::BusTunnel::send(&self.inner, destination, service)
    }
    fn send_frame(
        &self,
        destination: Destination,
        transport: Tpci,
        service: ApplicationService,
    ) -> Pin<Box<dyn Future<Output = Result<(), BusError>> + Send + '_>> {
        crate::BusTunnel::send_frame(&self.inner, destination, transport, service)
    }
    fn disconnect(
        self: Box<Self>,
    ) -> Pin<Box<dyn Future<Output = Result<(), crate::BusSessionError>> + Send>> {
        Box::pin(async move {
            let Self {
                inner, disconnects, ..
            } = *self;
            let result = crate::BusTunnel::disconnect(Box::new(inner)).await;
            disconnects.fetch_add(1, Ordering::SeqCst);
            result
        })
    }
}

struct Fixture {
    _dir: tempfile::TempDir,
    hardware: Arc<Hardware>,
    state: crate::SharedState,
    router: Router,
    preview: Value,
    calls: Calls,
    skipped: Arc<AtomicU64>,
    disconnects: Arc<AtomicUsize>,
}

async fn fixture(refuse_tcp: bool) -> Fixture {
    let f::Inputs {
        dir,
        conn,
        project,
        profile,
        package: _,
    } = f::inputs(20, false);
    drop(conn);
    let data = dir.path();
    let products = data.join("caption-products.sqlite");
    let mut project = project;
    let device = project.devices.get_mut(f::DEVICE).unwrap();
    device.address = Some(TARGET.parse().unwrap());
    device.commissioning.medium_config_loaded = true;
    let hardware = Arc::new(Hardware {
        device: old_device(),
        paused: AtomicBool::new(true),
        reached: Notify::new(),
        release: Notify::new(),
    });
    let calls: Calls = Default::default();
    let skipped = Arc::new(AtomicU64::new(0));
    let disconnects = Arc::new(AtomicUsize::new(0));
    let mut state = state_for(data, products, project, &hardware);
    Arc::get_mut(&mut state).unwrap().connector = Box::new(ObservedConnector {
        hardware: hardware.clone(),
        calls: calls.clone(),
        skipped: skipped.clone(),
        disconnects: disconnects.clone(),
        refuse_tcp,
    });
    let router = crate::app(state.clone(), None);
    let preview = preview(&state, &router, &profile, false).await;
    Fixture {
        _dir: dir,
        hardware,
        state,
        router,
        preview,
        calls,
        skipped,
        disconnects,
    }
}

fn assigned_address(f: &Fixture) -> String {
    knx_net::management::ManagementTransport::assigned_address(f.hardware.device.as_ref())
        .to_string()
}

async fn finish_worker(f: &Fixture, outcome: &str) -> Value {
    tokio::time::timeout(Duration::from_secs(120), async {
        while !f
            .state
            .device_system2
            .inner
            .lock()
            .unwrap()
            .current
            .as_ref()
            .and_then(|record| record.task.as_ref())
            .is_some_and(tokio::task::JoinHandle::is_finished)
        {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("actual System-2 worker must finish");
    f.state.device_system2.join_finished().await;
    let status = http(&f.router, "/api/device-system2/status", None, 200).await;
    assert_eq!(status["state"], outcome, "{status}");
    assert_eq!(status["schemaVersion"], 6, "{status}");
    status
}

async fn interrupted_operation(f: &Fixture, tcp: bool) -> Value {
    let path = if tcp {
        "/api/device-system2/start/tcp"
    } else {
        "/api/device-system2/start"
    };
    let body = if tcp {
        start_tcp_body(&f.preview, binding_json(&f.state))
    } else {
        start(&f.preview)
    };
    let accepted = http(&f.router, path, Some(body), 200).await;
    let id = accepted["operationId"].as_str().unwrap().to_owned();
    tokio::time::timeout(Duration::from_secs(60), f.hardware.reached.notified())
        .await
        .expect("worker must reach its first data write");
    http(
        &f.router,
        "/api/device-system2/cancel",
        Some(json!({ "operationId": id })),
        200,
    )
    .await;
    f.hardware.release.notify_one();
    let cancelled = finish_worker(f, "cancelled").await;
    assert_eq!(cancelled["backupAvailable"], true, "{cancelled}");
    assert!(cancelled["recoveryPhrase"].is_string(), "{cancelled}");
    cancelled
}

#[tokio::test]
async fn strict_tcp_routes_refuse_bad_binding_and_unknown_fields_before_any_connect() {
    let f = fixture(false).await;
    let valid_binding = binding_json(&f.state);
    let valid_start = start_tcp_body(&f.preview, valid_binding.clone());
    let phrases = json!({
        "recoveryPhrase": "recovery phrase",
        "downloadPhrase": "download phrase",
        "releasePhrase": "release phrase",
    });
    let valid_recover = recover_tcp_body(
        "ffffffffffffffffffffffffffffffff",
        &phrases,
        Some(valid_binding.clone()),
    );
    let mut stale_server = valid_binding.clone();
    stale_server["serverIncarnation"] = json!("foreign-server");
    let mut wrong_project = valid_binding.clone();
    wrong_project["projectIncarnation"] =
        json!(valid_binding["projectIncarnation"].as_u64().unwrap() + 1);
    let mut stale_revision = valid_binding.clone();
    stale_revision["revision"] = json!(valid_binding["revision"].as_u64().unwrap() + 1);

    for (path, template) in [
        ("/api/device-system2/start/tcp", &valid_start),
        ("/api/device-system2/recover/tcp", &valid_recover),
    ] {
        let mut missing = template.clone();
        missing.as_object_mut().unwrap().remove("binding");
        let answer = http(&f.router, path, Some(missing), 400).await;
        assert_eq!(answer["error"], "system2InvalidRequest", "{answer}");
        assert!(answer.get("connection").is_none(), "{answer}");

        for binding in [
            stale_server.clone(),
            wrong_project.clone(),
            stale_revision.clone(),
        ] {
            let mut bad = template.clone();
            bad["binding"] = binding;
            let answer = http(&f.router, path, Some(bad), 409).await;
            assert_eq!(answer["kind"], "system2ContextChanged", "{answer}");
            assert_eq!(
                answer["error"], "the project changed since this review; prepare again",
                "{answer}"
            );
            assert!(answer.get("connection").is_none(), "{answer}");
        }

        let mut unknown = template.clone();
        unknown["transport"] = json!("tcp");
        let answer = http(&f.router, path, Some(unknown), 400).await;
        assert_eq!(answer["error"], "system2InvalidRequest", "{answer}");
        assert!(answer.get("connection").is_none(), "{answer}");

        let mut nested = template.clone();
        nested["binding"]["extra"] = json!(1);
        let answer = http(&f.router, path, Some(nested), 400).await;
        assert_eq!(answer["error"], "system2InvalidRequest", "{answer}");
        assert!(answer.get("connection").is_none(), "{answer}");
    }
    assert!(f.calls.lock().unwrap().is_empty(), "no connect attempt");
    assert!(f
        .state
        .device_system2
        .inner
        .lock()
        .unwrap()
        .current
        .is_none());
}

#[tokio::test]
async fn stop_admission_refuses_tcp_start_and_recover_before_any_connect() {
    let f = fixture(false).await;
    let binding = binding_json(&f.state);
    let start_body = start_tcp_body(&f.preview, binding.clone());
    let phrases = json!({
        "recoveryPhrase": "recovery phrase",
        "downloadPhrase": "download phrase",
        "releasePhrase": "release phrase",
    });
    let recover_body =
        recover_tcp_body("ffffffffffffffffffffffffffffffff", &phrases, Some(binding));
    f.state.stop_admission.close();
    for (path, body) in [
        ("/api/device-system2/start/tcp", start_body),
        ("/api/device-system2/recover/tcp", recover_body),
    ] {
        let answer = http(&f.router, path, Some(body), 503).await;
        assert_eq!(answer["kind"], "serverStopping", "{answer}");
        assert!(answer.get("connection").is_none(), "{answer}");
    }
    assert!(f.calls.lock().unwrap().is_empty(), "no connect attempt");
}

#[tokio::test]
async fn tcp_start_opens_tcp_only_and_publishes_connection_facts_at_connect_and_disconnect() {
    let f = fixture(false).await;
    let body = start_tcp_body(&f.preview, binding_json(&f.state));
    let accepted = http(&f.router, "/api/device-system2/start/tcp", Some(body), 200).await;
    assert_eq!(accepted["schemaVersion"], 6, "{accepted}");
    assert_eq!(accepted["state"], "running", "{accepted}");
    assert_eq!(accepted["connection"], UNOPENED(), "{accepted}");
    let assigned = assigned_address(&f);
    tokio::time::timeout(Duration::from_secs(60), f.hardware.reached.notified())
        .await
        .expect("worker must reach its first data write");
    let running = http(&f.router, "/api/device-system2/status", None, 200).await;
    assert_eq!(running["schemaVersion"], 6, "{running}");
    assert_eq!(running["connection"], sampled(0, &assigned), "{running}");
    assert_eq!(
        *f.calls.lock().unwrap(),
        [(
            knx_net::TunnelTransport::Tcp,
            knx_net::TunnelAckWait::Standard
        )],
        "TCP only, standard wait, no UDP attempt"
    );
    f.skipped.store(3, Ordering::SeqCst);
    f.hardware.release.notify_one();
    let finished = finish_worker(&f, "finished").await;
    assert_eq!(finished["connection"], sampled(3, &assigned), "{finished}");
    assert_eq!(f.disconnects.load(Ordering::SeqCst), 1);
    assert_eq!(
        *f.calls.lock().unwrap(),
        [(
            knx_net::TunnelTransport::Tcp,
            knx_net::TunnelAckWait::Standard
        )],
        "exactly one TCP connect"
    );
    assert!(f.state.recordings.wait_until_idle(Duration::from_secs(10)));
    let recordings = f.state.recordings.list().unwrap();
    assert_eq!(recordings.len(), 1, "{recordings:?}");
    let text = String::from_utf8(f.state.recordings.read(&recordings[0].id).unwrap()).unwrap();
    let lines: Vec<Value> = text
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(lines[0]["settings"]["requestedTransport"], "tcp");
    let notes: Vec<&Value> = lines
        .iter()
        .filter(|line| line["type"] == "note" && line["name"] == "connection")
        .collect();
    assert_eq!(notes.len(), 2, "{notes:?}");
    assert_eq!(notes[0]["data"], sampled(0, &assigned));
    assert_eq!(notes[1]["data"], sampled(3, &assigned));
}

#[tokio::test]
async fn tcp_start_connect_failure_keeps_unopened_facts_and_system2_connect_failed() {
    let f = fixture(true).await;
    let body = start_tcp_body(&f.preview, binding_json(&f.state));
    let accepted = http(&f.router, "/api/device-system2/start/tcp", Some(body), 200).await;
    assert_eq!(accepted["schemaVersion"], 6, "{accepted}");
    assert_eq!(accepted["connection"], UNOPENED(), "{accepted}");
    let failed = finish_worker(&f, "failed").await;
    assert_eq!(failed["refusal"], "system2ConnectFailed", "{failed}");
    assert_eq!(failed["connection"], UNOPENED(), "{failed}");
    assert_eq!(failed["mutationMayHaveStarted"], false, "{failed}");
    assert_eq!(f.disconnects.load(Ordering::SeqCst), 0);
    assert_eq!(
        *f.calls.lock().unwrap(),
        [(
            knx_net::TunnelTransport::Tcp,
            knx_net::TunnelAckWait::Standard
        )],
        "TCP attempted once, never UDP"
    );
    assert!(f.state.recordings.wait_until_idle(Duration::from_secs(10)));
    let recordings = f.state.recordings.list().unwrap();
    assert_eq!(recordings.len(), 1, "{recordings:?}");
    let text = String::from_utf8(f.state.recordings.read(&recordings[0].id).unwrap()).unwrap();
    let lines: Vec<Value> = text
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(lines[0]["settings"]["requestedTransport"], "tcp");
    assert!(!lines
        .iter()
        .any(|line| line["type"] == "note" && line["name"] == "connection"));
}

#[tokio::test]
async fn legacy_udp_start_and_status_stay_udp_with_null_connection_v6() {
    let f = fixture(false).await;
    let accepted = http(
        &f.router,
        "/api/device-system2/start",
        Some(start(&f.preview)),
        200,
    )
    .await;
    assert_eq!(accepted["schemaVersion"], 6, "{accepted}");
    assert_eq!(accepted["state"], "running", "{accepted}");
    assert_eq!(accepted["connection"], Value::Null, "{accepted}");
    tokio::time::timeout(Duration::from_secs(60), f.hardware.reached.notified())
        .await
        .expect("worker must reach its first data write");
    let running = http(&f.router, "/api/device-system2/status", None, 200).await;
    assert_eq!(running["schemaVersion"], 6, "{running}");
    assert_eq!(running["connection"], Value::Null, "{running}");
    f.hardware.release.notify_one();
    let finished = finish_worker(&f, "finished").await;
    assert_eq!(finished["connection"], Value::Null, "{finished}");
    assert_eq!(
        *f.calls.lock().unwrap(),
        [(
            knx_net::TunnelTransport::Udp,
            knx_net::TunnelAckWait::Patient
        )],
        "legacy UDP path stays patient and never uses TCP"
    );
    assert!(f.state.recordings.wait_until_idle(Duration::from_secs(10)));
    let recordings = f.state.recordings.list().unwrap();
    assert_eq!(recordings.len(), 1, "{recordings:?}");
    let text = String::from_utf8(f.state.recordings.read(&recordings[0].id).unwrap()).unwrap();
    let lines: Vec<Value> = text
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert!(
        lines[0]["settings"].get("requestedTransport").is_none(),
        "legacy UDP recording header stays byte-shaped"
    );
    assert!(!lines
        .iter()
        .any(|line| line["type"] == "note" && line["name"] == "connection"));
}

#[tokio::test]
async fn legacy_udp_recover_stays_udp_with_null_connection_v6() {
    let f = fixture(false).await;
    let cancelled = interrupted_operation(&f, false).await;
    let id = cancelled["operationId"].as_str().unwrap();
    let accepted = http(
        &f.router,
        "/api/device-system2/recover",
        Some(recover_tcp_body(id, &cancelled, None)),
        200,
    )
    .await;
    assert_eq!(accepted["schemaVersion"], 6, "{accepted}");
    assert_eq!(accepted["state"], "restoring", "{accepted}");
    assert_eq!(accepted["connection"], Value::Null, "{accepted}");
    let restored = finish_worker(&f, "restored").await;
    assert_eq!(restored["connection"], Value::Null, "{restored}");
    assert_eq!(
        *f.calls.lock().unwrap(),
        [
            (
                knx_net::TunnelTransport::Udp,
                knx_net::TunnelAckWait::Patient
            ),
            (
                knx_net::TunnelTransport::Udp,
                knx_net::TunnelAckWait::Patient
            ),
        ],
        "legacy recovery is UDP and patient, never TCP"
    );
    assert_eq!(f.disconnects.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn tcp_recover_opens_tcp_only_and_publishes_connection_facts_at_connect_and_disconnect() {
    let f = fixture(false).await;
    let cancelled = interrupted_operation(&f, true).await;
    let id = cancelled["operationId"].as_str().unwrap().to_owned();
    assert_eq!(
        *f.calls.lock().unwrap(),
        [(
            knx_net::TunnelTransport::Tcp,
            knx_net::TunnelAckWait::Standard
        )]
    );
    f.skipped.store(0, Ordering::SeqCst);
    f.hardware.paused.store(true, Ordering::SeqCst);
    let body = recover_tcp_body(&id, &cancelled, Some(binding_json(&f.state)));
    let accepted = http(
        &f.router,
        "/api/device-system2/recover/tcp",
        Some(body),
        200,
    )
    .await;
    assert_eq!(accepted["schemaVersion"], 6, "{accepted}");
    assert_eq!(accepted["state"], "restoring", "{accepted}");
    assert_eq!(accepted["connection"], UNOPENED(), "{accepted}");
    let assigned = assigned_address(&f);
    tokio::time::timeout(Duration::from_secs(60), f.hardware.reached.notified())
        .await
        .expect("recovery worker must reach its first data write");
    let restoring = http(&f.router, "/api/device-system2/status", None, 200).await;
    assert_eq!(
        restoring["connection"],
        sampled(0, &assigned),
        "{restoring}"
    );
    assert_eq!(
        *f.calls.lock().unwrap(),
        [
            (
                knx_net::TunnelTransport::Tcp,
                knx_net::TunnelAckWait::Standard
            ),
            (
                knx_net::TunnelTransport::Tcp,
                knx_net::TunnelAckWait::Standard
            ),
        ],
        "download and recovery both used TCP only"
    );
    f.skipped.store(7, Ordering::SeqCst);
    f.hardware.release.notify_one();
    let restored = finish_worker(&f, "restored").await;
    assert_eq!(restored["connection"], sampled(7, &assigned), "{restored}");
    assert_eq!(f.disconnects.load(Ordering::SeqCst), 2);
    assert_eq!(
        *f.calls.lock().unwrap(),
        [
            (
                knx_net::TunnelTransport::Tcp,
                knx_net::TunnelAckWait::Standard
            ),
            (
                knx_net::TunnelTransport::Tcp,
                knx_net::TunnelAckWait::Standard
            ),
        ],
        "exactly two TCP connects, never UDP"
    );
}
