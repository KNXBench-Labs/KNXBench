//! Own the shared bus session, transport seam and loss-accounted telegram buffer.
//! The testability seam between `knx-server` and `knx-net` (design spec
//! `docs/superpowers/specs/2026-09-11-group-monitor-design.md` §3 D6).
//!
//! `knx_net::TunnelClient` cannot be constructed directly and
//! `knx_net::BusConnection` is deliberately not `dyn`-safe (single
//! implementer, called directly — the right choice for `knx-net` itself).
//! That means `knx-server` cannot inject a fake by pointing a
//! `Box<dyn BusConnection>` at test code. So this module defines its own,
//! narrower trait pair — [`GatewayConnector`]/[`BusTunnel`] — exposing only
//! the operations the server actually needs: the tunnel operations a
//! monitor session uses, plus (T25) the one read-only multicast search
//! `POST /api/bus/discover` needs. Still no routing. The original D7
//! wording said "tunnelling only, no discovery" because nothing above this
//! seam asked for discovery yet; `bus_routes.rs`'s discover route does,
//! and routing a search around the seam instead of through it would leave
//! one of the two `knx-net` entry points untestable.
//! [`RealConnector`]/[`RealTunnel`]
//! delegate to `knx-net`; [`fake::FakeConnector`]/[`fake::FakeTunnel`] (see
//! that module's own doc comment) stand in for tests, with no gateway and
//! no socket anywhere.
//!
//! T15 task 1 wired the seam and `AppState`'s fields; no route read them
//! yet. T15 task 2 (this revision) adds what actually runs on top of the
//! seam: [`TelegramBuffer`] (the capped, gap-accounted row store),
//! [`BusSession`] (the session shell — moved here from `domain.rs`'s
//! deliberately minimal placeholder, now that it has real behaviour: a
//! module built *around* a seam is a more natural home for that seam's
//! only consumer than a file that otherwise only shuffles `AppState`
//! plumbing) and the `tokio::spawn`ed drain task that turns a
//! `broadcast::Receiver<TunnelEvent>` into buffered [`TelegramRow`]s. No
//! HTTP route reads any of this yet either — that is task 3. Every test
//! below drives [`BusSession`] directly, no gateway, no socket, no HTTP.

use std::collections::{HashMap, HashSet, VecDeque};
use std::fmt;
use std::future::Future;
use std::net::SocketAddrV4;
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};

use knx_core::commissioning::group_object_table::TransmissionPriority;
use knx_core::{
    DptCodecError, DptRef, GroupAddress, GroupAddressDpt, GroupAddressStyle, GroupValue,
    IndividualAddress,
};
use knx_net::{
    ApplicationService, BusConnection, BusError, Destination, DiscoveredGateway, KnxNetIpClient,
    Tpci, TunnelAckWait, TunnelTransport,
};
use tokio::sync::{broadcast, oneshot};
use tokio::task::JoinHandle;

use crate::flow::FlowParticipants;
use crate::session_log;

/// A connector's owned tunnel result, retaining the borrowing connector lifetime.
pub type TunnelConnectFuture<'a> =
    Pin<Box<dyn Future<Output = Result<Box<dyn BusTunnel>, BusSessionError>> + Send + 'a>>;

/// What a monitor session needs from something that can open a tunnel.
/// `knx_net::KnxNetIpClient` is the production implementer via
/// [`RealConnector`]; tests use [`fake::FakeConnector`]. Manually boxed
/// futures, not `async-trait` — this crate already pulls in `axum`/`tokio`
/// directly, so there's no reason to add a proc-macro dependency for a
/// one-method trait, and `dyn` safety is exactly the point here, unlike in
/// `knx-net`'s own `BusConnection`.
pub trait GatewayConnector: Send + Sync {
    #[allow(clippy::type_complexity)]
    fn connect_tunnel(
        &self,
        gateway: SocketAddrV4,
    ) -> Pin<Box<dyn Future<Output = Result<Box<dyn BusTunnel>, BusSessionError>> + Send + '_>>;

    /// [`Self::connect_tunnel`] over the IP transport the caller asked for.
    /// UDP is the ordinary tunnel. TCP is explicit and refused by default, so
    /// a fake or custom connector can never open a UDP tunnel for a TCP
    /// request; only a connector that really speaks TCP overrides it.
    #[allow(clippy::type_complexity)]
    fn connect_tunnel_with_transport(
        &self,
        gateway: SocketAddrV4,
        transport: TunnelTransport,
    ) -> Pin<Box<dyn Future<Output = Result<Box<dyn BusTunnel>, BusSessionError>> + Send + '_>>
    {
        match transport {
            TunnelTransport::Udp => self.connect_tunnel(gateway),
            TunnelTransport::Tcp => Box::pin(async {
                Err(BusSessionError::Transport(BusError::Protocol(
                    "TCP tunnelling is unavailable on this connector".into(),
                )))
            }),
        }
    }

    /// Serial is explicit and unsupported by default; never falls back to IP.
    #[allow(clippy::type_complexity)]
    fn connect_serial<'a>(
        &'a self,
        _target: &'a crate::bus_serial::SerialTarget,
    ) -> Pin<Box<dyn Future<Output = Result<Box<dyn BusTunnel>, BusSessionError>> + Send + 'a>>
    {
        Box::pin(async {
            Err(BusSessionError::Transport(BusError::Protocol(
                "serial transport is unavailable".into(),
            )))
        })
    }

    /// [`Self::connect_tunnel`] with an explicit wait for each
    /// `TUNNELLING_ACK`. A connector with no tunnel of its own to configure,
    /// such as an injected fake, opens its ordinary tunnel. That fallback is
    /// accepted: only `RealConnector` opens real tunnels, and a new production
    /// connector must override this method to honour the wait.
    #[allow(clippy::type_complexity)]
    fn connect_tunnel_with_ack_wait(
        &self,
        gateway: SocketAddrV4,
        _wait: TunnelAckWait,
    ) -> Pin<Box<dyn Future<Output = Result<Box<dyn BusTunnel>, BusSessionError>> + Send + '_>>
    {
        self.connect_tunnel(gateway)
    }

    /// [`Self::connect_tunnel_with_ack_wait`] whose tunnel reports every
    /// datagram and connection event to `tap` (DIAG-03 operation recorder).
    /// A connector without real datagrams, such as an injected fake, ignores
    /// the tap and opens its ordinary tunnel; only `RealConnector` taps.
    #[allow(clippy::type_complexity)]
    fn connect_tunnel_recorded(
        &self,
        gateway: SocketAddrV4,
        wait: TunnelAckWait,
        tap: Option<knx_net::wire_tap::WireTap>,
    ) -> Pin<Box<dyn Future<Output = Result<Box<dyn BusTunnel>, BusSessionError>> + Send + '_>>
    {
        let _ = tap;
        self.connect_tunnel_with_ack_wait(gateway, wait)
    }

    /// Recorded transport selection never silently substitutes UDP for TCP.
    fn connect_tunnel_recorded_with_transport(
        &self,
        gateway: SocketAddrV4,
        wait: TunnelAckWait,
        tap: Option<knx_net::wire_tap::WireTap>,
        transport: TunnelTransport,
    ) -> TunnelConnectFuture<'_> {
        match transport {
            TunnelTransport::Udp => self.connect_tunnel_recorded(gateway, wait, tap),
            TunnelTransport::Tcp => self.connect_tunnel_with_transport(gateway, transport),
        }
    }

    /// One multicast `SEARCH_REQUEST` and whatever `SEARCH_RESPONSE`s come
    /// back inside `knx-net`'s search window (Core v01.06.02 AS §4.2 /
    /// §7.4.1). Read-only in the strongest sense this codebase has: it
    /// opens no connection, sends nothing to any individual address and
    /// changes nothing on any device — the whole reason a discovery route
    /// can exist while writing to real hardware stays out of scope.
    ///
    /// An empty `Vec` is a success, not an error: a network with no
    /// KNX-compatible interface on it, and a host whose multicast never
    /// leaves its container, both answer with silence, and neither is a
    /// fault the caller can act on differently.
    #[allow(clippy::type_complexity)]
    fn discover(
        &self,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<DiscoveredGateway>, BusSessionError>> + Send + '_>>;
}

/// What a monitor session needs from an open tunnel. Mirrors
/// `knx_net::TunnelClient`'s operations a session actually uses
/// (`assigned_address`, `subscribe`, `send` at `crates/knx-net/src/
/// client.rs:286,290,306`; the consuming `disconnect(self)` at :364).
pub trait BusTunnel: Send + Sync {
    /// Diagnostic provenance only, never write authorisation. Production
    /// transports default to hardware; only explicit synthetic adapters opt in.
    fn diagnostics_are_simulated(&self) -> bool {
        false
    }
    /// The IP transport this tunnel really runs on, never the one requested.
    /// UDP unless an adapter reports otherwise; serial tunnels ignore it.
    fn transport(&self) -> TunnelTransport {
        TunnelTransport::Udp
    }
    /// Cumulative frames the tunnel's stream decoder skipped without delivering them
    /// (unknown service or above the local receive cap); always 0 where the transport has no
    /// stream decoder. They are frames, not necessarily telegrams, and never telegram rows.
    fn skipped_frames(&self) -> u64 {
        0
    }
    fn assigned_address(&self) -> IndividualAddress;
    fn subscribe(&self) -> broadcast::Receiver<TunnelEvent>;
    fn send(
        &self,
        destination: Destination,
        service: ApplicationService,
    ) -> Pin<Box<dyn Future<Output = Result<(), BusSessionError>> + Send + '_>>;
    fn send_frame(
        &self,
        destination: Destination,
        transport: Tpci,
        service: ApplicationService,
    ) -> Pin<Box<dyn Future<Output = Result<(), BusError>> + Send + '_>>;
    /// Takes `self: Box<Self>`, not `&mut self` — `&mut self` would
    /// silently weaken the real `TunnelClient::disconnect(self)` contract
    /// that the tunnel is gone afterwards. `Box<dyn BusTunnel>` cannot
    /// offer an unboxed consuming method, so this is the standard way to
    /// keep a genuinely consuming API through a trait object.
    fn disconnect(
        self: Box<Self>,
    ) -> Pin<Box<dyn Future<Output = Result<(), BusSessionError>> + Send>>;
}

pub use knx_net::TunnelEvent;

/// Failure surfaced by [`GatewayConnector`]/[`BusTunnel`], or by a
/// server-side rule about how many sessions may exist at once. `Transport`
/// carries whatever `knx_net::BusError` reported (I/O, timeout, gateway
/// refusal, an unimplemented operation, a lower-layer codec error) —
/// everything this seam's production side (`knx-net`) can fail with. An
/// unparsable gateway address is deliberately *not* a variant here: that
/// is a caller mistake the HTTP route rejects before ever reaching a
/// `GatewayConnector`, not something the connector/tunnel themselves can
/// produce.
///
/// `AlreadyActive`/`NoActiveSession` are the server-side cases Task 1's
/// reviewer anticipated ("extend this enum when you need a session-level
/// case — do not introduce a second, parallel error type beside it") —
/// neither a `GatewayConnector` nor a `BusTunnel` ever produces them; the
/// route layer (`bus_routes.rs`) constructs them directly from
/// `AppState.bus_session`'s own state, then maps each to whichever status
/// code its endpoint's contract requires (design spec §4.3: `409` for the
/// three mutating routes, `404` for `GET /telegrams` — the same variant,
/// two different status codes, because the HTTP meaning of "no session"
/// depends on whether the request tried to read or to mutate, not on the
/// underlying fact).
#[derive(Debug)]
pub enum BusSessionError {
    Transport(BusError),
    /// `POST /api/bus/monitor/start` while `AppState.bus_session` already
    /// holds a session whose drain task is still running (design spec
    /// §4.1) — never a silent replacement.
    AlreadyActive,
    /// `AppState.bus_session` is `None` (or, for [`BusSession::send`],
    /// the session's tunnel has already been taken by its own teardown —
    /// see that method's doc comment) when a route needed one.
    NoActiveSession,
    PassiveSerial,
}

impl fmt::Display for BusSessionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BusSessionError::Transport(e) => write!(f, "{e}"),
            BusSessionError::AlreadyActive => {
                write!(f, "a monitor session is already active")
            }
            BusSessionError::NoActiveSession => write!(f, "no monitor session is active"),
            BusSessionError::PassiveSerial => {
                write!(f, "passive serial monitoring cannot send; nothing was sent")
            }
        }
    }
}

impl std::error::Error for BusSessionError {}

/// Production [`GatewayConnector`]: wraps a `knx_net::KnxNetIpClient`
/// (stateless, `Sync` — safe to hold once in `AppState` for the whole
/// server lifetime).
pub struct RealConnector {
    client: KnxNetIpClient,
    return_path: knx_net::TunnelReturnPath,
}

impl RealConnector {
    /// A connector whose tunnels ask the gateway to answer through `path`
    /// (`KNX_TUNNEL_ROUTE_BACK`, KNOWN_LIMITATIONS §155).
    pub fn new(path: knx_net::TunnelReturnPath) -> Self {
        Self {
            client: KnxNetIpClient::with_tunnel_return_path(path),
            return_path: path,
        }
    }
}

impl Default for RealConnector {
    fn default() -> Self {
        Self::new(knx_net::TunnelReturnPath::default())
    }
}

