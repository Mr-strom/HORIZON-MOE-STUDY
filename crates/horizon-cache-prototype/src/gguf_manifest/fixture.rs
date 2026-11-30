use super::*;
#[cfg_attr(not(test), allow(dead_code))]
pub(super) struct FixtureBuffer {
    pub bytes: Vec<u8>,
    pub tensor_positions: Vec<usize>,
    pub alignment_position: usize,
    pub block_position: usize,
    pub array_length_position: usize,
}
fn u32v(b: &mut Vec<u8>, v: u32) {
    b.extend(v.to_le_bytes());
}
fn u64v(b: &mut Vec<u8>, v: u64) {
    b.extend(v.to_le_bytes());
}
fn text(b: &mut Vec<u8>, s: &str) {
    u64v(b, s.len() as u64);
    b.extend(s.as_bytes());
}
pub(super) fn build(ds: Option<&Dataset>) -> Result<FixtureBuffer, String> {
    let mut b = Vec::with_capacity(57344);
    b.extend(b"GGUF");
    u32v(&mut b, 3);
    u64v(&mut b, 6);
    u64v(&mut b, 8);
    text(&mut b, "general.architecture");
    u32v(&mut b, 8);
    text(&mut b, ARCH);
    text(&mut b, "general.alignment");
    u32v(&mut b, 4);
    let alignment_position = b.len();
    u32v(&mut b, 32);
    for (key, value) in [
        ("horizon.layers", 2),
        ("horizon.experts", 4),
        ("horizon.input", 512),
        ("horizon.output", 8),
    ] {
        text(&mut b, key);
        u32v(&mut b, 4);
        u32v(&mut b, value);
    }
    text(&mut b, "horizon.layout");
    u32v(&mut b, 8);
    text(&mut b, "stacked");
    text(&mut b, "horizon.block");
    u32v(&mut b, 9);
    u32v(&mut b, 4);
    let array_length_position = b.len();
    u64v(&mut b, 3);
    u32v(&mut b, 1);
    u32v(&mut b, 256);
    let block_position = b.len();
    u32v(&mut b, 144);
    let mut tensor_positions = Vec::with_capacity(6);
    for layer in 0..2 {
        for role in 0..3 {
            text(&mut b, &tensor_name(layer, role));
            tensor_positions.push(b.len());
            u32v(&mut b, 3);
            for d in [512, 8, 4] {
                u64v(&mut b, d);
            }
            u32v(&mut b, 12);
            u64v(&mut b, ((layer * 3 + role) * 9216) as u64);
        }
    }
    b.resize((b.len() + 31) & !31, 0);
    for _layer in 0..2 {
        for role in 0..3 {
            for expert in 0..4 {
                if let Some(ds) = ds {
                    b.extend(ds.projection(expert, role)?);
                } else {
                    b.resize(b.len() + PROJECTION_BYTES, 0);
                }
            }
        }
    }
    if b.len() > MAX_BUFFER {
        return Err("fixture budget".into());
    }
    Ok(FixtureBuffer {
        bytes: b,
        tensor_positions,
        alignment_position,
        block_position,
        array_length_position,
    })
}
