//! The running game: one at a time, on a thread of its own, and the view that shows it.
//!
//! The thread steps and paints, the view draws the newest finished picture. They meet at the desk, which is never
//! locked while the game steps or paints.
use crate::stage::{AROUND, Sheet};
use nsh_core::JsonValue;
use nsh_gpu::{GpuContext, GpuFrame, GpuRenderer, GpuWaker};
use serde_json::{Value, json};
use std::any::Any;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Condvar, Mutex, MutexGuard};
use std::thread::{Builder, JoinHandle};
use std::time::{Duration, Instant};
use strobe_core::{Live, Project};
use strobe_game::{Files, Input, News, World};
use strobe_player::format::color;
use strobe_player::{Kind, Painter, Shape};

/// Steps in a second.
const RATE: u32 = 60;
/// A gap longer than this is not caught up.
const GAP: Duration = Duration::from_millis(250);

/// A finished picture and the colour around it. "of" is the game it belongs to.
struct Picture { painter: Painter, back: [f32; 3], of: u64 }

struct Desk {
    // What the game is asked to do.
    end: bool, paused: bool, again: bool, more: u32, redraw: bool,
    /// The view's size in pixels, once there is one.
    size: Option<(u32, u32)>,
    // What the game tells.
    on: bool, scene: String, step: u64, used: f64, trouble: Option<String>,
    // Pictures on their way to the view, and painters on their way back.
    newest: Option<Picture>, spare: Vec<Painter>, waker: Option<GpuWaker>,
    /// Goes up with every start.
    game: u64,
}

static DESK: Mutex<Desk> = Mutex::new(Desk { end: false, paused: false, again: false, more: 0, redraw: false, size: None, on: false, scene: String::new(), step: 0, used: 0.0, trouble: None, newest: None, spare: vec![], waker: None, game: 0 });
/// Wakes the game's thread when something was asked.
static ASKED: Condvar = Condvar::new();
static THREAD: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);
fn desk() -> MutexGuard<'static, Desk> { DESK.lock().unwrap_or_else(|e| e.into_inner()) }
fn thread() -> MutexGuard<'static, Option<JoinHandle<()>>> { THREAD.lock().unwrap_or_else(|e| e.into_inner()) }

#[derive(Clone, Copy, serde::Deserialize)]
#[serde(tag = "do", rename_all = "lowercase", deny_unknown_fields)]
pub enum Act { Stop, Pause, Go, Step, Restart }

/// Starts a game and waits until its scene was read.
pub fn start(project: Project, scene: String) -> Result<(), String> {
    let mut thread = thread();
    end(&mut thread);
    let game = {
        let mut d = desk();
        (d.end, d.paused, d.again, d.more, d.redraw) = (false, false, false, 0, true);
        (d.on, d.step, d.used, d.trouble, d.newest) = (false, 0, 0.0, None, None);
        d.scene = scene.clone();
        d.game += 1;
        d.game
    };
    let (ready, opened) = channel();
    let run = move || {
        let end = catch_unwind(AssertUnwindSafe(|| play(Live::new(project), &scene, game, ready)));
        let mut d = desk();
        d.on = false;
        if let Err(e) = end { d.trouble = Some(format!("The game crashed: {}", said(&*e))); }
    };
    let handle = Builder::new().name("strobe-game".into()).spawn(run).map_err(|e| format!("The game's thread did not start: {e}"))?;
    let answer = opened.recv().unwrap_or_else(|_| Err(desk().trouble.clone().unwrap_or("The game did not start.".into())));
    if answer.is_ok() { *thread = Some(handle); } else { let _ = handle.join(); }
    answer
}

/// What a panic said.
fn said(e: &(dyn Any + Send)) -> &str { e.downcast_ref::<String>().map(String::as_str).or(e.downcast_ref::<&str>().copied()).unwrap_or("no reason given") }

