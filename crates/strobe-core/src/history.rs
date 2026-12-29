//! The version before of every file of a project, also when the whole folder is gone. It lies in the person's data folder and
//! never in the project: what is in there stands in docs/design/agents.md.
//!
//! Everything is written under a lock, for the window and a command may look at the same time.
use crate::project::{CHANGED, FONT, GUIDES, Project, STARTERS, slug, stamp_of};
use crate::settings::{Home, Settings};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs::{self, File, TryLockError};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// A larger file is listed and not kept.
const LARGEST: u64 = 50 * 1024 * 1024;
const NOT_KEPT: &str = "not-kept:";
/// A file that was written so shortly ago may be half of itself. In milliseconds, as all times here.
const YOUNG: u64 = 500;
/// Changes from outside that are not further apart belong together, for so long at most.
const TOGETHER: u64 = 10_000;
const LONGEST: u64 = 600_000;
/// What the window saves is a step again after so long.
const SAVES: u64 = 600_000;
const DAY: u64 = 86_400_000;
/// How long to wait for another program that looks.
const WAIT: Duration = Duration::from_secs(2);
const BUSY: &str = "Another program is working on the history right now. Try again in a moment.";
const OFF: &str = "The history is off, so nothing is kept. The setting history.on turns it on.";

/// What changed in one go.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Step { pub id: String,
    /// When it began, such as 2026-12-27T10:02:00Z.
    pub at: String, pub by: By, pub files: Vec<Moved>,
    /// Strobe is still writing its files, or was stopped while it did.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub begun: bool }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum By { Outside, You,
    /// Files were put back as they were before this step.
    Back { of: String },
    Together { what: String } }

/// A file before and after, by the hashes of what was in it. None: there was no file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Moved { pub path: String, pub was: Option<String>, pub now: Option<String> }

/// A file to write with others. No text takes it away. With a stamp, only when it is still as it was then.
pub struct New { pub path: String, pub text: Option<Vec<u8>>, pub stamp: Option<String> }

/// What putting back would do to a file.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Would { pub path: String, pub now: Option<String>, pub to: Option<String> }

/// Whether what has this hash was kept: it was not too large, and could be read.
pub fn is_kept(hash: &str) -> bool { !hash.starts_with(NOT_KEPT) }

impl Step {
    /// The files that only have another name now, as pairs of the old and the new one.
    pub fn renamed(&self) -> Vec<(&str, &str)> {
        let mut new: HashMap<&str, Vec<&str>> = HashMap::new();
        for m in self.files.iter().rev() { if let (None, Some(h)) = (&m.was, &m.now) { new.entry(h).or_default().push(&m.path); } }
        self.files.iter().filter_map(|m| match (&m.was, &m.now) { (Some(h), None) => Some((m.path.as_str(), new.get_mut(h.as_str())?.pop()?)), _ => None }).collect()
    }

    /// The files that it took away, and that are not there under another name.
    pub fn gone(&self) -> Vec<&str> {
        let renamed: HashSet<&str> = self.renamed().into_iter().map(|r| r.0).collect();
        self.files.iter().filter(|m| m.now.is_none() && !renamed.contains(m.path.as_str())).map(|m| m.path.as_str()).collect()
    }
}

/// The settings that count here.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rules { pub on: bool, pub days: u64,
    /// In bytes.
    pub room: u64 }

impl Rules {
    pub fn of(s: &Settings) -> Rules {
        let get = |n: &str| s.get(n).map(|g| g.value).unwrap_or_default();
        Rules { on: get("history.on") != false, days: get("history.days").as_u64().unwrap_or(30), room: (get("history.room").as_f64().unwrap_or(2.0) * 1e9) as u64 }
    }
}

/// Where the histories of all projects lie: STROBE_HISTORY, or the person's data folder.
pub fn folder() -> PathBuf {
    let var = |n: &str| std::env::var_os(n).filter(|v| !v.is_empty()).map(PathBuf::from);
    if let Some(own) = var("STROBE_HISTORY") { return own }
    let home = std::env::home_dir().unwrap_or_default();
    let data = if cfg!(windows) { var("APPDATA").unwrap_or_else(|| home.join("AppData/Roaming")) }
        else if cfg!(target_os = "macos") { home.join("Library/Application Support") }
        else { var("XDG_DATA_HOME").filter(|p| p.is_absolute()).unwrap_or_else(|| home.join(".local/share")) };
    data.join("strobe/history")
}

// --- Time --------------------------------------------------------------------------------

fn millis(t: SystemTime) -> u64 { t.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64) }
fn now() -> u64 { millis(SystemTime::now()) }

/// A moment as it is written: 2026-12-27T10:02:00Z. A later one is greater, also as text.
pub fn utc(when: SystemTime) -> String { written(millis(when)) }
/// The same with its thousandths, 2026-12-27T10:02:00.120Z, for what can come more than once in a second.
pub fn utc_fine(when: SystemTime) -> String {
    let ms = millis(when);
    format!("{}.{:03}Z", written(ms).trim_end_matches('Z'), ms % 1000)
}

