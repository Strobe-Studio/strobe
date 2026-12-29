//! One instance on the stage: its clock, its place, and what code has set.
use crate::actions::Ear;
use crate::maps::{Ground, Stand};
use crate::world::{Files, From, How, Id, News};
use std::borrow::Cow;
use std::cell::Cell;
use std::collections::HashMap;
use std::ops::RangeInclusive;
use std::sync::Arc;
use strobe_player::play::{self, Beat, Since};
use strobe_player::{Library, Now, Play, Resize, Scene, Shape, Transform, Values, settings};

/// What code reads and sets as a number. The order counts: code passes the number.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prop { X, Y, W, H, Scale, Turn, Alpha, Visible, Depth, Frame, Playing, Off,
    /// These are only of what stands on a map: its place there, how high it is above the ground, where it looks and whether it walks.
    Col, Row, High, Facing, Walking }

impl Prop {
    /// How many of them code can set in place of the timeline. They come first.
    pub(crate) const KEPT: usize = 12;
    pub const ALL: [Prop; 17] = [Prop::X, Prop::Y, Prop::W, Prop::H, Prop::Scale, Prop::Turn, Prop::Alpha, Prop::Visible, Prop::Depth, Prop::Frame, Prop::Playing, Prop::Off, Prop::Col, Prop::Row, Prop::High, Prop::Facing, Prop::Walking];
    /// As people write it.
    pub fn word(self) -> &'static str { ["x", "y", "w", "h", "scale", "turn", "alpha", "visible", "depth", "frame", "playing", "off", "col", "row", "high", "facing", "walking"][self as usize] }
}

/// A scene or clip that was read, and whether there are instances in it.
#[derive(Clone)]
pub(crate) struct Clip { pub scene: Arc<Scene>, pub holds: bool }

/// The clips read so far, or why one could not be read, which was told.
#[derive(Default)]
pub(crate) struct Shelf(HashMap<String, Result<Clip, String>>);

impl Shelf {
    /// A clip, and what is wrong the first time it cannot be read.
    pub fn get(&mut self, files: &mut dyn Files, path: &str) -> Result<Clip, Option<String>> {
        if let Some(known) = self.0.get(path) { return known.clone().map_err(|_| None) }
        let read = files.scene(path).map(|scene| { let holds = scene.instances().next().is_some() || scene.maps().next().is_some(); Clip { scene, holds } });
        self.0.insert(path.into(), read.clone());
        read.map_err(Some)
    }

    /// What was wrong with a clip that could not be read.
    pub fn why(&self, path: &str) -> Option<&str> { self.0.get(path)?.as_ref().err().map(String::as_str) }

    /// The files that are not among these, sorted.
    fn beyond(&self, known: &HashMap<String, Arc<Scene>>, but: &str) -> Vec<String> {
        let mut out: Vec<String> = self.0.iter().filter(|(f, c)| c.is_ok() && *f != but && !known.contains_key(*f)).map(|(f, _)| f.clone()).collect();
        out.sort();
        out
    }

    /// What is needed to draw a scene. A setting can bring in a clip that the scene's file does not name.
    pub fn library<'a>(&self, files: &'a mut dyn Files, scene: &str) -> Cow<'a, Library> {
        let more = self.beyond(&files.library(scene).clips, scene);
        if more.is_empty() { return Cow::Borrowed(files.library(scene)) }
        let mut all = files.library(scene).clone();
        for file in more {
            let own = files.library(&file);
            all.art.extend(own.art.iter().map(|(n, a)| (n.clone(), a.clone())));
            all.pictures.extend(own.pictures.iter().map(|(n, a)| (n.clone(), a.clone())));
            all.letters_from(own);
            // A map shows its tiles as a film does, with the clips of the library.
            if own.maps.is_empty() { continue }
            all.maps.extend(own.maps.iter().map(|(n, a)| (n.clone(), a.clone())));
            all.tiles.extend(own.tiles.iter().map(|(n, a)| (n.clone(), a.clone())));
            all.clips.extend(own.clips.iter().map(|(n, a)| (n.clone(), a.clone())));
        }
        Cow::Owned(all)
    }
}

