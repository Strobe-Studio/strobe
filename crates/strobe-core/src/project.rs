//! A project is a plain folder. All reading and writing goes through here and stays inside it.
use crate::check::Finding;
use crate::scene_text::{self, Notes};
use crate::settings::{Settings, blank, understood};
use crate::{maps, script, yaml};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::time::UNIX_EPOCH;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use strobe_map::{Map, TileSet};
use strobe_sound::Tuning;
use strobe_player::{names, text, Art, Kind, Library, Picture, Scene, Shape, Styles, Type};

/// Said when a file is not as it was read: someone else, often an agent, wrote it.
pub const CHANGED: &str = "changed-on-disk";
const MAX_TEXT: u64 = 8 * 1024 * 1024;
const MAX_BYTES: u64 = 64 * 1024 * 1024;
const MAX_FONT: u64 = 40 * 1024 * 1024;
/// The most files the window is told about. It asks every second.
const MAX_FILES: usize = 20_000;

/// The scene of a new project.
const FIRST: &str = "scenes/scene-1.scene.yaml";

/// What makes a folder a project: its own settings. Nothing else in the code names this file or the one before it.
pub const FILE: &str = "strobe.yaml";
/// The same in older projects, as JSON. Opening one changes it over.
const OLD: &str = "strobe.json";

#[derive(Clone, Debug)]
pub struct Project { root: PathBuf,
    /// Whether opening it has just made the new file of the old one.
    changed_over: bool }

/// The file that a project's own settings are in: the old one only while there is no new one.
pub(crate) fn own_file(root: &Path) -> PathBuf {
    let new = root.join(FILE);
    if new.symlink_metadata().is_err() && root.join(OLD).exists() { root.join(OLD) } else { new }
}

/// A scene as New scene makes it: as large, fast and long as the settings say.
pub fn new_scene(name: &str, settings: &Settings) -> Scene {
    let mut s = Scene::new(name);
    let get = |n: &str| settings.get(&format!("scene.{n}")).map(|g| g.value).unwrap_or_default();
    if let [Some(w), Some(h)] = [0, 1].map(|i| get("size")[i].as_f64()) { s.size = [w as f32, h as f32]; }
    if let Some(n) = get("speed").as_f64() { s.fps = n as f32; }
    if let Some(n) = get("length").as_u64() { s.length = n as u32; }
    s
}

/// What a project is called that does not say it.
pub(crate) fn folder_name(root: &Path) -> String { root.file_name().map_or("Project".into(), |n| n.to_string_lossy().into_owned()) }

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Entry { pub path: String, pub kind: &'static str }

/// A name as a file name: "My scene!" becomes "my-scene".
pub fn slug(name: &str) -> Result<String, String> {
    let s: String = name.trim().to_lowercase().chars().map(|c| if c.is_alphanumeric() { c } else { '-' }).collect();
    let s = s.split('-').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-");
    if s.is_empty() { Err("Give it a name with letters or numbers.".into()) } else { Ok(s.chars().take(80).collect()) }
}

/// A name as part of a path, as it was written: only what file systems refuse is left out.
pub fn file_name(name: &str) -> Result<String, String> {
    let s: String = name.chars().filter(|c| !matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') && !c.is_control()).collect();
    // A dot in front hides a file, and Windows drops dots and spaces at the end.
    let s: String = s.trim_start_matches(|c: char| c == '.' || c.is_whitespace()).chars().take(80).collect();
    let s = s.trim_end_matches(|c: char| c == '.' || c.is_whitespace());
    if s.is_empty() { Err("Give it a name with letters or numbers.".into()) } else { Ok(s.into()) }
}

/// Files that are text although their name has no ending.
const TEXTS: &[&str] = &["readme", "license", "licence", "copying", "notice", "authors", "contributors", "changelog", "changes", "credits", "todo", "makefile", "dockerfile", "justfile"];

/// What a file is, by the end of its name. The window picks its view by this: see docs/design/window.md.
pub fn kind(name: &str) -> &'static str {
    if names::is_scene(name) { return "scene" }
    if names::is_clip(name) { return "clip" }
    let name = name.to_lowercase();
    if name.ends_with(maps::END) { return "map" }
    if name.ends_with(maps::TILES) { return "tiles" }
    let Some((_, end)) = name.rsplit_once('.') else { return if TEXTS.contains(&name.as_str()) { "text" } else { "other" } };
    match end {
        "md" => "doc",
        "txt" | "json" | "toml" | "yaml" | "yml" | "ini" | "cfg" | "log" | "xml" | "html" | "htm" | "css" | "srt" | "vtt" | "lrc" | "gpl" => "text",
        "ts" | "tsx" | "js" | "jsx" => "code",
        "csv" | "tsv" => "table",
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "svg" => "image",
        "wav" | "mp3" | "ogg" | "flac" | "m4a" | "aac" | "opus" | "aif" | "aiff" => "sound",
        "mid" | "midi" => "music",
        "ttf" | "otf" | "ttc" | "woff" | "woff2" => "font",
        "mp4" | "webm" | "mov" | "mkv" | "avi" | "m4v" => "video",
        "glb" | "gltf" | "obj" | "fbx" | "stl" | "blend" | "dae" | "usdz" => "model",
        _ => "other",
    }
}

/// The bytes as text, unless they are something else, like a picture.
fn text(path: &str, bytes: Vec<u8>) -> Result<String, String> {
    if bytes.contains(&0) { return Err(format!("{path} is not a text file. Open it in another app.")) }
    String::from_utf8(bytes).map_err(|_| format!("{path} is not saved as UTF-8 text. Save it as UTF-8 in another app, or open it there."))
}

/// Changes whenever the file does. Empty when there is none.
pub fn stamp_of(full: &Path) -> String {
    fs::metadata(full).ok().map_or(String::new(), |m| {
        let t = m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos());
        format!("{t}-{}", m.len())
    })
}

/// The file that a link leads to, also when that one is not there yet.
fn behind(full: &Path) -> PathBuf {
    let mut at = full.to_owned();
    // More links than this only lead round in a circle.
    for _ in 0..40 { match fs::read_link(&at) { Ok(to) => at = at.parent().unwrap_or(Path::new("")).join(to), Err(_) => break } }
    at
}

/// Writes a whole file in one step, so a crash never leaves half of it. A link stays a link, and the file keeps its
/// rights. With a stamp, only when the file is still as it was then: CHANGED if not. `own`: nobody else may read it.
pub fn put_file(full: &Path, name: &str, new: &str, stamp: Option<&str>, own: bool) -> Result<(), String> { put_bytes(full, name, new.as_bytes(), stamp, own) }

