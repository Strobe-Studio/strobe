//! Which frame a clip shows inside a scene. Worked out from the frame number alone, so scrubbing, playing and rendering agree.
use crate::art::Library;
use crate::format::{Layer, Play, Resize, Scene, Shape, find};
use crate::settings::{self, Values};
use crate::tween::shapes_at;
use std::ops::RangeInclusive;

/// Where a timeline is. `passed` counts frames since it began and does not start again when it repeats.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Now { pub frame: u32, pub passed: u32, pub fps: f32 }

/// How deep clips go inside each other. Deeper ones are not drawn.
pub const DEPTH: usize = 32;

/// Where a shape stands: the clock of what holds it, its layer with the index of the key that shows, and
/// how many clips it is in.
#[derive(Clone, Copy)]
pub struct Place<'a> { pub now: Now, pub layer: Option<(&'a Layer, usize)>, pub deep: usize }

impl Place<'_> {
    /// Of a shape that is on no layer, such as one being drawn.
    pub const LOOSE: Place<'static> = Place { now: Now { frame: 1, passed: 0, fps: 24.0 }, layer: None, deep: 0 };
}

/// The frames from a label to the one before the next label, or to the end.
pub fn part(clip: &Scene, label: &str) -> Option<RangeInclusive<u32>> {
    let at = clip.labels.iter().find(|l| l.name == label)?.at;
    let next = clip.labels.iter().map(|l| l.at).filter(|n| *n > at).min();
    Some(at..=next.map_or(clip.length.max(at), |n| n - 1))
}

/// Since when an instance counts, which its layer says.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Since {
    /// It does not count: it is held, or still on its way to its first key.
    Still,
    /// The key it sits on, which it follows frame by frame.
    Key(u32),
    /// The frame of its holder on which it appeared.
    Frame(u32),
    /// On the first frame and on the last: it goes on when the holder repeats.
    Always,
}

impl Since {
    /// Of an instance on a layer, given the index of the key that shows.
    pub fn of(s: &Shape, layer: Option<(&Layer, usize)>) -> Since {
        let Some((layer, key)) = layer else { return Since::Still };
        // One tied to a setting shows another file than the one written beside it.
        let has = |i: usize| find(&layer.keys[i].shapes, &s.id).is_some_and(|o| match (o.tie.get("src"), s.tie.get("src")) { (None, None) => o.src == s.src, (a, b) => a == b });
        // One that fades in on the way to its first key starts to move on that key.
        if s.play == Play::Hold || !has(key) { return Since::Still }
        if s.play == Play::Follow { return Since::Key(layer.keys[key].at) }
        let first = (0..key).rev().take_while(|i| has(*i)).last().unwrap_or(key);
        let since = layer.keys[first].at;
        if since == 1 && has(layer.keys.len() - 1) { Since::Always } else { Since::Frame(since) }
    }

    /// How long that is, in frames of the holder.
    pub fn age(self, now: Now) -> u32 {
        match self { Since::Still => 0, Since::Key(at) | Since::Frame(at) => now.frame.saturating_sub(at), Since::Always => now.passed }
    }
}

/// A clock between two frames, for a game, whose steps are finer than frames.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beat { pub now: Now,
    /// The part of the next frame that has passed already.
    pub rest: f64,
    /// It plays once and has come to its last frame, or that frame is over as well.
    pub last: bool, pub over: bool }

impl From<Now> for Beat { fn from(now: Now) -> Self { Beat { now, rest: 0.0, last: false, over: false } } }

/// The clock of an instance that has played for some of its own frames.
pub fn after(s: &Shape, clip: &Scene, time: f64) -> Beat {
    let passed = (time + 0.001) as u32;
    let (start, long, at) = count(s, clip, passed);
    Beat { now: Now { frame: turned(s, start, long, at), passed, fps: clip.fps }, rest: (time - passed as f64).max(0.0), last: s.once && at + 1 >= long, over: s.once && at >= long }
}

/// The frame an instance shows after it has played for so many whole frames.
pub fn frame_after(s: &Shape, clip: &Scene, passed: u32) -> u32 { let (start, long, at) = count(s, clip, passed); turned(s, start, long, at) }

fn turned(s: &Shape, start: u32, long: u64, at: u64) -> u32 { start + if s.once { at.min(long - 1) } else { at % long } as u32 }

