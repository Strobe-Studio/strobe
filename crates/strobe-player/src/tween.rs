//! In-betweens: what a layer shows on any frame.
use crate::format::{Ease, Kind, Layer, Shape, color, hex};

const SAMPLES: usize = 96;
const PLAIN: [f32; 6] = [1.0, 1.0, 1.0, 0.0, 0.0, 0.0];

impl Ease {
    pub fn at(self, t: f32) -> f32 {
        match self { Ease::Linear => t, Ease::In => t * t, Ease::Out => t * (2.0 - t), Ease::Smooth => t * t * (3.0 - 2.0 * t) }
    }
}

/// The shapes on a frame, back to front.
pub fn shapes_at(layer: &Layer, frame: u32) -> Vec<Shape> {
    let Some(i) = layer.key_index(frame) else { return vec![] };
    let a = &layer.keys[i];
    let (Some(ease), Some(b)) = (a.tween, layer.keys.get(i + 1)) else { return a.shapes.clone() };
    let t = ease.at((frame - a.at) as f32 / (b.at - a.at) as f32);
    if t <= 0.0 { return a.shapes.clone() }
    // The same id is the same thing. What is left pairs up in order, so a new
    // drawing on the end frame grows out of the one on the start frame.
    let mut left = b.shapes.iter().filter(|s| !a.shapes.iter().any(|o| o.id == s.id));
    let mut out: Vec<Shape> = a.shapes.iter().map(|s| match b.shapes.iter().find(|o| o.id == s.id).or_else(|| left.next()) {
        Some(o) => between(s, o, t),
        None => { let mut s = s.clone(); s.opacity *= 1.0 - t; s }
    }).collect();
    out.extend(left.map(|s| { let mut s = s.clone(); s.opacity *= t; s }));
    out
}

fn mix(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }

fn mix_color(a: &Option<String>, b: &Option<String>, t: f32) -> Option<String> {
    let read = |c: &Option<String>| c.as_deref().and_then(color);
    let (a, b) = match (read(a), read(b)) {
        (None, None) => return None,
        (Some(a), None) => (a, [a[0], a[1], a[2], 0.0]),
        (None, Some(b)) => ([b[0], b[1], b[2], 0.0], b),
        (Some(a), Some(b)) => (a, b),
    };
    Some(hex(std::array::from_fn(|i| mix(a[i], b[i], t))))
}

/// The shape part of the way from a to b.
pub fn between(a: &Shape, b: &Shape, t: f32) -> Shape {
    if a.kind == Kind::Art || b.kind == Kind::Art {
        // Different drawings, or one that turns round, change on the last frame.
        if a.kind != b.kind || a.src != b.src || a.to != b.to || a.flip != b.flip { return a.clone() }
    }
    let same = a.kind == b.kind && a.points.len() == b.points.len() && a.closed == b.closed && a.smooth == b.smooth;
    let mut s = if same {
        let mut s = a.clone();
        (s.x, s.y, s.w, s.h, s.rot) = (mix(a.x, b.x, t), mix(a.y, b.y, t), mix(a.w, b.w, t), mix(a.h, b.h, t), mix(a.rot, b.rot, t));
        (s.mix, s.skew, s.tinted) = (mix(a.mix, b.mix, t), mix(a.skew, b.skew, t), mix(a.tinted, b.tinted, t));
        for (p, q) in s.points.iter_mut().zip(&b.points) { *p = [mix(p[0], q[0], t), mix(p[1], q[1], t)]; }
        s
    } else { Shape { blend: a.blend, ..morph(a, b, t) } };
    s.fill = mix_color(&a.fill, &b.fill, t);
    s.stroke = mix_color(&a.stroke, &b.stroke, t);
    s.tint = if a.tint.is_none() || a.tinted == 0.0 { b.tint.clone() } else if b.tint.is_none() || b.tinted == 0.0 { a.tint.clone() } else { mix_color(&a.tint, &b.tint, t) };
    if a.tone.is_some() || b.tone.is_some() {
        let (p, q) = (a.tone.unwrap_or(PLAIN), b.tone.unwrap_or(PLAIN));
        s.tone = Some(std::array::from_fn(|i| mix(p[i], q[i], t)));
    }
    s.width = mix(a.width, b.width, t);
    s.opacity = mix(a.opacity, b.opacity, t);
    s
}

