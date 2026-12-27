//! Connects the window (App.tsx) to strobe-core.
mod stage;

use nsh_core::prelude::*;
use nsh_gpu::GpuRegistry;
use serde_json::{Value, json};
use std::sync::{LazyLock, Mutex, MutexGuard};
use strobe_core::{Editor, Project};
use strobe_player::Scene;
use strobe_sound::Speaker;

/// What is open: the window changes it, and the stage's thread draws it.
#[derive(Default)]
pub(crate) struct Open { pub project: Option<Project>, pub editor: Option<Editor> }
static OPEN: Mutex<Open> = Mutex::new(Open { project: None, editor: None });
pub(crate) fn open() -> MutexGuard<'static, Open> { OPEN.lock().unwrap_or_else(|e| e.into_inner()) }

static SPEAKER: LazyLock<Mutex<Speaker>> = LazyLock::new(|| {
    let mut s = Speaker::default();
    // For tests: everything plays, but nothing is heard.
    s.muted = std::env::var("STROBE_MUTE").is_ok_and(|m| m == "1");
    Mutex::new(s)
});
fn speaker() -> MutexGuard<'static, Speaker> { SPEAKER.lock().unwrap_or_else(|e| e.into_inner()) }

#[native_module("strobe-native")]
fn native(registry: &mut Registry) {
    registry.module::<Studio>();
    registry.gpu_renderer("strobe/stage", stage::Stage::new);
}

/// The open project and scene. Answers that are objects are JSON text.
#[module]
pub struct Studio;

fn project() -> Result<Project, String> { open().project.clone().ok_or("No project is open.".into()) }
fn shown(p: &Project) -> String { json!({ "root": p.root(), "name": p.name(), "files": p.files() }).to_string() }
fn enter(p: Project) -> String {
    let text = shown(&p);
    *open() = Open { project: Some(p), editor: None };
    text
}

#[module]
impl Studio {
    /// A project folder to open at the start, from STROBE_PROJECT.
    pub fn startup() -> Option<String> { std::env::var("STROBE_PROJECT").ok().filter(|p| !p.is_empty()) }

    /// Opens a folder as the project.
    pub fn open(path: String) -> Result<String, String> { Project::open(&path).map(enter) }

    /// Opens a folder and adds a starting document and scene.
    pub fn create(path: String) -> Result<String, String> { Project::create(&path).map(enter) }

    /// The project's files now.
    pub fn files() -> Result<String, String> { project().map(|p| shown(&p)) }

    /// A file's text and stamp.
    pub fn read(path: String) -> Result<String, String> {
        let (text, stamp) = project()?.read(&path)?;
        Ok(json!({ "text": text, "stamp": stamp }).to_string())
    }

    /// Saves a file that still has this stamp, and answers with the new one. Fails with "changed-on-disk" otherwise.
    pub fn write(path: String, text: String, stamp: Option<String>) -> Result<String, String> { project()?.write(&path, &text, stamp.as_deref()) }

    /// Changes whenever the file does.
    pub fn stamp(path: String) -> Result<String, String> { project()?.stamp(&path) }

    /// Makes a document called this, and answers with its path.
    pub fn add_doc(name: String) -> Result<String, String> {
        let path = format!("docs/{}.md", strobe_core::project::slug(&name)?);
        project()?.add(&path, &format!("# {}\n\n", name.trim())).map(|()| path)
    }

    /// Makes a scene called this, and answers with its path.
    pub fn add_scene(name: String) -> Result<String, String> {
        let path = format!("scenes/{}.scene.json", strobe_core::project::slug(&name)?);
        project()?.add(&path, &Scene::new(name.trim()).to_text()).map(|()| path)
    }

    /// Opens a scene for editing.
    pub fn open_scene(path: String) -> Result<String, String> {
        let e = Editor::open(project()?, &path)?;
        *SENT.lock().unwrap_or_else(|e| e.into_inner()) = Value::Null;
        let state = with(&e, None);
        open().editor = Some(e);
        Ok(state)
    }

    /// Runs one editing command (see strobe-core's Command) and answers with what to show.
    /// "error" says what went wrong, when something did.
    pub fn run(command: String) -> Result<String, String> {
        let command = serde_json::from_str(&command).map_err(|e| e.to_string())?;
        let mut o = open();
        let e = o.editor.as_mut().ok_or("No scene is open.")?;
        let error = e.run(command).err();
        Ok(with(e, error))
    }

    /// Plays the open scene's sound from this frame.
    pub fn sound(frame: u32) -> Result<(), String> {
        // Copied out, so opening the sound does not hold up the stage.
        let (project, scene) = { let o = open(); (o.project.clone().ok_or("No project is open.")?, o.editor.as_ref().ok_or("No scene is open.")?.scene.clone()) };
        speaker().play(|p| project.resolve(p), &scene, frame)
    }

    /// Stops the sound.
    pub fn silence() { speaker().stop(); }

    /// Picks up changes made to the open scene's file by others. Nothing when there are none.
    pub fn refresh() -> Option<String> {
        let mut o = open();
        let e = o.editor.as_mut()?;
        match e.refresh() { Ok(false) => None, Ok(true) => Some(with(e, None)), Err(m) => Some(with(e, Some(m))) }
    }
}

/// The layers and captions last sent. A long animation has thousands of keys, so they are sent again only when they change.
static SENT: Mutex<Value> = Mutex::new(Value::Null);

fn with(e: &Editor, error: Option<String>) -> String {
    let mut s = e.state();
    let mut sent = SENT.lock().unwrap_or_else(|e| e.into_inner());
    for name in ["layers", "captions"] {
        let Some(v) = s.as_object_mut().and_then(|s| s.remove(name)) else { continue };
        if sent.get(name) != Some(&v) { s[name] = v.clone(); sent[name] = v; }
    }
    s["error"] = error.map_or(Value::Null, Value::String);
    s.to_string()
}
