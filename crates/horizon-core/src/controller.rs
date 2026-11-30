use crate::{
    backend::{Backend, Cancellation, MockBackend},
    domain::*,
    repository::Repository,
};

#[derive(Clone)]
pub struct Generation {
    pub max_output_tokens: u32,
    pub request_id: String,
    pub session_id: String,
    pub message_id: String,
    pub cancel: Cancellation,
    pub profile: String,
}
#[derive(serde::Serialize, Clone)]
pub struct StreamEvent {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completion: Option<crate::completion::Completion>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revision: Option<u64>,
    pub request_id: String,
    pub session_id: String,
    pub message_id: String,
    pub kind: String,
    pub text: String,
}
impl Generation {
    pub fn event(&self, kind: &str, text: &str) -> StreamEvent {
        StreamEvent {
            completion: None,
            revision: None,
            request_id: self.request_id.clone(),
            session_id: self.session_id.clone(),
            message_id: self.message_id.clone(),
            kind: kind.into(),
            text: text.into(),
        }
    }
}
pub struct Controller {
    unsaved_response: bool,
    last_save_error: Option<String>,
    last_save_unix_ms: Option<u64>,
    #[cfg(windows)]
    benchmark_busy: bool,
    pub state: Snapshot,
    repository: Box<dyn Repository>,
    pub active: Option<Generation>,
    #[cfg(windows)]
    ipc: std::sync::Mutex<Option<crate::worker_ipc::IpcSession>>,
    #[cfg(windows)]
    fixture_gate: std::sync::Mutex<()>,
    #[cfg(windows)]
    supervisor: std::sync::Mutex<Option<crate::supervisor::Supervisor>>,
}
impl Controller {
    pub fn open(repository: Box<dyn Repository>) -> Result<Self> {
        Ok(Self {
            unsaved_response: false,
            last_save_error: None,
            last_save_unix_ms: None,
            #[cfg(windows)]
            benchmark_busy: false,
            state: repository.load()?,
            repository,
            active: None,
            #[cfg(windows)]
            ipc: std::sync::Mutex::new(None),
            #[cfg(windows)]
            fixture_gate: std::sync::Mutex::new(()),
            #[cfg(windows)]
            supervisor: std::sync::Mutex::new(None),
        })
    }
    fn benchmark_reserved(&self) -> bool {
        #[cfg(windows)]
        {
            self.benchmark_busy
        }
        #[cfg(not(windows))]
        {
            false
        }
    }
    fn idle(&self) -> Result<()> {
        if self.unsaved_response {
            return Err(HorizonError::new(
                ErrorCode::Storage,
                "An unsaved response is still in memory. Retry saving before making changes.",
            ));
        }
        if self.active.is_some() || self.benchmark_reserved() {
            Err(HorizonError::new(
                ErrorCode::Busy,
                "Stop the active response first.",
            ))
        } else {
            Ok(())
        }
    }
    fn commit(&mut self, state: Snapshot) -> Result<()> {
        if let Err(e) = self.repository.save(&state) {
            self.last_save_error = Some(e.to_string());
            return Err(e);
        }
        self.last_save_error = None;
        self.last_save_unix_ms = Some(now());
        self.state = state;
        Ok(())
    }
    pub fn create_session(&mut self) -> Result<String> {
        self.idle()?;
        if self.state.sessions.len() >= 100 {
            return Err(invalid("Conversation limit reached (100)."));
        }
        let mut next = self.state.clone();
        let id = id();
        next.sessions.insert(
            0,
            Session {
                id: id.clone(),
                title: "New conversation".into(),
                updated_at: now(),
                messages: vec![],
            },
        );
        self.commit(next)?;
        Ok(id)
    }
    pub fn rename_session(&mut self, session_id: &str, title: &str) -> Result<()> {
        self.idle()?;
        if title.trim().is_empty() || title.len() > 240 {
            return Err(invalid("Use a conversation name of 1–240 bytes."));
        }
        let mut next = self.state.clone();
        let session = next
            .sessions
            .iter_mut()
            .find(|s| s.id == session_id)
            .ok_or_else(|| HorizonError::new(ErrorCode::NotFound, "Conversation not found."))?;
        session.title = title.trim().into();
        self.commit(next)
    }
    pub fn delete_session(&mut self, session_id: &str) -> Result<()> {
        self.idle()?;
        let mut next = self.state.clone();
        if !next.sessions.iter().any(|s| s.id == session_id) {
            return Err(HorizonError::new(
                ErrorCode::NotFound,
                "Conversation not found.",
            ));
        }
        next.sessions.retain(|s| s.id != session_id);
        self.commit(next)
    }
    pub fn save_settings(&mut self, settings: Settings) -> Result<()> {
        self.idle()?;
        settings.validate()?;
        let mut next = self.state.clone();
        next.settings = settings;
        self.commit(next)
    }
    pub fn register(&mut self, record: ModelRecord) -> Result<()> {
        self.idle()?;
        let mut next = self.state.clone();
        if next.models.iter().any(|m| m.path == record.path) {
            return Err(invalid("That model path is already registered."));
        }
        if next.models.len() >= 100 {
            return Err(invalid("Model registry limit reached (100)."));
        }
        next.models.push(record);
        self.commit(next)
    }
    pub fn remove_model(&mut self, model_id: &str) -> Result<()> {
        self.idle()?;
        if model_id == "mock" {
            return Err(invalid("The built-in demo cannot be removed."));
        }
        let mut next = self.state.clone();
        next.models.retain(|m| m.id != model_id);
        self.commit(next)
    }
    pub fn begin(
        &mut self,
        session_id: &str,
        prompt: &str,
        profile: &str,
        model_id: &str,
    ) -> Result<(Generation, MockBackend)> {
        self.idle()?;
        if prompt.trim().is_empty() || prompt.len() > 16384 || !["quick", "deep"].contains(&profile)
        {
            return Err(invalid("Enter 1–16,384 UTF-8 bytes and a valid profile."));
        }
        if model_id != "mock" {
            return Err(HorizonError::new(
                ErrorCode::Unsupported,
                "Real inference is disabled. Select Horizon Demo.",
            ));
        }
        let mut backend = MockBackend::default();
        backend.load(&ModelRecord::demo(), &self.state.settings)?;
        let generation = self.begin_messages(session_id, prompt, profile, "mock")?;
        Ok((generation, backend))
    }
    fn begin_messages(
        &mut self,
        session_id: &str,
        prompt: &str,
        profile: &str,
        backend_id: &str,
    ) -> Result<Generation> {
        self.idle()?;
        if prompt.trim().is_empty() || prompt.len() > 16384 || !["quick", "deep"].contains(&profile)
        {
            return Err(invalid("Invalid prompt/profile"));
        }
        let mut next = self.state.clone();
        let session = next
            .sessions
            .iter_mut()
            .find(|s| s.id == session_id)
            .ok_or_else(|| HorizonError::new(ErrorCode::NotFound, "Conversation not found."))?;
        if session.messages.len() > 198 {
            return Err(invalid(
                "Conversation limit reached (200 messages). Start a new chat.",
            ));
        }
        let generation = Generation {
            max_output_tokens: 128,
            request_id: id(),
            session_id: session_id.into(),
            message_id: id(),
            cancel: Cancellation::default(),
            profile: profile.into(),
        };
        if session.messages.is_empty() {
            session.title = prompt.trim().chars().take(50).collect();
        }
        session.updated_at = now();
        session.messages.push(Message {
            completion: None,
            id: id(),
            role: "user".into(),
            text: prompt.trim().into(),
            created_at: now(),
            status: "complete".into(),
            backend: backend_id.into(),
            profile: profile.into(),
        });
        session.messages.push(Message {
            completion: None,
            id: generation.message_id.clone(),
            role: "assistant".into(),
            text: String::new(),
            created_at: now(),
            status: "streaming".into(),
            backend: backend_id.into(),
            profile: profile.into(),
        });
        self.commit(next)?;
        self.active = Some(generation.clone());
        Ok(generation)
    }
    pub fn cancel(&self, request_id: &str) -> Result<()> {
        match &self.active {
            Some(g) if g.request_id == request_id => {
                g.cancel.cancel();
                #[cfg(windows)]
                if let Ok(slot) = self.ipc.lock() {
                    if let Some(session) = slot.as_ref() {
                        if session.snapshot().backend == "llama.cpp_cpu" {
                            session.cancel();
                        }
                    }
                }
                Ok(())
            }
            _ => Err(HorizonError::new(
                ErrorCode::NotFound,
                "Request is no longer active.",
            )),
        }
    }
    pub fn finish(&mut self, request_id: &str, text: &str, status: &str) -> Result<()> {
        self.finish_with_completion(request_id, text, status, None)
    }
    pub fn finish_with_completion(
        &mut self,
        request_id: &str,
        text: &str,
        status: &str,
        completion: Option<crate::completion::Completion>,
    ) -> Result<()> {
        let active = self
            .active
            .as_ref()
            .ok_or_else(|| HorizonError::new(ErrorCode::NotFound, "No active request."))?;
        if active.request_id != request_id {
            return Err(invalid("Stale generation result rejected."));
        }
        if text.len() > 32768
            || !["complete", "cancelled", "error"].contains(&status)
            || completion.as_ref().is_some_and(|c| !c.validate())
        {
            return Err(invalid("Invalid completion result."));
        }
        let mut next = self.state.clone();
        if let Some(message) = next
            .sessions
            .iter_mut()
            .find(|s| s.id == active.session_id)
            .and_then(|s| s.messages.iter_mut().find(|m| m.id == active.message_id))
        {
            message.text = text.into();
            message.completion = completion;
            message.status = if active.cancel.is_cancelled() {
                "cancelled"
            } else {
                status
            }
            .into();
        }
        let saved = self.repository.save(&next);
        self.unsaved_response = saved.is_err();
        self.last_save_error = saved.as_ref().err().map(ToString::to_string);
        if saved.is_ok() {
            self.last_save_unix_ms = Some(now());
        }
        // Keep the response visible even if disk persistence fails; report the failure.
        self.state = next;
        self.active = None;
        saved
    }
    pub fn has_unsaved_response(&self) -> bool {
        self.unsaved_response
    }
    pub fn retry_save(&mut self) -> Result<()> {
        if self.active.is_some() || self.benchmark_reserved() {
            return Err(HorizonError::new(
                ErrorCode::Busy,
                "Wait for the active request before retrying a save.",
            ));
        }
        match self.repository.save(&self.state) {
            Ok(()) => {
                self.unsaved_response = false;
                self.last_save_error = None;
                self.last_save_unix_ms = Some(now());
                Ok(())
            }
            Err(e) => {
                self.last_save_error = Some(e.to_string());
                Err(e)
            }
        }
    }
    pub fn persistence_status(&self) -> PersistenceStatus {
        let path = self.repository.state_path();
        let metadata = path.as_ref().and_then(|p| std::fs::metadata(p).ok());
        PersistenceStatus {
            state_path: path.as_ref().map(|p| p.display().to_string()),
            state_bytes: metadata.as_ref().map(|m| m.len()),
            state_modified_unix_ms: metadata
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_millis() as u64),
            pending_save_exists: path
                .as_ref()
                .and_then(|p| p.parent())
                .is_some_and(|p| p.join("state.pending").exists()),
            unsaved_response: self.unsaved_response,
            last_error: self.last_save_error.clone(),
            last_save_unix_ms: self.last_save_unix_ms,
            session_count: self.state.sessions.len(),
        }
    }
    pub fn shutdown(&self) {
        #[cfg(windows)]
        if let Ok(mut ipc) = self.ipc.lock() {
            if let Some(session) = ipc.as_mut() {
                session.shutdown();
            }
        }
        #[cfg(windows)]
        if let Ok(mut worker) = self.supervisor.lock() {
            worker.take();
        }
        if let Some(active) = &self.active {
            active.cancel.cancel();
        }
    }
}

