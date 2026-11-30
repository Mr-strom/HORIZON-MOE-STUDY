//! Isolated, in-memory GGUF profile. No path, model loader, or production caller.
use crate::q4k_parity::data::*;
use crate::ExpertId;
use serde_json::{json, Value};
use std::sync::Arc;
mod adapter;
mod fixture;
pub(crate) mod layout;
mod parse;
#[cfg(test)]
mod tests;
pub(super) const ARCH: &str = "horizon_synthetic_moe_v1";
const MAX_BUFFER: usize = 1024 * 1024;
fn tensor_name(layer: usize, role: usize) -> String {
    format!("hzn.layer.{layer}.{}.weight", ["gate", "up", "down"][role])
}
#[derive(Clone, Debug)]
pub(crate) struct Tensor {
    pub name: String,
    pub layer: usize,
    pub role: usize,
    pub dims: [u64; 3],
    pub kind: u32,
    pub relative: usize,
    pub absolute: usize,
    pub len: usize,
    pub strides: [usize; 4],
}
pub(crate) struct Parsed {
    pub entries: Vec<Tensor>,
    pub alignment: usize,
    pub data_offset: usize,
    pub metadata_count: usize,
    pub parser_capacity_bytes: usize,
}
#[derive(Clone, Debug)]
struct Region {
    tensor: usize,
    start: usize,
    len: usize,
    hash: [u8; 32],
}
/// Immutable, authenticated buffer and sealed range descriptions share one lifetime.
pub(crate) struct Manifest {
    bytes: Arc<[u8]>,
    pub parsed: Parsed,
    hash: [u8; 32],
    regions: Vec<Region>,
}
impl Manifest {
    pub(crate) fn source(&self) -> &[u8] {
        &self.bytes
    }
    fn new(bytes: Arc<[u8]>, expected: [u8; 32]) -> Result<Arc<Self>, String> {
        let parsed = parse::parse(&bytes)?;
        if digest(&bytes) != expected {
            return Err("source hash mismatch".into());
        }
        let mut regions = Vec::with_capacity(24);
        for t in 0..parsed.entries.len() {
            for expert in 0..4 {
                let tensor = &parsed.entries[t];
                let start = tensor
                    .absolute
                    .checked_add(
                        tensor.strides[2]
                            .checked_mul(expert)
                            .ok_or("expert stride overflow")?,
                    )
                    .ok_or("expert offset overflow")?;
                let len = tensor.strides[2];
                let end = start.checked_add(len).ok_or("expert range overflow")?;
                let data = bytes.get(start..end).ok_or("expert outside source")?;
                regions.push(Region {
                    tensor: t,
                    start,
                    len,
                    hash: digest(data),
                });
            }
        }
        Ok(Arc::new(Self {
            bytes,
            parsed,
            hash: expected,
            regions,
        }))
    }
    fn region(&self, key: ExpertId, role: usize) -> Result<&Region, String> {
        if key.layer >= 2 || key.index >= 4 || role >= 3 {
            return Err("invalid layer/expert/projection".into());
        }
        let ti = self
            .parsed
            .entries
            .iter()
            .position(|t| t.layer == key.layer as usize && t.role == role)
            .ok_or("missing projection")?;
        self.regions
            .get(ti * 4 + key.index as usize)
            .ok_or("missing expert range".into())
    }
    fn bytes(&self, r: &Region) -> Result<&[u8], String> {
        let end = r.start.checked_add(r.len).ok_or("range overflow")?;
        let b = self.bytes.get(r.start..end).ok_or("range outside source")?;
        if digest(b) != r.hash {
            return Err("range hash mismatch".into());
        }
        Ok(b)
    }
    fn verify_payload(&self, key: ExpertId, data: &[u8]) -> Result<(), String> {
        if data.len() != EXPERT_BYTES {
            return Err("expert payload length".into());
        }
        for role in 0..3 {
            if digest(&data[role * PROJECTION_BYTES..(role + 1) * PROJECTION_BYTES])
                != self.region(key, role)?.hash
            {
                return Err("expert payload integrity".into());
            }
        }
        Ok(())
    }
    fn report(&self) -> Value {
        let tensors:Vec<_>=self.parsed.entries.iter().map(|t|json!({"name":t.name,"layer":t.layer,"role":t.role,"dims":t.dims,"type":t.kind,"strides":t.strides,"relative":t.relative,"absolute":t.absolute,"bytes":t.len})).collect();
        let mut experts = Vec::with_capacity(8);
        for layer in 0..2 {
            for expert in 0..4 {
                let key = ExpertId {
                    layer,
                    index: expert,
                };
                let regions:Vec<_>=(0..3).map(|role| {let r=self.region(key,role).unwrap(); json!({"projection":role,"tensor":r.tensor,"start":r.start,"relative_to_data":r.start-self.parsed.data_offset,"bytes":r.len,"sha256":hex(&r.hash),"slice_block_alignment_bytes":16})}).collect();
                experts.push(json!({"layer":layer,"expert":expert,"regions":regions,"gather_bytes":EXPERT_BYTES}));
            }
        }
        json!({"architecture":ARCH,"version":3,"buffer_bytes":self.bytes.len(),"source_sha256":hex(&self.hash),"alignment":self.parsed.alignment,"data_offset":self.parsed.data_offset,"metadata_count":self.parsed.metadata_count,"tensors":tensors,"experts":experts,"block_values":256,"block_bytes":144,
            "owned_manifest_capacity_bytes_excluding_source":std::mem::size_of::<Self>()+self.parsed.entries.capacity()*std::mem::size_of::<Tensor>()+self.parsed.entries.iter().map(|t|t.name.capacity()).sum::<usize>()+self.regions.capacity()*std::mem::size_of::<Region>(),
            "parser_limits":{"buffer":MAX_BUFFER,"tensors":16,"metadata":16,"string":128,"array_u32":16},"parser_live_container_capacity_bytes":self.parsed.parser_capacity_bytes,"parser_requested_storage_allowance_not_allocator_bound":16384})
    }
}
pub fn run() -> Result<Value, String> {
    use crate::ggml_parity::ffi::{quantized::Native, Api};
    use std::sync::atomic::{AtomicBool, Ordering};
    let api = Api::load()?;
    let native = Native::new(&api)?;
    let ds = Dataset::new(&native)?;
    let source = fixture::build(Some(&ds))?.bytes;
    let hash = digest(&source);
    let manifest = Manifest::new(source.into(), hash)?;
    let native_manifest = crate::ggml_parity::ffi::gguf::compare(&api, &manifest)?;
    let mut cache = adapter::Adapter::new(manifest.clone(), CACHE_BYTES)?;
    let mut rows = Vec::with_capacity(12);
    let cancel = AtomicBool::new(false);
    for layer in 0..2 {
        for f in crate::q4k_parity::fixtures() {
            let reference = native.compute(&ds, &f, None, Q4_K, 1, &cancel)?;
            let batch = cache.acquire(layer, &f, &cancel)?;
            if cache.active.load(Ordering::Acquire) != 2 {
                return Err("lease lifetime".into());
            }
            let candidate = native.compute(&ds, &f, Some(&batch), Q4_K, 1, &cancel)?;
            let comparison = candidate.errors_against(&reference)?;
            if !comparison
                .as_array()
                .ok_or("missing comparisons")?
                .iter()
                .all(|v| v["error"]["bit_exact"] == true)
            {
                return Err("manifest CPU parity".into());
            }
            rows.push(json!({"layer":layer,"case":f.name,"ids":f.ids,"weights":f.weights,"comparison":comparison,"reference":reference.json(),"candidate":candidate.json(),"leases_during_compute":cache.active.load(Ordering::Acquire)}));
            drop(batch);
        }
    }
    let cache_metrics = cache.metrics();
    let report = json!({"manifest":manifest.report(),"native_manifest":native_manifest,"native_identity":api.identity(),"rows":rows,"cache":cache_metrics,"ggml_arena_bytes":crate::ggml_parity::ffi::quantized::ARENA,"retained_v181_dataset_bytes":27648,"model_or_fixture_file_reads":0});
    drop(cache);
    drop(native);
    api.close()?;
    Ok(report)
}
