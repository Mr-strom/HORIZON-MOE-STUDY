//! Bounded completion evidence. Transport success is not proof that code is complete.
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Completion {
    pub finish_reason: Option<String>,
    pub output_limit: u32,
    pub output_tokens: Option<u64>,
}
impl Completion {
    pub fn from_metrics(metrics: Option<&serde_json::Value>, limit: u32) -> Self {
        Self {
            finish_reason: metrics
                .and_then(|m| m.get("finish_reason"))
                .and_then(|v| v.as_str())
                .filter(|s| s.len() <= 64)
                .map(str::to_owned),
            output_limit: limit,
            output_tokens: metrics
                .and_then(|m| m.pointer("/usage/completion_tokens"))
                .and_then(|v| v.as_u64())
                .filter(|n| *n <= 512),
        }
    }
    pub fn validate(&self) -> bool {
        self.output_limit > 0
            && self.output_limit <= 512
            && self.finish_reason.as_ref().is_none_or(|s| s.len() <= 64)
            && self.output_tokens.is_none_or(|n| n <= 512)
    }
}
/// Only explicit UI choices; benchmark baselines continue to request 128.
pub fn valid_chat_limit(n: u32) -> bool {
    [128, 256, 384].contains(&n) || cfg!(feature = "reliability-tests") && n == 512
}
pub fn merge_finish_reason(
    previous: &mut Option<String>,
    value: &serde_json::Value,
) -> std::io::Result<()> {
    let Some(reason) = value
        .pointer("/choices/0/finish_reason")
        .filter(|v| !v.is_null())
    else {
        return Ok(());
    };
    let reason = reason
        .as_str()
        .filter(|s| !s.is_empty() && s.len() <= 64)
        .ok_or_else(|| std::io::Error::other("Invalid bounded server finish reason"))?;
    if previous.as_deref().is_some_and(|old| old != reason) {
        return Err(std::io::Error::other("Conflicting server finish reasons"));
    }
    *previous = Some(reason.to_owned());
    Ok(())
}
