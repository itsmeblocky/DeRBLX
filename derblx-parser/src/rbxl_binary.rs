use crate::{ParsedInstance, ParsedProperty, RbxlxDocument};
use std::collections::HashMap;

/// Exact 14-byte magic header at the start of every Roblox binary `.rbxl` / `.rbxm` file.
pub const RBXL_MAGIC_HEADER: &[u8; 14] = b"<roblox!\x89\xff\r\n\x1a\n";

#[derive(Debug, Clone)]
struct BinaryClassRecord {
    class_id: u32,
    class_name: String,
    #[allow(dead_code)]
    is_service: bool,
    referents: Vec<i32>,
}

#[derive(Debug, Clone)]
struct FlatInstance {
    referent: i32,
    class_name: String,
    properties: HashMap<String, ParsedProperty>,
    children_refs: Vec<i32>,
}

/// Returns `true` if `bytes` begins with the binary `.rbxl` magic header `<roblox!\x89\xff\r\n\x1a\n`.
pub fn is_rbxl_binary(bytes: &[u8]) -> bool {
    bytes.len() >= 14 && &bytes[0..14] == RBXL_MAGIC_HEADER
}

/// Parses a binary `.rbxl` (or `.rbxm`) byte slice into an `RbxlxDocument`.
pub fn parse_rbxl_bytes(bytes: &[u8]) -> Result<RbxlxDocument, String> {
    if bytes.len() < 32 {
        return Err("Binary .rbxl file is too short (< 32 bytes)".to_string());
    }
    if !is_rbxl_binary(bytes) {
        return Err("Invalid .rbxl magic header (expected <roblox!\\x89\\xff\\r\\n\\x1a\\n)".to_string());
    }

    let version = u16::from_le_bytes([bytes[14], bytes[15]]) as u32;
    let _class_count = u32::from_le_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let _instance_count = u32::from_le_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);

    let mut cursor = 32usize;
    let mut shared_strings: Vec<String> = Vec::new();
    let mut classes: HashMap<u32, BinaryClassRecord> = HashMap::new();
    let mut instances: HashMap<i32, FlatInstance> = HashMap::new();
    let mut parent_links: Vec<(i32, i32)> = Vec::new();

    while cursor + 16 <= bytes.len() {
        let chunk_name = &bytes[cursor..cursor + 4];
        let compressed_len = u32::from_le_bytes([
            bytes[cursor + 4],
            bytes[cursor + 5],
            bytes[cursor + 6],
            bytes[cursor + 7],
        ]) as usize;
        let uncompressed_len = u32::from_le_bytes([
            bytes[cursor + 8],
            bytes[cursor + 9],
            bytes[cursor + 10],
            bytes[cursor + 11],
        ]) as usize;
        cursor += 16;

        let raw_len = if compressed_len == 0 {
            uncompressed_len
        } else {
            compressed_len
        };
        if cursor + raw_len > bytes.len() {
            return Err(format!(
                "Truncated .rbxl chunk {:?} at offset {}",
                String::from_utf8_lossy(chunk_name),
                cursor
            ));
        }
        let raw_payload = &bytes[cursor..cursor + raw_len];
        cursor += raw_len;

        if chunk_name == b"END\0" {
            break;
        }

        let payload = if compressed_len == 0 {
            raw_payload.to_vec()
        } else {
            decompress_chunk(raw_payload, uncompressed_len)?
        };

        match chunk_name {
            b"META" => {
                // Metadata key/value pairs (optional)
            }
            b"SSTR" => {
                shared_strings = parse_sstr_chunk(&payload)?;
            }
            b"INST" => {
                let rec = parse_inst_chunk(&payload)?;
                for &r in &rec.referents {
                    instances.insert(
                        r,
                        FlatInstance {
                            referent: r,
                            class_name: rec.class_name.clone(),
                            properties: HashMap::new(),
                            children_refs: Vec::new(),
                        },
                    );
                }
                classes.insert(rec.class_id, rec);
            }
            b"PROP" => {
                parse_prop_chunk(&payload, &classes, &shared_strings, &mut instances)?;
            }
            b"PRNT" => {
                let links = parse_prnt_chunk(&payload)?;
                parent_links.extend(links);
            }
            _ => {}
        }
    }

    // Build parent -> children hierarchy from PRNT chunk
    let mut root_refs: Vec<i32> = Vec::new();
    for (child_ref, parent_ref) in parent_links {
        if parent_ref == -1 {
            root_refs.push(child_ref);
        } else if let Some(parent_inst) = instances.get_mut(&parent_ref) {
            parent_inst.children_refs.push(child_ref);
        } else {
            root_refs.push(child_ref);
        }
    }

    // If no PRNT chunk was present, treat all instances as root items
    if root_refs.is_empty() && !instances.is_empty() {
        let mut all_refs: Vec<i32> = instances.keys().copied().collect();
        all_refs.sort_unstable();
        root_refs = all_refs;
    }

    let mut items = Vec::with_capacity(root_refs.len());
    for r in root_refs {
        if let Some(parsed) = build_parsed_instance_tree(r, &instances) {
            items.push(parsed);
        }
    }

    Ok(RbxlxDocument {
        version: version.max(4),
        items,
    })
}

