//! Exactly two explicitly approved requests. No generated code execution.
#![cfg(windows)]
use horizon_core::{benchmark, inference::*, telemetry};
use std::time::{Duration, Instant};
pub const PROMPT_A:&str="Write a Python function named find_duplicates(numbers) that returns a sorted list containing each duplicated integer exactly once.\n\nHandle negative numbers and empty lists.\n\nReturn only Python code.";
pub const PROMPT_B:&str="Implement find_duplicates(numbers) in Python.\n\nRequirements:\n- Return each repeated integer exactly once.\n- Preserve negative numbers.\n- Return results sorted in ascending order.\n- Return [] if no integer is duplicated.\n- Use no external libraries.\n- Return only Python code.\n\nRequired examples:\nfind_duplicates([1, 2, 2, 2]) == [2]\nfind_duplicates([-3, 1, -3, 2]) == [-3]\nfind_duplicates([4, -2, 4, -2]) == [-2, 4]\nfind_duplicates([]) == []";
#[test]
#[ignore = "Requires explicit V1.5.1 two-request CPU-only approval"]
fn approved_two_prompt_comparison() {
    let dir = root().join("artifacts/v1_5_1-quality");
    std::fs::create_dir_all(&dir).unwrap();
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
    for (index, (name, prompt)) in [("A", PROMPT_A), ("B", PROMPT_B)].into_iter().enumerate() {
        assert!(suite.elapsed() < Duration::from_secs(120));
        let start = Instant::now();
        let session = start_with_worker(
            std::path::Path::new(env!("CARGO_BIN_EXE_horizon-inference-worker")),
            InferenceRequest {
                messages: vec![ChatMessage {
                    role: "user".into(),
                    content: prompt.into(),
                }],
                max_tokens: 256,
                probe: false,
            },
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
        let record = serde_json::json!({"name":name,"index":index,"prompt":prompt,"max_tokens":256,"elapsed_ms":start.elapsed().as_millis(),"started_unix_ms":horizon_core::domain::now().saturating_sub(start.elapsed().as_millis() as u64),"cache":"fresh server each; no cache eviction or added warmup; integrity scan warms OS cache; not truly cold","resources":benchmark::resource_summary(&report),"storage":benchmark::storage_window(&report.telemetry_samples),"report":&report});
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
    }
}
