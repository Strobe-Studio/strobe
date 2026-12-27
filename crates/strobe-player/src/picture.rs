//! Pictures made of pixels, kept as PNG files.
use std::io::Cursor;

/// The most pixels on a side. Graphics cards take no more.
const LARGEST: u32 = 8192;

/// A PNG, ready for the graphics card.
#[derive(Clone, Debug)]
pub struct Picture {
    pub size: [u32; 2],
    /// Colours multiplied by their alpha: the whole picture, then halves of it down to one pixel.
    pub levels: Vec<Vec<u8>>,
}

impl Picture {
    pub fn parse(bytes: &[u8]) -> Result<Picture, String> {
        let why = |e: png::DecodingError| format!("The picture could not be read: {e}");
        let mut d = png::Decoder::new(Cursor::new(bytes));
        d.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
        let mut r = d.read_info().map_err(why)?;
        let (w, h) = r.info().size();
        if w.max(h) > LARGEST { return Err(format!("The picture is {w} by {h} pixels, and {LARGEST} on a side is the most. Make it smaller.")) }
        let mut raw = vec![0; r.output_buffer_size().ok_or("The picture is too large to read.")?];
        let kind = r.next_frame(&mut raw).map_err(why)?.color_type;
        let mut whole = match kind {
            png::ColorType::Rgba => raw,
            png::ColorType::Rgb => raw.chunks_exact(3).flat_map(|c| [c[0], c[1], c[2], 255]).collect(),
            png::ColorType::GrayscaleAlpha => raw.chunks_exact(2).flat_map(|c| [c[0], c[0], c[0], c[1]]).collect(),
            png::ColorType::Grayscale => raw.iter().flat_map(|c| [*c, *c, *c, 255]).collect(),
            png::ColorType::Indexed => return Err("The picture could not be read: its colours are in a form Strobe does not know.".into()),
        };
        for c in whole.chunks_exact_mut(4) { for i in 0..3 { c[i] = ((c[i] as u32 * c[3] as u32 + 127) / 255) as u8; } }
        let (mut levels, mut size) = (vec![whole], [w as usize, h as usize]);
        while size != [1, 1] {
            let next = half(&levels[levels.len() - 1], size);
            levels.push(next);
            size = size.map(|n| (n / 2).max(1));
        }
        Ok(Picture { size: [w, h], levels })
    }

    /// Whether it can be seen at a point, given as parts of its width and height.
    pub fn hit(&self, at: [f32; 2]) -> bool {
        if !at.iter().all(|n| (0.0..1.0).contains(n)) { return false }
        let [x, y] = std::array::from_fn(|i| (at[i] * self.size[i] as f32) as usize);
        self.levels[0].get((y * self.size[0] as usize + x) * 4 + 3).is_some_and(|a| *a as f32 > 25.5)
    }
}

/// Half as wide and high, each pixel the average of 2 by 2. A single row or column repeats.
fn half(from: &[u8], [w, h]: [usize; 2]) -> Vec<u8> {
    let mut out = Vec::with_capacity((w / 2).max(1) * (h / 2).max(1) * 4);
    for y in 0..(h / 2).max(1) {
        for x in 0..(w / 2).max(1) {
            let (x, y) = ([x * 2, (x * 2 + 1).min(w - 1)], [y * 2, (y * 2 + 1).min(h - 1)]);
            for i in 0..4 {
                let sum: u32 = y.iter().flat_map(|y| x.map(|x| from[(y * w + x) * 4 + i] as u32)).sum();
                out.push(((sum + 2) / 4) as u8);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(w: u32, h: u32, kind: png::ColorType, pixels: &[u8]) -> Vec<u8> {
        let mut out = vec![];
        let mut e = png::Encoder::new(&mut out, w, h);
        e.set_color(kind);
        e.write_header().unwrap().write_image_data(pixels).unwrap();
        out
    }

    #[test]
    fn a_png_becomes_levels_multiplied_by_alpha() {
        let clear = [0, 0, 0, 0];
        let p = Picture::parse(&file(3, 2, png::ColorType::Rgba, &[[255, 0, 0, 255], [200, 100, 0, 128], clear, [0, 0, 255, 255], clear, [9, 9, 9, 255]].concat())).unwrap();
        assert_eq!((p.size, p.levels.iter().map(Vec::len).collect::<Vec<_>>()), ([3, 2], vec![3 * 2 * 4, 4]));
        assert_eq!(p.levels[0][..12], [255, 0, 0, 255, 100, 50, 0, 128, 0, 0, 0, 0]);
        assert_eq!(p.levels[1], [89, 13, 64, 160]);
        assert!(p.hit([0.1, 0.1]) && p.hit([0.99, 0.99]) && !p.hit([0.9, 0.1]) && !p.hit([-0.1, 0.1]) && !p.hit([0.1, 1.0]));
    }

    #[test]
    fn other_colours_become_rgba() {
        use png::ColorType::*;
        for (kind, raw, want) in [(Grayscale, &[7][..], [7, 7, 7, 255]), (GrayscaleAlpha, &[255, 51], [51; 4]), (Rgb, &[1, 2, 3], [1, 2, 3, 255])] {
            assert_eq!(Picture::parse(&file(1, 1, kind, raw)).unwrap().levels, [want], "{kind:?}");
        }
        let mut out = vec![];
        let mut e = png::Encoder::new(&mut out, 1, 1);
        e.set_color(Indexed);
        e.set_palette(vec![4, 5, 6]);
        e.write_header().unwrap().write_image_data(&[0]).unwrap();
        assert_eq!(Picture::parse(&out).unwrap().levels, [[4, 5, 6, 255]]);
    }

    #[test]
    fn mistakes_are_explained() {
        let whole = file(2, 2, png::ColorType::Grayscale, &[0; 4]);
        for broken in [&b"not a picture"[..], &[], &whole[..whole.len() / 2]] {
            let e = Picture::parse(broken).unwrap_err();
            assert!(e.starts_with("The picture could not be read: "), "{e}");
        }
        let e = Picture::parse(&file(8193, 1, png::ColorType::Grayscale, &[0; 8193])).unwrap_err();
        assert!(e.contains("8192"), "{e}");
    }
}