fn build_parsed_instance_tree(
    referent: i32,
    instances: &HashMap<i32, FlatInstance>,
) -> Option<ParsedInstance> {
    let flat = instances.get(&referent)?;
    let mut children = Vec::with_capacity(flat.children_refs.len());
    for &c_ref in &flat.children_refs {
        if let Some(child) = build_parsed_instance_tree(c_ref, instances) {
            children.push(child);
        }
    }
    Some(ParsedInstance {
        class_name: flat.class_name.clone(),
        referent: Some(format!("RBX{}", flat.referent)),
        properties: flat.properties.clone(),
        children,
    })
}

/// Decompresses an LZ4 block payload of `uncompressed_len` bytes.
fn decompress_chunk(compressed: &[u8], uncompressed_len: usize) -> Result<Vec<u8>, String> {
    if compressed.len() >= 4 && compressed[0..4] == [0x28, 0xB5, 0x2F, 0xFD] {
        return Err(
            "Zstandard-compressed .rbxl chunk encountered; save with standard LZ4 or uncompressed chunks"
                .to_string(),
        );
    }
    decompress_lz4_block(compressed, uncompressed_len)
}

pub fn decompress_lz4_block(input: &[u8], output_len: usize) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(output_len);
    let mut i = 0usize;

    while i < input.len() {
        let token = input[i];
        i += 1;

        let mut lit_len = (token >> 4) as usize;
        if lit_len == 15 {
            while i < input.len() {
                let extra = input[i] as usize;
                i += 1;
                lit_len += extra;
                if extra != 255 {
                    break;
                }
            }
        }

        if i + lit_len > input.len() {
            return Err("Malformed LZ4 literal run in .rbxl chunk".to_string());
        }
        out.extend_from_slice(&input[i..i + lit_len]);
        i += lit_len;

        if i >= input.len() {
            break;
        }

        if i + 2 > input.len() {
            return Err("Malformed LZ4 match offset in .rbxl chunk".to_string());
        }
        let offset = u16::from_le_bytes([input[i], input[i + 1]]) as usize;
        i += 2;
        if offset == 0 || offset > out.len() {
            return Err(format!(
                "Invalid LZ4 match offset {} (out.len={})",
                offset,
                out.len()
            ));
        }

        let mut match_len = ((token & 0x0F) as usize) + 4;
        if (token & 0x0F) == 15 {
            while i < input.len() {
                let extra = input[i] as usize;
                i += 1;
                match_len += extra;
                if extra != 255 {
                    break;
                }
            }
        }

        let match_start = out.len() - offset;
        for m in 0..match_len {
            let b = out[match_start + m];
            out.push(b);
        }
    }

    Ok(out)
}

fn read_u32_le(buf: &[u8], cursor: &mut usize) -> Result<u32, String> {
    if *cursor + 4 > buf.len() {
        return Err("Unexpected EOF reading u32".to_string());
    }
    let v = u32::from_le_bytes([
        buf[*cursor],
        buf[*cursor + 1],
        buf[*cursor + 2],
        buf[*cursor + 3],
    ]);
    *cursor += 4;
    Ok(v)
}

fn read_u8(buf: &[u8], cursor: &mut usize) -> Result<u8, String> {
    if *cursor >= buf.len() {
        return Err("Unexpected EOF reading u8".to_string());
    }
    let v = buf[*cursor];
    *cursor += 1;
    Ok(v)
}

fn read_string(buf: &[u8], cursor: &mut usize) -> Result<String, String> {
    let len = read_u32_le(buf, cursor)? as usize;
    if *cursor + len > buf.len() {
        return Err("Unexpected EOF reading string".to_string());
    }
    let s = String::from_utf8_lossy(&buf[*cursor..*cursor + len]).into_owned();
    *cursor += len;
    Ok(s)
}

fn decode_zigzag_i32(u: u32) -> i32 {
    ((u >> 1) as i32) ^ (-((u & 1) as i32))
}

fn encode_zigzag_i32(v: i32) -> u32 {
    ((v << 1) ^ (v >> 31)) as u32
}

fn decode_zigzag_i64(u: u64) -> i64 {
    ((u >> 1) as i64) ^ (-((u & 1) as i64))
}

fn decode_roblox_f32(u: u32) -> f32 {
    let ieee = (u >> 1) | (u << 31);
    f32::from_bits(ieee)
}

fn encode_roblox_f32(f: f32) -> u32 {
    let ieee = f.to_bits();
    (ieee << 1) | (ieee >> 31)
}

