//! Keeps the versions before of the open project's files while the window is open. Looking happens beside the window, once
//! at a time; what the window saves itself is kept at once, unless a look has the history right now.
use crate::memory;
use serde_json::{Value, json};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use strobe_core::history::{By, History, Rules};
use strobe_core::Project;

/// How long the window itself may be held up by another program that looks.
const SHORT: Duration = Duration::from_millis(50);

struct Watch { project: Option<Project>,
    /// Goes up with each project, so that a look at the one before is not taken for this one.
    round: u64,
    /// Not here while something works on it.
    history: Option<History>, busy: bool,
    /// Files that the window saved meanwhile.
    saved: Vec<String>,
    /// The last step that was there before the window looked, and how many files it had.
    known: Option<Option<(String, usize)>>,
    /// The step that took many files away, and how many.
    gone: Option<(String, usize)>,
    /// How many files the project has, and whether there are none any more.
    files: usize, empty: bool,
    error: Option<String>, said: bool }

const NONE: Watch = Watch { project: None, round: 0, history: None, busy: false, saved: vec![], known: None, gone: None, files: 0, empty: false, error: None, said: false };
static WATCH: Mutex<Watch> = Mutex::new(NONE);
fn watch() -> MutexGuard<'static, Watch> { WATCH.lock().unwrap_or_else(PoisonError::into_inner) }

/// Another project is open now.
pub fn enter(p: &Project) {
    { let mut w = watch(); let round = w.round + 1; *w = Watch { project: Some(p.clone()), round, ..NONE }; }
    look();
}

fn ready(p: &Project, had: Option<History>) -> Result<History, String> {
    let rules = memory::with(|s| Rules::of(s));
    match had { Some(mut h) if h.rules.on == rules.on => { h.rules = rules; Ok(h) } _ => History::within(&memory::history(), p, rules) }
}

/// Begins a look, unless one is under way, and says what the last one found. Never waits.
pub fn look() -> Value {
    let mut w = watch();
    let Some(p) = w.project.clone() else { return Value::Null };
    if !w.busy {
        w.busy = true;
        let (round, had) = (w.round, w.history.take());
        let p = p.clone();
        std::thread::spawn(move || {
            let mut done = ready(&p, had);
            let mut error = done.as_ref().err().cloned();
            if let Ok(h) = &mut done { error = looked(h, round).err(); }
            let mut w = watch();
            if w.round != round { return }
            (w.busy, w.history) = (false, done.ok());
            if let Some(e) = error && !w.said { (w.error, w.said) = (Some(e), true); }
        });
    }
    let folder = (w.empty || !p.root().is_dir()).then_some(w.files);
    json!({ "folder": folder, "gone": w.gone.as_ref().map(|(step, count)| json!({ "step": step, "count": count })), "error": w.error.take() })
}

fn looked(h: &mut History, round: u64) -> Result<(), String> {
    let last = |h: &History| h.last().map(|s| (s.id.clone(), s.files.len()));
    let saved = { let mut w = watch(); if w.round != round { return Ok(()) } w.known.get_or_insert_with(|| last(h)); std::mem::take(&mut w.saved) };
    for path in saved { h.saved(&path)?; }
    h.look()?;
    let mut w = watch();
    if w.round != round { return Ok(()) }
    (w.files, w.empty) = (h.count(), h.is_folder_gone());
    w.gone = h.last().filter(|s| s.by == By::Outside && w.known.as_ref().is_some_and(|k| *k != last(h))).map(|s| (s.id.clone(), s.gone().into_iter().filter(|p| !h.has(p)).count()));
    if w.gone.as_ref().is_some_and(|(_, n)| *n < 5 || n * 3 <= w.files + n) { w.gone = None; }
    Ok(())
}

/// Before the window writes over a file: what somebody else wrote into it is kept, however short ago that was.
pub fn before(path: &str) { if let Some(h) = watch().history.as_mut() { h.wait = SHORT; let _ = h.before(path); h.wait = History::WAIT; } }

/// The window wrote this file.
pub fn saved(path: &str) {
    let mut w = watch();
    let done = w.history.as_mut().is_some_and(|h| { h.wait = SHORT; let done = h.saved(path).is_ok(); h.wait = History::WAIT; done });
    // Then the next look does it, which also says what is wrong.
    if !done && !w.saved.iter().any(|p| p == path) { w.saved.push(path.into()); }
}

/// Puts back what is gone: the whole folder, or the files that this step took away. The answer names those that were not kept.
pub fn put_back(step: Option<String>) -> Result<Vec<String>, String> {
    let (round, p, had) = loop {
        let mut w = watch();
        if !w.busy { w.busy = true; break (w.round, w.project.clone(), w.history.take()) }
        drop(w);
        std::thread::sleep(Duration::from_millis(10));
    };
    let mut done = p.ok_or_else(|| crate::CLOSED.to_owned()).and_then(|p| ready(&p, had));
    let says = match &mut done {
        Err(e) => Err(e.clone()),
        Ok(h) => match step {
            None => h.back_folder(None).map(|(_, left)| left),
            Some(id) => {
                let gone: Vec<String> = h.steps(None).iter().find(|s| s.id == id).map(|s| s.gone().into_iter().filter(|p| !h.has(p)).map(str::to_owned).collect()).unwrap_or_default();
                if gone.is_empty() { Ok(vec![]) } else { h.back(&id, &gone).map(|_| gone.into_iter().filter(|p| !h.has(p)).collect()) }
            }
        },
    };
    let mut w = watch();
    if w.round == round { (w.busy, w.history) = (false, done.ok()); if says.is_ok() { (w.gone, w.empty) = (None, false); } }
    says
}

