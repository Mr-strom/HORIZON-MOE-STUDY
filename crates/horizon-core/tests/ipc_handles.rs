#![cfg(windows)]
use horizon_core::{supervisor::ApprovedFixture, worker_ipc::*};
use windows_sys::Win32::System::Threading::*;
#[test]
fn ipc_pipe_and_thread_handles_are_released() {
    unsafe {
        // Warm up Rust's thread/channel runtime before measuring per-session ownership.
        let warm =
            ApprovedFixture::approve(std::path::Path::new(env!("CARGO_BIN_EXE_horizon-fixture")))
                .unwrap();
        for _ in 0..2 {
            let s = IpcSession::start(&warm, FixtureScenario::Invalid, Limits::default()).unwrap();
            while !s.snapshot().terminal() {
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            drop(s);
        }
        drop(warm);
        let mut before = 0;
        assert_ne!(GetProcessHandleCount(GetCurrentProcess(), &mut before), 0);
        let fixture =
            ApprovedFixture::approve(std::path::Path::new(env!("CARGO_BIN_EXE_horizon-fixture")))
                .unwrap();
        for _ in 0..8 {
            let session =
                IpcSession::start(&fixture, FixtureScenario::Invalid, Limits::default()).unwrap();
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
            while !session.snapshot().terminal() {
                assert!(std::time::Instant::now() < deadline);
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            drop(session);
        }
        drop(fixture);
        let mut after = 0;
        assert_ne!(GetProcessHandleCount(GetCurrentProcess(), &mut after), 0);
        println!("IPC handles after runtime warmup: {before} -> {after}");
        assert!(after <= before + 2, "IPC handle leak: {before} -> {after}");
    }
}