/// Ends the game. When it returns, its thread is gone.
pub fn stop() { end(&mut thread()); }

fn end(thread: &mut Option<JoinHandle<()>>) {
    let Some(t) = thread.take() else { return };
    desk().end = true;
    ASKED.notify_all();
    let _ = t.join();
    let mut d = desk();
    (d.on, d.newest) = (false, None);
}

pub fn act(what: Act) {
    if let Act::Stop = what { return stop() }
    let mut d = desk();
    if !d.on { return }
    match what {
        Act::Stop => {}
        Act::Pause => d.paused = true,
        Act::Go => d.paused = false,
        Act::Step => { d.paused = true; d.more += 1; }
        Act::Restart => (d.again, d.paused, d.more) = (true, false, 0),
    }
    ASKED.notify_all();
}

pub fn state() -> Value {
    let d = desk();
    json!({ "on": d.on, "paused": d.paused, "scene": d.scene, "step": d.step, "used": (d.used * 1000.0).round() / 1000.0, "trouble": d.trouble })
}

/// What the thread does next.
enum Next { End, Again, Step, Paint }

/// Waits until there is something to do. "due" is when the next step is, or None after a time without steps.
fn next(due: &mut Option<Instant>, every: Duration, stuck: bool) -> Next {
    let mut d = desk();
    loop {
        if d.end { return Next::End }
        if std::mem::take(&mut d.again) { return Next::Again }
        // Nothing could be opened: only another start helps.
        if stuck { d = ASKED.wait(d).unwrap_or_else(|e| e.into_inner()); continue }
        if d.paused {
            *due = None;
            if d.more > 0 { d.more -= 1; return Next::Step }
            if std::mem::take(&mut d.redraw) { return Next::Paint }
            d = ASKED.wait(d).unwrap_or_else(|e| e.into_inner());
            continue
        }
        let now = Instant::now();
        let mut at = *due.get_or_insert(now);
        if now.saturating_duration_since(at) > GAP { at = now; }
        *due = Some(at);
        if now >= at { *due = Some(at + every); return Next::Step }
        d = ASKED.wait_timeout(d, at - now).unwrap_or_else(|e| e.into_inner()).0;
    }
}

/// The game itself, until it is asked to end.
fn play(live: Live, scene: &str, game: u64, ready: Sender<Result<(), String>>) {
    let open = || {
        let mut files = live.again();
        // First, so the pictures are there before time begins to count.
        files.library(scene);
        World::open(Box::new(files), scene, RATE)
    };
    let every = Duration::from_secs(1) / RATE;
    let mut due = None;
    let mut world = match open() {
        Ok(w) => Some(w),
        Err(e) => { let _ = ready.send(Err(e)); return }
    };
    desk().on = true;
    let _ = ready.send(Ok(()));
    if let Some(w) = &mut world { tell(w, &live); }
    loop {
        let next = next(&mut due, every, world.is_none());
        let began = Instant::now();
        match next {
            Next::End => return,
            Next::Again => {
                { let mut d = desk(); (d.step, d.used, d.trouble, d.redraw) = (0, 0.0, None, true); }
                due = None;
                world = match open() { Ok(w) => Some(w), Err(e) => { desk().trouble = Some(e); None } };
                if let Some(w) = &mut world { tell(w, &live); }
            }
            Next::Paint => if let Some(w) = &mut world { paint(w, game); }
            Next::Step => if let Some(w) = &mut world {
                w.step(&Input::default());
                tell(w, &live);
                paint(w, game);
                let used = began.elapsed().as_secs_f64() * RATE as f64;
                let mut d = desk();
                d.step += 1;
                // Smoothed, so it can be read.
                d.used = if d.step == 1 { used } else { d.used * 0.9 + used * 0.1 };
            }
        }
    }
}

