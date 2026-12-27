//! One instance on the stage: its clock, its place, and what code has set.
use crate::world::{Files, Id};
use std::collections::HashMap;
use std::sync::Arc;
use strobe_player::play::{self, Beat, Since};
use strobe_player::{Now, Play, Scene, Shape, Values, settings};

/// What code reads and sets as a number. The order counts: code passes the number.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prop { X, Y, W, H, Scale, Turn, Alpha, Visible, Depth, Frame, Playing, Off }

impl Prop {
    pub(crate) const COUNT: usize = 12;
    /// As people write it.
    pub fn word(self) -> &'static str { ["x", "y", "w", "h", "scale", "turn", "alpha", "visible", "depth", "frame", "playing", "off"][self as usize] }
}

/// A scene or clip that was read, and whether there are instances in it.
#[derive(Clone)]
pub(crate) struct Clip { pub scene: Arc<Scene>, pub holds: bool }

/// The clips read so far. None: it could not be read, which was told.
#[derive(Default)]
pub(crate) struct Shelf(HashMap<String, Option<Clip>>);

impl Shelf {
    /// A clip, and what is wrong the first time it cannot be read.
    pub fn get(&mut self, files: &mut dyn Files, path: &str) -> Result<Clip, Option<String>> {
        if let Some(known) = self.0.get(path) { return known.clone().ok_or(None) }
        let read = files.scene(path).map(|scene| { let holds = scene.instances().next().is_some(); Clip { scene, holds } });
        self.0.insert(path.into(), read.as_ref().ok().cloned());
        read.map_err(Some)
    }

    /// The files that are not among these, sorted.
    pub fn beyond(&self, known: &HashMap<String, Arc<Scene>>, but: &str) -> Vec<String> {
        let mut out: Vec<String> = self.0.iter().filter(|(f, c)| c.is_some() && *f != but && !known.contains_key(*f)).map(|(f, _)| f.clone()).collect();
        out.sort();
        out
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
    /// Steps since it began to play, and how many whole frames of them are used.
    pub steps: u64, pub used: u64 }

/// The frames that so many steps are worth. Counted from the start each time, so nothing is lost to rounding.
fn worth(steps: u64, fps: f32, step: u32) -> f64 { steps as f64 * fps as f64 / step as f64 }

impl Run {
    /// One step. Gives how many frames it passed, and says when a part that plays once is over.
    fn go(&mut self, clip: &Scene, step: u32, mut ended: impl FnMut(Option<String>)) -> u32 {
        if !self.on { return 0 }
        self.steps += 1;
        let whole = (worth(self.steps, clip.fps, step) + 1e-6) as u64;
        let passed = (whole - self.used) as u32;
        self.used = whole;
        let mut left = passed;
        if self.once {
            let ahead = self.last - self.frame;
            if left <= ahead { self.frame += left; return passed }
            ended(self.label.clone());
            self.once = false;
            let Some((label, part)) = self.then.take().and_then(|l| play::part(clip, &l).map(|p| (l, p))) else {
                (self.frame, self.on) = (self.last, false);
                return ahead
            };
            left -= ahead + 1;
            (self.label, self.first, self.last, self.frame) = (Some(label), *part.start(), *part.end(), *part.start());
        }
        self.frame = self.first + (self.frame - self.first + left) % (self.last - self.first + 1);
        passed
    }

    fn rest(&self, fps: f32, step: u32) -> f64 { if self.on { (worth(self.steps, fps, step) - self.used as f64).max(0.0) } else { 0.0 } }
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
    /// What code has set: one bit for each Prop, and the numbers.
    pub bits: u16,
    pub kept: [f64; Prop::COUNT],
    /// The settings that code has set, and all of them as they are.
    pub own: Values,
    pub values: Values,
    /// Back to front, as the file has them, and the same by the id of their shape.
    pub children: Vec<Id>,
    pub by: HashMap<String, Vec<Id>>,
    /// Code has moved or shown one of its children, so drawing has to ask.
    pub arranged: bool,
    /// It has appeared in this step.
    pub fresh: bool,
    /// What its layers show may have changed.
    pub stale: bool,
    /// The last time it was found on a layer of its holder.
    pub seen: u64,
}

impl Node {
    pub fn new(file: String, holder: Id, clip: Clip, deep: usize, shape: Shape) -> Node {
        let now = Now { frame: 1, passed: 0, fps: clip.scene.fps };
        Node { file, holder, clip, deep, shape, layer: String::new(), hidden: false, key: 0, since: Since::Still, list: 0, clock: Clock::Holder, beat: now.into(), moved: 0, leapt: false, bits: 0, kept: [0.0; Prop::COUNT], own: Values::new(), values: Values::new(), children: vec![], by: HashMap::new(), arranged: false, fresh: true, stale: true, seen: 0 }
    }

