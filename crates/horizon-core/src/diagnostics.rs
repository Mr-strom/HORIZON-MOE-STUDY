use serde::Serialize;
#[derive(Debug, Serialize)]
pub struct Diagnostics {
    pub platform: String,
    pub logical_cpus: Option<usize>,
    pub controller_working_set_bytes: Option<u64>,
    pub controller_private_bytes: Option<u64>,
    pub system_total_bytes: Option<u64>,
    pub system_available_bytes: Option<u64>,
    pub process_tree_working_set_bytes: Option<u64>,
    pub cpu_percent: Option<f64>,
    pub temperature_c: Option<f64>,
    pub ssd_physical_read_bytes: Option<u64>,
    pub ssd_physical_write_bytes: Option<u64>,
    pub worker_status: String,
    pub memory_note: String,
}
pub fn diagnostics() -> Diagnostics {
    let mut d = Diagnostics { platform: format!("{} / {}",std::env::consts::OS,std::env::consts::ARCH), logical_cpus: std::thread::available_parallelism().ok().map(|n| n.get()),
        controller_working_set_bytes: None, controller_private_bytes: None, system_total_bytes: None, system_available_bytes: None,
        process_tree_working_set_bytes: None, cpu_percent: None, temperature_c: None, ssd_physical_read_bytes: None, ssd_physical_write_bytes: None,
        worker_status: "Not started · real inference disabled".into(), memory_note: "Controller only; excludes WebView2 processes and file cache. The combined ~4 GiB research target is not enforced.".into() };
    #[cfg(windows)]
    unsafe {
        use std::ffi::c_void;
        #[repr(C)]
        struct ProcessMemory {
            cb: u32,
            page_fault_count: u32,
            peak_working_set: usize,
            working_set: usize,
            peak_paged_pool: usize,
            paged_pool: usize,
            peak_nonpaged_pool: usize,
            nonpaged_pool: usize,
            pagefile: usize,
            peak_pagefile: usize,
            private_usage: usize,
        }
        #[repr(C)]
        struct MemoryStatus {
            length: u32,
            load: u32,
            total: u64,
            available: u64,
            total_pagefile: u64,
            available_pagefile: u64,
            total_virtual: u64,
            available_virtual: u64,
            extended: u64,
        }
        #[link(name = "kernel32")]
        extern "system" {
            fn GetCurrentProcess() -> *mut c_void;
            fn GlobalMemoryStatusEx(status: *mut MemoryStatus) -> i32;
        }
        #[link(name = "psapi")]
        extern "system" {
            fn GetProcessMemoryInfo(
                process: *mut c_void,
                counters: *mut ProcessMemory,
                size: u32,
            ) -> i32;
        }
        let mut p: ProcessMemory = std::mem::zeroed();
        p.cb = std::mem::size_of::<ProcessMemory>() as u32;
        if GetProcessMemoryInfo(
            GetCurrentProcess(),
            &mut p,
            std::mem::size_of::<ProcessMemory>() as u32,
        ) != 0
        {
            d.controller_working_set_bytes = Some(p.working_set as u64);
            d.controller_private_bytes = Some(p.private_usage as u64);
        }
        let mut m: MemoryStatus = std::mem::zeroed();
        m.length = std::mem::size_of::<MemoryStatus>() as u32;
        if GlobalMemoryStatusEx(&mut m) != 0 {
            d.system_total_bytes = Some(m.total);
            d.system_available_bytes = Some(m.available);
        }
    }
    d
}