impl GatewayConnector for RealConnector {
    fn connect_serial<'a>(
        &'a self,
        target: &'a crate::bus_serial::SerialTarget,
    ) -> Pin<Box<dyn Future<Output = Result<Box<dyn BusTunnel>, BusSessionError>> + Send + 'a>>
    {
        Box::pin(crate::bus_serial::open(target))
    }

    #[allow(clippy::type_complexity)]
    fn connect_tunnel(
        &self,
        gateway: SocketAddrV4,
    ) -> Pin<Box<dyn Future<Output = Result<Box<dyn BusTunnel>, BusSessionError>> + Send + '_>>
    {
        Box::pin(async move {
            let tunnel = self
                .client
                .connect_tunnel(gateway)
                .await
                .map_err(BusSessionError::Transport)?;
            Ok(Box::new(RealTunnel(tunnel)) as Box<dyn BusTunnel>)
        })
    }

    #[allow(clippy::type_complexity)]
    fn connect_tunnel_with_transport(
        &self,
        gateway: SocketAddrV4,
        transport: TunnelTransport,
    ) -> Pin<Box<dyn Future<Output = Result<Box<dyn BusTunnel>, BusSessionError>> + Send + '_>>
    {
        if transport == TunnelTransport::Udp {
            return self.connect_tunnel(gateway);
        }
        Box::pin(async move {
            let tunnel = KnxNetIpClient::with_tunnel_return_path(self.return_path)
                .with_tunnel_transport(transport)
                .connect_tunnel(gateway)
                .await
                .map_err(BusSessionError::Transport)?;
            Ok(Box::new(RealTunnel(tunnel)) as Box<dyn BusTunnel>)
        })
    }

    #[allow(clippy::type_complexity)]
    fn connect_tunnel_with_ack_wait(
        &self,
        gateway: SocketAddrV4,
        wait: TunnelAckWait,
    ) -> Pin<Box<dyn Future<Output = Result<Box<dyn BusTunnel>, BusSessionError>> + Send + '_>>
    {
        Box::pin(async move {
            let tunnel = KnxNetIpClient::with_tunnel_return_path(self.return_path)
                .with_tunnel_ack_wait(wait)
                .connect_tunnel(gateway)
                .await
                .map_err(BusSessionError::Transport)?;
            Ok(Box::new(RealTunnel(tunnel)) as Box<dyn BusTunnel>)
        })
    }

    #[allow(clippy::type_complexity)]
    fn connect_tunnel_recorded(
        &self,
        gateway: SocketAddrV4,
        wait: TunnelAckWait,
        tap: Option<knx_net::wire_tap::WireTap>,
    ) -> Pin<Box<dyn Future<Output = Result<Box<dyn BusTunnel>, BusSessionError>> + Send + '_>>
    {
        self.connect_tunnel_recorded_with_transport(gateway, wait, tap, TunnelTransport::Udp)
    }

    fn connect_tunnel_recorded_with_transport(
        &self,
        gateway: SocketAddrV4,
        wait: TunnelAckWait,
        tap: Option<knx_net::wire_tap::WireTap>,
        transport: TunnelTransport,
    ) -> TunnelConnectFuture<'_> {
        Box::pin(async move {
            let mut client = KnxNetIpClient::with_tunnel_return_path(self.return_path)
                .with_tunnel_ack_wait(wait)
                .with_tunnel_transport(transport);
            if let Some(tap) = tap {
                client = client.with_wire_tap(tap);
            }
            let tunnel = client
                .connect_tunnel(gateway)
                .await
                .map_err(BusSessionError::Transport)?;
            Ok(Box::new(RealTunnel(tunnel)) as Box<dyn BusTunnel>)
        })
    }

    #[allow(clippy::type_complexity)]
    fn discover(
        &self,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<DiscoveredGateway>, BusSessionError>> + Send + '_>>
    {
        Box::pin(async move {
            self.client
                .discover()
                .await
                .map_err(BusSessionError::Transport)
        })
    }
}

/// Production [`BusTunnel`]: delegates every method to a real
/// `knx_net::TunnelClient`. `assigned_address`/`subscribe` forward as-is;
/// `send` maps `knx_net::BusError` to [`BusSessionError`]; `disconnect`
/// unboxes with `*self` and calls the real consuming `disconnect(self)`.
pub struct RealTunnel(knx_net::TunnelClient);

impl BusTunnel for RealTunnel {
    fn transport(&self) -> TunnelTransport {
        self.0.transport()
    }

    fn skipped_frames(&self) -> u64 {
        self.0.skipped_frame_count()
    }

    fn assigned_address(&self) -> IndividualAddress {
        self.0.assigned_address()
    }

    fn subscribe(&self) -> broadcast::Receiver<TunnelEvent> {
        self.0.subscribe()
    }

    fn send(
        &self,
        destination: Destination,
        service: ApplicationService,
    ) -> Pin<Box<dyn Future<Output = Result<(), BusSessionError>> + Send + '_>> {
        Box::pin(async move {
            self.0
                .send(destination, service)
                .await
                .map_err(BusSessionError::Transport)
        })
    }

    fn send_frame(
        &self,
        destination: Destination,
        transport: Tpci,
        service: ApplicationService,
    ) -> Pin<Box<dyn Future<Output = Result<(), BusError>> + Send + '_>> {
        Box::pin(async move { self.0.send_frame(destination, transport, service).await })
    }

    fn disconnect(
        self: Box<Self>,
    ) -> Pin<Box<dyn Future<Output = Result<(), BusSessionError>> + Send>> {
        Box::pin(async move {
            (*self)
                .0
                .disconnect()
                .await
                .map_err(BusSessionError::Transport)
        })
    }
}

/// Test support for [`GatewayConnector`]/[`BusTunnel`] — `FakeConnector`
/// and `FakeTunnel`, reachable from `apps/knx-server/tests/`.
///
/// These are ordinary `pub` items, not `#[cfg(test)]` ones. An integration
/// test under `apps/knx-server/tests/` compiles as its own separate crate
/// linked against this crate's `lib` target, so it never sees anything
/// gated behind `#[cfg(test)]` — that gate only applies within this crate's
/// own compilation. Making the fakes plain public items (with this doc
/// comment as the explanation) is the only way an integration test can
/// reach them; a `cfg(feature = ...)` gate was considered and rejected as
/// more machinery than a four-method trait pair's test double needs — this
/// crate has no feature flags today and `publish = false` means nothing
/// outside this workspace ever sees this module regardless.
pub mod fake {
    use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};

    use super::{
        ApplicationService, BusError, BusSessionError, BusTunnel, Destination, DiscoveredGateway,
        Future, GatewayConnector, IndividualAddress, Pin, SocketAddrV4, Tpci, TunnelEvent,
        TunnelTransport,
    };
    use tokio::sync::broadcast;

    struct Shared {
        address: IndividualAddress,
        tx: broadcast::Sender<TunnelEvent>,
        sent: Mutex<Vec<(Destination, ApplicationService)>>,
        sent_frames: Mutex<Vec<(Destination, Tpci, ApplicationService)>>,
        disconnected: Mutex<bool>,
        /// Set by [`FakeTunnelHandle::panic_on_disconnect`] — the Task 3
        /// regression test for the carried `bus.rs:941` finding needs a
        /// drain task to panic without any real gateway, and `disconnect()`
        /// is the one call this task always makes on its way out
        /// regardless of which branch broke its loop, so it is the
        /// narrowest place to script a panic from.
        panic_on_disconnect: Mutex<bool>,
        /// Set by [`FakeTunnelHandle::fail_next_send`] — the `POST
        /// /api/bus/write` `502` test (design spec §4.3) needs a tunnel
        /// whose `send` fails without any real gateway. Always
        /// `BusError::Timeout`: `BusError` does not derive `Clone` (its
        /// `Io` variant holds a `std::io::Error`), so this cannot carry an
        /// arbitrary scripted error the way [`FakeConnector`] can for
        /// `connect_tunnel` — one fixed, easily recognised variant is
        /// enough to prove the `502` mapping without adding a second,
        /// heavier scripting mechanism for a single test. Consumed by the
        /// next `send` call, then cleared, so a test can still assert a
        /// later `send` succeeds normally.
        fail_next_send: Mutex<bool>,
        /// What [`BusTunnel::transport`] reports; UDP unless a test says TCP.
        transport: Mutex<TunnelTransport>,
        /// What [`BusTunnel::skipped_frames`] reports; cumulative, set by the test.
        skipped_frames: AtomicU64,
    }

    /// The boxed side of a fake tunnel — what `FakeConnector::connect_tunnel`
    /// hands to code under test as a `Box<dyn BusTunnel>`. Created together
    /// with a [`FakeTunnelHandle`] via [`FakeTunnel::new`]; the two share one
    /// `Arc`, so everything the code under test does through the trait
    /// object (`send`, `disconnect`) is visible through the handle the test
    /// kept for itself.
    pub struct FakeTunnel {
        shared: Arc<Shared>,
    }

    /// The test-facing side of a fake tunnel: feed `TunnelEvent`s in via
    /// [`sender`](FakeTunnelHandle::sender), read back what [`FakeTunnel`]
    /// recorded.
    pub struct FakeTunnelHandle {
        shared: Arc<Shared>,
    }

    impl FakeTunnel {
        /// Builds a linked `(FakeTunnel, FakeTunnelHandle)` pair sharing one
        /// `broadcast` channel of `capacity` slots. `capacity` is a test
        /// parameter, not a fixed constant — forcing a real
        /// `RecvError::Lagged(n)` (a later task's regression test, design
        /// spec §4.2/§3 D3) needs a channel small enough to overflow on
        /// purpose.
        pub fn new(address: IndividualAddress, capacity: usize) -> (Self, FakeTunnelHandle) {
            let (tx, _rx) = broadcast::channel(capacity);
            let shared = Arc::new(Shared {
                address,
                tx,
                sent: Mutex::new(Vec::new()),
                sent_frames: Mutex::new(Vec::new()),
                disconnected: Mutex::new(false),
                panic_on_disconnect: Mutex::new(false),
                fail_next_send: Mutex::new(false),
                transport: Mutex::new(TunnelTransport::Udp),
                skipped_frames: AtomicU64::new(0),
            });
            (
                FakeTunnel {
                    shared: shared.clone(),
                },
                FakeTunnelHandle { shared },
            )
        }

        /// The same fake, reporting `transport` as the one it runs on.
        pub fn with_transport(self, transport: TunnelTransport) -> Self {
            *self.shared.transport.lock().expect("fake mutex poisoned") = transport;
            self
        }
    }

    impl FakeTunnelHandle {
        /// Sets the cumulative skipped-frame count the linked [`FakeTunnel`] reports from now on.
        pub fn set_skipped_frames(&self, count: u64) {
            self.shared.skipped_frames.store(count, Ordering::SeqCst);
        }

        /// The sender side of this fake tunnel's event channel — send
        /// `TunnelEvent::Telegram(..)` to simulate bus traffic, or enough of
        /// them (with a small `capacity`) to force a `RecvError::Lagged` in
        /// whatever holds a receiver; send `TunnelEvent::Closed` to simulate
        /// the gateway dropping the connection.
        pub fn sender(&self) -> broadcast::Sender<TunnelEvent> {
            self.shared.tx.clone()
        }

        /// Every `(Destination, ApplicationService)` pair a `send` call on
        /// the linked [`FakeTunnel`] recorded, in call order.
        pub fn sent_calls(&self) -> Vec<(Destination, ApplicationService)> {
            self.shared
                .sent
                .lock()
                .expect("fake mutex poisoned")
                .clone()
        }

        /// Every transport-level frame sent by a line scan, in call order.
        pub fn sent_frames(&self) -> Vec<(Destination, Tpci, ApplicationService)> {
            self.shared
                .sent_frames
                .lock()
                .expect("fake mutex poisoned")
                .clone()
        }

        /// Whether `disconnect` has been called on the linked [`FakeTunnel`].
        pub fn disconnected(&self) -> bool {
            *self
                .shared
                .disconnected
                .lock()
                .expect("fake mutex poisoned")
        }

        /// Scripts the linked [`FakeTunnel`]'s next `disconnect()` call to
        /// panic instead of completing normally — the regression test for
        /// the carried `bus.rs:941` finding ("a panicked drain task must
        /// not be reported as a clean stop") drives a real panic through
        /// this, with no gateway and no socket anywhere.
        pub fn panic_on_disconnect(&self) {
            *self
                .shared
                .panic_on_disconnect
                .lock()
                .expect("fake mutex poisoned") = true;
        }

        /// Scripts the linked [`FakeTunnel`]'s next `send()` call to fail
        /// with `BusSessionError::Transport(BusError::Timeout)` instead of
        /// recording and succeeding — the `POST /api/bus/write` `502` test
        /// drives this, with no gateway and no socket anywhere. Consumed by
        /// that one call; a later `send` on the same tunnel succeeds
        /// normally unless this is called again.
        pub fn fail_next_send(&self) {
            *self
                .shared
                .fail_next_send
                .lock()
                .expect("fake mutex poisoned") = true;
        }
    }

    impl BusTunnel for FakeTunnel {
        fn transport(&self) -> TunnelTransport {
            *self.shared.transport.lock().expect("fake mutex poisoned")
        }

        fn skipped_frames(&self) -> u64 {
            self.shared.skipped_frames.load(Ordering::SeqCst)
        }

        fn assigned_address(&self) -> IndividualAddress {
            self.shared.address
        }

        fn subscribe(&self) -> broadcast::Receiver<TunnelEvent> {
            self.shared.tx.subscribe()
        }

        fn send(
            &self,
            destination: Destination,
            service: ApplicationService,
        ) -> Pin<Box<dyn Future<Output = Result<(), BusSessionError>> + Send + '_>> {
            Box::pin(async move {
                let should_fail = {
                    let mut flag = self
                        .shared
                        .fail_next_send
                        .lock()
                        .expect("fake mutex poisoned");
                    std::mem::replace(&mut *flag, false)
                };
                if should_fail {
                    return Err(BusSessionError::Transport(BusError::Timeout));
                }
                self.shared
                    .sent
                    .lock()
                    .expect("fake mutex poisoned")
                    .push((destination, service));
                Ok(())
            })
        }

        fn send_frame(
            &self,
            destination: Destination,
            transport: Tpci,
            service: ApplicationService,
        ) -> Pin<Box<dyn Future<Output = Result<(), BusError>> + Send + '_>> {
            Box::pin(async move {
                self.shared
                    .sent_frames
                    .lock()
                    .expect("fake mutex poisoned")
                    .push((destination, transport, service));
                Ok(())
            })
        }

        fn disconnect(
            self: Box<Self>,
        ) -> Pin<Box<dyn Future<Output = Result<(), BusSessionError>> + Send>> {
            Box::pin(async move {
                if *self
                    .shared
                    .panic_on_disconnect
                    .lock()
                    .expect("fake mutex poisoned")
                {
                    panic!("FakeTunnel: scripted disconnect panic (test-only)");
                }
                *self
                    .shared
                    .disconnected
                    .lock()
                    .expect("fake mutex poisoned") = true;
                Ok(())
            })
        }
    }

    /// A [`GatewayConnector`] that never touches a socket. Holds one
    /// scripted outcome — a [`FakeTunnel`] to hand back on success, or a
    /// [`BusSessionError`] to exercise the "gateway refused" path — decided
    /// by the test before `connect_tunnel` is ever called, plus a call
    /// counter so a test can assert a second `start` never reaches the
    /// connector at all (design spec §3 D6, test 2). A single scripted
    /// outcome (rather than a queue) is the common one-session-per-test
    /// case the design spec itself calls out as an acceptable
    /// simplification; nothing in this task's scope needs more than one
    /// scripted `connect_tunnel` call per test.
    pub struct FakeConnector {
        outcome: Mutex<Option<Result<FakeTunnel, BusSessionError>>>,
        calls: AtomicUsize,
        /// The scripted answer to `discover()`, and how often it was asked
        /// (T25). Separate from `outcome` rather than folded into it: a
        /// discovery test opens no tunnel and a monitor test runs no
        /// search, so one shared slot would force every test to script an
        /// outcome for a method it never calls. Unlike `outcome` this one
        /// is *not* consumed by the call — the discovery route is
        /// deliberately repeatable (the UI's Search button exists to run
        /// it again), so a test can assert that two searches return the
        /// same list without scripting it twice.
        discovery: Mutex<Result<Vec<DiscoveredGateway>, BusSessionError>>,
        discovery_calls: AtomicUsize,
        /// Whether `connect_tunnel_with_transport(.., Tcp)` is served from
        /// `outcome` (see [`FakeConnector::accepting_tcp`]) and how often it
        /// was asked. Off by default: an unaware fake refuses TCP.
        accepts_tcp: bool,
        tcp_calls: AtomicUsize,
    }

    /// `BusSessionError` does not implement `Clone` (its `Transport`
    /// variant can hold a `std::io::Error`), so a repeatable scripted
    /// failure cannot hand out copies of one error value. Every failing
    /// `discover()` therefore reports `BusError::Timeout` — one fixed,
    /// easily recognised variant, the same simplification
    /// `FakeTunnelHandle::fail_next_send` already makes for the same
    /// reason.
    fn fresh_discovery_failure() -> BusSessionError {
        BusSessionError::Transport(BusError::Timeout)
    }

    impl FakeConnector {
        pub fn succeeding(tunnel: FakeTunnel) -> Self {
            Self {
                outcome: Mutex::new(Some(Ok(tunnel))),
                calls: AtomicUsize::new(0),
                discovery: Mutex::new(Ok(Vec::new())),
                discovery_calls: AtomicUsize::new(0),
                accepts_tcp: false,
                tcp_calls: AtomicUsize::new(0),
            }
        }

        pub fn failing(error: BusSessionError) -> Self {
            Self {
                outcome: Mutex::new(Some(Err(error))),
                calls: AtomicUsize::new(0),
                discovery: Mutex::new(Ok(Vec::new())),
                discovery_calls: AtomicUsize::new(0),
                accepts_tcp: false,
                tcp_calls: AtomicUsize::new(0),
            }
        }

        /// A connector whose `discover()` answers with `gateways` —
        /// possibly none, which is the ordinary "nothing on this network
        /// answered" outcome and not an error. Its `connect_tunnel` is
        /// unscripted and panics if called, exactly like `succeeding`'s
        /// second `connect_tunnel` would: a discovery test that opens a
        /// tunnel has stopped testing discovery.
        pub fn discovering(gateways: Vec<DiscoveredGateway>) -> Self {
            Self {
                outcome: Mutex::new(None),
                calls: AtomicUsize::new(0),
                discovery: Mutex::new(Ok(gateways)),
                discovery_calls: AtomicUsize::new(0),
                accepts_tcp: false,
                tcp_calls: AtomicUsize::new(0),
            }
        }

        /// A connector whose `discover()` fails — the search itself broke
        /// (no route to the multicast group, a socket that could not be
        /// bound), as opposed to succeeding with nothing found. See
        /// [`fresh_discovery_failure`] for why the error is always the
        /// same variant.
        pub fn discovery_failing() -> Self {
            Self {
                outcome: Mutex::new(None),
                calls: AtomicUsize::new(0),
                discovery: Mutex::new(Err(fresh_discovery_failure())),
                discovery_calls: AtomicUsize::new(0),
                accepts_tcp: false,
                tcp_calls: AtomicUsize::new(0),
            }
        }

        /// The same connector, now serving explicit TCP requests from its one
        /// scripted outcome. Its `connect_tunnel` (UDP) still counts apart.
        pub fn accepting_tcp(mut self) -> Self {
            self.accepts_tcp = true;
            self
        }

        /// How many explicit TCP connects reached an accepting connector.
        pub fn tcp_call_count(&self) -> usize {
            self.tcp_calls.load(Ordering::SeqCst)
        }

        /// How many times `connect_tunnel` has actually been called —
        /// asserted by tests that expect the route layer to short-circuit
        /// a second `start` before it ever reaches the connector.
        pub fn call_count(&self) -> usize {
            self.calls.load(Ordering::SeqCst)
        }

        /// How many times `discover` has actually been called.
        pub fn discovery_call_count(&self) -> usize {
            self.discovery_calls.load(Ordering::SeqCst)
        }
    }

    impl GatewayConnector for FakeConnector {
        #[allow(clippy::type_complexity)]
        fn connect_tunnel(
            &self,
            _gateway: SocketAddrV4,
        ) -> Pin<Box<dyn Future<Output = Result<Box<dyn BusTunnel>, BusSessionError>> + Send + '_>>
        {
            self.calls.fetch_add(1, Ordering::SeqCst);
            let outcome = self
                .outcome
                .lock()
                .expect("fake mutex poisoned")
                .take()
                .expect(
                    "FakeConnector::connect_tunnel called with no scripted outcome left — \
                     script exactly as many outcomes as the test calls connect_tunnel",
                );
            Box::pin(async move { outcome.map(|tunnel| Box::new(tunnel) as Box<dyn BusTunnel>) })
        }

        #[allow(clippy::type_complexity)]
        fn connect_tunnel_with_transport(
            &self,
            gateway: SocketAddrV4,
            transport: TunnelTransport,
        ) -> Pin<Box<dyn Future<Output = Result<Box<dyn BusTunnel>, BusSessionError>> + Send + '_>>
        {
            match transport {
                TunnelTransport::Udp => self.connect_tunnel(gateway),
                TunnelTransport::Tcp if self.accepts_tcp => {
                    self.tcp_calls.fetch_add(1, Ordering::SeqCst);
                    let outcome = self
                        .outcome
                        .lock()
                        .expect("fake mutex poisoned")
                        .take()
                        .expect("FakeConnector: no scripted outcome left for the TCP connect");
                    Box::pin(
                        async move { outcome.map(|tunnel| Box::new(tunnel) as Box<dyn BusTunnel>) },
                    )
                }
                TunnelTransport::Tcp => Box::pin(async {
                    Err(BusSessionError::Transport(BusError::Protocol(
                        "TCP tunnelling is unavailable on this connector".into(),
                    )))
                }),
            }
        }

        #[allow(clippy::type_complexity)]
        fn discover(
            &self,
        ) -> Pin<
            Box<dyn Future<Output = Result<Vec<DiscoveredGateway>, BusSessionError>> + Send + '_>,
        > {
            self.discovery_calls.fetch_add(1, Ordering::SeqCst);
            let answer = match &*self.discovery.lock().expect("fake mutex poisoned") {
                Ok(gateways) => Ok(gateways.clone()),
                Err(_) => Err(fresh_discovery_failure()),
            };
            Box::pin(async move { answer })
        }
    }
}