/// What moves a timeline on.
#[derive(Clone, Debug)]
pub(crate) enum Clock {
    /// Its holder's clock says it, as in a film. So it is until code plays or stops one of the two.
    Holder,
    /// It counts by itself: the steps so far, and the frames it had before those.
    Free { steps: u64, had: f64 },
    /// Code has played or stopped it.
    Code(Run),
}

/// A timeline that code plays: round and round in a part, or once.
#[derive(Clone, Debug)]
pub(crate) struct Run { pub label: Option<String>, pub first: u32, pub last: u32, pub frame: u32, pub once: bool, pub then: Option<String>, pub on: bool,
    /// The part of a frame it had when it began to play, the steps since then, and how many whole frames of them are used.
    pub had: f64, pub steps: u64, pub used: u64 }

/// The frames that so many steps are worth. Counted from the start each time, so nothing is lost to rounding.
fn worth(steps: u64, fps: f32, step: u32) -> f64 { steps as f64 * fps as f64 / step as f64 }

impl Run {
    /// One step. Gives how many whole frames it is worth.
    fn due(&mut self, fps: f32, step: u32) -> u32 {
        if !self.on { return 0 }
        self.steps += 1;
        let whole = (self.had + worth(self.steps, fps, step) + 1e-6) as u64;
        let passed = whole - self.used;
        self.used = whole;
        passed as u32
    }

    /// The next frame. False when it stands. Says when a part that plays once is over.
    fn next(&mut self, clip: &Scene, ended: impl FnOnce(Option<String>)) -> bool {
        if !self.on { return false }
        if self.frame < self.last { self.frame += 1; return true }
        if !self.once { self.frame = self.first; return true }
        ended(self.label.clone());
        self.once = false;
        let Some((label, part)) = self.then.take().and_then(|l| play::part(clip, &l).map(|p| (l, p))) else { self.on = false; return false };
        (self.label, self.first, self.last, self.frame) = (Some(label), *part.start(), *part.end(), *part.start());
        true
    }

    fn rest(&self, fps: f32, step: u32) -> f64 { if self.on { (self.had + worth(self.steps, fps, step) - self.used as f64).max(0.0) } else { 0.0 } }
}

/// "a, b and c".
pub(crate) fn listed<'a>(names: impl Iterator<Item = &'a str>) -> String {
    let names: Vec<&str> = names.collect();
    match names.as_slice() { [] => "none".into(), [one] => (*one).into(), [most @ .., last] => format!("{} and {last}", most.join(", ")) }
}

pub(crate) struct Node {
    pub file: String,
    pub holder: Id,
    pub clip: Clip,
    /// How many clips it is in.
    pub deep: usize,
    /// The shape it came from, as the timeline has it now, and the id of the layer that is on.
    pub shape: Shape,
    pub layer: String,
    pub hidden: bool,
    /// From where its shape stands, which may be in groups, to the coordinates of its holder.
    pub way: Transform,
    /// From its own coordinates to those of its holder, once somebody has asked.
    pub placed: Cell<Option<Transform>>,
    /// The key its layer shows, and since when it counts.
    pub key: usize,
    pub since: Since,
    /// Those with the same number in one holder are beside each other: on its layers (0), or in one group.
    pub list: u32,
    pub clock: Clock,
    pub beat: Beat,
    /// The frames it passed in this step.
    pub moved: u32,
    /// Its frame changed in this step without passing those between, because the timeline around it says so.
    pub leapt: bool,
    /// It was sent to another frame, or what it follows was.
    pub jumped: bool,
    /// What code has set: one bit for each Prop, and the numbers.
    pub bits: u16,
    pub kept: [f64; Prop::KEPT],
    /// The settings that code has set, and all of them as they are.
    pub own: Values,
    pub values: Values,
    /// Back to front, as the file has them, and the same by the id of their shape.
    pub children: Vec<Id>,
    pub by: HashMap<String, Vec<Id>>,
    /// Those of its children that code has added, which come last. No timeline takes them away.
    pub added: Vec<Id>,
    /// What code has removed although the timeline still shows it: the shape's id, its layer and its file.
    pub barred: Vec<[String; 3]>,
    /// Code has moved or shown one of its children, so drawing has to ask.
    pub arranged: bool,
    /// It has appeared in this step.
    pub fresh: bool,
    /// What its layers show may have changed.
    pub stale: bool,
    /// It has a label up, so it shows its states by itself: the label of the one it shows.
    pub button: bool,
    pub shows: &'static str,
    /// Code listens to the pointer on it.
    pub listens: bool,
    /// The last time it was found on a layer of its holder.
    pub seen: u64,
    /// The map it shows, if it is no clip.
    pub ground: Option<Box<Ground>>,
    /// Where it is on the map that holds it.
    pub stand: Option<Box<Stand>>,
    /// Those that were its children and stand on a map now. They still go by their names here.
    pub lent: Vec<Id>,
}