fn written(ms: u64) -> String {
    let s = ms / 1000;
    // Counted from the first of March of the year 0, so that a leap day is the last of its year.
    let days = s / 86400 + 719_468;
    let era = days / 146_097;
    let day = days % 146_097;
    let year = (day - day / 1460 + day / 36_524 - day / 146_096) / 365;
    let day = day - (365 * year + year / 4 - year / 100);
    let m = (5 * day + 2) / 153;
    let (d, month) = (day - (153 * m + 2) / 5 + 1, if m < 10 { m + 3 } else { m - 9 });
    format!("{:04}-{month:02}-{d:02}T{:02}:{:02}:{:02}Z", era * 400 + year + u64::from(month <= 2), s / 3600 % 24, s / 60 % 60, s % 60)
}

// --- What is on the disk -----------------------------------------------------------------

/// A file as it was last seen.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Seen { size: u64, stamp: String, hash: String }

/// The step from outside that later changes may still join.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Open { step: String, from: u64, to: u64 }

/// now.json: the project as it was last seen.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct Now { looked: u64, cleaned: u64, #[serde(default)] open: Option<Open>, files: BTreeMap<String, Seen> }

/// project.json.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct About { path: PathBuf, seen: u64 }

/// A file as the folder shows it.
struct Found { size: u64, stamp: String, changed: u64 }

fn found(m: &fs::Metadata) -> Found {
    let t = m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos());
    // When it came here, also for one that was moved here or unpacked with its old date.
    #[cfg(unix)]
    let changed = { use std::os::unix::fs::MetadataExt; (m.ctime().max(0) as u64) * 1000 + (m.ctime_nsec().max(0) as u64) / 1_000_000 };
    #[cfg(not(unix))]
    let changed = (t / 1_000_000) as u64;
    Found { size: m.len(), stamp: format!("{t}-{}", m.len()), changed }
}

/// The file at a path, when it is one and no link.
fn found_at(full: &Path) -> Option<Found> { full.symlink_metadata().ok().filter(fs::Metadata::is_file).map(|m| found(&m)) }

/// Folders that are left out. `path` is the whole one in the project.
fn left_out(path: &str) -> bool { matches!(path.rsplit('/').next(), Some(".git" | "node_modules" | "target")) || matches!(path, "published" | ".strobe/cache") }

/// Whether a look would find a file at this path: it is in no folder that is left out or that is a link.
fn belongs(root: &Path, path: &str) -> bool { path.match_indices('/').map(|(i, _)| &path[..i]).all(|dir| !left_out(dir) && !root.join(dir).is_symlink()) }

/// Whether a folder has anything in it but empty folders and .git.
fn holds(dir: &Path) -> bool { fs::read_dir(dir).into_iter().flatten().flatten().any(|e| if e.file_type().is_ok_and(|t| t.is_dir()) { e.file_name() != ".git" && holds(&e.path()) } else { true }) }

/// Every file that belongs into the history, hidden ones too.
fn walk(root: &Path) -> BTreeMap<String, Found> {
    let mut out = BTreeMap::new();
    let mut dirs = vec![(root.to_owned(), String::new())];
    while let Some((dir, before)) = dirs.pop() {
        for e in fs::read_dir(&dir).into_iter().flatten().flatten() {
            let Ok(what) = e.file_type() else { continue };
            let path = format!("{before}{}", e.file_name().to_string_lossy());
            if what.is_dir() { if !left_out(&path) { dirs.push((e.path(), path + "/")); } }
            else if what.is_file() && let Ok(m) = e.metadata() { out.insert(path, found(&m)); }
        }
    }
    out
}

fn beside(dir: &Path) -> PathBuf {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    dir.join(format!(".{}-{}.tmp", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)))
}

fn hash_of(full: &Path) -> std::io::Result<String> {
    let mut h = blake3::Hasher::new();
    h.update_reader(File::open(full)?)?;
    Ok(h.finalize().to_hex().to_string())
}

/// Writes one of our own files in one step. `sure`: it is on the disk before we go on.
fn whole(full: &Path, bytes: &[u8], sure: bool) -> Result<(), String> {
    let temp = beside(full.parent().unwrap_or(Path::new("")));
    let done = (|| {
        let mut f = File::create(&temp)?;
        f.write_all(bytes)?;
        if sure { f.sync_all()?; }
        fs::rename(&temp, full)
    })();
    if done.is_err() { let _ = fs::remove_file(&temp); }
    done.map_err(unwritten)
}

fn unwritten(e: std::io::Error) -> String { format!("The history could not be kept: {e}") }

fn make(dir: &Path) -> Result<(), String> {
    let mut b = fs::DirBuilder::new();
    b.recursive(true);
    // It holds copies of all that is in the projects.
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut b, 0o700);
    b.create(dir).map_err(unwritten)
}

/// The lock is let go with the file, also when the program is stopped.
fn locked(file: &Path, wait: Duration) -> Result<Option<File>, String> {
    let f = File::options().create(true).truncate(false).write(true).open(file).map_err(unwritten)?;
    let until = Instant::now() + wait;
    loop {
        match f.try_lock() {
            Ok(()) => return Ok(Some(f)),
            Err(TryLockError::WouldBlock) if Instant::now() < until => std::thread::sleep(Duration::from_millis(5)),
            Err(TryLockError::WouldBlock) => return Ok(None),
            // Some network drives have no locks. It works without, too, as long as nobody else is there.
            Err(TryLockError::Error(_)) => return Ok(Some(f)),
        }
    }
}

fn read_json<T: for<'a> Deserialize<'a>>(file: &Path) -> Option<T> { serde_json::from_slice(&fs::read(file).ok()?).ok() }