/// The first frame of what an instance plays, how many there are, and how many it is on from there.
fn count(s: &Shape, clip: &Scene, passed: u32) -> (u32, u64, u64) {
    let whole = 1..=clip.length.max(1);
    // A button at rest shows only its first state. One frame can be held from any part.
    let range = if s.play == Play::Hold { whole } else { part(clip, "up").unwrap_or(whole) };
    let (start, end) = (*range.start(), *range.end());
    let (from, long) = (s.first.clamp(start, end) - start, (end - start + 1) as u64);
    (start, long, from as u64 + passed as u64)
}

/// The clock of an instance, worked out from the one of its holder.
pub fn beat(s: &Shape, clip: &Scene, since: Since, holder: &Beat) -> Beat {
    // What counts from a frame stands with its holder. What follows takes whole frames.
    let rest = match since { Since::Always => holder.rest, Since::Frame(_) if !holder.last => holder.rest, _ => 0.0 };
    after(s, clip, (since.age(holder.now) as f64 + rest) * clip.fps as f64 / holder.now.fps as f64)
}

/// The clock inside an instance. `key` is the index of the key the holder's layer shows.
pub fn inside(s: &Shape, clip: &Scene, layer: Option<(&Layer, usize)>, now: Now) -> Now { beat(s, clip, Since::of(s, layer), &now.into()).now }

/// The layer with this name says where a clip can be pressed. It is never drawn.
pub const HIT: &str = "hit";

/// What the layers of a scene or clip show at a size, back to front, without the hidden ones and the one called hit: tweened, then laid out for
/// that size, then with the ties of the shapes on the layers filled in.
pub fn shown<'a>(scene: &'a Scene, now: Now, deep: usize, size: [f32; 2], values: &Values) -> Vec<(Shape, Place<'a>)> { laid(scene, now, deep, size, values, |l| !l.hidden && l.name != HIT) }

/// The same for a scene or clip that is being edited, with its layer called hit.
pub(crate) fn edited<'a>(scene: &'a Scene, now: Now, values: &Values) -> Vec<(Shape, Place<'a>)> { laid(scene, now, 0, scene.size, values, |l| !l.hidden) }

/// What is on the layer called hit, on this frame or else on its first drawing. None: there is no such layer, or nothing on it.
pub fn hit_area<'a>(scene: &'a Scene, mut now: Now, deep: usize, size: [f32; 2], values: &Values) -> Option<Vec<(Shape, Place<'a>)>> {
    let layer = scene.layers.iter().find(|l| l.name == HIT)?;
    if shapes_at(layer, now.frame).is_empty() { now.frame = layer.keys.iter().find(|k| !k.shapes.is_empty())?.at; }
    Some(laid(scene, now, deep, size, values, |l| std::ptr::eq(l, layer)))
}

/// The same for the layers that are asked for.
fn laid<'a>(scene: &'a Scene, now: Now, deep: usize, size: [f32; 2], values: &Values, which: impl Fn(&Layer) -> bool) -> Vec<(Shape, Place<'a>)> {
    let pins = scene.resize == Resize::Pins && size != scene.size;
    scene.layers.iter().filter(|l| which(l)).flat_map(|l| {
        let place = Place { now, layer: l.key_index(now.frame).map(|k| (l, k)), deep };
        shapes_at(l, now.frame).into_iter().filter_map(move |mut s| {
            if pins { settings::pin(&mut s, scene.size, size); }
            Some((settings::tie(s, values)?, place))
        })
    }).collect()
}

/// An instance's clip as it is at a moment.
pub struct Open<'a> {
    /// The size it is laid out for, which the instance's box shows.
    pub size: [f32; 2],
    /// What its settings are here. Shapes inside other shapes still have to be tied to them.
    pub values: Values,
    pub shapes: Vec<(Shape, Place<'a>)>,
}

/// What an instance shows, given the settings of the clip around it. None when its file is not there, or too many
/// clips are inside each other.
pub fn open<'a>(s: &Shape, library: &'a Library, place: Place, around: &Values) -> Option<Open<'a>> {
    let clip = library.clips.get(s.src.as_ref()?).filter(|_| place.deep < DEPTH)?;
    let values = settings::values(clip, s, around);
    let (size, shapes) = lay(clip, s, inside(s, clip, place.layer, place.now), place.deep + 1, &values, false);
    Some(Open { size, values, shapes })
}

