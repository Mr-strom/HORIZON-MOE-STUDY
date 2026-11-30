#![cfg(windows)]
#[test]
fn read_only_system_counters_report_measurements_or_explicit_unavailability_without_a_model() {
    use horizon_core::telemetry::*;
    set_enabled(true);
    let start = std::time::Instant::now();
    let mut observed = system_reading();
    while observed.sequence < 2 && start.elapsed() < std::time::Duration::from_secs(4) {
        std::thread::sleep(std::time::Duration::from_millis(100));
        observed = system_reading();
    }
    for value in [
        observed.physical_disk_read_bytes_per_sec,
        observed.physical_disk_write_bytes_per_sec,
        observed.disk_read_latency_ms,
        observed.system_pages_input_per_sec,
    ]
    .into_iter()
    .flatten()
    {
        assert!(value.is_finite() && value >= 0.0);
    }
    std::fs::create_dir_all(horizon_core::inference::root().join("artifacts")).unwrap();
    std::fs::write(
        horizon_core::inference::root().join("artifacts/v1_4-system-counters-no-model.json"),
        serde_json::to_vec_pretty(&observed).unwrap(),
    )
    .unwrap();
    println!("{}", serde_json::to_string(&observed).unwrap());
    set_enabled(false);
    assert!(system_reading().physical_disk_read_bytes.is_none());
}
#[test]
fn owned_fixture_accounting_is_measured_without_real_inference() {
    use horizon_core::{supervisor::*, telemetry::*};
    use std::time::{Duration, Instant};
    let approved =
        ApprovedFixture::approve(std::path::Path::new(env!("CARGO_BIN_EXE_horizon-fixture")))
            .unwrap();
    let mut supervisor = Supervisor::launch(&approved, FixtureMode::Wait, 64).unwrap();
    let start = Instant::now();
    std::thread::sleep(Duration::from_millis(100));
    let report = supervisor.sample_now();
    assert!(report.job_cpu_time_100ns.is_some());
    assert!(report.job_logical_io.is_some());
    assert!(report.processes.iter().any(|p| p.cpu_time_100ns.is_some()
        && p.logical_io.is_some()
        && p.peak_working_set_bytes.unwrap_or(0) > 0));
    let mut sampler = Sampler::default();
    let sample = sampler.capture(
        &report,
        Instant::now(),
        start.elapsed(),
        &horizon_core::diagnostics::diagnostics(),
    );
    assert!(sample.job_cpu_percent_machine.is_none());
    assert!(sample.worker_private_commit_sum_bytes.unwrap() > 0);
    assert!(sample.worker_working_set_sum_bytes.unwrap() > 0);
    let closed = supervisor.cancel(Duration::from_millis(250)).unwrap();
    assert!(closed.active_process_ids.is_empty());
    std::fs::create_dir_all(horizon_core::inference::root().join("artifacts")).unwrap();
    std::fs::write(horizon_core::inference::root().join("artifacts/v1_4-fixture-telemetry-no-model.json"),serde_json::to_vec_pretty(&serde_json::json!({"note":"Harmless fixture only; not model inference or a performance baseline","sample":sample,"final_worker":closed})).unwrap()).unwrap();
}
