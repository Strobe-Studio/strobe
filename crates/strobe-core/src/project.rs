//! A project is a plain folder. All reading and writing goes through here and stays inside it.
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::time::UNIX_EPOCH;
use std::sync::Arc;
use strobe_player::{Art, Kind, Library, Picture, Scene, Type};

/// Said when a file is not as it was read: someone else, often an agent, wrote it.
pub const CHANGED: &str = "changed-on-disk";
const MAX_TEXT: u64 = 8 * 1024 * 1024;
const MAX_BYTES: u64 = 64 * 1024 * 1024;
/// The most files the window is told about. It asks every second.
const MAX_FILES: usize = 20_000;

#[derive(Clone, Debug)]
pub struct Project { root: PathBuf }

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
    let name = name.to_lowercase();
    if name.ends_with(".scene.json") { return "scene" }
    if name.ends_with(".clip.json") { return "clip" }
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

impl Project {
    pub fn open(root: &str) -> Result<Self, String> {
        let root = fs::canonicalize(root).map_err(|e| format!("That folder could not be opened: {e}"))?;
        if !root.is_dir() { return Err("That is a file, not a folder.".into()) }
        Ok(Project { root })
    }

    /// Opens the project that a file or folder is in.
    pub fn around(path: &Path) -> Result<Self, String> {
        let full = fs::canonicalize(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let root = full.ancestors().find(|p| p.join("strobe.json").exists()).ok_or("This is not in a Strobe project: there is no strobe.json.")?;
        Self::open(&root.to_string_lossy())
    }

    /// Opens a folder and adds the starting files it does not have. Nothing existing is changed.
    pub fn create(root: &str) -> Result<Self, String> {
        let p = Self::open(root)?;
        let name = p.name();
        let has_scene = p.files().iter().any(|f| f.kind == "scene");
        let mut starter = vec![("strobe.json", format!("{{\"strobe\": 1, \"name\": {}}}\n", serde_json::to_string(&name).unwrap_or_default()))];
        starter.extend(GUIDES.iter().map(|(path, text)| (*path, text.to_string())));
        starter.extend(STARTERS.iter().map(|(path, text)| (*path, text.replace("{name}", &name))));
        if !has_scene { starter.push(("scenes/scene-1.scene.json", Scene::new("Scene 1").to_text())); }
        for (path, text) in starter {
            // A link counts as there, wherever it leads.
            if p.root.join(path).symlink_metadata().is_err() && p.resolve(path).is_ok() { p.write(path, &text, None)?; }
        }
        Ok(p)
    }

    /// The file of a clip with this name: "Play button" is library/Play button.clip.json.
    pub fn clip_path(name: &str) -> Result<String, String> { Ok(format!("library/{}.clip.json", file_name(name)?)) }

    pub fn name(&self) -> String { self.root.file_name().map_or("Project".into(), |n| n.to_string_lossy().into_owned()) }
    pub fn root(&self) -> &Path { &self.root }

    /// Where a path in the project is. Refuses anything that leads out of it, links included.
    pub fn resolve(&self, path: &str) -> Result<PathBuf, String> {
        let rel = Path::new(path);
        let out = || format!("\"{path}\" is outside the project.");
        if path.is_empty() || !rel.components().all(|c| matches!(c, Component::Normal(_))) { return Err(out()) }
        let full = self.root.join(rel);
        let mut there = full.as_path();
        while there.symlink_metadata().is_err() { there = there.parent().ok_or_else(out)?; }
        if !fs::canonicalize(there).map_err(|_| out())?.starts_with(&self.root) { return Err(out()) }
        Ok(full)
    }

    /// The project's files that are not hidden, by path.
    pub fn files(&self) -> Vec<Entry> { self.list(MAX_FILES) }

    pub(crate) fn list(&self, most: usize) -> Vec<Entry> {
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
        Ok(fs::metadata(self.resolve(path)?).ok().map_or(String::new(), |m| {
            let t = m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos());
            format!("{t}-{}", m.len())
        }))
    }

    /// The text and its stamp.
    pub fn read(&self, path: &str) -> Result<(String, String), String> {
        let (bytes, stamp) = self.load(path, MAX_TEXT)?;
        Ok((text(path, bytes)?, stamp))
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
        let why = |e: std::io::Error| format!("{path} could not be saved: {e}");
        // Text never replaces a picture or a sound.
        if full.is_file() { text(path, fs::read(&full).map_err(why)?)?; }
        let dir = full.parent().ok_or("no folder")?;
        fs::create_dir_all(dir).map_err(why)?;
        let temp = dir.join(format!(".{}.{}.tmp", full.file_name().unwrap_or_default().to_string_lossy(), std::process::id()));
        let done = (|| {
            fs::write(&temp, new)?;
            if let Ok(m) = fs::metadata(&full) { fs::set_permissions(&temp, m.permissions())?; }
            fs::File::open(&temp)?.sync_all()?;
            fs::rename(&temp, &full)
        })();
        if let Err(e) = done { let _ = fs::remove_file(&temp); return Err(why(e)) }
        self.stamp(path)
    }

    /// Makes a new file, never over an existing one.
    pub fn add(&self, path: &str, text: &str) -> Result<(), String> {
        if self.resolve(path)?.exists() { return Err(format!("{path} already exists.")) }
        self.write(path, text, Some("")).map(|_| ())
    }
}