fn put_bytes(full: &Path, name: &str, new: &[u8], stamp: Option<&str>, own: bool) -> Result<(), String> {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let why = |e: std::io::Error| format!("{name} could not be saved: {e}");
    let same = || stamp.is_none_or(|s| stamp_of(full) == s);
    if !same() { return Err(CHANGED.into()) }
    let real = behind(full);
    let dir = real.parent().ok_or("no folder")?;
    fs::create_dir_all(dir).map_err(why)?;
    let temp = dir.join(format!(".{}.{}-{}.tmp", real.file_name().unwrap_or_default().to_string_lossy(), std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    let done = (|| {
        let mut how = fs::OpenOptions::new();
        how.write(true).create(true).truncate(true);
        #[cfg(unix)]
        if own { std::os::unix::fs::OpenOptionsExt::mode(&mut how, 0o600); }
        let mut file = how.open(&temp)?;
        file.write_all(new)?;
        if !own && let Ok(m) = fs::metadata(&real) { fs::set_permissions(&temp, m.permissions())?; }
        file.sync_all()?;
        drop(file);
        // That took a moment.
        if !same() { return Ok(false) }
        fs::rename(&temp, &real).map(|_| true)
    })();
    if !matches!(done, Ok(true)) { let _ = fs::remove_file(&temp); }
    if done.map_err(why)? { Ok(()) } else { Err(CHANGED.into()) }
}

impl Project {
    pub fn open(root: &str) -> Result<Self, String> {
        let root = fs::canonicalize(root).map_err(|e| format!("That folder could not be opened: {e}"))?;
        if !root.is_dir() { return Err("That is a file, not a folder.".into()) }
        let mut p = Project { root, changed_over: false };
        p.changed_over = p.change_over(|| true);
        Ok(p)
    }

    /// One whose folder may not be there, to put it back.
    pub(crate) fn gone(root: PathBuf) -> Self { Project { root, changed_over: false } }

    /// Makes the new settings file of the old one, and takes the old one away once the new one says the same. True when it
    /// is gone. Whenever that does not go, the old one stays and counts. `written` is asked after the new file is there:
    /// false ends it at once, as a crash would.
    fn change_over(&self, written: impl FnOnce() -> bool) -> bool {
        // Not there in most projects, and not our business when it is no text or lies elsewhere.
        let Ok((old, stamp)) = self.read(OLD) else { return false };
        let Ok(value) = understood(&old, true) else { return false };
        let ours = if self.root.join(FILE).symlink_metadata().is_ok() { None } else {
            let text = yaml::text(&value);
            if self.add(FILE, &text).is_err() || !written() { return false }
            Some(text)
        };
        if self.new_says(&value) && self.stamp(OLD).is_ok_and(|s| s == stamp) { return fs::remove_file(self.root.join(OLD)).is_ok() }
        // If somebody has written into the new one already, it is theirs.
        if ours.is_some_and(|t| self.read(FILE).is_ok_and(|(now, _)| now == t)) { let _ = fs::remove_file(self.root.join(FILE)); }
        false
    }

    fn new_says(&self, value: &Value) -> bool { self.read(FILE).is_ok_and(|(t, _)| understood(&t, false).is_ok_and(|v| v == *value)) }

    /// What to tell people when opening it changed the project over.
    pub fn news(&self) -> Option<String> { self.changed_over.then(|| format!("{OLD} is now {FILE}.")) }

    /// The old settings file when it lies beside a new one that says something else, and what to do about it.
    pub(crate) fn left_over(&self) -> Option<(&'static str, String)> {
        if ![FILE, OLD].iter().all(|f| self.root.join(f).exists()) { return None }
        if self.read(OLD).is_ok_and(|(t, _)| understood(&t, true).is_ok_and(|v| self.new_says(&v))) { return None }
        Some((OLD, format!("is not used any more, {FILE} is. Look whether something in it is missing there, then delete it.")))
    }

    /// The settings file of a new project.
    pub fn starter(name: &str) -> String { format!("# Settings of this project. \"strobe settings\" lists what else can stand here.\n{}", yaml::text(&json!({ "strobe": 1, "name": name }))) }

    /// Opens the project that a file or folder is in.
    pub fn around(path: &Path) -> Result<Self, String> { Self::open(&Self::seen(path)?.root.to_string_lossy()) }

    /// The same, but only to look: an old settings file stays what it is.
    pub fn seen(path: &Path) -> Result<Self, String> {
        let full = fs::canonicalize(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let root = full.ancestors().find(|p| own_file(p).exists()).ok_or_else(|| format!("This is not in a Strobe project: there is no {FILE}."))?;
        Ok(Project { root: root.into(), changed_over: false })
    }

    /// Opens a folder and adds the starting files it does not have. Nothing existing is changed.
    pub fn create(root: &str) -> Result<Self, String> {
        let p = Self::open(root)?;
        let name = p.name();
        let has_scene = p.files().iter().any(|f| f.kind == "scene");
        // An old one that could not be changed over still counts.
        let mut starter = if own_file(&p.root).exists() { vec![] } else { vec![(FILE, Self::starter(&name))] };
        starter.extend(GUIDES.iter().map(|(path, text)| (*path, text.to_string())));
        starter.extend(STARTERS.iter().filter(|(path, _)| *path != OPENS || !has_scene).map(|(path, text)| (*path, text.replace("{name}", &name))));
        if !has_scene { starter.push((FIRST, scene_text::write(FIRST, &Scene::new("Scene 1"), &Notes::default()))); }
        // A link counts as there, wherever it leads.
        let new = |path: &str| p.root.join(path).symlink_metadata().is_err() && p.resolve(path).is_ok();
        // With styles of its own it has its fonts too.
        if new(STYLES) && new(FONT.0) { put_bytes(&p.resolve(FONT.0)?, FONT.0, FONT.1, None, false)?; }
        for (path, text) in starter { if new(path) { p.write(path, &text, None)?; } }
        Ok(p)
    }

    /// The file of a clip with this name: "Play button" is library/Play button.clip.yaml.
    pub fn clip_path(name: &str) -> Result<String, String> { Ok(format!("library/{}.clip.yaml", file_name(name)?)) }

    /// The file of a clip whose name may have folders in it: "soldier/back/shoot" is library/soldier/back/shoot.clip.yaml.
    pub fn clip_place(name: &str) -> Result<String, String> {
        let parts = name.split('/').map(file_name).collect::<Result<Vec<_>, _>>()?;
        if let Some(f) = parts[..parts.len() - 1].iter().find(|f| matches!(f.as_str(), "target" | "node_modules")) { return Err(format!("A folder cannot be called {f}: Strobe does not look into it. Choose another name.")) }
        Ok(format!("library/{}.clip.yaml", parts.join("/")))
    }

    /// What its settings call it, or else its folder.
    pub fn name(&self) -> String {
        let file = own_file(&self.root);
        let said = fs::read_to_string(&file).ok().and_then(|t| understood(&t, file.ends_with(OLD)).ok());
        said.as_ref().and_then(|v| v["name"].as_str()).filter(|n| !blank(n)).map_or_else(|| folder_name(&self.root), str::to_owned)
    }
    pub fn root(&self) -> &Path { &self.root }

    /// Where a path in the project is. Refuses anything that leads out of it, links included.
    pub fn resolve(&self, path: &str) -> Result<PathBuf, String> {
        let rel = Path::new(path);
        let out = || format!("\"{path}\" is outside the project.");
        if path.is_empty() || !rel.components().all(|c| matches!(c, Component::Normal(_))) { return Err(out()) }
        // Nothing is written into a folder that somebody took away: all of it can be put back.
        if !self.root.is_dir() { return Err(format!("The project's folder is gone: {}", self.root.display())) }
        let full = self.root.join(rel);
        let mut there = full.as_path();
        while there.symlink_metadata().is_err() { there = there.parent().ok_or_else(out)?; }
        if !fs::canonicalize(there).map_err(|_| out())?.starts_with(&self.root) { return Err(out()) }
        Ok(full)
    }

    /// The project's files that are not hidden, by path, as many as the window is told about. Settings beside a sound or
    /// a song are part of it and not a file of their own, as long as it is there.
    pub fn files(&self) -> Vec<Entry> {
        let mut all = self.list(MAX_FILES);
        let there: HashSet<String> = all.iter().filter_map(|f| Self::beside(&f.path)).collect();
        all.retain(|f| !there.contains(&f.path));
        all
    }

    /// The same with a limit of your own. usize::MAX is all of them.
    pub fn list(&self, most: usize) -> Vec<Entry> {
        let mut out = vec![];
        let mut dirs = vec![(self.root.clone(), String::new())];
        while let Some((dir, before)) = dirs.pop() {
            for e in fs::read_dir(&dir).into_iter().flatten().flatten() {
                let name = e.file_name();
                let name = name.to_string_lossy();
                let Ok(what) = e.file_type() else { continue };
                if name.starts_with('.') || out.len() >= most { continue }
                // Links are left out, so a loop cannot trap us.
                if what.is_dir() { if !matches!(&*name, "node_modules" | "target") { dirs.push((e.path(), format!("{before}{name}/"))); } }
                else if what.is_file() { out.push(Entry { path: format!("{before}{name}"), kind: kind(&name) }); }
            }
        }
        out.sort_unstable_by(|a, b| a.path.cmp(&b.path));
        out
    }

    /// Where a file is on this computer, and its size in bytes.
    pub fn info(&self, path: &str) -> Result<(PathBuf, u64), String> {
        let full = self.resolve(path)?;
        let m = fs::metadata(&full).map_err(|e| format!("{path} could not be read: {e}"))?;
        if m.is_file() { Ok((full, m.len())) } else { Err(format!("{path} is a folder.")) }
    }

    /// Changes whenever the file does. Empty when there is none.
    pub fn stamp(&self, path: &str) -> Result<String, String> {
        Ok(stamp_of(&self.resolve(path)?))
    }

    /// The text and its stamp.
    pub fn read(&self, path: &str) -> Result<(String, String), String> {
        let (bytes, stamp) = self.load(path, MAX_TEXT)?;
        Ok((text(path, bytes)?, stamp))
    }

    /// The file with the settings of a sound or a song, whether it is there or not. None for all other files.
    pub fn beside(path: &str) -> Option<String> { matches!(kind(path), "sound" | "music").then(|| format!("{path}.yaml")) }

    /// What is set for a sound in the file beside it. Without one it plays as it is.
    pub fn tuning(&self, path: &str) -> Result<Tuning, String> { self.tuned(path).map_err(|f| f.to_string()) }

    /// The same, and what is wrong with its line.
    pub(crate) fn tuned(&self, path: &str) -> Result<Tuning, Finding> {
        let Some(file) = Self::beside(path) else { return Ok(Tuning::default()) };
        let bad = |line: Option<usize>, says: String| Finding { path: file.clone(), line: line.map(|n| n as u32), says };
        if self.stamp(&file).map_err(|e| bad(None, e))?.is_empty() { return Ok(Tuning::default()) }
        let text = self.read(&file).map_err(|e| bad(None, e))?.0;
        let value = yaml::read(&text).map_err(|w| bad(Some(w.line), w.says))?;
        Tuning::from_value(&value).map_err(|w| bad(if w.field.is_empty() { Some(1) } else { yaml::line(&text, &[&w.field]) }, w.says))
    }

    /// Sets how a sound plays, in the file beside it. Comments in it stay, and it goes when nothing is set any more.
    pub fn tune(&self, path: &str, tuning: &Tuning) -> Result<(), String> {
        let Some(file) = Self::beside(path).filter(|_| kind(path) == "sound") else { return Err(format!("{path} is not a sound.")) };
        let new = tuning.to_value();
        // Nothing is written that could not be read again.
        Tuning::from_value(&new).map_err(|w| w.says)?;
        let stamp = self.stamp(&file)?;
        if stamp.is_empty() { return if tuning.is_plain() { Ok(()) } else { self.write(&file, &yaml::text(&new), Some("")).map(|_| ()) } }
        // One that cannot be read may hold what somebody still wants.
        let old = self.tuned(path).map_err(|f| format!("{f} Mend this first. Nothing was changed."))?.to_value();
        if tuning.is_plain() {
            if self.stamp(&file)? != stamp { return Err(CHANGED.into()) }
            return fs::remove_file(self.resolve(&file)?).map_err(|e| format!("{file} could not be taken away: {e}"))
        }
        let (Value::Object(old), Value::Object(new)) = (old, new) else { return Ok(()) };
        let changes: Vec<yaml::Change> = old.keys().chain(new.keys().filter(|n| !old.contains_key(*n))).filter(|n| old.get(*n) != new.get(*n)).map(|n| (vec![n.clone()], new.get(n).cloned())).collect();
        let text = yaml::set_all(&self.read(&file)?.0, &changes).map_err(|w| format!("{file}:{}: {}", w.line, w.says))?;
        self.write(&file, &text, Some(&stamp)).map(|_| ())
    }

    /// A scene or clip, read and checked, and its stamp.
    pub fn scene(&self, path: &str) -> Result<(Scene, String), String> {
        let (text, stamp) = self.read(path)?;
        Ok((scene_text::read(path, &text)?, stamp))
    }

    /// The same with the comments in it, for whoever will write it again.
    pub fn noted(&self, path: &str) -> Result<(Scene, Notes, String), String> {
        let (text, stamp) = self.read(path)?;
        let (scene, notes) = scene_text::open(path, &text)?;
        Ok((scene, notes, stamp))
    }

    /// A map, read and checked, and its stamp. Everything that opens one of a project goes through here.
    pub fn map(&self, path: &str) -> Result<(Map, String), String> {
        let (text, stamp) = self.read(path)?;
        Ok((maps::read_map(&text).map_err(|w| format!("Line {}: {}", w.line, w.says))?, stamp))
    }

    /// A tile set, and its stamp.
    pub fn tiles(&self, path: &str) -> Result<(TileSet, String), String> {
        let (text, stamp) = self.read(path)?;
        Ok((TileSet::parse(&text)?, stamp))
    }

    /// The project's text styles, and what is wrong with them although they can be read. None: it has no file of them, and
    /// the one a new project gets counts.
    pub fn styles(&self) -> Result<Option<(Styles, Vec<yaml::Wrong>)>, yaml::Wrong> {
        let why = |says| yaml::Wrong { line: 1, says };
        if self.stamp(STYLES).map_err(why)?.is_empty() { return Ok(None) }
        read_styles(&self.read(STYLES).map_err(why)?.0).map(Some)
    }

    /// The bytes of a file that is not text, such as a picture, and its stamp.
    pub fn bytes(&self, path: &str) -> Result<(Vec<u8>, String), String> { self.load(path, MAX_BYTES) }

    fn load(&self, path: &str, most: u64) -> Result<(Vec<u8>, String), String> {
        let full = self.resolve(path)?;
        let stamp = self.stamp(path)?;
        let why = |e: std::io::Error| format!("{path} could not be read: {e}");
        if fs::metadata(&full).map_err(why)?.len() > most { return Err(format!("{path} is too large to open here.")) }
        Ok((fs::read(full).map_err(why)?, stamp))
    }

    /// Writes the whole file in one step, so a crash never leaves half of it. With a
    /// stamp, only when the file is still as it was then.
    pub fn write(&self, path: &str, new: &str, stamp: Option<&str>) -> Result<String, String> {
        let full = self.resolve(path)?;
        if let Some(s) = stamp && self.stamp(path)? != s { return Err(CHANGED.into()) }
        // Text never replaces a picture or a sound.
        if full.is_file() { text(path, fs::read(&full).map_err(|e| format!("{path} could not be saved: {e}"))?)?; }
        put_file(&full, path, new, stamp, false)?;
        self.stamp(path)
    }

    /// Makes a new file, never over an existing one. A scene or a clip is there already with either ending.
    pub fn add(&self, path: &str, text: &str) -> Result<(), String> {
        let what = kind(path);
        let twins = if matches!(what, "scene" | "clip") { names::both(names::stem(path), what).to_vec() } else { vec![] };
        for p in twins.iter().map(String::as_str).chain([path]) { if self.resolve(p)?.exists() { return Err(format!("{p} already exists.")) } }
        self.write(path, text, Some("")).map(|_| ())
    }
}

/// A file as it was read: its text and its stamp.
struct Was { text: String, stamp: String }

/// All scenes and clips of a project, and other texts as they are asked for, to be changed together: every change is
/// written, or none.
pub struct Together { project: Project, was: BTreeMap<String, Was>, before: BTreeMap<String, Scene>,
    pub scenes: BTreeMap<String, Scene>,
    /// Other files, such as a list. Only those that were read with `text`.
    pub texts: BTreeMap<String, String>,
    /// What the files with a new name were called.
    from: BTreeMap<String, String>,
    /// Other files that go, since their text is in a new one.
    gone: BTreeSet<String> }

/// A file as it is told apart from others: capital letters do not count, nor does the form of a scene or a clip.
fn place(path: &str) -> String { match kind(path) { what @ ("scene" | "clip") => format!("{}.{what}", names::stem(path)), _ => path.to_owned() }.to_lowercase() }

impl Together {
    /// Reads them all. One that cannot be read may name what is about to change, so it stops everything.
    pub fn read(project: &Project) -> Result<Together, String> {
        let mut t = Together { project: project.clone(), was: BTreeMap::new(), before: BTreeMap::new(), scenes: BTreeMap::new(), texts: BTreeMap::new(), from: BTreeMap::new(), gone: BTreeSet::new() };
        for f in project.list(usize::MAX).into_iter().filter(|f| matches!(f.kind, "scene" | "clip")) {
            let (text, stamp) = project.read(&f.path)?;
            t.scenes.insert(f.path.clone(), scene_text::read(&f.path, &text).map_err(|e| format!("{}: {}. Nothing was changed.", f.path, e.trim_end_matches('.')))?);
            t.was.insert(f.path, Was { text, stamp });
        }
        t.before = t.scenes.clone();
        Ok(t)
    }

    /// Reads another file, to be changed with the rest. None when there is none.
    pub fn text(&mut self, path: &str) -> Result<Option<String>, String> {
        if self.project.stamp(path)?.is_empty() { return Ok(None) }
        let (text, stamp) = self.project.read(path)?;
        self.texts.insert(path.into(), text.clone());
        self.was.insert(path.into(), Was { text: text.clone(), stamp });
        Ok(Some(text))
    }

    /// Gives clips other files, all at once, so two can change places. Everything that names them follows.
    pub fn rename(&mut self, moves: &BTreeMap<String, String>) -> Result<(), String> {
        let there: BTreeMap<String, String> = self.project.list(usize::MAX).into_iter().map(|f| (place(&f.path), f.path)).collect();
        let mut taken = BTreeSet::new();
        for (from, to) in moves {
            if kind(from) != "clip" || !self.scenes.contains_key(from) { return Err(format!("There is no clip {from}.")) }
            if kind(to) != "clip" { return Err(format!("{to} is not the name of a clip: it has to end in .clip.yaml or .clip.json.")) }
            if names::is_yaml(from) != names::is_yaml(to) { return Err(format!("{from} keeps its ending, so it cannot become {to}. strobe to-yaml changes a whole project over.")) }
            self.project.resolve(to)?;
            if !taken.insert(place(to)) { return Err(format!("Two clips would be {to}. Give each a name of its own.")) }
            if let Some(o) = there.get(&place(to)).filter(|o| !moves.contains_key(*o)) { return Err(format!("{o} is there already. Choose another name than {to}.")) }
        }
        self.move_all(moves);
        let stem = |p: &str| names::stem(p.rsplit('/').next().unwrap_or(p)).to_owned();
        // One that was given another name inside keeps it.
        for (from, to) in moves { if let Some(s) = self.scenes.get_mut(to) && s.name == stem(from) { s.name = stem(to); } }
        Ok(())
    }

    /// Makes every scene, clip and play script that is still JSON a YAML file. Everything that names them in a scene or a clip follows.
    /// Gives from which file to which, and in how many places each file names one.
    pub fn to_yaml(&mut self) -> Result<(BTreeMap<String, String>, BTreeMap<String, usize>), String> {
        let mut moves = BTreeMap::new();
        for from in self.scenes.keys().filter(|p| !names::is_yaml(p)) {
            let what = kind(from);
            let to = format!("{}.{what}.yaml", names::stem(from));
            if let Some(o) = self.scenes.keys().find(|p| *p != from && place(p) == place(from)) { return Err(format!("{from} and {o} are the same {what} twice. Keep one. Nothing was changed.")) }
            moves.insert(from.clone(), to);
        }
        let named = self.move_all(&moves);
        moves.extend(self.scripts_to_yaml()?);
        Ok((moves, named))
    }

    /// The play scripts. Each new one is read again and has to say the same as the old one.
    fn scripts_to_yaml(&mut self) -> Result<BTreeMap<String, String>, String> {
        let mut moves = BTreeMap::new();
        let files = self.project.list(usize::MAX);
        for from in files.iter().map(|f| &f.path).filter(|p| p.starts_with("tests/")) {
            let Some(name) = from.strip_suffix(script::OLD) else { continue };
            let to = format!("{name}{}", script::END);
            if let Some(o) = files.iter().find(|f| f.path.to_lowercase() == to.to_lowercase()) { return Err(format!("{from} and {} are the same play script twice. Keep one. Nothing was changed.", o.path)) }
            let old = self.text(from)?.unwrap_or_default();
            // As JSON first: there 1e3 is a number.
            let says = serde_json::from_str(old.trim_start_matches('\u{feff}')).or_else(|_| yaml::read(&old)).map_err(|w| format!("{from}:{}: {} Nothing was changed.", w.line, w.says))?;
            let new = yaml::text(&says);
            if yaml::read(&new).ok() != Some(says) { return Err(format!("{from} would not say the same as YAML. Nothing was changed. Write it anew by hand.")) }
            self.texts.remove(from);
            self.texts.insert(to.clone(), new);
            self.gone.insert(from.clone());
            moves.insert(from.clone(), to);
        }
        Ok(moves)
    }

    /// Gives files other names, and changes every shape and setting that names them. Says in how many places of each file,
    /// by its old name.
    fn move_all(&mut self, moves: &BTreeMap<String, String>) -> BTreeMap<String, usize> {
        let count = std::cell::Cell::new(0);
        let follow = |f: &mut String| if let Some(to) = moves.get(f) { f.clone_from(to); count.set(count.get() + 1); };
        fn each(shapes: &mut [Shape], follow: &dyn Fn(&mut String)) {
            for s in shapes {
                if s.kind == Kind::Clip && let Some(f) = &mut s.src { follow(f); }
                for v in s.set.values_mut() { if let serde_json::Value::String(f) = v { follow(f); } }
                each(&mut s.inside, follow);
            }
        }
        let mut named = BTreeMap::new();
        for (path, s) in &mut self.scenes {
            for o in s.settings.iter_mut().filter(|o| o.kind == Type::Clip) { if let serde_json::Value::String(f) = &mut o.value { follow(f); } }
            for k in s.layers.iter_mut().flat_map(|l| &mut l.keys) { each(&mut k.shapes, &follow); }
            if count.get() > 0 { named.insert(path.clone(), count.take()); }
        }
        // All leave before any arrives, since two may change places.
        let gone: Vec<_> = moves.iter().filter_map(|(from, to)| Some((to, self.scenes.remove(from)?, self.from.remove(from).unwrap_or_else(|| from.clone())))).collect();
        for (to, s, from) in gone { self.scenes.insert(to.clone(), s); self.from.insert(to.clone(), from); }
        named
    }

    /// The text of a scene or a clip, with the comments that its file had.
    fn text_of(&self, path: &str, scene: &Scene) -> Result<String, String> {
        let from = self.from.get(path).map_or(path, String::as_str);
        let notes = match (self.was.get(from), self.before.get(from)) { (Some(w), Some(was)) if names::is_yaml(from) => Notes::of(&w.text).follow(was, scene), _ => Notes::default() };
        let text = scene_text::write(path, scene, &notes);
        scene_text::says(path, &text, scene).map_err(|e| format!("{path}: {}. Nothing was changed.", e.trim_end_matches('.')))?;
        Ok(text)
    }

    /// Whether every scene and clip can be written as it is now, without writing any.
    pub fn check(&self) -> Result<(), String> { self.scenes.iter().filter(|(p, s)| self.before.get(*p) != Some(*s)).try_for_each(|(p, s)| self.text_of(p, s).map(|_| ())) }

    /// Writes what is different. A file that somebody changed meanwhile stops it, and what was written is put back.
    /// Gives the files that were written or taken away.
    pub fn write(self) -> Result<Vec<String>, String> {
        let mut new: Vec<(String, String)> = vec![];
        for (path, s) in self.scenes.iter().filter(|(p, s)| self.before.get(*p) != Some(*s)) {
            new.push((path.clone(), self.text_of(path, s)?));
        }
        new.extend(self.texts.iter().filter(|(p, t)| self.was.get(*p).is_none_or(|w| w.text != **t)).map(|(p, t)| (p.clone(), t.clone())));
        let gone: Vec<&String> = self.before.keys().filter(|p| !self.scenes.contains_key(*p)).chain(&self.gone).collect();
        let stamp = |p: &str| self.was.get(p).map_or("", |w| w.stamp.as_str());
        let changed = |p: &str| format!("{p} was changed by someone else just now. Nothing was changed here. Try again.");
        for p in new.iter().map(|n| &n.0).chain(gone.iter().copied()) { if self.project.stamp(p)? != stamp(p) { return Err(changed(p)) } }
        let mut done: Vec<&str> = vec![];
        let result = (|| {
            for (path, text) in &new {
                self.project.write(path, text, Some(stamp(path))).map_err(|e| if e == CHANGED { changed(path) } else { e })?;
                done.push(path);
            }
            for path in &gone {
                if self.project.stamp(path)? != stamp(path) { return Err(changed(path)) }
                let full = self.project.resolve(path)?;
                // Where capital letters do not count, the new file is this one.
                let twin = new.iter().find(|(p, _)| p.to_lowercase() == path.to_lowercase()).and_then(|(p, _)| self.project.resolve(p).ok());
                if twin.is_some_and(|t| fs::canonicalize(&t).ok() == fs::canonicalize(&full).ok()) { continue }
                fs::remove_file(full).map_err(|e| format!("{path} could not be taken away: {e}"))?;
                done.push(path);
            }
            Ok(())
        })();
        if let Err(e) = result {
            for path in done.into_iter().rev() {
                match self.was.get(path) { Some(w) => { let _ = self.project.write(path, &w.text, None); } None => { let _ = self.project.resolve(path).map(fs::remove_file); } }
            }
            return Err(e)
        }
        Ok(new.into_iter().map(|n| n.0).chain(gone.into_iter().cloned()).collect())
    }
}

/// Gives a clip another file, such as library/soldier/walk.clip.yaml, and changes every scene and clip that names it.
/// Gives the files that were changed.
pub fn rename_clip(project: &Project, from: &str, to: &str) -> Result<Vec<String>, String> {
    if from == to { return Ok(vec![]) }
    let mut all = Together::read(project)?;
    all.rename(&BTreeMap::from([(from.to_owned(), to.to_owned())]))?;
    all.write()
}

macro_rules! template { ($($path:literal),* $(,)?) => { &[$(($path, include_str!(concat!("../template/", $path)))),*] } }
/// The guides for agents that every project gets. They are ordinary files in template/.
pub const GUIDES: &[(&str, &str)] = template!["AGENTS.md", "CLAUDE.md", ".agents/skills/project-layout/SKILL.md", ".agents/skills/scenes/SKILL.md", ".agents/skills/clips/SKILL.md", ".agents/skills/game-code/SKILL.md", ".agents/skills/game-testing/SKILL.md", ".agents/skills/maps/SKILL.md", ".agents/skills/drawing/SKILL.md", ".agents/skills/documents/SKILL.md", ".agents/skills/settings/SKILL.md", ".agents/skills/check-your-work/SKILL.md", ".mcp.json", "opencode.json"];
/// A play script that opens the first scene. It passes from the first moment, and shows the form.
const OPENS: &str = "tests/opens.play.yaml";
/// The text styles of a project.
pub const STYLES: &str = "fonts/styles.yaml";
/// The font of a new project, which one without styles of its own is shown with too.
pub const FONT: (&str, &[u8]) = ("fonts/Inter.ttf", include_bytes!("../template/fonts/Inter.ttf"));
/// Documents to start from and fill in, the text styles with the licence of their font, and the script for a project that gets the first scene.
pub const STARTERS: &[(&str, &str)] = template!["docs/game-design.md", "docs/art-style.md", "tests/opens.play.yaml", "fonts/styles.yaml", "fonts/Inter-OFL.txt"];

pub(crate) fn read_art(project: &Project, name: &str) -> Result<Art, String> { Art::parse(&project.read(name)?.0) }
pub(crate) fn read_picture(project: &Project, name: &str) -> Result<Picture, String> { Picture::parse(&project.bytes(name)?.0) }

pub(crate) fn read_font(project: &Project, name: &str) -> Result<Arc<[u8]>, String> { Ok(project.load(name, MAX_FONT)?.0.into()) }
/// Said when a font file holds something else.
pub(crate) const NO_FONT: &str = "is no font that can be read. Use a .ttf or .otf file.";

/// The styles in a file, and what is wrong with them although they can be read.
pub fn read_styles(text: &str) -> Result<(Styles, Vec<yaml::Wrong>), yaml::Wrong> {
    let text = yaml::ended(text);
    let tree = yaml::tree(&text)?;
    let placed = |b: strobe_map::Bad| {
        let way: Vec<&str> = b.at.iter().map(String::as_str).collect();
        yaml::Wrong { line: (1..=way.len()).rev().find_map(|n| yaml::line_in(&text, &tree, &way[..n])).unwrap_or(1), says: b.says }
    };
    // A style may be called 1, and the characters may be digits.
    let styles = Styles::parse(&yaml::value_where(&tree, &|way| matches!(way, ["styles", "name" | "chars"]))).map_err(placed)?;
    let wrong = styles.check().into_iter().map(placed).collect();
    Ok((styles, wrong))
}

/// The styles of a new project.
pub fn usual_styles() -> Styles { STARTERS.iter().find(|s| s.0 == STYLES).and_then(|s| read_styles(s.1).ok()).map(|s| s.0).unwrap_or_default() }

/// The font files that texts need: those of their styles, those they name themselves, and that of the usual style.
pub(crate) fn fonts_of<'a>(styles: &Styles, texts: impl Iterator<Item = &'a Shape>) -> BTreeSet<String> {
    let (mut fonts, mut names) = (BTreeSet::new(), BTreeSet::new());
    for s in texts {
        names.extend([Some(text::USUAL), s.style.as_deref()].into_iter().flatten());
        if let Some(l) = &s.letters { fonts.extend(l.fonts().map(str::to_owned)); }
    }
    for s in names.into_iter().filter_map(|n| styles.find(n)) { fonts.extend(s.letters.fonts().map(str::to_owned)); }
    fonts
}

type File = (Kind, String);

/// The files of a scene as they were last read, so only what has changed is read again.
#[derive(Default)]
pub(crate) struct Shelf { stamps: HashMap<File, String>,
    /// Every clip that could be read, also those the library goes without because they are inside themselves.
    clips: HashMap<String, Arc<Scene>>,
    /// The same for maps.
    pub(crate) maps: HashMap<String, Arc<Map>>,
    /// The project has no styles that can be read, so those of a new one are used, with their font.
    usual: bool }

/// What a round of reading comes to.
#[derive(Default)]
pub(crate) struct News { pub changed: bool, pub problems: Vec<String> }

/// Brings a library up to date with a scene and all the clips and maps in it: their art, their pictures, their clips and tiles.
/// Files that are not used any more are forgotten.
pub(crate) fn gather(project: &Project, scene: &Scene, shelf: &mut Shelf, library: &mut Library) -> News {
    let mut round = Round { project, shelf, library, seen: HashSet::new(), news: News::default(), texts: vec![] };
    round.scene(scene);
    round.letters();
    let Round { seen, mut news, .. } = round;
    let used = |kind, name: &str| seen.contains(&(kind, name.to_owned()));
    let before = shelf.stamps.len();
    shelf.stamps.retain(|f, _| seen.contains(f));
    news.changed |= shelf.stamps.len() != before;
    shelf.clips.retain(|n, _| used(Kind::Clip, n));
    shelf.maps.retain(|n, _| used(Kind::Map, n));
    library.tiles.retain(|n, _| used(Kind::Map, n));
    let casts: Vec<(&str, Scene)> = shelf.maps.iter().map(|(n, m)| (n.as_str(), maps::cast(m, library.tiles.get(&m.tiles).map(|t| &**t)))).collect();
    // The scene itself has no name here.
    let all: BTreeMap<&str, &Scene> = shelf.clips.iter().map(|(n, c)| (n.as_str(), &**c)).chain(casts.iter().map(|(n, c)| (*n, c))).chain([("", scene)]).collect();
    let (within, mut loops) = (within(&all), BTreeSet::new());
    let mut done = HashSet::new();
    for n in within.keys() { if !done.contains(n.as_str()) { around(n, &within, &mut vec![], &mut done, &mut loops); } }
    library.fonts().retain(|n| used(Kind::Text, n));
    library.art.retain(|n, _| used(Kind::Art, n));
    library.pictures.retain(|n, _| used(Kind::Pixels, n));
    library.clips = shelf.clips.iter().filter(|(n, _)| !loops.contains(*n)).map(|(n, c)| (n.clone(), c.clone())).collect();
    library.maps = shelf.maps.iter().filter(|(n, _)| !loops.contains(*n)).map(|(n, m)| (n.clone(), m.clone())).collect();
    news.problems.extend(loops.iter().map(|n| format!("{n} is inside itself")));
    news
}

/// The clips and maps that each scene, clip or map can show, by its name. A shape tied to a setting can show whatever that setting is
/// given anywhere among these files.
pub(crate) fn within(all: &BTreeMap<&str, &Scene>) -> BTreeMap<String, BTreeSet<String>> {
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    // The clips that each clip's settings can be.
    let mut can: BTreeMap<(&str, &str), BTreeSet<&str>> = BTreeMap::new();
    for (name, scene) in all { for s in scene.settings.iter().filter(|s| s.kind == Type::Clip) { can.entry((name, &s.name)).or_default().extend(s.value.as_str()); } }
    // What is set on one clip can be passed on to the next, so go round until nothing is new.
    loop {
        let mut more = false;
        for (name, scene) in all {
            for map in scene.maps() { more |= !out.get(*name).is_some_and(|o| o.contains(map)) && out.entry((*name).into()).or_default().insert(map.into()); }
            for s in scene.instances() {
                let shows: Vec<&str> = match s.tie.get("src") { Some(t) => can.get(&(*name, t.as_str())).into_iter().flatten().copied().collect(), None => s.src.as_deref().into_iter().collect() };
                for clip in shows {
                    if !out.get(*name).is_some_and(|o| o.contains(clip)) { out.entry((*name).into()).or_default().insert(clip.into()); more = true; }
                    let Some((clip, of)) = all.get_key_value(clip) else { continue };
                    for setting in of.settings.iter().filter(|s| s.kind == Type::Clip) {
                        let passed = s.tie.get(&format!("set.{}", setting.name)).and_then(|t| can.get(&(*name, t.as_str()))).cloned().unwrap_or_default();
                        let given = s.set.get(&setting.name).filter(|v| setting.takes(v)).and_then(|v| v.as_str());
                        let into = can.entry((clip, &setting.name)).or_default();
                        let before = into.len();
                        into.extend(passed.into_iter().chain(given));
                        more |= into.len() > before;
                    }
                }
            }
        }
        if !more { return out }
    }
}

/// Finds the clips that are inside themselves, going in from one of them. `path` is what we are in.
fn around<'a>(name: &'a str, within: &'a BTreeMap<String, BTreeSet<String>>, path: &mut Vec<&'a str>, done: &mut HashSet<&'a str>, loops: &mut BTreeSet<String>) {
    path.push(name);
    for n in within.get(name).into_iter().flatten() {
        if path.contains(&n.as_str()) { loops.insert(n.clone()); } else if !done.contains(n.as_str()) { around(n, within, path, done, loops); }
    }
    path.pop();
    done.insert(name);
}

struct Round<'a> { project: &'a Project, shelf: &'a mut Shelf, library: &'a mut Library, seen: HashSet<File>, news: News,
    /// Every text that was met, without what is inside it.
    texts: Vec<Shape> }

