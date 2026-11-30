//! Exactly two explicitly approved requests. No generated code execution.
#![cfg(windows)]
use horizon_core::{benchmark, inference::*, telemetry};
use std::time::{Duration, Instant};
pub const PROMPT_C:&str="Write a Python function `find_duplicates(numbers)`.\n\nReturn each integer occurring at least twice, exactly once, sorted in ascending order.\n\nPreserve negative integers and zero.\n\nReturn an empty list when there are no duplicates.\n\nDo not include explanations, examples or tests in the output. Return only the complete Python function.";
pub const PROMPT_D:&str="Write a Python function `find_duplicates(numbers)`.\n\nUse two sets:\n- `seen` stores integers encountered.\n- `duplicates` stores integers encountered again.\n\nFor each integer, add it to `duplicates` if it is already in `seen`; otherwise continue tracking it in `seen`.\n\nReturn `sorted(duplicates)`.\n\nIt must support negative numbers, zero, empty lists and repeated duplicates.\n\nReturn only executable Python code containing the function.";
#[test]
#[ignore = "Requires explicit V1.5.2 two-request CPU-only approval"]
fn approved_two_prompt_comparison() {
    let dir = root().join("artifacts/v1_5_2-quality-retry");
    std::fs::create_dir_all(&dir).unwrap();
    let preflight = horizon_core::diagnostics::diagnostics();
    std::fs::write(
        dir.join("preflight.json"),
        serde_json::to_vec_pretty(&preflight).unwrap(),
    )
    .unwrap();
    assert!(
        preflight
            .system_available_bytes
            .is_some_and(|n| n >= 3072 * 1024 * 1024),
        "Preflight memory below required 3 GiB or unavailable; no worker launched"
    );

    let marker = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(dir.join("authorization-used.json"))
        .expect("Approval already used; do not retry without new approval");
    serde_json::to_writer(
        marker,
        &serde_json::json!({"requests":2,"max_tokens":256,"no_generated_code_execution":true}),
    )
    .unwrap();
    telemetry::set_enabled(true);
    let suite = Instant::now();
    for (index, (name, prompt)) in [("C", PROMPT_C), ("D", PROMPT_D)].into_iter().enumerate() {
        assert!(suite.elapsed() < Duration::from_secs(120));
        let start = Instant::now();
        let request = InferenceRequest {
            messages: vec![ChatMessage {
                role: "user".into(),
                content: prompt.into(),
            }],
            max_tokens: 256,
            probe: false,
        };
        let http_body = chat_completion_body(&request).unwrap();
        let session = start_with_worker(
            std::path::Path::new(env!("CARGO_BIN_EXE_horizon-inference-worker")),
            request,
        )
        .unwrap();
        let mut cancelled_at = None;
        let report = loop {
            let r = session.snapshot();
            if r.terminal() {
                break r;
            }
            if cancelled_at.is_none()
                && (start.elapsed() > Duration::from_secs(60)
                    || suite.elapsed() > Duration::from_secs(120))
            {
                session.cancel();
                cancelled_at = Some(Instant::now());
            }
            assert!(
                !cancelled_at.is_some_and(|t| t.elapsed() > Duration::from_secs(7)),
                "Owned cleanup deadline"
            );
            std::thread::sleep(Duration::from_millis(100));
        };
        let record = serde_json::json!({"name":name,"index":index,"http_body":http_body,"prompt":prompt,"max_tokens":256,"elapsed_ms":start.elapsed().as_millis(),"started_unix_ms":horizon_core::domain::now().saturating_sub(start.elapsed().as_millis() as u64),"cache":"fresh server each; no cache eviction or added warmup; integrity scan warms OS cache; not truly cold","resources":benchmark::resource_summary(&report),"storage":benchmark::storage_window(&report.telemetry_samples),"report":&report});
        std::fs::write(
            dir.join(format!("{name}.json")),
            serde_json::to_vec_pretty(&record).unwrap(),
        )
        .unwrap();
        println!(
            "Prompt {name}: state={} finish={:?} tokens={:?}",
            report.state,
            report.metrics.as_ref().and_then(|m| m.get("finish_reason")),
            report
                .metrics
                .as_ref()
                .and_then(|m| m.get("output_token_count"))
        );
        assert!(report.cleanup_confirmed());
        assert_eq!(report.terminal_count, 1);
        assert_eq!(report.state, "completed", "{:?}", report.reason);
        let m = report.metrics.unwrap();
        assert_eq!(m["cpu_only_flags_verified"], true);
        assert_eq!(m["authentication_verified"], true);
        assert_eq!(m["model_sha256"], MODEL_SHA);
        assert_eq!(m["maximum_output_tokens"], 256);
        use sha2::{Digest, Sha256};
        assert_eq!(
            m["request_body_sha256"],
            format!(
                "{:x}",
                Sha256::digest(serde_json::to_vec(&http_body).unwrap())
            )
        );
    }
}

#[test]
fn chat_payload_keeps_exact_text_roles_and_closed_settings() {
    let content = "preserve -3 and zero\nquoted \"text\"; backslash \\; π";
    let request = InferenceRequest {
        messages: vec![ChatMessage {
            role: "user".into(),
            content: content.into(),
        }],
        max_tokens: 256,
        probe: false,
    };
    let body = chat_completion_body(&request).unwrap();
    let roundtrip: serde_json::Value =
        serde_json::from_slice(&serde_json::to_vec(&body).unwrap()).unwrap();
    assert_eq!(roundtrip["messages"][0]["content"], content);
    assert_eq!(roundtrip["messages"][0]["role"], "user");
    assert_eq!(roundtrip["max_tokens"], 256);
    assert_eq!(roundtrip["temperature"], 0);
    assert_eq!(roundtrip["stream"], true);
    assert_eq!(roundtrip["stream_options"]["include_usage"], true);
    let mut keys: Vec<_> = roundtrip
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort();
    assert_eq!(
        keys,
        vec![
            "max_tokens",
            "messages",
            "stream",
            "stream_options",
            "temperature"
        ]
    );
    let invalid = InferenceRequest {
        max_tokens: 0,
        ..request
    };
    assert!(chat_completion_body(&invalid).is_err());
}
