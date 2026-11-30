//! Fixed synthetic single-expert mixed FFN. No model bytes, paths or production caller.
use crate::gguf_manifest::layout;
use crate::{Cache, Error, ExpertId, ExpertSource, Kind, Lease, LoadResult, Lru, Mode};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};
#[cfg(test)]
mod tests;
pub(crate) fn hash(b: &[u8]) -> [u8; 32] {
    Sha256::digest(b).into()
}
pub(crate) fn hex(b: &[u8]) -> String {
    b.iter().map(|v| format!("{v:02x}")).collect()
}
pub(crate) const ARENA: usize = 8 * 1024 * 1024;
pub(crate) const LIMIT: usize = 32 * 1024 * 1024;
#[derive(Clone)]
pub(crate) struct Projection {
    pub role: usize,
    pub kind: u32,
    pub dims: [u64; 3],
    pub bytes: Arc<[u8]>,
    pub digest: [u8; 32],
}
pub(crate) struct Bank {
    pub d: usize,
    pub f: usize,
    pub original: ExpertId,
    pub projections: Vec<Projection>,
}
impl Bank {
    pub fn total(&self) -> usize {
        self.projections.iter().map(|p| p.bytes.len()).sum()
    }
    pub fn plan(&self) -> Result<usize, String> {
        if ![(512, 256), (2048, 1024)].contains(&(self.d, self.f))
            || self.original != (ExpertId { layer: 0, index: 3 })
            || self.projections.len() != 3
        {
            return Err("fixed expert/shape/projections".into());
        }
        for (role, p) in self.projections.iter().enumerate() {
            let shape = if role == 2 {
                [self.f as u64, self.d as u64, 1]
            } else {
                [self.d as u64, self.f as u64, 1]
            };
            if p.role != role || p.kind != if role == 2 { 14 } else { 12 } || p.dims != shape {
                return Err("projection identity/type/shape".into());
            }
            let g = layout::geometry(p.kind, &p.dims)?;
            if g.bytes as usize != p.bytes.len() || hash(&p.bytes) != p.digest {
                return Err("projection size/hash".into());
            }
            validate_blocks(p.kind, &p.bytes)?;
        }
        let named = self
            .total()
            .checked_mul(2)
            .and_then(|n| n.checked_add(ARENA + 8 * 1024 * 1024 + 65536))
            .ok_or("plan overflow")?;
        // Includes 4MiB report allowance +4MiB reserve; no extra weight gather.
        if named > LIMIT {
            return Err("named-buffer budget".into());
        }
        Ok(named)
    }
}
pub(crate) fn validate_blocks(kind: u32, b: &[u8]) -> Result<(), String> {
    let (size, scales) = match kind {
        12 => (144, vec![0, 2]),
        14 => (210, vec![208]),
        _ => return Err("unsupported mixed type".into()),
    };
    if b.is_empty() || b.len() % size != 0 {
        return Err("incomplete quantization block".into());
    }
    for block in b.chunks_exact(size) {
        for &p in &scales {
            if u16::from_le_bytes([block[p], block[p + 1]]) & 0x7c00 == 0x7c00 {
                return Err("nonfinite scale".into());
            }
        }
    }
    Ok(())
}
#[derive(Clone)]
struct Fragment {
    role: usize,
    start: usize,
    len: usize,
    hash: [u8; 32],
}
struct Source {
    bank: Arc<Bank>,
    fragments: Vec<Fragment>,
    sizes: BTreeMap<ExpertId, usize>,
}
impl Source {
    fn new(bank: Arc<Bank>) -> Result<Self, String> {
        bank.plan()?;
        let mut fragments = Vec::with_capacity(128);
        let mut sizes = BTreeMap::new();
        for p in &bank.projections {
            let row = layout::geometry(p.kind, &p.dims)?.strides[1] as usize;
            let len = row.checked_mul(32).ok_or("fragment size overflow")?;
            if len > 65536 || p.bytes.len() % len != 0 {
                return Err("fragment row/block layout".into());
            }
            for (ordinal, b) in p.bytes.chunks_exact(len).enumerate() {
                let key = ExpertId {
                    layer: 0,
                    index: fragments.len() as u16,
                };
                sizes.insert(key, len);
                fragments.push(Fragment {
                    role: p.role,
                    start: ordinal * len,
                    len,
                    hash: hash(b),
                });
            }
        }
        if fragments.len() > 128 {
            return Err("fragment count".into());
        }
        Ok(Self {
            bank,
            fragments,
            sizes,
        })
    }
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
        if key.layer != 0 {
            return fail(Error::Integrity);
        }
        let Some(f) = self.fragments.get(key.index as usize) else {
            return fail(Error::Integrity);
        };
        if out.len() != f.len {
            return fail(Error::Integrity);
        }
        let p = &self.bank.projections[f.role];
        out.copy_from_slice(&p.bytes[f.start..f.start + f.len]);
        if hash(out) != f.hash || validate_blocks(p.kind, out).is_err() {
            return fail(Error::Integrity);
        }
        LoadResult {
            completed: out.len(),
            error: None,
        }
    }
}
pub(crate) struct Bundle {
    parts: Vec<Lease>,
    source: Arc<Source>,
}
impl Bundle {
    pub fn count(&self) -> usize {
        self.parts.len()
    }
    pub fn check(&self, bank: &Bank) -> Result<(), String> {
        bank.plan()?;
        if !std::ptr::eq(bank, self.source.bank.as_ref())
            || self.parts.len() != self.source.fragments.len()
        {
            return Err("source/expert epoch mismatch".into());
        }
        for (i, l) in self.parts.iter().enumerate() {
            let f = &self.source.fragments[i];
            if l.id()
                != (ExpertId {
                    layer: 0,
                    index: i as u16,
                })
                || l.bytes().len() != f.len
                || hash(l.bytes()) != f.hash
            {
                return Err("fragment identity/hash".into());
            }
        }
        Ok(())
    }
    pub fn regions(&self, role: usize) -> impl Iterator<Item = &[u8]> {
        self.parts
            .iter()
            .zip(&self.source.fragments)
            .filter(move |(_, f)| f.role == role)
            .map(|(p, _)| p.bytes())
    }
}
pub(crate) struct Adapter {
    pub cache: Cache,
    source: Arc<Source>,
    pub peak_pending: usize,
}
impl Adapter {
    pub fn new(bank: Arc<Bank>, budget: usize) -> Result<Self, String> {
        bank.plan()?;
        if budget != bank.total() {
            return Err("complete live-set reservation required".into());
        }
        let source = Arc::new(Source::new(bank)?);
        let cache = Cache::with_source(source.clone(), budget, 2, 2, Mode::Cache, Box::new(Lru))
            .map_err(|e| format!("cache {e:?}"))?;
        Ok(Self {
            cache,
            source,
            peak_pending: 0,
        })
    }
    pub fn acquire(&mut self, cancel: &AtomicBool) -> Result<Bundle, String> {
        if cancel.load(Ordering::Acquire) {
            return Err("cancelled before acquisition".into());
        }
        let mut parts = Vec::with_capacity(self.source.fragments.len());
        for start in (0..self.source.fragments.len()).step_by(2) {
            let end = (start + 2).min(self.source.fragments.len());
            for i in start..end {
                let request = self.cache.request(
                    ExpertId {
                        layer: 0,
                        index: i as u16,
                    },
                    Kind::Demand,
                );
                if let Err(e) = request {
                    self.cancel_pending();
                    return Err(format!("request {e:?}"));
                }
                self.peak_pending = self
                    .peak_pending
                    .max(self.cache.pending.values().map(|p| p.bytes).sum());
            }
            if cancel.load(Ordering::Acquire) {
                for i in start..end {
                    self.cache.cancel(ExpertId {
                        layer: 0,
                        index: i as u16,
                    });
                }
            }
            let result = self.cache.drain();
            if result.is_err() || cancel.load(Ordering::Acquire) {
                self.cancel_pending();
                return Err(format!("load/cancel {result:?}"));
            }
            for i in start..end {
                parts.push(
                    self.cache
                        .lease(ExpertId {
                            layer: 0,
                            index: i as u16,
                        })
                        .map_err(|e| format!("lease {e:?}"))?,
                );
            }
        }
        let bundle = Bundle {
            parts,
            source: self.source.clone(),
        };
        bundle.check(&self.source.bank)?;
        Ok(bundle)
    }
    fn cancel_pending(&mut self) {
        let keys = self.cache.pending.keys().copied().collect::<Vec<_>>();
        for key in keys {
            self.cache.cancel(key);
        }
        let _ = self.cache.drain();
    }
}
pub fn run() -> Result<Value, String> {
    super::ggml_parity::ffi::mixed_ffn::run()
}