/// Passes on what went wrong.
fn tell(world: &mut World, live: &Live) {
    let last = world.news().into_iter().rev().find_map(|n| if let News::Trouble(t) = n { Some(t) } else { None });
    let mut d = desk();
    // An action may have opened another scene.
    if d.scene != world.file() { d.scene = world.file().into(); }
    if last.is_some() { d.trouble = last; } else if d.trouble.is_none() { d.trouble = live.problems().into_iter().next(); }
}

fn paint(world: &mut World, game: u64) {
    let (size, spare) = { let mut d = desk(); d.redraw = false; (d.size, d.spare.pop()) };
    let Some((w, h)) = size.map(|(w, h)| (w as f32, h as f32)) else { return };
    let mut painter = spare.unwrap_or_default();
    world.paint(&mut painter, w, h);
    let scene = world.scene();
    let [r, g, b, a] = color(&scene.background).unwrap_or([1.0; 4]);
    let back = [0, 1, 2].map(|i| [r, g, b][i] * a + AROUND[i] * (1.0 - a));
    // What is outside the scene does not show in the bars.
    let [sw, sh] = scene.size;
    let scale = (w / sw).min(h / sh);
    let (x, y) = ((w / scale - sw) / 2.0, (h / scale - sh) / 2.0);
    for (at, size) in [([-x, -y], [x, sh + y * 2.0]), ([sw, -y], [x, sh + y * 2.0]), ([0.0, -y], [sw, y]), ([0.0, sh], [sw, y])] {
        if size[0] > 0.01 && size[1] > 0.01 { painter.fill(&Shape::new("", Kind::Rect, at[0], at[1], size[0], size[1]).path(), [back[0], back[1], back[2], 1.0]); }
    }
    let waker = {
        let mut d = desk();
        if let Some(old) = d.newest.replace(Picture { painter, back, of: game }) { d.spare.push(old.painter); }
        d.waker.clone()
    };
    if let Some(w) = waker { w.wake(); }
}

/// The view: the newest picture of the game, as large as fits.
#[derive(Default)]
pub struct Surface { sheet: Sheet, shows: Option<Picture>, points: Vec<[f32; 2]> }

impl Surface { pub fn new() -> Self { Self::default() } }

impl GpuRenderer for Surface {
    fn prepare(&mut self, cx: &GpuContext<'_>) { let mut d = desk(); (d.waker, d.redraw) = (Some(cx.waker()), true); ASKED.notify_all(); }
    fn set_prop(&mut self, _: &str, _: Option<&JsonValue>) {}

    fn render(&mut self, frame: &mut GpuFrame<'_>) {
        let size = (frame.width().max(1), frame.height().max(1));
        {
            let mut d = desk();
            if d.size != Some(size) { (d.size, d.redraw) = (Some(size), true); ASKED.notify_all(); }
            if let Some(new) = d.newest.take() {
                self.points.clear();
                self.points.extend(new.painter.mesh.vertices.iter().map(|v| v.pos));
                if let Some(old) = self.shows.replace(new) { d.spare.push(old.painter); }
            }
            // The game before this one is over.
            if self.shows.as_ref().is_some_and(|p| p.of != d.game) { self.shows = None; }
        }
        match &mut self.shows {
            Some(p) => {
                // Drawing moves the points, and while the game is paused the same picture is drawn again.
                for (v, at) in p.painter.mesh.vertices.iter_mut().zip(&self.points) { v.pos = *at; }
                self.sheet.draw(frame, p.back, &mut p.painter);
            }
            None => { let mut empty = Painter::new(); empty.begin([0.0, 0.0], 1.0); self.sheet.draw(frame, AROUND, &mut empty); }
        }
    }
}

/// There is one desk, so tests that use it run one after the other.
#[cfg(test)]
pub(crate) fn alone() -> MutexGuard<'static, ()> { static ALONE: Mutex<()> = Mutex::new(()); ALONE.lock().unwrap_or_else(|e| e.into_inner()) }

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    const SCENE: &str = "scenes/scene-1.scene.json";

