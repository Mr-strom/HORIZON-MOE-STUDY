use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}
pub fn id() -> String {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    format!("{}-{}", now(), NEXT.fetch_add(1, Ordering::Relaxed))
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    InvalidInput,
    Busy,
    NotFound,
    Storage,
    Unsupported,
    Cancelled,
    Internal,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HorizonError {
    pub code: ErrorCode,
    pub message: String,
}
impl HorizonError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}
impl std::fmt::Display for HorizonError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}
impl std::error::Error for HorizonError {}
pub type Result<T> = std::result::Result<T, HorizonError>;
pub fn invalid(message: &str) -> HorizonError {
    HorizonError::new(ErrorCode::InvalidInput, message)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub memory_target_mib: u32,
    pub cpu_threads: u32,
    pub context_tokens: u32,
    pub max_output_tokens: u32,
    pub theme: String,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            memory_target_mib: 4096,
            cpu_threads: 4,
            context_tokens: 2048,
            max_output_tokens: 256,
            theme: "system".into(),
        }
    }
}
impl Settings {
    pub fn validate(&self) -> Result<()> {
        if !(512..=4096).contains(&self.memory_target_mib)
            || !(1..=4).contains(&self.cpu_threads)
            || ![2048, 4096].contains(&self.context_tokens)
            || !(32..=512).contains(&self.max_output_tokens)
            || !["system", "dark", "light"].contains(&self.theme.as_str())
        {
            return Err(invalid("Settings exceed the V1 configuration bounds."));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completion: Option<crate::completion::Completion>,
    pub id: String,
    pub role: String,
    pub text: String,
    pub created_at: u64,
    pub status: String,
    pub backend: String,
    pub profile: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub title: String,
    pub updated_at: u64,
    pub messages: Vec<Message>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelRecord {
    pub id: String,
    pub name: String,
    pub path: Option<String>,
    pub bytes: Option<u64>,
    pub format: String,
    pub version: Option<u32>,
    pub compatibility: String,
    pub reason: String,
    pub architecture: Option<String>,
    pub tokenizer: Option<String>,
    pub chat_template: Option<String>,
    pub quantization: Option<String>,
    pub total_parameters: Option<u64>,
    pub active_parameters: Option<u64>,
    pub source: Option<String>,
    pub license: Option<String>,
    pub owner: Option<String>,
    pub recommended_context: Option<u32>,
    pub sha256: Option<String>,
    pub backend_requirements: String,
}
impl ModelRecord {
    pub fn demo() -> Self {
        Self {
            id: "mock".into(),
            name: "Horizon Demo".into(),
            path: None,
            bytes: None,
            format: "Mock".into(),
            version: None,
            compatibility: "Supported".into(),
            reason: "Deterministic interface test. No language model is running.".into(),
            architecture: None,
            tokenizer: None,
            chat_template: None,
            quantization: None,
            total_parameters: None,
            active_parameters: None,
            source: None,
            license: None,
            owner: None,
            recommended_context: None,
            sha256: None,
            backend_requirements: "Built-in MockBackend".into(),
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snapshot {
    pub schema_version: u32,
    pub sessions: Vec<Session>,
    pub models: Vec<ModelRecord>,
    pub settings: Settings,
}
impl Default for Snapshot {
    fn default() -> Self {
        Self {
            schema_version: 1,
            sessions: vec![],
            models: vec![ModelRecord::demo()],
            settings: Settings::default(),
        }
    }
}
impl Snapshot {
    pub fn validate(&self) -> Result<()> {
        self.settings.validate()?;
        if self.schema_version != 1 || self.sessions.len() > 100 || self.models.len() > 100 {
            return Err(invalid("Unsupported or oversized local state."));
        }
        let mut ids = std::collections::HashSet::new();
        for session in &self.sessions {
            if session.id.is_empty()
                || !ids.insert(&session.id)
                || session.title.trim().is_empty()
                || session.title.len() > 240
                || session.messages.len() > 200
            {
                return Err(invalid("Invalid saved conversation."));
            }
            for message in &session.messages {
                if message.text.len() > 32768
                    || message.completion.as_ref().is_some_and(|c| !c.validate())
                    || !["user", "assistant"].contains(&message.role.as_str())
                    || !["complete", "streaming", "cancelled", "interrupted", "error"]
                        .contains(&message.status.as_str())
                {
                    return Err(invalid("Invalid saved message."));
                }
            }
        }
        Ok(())
    }
}
