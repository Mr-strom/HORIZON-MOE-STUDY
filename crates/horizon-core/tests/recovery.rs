use horizon_core::{completion::Completion, controller::Controller, domain::*, repository::*};
use std::{
    fs,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
};
fn directory() -> std::path::PathBuf {
    std::env::temp_dir().join(format!("horizon-recovery-{}", id()))
}
#[test]
fn missing_store_is_empty_but_pending_only_recovery_is_never_hidden() {
    let dir = directory();
    let r = JsonRepository {
        directory: dir.clone(),
    };
    assert!(r.load().unwrap().sessions.is_empty());
    assert!(!dir.exists());
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("state.pending"), b"preserve pending candidate").unwrap();
    assert!(r.load().is_err());
    assert!(!dir.join("state.json").exists());
    assert_eq!(
        fs::read(dir.join("state.pending")).unwrap(),
        b"preserve pending candidate"
    );
}
#[test]
fn create_prompt_cancel_incomplete_and_restart_preserve_ids_text_and_backend() {
    let dir = directory();
    let mut c = Controller::open(Box::new(JsonRepository {
        directory: dir.clone(),
    }))
    .unwrap();
    let sid = c.create_session().unwrap();
    let (g, _) = c
        .begin(&sid, "isolated mock recovery", "quick", "mock")
        .unwrap();
    c.cancel(&g.request_id).unwrap();
    c.finish(&g.request_id, "partial retained", "complete")
        .unwrap();
    let (g, _) = c
        .begin(
            &sid,
            "fixture completion metadata; no real inference",
            "quick",
            "mock",
        )
        .unwrap();
    c.finish_with_completion(
        &g.request_id,
        "unfinished =",
        "complete",
        Some(Completion {
            finish_reason: Some("length".into()),
            output_limit: 128,
            output_tokens: Some(128),
        }),
    )
    .unwrap();
    let expected = c.state.clone();
    let status = c.persistence_status();
    assert!(!status.unsaved_response);
    assert!(status.last_save_unix_ms.is_some());
    assert_eq!(
        status.state_path.as_deref(),
        Some(dir.join("state.json").to_str().unwrap())
    );
    drop(c);
    let restored = Controller::open(Box::new(JsonRepository { directory: dir })).unwrap();
    assert_eq!(
        serde_json::to_value(&restored.state).unwrap(),
        serde_json::to_value(expected).unwrap()
    );
    assert_eq!(restored.state.sessions[0].messages[1].status, "cancelled");
    assert_eq!(
        restored.state.sessions[0].messages[3]
            .completion
            .as_ref()
            .unwrap()
            .finish_reason
            .as_deref(),
        Some("length")
    );
}
#[test]
fn interrupted_prompt_restores_once_without_inventing_assistant_output() {
    let dir = directory();
    let mut c = Controller::open(Box::new(JsonRepository {
        directory: dir.clone(),
    }))
    .unwrap();
    let sid = c.create_session().unwrap();
    let _ = c
        .begin(&sid, "interrupted fixture", "quick", "mock")
        .unwrap();
    drop(c);
    let restored = Controller::open(Box::new(JsonRepository { directory: dir })).unwrap();
    assert_eq!(restored.state.sessions[0].id, sid);
    assert_eq!(restored.state.sessions[0].messages[1].status, "interrupted");
    assert!(restored.state.sessions[0].messages[1].text.is_empty());
}
struct FailingStore {
    snapshot: Arc<Mutex<Snapshot>>,
    fail: Arc<AtomicBool>,
}
impl Repository for FailingStore {
    fn load(&self) -> Result<Snapshot> {
        Ok(self.snapshot.lock().unwrap().clone())
    }
    fn save(&self, state: &Snapshot) -> Result<()> {
        if self.fail.load(Ordering::Acquire) {
            return Err(HorizonError::new(
                ErrorCode::Storage,
                "Injected disk save failure",
            ));
        }
        *self.snapshot.lock().unwrap() = state.clone();
        Ok(())
    }
}
#[test]
fn failed_finalization_is_visibly_unsaved_blocks_mutation_and_can_retry() {
    let snapshot = Arc::new(Mutex::new(Snapshot::default()));
    let fail = Arc::new(AtomicBool::new(false));
    let mut c = Controller::open(Box::new(FailingStore {
        snapshot: snapshot.clone(),
        fail: fail.clone(),
    }))
    .unwrap();
    let sid = c.create_session().unwrap();
    let (g, _) = c.begin(&sid, "fixture", "quick", "mock").unwrap();
    fail.store(true, Ordering::Release);
    assert!(c
        .finish(&g.request_id, "response held in memory", "complete")
        .is_err());
    assert!(c.has_unsaved_response());
    assert!(c.persistence_status().last_error.is_some());
    assert!(c.create_session().is_err());
    assert_eq!(snapshot.lock().unwrap().sessions[0].messages[1].text, "");
    assert_eq!(
        c.state.sessions[0].messages[1].text,
        "response held in memory"
    );
    assert!(c.retry_save().is_err());
    fail.store(false, Ordering::Release);
    c.retry_save().unwrap();
    assert!(!c.has_unsaved_response());
    assert!(c.persistence_status().last_error.is_none());
    assert_eq!(
        snapshot.lock().unwrap().sessions[0].messages[1].text,
        "response held in memory"
    );
}
#[test]
fn different_pending_candidate_and_existing_chats_are_preserved_exactly() {
    let dir = directory();
    let r = JsonRepository {
        directory: dir.clone(),
    };
    r.save(&Snapshot::default()).unwrap();
    let before = fs::read(dir.join("state.json")).unwrap();
    fs::write(dir.join("state.pending"), b"different candidate").unwrap();
    assert!(r.save(&Snapshot::default()).is_err());
    assert_eq!(fs::read(dir.join("state.json")).unwrap(), before);
    assert_eq!(
        fs::read(dir.join("state.pending")).unwrap(),
        b"different candidate"
    );
    assert!(r.load().is_ok());
}
#[test]
fn exact_prepared_pending_can_retry_without_rewriting_a_candidate() {
    let dir = directory();
    fs::create_dir_all(&dir).unwrap();
    let r = JsonRepository {
        directory: dir.clone(),
    };
    let s = Snapshot::default();
    let bytes = serde_json::to_vec(&s).unwrap();
    fs::write(dir.join("state.pending"), &bytes).unwrap();
    r.save(&s).unwrap();
    assert_eq!(fs::read(dir.join("state.json")).unwrap(), bytes);
    assert!(!dir.join("state.pending").exists());
}