fn read_interleaved_u32(buf: &[u8], cursor: &mut usize, count: usize) -> Result<Vec<u32>, String> {
    let total = count * 4;
    if *cursor + total > buf.len() {
        return Err("Unexpected EOF reading interleaved u32 array".to_string());
    }
    let slice = &buf[*cursor..*cursor + total];
    *cursor += total;
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        out.push(u32::from_be_bytes([
            slice[i],
            slice[count + i],
            slice[2 * count + i],
            slice[3 * count + i],
        ]));
    }
    Ok(out)
}

fn write_interleaved_u32(out: &mut Vec<u8>, values: &[u32]) {
    let n = values.len();
    for byte_idx in 0..4 {
        for &v in values {
            let be = v.to_be_bytes();
            let _ = n;
            out.push(be[byte_idx]);
        }
    }
}

fn read_interleaved_i32(buf: &[u8], cursor: &mut usize, count: usize) -> Result<Vec<i32>, String> {
    let raw = read_interleaved_u32(buf, cursor, count)?;
    Ok(raw.into_iter().map(decode_zigzag_i32).collect())
}

fn write_interleaved_i32(out: &mut Vec<u8>, values: &[i32]) {
    let encoded: Vec<u32> = values.iter().copied().map(encode_zigzag_i32).collect();
    write_interleaved_u32(out, &encoded);
}

fn read_interleaved_f32(buf: &[u8], cursor: &mut usize, count: usize) -> Result<Vec<f32>, String> {
    let raw = read_interleaved_u32(buf, cursor, count)?;
    Ok(raw.into_iter().map(decode_roblox_f32).collect())
}

fn write_interleaved_f32(out: &mut Vec<u8>, values: &[f32]) {
    let encoded: Vec<u32> = values.iter().copied().map(encode_roblox_f32).collect();
    write_interleaved_u32(out, &encoded);
}

fn read_referents(buf: &[u8], cursor: &mut usize, count: usize) -> Result<Vec<i32>, String> {
    let deltas = read_interleaved_i32(buf, cursor, count)?;
    let mut out = Vec::with_capacity(count);
    let mut acc = 0i32;
    for d in deltas {
        acc = acc.wrapping_add(d);
        out.push(acc);
    }
    Ok(out)
}

fn write_referents(out: &mut Vec<u8>, referents: &[i32]) {
    let mut deltas = Vec::with_capacity(referents.len());
    let mut prev = 0i32;
    for &r in referents {
        deltas.push(r.wrapping_sub(prev));
        prev = r;
    }
    write_interleaved_i32(out, &deltas);
}

fn parse_sstr_chunk(payload: &[u8]) -> Result<Vec<String>, String> {
    let mut cursor = 0usize;
    let _version = read_u32_le(payload, &mut cursor)?;
    let count = read_u32_le(payload, &mut cursor)? as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        if cursor + 16 > payload.len() {
            return Err("Unexpected EOF in SSTR MD5 hash".to_string());
        }
        cursor += 16;
        let s = read_string(payload, &mut cursor)?;
        out.push(s);
    }
    Ok(out)
}

fn parse_inst_chunk(payload: &[u8]) -> Result<BinaryClassRecord, String> {
    let mut cursor = 0usize;
    let class_id = read_u32_le(payload, &mut cursor)?;
    let class_name = read_string(payload, &mut cursor)?;
    let object_format = read_u8(payload, &mut cursor)?;
    let count = read_u32_le(payload, &mut cursor)? as usize;
    let referents = read_referents(payload, &mut cursor, count)?;

    Ok(BinaryClassRecord {
        class_id,
        class_name,
        is_service: object_format == 1,
        referents,
    })
}

fn parse_prnt_chunk(payload: &[u8]) -> Result<Vec<(i32, i32)>, String> {
    let mut cursor = 0usize;
    let _version = read_u8(payload, &mut cursor)?;
    let count = read_u32_le(payload, &mut cursor)? as usize;
    let children = read_referents(payload, &mut cursor, count)?;
    let parents = read_referents(payload, &mut cursor, count)?;
    Ok(children.into_iter().zip(parents).collect())
}

