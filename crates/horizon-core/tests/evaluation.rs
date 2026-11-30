//! Opt-in nine-request experiment. Never called by routine tests or the UI.
#![cfg(windows)]
use horizon_core::{benchmark, inference::*, telemetry, worker_ipc::IpcReport};
use std::time::{Duration, Instant};
#[test]
#[ignore = "Requires explicit approval: five baseline plus four coding A/B requests"]
fn approved_nine_request_evaluation() {
    telemetry::set_enabled(true);
    let prime="Write a Python function is_prime(n) for integers. Return False for n < 2. Include exactly three assert tests covering 0, 2 and 49. Return only Python code, no Markdown.";
    let duplicates="Write a Python function find_duplicates(numbers) returning each repeated integer exactly once, sorted ascending. Handle empty input and negative integers. Include exactly three asserts covering [], [2,2,2] and [-1,0,-1,0]. Return only Python code, no Markdown.";
    let mut cases: Vec<_> = benchmark::cases(benchmark::Plan::Once)
        .into_iter()
        .map(|c| (c.id, c.prompt, 128u32))
        .collect();
    cases.extend(
        [
            ("prime128", prime, 128),
            ("prime256", prime, 256),
            ("duplicates128", duplicates, 128),
            ("duplicates256", duplicates, 256),
        ]
        .into_iter()
        .map(|(id, p, n)| (id.to_owned(), p.to_owned(), n)),
    );
    let dir = root().join("artifacts/v1_5-evaluation");
    std::fs::create_dir_all(&dir).unwrap();
    assert!(
        !dir.join("authorization-used.json").exists(),
        "Approval batch already attempted; explicit new approval needed before retry"
    );
    std::fs::write(
        dir.join("authorization-used.json"),
        b"{\"maximum_requests\":9,\"note\":\"Single user-approved batch; no auto retry\"}",
    )
    .unwrap();
    let suite = Instant::now();
    for (index, (id, prompt, max_tokens)) in cases.into_iter().enumerate() {
        assert!(
            suite.elapsed() < Duration::from_secs(180),
            "Batch execution deadline; stop rather than start more work"
        );
        let start = Instant::now();
        let session = start_with_worker(
            std::path::Path::new(env!("CARGO_BIN_EXE_horizon-inference-worker")),
            InferenceRequest {
                messages: vec![ChatMessage {
                    role: "user".into(),
                    content: prompt.clone(),
                }],
                max_tokens,
                probe: false,
            },
        )
        .unwrap();
        let mut cancellation = false;
        let report: IpcReport = loop {
            let r = session.snapshot();
            if r.terminal() {
                break r;
            }
            if start.elapsed() > Duration::from_secs(60)
                || suite.elapsed() > Duration::from_secs(180)
            {
                session.cancel();
                cancellation = true;
            }
            assert!(
                start.elapsed() < Duration::from_secs(68),
                "Owned cleanup deadline"
            );
            std::thread::sleep(Duration::from_millis(100));
        };
        let elapsed_ms = start.elapsed().as_millis();
        let valid = report.metrics.as_ref().is_some_and(|m| {
            m.get("cpu_only_flags_verified").and_then(|v| v.as_bool()) == Some(true)
                && m.get("authentication_verified").and_then(|v| v.as_bool()) == Some(true)
        });
        let record = serde_json::json!({"id":id,"index":index,"prompt":prompt,"max_tokens":max_tokens,"elapsed_ms":elapsed_ms,"cache":"unknown/could be warm; full reload each request; integrity scan warms cache; no flushing","resource_summary":benchmark::resource_summary(&report),"storage":benchmark::storage_window(&report.telemetry_samples),"report":&report});
        std::fs::write(
            dir.join(format!("{index:02}-{id}.json")),
            serde_json::to_vec_pretty(&record).unwrap(),
        )
        .unwrap();
        println!(
            "case={id} state={} tokens={:?} finish={:?} elapsed_ms={elapsed_ms}",
            report.state,
            report
                .metrics
                .as_ref()
                .and_then(|m| m.get("output_token_count")),
            report.metrics.as_ref().and_then(|m| m.get("finish_reason"))
        );
        assert!(report.cleanup_confirmed());
        assert_eq!(report.terminal_count, 1);
        assert_eq!(report.state, "completed", "{:?}", report.reason);
        assert!(valid);
        assert!(!cancellation);
    }
}
#[test]
fn independent_coding_correctness_cases() {
    // Handwritten reference oracles, never model-generated code.
    let prime = |n: i32| n >= 2 && !(2..).take_while(|i| i * i <= n).any(|i| n % i == 0);
    for (n, expected) in [
        (-7, false),
        (0, false),
        (1, false),
        (2, true),
        (3, true),
        (4, false),
        (25, false),
        (49, false),
        (97, true),
    ] {
        assert_eq!(prime(n), expected);
    }
    let dup = |values: &[i32]| {
        let mut counts = std::collections::BTreeMap::new();
        for v in values {
            *counts.entry(*v).or_insert(0) += 1;
        }
        counts
            .into_iter()
            .filter(|(_, n)| *n > 1)
            .map(|(v, _)| v)
            .collect::<Vec<_>>()
    };
    for (input, expected) in [
        (vec![], vec![]),
        (vec![2, 2, 2], vec![2]),
        (vec![4, 4, 3, 3, 4], vec![3, 4]),
        (vec![-1, 0, -1, 0], vec![-1, 0]),
        (vec![1, 2], vec![]),
    ] {
        assert_eq!(dup(&input), expected);
    }
}
