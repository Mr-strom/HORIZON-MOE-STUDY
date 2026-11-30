use horizon_cache_prototype::*;
fn cache(budget: usize, mode: Mode, policy: Box<dyn CachePolicy>) -> Cache {
    Cache::new(
        SyntheticStore::new((0..8).map(|n| (id(n), 64))).unwrap(),
        budget,
        2,
        2,
        mode,
        policy,
    )
    .unwrap()
}
#[test]
fn byte_budget_includes_resident_pending_and_leases() {
    let mut c = cache(128, Mode::Cache, Box::new(Lru));
    let first = c.exact(id(0), None).unwrap();
    c.request(id(1), Kind::Prefetch).unwrap();
    assert_eq!(c.payload_bytes(), 128);
    c.drain().unwrap();
    let second = c.lease(id(1)).unwrap();
    assert_eq!(c.request(id(2), Kind::Demand), Err(Error::LeasedBudget));
    assert_eq!(first.bytes()[0], SyntheticStore::byte(id(0), 0));
    drop(second);
    let third = c.exact(id(2), None).unwrap();
    assert_eq!(third.id(), id(2));
    assert!(c.stats().peak_payload_bytes <= 128);
}
#[test]
fn variable_sizes_evict_by_bytes_not_entry_count() {
    let store = SyntheticStore::new([(id(0), 80), (id(1), 40), (id(2), 90)]).unwrap();
    let mut c = Cache::new(store, 128, 1, 1, Mode::Cache, Box::new(Lru)).unwrap();
    drop(c.exact(id(0), None).unwrap());
    drop(c.exact(id(1), None).unwrap());
    drop(c.exact(id(2), None).unwrap());
    assert_eq!(c.payload_bytes(), 90);
    assert_eq!(c.stats().evictions, 2);
}
#[test]
fn lru_order_is_real_recency() {
    let mut c = cache(128, Mode::Cache, Box::new(Lru));
    for n in [0, 1, 0, 2] {
        drop(c.exact(id(n), None).unwrap());
    }
    assert!(c.lease(id(0)).is_ok());
    assert!(c.lease(id(1)).is_err());
    assert_eq!(c.stats().hits, 1);
    assert_eq!(c.stats().misses, 3);
}
#[test]
fn usage_tracking_and_layer_identity() {
    let a = ExpertId { layer: 0, index: 1 };
    let b = ExpertId { layer: 1, index: 1 };
    let mut c = Cache::new(
        SyntheticStore::new([(a, 64), (b, 64)]).unwrap(),
        128,
        1,
        1,
        Mode::Cache,
        Box::new(UsageInformed),
    )
    .unwrap();
    let x = c.exact(a, None).unwrap();
    let y = c.exact(b, None).unwrap();
    assert_ne!(x.bytes(), y.bytes());
    drop(x);
    drop(y);
    drop(c.exact(a, None).unwrap());
    assert_eq!(c.hot_experts(1), vec![(a, 2)]);
}
#[test]
fn bounds_and_coalescing_precede_allocation() {
    let mut c = cache(256, Mode::Cache, Box::new(Lru));
    assert_eq!(c.request(id(0), Kind::Prefetch), Ok(State::Queued));
    assert_eq!(c.request(id(0), Kind::Demand), Ok(State::Coalesced));
    c.request(id(1), Kind::Prefetch).unwrap();
    assert_eq!(c.request(id(2), Kind::Prefetch), Err(Error::Busy));
    assert_eq!(c.stats().peak_outstanding, 2);
    c.drain().unwrap();
    assert_eq!(c.stats().bytes_transferred, 128);
}
#[test]
fn cancellation_retains_reservation_and_rejects_late_result() {
    let mut c = cache(64, Mode::Cache, Box::new(Lru));
    c.request(id(0), Kind::Prefetch).unwrap();
    c.cancel(id(0));
    c.cancel(id(0));
    assert_eq!(c.payload_bytes(), 64);
    assert_eq!(c.lease(id(0)).err(), Some(Error::Cancelled));
    c.drain().unwrap();
    assert_eq!(c.payload_bytes(), 0);
    assert_eq!(c.lease(id(0)).err(), Some(Error::Cancelled));
    drop(c.exact(id(0), None).unwrap());
    assert_eq!(c.stats().cancelled_loads, 1);
}
#[test]
fn cancelled_completed_but_unconsumed_payload_is_discarded() {
    let mut c = cache(64, Mode::Cache, Box::new(Lru));
    c.request(id(0), Kind::Prefetch).unwrap();
    // Whether worker has replied or not, cancellation wins until actor commits completion.
    c.cancel(id(0));
    c.wait_one().unwrap();
    assert!(c.lease(id(0)).is_err());
}
#[test]
fn wrong_prefetch_never_substitutes_required_expert() {
    let mut c = cache(64, Mode::Cache, Box::new(Lru));
    let exact = c.exact(id(3), Some(id(1))).unwrap();
    assert_eq!(exact.id(), id(3));
    for (i, b) in exact.bytes().iter().enumerate() {
        assert_eq!(*b, SyntheticStore::byte(id(3), i));
    }
    assert_eq!(c.stats().wrong_predictions, 1);
    assert!(c.payload_bytes() <= 64);
}
#[test]
fn full_prefetch_queue_cannot_prevent_exact_route_fallback() {
    let mut c = cache(128, Mode::Cache, Box::new(Lru));
    c.request(id(1), Kind::Prefetch).unwrap();
    c.request(id(2), Kind::Prefetch).unwrap();
    let required = c.exact(id(3), Some(id(4))).unwrap();
    assert_eq!(required.id(), id(3));
    assert_eq!(c.stats().misses, 1);
    assert!(c.stats().peak_outstanding <= 2);
    assert!(c.stats().peak_payload_bytes <= 128);
}
#[test]
fn no_cache_baseline_reloads_after_each_lease() {
    let mut c = cache(64, Mode::NoCache, Box::new(Lru));
    for _ in 0..3 {
        drop(c.exact(id(0), None).unwrap());
    }
    assert_eq!(c.stats().hits, 0);
    assert_eq!(c.stats().bytes_transferred, 192);
}
#[test]
fn invalid_configuration_and_unknown_expert() {
    assert!(SyntheticStore::new([(id(0), 0)]).is_err());
    assert!(SyntheticStore::new([(id(0), 65537)]).is_err());
    assert!(SyntheticStore::new([(id(0), 64), (id(0), 64)]).is_err());
    assert!(Cache::new(
        SyntheticStore::new([(id(0), 64)]).unwrap(),
        64,
        0,
        1,
        Mode::Cache,
        Box::new(Lru)
    )
    .is_err());
    let mut c = cache(32, Mode::Cache, Box::new(Lru));
    assert_eq!(c.request(id(0), Kind::Demand), Err(Error::TooLarge));
    assert_eq!(c.request(id(99), Kind::Demand), Err(Error::UnknownExpert));
    assert_eq!(c.payload_bytes(), 0);
}
#[test]
fn shutdown_cancels_pending_and_lease_remains_readable() {
    let mut c = cache(128, Mode::Cache, Box::new(Lru));
    let lease = c.exact(id(0), None).unwrap();
    c.request(id(1), Kind::Prefetch).unwrap();
    drop(c);
    assert_eq!(lease.bytes().len(), 64);
    assert_eq!(lease.bytes()[1], 1);
}
#[test]
fn usage_can_be_worse_than_lru_after_phase_shift() {
    fn run(policy: Box<dyn CachePolicy>) -> Stats {
        let mut c = cache(192, Mode::Cache, policy);
        for n in std::iter::repeat_n(0, 20).chain((0..20).flat_map(|_| [1, 2, 3])) {
            drop(c.exact(id(n), None).unwrap());
        }
        c.stats()
    }
    assert!(run(Box::new(UsageInformed)).hits < run(Box::new(Lru)).hits);
}
#[test]
fn mixed_trace_preserves_exact_bytes_and_budget_through_cancel_and_leases() {
    let mut c = cache(192, Mode::Cache, Box::new(UsageInformed));
    let mut leases = Vec::new();
    for step in 0..200u16 {
        let key = id((step.wrapping_mul(17).wrapping_add(step / 7)) % 8);
        match c.request(key, Kind::Demand) {
            Ok(_) => {
                if step % 5 == 0 {
                    c.cancel(key);
                }
                c.drain().unwrap();
                if let Ok(lease) = c.lease(key) {
                    assert!(lease
                        .bytes()
                        .iter()
                        .enumerate()
                        .all(|(i, b)| *b == SyntheticStore::byte(key, i)));
                    leases.push(lease);
                    if leases.len() > 2 {
                        leases.remove(0);
                    }
                }
            }
            Err(Error::Busy | Error::LeasedBudget) => {
                c.drain().unwrap();
                leases.clear();
            }
            other => panic!("unexpected {other:?}"),
        }
        assert!(c.payload_bytes() <= 192);
        assert!(c.outstanding() <= 2);
    }
    assert!(c.hot_experts(256).len() <= 8);
}
