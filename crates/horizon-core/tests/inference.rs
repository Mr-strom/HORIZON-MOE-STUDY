#![cfg(windows)]
use horizon_core::{inference::*, worker_ipc::*};
use std::{
    path::Path,
    time::{Duration, Instant},
};
fn worker() -> std::path::PathBuf {
    Path::new(env!("CARGO_BIN_EXE_horizon-inference-worker")).to_path_buf()
}
fn wait(session: &IpcSession) -> IpcReport {
    let start = Instant::now();
    loop {
        let r = session.snapshot();
        if r.terminal() {
            assert!(r.worker.as_ref().unwrap().active_process_ids.is_empty());
            return r;
        }
        assert!(start.elapsed() < Duration::from_secs(130));
        std::thread::sleep(Duration::from_millis(20));
    }
}
#[test]
fn sse_frame_bounds() {
    assert!(bounded_line(&mut std::io::Cursor::new(vec![b'x'; 65537]), 65536).is_err());
    assert_eq!(
        bounded_line(&mut std::io::Cursor::new(b"data: ok\n"), 65536)
            .unwrap()
            .unwrap(),
        b"data: ok\n"
    );
}
#[test]
fn request_validation() {
    assert!(InferenceRequest {
        messages: vec![],
        max_tokens: OUTPUT_TOKEN_LIMIT + 1,
        probe: false
    }
    .validate()
    .is_err());
    assert!(InferenceRequest {
        messages: vec![ChatMessage {
            role: "tool".into(),
            content: "x".into()
        }],
        max_tokens: 128,
        probe: false
    }
    .validate()
    .is_err());
}
#[test]
#[ignore = "Requires explicitly approved pinned CPU runtime; no model load"]
fn runtime_probe() {
    let request = InferenceRequest {
        messages: vec![],
        max_tokens: 1,
        probe: true,
    };
    let session = start_with_worker(&worker(), request).unwrap();
    let r = wait(&session);
    println!("{} {:?}\n{}", r.state, r.reason, r.stderr);
    assert_eq!(r.state, "completed", "{:?}", r.reason);
    println!("{}", r.metrics.unwrap());
}
#[test]
#[ignore = "Explicit real 128-token CPU-only coding smoke test"]
fn real_coding_smoke() {
    let request=InferenceRequest{messages:vec![ChatMessage{role:"user".into(),content:"Write a short Python function is_prime(n) and include two assert tests. Return only code.".into()}],max_tokens:128,probe:false};
    let session = start_with_worker(&worker(), request).unwrap();
    let r = wait(&session);
    std::fs::create_dir_all(root().join("artifacts")).unwrap();
    std::fs::write(
        root().join("artifacts/inference-smoke.json"),
        serde_json::to_vec_pretty(&r).unwrap(),
    )
    .unwrap();
    println!(
        "state={} reason={:?}\nOUTPUT:\n{}\nMETRICS:{:?}\nSTDERR:\n{}",
        r.state, r.reason, r.output, r.metrics, r.stderr
    );
    assert_eq!(r.state, "completed", "{:?}", r.reason);
    assert!(!r.output.is_empty());
}

#[test]
#[ignore = "Approved real CPU worker cancellation checks, no long generations"]
fn real_cancellation_and_recovery() {
    for phase in ["loading", "generating"] {
        let req = InferenceRequest {
            messages: vec![ChatMessage {
                role: "user".into(),
                content: "Write a Python binary search function with comments.".into(),
            }],
            max_tokens: 128,
            probe: false,
        };
        let session = start_with_worker(&worker(), req).unwrap();
        let start = Instant::now();
        loop {
            let r = session.snapshot();
            if (phase == "loading" && r.state == phase) || (phase == "generating" && r.chunks >= 3)
            {
                break;
            }
            assert!(!r.terminal(), "{:?}", r.reason);
            assert!(start.elapsed() < Duration::from_secs(90));
            std::thread::sleep(Duration::from_millis(10));
        }
        let stopped = Instant::now();
        session.cancel();
        session.cancel();
        let r = wait(&session);
        assert_eq!(r.state, "cancelled", "{:?}", r.reason);
        assert!(stopped.elapsed() < Duration::from_secs(3));
        println!(
            "Cancelled {phase} in {:?}; forced={}, active={:?}",
            stopped.elapsed(),
            r.worker.as_ref().unwrap().forced,
            r.worker.as_ref().unwrap().active_process_ids
        );
    }
    let probe = start_with_worker(
        &worker(),
        InferenceRequest {
            messages: vec![],
            max_tokens: 1,
            probe: true,
        },
    )
    .unwrap();
    assert_eq!(wait(&probe).state, "completed");
}

