#![cfg(windows)]
use horizon_core::{supervisor::ApprovedFixture, worker_ipc::*};
use std::{
    io::{BufReader, Cursor},
    path::Path,
    time::{Duration, Instant},
};
fn approved() -> ApprovedFixture {
    ApprovedFixture::approve(Path::new(env!("CARGO_BIN_EXE_horizon-fixture"))).unwrap()
}
fn session(scenario: FixtureScenario, limits: Limits) -> IpcSession {
    IpcSession::start(&approved(), scenario, limits).unwrap()
}
fn wait(s: &IpcSession) -> IpcReport {
    let until = Instant::now() + Duration::from_secs(6);
    loop {
        let r = s.snapshot();
        if r.terminal() {
            assert_eq!(r.terminal_count, 1);
            assert!(
                r.worker.as_ref().unwrap().active_process_ids.is_empty(),
                "{:?}",
                r.reason
            );
            return r;
        }
        assert!(
            Instant::now() < until,
            "session stuck: {} {:?}",
            r.state,
            r.reason
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}
fn streaming(s: &IpcSession) {
    let until = Instant::now() + Duration::from_secs(2);
    loop {
        let r = s.snapshot();
        if r.chunks >= 2 {
            return;
        }
        assert!(!r.terminal(), "{:?}", r.reason);
        assert!(Instant::now() < until);
        std::thread::sleep(Duration::from_millis(5));
    }
}
#[test]
fn parsing_is_bounded_and_versioned() {
    let frame = Frame::new(Kind::OutputChunk, "abc", Some("hello".into()), Some(0));
    let mut wire = serde_json::to_vec(&frame).unwrap();
    wire.push(b'\n');
    let parsed = read_frame(&mut Cursor::new(wire), 65536).unwrap().unwrap();
    assert_eq!(parsed.request_id, "abc");
    assert_eq!(parsed.text.as_deref(), Some("hello"));
    for bytes in [
        b"not json\n".as_slice(),
        b"{\"version\":2,\"request_id\":\"\",\"kind\":\"WorkerReady\"}\n",
        b"partial",
    ] {
        assert!(read_frame(&mut Cursor::new(bytes), 65536).is_err());
    }
    let mut endless = BufReader::with_capacity(128, Cursor::new(vec![b'x'; 70000]));
    assert!(read_frame(&mut endless, 65536).is_err());
}
#[test]
fn normal_order_and_slow_ui_consumer() {
    let s = session(FixtureScenario::Stream, Limits::default());
    std::thread::sleep(Duration::from_millis(500));
    let r = wait(&s);
    assert_eq!(r.state, "completed", "{:?}", r.reason);
    let expected = (0..12)
        .map(|i| format!("Fixture chunk {i:03}\n"))
        .collect::<String>();
    assert_eq!(r.output, expected);
    assert_eq!(r.chunks, 12);
    assert!(
        !r.worker.as_ref().unwrap().forced,
        "{:?} exit {:?}",
        r.reason,
        r.worker
    );
}
#[test]
fn malformed_oversized_wrong_id_and_duplicate_fail_once() {
    for mode in [
        FixtureScenario::Invalid,
        FixtureScenario::Oversized,
        FixtureScenario::WrongId,
        FixtureScenario::Duplicate,
        FixtureScenario::BrokenPipe,
        FixtureScenario::Crash,
    ] {
        let s = session(mode, Limits::default());
        let r = wait(&s);
        assert_eq!(r.state, "error", "{mode:?} {:?}", r.reason);
        let output = r.output;
        std::thread::sleep(Duration::from_millis(30));
        assert_eq!(s.snapshot().output, output);
        assert_eq!(s.snapshot().terminal_count, 1);
    }
}
#[test]
fn output_and_stderr_quotas() {
    for (mode, expected) in [
        (FixtureScenario::Excessive, "Output quota"),
        (FixtureScenario::Stderr, "Stderr quota"),
    ] {
        let limits = Limits {
            output: 8192,
            stderr: 8192,
            ..Limits::default()
        };
        let s = session(mode, limits);
        let r = wait(&s);
        assert_eq!(r.state, "error");
        assert!(r.reason.unwrap().contains(expected));
        assert!(r.output.len() <= 8192);
        assert!(r.stderr.len() <= 8192);
    }
}
#[test]
fn handshake_idle_and_overall_deadlines() {
    for (mode, limits, expected) in [
        (
            FixtureScenario::NoReady,
            Limits {
                handshake: Duration::from_millis(100),
                ..Limits::default()
            },
            "handshake",
        ),
        (
            FixtureScenario::Hang,
            Limits {
                idle: Duration::from_millis(100),
                ..Limits::default()
            },
            "idle",
        ),
        (
            FixtureScenario::Cooperative,
            Limits {
                overall: Duration::from_millis(150),
                ..Limits::default()
            },
            "Overall",
        ),
    ] {
        let start = Instant::now();
        let s = session(mode, limits);
        let r = wait(&s);
        assert!(r.reason.unwrap().contains(expected));
        assert!(start.elapsed() < Duration::from_secs(3));
        assert!(r.worker.unwrap().forced);
    }
}
#[test]
fn cooperative_and_repeated_cancel() {
    let s = session(FixtureScenario::Cooperative, Limits::default());
    streaming(&s);
    s.cancel();
    s.cancel();
    let r = wait(&s);
    assert_eq!(r.state, "cancelled");
    assert!(r.cancel_acknowledged);
    s.cancel();
    assert_eq!(s.snapshot().terminal_count, 1);
    assert_eq!(s.snapshot().output, r.output);
}
#[test]
fn ignored_cancel_forces_job_termination() {
    let s = session(FixtureScenario::IgnoreCancel, Limits::default());
    // A cancel before WorkerReady is deliberately cooperative. Exercise ignored
    // cancellation only after the actor has sent the fixture's Request.
    let ready_deadline = Instant::now() + Duration::from_secs(2);
    while s.snapshot().state != "streaming" {
        assert!(!s.snapshot().terminal());
        assert!(Instant::now() < ready_deadline);
        std::thread::sleep(Duration::from_millis(5));
    }
    let start = Instant::now();
    s.cancel();
    let r = wait(&s);
    assert_eq!(r.state, "cancelled");
    assert!(r.worker.unwrap().forced);
    assert!(start.elapsed() < Duration::from_secs(2));
}
#[test]
fn descendants_reaped_after_completion() {
    let s = session(FixtureScenario::Tree, Limits::default());
    let r = wait(&s);
    assert_eq!(r.state, "completed", "{:?}", r.reason);
    assert!(r.worker.unwrap().active_process_ids.is_empty());
}
#[test]
fn output_flood_stays_bounded() {
    let s = session(
        FixtureScenario::Flood,
        Limits {
            queue: 1,
            ..Limits::default()
        },
    );
    let r = wait(&s);
    assert_eq!(r.state, "error");
    assert!(r.reason.unwrap().contains("queue"));
    assert!(r.output.len() <= 2 * 1024 * 1024);
}
#[test]
fn shutdown_reaps_worker_and_restart_succeeds() {
    let pid = {
        let s = session(FixtureScenario::Hang, Limits::default());
        std::thread::sleep(Duration::from_millis(80));
        s.snapshot().worker.unwrap().pid
    };
    unsafe {
        use windows_sys::Win32::{Foundation::*, System::Threading::*};
        let p = OpenProcess(0x00100000, 0, pid);
        if !p.is_null() {
            assert_eq!(WaitForSingleObject(p, 1000), WAIT_OBJECT_0);
            CloseHandle(p);
        }
    }
    let bad = session(FixtureScenario::Invalid, Limits::default());
    wait(&bad);
    drop(bad);
    assert_eq!(
        wait(&session(FixtureScenario::Stream, Limits::default())).state,
        "completed"
    );
}
#[test]
fn cancellation_output_race_never_double_completes() {
    for _ in 0..4 {
        let s = session(FixtureScenario::Stream, Limits::default());
        std::thread::sleep(Duration::from_millis(40));
        s.cancel();
        let r = wait(&s);
        assert_eq!(r.terminal_count, 1);
        assert_eq!(r.state, "cancelled");
    }
}
#[test]
fn invalid_limit_configuration_rejected() {
    assert!(IpcSession::start(
        &approved(),
        FixtureScenario::Stream,
        Limits {
            message: 65537,
            ..Limits::default()
        }
    )
    .is_err());
}
#[test]
fn controller_keeps_ipc_single_and_persists_real_mock_stream() {
    use horizon_core::{
        backend::{Backend, DEMO_RESPONSE},
        controller::Controller,
        repository::JsonRepository,
        supervisor::FixtureMode,
    };
    let dir = std::env::current_dir()
        .unwrap()
        .join("../../target/ipc-state")
        .join(horizon_core::domain::id());
    let mut c = Controller::open(Box::new(JsonRepository {
        directory: dir.clone(),
    }))
    .unwrap();
    let id = c
        .start_ipc(&approved(), FixtureScenario::Cooperative, Limits::default())
        .unwrap();
    assert!(c
        .start_ipc(&approved(), FixtureScenario::Stream, Limits::default())
        .is_err());
    assert!(c
        .launch_fixture(&approved(), FixtureMode::Wait, 64)
        .is_err());
    let chat = c.create_session().unwrap();
    let (g, mut backend) = c.begin(&chat, "retained chat", "quick", "mock").unwrap();
    let mut output = String::new();
    backend
        .stream_generate(&[], "quick", &g.cancel, &mut |chunk| {
            output.push_str(chunk);
            Ok(())
        })
        .unwrap();
    backend.shutdown().unwrap();
    c.finish(&g.request_id, &output, "complete").unwrap();
    c.cancel_ipc(&id).unwrap();
    c.cancel_ipc(&id).unwrap();
    c.shutdown();
    drop(c);
    let reopened = Controller::open(Box::new(JsonRepository {
        directory: dir.clone(),
    }))
    .unwrap();
    assert_eq!(reopened.state.sessions[0].messages[1].text, DEMO_RESPONSE);
    drop(reopened);
    std::fs::remove_file(dir.join("state.json")).unwrap();
    std::fs::remove_dir(dir).unwrap();
}
