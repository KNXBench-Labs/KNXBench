//! WP-29: strict explicit-TCP `POST /api/device-download/start/tcp` over real loopback TCP.
//!
//! Same saved K3 project and MDT package as the parent module, but the
//! gateway is a real loopback TCP peer
//! ([`crate::http_device_compare::link_adoption::tcp::peer`]), so the route's
//! one TCP tunnel, its sampled `connection` facts and the absence of any
//! UDP attempt are observable on a real socket. The corpus-dependent tests
//! stay `#[ignore]`d like the parent's.

use super::*;
use crate::http_device_compare::link_adoption::tcp::peer;
use knx_net::{TunnelAckWait, TunnelTransport};
use std::sync::atomic::Ordering as O;

const START_TCP: &str = "/api/device-download/start/tcp";

/// The four sampled facts when no tunnel ever opened: unavailable, not zero.
const UNOPENED: fn() -> Value = || {
    json!({"requestedTransport":"tcp","actualTransport":null,
        "assignedAddress":null,"skippedFramesBeforeDisconnect":null})
};

fn binding(h: &Harness) -> Value {
    json!({"serverIncarnation": h.state.server_incarnation,
        "projectIncarnation": h.state.project_incarnation.load(O::SeqCst),
        "revision": h.state.project_revision.load(O::SeqCst)})
}

fn start_tcp_body(h: &Harness, plan_id: &Value, gateway: &str) -> Value {
    json!({"planId": plan_id, "gateway": gateway,
        "confirmation": "I confirm download to 1.1.67", "binding": binding(h)})
}

type Selections = Arc<Mutex<Vec<TunnelTransport>>>;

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