fn parse_prop_chunk(
    payload: &[u8],
    classes: &HashMap<u32, BinaryClassRecord>,
    shared_strings: &[String],
    instances: &mut HashMap<i32, FlatInstance>,
) -> Result<(), String> {
    let mut cursor = 0usize;
    let class_id = read_u32_le(payload, &mut cursor)?;
    let prop_name = read_string(payload, &mut cursor)?;
    if cursor >= payload.len() {
        return Ok(());
    }
    let type_id = read_u8(payload, &mut cursor)?;

    let Some(class_rec) = classes.get(&class_id) else {
        return Ok(());
    };
    let count = class_rec.referents.len();
    if count == 0 {
        return Ok(());
    }

    let values: Vec<Option<ParsedProperty>> = match type_id {
        0x01 => {
            // String / ProtectedString / Content
            let mut v = Vec::with_capacity(count);
            for _ in 0..count {
                let s = read_string(payload, &mut cursor)?;
                if prop_name == "Source" {
                    v.push(Some(ParsedProperty::ProtectedString(s)));
                } else {
                    v.push(Some(ParsedProperty::String(s)));
                }
            }
            v
        }
        0x02 => {
            // Bool
            let mut v = Vec::with_capacity(count);
            for _ in 0..count {
                let b = read_u8(payload, &mut cursor)? != 0;
                v.push(Some(ParsedProperty::Bool(b)));
            }
            v
        }
        0x03 => {
            // Int32
            let ints = read_interleaved_i32(payload, &mut cursor, count)?;
            ints.into_iter()
                .map(|i| Some(ParsedProperty::Int(i as i64)))
                .collect()
        }
        0x04 => {
            // Float32
            let floats = read_interleaved_f32(payload, &mut cursor, count)?;
            floats
                .into_iter()
                .map(|f| Some(ParsedProperty::Float(f as f64)))
                .collect()
        }
        0x05 => {
            // Float64
            let mut v = Vec::with_capacity(count);
            for _ in 0..count {
                if cursor + 8 > payload.len() {
                    return Err("Unexpected EOF reading Float64 property".to_string());
                }
                let mut bytes = [0u8; 8];
                bytes.copy_from_slice(&payload[cursor..cursor + 8]);
                cursor += 8;
                v.push(Some(ParsedProperty::Float(f64::from_le_bytes(bytes))));
            }
            v
        }
        0x06 => {
            // UDim
            let scales = read_interleaved_f32(payload, &mut cursor, count)?;
            let offsets = read_interleaved_i32(payload, &mut cursor, count)?;
            scales
                .into_iter()
                .zip(offsets)
                .map(|(scale, offset)| Some(ParsedProperty::UDim { scale, offset }))
                .collect()
        }
        0x07 => {
            // UDim2
            let xs = read_interleaved_f32(payload, &mut cursor, count)?;
            let ys = read_interleaved_f32(payload, &mut cursor, count)?;
            let xo = read_interleaved_i32(payload, &mut cursor, count)?;
            let yo = read_interleaved_i32(payload, &mut cursor, count)?;
            let mut v = Vec::with_capacity(count);
            for i in 0..count {
                v.push(Some(ParsedProperty::UDim2 {
                    xs: xs[i],
                    xo: xo[i],
                    ys: ys[i],
                    yo: yo[i],
                }));
            }
            v
        }
        0x0B => {
            // BrickColor
            let codes = read_interleaved_u32(payload, &mut cursor, count)?;
            codes
                .into_iter()
                .map(|c| Some(ParsedProperty::BrickColor(c as i32)))
                .collect()
        }
        0x0C => {
            // Color3 (3 interleaved f32 arrays)
            let rs = read_interleaved_f32(payload, &mut cursor, count)?;
            let gs = read_interleaved_f32(payload, &mut cursor, count)?;
            let bs = read_interleaved_f32(payload, &mut cursor, count)?;
            let mut v = Vec::with_capacity(count);
            for i in 0..count {
                v.push(Some(ParsedProperty::Color3(rs[i], gs[i], bs[i])));
            }
            v
        }
        0x0D => {
            // Vector2
            let xs = read_interleaved_f32(payload, &mut cursor, count)?;
            let ys = read_interleaved_f32(payload, &mut cursor, count)?;
            xs.into_iter()
                .zip(ys)
                .map(|(x, y)| Some(ParsedProperty::Vector2(x, y)))
                .collect()
        }
        0x0E => {
            // Vector3
            let xs = read_interleaved_f32(payload, &mut cursor, count)?;
            let ys = read_interleaved_f32(payload, &mut cursor, count)?;
            let zs = read_interleaved_f32(payload, &mut cursor, count)?;
            let mut v = Vec::with_capacity(count);
            for i in 0..count {
                v.push(Some(ParsedProperty::Vector3(xs[i], ys[i], zs[i])));
            }
            v
        }
        0x10 => {
            // CFrame (orientations followed by interleaved X, Y, Z)
            let mut rotations = Vec::with_capacity(count);
            for _ in 0..count {
                let orient_id = read_u8(payload, &mut cursor)?;
                if orient_id == 0 {
                    if cursor + 36 > payload.len() {
                        return Err("Unexpected EOF reading CFrame matrix".to_string());
                    }
                    let mut rot = [0.0f32; 9];
                    for r in &mut rot {
                        let mut b = [0u8; 4];
                        b.copy_from_slice(&payload[cursor..cursor + 4]);
                        cursor += 4;
                        *r = f32::from_le_bytes(b);
                    }
                    rotations.push(rot);
                } else {
                    rotations.push(cframe_orient_id_to_matrix(orient_id));
                }
            }
            let xs = read_interleaved_f32(payload, &mut cursor, count)?;
            let ys = read_interleaved_f32(payload, &mut cursor, count)?;
            let zs = read_interleaved_f32(payload, &mut cursor, count)?;
            let mut v = Vec::with_capacity(count);
            for i in 0..count {
                v.push(Some(ParsedProperty::CFrame {
                    position: (xs[i], ys[i], zs[i]),
                    rotation: rotations[i],
                }));
            }
            v
        }
        0x12 => {
            // Enum Token
            let tokens = read_interleaved_u32(payload, &mut cursor, count)?;
            tokens
                .into_iter()
                .map(|t| Some(ParsedProperty::Token(t as i32)))
                .collect()
        }
        0x13 => {
            // Referent
            let refs = read_referents(payload, &mut cursor, count)?;
            refs.into_iter()
                .map(|r| {
                    if r < 0 {
                        Some(ParsedProperty::Ref("null".to_string()))
                    } else {
                        Some(ParsedProperty::Ref(format!("RBX{}", r)))
                    }
                })
                .collect()
        }
        0x15 => {
            // NumberRange
            let mut v = Vec::with_capacity(count);
            for _ in 0..count {
                if cursor + 8 > payload.len() {
                    return Err("Unexpected EOF reading NumberRange".to_string());
                }
                let min = f32::from_le_bytes([
                    payload[cursor],
                    payload[cursor + 1],
                    payload[cursor + 2],
                    payload[cursor + 3],
                ]);
                let max = f32::from_le_bytes([
                    payload[cursor + 4],
                    payload[cursor + 5],
                    payload[cursor + 6],
                    payload[cursor + 7],
                ]);
                cursor += 8;
                v.push(Some(ParsedProperty::NumberRange(min, max)));
            }
            v
        }
        0x19 => {
            // PhysicalProperties
            let mut v = Vec::with_capacity(count);
            for _ in 0..count {
                let flag = read_u8(payload, &mut cursor)?;
                if (flag & 1) != 0 {
                    if cursor + 20 > payload.len() {
                        return Err("Unexpected EOF reading PhysicalProperties".to_string());
                    }
                    let read_f = |off: usize| -> f32 {
                        f32::from_le_bytes([
                            payload[off],
                            payload[off + 1],
                            payload[off + 2],
                            payload[off + 3],
                        ])
                    };
                    let density = read_f(cursor);
                    let friction = read_f(cursor + 4);
                    let elasticity = read_f(cursor + 8);
                    let friction_weight = read_f(cursor + 12);
                    let elasticity_weight = read_f(cursor + 16);
                    cursor += 20;
                    v.push(Some(ParsedProperty::PhysicalProperties {
                        custom: true,
                        density,
                        friction,
                        elasticity,
                        friction_weight,
                        elasticity_weight,
                    }));
                } else {
                    v.push(None);
                }
            }
            v
        }
        0x1A => {
            // Color3uint8 (N R bytes, N G bytes, N B bytes)
            if cursor + count * 3 > payload.len() {
                return Err("Unexpected EOF reading Color3uint8".to_string());
            }
            let rs = &payload[cursor..cursor + count];
            let gs = &payload[cursor + count..cursor + 2 * count];
            let bs = &payload[cursor + 2 * count..cursor + 3 * count];
            let mut v = Vec::with_capacity(count);
            for i in 0..count {
                v.push(Some(ParsedProperty::Color3(
                    (rs[i] as f32) / 255.0,
                    (gs[i] as f32) / 255.0,
                    (bs[i] as f32) / 255.0,
                )));
            }
            v
        }
        0x1B => {
            // Int64 (interleaved 8-byte big-endian zig-zag)
            let total = count * 8;
            if cursor + total > payload.len() {
                return Err("Unexpected EOF reading Int64".to_string());
            }
            let slice = &payload[cursor..cursor + total];
            let mut v = Vec::with_capacity(count);
            for i in 0..count {
                let raw = u64::from_be_bytes([
                    slice[i],
                    slice[count + i],
                    slice[2 * count + i],
                    slice[3 * count + i],
                    slice[4 * count + i],
                    slice[5 * count + i],
                    slice[6 * count + i],
                    slice[7 * count + i],
                ]);
                v.push(Some(ParsedProperty::Int(decode_zigzag_i64(raw))));
            }
            v
        }
        0x1C => {
            // SharedString
            let indices = read_interleaved_u32(payload, &mut cursor, count)?;
            indices
                .into_iter()
                .map(|idx| {
                    shared_strings
                        .get(idx as usize)
                        .cloned()
                        .map(ParsedProperty::String)
                })
                .collect()
        }
        _ => return Ok(()),
    };

    for (idx, &referent) in class_rec.referents.iter().enumerate() {
        if let Some(Some(prop_val)) = values.get(idx) {
            if let Some(inst) = instances.get_mut(&referent) {
                inst.properties.insert(prop_name.clone(), prop_val.clone());
            }
        }
    }

    Ok(())
}