impl Round<'_> {
    fn scene(&mut self, scene: &Scene) {
        self.texts.extend(scene.texts().map(|s| Shape { style: s.style.clone(), letters: s.letters.clone(), ..Shape::new("", Kind::Text, 0.0, 0.0, 0.0, 0.0) }));
        for n in scene.art().collect::<BTreeSet<_>>() { self.file(Kind::Art, n); }
        for n in scene.pictures().collect::<BTreeSet<_>>() { self.file(Kind::Pixels, n); }
        for n in scene.clips().collect::<BTreeSet<_>>() {
            if !self.file(Kind::Clip, n) { continue }
            let Some(clip) = self.shelf.clips.get(n).cloned() else { continue };
            self.scene(&clip);
        }
        for n in scene.maps().collect::<BTreeSet<_>>() {
            if !self.file(Kind::Map, n) { continue }
            let Some(map) = self.shelf.maps.get(n).cloned() else { continue };
            self.file(Kind::Map, &map.tiles);
            let cast = maps::cast(&map, self.library.tiles.get(&map.tiles).map(|t| &**t));
            self.scene(&cast);
        }
    }

    /// Reads the styles and the fonts of the texts that were met.
    fn letters(&mut self) {
        if self.texts.is_empty() { self.library.styles = Styles::default(); return }
        self.file(Kind::Text, STYLES);
        for n in fonts_of(&self.library.styles, self.texts.iter()) { self.file(Kind::Text, &n); }
    }

    fn styles(&mut self) -> Option<String> {
        let (styles, wrong) = match self.project.styles() { Ok(s) => (s.map(|s| s.0), None), Err(w) => (None, Some(format!("{STYLES}: Line {}: {}", w.line, w.says))) };
        self.shelf.usual = styles.is_none();
        self.library.styles = styles.unwrap_or_else(usual_styles);
        wrong
    }

    fn font(&mut self, n: &str, usual: bool) -> Option<String> {
        let read = if usual { Ok(FONT.1.into()) } else { read_font(self.project, n) };
        let wrong = match read { Ok(b) => if self.library.fonts().add(n, b) { return None } else { NO_FONT.to_owned() }, Err(e) => e };
        self.library.fonts().remove(n);
        Some(format!("{n}: {wrong}"))
    }

    /// Reads a file when it is new or has changed. False when it had its turn in this round.
    fn file(&mut self, kind: Kind, n: &str) -> bool {
        let file = (kind, n.to_owned());
        if !self.seen.insert(file.clone()) { return false }
        let mut stamp = self.project.stamp(n).unwrap_or_default();
        // The font that comes with Strobe, for a project from before there were texts.
        let usual = kind == Kind::Text && self.shelf.usual && n == FONT.0 && stamp.is_empty();
        if usual { stamp = "usual".into(); }
        if self.shelf.stamps.get(&file) == Some(&stamp) { return true }
        self.shelf.stamps.insert(file, stamp);
        self.news.changed = true;
        let wrong = match kind {
            Kind::Art => put(&mut self.library.art, n, read_art(self.project, n)),
            Kind::Pixels => put(&mut self.library.pictures, n, read_picture(self.project, n)),
            // A map and its tile set are told apart by their endings.
            Kind::Map if names::is_map(n) => put(&mut self.shelf.maps, n, self.project.map(n).map(|m| m.0)),
            Kind::Map => put(&mut self.library.tiles, n, self.project.tiles(n).map(|t| t.0)),
            // The styles and the fonts are told apart by their names.
            Kind::Text if n == STYLES => self.styles(),
            Kind::Text => self.font(n, usual),
            _ => put(&mut self.shelf.clips, n, self.project.scene(n).map(|s| s.0)),
        };
        self.news.problems.extend(wrong);
        true
    }
}

