//! Deliberately narrow GGUF v3 little-endian profile, not a general model loader.
use super::*;

#[derive(Clone, Debug)]
enum Value {
    U32(u32),
    Text(String),
    Array(Vec<u32>),
}
struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        let end = self.at.checked_add(n).ok_or("offset overflow")?;
        let result = self.bytes.get(self.at..end).ok_or("truncated buffer")?;
        self.at = end;
        Ok(result)
    }
    fn u32(&mut self) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn u64(&mut self) -> Result<u64, String> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }
    fn string(&mut self) -> Result<String, String> {
        let n = self.u64()?;
        if n == 0 || n > 128 {
            return Err("string limit".into());
        }
        let s = std::str::from_utf8(self.take(n as usize)?).map_err(|_| "invalid UTF-8")?;
        if s.bytes().any(|b| b == 0 || !b.is_ascii()) {
            return Err("unsupported string".into());
        }
        Ok(s.to_owned())
    }
}
pub(super) fn parse(bytes: &[u8]) -> Result<Parsed, String> {
    if bytes.len() > MAX_BUFFER {
        return Err("buffer limit".into());
    }
    let mut r = Reader { bytes, at: 0 };
    if r.take(4)? != b"GGUF" {
        return Err("magic".into());
    }
    if r.u32()? != 3 {
        return Err("unsupported version/endian".into());
    }
    let tensors = r.u64()?;
    let pairs = r.u64()?;
    if !(1..=16).contains(&tensors) || !(1..=16).contains(&pairs) {
        return Err("directory count limit".into());
    }
    let mut kv: Vec<(String, Value)> = Vec::with_capacity(pairs as usize);
    for _ in 0..pairs {
        let key = r.string()?;
        let value = match r.u32()? {
            4 => Value::U32(r.u32()?),
            8 => Value::Text(r.string()?),
            9 => {
                if r.u32()? != 4 {
                    return Err("unsupported array type".into());
                }
                let n = r.u64()?;
                if n > 16 {
                    return Err("array limit".into());
                }
                let mut values = Vec::with_capacity(n as usize);
                for _ in 0..n {
                    values.push(r.u32()?);
                }
                Value::Array(values)
            }
            _ => return Err("unsupported metadata type".into()),
        };
        if kv.iter().any(|(k, _)| k == &key) {
            return Err("duplicate metadata key".into());
        }
        kv.push((key, value));
    }
    let get = |key: &str| kv.iter().find(|(k, _)| k == key).map(|(_, v)| v);
    let text = |key: &str| match get(key) {
        Some(Value::Text(s)) => Ok(s.as_str()),
        _ => Err("missing/string metadata"),
    };
    let uint = |key: &str| match get(key) {
        Some(Value::U32(n)) => Ok(*n),
        _ => Err("missing/u32 metadata"),
    };
    if text("general.architecture")? != ARCH || text("horizon.layout")? != "stacked" {
        return Err("unsupported architecture/layout".into());
    }
    if uint("horizon.layers")? != 2
        || uint("horizon.experts")? != 4
        || uint("horizon.input")? != 512
        || uint("horizon.output")? != 8
    {
        return Err("unsupported profile dimensions".into());
    }
    match get("horizon.block") {
        Some(Value::Array(v)) if v == &[1, 256, 144] => (),
        _ => return Err("Q4_K block/schema mismatch".into()),
    }
    // This profile rejects unknown keys; a real model requires a separately reviewed profile.
    if kv.len() != 8 {
        return Err("unknown metadata".into());
    }
    let alignment = uint("general.alignment")? as usize;
    if !(8..=4096).contains(&alignment) || !alignment.is_power_of_two() {
        return Err("invalid alignment".into());
    }
    let mut entries: Vec<Tensor> = Vec::with_capacity(tensors as usize);
    for _ in 0..tensors {
        let name = r.string()?;
        if entries.iter().any(|e| e.name == name) {
            return Err("duplicate tensor".into());
        }
        if r.u32()? != 3 {
            return Err("unsupported rank/expert layout".into());
        }
        let dims = [r.u64()?, r.u64()?, r.u64()?];
        let kind = r.u32()?;
        let relative = r.u64()?;
        if kind != 12 {
            return Err("unsupported tensor type".into());
        }
        if dims[0] == 0 || dims[0] % 256 != 0 || dims.iter().any(|d| *d == 0) {
            return Err("invalid Q4_K dimensions".into());
        }
        // Compute with checked arithmetic BEFORE accepting the fixed geometry.
        let geometry = layout::geometry(kind, &dims)?;
        if geometry.block != 256 || geometry.block_bytes != 144 {
            return Err("Q4_K geometry mismatch".into());
        }
        let row = geometry.strides[1];
        let stride = geometry.strides[2];
        let length = geometry.bytes;
        if dims != [512, 8, 4] {
            return Err("unsupported dimensions/expert axis".into());
        }
        let relative = usize::try_from(relative).map_err(|_| "offset conversion")?;
        if relative % alignment != 0 {
            return Err("unaligned tensor offset".into());
        }
        let mut identity = None;
        for layer in 0..2 {
            for role in 0..3 {
                if name == tensor_name(layer, role) {
                    identity = Some((layer, role));
                }
            }
        }
        let (layer, role) = identity.ok_or("unsupported tensor naming")?;
        entries.push(Tensor {
            name,
            layer,
            role,
            dims,
            kind,
            relative,
            absolute: 0,
            len: length as usize,
            strides: [144, row as usize, stride as usize, length as usize],
        });
    }
    if entries.len() != 6 {
        return Err("missing gate/up/down or layer".into());
    }
    let data_offset =
        r.at.checked_add(alignment - 1)
            .ok_or("alignment overflow")?
            & !(alignment - 1);
    if data_offset > bytes.len() {
        return Err("truncated data alignment".into());
    }
    for i in 0..entries.len() {
        let start = usize::try_from(layout::absolute(
            data_offset as u64,
            entries[i].relative as u64,
            entries[i].len as u64,
            bytes.len() as u64,
        )?)
        .map_err(|_| "absolute offset conversion")?;
        let end = start.checked_add(entries[i].len).ok_or("range overflow")?;
        if end > bytes.len() {
            return Err("tensor outside buffer".into());
        }
        for other in &entries[..i] {
            if start
                < other
                    .absolute
                    .checked_add(other.len)
                    .ok_or("overlap range overflow")?
                && other.absolute < end
            {
                return Err("overlapping tensor ranges".into());
            }
        }
        entries[i].absolute = start;
    }
    let parser_capacity_bytes = kv.capacity() * std::mem::size_of::<(String, Value)>()
        + kv.iter()
            .map(|(k, v)| {
                k.capacity()
                    + match v {
                        Value::Text(s) => s.capacity(),
                        Value::Array(v) => v.capacity() * 4,
                        _ => 0,
                    }
            })
            .sum::<usize>()
        + entries.capacity() * std::mem::size_of::<Tensor>()
        + entries.iter().map(|t| t.name.capacity()).sum::<usize>();
    Ok(Parsed {
        entries,
        alignment,
        data_offset,
        metadata_count: pairs as usize,
        parser_capacity_bytes,
    })
}
