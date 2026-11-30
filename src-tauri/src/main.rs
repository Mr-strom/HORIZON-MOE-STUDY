#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
use horizon_core::{
    backend::Backend, controller::Controller, diagnostics, domain::*, model,
    repository::JsonRepository,
};
use std::sync::{Arc, Mutex};
use tauri::{Emitter, Manager, State};

struct AppState {
    benchmark: Mutex<Option<horizon_core::benchmark::Task>>,
    benchmark_history: Arc<Mutex<horizon_core::benchmark::History>>,
    real_credit: Arc<Mutex<horizon_core::delivery::StreamCredit>>,
    controller: Arc<Mutex<Option<Controller>>>,
    worker: Mutex<Option<(String, std::thread::JoinHandle<()>)>>,
    startup_error: Option<HorizonError>,
    _instance_lock: Option<std::fs::File>,
}
fn internal(message: &str) -> HorizonError {
    HorizonError::new(ErrorCode::Internal, message)
}
#[tauri::command]
async fn persistence_status(
    state: State<'_, AppState>,
) -> Result<horizon_core::controller::PersistenceStatus> {
    access(&state, |c| Ok(c.persistence_status())).await
}
#[tauri::command]
async fn retry_save(state: State<'_, AppState>) -> Result<()> {
    access(&state, |c| c.retry_save()).await
}
#[tauri::command]
fn reliability_mode() -> bool {
    cfg!(feature = "reliability-tests")
}
#[tauri::command]
async fn test_owned_worker_failure(state: State<'_, AppState>) -> Result<()> {
    #[cfg(feature = "reliability-tests")]
    return access(&state, |c| {
        c.simulate_owned_failure()
            .map_err(|e| internal(&e.to_string()))
    })
    .await;
    #[cfg(not(feature = "reliability-tests"))]
    {
        let _ = state;
        Err(internal(
            "Worker failure injection is absent from this normal build",
        ))
    }
}
#[tauri::command]
async fn acknowledge_stream(
    state: State<'_, AppState>,
    request_id: String,
    revision: u64,
) -> Result<()> {
    if state
        .real_credit
        .lock()
        .map_err(|_| internal("Delivery lock failed"))?
        .acknowledge(&request_id, revision)
    {
        Ok(())
    } else {
        Err(internal("Stale stream acknowledgement"))
    }
}
#[tauri::command]
fn set_profiling(enabled: bool) {
    horizon_core::telemetry::set_enabled(enabled);
}
#[tauri::command]
fn benchmark_status(state: State<'_, AppState>) -> horizon_core::benchmark::SuiteStatus {
    state
        .benchmark
        .lock()
        .ok()
        .and_then(|task| task.as_ref().map(|t| t.status()))
        .unwrap_or_default()
}
#[derive(serde::Serialize)]
struct ProfilingView {
    model_path: String,
    model_bytes: Option<u64>,
    model_readonly_attribute: Option<bool>,
    enabled: bool,
    system: horizon_core::telemetry::SystemReading,
    worker: Option<horizon_core::worker_ipc::IpcReport>,
    benchmark: horizon_core::benchmark::SuiteStatus,
    history: Vec<horizon_core::benchmark::RunSummary>,
    history_error: Option<String>,
}
#[tauri::command]
async fn profiling_view(state: State<'_, AppState>) -> Result<ProfilingView> {
    let (worker, model_path, model_bytes, model_readonly_attribute) = access(&state, |c| {
        let mut report = c.ipc_report().filter(|r| r.backend == "llama.cpp_cpu");
        if let Some(r) = &mut report {
            r.output.clear();
            r.stderr.clear();
            while r.telemetry_samples.len() > 2 {
                r.telemetry_samples.pop_front();
            }
        }
        let path = horizon_core::inference::model_path();
        let metadata = std::fs::metadata(&path).ok();
        Ok((
            report,
            path.display().to_string(),
            metadata.as_ref().map(|m| m.len()),
            metadata.map(|m| m.permissions().readonly()),
        ))
    })
    .await?;
    let benchmark = benchmark_status(state.clone());
    let history = state
        .benchmark_history
        .lock()
        .map_err(|_| internal("Benchmark history lock failed"))?;
    Ok(ProfilingView {
        model_path,
        model_bytes,
        model_readonly_attribute,
        enabled: horizon_core::telemetry::enabled(),
        system: horizon_core::telemetry::system_reading(),
        worker,
        benchmark,
        history: history.summaries(),
        history_error: history.error.clone(),
    })
}
#[tauri::command]
async fn start_benchmark(
    state: State<'_, AppState>,
    plan: horizon_core::benchmark::Plan,
) -> Result<()> {
    let controller = state.controller.clone();
    let history = state.benchmark_history.clone();
    let old = {
        let mut slot = state
            .benchmark
            .lock()
            .map_err(|_| internal("Benchmark task lock failed"))?;
        if slot.as_ref().is_some_and(|t| t.status().active) {
            return Err(internal("A benchmark is already active"));
        }
        slot.take()
    };
    let task = tauri::async_runtime::spawn_blocking(move || {
        drop(old);
        horizon_core::benchmark::Task::start(controller, history, plan)
    })
    .await
    .map_err(|_| internal("Benchmark launch task failed"))?
    .map_err(|e| internal(&e.to_string()))?;
    *state
        .benchmark
        .lock()
        .map_err(|_| internal("Benchmark task lock failed"))? = Some(task);
    Ok(())
}
#[tauri::command]
fn cancel_benchmark(state: State<'_, AppState>) -> Result<()> {
    if let Some(task) = state
        .benchmark
        .lock()
        .map_err(|_| internal("Benchmark task lock failed"))?
        .as_ref()
    {
        task.cancel();
    }
    Ok(())
}
#[tauri::command]
fn benchmark_result(
    state: State<'_, AppState>,
    id: String,
) -> Result<Option<horizon_core::benchmark::RunResult>> {
    if id.len() > 100 {
        return Err(internal("Invalid benchmark result ID"));
    }
    Ok(state
        .benchmark_history
        .lock()
        .map_err(|_| internal("Benchmark history lock failed"))?
        .result(&id))
}
async fn access<T: Send + 'static>(
    state: &State<'_, AppState>,
    operation: impl FnOnce(&mut Controller) -> Result<T> + Send + 'static,
) -> Result<T> {
    if let Some(error) = &state.startup_error {
        return Err(error.clone());
    }
    let controller = state.controller.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut controller = controller
            .lock()
            .map_err(|_| internal("Controller lock failed."))?;
        operation(
            controller
                .as_mut()
                .ok_or_else(|| internal("Controller is unavailable."))?,
        )
    })
    .await
    .map_err(|_| internal("Controller task failed."))?
}
#[tauri::command]
async fn snapshot(state: State<'_, AppState>) -> Result<Snapshot> {
    access(&state, |c| Ok(c.state.clone())).await
}
#[tauri::command]
async fn create_session(state: State<'_, AppState>) -> Result<String> {
    access(&state, |c| c.create_session()).await
}
#[tauri::command]
async fn rename_session(
    state: State<'_, AppState>,
    session_id: String,
    title: String,
) -> Result<()> {
    access(&state, move |c| c.rename_session(&session_id, &title)).await
}
#[tauri::command]
async fn delete_session(state: State<'_, AppState>, session_id: String) -> Result<()> {
    access(&state, move |c| c.delete_session(&session_id)).await
}
#[tauri::command]
async fn save_settings(state: State<'_, AppState>, settings: Settings) -> Result<()> {
    access(&state, move |c| c.save_settings(settings)).await
}
#[tauri::command]
async fn inspect_model(path: String) -> Result<ModelRecord> {
    tauri::async_runtime::spawn_blocking(move || model::inspect_model(&path))
        .await
        .map_err(|_| internal("Inspection failed."))?
}
#[tauri::command]
async fn register_model(state: State<'_, AppState>, path: String) -> Result<()> {
    // Reinspect at the trust boundary; never persist a renderer-supplied capability report.
    access(&state, move |c| c.register(model::inspect_model(&path)?)).await
}
#[tauri::command]
async fn remove_model(state: State<'_, AppState>, model_id: String) -> Result<()> {
    access(&state, move |c| c.remove_model(&model_id)).await
}
#[tauri::command]
async fn get_diagnostics() -> diagnostics::Diagnostics {
    diagnostics::diagnostics()
}