#[derive(Clone, serde::Serialize)]
pub struct PersistenceStatus {
    pub state_path: Option<String>,
    pub state_bytes: Option<u64>,
    pub state_modified_unix_ms: Option<u64>,
    pub pending_save_exists: bool,
    pub unsaved_response: bool,
    pub last_error: Option<String>,
    pub last_save_unix_ms: Option<u64>,
    pub session_count: usize,
}
#[cfg(windows)]
impl Controller {
    /// Trusted Rust diagnostic API only. No renderer launch command is registered.
    pub fn launch_fixture(
        &self,
        fixture: &crate::supervisor::ApprovedFixture,
        mode: crate::supervisor::FixtureMode,
        limit_mib: usize,
    ) -> std::io::Result<()> {
        if self.benchmark_busy {
            return Err(std::io::Error::other("Benchmark owns the worker slot"));
        }
        let _gate = self
            .fixture_gate
            .lock()
            .map_err(|_| std::io::Error::other("Fixture gate failed"))?;
        if self
            .ipc_report()
            .is_some_and(|r| !r.terminal() || !r.cleanup_confirmed())
        {
            return Err(std::io::Error::other("An IPC fixture is already running"));
        }
        let mut slot = self
            .supervisor
            .lock()
            .map_err(|_| std::io::Error::other("Supervisor lock poisoned"))?;
        if slot
            .as_mut()
            .is_some_and(|s| s.snapshot().exit_code.is_none())
        {
            return Err(std::io::Error::other("A fixture is already running"));
        }
        *slot = Some(crate::supervisor::Supervisor::launch(
            fixture, mode, limit_mib,
        )?);
        Ok(())
    }
    pub fn fixture_report(&self) -> Option<crate::supervisor::WorkerReport> {
        self.supervisor.lock().ok()?.as_mut().map(|s| s.snapshot())
    }
    pub fn cancel_fixture(
        &self,
        grace: std::time::Duration,
    ) -> std::io::Result<crate::supervisor::WorkerReport> {
        self.supervisor
            .lock()
            .map_err(|_| std::io::Error::other("Supervisor lock poisoned"))?
            .as_mut()
            .ok_or_else(|| std::io::Error::other("No fixture"))?
            .cancel(grace)
    }
}

