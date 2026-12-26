//! The Sentez mark and application icon, embedded from the files named in `data/brand/brand.toml`.
//!
//! Every icon image is an uncompressed 32-bit bitmap of a fixed length, so a game's own icon
//! can overwrite the default one inside a built player without rewriting the executable.

use std::hint::black_box;
use std::ops::Range;

use image::imageops::FilterType;

include!(concat!(env!("OUT_DIR"), "/brand.rs"));

const DIB_HEADER: usize = 40;

/// Straight RGBA pixels of a square or rectangular image.
pub struct Pixels {
    pub rgba: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

/// The mark for a dark or light background.
pub fn logo(dark_background: bool) -> Option<Pixels> {
    decode(if dark_background {
        LOGO_ON_DARK
    } else {
        LOGO_ON_LIGHT
    })
    .ok()
}

fn decode(bytes: &[u8]) -> Result<Pixels, String> {
    let image = image::load_from_memory(bytes)
        .map_err(|e| format!("unreadable icon image: {e}"))?
        .into_rgba8();
    let (width, height) = image.dimensions();
    Ok(Pixels {
        rgba: image.into_raw(),
        width,
        height,
    })
}

/// `(edge length, byte range)` of every bitmap in an ICO file made by `tools/gen_icons.mjs`.
pub fn icon_entries(ico: &[u8]) -> Vec<(u32, Range<usize>)> {
    let count = ico
        .get(4..6)
        .map_or(0, |b| u16::from_le_bytes([b[0], b[1]]));
    (0..usize::from(count))
        .filter_map(|i| {
            let entry = ico.get(6 + 16 * i..22 + 16 * i)?;
            let word = |at: usize| {
                u32::from_le_bytes([entry[at], entry[at + 1], entry[at + 2], entry[at + 3]])
                    as usize
            };
            let size = if entry[0] == 0 {
                256
            } else {
                u32::from(entry[0])
            };
            let range = word(12)..word(12) + word(8);
            (range.end <= ico.len()).then_some((size, range))
        })
        .collect()
}

/// The window and taskbar icon of this executable: the largest embedded bitmap.
pub fn window_icon() -> Option<Pixels> {
    // Read the bytes at run time: `sentez build` may have replaced them in the file.
    let ico = black_box(APP_ICO);
    let (size, range) = icon_entries(ico)
        .into_iter()
        .max_by_key(|(size, _)| *size)?;
    let edge = size as usize;
    let bits = ico
        .get(range)?
        .get(DIB_HEADER..DIB_HEADER + edge * edge * 4)?;
    let rgba = bits
        .chunks_exact(edge * 4)
        .rev()
        .flat_map(|row| row.as_chunks::<4>().0)
        .flat_map(|p| [p[2], p[1], p[0], p[3]])
        .collect();
    Some(Pixels {
        rgba,
        width: size,
        height: size,
    })
}

/// A bitmap of `size` with the same layout and length as the default one.
fn bitmap(source: &Pixels, size: u32, template: &[u8]) -> Result<Vec<u8>, String> {
    let image = image::RgbaImage::from_raw(source.width, source.height, source.rgba.clone())
        .ok_or("unreadable icon image")?;
    let scale = size as f32 / source.width.max(source.height).max(1) as f32;
    let fit = |v: u32| ((v as f32 * scale).round() as u32).clamp(1, size);
    let (w, h) = (fit(source.width), fit(source.height));
    let small = image::imageops::resize(&image, w, h, FilterType::Lanczos3);
    let mut out = template.to_vec();
    let pixels = DIB_HEADER..DIB_HEADER + (size * size * 4) as usize;
    out.get_mut(pixels.clone())
        .ok_or("unexpected icon layout")?
        .fill(0);
    for (x, y, p) in small.enumerate_pixels() {
        let (x, y) = (x + (size - w) / 2, y + (size - h) / 2);
        let at = DIB_HEADER + (((size - 1 - y) * size + x) * 4) as usize;
        out[at..at + 4].copy_from_slice(&[p[2], p[1], p[0], p[3]]);
    }
    Ok(out)
}

/// Overwrites every copy of the default icon in `exe` with `image` (PNG or JPEG).
pub fn replace_icon(exe: &mut [u8], image: &[u8]) -> Result<(), String> {
    let source = decode(image)?;
    let mut replaced = 0;
    for (size, range) in icon_entries(APP_ICO) {
        let old = &APP_ICO[range];
        let new = bitmap(&source, size, old)?;
        let mut at = 0;
        while let Some(found) = find(&exe[at..], old) {
            let start = at + found;
            exe[start..start + old.len()].copy_from_slice(&new);
            at = start + old.len();
            replaced += 1;
        }
    }
    if replaced == 0 {
        return Err("the player executable has no replaceable Sentez icon".into());
    }
    Ok(())
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    let first = *needle.first()?;
    let last = haystack.len().checked_sub(needle.len())?;
    (0..=last).find(|&i| haystack[i] == first && haystack[i..i + needle.len()] == *needle)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid_png(color: [u8; 4]) -> Vec<u8> {
        let image = image::RgbaImage::from_pixel(8, 8, image::Rgba(color));
        let mut out = std::io::Cursor::new(Vec::new());
        image.write_to(&mut out, image::ImageFormat::Png).unwrap();
        out.into_inner()
    }

    #[test]
    fn embedded_assets_decode() {
        let icon = window_icon().unwrap();
        assert_eq!((icon.width, icon.height), (256, 256));
        assert_eq!(icon.rgba.len(), 256 * 256 * 4);
        for dark in [true, false] {
            assert!(logo(dark).unwrap().rgba.chunks(4).any(|p| p[3] > 0));
        }
    }

    #[test]
    fn a_user_icon_replaces_every_copy_in_place() {
        let mut exe = b"head".to_vec();
        exe.extend_from_slice(APP_ICO);
        exe.extend_from_slice(APP_ICO);
        let len = exe.len();
        replace_icon(&mut exe, &solid_png([10, 20, 30, 255])).unwrap();
        assert_eq!(exe.len(), len);
        for start in [4, 4 + APP_ICO.len()] {
            for (_, range) in icon_entries(APP_ICO) {
                let pixel = start + range.start + DIB_HEADER;
                assert_eq!(&exe[pixel..pixel + 4], &[30, 20, 10, 255]);
            }
        }
        assert!(replace_icon(&mut [0; 16], &solid_png([0; 4])).is_err());
        assert!(replace_icon(&mut exe, b"not an image").is_err());
    }
}
