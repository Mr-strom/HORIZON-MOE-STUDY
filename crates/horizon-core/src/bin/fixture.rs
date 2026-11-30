#[cfg(windows)]
fn main() {
    use std::{os::windows::ffi::OsStrExt, time::Duration};
    use windows_sys::Win32::{
        Foundation::*,
        System::{Diagnostics::Debug::*, Memory::*, Threading::*},
    };
    unsafe {
        SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX);
        let args: Vec<_> = std::env::args().collect();
        let mode = args.get(1).map(String::as_str).unwrap_or("failure");
        let name = args.get(2).expect("supervisor event required");
        let wide: Vec<u16> = std::ffi::OsStr::new(name)
            .encode_wide()
            .chain(Some(0))
            .collect();
        let event = OpenEventW(0x00100000, 0, wide.as_ptr());
        if event.is_null() {
            std::process::exit(21);
        }
        if mode.starts_with("ipc_") {
            ipc_fixture(mode, name);
            CloseHandle(event);
            return;
        }
        match mode {
            "owner_exit" => {
                use horizon_core::supervisor::*;
                let approved = ApprovedFixture::approve(&std::env::current_exe().unwrap()).unwrap();
                let _inner = Supervisor::launch(&approved, FixtureMode::Wait, 64).unwrap();
                std::thread::sleep(Duration::from_millis(700));
                // OS closes the final job handle; process::exit bypasses Rust Drop.
                std::process::exit(0);
            }
            "success" => {}
            "failure" => std::process::exit(7),
            "crash" => {
                RaiseFailFastException(std::ptr::null(), std::ptr::null(), 0);
            }
            "allocate" => {
                // At most 48 MiB; VirtualAlloc fails cleanly when the job's small commit cap is reached.
                let mut blocks = Vec::new();
                for _ in 0..48 {
                    let p = VirtualAlloc(
                        std::ptr::null(),
                        1024 * 1024,
                        MEM_COMMIT | MEM_RESERVE,
                        PAGE_READWRITE,
                    );
                    if p.is_null() {
                        std::process::exit(42);
                    }
                    std::ptr::write_bytes(p, 0x5a, 1024 * 1024);
                    blocks.push(p);
                }
                WaitForSingleObject(event, 1000);
                for p in blocks {
                    VirtualFree(p, 0, MEM_RELEASE);
                }
            }
            "tree" => {
                use std::os::windows::process::CommandExt;
                let mut child = std::process::Command::new(std::env::current_exe().unwrap())
                    .args(["wait", name])
                    .creation_flags(CREATE_NO_WINDOW)
                    .spawn()
                    .unwrap();
                WaitForSingleObject(event, 10000);
                let _ = child.wait();
            }
            "wait" => {
                WaitForSingleObject(event, 10000);
            }
            "ignore" => std::thread::sleep(Duration::from_secs(10)),
            _ => std::process::exit(8),
        }
        CloseHandle(event);
    }
}
#[cfg(not(windows))]
fn main() {
    panic!("Windows-only fixture");
}

#[cfg(windows)]
fn ipc_fixture(mode: &str, event_name: &str) {
    use horizon_core::worker_ipc::{read_frame, Frame, Kind};
    use std::{
        io::{self, BufReader, Write},
        sync::{
            atomic::{AtomicBool, Ordering},
            Arc,
        },
        time::Duration,
    };
    fn emit(frame: Frame) {
        let mut out = io::stdout().lock();
        serde_json::to_writer(&mut out, &frame).unwrap();
        out.write_all(b"\n").unwrap();
        out.flush().unwrap();
    }
    if mode == "ipc_no_ready" {
        std::thread::sleep(Duration::from_secs(10));
        return;
    }
    emit(Frame::new(Kind::WorkerReady, "", None, None));
    if mode == "ipc_broken_pipe" {
        return;
    }
    let mut input = BufReader::new(io::stdin());
    let Some(request) = read_frame(&mut input, 65536).unwrap() else {
        return;
    };
    if request.kind == Kind::CancelRequest {
        emit(Frame::new(
            Kind::CancelAcknowledged,
            &request.request_id,
            None,
            None,
        ));
        return;
    }
    let id = request.request_id;
    let cancel = Arc::new(AtomicBool::new(false));
    let signal = cancel.clone();
    let request_id = id.clone();
    std::thread::spawn(move || {
        while let Ok(Some(frame)) = read_frame(&mut input, 65536) {
            if frame.kind == Kind::CancelRequest && frame.request_id == request_id {
                signal.store(true, Ordering::Release);
                break;
            }
        }
    });
    match mode {
        "ipc_invalid" => {
            println!("not json");
            return;
        }
        "ipc_oversized" => {
            let mut out = io::stdout().lock();
            let block = [b'x'; 4096];
            for _ in 0..17 {
                if out.write_all(&block).is_err() {
                    return;
                }
            }
            let _ = out.flush();
            return;
        }
        "ipc_crash" => std::process::exit(17),
        "ipc_stderr" => {
            let mut err = io::stderr().lock();
            for _ in 0..80 {
                if err.write_all(&[b'e'; 4096]).is_err() {
                    return;
                }
            }
            let _ = err.flush();
        }
        "ipc_tree" => {
            use std::os::windows::process::CommandExt;
            let _child = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["wait", event_name])
                .creation_flags(0x08000000)
                .spawn()
                .unwrap();
        }
        _ => {}
    }
    if mode == "ipc_hang" || mode == "ipc_ignore" {
        std::thread::sleep(Duration::from_secs(10));
        return;
    }
    if mode == "ipc_delayed" {
        std::thread::sleep(Duration::from_millis(500));
    }
    let count = match mode {
        "ipc_excessive" => 600,
        "ipc_flood" => 10000,
        "ipc_cooperative" => 300,
        _ => 12,
    };
    for seq in 0..count {
        if cancel.load(Ordering::Acquire) {
            emit(Frame::new(Kind::CancelAcknowledged, &id, None, None));
            return;
        }
        let text = if mode == "ipc_excessive" {
            "x".repeat(4096)
        } else {
            format!("Fixture chunk {seq:03}\n")
        };
        emit(Frame::new(
            Kind::OutputChunk,
            if mode == "ipc_wrong_id" { "wrong" } else { &id },
            Some(text),
            Some(seq),
        ));
        if mode != "ipc_flood" {
            std::thread::sleep(Duration::from_millis(if mode == "ipc_excessive" {
                2
            } else {
                20
            }));
        }
    }
    emit(Frame::new(Kind::Completed, &id, None, None));
    if mode == "ipc_duplicate" {
        emit(Frame::new(Kind::Completed, &id, None, None));
    }
}