#[cfg(windows)]
impl Controller {
    pub fn start_ipc(
        &self,
        fixture: &crate::supervisor::ApprovedFixture,
        scenario: crate::worker_ipc::FixtureScenario,
        limits: crate::worker_ipc::Limits,
    ) -> std::io::Result<String> {
        if self.benchmark_busy {
            return Err(std::io::Error::other("Benchmark owns the worker slot"));
        }
        let _gate = self
            .fixture_gate
            .lock()
            .map_err(|_| std::io::Error::other("Fixture gate failed"))?;
        if self.fixture_report().is_some_and(|r| r.exit_code.is_none()) {
            return Err(std::io::Error::other("A legacy fixture is already running"));
        }
        let mut slot = self
            .ipc
            .lock()
            .map_err(|_| std::io::Error::other("IPC lock failed"))?;
        if slot.as_ref().is_some_and(|s| {
            let report = s.snapshot();
            !report.terminal() || !report.cleanup_confirmed()
        }) {
            return Err(std::io::Error::other("One IPC fixture at a time"));
        }
        let session = crate::worker_ipc::IpcSession::start(fixture, scenario, limits)?;
        let id = session.snapshot().request_id;
        *slot = Some(session);
        Ok(id)
    }
    pub fn ipc_report(&self) -> Option<crate::worker_ipc::IpcReport> {
        self.ipc.lock().ok()?.as_ref().map(|s| s.snapshot())
    }
    pub fn ipc_chat_report(&self) -> Option<crate::worker_ipc::ChatReport> {
        self.ipc.lock().ok()?.as_ref().map(|s| s.chat_snapshot())
    }
    pub fn cancel_ipc(&self, id: &str) -> std::io::Result<()> {
        let slot = self
            .ipc
            .lock()
            .map_err(|_| std::io::Error::other("IPC lock failed"))?;
        let session = slot
            .as_ref()
            .ok_or_else(|| std::io::Error::other("No IPC fixture"))?;
        if session.snapshot().request_id != id {
            return Err(std::io::Error::other("Stale IPC request ID"));
        }
        session.cancel();
        Ok(())
    }
}