/// Keeps what was read. What could not be read is left out, and said.
fn put<T>(all: &mut HashMap<String, Arc<T>>, name: &str, read: Result<T, String>) -> Option<String> {
    match read {
        Ok(t) => { all.insert(name.into(), Arc::new(t)); None }
        Err(e) => { all.remove(name); Some(format!("{name}: {e}")) }
    }
}

/// Reads every file a scene uses, also those that are only in its clips. What cannot be read is left out, and said.
pub fn library(project: &Project, scene: &Scene) -> (Library, Vec<String>) {
    let mut library = Library::default();
    let news = gather(project, scene, &mut Shelf::default(), &mut library);
    (library, news.problems)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_clip_is_called_what_it_is_called() {
        let at = |n: &str| Project::clip_path(n);
        assert_eq!(at("Play button").as_deref(), Ok("library/Play button.clip.yaml"));
        assert_eq!(at(" a/b\\c:d*e?f\"g<h>i|j\n. ").as_deref(), Ok("library/abcdefghij.clip.yaml"));
        assert_eq!(at("..Ünit 7").as_deref(), Ok("library/Ünit 7.clip.yaml"));
        assert_eq!(at(&"é".repeat(99)).unwrap(), format!("library/{}.clip.yaml", "é".repeat(80)));
        for none in ["", " ", "??", "../."] { assert!(at(none).is_err(), "{none}"); }
    }

    fn made(name: &str) -> Project {
        let dir = std::env::temp_dir().join(format!("strobe-rename-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let p = Project::open(dir.to_str().unwrap()).unwrap();
        let shape = |src: &str| Shape { src: Some(src.into()), ..Shape::new("s", Kind::Clip, 0.0, 0.0, 9.0, 9.0) };
        let clip = |name: &str, inside: Vec<Shape>| { let mut s = Scene::new(name); s.layers[0].keys[0].shapes = inside; s };
        let mut slot = clip("Slot", vec![]);
        slot.settings = serde_json::from_str(r#"[{"name":"icon","type":"clip","value":"library/A.clip.json"}]"#).unwrap();
        let mut filled = shape("library/Slot.clip.json");
        filled.set.insert("icon".into(), "library/A.clip.json".into());
        let group = Shape { inside: vec![Shape { id: "in".into(), ..shape("library/A.clip.json") }], ..Shape::new("g", Kind::Group, 0.0, 0.0, 9.0, 9.0) };
        for (path, s) in [("library/A.clip.json", clip("A", vec![])), ("library/B.clip.json", clip("my own", vec![])), ("library/Slot.clip.json", slot), ("scenes/one.scene.json", clip("One", vec![filled, group])), ("scenes/two.scene.json", clip("Two", vec![shape("library/B.clip.json")]))] { p.add(path, &s.to_text()).unwrap(); }
        p
    }
    fn text(p: &Project, path: &str) -> String { p.read(path).unwrap().0 }

    #[test]
    fn everything_follows_a_clip_with_a_new_name() {
        let p = made("follow");
        let two = p.stamp("scenes/two.scene.json").unwrap();
        let mut changed = rename_clip(&p, "library/A.clip.json", "library/hero/arm.clip.json").unwrap();
        changed.sort();
        assert_eq!(changed, ["library/A.clip.json", "library/Slot.clip.json", "library/hero/arm.clip.json", "scenes/one.scene.json"]);
        assert!(!text(&p, "scenes/one.scene.json").contains("library/A.") && text(&p, "scenes/one.scene.json").matches("library/hero/arm.clip.json").count() == 2);
        assert!(text(&p, "library/Slot.clip.json").contains("library/hero/arm.clip.json"));
        assert_eq!((Scene::parse(&text(&p, "library/hero/arm.clip.json")).unwrap().name.as_str(), p.stamp("library/A.clip.json").unwrap(), p.stamp("scenes/two.scene.json").unwrap()), ("arm", String::new(), two));
        assert!(crate::check(&p).is_empty());
        // Two change places, and the one with a name of its own keeps that.
        let mut all = Together::read(&p).unwrap();
        let (a, b) = ("library/hero/arm.clip.json".to_owned(), "library/B.clip.json".to_owned());
        all.rename(&[(a.clone(), b.clone()), (b.clone(), a.clone())].into()).unwrap();
        all.write().unwrap();
        assert_eq!([a, b].map(|f| Scene::parse(&text(&p, &f)).unwrap().name), ["my own", "B"]);
        assert!(text(&p, "scenes/two.scene.json").contains("library/hero/arm.clip.json"));
        fs::remove_dir_all(p.root()).unwrap();
    }

    #[test]
    fn changing_over_survives_a_crash_and_other_people() {
        let dir = std::env::temp_dir().join(format!("strobe-over-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let root = fs::canonicalize(&dir).unwrap();
        let p = Project { root: root.clone(), changed_over: false };
        let there = || [OLD, FILE].map(|f| fs::read_to_string(root.join(f)).ok());
        let json = "{\"strobe\": 1, \"name\": \"Film\"}";
        let yaml = "strobe: 1\nname: Film\n";
        fs::write(root.join(OLD), json).unwrap();
        // It ends right after writing. The next opening finds both, and takes the old one away.
        assert!(!p.change_over(|| false));
        assert_eq!(there(), [Some(json.into()), Some(yaml.into())]);
        let again = Project::open(dir.to_str().unwrap()).unwrap();
        assert_eq!((there(), again.news().as_deref()), ([None, Some(yaml.into())], Some("strobe.json is now strobe.yaml.")));
        assert_eq!(Project::open(dir.to_str().unwrap()).unwrap().news(), None);
        // Somebody writes into the new file before it is read back: theirs stays, and so does the old one.
        fs::remove_file(root.join(FILE)).unwrap();
        fs::write(root.join(OLD), json).unwrap();
        assert!(!p.change_over(|| fs::write(root.join(FILE), "name: Theirs\n").is_ok()));
        assert_eq!(there(), [Some(json.into()), Some("name: Theirs\n".into())]);
        // Or into the old one: the new one goes, and the next opening begins again.
        fs::remove_file(root.join(FILE)).unwrap();
        let more = "{\"strobe\": 1, \"name\": \"Another film\"}";
        assert!(!p.change_over(|| fs::write(root.join(OLD), more).is_ok()));
        assert_eq!(there(), [Some(more.into()), None]);
        assert!(p.change_over(|| true) && p.name() == "Another film");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn nothing_is_renamed_when_something_is_wrong() {
        let p = made("wrong");
        let all = || p.files().iter().map(|f| fs::read(p.root().join(&f.path)).unwrap()).collect::<Vec<_>>();
        let was = all();
        for (from, to, says) in [("library/A.clip.json", "library/b.clip.json", "is there already"), ("library/No.clip.json", "library/C.clip.json", "no clip"), ("library/A.clip.json", "../C.clip.json", "outside"), ("library/A.clip.json", "library/C.json", "end in")] {
            let e = rename_clip(&p, from, to).unwrap_err();
            assert!(e.contains(says), "{e}");
        }
        assert_eq!(all(), was);
        // Somebody else writes between reading and writing.
        let mut t = Together::read(&p).unwrap();
        t.rename(&[("library/A.clip.json".into(), "library/C.clip.json".into())].into()).unwrap();
        let theirs = text(&p, "scenes/one.scene.json").replace("One", "Theirs");
        fs::write(p.root().join("scenes/one.scene.json"), &theirs).unwrap();
        assert!(t.write().unwrap_err().contains("scenes/one.scene.json was changed"));
        assert_eq!((text(&p, "scenes/one.scene.json"), p.stamp("library/C.clip.json").unwrap()), (theirs, String::new()));
        // One that cannot be read may name it too.
        fs::write(p.root().join("scenes/two.scene.json"), "{").unwrap();
        assert!(rename_clip(&p, "library/A.clip.json", "library/C.clip.json").unwrap_err().contains("scenes/two.scene.json"));
        fs::remove_dir_all(p.root()).unwrap();
        for bad in ["", "a//b", "a/..", "target/b"] { assert!(Project::clip_place(bad).is_err(), "{bad}"); }
        assert_eq!(Project::clip_place("soldier/back/shoot").as_deref(), Ok("library/soldier/back/shoot.clip.yaml"));
    }
}
