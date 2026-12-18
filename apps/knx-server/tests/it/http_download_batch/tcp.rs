//! WP-29 batch slice: strict explicit-TCP `POST /api/device-download/batch/start/tcp`.
//!
//! The batch harness of [`crate::http_download_batch`] with a connector that
//! records the transport of every connect, so a TCP batch is observable
//! without a real socket: every connect must ask for TCP, never UDP, and the
//! batch status must carry the transport and the per-device `connection`
//! facts. The tests are not corpus-dependent and run with the rest.

use super::*;
use knx_net::TunnelTransport;
use std::sync::atomic::Ordering as O;

const START_TCP: &str = "/api/device-download/batch/start/tcp";

type Selections = Arc<std::sync::Mutex<Vec<TunnelTransport>>>;

/// The batch connector, additionally recording which transport each connect
/// asked for. A TCP ask is served like the legacy connect (a UDP tunnel), so
/// the run itself is unchanged; only the request is observed.
struct RecordingConnector {
    plan: Arc<Mutex<VecDeque<Connect>>>,
    calls: Arc<AtomicUsize>,
    selections: Selections,
}

impl GatewayConnector for RecordingConnector {
    fn connect_tunnel(
        &self,
        gateway: SocketAddrV4,
    ) -> Pin<Box<dyn Future<Output = Result<Box<dyn BusTunnel>, BusSessionError>> + Send + '_>>
    {
        self.selections.lock().unwrap().push(TunnelTransport::Udp);
        self.dial(gateway, TunnelTransport::Udp)
    }

    fn connect_tunnel_with_transport(
        &self,
        gateway: SocketAddrV4,
        transport: TunnelTransport,
    ) -> Pin<Box<dyn Future<Output = Result<Box<dyn BusTunnel>, BusSessionError>> + Send + '_>>
    {
        self.selections.lock().unwrap().push(transport);
        self.dial(gateway, transport)
    }