/// The folder for a project in the folder of all histories.
fn place_of(all: &Path, root: &Path) -> PathBuf {
    let name = root.file_name().and_then(|n| slug(&n.to_string_lossy()).ok()).unwrap_or("project".into());
    all.join(format!("{name}-{}", &blake3::hash(root.as_os_str().as_encoded_bytes()).to_hex()[..8]))
}

// --- The history of one project ------------------------------------------------------------

pub struct History { project: Project, dir: PathBuf, pub rules: Rules,
    /// How long to wait for another program. Then a look is left out, and all else says so.
    pub wait: Duration,
    now: Now, steps: Vec<Step>,
    /// Whether anybody has looked at this project before.
    known: bool,
    /// Whether the last look found nothing in the folder any more.
    empty: bool,
    /// The stamps of now.json and steps.jsonl as we have them.
    read: [String; 2] }

impl History {
    pub const WAIT: Duration = WAIT;

    /// The history of a project, with the settings and in the folder that count here.
    pub fn open(p: &Project) -> Result<History, String> { History::within(&folder(), p, Rules::of(&Settings::open(&Home::here(), Some(p)))) }

    pub fn within(all: &Path, p: &Project, rules: Rules) -> Result<History, String> {
        let dir = place_of(all, p.root());
        let mut h = History { project: p.clone(), dir, rules, wait: WAIT, now: Now::default(), steps: vec![], known: false, empty: false, read: Default::default() };
        if !rules.on { h.load(); return Ok(h) }
        if !h.dir.exists() {
            make(all)?;
            // Only one program at a time takes over what another path has left.
            let _one = locked(&all.join("lock"), WAIT)?;
            if !h.dir.exists() && let Some(old) = h.left_behind(all) { fs::rename(old, &h.dir).map_err(unwritten)?; }
        }
        make(&h.dir.join("kept"))?;
        h.load();
        // Somebody was stopped in the middle. Who still writes has the lock.
        if h.steps.last().is_some_and(|s| s.begun) && let Some(_lock) = h.lock()? { h.fresh()?; }
        Ok(h)
    }

    /// The history of a project that is not where it was any more and has at least half of its files here.
    fn left_behind(&self, all: &Path) -> Option<PathBuf> {
        let here = walk(self.project.root());
        // Every new project has these, so they say nothing.
        let usual: HashSet<String> = GUIDES.iter().chain(STARTERS).map(|(_, t)| t.as_bytes()).chain([FONT.1]).map(|b| blake3::hash(b).to_hex().to_string()).collect();
        let mut hashes: HashMap<String, Option<String>> = HashMap::new();
        let mut best = None;
        for dir in fs::read_dir(all).into_iter().flatten().flatten().map(|e| e.path()) {
            let Some(about) = read_json::<About>(&dir.join("project.json")).filter(|a| !a.path.exists()) else { continue };
            let Some(was) = read_json::<Now>(&dir.join("now.json")) else { continue };
            let own: Vec<_> = was.files.iter().filter(|(_, s)| !usual.contains(&s.hash)).collect();
            let same = own.iter().filter(|(path, s)| here.get(*path).is_some_and(|f| f.size == s.size && (f.stamp == s.stamp || hashes.entry((*path).clone()).or_insert_with(|| hash_of(&self.project.root().join(path)).ok()).as_ref() == Some(&s.hash)))).count();
            if same > 0 && same * 2 >= own.len() && best.as_ref().is_none_or(|(n, seen, _)| (*n, *seen) < (same, about.seen)) { best = Some((same, about.seen, dir)); }
        }
        best.map(|b| b.2)
    }

    fn lock(&self) -> Result<Option<File>, String> { locked(&self.dir.join("lock"), self.wait) }

    /// Reads what others have written since.
    fn load(&mut self) {
        let [now, steps] = ["now.json", "steps.jsonl"].map(|f| self.dir.join(f));
        let stamps = [stamp_of(&now), stamp_of(&steps)];
        if stamps[0] != self.read[0] { let read = read_json(&now); self.known = read.is_some(); self.now = read.unwrap_or_default(); }
        if stamps[1] != self.read[1] { self.steps = fs::read_to_string(&steps).unwrap_or_default().lines().filter_map(|l| serde_json::from_str(l).ok()).collect(); }
        self.read = stamps;
    }

    /// The same under the lock, where a step that was begun is one that was stopped.
    fn fresh(&mut self) -> Result<(), String> {
        self.load();
        if self.steps.last().is_some_and(|s| s.begun) && let Some(s) = self.steps.pop() { self.undo(&s.files); self.keep_steps(true)?; }
        Ok(())
    }

    fn keep_steps(&mut self, sure: bool) -> Result<(), String> {
        let mut text = String::new();
        for s in &self.steps { text += &serde_json::to_string(s).map_err(|e| e.to_string())?; text.push('\n'); }
        let file = self.dir.join("steps.jsonl");
        whole(&file, text.as_bytes(), sure)?;
        self.read[1] = stamp_of(&file);
        Ok(())
    }

    fn keep_now(&mut self) -> Result<(), String> {
        self.now.looked = now();
        let file = self.dir.join("now.json");
        whole(&file, &serde_json::to_vec(&self.now).map_err(|e| e.to_string())?, false)?;
        self.read[0] = stamp_of(&file);
        self.known = true;
        self.seen(true)
    }