/// Turns one outline into another by walking both with the same number of points.
fn morph(a: &Shape, b: &Shape, t: f32) -> Shape {
    let ((pa, ca), (pb, cb)) = (a.outline(), b.outline());
    if pa.len() < 2 || pb.len() < 2 { return if t < 0.5 { a.clone() } else { b.clone() } }
    let (pa, mut pb) = (resample(&pa, ca, SAMPLES), resample(&pb, cb, SAMPLES));
    if ca && cb && (area(&pa) < 0.0) != (area(&pb) < 0.0) { pb.reverse(); }
    let (ma, mb) = (middle(&pa), middle(&pb));
    let apart = |shift: usize, back: bool| -> f32 {
        pa.iter().enumerate().map(|(i, p)| {
            let q = pb[if back { SAMPLES - 1 - i } else { (i + shift) % SAMPLES }];
            (p[0] - ma[0] - q[0] + mb[0]).powi(2) + (p[1] - ma[1] - q[1] + mb[1]).powi(2)
        }).sum()
    };
    // Start both outlines at matching places, so the shape does not twist on the way.
    if ca && cb {
        let best = (0..SAMPLES).min_by(|x, y| apart(*x, false).total_cmp(&apart(*y, false))).unwrap_or(0);
        pb.rotate_left(best);
    } else if apart(0, true) < apart(0, false) { pb.reverse(); }
    let points: Vec<[f32; 2]> = pa.iter().zip(&pb).map(|(p, q)| [mix(p[0], q[0], t), mix(p[1], q[1], t)]).collect();
    let mut s = Shape::from_points(a.id.clone(), &points, ca || cb);
    s.kind = Kind::Path;
    s
}

fn area(p: &[[f32; 2]]) -> f32 { (0..p.len()).map(|i| { let (a, b) = (p[i], p[(i + 1) % p.len()]); a[0] * b[1] - b[0] * a[1] }).sum::<f32>() / 2.0 }
fn middle(p: &[[f32; 2]]) -> [f32; 2] { let n = p.len() as f32; [p.iter().map(|p| p[0]).sum::<f32>() / n, p.iter().map(|p| p[1]).sum::<f32>() / n] }

