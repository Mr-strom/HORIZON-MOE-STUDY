//! Descriptor-only adapter for ONE approved, independently parsed real header.
//! No model file source, weight hash, cache lease constructor, or production caller.
use crate::{
    gguf_manifest::layout::{self, Geometry},
    ExpertId,
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
const SNAPSHOT: &str = include_str!("../fixtures/olmoe-e26cdcd-metadata.json");
const SNAPSHOT_SHA: &str = "e0b1c9fecf86f4d4e00ff34f7a606faffa58525fdad5a29a0f0f29a5c48d1af8";
const REV: &str = "e26cdcd7368f20a8d5eb5926e07242ac69844819";
const FILE: &str = "OLMoE-1B-7B-0924-Instruct-Q4_K_M.gguf";
const FILE_BYTES: u64 = 4213512736;
const HEADER_SHA: &str = "e863edabac8cd61e089349735a5bb66293c0059c0db1a598bfb0c629059ff3a9";
fn number(v: &Value, key: &str) -> Result<u64, String> {
    v[key].as_u64().ok_or(format!("missing integer {key}"))
}
fn text<'a>(v: &'a Value, key: &str) -> Result<&'a str, String> {
    v[key].as_str().ok_or(format!("missing string {key}"))
}
fn snapshot(s: &str) -> Result<Value, String> {
    if s.len() > 1024 * 1024 || format!("{:x}", Sha256::digest(s.as_bytes())) != SNAPSHOT_SHA {
        return Err("approved metadata snapshot hash/size mismatch".into());
    }
    serde_json::from_str(s).map_err(|e| e.to_string())
}
#[derive(Clone, Copy, Debug)]
enum Role {
    Gate,
    Up,
    Down,
}
impl Role {
    fn name(self) -> &'static str {
        match self {
            Self::Gate => "gate",
            Self::Up => "up",
            Self::Down => "down",
        }
    }
}
#[derive(Clone)]
struct Tensor {
    name: String,
    dims: Vec<u64>,
    kind: u32,
    relative: u64,
    absolute: u64,
    geometry: Geometry,
}
struct Manifest {
    tensors: Vec<Tensor>,
    base: u64,
    alignment: u64,
    lookup: BTreeMap<String, usize>,
}
/// Metadata only: these regions intentionally cannot produce a verified payload lease.
struct Region<'a> {
    key: ExpertId,
    role: Role,
    tensor: &'a Tensor,
    start: u64,
    len: u64,
}
impl Region<'_> {
    fn json(&self) -> Value {
        json!({"layer":self.key.layer,"expert":self.key.index,"projection":self.role.name(),"tensor":self.tensor.name,"type":self.tensor.kind,"dims":self.tensor.dims,"strides":self.tensor.geometry.strides,"block_values":self.tensor.geometry.block,"block_bytes":self.tensor.geometry.block_bytes,"absolute_offset":self.start,"bytes":self.len,"expected_payload_hash":null,"weight_integrity_verified":false})
    }
}
impl Manifest {
    fn parse(v: &Value) -> Result<Self, String> {
        if text(v, "revision")? != REV
            || text(v, "file")? != FILE
            || text(v, "metadata_sha256")? != HEADER_SHA
            || number(v, "file_bytes")? != FILE_BYTES
            || number(v, "version")? != 3
        {
            return Err("source identity/header mismatch".into());
        }
        if v["weight_integrity_verified"] != false || number(v, "weight_bytes_received")? != 0 {
            return Err("metadata-only provenance required".into());
        }
        let meta = v["metadata"].as_object().ok_or("metadata missing")?;
        if meta.len() != 39 || number(v, "metadata_count")? != 39 {
            return Err("metadata count/profile".into());
        }
        if v["metadata"]["general.architecture"]["type"] != 8
            || v["metadata"]["general.architecture"]["value"] != "olmoe"
        {
            return Err("unsupported architecture".into());
        }
        for (key, n) in [
            ("olmoe.block_count", 16),
            ("olmoe.embedding_length", 2048),
            ("olmoe.feed_forward_length", 1024),
            ("olmoe.expert_count", 64),
            ("olmoe.expert_used_count", 8),
            ("olmoe.context_length", 4096),
            ("olmoe.attention.head_count", 16),
            ("olmoe.attention.head_count_kv", 16),
            ("general.quantization_version", 2),
            ("general.file_type", 15),
        ] {
            if v["metadata"][key]["type"] != 4 || v["metadata"][key]["value"] != n {
                return Err(format!("unsupported model profile {key}"));
            }
        }
        let alignment = number(v, "alignment")?;
        if alignment != 32 {
            return Err("unsupported alignment".into());
        }
        let bytes = number(v, "metadata_bytes")?;
        if bytes > 4 * 1024 * 1024 {
            return Err("metadata bytes limit".into());
        }
        let base = bytes
            .checked_add(alignment - 1)
            .ok_or("alignment overflow")?
            & !(alignment - 1);
        if base != number(v, "data_offset")? {
            return Err("data section base mismatch".into());
        }
        let entries = v["tensors"].as_array().ok_or("tensor list")?;
        if entries.len() != 195 || number(v, "tensor_count")? != 195 {
            return Err("missing/excessive tensors".into());
        }
        let mut tensors = Vec::with_capacity(entries.len());
        let mut lookup = BTreeMap::new();
        let mut end = 0u64;
        for t in entries {
            let name = text(t, "name")?;
            if name.is_empty() || name.len() > 63 || !name.is_ascii() || lookup.contains_key(name) {
                return Err("invalid/duplicate tensor name".into());
            }
            let d = t["dims"].as_array().ok_or("dimensions")?;
            if d.is_empty() || d.len() > 4 {
                return Err("rank".into());
            }
            let dims = d
                .iter()
                .map(|n| n.as_u64().ok_or("dimension type".into()))
                .collect::<Result<Vec<_>, String>>()?;
            let kind = u32::try_from(number(t, "type")?).map_err(|_| "type overflow")?;
            let geometry = layout::geometry(kind, &dims)?;
            if geometry.bytes != number(t, "bytes")? || t["strides"] != json!(geometry.strides) {
                return Err("size/stride disagreement".into());
            }
            let relative = number(t, "relative_offset")?;
            if relative != end || relative % alignment != 0 {
                return Err("gap/overlap/unaligned range".into());
            }
            let absolute = layout::absolute(base, relative, geometry.bytes, FILE_BYTES)?;
            if absolute != number(t, "absolute_offset")? {
                return Err("absolute/relative offset mismatch".into());
            }
            end = relative
                .checked_add(geometry.bytes)
                .and_then(|n| n.checked_add(alignment - 1))
                .ok_or("padded range overflow")?
                & !(alignment - 1);
            lookup.insert(name.to_owned(), tensors.len());
            tensors.push(Tensor {
                name: name.to_owned(),
                dims,
                kind,
                relative,
                absolute,
                geometry,
            });
        }
        if base.checked_add(end) != Some(FILE_BYTES) {
            return Err("file extent disagreement".into());
        }
        let manifest = Self {
            tensors,
            base,
            alignment,
            lookup,
        };
        let mut expected = Vec::with_capacity(195);
        for (name, shape) in [
            ("output.weight", vec![2048, 50304]),
            ("token_embd.weight", vec![2048, 50304]),
            ("output_norm.weight", vec![2048]),
        ] {
            manifest.require(name, &shape)?;
            expected.push(name.to_owned());
        }
        for layer in 0..16 {
            for (suffix, shape) in [
                ("attn_k.weight", vec![2048, 2048]),
                ("attn_q.weight", vec![2048, 2048]),
                ("attn_v.weight", vec![2048, 2048]),
                ("attn_output.weight", vec![2048, 2048]),
                ("attn_k_norm.weight", vec![2048]),
                ("attn_q_norm.weight", vec![2048]),
                ("attn_norm.weight", vec![2048]),
                ("ffn_norm.weight", vec![2048]),
                ("ffn_gate_inp.weight", vec![2048, 64]),
                ("ffn_gate_exps.weight", vec![2048, 1024, 64]),
                ("ffn_up_exps.weight", vec![2048, 1024, 64]),
                ("ffn_down_exps.weight", vec![1024, 2048, 64]),
            ] {
                let name = format!("blk.{layer}.{suffix}");
                let t = manifest.require(&name, &shape)?;
                if (suffix.contains("norm") || suffix == "ffn_gate_inp.weight") && t.kind != 0 {
                    return Err("router/norm type disagreement".into());
                }
                if suffix.contains("exps") && ![12, 14].contains(&t.kind) {
                    return Err("expert format unsupported".into());
                }
                expected.push(name);
            }
        }
        if expected.len() != manifest.tensors.len() {
            return Err("unrecognized shared/non-expert tensor".into());
        }
        // All 1024 exact expert identities are checked without materializing weights.
        for layer in 0..16 {
            for index in 0..64 {
                for role in [Role::Gate, Role::Up, Role::Down] {
                    manifest.region(ExpertId { layer, index }, role)?;
                }
            }
        }
        Ok(manifest)
    }
    fn require(&self, name: &str, dims: &[u64]) -> Result<&Tensor, String> {
        let t = self
            .lookup
            .get(name)
            .and_then(|&i| self.tensors.get(i))
            .ok_or(format!("missing tensor {name}"))?;
        if t.dims != dims {
            return Err(format!("unsupported expert axis/shape {name}"));
        }
        Ok(t)
    }
    fn region(&self, key: ExpertId, role: Role) -> Result<Region<'_>, String> {
        if key.layer >= 16 || key.index >= 64 {
            return Err("invalid original layer/expert".into());
        }
        let name = format!("blk.{}.ffn_{}_exps.weight", key.layer, role.name());
        let t = &self.tensors[*self.lookup.get(&name).ok_or("missing projection")?];
        let len = t.geometry.strides[2];
        let relative = t
            .relative
            .checked_add(
                len.checked_mul(key.index as u64)
                    .ok_or("expert stride overflow")?,
            )
            .ok_or("expert offset overflow")?;
        let start = layout::absolute(self.base, relative, len, FILE_BYTES)?;
        let end = start.checked_add(len).ok_or("expert end overflow")?;
        if end
            > t.absolute
                .checked_add(t.geometry.bytes)
                .ok_or("tensor end overflow")?
            || start % self.alignment != 0
            || len % t.geometry.block_bytes != 0
        {
            return Err("expert block/source boundary mismatch".into());
        }
        Ok(Region {
            key,
            role,
            tensor: t,
            start,
            len,
        })
    }
    fn report(&self) -> Result<Value, String> {
        let mut expert_bytes = 0u64;
        let mut non_expert = 0u64;
        let mut inventory = BTreeMap::<u32, (usize, u64)>::new();
        let mut layers = Vec::with_capacity(16);
        for t in &self.tensors {
            let entry = inventory.entry(t.kind).or_default();
            entry.0 += 1;
            entry.1 += t.geometry.bytes;
            if t.name.contains("_exps.weight") {
                expert_bytes += t.geometry.bytes;
            } else {
                non_expert += t.geometry.bytes;
            }
        }
        for layer in 0..16 {
            let key = ExpertId { layer, index: 0 };
            let spans = [
                self.region(key, Role::Gate)?,
                self.region(key, Role::Up)?,
                self.region(key, Role::Down)?,
            ];
            let per: u64 = spans.iter().map(|r| r.len).sum();
            layers.push(json!({"layer":layer,"per_expert_bytes":per,"layer_expert_bytes":per*64,"selected_8_bytes":per*8,"projection_types":spans.iter().map(|r|r.tensor.kind).collect::<Vec<_>>()}));
        }
        let samples=[ExpertId{layer:0,index:3},ExpertId{layer:2,index:63},ExpertId{layer:15,index:0}].iter().map(|&key|Ok(json!({"regions":[self.region(key,Role::Gate)?.json(),self.region(key,Role::Up)?.json(),self.region(key,Role::Down)?.json()]}))).collect::<Result<Vec<Value>,String>>()?;
        Ok(
            json!({"source_revision":REV,"file":FILE,"file_bytes":FILE_BYTES,"snapshot_sha256":SNAPSHOT_SHA,"header_sha256":HEADER_SHA,"data_offset":self.base,"tensor_count":self.tensors.len(),"inventory":inventory.iter().map(|(kind,(count,bytes))|json!({"type":kind,"count":count,"bytes":bytes})).collect::<Vec<_>>(),"expert_payload_bytes":expert_bytes,"non_expert_payload_bytes":non_expert,"zero_hit_expert_bytes_per_token":expert_bytes/64*8,"layers":layers,"samples":samples,"descriptor_vec_capacity_bytes":self.tensors.capacity()*std::mem::size_of::<Tensor>()+self.tensors.iter().map(|t|t.name.capacity()+t.dims.capacity()*8).sum::<usize>(),"lookup_requested_key_bytes":self.lookup.keys().map(|k|k.capacity()).sum::<usize>(),"weight_integrity_verified":false,"leases_created":0,"cache_payload_bytes":0,"model_file_reads":0}),
        )
    }
}
pub fn run() -> Result<Value, String> {
    Manifest::parse(&snapshot(SNAPSHOT)?)?.report()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn value() -> Value {
        snapshot(SNAPSHOT).unwrap()
    }
    fn reject(f: impl FnOnce(&mut Value)) {
        let mut v = value();
        f(&mut v);
        assert!(Manifest::parse(&v).is_err());
    }
    #[test]
    fn real_snapshot_inventory_and_addressing() {
        let v = run().unwrap();
        assert_eq!(v["tensor_count"], 195);
        assert_eq!(v["expert_payload_bytes"], 3900702720u64);
        assert_eq!(v["non_expert_payload_bytes"], 311027712u64);
        assert_eq!(v["zero_hit_expert_bytes_per_token"], 487587840u64);
        assert_eq!(
            v["samples"][0]["regions"][0]["absolute_offset"],
            268433952u64
        );
        assert_eq!(v["leases_created"], 0);
    }
    #[test]
    fn identities_and_quantized_ranges() {
        let m = Manifest::parse(&value()).unwrap();
        for l in 0..16 {
            for e in 0..64 {
                let key = ExpertId { layer: l, index: e };
                for role in [Role::Gate, Role::Up, Role::Down] {
                    let r = m.region(key, role).unwrap();
                    assert_eq!(r.key, key);
                    assert_eq!(r.start, r.tensor.absolute + e as u64 * r.len);
                    assert_eq!(r.len % r.tensor.geometry.block_bytes, 0);
                }
            }
        }
        assert!(m
            .region(
                ExpertId {
                    layer: 16,
                    index: 0
                },
                Role::Gate
            )
            .is_err());
        assert!(m
            .region(
                ExpertId {
                    layer: 0,
                    index: 64
                },
                Role::Gate
            )
            .is_err());
    }
    #[test]
    fn snapshot_integrity_and_provenance() {
        assert!(snapshot("{}").is_err());
        reject(|v| v["revision"] = json!("other"));
        reject(|v| v["weight_integrity_verified"] = json!(true));
        reject(|v| v["file_bytes"] = json!(FILE_BYTES - 1));
    }
    #[test]
    fn missing_duplicate_and_wrong_shapes() {
        reject(|v| {
            v["tensors"].as_array_mut().unwrap().pop();
        });
        reject(|v| v["tensors"][1]["name"] = v["tensors"][0]["name"].clone());
        reject(|v| v["tensors"][0]["dims"] = json!([50304, 2048]));
        reject(|v| v["tensors"][0]["dims"] = json!([u64::MAX, 2]));
    }
    #[test]
    fn arithmetic_offsets_alignment_and_types() {
        reject(|v| v["tensors"][0]["relative_offset"] = json!(u64::MAX));
        reject(|v| v["tensors"][1]["relative_offset"] = json!(0));
        reject(|v| v["alignment"] = json!(3));
        reject(|v| v["tensors"][0]["type"] = json!(99));
        reject(|v| v["tensors"][0]["strides"] = json!([1, 2, 3, 4]));
        reject(|v| v["data_offset"] = json!(1782293));
    }
    #[test]
    fn required_metadata_and_integer_geometry() {
        reject(|v| v["metadata"]["olmoe.expert_count"]["value"] = json!(63));
        assert!(layout::absolute(u64::MAX, 1, 1, u64::MAX).is_err());
        assert!(layout::geometry(12, &[513, 1024, 64]).is_err());
        assert!(layout::geometry(14, &[1 << 24, 1 << 24, 1 << 24, 1 << 24]).is_err());
    }
}