    fn discover(
        &self,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<DiscoveredGateway>, BusSessionError>> + Send + '_>>
    {
        Box::pin(async { Ok(Vec::new()) })
    }
}

impl RecordingConnector {
    /// The one connect body, serving a TCP ask with a tunnel that reports
    /// TCP, so the batch run itself is unchanged; only the request is
    /// observed.
    fn dial(
        &self,
        _gateway: SocketAddrV4,
        transport: TunnelTransport,
    ) -> Pin<Box<dyn Future<Output = Result<Box<dyn BusTunnel>, BusSessionError>> + Send + '_>>
    {
        self.calls.fetch_add(1, O::SeqCst);
        let next = self.plan.lock().unwrap().pop_front().unwrap_or_default();
        Box::pin(async move {
            if let Some(hook) = next.before {
                hook();
            }
            if let Some((arrived, release)) = next.pause {
                arrived.notify_one();
                release.notified().await;
            }
            match next.device {
                Some(device) => {
                    let tunnel: Box<dyn BusTunnel> = Box::new(Tunnel {
                        device,
                        after_first_write: Mutex::new(next.after_first_write),
                        transport,
                    });
                    Ok(tunnel)
                }
                None => Err(BusSessionError::Transport(BusError::Timeout)),
            }
        })
    }
}

/// The batch harness with the recording connector.
fn tcp_harness(devices: &[Device]) -> (Harness, Selections) {
    let dir = tempfile::tempdir().unwrap();
    let products = knx_productdb::open_and_migrate(&dir.path().join("products.sqlite")).unwrap();
    let regular = program_xml("");
    let system2 = regular
        .replace(PROGRAM_ID, SYSTEM2_PROGRAM)
        .replace("ApplicationNumber=\"1\"", "ApplicationNumber=\"2\"")
        .replace("MV-0701", "MV-0025");
    let no_check = regular
        .replace(PROGRAM_ID, NO_CHECK_PROGRAM)
        .replace("ApplicationNumber=\"1\"", "ApplicationNumber=\"3\"")
        .replace("<LdCtrlTaskSegment LsmIdx=\"3\" Address=\"17408\" />", "");
    for (file, xml) in [
        ("M-FFF6/A1.xml", regular.as_str()),
        ("M-FFF6/A2.xml", system2.as_str()),
        ("M-FFF6/A3.xml", no_check.as_str()),
        ("M-FFF6/Hardware.xml", HARDWARE),
    ] {
        knx_productdb::ingest_file(&products, file, xml.as_bytes()).unwrap();
    }
    let plan = knx_app::download_support::offline_plan(&products, PROGRAM_ID).unwrap();
    let connects = Arc::new(Mutex::new(VecDeque::new()));
    let calls = Arc::new(AtomicUsize::new(0));
    let selections: Selections = Default::default();
    let mut state = knx_server::AppState::new(dir.path().to_path_buf());
    state.product_db = Some(
        knx_server::CatalogueOwner::adopt_opened(products, std::path::PathBuf::new()).unwrap(),
    );
    state.connector = Box::new(RecordingConnector {
        plan: Arc::clone(&connects),
        calls: Arc::clone(&calls),
        selections: Arc::clone(&selections),
    });
    state.device_download_timing = fast();
    *state.project.lock().unwrap() = Some(project(devices));
    let state = Arc::new(state);
    let app = knx_server::app(Arc::clone(&state), None);
    (
        Harness {
            _dir: dir,
            state,
            app,
            plan,
            connects,
            calls,
        },
        selections,
    )
}

fn binding(h: &Harness) -> Value {
    json!({"serverIncarnation": h.state.server_incarnation,
        "projectIncarnation": h.state.project_incarnation.load(O::SeqCst),
        "revision": h.state.project_revision.load(O::SeqCst)})
}

/// The start entry of every reviewed device in the batch, phrase and
/// acknowledgement as the review names them.
fn entries(review: &Value) -> Vec<Value> {
    review["devices"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|device| device["status"] == "inBatch")
        .map(|device| {
            json!({
                "address": device["address"],
                "confirmation": device["confirmationPhrase"],
                "acceptUntested": device["untestedAcknowledgement"],
            })
        })
        .collect()
}

async fn start_tcp(h: &Harness, review: &Value, devices: Vec<Value>) -> (StatusCode, Value) {
    send(
        &h.app,
        post(
            START_TCP,
            json!({
                "batchId": review["batchId"],
                "gateway": GATEWAY,
                "devices": devices,
                "binding": binding(h),
            }),
        ),
    )
    .await
}

/// Polls the batch until it has ended.
async fn finish(h: &Harness) -> Value {
    for _ in 0..4000 {
        let (status, body) = send(&h.app, get("/api/device-download/batch/status")).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        if body["state"] == "ended" {
            return body;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    panic!("the batch did not end");
}

fn device_row<'a>(status: &'a Value, address: &str) -> &'a Value {
    status["devices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|device| device["address"] == address)
        .unwrap_or_else(|| panic!("no row for {address} in {status}"))
}

/// The four launch-time facts a TCP device carries: requested and actual
/// transport are TCP, an individual address was assigned, no frames were
/// skipped before disconnect.
fn assert_tcp_facts(row: &Value) {
    let connection = &row["connection"];
    assert_eq!(connection["requestedTransport"], "tcp", "{row}");
    assert_eq!(connection["actualTransport"], "tcp", "{row}");
    assert!(
        connection["assignedAddress"].as_str().is_some(),
        "an assigned address: {row}"
    );
    assert_eq!(connection["skippedFramesBeforeDisconnect"], 0, "{row}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn tcp_batch_runs_every_device_over_tcp_and_the_status_carries_transport_and_connection() {
    let (h, selections) = tcp_harness(&three_regular());
    let _d1 = h.device("1.1.8");
    let _d2 = h.device("1.1.9");
    let _d3 = h.device("1.1.10");
    let review = review(&h).await;
    let (status, body) = start_tcp(&h, &review, entries(&review)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["batchId"], review["batchId"], "{body}");
    let end = finish(&h).await;
    assert_eq!(end["transport"], "tcp", "{end}");
    assert_eq!(
        states(&end),
        vec![
            pair("1.1.8", "done"),
            pair("1.1.9", "done"),
            pair("1.1.10", "done"),
        ],
        "{end}"
    );
    for address in ["1.1.8", "1.1.9", "1.1.10"] {
        assert_tcp_facts(device_row(&end, address));
    }
    let seen = selections.lock().unwrap().clone();
    assert_eq!(
        seen,
        vec![TunnelTransport::Tcp; 3],
        "every device connected over TCP, never UDP"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn tcp_batch_with_a_refused_connect_fails_that_device_with_unopened_facts_and_stops_the_rest()
{
    let (h, selections) = tcp_harness(&three_regular());
    // The first connect is refused; the rest never happen.
    h.queue(Connect::default());
    let _d2 = h.device("1.1.9");
    let _d3 = h.device("1.1.10");
    let review = review(&h).await;
    let (status, body) = start_tcp(&h, &review, entries(&review)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let end = finish(&h).await;
    assert_eq!(end["transport"], "tcp", "{end}");
    let failed = device_row(&end, "1.1.8");
    assert_eq!(failed["state"], "failed", "{failed}");
    // A connect failure is the device's ordinary failure; its facts are
    // all-null rather than omitted.
    assert_eq!(
        failed["connection"],
        json!({"requestedTransport":"tcp","actualTransport":null,
            "assignedAddress":null,"skippedFramesBeforeDisconnect":null}),
        "{failed}"
    );
    assert_eq!(device_row(&end, "1.1.9")["state"], "notStarted", "{end}");
    assert_eq!(device_row(&end, "1.1.10")["state"], "notStarted", "{end}");
    assert!(
        !device_row(&end, "1.1.9").get("connection").is_some(),
        "an unlaunched device carries no connection: {end}"
    );
    assert_eq!(
        selections.lock().unwrap().clone(),
        vec![TunnelTransport::Tcp],
        "exactly one TCP connect, no UDP fallback"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn legacy_udp_batch_is_unchanged_and_carries_no_connection() {
    let (h, selections) = tcp_harness(&three_regular());
    let _d1 = h.device("1.1.8");
    let _d2 = h.device("1.1.9");
    let _d3 = h.device("1.1.10");
    let review = review(&h).await;
    let (status, body) = start(&h, &review, entries(&review)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let end = finish(&h).await;
    assert_eq!(end["transport"], "udp", "{end}");
    assert_eq!(states(&end)[0], pair("1.1.8", "done"), "{end}");
    for address in ["1.1.8", "1.1.9", "1.1.10"] {
        assert!(
            !device_row(&end, address).get("connection").is_some(),
            "a UDP device carries no connection: {end}"
        );
    }
    assert_eq!(
        selections.lock().unwrap().clone(),
        vec![TunnelTransport::Udp; 3],
        "the legacy route still connects over UDP only"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn tcp_start_rejects_a_stale_binding_and_an_unknown_field() {
    let (h, _selections) = tcp_harness(&three_regular());
    let _d1 = h.device("1.1.8");
    let review = review(&h).await;
    let devices = entries(&review);
    let (status, body) = send(
        &h.app,
        post(
            START_TCP,
            json!({
                "batchId": review["batchId"],
                "gateway": GATEWAY,
                "devices": devices,
                "binding": {"serverIncarnation": "stale-incarnation", "projectIncarnation": 0, "revision": 0},
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    let (status, body) = send(
        &h.app,
        post(
            START_TCP,
            json!({
                "batchId": review["batchId"],
                "gateway": GATEWAY,
                "devices": entries(&review),
                "binding": binding(&h),
                "transport": "udp",
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn tcp_start_while_stopping_answers_503_before_any_tunnel() {
    let (h, selections) = tcp_harness(&three_regular());
    let _d1 = h.device("1.1.8");
    h.state.stop_admission.close();
    let review = review(&h).await;
    let (status, body) = start_tcp(&h, &review, entries(&review)).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{body}");
    assert_eq!(body["kind"], "serverStopping", "{body}");
    assert!(
        selections.lock().unwrap().is_empty(),
        "no tunnel was opened"
    );
}