#[test]
#[ignore = "Explicit approved model registry check; reads header only"]
fn baseline_registration_and_persistence() {
    use horizon_core::{controller::Controller, repository::JsonRepository};
    let dir = root()
        .join("target/test-data")
        .join(horizon_core::domain::id());
    let mut c = Controller::open(Box::new(JsonRepository {
        directory: dir.clone(),
    }))
    .unwrap();
    c.register_baseline().unwrap();
    let registered = c.state.models.iter().find(|m| m.id == MODEL_ID).unwrap();
    assert_eq!(registered.bytes, Some(MODEL_BYTES));
    assert_eq!(registered.sha256.as_deref(), Some(MODEL_SHA));
    assert!(!registered.path.as_ref().unwrap().starts_with(r"\\?\"));
    let again = Controller::open(Box::new(JsonRepository { directory: dir })).unwrap();
    assert!(again.state.models.iter().any(|m| m.id == MODEL_ID));
}

#[cfg(feature = "reliability-tests")]
#[test]
#[ignore = "Requires approval: abrupt owned inference worker exit and full reload"]
fn owned_failure_and_full_reload() {
    let request = || InferenceRequest {
        messages: vec![ChatMessage {
            role: "user".into(),
            content: "Write a short Python add(a, b) function. Return only code.".into(),
        }],
        max_tokens: 64,
        probe: false,
    };
    let session = start_with_worker(&worker(), request()).unwrap();
    let start = Instant::now();
    loop {
        let report = session.snapshot();
        assert!(!report.terminal(), "{:?}", report.reason);
        if report.chunks >= 2 {
            break;
        }
        assert!(start.elapsed() < Duration::from_secs(90));
        std::thread::sleep(Duration::from_millis(5));
    }
    let killed_at = Instant::now();
    session.simulate_owned_worker_failure().unwrap();
    let failed = wait(&session);
    assert!(killed_at.elapsed() < Duration::from_secs(3));
    assert_eq!(failed.state, "error");
    assert_eq!(failed.terminal_count, 1);
    assert!(failed
        .worker
        .as_ref()
        .unwrap()
        .active_process_ids
        .is_empty());
    assert_no_owned_listener(&failed);
    let frozen = failed.output.clone();
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(session.snapshot().output, frozen);
    let reload = start_with_worker(&worker(), request()).unwrap();
    let completed = wait(&reload);
    assert_eq!(completed.state, "completed", "{:?}", completed.reason);
    assert!(!completed.output.is_empty());
    assert_no_owned_listener(&completed);
    std::fs::write(
        root().join("artifacts/reliability-recovery.json"),
        serde_json::to_vec_pretty(&serde_json::json!({"failure":failed,"reload":completed}))
            .unwrap(),
    )
    .unwrap();
}

#[cfg(feature = "reliability-tests")]
fn assert_no_owned_listener(report: &IpcReport) {
    for tail in report
        .stderr
        .split("listening on http://127.0.0.1:")
        .skip(1)
    {
        let port: u16 = tail.split_whitespace().next().unwrap().parse().unwrap();
        assert!(
            std::net::TcpStream::connect_timeout(
                &std::net::SocketAddr::from(([127, 0, 0, 1], port)),
                Duration::from_millis(200)
            )
            .is_err(),
            "Owned server port {port} remains reachable"
        );
    }
}