impl Node {
    pub fn new(file: String, holder: Id, clip: Clip, deep: usize, shape: Shape) -> Node {
        let now = Now { frame: 1, passed: 0, fps: clip.scene.fps };
        let button = deep > 0 && clip.scene.labels.iter().any(|l| l.name == "up");
        Node { file, holder, clip, deep, shape, layer: String::new(), hidden: false, way: Transform::identity(), placed: Cell::new(None), key: 0, since: Since::Still, list: 0, clock: Clock::Holder, beat: now.into(), moved: 0, leapt: false, jumped: false, bits: 0, kept: [0.0; Prop::KEPT], own: Values::new(), values: Values::new(), children: vec![], by: HashMap::new(), added: vec![], barred: vec![], arranged: false, fresh: true, stale: true, button, shows: "up", listens: false, seen: 0, ground: None, stand: None, lent: vec![] }
    }

    pub fn is_coded(&self) -> bool { matches!(self.clock, Clock::Code(_)) }

    pub fn keep(&mut self, what: Prop, to: f64) { self.bits |= 1 << what as u8; self.kept[what as usize] = to; self.placed.set(None); }
    /// Gives a number back to the timeline.
    pub fn let_be(&mut self, what: Prop) { self.bits &= !(1 << what as u8); self.placed.set(None); }
    pub fn kept(&self, what: Prop) -> Option<f64> { self.kept.get(what as usize).copied().filter(|_| self.bits & 1 << what as u8 != 0) }
    pub fn visible(&self) -> bool { self.kept(Prop::Visible).map_or(!self.hidden, |v| v != 0.0) }

    pub fn off(&self) -> bool { self.kept(Prop::Off).map_or(self.shape.off, |v| v != 0.0) }

    /// A shape of the timeline with what code has set put over it.
    pub fn dress(&self, s: &Shape) -> Shape {
        let mut s = self.set_over(s);
        // A button without a drawing for it shows in this way that it is switched off.
        if self.button && self.shows == "up" && self.off() { s.opacity *= 0.5; }
        s
    }

    /// The same without what a button shows.
    pub fn set_over(&self, s: &Shape) -> Shape {
        let mut s = s.clone();
        if self.bits != 0 { self.put_over(&mut s); }
        // Its feet stay where they are, whatever its size.
        if let Some(on) = &self.stand { (s.x, s.y) = (on.foot[0] - s.w / 2.0, on.foot[1] - s.h); }
        s
    }

    fn put_over(&self, s: &mut Shape) {
        let [px, py] = s.pivot.unwrap_or([0.5; 2]).map(f64::from);
        // The pivot stays where it is when only the size is set.
        let (x, y) = (s.x as f64 + s.w as f64 * px, s.y as f64 + s.h as f64 * py);
        let get = |what, or| self.kept(what).unwrap_or(or);
        let (x, y, w, h) = (get(Prop::X, x), get(Prop::Y, y), get(Prop::W, s.w as f64), get(Prop::H, s.h as f64));
        (s.x, s.y, s.w, s.h) = ((x - w * px) as f32, (y - h * py) as f32, w as f32, h as f32);
        if let Some(t) = self.kept(Prop::Turn) { s.rot = t as f32; }
        if let Some(a) = self.kept(Prop::Alpha) { s.opacity = a as f32; }
    }

    /// Its size now, which a clip with pins is laid out for.
    pub fn size(&self) -> [f64; 2] { [self.kept(Prop::W).unwrap_or(self.shape.w as f64), self.kept(Prop::H).unwrap_or(self.shape.h as f64)] }

