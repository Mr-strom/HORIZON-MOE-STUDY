//! Shared checked on-disk geometry; no weight buffer, hash claim or native call.
#[derive(Clone, Debug)]
pub(crate) struct Geometry {
    pub block: u64,
    pub block_bytes: u64,
    pub strides: [u64; 4],
    pub bytes: u64,
}
pub(crate) fn geometry(kind: u32, dims: &[u64]) -> Result<Geometry, String> {
    let (q, b) = match kind {
        0 => (1, 4),
        1 => (1, 2),
        12 => (256, 144),
        14 => (256, 210),
        _ => return Err("unsupported storage type".into()),
    };
    if dims.is_empty()
        || dims.len() > 4
        || dims.iter().any(|&d| d == 0 || d > 1 << 24)
        || dims[0] % q != 0
    {
        return Err("unsupported dimensions/block boundary".into());
    }
    let mut ne = [1; 4];
    ne[..dims.len()].copy_from_slice(dims);
    let row = (ne[0] / q).checked_mul(b).ok_or("row overflow")?;
    let slab = row.checked_mul(ne[1]).ok_or("slab overflow")?;
    let volume = slab.checked_mul(ne[2]).ok_or("volume overflow")?;
    let bytes = volume.checked_mul(ne[3]).ok_or("size overflow")?;
    if bytes > i64::MAX as u64 {
        return Err("native tensor size limit".into());
    }
    Ok(Geometry {
        block: q,
        block_bytes: b,
        strides: [b, row, slab, volume],
        bytes,
    })
}
pub(crate) fn absolute(base: u64, relative: u64, len: u64, file_len: u64) -> Result<u64, String> {
    let start = base
        .checked_add(relative)
        .ok_or("absolute offset overflow")?;
    let end = start.checked_add(len).ok_or("range end overflow")?;
    if end > file_len {
        return Err("range outside source".into());
    }
    Ok(start)
}
