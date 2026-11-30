use horizon_core::{
    backend::*, controller::Controller, diagnostics::diagnostics, domain::*, model::inspect_model,
    repository::*,
};
use std::{
    fs,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
struct TestDirectory(PathBuf);
impl TestDirectory {
    fn new() -> Self {
        let path = std::env::current_dir()
            .unwrap()
            .join("../../target/test-data")
            .join(id());
        fs::create_dir_all(&path).unwrap();
        let canonical = path.canonicalize().unwrap();
        Self(PathBuf::from(
            canonical.to_string_lossy().trim_start_matches("\\\\?\\"),
        ))
    }
    fn repo(&self) -> JsonRepository {
        JsonRepository {
            directory: self.0.clone(),
        }
    }
}
impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
#[test]
fn persistence_roundtrip_rename_and_delete() {
    let dir = TestDirectory::new();
    let mut c = Controller::open(Box::new(dir.repo())).unwrap();
    let session = c.create_session().unwrap();
    c.rename_session(&session, "Local coding chat").unwrap();
    let (g, _) = c.begin(&session, "hello", "deep", "mock").unwrap();
    c.finish(&g.request_id, "example", "complete").unwrap();
    let mut reopened = Controller::open(Box::new(dir.repo())).unwrap();
    assert_eq!(reopened.state.sessions[0].messages[1].text, "example");
    assert_eq!(reopened.state.sessions[0].messages[1].profile, "deep");
    reopened.rename_session(&session, "Renamed").unwrap();
    assert_eq!(dir.repo().load().unwrap().sessions[0].title, "Renamed");
    reopened.delete_session(&session).unwrap();
    assert!(dir.repo().load().unwrap().sessions.is_empty());
}
#[cfg(windows)]
#[test]
fn cancelled_real_ticket_cannot_launch_worker() {
    let dir = TestDirectory::new();
    let mut c = Controller::open(Box::new(dir.repo())).unwrap();
    // Synthetic approved registry metadata: no model or runtime is opened.
    let mut record = c.state.models[0].clone();
    record.id = horizon_core::inference::MODEL_ID.into();
    record.sha256 = Some(horizon_core::inference::MODEL_SHA.into());
    c.state.models.push(record);
    let session = c.create_session().unwrap();
    let g = c
        .begin_real(
            &session,
            "hello",
            "quick",
            horizon_core::inference::MODEL_ID,
        )
        .unwrap();
    c.cancel(&g.request_id).unwrap();
    assert!(c
        .start_real(&g.request_id)
        .unwrap_err()
        .to_string()
        .contains("cancelled before launch"));
    assert!(c.ipc_report().is_none());
    c.finish(&g.request_id, "", "cancelled").unwrap();
    let reopened = Controller::open(Box::new(dir.repo())).unwrap();
    assert_eq!(
        reopened.state.sessions[0].messages[1].backend,
        "llama.cpp_cpu"
    );
    assert_eq!(reopened.state.sessions[0].messages[1].status, "cancelled");
}
#[test]
fn lifecycle_rejects_overlap_stale_results_and_real_models() {
    let dir = TestDirectory::new();
    let mut c = Controller::open(Box::new(dir.repo())).unwrap();
    let id = c.create_session().unwrap();
    assert!(c.begin(&id, "hello", "quick", "real-model").is_err());
    let (g, _) = c.begin(&id, "hello", "quick", "mock").unwrap();
    assert_eq!(
        c.begin(&id, "overlap", "quick", "mock").err().unwrap().code,
        ErrorCode::Busy
    );
    assert!(c.delete_session(&id).is_err());
    assert!(c.save_settings(Settings::default()).is_err());
    assert!(c.cancel("stale").is_err());
    assert!(c.finish("stale", "", "complete").is_err());
    c.cancel(&g.request_id).unwrap();
    c.finish(&g.request_id, "partial", "complete").unwrap();
    assert_eq!(c.state.sessions[0].messages[1].status, "cancelled");
    assert!(c.active.is_none());
    assert!(c.begin(&id, "again", "quick", "mock").is_ok());
}
#[test]
fn mock_stream_cancel_wakes_immediately() {
    let cancel = Cancellation::default();
    let signal = cancel.clone();
    let text = Arc::new(Mutex::new(String::new()));
    let output = text.clone();
    let (started_tx, started_rx) = std::sync::mpsc::channel();
    let thread = std::thread::spawn(move || {
        let mut backend = MockBackend::default();
        backend
            .load(&ModelRecord::demo(), &Settings::default())
            .unwrap();
        backend.stream_generate(&[], "quick", &signal, &mut |chunk| {
            output.lock().unwrap().push_str(chunk);
            let _ = started_tx.send(());
            Ok(())
        })
    });
    started_rx.recv_timeout(Duration::from_secs(2)).unwrap();
    let start = Instant::now();
    cancel.cancel();
    assert_eq!(
        thread.join().unwrap().unwrap_err().code,
        ErrorCode::Cancelled
    );
    assert!(start.elapsed() < Duration::from_millis(500));
    assert!(!text.lock().unwrap().is_empty());
    assert!(text.lock().unwrap().len() < DEMO_RESPONSE.len());
}
#[test]
fn mock_is_deterministic_and_unload_is_respected() {
    let mut backend = MockBackend::default();
    let mut text = String::new();
    assert!(backend
        .stream_generate(&[], "quick", &Cancellation::default(), &mut |_| Ok(()))
        .is_err());
    backend
        .load(&ModelRecord::demo(), &Settings::default())
        .unwrap();
    backend
        .stream_generate(&[], "quick", &Cancellation::default(), &mut |chunk| {
            text.push_str(chunk);
            Ok(())
        })
        .unwrap();
    assert_eq!(text, DEMO_RESPONSE);
    assert!(text.contains("not model inference"));
    assert!(!backend.metrics().inference_running);
    assert!(backend.metrics().decode_tokens_per_second.is_none());
    backend.shutdown().unwrap();
    assert!(backend
        .stream_generate(&[], "deep", &Cancellation::default(), &mut |_| Ok(()))
        .is_err());
}
#[test]
fn gguf_inspection_is_bounded_read_only_and_honest() {
    let dir = TestDirectory::new();
    let path = dir.0.join("sample.gguf");
    let mut header = b"GGUF".to_vec();
    header.extend(3u32.to_le_bytes());
    header.extend(1u64.to_le_bytes());
    header.extend(0u64.to_le_bytes());
    fs::write(&path, &header).unwrap();
    let result = inspect_model(path.to_str().unwrap()).unwrap();
    assert_eq!(result.compatibility, "Unknown");
    assert_eq!(result.bytes, Some(24));
    assert!(result.architecture.is_none());
    assert_eq!(fs::read(&path).unwrap(), header);
    header[0] = b'X';
    fs::write(&path, &header).unwrap();
    assert_eq!(
        inspect_model(path.to_str().unwrap()).unwrap().compatibility,
        "Incompatible"
    );
    fs::write(&path, b"GGUF").unwrap();
    assert_eq!(
        inspect_model(path.to_str().unwrap()).unwrap().compatibility,
        "Incompatible"
    );
    assert!(inspect_model(dir.0.join("missing.gguf").to_str().unwrap()).is_err());
    assert!(inspect_model("relative.gguf").is_err());
    assert!(inspect_model("\\\\server\\file.gguf").is_err());
    let txt = dir.0.join("file.txt");
    fs::write(&txt, b"hello").unwrap();
    assert!(inspect_model(txt.to_str().unwrap()).is_err());
}
#[test]
fn interrupted_stream_recovers_and_corrupt_storage_is_preserved() {
    let dir = TestDirectory::new();
    let mut c = Controller::open(Box::new(dir.repo())).unwrap();
    let id = c.create_session().unwrap();
    c.begin(&id, "hello", "quick", "mock").unwrap();
    assert_eq!(
        dir.repo().load().unwrap().sessions[0].messages[1].status,
        "interrupted"
    );
    fs::write(dir.0.join("state.json"), b"broken json").unwrap();
    assert!(Controller::open(Box::new(dir.repo())).is_err());
    assert_eq!(fs::read(dir.0.join("state.json")).unwrap(), b"broken json");
}
#[test]
fn settings_and_input_limits_are_enforced() {
    let dir = TestDirectory::new();
    let mut c = Controller::open(Box::new(dir.repo())).unwrap();
    let id = c.create_session().unwrap();
    let settings = Settings {
        memory_target_mib: 8192,
        ..Settings::default()
    };
    assert!(c.save_settings(settings).is_err());
    assert!(c.begin(&id, "", "quick", "mock").is_err());
    assert!(c.begin(&id, &"x".repeat(16385), "quick", "mock").is_err());
    assert!(c.begin(&id, "hello", "magic", "mock").is_err());
    assert!(c.rename_session(&id, "   ").is_err());
}
#[test]
fn failed_save_does_not_create_phantom_session() {
    struct Failing;
    impl Repository for Failing {
        fn load(&self) -> Result<Snapshot> {
            Ok(Snapshot::default())
        }
        fn save(&self, _: &Snapshot) -> Result<()> {
            Err(HorizonError::new(ErrorCode::Storage, "disk failure"))
        }
    }
    let mut c = Controller::open(Box::new(Failing)).unwrap();
    assert!(c.create_session().is_err());
    assert!(c.state.sessions.is_empty());
}
#[test]
fn llama_adapter_fails_closed() {
    let mut backend = LlamaCppCpuBackend;
    assert_eq!(
        backend
            .load(&ModelRecord::demo(), &Settings::default())
            .unwrap_err()
            .code,
        ErrorCode::Unsupported
    );
    assert!(backend
        .stream_generate(&[], "quick", &Cancellation::default(), &mut |_| Ok(()))
        .is_err());
    assert!(!backend.metrics().inference_running);
}
#[test]
fn diagnostics_measure_only_supported_values() {
    let metrics = diagnostics();
    assert!(metrics.cpu_percent.is_none());
    assert!(metrics.temperature_c.is_none());
    assert!(metrics.process_tree_working_set_bytes.is_none());
    #[cfg(windows)]
    {
        assert!(metrics.controller_working_set_bytes.unwrap() > 0);
        assert!(metrics.controller_private_bytes.unwrap() > 0);
        assert!(metrics.system_available_bytes.unwrap() > 0);
    }
}

#[test]
fn registry_persists_unknown_metadata_and_never_loads_weights() {
    let dir = TestDirectory::new();
    let path = dir.0.join("registry.gguf");
    let mut header = b"GGUF".to_vec();
    header.extend(3u32.to_le_bytes());
    header.extend(1u64.to_le_bytes());
    header.extend(0u64.to_le_bytes());
    fs::write(&path, &header).unwrap();
    let record = inspect_model(path.to_str().unwrap()).unwrap();
    let model_id = record.id.clone();
    let mut controller = Controller::open(Box::new(dir.repo())).unwrap();
    controller.register(record.clone()).unwrap();
    assert!(controller.register(record).is_err());
    let saved = dir.repo().load().unwrap();
    assert_eq!(saved.models[1].compatibility, "Unknown");
    assert!(saved.models[1].active_parameters.is_none());
    assert!(controller.active.is_none());
    controller.remove_model(&model_id).unwrap();
    assert_eq!(dir.repo().load().unwrap().models.len(), 1);
    assert_eq!(fs::read(&path).unwrap(), header);
    assert!(controller.remove_model("mock").is_err());
}

#[test]
fn shutdown_cancels_pending_request_and_persists_partial_on_finish() {
    let dir = TestDirectory::new();
    let mut controller = Controller::open(Box::new(dir.repo())).unwrap();
    let session = controller.create_session().unwrap();
    let (generation, _) = controller.begin(&session, "test", "quick", "mock").unwrap();
    controller.shutdown();
    assert!(generation.cancel.is_cancelled());
    controller
        .finish(&generation.request_id, "partial response", "complete")
        .unwrap();
    let reopened = dir.repo().load().unwrap();
    assert_eq!(reopened.sessions[0].messages[1].status, "cancelled");
    assert_eq!(reopened.sessions[0].messages[1].text, "partial response");
}

#[test]
fn unsupported_schema_and_oversized_state_are_rejected() {
    let dir = TestDirectory::new();
    let state = Snapshot {
        schema_version: 2,
        ..Snapshot::default()
    };
    fs::write(
        dir.0.join("state.json"),
        serde_json::to_vec(&state).unwrap(),
    )
    .unwrap();
    assert!(dir.repo().load().is_err());
    assert!(dir.repo().save(&state).is_err());
    // Test the read bound with a small 16 MiB local fixture, not a model checkpoint.
    let file = fs::OpenOptions::new()
        .write(true)
        .truncate(true)
        .open(dir.0.join("state.json"))
        .unwrap();
    file.set_len(MAX_STATE_BYTES + 1).unwrap();
    assert!(dir.repo().load().is_err());
}