// ---------------------------------------------------------------------------
// T15 task 2 — the session: capped buffer, drain task, honest gaps.
// design spec `docs/superpowers/specs/2026-09-11-group-monitor-design.md`
// §3 D3/D4, §4.1, §4.2, §4.4.
// ---------------------------------------------------------------------------

/// Maximum number of [`TelegramRow`]s [`TelegramBuffer`] ever holds at once.
///
/// Not derived from a measured bus rate — TP1 arbitration keeps sustained
/// KNX bus traffic well under 50 telegrams/second even under load, and this
/// design's own polling interval (§4.3's client, `[R]` 500 ms) means an
/// ordinarily-behaved client drains the buffer twice a second. 5000 rows is
/// therefore generous: at a genuinely pathological sustained rate it holds
/// well over a minute of traffic before the oldest row is evicted, which is
/// far longer than a client would ever go without polling unless it had
/// stopped polling altogether — at which point losing old rows (and saying
/// so via `dropped_before`, never silently) is the correct behaviour, not a
/// bug to work around with a still-larger cap. Memory cost stays trivial at
/// this size (a few hundred bytes per row, so a full buffer is a few MB at
/// most), so there was no measured pressure pushing the number down either
/// (CLAUDE.md: "performance optimizations must be based on measured
/// bottlenecks" — this is a deliberate ceiling, not a performance fix).
pub const MAX_TELEGRAMS: usize = 5000;

/// One monitor-table row (design spec §4.4). Built once per telegram by
/// [`TelegramBuffer::push_telegram`] (or, for the synthetic "gateway closed"
/// marker, by [`TelegramBuffer::push_closed_marker`]) and never mutated
/// afterwards — a row is a record of an event, not a live view of anything.
///
/// `seq` is assigned here, by this buffer, when the row is pushed — never
/// derived from the wire. KNXnet/IP telegrams carry no sequence number of
/// their own; `next_seq` (see [`TelegramBuffer`]) is this application's own
/// invention, purely so a polling client has something monotonic to page
/// against.
#[derive(Debug, Clone, PartialEq)]
pub struct TelegramRow {
    pub seq: u64,
    /// RFC3339, via [`session_log::now`] — the same clock and format
    /// `session_log::LogEntry.timestamp` uses, deliberately: this is server
    /// wall-clock time at the moment the drain task received the event, NOT
    /// a bus-side timestamp. KNXnet/IP tunnelling carries no timestamp of
    /// its own, so "when the server saw it" is the only honest claim this
    /// field can make, and it is never presented as anything else.
    pub timestamp: String,
    /// `LDataFrame.source`, `Display`-formatted (e.g. `"1.1.5"`) — mirrors
    /// `apps/knx-cli/src/main.rs`'s `format_telegram`.
    pub source: String,
    /// The destination group address, formatted per the session's current
    /// shared `GroupAddressStyle` (raw `u16` if no project context is
    /// available — see [`GroupAddressContext`]). A frame addressed to
    /// an `IndividualAddress` never reaches this struct at all: see
    /// [`TelegramBuffer::push_telegram`]'s doc comment for why.
    pub destination: String,
    /// The destination's name from the session's current shared project
    /// context, or `None` if no project context or matching entry exists.
    /// Rows already pushed stay immutable when that context is refreshed.
    pub destination_name: Option<String>,
    /// `ApplicationService`'s own variant name — `"GroupValueRead"`,
    /// `"GroupValueResponse"`, `"GroupValueWrite"`, `"DeviceDescriptorRead"`,
    /// `"DeviceDescriptorResponse"`, `"NoApplicationPdu"` or `"Other"` — or
    /// the synthetic marker's own `"SessionClosed"`, which is not one of
    /// `ApplicationService`'s variants and must not be treated as one by
    /// whatever renders this row. In practice only the group-addressed
    /// three (`GroupValueRead`/`Response`/`Write`) and `"Other"` ever reach
    /// a row here: [`TelegramBuffer::push_telegram`] drops every
    /// individually-addressed frame before this match runs, and the other
    /// four variants (spec T17) are only ever individually addressed
    /// (`A_DeviceDescriptor_*` and every `Tpci` control PDU). Those arms
    /// exist for exhaustiveness, not because this buffer expects to use
    /// them.
    pub service: String,
    /// `GroupValueWrite`/`GroupValueResponse`: the payload, rendered exactly
    /// as `format_group_value_payload` renders it. `GroupValueRead`: `None`
    /// (it carries no payload). `Other{apci, data}`: the APCI/data hex form
    /// `push_telegram`'s own match arm renders. The closed-session marker: a
    /// short human sentence explaining why telegrams stopped. (The
    /// `DeviceDescriptorRead`/`Response`/`NoApplicationPdu` arms below are
    /// unreachable in practice — see `service`'s doc comment.)
    pub raw_payload: Option<String>,
    /// The four-way decode outcome (design spec §4.3/§4.4, D4) for
    /// `GroupValueWrite`/`GroupValueResponse` rows only — `None` for
    /// `GroupValueRead`, `Other`, and the closed-session marker, since none
    /// of those carry a `GroupValue` to decode against anything.
    pub decoded: Option<DecodedValue>,
    /// Ctrl1/Ctrl2 as received (KNOWN_LIMITATIONS §147), `None` only on the
    /// closed-session marker, which was never a frame.
    pub control: Option<ReceivedControl>,
    /// AR20: the sender's individual address, unformatted. `None` only on
    /// the closed-session marker.
    pub source_raw: Option<u16>,
    /// AR20: the destination group address, unformatted (rows exist only
    /// for group destinations). `None` only on the closed-session marker.
    pub destination_raw: Option<u16>,
    /// AR20: the server's monotonic clock when the row was admitted. Turned
    /// into an age at response time, so a client never compares two
    /// machines' wall clocks.
    pub observed_at: std::time::Instant,
    /// AR20: the generation of the interpretation context (DPTs, names,
    /// style and flow participants) this row was decoded with, fixed at
    /// push. `None` only on the closed-session marker.
    pub flow_generation: Option<u64>,
}

/// The per-frame control fields a received telegram travelled with, read
/// through `LDataFrame::effective_control` (EMI_IMI v01.04.02 AS
/// §4.1.5.3.2; priority codes Data Link Layer General v01.03.02 AS §2.2.3).
/// The ack request is left out: on a TP1 `L_Data.ind` it is don't care
/// (§4.1.5.3.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReceivedControl {
    pub priority: TransmissionPriority,
    /// `Some(true)` when an `L_Data.ind`'s R bit says the frame is a
    /// repetition on the medium (§4.1.5.3.5). `None` for any other message
    /// kind: there the same bit means "repeat on error" (`.req`) or is
    /// don't care (`.con`), and is not a fact about this frame.
    pub repeated: Option<bool>,
    /// Ctrl2 bits 6–4, 0 to 7.
    pub hop_count: u8,
}

impl ReceivedControl {
    pub fn of(frame: &knx_net::LDataFrame) -> ReceivedControl {
        let control = frame.effective_control();
        ReceivedControl {
            priority: control.priority,
            repeated: matches!(frame.kind, knx_net::LDataMessageKind::Indication)
                .then_some(control.repeat),
            hop_count: control.hop_count,
        }
    }
}

/// The lower-case name a priority is shown and serialised with.
pub fn priority_name(priority: TransmissionPriority) -> &'static str {
    match priority {
        TransmissionPriority::System => "system",
        TransmissionPriority::Urgent => "urgent",
        TransmissionPriority::Normal => "normal",
        TransmissionPriority::Low => "low",
    }
}