    /// Writes when the project was last there, about once a minute.
    fn seen(&self, sure: bool) -> Result<(), String> {
        let file = self.dir.join("project.json");
        if !sure && read_json::<About>(&file).is_some_and(|a| a.path == self.project.root() && now().saturating_sub(a.seen) < 60_000) { return Ok(()) }
        whole(&file, json!(About { path: self.project.root().to_owned(), seen: now() }).to_string().as_bytes(), false)
    }

    fn kept(&self, hash: &str) -> PathBuf { self.dir.join("kept").join(hash) }

    /// Copies a file into kept. None: it is being written, or is not there any more. `sure`: also a large one.
    fn copy(&self, path: &str, sure: bool) -> Result<Option<Seen>, String> {
        let full = self.project.root().join(path);
        let Some(f) = found_at(&full) else { return Ok(None) };
        let not = |f: Found| Some(Seen { size: f.size, hash: format!("{NOT_KEPT}{}", f.stamp), stamp: f.stamp });
        if f.size > LARGEST && !sure { return Ok(not(f)) }
        if let Err(e) = File::open(&full) { return Ok(if e.kind() == ErrorKind::NotFound { None } else { not(f) }) }
        let temp = beside(&self.dir.join("kept"));
        let done = (|| -> std::io::Result<Option<Seen>> {
            // Where the file system can, both share their place on the disk.
            fs::copy(&full, &temp)?;
            let hash = hash_of(&temp)?;
            if found_at(&full).is_none_or(|n| n.stamp != f.stamp) { return Ok(None) }
            let to = self.kept(&hash);
            if fs::metadata(&to).is_ok_and(|m| m.len() == f.size) { fs::remove_file(&temp)?; } else { fs::rename(&temp, to)?; }
            Ok(Some(Seen { size: f.size, stamp: f.stamp, hash }))
        })();
        if !matches!(done, Ok(Some(_))) { let _ = fs::remove_file(&temp); }
        match done { Err(e) if e.kind() == ErrorKind::NotFound && !full.exists() => Ok(None), done => done.map_err(unwritten) }
    }

    /// Copies many, several at a time.
    fn copy_all(&self, paths: &[&String], sure: bool) -> Result<Vec<(String, Seen)>, String> {
        let (next, out) = (AtomicUsize::new(0), Mutex::new(Ok(vec![])));
        let work = || while let Some(path) = paths.get(next.fetch_add(1, Ordering::Relaxed)) {
            let one = self.copy(path, sure);
            let mut out = out.lock().unwrap_or_else(|e| e.into_inner());
            match (one, &mut *out) { (Err(e), _) => *out = Err(e), (Ok(Some(s)), Ok(all)) => all.push(((*path).clone(), s)), _ => {} }
            if out.is_err() { break }
        };
        let many = std::thread::available_parallelism().map_or(1, |n| n.get()).min(8).min(paths.len() / 4);
        if many < 2 { work(); } else { std::thread::scope(|s| for _ in 0..many { s.spawn(work); }); }
        let mut all = out.into_inner().unwrap_or_else(|e| e.into_inner())?;
        all.sort_unstable_by(|a, b| a.0.cmp(&b.0));
        Ok(all)
    }

    /// Whether the folder is gone, or the last look found nothing left in it. Nothing of that is written down, so the project
    /// stays as it was last seen.
    pub fn is_folder_gone(&self) -> bool { !self.now.files.is_empty() && (self.empty || !self.project.root().is_dir()) }

    /// How many files the project had when it was last seen.
    pub fn count(&self) -> usize { self.now.files.len() }

