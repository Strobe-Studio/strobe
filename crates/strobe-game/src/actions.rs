//! What happens without code, on frames and when something is pressed.
//!
//! What moves a timeline happens on the frame itself, so nothing after it is shown. The rest waits until all timelines
//! have moved on.
use crate::node::{Clock, Node};
use crate::world::{From, How, Id, News, World};
use strobe_player::{Action, play};

/// More jumps than this in one step go round without end.
const JUMPS: u32 = 100;

/// Something from a frame that is told once all timelines have moved on.
pub(crate) enum Due { Act(Id, Action), Trouble(String) }

/// Where a node tells what happens to it.
pub(crate) struct Ear<'a> { pub id: Id, pub news: &'a mut Vec<News>, pub due: &'a mut Vec<Due>, pub jumps: u32 }

fn go(run: bool) -> How { How { run, ..How::default() } }

impl Node {
    /// Runs the calls of the frame it has just come to, and of those they send it to.
    pub fn arrive(&mut self, ear: &mut Ear) {
        if self.clip.scene.calls.is_empty() { return }
        let clip = self.clip.scene.clone();
        loop {
            let at = self.beat.now.frame;
            let mut then = None;
            for c in clip.calls.iter().filter(|c| c.at == at) {
                match &c.action {
                    Action::Stop(_) => then = Some((From::Here, false)),
                    Action::Play(l) => match self.part(l) { Ok(_) => then = Some((From::Label(l.clone()), true)), Err(e) => ear.due.push(Due::Trouble(e)) },
                    Action::Goto(l) if play::part(&clip, l).is_some() => then = Some((From::Label(l.clone()), false)),
                    other => ear.due.push(Due::Act(ear.id, other.clone())),
                }
            }
            let Some((from, run)) = then else { return };
            // The part of a frame that has passed is not lost on the way.
            let rest = self.beat.rest;
            if self.start(from, go(run)).is_err() { return }
            if run && let Clock::Code(r) = &mut self.clock { (r.had, self.beat.rest) = (rest, rest); }
            let now = self.beat.now.frame;
            if now == at { return }
            ear.jumps += 1;
            if ear.jumps > JUMPS {
                ear.due.push(Due::Trouble(format!("{}: frame {} and frame {} send it back and forth without end.", self.file, at.min(now), at.max(now))));
                let _ = self.start(From::Here, go(false));
                return
            }
        }
    }

    /// Plays from somewhere, and runs the calls there when that is another frame.
    pub fn land(&mut self, from: From, how: How, ear: &mut Ear) -> Result<(), String> {
        let was = self.beat.now.frame;
        self.start(from, how)?;
        if self.fresh || self.beat.now.frame != was { self.arrive(ear); }
        Ok(())
    }
}

impl World {
    /// Does an action for the clip or scene that holds what it is on. "by" is the button that was pressed.
    pub(crate) fn act(&mut self, holder: Id, action: Action, by: Option<Id>) {
        let done = match action {
            Action::Stop(_) => { self.stop(holder); Ok(()) }
            Action::Play(l) => self.play(holder, From::Label(l), go(true)),
            Action::Goto(l) if self.stage.0.get(&holder).is_some_and(|n| n.part(&l).is_ok()) => self.play(holder, From::Label(l), go(false)),
            Action::Goto(name) => { self.news.push(News::Scene(name.clone())); self.wanted = Some(name); Ok(()) }
            Action::Sound(name) => { self.news.push(News::Sound { name, volume: 1.0 }); Ok(()) }
            Action::Link(address) => { self.news.push(News::Link(address)); Ok(()) }
            Action::Call(name) => { self.news.push(News::Call { id: holder, name, by }); Ok(()) }
        };
        if let Err(e) = done { self.news.push(News::Trouble(e)); }
    }

    /// Tells what the frames of this step asked for. The same trouble is told once in a scene.
    pub(crate) fn tell_due(&mut self) {
        for d in std::mem::take(&mut self.due) {
            match d {
                Due::Act(id, action) => self.act(id, action, None),
                Due::Trouble(t) => if self.told.insert(t.clone()) { self.news.push(News::Trouble(t)); }
            }
        }
    }
}
