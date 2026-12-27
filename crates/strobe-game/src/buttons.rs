//! Buttons, and everything else that reacts to the mouse and to fingers.
use crate::actions::Ear;
use crate::input::Finger;
use crate::node::Node;
use crate::world::{From, How, Id, News, World};
use strobe_player::hit;

/// The mouse or a finger, as it was last. While it is down on something, nothing else reacts to it.
#[derive(Clone, Debug)]
pub(crate) struct Hand { last: Finger,
    /// What it is on.
    on: Option<Id>,
    /// What it went down on.
    holds: Option<Id> }

impl Hand {
    pub fn forget(&mut self, id: Id) { for h in [&mut self.on, &mut self.holds] { h.take_if(|h| *h == id); } }
    pub fn forget_all(&mut self) { (self.on, self.holds) = (None, None); }
}

impl Node {
    pub(crate) fn reacts(&self) -> bool { !self.off() && (self.button || self.listens || self.shape.press.is_some()) }
}

impl World {
    /// Whether code listens to the pointer on an instance, which then reacts as a button does.
    pub fn listen(&mut self, id: Id, on: bool) { if let Some(n) = self.stage.0.get_mut(&id) { n.listens = on; } }

    /// Takes in what the mouse and the fingers did, one after the other.
    pub(crate) fn point(&mut self, fingers: &[Finger]) {
        for f in fingers { self.finger(*f); }
        // Things may have moved under those that did nothing.
        let still: Vec<Finger> = self.hands.iter().map(|h| h.last).filter(|l| !fingers.iter().any(|f| f.id == l.id)).collect();
        for f in still { self.finger(f); }
    }

    fn finger(&mut self, f: Finger) {
        let i = self.hands.iter().position(|h| h.last.id == f.id).unwrap_or_else(|| {
            self.hands.push(Hand { last: Finger { down: false, ..f }, on: None, holds: None });
            self.hands.len() - 1
        });
        let under = if f.here || f.touch { self.under([f.x, f.y]) } else { None };
        // What does not react any more is forgotten without a word.
        let reacts = |id: &Id| self.stage.0.get(id).is_some_and(|n| n.reacts());
        let h = &mut self.hands[i];
        (h.on, h.holds) = (h.on.filter(reacts), h.holds.filter(reacts));
        let (began, ended, was) = (f.down && !h.last.down, !f.down && h.last.down, h.on);
        h.last = f;
        if began { h.holds = under; }
        h.on = if h.holds.is_some() { under.filter(|u| h.holds == Some(*u)) } else { under };
        let on = h.on;
        self.hover(f, was, on);
        if !began && !ended { return }
        let held = self.hands[i].holds;
        if ended {
            self.hands[i].holds = None;
            // A finger that is lifted is on nothing, and the mouse may be on something else than what it held.
            let next = if f.touch { None } else { under };
            if f.touch { self.hands.remove(i); } else { self.hands[i].on = next; }
            if let Some(id) = held { self.show(id); self.news.push(News::Release(id)); }
            self.hover(f, on, next);
            if let Some(id) = held.filter(|h| on == Some(*h)) { self.press(id); }
        } else if let Some(id) = held { self.show(id); }
    }

    /// Tells what the mouse has left and come to. A finger only touches.
    fn hover(&mut self, f: Finger, was: Option<Id>, on: Option<Id>) {
        if was == on { return }
        if !f.touch { self.news.extend(was.map(News::Out).into_iter().chain(on.map(News::Over))); }
        for id in [was, on].into_iter().flatten() { self.show(id); }
    }

    fn press(&mut self, id: Id) {
        self.news.push(News::Press(id));
        if let Some(n) = self.stage.0.get(&id) && let Some(action) = n.shape.press.clone() { let holder = n.holder; self.act(holder, action, Some(id)); }
    }

    /// What reacts at a point of the scene: the front one, and with a menu open only what is in that.
    fn under(&mut self, p: [f32; 2]) -> Option<Id> {
        if !self.stage.0.values().any(|n| n.reacts()) { return None }
        let World { files, shelf, stage, .. } = self;
        let root = &stage.0[&0];
        if !root.visible() || root.kept(crate::Prop::Alpha).is_some_and(|a| a <= 0.0) { return None }
        let library = shelf.library(&mut **files, &root.file);
        let front = |is: &mut dyn FnMut(&hit::Spot) -> bool| hit::front(stage, &root.clip.scene, root.beat.now, &root.own, &library, p, is);
        let menu = if stage.0.values().any(|n| n.clip.scene.menu) { front(&mut |s| stage.0[&s.id].clip.scene.menu) } else { None };
        front(&mut |s| stage.0[&s.id].reacts() && menu.is_none_or(|m| stage.is_in(s.id, m)) && s.is_hit())
    }

    /// Brings a button into the state it should have now.
    fn show(&mut self, id: Id) { if self.settle(id) { self.redo(id); } }

    /// Code or the timeline has switched something on or off. True when it now shows another part.
    pub(crate) fn switched(&mut self, id: Id) -> bool {
        for h in &mut self.hands { h.forget(id); }
        self.settle(id)
    }

    /// Plays the part for a button's state when that is another one. What is in it has to be looked at then.
    fn settle(&mut self, id: Id) -> bool {
        let Some(n) = self.stage.0.get_mut(&id).filter(|n| n.button) else { return false };
        let has = |label: &str| n.clip.scene.labels.iter().any(|l| l.name == label);
        let on = |h: &Hand| h.on == Some(id);
        // One that slid off while it is down still shows that it is held.
        let part = if n.off() { if has("off") { "off" } else { "up" } }
            else if self.hands.iter().any(|h| on(h) && h.holds == Some(id)) { if has("down") { "down" } else { n.shows } }
            else if has("over") && self.hands.iter().any(|h| !h.last.touch && (on(h) || h.holds == Some(id))) { "over" }
            else { "up" };
        if n.shows == part { return false }
        n.shows = part;
        let how = How { run: true, ..How::default() };
        n.land(From::Label(part.into()), how, &mut Ear { id, news: &mut self.news, due: &mut self.due, jumps: 0 }).is_ok()
    }
}
