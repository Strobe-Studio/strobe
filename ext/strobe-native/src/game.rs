//! The running game: one at a time, on a thread of its own, and the view that shows it.
//!
//! The thread steps and paints, the view draws the newest finished picture. They meet at the desk, which is never
//! locked while the game steps or paints. The engine of the game's code lives and ends on the game's thread.
use crate::console::Console;
use crate::input::{Waiting, What};
use crate::stage::{Sheet, around};
use nsh_core::JsonValue;
use nsh_gpu::{GpuContext, GpuFrame, GpuRenderer, GpuWaker};
use serde_json::{Value, json};
use std::any::Any;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::{Condvar, LazyLock, Mutex, MutexGuard};
use std::thread::{Builder, JoinHandle};
use std::time::{Duration, Instant};
use strobe_code::open::RATE;
use strobe_code::{Wrong, open_live};
use strobe_core::{Live, Project};
use strobe_game::quick::{Game, Halt, Kind as Say, Out, Trouble};
use strobe_game::{Files, Input, Sound, World};
use strobe_player::format::color;
use strobe_player::{Kind, Painter, Shape};
use strobe_sound::{How, Tuning};

/// A gap longer than this is not caught up.
const GAP: Duration = Duration::from_millis(250);
/// The engine of the code may use 1 MB of the stack, and what it calls comes on top.
const STACK: usize = 8 << 20;

/// How long a scene waits for its sounds to be read.
const READING: Duration = Duration::from_secs(3);

/// A finished picture and the colour around it. "of" is the game it belongs to.
struct Picture { painter: Painter, back: [f32; 3], of: u64 }

#[derive(Default)]
struct Desk {
    // What the game is asked to do.
    end: bool, paused: bool, again: bool, more: u32, redraw: bool,
    /// Stops its code wherever that is.
    halt: Halt,
    input: Waiting,
    /// The view's size in pixels, once there is one.
    size: Option<(u32, u32)>,
    // What the game tells.
    on: bool, scene: String, step: u64, used: f64, trouble: Option<String>,
    /// What kept it from starting, and the mistakes in its code that it has to get past. It stands while there are any.
    wrong: Vec<Wrong>, errors: VecDeque<Trouble>, console: Console,
    // Pictures on their way to the view, and painters on their way back.
    newest: Option<Picture>, spare: Vec<Painter>, waker: Option<GpuWaker>,
    /// Goes up with every start.
    game: u64,
}

static DESK: LazyLock<Mutex<Desk>> = LazyLock::new(Mutex::default);
/// Wakes the game's thread when something was asked.
static ASKED: Condvar = Condvar::new();
static THREAD: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);
fn desk() -> MutexGuard<'static, Desk> { DESK.lock().unwrap_or_else(|e| e.into_inner()) }
fn thread() -> MutexGuard<'static, Option<JoinHandle<()>>> { THREAD.lock().unwrap_or_else(|e| e.into_inner()) }

#[derive(Clone, Copy, serde::Deserialize)]
#[serde(tag = "do", rename_all = "lowercase", deny_unknown_fields)]
pub enum Act { Stop, Pause, Go, Step, Restart, Skip }

impl Desk {
    /// Forgets what the last game told and was told.
    fn clear(&mut self) {
        (self.step, self.used, self.trouble, self.redraw) = (0, 0.0, None, true);
        self.wrong.clear();
        self.errors.clear();
        (self.input, self.console) = Default::default();
    }
}

/// Starts a game on a thread of its own. What is wrong with it is told in the state.
pub fn start(project: Project, scene: String) -> Result<(), String> {
    let mut thread = thread();
    end(&mut thread);
    let game = {
        let mut d = desk();
        d.clear();
        // The thread begins as it does when it starts again.
        (d.end, d.paused, d.again, d.more, d.on, d.newest) = (false, false, true, 0, true, None);
        d.halt = Halt::default();
        d.scene = scene.clone();
        d.game += 1;
        d.game
    };
    let run = move || {
        let end = catch_unwind(AssertUnwindSafe(|| play(&project, &scene, game)));
        crate::speaker().end_all();
        let mut d = desk();
        d.on = false;
        match end {
            Ok(wrong) => d.wrong = wrong,
            Err(e) => d.trouble = Some(format!("The game crashed: {}", said(&*e))),
        }
    };
    let handle = Builder::new().name("strobe-game".into()).stack_size(STACK).spawn(run).map_err(|e| { desk().on = false; format!("The game's thread did not start: {e}") })?;
    *thread = Some(handle);
    Ok(())
}