#[derive(serde::Serialize)]
struct Ticket {
    request_id: String,
    snapshot: Snapshot,
}
#[tauri::command]
async fn prepare_generation(
    state: State<'_, AppState>,
    session_id: String,
    prompt: String,
    profile: String,
    model_id: String,
) -> Result<Ticket> {
    access(&state, move |c| {
        let (generation, _) = c.begin(&session_id, &prompt, &profile, &model_id)?;
        Ok(Ticket {
            request_id: generation.request_id,
            snapshot: c.state.clone(),
        })
    })
    .await
}
#[tauri::command]
async fn run_generation(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    request_id: String,
) -> Result<()> {
    let controller = state.controller.clone();
    let generation = access(&state, move |c| {
        c.active
            .as_ref()
            .filter(|g| g.request_id == request_id)
            .cloned()
            .ok_or_else(|| internal("Generation ticket has expired."))
    })
    .await?;
    let mut worker = state
        .worker
        .lock()
        .map_err(|_| internal("Worker lock failed."))?;
    if worker
        .as_ref()
        .is_some_and(|(id, w)| id == &generation.request_id && !w.is_finished())
    {
        return Err(HorizonError::new(
            ErrorCode::Busy,
            "A stream is already active.",
        ));
    }
    if let Some((_, old)) = worker.take() {
        let _ = old.join();
    }
    let fallback = generation.clone();
    let thread = std::thread::Builder::new()
        .name("horizon-mock".into())
        .spawn(move || {
            let mut text = String::new();
            let outcome =
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<()> {
                    let mut backend = horizon_core::backend::MockBackend::default();
                    backend.load(&ModelRecord::demo(), &Settings::default())?;
                    let result = backend.stream_generate(
                        &[],
                        &generation.profile,
                        &generation.cancel,
                        &mut |chunk| {
                            text.push_str(chunk);
                            app.emit("horizon-stream", generation.event("chunk", &text))
                                .map_err(|_| internal("Window disconnected."))
                        },
                    );
                    backend.shutdown()?;
                    result
                }))
                .unwrap_or_else(|_| Err(internal("Mock worker failed.")));
            let status = match &outcome {
                Ok(()) => "complete",
                Err(e) if e.code == ErrorCode::Cancelled => "cancelled",
                Err(_) => "error",
            };
            let saved = controller
                .lock()
                .map_err(|_| internal("Controller lock failed."))
                .and_then(|mut c| {
                    c.as_mut()
                        .ok_or_else(|| internal("Controller is unavailable."))?
                        .finish(&generation.request_id, &text, status)
                });
            let final_status = if generation.cancel.is_cancelled() {
                "cancelled"
            } else {
                status
            };
            let _ = app.emit("horizon-stream", generation.event(final_status, &text));
            if let Err(e) = saved {
                let _ = app.emit("horizon-error", e);
            }
            if let Err(e) = outcome {
                if e.code != ErrorCode::Cancelled {
                    let _ = app.emit("horizon-error", e);
                }
            }
        });
    match thread {
        Ok(thread) => {
            *worker = Some((fallback.request_id, thread));
            Ok(())
        }
        Err(_) => {
            let mut c = state
                .controller
                .lock()
                .map_err(|_| internal("Controller lock failed."))?;
            c.as_mut()
                .ok_or_else(|| internal("Controller is unavailable."))?
                .finish(&fallback.request_id, "", "error")?;
            Err(internal("Could not start the demo worker."))
        }
    }
}
#[tauri::command]
async fn cancel_generation(state: State<'_, AppState>, request_id: String) -> Result<()> {
    let mut worker = state
        .worker
        .lock()
        .map_err(|_| internal("Worker lock failed."))?;
    let mut c = state
        .controller
        .lock()
        .map_err(|_| internal("Controller lock failed."))?;
    let c = c
        .as_mut()
        .ok_or_else(|| internal("Controller is unavailable."))?;
    c.cancel(&request_id)?;
    if worker
        .as_ref()
        .is_none_or(|(id, w)| id != &request_id || w.is_finished())
    {
        if let Some((_, old)) = worker.take() {
            let _ = old.join();
        }
        c.finish(&request_id, "", "cancelled")?;
    }
    Ok(())
}
#[tauri::command]
async fn start_fixture_ipc(
    state: State<'_, AppState>,
    scenario: horizon_core::worker_ipc::FixtureScenario,
) -> Result<String> {
    access(&state, move |c| {
        let path = std::env::current_exe()
            .map_err(|e| internal(&e.to_string()))?
            .parent()
            .ok_or_else(|| internal("Missing application directory"))?
            .join("horizon-fixture.exe");
        let fixture = horizon_core::supervisor::ApprovedFixture::approve(&path)
            .map_err(|e| internal(&format!("Trusted fixture unavailable: {e}")))?;
        c.start_ipc(
            &fixture,
            scenario,
            horizon_core::worker_ipc::Limits::default(),
        )
        .map_err(|e| internal(&e.to_string()))
    })
    .await
}
#[tauri::command]
async fn fixture_ipc_status(
    state: State<'_, AppState>,
) -> Result<Option<horizon_core::worker_ipc::IpcReport>> {
    access(&state, |c| {
        Ok(c.ipc_report().filter(|r| r.backend == "fixture"))
    })
    .await
}
#[tauri::command]
async fn cancel_fixture_ipc(state: State<'_, AppState>, request_id: String) -> Result<()> {
    access(&state, move |c| {
        c.cancel_ipc(&request_id)
            .map_err(|e| internal(&e.to_string()))
    })
    .await
}
#[tauri::command]
async fn register_cpu_baseline(state: State<'_, AppState>) -> Result<()> {
    tauri::async_runtime::spawn_blocking(horizon_core::inference::verify_model)
        .await
        .map_err(|_| internal("Integrity task failed"))?
        .map_err(|e| internal(&e.to_string()))?;
    access(&state, |c| c.register_baseline()).await
}
#[tauri::command]
async fn prepare_real_generation(
    state: State<'_, AppState>,
    session_id: String,
    prompt: String,
    profile: String,
    model_id: String,
    max_output_tokens: Option<u32>,
) -> Result<Ticket> {
    access(&state, move |c| {
        let g = c.begin_real_with_limit(
            &session_id,
            &prompt,
            &profile,
            &model_id,
            max_output_tokens.unwrap_or(horizon_core::inference::DEFAULT_OUTPUT_TOKEN_LIMIT),
        )?;
        Ok(Ticket {
            request_id: g.request_id,
            snapshot: c.state.clone(),
        })
    })
    .await
}
#[tauri::command]
async fn inference_status(
    state: State<'_, AppState>,
) -> Result<Option<horizon_core::worker_ipc::IpcReport>> {
    access(&state, |c| {
        Ok(c.ipc_report().filter(|r| r.backend == "llama.cpp_cpu"))
    })
    .await
}
#[tauri::command]
async fn run_real_generation(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    request_id: String,
) -> Result<()> {
    let generation = access(&state, move |c| {
        c.start_real(&request_id)
            .map_err(|e| internal(&e.to_string()))?;
        c.active
            .clone()
            .ok_or_else(|| internal("Missing generation"))
    })
    .await?;
    let controller = state.controller.clone();
    let credit = state.real_credit.clone();
    credit
        .lock()
        .map_err(|_| internal("Delivery lock failed"))?
        .begin(&generation.request_id);
    let fallback = generation.clone();
    let mut worker = state
        .worker
        .lock()
        .map_err(|_| internal("Worker lock failed"))?;
    if let Some((_, old)) = worker.take() {
        let _ = old.join();
    }
    let handle = std::thread::Builder::new()
        .name("horizon-real-bridge".into())
        .spawn(move || {
            let mut last = String::new();
            loop {
                let report = controller
                    .lock()
                    .ok()
                    .and_then(|c| c.as_ref().and_then(|c| c.ipc_chat_report()));
                let Some(report) = report else {
                    break;
                };
                if !report.terminal() && report.output != last && !generation.cancel.is_cancelled()
                {
                    let revision = credit
                        .lock()
                        .ok()
                        .and_then(|mut c| c.reserve(&generation.request_id));
                    if let Some(revision) = revision {
                        last = report.output.clone();
                        let mut event = generation.event("chunk", &last);
                        event.revision = Some(revision);
                        let _ = app.emit("horizon-stream", event);
                    }
                }
                if report.terminal() {
                    let completion = horizon_core::completion::Completion::from_metrics(
                        report.metrics.as_ref(),
                        generation.max_output_tokens,
                    );
                    let status = if generation.cancel.is_cancelled() || report.state == "cancelled"
                    {
                        "cancelled"
                    } else if report.state == "completed" {
                        "complete"
                    } else {
                        "error"
                    };
                    let saved = controller
                        .lock()
                        .map_err(|_| internal("Controller lock failed"))
                        .and_then(|mut c| {
                            c.as_mut()
                                .ok_or_else(|| internal("Controller unavailable"))?
                                .finish_with_completion(
                                    &generation.request_id,
                                    &report.output,
                                    status,
                                    Some(completion.clone()),
                                )
                        });
                    let mut terminal_event = generation.event(status, &report.output);
                    terminal_event.completion = Some(completion);
                    let _ = app.emit("horizon-stream", terminal_event);
                    if report.state == "error" {
                        let _ = app.emit(
                            "horizon-error",
                            internal(report.reason.as_deref().unwrap_or("Real inference failed")),
                        );
                    }
                    if let Err(e) = saved {
                        let _ = app.emit("horizon-error", e);
                    }
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
        });
    match handle {
        Ok(thread) => {
            *worker = Some((fallback.request_id, thread));
            Ok(())
        }
        Err(e) => {
            let mut c = state
                .controller
                .lock()
                .map_err(|_| internal("Controller unavailable"))?;
            if let Some(c) = c.as_mut() {
                let _ = c.cancel(&fallback.request_id);
                let _ = c.finish(&fallback.request_id, "", "error");
            }
            Err(internal(&e.to_string()))
        }
    }
}
fn main() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .on_window_event(|window,event|{
            if let tauri::WindowEvent::CloseRequested{api,..}=event {
                if let Some(state)=window.app_handle().try_state::<AppState>() {
                    match state.controller.try_lock(){
                        Ok(c) if c.as_ref().is_some_and(|c|c.has_unsaved_response())=>{api.prevent_close();let _=window.emit("horizon-error",internal("The response has not been saved. Use Retry save before closing Horizon."));},
                        Err(std::sync::TryLockError::WouldBlock)=>{api.prevent_close();let _=window.emit("horizon-error",internal("A save or controller operation is busy. Wait briefly before closing Horizon."));},
                        _=>{}
                    }
                }
            }
        })
        .setup(|app| {
            let initialize = || -> Result<(Controller, std::fs::File)> {
                let storage = |e: String| HorizonError::new(ErrorCode::Storage, e);
                let directory = app.path().app_data_dir().map_err(|e| storage(e.to_string()))?;
                std::fs::create_dir_all(&directory).map_err(|e| storage(e.to_string()))?;
                let mut options = std::fs::OpenOptions::new(); options.read(true).write(true).create(true).truncate(false);
                #[cfg(windows)] { use std::os::windows::fs::OpenOptionsExt; options.share_mode(0); }
                let instance_lock = options.open(directory.join("instance.lock")).map_err(|e| storage(format!("Cannot open Horizon state. Close any other Horizon window and check directory permissions. {e}")))?;
                let controller = Controller::open(Box::new(JsonRepository { directory }))?;
                Ok((controller, instance_lock))
            };
            let (controller, instance_lock, startup_error) = match initialize() {
                Ok((controller, lock)) => (Some(controller), Some(lock), None),
                Err(error) => (None, None, Some(error)),
            };
            let benchmark_history=match app.path().app_data_dir(){Ok(path)=>horizon_core::benchmark::History::open(path),Err(e)=>horizon_core::benchmark::History::unavailable(e.to_string())};
            app.manage(AppState { benchmark:Mutex::new(None),benchmark_history:Arc::new(Mutex::new(benchmark_history)), real_credit: Arc::new(Mutex::new(horizon_core::delivery::StreamCredit::default())), controller: Arc::new(Mutex::new(controller)), worker: Mutex::new(None), startup_error, _instance_lock: instance_lock });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![persistence_status,retry_save,set_profiling,benchmark_status,profiling_view,start_benchmark,cancel_benchmark,benchmark_result,acknowledge_stream,reliability_mode,test_owned_worker_failure,register_cpu_baseline,prepare_real_generation,run_real_generation,inference_status,start_fixture_ipc,fixture_ipc_status,cancel_fixture_ipc,snapshot,create_session,rename_session,delete_session,save_settings,inspect_model,register_model,remove_model,get_diagnostics,prepare_generation,run_generation,cancel_generation])
        .build(tauri::generate_context!())
        .expect("Horizon could not start. Check local state permissions, state integrity, or another running instance.");
    app.run(|app, event| {
        if matches!(event, tauri::RunEvent::Exit) {
            let state = app.state::<AppState>();
            if let Ok(mut slot) = state.benchmark.lock() {
                if let Some(mut task) = slot.take() {
                    task.shutdown();
                }
            }

            if let Ok(c) = state.controller.lock() {
                if let Some(c) = c.as_ref() {
                    c.shutdown();
                }
            }
            if let Ok(mut worker) = state.worker.lock() {
                if let Some((_, thread)) = worker.take() {
                    let _ = thread.join();
                }
            };
        }
    });
}
