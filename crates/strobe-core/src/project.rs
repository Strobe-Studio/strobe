//! A project is a plain folder. All reading and writing goes through here and stays inside it.
use serde::Serialize;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::time::UNIX_EPOCH;
use std::sync::Arc;
use strobe_player::{Art, Library, Scene};

/// Said when a file is not as it was read: someone else, often an agent, wrote it.
pub const CHANGED: &str = "changed-on-disk";
const MAX_TEXT: u64 = 8 * 1024 * 1024;
const MAX_FILES: usize = 5000;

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

impl Project {
    pub fn open(root: &str) -> Result<Self, String> {
        let root = fs::canonicalize(root).map_err(|e| format!("That folder could not be opened: {e}"))?;
        if !root.is_dir() { return Err("That is a file, not a folder.".into()) }
        Ok(Project { root })
    }

    /// Opens a folder and adds the starting files it does not have. Nothing existing is changed.
    pub fn create(root: &str) -> Result<Self, String> {
        let p = Self::open(root)?;
        let name = p.name();
        let has_scene = p.files().iter().any(|f| f.kind == "scene");
        let mut starter = vec![
            ("strobe.json", format!("{{\"strobe\": 1, \"name\": {}}}\n", serde_json::to_string(&name).unwrap_or_default())),
            ("docs/game-design.md", format!("# {name}\n\nOne or two sentences: what is it, and why is it fun?\n\n## Story\n\n## How it plays\n\n## Missions\n\n1. \n\n> [!must]\n> What has to be true, no matter what.\n\n> [!avoid]\n> What to stay away from.\n")),
        ];
        if !has_scene { starter.push(("scenes/scene-1.scene.json", Scene::new("Scene 1").to_text())); }
        for (path, text) in starter { if !p.root.join(path).exists() { p.write(path, &text, None)?; } }
        Ok(p)
    }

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

    /// The project's documents, scenes and other text, by path.
    pub fn files(&self) -> Vec<Entry> {
        let mut out = vec![];
        let mut dirs = vec![(self.root.clone(), 0)];
        while let Some((dir, depth)) = dirs.pop() {
            for e in fs::read_dir(&dir).into_iter().flatten().flatten() {
                let name = e.file_name().to_string_lossy().into_owned();
                let Ok(kind) = e.file_type() else { continue };
                if name.starts_with('.') || out.len() >= MAX_FILES { continue }
                if kind.is_dir() { if depth < 8 && !matches!(name.as_str(), "node_modules" | "target") { dirs.push((e.path(), depth + 1)); } continue }
                if !kind.is_file() { continue }
                let kind = match name.as_str() {
                    n if n.ends_with(".scene.json") => "scene",
                    n if n.ends_with(".md") => "doc",
                    n if [".json", ".csv", ".ts", ".txt"].iter().any(|x| n.ends_with(x)) => "text",
                    _ => continue,
                };
                let Ok(rel) = e.path().strip_prefix(&self.root).map(|p| p.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/")) else { continue };
                out.push(Entry { path: rel, kind });
            }
        }
        out.sort_by(|a, b| a.path.cmp(&b.path));
        out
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
        let full = self.resolve(path)?;
        let stamp = self.stamp(path)?;
        let why = |e: std::io::Error| format!("{path} could not be read: {e}");
        if fs::metadata(&full).map_err(why)?.len() > MAX_TEXT { return Err(format!("{path} is too large to open here.")) }
        Ok((fs::read_to_string(full).map_err(why)?, stamp))
    }

    /// Writes the whole file in one step, so a crash never leaves half of it. With a
    /// stamp, only when the file is still as it was then.
    pub fn write(&self, path: &str, text: &str, stamp: Option<&str>) -> Result<String, String> {
        let full = self.resolve(path)?;
        if let Some(s) = stamp && self.stamp(path)? != s { return Err(CHANGED.into()) }
        let why = |e: std::io::Error| format!("{path} could not be saved: {e}");
        let dir = full.parent().ok_or("no folder")?;
        fs::create_dir_all(dir).map_err(why)?;
        let temp = dir.join(format!(".{}.{}.tmp", full.file_name().unwrap_or_default().to_string_lossy(), std::process::id()));
        let done = (|| {
            fs::write(&temp, text)?;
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

/// Reads all the art a scene uses. What cannot be read is left out, and said.
pub fn library(project: &Project, scene: &Scene) -> (Library, Vec<String>) {
    let names: std::collections::BTreeSet<&str> = scene.art().collect();
    let (mut art, mut problems) = (Library::new(), vec![]);
    for n in names {
        match project.read(n).and_then(|(text, _)| Art::parse(&text)) { Ok(a) => { art.insert(n.into(), Arc::new(a)); } Err(e) => problems.push(format!("{n}: {e}")) }
    }
    (art, problems)
}
