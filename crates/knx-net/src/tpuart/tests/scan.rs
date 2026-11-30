//! Drive line scans and single probes over a simulated NCN5130 link and inspect the wire traffic.

use super::*;
use crate::scan::{probe_address, scan_line, ProbeOutcome, ProbePolicy, ScanError};
use knx_core::{ScanPlan, ScanPlanBuilder, EXCLUDED_INDIVIDUAL_ADDRESSES};

const POSITIVE: u8 = 0x8b;
const NEGATIVE: u8 = 0x0b;
// First TPCI/APCI octets (Transport Layer, Application Layer standard frames).
const CONNECT: u8 = 0x80;
const DISCONNECT: u8 = 0x81;
const DESCRIPTOR_READ: u8 = 0x43; // T_Data_Connected seq 0 + upper A_DeviceDescriptor bits

/// How a fictional device on line 1.1 behaves towards a probe.
#[derive(Clone, Copy)]
enum Device {
    /// ACKs every frame and answers the descriptor read with this mask version.
    Answers(u16),
    /// ACKs every frame, never answers.
    Silent,
    /// ACKs, then closes the connection with its own T_Disconnect.
    Busy,
    /// Nobody ACKs: the transceiver reports a negative L_Data.con.
    Absent,
    /// ACKs, then answers the descriptor read with a corrupted checksum.
    BadChecksum,
    /// ACKs, then sends only the first octets of a descriptor answer.
    Truncated,
}

type Reply = Box<dyn FnMut(&[u8]) -> Vec<u8> + Send>;

fn ia(device: u8) -> IndividualAddress {
    IndividualAddress::new(1, 1, device).unwrap()
}

fn policy(confirmations: u8) -> ProbePolicy {
    ProbePolicy::new(
        Duration::from_millis(50),
        confirmations,
        Duration::from_millis(5),
    )
    .unwrap()
}

/// Independent standard TP1 telegram from `device` (line 1.1) to our 1.1.1; FCS = !XOR.
fn telegram(device: u8, payload: &[u8]) -> Vec<u8> {
    let length = u8::try_from(payload.len() - 1).unwrap();
    let mut tp = vec![0xb0, 0x11, device, 0x11, 0x01, 0x60 | length];
    tp.extend_from_slice(payload);
    tp.push(tp.iter().fold(0xff, |fcs, byte| fcs ^ byte));
    tp
}

fn line(devices: Vec<(u8, Device)>) -> Reply {
    Box::new(move |tp| {
        assert_eq!(tp[3], 0x11, "probe left line 1.1");
        let device = devices
            .iter()
            .find(|(d, _)| *d == tp[4])
            .map_or(Device::Silent, |(_, behaviour)| *behaviour);
        let mut reply = vec![if matches!(device, Device::Absent) {
            NEGATIVE
        } else {
            POSITIVE
        }];
        if tp[6] == DESCRIPTOR_READ {
            match device {
                Device::Answers(mask) => {
                    let [hi, lo] = mask.to_be_bytes();
                    reply.extend(telegram(tp[4], &[0x43, 0x40, hi, lo]));
                }
                Device::Busy => reply.extend(telegram(tp[4], &[DISCONNECT])),
                Device::BadChecksum => {
                    let mut bad = telegram(tp[4], &[0x43, 0x40, 0x07, 0x05]);
                    *bad.last_mut().unwrap() ^= 0x01;
                    reply.extend(bad);
                }
                Device::Truncated => reply.extend(&telegram(tp[4], &[0x43, 0x40, 0x07, 0x05])[..4]),
                Device::Silent | Device::Absent => {}
            }
        }
        reply
    })
}

