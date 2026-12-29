//! What is under a point: in the editor, and in a running game.
use crate::art::Library;
use crate::format::{Kind, Scene, Shape};
use crate::map::{ranks, window};
use crate::paint::{At, Living, Shown};
use crate::play::{self, Now, Open, Place};
use crate::settings::{Values, tied};
use lyon::math::{Transform, point};
use std::borrow::Cow;

type P = [f32; 2];

pub fn far(a: P, b: P) -> f32 { ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt() }

/// How far a point is from the line between two others.
pub fn off_line(p: P, a: P, b: P) -> f32 {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l = d[0] * d[0] + d[1] * d[1];
    let t = if l > 0.0 { (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / l).clamp(0.0, 1.0) } else { 0.0 };
    far(p, [a[0] + d[0] * t, a[1] + d[1] * t])
}

/// Where a point is in the coordinates that a transform starts from. None: it is pressed flat.
fn back(p: P, m: Transform) -> Option<P> { Some(m.inverse()?.transform_point(point(p[0], p[1])).to_array()) }

/// Whether a point is within an outline.
fn within(p: P, outline: &[P]) -> bool {
    (0..outline.len()).map(|i| (outline[i], outline[(i + 1) % outline.len()]))
        .filter(|(a, b)| (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0]).count() % 2 == 1
}

/// Whether a shape is painted at a point, or no further than "slack" from it.
pub fn hits(s: &Shape, place: Place, p: P, slack: f32, library: &Library, around: &Values) -> bool {
    touch(s, p, slack, false, At { place, library, values: around, living: None })
}

/// With "whole", all that is within an outline counts, painted or not.
fn touch(s: &Shape, p: P, slack: f32, whole: bool, at: At) -> bool {
    if s.kind == Kind::Clip {
        let any = |s: &Shape, size: P, shapes: &[(Shape, Place)], at: At| back(p, s.placing(size)).is_some_and(|q| {
            let slack = slack * size[0] / s.w.max(1e-3);
            shapes.iter().rev().any(|(s, place)| touch(s, q, slack, whole, At { place: *place, ..at }))
        });
        if let Some((living, _)) = at.living {
            let Some(Shown { id, now, shape, clip, values, .. }) = at.node(s).filter(|n| n.shape.opacity > 0.0) else { return false };
            let at = At { values, living: Some((living, id)), ..at };
            let (size, shapes) = at.lay(clip, &shape, now, at.place.deep + 1);
            return any(&shape, size, &shapes, at)
        }
        let Some(Open { size, values, shapes }) = play::open(s, at.library, at.place, at.values) else { return false };
        return any(s, size, &shapes, At { values: &values, ..at })
    }
    // A map's box counts as painted all over.
    if s.kind == Kind::Map && at.living.is_some() { return at.node(s).filter(|n| n.shape.opacity > 0.0).is_some_and(|n| within(p, &n.shape.outline().0)) }
    // On a hidden layer of a game only the instances that code shows are there.
    let hidden = at.living.is_some() && at.place.layer.is_some_and(|(l, _)| l.hidden);
    if !hidden && own(s, p, slack, whole, at.library) { return true }
    if s.inside.is_empty() || s.kind != Kind::Group && !within(p, &s.outline().0) { return false }
    let Some(q) = back(p, s.content()) else { return false };
    let slack = slack * s.view.unwrap_or([s.w, s.h])[0] / s.w.max(1e-3);
    s.inside.iter().filter_map(|s| tied(s, at.values)).any(|s| touch(&s, q, slack, whole, at))
}

/// The same without what is inside it.
fn own(s: &Shape, p: P, slack: f32, whole: bool, library: &Library) -> bool {
    match s.kind {
        Kind::Art => {
            let Some(a) = s.src.as_ref().and_then(|n| library.art.get(n)) else { return false };
            let a = match s.to.as_ref().and_then(|n| library.art.get(n)) { Some(b) => &a.mix(b, s.mix), None => &**a };
            back(p, s.placing(a.size)).is_some_and(|q| a.hit(q, slack * a.size[0] / s.w.max(1e-3)))
        }
        Kind::Pixels => s.src.as_ref().and_then(|n| library.pictures.get(n)).is_some_and(|a| back(p, s.placing([1.0, 1.0])).is_some_and(|q| a.hit(q))),
        // Anywhere in its box, so that thin letters are easy to press.
        Kind::Text => (s.fill.is_some() || s.stroke.is_some() || whole) && within(p, &s.outline().0),
        Kind::Map => within(p, &s.outline().0),
        _ => {
            let (o, closed) = s.outline();
            if o.is_empty() { return false }
            let reach = slack + if s.stroke.is_some() { s.width / 2.0 } else { 0.0 };
            (s.fill.is_some() || whole && s.kind != Kind::Group) && within(p, &o)
                || (0..if closed { o.len() } else { o.len() - 1 }).any(|i| off_line(p, o[i], o[(i + 1) % o.len()]) <= reach)
        }
    }
}

