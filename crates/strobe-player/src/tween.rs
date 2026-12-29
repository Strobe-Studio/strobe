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
    pair(&a.shapes, &b.shapes, t)
}

/// The shapes part of the way from one list to the other, at every depth.
fn pair(a: &[Shape], b: &[Shape], t: f32) -> Vec<Shape> {
    // Most often it is in the same place in both, so that is looked at first.
    let same = |s: &Shape, at: usize, list: &[Shape]| if list.get(at).is_some_and(|o| o.id == s.id) { Some(at) } else { list.iter().position(|o| o.id == s.id) };
    // The same id is the same thing. What is left pairs up in order, so a new
    // drawing on the end frame grows out of the one on the start frame. A group, a clip or a text does not: it fades.
    let fades = |s: &Shape| matches!(s.kind, Kind::Group | Kind::Clip | Kind::Map | Kind::Text);
    let mut free = (0..b.len()).filter(|i| !fades(&b[*i]) && same(&b[*i], *i, a).is_none());
    let mut met = vec![false; b.len()];
    let mut out: Vec<Shape> = a.iter().enumerate().map(|(i, s)| match same(s, i, b).or_else(|| if fades(s) { None } else { free.next() }) {
        Some(i) => { met[i] = true; between(s, &b[i], t) }
        None => { let mut s = s.clone(); s.opacity *= 1.0 - t; s }
    }).collect();
    out.extend(b.iter().zip(met).filter(|(_, met)| !met).map(|(s, _)| { let mut s = s.clone(); s.opacity *= t; s }));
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
    let holds = !a.inside.is_empty() || !b.inside.is_empty();
    let whole = |s: &Shape| matches!(s.kind, Kind::Art | Kind::Pixels | Kind::Group | Kind::Clip | Kind::Map | Kind::Text);
    // One picture, clip, map or text stays until the next key, but moves on the way there.
    let steady = a.kind == b.kind && matches!(a.kind, Kind::Pixels | Kind::Clip | Kind::Map | Kind::Text);
    // Different drawings, a group and something else, or a thing that turns round, change on the last frame.
    if (whole(a) || whole(b)) && !steady && (a.kind != b.kind || a.src != b.src || a.to != b.to) { return a.clone() }
    if a.flip != b.flip && (a.kind == b.kind || holds) { return a.clone() }
    let same = steady || a.kind == b.kind && a.points.len() == b.points.len() && a.closed == b.closed && a.smooth == b.smooth;
    let mut s = if same {
        let mut s = a.bare();
        steer(&mut s, a, b, t);
        (s.mix, s.tinted) = (mix(a.mix, b.mix, t), mix(a.tinted, b.tinted, t));
        for (p, q) in s.points.iter_mut().zip(&b.points) { *p = [mix(p[0], q[0], t), mix(p[1], q[1], t)]; }
        if s.kind == Kind::Text { letters(&mut s, a, b, t); }
        s
    } else if holds {
        // The outline is made unturned, and what is inside keeps the place it has in the mixed box.
        let still = |s: &Shape| Shape { rot: 0.0, skew: 0.0, flip: false, ..s.bare() };
        let p = morph(&still(a), &still(b), t);
        let mut s = a.bare();
        steer(&mut s, a, b, t);
        s.points.clear();
        s.reframe(if s.flip { 2.0 * s.x + s.w - p.x - p.w } else { p.x }, p.y, p.w, p.h);
        (s.kind, s.points, s.closed, s.smooth, s.tinted) = (p.kind, p.points, p.closed, p.smooth, mix(a.tinted, b.tinted, t));
        s
    } else { Shape { blend: a.blend, name: a.name.clone(), tie: a.tie.clone(), pin: a.pin.clone(), ..morph(a, b, t) } };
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

/// Gives a text its size and spacing, part of the way from a to b. Where only one of them has its own, the other has its
/// style's, which only the drawing knows.
fn letters(s: &mut Shape, a: &Shape, b: &Shape, t: f32) {
    let own = |s: &Shape| s.letters.as_ref().map_or([None; 2], |l| [l.size, l.spacing]);
    let (p, q) = (own(a), own(b));
    let mixed: [(Option<f32>, f32); 2] = std::array::from_fn(|i| match (p[i], q[i]) { (Some(p), Some(q)) => (Some(mix(p, q, t)), 0.0), (Some(p), None) => (Some(p), t), (None, Some(q)) => (Some(q), 1.0 - t), (None, None) => (None, 0.0) });
    s.styleward = mixed.map(|m| m.1);
    if p != q { let l = s.letters.get_or_insert_default(); (l.size, l.spacing) = (mixed[0].0, mixed[1].0); }
}

/// Gives s the box, the turn and what is inside, part of the way from a to b.
fn steer(s: &mut Shape, a: &Shape, b: &Shape, t: f32) {
    let both = |a: [f32; 2], b: [f32; 2]| [mix(a[0], b[0], t), mix(a[1], b[1], t)];
    ([s.x, s.y], [s.w, s.h]) = (both([a.x, a.y], [b.x, b.y]), both([a.w, a.h], [b.w, b.h]));
    (s.rot, s.skew) = (mix(a.rot, b.rot, t), mix(a.skew, b.skew, t));
    s.view = (a.view.is_some() || b.view.is_some()).then(|| both(a.view.unwrap_or([a.w, a.h]), b.view.unwrap_or([b.w, b.h])));
    s.pivot = (a.pivot.is_some() || b.pivot.is_some()).then(|| both(a.pivot.unwrap_or([0.5; 2]), b.pivot.unwrap_or([0.5; 2])));
    s.zoom = mix(a.zoom, b.zoom, t);
    (s.look, s.homeward) = match (a.look, b.look) { (Some(p), Some(q)) => (Some(both(p, q)), 0.0), (Some(p), None) => (Some(p), t), (None, q) => (q, if q.is_some() { 1.0 - t } else { 0.0 }) };
    s.inside = pair(&a.inside, &b.inside, t);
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
    use crate::format::{Blend, Key, Play, Scene};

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
    fn a_camera_moves_over_a_map() {
        let map = |look, zoom| Shape { src: Some("levels/a.map.yaml".into()), look, zoom, ..Shape::new("m", Kind::Map, 0.0, 0.0, 100.0, 50.0) };
        let half = |a, b| { let s = shapes_at(&layer(a, b, Some(Ease::Linear)), 6)[0].clone(); (s.look, s.zoom, s.homeward) };
        assert_eq!(half(map(Some([0.0, 2.0]), 1.0), map(Some([8.0, 4.0]), 2.0)), (Some([4.0, 3.0]), 1.5, 0.0));
        // One of them looks at the middle of the map, which only the drawing knows.
        assert_eq!(half(map(None, 1.0), map(Some([8.0, 4.0]), 1.0)), (Some([8.0, 4.0]), 1.0, 0.5));
        assert_eq!(half(map(Some([8.0, 4.0]), 1.0), map(None, 1.0)), (Some([8.0, 4.0]), 1.0, 0.5));
        assert_eq!(half(map(None, 1.0), map(None, 3.0)), (None, 2.0, 0.0));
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
    fn a_picture_moves_and_changes_on_the_next_key() {
        let picture = |src: &str, x, opacity| Shape { src: Some(src.into()), opacity, crisp: src == "a.png", ..Shape::new("p", Kind::Pixels, x, 0.0, 10.0, 10.0) };
        let b = Shape { rot: 90.0, tint: Some("#ff0000".into()), tinted: 1.0, ..picture("b.png", 100.0, 0.0) };
        let l = layer(picture("a.png", 0.0, 1.0), b.clone(), Some(Ease::Linear));
        let s = &shapes_at(&l, 6)[0];
        assert_eq!((s.src.as_deref(), s.crisp, s.x, s.rot, s.opacity, s.tinted, s.tint.as_deref()), (Some("a.png"), true, 50.0, 45.0, 0.5, 0.5, Some("#ff0000")));
        assert_eq!(shapes_at(&l, 11)[0], b);
        // It does not turn into another kind of shape.
        let l = layer(picture("a.png", 0.0, 1.0), Shape { id: "p".into(), ..ball(100.0) }, Some(Ease::Linear));
        assert_eq!(shapes_at(&l, 10)[0], picture("a.png", 0.0, 1.0));
    }

    #[test]
    fn a_swapped_clip_moves_and_changes_on_the_next_key() {
        let clip = |src: &str, x, first| Shape { src: Some(format!("library/{src}.clip.json")), first, ..Shape::new("c", Kind::Clip, x, 0.0, 10.0, 10.0) };
        let (a, b) = (Shape { play: Play::Follow, once: true, ..clip("Ball", 0.0, 2) }, Shape { w: 30.0, rot: 90.0, opacity: 0.0, ..clip("Box", 100.0, 5) });
        let l = layer(a.clone(), b.clone(), Some(Ease::Linear));
        let s = &shapes_at(&l, 6)[0];
        assert_eq!((s.src.as_deref(), s.play, s.first, s.once), (Some("library/Ball.clip.json"), Play::Follow, 2, true));
        assert_eq!((s.x, s.w, s.rot, s.opacity), (50.0, 20.0, 45.0, 0.5));
        assert_eq!(shapes_at(&l, 11)[0], b);
        // It turns into nothing else: with the same id it waits, with another both fade.
        assert_eq!(between(&a, &Shape { id: "c".into(), ..ball(100.0) }, 0.9), a);
        let l = layer(a, ball(0.0), Some(Ease::Linear));
        assert_eq!(shapes_at(&l, 6).iter().map(|s| (s.kind, s.opacity)).collect::<Vec<_>>(), [(Kind::Clip, 0.5), (Kind::Ellipse, 0.5)]);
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

    fn corner(s: &Shape) -> [f32; 2] { s.content().transform_point(crate::point(s.inside[0].x, s.inside[0].y)).to_array() }
    fn holder(kind: Kind, x: f32, inside: Vec<Shape>) -> Shape { Shape { inside, ..Shape::new("g", kind, x, 0.0, 100.0, 100.0) } }

    #[test]
    fn what_is_inside_turns_with_its_group() {
        let a = Shape { pivot: Some([0.0, 0.5]), ..holder(Kind::Group, 0.0, vec![Shape::new("in", Kind::Rect, 100.0, 50.0, 5.0, 5.0)]) };
        let b = Shape { x: 100.0, rot: 90.0, ..a.clone() };
        let l = layer(a, b, Some(Ease::Linear));
        // 100 out from the pivot, which is halfway, at 45 degrees.
        let (p, d) = (corner(&shapes_at(&l, 6)[0]), 100.0 * std::f32::consts::FRAC_1_SQRT_2);
        assert!((p[0] - 50.0 - d).abs() < 0.01 && (p[1] - 50.0 - d).abs() < 0.01, "{p:?}");
    }

    #[test]
    fn what_is_inside_keeps_its_place_while_the_outline_morphs() {
        let shade = |x| Shape::new("shade", Kind::Ellipse, x, 50.0, 80.0, 80.0);
        for (rot, skew, flip, pivot) in [(0.0, 0.0, false, None), (40.0, 20.0, true, None), (40.0, 0.0, false, Some([0.0, 0.5]))] {
            let turned = |s: Shape| Shape { rot, skew, flip, pivot, name: Some("eye".into()), blend: Blend::Multiply, ..s };
            let a = turned(Shape { view: Some([50.0, 80.0]), ..holder(Kind::Ellipse, 0.0, vec![shade(20.0)]) });
            let b = turned(Shape { w: 140.0, ..holder(Kind::Rect, 200.0, vec![shade(30.0)]) });
            for (t, end) in [(0.01, &a), (0.99, &b)] {
                let s = between(&a, &b, t);
                assert_eq!((s.kind, s.closed, s.name.as_deref(), s.blend), (Kind::Path, true, Some("eye"), Blend::Multiply));
                let (p, q) = (corner(&s), corner(end));
                // It moves 200 in all, so 2 of that is on the way.
                assert!((p[0] - q[0]).hypot(p[1] - q[1]) < 4.0, "{t}: {p:?} {q:?}");
            }
        }
        let a = holder(Kind::Ellipse, 0.0, vec![shade(20.0)]);
        let b = holder(Kind::Rect, 0.0, vec![shade(20.0)]);
        for t in [0.01, 0.5, 0.99] { let p = corner(&between(&a, &b, t)); assert!((p[0] - 20.0).abs() < 0.01 && (p[1] - 50.0).abs() < 0.01, "{p:?}"); }
    }

    #[test]
    fn groups_fade_and_only_plain_shapes_pair_up() {
        let dot = |id: &str| Shape::new(id, Kind::Rect, 0.0, 0.0, 5.0, 5.0);
        // Grouped on the second key only: nothing matches, so both fade.
        let l = layer(ball(0.0), holder(Kind::Group, 0.0, vec![ball(0.0)]), Some(Ease::Linear));
        assert_eq!(shapes_at(&l, 6).iter().map(|s| (s.kind, s.opacity)).collect::<Vec<_>>(), [(Kind::Ellipse, 0.5), (Kind::Group, 0.5)]);
        // The same rules inside: "a" turns into "b", "c" fades in.
        let l = layer(holder(Kind::Group, 0.0, vec![dot("a")]), holder(Kind::Group, 0.0, vec![dot("b"), dot("c")]), Some(Ease::Linear));
        assert_eq!(shapes_at(&l, 6)[0].inside.iter().map(|s| (s.id.as_str(), s.opacity)).collect::<Vec<_>>(), [("a", 1.0), ("c", 0.5)]);
        // A group does not turn into something else.
        let g = holder(Kind::Group, 0.0, vec![dot("a")]);
        assert_eq!(between(&g, &holder(Kind::Rect, 50.0, vec![dot("a")]), 0.9), g);
    }
}