fn cframe_orient_id_to_matrix(id: u8) -> [f32; 9] {
    let idx = id.saturating_sub(1);
    let r0_dir = (idx / 6) % 6;
    let r1_dir = idx % 6;
    let axis = |d: u8| -> [f32; 3] {
        match d {
            0 => [1.0, 0.0, 0.0],
            1 => [0.0, 1.0, 0.0],
            2 => [0.0, 0.0, 1.0],
            3 => [-1.0, 0.0, 0.0],
            4 => [0.0, -1.0, 0.0],
            _ => [0.0, 0.0, -1.0],
        }
    };
    let c0 = axis(r0_dir);
    let c1 = axis(r1_dir);
    let c2 = [
        c0[1] * c1[2] - c0[2] * c1[1],
        c0[2] * c1[0] - c0[0] * c1[2],
        c0[0] * c1[1] - c0[1] * c1[0],
    ];
    [
        c0[0], c1[0], c2[0], c0[1], c1[1], c2[1], c0[2], c1[2], c2[2],
    ]
}

// =============================================================================
// Binary .rbxl Serializer (`serialize_rbxl_bytes`)
// =============================================================================

struct SerializedNode {
    referent: i32,
    parent_ref: i32,
    class_name: String,
    is_service: bool,
    properties: HashMap<String, ParsedProperty>,
}