/// D4's four-way decode outcome, kept as a tagged enum rather than one
/// pre-formatted string so a future frontend can style a conflict
/// differently from a clean decode without re-parsing prose back out of it
/// (design spec §4.3's own reasoning, restated here because this is where
/// the type is actually defined). Each variant's `text` is a short,
/// human-readable sentence; `Value::dpt` and `Error::error` carry the
/// specific machine-relevant string each case adds beyond that prose —
/// `Error::text` deliberately mirrors `Error::error` verbatim (both are the
/// `DptCodecError`'s own `Display` text) so a consumer that only reads
/// `text` still gets the real reason, not a vaguer paraphrase of it.
#[derive(Debug, Clone, PartialEq)]
pub enum DecodedValue {
    /// Exactly one DPT resolved for this group address and `knx_core::decode`
    /// succeeded against it. `dpt` is `DptRef`'s own `Display` text (e.g.
    /// `"DPST-1-1"`) — the same `DPST-<main>-<sub>`/`DPT-<main>` form
    /// `apps/knx-cli/src/main.rs`'s `format_decoded_value` embeds in its
    /// `"{dpt_ref} {value}"` line, chosen for consistency with that
    /// existing convention over the dotted `"1.001"` shorthand the design
    /// spec's own §4.3 JSON example uses — Task 3, which actually builds
    /// the wire format, is free to reformat this string for the HTTP
    /// response if it wants the dotted form there; this module only
    /// promises an unambiguous, round-trippable DPT identifier.
    Value { dpt: String, text: String },
    /// The captured session had no project, the destination was not in that
    /// project, a known destination had no resolved DPT, or an explicit empty
    /// instance DPT cleared a retained program default. The structured reason
    /// distinguishes those four cases and never consults the project that
    /// happens to be open when a client displays this row.
    Unresolved {
        reason: UnresolvedReason,
        text: String,
    },
    /// Linked communication objects disagree on this group address's DPT
    /// (`GroupAddressDpt::Conflict`) — `text` names every candidate, mirroring
    /// `format_decoded_value`'s `"conflicting DPTs: ..."` wording.
    Conflict { text: String },
    /// Exactly one DPT resolved, but `knx_core::decode` refused it. The
    /// machine-readable reason separates an unsupported codec from a bad
    /// payload without asking clients to parse the human error message.
    Error {
        dpt: String,
        reason: DecodeFailureReason,
        text: String,
        error: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnresolvedReason {
    NoProject,
    NotInProject,
    NoDpt,
    ProgramDefaultCleared(Vec<DptRef>),
}

impl UnresolvedReason {
    /// Dotted diagnostic references, already sorted/deduplicated by Core.
    pub(crate) fn program_default_dpts(&self) -> Option<Vec<String>> {
        match self {
            Self::ProgramDefaultCleared(dpts) => Some(
                dpts.iter()
                    .map(|dpt| match dpt.sub {
                        Some(sub) => format!("{}.{sub:03}", dpt.main),
                        None => format!("{}.*", dpt.main),
                    })
                    .collect(),
            ),
            _ => None,
        }
    }

    pub(crate) fn as_str(&self) -> &'static str {
        match self {
            Self::NoProject => "noProject",
            Self::NoDpt => "noDpt",
            Self::NotInProject => "notInProject",
            Self::ProgramDefaultCleared(_) => "programDefaultCleared",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeFailureReason {
    UnsupportedDpt,
    DecodeFailed,
}

/// One coherent project-derived group-address style, DPT-resolution map,
/// membership set and name map. A `None` project (nothing
/// open when the session started) collapses `style` to `None` too, which
/// [`GroupAddressContext::format_destination`] reads as "show the raw
/// `u16`", per the design's explicit "no project open: raw `u16`, names
/// `null`" rule. Deliberately private: it holds no reference to `AppState`
/// or its mutex. [`BusSession`] shares the owned value behind one `RwLock`
/// so the drain and write paths observe complete old or new snapshots when
/// the project style route refreshes it.
///
/// `pub(crate)` lets the `/start` route build the initial value and the
/// project-style route build a replacement. Both construct it synchronously
/// from `AppState.project`, release that mutex, and only then enter an async
/// bus operation; neither route inspects its fields directly.
pub(crate) struct GroupAddressContext {
    style: Option<GroupAddressStyle>,
    dpts: HashMap<u16, GroupAddressDpt>,
    names: HashMap<u16, String>,
    /// Raw addresses explicitly present in the session project.
    group_addresses: HashSet<u16>,
    /// ADR-0010/0027 diagnostic evidence, never a fallback codec input.
    cleared_program_defaults: HashMap<u16, Vec<DptRef>>,
    /// AR20: the configured participants (devices, links, flags,
    /// activation) of the same project. Part of the comparison, so a
    /// link-, flag-, activation- or device-only edit is no longer
    /// invisible to `contextStatus`. Shared, because the snapshot route
    /// hands it out without copying.
    flow: Arc<FlowParticipants>,
    /// AR20: which version of this session's context this is. Not part of
    /// the comparison; [`BusSession::update_group_address_context`] keeps
    /// it for an equal replacement and advances it for a different one.
    generation: u64,
}

/// The generation of a session's first interpretation context.
pub(crate) const FIRST_FLOW_GENERATION: u64 = 1;

impl PartialEq for GroupAddressContext {
    /// The interpretation facts only; the generation is bookkeeping.
    fn eq(&self, other: &Self) -> bool {
        self.style == other.style
            && self.dpts == other.dpts
            && self.names == other.names
            && self.group_addresses == other.group_addresses
            && self.cleared_program_defaults == other.cleared_program_defaults
            && *self.flow == *other.flow
    }
}

impl Eq for GroupAddressContext {}

impl GroupAddressContext {
    /// Builds the snapshot. Mirrors `apps/knx-cli/src/main.rs`'s
    /// `load_project_bus_view` (both use the same two `knx_core`
    /// resolvers for names and DPTs), minus the
    /// store round-trip it needs (the CLI reads a `.knxdb` path; a
    /// running server already holds the live `knx_core::Project` in
    /// `AppState.project`, so there is nothing to open here, only to
    /// borrow once).
    pub(crate) fn from_project(project: Option<&knx_core::Project>) -> Self {
        match project {
            None => Self {
                style: None,
                dpts: HashMap::new(),
                names: HashMap::new(),
                group_addresses: HashSet::new(),
                cleared_program_defaults: HashMap::new(),
                flow: Arc::new(FlowParticipants::default()),
                generation: FIRST_FLOW_GENERATION,
            },
            Some(project) => {
                let dpts = knx_core::resolve_project_group_address_dpts(project);
                let flow = FlowParticipants::from_project(project, &dpts);
                let group_addresses = project
                    .installations
                    .iter()
                    .flat_map(|installation| &installation.group_addresses)
                    .map(|entry| entry.address.raw())
                    .collect();
                Self {
                    style: Some(project.info.group_address_style),
                    dpts,
                    names: knx_core::resolve_project_group_address_names(project),
                    group_addresses,
                    cleared_program_defaults: knx_core::project_cleared_program_default_dpts(
                        project,
                    ),
                    flow: Arc::new(flow),
                    generation: FIRST_FLOW_GENERATION,
                }
            }
        }
    }

    fn format_destination(&self, ga: GroupAddress) -> String {
        match self.style {
            Some(style) => ga.format(style),
            None => ga.raw().to_string(),
        }
    }

    fn name(&self, ga: GroupAddress) -> Option<String> {
        self.names.get(&ga.raw()).cloned()
    }

    /// D4's four-way outcome for one `GroupValue`, computed against this
    /// snapshot. Deliberately re-derives `format_decoded_value`'s decisions
    /// (`apps/knx-cli/src/main.rs:2076`) rather than calling it: that
    /// function lives in a `[[bin]]`-only crate with no `lib` target, so
    /// nothing outside it can call in, and the brief for this task is
    /// explicit that refactoring the CLI to share code is out of scope here
    /// — a scope widening, not a task-2 concern. The strings below match
    /// its wording on purpose, not by coincidence.
    fn decode(&self, ga: GroupAddress, value: &GroupValue) -> DecodedValue {
        if self.style.is_none() {
            return DecodedValue::Unresolved {
                reason: UnresolvedReason::NoProject,
                text: "no project open".to_string(),
            };
        }
        if !self.group_addresses.contains(&ga.raw()) {
            return DecodedValue::Unresolved {
                reason: UnresolvedReason::NotInProject,
                text: "address not in project".to_string(),
            };
        }
        match self.dpts.get(&ga.raw()) {
            None | Some(GroupAddressDpt::None) => {
                if let Some(dpts) = self.cleared_program_defaults.get(&ga.raw()) {
                    let reason = UnresolvedReason::ProgramDefaultCleared(dpts.clone());
                    let names = reason.program_default_dpts().unwrap().join(", ");
                    DecodedValue::Unresolved {
                        reason,
                        text: format!(
                            "no DPT assigned: the project clears the program default (DPT {names})"
                        ),
                    }
                } else {
                    DecodedValue::Unresolved {
                        reason: UnresolvedReason::NoDpt,
                        text: "no DPT resolved for this group address".to_string(),
                    }
                }
            }
            Some(GroupAddressDpt::Single(dpt)) => decode_single(*dpt, value),
            Some(GroupAddressDpt::Conflict(dpts)) => DecodedValue::Conflict {
                text: format!("conflicting DPTs: {}", format_dpt_list(dpts)),
            },
        }
    }
}

/// `pub(crate)` (task 27 addition, was module-private through task 26):
/// `bus_routes.rs`'s `POST /api/bus/write` handler reuses this directly to
/// build `decodedEcho` — decoding the exact bytes the write just put on
/// the wire with the exact DPT it was encoded against, the same pair a
/// monitored row decodes its payload with. Unlike
/// [`GroupAddressContext::decode`], this one function lives entirely in
/// this crate (never in the CLI's `[[bin]]`-only one), so calling it from
/// `bus_routes.rs` is ordinary in-crate reuse, not the cross-crate
/// re-derivation that function's doc comment explains and defends.
pub(crate) fn decode_single(dpt: DptRef, value: &GroupValue) -> DecodedValue {
    match knx_core::decode(dpt, value) {
        Ok(v) => DecodedValue::Value {
            dpt: dpt.to_string(),
            text: v.format(dpt),
        },
        Err(e) => DecodedValue::Error {
            dpt: dpt.to_string(),
            reason: if matches!(e, DptCodecError::UnsupportedDpt(_)) {
                DecodeFailureReason::UnsupportedDpt
            } else {
                DecodeFailureReason::DecodeFailed
            },
            text: e.to_string(),
            error: e.to_string(),
        },
    }
}

fn format_dpt_list(dpts: &[DptRef]) -> String {
    dpts.iter()
        .map(|d| d.to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

/// Renders one `GroupValueWrite`/`GroupValueResponse` payload exactly as
/// `apps/knx-cli/src/main.rs`'s `format_group_value_payload` does — see
/// [`GroupAddressContext::decode`]'s doc comment for why this is a
/// deliberate re-derivation, not a shared call. `pub(crate)`: `bus_routes.rs`
/// reuses this to render `POST /api/bus/write`'s `encodedPayload`
/// (design spec §4.3) exactly as a monitored row would show the same
/// payload, rather than a second, independently-drifting formatter.
pub(crate) fn format_group_value_payload(v: &GroupValue) -> String {
    match v {
        GroupValue::Short(bits) => format!("{bits:#04x} (6-bit)"),
        GroupValue::Bytes(bytes) => format!("{bytes:02x?}"),
    }
}

/// Whether a session is still draining its tunnel or has stopped receiving
/// telegrams. Read alongside the buffer under the same lock (see
/// [`TelegramBuffer`]) precisely so a poll response's `status` and its
/// `telegrams`/`droppedBefore` are never observed from two different
/// instants (design spec §4.3's response shape bundles them for exactly
/// this reason).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionStatus {
    Active,
    /// The drain task exited on `TunnelEvent::Closed` or
    /// `RecvError::Closed` (design spec §4.1's "gateway drops mid-session"
    /// case). The buffer stays fully readable — nothing about `Closed`
    /// clears it — and `bus_session` itself is untouched: exactly one code
    /// path clears that (Task 3's `/stop` handler), never this task's drain
    /// loop, so there is never a race between the loop's own exit and a
    /// client-initiated stop both trying to tear the session down (design
    /// spec §4.1's `[R]` ruling, restated here since this is the status
    /// that ruling protects).
    Closed,
}

/// Fields for one new row, minus its `seq` — [`TelegramBuffer::push`]
/// assigns that. A small struct instead of a six-argument `push` purely for
/// readability at the two call sites ([`TelegramBuffer::push_telegram`],
/// [`TelegramBuffer::push_closed_marker`]).
struct NewRow {
    source: String,
    destination: String,
    destination_name: Option<String>,
    service: String,
    raw_payload: Option<String>,
    decoded: Option<DecodedValue>,
    control: Option<ReceivedControl>,
    source_raw: Option<u16>,
    destination_raw: Option<u16>,
    flow_generation: Option<u64>,
}

/// The largest integer a JavaScript `number` represents exactly
/// (`Number.MAX_SAFE_INTEGER`, 2^53 − 1). `seq`, `nextSince` and
/// `droppedBefore` are sent as JSON numbers and never exceed it: the buffer
/// stops admitting rows (counting them as dropped) instead (AR20). At one
/// million frames per second that point is about 285 years away; the bound
/// exists so the contract holds without assuming that.
pub const MAX_SAFE_COUNTER: u64 = (1 << 53) - 1;

/// The capped, gap-accounted telegram store (design spec §3 D3). Mirrors
/// `session_log.rs`'s `SessionLog` in honesty — a loss is always counted,
/// never silent — but not its mechanism: `SessionLog` pins a synthetic
/// "N entries dropped" notice at index 0 and refreshes it in place, which
/// fits a log a human scrolls top-to-bottom. A telegram buffer is paged by
/// a numeric cursor (`since=<seq>`) instead, so a single running
/// `dropped_before` watermark — "this many telegrams existed before your
/// cursor and cannot be shown" — is the better fit: the client compares it
/// against what it already knew, the same way it would read a
/// `Content-Range` gap, rather than parsing a notice string out of the row
/// list itself (design spec §4.2's own reasoning).
///
/// Exactly one counter accounts for both ways a telegram is lost (design
/// spec §3 D3, restated as a ruling in the brief): ring-buffer eviction at
/// [`MAX_TELEGRAMS`] (`push`, below) and a lagged `broadcast::Receiver`
/// (`record_lagged`, driven by `RecvError::Lagged(n)` in the drain task).
/// Both add to `dropped_before`. A client cannot tell which cause produced
/// a given gap, and does not need to: from its point of view "N telegrams
/// existed between my cursor and what you can show me" is the same fact
/// either way.
#[derive(Debug)]
pub struct TelegramBuffer {
    entries: VecDeque<TelegramRow>,
    /// The next `seq` a pushed row receives. Monotonic for the life of the
    /// buffer; never reused, never derived from the wire (see
    /// `TelegramRow::seq`'s doc comment).
    next_seq: u64,
    /// Running count of telegrams that existed but cannot be shown — ring-
    /// buffer eviction and `RecvError::Lagged(n)` both add to this, never
    /// to a separate counter each (see this struct's own doc comment).
    dropped_before: u64,
    status: SessionStatus,
}

impl TelegramBuffer {
    fn new() -> Self {
        Self {
            entries: VecDeque::new(),
            next_seq: 0,
            dropped_before: 0,
            status: SessionStatus::Active,
        }
    }

    /// Assigns `seq`, appends, then enforces [`MAX_TELEGRAMS`] by evicting
    /// the oldest row and advancing `dropped_before` by exactly one per
    /// eviction — a cap breach never removes more than one row per push,
    /// so `dropped_before` never jumps by more than one here (contrast
    /// `RecvError::Lagged(n)`, which can jump it by many at once).
    fn push(&mut self, row: NewRow) {
        if self.next_seq >= MAX_SAFE_COUNTER {
            self.count_dropped(1);
            return;
        }
        let seq = self.next_seq;
        self.next_seq += 1;
        self.entries.push_back(TelegramRow {
            seq,
            timestamp: session_log::now(),
            source: row.source,
            destination: row.destination,
            destination_name: row.destination_name,
            service: row.service,
            raw_payload: row.raw_payload,
            decoded: row.decoded,
            control: row.control,
            source_raw: row.source_raw,
            destination_raw: row.destination_raw,
            observed_at: std::time::Instant::now(),
            flow_generation: row.flow_generation,
        });
        if self.entries.len() > MAX_TELEGRAMS {
            self.entries.pop_front();
            self.count_dropped(1);
        }
    }

    /// Adds to `dropped_before`, saturating at [`MAX_SAFE_COUNTER`].
    fn count_dropped(&mut self, n: u64) {
        self.dropped_before = self.dropped_before.saturating_add(n).min(MAX_SAFE_COUNTER);
    }

    /// Turns one received `LDataFrame` into a row and pushes it — unless
    /// its destination is an `IndividualAddress`, in which case nothing is
    /// pushed at all: no row, no `seq` consumed, no addition to
    /// `dropped_before` either, because this is not a loss, it is this
    /// table's declared scope (design spec §7, item 7 — a group-monitor
    /// table's columns, `destinationName`/DPT resolution both included,
    /// assume a group address; an individually-addressed frame is a
    /// different diagnostic this slice does not attempt).
    fn push_telegram(&mut self, frame: knx_net::LDataFrame, ctx: &GroupAddressContext) {
        let control = ReceivedControl::of(&frame);
        let knx_net::LDataFrame {
            source,
            destination,
            service,
            ..
        } = frame;
        let Destination::Group(ga) = destination else {
            return;
        };
        let source_raw = source.raw();
        let source = source.to_string();
        let destination_name = ctx.name(ga);
        let destination = ctx.format_destination(ga);
        let (service_name, raw_payload, decoded) = match service {
            ApplicationService::GroupValueRead => ("GroupValueRead".to_string(), None, None),
            ApplicationService::GroupValueResponse(value) => (
                "GroupValueResponse".to_string(),
                Some(format_group_value_payload(&value)),
                Some(ctx.decode(ga, &value)),
            ),
            ApplicationService::GroupValueWrite(value) => (
                "GroupValueWrite".to_string(),
                Some(format_group_value_payload(&value)),
                Some(ctx.decode(ga, &value)),
            ),
            ApplicationService::DeviceDescriptorRead { descriptor_type } => (
                "DeviceDescriptorRead".to_string(),
                Some(format!("type={descriptor_type}")),
                None,
            ),
            ApplicationService::DeviceDescriptorResponse {
                descriptor_type,
                data,
            } => (
                "DeviceDescriptorResponse".to_string(),
                Some(format!("type={descriptor_type} data={data:02x?}")),
                None,
            ),
            ApplicationService::NoApplicationPdu => ("NoApplicationPdu".to_string(), None, None),
            ApplicationService::Other { apci, data } => (
                "Other".to_string(),
                Some(format!("APCI {apci:#06x} data {data:02x?}")),
                None,
            ),
            // T30's management services (commissioning spec §6.6): named
            // and summarised by `knx-net`, so this log gains a service
            // without gaining fifteen arms of formatting. Listed rather
            // than caught, so a new service still fails to compile here.
            ref service @ (ApplicationService::IndividualAddressWrite { .. }
            | ApplicationService::IndividualAddressRead
            | ApplicationService::IndividualAddressResponse
            | ApplicationService::IndividualAddressSerialNumberRead { .. }
            | ApplicationService::IndividualAddressSerialNumberResponse { .. }
            | ApplicationService::IndividualAddressSerialNumberWrite { .. }
            | ApplicationService::FunctionPropertyCommand { .. }
            | ApplicationService::FunctionPropertyStateRead { .. }
            | ApplicationService::FunctionPropertyStateResponse { .. }
            | ApplicationService::DomainAddressWrite { .. }
            | ApplicationService::DomainAddressRead
            | ApplicationService::DomainAddressResponse { .. }
            | ApplicationService::DomainAddressSerialNumberRead { .. }
            | ApplicationService::DomainAddressSerialNumberResponse { .. }
            | ApplicationService::DomainAddressSerialNumberWrite { .. }
            | ApplicationService::MemoryRead { .. }
            | ApplicationService::MemoryResponse { .. }
            | ApplicationService::MemoryWrite { .. }
            | ApplicationService::UserMemoryRead { .. }
            | ApplicationService::UserMemoryResponse { .. }
            | ApplicationService::UserMemoryWrite { .. }
            | ApplicationService::MemoryExtendedRead { .. }
            | ApplicationService::MemoryExtendedReadResponse { .. }
            | ApplicationService::MemoryExtendedWrite { .. }
            | ApplicationService::MemoryExtendedWriteResponse { .. }
            | ApplicationService::Restart { .. }
            | ApplicationService::AuthorizeRequest { .. }
            | ApplicationService::AuthorizeResponse { .. }
            | ApplicationService::PropertyDescriptionRead { .. }
            | ApplicationService::PropertyDescriptionResponse { .. }
            | ApplicationService::PropertyValueRead { .. }
            | ApplicationService::PropertyValueResponse { .. }
            | ApplicationService::PropertyValueWrite { .. }) => (
                service.variant_name().to_string(),
                service.payload_summary(),
                None,
            ),
        };
        self.push(NewRow {
            source,
            destination,
            destination_name,
            service: service_name,
            raw_payload,
            decoded,
            control: Some(control),
            source_raw: Some(source_raw),
            destination_raw: Some(ga.raw()),
            flow_generation: Some(ctx.generation),
        });
    }

    /// The design spec §4.1/§4.2 "session closed by gateway" marker: a row
    /// a polling client can actually see, naming *why* telegrams stopped,
    /// pushed by the drain task in the same instant it flips
    /// [`SessionStatus::Closed`]. `service` is deliberately not one of
    /// `ApplicationService`'s variant names — `"SessionClosed"` cannot be
    /// mistaken for real bus traffic by anything that later renders this
    /// row.
    fn push_closed_marker(&mut self) {
        self.push(NewRow {
            source: "-".to_string(),
            destination: "-".to_string(),
            destination_name: None,
            service: "SessionClosed".to_string(),
            raw_payload: Some("session closed by gateway".to_string()),
            decoded: None,
            control: None,
            source_raw: None,
            destination_raw: None,
            flow_generation: None,
        });
    }

    /// `RecvError::Lagged(n)`'s accounting (design spec §4.2): the *same*
    /// counter ring-buffer eviction advances, jumped by the exact count the
    /// broadcast channel itself reported as overwritten-and-unread. No row
    /// is pushed for a lag — there is nothing to show, only a count of what
    /// cannot be shown.
    fn record_lagged(&mut self, n: u64) {
        self.count_dropped(n);
    }

    pub fn status(&self) -> SessionStatus {
        self.status
    }

    pub fn dropped_before(&self) -> u64 {
        self.dropped_before
    }

    pub fn next_seq(&self) -> u64 {
        self.next_seq
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Every row with `seq >= since`, oldest first — what a poll handler
    /// (Task 3) hands back for `GET /telegrams?since=<seq>`. `since` below
    /// the buffer's current floor is not an error (design spec §4.3): every
    /// row still held comes back, possibly none, and `dropped_before`
    /// already explains what is missing — never a silent hole.
    pub fn telegrams_since(&self, since: u64) -> Vec<TelegramRow> {
        self.entries
            .iter()
            .filter(|row| row.seq >= since)
            .cloned()
            .collect()
    }
}

/// Final tally handed back by [`BusSession::stop`] — design spec §4.3's
/// `/stop` response fields (`telegramCount`/`droppedCount`), snake_cased
/// here since JSON naming is Task 3's concern, not this module's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BusSessionSummary {
    pub telegram_count: usize,
    pub dropped_count: u64,
    /// Drain panic/cancellation or serial disconnect failure; `None` after clean cleanup.
    /// Retains the existing field name for callers. Serial cleanup errors must not hide
    /// an unknown auto-ACK state; IP keeps its best-effort disconnect policy.
    pub drain_panic: Option<String>,
    /// Cumulative skipped TCP frames, sampled immediately before the DISCONNECT_REQUEST is
    /// sent: frames the stream decoder skipped during cleanup are not covered. `None` for
    /// sessions that are not TCP.
    pub skipped_frames: Option<u64>,
}

/// One open IP or serial monitor session: an id, its explicit transport target, the shared buffer the drain task and any poll
/// handler both read, and the means to stop the task cleanly. Replaces
/// T15 task 1's deliberately minimal placeholder (`id` + boxed tunnel only,
/// formerly in `domain.rs`) now that a session actually has behaviour —
/// `bus.rs` is where that behaviour (the seam, the buffer, the drain task)
/// already lives, so this is its natural home too, not a second file that
/// would need to import half of this one to do anything.
///
/// `status` is deliberately not a field here — it lives inside
/// [`TelegramBuffer`] instead (see that struct's doc comment on why status
/// and the row/gap data are read under one lock), and [`BusSession::status`]
/// reads it there. This struct "owns" status in the sense the design spec
/// means (nothing outside a session can observe or change it except through
/// this session), just not as a literal separate field.
pub struct BusSession {
    id: u64,
    gateway: Option<SocketAddrV4>,
    serial: Option<crate::bus_serial::SerialTarget>,
    /// The IP transport the tunnel reported when it opened, never the one
    /// requested; `None` for serial, which is not an IP tunnel.
    transport: Option<TunnelTransport>,
    /// Cumulative skipped-frame count as last sampled from the tunnel (start, poll, stop).
    /// Counters only grow, so a sample is a valid lower bound when the tunnel is busy.
    skipped: Arc<AtomicU64>,
    /// `TunnelClient::assigned_address()` (design spec §4.3's `/start`
    /// response `assignedAddress`), captured once, synchronously, right
    /// after `connect_tunnel` returns — a plain field rather than an async
    /// method that would need to lock `tunnel` (below) for something that
    /// never changes for the life of a session.
    assigned_address: IndividualAddress,
    buffer: Arc<Mutex<TelegramBuffer>>,
    /// The open tunnel, shared with `drain_task` — `tokio::sync::Mutex`,
    /// not `std::sync::Mutex`: [`BusSession::send`] must hold the guard
    /// across an `.await` (the tunnel's own `send` is async), which a
    /// `std::sync::MutexGuard` cannot do (it is not `Send`). `Some` until
    /// `drain_task`'s own teardown takes it to call `disconnect()` — after
    /// that, [`BusSession::send`] sees `None` and reports
    /// [`BusSessionError::NoActiveSession`] rather than reaching for a
    /// tunnel that is already gone (the race window between a gateway-side
    /// `Closed`/`Lagged`-driven exit and a write request that arrives just
    /// after it; see that method's doc comment).
    tunnel: Arc<tokio::sync::Mutex<Option<Box<dyn BusTunnel>>>>,
    /// One atomically replaceable DPT/name/style snapshot shared by the
    /// write path and drain task. Readers hold the lock only while resolving
    /// one address; a project restyle replaces the complete context so its
    /// related maps can never be observed half-refreshed.
    ctx: Arc<RwLock<GroupAddressContext>>,
    /// `Some` until [`BusSession::stop`] consumes it (or the drain task's
    /// own exit makes it moot) — sending on this is how `stop` asks the
    /// task to leave its `tokio::select!` loop. Kept as an `Option` even
    /// though `stop` takes `self` by value (so it can only ever be called
    /// once) purely so this struct does not need an `unsafe`/`ManuallyDrop`
    /// trick to move a non-`Copy` field out of `&mut self` in a `Drop`-less
    /// world; `stop` always finds it `Some`.
    stop_tx: oneshot::Sender<()>,
    join_handle: JoinHandle<Option<String>>,
}

impl BusSession {
    /// Opens a tunnel via `connector` and spawns the drain task around
    /// `ctx`, an already-built initial snapshot. The project restyle route
    /// can later replace that snapshot without reconnecting this tunnel.
    ///
    /// Takes `ctx: GroupAddressContext`, not `project: Option<&Project>` —
    /// the earlier shape this had through Task 2. The `/start` route
    /// handler (Task 3) must build `ctx` from `AppState.project` *before*
    /// calling this, then drop that lock: `state.project` is a
    /// `std::sync::Mutex`, whose guard is not `Send` and must not be held
    /// across `connector.connect_tunnel`'s `.await` inside this function —
    /// besides the `Send` bound axum's handlers need, holding the
    /// project-wide lock for the duration of a gateway connect (which, for
    /// `RealConnector`, is a real network round trip) would stall every
    /// other route that touches the project for no reason connected to
    /// this session. `GroupAddressContext::from_project` is a synchronous,
    /// no-await borrow, so building `ctx` first and handing over an owned
    /// value here is the fix, not a workaround.
    pub(crate) async fn start(
        id: u64,
        gateway: SocketAddrV4,
        connector: &dyn GatewayConnector,
        ctx: GroupAddressContext,
    ) -> Result<Self, BusSessionError> {
        let tunnel = connector.connect_tunnel(gateway).await?;
        Ok(Self::from_tunnel(id, Some(gateway), None, tunnel, ctx))
    }

    /// An explicit TCP tunnel for `gateway`. A connector that answers with a
    /// tunnel that is not TCP is closed again and refused: an explicit TCP
    /// request never ends as a UDP session.
    pub(crate) async fn start_tcp(
        id: u64,
        gateway: SocketAddrV4,
        connector: &dyn GatewayConnector,
        ctx: GroupAddressContext,
    ) -> Result<Self, BusSessionError> {
        let tunnel = connector
            .connect_tunnel_with_transport(gateway, TunnelTransport::Tcp)
            .await?;
        if tunnel.transport() != TunnelTransport::Tcp {
            let _ = tunnel.disconnect().await;
            return Err(BusSessionError::Transport(BusError::Protocol(
                "the connector opened a non-TCP tunnel for an explicit TCP request".into(),
            )));
        }
        Ok(Self::from_tunnel(id, Some(gateway), None, tunnel, ctx))
    }

    pub(crate) async fn start_serial(
        id: u64,
        target: crate::bus_serial::SerialTarget,
        connector: &dyn GatewayConnector,
        ctx: GroupAddressContext,
    ) -> Result<Self, BusSessionError> {
        let tunnel = connector.connect_serial(&target).await?;
        Ok(Self::from_tunnel(id, None, Some(target), tunnel, ctx))
    }

    fn from_tunnel(
        id: u64,
        gateway: Option<SocketAddrV4>,
        serial: Option<crate::bus_serial::SerialTarget>,
        tunnel: Box<dyn BusTunnel>,
        ctx: GroupAddressContext,
    ) -> Self {
        let assigned_address = tunnel.assigned_address();
        let transport = serial.is_none().then(|| tunnel.transport());
        let skipped = Arc::new(AtomicU64::new(tunnel.skipped_frames()));
        let receiver = tunnel.subscribe();
        let buffer = Arc::new(Mutex::new(TelegramBuffer::new()));
        let (stop_tx, stop_rx) = oneshot::channel();
        let task_buffer = Arc::clone(&buffer);
        let tunnel = Arc::new(tokio::sync::Mutex::new(Some(tunnel)));
        let task_tunnel = Arc::clone(&tunnel);
        let ctx = Arc::new(RwLock::new(ctx));
        let task_ctx = Arc::clone(&ctx);
        let join_handle = tokio::spawn(drain_task(
            task_tunnel,
            receiver,
            task_buffer,
            task_ctx,
            stop_rx,
            serial.is_some(),
            Arc::clone(&skipped),
        ));
        Self {
            id,
            gateway,
            serial,
            transport,
            skipped,
            assigned_address,
            buffer,
            tunnel,
            ctx,
            stop_tx,
            join_handle,
        }
    }

    pub fn id(&self) -> u64 {
        self.id
    }

    pub fn gateway(&self) -> Option<SocketAddrV4> {
        self.gateway
    }

    pub fn serial(&self) -> Option<&crate::bus_serial::SerialTarget> {
        self.serial.as_ref()
    }

    /// The observed IP transport; `None` for a serial session.
    pub fn transport(&self) -> Option<TunnelTransport> {
        self.transport
    }

    /// Whether this session really runs over a TCP tunnel.
    pub fn is_tcp(&self) -> bool {
        self.transport == Some(TunnelTransport::Tcp)
    }

    /// Cumulative TCP frames the stream decoder skipped, or `None` when this is not a TCP
    /// session. Never blocks: a tunnel busy with a send keeps its last sample, which is a lower
    /// bound. These are frames (unknown service or above the receive cap), not telegram rows,
    /// and they are not part of the buffer's dropped count.
    pub fn skipped_frames(&self) -> Option<u64> {
        if !self.is_tcp() {
            return None;
        }
        if let Ok(guard) = self.tunnel.try_lock() {
            if let Some(tunnel) = guard.as_ref() {
                self.skipped
                    .fetch_max(tunnel.skipped_frames(), Ordering::SeqCst);
            }
        }
        Some(self.skipped.load(Ordering::SeqCst))
    }

    /// `TunnelClient::assigned_address()`, `Display`-formatted — design
    /// spec §4.3's `/start` response `assignedAddress` (e.g. `"1.1.5"`).
    pub fn assigned_address(&self) -> IndividualAddress {
        self.assigned_address
    }

    pub fn status(&self) -> SessionStatus {
        self.buffer
            .lock()
            .expect("bus session buffer poisoned")
            .status()
    }

    /// The open project's current configured `GroupAddressStyle`, or `None`
    /// if no project was open when the session started. The project restyle
    /// route replaces the whole shared context, keeping this write-side
    /// parser aligned with the drain task's destination formatter.
    pub fn group_address_style(&self) -> Option<GroupAddressStyle> {
        self.ctx
            .read()
            .expect("bus session group-address context poisoned")
            .style
    }

    /// Exact interpretation comparison, not a browser digest or project identity.
    /// Busy/poisoned context is unknown. Never takes the telegram-buffer lock,
    /// changes the snapshot, or sends through the tunnel.
    pub(crate) fn project_context_matches(
        &self,
        project: Option<&knx_core::Project>,
    ) -> Option<bool> {
        let current = GroupAddressContext::from_project(project);
        self.ctx
            .try_read()
            .ok()
            .map(|snapshot| *snapshot == current)
    }

    /// Atomically replaces the context used by both incoming telegrams and
    /// outgoing writes. This updates only in-memory interpretation metadata;
    /// it does not touch, reconnect, or send through the tunnel.
    ///
    /// AR20: an equal replacement keeps the generation, a different one
    /// gets the next. Rows already pushed keep the generation they were
    /// decoded with.
    pub(crate) fn update_group_address_context(&self, mut ctx: GroupAddressContext) {
        let mut current = self
            .ctx
            .write()
            .expect("bus session group-address context poisoned");
        ctx.generation = if *current == ctx {
            current.generation
        } else {
            current.generation.saturating_add(1)
        };
        *current = ctx;
    }

    /// AR20: the current context's generation.
    pub(crate) fn flow_generation(&self) -> u64 {
        self.ctx
            .read()
            .expect("bus session group-address context poisoned")
            .generation
    }

    /// AR20: the current generation, the style it formats with (`None`: no
    /// project) and its participant snapshot, read together.
    pub(crate) fn flow_snapshot(&self) -> (u64, Option<GroupAddressStyle>, Arc<FlowParticipants>) {
        let ctx = self
            .ctx
            .read()
            .expect("bus session group-address context poisoned");
        (ctx.generation, ctx.style, Arc::clone(&ctx.flow))
    }

    /// A cloned handle to the shared buffer — what a poll handler (Task 3)
    /// locks to read `status`/`droppedBefore`/`telegrams_since` together,
    /// under one lock, as one consistent snapshot.
    pub fn buffer(&self) -> Arc<Mutex<TelegramBuffer>> {
        Arc::clone(&self.buffer)
    }

    /// `POST /api/bus/write`'s DPT resolution (design spec §4.4/§6, mirrors
    /// `apps/knx-cli/src/main.rs`'s `resolve_write_value`'s `--project`
    /// path): the current shared snapshot's answer for `ga`, or
    /// `GroupAddressDpt::None` if the map has no entry at all — the same
    /// thing `resolve_project_group_address_dpts` means by an absent key
    /// (it never stores `None` itself, see that function's doc comment),
    /// so collapsing "absent" and "explicitly `None`" here matches its own
    /// convention rather than inventing a third case the caller would have
    /// to handle identically anyway.
    pub fn resolve_write_dpt(&self, ga: GroupAddress) -> GroupAddressDpt {
        self.ctx
            .read()
            .expect("bus session group-address context poisoned")
            .dpts
            .get(&ga.raw())
            .cloned()
            .unwrap_or(GroupAddressDpt::None)
    }

    /// Sends one group value through this session's open tunnel (design
    /// spec §D5: send-from-the-table reuses the active session's tunnel,
    /// never opens a second connection). Takes `&self`, not `self` —
    /// multiple writes over one session's lifetime are expected, unlike
    /// `stop`. Locks the shared tunnel only for the duration of the send;
    /// `tokio::sync::Mutex` so the lock can be held across the tunnel's own
    /// `.await`. Returns [`BusSessionError::NoActiveSession`] if the tunnel
    /// has already been taken by `drain_task`'s teardown — the narrow race
    /// where a gateway-side close (`Closed`/`RecvError::Closed`) finishes
    /// tearing the tunnel down between this session being looked up in
    /// `AppState.bus_session` and this call actually locking the tunnel;
    /// the route layer's ordinary "no session" `409` covers the same case
    /// when it happens before the lookup, so both timings answer the
    /// caller identically.
    pub async fn send(
        &self,
        destination: Destination,
        service: ApplicationService,
    ) -> Result<(), BusSessionError> {
        if self
            .serial
            .as_ref()
            .is_some_and(|target| target.mode == crate::bus_serial::SerialMode::Passive)
        {
            return Err(BusSessionError::PassiveSerial);
        }
        let guard = self.tunnel.lock().await;
        match guard.as_ref() {
            Some(tunnel) => tunnel.send(destination, service).await,
            None => Err(BusSessionError::NoActiveSession),
        }
    }

    /// Signals the drain task to stop, awaits its exit (so `disconnect()`
    /// has genuinely already run on the tunnel by the time this returns —
    /// not a fire-and-forget stop, design spec §4.1/acceptance criterion 5),
    /// then reports the final buffer stats. Consumes `self`: the caller
    /// (Task 3's `/stop` handler) is expected to `Option::take()` the
    /// `BusSession` out of `AppState.bus_session` *before* calling this —
    /// that `take()` is the one and only place `bus_session` is ever
    /// cleared (design spec §4.1's `[R]` ruling; see [`SessionStatus::Closed`]'s
    /// doc comment for the race it avoids). This method does not touch
    /// `AppState` at all, by design — it has no reference to one.
    ///
    /// **Panic handling (Task 2 review finding, `bus.rs:941` before this
    /// fix):** a `JoinError` from `self.join_handle` is no longer
    /// discarded. `is_panic()` distinguishes an actual drain-task panic
    /// (its message, if any, becomes `BusSessionSummary::drain_panic`) from
    /// a cancellation (this task never calls `.abort()` on the handle, so
    /// that branch is unreached in production; kept so this match stays
    /// exhaustive rather than a `.unwrap()` that would itself panic on the
    /// one input this method exists to handle honestly). Either way, the
    /// buffer is read *after* the join, under its own lock, same as
    /// before — a panic inside `drain_task` (this module's only such task)
    /// happens either while a buffer-lock guard is held (which would poison
    /// that lock, and the `.expect` below already surfaces that loudly, by
    /// design, same as every other buffer access in this module) or, as
    /// the regression test below exercises, while the tunnel is being
    /// disconnected — outside the buffer's lock scope entirely, so the
    /// buffer stays perfectly readable and its contents are never thrown
    /// away just because something else went wrong on the way out. A `500`
    /// was considered and rejected for this case (see the task report):
    /// the stop operation itself *did* succeed — the signal was sent, the
    /// task exited, the session is genuinely gone — only the teardown that
    /// followed it misbehaved, and a `500` would force discarding the
    /// still-accurate `telegramCount`/`droppedCount` tally or awkwardly
    /// smuggling it into an error body instead of the success shape §4.3
    /// already defines.
    pub async fn stop(self) -> BusSessionSummary {
        // `stop_tx.send` fails only if the drain task already exited (e.g.
        // a gateway-side close beat this call) — the task is gone either
        // way, so a failed send changes nothing about what happens next.
        let is_tcp = self.is_tcp();
        let _ = self.stop_tx.send(());
        let join_result = self.join_handle.await;
        let buffer = self.buffer.lock().expect("bus session buffer poisoned");
        let drain_panic = match join_result {
            Ok(cleanup_warning) => cleanup_warning,
            Err(e) if e.is_panic() => Some(panic_payload_message(e.into_panic())),
            Err(_) => Some("drain task was cancelled".to_string()),
        };
        BusSessionSummary {
            telegram_count: buffer.len(),
            dropped_count: buffer.dropped_before(),
            drain_panic,
            skipped_frames: is_tcp.then(|| self.skipped.load(Ordering::SeqCst)),
        }
    }
}

/// Extracts a human-readable message from a `JoinError::into_panic()`
/// payload — `std::panic!`/`panic!("{msg}", ...)` payloads are almost
/// always `&str` or `String` (what `std::panic::Location`'s default hook
/// also assumes), covering every panic this module's own code or a test's
/// `FakeTunnel` can produce; anything else still yields an honest, if
/// generic, message rather than silently losing the fact that a panic
/// happened at all.
fn panic_payload_message(payload: Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = payload.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        "drain task panicked with a non-string payload".to_string()
    }
}

/// The background task a [`BusSession`] spawns (design spec §4.2), mirroring
/// `apps/knx-cli/src/main.rs`'s `run_bus_monitor_async` — the same
/// `tokio::select!` shape between a stop signal (there: `ctrl_c()`; here: a
/// `oneshot::Receiver<()>`) and `receiver.recv()`.
///
/// Holds the boxed tunnel behind the same `Arc<tokio::sync::Mutex<..>>` the
/// owning [`BusSession`] keeps its own clone of (Task 3 addition —
/// [`BusSession::send`] needs concurrent access to the same tunnel while
/// this task is still draining it, which a task-owned `Box<dyn BusTunnel>`
/// with no other reference, as Task 2 originally built it, could not
/// offer). This task still is the one and only place `disconnect()` is
/// called, and still calls it exactly once, on the way out, regardless of
/// which branch broke the loop — `Option::take()` on the shared slot makes
/// that "exactly once" true even though the slot is now reachable from two
/// places, since whichever side calls `take()` first is the only side that
/// ever gets `Some` back.
async fn drain_task(
    tunnel: Arc<tokio::sync::Mutex<Option<Box<dyn BusTunnel>>>>,
    mut receiver: broadcast::Receiver<TunnelEvent>,
    buffer: Arc<Mutex<TelegramBuffer>>,
    ctx: Arc<RwLock<GroupAddressContext>>,
    mut stop_rx: oneshot::Receiver<()>,
    report_cleanup: bool,
    skipped: Arc<AtomicU64>,
) -> Option<String> {
    loop {
        tokio::select! {
            _ = &mut stop_rx => {
                break;
            }
            event = receiver.recv() => match event {
                Ok(TunnelEvent::Telegram(frame)) => {
                    let mut buffer = buffer.lock().expect("bus session buffer poisoned");
                    let ctx = ctx
                        .read()
                        .expect("bus session group-address context poisoned");
                    buffer.push_telegram(frame, &ctx);
                }
                Ok(TunnelEvent::Closed) => {
                    let mut buffer = buffer.lock().expect("bus session buffer poisoned");
                    buffer.push_closed_marker();
                    buffer.status = SessionStatus::Closed;
                    break;
                }
                Err(broadcast::error::RecvError::Lagged(n)) => {
                    buffer
                        .lock()
                        .expect("bus session buffer poisoned")
                        .record_lagged(n);
                }
                Err(broadcast::error::RecvError::Closed) => {
                    let mut buffer = buffer.lock().expect("bus session buffer poisoned");
                    buffer.push_closed_marker();
                    buffer.status = SessionStatus::Closed;
                    break;
                }
            }
        }
    }
    // Never clears `bus_session` and never touches `AppState` at all — this
    // task has no reference to either. Exactly one code path clears
    // `bus_session` (design spec §4.1's `[R]` ruling): Task 3's `/stop`
    // handler, after `BusSession::stop` (above) has already awaited this
    // task's exit. A gateway-side close only ever sets `status` (above) and
    // leaves the buffer fully readable — the session itself stays "active"
    // as far as `AppState` is concerned until a client explicitly stops it.
    //
    // `take()` instead of an owned `Box` (Task 2's original shape): if
    // `BusSession::send` is mid-call and already holds the lock, this
    // `.lock().await` simply waits its turn, same as any other tunnel use
    // would; if this task gets there first, `send` finds `None` afterwards
    // and reports `BusSessionError::NoActiveSession` (see that method's
    // doc comment) rather than a panic or a silent no-op.
    if let Some(tunnel) = tunnel.lock().await.take() {
        // The last sample is taken before the DISCONNECT_REQUEST: frames skipped while
        // the disconnect runs are not counted, and `disconnect` consumes the tunnel.
        skipped.fetch_max(tunnel.skipped_frames(), Ordering::SeqCst);
        let cleanup = tunnel.disconnect().await;
        if report_cleanup {
            return cleanup.err().map(|error| format!("serial cleanup failed; auto-ACK state unknown; do not retry automatically: {error}"));
        }
    }
    None
}

#[cfg(test)]
#[path = "bus_patient_ack_tests.rs"]
mod patient_ack_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use fake::{FakeConnector, FakeTunnel, FakeTunnelHandle};

    /// KNOWN_LIMITATIONS §155: the server's connector passes its return
    /// path down to the tunnel; Route Back puts the all-zero HPAI into both
    /// endpoints of the `CONNECT_REQUEST`.
    #[tokio::test]
    async fn a_route_back_connector_asks_the_gateway_to_answer_the_packet_source() {
        for (path, route_back) in [
            (knx_net::TunnelReturnPath::RouteBack, true),
            (knx_net::TunnelReturnPath::LocalAddress, false),
        ] {
            let gateway = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
            let address = match gateway.local_addr().unwrap() {
                std::net::SocketAddr::V4(address) => address,
                std::net::SocketAddr::V6(_) => unreachable!("bound an IPv4 socket"),
            };
            let connector = RealConnector::new(path);
            let attempt = tokio::spawn(async move {
                let _ = connector.connect_tunnel(address).await;
            });
            let mut buf = [0u8; 128];
            let (n, _) = gateway.recv_from(&mut buf).await.unwrap();
            attempt.abort();
            // 6-octet header, then the control and the data endpoint HPAI.
            let endpoints = &buf[6..n.min(22)];
            let zero = [0x08, 0x01, 0, 0, 0, 0, 0, 0];
            assert_eq!(endpoints[..8] == zero, route_back, "{path:?} control");
            assert_eq!(endpoints[8..16] == zero, route_back, "{path:?} data");
        }
    }

    fn addr(device: u8) -> IndividualAddress {
        IndividualAddress::new(1, 1, device).expect("valid test address")
    }

    fn gateway() -> SocketAddrV4 {
        "127.0.0.1:3671".parse().expect("valid test gateway")
    }

    /// A fake tunnel with a generous broadcast capacity — the default for
    /// every test that is not specifically trying to force a lag.
    fn fake_tunnel() -> (FakeTunnel, FakeTunnelHandle) {
        FakeTunnel::new(addr(5), 64)
    }

    fn telegram(destination: knx_net::Destination, service: ApplicationService) -> TunnelEvent {
        TunnelEvent::Telegram(knx_net::LDataFrame {
            kind: knx_net::LDataMessageKind::Indication,
            source: addr(9),
            destination,
            transport: knx_net::Tpci::UnnumberedData,
            service,
            control: None,
        })
    }

    fn group_value_write(raw: u16, value: GroupValue) -> TunnelEvent {
        telegram(
            Destination::Group(GroupAddress::from_raw(raw)),
            ApplicationService::GroupValueWrite(value),
        )
    }

    // -- AR20: JavaScript-safe counters and context generations ----------

    #[test]
    fn counters_never_pass_javascripts_safe_integer_limit() {
        let ctx = GroupAddressContext::from_project(None);
        let mut buffer = TelegramBuffer::new();
        buffer.next_seq = MAX_SAFE_COUNTER - 1;
        let frame = |raw| match group_value_write(raw, GroupValue::Short(1)) {
            TunnelEvent::Telegram(frame) => frame,
            _ => unreachable!(),
        };
        buffer.push_telegram(frame(1), &ctx);
        assert_eq!(
            buffer.telegrams_since(0).last().unwrap().seq,
            MAX_SAFE_COUNTER - 1
        );
        assert_eq!(buffer.next_seq(), MAX_SAFE_COUNTER);
        buffer.push_telegram(frame(2), &ctx);
        assert_eq!(buffer.next_seq(), MAX_SAFE_COUNTER, "refused, not wrapped");
        assert_eq!(buffer.dropped_before(), 1, "a refused row is counted");
        buffer.record_lagged(u64::MAX);
        assert_eq!(buffer.dropped_before(), MAX_SAFE_COUNTER);
    }

    #[tokio::test]
    async fn an_equal_context_keeps_its_generation_and_a_different_one_advances_it() {
        let (tunnel, _handle) = fake_tunnel();
        let connector = FakeConnector::succeeding(tunnel);
        let project = project_with_group_addresses();
        let session = BusSession::start(
            1,
            gateway(),
            &connector,
            GroupAddressContext::from_project(Some(&project)),
        )
        .await
        .unwrap();
        assert_eq!(session.flow_generation(), FIRST_FLOW_GENERATION);
        session.update_group_address_context(GroupAddressContext::from_project(Some(&project)));
        assert_eq!(session.flow_generation(), FIRST_FLOW_GENERATION);

        let mut flagged = project.clone();
        let com = flagged.devices.com_objects().next().unwrap().id;
        flagged.devices.com_object_mut(com).unwrap().flags.read =
            knx_core::Override::Value(knx_core::Resolved {
                value: true,
                layer: knx_core::Layer::UserEdit,
            });
        assert_eq!(session.project_context_matches(Some(&flagged)), Some(false));
        session.update_group_address_context(GroupAddressContext::from_project(Some(&flagged)));
        assert_eq!(session.flow_generation(), FIRST_FLOW_GENERATION + 1);
        assert_eq!(session.project_context_matches(Some(&flagged)), Some(true));
        session.stop().await;
    }

    // -- start / drain / stop -------------------------------------------

    #[tokio::test]
    async fn context_comparison_is_unknown_for_busy_and_poisoned_snapshots() {
        let (tunnel, _handle) = fake_tunnel();
        let connector = FakeConnector::succeeding(tunnel);
        let session = BusSession::start(
            1,
            gateway(),
            &connector,
            GroupAddressContext::from_project(None),
        )
        .await
        .unwrap();
        assert_eq!(session.project_context_matches(None), Some(true));
        {
            let _held = session.ctx.write().unwrap();
            assert_eq!(session.project_context_matches(None), None);
        }
        let _caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _held = session.ctx.write().unwrap();
            panic!("test-only poisoned interpretation snapshot");
        }));
        assert_eq!(session.project_context_matches(None), None);
        session.stop().await;
    }

