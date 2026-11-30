//! A settlement waits for a running Save without holding the project lock (WP-31).
use super::settlement::{belief, failed, fresh, mark_all, meta};
use crate::device_system2::settlement::{settle, Receipt, Run};
use crate::{domain, SharedState};
use knx_core::commissioning::pending::ProgrammingParts;
use knx_core::DeviceId;
use knx_store::project_history as history;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::time::Duration;

/// What `failed()` leaves after `mark_all(true)`: memory parts pending, address kept.
const AFTER_FAILURE: ProgrammingParts = ProgrammingParts {
    address: true,
    application: false,
    parameters: false,
    group_addresses: false,
};

fn saved_project(dir: &Path) -> (SharedState, PathBuf) {
    let state = fresh();
    mark_all(&state, true);
    let path = dir.join("project.knxdb");
    domain::save_project_as(&state, &path).unwrap();
    (state, path)
}

/// The programming flags of device 1 in the file's working state.
fn file_belief(path: &Path) -> ProgrammingParts {
    let conn = knx_store::open_existing_read_only(path).unwrap().conn;
    let editor = history::load_editor(&conn).unwrap().unwrap();
    let c = &editor
        .working
        .project
        .devices
        .get(DeviceId(1))
        .unwrap()
        .commissioning;
    ProgrammingParts {
        address: c.individual_address_loaded,
        application: c.application_program_loaded,
        parameters: c.parameters_loaded,
        group_addresses: c.communication_part_loaded,
    }
}

/// Runs a settlement while the store path is held as a Save holds it, proves the
/// project lock answers meanwhile, lets `during_hold` act under the held path,
/// then releases it and returns the receipt.
fn settle_during_save(
    state: &SharedState,
    during_hold: impl FnOnce(&mut crate::store_path::StorePathGuard<'_>),
) -> Receipt {
    let meta = meta(state);
    std::thread::scope(|scope| {
        let mut held = state.store_path.lock().unwrap();
        let settling = scope.spawn(|| {
            settle(state, &meta, &failed(), Run::Download, |_, _| {
                ProgrammingParts::ALL
            })
        });
        // Give the settlement time to reach the held store path.
        std::thread::sleep(Duration::from_millis(300));
        let (answered, probe) = mpsc::channel();
        scope.spawn(move || {
            let revision = domain::current_project_revision(state);
            let open = state.project.lock().unwrap().is_some();
            answered.send((revision, open)).unwrap();
        });
        let probed = probe.recv_timeout(Duration::from_secs(5));
        assert!(
            probed.is_ok(),
            "the project lock must answer while a settlement waits for a Save"
        );
        assert!(
            !settling.is_finished(),
            "the settlement must wait for the Save"
        );
        during_hold(&mut held);
        drop(held);
        settling.join().unwrap()
    })
}

#[test]
fn a_settlement_waits_for_a_save_without_blocking_readers_then_persists() {
    let dir = tempfile::tempdir().unwrap();
    let (state, path) = saved_project(dir.path());
    let revision = domain::current_project_revision(&state);
    assert_eq!(settle_during_save(&state, |_| {}), Receipt::Persisted);
    assert_eq!(belief(&state), AFTER_FAILURE);
    assert!(domain::current_project_revision(&state) > revision);
    assert_eq!(file_belief(&path), AFTER_FAILURE);
}

#[test]
fn a_path_unwritable_after_the_save_applies_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let (state, path) = saved_project(dir.path());
    let (revision, before) = (domain::current_project_revision(&state), belief(&state));
    let receipt = settle_during_save(&state, |held| {
        held.set(Some(dir.path().join("missing/dir/project.knxdb")));
    });
    assert_eq!(receipt, Receipt::PersistenceFailed);
    assert_eq!(
        (domain::current_project_revision(&state), belief(&state)),
        (revision, before)
    );
    assert_eq!(file_belief(&path), before);
}

#[test]
fn another_project_opened_during_the_save_is_not_settled() {
    let dir = tempfile::tempdir().unwrap();
    let (state, path) = saved_project(dir.path());
    let (revision, before) = (domain::current_project_revision(&state), belief(&state));
    let receipt = settle_during_save(&state, |_| {
        state.project_incarnation.fetch_add(1, Ordering::SeqCst);
    });
    assert_eq!(receipt, Receipt::OtherProject);
    assert_eq!(
        (domain::current_project_revision(&state), belief(&state)),
        (revision, before)
    );
    assert_eq!(file_belief(&path), before);
}