    /// How much room all of it takes on the disk, in bytes.
    pub fn room(&self) -> u64 {
        let of = |dir: &Path| fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| e.metadata().ok()).filter(fs::Metadata::is_file).map(|m| m.len()).sum::<u64>();
        of(&self.dir) + of(&self.dir.join("kept"))
    }

    /// Whether this file was there at the last look.
    pub fn has(&self, path: &str) -> bool { self.now.files.contains_key(path) }

    pub fn last(&self) -> Option<&Step> { self.steps.last() }

    /// Finds what changed since the last look, and keeps it. The first look keeps everything and finds nothing. When another
    /// program looks for long, this one goes on without.
    pub fn look(&mut self) -> Result<Option<Step>, String> {
        if !self.rules.on || !self.project.root().is_dir() { return Ok(None) }
        let Some(_lock) = self.lock()? else { return Ok(None) };
        self.fresh()?;
        let step = self.find(None)?;
        if self.empty { return Ok(None) }
        if now().saturating_sub(self.now.cleaned) >= DAY { self.clean_up()?; }
        self.seen(false)?;
        Ok(step)
    }

    /// The same for one file, however young, right before Strobe writes over it.
    pub fn before(&mut self, path: &str) -> Result<(), String> {
        let here = found_at(&self.project.root().join(path));
        if !self.rules.on || !self.known || here.is_none() || !belongs(self.project.root(), path) || here.map(|f| f.stamp) == self.now.files.get(path).map(|s| s.stamp.clone()) { return Ok(()) }
        let Some(_lock) = self.lock()? else { return Ok(()) };
        self.fresh()?;
        self.find(Some(&[path.to_owned()])).map(|_| ())
    }

    /// A look under the lock: at everything but the young files, or at these, whatever they are.
    fn find(&mut self, only: Option<&[String]>) -> Result<Option<Step>, String> {
        let here = match only { None => walk(self.project.root()), Some(paths) => paths.iter().filter_map(|p| Some((p.clone(), found_at(&self.project.root().join(p))?))).collect() };
        if only.is_none() { self.empty = here.is_empty() && !self.now.files.is_empty(); if self.empty { return Ok(None) } }
        let at = now();
        let young = |f: &Found| f.changed <= at && at - f.changed < YOUNG;
        let new: Vec<&String> = here.iter().filter(|(path, f)| match self.now.files.get(*path) {
            // What is about to be written over has to be there in full.
            Some(s) if s.size == f.size && s.stamp == f.stamp => only.is_some() && !is_kept(&s.hash),
            _ => only.is_some() || !self.known || !young(f),
        }).map(|(p, _)| p).collect();
        let copied = self.copy_all(&new, only.is_some())?;
        let gone: Vec<String> = match only {
            None => self.now.files.keys().filter(|p| !here.contains_key(*p)).cloned().collect(),
            Some(paths) => paths.iter().filter(|p| !here.contains_key(*p) && self.now.files.contains_key(*p)).cloned().collect(),
        };
        if self.known && copied.is_empty() && gone.is_empty() { return Ok(None) }
        let (mut out, mut from, mut to) = (vec![], at, 0);
        for (path, s) in copied {
            // Never before the last look, which would have found it.
            let when = here[&path].changed.clamp(self.now.looked.min(at), at);
            let was = self.now.files.insert(path.clone(), s.clone());
            // Games write what they save themselves.
            let ours = path.starts_with(".strobe/play/") && was.is_some();
            let same = was.as_ref().is_some_and(|w| w.hash == s.hash || (!is_kept(&w.hash) && w.stamp == s.stamp));
            if ours || same { continue }
            (from, to) = (from.min(when), to.max(when));
            out.push(Moved { path, was: was.map(|w| w.hash), now: Some(s.hash) });
        }
        for path in gone { if let Some(w) = self.now.files.remove(&path) { to = at; out.push(Moved { path, was: Some(w.hash), now: None }); } }
        let step = if self.known && !out.is_empty() { self.outside(out, from, to)? } else { None };
        if !self.known { self.now.cleaned = at; }
        self.keep_now()?;
        Ok(step)
    }

    /// Changes from outside, as a step of their own or in the last one.
    fn outside(&mut self, new: Vec<Moved>, from: u64, to: u64) -> Result<Option<Step>, String> {
        let joins = self.now.open.as_ref().is_some_and(|o| self.steps.last().is_some_and(|s| s.id == o.step) && from <= o.to + TOGETHER && to <= o.from + LONGEST);
        let step = if joins && let Some(s) = self.steps.last_mut() && let Some(o) = &mut self.now.open {
            o.to = o.to.max(to);
            let at: HashMap<String, usize> = s.files.iter().enumerate().map(|(i, m)| (m.path.clone(), i)).collect();
            for m in new { match at.get(&m.path) { Some(i) => s.files[*i].now = m.now, None => s.files.push(m) } }
            // It is as it was again.
            s.files.retain(|m| m.was != m.now);
            s.files.sort_by(|a, b| a.path.cmp(&b.path));
            s.clone()
        } else {
            let mut s = self.step(By::Outside, new, from);
            s.files.sort_by(|a, b| a.path.cmp(&b.path));
            self.now.open = Some(Open { step: s.id.clone(), from, to });
            self.steps.push(s.clone());
            s
        };
        if step.files.is_empty() { self.steps.pop(); self.now.open = None; }
        self.keep_steps(true)?;
        Ok(Some(step).filter(|s| !s.files.is_empty()))
    }

    fn step(&self, by: By, files: Vec<Moved>, at: u64) -> Step {
        const LETTERS: &[u8] = b"23456789abcdefghjkmnpqrstuvwxyz";
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let long = if self.steps.len() < 1000 { 3 } else { 4 };
        let id = loop {
            let seed = format!("{:?} {} {}", SystemTime::now(), std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
            let id: String = blake3::hash(seed.as_bytes()).as_bytes().iter().take(long).map(|b| LETTERS[usize::from(*b) % LETTERS.len()] as char).collect();
            // With a letter in it, nobody takes it for a number.
            if id.starts_with(|c: char| c.is_ascii_digit()) && id.contains(|c: char| c.is_ascii_alphabetic() && c != 'e') && !self.steps.iter().any(|s| s.id == id) { break id }
        };
        // They stand in the order of their time.
        Step { id, at: written(at).max(self.steps.last().map(|s| s.at.clone()).unwrap_or_default()), by, files, begun: false }
    }

    /// Strobe wrote this file itself, for the person.
    pub fn saved(&mut self, path: &str) -> Result<(), String> {
        if !self.rules.on || !belongs(self.project.root(), path) { return Ok(()) }
        let Some(_lock) = self.lock()? else { return Err(BUSY.into()) };
        self.fresh()?;
        // Without a first look, that one takes it with the rest.
        if !self.known { return Ok(()) }
        let same = |h: &History, stamp: &str| h.now.files.get(path).is_some_and(|s| s.stamp == stamp);
        let Some(f) = found_at(&self.project.resolve(path)?) else { return Ok(()) };
        if same(self, &f.stamp) { return Ok(()) }
        let Some(s) = self.copy(path, true)? else { return Ok(()) };
        let hash = s.hash.clone();
        let was = self.now.files.insert(path.into(), s).map(|w| w.hash);
        if was.as_ref() != Some(&hash) {
            let at = now();
            let last = self.steps.iter_mut().rev().find_map(|s| { let i = s.files.iter().position(|m| m.path == path)?; Some((s, i)) });
            match last {
                Some((s, i)) if s.at > written(at.saturating_sub(SAVES)) => if s.by == By::You { s.files[i].now = Some(hash); self.keep_steps(false)?; },
                _ => { let s = self.step(By::You, vec![Moved { path: path.into(), was, now: Some(hash) }], at); self.steps.push(s); self.keep_steps(false)?; }
            }
        }
        self.keep_now()
    }

    /// The steps, newest first: all, or those of one file.
    pub fn steps(&self, path: Option<&str>) -> Vec<Step> { self.steps.iter().rev().filter(|s| !s.begun && path.is_none_or(|p| s.files.iter().any(|m| m.path == p))).cloned().collect() }

    /// What was in a file.
    pub fn read(&self, hash: &str) -> Result<Vec<u8>, String> {
        if !is_kept(hash) { return Err("It was not kept: it is larger than 50 MB, or could not be read.".into()) }
        let bytes = fs::read(self.kept(hash)).map_err(|e| format!("This version is not in the history any more: {e}"))?;
        if blake3::hash(&bytes).to_hex().as_str() != hash { return Err("This version is broken in the history.".into()) }
        Ok(bytes)
    }

    // --- Putting back, and several files as one step -------------------------------------------

    /// What `back` would do: only files that are not as they were before the step. Of a renamed file, one name stands for both.
    pub fn plan(&mut self, step: &str, paths: &[String]) -> Result<Vec<Would>, String> {
        if !self.rules.on { return Err(OFF.into()) }
        let Some(_lock) = self.lock()? else { return Err(BUSY.into()) };
        self.planned(step, paths)
    }

    fn planned(&mut self, step: &str, paths: &[String]) -> Result<Vec<Would>, String> {
        self.fresh()?;
        self.find(None)?;
        let files = |h: &History| h.steps.iter().find(|s| s.id == step).map(|s| s.files.iter().map(|m| m.path.clone()).collect::<Vec<_>>());
        let files = files(self).ok_or_else(|| format!("There is no step {step}."))?;
        // What is there now is kept, however young it is, so that putting back can be taken back.
        self.find(Some(&files))?;
        let s = self.steps.iter().find(|s| s.id == step).ok_or_else(|| format!("There is nothing left of step {step}: its files are as they were before."))?;
        if let Some(p) = paths.iter().find(|p| !s.files.iter().any(|m| m.path == **p)) { return Err(format!("{p} is not in step {step}.")) }
        let mut wanted: BTreeSet<&str> = paths.iter().map(String::as_str).collect();
        for (a, b) in s.renamed() { if wanted.contains(a) || wanted.contains(b) { wanted.extend([a, b]); } }
        let all = s.files.iter().filter(|m| paths.is_empty() || wanted.contains(m.path.as_str()));
        Ok(all.map(|m| Would { path: m.path.clone(), now: self.now.files.get(&m.path).map(|n| n.hash.clone()), to: m.was.clone() }).filter(|w| w.now != w.to).collect())
    }

    /// Puts files back as they were before a step: these, or all of its files. A file whose old version was not kept stays as it is.
    /// The answer has only the files that are different now. With none, there is no step.
    pub fn back(&mut self, step: &str, paths: &[String]) -> Result<Step, String> {
        if !self.rules.on { return Err(OFF.into()) }
        let Some(_lock) = self.lock()? else { return Err(BUSY.into()) };
        let plan = self.planned(step, paths)?.into_iter().filter(|w| w.to.as_ref().is_none_or(|h| is_kept(h)));
        self.apply(By::Back { of: step.into() }, plan.map(|w| (w.path, w.to, None)).collect(), &mut |_| true)
    }

    /// Writes several files as one step, or none of them.
    pub fn together(&mut self, what: &str, files: Vec<New>) -> Result<Step, String> { self.together_until(what, files, &mut |_| true) }

    /// The same for tests. `go` is asked after each file: false ends it at once, as a crash would.
    #[doc(hidden)]
    pub fn together_until(&mut self, what: &str, files: Vec<New>, go: &mut dyn FnMut(usize) -> bool) -> Result<Step, String> {
        let mut paths = BTreeSet::new();
        for f in &files {
            if !paths.insert(f.path.clone()) { return Err(format!("{} stands there twice. Nothing was written.", f.path)) }
            if f.stamp.as_ref().is_some_and(|s| self.project.stamp(&f.path).is_ok_and(|now| now != *s)) { return Err(changed(&f.path)) }
            if self.project.resolve(&f.path)?.is_dir() { return Err(format!("{} is a folder. Nothing was written.", f.path)) }
        }
        let by = By::Together { what: what.into() };
        if !self.rules.on { return self.unkept(by, files) }
        if let Some(p) = paths.iter().find(|p| !belongs(self.project.root(), p)) { return Err(format!("{p} is in a folder that the history leaves out, or behind a link. Nothing was written.")) }
        let Some(_lock) = self.lock()? else { return Err(BUSY.into()) };
        self.fresh()?;
        if !self.known { self.find(None)?; }
        self.find(Some(&paths.into_iter().collect::<Vec<_>>()))?;
        let mut all = vec![];
        for f in files {
            let hash = match f.text { Some(t) => { let h = blake3::hash(&t).to_hex().to_string(); whole(&self.kept(&h), &t, true)?; Some(h) } None => None };
            all.push((f.path, hash, f.stamp));
        }
        self.apply(by, all, go)
    }

    /// Without a history: the old files are only held until all is written.
    fn unkept(&self, by: By, files: Vec<New>) -> Result<Step, String> {
        let mut done: Vec<(PathBuf, Option<Vec<u8>>)> = vec![];
        let write = |full: &Path, text: &Option<Vec<u8>>| -> std::io::Result<()> {
            let Some(t) = text else { return match fs::remove_file(full) { Err(e) if e.kind() != ErrorKind::NotFound => Err(e), _ => Ok(()) } };
            let dir = full.parent().unwrap_or(Path::new(""));
            fs::create_dir_all(dir)?;
            let temp = beside(dir);
            fs::write(&temp, t).and_then(|()| fs::rename(&temp, full)).inspect_err(|_| { let _ = fs::remove_file(&temp); })
        };
        for f in &files {
            let full = self.project.resolve(&f.path)?;
            let old = match fs::read(&full) { Ok(b) => Ok(Some(b)), Err(e) if e.kind() == ErrorKind::NotFound => Ok(None), Err(e) => Err(e) };
            match old.and_then(|old| write(&full, &f.text).map(|()| old)) {
                Ok(old) => done.push((full, old)),
                Err(e) => { for (full, old) in done.iter().rev() { let _ = write(full, old); } return Err(format!("{} could not be written: {e}. Nothing was changed.", f.path)) }
            }
        }
        Ok(Step { id: String::new(), at: utc(SystemTime::now()), by, files: vec![], begun: false })
    }

    /// Gives files other contents, all of them kept already, as one step. It is written first and marked as begun, so that the
    /// next one to come can take it back when we are stopped.
    fn apply(&mut self, by: By, files: Vec<(String, Option<String>, Option<String>)>, go: &mut dyn FnMut(usize) -> bool) -> Result<Step, String> {
        let mut stamps = vec![];
        let mut moved = vec![];
        for (path, now, stamp) in files {
            let was = self.now.files.get(&path);
            // It changed again after we looked at it.
            if stamp.is_some_and(|s| was.map_or("", |w| w.stamp.as_str()) != s) { return Err(changed(&path)) }
            let hash = was.map(|w| w.hash.clone());
            if hash == now { continue }
            stamps.push(was.map_or(String::new(), |w| w.stamp.clone()));
            moved.push(Moved { path, was: hash, now });
        }
        let mut step = self.step(by, moved, now());
        if step.files.is_empty() { return Ok(step) }
        step.begun = true;
        self.steps.push(step);
        self.keep_steps(true)?;
        let last = self.steps.len() - 1;
        for (i, stamp) in stamps.iter().enumerate() {
            let m = self.steps[last].files[i].clone();
            if let Err(e) = self.put(self.project.root(), &m.path, m.now.as_deref(), Some(stamp)) {
                if let Some(s) = self.steps.pop() { self.undo(&s.files[..i]); }
                self.keep_steps(true)?;
                return Err(e)
            }
            if !go(i) { return Err("It was stopped.".into()) }
        }
        for m in self.steps[last].files.clone() {
            let seen = m.now.and_then(|hash| found_at(&self.project.root().join(&m.path)).map(|f| Seen { size: f.size, stamp: f.stamp, hash }));
            match seen { Some(s) => { self.now.files.insert(m.path, s); } None => { self.now.files.remove(&m.path); } }
        }
        self.steps[last].begun = false;
        self.keep_steps(true)?;
        self.keep_now()?;
        Ok(self.steps[last].clone())
    }

    /// Puts back the old files of a step that did not come to its end. What somebody else wrote meanwhile stays.
    fn undo(&self, files: &[Moved]) {
        for m in files {
            let full = self.project.root().join(&m.path);
            if hash_of(&full).ok() == m.now && m.now.is_some() == full.exists() { let _ = self.put(self.project.root(), &m.path, m.was.as_deref(), None); }
        }
    }

    /// Writes one file from what is kept, or takes it away. With a stamp, only when it is still as it was then.
    fn put(&self, root: &Path, path: &str, hash: Option<&str>, stamp: Option<&str>) -> Result<(), String> {
        let full = if root == self.project.root() { self.project.resolve(path)? } else { root.join(path) };
        let same = || stamp.is_none_or(|s| stamp_of(&full) == s);
        if !same() { return Err(changed(path)) }
        let Some(hash) = hash else { return fs::remove_file(&full).or_else(|e| if e.kind() == ErrorKind::NotFound { Ok(()) } else { Err(e) }).map_err(|e| format!("{path} could not be taken away: {e}")) };
        let why = |e: std::io::Error| format!("{path} could not be put back: {e}");
        let dir = full.parent().unwrap_or(root);
        fs::create_dir_all(dir).map_err(why)?;
        let temp = beside(dir);
        let done = (|| {
            fs::copy(self.kept(hash), &temp).map_err(why)?;
            if hash_of(&temp).map_err(why)? != hash { return Err(format!("{path} could not be put back: this version is broken in the history.")) }
            if let Ok(m) = fs::metadata(&full) { fs::set_permissions(&temp, m.permissions()).map_err(why)?; }
            if !same() { return Err(changed(path)) }
            fs::rename(&temp, &full).map_err(why)
        })();
        if done.is_err() { let _ = fs::remove_file(&temp); }
        done
    }

    /// Puts the whole project as it was last seen where it was, or into another folder, which has to be empty or not there.
    /// The answer is how many files that were, and those that had not been kept.
    pub fn back_folder(&mut self, into: Option<&Path>) -> Result<(usize, Vec<String>), String> {
        let Some(_lock) = self.lock()? else { return Err(BUSY.into()) };
        self.load();
        let to = into.unwrap_or(self.project.root()).to_owned();
        if to.is_file() || if into.is_some() { holds(&to) } else { !walk(&to).is_empty() } { return Err(format!("{} is not empty.", to.display())) }
        fs::create_dir_all(&to).map_err(|e| format!("{} could not be made: {e}", to.display()))?;
        let mut left = vec![];
        for (path, s) in &self.now.files {
            if !is_kept(&s.hash) { left.push(path.clone()); continue }
            self.put(&to, path, Some(&s.hash), Some(""))?;
            // With its old stamp nobody who has it open takes it for a new one.
            if let Some(t) = s.stamp.split('-').next().and_then(|n| n.parse::<u128>().ok()) {
                let when = UNIX_EPOCH + Duration::new((t / 1_000_000_000) as u64, (t % 1_000_000_000) as u32);
                let _ = File::options().write(true).open(to.join(path)).and_then(|f| f.set_modified(when));
            }
        }
        Ok((self.now.files.len() - left.len(), left))
    }

    // --- Room --------------------------------------------------------------------------------

    /// Lets go of what is older or takes more room than the settings say. A look does it once a day.
    pub fn clean(&mut self) -> Result<(), String> {
        let Some(_lock) = self.lock()? else { return Err(BUSY.into()) };
        self.fresh()?;
        self.clean_up()
    }

    fn clean_up(&mut self) -> Result<(), String> {
        let sizes: HashMap<String, u64> = fs::read_dir(self.dir.join("kept")).into_iter().flatten().flatten().filter_map(|e| Some((e.file_name().into_string().ok()?, e.metadata().ok()?.len()))).collect();
        let mut named: HashMap<&str, usize> = HashMap::new();
        for h in self.steps.iter().flat_map(|s| &s.files).flat_map(|m| [&m.was, &m.now]).flatten().chain(self.now.files.values().map(|s| &s.hash)) { *named.entry(h).or_default() += 1; }
        let mut room: u64 = named.keys().filter_map(|h| sizes.get(*h)).sum();
        let old = written(now().saturating_sub(self.rules.days * DAY));
        let mut go = 0;
        while go + 1 < self.steps.len() && (self.steps[go].at < old || room > self.rules.room) {
            for h in self.steps[go].files.iter().flat_map(|m| [&m.was, &m.now]).flatten() {
                if let Some(n) = named.get_mut(h.as_str()) { *n -= 1; if *n == 0 { named.remove(h.as_str()); room -= sizes.get(h).copied().unwrap_or(0); } }
            }
            go += 1;
        }
        let gone: Vec<PathBuf> = sizes.keys().filter(|h| !named.contains_key(h.as_str())).map(|h| self.kept(h)).collect();
        // First the steps, so that none names what is not there.
        if go > 0 { self.steps.drain(..go); self.keep_steps(true)?; }
        for f in gone { let _ = fs::remove_file(f); }
        self.now.cleaned = now();
        self.keep_now()
    }
}