/// Fake NCN5130 + bus: unframes each UART request, echoes it, then writes the scripted reply.
/// Returns every transmitted TP1 frame once the client resets the chip or drops the link.
async fn fake_line(mut peer: DuplexStream, mut reply: Reply) -> Vec<Vec<u8>> {
    let mut sent = Vec::new();
    loop {
        let Ok(mut control) = peer.read_u8().await else {
            return sent;
        };
        if control == 1 {
            let _ = peer.write_all(&[3]).await;
            return sent;
        }
        let mut tp = Vec::new();
        loop {
            assert_eq!(usize::from(control & 0x3f), tp.len(), "UART index");
            let Ok(byte) = peer.read_u8().await else {
                return sent;
            };
            tp.push(byte);
            if control & 0xc0 == 0x40 {
                break;
            }
            assert_eq!(control & 0xc0, 0x80, "UART control");
            let Ok(next) = peer.read_u8().await else {
                return sent;
            };
            control = next;
        }
        let mut answer = tp.clone();
        answer.extend(reply(&tp));
        sent.push(tp);
        if peer.write_all(&answer).await.is_err() {
            return sent;
        }
    }
}

/// Runs `plan` against a fake line; returns the scan result, close result and the wire log.
async fn run_scan(
    plan: &ScanPlan,
    devices: Vec<(u8, Device)>,
    confirmations: u8,
) -> (
    Result<Vec<(IndividualAddress, ProbeOutcome)>, ScanError>,
    Result<(), BusError>,
    Vec<Vec<u8>>,
) {
    let (client, peer) = setup(TpuartMode::Active).await;
    let wire = tokio::spawn(fake_line(peer, line(devices)));
    let mut progress = Vec::new();
    let result = scan_line(&client, plan, &policy(confirmations), |a, o| {
        progress.push((a, o))
    })
    .await;
    if let Ok(results) = &result {
        assert_eq!(&progress, results, "progress mirrors the returned results");
    }
    let closed = client.disconnect().await;
    (result, closed, wire.await.unwrap())
}

async fn probe(device: Device) -> (ProbeOutcome, Vec<Vec<u8>>) {
    let (client, peer) = setup(TpuartMode::Active).await;
    let wire = tokio::spawn(fake_line(peer, line(vec![(10, device)])));
    let outcome = probe_address(&client, ia(10), &policy(1)).await.unwrap();
    client.disconnect().await.unwrap();
    (outcome, wire.await.unwrap())
}

fn range(first: u8, last: u8) -> ScanPlan {
    ScanPlanBuilder::new().range(ia(first), ia(last)).unwrap()
}

fn destinations(wire: &[Vec<u8>]) -> Vec<u16> {
    wire.iter()
        .map(|tp| u16::from_be_bytes([tp[3], tp[4]]))
        .collect()
}

fn first_tpci(wire: &[Vec<u8>]) -> Vec<u8> {
    wire.iter().map(|tp| tp[6]).collect()
}

#[tokio::test(start_paused = true)]
async fn descriptor_answer_reports_occupied_with_decoded_mask_version() {
    let (outcome, wire) = probe(Device::Answers(0x0705)).await;
    assert_eq!(
        outcome,
        ProbeOutcome::Occupied {
            mask_version: Some(0x0705)
        }
    );
    assert_eq!(first_tpci(&wire), [CONNECT, DESCRIPTOR_READ, DISCONNECT]);
    assert_eq!(destinations(&wire), [0x110a; 3]);
}

#[tokio::test(start_paused = true)]
async fn positive_confirm_without_answer_reports_occupied_silent() {
    let (outcome, wire) = probe(Device::Silent).await;
    assert_eq!(outcome, ProbeOutcome::OccupiedSilent);
    assert_eq!(first_tpci(&wire), [CONNECT, DESCRIPTOR_READ, DISCONNECT]);
}

#[tokio::test(start_paused = true)]
async fn device_disconnect_reports_occupied_busy() {
    let (outcome, wire) = probe(Device::Busy).await;
    assert_eq!(outcome, ProbeOutcome::OccupiedBusy);
    assert_eq!(first_tpci(&wire), [CONNECT, DESCRIPTOR_READ, DISCONNECT]);
}

