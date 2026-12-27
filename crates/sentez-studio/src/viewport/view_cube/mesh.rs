use super::Vec3;

#[derive(Clone, Copy)]
pub(super) struct Vertex {
    pub position: Vec3,
    pub normal: Vec3,
}

fn word(bytes: &[u8], offset: usize) -> Option<usize> {
    Some(u32::from_le_bytes(bytes.get(offset..offset + 4)?.try_into().ok()?) as usize)
}

fn vertex(position: Vec3, normal: Vec3) -> Option<Vertex> {
    (position.is_finite() && normal.is_finite()).then_some(Vertex { position, normal })
}

fn ascii(data: &[u8], scale: f32) -> Option<Vec<[Vertex; 3]>> {
    let (count, values) = std::str::from_utf8(data).ok()?.split_once('\n')?;
    let mut groups = values.split('[').skip(1);
    let mut vector = || {
        let mut numbers = groups
            .next()?
            .split_once(']')?
            .0
            .split(',')
            .map(|x| x.trim().parse::<f32>().ok());
        Some(Vec3::new(
            numbers.next()??,
            numbers.next()??,
            numbers.next()??,
        ))
    };
    let mut next = || {
        let v = vertex(vector()? * scale, vector()?)?;
        vector()?;
        Some(v)
    };
    let mut triangles = Vec::new();
    for _ in 0..count.trim().parse::<usize>().ok()? {
        triangles.push([next()?, next()?, next()?]);
    }
    Some(triangles)
}

pub(super) fn parse(bytes: &[u8]) -> Option<Vec<[Vertex; 3]>> {
    let line = bytes.iter().position(|&b| b == b'\n')?;
    let version = std::str::from_utf8(&bytes[..line])
        .ok()?
        .trim()
        .strip_prefix("version ")?;
    let data = bytes.get(line + 1..)?;
    if matches!(version, "1.00" | "1.01") {
        return ascii(data, if version == "1.00" { 0.5 } else { 1.0 });
    }
    let short = |i: usize| Some(u16::from_le_bytes(data.get(i..i + 2)?.try_into().ok()?) as usize);
    let header = short(0)?;
    let (stride, face, counts, lods, lod_stride) = match version {
        "2.00" if header >= 12 => (
            usize::from(*data.get(2)?),
            usize::from(*data.get(3)?),
            4,
            0,
            0,
        ),
        "3.00" | "3.01" if header >= 16 => (
            usize::from(*data.get(2)?),
            usize::from(*data.get(3)?),
            8,
            short(6)?,
            short(4)?,
        ),
        "4.00" | "4.01" | "5.00"
            if header >= (if version == "5.00" { 32 } else { 24 }) && short(14)? == 0 =>
        {
            (40, 12, 4, short(12)?, 4)
        }
        _ => return None,
    };
    if stride < 24 || face < 12 {
        return None;
    }
    let vertices = word(data, counts)?;
    let total = word(data, counts + 4)?;
    let start = header.checked_add(vertices.checked_mul(stride)?)?;
    let end = start.checked_add(total.checked_mul(face)?)?;
    let records = data.get(header..start)?;
    let indices = data.get(start..end)?;
    let mut limit = total;
    if lods > 1 {
        if lod_stride < 4 {
            return None;
        }
        let levels = data.get(end..)?.get(..lods.checked_mul(lod_stride)?)?;
        if word(levels, 0)? == 0 {
            limit = word(levels, lod_stride)?;
        }
        if limit > total {
            return None;
        }
    }
    let mut result = Vec::new();
    for row in indices.chunks_exact(face).take(limit) {
        let read = |slot| {
            let index = word(row, slot)?;
            if index >= vertices {
                return None;
            }
            let offset = stride * index;
            let f = |i| Some(f32::from_bits(word(records, offset + i)? as u32));
            vertex(
                Vec3::new(f(0)?, f(4)?, f(8)?),
                Vec3::new(f(12)?, f(16)?, f(20)?),
            )
        };
        result.push([read(0)?, read(4)?, read(8)?]);
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_triangle_checks_every_index_and_record_boundary() {
        let mut bytes = b"version 2.00\n".to_vec();
        bytes.extend([12, 0, 24, 12, 3, 0, 0, 0, 1, 0, 0, 0]);
        for p in [Vec3::ZERO, Vec3::X, Vec3::Y] {
            for n in p.to_array().into_iter().chain(Vec3::Z.to_array()) {
                bytes.extend(n.to_le_bytes());
            }
        }
        for index in [0u32, 1, 2] {
            bytes.extend(index.to_le_bytes());
        }
        let triangle = parse(&bytes).unwrap()[0];
        assert_eq!(triangle[1].position, Vec3::X);
        assert_eq!(triangle[2].normal, Vec3::Z);
        for end in 0..bytes.len() {
            assert!(parse(&bytes[..end]).is_none());
        }
        bytes.pop();
        bytes.push(1);
        assert!(parse(&bytes).is_none());
    }
}