/// n points evenly spaced along a line.
fn resample(p: &[[f32; 2]], closed: bool, n: usize) -> Vec<[f32; 2]> {
    let mut p = p.to_vec();
    if closed { p.push(p[0]); }
    let step = |i: usize| ((p[i + 1][0] - p[i][0]).powi(2) + (p[i + 1][1] - p[i][1]).powi(2)).sqrt();
    let total: f32 = (0..p.len() - 1).map(step).sum();
    let gap = total / if closed { n } else { n - 1 } as f32;
    let (mut i, mut before) = (0, 0.0);
    (0..n).map(|k| {
        let want = gap * k as f32;
        while i + 2 < p.len() && before + step(i) < want { before += step(i); i += 1; }
        let t = if step(i) > 0.0 { ((want - before) / step(i)).clamp(0.0, 1.0) } else { 0.0 };
        [mix(p[i][0], p[i + 1][0], t), mix(p[i][1], p[i + 1][1], t)]
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::{Blend, Key, Scene};

    fn ball(x: f32) -> Shape { let mut s = Shape::new("ball", Kind::Ellipse, x, 0.0, 10.0, 10.0); s.fill = Some("#000000".into()); s }
    fn layer(a: Shape, b: Shape, tween: Option<Ease>) -> Layer {
        let mut l = Layer::new("l", "L");
        l.keys = vec![Key { at: 1, tween, shapes: vec![a] }, Key { at: 11, tween: None, shapes: vec![b] }];
        l
    }

    #[test]
    fn moves_between_keys_and_holds_after() {
        let mut end = ball(100.0);
        end.fill = Some("#ffffff".into());
        let l = layer(ball(0.0), end, Some(Ease::Linear));
        assert_eq!(shapes_at(&l, 1)[0].x, 0.0);
        assert_eq!(shapes_at(&l, 6)[0].x, 50.0);
        assert_eq!(shapes_at(&l, 6)[0].fill.as_deref(), Some("#808080"));
        assert_eq!(shapes_at(&l, 11)[0].x, 100.0);
        assert_eq!(shapes_at(&l, 40)[0].x, 100.0);
    }

    #[test]
    fn without_a_tween_it_holds_the_drawing() {
        assert_eq!(shapes_at(&layer(ball(0.0), ball(100.0), None), 10)[0].x, 0.0);
    }

    #[test]
    fn a_different_drawing_on_the_end_frame_morphs() {
        let mut square = Shape::new("other", Kind::Rect, 200.0, 0.0, 100.0, 100.0);
        square.fill = Some("#ff0000".into());
        let l = layer(Shape { w: 100.0, h: 100.0, ..ball(0.0) }, square, Some(Ease::Linear));
        let s = &shapes_at(&l, 6)[0];
        assert_eq!((shapes_at(&l, 6).len(), s.kind, s.closed), (1, Kind::Path, true));
        assert!((s.center()[0] - 150.0).abs() < 2.0 && (s.w - 100.0).abs() < 3.0, "{} {}", s.center()[0], s.w);
        // Halfway from circle to square: larger than the circle, smaller than the square.
        let size = area(&s.outline().0).abs();
        assert!(size > 7854.0 && size < 10000.0, "{size}");
    }

    #[test]
    fn a_blend_mode_holds_until_the_next_key() {
        let a = Shape { blend: Blend::Multiply, ..ball(0.0) };
        // The same kind of shape, and one it has to morph into.
        for kind in [Kind::Ellipse, Kind::Rect] {
            let l = layer(a.clone(), Shape { kind, blend: Blend::Add, ..ball(100.0) }, Some(Ease::Linear));
            assert_eq!([6, 10, 11].map(|f| shapes_at(&l, f)[0].blend), [Blend::Multiply, Blend::Multiply, Blend::Add]);
        }
    }

    #[test]
    fn a_blend_mode_is_in_the_file_only_when_there_is_one() {
        let mut s = Scene::new("Test");
        s.layers = vec![layer(ball(0.0), ball(1.0), None)];
        assert!(!s.to_text().contains("blend"));
        s.layers[0].keys[0].shapes[0].blend = Blend::Multiply;
        let text = s.to_text();
        assert!(text.contains("\"blend\":\"multiply\""), "{text}");
        assert_eq!(Scene::parse(&text).unwrap(), s);
        let e = Scene::parse(&text.replace("multiply", "burn")).unwrap_err();
        for name in ["burn", "normal", "multiply", "screen", "overlay", "hard", "darken", "lighten", "add", "subtract", "difference"] { assert!(e.contains(name), "{e}"); }
    }

    #[test]
    fn extra_shapes_fade() {
        let mut l = layer(ball(0.0), ball(100.0), Some(Ease::Linear));
        l.keys[1].shapes.push(Shape::new("new", Kind::Rect, 0.0, 0.0, 5.0, 5.0));
        assert_eq!(shapes_at(&l, 6)[1].opacity, 0.5);
    }

    #[test]
    fn files_survive_a_round_trip_and_mistakes_are_explained() {
        let mut s = Scene::new("Test \"one\"");
        s.layers = vec![layer(ball(0.0), Shape::from_points("ball", &[[1.0, 2.0], [30.5, 40.25], [5.0, 60.0]], true), Some(Ease::Smooth))];
        assert_eq!(Scene::parse(&s.to_text()).unwrap(), s);
        for (from, to, says) in [("\"at\": 11", "\"at\": 1", "two keys"), ("#000000", "black", "not a colour"), ("\"strobe\": 1", "\"strobe\": 9", "format 9"), ("\"fps\"", "\"speed\"", "speed")] {
            let e = Scene::parse(&s.to_text().replace(from, to)).unwrap_err();
            assert!(e.contains(says), "{e}");
        }
    }
}
