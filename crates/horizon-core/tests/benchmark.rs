#![cfg(windows)]
use horizon_core::{benchmark::*, supervisor::ApprovedFixture, worker_ipc::*};
use std::{
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};
struct FixtureDriver {
    session: Option<IpcSession>,
    scenario: FixtureScenario,
    starts: usize,
}
impl Driver for FixtureDriver {
    fn start(&mut self, _: &Case) -> std::io::Result<()> {
        self.starts += 1;
        let path = Path::new(env!("CARGO_BIN_EXE_horizon-fixture"));
        let approved = ApprovedFixture::approve(path)?;
        self.session = Some(IpcSession::start(
            &approved,
            self.scenario,
            Limits::default(),
        )?);
        Ok(())
    }
    fn poll(&mut self) -> std::io::Result<IpcReport> {
        Ok(self.session.as_ref().unwrap().snapshot())
    }
    fn cancel(&mut self) {
        if let Some(s) = &self.session {
            s.cancel();
        }
    }
}
fn driver(scenario: FixtureScenario) -> FixtureDriver {
    FixtureDriver {
        session: None,
        scenario,
        starts: 0,
    }
}
#[test]
fn benchmark_repeated_execution_preserves_actual_fixture_output_but_rejects_fake_metrics() {
    let mut d = driver(FixtureScenario::Stream);
    let flag = AtomicBool::new(false);
    for i in 0..2 {
        let r = run_case(
            &mut d,
            cases(Plan::Once).remove(0),
            i,
            &flag,
            Duration::from_secs(4),
        )
        .unwrap();
        assert_eq!(r.state, "completed");
        assert!(!r.output.is_empty());
        assert!(!r.metrics_valid);
        assert!(r.error.as_ref().unwrap().contains("partial"));
        assert!(r.worker.unwrap().active_process_ids.is_empty());
    }
    assert_eq!(d.starts, 2);
}
#[test]
fn benchmark_deadline_cancels_and_reaps_fixture() {
    let mut d = driver(FixtureScenario::Hang);
    let start = Instant::now();
    let r = run_case(
        &mut d,
        cases(Plan::Once).remove(0),
        0,
        &AtomicBool::new(false),
        Duration::from_millis(150),
    )
    .unwrap();
    assert_eq!(r.state, "cancelled");
    assert!(r.worker.unwrap().active_process_ids.is_empty());
    assert!(start.elapsed() < Duration::from_secs(3));
}
#[test]
fn benchmark_pre_cancel_does_not_launch() {
    let mut d = driver(FixtureScenario::Hang);
    let flag = AtomicBool::new(true);
    assert!(run_case(
        &mut d,
        cases(Plan::Once).remove(0),
        0,
        &flag,
        Duration::from_secs(1)
    )
    .is_err());
    assert_eq!(d.starts, 0);
}
#[test]
fn benchmark_user_cancellation_reaps_owned_fixture() {
    let mut d = driver(FixtureScenario::Hang);
    let flag = AtomicBool::new(false);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            std::thread::sleep(Duration::from_millis(100));
            flag.store(true, Ordering::Release);
        });
        let r = run_case(
            &mut d,
            cases(Plan::Once).remove(0),
            0,
            &flag,
            Duration::from_secs(3),
        )
        .unwrap();
        assert_eq!(r.state, "cancelled");
        assert!(r.worker.unwrap().active_process_ids.is_empty());
    });
}
#[test]
fn benchmark_reservation_preserves_chat_and_blocks_overlap() {
    use horizon_core::{controller::Controller, repository::JsonRepository};
    let dir = horizon_core::inference::root()
        .join("target/test-data")
        .join(horizon_core::domain::id());
    let mut c = Controller::open(Box::new(JsonRepository { directory: dir })).unwrap();
    let id = c.create_session().unwrap();
    c.reserve_benchmark().unwrap();
    assert!(c.begin(&id, "hello", "quick", "mock").is_err());
    assert!(c.reserve_benchmark().is_err());
    c.release_benchmark();
    let (g, _) = c.begin(&id, "hello", "quick", "mock").unwrap();
    c.finish(&g.request_id, "saved", "complete").unwrap();
    assert_eq!(c.state.sessions[0].messages[1].text, "saved");
}