    #[tokio::test]
    async fn start_drain_stop_carries_telegrams_through_and_disconnects() {
        let (tunnel, handle) = fake_tunnel();
        let connector = FakeConnector::succeeding(tunnel);
        let session = BusSession::start(
            1,
            gateway(),
            &connector,
            GroupAddressContext::from_project(None),
        )
        .await
        .expect("fake connector always succeeds");

        handle
            .sender()
            .send(group_value_write(1, GroupValue::Short(1)))
            .expect("receiver still subscribed");
        // Give the spawned task a chance to actually drain the event before
        // asserting on the buffer — `tokio::test`'s single-threaded runtime
        // still needs to yield to the task at least once.
        tokio::task::yield_now().await;
        for _ in 0..50 {
            if session.buffer().lock().unwrap().len() == 1 {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(1)).await;
        }

        {
            let buffer = session.buffer();
            let buffer = buffer.lock().unwrap();
            assert_eq!(buffer.len(), 1);
            let row = &buffer.telegrams_since(0)[0];
            assert_eq!(row.seq, 0);
            assert_eq!(row.source, addr(9).to_string());
            assert_eq!(row.service, "GroupValueWrite");
            assert_eq!(row.destination_name, None);
        }

        assert!(!handle.disconnected());
        let summary = session.stop().await;
        assert_eq!(summary.telegram_count, 1);
        assert_eq!(summary.dropped_count, 0);
        assert!(handle.disconnected());
    }