/// What a panic said.
fn said(e: &(dyn Any + Send)) -> &str { e.downcast_ref::<String>().map(String::as_str).or(e.downcast_ref::<&str>().copied()).unwrap_or("no reason given") }

/// Ends the game. When it returns, its thread is gone.
pub fn stop() { end(&mut thread()); }

fn end(thread: &mut Option<JoinHandle<()>>) {
    let Some(t) = thread.take() else { return };
    { let mut d = desk(); d.end = true; d.halt.store(true, Ordering::Relaxed); }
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
        // A mistake has to be got past first.
        Act::Step => if d.errors.is_empty() { d.paused = true; d.more += 1; }
        Act::Restart => { (d.again, d.paused, d.more) = (true, false, 0); d.halt.store(true, Ordering::Relaxed); }
        Act::Skip => { d.errors.pop_front(); }
    }
    drop(d);
    ASKED.notify_all();
    still();
}

/// The sounds stand still while the game does. The desk is never locked while somebody waits for the speaker, which may
/// take long to open.
fn still() {
    let mut speaker = crate::speaker();
    let still = { let d = desk(); d.paused || !d.errors.is_empty() };
    speaker.pause(still);
}

/// Something from the mouse, a finger or a key.
pub fn input(what: What) {
    let mut d = desk();
    if !d.on { return }
    let still = !d.errors.is_empty();
    d.input.add(what, still);
}

fn at(path: &str, line: u32, column: u32, says: &str) -> Value { json!({ "path": path, "line": line, "column": column, "says": says }) }

pub fn state() -> Value {
    let voices = crate::speaker().voices();
    let mut d = desk();
    json!({
        "on": d.on, "paused": d.paused, "scene": d.scene, "step": d.step, "used": (d.used * 1000.0).round() / 1000.0, "trouble": d.trouble,
        "wrong": d.wrong.iter().map(|w| at(&w.path, w.line, w.column, &w.says)).collect::<Vec<_>>(),
        "error": d.errors.front().map(|t| at(&t.path, t.line, t.column, &t.says)), "lines": d.console.take(), "voices": voices,
    })
}

/// What the thread does next.
enum Next { End, Again, Step, Paint }