    /// The size of its own coordinates.
    pub fn inner(&self) -> [f64; 2] { if self.clip.scene.resize == Resize::Pins { self.size() } else { self.clip.scene.size.map(f64::from) } }

    /// From its own coordinates to those of its holder.
    pub fn placing(&self) -> Transform {
        if let Some(t) = self.placed.get() { return t }
        let t = self.set_over(&self.shape).placing(self.inner().map(|v| v as f32)).then(&self.way);
        self.placed.set(Some(t));
        t
    }

    /// Works out its settings anew, given those of what holds it. Whether they changed.
    pub fn fill(&mut self, around: &Values) -> bool {
        if self.clip.scene.settings.is_empty() { return false }
        let mut values = settings::values(&self.clip.scene, &self.shape, around);
        values.extend(self.own.iter().map(|(n, v)| (n.clone(), v.clone())));
        let changed = values != self.values;
        self.values = values;
        changed
    }

    /// The frames of one of its labels, or what is wrong with that.
    pub fn part(&self, label: &str) -> Result<RangeInclusive<u32>, String> {
        let clip = &self.clip.scene;
        play::part(clip, label).ok_or_else(|| format!("{} has no label \"{label}\". It has {}.", self.file, listed(clip.labels.iter().map(|l| l.name.as_str()))))
    }

    /// Plays from somewhere, or goes there and stands. What is in it has to be looked at then.
    pub fn start(&mut self, from: From, how: How) -> Result<(), String> {
        if let Some(then) = &how.then { self.part(then)?; }
        let (was, end) = (self.beat.now.frame, self.clip.scene.length.max(1));
        let (label, first, last, frame) = match from {
            From::Here => (None, 1, end, was),
            From::Frame(f) => (None, 1, end, f.clamp(1, end)),
            From::Label(l) => { let p = self.part(&l)?; (Some(l), *p.start(), *p.end(), *p.start()) }
        };
        self.clock = Clock::Code(Run { label, first, last, frame, once: how.once || how.then.is_some(), then: how.then, on: how.run, had: 0.0, steps: 0, used: 0 });
        (self.beat.now.frame, self.beat.rest, self.beat.last, self.beat.over) = (frame, 0.0, false, false);
        if frame != was { (self.moved, self.leapt, self.jumped, self.stale) = (0, false, true, true); }
        Ok(())
    }

    /// Moves its clock on by a step, or only puts it right. "holder" has done so before; a scene has none.
    pub fn tick(&mut self, holder: Option<&Node>, go: bool, step: u32, ear: &mut Ear) {
        let (was, go) = (self.beat, go && !self.fresh);
        let clip = self.clip.scene.clone();
        let own = self.shape.play == Play::Own;
        self.jumped = false;
        if own && matches!(self.clock, Clock::Holder) && let Some(h) = holder { self.let_go(h); }
        self.beat = match (&mut self.clock, holder) {
            (Clock::Code(run), _) => {
                let left = if go { run.due(clip.fps, step) } else { 0 };
                (self.beat.rest, self.moved, self.leapt) = (run.rest(clip.fps, step), 0, false);
                self.go_on(left, step, ear);
                if self.beat.now.frame != was.now.frame { self.stale = true; }
                return
            }
            (Clock::Free { steps, had }, holder) => {
                // One that fades in begins to move on its first key.
                if go && (holder.is_none() || self.since != Since::Still) { *steps += 1; }
                let time = *had + worth(*steps, clip.fps, step);
                match holder {
                    // A scene has no part to begin in.
                    None => { let passed = (time + 1e-6) as u32; Beat { rest: (time - passed as f64).max(0.0), ..Now { frame: passed % clip.length.max(1) + 1, passed, fps: clip.fps }.into() } }
                    Some(_) if own => play::after(&self.shape, &clip, time),
                    Some(h) => play::beat(&self.shape, &clip, self.since, &h.beat),
                }
            }
            (Clock::Holder, Some(h)) => { self.jumped = h.jumped; play::beat(&self.shape, &clip, self.since, &h.beat) }
            (Clock::Holder, None) => was,
        };
        self.moved = if self.fresh { 0 } else { self.beat.now.passed.saturating_sub(was.now.passed) };
        self.leapt = self.beat.now.passed < was.now.passed || self.moved == 0 && self.beat.now.frame != was.now.frame;
        // One that is held stands still, so it comes to no frame.
        if !clip.calls.is_empty() && self.shape.play != Play::Hold { self.meet(was.now, go, holder, step, ear); }
        if !self.is_coded() && own && !self.fresh && self.beat.over && !was.over { ear.news.push(News::End { id: ear.id, label: None }); }
        if self.beat.now.frame != was.now.frame { self.stale = true; }
    }