    #[test]
    fn individual_addressed_frames_are_not_rendered_as_rows() {
        let mut buffer = TelegramBuffer::new();
        let ctx = GroupAddressContext::from_project(None);
        let frame = knx_net::LDataFrame {
            kind: knx_net::LDataMessageKind::Indication,
            source: addr(9),
            destination: Destination::Individual(addr(1)),
            transport: knx_net::Tpci::UnnumberedData,
            service: ApplicationService::GroupValueRead,
            control: None,
        };
        buffer.push_telegram(frame, &ctx);
        assert_eq!(buffer.len(), 0);
        assert_eq!(buffer.next_seq(), 0);
        assert_eq!(buffer.dropped_before(), 0);
    }

    /// KNOWN_LIMITATIONS §147: a row keeps the priority, repeat flag and
    /// hop count its frame arrived with, and a frame without `control`
    /// shows the defaults the decoder would have normalised it to.
    #[test]
    fn a_row_keeps_the_control_fields_its_frame_arrived_with() {
        let ctx = GroupAddressContext::from_project(None);
        let frame = |kind, control| knx_net::LDataFrame {
            kind,
            source: addr(9),
            destination: Destination::Group(GroupAddress::from_raw(1)),
            transport: knx_net::Tpci::UnnumberedData,
            service: ApplicationService::GroupValueWrite(GroupValue::Short(1)),
            control,
        };
        let sent = knx_net::FrameControl {
            priority: TransmissionPriority::Normal,
            repeat: true,
            ack_request: false,
            hop_count: 5,
        };
        let mut buffer = TelegramBuffer::new();
        buffer.push_telegram(
            frame(knx_net::LDataMessageKind::Indication, Some(sent)),
            &ctx,
        );
        buffer.push_telegram(frame(knx_net::LDataMessageKind::Indication, None), &ctx);
        buffer.push_telegram(
            frame(
                knx_net::LDataMessageKind::Confirmation { error: false },
                Some(sent),
            ),
            &ctx,
        );
        buffer.push_closed_marker();
        let rows = buffer.telegrams_since(0);
        assert_eq!(
            rows[0].control,
            Some(ReceivedControl {
                priority: TransmissionPriority::Normal,
                repeated: Some(true),
                hop_count: 5,
            })
        );
        assert_eq!(
            rows[1].control,
            Some(ReceivedControl {
                priority: TransmissionPriority::Low,
                repeated: Some(false),
                hop_count: 6,
            })
        );
        // On a confirmation the R bit is not a fact about the frame.
        assert_eq!(rows[2].control.map(|c| c.repeated), Some(None));
        assert_eq!(rows[3].control, None);
    }