/// Serializes an `RbxlxDocument` into Roblox's native binary `.rbxl` format.
pub fn serialize_rbxl_bytes(doc: &RbxlxDocument) -> Vec<u8> {
    let mut nodes: Vec<SerializedNode> = Vec::new();
    let mut ref_string_to_id: HashMap<String, i32> = HashMap::new();
    let mut next_ref = 0i32;

    for item in &doc.items {
        collect_nodes_recursive(
            item,
            -1,
            true,
            &mut next_ref,
            &mut ref_string_to_id,
            &mut nodes,
        );
    }

    // Group instances by class_name in insertion order
    let mut class_order: Vec<String> = Vec::new();
    let mut class_groups: HashMap<String, Vec<usize>> = HashMap::new();
    for (idx, node) in nodes.iter().enumerate() {
        if !class_groups.contains_key(&node.class_name) {
            class_order.push(node.class_name.clone());
        }
        class_groups
            .entry(node.class_name.clone())
            .or_default()
            .push(idx);
    }

    let mut out = Vec::new();
    // 32-byte File Header
    out.extend_from_slice(RBXL_MAGIC_HEADER);
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&(class_order.len() as u32).to_le_bytes());
    out.extend_from_slice(&(nodes.len() as u32).to_le_bytes());
    out.extend_from_slice(&[0u8; 8]);

    // 1. Emit INST chunks for each class
    for (class_id, class_name) in class_order.iter().enumerate() {
        let indices = &class_groups[class_name];
        let is_service = indices.iter().all(|&i| nodes[i].is_service);
        let refs: Vec<i32> = indices.iter().map(|&i| nodes[i].referent).collect();

        let mut payload = Vec::new();
        payload.extend_from_slice(&(class_id as u32).to_le_bytes());
        write_string(&mut payload, class_name);
        payload.push(if is_service { 1 } else { 0 });
        payload.extend_from_slice(&(refs.len() as u32).to_le_bytes());
        write_referents(&mut payload, &refs);
        if is_service {
            payload.extend(std::iter::repeat(1u8).take(refs.len()));
        }
        write_uncompressed_chunk(&mut out, b"INST", &payload);
    }

    // 2. Emit PROP chunks for each class and property
    for (class_id, class_name) in class_order.iter().enumerate() {
        let indices = &class_groups[class_name];
        let mut prop_names: Vec<String> = Vec::new();
        for &i in indices {
            for k in nodes[i].properties.keys() {
                if !prop_names.contains(k) {
                    prop_names.push(k.clone());
                }
            }
        }
        prop_names.sort();

        for prop_name in prop_names {
            let Some(sample_prop) = indices
                .iter()
                .find_map(|&i| nodes[i].properties.get(&prop_name))
            else {
                continue;
            };
            if let Some(payload) = encode_prop_chunk(
                class_id as u32,
                &prop_name,
                sample_prop,
                indices,
                &nodes,
                &ref_string_to_id,
            ) {
                write_uncompressed_chunk(&mut out, b"PROP", &payload);
            }
        }
    }

    // 3. Emit PRNT chunk
    {
        let mut payload = Vec::new();
        payload.push(0u8);
        payload.extend_from_slice(&(nodes.len() as u32).to_le_bytes());
        let child_refs: Vec<i32> = nodes.iter().map(|n| n.referent).collect();
        let parent_refs: Vec<i32> = nodes.iter().map(|n| n.parent_ref).collect();
        write_referents(&mut payload, &child_refs);
        write_referents(&mut payload, &parent_refs);
        write_uncompressed_chunk(&mut out, b"PRNT", &payload);
    }

    // 4. Emit END\0 chunk
    write_uncompressed_chunk(&mut out, b"END\0", b"</roblox>");

    out
}