#[tokio::test(start_paused = true)]
async fn negative_confirm_mid_scan_is_vacant_and_keeps_the_link() {
    let devices = vec![(10, Device::Answers(0x07b0)), (11, Device::Absent)];
    let (result, closed, wire) = run_scan(&range(10, 12), devices, 1).await;
    assert_eq!(
        result.unwrap(),
        [
            (
                ia(10),
                ProbeOutcome::Occupied {
                    mask_version: Some(0x07b0)
                }
            ),
            (ia(11), ProbeOutcome::Vacant),
            (ia(12), ProbeOutcome::OccupiedSilent)
        ]
    );
    closed.expect("the link stayed open until the explicit disconnect");
    // The vacant address still gets its full probe, and the scan goes on to 1.1.12.
    assert_eq!(
        destinations(&wire),
        [0x110a, 0x110a, 0x110a, 0x110b, 0x110b, 0x110b, 0x110c, 0x110c, 0x110c]
    );
}

#[tokio::test(start_paused = true)]
async fn scan_probe_negative_confirm_without_complete_echo_still_closes() {
    let (client, mut peer) = setup(TpuartMode::Active).await;
    let mut events = client.subscribe();
    let (sent, ()) = tokio::join!(
        ScanTransport::send_frame(&client, destination(), Tpci::UnnumberedData, service()),
        async {
            bytes(&mut peer, WIRE).await;
            // No echo: the negative con cannot be tied to this request.
            peer.write_all(&[NEGATIVE]).await.unwrap();
            bytes(&mut peer, &[1]).await;
            peer.write_all(&[3]).await.unwrap();
        }
    );
    assert!(sent.unwrap_err().to_string().contains("negative"));
    assert_eq!(events.recv().await.unwrap(), TunnelEvent::Closed);
}

#[tokio::test(start_paused = true)]
async fn scan_probe_negative_confirm_after_echo_is_published_as_error_con() {
    let (client, mut peer) = setup(TpuartMode::Active).await;
    let mut events = client.subscribe();
    let (sent, ()) = tokio::join!(
        ScanTransport::send_frame(&client, destination(), Tpci::UnnumberedData, service()),
        async {
            bytes(&mut peer, WIRE).await;
            peer.write_all(TP).await.unwrap();
            peer.write_all(&[NEGATIVE]).await.unwrap();
        }
    );
    sent.expect("a scan probe reports a negative con instead of failing");
    let TunnelEvent::Telegram(_echo) = events.recv().await.unwrap() else {
        panic!("echo first");
    };
    let TunnelEvent::Telegram(con) = events.recv().await.unwrap() else {
        panic!("then the republished confirmation");
    };
    assert_eq!(con.kind, LDataMessageKind::Confirmation { error: true });
    // The public write path on the same link still fails closed on a negative con.
    let (sent, ()) = tokio::join!(client.send(destination(), service()), async {
        bytes(&mut peer, WIRE).await;
        peer.write_all(TP).await.unwrap();
        peer.write_all(&[NEGATIVE]).await.unwrap();
        bytes(&mut peer, &[1]).await;
        peer.write_all(&[3]).await.unwrap();
    });
    assert!(sent.unwrap_err().to_string().contains("negative"));
}

#[tokio::test(start_paused = true)]
async fn corrupt_or_partial_answer_mid_scan_aborts_and_keeps_completed_results() {
    for corrupt in [Device::BadChecksum, Device::Truncated] {
        let devices = vec![(10, Device::Silent), (11, corrupt)];
        let (result, _, wire) = run_scan(&range(10, 12), devices, 1).await;
        let Err(ScanError::Transport { completed, .. }) = result else {
            panic!("a corrupt serial stream must fail the scan: {result:?}");
        };
        assert_eq!(completed, [(ia(10), ProbeOutcome::OccupiedSilent)]);
        assert!(!destinations(&wire).contains(&0x110c), "scan went on");
    }
}

#[tokio::test(start_paused = true)]
async fn own_address_is_reported_without_a_single_frame() {
    let devices = vec![(2, Device::Answers(0x0701))];
    let (result, closed, wire) = run_scan(&range(1, 2), devices, 1).await;
    assert_eq!(
        result.unwrap(),
        [
            (ia(1), ProbeOutcome::SelfAddress),
            (
                ia(2),
                ProbeOutcome::Occupied {
                    mask_version: Some(0x0701)
                }
            )
        ]
    );
    closed.unwrap();
    assert_eq!(destinations(&wire), [0x1102; 3]);
}