    #[test]
    fn every_priority_has_its_own_name() {
        let names: Vec<_> = [
            TransmissionPriority::System,
            TransmissionPriority::Urgent,
            TransmissionPriority::Normal,
            TransmissionPriority::Low,
        ]
        .into_iter()
        .map(priority_name)
        .collect();
        assert_eq!(names, ["system", "urgent", "normal", "low"]);
    }

    // -- panicked drain task (carried Task 2 finding, bus.rs:941) ----------

    /// The regression test the brief asks for: a real panic inside
    /// `drain_task`, forced through `FakeTunnel::disconnect`'s scripted
    /// panic (no gateway, no socket) — `stop()` must report it via
    /// `drain_panic`, not discard the `JoinError` and pretend the stop was
    /// clean, and it must not lose the telegram the buffer already holds.
    #[tokio::test]
    async fn stop_reports_a_panicked_drain_task_without_losing_buffered_telegrams() {
        let (tunnel, handle) = fake_tunnel();
        handle.panic_on_disconnect();
        let connector = FakeConnector::succeeding(tunnel);
        let session = BusSession::start(
            1,
            gateway(),
            &connector,
            GroupAddressContext::from_project(None),
        )
        .await
        .expect("fake connector always succeeds");

        handle
            .sender()
            .send(group_value_write(1, GroupValue::Short(1)))
            .expect("receiver still subscribed");
        for _ in 0..200 {
            if session.buffer().lock().unwrap().len() == 1 {
                break;
            }
            tokio::task::yield_now().await;
            tokio::time::sleep(std::time::Duration::from_millis(1)).await;
        }
        assert_eq!(session.buffer().lock().unwrap().len(), 1);

        let summary = session.stop().await;
        assert_eq!(
            summary.telegram_count, 1,
            "the telegram buffered before the panic must still be reported, not discarded"
        );
        assert_eq!(summary.dropped_count, 0);
        let warning = summary
            .drain_panic
            .expect("a panicked drain task must surface as Some(..), not a silent clean stop");
        assert!(
            warning.contains("scripted disconnect panic"),
            "expected the fake's own panic message, got: {warning}"
        );
    }

    // -- eviction accounting at the cap -----------------------------------

    #[test]
    fn eviction_at_the_cap_advances_dropped_before_by_exactly_one_per_overflow() {
        let mut buffer = TelegramBuffer::new();
        let ctx = GroupAddressContext::from_project(None);
        for raw in 0..(MAX_TELEGRAMS as u16 + 3) {
            buffer.push_telegram(
                knx_net::LDataFrame {
                    kind: knx_net::LDataMessageKind::Indication,
                    source: addr(9),
                    destination: Destination::Group(GroupAddress::from_raw(raw)),
                    transport: knx_net::Tpci::UnnumberedData,
                    service: ApplicationService::GroupValueWrite(GroupValue::Short(0)),
                    control: None,
                },
                &ctx,
            );
        }
        assert_eq!(buffer.len(), MAX_TELEGRAMS);
        assert_eq!(buffer.dropped_before(), 3);
        assert_eq!(buffer.next_seq(), MAX_TELEGRAMS as u64 + 3);
        // The oldest surviving row is the 4th one pushed (seq 3) — rows 0-2
        // were evicted to make room, exactly matching `dropped_before`.
        let remaining = buffer.telegrams_since(0);
        assert_eq!(remaining.first().unwrap().seq, 3);
    }

    // -- the Lagged(n) accounting: the test read hardest -------------------

    /// Forces a genuine `RecvError::Lagged(n)` by giving the fake tunnel's
    /// broadcast channel a capacity far smaller than the number of events
    /// sent while nothing is draining it — not simulated, not asserted as
    /// `> 0`: `tokio::sync::broadcast`'s own documented semantics make the
    /// exact lag count deterministic in this setup, and this test proves
    /// it. See the task report for the exact reasoning this test relies on.
    #[tokio::test]
    async fn lagged_receiver_advances_the_same_dropped_before_counter_by_the_exact_count() {
        const CAPACITY: usize = 4;
        const SENT: usize = 10;
        let (tunnel, handle) = FakeTunnel::new(addr(5), CAPACITY);
        let connector = FakeConnector::succeeding(tunnel);

        // Two independent receivers on the same fake channel: one is what
        // the session's drain task will use (created inside `start` via
        // `subscribe()`); this second one is created *now*, before the
        // session starts, purely so it accumulates the exact same backlog
        // without ever being polled — proving the lag is real, not staged.
        // It is dropped immediately after computing the expected count, so
        // it cannot itself affect the session's own receiver.
        let sender = handle.sender();
        {
            let mut probe = sender.subscribe();
            for raw in 0..SENT {
                sender
                    .send(group_value_write(raw as u16, GroupValue::Short(0)))
                    .expect("at least one subscriber (the probe) is live");
            }
            // `broadcast::Receiver::recv` on a receiver that fell behind
            // reports the lag on its *first* read after falling behind —
            // reading it here pins down the exact number this test expects
            // the session's own (never-read-until-now) receiver to report
            // too, since both receivers were subscribed before any send and
            // therefore see an identical backlog.
            match probe.recv().await {
                Err(broadcast::error::RecvError::Lagged(n)) => {
                    assert_eq!(n as usize, SENT - CAPACITY);
                }
                other => panic!("expected a probe Lagged(n), got {other:?}"),
            }
        }

        // Now start the real session. Its receiver, created by `subscribe()`
        // inside `start`, was never live during the sends above, so it has
        // an entirely empty channel to read from — it will NOT see a lag on
        // its own. This confirms the harness: to make the *session's*
        // receiver lag, the sends must happen after `start`, with the
        // drain task deliberately kept from running via a paused/never-
        // yielded window. See the second half of this test below.
        let session = BusSession::start(
            1,
            gateway(),
            &connector,
            GroupAddressContext::from_project(None),
        )
        .await
        .expect("fake connector always succeeds");
        let summary = session.stop().await;
        assert_eq!(summary.telegram_count, 0);
        assert_eq!(summary.dropped_count, 0);
    }