/// The size an instance's clip is laid out for, and what it shows there on a frame of its own, with its hidden layers when
/// they are asked for.
pub fn lay<'a>(clip: &'a Scene, s: &Shape, now: Now, deep: usize, values: &Values, hidden: bool) -> ([f32; 2], Vec<(Shape, Place<'a>)>) {
    let size = if clip.resize == Resize::Pins { [s.w, s.h] } else { clip.size };
    (size, laid(clip, now, deep, size, values, |l| (hidden || !l.hidden) && l.name != HIT))
}

/// The order in which things beside each other are drawn, as their places in the list: those with a depth are sorted by it
/// and stand where the first of them would have been.
pub fn order(depths: &[Option<f64>]) -> Vec<usize> {
    let mut sorted: Vec<usize> = (0..depths.len()).filter(|i| depths[*i].is_some()).collect();
    let Some(first) = sorted.first().copied() else { return (0..depths.len()).collect() };
    sorted.sort_by(|a, b| depths[*a].unwrap_or(0.0).total_cmp(&depths[*b].unwrap_or(0.0)));
    (0..first).chain(sorted).chain((first..depths.len()).filter(|i| depths[*i].is_none())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::{Ease, Key, Kind, Label};
    use std::sync::Arc;

    fn clip(length: u32, fps: f32, labels: &[(u32, &str)]) -> Scene {
        Scene { length, fps, labels: labels.iter().map(|(at, name)| Label { at: *at, name: (*name).into() }).collect(), ..Scene::new("Ball") }
    }
    fn ball() -> Shape { Shape { src: Some("library/Ball.clip.json".into()), ..Shape::new("ball", Kind::Clip, 0.0, 0.0, 9.0, 9.0) } }
    fn layer(keys: &[(u32, &[Shape])]) -> Layer { Layer { keys: keys.iter().map(|(at, shapes)| Key { at: *at, tween: None, shapes: shapes.to_vec() }).collect(), ..Layer::new("l", "L") } }
    /// The clip's frame on each of these frames of a scene of 24 a second and `length` long, counted on when it repeats.
    fn frames(s: &Shape, c: &Scene, l: &Layer, length: u32, at: impl IntoIterator<Item = u32>) -> Vec<u32> {
        at.into_iter().map(|n| {
            let now = Now { frame: (n - 1) % length + 1, passed: n - 1, fps: 24.0 };
            inside(s, c, l.key_index(now.frame).map(|k| (l, k)), now).frame
        }).collect()
    }

    #[test]
    fn a_clip_shows_the_right_frame() {
        let (six, slow, button) = (clip(6, 24.0, &[]), clip(3, 12.0, &[]), clip(6, 24.0, &[(1, "up"), (3, "over"), (5, "down")]));
        let own = ball();
        let follow = Shape { play: Play::Follow, ..ball() };
        let hold = Shape { play: Play::Hold, ..ball() };
        let from = |s: &Shape, first, once| Shape { first, once, ..s.clone() };
        let table: [(&str, Shape, &Scene, u32, &[u32]); 13] = [
            ("own", own.clone(), &six, 1, &[1, 2, 3, 4, 5, 6, 1, 2]),
            ("follow", follow.clone(), &six, 1, &[1, 2, 3, 4, 5, 6, 1, 2]),
            ("hold", hold.clone(), &six, 1, &[1; 8]),
            ("own from 5", from(&own, 5, false), &six, 1, &[5, 6, 1, 2, 3, 4, 5, 6]),
            ("hold 3", from(&hold, 3, false), &six, 1, &[3; 8]),
            ("hold past the end", from(&hold, 99, false), &six, 1, &[6; 8]),
            ("once", from(&own, 1, true), &six, 1, &[1, 2, 3, 4, 5, 6, 6, 6]),
            ("follow once from 5", from(&follow, 5, true), &six, 1, &[5, 6, 6, 6, 6, 6, 6, 6]),
            ("12 in 24", own.clone(), &slow, 1, &[1, 1, 2, 2, 3, 3, 1, 1]),
            ("starts on frame 10", own.clone(), &six, 10, &[1, 2, 3, 4, 5, 6, 1, 2]),
            ("a button at rest", own.clone(), &button, 1, &[1, 2, 1, 2, 1, 2, 1, 2]),
            ("a button from another part", from(&own, 5, false), &button, 1, &[2, 1, 2, 1, 2, 1, 2, 1]),
            ("a button held pressed", from(&hold, 5, false), &button, 1, &[5; 8]),
        ];
        for (name, s, c, at, want) in table {
            let l = layer(&[(at, std::slice::from_ref(&s))]);
            assert_eq!(frames(&s, c, &l, 48, at..at + 8), want, "{name}");
        }
    }

    #[test]
    fn an_instance_goes_on_through_keys_and_repeats() {
        let six = clip(6, 24.0, &[]);
        let (own, follow) = (ball(), Shape { play: Play::Follow, ..ball() });
        let three = |s: &Shape| layer(&[(1, std::slice::from_ref(s)), (3, std::slice::from_ref(s)), (6, std::slice::from_ref(s))]);
        // The scene has 8 frames, so its second round begins at 9.
        assert_eq!(frames(&own, &six, &three(&own), 8, 1..=10), [1, 2, 3, 4, 5, 6, 1, 2, 3, 4]);
        assert_eq!(frames(&follow, &six, &three(&follow), 8, 1..=10), [1, 2, 1, 2, 3, 1, 2, 3, 1, 2]);
        // Gone on the last key, or another clip there: it starts again with the scene.
        let other = Shape { src: Some("library/Box.clip.json".into()), ..ball() };
        for last in [&[][..], std::slice::from_ref(&other)] {
            let l = layer(&[(1, std::slice::from_ref(&own)), (3, std::slice::from_ref(&own)), (6, last)]);
            assert_eq!(frames(&own, &six, &l, 8, [1, 5, 9, 10]), [1, 5, 1, 2]);
        }
        // Away in the middle, it begins again. In a group it is found too.
        let group = Shape { inside: vec![own.clone()], ..Shape::new("g", Kind::Group, 0.0, 0.0, 9.0, 9.0) };
        let l = layer(&[(1, std::slice::from_ref(&own)), (3, &[]), (4, std::slice::from_ref(&own)), (6, &[group])]);
        assert_eq!(frames(&own, &six, &l, 8, [2, 4, 5, 6, 7]), [2, 1, 2, 3, 4]);
    }

    #[test]
    fn a_clip_in_a_clip_counts_from_the_one_around_it() {
        // Two frames of "outer" for each of the scene, and the inner one goes on when outer repeats.
        let six = clip(6, 24.0, &[]);
        let outer = clip(4, 48.0, &[]);
        let l = layer(&[(1, &[ball()])]);
        let at = |frame| inside(&ball(), &outer, Some((&l, 0)), Now { frame, passed: frame - 1, fps: 24.0 });
        assert_eq!([1, 2, 3, 4].map(|f| (at(f).frame, at(f).passed)), [(1, 0), (3, 2), (1, 4), (3, 6)]);
        assert_eq!([1, 2, 3, 4, 7].map(|f| inside(&ball(), &six, Some((&l, 0)), at(f)).frame), [1, 2, 3, 4, 1]);
    }

    #[test]
    fn one_that_fades_in_waits_for_its_key() {
        let mut l = layer(&[(1, &[]), (11, &[ball()])]);
        l.keys[0].tween = Some(Ease::Linear);
        assert_eq!(shapes_at(&l, 6)[0].opacity, 0.5);
        assert_eq!(frames(&ball(), &clip(6, 24.0, &[]), &l, 48, [6, 10, 11, 12]), [1, 1, 1, 2]);
    }

    #[test]
    fn parts_go_to_the_next_label() {
        let c = clip(6, 24.0, &[(1, "up"), (3, "over"), (5, "down")]);
        assert_eq!(["up", "over", "down", "off"].map(|l| part(&c, l)), [Some(1..=2), Some(3..=4), Some(5..=6), None]);
    }

    #[test]
    fn clips_inside_each_other_end() {
        // Reading leaves loops out. Even with one there, drawing comes to an end.
        let mut c = clip(1, 24.0, &[]);
        c.layers = vec![layer(&[(1, &[ball()])])];
        let mut library = Library::default();
        library.clips.insert("library/Ball.clip.json".into(), Arc::new(c));
        let mut p = crate::Painter::new();
        p.begin([0.0, 0.0], 1.0);
        p.shape(&ball(), &library);
        assert!(p.mesh.indices.is_empty());
        let mut place = Place::LOOSE;
        while let Some(o) = open(&ball(), &library, place, &Values::new()) { place = o.shapes[0].1; }
        assert_eq!(place.deep, 32);
    }
}