/// An instance in a running game that can be seen, and a point in its own coordinates.
pub struct Spot<'a> { pub id: u32, point: P,
    /// The point is outside of something that cuts it off, or it is pressed flat.
    cut: bool,
    clip: &'a Scene, now: Now, size: P, shapes: &'a [(Shape, Place<'a>)], at: At<'a> }

impl Spot<'_> {
    /// Whether the point is where it can be pressed: on its layer called hit, or else on what it paints.
    pub fn is_hit(&self) -> bool {
        if self.cut { return false }
        let at = self.at;
        match play::hit_area(self.clip, self.now, at.place.deep + 1, self.size, at.values) {
            Some(area) => area.iter().any(|(s, place)| touch(s, self.point, 0.0, true, At { place: *place, living: None, ..at })),
            None => self.shapes.iter().any(|(s, place)| touch(s, self.point, 0.0, false, At { place: *place, ..at })),
        }
    }
}

/// Goes through what can be seen in a running game, front to back and what is inside before what holds it, until "is" says
/// yes. The scene itself comes last.
pub fn front(living: &dyn Living, scene: &Scene, now: Now, values: &Values, library: &Library, p: P, is: &mut dyn FnMut(&Spot) -> bool) -> Option<u32> {
    let at = At { place: Place::LOOSE, library, values, living: Some((living, 0)) };
    let whole = Shape::new("", Kind::Clip, 0.0, 0.0, scene.size[0], scene.size[1]);
    let (size, shapes) = at.lay(scene, &whole, now, 0);
    layers(&shapes, p, false, at, is).or_else(|| is(&Spot { id: 0, point: p, cut: false, clip: scene, now, size, shapes: &shapes, at }).then_some(0))
}

fn layers(shapes: &[(Shape, Place)], p: P, cut: bool, at: At, is: &mut dyn FnMut(&Spot) -> bool) -> Option<u32> {
    at.order(shapes.iter().map(|(s, place)| (s, *place))).into_iter().rev().find_map(|i| { let (s, place) = &shapes[i]; look(s, p, cut, At { place: *place, ..at }, is) })
}

fn look(s: &Shape, p: P, cut: bool, at: At, is: &mut dyn FnMut(&Spot) -> bool) -> Option<u32> {
    if s.kind == Kind::Clip {
        let Shown { id, now, shape, clip, values, .. } = at.node(s).filter(|n| n.shape.opacity > 0.0)?;
        let at = At { values, living: at.living.map(|(l, _)| (l, id)), ..at };
        let (size, shapes) = at.lay(clip, &shape, now, at.place.deep + 1);
        let (point, cut) = back(p, shape.placing(size)).map_or((p, true), |q| (q, cut));
        return layers(&shapes, point, cut, at, is).or_else(|| is(&Spot { id, point, cut, clip, now, size, shapes: &shapes, at }).then_some(id))
    }
    if s.kind == Kind::Map { return on_map(s, p, cut, at, is) }
    if s.inside.is_empty() || s.opacity <= 0.0 { return None }
    let cut = cut || s.kind != Kind::Group && !within(p, &s.outline().0);
    let (p, cut) = back(p, s.content()).map_or((p, true), |q| (q, cut));
    let shapes: Vec<Cow<Shape>> = s.inside.iter().filter_map(|s| tied(s, at.values)).collect();
    at.order(shapes.iter().map(|s| (&**s, at.place))).into_iter().rev().find_map(|i| look(&shapes[i], p, cut, at, is))
}

/// What stands on a map, from the front one to the back, then the map itself, which is hit all over its box.
fn on_map(s: &Shape, p: P, cut: bool, at: At, is: &mut dyn FnMut(&Spot) -> bool) -> Option<u32> {
    let Shown { id, now, shape, clip, values, .. } = at.node(s).filter(|n| n.shape.opacity > 0.0)?;
    let (living, _) = at.living?;
    let place = Place { now, layer: None, deep: at.place.deep + 1 };
    let at = At { place, values, living: Some((living, id)), ..at };
    let size = [shape.w, shape.h];
    let cut = cut || !within(p, &shape.outline().0);
    let (point, cut) = back(p, shape.placing(size)).map_or((p, true), |q| (q, cut));
    if let Some((map, set)) = shape.src.as_ref().and_then(|n| at.library.maps.get(n)).and_then(|m| Some((m, at.library.tiles.get(&m.tiles)?))) {
        let (q, cut) = back(point, window(&shape, map)).map_or((point, true), |q| (q, cut));
        let placed = living.placed(id);
        if let Some(found) = ranks(map, set, &placed).into_iter().rev().find_map(|i| look(&placed[i].clip, q, cut, at, is)) { return Some(found) }
    }
    let whole = [(Shape { fill: Some("#000000".into()), ..Shape::new("", Kind::Rect, 0.0, 0.0, size[0], size[1]) }, place)];
    is(&Spot { id, point, cut, clip, now, size, shapes: &whole, at }).then_some(id)
}
