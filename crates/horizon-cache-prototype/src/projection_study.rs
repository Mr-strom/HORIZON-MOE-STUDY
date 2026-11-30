//! Quarantined transport-provenance experiment. Not authenticated model import.
use crate::{Cache, Error, ExpertId, ExpertSource, Kind, Lease, LoadResult, Lru, Mode};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};
pub const BYTES: usize = 1179648;
const FRAGMENT: usize = 36864; // 32 rows, 256 complete Q4_K blocks.
pub const OFFSET: u64 = 268433952;
pub(crate) fn hash(b: &[u8]) -> [u8; 32] {
    Sha256::digest(b).into()
}
pub(crate) fn structure(b: &[u8]) -> Result<(), String> {
    if b.is_empty() || b.len() % 144 != 0 {
        return Err("incomplete Q4_K block".into());
    }
    for block in b.chunks_exact(144) {
        for p in [0, 2] {
            if u16::from_le_bytes([block[p], block[p + 1]]) & 0x7c00 == 0x7c00 {
                return Err("nonfinite Q4_K scale".into());
            }
        }
    }
    Ok(())
}
struct Source {
    bytes: Arc<[u8]>,
    sizes: BTreeMap<ExpertId, usize>,
    hashes: Vec<[u8; 32]>,
    fragment: usize,
}
impl ExpertSource for Source {
    fn sizes(&self) -> &BTreeMap<ExpertId, usize> {
        &self.sizes
    }
    fn load(&self, key: ExpertId, out: &mut [u8], cancel: &AtomicBool) -> LoadResult {
        let fail = |e| LoadResult {
            completed: 0,
            error: Some(e),
        };
        if cancel.load(Ordering::Acquire) {
            return fail(Error::Cancelled);
        }
        if key.layer != 0 || out.len() != self.fragment || !self.sizes.contains_key(&key) {
            return fail(Error::Integrity);
        }
        let start = key.index as usize * self.fragment;
        let Some(b) = self.bytes.get(start..start + out.len()) else {
            return fail(Error::Integrity);
        };
        out.copy_from_slice(b);
        if hash(out) != self.hashes[key.index as usize] || structure(out).is_err() {
            return fail(Error::Integrity);
        }
        LoadResult {
            completed: out.len(),
            error: None,
        }
    }
}
/// Immutable local-integrity lease. No claim of publisher-authenticated weight bytes.
pub(crate) struct ProjectionLease {
    parts: Vec<Lease>,
    source: Arc<Source>,
    original: ExpertId,
}
impl ProjectionLease {
    pub fn check(&self) -> Result<(), String> {
        if self.original != (ExpertId { layer: 0, index: 3 })
            || self.parts.len() != self.source.hashes.len()
        {
            return Err("original projection identity".into());
        }
        for (i, p) in self.parts.iter().enumerate() {
            if p.id()
                != (ExpertId {
                    layer: 0,
                    index: i as u16,
                })
                || hash(p.bytes()) != self.source.hashes[i]
            {
                return Err("fragment identity/integrity".into());
            }
        }
        Ok(())
    }
    pub fn regions(&self) -> impl Iterator<Item = &[u8]> {
        self.parts.iter().map(|p| p.bytes())
    }
}
pub(crate) struct Adapter {
    pub cache: Cache,
    source: Arc<Source>,
}
pub fn run(bytes: Vec<u8>) -> Result<serde_json::Value, String> {
    use crate::ggml_parity::ffi::{projection, Api};
    if bytes.len() != BYTES {
        return Err("fixed projection length required".into());
    }
    structure(&bytes)?;
    let bytes: Arc<[u8]> = bytes.into();
    let digest = hash(&bytes);
    let cancel = AtomicBool::new(false);
    let api = Api::load()?;
    let native_properties = crate::ggml_parity::ffi::quantized::Native::new(&api)?.metadata;
    let reference = projection::compute(&api, &bytes, None, &cancel)?;
    let mut adapter = Adapter::new(bytes.clone(), digest, BYTES)?;
    let lease = adapter.acquire(&cancel)?;
    let candidate = projection::compute(&api, &bytes, Some(&lease), &cancel)?;
    let numbers = |v: &serde_json::Value| {
        v["output"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| n.as_f64().unwrap() as f32)
            .collect::<Vec<_>>()
    };
    let errors = crate::q4k_parity::errors(&numbers(&reference), &numbers(&candidate))?;
    if errors["bit_exact"] != true || hash(&bytes) != digest {
        return Err("projection parity/integrity mismatch".into());
    }
    drop(lease);
    let stats = adapter.cache.stats();
    let report = json!({"native_properties":native_properties,"fragment_leases_during_compute":32,"outstanding_end":adapter.cache.outstanding(),"source_local_sha256":format!("{:x}",Sha256::digest(&bytes)),"source_authentication":"pinned HTTPS transport and metadata only; full-file/range authenticity NOT established","reference":reference,"candidate":candidate,"error":errors,"peak_cache_payload":stats.peak_payload_bytes,"peak_outstanding":stats.peak_outstanding,"offset":OFFSET,"bytes":BYTES});
    drop(adapter);
    api.close()?;
    Ok(report)
}
impl Adapter {
    pub fn new(
        bytes: Arc<[u8]>,
        expected_local_hash: [u8; 32],
        budget: usize,
    ) -> Result<Self, String> {
        if bytes.len() != BYTES {
            return Err("projection size".into());
        }
        Self::build(bytes, expected_local_hash, budget, FRAGMENT)
    }
    fn build(
        bytes: Arc<[u8]>,
        expected: [u8; 32],
        budget: usize,
        fragment: usize,
    ) -> Result<Self, String> {
        if bytes.len() > BYTES
            || bytes.is_empty()
            || fragment == 0
            || fragment > 65536
            || bytes.len() % fragment != 0
            || bytes.len() / fragment > 32
            || budget < bytes.len()
            || budget > BYTES
            || hash(&bytes) != expected
        {
            return Err("bounded quarantine configuration/hash".into());
        }
        structure(&bytes)?;
        let hashes = bytes.chunks_exact(fragment).map(hash).collect::<Vec<_>>();
        let sizes = (0..hashes.len())
            .map(|i| {
                (
                    ExpertId {
                        layer: 0,
                        index: i as u16,
                    },
                    fragment,
                )
            })
            .collect();
        let source = Arc::new(Source {
            bytes,
            sizes,
            hashes,
            fragment,
        });
        let cache = Cache::with_source(source.clone(), budget, 2, 2, Mode::Cache, Box::new(Lru))
            .map_err(|e| format!("cache {e:?}"))?;
        Ok(Self { cache, source })
    }
    pub fn acquire(&mut self, cancel: &AtomicBool) -> Result<ProjectionLease, String> {
        if cancel.load(Ordering::Acquire) {
            return Err("cancelled before acquisition".into());
        }
        let mut parts = Vec::with_capacity(self.source.hashes.len());
        for i in 0..self.source.hashes.len() {
            let key = ExpertId {
                layer: 0,
                index: i as u16,
            };
            self.cache
                .request(key, Kind::Demand)
                .map_err(|e| format!("request {e:?}"))?;
            if cancel.load(Ordering::Acquire) {
                self.cache.cancel(key);
            }
            self.cache.drain().map_err(|e| format!("load {e:?}"))?;
            if cancel.load(Ordering::Acquire) {
                return Err("cancelled; completed work suppressed".into());
            }
            parts.push(self.cache.lease(key).map_err(|e| format!("lease {e:?}"))?);
        }
        let lease = ProjectionLease {
            parts,
            source: self.source.clone(),
            original: ExpertId { layer: 0, index: 3 },
        };
        lease.check()?;
        Ok(lease)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn adapter() -> Adapter {
        let b: Arc<[u8]> = vec![0; 288].into();
        Adapter::build(b.clone(), hash(&b), 288, 144).unwrap()
    }
    #[test]
    fn micro_fragment_leases_hits_and_original_identity() {
        let mut a = adapter();
        let f = AtomicBool::new(false);
        let mut l = a.acquire(&f).unwrap();
        l.check().unwrap();
        assert_eq!(l.regions().map(|b| b.len()).sum::<usize>(), 288);
        assert_eq!(a.cache.payload_bytes(), 288);
        l.original.index = 2;
        assert!(l.check().is_err());
        drop(l);
        a.acquire(&f).unwrap();
        assert_eq!(a.cache.stats().hits, 2);
    }
    #[test]
    fn cancel_and_budget_hash_structure_rejection() {
        let mut a = adapter();
        assert!(a.acquire(&AtomicBool::new(true)).is_err());
        let b: Arc<[u8]> = vec![0; 288].into();
        assert!(Adapter::build(b.clone(), [1; 32], 288, 144).is_err());
        assert!(Adapter::build(b.clone(), hash(&b), 287, 144).is_err());
        assert!(structure(&[0; 143]).is_err());
        let mut bad = vec![0; 144];
        bad[1] = 0x7c;
        assert!(structure(&bad).is_err());
        assert_eq!(a.cache.outstanding(), 0);
    }
    #[test]
    fn lease_survives_cache_teardown() {
        let mut a = adapter();
        let l = a.acquire(&AtomicBool::new(false)).unwrap();
        drop(a);
        l.check().unwrap();
        assert_eq!(l.regions().count(), 2);
    }
    #[test]
    fn verified_stale_completion_is_discarded_and_reloaded() {
        let mut a = adapter();
        let key = ExpertId { layer: 0, index: 0 };
        a.cache.request(key, Kind::Demand).unwrap();
        let done = a
            .cache
            .rx
            .recv_timeout(std::time::Duration::from_secs(1))
            .unwrap();
        assert!(done.error.is_none());
        a.cache.cancel(key);
        a.cache.complete(done).unwrap();
        assert!(a.cache.lease(key).is_err());
        assert_eq!(a.cache.outstanding(), 0);
        a.acquire(&AtomicBool::new(false)).unwrap().check().unwrap();
    }
    #[test]
    fn active_fragment_lease_prevents_eviction() {
        let a = adapter();
        let mut c =
            Cache::with_source(a.source.clone(), 144, 2, 2, Mode::Cache, Box::new(Lru)).unwrap();
        let first = ExpertId { layer: 0, index: 0 };
        let second = ExpertId { layer: 0, index: 1 };
        c.request(first, Kind::Demand).unwrap();
        c.drain().unwrap();
        let lease = c.lease(first).unwrap();
        assert_eq!(c.request(second, Kind::Demand), Err(Error::LeasedBudget));
        drop(lease);
        c.request(second, Kind::Demand).unwrap();
        c.drain().unwrap();
        assert_eq!(c.payload_bytes(), 144);
    }
    #[test]
    fn corrupt_local_lease_and_cancelled_pending_work_fail_closed() {
        let mut a = adapter();
        let mut l = a.acquire(&AtomicBool::new(false)).unwrap();
        l.parts[0].data = Some(Arc::new(vec![1; 144]));
        assert!(l.check().is_err());
        drop(l);
        let mut a = adapter();
        for index in 0..2 {
            a.cache
                .request(ExpertId { layer: 0, index }, Kind::Demand)
                .unwrap();
        }
        for index in 0..2 {
            a.cache.cancel(ExpertId { layer: 0, index });
        }
        a.cache.drain().unwrap();
        assert_eq!(a.cache.payload_bytes(), 0);
        assert_eq!(a.cache.outstanding(), 0);
        assert!(a.cache.lease(ExpertId { layer: 0, index: 0 }).is_err());
    }
}