/// Waits until there is something to do. "due" is when the next step is, or None after a time without steps.
fn next(due: &mut Option<Instant>, every: Duration) -> Next {
    let mut d = desk();
    loop {
        if d.end { return Next::End }
        if std::mem::take(&mut d.again) { d.halt.store(false, Ordering::Relaxed); return Next::Again }
        let wrong = !d.errors.is_empty();
        if d.paused || wrong {
            *due = None;
            if d.more > 0 && !wrong { d.more -= 1; return Next::Step }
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

/// The sounds of a game on their way to the speaker.
struct Sounds<'a> { project: &'a Project,
    /// Files as they were when they were first needed.
    files: HashMap<String, Result<(PathBuf, String, Tuning), String>>,
    /// What the speaker calls those that it plays.
    numbers: HashMap<u32, u64>,
    /// The speaker was asked to open. Where there is none, that takes long, so it is tried and told once.
    opened: bool }

impl Sounds<'_> {
    fn new(project: &Project) -> Sounds<'_> { Sounds { project, files: HashMap::new(), numbers: HashMap::new(), opened: false } }

    fn open(&mut self) { if !std::mem::replace(&mut self.opened, true) && let Err(says) = crate::speaker().open() { warn(says); } }

    fn file(&mut self, path: &str) -> Result<(PathBuf, String, Tuning), String> {
        if let Some(f) = self.files.get(path) { return f.clone() }
        let p = self.project;
        let found = p.info(path).and_then(|(full, _)| Ok((full, p.stamp(path)?, p.tuning(path)?)));
        self.files.insert(path.into(), found.clone());
        found
    }

    /// Reads what a scene may need, and opens the speaker. It waits for that, but not without end, and not when the game is
    /// to stop. What is wrong with a file is said when it is to play.
    fn prepare(&mut self, paths: Vec<String>, halt: &Halt) {
        if paths.is_empty() { return }
        self.open();
        let mut left: Vec<_> = paths.iter().filter_map(|p| self.file(p).ok()).collect();
        let end = Instant::now() + READING;
        loop {
            { let speaker = crate::speaker(); left.retain(|(path, stamp, _)| matches!(speaker.take(path.clone(), stamp.clone()), Ok(None))); }
            if left.is_empty() || halt.load(Ordering::Relaxed) || Instant::now() > end { return }
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    fn play(&mut self, what: Sound) {
        match what {
            Sound::Start { number, path, volume, pan, speed, repeat, seed, .. } => {
                self.open();
                let ready = self.file(&path).and_then(|(full, stamp, tuning)| {
                    let mut speaker = crate::speaker();
                    let take = speaker.take(full, stamp).map_err(|e| format!("{path}: {e}"))?.ok_or_else(|| format!("{path} was not read yet when it was to play, so it was left out."))?;
                    Ok(speaker.start_one(take, How { tuning, volume, speed, pan, repeat, seed: seed.into() }))
                });
                match ready { Ok(id) => { self.numbers.insert(number, id); } Err(says) => warn(says) }
            }
            Sound::Volume { number, volume } => if let Some(id) = self.numbers.get(&number) { crate::speaker().change(*id, volume); }
            Sound::End { number, fade } => if let Some(id) = self.numbers.remove(&number) { crate::speaker().end(id, fade); }
        }
    }
}

fn warn(says: String) { desk().console.add(Say::Warn, Trouble { says, ..Default::default() }); }

/// The game itself, until it is asked to end. Answers with what kept it from starting.
fn play(project: &Project, scene: &str, number: u64) -> Vec<Wrong> {
    let live = Live::new(project.clone()).keeping();
    let halt = desk().halt.clone();
    let every = Duration::from_secs(1) / RATE;
    let mut due = None;
    let mut game: Option<Game> = None;
    let mut sounds = Sounds::new(project);
    let mut shown = String::new();
    loop {
        let next = next(&mut due, every);
        let began = Instant::now();
        match next {
            Next::End => return vec![],
            Next::Again => {
                game = None;
                sounds = Sounds::new(project);
                crate::speaker().end_all();
                { let mut d = desk(); d.clear(); d.scene = scene.into(); }
                still();
                due = None;
                let mut files = live.again();
                // First, so the pictures are there before time begins to count.
                files.library(scene);
                match open_live(project, files, scene, halt.clone()) {
                    Ok(mut g) => { sounds.prepare(g.soon(), &halt); shown = scene.into(); game = Some(g); }
                    // It was stopped on the way, and is asked to end or to start again.
                    Err(_) if halt.load(Ordering::Relaxed) => {}
                    Err(wrong) => return wrong,
                }
            }
            Next::Paint => if let Some(g) = &mut game { paint(&mut g.world(), number); }
            Next::Step => if let Some(g) = &mut game {
                let input = take(g.world().scene().size);
                let out = g.step(input);
                if halt.load(Ordering::Relaxed) { continue }
                let out = out.into_iter().filter_map(|o| match o { Out::Sound(s) => { sounds.play(s); None } o => Some(o) }).collect();
                let wrong = tell(out, g.world().file(), &live);
                if wrong { still(); }
                paint(&mut g.world(), number);
                let used = began.elapsed().as_secs_f64() * RATE as f64;
                let mut d = desk();
                d.step += 1;
                // Smoothed, so it can be read.
                d.used = if d.step == 1 { used } else { d.used * 0.9 + used * 0.1 };
                drop(d);
                // Another scene has opened, which starts in the next step.
                if g.world().file() != shown { shown = g.world().file().into(); sounds.prepare(g.soon(), &halt); }
            }
        }
    }
}

/// What came in since the last step. Without a view there is no pointer, so its size does not matter.
fn take(scene: [f32; 2]) -> Input { let mut d = desk(); let view = d.size.unwrap_or((1, 1)); d.input.take(view, scene) }

/// Passes on what a step gave. Whether the game stands at a mistake now.
fn tell(out: Vec<Out>, file: &str, live: &Live) -> bool {
    let mut d = desk();
    // An action or the code may have opened another scene.
    if d.scene != file { d.scene = file.into(); }
    for one in out {
        match one {
            Out::Line { kind, at } => d.console.add(kind, at),
            Out::Link(address) => d.console.add(Say::Log, Trouble { says: format!("A link: {address}"), ..Default::default() }),
            // Something in the files. The game goes on without it.
            Out::Trouble(t) if t.path.is_empty() => d.trouble = Some(t.says),
            Out::Trouble(t) => d.errors.push_back(t),
            Out::Sound(_) => {}
        }
    }
    if d.trouble.is_none() { d.trouble = live.problems().into_iter().next(); }
    !d.errors.is_empty()
}

fn paint(world: &mut World, game: u64) {
    let (size, spare) = { let mut d = desk(); d.redraw = false; (d.size, d.spare.pop()) };
    let Some((w, h)) = size.map(|(w, h)| (w as f32, h as f32)) else { return };
    let mut painter = spare.unwrap_or_default();
    world.paint(&mut painter, w, h);
    let scene = world.scene();
    let [r, g, b, a] = color(&scene.background).unwrap_or([1.0; 4]);
    let dark = around();
    let back = [0, 1, 2].map(|i| [r, g, b][i] * a + dark[i] * (1.0 - a));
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
            None => { let mut empty = Painter::new(); empty.begin([0.0, 0.0], 1.0); self.sheet.draw(frame, around(), &mut empty); }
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

    const SCENE: &str = "scenes/scene-1.scene.yaml";

    struct Dir(PathBuf);
    impl Dir {
        fn new(name: &str) -> Dir { let d = std::env::temp_dir().join(format!("strobe-game-{name}-{}", std::process::id())); std::fs::create_dir_all(&d).unwrap(); Dir(d) }
        fn project(&self) -> Project { Project::create(&self.0.to_string_lossy()).unwrap() }
    }
    impl Drop for Dir { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }

    fn until(mut what: impl FnMut(&Value) -> bool) -> Value {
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
        start(p.clone(), "scenes/none.scene.json".into()).unwrap();
        let s = until(|s| s["on"] == false);
        assert!(s["wrong"][0]["says"].as_str().unwrap().contains("scenes/none.scene.json"), "{s}");
        start(p.clone(), SCENE.into()).unwrap();
        until(|s| step(s) > 2);
        // The scene breaks while it runs, which shows when it starts again. Mended, it goes on.
        let (good, _) = p.read(SCENE).unwrap();
        p.write(SCENE, "{", None).unwrap();
        act(Act::Restart);
        until(|s| s["on"] == false && s["wrong"][0]["path"] == SCENE);
        p.write(SCENE, &good, None).unwrap();
        start(p.clone(), SCENE.into()).unwrap();
        until(|s| s["wrong"] == json!([]) && step(s) > 2);
        stop();
    }

    /// Gives the scene a class.
    fn code(p: &Project, body: &str) { p.write("scenes/scene-1.ts", &format!("import {{ Scene }} from \"strobe\";\nexport default class Scene1 extends Scene {{\n{body}\n}}\n"), None).unwrap(); }

    #[test]
    fn mistakes_in_the_code_stop_the_game() {
        let _alone = alone();
        let dir = Dir::new("code");
        let p = dir.project();
        code(&p, "  mood: Mood;\n}\nenum Mood { Calm");
        start(p.clone(), SCENE.into()).unwrap();
        let s = until(|s| s["on"] == false);
        assert_eq!((&s["wrong"][0]["path"], &s["wrong"][0]["line"]), (&json!("scenes/scene-1.ts"), &json!(5)), "{s}");
        code(&p, "  n = 0;\n  update() {\n    if (++this.n === 5) { console.log(\"five\"); nothing.here; }\n  }\n  start() { console.log(\"a\"); console.log(\"a\"); }");
        start(p.clone(), SCENE.into()).unwrap();
        let mut lines = vec![];
        let s = until(|s| { lines.extend(s["lines"].as_array().unwrap().iter().map(|l| format!("{} {} {}", l["says"], l["line"], l["count"]))); !s["error"].is_null() });
        assert_eq!((&s["error"]["path"], &s["error"]["line"], &s["error"]["says"], step(&s)), (&json!("scenes/scene-1.ts"), &json!(5), &json!("nothing is not defined"), 5), "{s}");
        // Both lines stand in the same place of the file but for their column.
        assert_eq!(lines, ["\"a\" 7 1", "\"a\" 7 1", "\"five\" 5 1"]);
        // It stands, also when it is told to go or to take a step.
        for a in [Act::Go, Act::Step] { act(a); }
        std::thread::sleep(Duration::from_millis(60));
        assert_eq!(step(&state()), 5);
        act(Act::Skip);
        until(|s| step(s) > 10 && s["error"].is_null());
        stop();
    }

    #[test]
    fn code_without_end_can_be_left() {
        let _alone = alone();
        let dir = Dir::new("loop");
        let p = dir.project();
        code(&p, "  update() { while (true) {} }");
        // Nobody waits for the limit of 2 seconds, neither to start again nor to end.
        let began = Instant::now();
        start(p.clone(), SCENE.into()).unwrap();
        std::thread::sleep(Duration::from_millis(100));
        act(Act::Restart);
        std::thread::sleep(Duration::from_millis(100));
        let s = state();
        assert_eq!((&s["error"], &s["on"]), (&Value::Null, &json!(true)));
        stop();
        code(&p, "}\nwhile (true) {}\nclass No {");
        start(p.clone(), SCENE.into()).unwrap();
        std::thread::sleep(Duration::from_millis(100));
        stop();
        assert!(began.elapsed() < Duration::from_millis(1500), "{:?}", began.elapsed());
        assert_eq!(state()["wrong"], json!([]));
        // Left alone, it is told.
        start(p.clone(), SCENE.into()).unwrap();
        let s = until(|s| s["on"] == false);
        assert!(s["wrong"][0]["says"].as_str().unwrap().contains("longer than 2 seconds"), "{s}");
        stop();
    }

    /// The memory of this program that is in use, in KB.
    #[cfg(target_os = "linux")]
    fn memory() -> usize { std::fs::read_to_string("/proc/self/status").unwrap().lines().find_map(|l| l.strip_prefix("VmRSS:")?.trim().strip_suffix("kB")?.trim().parse().ok()).unwrap() }

    #[test]
    #[cfg(target_os = "linux")]
    fn a_hundred_games_with_code_leave_no_memory() {
        let _alone = alone();
        let dir = Dir::new("memory");
        let p = dir.project();
        code(&p, "  much = Array.from({ length: 100000 }, (_, i) => ({ i }));\n  update() { this.much[0].i++; }");
        let round = || { start(p.clone(), SCENE.into()).unwrap(); until(|s| step(s) > 1); stop(); };
        for _ in 0..20 { round(); }
        let before = memory();
        for _ in 0..100 { round(); }
        let after = memory();
        assert!(after < before + 20_000, "from {before} to {after} KB");
    }

    #[test]
    fn sounds_play_stand_still_and_end_with_the_game() {
        let _alone = alone();
        crate::speaker().mute(true);
        if let Err(e) = crate::speaker().open() { eprintln!("skipped: {e}"); return }
        let dir = Dir::new("sounds");
        let p = dir.project();
        std::fs::create_dir_all(dir.0.join("audio")).unwrap();
        // Silence, which counts too.
        let mut wav = b"RIFF\x64\x7d\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\x40\x1f\0\0\x80\x3e\0\0\x02\0\x10\0data\x80\x3e\0\0".to_vec();
        wav.resize(wav.len() + 16000, 0);
        std::fs::write(dir.0.join("audio/hum.wav"), wav).unwrap();
        std::fs::write(dir.0.join("audio/bad.wav"), "no sound").unwrap();
        code(&p, "  n = 0;\n  start() { this.hum = this.sound(\"hum\", { loop: true }); this.sound(\"hum\", { speed: 0.5 }); }\n  update() { if (++this.n === 90) this.hum.stop(); if (this.n === 240) { sounds.music(\"hum\", { loop: true }); nothing.here; } }");
        p.write("scenes/scene-1.ts", &p.read("scenes/scene-1.ts").unwrap().0.replace("{ Scene }", "{ Scene, sounds }"), None).unwrap();
        let voices = |s: &Value| s["voices"].as_u64().unwrap();
        start(p.clone(), SCENE.into()).unwrap();
        // It was read before the first step, so both are there at once.
        until(|s| voices(s) == 2);
        // Paused, the one of two seconds does not get on.
        act(Act::Pause);
        std::thread::sleep(Duration::from_millis(2200));
        assert_eq!(voices(&state()), 2);
        act(Act::Go);
        let s = until(|s| voices(s) == 1);
        assert!(step(&s) >= 85, "{s}");
        until(|s| voices(s) == 0);
        // At a mistake the music stands still. It begins again with the game, and there is only one of it.
        until(|s| !s["error"].is_null());
        until(|s| voices(s) == 1);
        act(Act::Restart);
        until(|s| voices(s) == 2 && s["error"].is_null());
        stop();
        until(|s| voices(s) == 0);
        // One that cannot be read is told with its path.
        code(&p, "  start() { this.sound(\"bad\"); }");
        start(p.clone(), SCENE.into()).unwrap();
        let s = until(|s| !s["error"].is_null());
        assert!(s["error"]["says"].as_str().unwrap().starts_with("audio/bad.wav: this sound could not be read"), "{s}");
        stop();
    }
}
