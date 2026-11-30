//! Fixed metadata and native-quantized immutable synthetic backing store, not GGUF.
use super::*;
use crate::{id, ExpertId};
use sha2::{Digest, Sha256};

pub(crate) const INPUT: usize = 512;
pub(crate) const OUTPUT: usize = 8;
pub(crate) const ROLES: usize = 3;
pub(crate) const EXPERTS: usize = 4;
pub(crate) const TOPK: usize = 2;
pub(crate) const Q4_K: i32 = 12;
pub(crate) const BLOCK_VALUES: usize = 256;
pub(crate) const BLOCK_BYTES: usize = 144;
pub(crate) const ROW_BYTES: usize = INPUT / BLOCK_VALUES * BLOCK_BYTES;
pub(crate) const PROJECTION_BYTES: usize = ROW_BYTES * OUTPUT;
pub(crate) const EXPERT_BYTES: usize = ROLES * PROJECTION_BYTES;
pub(crate) const CACHE_BYTES: usize = TOPK * EXPERT_BYTES;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Projection {
    pub role: usize,
    pub input: usize,
    pub output: usize,
    pub offset: usize,
    pub len: usize,
    pub hash: [u8; 32],
    pub f32_hash: [u8; 32],
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Record {
    pub id: ExpertId,
    pub revision: u64,
    pub kind: i32,
    pub block_values: usize,
    pub block_bytes: usize,
    pub row_bytes: usize,
    pub len: usize,
    pub projections: Vec<Projection>,
    pub hash: [u8; 32],
}
impl Record {
    /// Pure Rust boundary. No invalid metadata reaches a native row-size/quantizer call.
    pub fn validate(&self) -> Result<(), String> {
        if self.id.layer != 0
            || self.id.index as usize >= EXPERTS
            || self.revision != 1
            || self.kind != Q4_K
            || self.block_values != BLOCK_VALUES
            || self.block_bytes != BLOCK_BYTES
            || self.row_bytes != ROW_BYTES
            || self.len != EXPERT_BYTES
            || self.projections.len() != ROLES
        {
            return Err("invalid expert/block/projection metadata".into());
        }
        for (role, p) in self.projections.iter().enumerate() {
            if p.role != role
                || p.input != INPUT
                || p.output != OUTPUT
                || p.input % BLOCK_VALUES != 0
                || p.offset != role * PROJECTION_BYTES
                || p.len != PROJECTION_BYTES
                || p.offset
                    .checked_add(p.len)
                    .filter(|end| *end <= self.len)
                    .is_none()
            {
                return Err("invalid projection dimensions/offset/length".into());
            }
        }
        Ok(())
    }
}
pub(crate) fn weight(e: usize, role: usize, row: usize, col: usize) -> f32 {
    ((e * 17 + role * 31 + row * 13 + col * 7 + (col / 256) * 19) % 101) as f32 / 128.0
        - 50.0 / 128.0
        + (col % 8) as f32 / 1024.0
}
pub(crate) fn digest(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}
pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub(crate) struct Dataset {
    records: Vec<Record>,
    payloads: Vec<Vec<u8>>,
    pub metrics: Value,
}
impl Dataset {
    pub fn new(native: &Native<'_>) -> Result<Arc<Self>, String> {
        let mut records = Vec::with_capacity(EXPERTS);
        let mut payloads = Vec::with_capacity(EXPERTS);
        let mut quantization = Vec::with_capacity(EXPERTS * ROLES);
        for e in 0..EXPERTS {
            let mut projections = Vec::with_capacity(ROLES);
            let mut blob = Vec::with_capacity(EXPERT_BYTES);
            for role in 0..ROLES {
                let values: Vec<f32> = (0..OUTPUT)
                    .flat_map(|row| (0..INPUT).map(move |col| weight(e, role, row, col)))
                    .collect();
                let mut f32_hash = Sha256::new();
                for v in &values {
                    f32_hash.update(v.to_le_bytes());
                }
                let result = native.quantize(&values)?;
                let error = errors(&values, &result.dequantized)?;
                projections.push(Projection {
                    role,
                    input: INPUT,
                    output: OUTPUT,
                    offset: role * PROJECTION_BYTES,
                    len: PROJECTION_BYTES,
                    hash: digest(&result.bytes),
                    f32_hash: f32_hash.finalize().into(),
                });
                blob.extend_from_slice(&result.bytes);
                quantization.push(
                    json!({"expert":e,"role":role,"quantize_ns":result.quantize_ns,
                    "dequantize_ns":result.dequantize_ns,"weight_reconstruction_error":error,
                    "blocks":INPUT*OUTPUT/BLOCK_VALUES,"transient_f32_input_bytes":values.len()*4,
                    "transient_dequantized_bytes":result.dequantized.len()*4}),
                );
            }
            let record = Record {
                id: id(e as u16),
                revision: 1,
                kind: Q4_K,
                block_values: BLOCK_VALUES,
                block_bytes: BLOCK_BYTES,
                row_bytes: ROW_BYTES,
                len: EXPERT_BYTES,
                projections,
                hash: digest(&blob),
            };
            record.validate()?;
            records.push(record);
            payloads.push(blob);
        }
        Ok(Arc::new(Self {
            records,
            payloads,
            metrics: json!({"projections":quantization,
            "native_quantize_calls":EXPERTS*ROLES,"native_dequantize_calls":EXPERTS*ROLES,
            "immutable_backing_bytes_outside_cache":EXPERTS*EXPERT_BYTES,
            "construction_copy_bytes":2*EXPERTS*EXPERT_BYTES,"construction_copy_calls":2*EXPERTS*ROLES}),
        }))
    }
    pub fn record(&self, e: usize) -> Result<&Record, String> {
        self.records
            .get(e)
            .ok_or("invalid original expert ID".into())
    }
    pub fn payload(&self, e: usize) -> Result<&[u8], String> {
        self.payloads
            .get(e)
            .map(Vec::as_slice)
            .ok_or("invalid original expert ID".into())
    }
    pub fn projection(&self, e: usize, role: usize) -> Result<&[u8], String> {
        let d = self.record(e)?;
        d.validate()?;
        let p = d.projections.get(role).ok_or("missing projection")?;
        self.payload(e)?
            .get(p.offset..p.offset + p.len)
            .ok_or("missing projection bytes".into())
    }
    pub fn evidence(&self) -> Value {
        Value::Array(self.records.iter().enumerate().map(|(e,d)|json!({"expert":e,"revision":d.revision,
            "bytes":d.len,"sha256":hex(&d.hash),"projections":d.projections.iter().map(|p|json!({"role":p.role,
                "shape":[p.input,p.output],"offset":p.offset,"bytes":p.len,"sha256":hex(&p.hash),
                "original_f32_sha256":hex(&p.f32_hash),"packed_hex":hex(self.projection(e,p.role).unwrap())})).collect::<Vec<_>>()})).collect())
    }
}
pub(crate) fn verify(expected: &Record, observed: &Record, bytes: &[u8]) -> Result<(), String> {
    expected.validate()?;
    observed.validate()?;
    if expected != observed || bytes.len() != expected.len || digest(bytes) != expected.hash {
        return Err("expert identity/metadata/hash mismatch".into());
    }
    for p in &expected.projections {
        if digest(&bytes[p.offset..p.offset + p.len]) != p.hash {
            return Err("projection hash mismatch".into());
        }
    }
    Ok(())
}
