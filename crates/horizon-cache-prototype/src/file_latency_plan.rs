//! Fixed V1.6.4 proposal geometry. Pure memory/math: no paths are opened here.
pub const EXPERT_BYTES: u64 = 65_536;
pub const PAYLOAD_LIMIT: usize = 196_608;
pub const READ_LIMIT: u64 = 8_388_608;
pub const REPORT_LIMIT: usize = 262_144;
pub const ROW_LIMIT: usize = 16_384;
pub const WORKLOADS: [&str; 4] = ["hits", "phase", "cyclic", "batch"];
pub fn trace(name: &str) -> Vec<u16> {
    match name {
        "hits" => vec![0; 32],
        "phase" => std::iter::repeat_n(0, 4)
            .chain((0..4).flat_map(|_| [1, 2, 3]))
            .collect(),
        "cyclic" => (0..3).flat_map(|_| 0..8).collect(),
        "batch" => (0..4).flat_map(|n| [n * 2, n * 2 + 1]).collect(),
        _ => panic!("Fixed workload only"),
    }
}
pub fn misses(name: &str) -> u64 {
    match name {
        "hits" => 1,
        "phase" => 4,
        "cyclic" => 24,
        "batch" => 8,
        _ => panic!("Fixed workload only"),
    }
}
pub const HASH_READS: u64 = 2 * 1_048_576;
pub const ROW_READS: u64 = 2 * (1 + 4 + 24 + 8) * EXPERT_BYTES;
pub const CHECK_READS: u64 = (4 + 2) * EXPERT_BYTES + 4096;
pub const EXPECTED_READS: u64 = HASH_READS + ROW_READS + CHECK_READS;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::*;
    #[test]
    fn all_hash_rows_and_cancellations_share_one_allowance() {
        assert_eq!(EXPECTED_READS, 7_344_128);
        assert_eq!(READ_LIMIT - EXPECTED_READS, 1_044_480);
        assert!(EXPECTED_READS < READ_LIMIT);
        assert_eq!(WORKLOADS.iter().map(|w| trace(w).len()).sum::<usize>(), 80);
    }
    #[test]
    fn fixed_geometry_matches_actual_generic_cache_without_files() {
        for name in WORKLOADS {
            // Scale payloads only; routes, policy and concurrent admission are unchanged.
            let mut c = Cache::new(
                SyntheticStore::new((0..16).map(|n| (id(n), 64))).unwrap(),
                192,
                2,
                2,
                Mode::Cache,
                Box::new(Lru),
            )
            .unwrap();
            let keys = trace(name);
            assert!(keys.iter().all(|n| *n < 16));
            if name == "batch" {
                for pair in keys.chunks_exact(2) {
                    for &k in pair {
                        c.request(id(k), Kind::Demand).unwrap();
                    }
                    c.drain().unwrap();
                    for &k in pair {
                        assert_eq!(c.lease(id(k)).unwrap().bytes().len(), 64);
                    }
                }
            } else {
                for k in keys.iter() {
                    drop(c.exact(id(*k), None).unwrap());
                }
            }
            assert_eq!(c.stats().misses, misses(name));
            assert_eq!(c.stats().hits, keys.len() as u64 - misses(name));
            assert!(c.stats().peak_payload_bytes <= 192);
            assert_eq!(c.outstanding(), 0);
        }
    }
}