macro_rules! template { ($($path:literal),* $(,)?) => { &[$(($path, include_str!(concat!("../template/", $path)))),*] } }
/// The guides for agents that every project gets. They are ordinary files in template/.
pub const GUIDES: &[(&str, &str)] = template!["AGENTS.md", "CLAUDE.md", ".agents/skills/project-layout/SKILL.md", ".agents/skills/scenes/SKILL.md", ".agents/skills/drawing/SKILL.md", ".agents/skills/documents/SKILL.md", ".agents/skills/check-your-work/SKILL.md"];
/// Documents to start from and fill in.
pub const STARTERS: &[(&str, &str)] = template!["docs/game-design.md", "docs/art-style.md"];

pub(crate) fn read_art(project: &Project, name: &str) -> Result<Art, String> { Art::parse(&project.read(name)?.0) }
pub(crate) fn read_picture(project: &Project, name: &str) -> Result<Picture, String> { Picture::parse(&project.bytes(name)?.0) }

type File = (Kind, String);

/// The files of a scene as they were last read, so only what has changed is read again.
#[derive(Default)]
pub(crate) struct Shelf { stamps: HashMap<File, String>,
    /// Every clip that could be read, also those the library goes without because they are inside themselves.
    clips: HashMap<String, Arc<Scene>> }

/// What a round of reading comes to.
#[derive(Default)]
pub(crate) struct News { pub changed: bool, pub problems: Vec<String> }

/// Brings a library up to date with a scene and all the clips in it: their art, their pictures and their clips.
/// Files that are not used any more are forgotten.
pub(crate) fn gather(project: &Project, scene: &Scene, shelf: &mut Shelf, library: &mut Library) -> News {
    let mut round = Round { project, shelf, library, seen: HashSet::new(), news: News::default() };
    round.scene(scene);
    let Round { seen, mut news, .. } = round;
    let used = |kind, name: &str| seen.contains(&(kind, name.to_owned()));
    let before = shelf.stamps.len();
    shelf.stamps.retain(|f, _| seen.contains(f));
    news.changed |= shelf.stamps.len() != before;
    shelf.clips.retain(|n, _| used(Kind::Clip, n));
    // The scene itself has no name here.
    let all: BTreeMap<&str, &Scene> = shelf.clips.iter().map(|(n, c)| (n.as_str(), &**c)).chain([("", scene)]).collect();
    let (within, mut loops) = (within(&all), BTreeSet::new());
    let mut done = HashSet::new();
    for n in within.keys() { if !done.contains(n.as_str()) { around(n, &within, &mut vec![], &mut done, &mut loops); } }
    library.art.retain(|n, _| used(Kind::Art, n));
    library.pictures.retain(|n, _| used(Kind::Pixels, n));
    library.clips = shelf.clips.iter().filter(|(n, _)| !loops.contains(*n)).map(|(n, c)| (n.clone(), c.clone())).collect();
    news.problems.extend(loops.iter().map(|n| format!("{n} is inside itself")));
    news
}

/// The clips that each scene or clip can show, by its name. A shape tied to a setting can show whatever that setting is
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

struct Round<'a> { project: &'a Project, shelf: &'a mut Shelf, library: &'a mut Library, seen: HashSet<File>, news: News }

impl Round<'_> {
    fn scene(&mut self, scene: &Scene) {
        for n in scene.art().collect::<BTreeSet<_>>() { self.file(Kind::Art, n); }
        for n in scene.pictures().collect::<BTreeSet<_>>() { self.file(Kind::Pixels, n); }
        for n in scene.clips().collect::<BTreeSet<_>>() {
            if !self.file(Kind::Clip, n) { continue }
            let Some(clip) = self.shelf.clips.get(n).cloned() else { continue };
            self.scene(&clip);
        }
    }

    /// Reads a file when it is new or has changed. False when it had its turn in this round.
    fn file(&mut self, kind: Kind, n: &str) -> bool {
        let file = (kind, n.to_owned());
        if !self.seen.insert(file.clone()) { return false }
        let stamp = self.project.stamp(n).unwrap_or_default();
        if self.shelf.stamps.get(&file) == Some(&stamp) { return true }
        self.shelf.stamps.insert(file, stamp);
        self.news.changed = true;
        let wrong = match kind {
            Kind::Art => put(&mut self.library.art, n, read_art(self.project, n)),
            Kind::Pixels => put(&mut self.library.pictures, n, read_picture(self.project, n)),
            _ => put(&mut self.shelf.clips, n, self.project.read(n).and_then(|(text, _)| Scene::parse(&text))),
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
        assert_eq!(at("Play button").as_deref(), Ok("library/Play button.clip.json"));
        assert_eq!(at(" a/b\\c:d*e?f\"g<h>i|j\n. ").as_deref(), Ok("library/abcdefghij.clip.json"));
        assert_eq!(at("..Ünit 7").as_deref(), Ok("library/Ünit 7.clip.json"));
        assert_eq!(at(&"é".repeat(99)).unwrap(), format!("library/{}.clip.json", "é".repeat(80)));
        for none in ["", " ", "??", "../."] { assert!(at(none).is_err(), "{none}"); }
    }
}