fn changed(path: &str) -> String { format!("{path}: {CHANGED}. Somebody else wrote it just now, so nothing was changed.") }

// --- Projects whose folder is gone -----------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Lost { pub folder: PathBuf, pub files: usize,
    /// When it was last there.
    pub seen: String }

/// The projects that are not where they were, the last seen first.
pub fn lost(all: &Path) -> Vec<Lost> {
    let mut out: Vec<Lost> = fs::read_dir(all).into_iter().flatten().flatten().filter_map(|e| {
        let about: About = read_json(&e.path().join("project.json"))?;
        if about.path.is_file() || holds(&about.path) { return None }
        let now: Now = read_json(&e.path().join("now.json"))?;
        Some(Lost { folder: about.path, files: now.files.len(), seen: written(about.seen) }).filter(|l| l.files > 0)
    }).collect();
    out.sort_by(|a, b| b.seen.cmp(&a.seen).then(a.folder.cmp(&b.folder)));
    out
}

/// The history of a folder, whether that is there or not. None: nobody ever looked at it.
pub fn of_folder(all: &Path, folder: &Path) -> Option<History> {
    let dir = place_of(all, folder);
    let about: About = read_json(&dir.join("project.json"))?;
    let mut h = History { project: Project::gone(about.path), dir, rules: Rules { on: true, days: u64::MAX / DAY, room: u64::MAX }, wait: WAIT, now: Now::default(), steps: vec![], known: false, empty: false, read: Default::default() };
    h.load();
    h.known.then_some(h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_moment_is_written() {
        for (s, says) in [(0, "1970-01-01T00:00:00Z"), (951_782_399, "2000-02-28T23:59:59Z"), (951_782_400, "2000-02-29T00:00:00Z"), (1_735_689_599, "2024-12-31T23:59:59Z"), (1_798_499_976, "2026-12-28T23:19:36Z")] { assert_eq!(utc(UNIX_EPOCH + Duration::from_secs(s)), says); }
    }
}
