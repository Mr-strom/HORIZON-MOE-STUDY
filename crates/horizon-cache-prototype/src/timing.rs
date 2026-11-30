//! Optional bounded aggregate timing. No event logs, I/O or payload copies.
use std::{
    sync::atomic::{AtomicU64, Ordering},
    time::Instant,
};
#[derive(Clone, Copy, Debug)]
#[repr(usize)]
pub enum Stage {
    Request,
    Lookup,
    Admission,
    Policy,
    Enqueue,
    QueueDelay,
    Dispatch,
    Allocation,
    Source,
    Generation,
    FileApi,
    Verification,
    Assembly,
    Publication,
    DeliveryDelay,
    Completion,
    LeaseAcquire,
    LeaseRelease,
    LeaseLifetime,
    CancelSignal,
    CancelCleanup,
    CancelLatency,
    HitExact,
    MissExact,
    MissReady,
    DriverVerification,
}
pub const STAGES: [Stage; 26] = [
    Stage::Request,
    Stage::Lookup,
    Stage::Admission,
    Stage::Policy,
    Stage::Enqueue,
    Stage::QueueDelay,
    Stage::Dispatch,
    Stage::Allocation,
    Stage::Source,
    Stage::Generation,
    Stage::FileApi,
    Stage::Verification,
    Stage::Assembly,
    Stage::Publication,
    Stage::DeliveryDelay,
    Stage::Completion,
    Stage::LeaseAcquire,
    Stage::LeaseRelease,
    Stage::LeaseLifetime,
    Stage::CancelSignal,
    Stage::CancelCleanup,
    Stage::CancelLatency,
    Stage::HitExact,
    Stage::MissExact,
    Stage::MissReady,
    Stage::DriverVerification,
];
struct Metric {
    count: AtomicU64,
    total: AtomicU64,
    max: AtomicU64,
    bins: [AtomicU64; 65],
}
impl Default for Metric {
    fn default() -> Self {
        Self {
            count: AtomicU64::new(0),
            total: AtomicU64::new(0),
            max: AtomicU64::new(0),
            bins: std::array::from_fn(|_| AtomicU64::new(0)),
        }
    }
}
pub struct Timing {
    metrics: [Metric; 26],
}
#[derive(Debug)]
pub struct Summary {
    pub stage: Stage,
    pub count: u64,
    pub total_ns: u64,
    pub max_ns: u64,
    pub p50: Option<(u64, u64)>,
    pub p95: Option<(u64, u64)>,
}
impl Default for Timing {
    fn default() -> Self {
        Self {
            metrics: std::array::from_fn(|_| Metric::default()),
        }
    }
}
impl Timing {
    pub fn record(&self, stage: Stage, ns: u64) {
        let m = &self.metrics[stage as usize];
        m.bins[(64 - ns.leading_zeros()) as usize].fetch_add(1, Ordering::Relaxed);
        m.total
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| {
                Some(n.saturating_add(ns))
            })
            .unwrap();
        m.max.fetch_max(ns, Ordering::Relaxed);
        m.count.fetch_add(1, Ordering::Relaxed);
    }
    /// Snapshot only after workers/leases have drained; live snapshots are approximate.
    pub fn snapshot(&self) -> Vec<Summary> {
        STAGES
            .iter()
            .map(|stage| {
                let m = &self.metrics[*stage as usize];
                let count = m.count.load(Ordering::Relaxed);
                let percentile = |p: u64| {
                    if count < 20 {
                        return None;
                    }
                    let target = (count as u128 * p as u128).div_ceil(100) as u64;
                    let mut sum = 0;
                    for (i, b) in m.bins.iter().enumerate() {
                        sum += b.load(Ordering::Relaxed);
                        if sum >= target {
                            return Some(if i == 0 {
                                (0, 0)
                            } else if i == 64 {
                                (1 << 63, u64::MAX)
                            } else {
                                (1u64 << (i - 1), (1u64 << i) - 1)
                            });
                        }
                    }
                    None
                };
                Summary {
                    stage: *stage,
                    count,
                    total_ns: m.total.load(Ordering::Relaxed),
                    max_ns: m.max.load(Ordering::Relaxed),
                    p50: percentile(50),
                    p95: percentile(95),
                }
            })
            .collect()
    }
}
pub fn clock(trace: Option<&Timing>) -> Option<Instant> {
    trace.map(|_| Instant::now())
}
pub fn record(trace: Option<&Timing>, stage: Stage, start: Option<Instant>) {
    if let (Some(t), Some(s)) = (trace, start) {
        t.record(stage, s.elapsed().as_nanos().min(u64::MAX as u128) as u64);
    }
}
pub struct Span<'a> {
    trace: Option<&'a Timing>,
    stage: Stage,
    start: Option<Instant>,
}
impl<'a> Span<'a> {
    pub fn new(trace: Option<&'a Timing>, stage: Stage) -> Self {
        Self {
            trace,
            stage,
            start: clock(trace),
        }
    }
}
impl Drop for Span<'_> {
    fn drop(&mut self) {
        record(self.trace, self.stage, self.start);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn small_samples_withhold_percentiles() {
        let t = Timing::default();
        for _ in 0..19 {
            t.record(Stage::Lookup, 100);
        }
        let s = t.snapshot();
        assert_eq!(s[1].count, 19);
        assert!(s[1].p95.is_none());
    }
    #[test]
    fn histogram_bounds_and_saturation() {
        let t = Timing::default();
        for n in 1..=100 {
            t.record(Stage::Lookup, n);
        }
        let s = t.snapshot();
        assert_eq!(s[1].total_ns, 5050);
        assert_eq!(s[1].p50, Some((32, 63)));
        assert_eq!(s[1].p95, Some((64, 127)));
        t.record(Stage::Source, u64::MAX);
        t.record(Stage::Source, 1);
        assert_eq!(t.snapshot()[8].total_ns, u64::MAX);
    }
    #[test]
    fn disabled_spans_do_not_collect() {
        let t = Timing::default();
        {
            let _s = Span::new(None, Stage::Lookup);
        }
        assert!(clock(None).is_none());
        assert!(t.snapshot().iter().all(|x| x.count == 0));
    }
}