#[test]
fn startup_failure_records_error_without_fabricating_a_measurement() {
    struct Broken;
    impl Driver for Broken {
        fn start(&mut self, _: &Case) -> std::io::Result<()> {
            Err(std::io::Error::other("Missing approved fixture executable"))
        }
        fn poll(&mut self) -> std::io::Result<IpcReport> {
            panic!("No poll after failed startup")
        }
        fn cancel(&mut self) {}
    }
    let result = run_case(
        &mut Broken,
        cases(Plan::Once).remove(0),
        0,
        &AtomicBool::new(false),
        Duration::from_secs(1),
    )
    .unwrap();
    assert_eq!(result.state, "error");
    assert!(result.metrics.is_none());
    assert!(result.worker.is_none());
    assert!(!result.metrics_valid);
    assert!(result.output.is_empty());
}

#[cfg(feature = "reliability-tests")]
#[test]
fn full_benchmark_task_repeats_with_fixtures_and_releases_reservation() {
    use horizon_core::{controller::Controller, repository::JsonRepository};
    use std::sync::{Arc, Mutex};
    let dir = horizon_core::inference::root()
        .join("target/test-data")
        .join(horizon_core::domain::id());
    let controller = Arc::new(Mutex::new(Some(
        Controller::open(Box::new(JsonRepository {
            directory: dir.join("chats"),
        }))
        .unwrap(),
    )));
    let history = Arc::new(Mutex::new(History::open(dir.join("benchmarks"))));
    for _ in 0..3 {
        let mut task = Task::start_fixture_test(
            controller.clone(),
            history.clone(),
            Plan::Once,
            driver(FixtureScenario::Stream),
        )
        .unwrap();
        let until = Instant::now() + Duration::from_secs(5);
        while task.status().active {
            assert!(Instant::now() < until);
            std::thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(task.status().completed, 1);
        assert!(task.status().error.unwrap().contains("partial"));
        assert!(controller
            .lock()
            .unwrap()
            .as_mut()
            .unwrap()
            .create_session()
            .is_ok());
        task.shutdown();
    }
    assert_eq!(history.lock().unwrap().summaries().len(), 3);
}
#[cfg(feature = "reliability-tests")]
#[test]
fn full_benchmark_shutdown_reaps_fixture_and_preserves_history() {
    use horizon_core::{controller::Controller, repository::JsonRepository};
    use std::sync::{Arc, Mutex};
    let dir = horizon_core::inference::root()
        .join("target/test-data")
        .join(horizon_core::domain::id());
    let controller = Arc::new(Mutex::new(Some(
        Controller::open(Box::new(JsonRepository {
            directory: dir.join("chats"),
        }))
        .unwrap(),
    )));
    let history = Arc::new(Mutex::new(History::open(dir.join("benchmarks"))));
    let mut task = Task::start_fixture_test(
        controller.clone(),
        history.clone(),
        Plan::Once,
        driver(FixtureScenario::Hang),
    )
    .unwrap();
    std::thread::sleep(Duration::from_millis(120));
    let start = Instant::now();
    task.shutdown();
    assert!(start.elapsed() < Duration::from_secs(3));
    assert!(!task.status().active);
    assert!(task.status().cancellation_requested);
    assert!(controller
        .lock()
        .unwrap()
        .as_mut()
        .unwrap()
        .create_session()
        .is_ok());
    let summaries = history.lock().unwrap().summaries();
    assert_eq!(summaries.len(), 1);
    assert_eq!(summaries[0].state, "cancelled");
}