    /// Moves a timeline that code plays on by so many frames, and runs the calls on each.
    fn go_on(&mut self, left: u32, step: u32, ear: &mut Ear) {
        let clip = self.clip.scene.clone();
        for _ in 0..left {
            let Clock::Code(run) = &mut self.clock else { return };
            if !run.next(&clip, |label| ear.news.push(News::End { id: ear.id, label })) { break }
            let stood = run.frame == self.beat.now.frame;
            self.beat.now.frame = run.frame;
            self.beat.now.passed = self.beat.now.passed.wrapping_add(1);
            self.moved += 1;
            if !stood { self.arrive(ear); }
        }
        if let Clock::Code(run) = &self.clock { self.beat = Beat { rest: run.rest(clip.fps, step), ..self.beat.now.into() }; }
    }

    /// Runs the calls on the frames that a timeline without code has come to since "was". One of them may play it from
    /// somewhere else, and it goes on from there for the rest of the step.
    fn meet(&mut self, was: Now, go: bool, holder: Option<&Node>, step: u32, ear: &mut Ear) {
        let now = self.beat.now;
        let from = if self.fresh {
            // It may have appeared a few frames ago. Longer than its holder has moved means that it was jumped to.
            let late = holder.map_or(0.0, |h| (if h.fresh { h.beat.now.passed } else { h.moved } as f64 + h.beat.rest) * now.fps as f64 / h.beat.now.fps as f64);
            if now.passed as f64 <= late + 0.001 { 0 } else { now.passed }
        } else if now == was { return } else if go && !self.leapt && !self.jumped { was.passed + 1 } else { now.passed };
        let mut shown = if self.fresh { 0 } else { was.frame };
        for passed in from..=now.passed {
            let frame = match holder { None => passed % self.clip.scene.length.max(1) + 1, Some(_) => play::frame_after(&self.shape, &self.clip.scene, passed) };
            if frame == shown { continue }
            shown = frame;
            self.beat.now.frame = frame;
            self.arrive(ear);
            if self.is_coded() { return self.go_on(now.passed - passed, step, ear) }
        }
    }

    /// Lets it count by itself although its holder stands, as what is in a menu does while the game is paused.
    pub fn set_free(&mut self) {
        if self.shape.play == Play::Own && matches!(self.clock, Clock::Holder) { self.clock = Clock::Free { steps: 0, had: self.beat.now.passed as f64 + self.beat.rest }; }
    }

    /// Lets it count by itself when its holder's clock does not say any more how long it has been there: code has played
    /// or stopped the holder, or a setting has just put this clip here.
    fn let_go(&mut self, holder: &Node) {
        let ratio = self.clip.scene.fps as f64 / holder.clip.scene.fps as f64;
        if !self.fresh {
            if holder.is_coded() { self.clock = Clock::Free { steps: 0, had: self.beat.now.passed as f64 + self.beat.rest }; }
            return
        }
        let age = self.since.age(holder.beat.now);
        if holder.is_coded() {
            // The frame it appears on may be a little behind the one that shows.
            let late = match self.since { Since::Frame(_) if holder.moved > 0 => age.min(holder.moved) as f64 + holder.beat.rest, _ => 0.0 };
            self.clock = Clock::Free { steps: 0, had: late * ratio };
        } else if !holder.fresh && !holder.leapt && (holder.holder == 0 && holder.deep == 0 || holder.shape.play == Play::Own) && age > holder.moved {
            self.clock = Clock::Free { steps: 0, had: 0.0 };
        }
    }
}