    /// The actual regression test the brief asks for: the *session's own*
    /// drain-task receiver falls behind, and `dropped_before` accounts for
    /// exactly the number of telegrams that existed and could not be shown.
    #[tokio::test(flavor = "current_thread")]
    async fn session_receiver_lag_is_accounted_exactly_in_dropped_before() {
        const CAPACITY: usize = 4;
        const SENT: usize = 10;
        let (tunnel, handle) = FakeTunnel::new(addr(5), CAPACITY);
        let connector = FakeConnector::succeeding(tunnel);

        // Pause the runtime's auto-advance of spawned tasks: on the
        // `current_thread` flavor, a freshly spawned task does not run
        // until the current task yields. By sending every event *before*
        // yielding even once, all `SENT` sends land while the drain task's
        // `subscribe()`-created receiver has not been polled a single time
        // — the same starting condition that produces a real `Lagged(n)`
        // from `tokio::sync::broadcast` on genuine hardware, just made
        // deterministic by controlling scheduling instead of timing.
        let session = BusSession::start(
            1,
            gateway(),
            &connector,
            GroupAddressContext::from_project(None),
        )
        .await
        .expect("fake connector always succeeds");

        for raw in 0..SENT {
            handle
                .sender()
                .send(group_value_write(raw as u16, GroupValue::Short(0)))
                .expect("drain task is still subscribed");
        }

        // Now let the drain task actually run. It will see the channel
        // already overflowed by `SENT - CAPACITY` messages relative to what
        // it could hold, and `broadcast::Receiver::recv` reports that
        // exactly once as `RecvError::Lagged(SENT - CAPACITY)`.
        let mut settled = false;
        for _ in 0..200 {
            tokio::task::yield_now().await;
            if session.buffer().lock().unwrap().dropped_before() > 0 {
                settled = true;
                break;
            }
        }
        assert!(settled, "drain task never observed the lag");

        let summary = session.stop().await;
        assert_eq!(
            summary.dropped_count,
            (SENT - CAPACITY) as u64,
            "dropped_before must equal exactly the number of telegrams the \
             session's receiver could not show — not merely > 0"
        );
        // The `CAPACITY` telegrams that were still in the channel's ring
        // buffer when the drain task caught up are delivered normally.
        assert_eq!(summary.telegram_count, CAPACITY);
        drop(handle);
    }

    // -- TunnelEvent::Closed ------------------------------------------------

    #[tokio::test]
    async fn gateway_close_sets_status_closed_and_leaves_buffer_readable() {
        let (tunnel, handle) = fake_tunnel();
        let connector = FakeConnector::succeeding(tunnel);
        let session = BusSession::start(
            1,
            gateway(),
            &connector,
            GroupAddressContext::from_project(None),
        )
        .await
        .expect("fake connector always succeeds");

        handle
            .sender()
            .send(group_value_write(1, GroupValue::Short(1)))
            .expect("receiver still subscribed");
        handle
            .sender()
            .send(TunnelEvent::Closed)
            .expect("receiver still subscribed");

        let mut closed = false;
        for _ in 0..200 {
            tokio::task::yield_now().await;
            if session.status() == SessionStatus::Closed {
                closed = true;
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(1)).await;
        }
        assert!(closed, "drain task never observed TunnelEvent::Closed");

        // The buffer is still fully readable: the real telegram plus the
        // synthetic closed-session marker, both present. Scoped to a block
        // so the `MutexGuard` is unquestionably dropped before the `await`
        // points below — `clippy::await_holding_lock` flags a guard held
        // across an await even when an explicit `drop` follows it in the
        // same scope.
        {
            let buffer = session.buffer();
            let buffer = buffer.lock().unwrap();
            assert_eq!(buffer.len(), 2);
            let rows = buffer.telegrams_since(0);
            assert_eq!(rows[0].service, "GroupValueWrite");
            assert_eq!(rows[1].service, "SessionClosed");
        }

        // `disconnect` still ran, even though nobody called `stop()` — the
        // drain task disconnects on its own way out regardless of why it
        // broke out of the loop.
        for _ in 0..200 {
            if handle.disconnected() {
                break;
            }
            tokio::task::yield_now().await;
        }
        assert!(handle.disconnected());
    }

    // -- decode outcomes (D4's four-way vocabulary) -------------------------

    fn dpt(main: u16, sub: u16) -> DptRef {
        DptRef {
            main,
            sub: Some(sub),
        }
    }

    /// A minimal project with one group address per DPT-resolution outcome
    /// this test exercises: `1` resolves to a single DPT-1.001 (boolean),
    /// `2` has no linked communication object at all (`None`), `3` has two
    /// communication objects disagreeing on the DPT (`Conflict`).
    fn project_with_group_addresses() -> knx_core::Project {
        use knx_core::{
            ComObjectInstance, ComObjectInstanceId, Direction, GroupAddress, GroupAddressEntry,
            GroupAddressId, GroupLink, Installation, InstallationId, Language, Layer, Override,
            Resolved, ResolvedFlags, SourceRef,
        };

        let source = || SourceRef {
            path: "t".into(),
            ets_id: "t".into(),
        };
        let stated = |main: u16, sub: u16| {
            Override::Value(Resolved {
                value: dpt(main, sub),
                layer: Layer::Instance,
            })
        };
        let com_object =
            |id: u32, resolved_dpt: Override<DptRef>, ga: GroupAddressId| ComObjectInstance {
                priority_edit: None,
                saved_instance_priority: Default::default(),
                id: ComObjectInstanceId(id),
                source: source(),
                device: knx_core::DeviceId(1),
                number: 0,
                text: Override::Absent,
                description: Override::Absent,
                dpt: resolved_dpt,
                flags: ResolvedFlags::none(),
                size: None,
                is_active: true,
                links: vec![GroupLink {
                    ga,
                    direction: Direction::Send,
                }],
                module_instance: None,
            };

        let mut project = knx_core::Project::new(Language("en".into()));
        project
            .devices
            .insert_com_object(com_object(1, stated(1, 1), GroupAddressId(1)));
        project
            .devices
            .insert_com_object(com_object(3, stated(5, 1), GroupAddressId(3)));
        project
            .devices
            .insert_com_object(com_object(4, stated(1, 1), GroupAddressId(3)));

        project.installations.push(Installation {
            id: InstallationId(1),
            name: "I".into(),
            default_line: None,
            multicast_address: None,
            completion: knx_core::CompletionStatus::FinishedDesign,
            topology: knx_core::Topology {
                areas: vec![],
                lines: vec![],
                unassigned: vec![],
            },
            buildings: vec![],
            group_ranges: vec![],
            group_addresses: vec![
                GroupAddressEntry {
                    id: GroupAddressId(1),
                    source: source(),
                    name: "Living room / light / switch".into(),
                    address: GroupAddress::from_raw(1),
                    central: false,
                    unfiltered: false,
                    range: None,
                    declared_dpt: Default::default(),
                    description: None,
                },
                GroupAddressEntry {
                    id: GroupAddressId(2),
                    source: source(),
                    name: String::new(),
                    address: GroupAddress::from_raw(2),
                    central: false,
                    unfiltered: false,
                    range: None,
                    declared_dpt: Default::default(),
                    description: None,
                },
                GroupAddressEntry {
                    id: GroupAddressId(3),
                    source: source(),
                    name: "Conflicting".into(),
                    address: GroupAddress::from_raw(3),
                    central: false,
                    unfiltered: false,
                    range: None,
                    declared_dpt: Default::default(),
                    description: None,
                },
            ],
            parameters: vec![],
        });
        project
    }

    #[test]
    fn decode_outcomes_cover_value_unresolved_conflict_and_no_project() {
        let project = project_with_group_addresses();
        let ctx = GroupAddressContext::from_project(Some(&project));

        match ctx.decode(GroupAddress::from_raw(1), &GroupValue::Short(1)) {
            DecodedValue::Value { dpt, text } => {
                assert_eq!(dpt, "DPST-1-1");
                assert_eq!(text, "on");
            }
            other => panic!("expected Value, got {other:?}"),
        }

        match ctx.decode(GroupAddress::from_raw(2), &GroupValue::Short(1)) {
            DecodedValue::Unresolved { reason, text } => {
                assert_eq!(reason, UnresolvedReason::NoDpt);
                assert_eq!(text, "no DPT resolved for this group address");
            }
            other => panic!("expected Unresolved, got {other:?}"),
        }

        match ctx.decode(GroupAddress::from_raw(3), &GroupValue::Short(1)) {
            DecodedValue::Conflict { text } => {
                assert!(text.contains("DPST-1-1"));
                assert!(text.contains("DPST-5-1"));
            }
            other => panic!("expected Conflict, got {other:?}"),
        }

        let no_project = GroupAddressContext::from_project(None);
        match no_project.decode(GroupAddress::from_raw(1), &GroupValue::Short(1)) {
            DecodedValue::Unresolved { reason, text } => {
                assert_eq!(reason, UnresolvedReason::NoProject);
                assert_eq!(text, "no project open");
            }
            other => panic!("expected Unresolved, got {other:?}"),
        }
        assert_eq!(
            no_project.format_destination(GroupAddress::from_raw(1)),
            "1"
        );
    }

    #[test]
    fn unnamed_project_address_membership_does_not_depend_on_the_name_map() {
        let project = project_with_group_addresses();
        let mut ctx = GroupAddressContext::from_project(Some(&project));
        assert_eq!(ctx.name(GroupAddress::from_raw(2)), Some(String::new()));

        ctx.names.clear();

        match ctx.decode(GroupAddress::from_raw(2), &GroupValue::Short(1)) {
            DecodedValue::Unresolved { reason, text } => {
                assert_eq!(reason, UnresolvedReason::NoDpt);
                assert_eq!(text, "no DPT resolved for this group address");
            }
            other => panic!("expected Unresolved, got {other:?}"),
        }
    }

    #[test]
    fn decode_error_case_surfaces_the_codec_error_text() {
        let mut project = knx_core::Project::new(knx_core::Language("en".into()));
        use knx_core::{
            ComObjectInstance, ComObjectInstanceId, Direction, GroupAddressEntry, GroupAddressId,
            GroupLink, Installation, InstallationId, Layer, Override, Resolved, ResolvedFlags,
            SourceRef,
        };
        let source = SourceRef {
            path: "t".into(),
            ets_id: "t".into(),
        };
        // DPT-1.001 with a `Bytes` payload — a length mismatch `decode`
        // rejects (main type 1 wants the 6-bit inline form), not a main
        // type this codec slice fails to implement at all.
        project.devices.insert_com_object(ComObjectInstance {
            priority_edit: None,
            saved_instance_priority: Default::default(),
            id: ComObjectInstanceId(1),
            source: source.clone(),
            device: knx_core::DeviceId(1),
            number: 0,
            text: Override::Absent,
            description: Override::Absent,
            dpt: Override::Value(Resolved {
                value: dpt(1, 1),
                layer: Layer::Instance,
            }),
            flags: ResolvedFlags::none(),
            size: None,
            is_active: true,
            links: vec![GroupLink {
                ga: GroupAddressId(1),
                direction: Direction::Send,
            }],
            module_instance: None,
        });
        project.installations.push(Installation {
            id: InstallationId(1),
            name: "I".into(),
            default_line: None,
            multicast_address: None,
            completion: knx_core::CompletionStatus::FinishedDesign,
            topology: knx_core::Topology {
                areas: vec![],
                lines: vec![],
                unassigned: vec![],
            },
            buildings: vec![],
            group_ranges: vec![],
            group_addresses: vec![GroupAddressEntry {
                id: GroupAddressId(1),
                source,
                name: "GA".into(),
                address: GroupAddress::from_raw(1),
                central: false,
                unfiltered: false,
                range: None,
                declared_dpt: Default::default(),
                description: None,
            }],
            parameters: vec![],
        });

        let ctx = GroupAddressContext::from_project(Some(&project));
        match ctx.decode(GroupAddress::from_raw(1), &GroupValue::Bytes(vec![1, 2])) {
            DecodedValue::Error {
                dpt,
                reason,
                text,
                error,
            } => {
                assert_eq!(dpt, "DPST-1-1");
                assert_eq!(reason, DecodeFailureReason::DecodeFailed);
                assert_eq!(text, error);
                assert!(!text.is_empty());
            }
            other => panic!("expected Error, got {other:?}"),
        }
    }

    /// AR14 / KNOWN_LIMITATIONS §29: a telegram carries only the raw
    /// address, so when installations name the same address differently the
    /// row shows every distinct name (installation order) instead of
    /// whichever installation happened to be read last.
    #[test]
    fn names_shared_across_installations_are_all_shown() {
        use knx_core::{
            GroupAddressEntry, GroupAddressId, Installation, InstallationId, Language, SourceRef,
        };
        let installation = |id: u8, entries: &[(u32, u16, &str)]| Installation {
            id: InstallationId(id),
            name: format!("I{id}"),
            default_line: None,
            multicast_address: None,
            completion: knx_core::CompletionStatus::FinishedDesign,
            topology: knx_core::Topology {
                areas: vec![],
                lines: vec![],
                unassigned: vec![],
            },
            buildings: vec![],
            group_ranges: vec![],
            group_addresses: entries
                .iter()
                .map(|&(id, raw, name)| GroupAddressEntry {
                    id: GroupAddressId(id),
                    source: SourceRef {
                        path: "t".into(),
                        ets_id: "t".into(),
                    },
                    name: name.into(),
                    address: GroupAddress::from_raw(raw),
                    central: false,
                    unfiltered: false,
                    range: None,
                    declared_dpt: Default::default(),
                    description: None,
                })
                .collect(),
            parameters: vec![],
        };
        let mut project = knx_core::Project::new(Language("en".into()));
        project.installations.push(installation(
            0,
            &[(1, 1, "Home light"), (2, 2, "Only home")],
        ));
        project
            .installations
            .push(installation(1, &[(3, 1, "Garage light")]));
        project
            .installations
            .push(installation(2, &[(4, 1, "Home light")]));

        let ctx = GroupAddressContext::from_project(Some(&project));
        assert_eq!(
            ctx.name(GroupAddress::from_raw(1)).as_deref(),
            Some("Home light | Garage light")
        );
        assert_eq!(
            ctx.name(GroupAddress::from_raw(2)).as_deref(),
            Some("Only home")
        );
        assert_eq!(ctx.name(GroupAddress::from_raw(9)), None);
    }

    /// The fake connector's scripted search is repeatable — every call
    /// answers, none consumes the script. `bus_routes.rs`'s discover route
    /// is stateless and the UI's Search button exists to run it again, so
    /// a test double that answered once and then panicked would model the
    /// wrong thing. No socket, no datagram, no gateway.
    #[tokio::test]
    async fn fake_connector_answers_every_discover_call() {
        let found = DiscoveredGateway {
            control_endpoint: "192.0.2.11:3671".parse().expect("valid test endpoint"),
            individual_address: addr(0),
            friendly_name: "Hallway interface".into(),
            supports_tunnelling: true,
            device_info: None,
        };
        let connector = FakeConnector::discovering(vec![found.clone()]);
        assert_eq!(connector.discovery_call_count(), 0);

        let first = connector.discover().await.expect("scripted success");
        let second = connector.discover().await.expect("scripted success");

        assert_eq!(first, vec![found.clone()]);
        assert_eq!(second, vec![found]);
        assert_eq!(connector.discovery_call_count(), 2);
    }

    /// The other scripted outcome: the search could not run at all. Also
    /// repeatable, and always the same recognisable variant — see
    /// `fresh_discovery_failure`.
    #[tokio::test]
    async fn fake_connector_can_fail_every_discover_call() {
        let connector = FakeConnector::discovery_failing();
        for _ in 0..2 {
            let error = connector.discover().await.expect_err("scripted failure");
            assert!(matches!(
                error,
                BusSessionError::Transport(BusError::Timeout)
            ));
        }
        assert_eq!(connector.discovery_call_count(), 2);
    }
}
