//! What is yours: the settings that count now, and what Strobe only remembers, in the state folder.
use serde_json::{Map, Value, json};
use std::path::{Component, Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};
use strobe_cli::skill::Folders;
use strobe_core::settings::{File, From, Home, Kind, Mistake, NAMED, Place, SETTINGS, Setting, keep, recall};
use strobe_core::{Project, Settings, models};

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

/// The person's home folder. A test has one of its own in its state folder.
pub fn user_home() -> Option<PathBuf> { if testing() { Some(home().state.join("home")) } else { std::env::home_dir() } }

/// Where the versions before of all projects lie. A test that is not told has a place of its own.
pub fn history() -> PathBuf { if testing() && std::env::var_os("STROBE_HISTORY").is_none() { home().state.join("history") } else { strobe_core::history::folder() } }

/// Where the agents of this computer keep their things. In a test that is its own home folder, whatever the environment says.
pub fn agents() -> Result<Folders, String> {
    if testing() { return user_home().map(Folders::of).ok_or("There is no home folder.".into()) }
    Folders::here().map_err(|w| w.to_string())
}

/// For tests: goes on in the state folder of an earlier start, or in a new one. The answer is its name.
pub fn use_state(name: Option<String>) -> String {
    let state = name.map_or_else(fresh, PathBuf::from);
    *lock(&HOME) = Some(within(state.clone()));
    *lock(&LIST) = SETTINGS;
    *lock(&COUNTS) = None;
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

static COUNTS: Mutex<Option<Settings>> = Mutex::new(None);
/// What the window was told last.
static TOLD: Mutex<Value> = Mutex::new(Value::Null);

/// The list they are made from. Only a test has another.
static LIST: Mutex<&[Setting]> = Mutex::new(SETTINGS);

/// Reads them again, with the project's.
pub fn enter(project: &Project) {
    let new = Settings::with(*lock(&LIST), &home(), Some(project));
    *lock(&COUNTS) = Some(new);
}

pub fn with<T>(f: impl FnOnce(&mut Settings) -> T) -> T { let (home, list) = (home(), *lock(&LIST)); f(lock(&COUNTS).get_or_insert_with(|| Settings::with(list, &home, None))) }

/// For tests: a longer list, one more setting of each kind, called try.yesno, try.number and so on. Fails outside a test.
pub fn test_list() -> Result<(), String> {
    if !testing() { return Err("This is only for tests.".into()) }
    let one = |name, about, kind, default, place| Setting { name, about, kind, default, place, part: "Look" };
    let more = [
        one("try.yesno", "Try a switch.", Kind::YesNo, "false", Place::Both),
        one("try.number", "Try a number.", Kind::Number { min: 1.0, max: 9.0, whole: true }, "5", Place::Mine),
        one("try.words", "Try words.", Kind::Words, "abc", Place::Mine),
        one("try.color", "Try a color.", Kind::Color { none: true }, "none", Place::Mine),
        one("try.few", "Try a few choices.", Kind::Choice(&["one", "two", "three"]), "one", Place::Mine),
        one("try.many", "Try many choices.", Kind::Choice(&["red", "orange", "yellow", "green", "blue"]), "red", Place::Mine),
        one("try.part", "Try a part.", Kind::Part { min: 0.2, max: 0.8 }, "none", Place::Mine),
        one("try.size", "Try a size.", Kind::Size { min: 1.0, max: 99.0 }, "[3, 4]", Place::Mine),
        one("try.keys", "Try keys.", Kind::Keys, "none", Place::Mine),
    ];
    *lock(&LIST) = Vec::leak([SETTINGS, &more].concat());
    *lock(&COUNTS) = None;
    Ok(())
}

/// The list for the window, and where the files lie: see settingsList in lib.rs.
pub fn list() -> Value {
    with(|all| {
        let of = |s: &Setting| json!({ "name": s.name, "about": s.about, "kind": s.kind.told(), "part": s.part, "in": if s.place == Place::Project { File::Project } else { all.file_of(s.name) }.name(), "scenes": s.in_scenes(), "place": match s.place { Place::Mine => "mine", Place::Project => "project", Place::Both => "both" } });
        // layouts.Drawing.show is of layouts.Drawing.
        let mut ours: Vec<&str> = NAMED.iter().filter_map(|(n, _)| n.rsplit_once('.').map(|n| n.0)).collect();
        ours.dedup();
        json!({ "settings": all.list().iter().map(of).collect::<Vec<_>>(), "ours": ours, "folder": home().config })
    })
}

/// Your config folder, made when it is not there yet.
pub fn folder() -> Result<String, String> { let dir = home().config; std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?; Ok(dir.to_string_lossy().into()) }

/// What the window calls one of your own settings files: mine:preferences.yaml. The answer is the file's name.
pub fn mine(path: &str) -> Option<&str> { path.strip_prefix("mine:") }
pub fn files() -> Home { home() }

/// All there is to tell the window.
fn all(s: &Settings) -> Value {
    let settings: Map<String, Value> = s.all().into_iter().map(|g| (g.name.clone(), {
        let own = |place| written(s, &g.name, place);
        json!({ "value": g.value, "from": g.from, "file": g.file, "line": g.line, "changed": g.changed, "in": s.file_of(&g.name).name(),
            "usual": if g.from == From::Default { g.value.clone() } else { s.setting(&g.name).map_or(Value::Null, |of| s.usual(of, &g.name)) }, "mine": own(Place::Mine), "project": own(Place::Project) })
    })).collect();
    let places = s.places();
    let told = |all: Vec<Mistake>| -> Vec<Value> { all.into_iter().filter_map(|m| {
        let (_, file) = places.iter().find(|(f, _)| *f == m.file)?;
        Some(json!({ "path": m.found.path, "file": file, "line": m.found.line, "says": m.found.says, "name": m.name, "project": m.file == File::Project }))
    }).collect() };
    let slots: Vec<Value> = models::SLOTS.iter().map(|(slot, _)| json!({ "slot": slot, "entries": models::listed(s, slot) })).collect();
    json!({ "settings": settings, "wrong": told(s.mistakes()), "notes": told(s.remarks()), "models": slots })
}

/// What is written for a setting in one place, as { value, line }, or null.
fn written(s: &Settings, name: &str, place: Place) -> Value { s.setting(name).ok().and_then(|of| s.own(of, name, place)).map_or(Value::Null, |(value, line)| json!({ "value": value, "line": line })) }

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
