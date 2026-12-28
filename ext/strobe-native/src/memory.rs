//! What is yours: the settings that count now, and what Strobe only remembers, in the state folder.
use serde_json::{Map, Value, json};
use std::path::{Component, Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};
use strobe_core::settings::{File, Home, keep, recall};
use strobe_core::{Project, Settings};

fn lock<T>(m: &'static Mutex<T>) -> MutexGuard<'static, T> { m.lock().unwrap_or_else(PoisonError::into_inner) }

// ---- the folders ----

static HOME: Mutex<Option<Home>> = Mutex::new(None);

/// STROBE_STATE=fresh, for tests: each start of the window has a state folder of its own, and in it a config folder.
pub fn testing() -> bool { std::env::var_os("STROBE_STATE").is_some_and(|s| s == "fresh") }

fn fresh() -> PathBuf {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let now = std::time::UNIX_EPOCH.elapsed().map_or(0, |t| t.as_millis());
    std::env::temp_dir().join(format!("strobe-state-{}-{now}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)))
}

/// A test may write settings, and no other test may see them.
fn within(state: PathBuf) -> Home { Home { config: state.join("config"), state } }

fn home() -> Home {
    lock(&HOME).get_or_insert_with(|| { let mut h = Home::here(); if testing() { h = within(fresh()); } h }).clone()
}

/// For tests: goes on in the state folder of an earlier start, or in a new one. The answer is its name.
pub fn use_state(name: Option<String>) -> String {
    let state = name.map_or_else(fresh, PathBuf::from);
    *lock(&HOME) = Some(within(state.clone()));
    *lock(&SETTINGS) = None;
    state.to_string_lossy().into()
}

/// For tests, which may not read files themselves: what lies in their state folder, by path.
pub fn test_files() -> Value {
    fn walk(top: &Path, dir: &Path, out: &mut Map<String, Value>) {
        for path in std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()) {
            if path.is_dir() { walk(top, &path, out); }
            else if path.extension().is_some_and(|e| e == "yaml") && let (Ok(name), Ok(text)) = (path.strip_prefix(top), std::fs::read_to_string(&path)) { out.insert(name.to_string_lossy().replace('\\', "/"), text.into()); }
        }
    }
    let mut out = Map::new();
    if testing() { let top = home().state; walk(&top, &top, &mut out); }
    out.into()
}

/// For tests: writes a file in their state folder as another program would.
pub fn test_write(name: &str, text: &str) -> Result<(), String> {
    if !testing() || !Path::new(name).components().all(|c| matches!(c, Component::Normal(_))) { return Err("This is only for tests.".into()) }
    let path = home().state.join(name);
    path.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|()| std::fs::write(path, text)).map_err(|e| e.to_string())
}

// ---- the settings ----

static SETTINGS: Mutex<Option<Settings>> = Mutex::new(None);
/// What the window was told last.
static TOLD: Mutex<Value> = Mutex::new(Value::Null);

/// Reads them again, with the project's.
pub fn enter(project: &Project) {
    let new = Settings::open(&home(), Some(project));
    *lock(&SETTINGS) = Some(new);
}

pub fn with<T>(f: impl FnOnce(&mut Settings) -> T) -> T { let home = home(); f(lock(&SETTINGS).get_or_insert_with(|| Settings::open(&home, None))) }

/// All there is to tell the window. A project's own mistakes are not in it: its check tells them.
fn all(s: &Settings) -> Value {
    let settings: Map<String, Value> = s.all().into_iter().map(|g| (g.name.clone(), json!({ "value": g.value, "from": g.from, "file": g.file, "line": g.line, "changed": g.changed }))).collect();
    let mine: Vec<(File, PathBuf)> = s.places().into_iter().filter(|(f, _)| *f != File::Project).collect();
    let wrong: Vec<Value> = s.wrong().into_iter().filter_map(|w| { let (_, file) = mine.iter().find(|(f, _)| f.name() == w.path)?; Some(json!({ "path": w.path, "file": file, "line": w.line, "says": w.says })) }).collect();
    json!({ "settings": settings, "wrong": wrong })
}

pub fn told() -> String { let new = with(|s| all(s)); let text = new.to_string(); *lock(&TOLD) = new; text }

/// Looks whether a file was changed. Something when that changed what the window knows.
pub fn news() -> Option<String> {
    let new = with(|s| { s.look(); all(s) });
    let mut told = lock(&TOLD);
    if *told == new { return None }
    let text = new.to_string();
    *told = new;
    Some(text)
}

// ---- what is only remembered ----

const AFTER: Duration = Duration::from_millis(500);

struct Memory { waiting: Vec<(PathBuf, Value)>, due: Option<Instant>, writing: bool }
static MEMORY: Mutex<Memory> = Mutex::new(Memory { waiting: vec![], due: None, writing: false });

/// The file about the window, or about the open project.
fn file(what: &str) -> Option<PathBuf> {
    match what { "window" => Some(home().window()), "project" => { let root = crate::project().ok()?.root().to_owned(); Some(home().project(&root)) } _ => None }
}

/// Keeps this for the next start. It is written half a second after the last change.
pub fn remember(what: &str, value: Value) {
    let Some(file) = file(what) else { return };
    let mut m = lock(&MEMORY);
    match m.waiting.iter_mut().find(|(f, _)| *f == file) {
        Some((_, v)) if *v == value => return,
        Some((_, v)) => *v = value,
        None => m.waiting.push((file, value)),
    }
    m.due = Some(Instant::now() + AFTER);
    if std::mem::replace(&mut m.writing, true) { return }
    std::thread::spawn(|| loop {
        let left = { let mut m = lock(&MEMORY); match m.due { Some(d) => d.saturating_duration_since(Instant::now()), None => { m.writing = false; return } } };
        if left.is_zero() { write(); } else { std::thread::sleep(left); }
    });
}

/// Writes what still waits. False when something could not be written: then it is only gone after the end.
pub fn write() -> bool {
    let mut m = lock(&MEMORY);
    m.due = None;
    // Written under the lock, so that nobody reads an older file in between.
    std::mem::take(&mut m.waiting).into_iter().filter(|(f, v)| recall(f).as_ref() != Some(v)).fold(true, |all, (f, v)| keep(&f, &v).is_ok() && all)
}

pub fn remembered(what: &str) -> Option<Value> {
    let file = file(what)?;
    let m = lock(&MEMORY);
    m.waiting.iter().find(|(f, _)| *f == file).map(|(_, v)| v.clone()).or_else(|| recall(&file))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_waits_is_known_and_then_written() {
        let _alone = crate::game::alone();
        let name = use_state(None);
        let file = home().window();
        assert_eq!(remembered("window"), None);
        remember("window", json!({ "project": "/a" }));
        remember("window", json!({ "project": "/b" }));
        assert!(!file.exists());
        assert_eq!(remembered("window"), Some(json!({ "project": "/b" })));
        let start = Instant::now();
        while !file.exists() { assert!(start.elapsed() < Duration::from_secs(5)); std::thread::sleep(Duration::from_millis(10)); }
        assert_eq!(recall(&file), Some(json!({ "project": "/b" })));
        // Another start in the same folder, and one in a new one.
        assert_eq!(use_state(Some(name.clone())), name);
        assert_eq!(remembered("window"), Some(json!({ "project": "/b" })));
        remember("window", json!({ "project": "/c" }));
        assert!(write() && recall(&file) == Some(json!({ "project": "/c" })));
        use_state(None);
        assert_eq!(remembered("window"), None);
        std::fs::remove_dir_all(name).unwrap();
        *lock(&HOME) = None;
    }
}