#[tokio::test(start_paused = true)]
async fn excluded_addresses_inside_a_range_never_reach_the_wire() {
    // A configured exclusion in the middle of a fictional range.
    let plan = ScanPlanBuilder::new()
        .exclude(ia(11))
        .range(ia(10), ia(12))
        .unwrap();
    assert_eq!(plan.omitted(), [ia(11)]);
    let (result, closed, wire) = run_scan(&plan, Vec::new(), 1).await;
    let probed: Vec<_> = result.unwrap().into_iter().map(|(a, _)| a).collect();
    assert_eq!(probed, [ia(10), ia(12)]);
    closed.unwrap();
    assert!(!destinations(&wire).contains(&0x110b));
    assert_eq!(wire.len(), 6);

    // The project exclusion list, whatever it holds, is omitted from a range spanning it.
    let excluded = EXCLUDED_INDIVIDUAL_ADDRESSES[0];
    let first = excluded.device().saturating_sub(1).max(1);
    let last = excluded.device().saturating_add(1);
    let at = |device| IndividualAddress::new(excluded.area(), excluded.line(), device).unwrap();
    let plan = ScanPlanBuilder::new().range(at(first), at(last)).unwrap();
    assert!(plan.omitted().contains(&excluded));
    let (client, peer) = setup(TpuartMode::Active).await;
    let log = tokio::spawn(fake_line(
        peer,
        Box::new(|_: &[u8]| vec![POSITIVE]) as Reply,
    ));
    let results = scan_line(&client, &plan, &policy(1), |_, _| {})
        .await
        .unwrap();
    client.disconnect().await.unwrap();
    let wire = log.await.unwrap();
    assert!(results.iter().all(|(a, _)| *a != excluded));
    assert!(!destinations(&wire).contains(&excluded.raw()));
    assert_eq!(wire.len(), 3 * plan.addresses().len());
}

#[tokio::test(start_paused = true)]
async fn whole_scan_transmits_only_connect_disconnect_and_descriptor_read() {
    let devices = vec![
        (2, Device::Answers(0x0705)),
        (3, Device::Busy),
        (5, Device::Answers(0x07b0)),
        (7, Device::Busy),
    ];
    let (result, closed, wire) = run_scan(&range(1, 16), devices, 2).await;
    assert_eq!(result.unwrap().len(), 16);
    closed.unwrap();
    assert_eq!(wire.len(), 15 * 3);
    for tp in &wire {
        let mut parser = codec::Parser::default();
        let mut decoded = None;
        for byte in tp {
            decoded = parser.push(*byte).unwrap();
        }
        let Some(Service::Telegram(frame, _)) = decoded else {
            panic!("undecodable transmission {tp:02x?}");
        };
        assert_eq!(frame.source, source());
        assert!(matches!(frame.destination, Destination::Individual(_)));
        assert!(
            matches!(
                (&frame.transport, &frame.service),
                (Tpci::Connect, ApplicationService::NoApplicationPdu)
                    | (Tpci::Disconnect, ApplicationService::NoApplicationPdu)
                    | (
                        Tpci::NumberedData { seq: 0 },
                        ApplicationService::DeviceDescriptorRead { descriptor_type: 0 }
                    )
            ),
            "scan transmitted a non-allowlisted request: {frame:?}"
        );
    }
}

#[tokio::test(start_paused = true)]
async fn vacant_address_reports_vacant_and_scan_continues() {
    let devices = vec![(11, Device::Absent)];
    let (result, closed, _) = run_scan(&range(10, 12), devices, 2).await;
    let outcomes: Vec<_> = result.unwrap().into_iter().map(|(_, o)| o).collect();
    assert_eq!(
        outcomes,
        [
            ProbeOutcome::OccupiedSilent,
            ProbeOutcome::Vacant,
            ProbeOutcome::OccupiedSilent
        ]
    );
    closed.unwrap();
}
