#![cfg(windows)]
use horizon_core::supervisor::*;
use std::{path::Path, sync::Mutex, time::Duration};
use windows_sys::Win32::{Foundation::*, System::Threading::*};
static SERIAL: Mutex<()> = Mutex::new(());
fn fixture() -> ApprovedFixture {
    ApprovedFixture::approve(Path::new(env!("CARGO_BIN_EXE_horizon-fixture"))).unwrap()
}
fn launch(mode: FixtureMode, limit: usize) -> Supervisor {
    Supervisor::launch(&fixture(), mode, limit).unwrap()
}
fn dead(pid: u32) -> bool {
    unsafe {
        let p = OpenProcess(0x00100000, 0, pid);
        if p.is_null() {
            return true;
        }
        let result = WaitForSingleObject(p, 3000) == WAIT_OBJECT_0;
        CloseHandle(p);
        result
    }
}
#[test]
fn successful_exit() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = launch(FixtureMode::Success, 64);
    let r = s.wait(Duration::from_secs(3));
    assert_eq!(r.exit_code, Some(0));
    assert_eq!(r.exit_reason, "success");
}
#[test]
fn controlled_failure() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = launch(FixtureMode::Failure, 64);
    assert_eq!(s.wait(Duration::from_secs(3)).exit_code, Some(7));
}
#[test]
fn cancellation() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = launch(FixtureMode::Wait, 64);
    std::thread::sleep(Duration::from_millis(100));
    let r = s.cancel(Duration::from_secs(2)).unwrap();
    assert!(r.cancellation_requested);
    assert!(!r.forced);
    assert_eq!(r.exit_reason, "cancelled");
    assert!(dead(r.pid));
}
#[test]
fn unresponsive_forced_termination() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = launch(FixtureMode::IgnoreCancel, 64);
    let r = s.cancel(Duration::from_millis(50)).unwrap();
    assert!(r.forced);
    assert!(r.cancellation_requested);
    assert!(dead(r.pid));
}
#[test]
fn crash_reporting() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = launch(FixtureMode::Crash, 64);
    let r = s.wait(Duration::from_secs(3));
    assert_eq!(r.exit_reason, "crash");
    assert!(r.exit_code.unwrap() >= 0xC0000000);
}
#[test]
fn small_commit_limit() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = launch(FixtureMode::Allocate, 24);
    let r = s.wait(Duration::from_secs(3));
    assert_eq!(r.exit_code, Some(42));
    println!("Observed peak with 24 MiB cap: {}", r.peak_job_commit_bytes);
    let mut control = launch(FixtureMode::Allocate, 96);
    assert_eq!(control.wait(Duration::from_secs(3)).exit_code, Some(0));
    assert!(r.peak_job_commit_bytes > 0);
    println!(
        "24 MiB cap: peak job commit {} bytes; allocation denied, exit 42",
        r.peak_job_commit_bytes
    );
}
#[test]
fn process_tree_cleanup() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = launch(FixtureMode::Tree, 64);
    let deadline = std::time::Instant::now() + Duration::from_secs(3);
    let pids = loop {
        let r = s.snapshot();
        if r.processes
            .iter()
            .filter(|p| p.image_name.as_deref() == Some("horizon-fixture.exe"))
            .count()
            >= 2
        {
            break r.active_process_ids;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "child did not appear: {r:?}"
        );
        std::thread::sleep(Duration::from_millis(20));
    };
    s.terminate().unwrap();
    for pid in pids {
        assert!(dead(pid));
    }
}
#[test]
fn invalid_executable() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    assert!(ApprovedFixture::approve(Path::new("missing-horizon-fixture.exe")).is_err());
    let dir = std::env::current_dir()
        .unwrap()
        .join("../../target/invalid-fixture");
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join("horizon-fixture.exe");
    std::fs::write(&p, b"not an executable").unwrap();
    {
        let f = ApprovedFixture::approve(&p).unwrap();
        assert!(Supervisor::launch(&f, FixtureMode::Success, 64).is_err());
    }
    std::fs::remove_file(p).unwrap();
    std::fs::remove_dir(dir).unwrap();
}
#[test]
fn drop_cleans_job() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pid = {
        let mut s = launch(FixtureMode::IgnoreCancel, 64);
        s.snapshot().pid
    };
    assert!(dead(pid));
}
#[test]
fn handles_are_released() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        let mut before = 0;
        assert_ne!(GetProcessHandleCount(GetCurrentProcess(), &mut before), 0);
        for _ in 0..12 {
            let mut s = launch(FixtureMode::Success, 64);
            s.wait(Duration::from_secs(2));
        }
        let mut after = 0;
        assert_ne!(GetProcessHandleCount(GetCurrentProcess(), &mut after), 0);
        assert!(after <= before + 1, "handle leak: {before} -> {after}");
    }
}
#[test]
fn controller_shutdown_and_mock_coexist() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    use horizon_core::{controller::Controller, domain::*, repository::*};
    struct Repo;
    impl Repository for Repo {
        fn load(&self) -> Result<Snapshot> {
            Ok(Snapshot::default())
        }
        fn save(&self, _: &Snapshot) -> Result<()> {
            Ok(())
        }
    }
    let mut c = Controller::open(Box::new(Repo)).unwrap();
    let id = c.create_session().unwrap();
    c.launch_fixture(&fixture(), FixtureMode::Wait, 64).unwrap();
    let pid = c.fixture_report().unwrap().pid;
    let (g, _) = c.begin(&id, "hello", "quick", "mock").unwrap();
    c.finish(&g.request_id, "demo", "complete").unwrap();
    assert_eq!(c.state.sessions[0].messages[1].text, "demo");
    c.shutdown();
    assert!(dead(pid));
}
#[test]
fn accounting_is_distinct() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = launch(FixtureMode::Wait, 64);
    std::thread::sleep(Duration::from_millis(100));
    let r = s.snapshot();
    assert!(r.job_commit_bytes.is_some());
    assert!(r.processes[0].working_set_bytes.unwrap() > 0);
    assert!(r.processes[0].private_commit_bytes.unwrap() > 0);
    assert!(r.errors.is_empty(), "{:?}", r.errors);
}

#[test]
fn owning_process_exit_closes_job() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut owner = launch(FixtureMode::OwnerExit, 96);
    let deadline = std::time::Instant::now() + Duration::from_secs(3);
    let pids = loop {
        let r = owner.sample_now();
        if r.processes
            .iter()
            .filter(|p| p.image_name.as_deref() == Some("horizon-fixture.exe"))
            .count()
            >= 2
        {
            break r.active_process_ids;
        }
        assert!(std::time::Instant::now() < deadline, "{r:?}");
        std::thread::sleep(Duration::from_millis(10));
    };
    assert_eq!(owner.wait(Duration::from_secs(3)).exit_code, Some(0));
    for pid in pids {
        assert!(dead(pid));
    }
}
#[test]
fn terminating_one_job_preserves_another() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut first = launch(FixtureMode::Wait, 64);
    let mut second = launch(FixtureMode::Wait, 64);
    first.terminate().unwrap();
    assert!(second.snapshot().exit_code.is_none());
    second.cancel(Duration::from_secs(2)).unwrap();
}