#[cfg(windows)]
impl Controller {
    pub fn register_baseline(&mut self) -> Result<()> {
        self.idle()?;
        let path = crate::inference::model_path();
        // canonicalize adds the Windows extended-path prefix. Convert this fixed
        // trusted path back before the general inspector applies its local-drive policy.
        let text = path.to_str().ok_or_else(|| invalid("Invalid model path"))?;
        let mut record = crate::model::inspect_model(text.strip_prefix(r"\\?\").unwrap_or(text))?;
        if record.compatibility == "Incompatible"
            || record.bytes != Some(crate::inference::MODEL_BYTES)
        {
            return Err(invalid(
                "Approved baseline file is missing, truncated or incompatible",
            ));
        }
        record.id = crate::inference::MODEL_ID.into();
        record.name = "Qwen2.5 Coder 1.5B · CPU baseline".into();
        record.sha256 = Some(crate::inference::MODEL_SHA.into());
        record.license = Some("Apache-2.0".into());
        record.source = Some("Qwen/Qwen2.5-Coder-1.5B-Instruct-GGUF".into());
        record.architecture = Some("qwen2".into());
        record.quantization = Some("Q4_K_M".into());
        record.backend_requirements = "Pinned llama.cpp b12015 CPU-only".into();
        record.compatibility = "Supported".into();
        record.reason="Approved pinned baseline; full integrity rechecked before each load. 4 threads, 2048 context. Chat defaults to 128 output tokens; explicit 256/384 choices. Benchmark baseline stays 128.".into();
        let mut next = self.state.clone();
        next.models
            .retain(|m| m.id != record.id && m.path != record.path);
        next.models.push(record);
        self.commit(next)
    }
    pub fn begin_real(
        &mut self,
        session_id: &str,
        prompt: &str,
        profile: &str,
        model_id: &str,
    ) -> Result<Generation> {
        self.begin_real_with_limit(
            session_id,
            prompt,
            profile,
            model_id,
            crate::inference::DEFAULT_OUTPUT_TOKEN_LIMIT,
        )
    }
    pub fn begin_real_with_limit(
        &mut self,
        session_id: &str,
        prompt: &str,
        profile: &str,
        model_id: &str,
        max_output_tokens: u32,
    ) -> Result<Generation> {
        if !crate::completion::valid_chat_limit(max_output_tokens) {
            return Err(invalid(
                "Choose an explicit 128, 256 or 384 token output limit",
            ));
        }
        if model_id != crate::inference::MODEL_ID
            || !self.state.models.iter().any(|m| {
                m.id == model_id && m.sha256.as_deref() == Some(crate::inference::MODEL_SHA)
            })
        {
            return Err(invalid(
                "Select the approved CPU baseline from the model library",
            ));
        }
        let mut generation = self.begin_messages(session_id, prompt, profile, "llama.cpp_cpu")?;
        generation.max_output_tokens = max_output_tokens;
        self.active = Some(generation.clone());
        Ok(generation)
    }
    pub fn start_real(&self, request_id: &str) -> std::io::Result<()> {
        if self.benchmark_busy {
            return Err(std::io::Error::other("Benchmark owns the worker slot"));
        }
        let _gate = self
            .fixture_gate
            .lock()
            .map_err(|_| std::io::Error::other("Worker gate failed"))?;
        let generation = self
            .active
            .as_ref()
            .filter(|g| g.request_id == request_id)
            .ok_or_else(|| std::io::Error::other("Expired generation"))?;
        if generation.cancel.is_cancelled() {
            return Err(std::io::Error::other("Generation cancelled before launch"));
        }
        let chat = self
            .state
            .sessions
            .iter()
            .find(|s| s.id == generation.session_id)
            .ok_or_else(|| std::io::Error::other("Missing conversation"))?;
        if chat
            .messages
            .last()
            .is_none_or(|m| m.backend != "llama.cpp_cpu")
        {
            return Err(std::io::Error::other("Not a real inference ticket"));
        }
        if self.fixture_report().is_some_and(|r| r.exit_code.is_none()) {
            return Err(std::io::Error::other(
                "Stop the diagnostic fixture before loading",
            ));
        }
        let mut slot = self
            .ipc
            .lock()
            .map_err(|_| std::io::Error::other("IPC lock failed"))?;
        if slot.as_ref().is_some_and(|s| {
            let report = s.snapshot();
            !report.terminal() || !report.cleanup_confirmed()
        }) {
            return Err(std::io::Error::other("One supervised worker at a time"));
        }
        let mut messages: Vec<_> = chat
            .messages
            .iter()
            .filter(|m| m.status == "complete")
            .rev()
            .take(30)
            .map(|m| crate::inference::ChatMessage {
                role: m.role.clone(),
                content: m.text.clone(),
            })
            .collect();
        messages.reverse();
        let mut request = crate::inference::InferenceRequest {
            messages,
            max_tokens: generation.max_output_tokens,
            probe: false,
        };
        while serde_json::to_vec(&request)?.len() > 15000 && request.messages.len() > 1 {
            request.messages.remove(0);
        }
        *slot = Some(crate::inference::start(request)?);
        Ok(())
    }
    #[cfg(feature = "reliability-tests")]
    pub fn simulate_owned_failure(&self) -> std::io::Result<()> {
        let slot = self
            .ipc
            .lock()
            .map_err(|_| std::io::Error::other("IPC lock failed"))?;
        let session = slot
            .as_ref()
            .filter(|s| !s.snapshot().terminal() && s.snapshot().backend == "llama.cpp_cpu")
            .ok_or_else(|| std::io::Error::other("No active owned inference worker"))?;
        session.simulate_owned_worker_failure()
    }
    pub fn reserve_benchmark(&mut self) -> std::io::Result<()> {
        self.idle().map_err(std::io::Error::other)?;
        if self
            .ipc_report()
            .is_some_and(|r| !r.terminal() || !r.cleanup_confirmed())
            || self.fixture_report().is_some_and(|r| r.exit_code.is_none())
        {
            return Err(std::io::Error::other(
                "Stop the current supervised worker first",
            ));
        }
        self.benchmark_busy = true;
        Ok(())
    }
    pub fn release_benchmark(&mut self) {
        self.benchmark_busy = false;
    }
    pub fn finish_benchmark(&mut self) {
        if let Ok(mut slot) = self.ipc.lock() {
            if let Some(session) = slot.as_mut() {
                session.shutdown();
            }
        }
        self.benchmark_busy = false;
    }

    pub fn start_benchmark_case(&self, prompt: &str) -> std::io::Result<()> {
        if !self.benchmark_busy || self.active.is_some() {
            return Err(std::io::Error::other("No exclusive benchmark reservation"));
        }
        let _gate = self
            .fixture_gate
            .lock()
            .map_err(|_| std::io::Error::other("Worker gate failed"))?;
        let mut slot = self
            .ipc
            .lock()
            .map_err(|_| std::io::Error::other("Worker slot failed"))?;
        if slot.as_ref().is_some_and(|s| {
            let report = s.snapshot();
            !report.terminal() || !report.cleanup_confirmed()
        }) {
            return Err(std::io::Error::other("Worker is still active"));
        }
        *slot = Some(crate::inference::start(
            crate::inference::InferenceRequest {
                messages: vec![crate::inference::ChatMessage {
                    role: "user".into(),
                    content: prompt.into(),
                }],
                max_tokens: 128,
                probe: false,
            },
        )?);
        Ok(())
    }
}
