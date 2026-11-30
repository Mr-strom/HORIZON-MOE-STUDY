use crate::{domain::*, model::inspect_model};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

#[derive(Clone, Default)]
pub struct Cancellation(Arc<(Mutex<bool>, Condvar)>);
impl Cancellation {
    pub fn cancel(&self) {
        let (lock, wake) = &*self.0;
        *lock.lock().unwrap_or_else(|e| e.into_inner()) = true;
        wake.notify_all();
    }
    pub fn is_cancelled(&self) -> bool {
        *self.0 .0.lock().unwrap_or_else(|e| e.into_inner())
    }
    pub fn wait(&self, duration: Duration) -> bool {
        let (lock, wake) = &*self.0;
        let guard = lock.lock().unwrap_or_else(|e| e.into_inner());
        *wake
            .wait_timeout_while(guard, duration, |cancelled| !*cancelled)
            .unwrap_or_else(|e| e.into_inner())
            .0
    }
}
#[derive(Debug, Clone, serde::Serialize)]
pub struct Metrics {
    pub inference_running: bool,
    pub decode_tokens_per_second: Option<f64>,
    pub ttft_ms: Option<u64>,
    pub note: String,
}
pub trait Backend: Send {
    fn inspect(&self, path: &str) -> Result<ModelRecord>;
    fn load(&mut self, model: &ModelRecord, settings: &Settings) -> Result<()>;
    fn stream_generate(
        &self,
        messages: &[Message],
        profile: &str,
        cancel: &Cancellation,
        emit: &mut dyn FnMut(&str) -> Result<()>,
    ) -> Result<()>;
    fn cancel(&self, request: &Cancellation) {
        request.cancel();
    }
    fn unload(&mut self) -> Result<()>;
    fn metrics(&self) -> Metrics;
    fn shutdown(&mut self) -> Result<()> {
        self.unload()
    }
}
#[derive(Default)]
pub struct MockBackend {
    loaded: bool,
}
pub const DEMO_RESPONSE: &str = "This is a deterministic demo response, not model inference.\n\nA useful starting point is to make cancellation part of the interface:\n\n```typescript\ntype GenerationStatus = 'idle' | 'streaming' | 'cancelled';\n\ninterface GenerationRequest {\n  prompt: string;\n  signal: AbortSignal;\n}\n```\n\nIn a real backend, the controller will own the worker lifecycle. This demo lets you check streaming, stop, and saved conversations. No code was executed and no model was loaded.";
impl Backend for MockBackend {
    fn inspect(&self, _: &str) -> Result<ModelRecord> {
        Ok(ModelRecord::demo())
    }
    fn load(&mut self, model: &ModelRecord, settings: &Settings) -> Result<()> {
        settings.validate()?;
        if model.id != "mock" {
            return Err(HorizonError::new(
                ErrorCode::Unsupported,
                "MockBackend only accepts the demo entry.",
            ));
        }
        self.loaded = true;
        Ok(())
    }
    fn stream_generate(
        &self,
        _: &[Message],
        _: &str,
        cancel: &Cancellation,
        emit: &mut dyn FnMut(&str) -> Result<()>,
    ) -> Result<()> {
        if !self.loaded {
            return Err(HorizonError::new(
                ErrorCode::NotFound,
                "Backend is not loaded.",
            ));
        }
        for chunk in DEMO_RESPONSE.as_bytes().chunks(12) {
            if cancel.wait(Duration::from_millis(45)) {
                return Err(HorizonError::new(ErrorCode::Cancelled, "Demo stopped."));
            }
            emit(std::str::from_utf8(chunk).map_err(|_| invalid("Invalid demo text."))?)?;
        }
        Ok(())
    }
    fn unload(&mut self) -> Result<()> {
        self.loaded = false;
        Ok(())
    }
    fn metrics(&self) -> Metrics {
        Metrics {
            inference_running: false,
            decode_tokens_per_second: None,
            ttft_ms: None,
            note: "Mock timing is not an inference benchmark.".into(),
        }
    }
}

/// Legacy synchronous placeholder. The real async CPU adapter is inference.rs over supervised IPC.
pub struct LlamaCppCpuBackend;
fn unavailable<T>() -> Result<T> {
    Err(HorizonError::new(ErrorCode::Unsupported, "Legacy synchronous adapter is disabled. Use inference.rs for the verified supervised asynchronous CPU baseline."))
}
impl Backend for LlamaCppCpuBackend {
    fn inspect(&self, path: &str) -> Result<ModelRecord> {
        inspect_model(path)
    }
    fn load(&mut self, _: &ModelRecord, _: &Settings) -> Result<()> {
        unavailable()
    }
    fn stream_generate(
        &self,
        _: &[Message],
        _: &str,
        _: &Cancellation,
        _: &mut dyn FnMut(&str) -> Result<()>,
    ) -> Result<()> {
        unavailable()
    }
    fn unload(&mut self) -> Result<()> {
        Ok(())
    }
    fn metrics(&self) -> Metrics {
        Metrics {
            inference_running: false,
            decode_tokens_per_second: None,
            ttft_ms: None,
            note: "Legacy synchronous adapter inactive; real CPU baseline uses inference.rs."
                .into(),
        }
    }
}