    struct Dir(PathBuf);
    impl Dir {
        fn new(name: &str) -> Dir { let d = std::env::temp_dir().join(format!("strobe-game-{name}-{}", std::process::id())); std::fs::create_dir_all(&d).unwrap(); Dir(d) }
        fn project(&self) -> Project { Project::create(&self.0.to_string_lossy()).unwrap() }
    }
    impl Drop for Dir { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }

    fn until(what: impl Fn(&Value) -> bool) -> Value {
        let end = Instant::now() + Duration::from_secs(10);
        loop {
            let s = state();
            if what(&s) { return s }
            assert!(Instant::now() < end, "{s}");
            std::thread::sleep(Duration::from_millis(2));
        }
    }
    fn step(s: &Value) -> u64 { s["step"].as_u64().unwrap() }

    /// The threads of games in this program.
    #[cfg(target_os = "linux")]
    fn threads() -> usize {
        std::fs::read_dir("/proc/self/task").unwrap().flatten().filter(|t| std::fs::read_to_string(t.path().join("comm")).is_ok_and(|n| n.trim() == "strobe-game")).count()
    }

    /// The system lists a thread for a moment after it was joined. One that stays is a mistake.
    #[cfg(target_os = "linux")]
    fn only(n: usize) {
        let end = Instant::now() + Duration::from_secs(2);
        while threads() != n { assert!(Instant::now() < end, "{} threads, not {n}", threads()); std::thread::yield_now(); }
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn a_thousand_starts_and_stops_leave_no_thread() {
        let _alone = alone();
        let dir = Dir::new("many");
        let p = dir.project();
        for _ in 0..1000 {
            start(p.clone(), SCENE.into()).unwrap();
            assert_eq!(state()["on"], true);
            only(1);
            act(Act::Stop);
            assert_eq!(state()["on"], false);
        }
        // One that is started over another ends that one.
        for _ in 0..10 { start(p.clone(), SCENE.into()).unwrap(); }
        only(1);
        stop();
        only(0);
    }

    #[test]
    fn it_pauses_steps_and_starts_again() {
        let _alone = alone();
        let dir = Dir::new("acts");
        let began = Instant::now();
        start(dir.project(), SCENE.into()).unwrap();
        let s = until(|s| step(s) >= 30);
        // Never faster than the clock.
        assert!(step(&s) as f64 <= began.elapsed().as_secs_f64() * RATE as f64 + 1.0, "{s}");
        act(Act::Pause);
        std::thread::sleep(Duration::from_millis(50));
        let still = step(&state());
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(step(&state()), still);
        act(Act::Step);
        until(|s| step(s) == still + 1 && s["paused"] == true);
        // The time it stood is not caught up.
        act(Act::Go);
        std::thread::sleep(Duration::from_millis(60));
        assert!(step(&state()) < still + 12, "{}", state());
        act(Act::Pause);
        act(Act::Restart);
        until(|s| step(s) < still && s["paused"] == false);
        stop();
        assert_eq!(state()["on"], false);
    }

    #[test]
    fn what_is_wrong_is_told() {
        let _alone = alone();
        let dir = Dir::new("wrong");
        let p = dir.project();
        assert!(start(p.clone(), "scenes/none.scene.json".into()).unwrap_err().contains("scenes/none.scene.json"));
        assert_eq!(state()["on"], false);
        start(p.clone(), SCENE.into()).unwrap();
        // The scene breaks while it runs, which shows when it starts again. Mended, it goes on.
        let (good, _) = p.read(SCENE).unwrap();
        p.write(SCENE, "{", None).unwrap();
        act(Act::Restart);
        until(|s| s["trouble"].as_str().is_some_and(|t| t.contains(SCENE)));
        p.write(SCENE, &good, None).unwrap();
        act(Act::Restart);
        until(|s| s["trouble"].is_null() && step(s) > 2);
        stop();
    }
}