    pub fn is_coded(&self) -> bool { matches!(self.clock, Clock::Code(_)) }

    pub fn keep(&mut self, what: Prop, to: f64) { self.bits |= 1 << what as u8; self.kept[what as usize] = to; }
    pub fn kept(&self, what: Prop) -> Option<f64> { (self.bits & 1 << what as u8 != 0).then(|| self.kept[what as usize]) }
    pub fn visible(&self) -> bool { self.kept(Prop::Visible).map_or(!self.hidden, |v| v != 0.0) }

    /// A shape of the timeline with what code has set put over it.
    pub fn dress(&self, s: &Shape) -> Shape {
        let mut s = s.clone();
        if self.bits == 0 { return s }
        let [px, py] = s.pivot.unwrap_or([0.5; 2]).map(f64::from);
        // The pivot stays where it is when only the size is set.
        let (x, y) = (s.x as f64 + s.w as f64 * px, s.y as f64 + s.h as f64 * py);
        let get = |what, or| self.kept(what).unwrap_or(or);
        let (x, y, w, h) = (get(Prop::X, x), get(Prop::Y, y), get(Prop::W, s.w as f64), get(Prop::H, s.h as f64));
        (s.x, s.y, s.w, s.h) = ((x - w * px) as f32, (y - h * py) as f32, w as f32, h as f32);
        if let Some(t) = self.kept(Prop::Turn) { s.rot = t as f32; }
        if let Some(a) = self.kept(Prop::Alpha) { s.opacity = a as f32; }
        s
    }

    /// Its size now, which a clip with pins is laid out for.
    pub fn size(&self) -> [f64; 2] { [self.kept(Prop::W).unwrap_or(self.shape.w as f64), self.kept(Prop::H).unwrap_or(self.shape.h as f64)] }

    /// Works out its settings anew, given those of what holds it. Whether they changed.
    pub fn fill(&mut self, around: &Values) -> bool {
        if self.clip.scene.settings.is_empty() { return false }
        let mut values = settings::values(&self.clip.scene, &self.shape, around);
        values.extend(self.own.iter().map(|(n, v)| (n.clone(), v.clone())));
        let changed = values != self.values;
        self.values = values;
        changed
    }

    /// Moves its clock on by a step, or only puts it right. "holder" has done so before; a scene has none.
    pub fn tick(&mut self, holder: Option<&Node>, go: bool, step: u32, mut ended: impl FnMut(Option<String>)) {
        let (was, go) = (self.beat, go && !self.fresh);
        let clip = self.clip.scene.clone();
        let own = self.shape.play == Play::Own;
        if own && matches!(self.clock, Clock::Holder) && let Some(h) = holder { self.let_go(h); }
        self.beat = match (&mut self.clock, holder) {
            (Clock::Code(run), _) => {
                self.moved = if go { run.go(&clip, step, &mut ended) } else { 0 };
                Beat { rest: run.rest(clip.fps, step), ..Now { frame: run.frame, passed: was.now.passed.wrapping_add(self.moved), fps: clip.fps }.into() }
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
            (Clock::Holder, Some(h)) => play::beat(&self.shape, &clip, self.since, &h.beat),
            (Clock::Holder, None) => was,
        };
        if !self.is_coded() {
            self.moved = if self.fresh { 0 } else { self.beat.now.passed.saturating_sub(was.now.passed) };
            if own && !self.fresh && self.beat.over && !was.over { ended(None); }
        }
        self.leapt = !self.is_coded() && (self.beat.now.passed < was.now.passed || self.moved == 0 && self.beat.now.frame != was.now.frame);
        if self.beat.now.frame != was.now.frame { self.stale = true; }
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