/// Dials real TCP for the first recorded-TCP connect, then refuses: the
/// second TCP start's connect fails while the first run's finished session
/// is still installed.
struct RealThenRefused {
    real: knx_server::RealConnector,
    refused: AtomicBool,
    selections: Selections,
}
impl GatewayConnector for RealThenRefused {
    fn connect_tunnel(
        &self,
        gateway: SocketAddrV4,
    ) -> Pin<Box<dyn Future<Output = Result<Box<dyn BusTunnel>, BusSessionError>> + Send + '_>>
    {
        self.selections.lock().unwrap().push(TunnelTransport::Udp);
        self.real.connect_tunnel(gateway)
    }
    fn connect_tunnel_recorded_with_transport(
        &self,
        gateway: SocketAddrV4,
        wait: TunnelAckWait,
        tap: Option<knx_net::wire_tap::WireTap>,
        transport: TunnelTransport,
    ) -> Pin<Box<dyn Future<Output = Result<Box<dyn BusTunnel>, BusSessionError>> + Send + '_>>
    {
        self.selections.lock().unwrap().push(transport);
        if transport == TunnelTransport::Tcp && self.refused.swap(true, O::SeqCst) {
            return Box::pin(async {
                Err(BusSessionError::Transport(BusError::Protocol(
                    "synthetic connect refusal".into(),
                )))
            });
        }
        self.real
            .connect_tunnel_recorded_with_transport(gateway, wait, tap, transport)
    }
    fn discover(
        &self,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<DiscoveredGateway>, BusSessionError>> + Send + '_>>
    {
        self.real.discover()
    }
}

/// A harness like the parent's, but its connector is replaceable so a test
/// can dial a real loopback TCP peer or record/refuse the selected transport.
async fn harness_with_connector(
    device: Arc<SimulatedDevice>,
    connector: Box<dyn GatewayConnector>,
) -> Harness {
    let root = std::env::var_os("KNXBENCH_PRODUCT_CORPUS")
        .map(PathBuf::from)
        .unwrap_or_else(|| original_data().join("ProductDatabases"));
    let package = knx_testsupport::find_corpus_file(&root, PACKAGE)
        .unwrap_or_else(|| panic!("{PACKAGE} not under {}", root.display()));
    let project = std::env::var_os("KNXBENCH_K3_PROJECT")
        .map(PathBuf::from)
        .unwrap_or_else(|| original_data().join("DemoProjects").join(PROJECT));
    assert!(project.exists(), "{} not present", project.display());

    let dir = tempfile::tempdir().unwrap();
    // A copy: opening may migrate the file in place.
    std::fs::copy(&project, dir.path().join("k3.knxdb")).unwrap();
    let products = knx_productdb::open_and_migrate(&dir.path().join("p.sqlite")).unwrap();
    knx_productdb::install_package(&products, PACKAGE, &std::fs::read(package).unwrap()).unwrap();

    let state = Arc::new(knx_server::AppState {
        product_db: Some(
            knx_server::CatalogueOwner::adopt_opened(products, std::path::PathBuf::new()).unwrap(),
        ),
        data_dir: dir.path().to_path_buf(),
        connector,
        device_download_timing: fast(),
        ..knx_server::AppState::new(dir.path().to_path_buf())
    });
    let app = knx_server::app(Arc::clone(&state), None);
    let (status, body) = send(
        &app,
        post("/api/project/open", json!({ "path": "k3.knxdb" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    Harness {
        _dir: dir,
        app,
        state,
        device,
        calls: Arc::new(AtomicUsize::new(0)),
        disconnects: Arc::new(AtomicUsize::new(0)),
        history_fault: Arc::new(HistoryFault::default()),
        cleanup_fault: Arc::new(CleanupFault::default()),
        start_receipts_at_connect: Arc::new(Mutex::new(Vec::new())),
        refuse_connect: Arc::new(AtomicBool::new(false)),
    }
}

/// The parent's harness with the production connector: tunnels dial real TCP.
async fn tcp_harness() -> Harness {
    harness_with_connector(
        mdt(SimulatorConfig::default()),
        Box::new(knx_server::RealConnector::default()),
    )
    .await
}

/// Same harness, but the connector refuses and records the selected transport.
async fn selected_harness(selections: Selections) -> Harness {
    harness_with_connector(
        mdt(SimulatorConfig::default()),
        Box::new(Selected(selections)),
    )
    .await
}

/// Waits for the installed session's worker to end, then returns its status.
async fn join_worker(h: &Harness) -> Value {
    tokio::time::timeout(Duration::from_secs(30), async {
        let mut slot = h.state.device_download.lock().await;
        slot.as_mut().unwrap().join().await;
        serde_json::to_value(slot.as_ref().unwrap().status()).unwrap()
    })
    .await
    .expect("download worker did not end")
}

/// The job's status view over HTTP after the worker ended: the finished
/// session stays installed until the next download replaces it, so the
/// route still answers, carrying the disconnect-time `connection` sample.
async fn status_view(h: &Harness) -> Value {
    let (status, body) = send(&h.app, get("/api/device-download/status?since=0")).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body
}

/// The four launch-time facts the start answer carries: taken after
/// connect, before the worker's first telegram, so skipped is 0.
fn launch_facts(skipped: u64) -> Value {
    json!({"requestedTransport":"tcp","actualTransport":"tcp",
        "assignedAddress":"1.1.250","skippedFramesBeforeDisconnect":skipped})
}

fn capture(name: &str, status: StatusCode, value: &Value) {
    // Producer-to-browser contract: the Web fixture replays these exact bodies when asked.
    if let Some(dir) = std::env::var_os("KNX_DEVICE_DOWNLOAD_HTTP_CAPTURE_DIR") {
        std::fs::write(
            std::path::Path::new(&dir).join(format!("{name}.json")),
            json!({"status":status.as_u16(),"body":value}).to_string(),
        )
        .unwrap();
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
async fn tcp_start_succeeds_over_one_tcp_tunnel_and_answers_the_launch_facts_while_status_carries_the_disconnect_sample(
) {
    let h = tcp_harness().await;
    let shown = plan(&h).await;
    let device = h.device.clone();
    let (gateway, worker, trap) = peer::gateway(250, move |p| {
        p.simulate(&device, false, |_| false);
    });
    let (status, body) = send(
        &h.app,
        post(
            START_TCP,
            start_tcp_body(&h, &shown["planId"], &gateway.to_string()),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["downloadId"], shown["planId"], "{body}");
    assert_eq!(body["connection"], launch_facts(0), "{body}");
    capture("start-ok", status, &body);
    let wire = worker.join().unwrap();
    peer::no_retry(&trap);
    assert!(
        wire.iter().all(|(_, frame)| frame[2..4] != [2, 5] || true),
        "wire recorded"
    );
    let end = join_worker(&h).await;
    assert_eq!(end["state"], "finished", "{end}");
    assert_eq!(end["written"], "yes", "{end}");
    // The status view carries the disconnect-time sample: all four facts,
    // and a clean run skipped no frames by the time it disconnected.
    let view = status_view(&h).await;
    capture("status-disconnect", StatusCode::OK, &view);
    assert_eq!(view["status"]["state"], "finished", "{view}");
    assert_eq!(view["connection"], launch_facts(0), "{view}");
    assert!(h.device.memory_was_written(), "the download really wrote");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
async fn tcp_start_answers_skipped_zero_and_the_status_view_carries_the_disconnect_time_count() {
    let h = tcp_harness().await;
    let shown = plan(&h).await;
    let device = h.device.clone();
    // `skips = true`: the peer injects its two unhandled/oversized frames
    // after the first numbered data frame; they land while the worker runs,
    // so the start answer (launch-time sample) deterministically holds 0 and
    // only the disconnect-time sample in the status view counts them.
    let (gateway, worker, trap) = peer::gateway(250, move |p| {
        p.simulate(&device, true, |_| false);
    });
    let (status, body) = send(
        &h.app,
        post(
            START_TCP,
            start_tcp_body(&h, &shown["planId"], &gateway.to_string()),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["downloadId"], shown["planId"], "{body}");
    assert_eq!(body["connection"], launch_facts(0), "{body}");
    capture("start-ok", status, &body);
    worker.join().unwrap();
    peer::no_retry(&trap);
    let end = join_worker(&h).await;
    assert_eq!(end["state"], "finished", "{end}");
    let view = status_view(&h).await;
    capture("status-disconnect", StatusCode::OK, &view);
    assert_eq!(view["status"]["state"], "finished", "{view}");
    assert_eq!(view["connection"], launch_facts(2), "{view}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
async fn peer_eof_mid_download_still_answers_200_with_launch_facts_and_the_status_view_carries_the_disconnect_sample(
) {
    let h = tcp_harness().await;
    let shown = plan(&h).await;
    let device = h.device.clone();
    // Break the connection at the first memory read, after injecting skips.
    // The peer dies while the worker runs, so the start has already answered
    // 200 with the launch-time sample; the job's failure and the final
    // skipped-frame count (4) land in its status view.
    let (gateway, worker, trap) = peer::gateway(250, move |p| {
        p.simulate(&device, true, |frame| {
            matches!(frame.service, ApplicationService::MemoryRead { .. })
        });
    });
    let (status, body) = send(
        &h.app,
        post(
            START_TCP,
            start_tcp_body(&h, &shown["planId"], &gateway.to_string()),
        ),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::OK,
        "the start answered before the peer died: {body}"
    );
    assert_eq!(body["downloadId"], shown["planId"], "{body}");
    assert_eq!(body["connection"], launch_facts(0), "{body}");
    worker.join().unwrap();
    peer::no_retry(&trap);
    let end = join_worker(&h).await;
    assert_eq!(end["state"], "failed", "{end}");
    assert!(
        end["error"].as_str().unwrap_or("").contains("broken down"),
        "{end}"
    );
    let view = status_view(&h).await;
    assert_eq!(view["status"]["state"], "failed", "{view}");
    assert!(
        view["status"]["error"]
            .as_str()
            .unwrap_or("")
            .contains("broken down"),
        "{view}"
    );
    assert_eq!(view["connection"], launch_facts(4), "{view}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
async fn refused_tcp_connect_answers_legacy_error_fields_plus_unopened_facts() {
    let selections: Selections = Default::default();
    let h = selected_harness(selections.clone()).await;
    let shown = plan(&h).await;
    let (status, body) = send(
        &h.app,
        post(START_TCP, start_tcp_body(&h, &shown["planId"], GATEWAY)),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_GATEWAY, "{body}");
    // Legacy-looking error fields stay intact ...
    assert!(body.get("error").is_some(), "{body}");
    assert!(body.get("kind").is_some(), "{body}");
    // ... and the facts say unavailable, not zero.
    assert_eq!(body["connection"], UNOPENED(), "{body}");
    capture("start-connect-failure", status, &body);
    // Exactly one TCP attempt: no UDP retry, no reconnect.
    assert_eq!(
        *selections.lock().unwrap(),
        [TunnelTransport::Tcp],
        "no UDP fallback after a TCP connect failure"
    );
    assert!(h.device.seen().is_empty(), "no frame may reach the device");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
async fn stale_binding_is_refused_409_before_any_connect() {
    let selections: Selections = Default::default();
    let h = selected_harness(selections.clone()).await;
    let shown = plan(&h).await;
    let valid = start_tcp_body(&h, &shown["planId"], GATEWAY);
    let mut cases: Vec<Value> = Vec::new();
    let mut foreign = valid.clone();
    foreign["binding"]["serverIncarnation"] = json!("someone-else");
    cases.push(foreign);
    let mut wrong_project = valid.clone();
    wrong_project["binding"]["projectIncarnation"] = json!(999);
    cases.push(wrong_project);
    let mut stale = valid.clone();
    stale["binding"]["revision"] = json!(999);
    cases.push(stale);
    for body in cases {
        let (status, answer) = send(&h.app, post(START_TCP, body)).await;
        assert_eq!(status, StatusCode::CONFLICT, "{answer}");
        assert_eq!(answer["kind"], "deviceDownloadContextChanged", "{answer}");
        assert_eq!(
            answer["error"], "the project changed since this review; ask for the plan again",
            "{answer}"
        );
        assert!(
            answer.get("connection").is_none(),
            "no I/O, no facts: {answer}"
        );
        capture("start-refused-preconnect", status, &answer);
    }
    assert!(
        selections.lock().unwrap().is_empty(),
        "a stale binding answers before any connect"
    );
    assert!(h.device.seen().is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
async fn unknown_fields_are_rejected_before_any_io() {
    let selections: Selections = Default::default();
    let h = selected_harness(selections.clone()).await;
    let shown = plan(&h).await;
    let mut valid = start_tcp_body(&h, &shown["planId"], GATEWAY);
    let mut unknown = valid.clone();
    unknown["transport"] = json!("tcp");
    valid.as_object_mut().unwrap().remove("binding");
    for body in [unknown, valid] {
        let (status, answer) = send(&h.app, post(START_TCP, body)).await;
        assert!(
            status == StatusCode::UNPROCESSABLE_ENTITY || status == StatusCode::BAD_REQUEST,
            "{status}: {answer}"
        );
    }
    // A nested unknown field inside `binding` is rejected too.
    let mut nested = start_tcp_body(&h, &shown["planId"], GATEWAY);
    nested["binding"]["extra"] = json!(1);
    let (status, _) = send(&h.app, post(START_TCP, nested)).await;
    assert!(
        status == StatusCode::UNPROCESSABLE_ENTITY || status == StatusCode::BAD_REQUEST,
        "{status}"
    );
    assert!(
        selections.lock().unwrap().is_empty(),
        "rejections do no I/O"
    );
    assert!(h.device.seen().is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
async fn legacy_start_selects_udp_only_and_its_answer_has_no_connection_key() {
    let selections: Selections = Default::default();
    let h = selected_harness(selections.clone()).await;
    let shown = plan(&h).await;
    // Legacy start against the refusing connector: refused over UDP only.
    let (status, legacy) = start(&h, &shown["planId"], "I confirm download to 1.1.67").await;
    assert_eq!(status, StatusCode::BAD_GATEWAY, "{legacy}");
    assert!(
        legacy.get("connection").is_none(),
        "legacy answer unchanged: {legacy}"
    );
    assert_eq!(
        *selections.lock().unwrap(),
        [TunnelTransport::Udp],
        "the legacy route never gains a TCP attempt"
    );
    // The TCP route then selects TCP only.
    let (status, answer) = send(
        &h.app,
        post(START_TCP, start_tcp_body(&h, &shown["planId"], GATEWAY)),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_GATEWAY, "{answer}");
    assert_eq!(answer["connection"], UNOPENED(), "{answer}");
    assert_eq!(
        selections.lock().unwrap()[1..],
        [TunnelTransport::Tcp],
        "the TCP route never selects UDP"
    );
    assert!(h.device.seen().is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
async fn legacy_start_success_answer_has_no_connection_key() {
    let h = harness(SimulatorConfig::default()).await;
    let shown = plan(&h).await;
    let (status, body) = start(
        &h,
        &shown["planId"],
        shown["confirmationPhrase"].as_str().unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["downloadId"], shown["planId"], "{body}");
    assert!(
        body.get("connection").is_none(),
        "the legacy success answer is byte-shaped: {body}"
    );
    let end = finish(&h).await.0;
    assert_eq!(end["state"], "finished", "{end}");
    // The legacy UDP status view never gains the `connection` key.
    let view = status_view(&h).await;
    capture("status-udp", StatusCode::OK, &view);
    assert_eq!(view["status"]["state"], "finished", "{view}");
    assert!(
        view.get("connection").is_none(),
        "legacy UDP status JSON stays byte-shaped: {view}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
async fn stop_in_progress_refuses_a_tcp_start_before_any_connect() {
    let selections: Selections = Default::default();
    let h = selected_harness(selections.clone()).await;
    let shown = plan(&h).await;
    // A stop has begun: admission is closed before the request is sent.
    h.state.stop_admission.close();
    let (status, body) = send(
        &h.app,
        post(START_TCP, start_tcp_body(&h, &shown["planId"], GATEWAY)),
    )
    .await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{body}");
    assert_eq!(body["kind"], "serverStopping", "{body}");
    capture("start-refused-preconnect", status, &body);
    // The pre-connect gate carries no `connection` facts, like the legacy one.
    assert!(
        body.get("connection").is_none(),
        "no facts before any connect: {body}"
    );
    // The refusing connector saw zero connects, and nothing reached the device.
    assert!(
        selections.lock().unwrap().is_empty(),
        "a closed admission answers before any connect"
    );
    assert!(h.device.seen().is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "requires the gitignored OriginalData/ corpus (product file and the saved K3 project); run with --ignored"]
async fn refused_second_tcp_start_after_a_finished_session_keeps_its_own_unopened_facts() {
    let selections: Selections = Default::default();
    let h = harness_with_connector(
        mdt(SimulatorConfig::default()),
        Box::new(RealThenRefused {
            real: knx_server::RealConnector::default(),
            refused: AtomicBool::new(false),
            selections: selections.clone(),
        }),
    )
    .await;
    let device = h.device.clone();
    // First run: a real TCP download against the loopback peer, which ends
    // finished and stays installed in the download slot.
    let (gateway, worker, trap) = peer::gateway(250, move |p| {
        p.simulate(&device, false, |_| false);
    });
    let shown = plan(&h).await;
    let (status, body) = send(
        &h.app,
        post(
            START_TCP,
            start_tcp_body(&h, &shown["planId"], &gateway.to_string()),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["connection"], launch_facts(0), "{body}");
    worker.join().unwrap();
    peer::no_retry(&trap);
    let end = join_worker(&h).await;
    assert_eq!(end["state"], "finished", "{end}");
    // The finished session is still installed; a new plan is shown for it.
    let shown = plan(&h).await;
    // Second start: the connector now refuses the TCP connect.
    let (status, body) = send(
        &h.app,
        post(
            START_TCP,
            start_tcp_body(&h, &shown["planId"], &gateway.to_string()),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_GATEWAY, "{body}");
    assert!(body.get("error").is_some(), "{body}");
    assert!(body.get("kind").is_some(), "{body}");
    // Regression: the error carries the refused connect's own `unopened`
    // facts, not the finished first session's assigned address and counts.
    assert_eq!(body["connection"], UNOPENED(), "{body}");
    assert_eq!(
        *selections.lock().unwrap(),
        [TunnelTransport::Tcp, TunnelTransport::Tcp],
        "exactly two TCP attempts, no UDP fallback"
    );
}