fn collect_nodes_recursive(
    item: &ParsedInstance,
    parent_ref: i32,
    is_top_level: bool,
    next_ref: &mut i32,
    ref_map: &mut HashMap<String, i32>,
    out_nodes: &mut Vec<SerializedNode>,
) {
    let my_ref = *next_ref;
    *next_ref += 1;
    if let Some(ref r_str) = item.referent {
        ref_map.insert(r_str.clone(), my_ref);
    }
    out_nodes.push(SerializedNode {
        referent: my_ref,
        parent_ref,
        class_name: item.class_name.clone(),
        is_service: is_top_level,
        properties: item.properties.clone(),
    });
    for child in &item.children {
        collect_nodes_recursive(child, my_ref, false, next_ref, ref_map, out_nodes);
    }
}

fn write_string(out: &mut Vec<u8>, s: &str) {
    let bytes = s.as_bytes();
    out.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(bytes);
}

fn write_uncompressed_chunk(out: &mut Vec<u8>, name: &[u8; 4], payload: &[u8]) {
    out.extend_from_slice(name);
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(payload);
}

fn encode_prop_chunk(
    class_id: u32,
    prop_name: &str,
    sample: &ParsedProperty,
    indices: &[usize],
    nodes: &[SerializedNode],
    ref_map: &HashMap<String, i32>,
) -> Option<Vec<u8>> {
    let mut payload = Vec::new();
    payload.extend_from_slice(&class_id.to_le_bytes());
    write_string(&mut payload, prop_name);

    match sample {
        ParsedProperty::String(_) | ParsedProperty::ProtectedString(_) => {
            payload.push(0x01);
            for &i in indices {
                let s = match nodes[i].properties.get(prop_name) {
                    Some(ParsedProperty::String(s) | ParsedProperty::ProtectedString(s)) => {
                        s.as_str()
                    }
                    _ => "",
                };
                write_string(&mut payload, s);
            }
        }
        ParsedProperty::Bool(_) => {
            payload.push(0x02);
            for &i in indices {
                let b = match nodes[i].properties.get(prop_name) {
                    Some(ParsedProperty::Bool(v)) => *v,
                    _ => false,
                };
                payload.push(if b { 1 } else { 0 });
            }
        }
        ParsedProperty::Int(_) => {
            payload.push(0x03);
            let vals: Vec<i32> = indices
                .iter()
                .map(|&i| match nodes[i].properties.get(prop_name) {
                    Some(ParsedProperty::Int(v)) => *v as i32,
                    _ => 0,
                })
                .collect();
            write_interleaved_i32(&mut payload, &vals);
        }
        ParsedProperty::Float(_) => {
            payload.push(0x04);
            let vals: Vec<f32> = indices
                .iter()
                .map(|&i| match nodes[i].properties.get(prop_name) {
                    Some(ParsedProperty::Float(v)) => *v as f32,
                    _ => 0.0,
                })
                .collect();
            write_interleaved_f32(&mut payload, &vals);
        }
        ParsedProperty::UDim { .. } => {
            payload.push(0x06);
            let mut scales = Vec::with_capacity(indices.len());
            let mut offsets = Vec::with_capacity(indices.len());
            for &i in indices {
                match nodes[i].properties.get(prop_name) {
                    Some(ParsedProperty::UDim { scale, offset }) => {
                        scales.push(*scale);
                        offsets.push(*offset);
                    }
                    _ => {
                        scales.push(0.0);
                        offsets.push(0);
                    }
                }
            }
            write_interleaved_f32(&mut payload, &scales);
            write_interleaved_i32(&mut payload, &offsets);
        }
        ParsedProperty::UDim2 { .. } => {
            payload.push(0x07);
            let mut xs = Vec::with_capacity(indices.len());
            let mut ys = Vec::with_capacity(indices.len());
            let mut xo = Vec::with_capacity(indices.len());
            let mut yo = Vec::with_capacity(indices.len());
            for &i in indices {
                match nodes[i].properties.get(prop_name) {
                    Some(ParsedProperty::UDim2 {
                        xs: x_s,
                        xo: x_o,
                        ys: y_s,
                        yo: y_o,
                    }) => {
                        xs.push(*x_s);
                        ys.push(*y_s);
                        xo.push(*x_o);
                        yo.push(*y_o);
                    }
                    _ => {
                        xs.push(0.0);
                        ys.push(0.0);
                        xo.push(0);
                        yo.push(0);
                    }
                }
            }
            write_interleaved_f32(&mut payload, &xs);
            write_interleaved_f32(&mut payload, &ys);
            write_interleaved_i32(&mut payload, &xo);
            write_interleaved_i32(&mut payload, &yo);
        }
        ParsedProperty::BrickColor(_) => {
            payload.push(0x0B);
            let vals: Vec<u32> = indices
                .iter()
                .map(|&i| match nodes[i].properties.get(prop_name) {
                    Some(ParsedProperty::BrickColor(c)) => *c as u32,
                    _ => 194,
                })
                .collect();
            write_interleaved_u32(&mut payload, &vals);
        }
        ParsedProperty::Color3(_, _, _) => {
            payload.push(0x0C);
            let mut rs = Vec::with_capacity(indices.len());
            let mut gs = Vec::with_capacity(indices.len());
            let mut bs = Vec::with_capacity(indices.len());
            for &i in indices {
                match nodes[i].properties.get(prop_name) {
                    Some(ParsedProperty::Color3(r, g, b)) => {
                        rs.push(*r);
                        gs.push(*g);
                        bs.push(*b);
                    }
                    _ => {
                        rs.push(1.0);
                        gs.push(1.0);
                        bs.push(1.0);
                    }
                }
            }
            write_interleaved_f32(&mut payload, &rs);
            write_interleaved_f32(&mut payload, &gs);
            write_interleaved_f32(&mut payload, &bs);
        }
        ParsedProperty::Vector2(_, _) => {
            payload.push(0x0D);
            let mut xs = Vec::with_capacity(indices.len());
            let mut ys = Vec::with_capacity(indices.len());
            for &i in indices {
                match nodes[i].properties.get(prop_name) {
                    Some(ParsedProperty::Vector2(x, y)) => {
                        xs.push(*x);
                        ys.push(*y);
                    }
                    _ => {
                        xs.push(0.0);
                        ys.push(0.0);
                    }
                }
            }
            write_interleaved_f32(&mut payload, &xs);
            write_interleaved_f32(&mut payload, &ys);
        }
        ParsedProperty::Vector3(_, _, _) => {
            payload.push(0x0E);
            let mut xs = Vec::with_capacity(indices.len());
            let mut ys = Vec::with_capacity(indices.len());
            let mut zs = Vec::with_capacity(indices.len());
            for &i in indices {
                match nodes[i].properties.get(prop_name) {
                    Some(ParsedProperty::Vector3(x, y, z)) => {
                        xs.push(*x);
                        ys.push(*y);
                        zs.push(*z);
                    }
                    _ => {
                        xs.push(0.0);
                        ys.push(0.0);
                        zs.push(0.0);
                    }
                }
            }
            write_interleaved_f32(&mut payload, &xs);
            write_interleaved_f32(&mut payload, &ys);
            write_interleaved_f32(&mut payload, &zs);
        }
        ParsedProperty::CFrame { .. } => {
            payload.push(0x10);
            let mut xs = Vec::with_capacity(indices.len());
            let mut ys = Vec::with_capacity(indices.len());
            let mut zs = Vec::with_capacity(indices.len());
            for &i in indices {
                match nodes[i].properties.get(prop_name) {
                    Some(ParsedProperty::CFrame { position, rotation }) => {
                        payload.push(0u8); // full 9-float matrix
                        for &r in rotation {
                            payload.extend_from_slice(&r.to_le_bytes());
                        }
                        xs.push(position.0);
                        ys.push(position.1);
                        zs.push(position.2);
                    }
                    _ => {
                        payload.push(0u8);
                        let ident = [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
                        for r in ident {
                            payload.extend_from_slice(&r.to_le_bytes());
                        }
                        xs.push(0.0);
                        ys.push(0.0);
                        zs.push(0.0);
                    }
                }
            }
            write_interleaved_f32(&mut payload, &xs);
            write_interleaved_f32(&mut payload, &ys);
            write_interleaved_f32(&mut payload, &zs);
        }
        ParsedProperty::Token(_) => {
            payload.push(0x12);
            let vals: Vec<u32> = indices
                .iter()
                .map(|&i| match nodes[i].properties.get(prop_name) {
                    Some(ParsedProperty::Token(t)) => *t as u32,
                    _ => 0,
                })
                .collect();
            write_interleaved_u32(&mut payload, &vals);
        }
        ParsedProperty::Ref(_) => {
            payload.push(0x13);
            let refs: Vec<i32> = indices
                .iter()
                .map(|&i| match nodes[i].properties.get(prop_name) {
                    Some(ParsedProperty::Ref(s)) => ref_map.get(s).copied().unwrap_or(-1),
                    _ => -1,
                })
                .collect();
            write_referents(&mut payload, &refs);
        }
        ParsedProperty::NumberRange(_, _) | ParsedProperty::PhysicalProperties { .. } => {
            return None;
        }
    }

    Some(payload)
}
