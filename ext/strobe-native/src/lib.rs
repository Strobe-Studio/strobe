//! Connects the window (App.tsx) to strobe-core.
mod console;
mod door;
mod game;
mod history;
mod input;
mod map;
mod memory;
mod models;
mod notes;
mod stage;

use nsh_core::prelude::*;
use nsh_gpu::GpuRegistry;
use serde_json::{Value, json};
use std::sync::{LazyLock, Mutex, MutexGuard};
use strobe_cli::doctor;
use strobe_core::settings::Place;
use strobe_core::{Checker, Command, Drawing, Editor, Project, Saves, Scenes, Settings};
use strobe_export::{Export, Job, State};
use strobe_sound::{File, Speaker};

/// The open project and its open scenes: the window changes them, and the stage's thread draws the current one.
static OPEN: Mutex<Option<Scenes>> = Mutex::new(None);
pub(crate) fn open() -> MutexGuard<'static, Option<Scenes>> { OPEN.lock().unwrap_or_else(|e| e.into_inner()) }

static SPEAKER: LazyLock<Mutex<Speaker>> = LazyLock::new(Default::default);
fn speaker() -> MutexGuard<'static, Speaker> { SPEAKER.lock().unwrap_or_else(|e| e.into_inner()) }

/// The project's background check, and the last export.
static CHECKER: Mutex<Option<Checker>> = Mutex::new(None);
static EXPORT: Mutex<Option<Export>> = Mutex::new(None);

#[native_module("strobe-native")]
fn native(registry: &mut Registry) {
    registry.module::<Studio>();
    registry.gpu_renderer("strobe/stage", stage::Stage::new);
    registry.gpu_renderer("strobe/game", game::Surface::new);
    registry.gpu_renderer("strobe/map", map::Canvas::new);
}

/// The open project and scene. Answers that are objects are JSON text.
#[module]
pub struct Studio;

const CLOSED: &str = "No project is open.";
fn project() -> Result<Project, String> { open().as_ref().map(|s| s.project().clone()).ok_or(CLOSED.into()) }
fn shown(p: &Project) -> Value { json!({ "root": p.root(), "name": p.name(), "files": p.files() }) }
/// Where a scene's code is, when it has any.
fn code_beside(path: &str) -> String { path.rsplit_once(".scene.").map_or(String::new(), |(stem, _)| format!("{stem}.ts")) }
fn enter(p: Project) -> String {
    game::stop();
    map::enter();
    let mut text = shown(&p);
    text["news"] = p.news().into();
    *CHECKER.lock().unwrap_or_else(|e| e.into_inner()) = Some(Checker::new(p.clone()));
    memory::enter(&p);
    door::project(p.root());
    history::enter(&p);
    *open() = Some(Scenes::new(p));
    memory::with(count);
    text.to_string()
}

/// Lets the settings count that the engine itself follows.
fn count(s: &mut Settings) {
    let get = |n: &str| s.get(n).map(|g| g.value).unwrap_or_default();
    // For tests: everything plays, but nothing is heard.
    speaker().mute(get("sound.on") == false || std::env::var("STROBE_MUTE").is_ok_and(|m| m == "1"));
    if let Some(c) = get("stage.around").as_str().and_then(strobe_player::format::color) { stage::surround(c); }
    if let Some(o) = open().as_mut() { o.drawing = Drawing::of(s); }
    door::wanted(get("outside.window") != false);
}

#[module]
impl Studio {
    /// A project folder to open at the start, from STROBE_PROJECT.
    pub fn startup() -> Option<String> { std::env::var("STROBE_PROJECT").ok().filter(|p| !p.is_empty()) }

    /// Opens a folder as the project. "news" is what that changed in it, to be told once, or null.
    pub fn open(path: String) -> Result<String, String> { Project::open(&path).map(enter) }

    /// Opens a folder and adds what a new project starts with: documents, a scene and guides for agents.
    pub fn create(path: String) -> Result<String, String> { Project::create(&path).map(enter) }

    /// Every setting and what is wrong in the files, as { settings: { name: { value, from, file, line, changed, usual, in,
    /// mine, project } }, wrong: [{ path, file, line, says, name, project }] }. from is "default", "mine" or "project", file a
    /// full path or null. usual is what counts when nobody wrote anything, in the name of your file it belongs in, and mine
    /// and project are { value, line } as written there, or null. A mistake is about the setting or section name; without one
    /// the whole file cannot be read. With project it is in the project's file, and then it is in check too. notes are such
    /// remarks: what is no mistake. models has { slot, entries: [{ name, how, good, texts }] } for each slot, texts being the
    /// values that are written over several lines. Of a key, a value is only whether it is there and where from.
    pub fn settings() -> String { memory::with(count); memory::told() }

    /// Looks whether a settings file was changed. The same as settings, but only when a value or a mistake is another. A
    /// change is taken the second time it is seen, at least 100 ms later. Never waits.
    pub fn settings_new() -> Option<String> { let new = memory::news()?; memory::with(count); Some(new) }

    /// Writes a value, as JSON, into your file, or with here into the project's. None takes it out. Answers like settings.
    pub fn set_setting(name: String, value: Option<String>, here: bool) -> Result<String, String> {
        let value = value.map(|v| serde_json::from_str(&v)).transpose().map_err(|e| e.to_string())?;
        if here { history::before(strobe_core::project::FILE); }
        memory::with(|s| s.set(&name, value, if here { Place::Project } else { Place::Mine }))?;
        if here { history::saved(strobe_core::project::FILE); }
        Ok(Self::settings())
    }

    /// The same for a value of any kind, as YAML. An empty text takes it out.
    pub fn set_setting_text(name: String, text: String) -> Result<String, String> {
        let value = if text.trim().is_empty() { None } else { Some(strobe_core::yaml::read(&text).map_err(|w| format!("Line {}: {}", w.line, w.says))?) };
        memory::with(|s| s.set(&name, value, Place::Mine))?;
        Ok(Self::settings())
    }

    /// Asks a model behind a web address for one small thing, as { files, error, answer }: full paths, what went wrong or null,
    /// and the last answer in words or null. This is a real request, which may cost something.
    pub async fn try_model(slot: String, name: String) -> String { models::tried(slot, name).await }

    /// Stops such a try. What was sent is sent.
    pub fn try_stop() { models::stop(); }

    /// Plays a sound file from its start, by its full path. silence stops it.
    pub fn sound_file(path: String) -> Result<(), String> {
        let mut scene = strobe_player::Scene::new("sound");
        scene.length = 100_000;
        scene.audio.push(strobe_player::format::Sound { src: path, at: 1, skip: 0.0 });
        speaker().play(|p| Ok(File { path: p.into(), stamp: p.into(), tuning: Default::default() }), &scene, 1)
    }

    /// For tests: a service on this computer to try models with. Answers with its address. Fails outside a test.
    pub fn test_service() -> Result<String, String> { models::serve() }

    /// Takes out all that you wrote under a name of your own, such as layouts.Night, or gives it another name.
    pub fn rename_setting(name: String, to: Option<String>) -> Result<String, String> {
        memory::with(|s| match to { Some(to) => s.rename(&name, &to), None => s.set(&name, None, Place::Mine) })?;
        Ok(Self::settings())
    }

    /// The list of settings, as { settings: [{ name, about, kind, part, in, scenes, place }], ours, folder }. kind is { is, ... }
    /// with its limits, and in the name of the file. scenes says that each scene has its own. place is "mine", "project" or
    /// "both". ours has the names that come with Strobe, such as layouts.Drawing. folder is where your files lie.
    pub fn settings_list() -> String { memory::list().to_string() }

    /// The folder with your settings files. It is made when it is not there.
    pub fn settings_folder() -> Result<String, String> { memory::folder() }

    /// The window says which commands it has. With STROBE_COMMANDS_OUT they are written into that file: bin/test compares it
    /// with crates/strobe-core/src/window.json.
    pub fn commands_out(list: String) -> Result<(), String> {
        let Some(out) = std::env::var_os("STROBE_COMMANDS_OUT").filter(|o| !o.is_empty()) else { return Ok(()) };
        std::fs::write(out, list).map_err(|e| e.to_string())
    }

    /// Keeps something for the next start, as JSON: about the "window", or about the open "project". It is written half a
    /// second after the last change.
    pub fn remember(what: String, value: String) { if let Ok(v) = serde_json::from_str(&value) { memory::remember(&what, v); } }

    /// What was kept, or nothing when there is none or it cannot be read.
    pub fn remembered(what: String) -> Option<String> { memory::remembered(&what).map(|v| v.to_string()) }

    /// Writes at once what remember still holds. False when that did not go.
    pub fn remember_now() -> bool { memory::write() }

    /// Whether each start has a state and a config folder of its own: STROBE_STATE=fresh.
    pub fn testing() -> bool { memory::testing() }

    /// For such a test: goes on in the state folder of an earlier start, or in a new one. Answers with its name.
    pub fn use_state(name: Option<String>) -> String { memory::use_state(name) }

    /// For such a test: what lies in its state folder, as { path: text }.
    pub fn test_files() -> String { memory::test_files().to_string() }

    /// For such a test: writes a file in there, as another program would. Fails outside a test.
    pub fn test_write(path: String, text: String) -> Result<(), String> { memory::test_write(&path, &text) }

    /// For such a test: a list of settings with one more of each kind. Fails outside a test.
    pub fn test_list() -> Result<(), String> { memory::test_list() }

    /// The project's files now.
    pub fn files() -> Result<String, String> { project().map(|p| shown(&p).to_string()) }

    /// A file's text and stamp. Here, in write and in stamp, mine:preferences.yaml is one of your own settings files, which
    /// may also be one that is not there yet. The one with the keys cannot be had.
    pub fn read(path: String) -> Result<String, String> {
        let (text, stamp) = match memory::mine(&path) { Some(name) => memory::files().read(name)?, None => project()?.read(&path)? };
        Ok(json!({ "text": text, "stamp": stamp }).to_string())
    }

    /// Saves a file that still has this stamp, and answers with the new one. Fails with "changed-on-disk" otherwise.
    pub fn write(path: String, text: String, stamp: Option<String>) -> Result<String, String> {
        if let Some(name) = memory::mine(&path) { return memory::files().write(name, &text, stamp.as_deref()) }
        let p = project()?;
        history::before(&path);
        p.write(&path, &text, stamp.as_deref()).inspect(|_| history::saved(&path))
    }

    /// Changes whenever the file does.
    pub fn stamp(path: String) -> Result<String, String> { match memory::mine(&path) { Some(name) => memory::files().stamp(name), None => project()?.stamp(&path) } }

    /// Where a file is on this computer and its size, as { full, bytes }.
    pub fn info(path: String) -> Result<String, String> {
        let (full, bytes) = project()?.info(&path)?;
        Ok(json!({ "full": full, "bytes": bytes }).to_string())
    }

    /// How wide and high a scene or clip is in its file, as [w, h].
    pub fn scene_size(path: String) -> Result<String, String> { Ok(json!(project()?.scene(&path)?.0.size).to_string()) }

    /// Whether nothing is in a scene: no shape, no sound, and no code beside it.
    pub fn scene_blank(path: String) -> Result<bool, String> {
        let p = project()?;
        let s = p.scene(&path)?.0;
        let code = code_beside(&path);
        Ok(s.audio.is_empty() && s.layers.iter().all(|l| l.keys.iter().all(|k| k.shapes.is_empty())) && !p.files().iter().any(|f| f.path == code))
    }

    /// The cells of a table's text, as a list of rows that are equally long. The first has the columns' names.
    pub fn table(text: String) -> String {
        let t = strobe_table::Table::read(&text);
        json!((0..t.rows()).map(|r| (0..t.columns()).map(|c| t.raw(r, c)).collect::<Vec<_>>()).collect::<Vec<_>>()).to_string()
    }

    /// A map to look at, as { path, name, size, view, layers, objects, columns, heights, column, from, words, more, zoom, wrong,
    /// note }. layers are { id, name, on }, the front one first. columns can be shown, and column is the one that is, or null.
    /// from is { cell, count } while what can be walked to is asked, or null. words are { word, color }, and more says how many
    /// are left out. wrong is { line, says } when the map cannot be read, and note what is wrong beside it, or null.
    pub fn map_open(path: String) -> Result<String, String> { Ok(map::state(&project()?, &path, false).unwrap_or_default().to_string()) }

    /// Looks whether its files were changed: the same as mapOpen, or nothing when they were not.
    pub fn map_new(path: String) -> Result<Option<String>, String> { Ok(map::state(&project()?, &path, true).map(|s| s.to_string())) }

    /// Moves, zooms, hides or shows something, as JSON: see Ask in look.rs of strobe-core. Answers as mapOpen does. No file changes.
    pub fn map_do(path: String, what: String) -> Result<String, String> { map::act(&path, &what).map(|s| s.to_string()) }

    /// What is under a point of its view, as { column, row, height, tiles: [{ layer, tile }], objects }, or null beside the map.
    pub fn map_at(path: String, x: f64, y: f64) -> String { map::at(&path, x as f32, y as f32).to_string() }

    /// Forgets how a map was looked at.
    pub fn map_close(path: String) { map::close(&path); }

    /// Opens the editor of a map, and answers with its state: { path, name, size, tiles, view, layers, layer, tool, tile,
    /// canUndo, canRedo, dirty, conflict, revision, zoom, middle, room, grid, overlay, pointer, selection }. tiles is the
    /// path of the tile set. layers are
    /// { id, name, hidden, locked, count }, the front one first. pointer is the cell under the pointer, with its height
    /// and tiles, or null. selection is { from, to } or null. The state stays in the engine; no rows of cells are sent.
    pub fn map_edit_open(path: String) -> Result<String, String> { map::edit_state(&project()?, &path).map(|s| s.to_string()) }

    /// Reads the state of the editor of a map, opening it if it is not. The same answer as mapEditOpen.
    pub fn map_edit_state(path: String) -> Result<String, String> { map::edit_state(&project()?, &path).map(|s| s.to_string()) }

    /// Runs one command of the editor, as JSON: see MapCommand in maps.rs of strobe-core — a tool, a tile in hand, a
    /// pointer, a view, a copy or a paste, an undo or a redo, a save, and so on. Answers as mapEditOpen does.
    pub fn map_edit_do(path: String, what: String) -> Result<String, String> { map::edit_do(&project()?, &path, &what).map(|s| s.to_string()) }

    /// Forgets the editor of a map. Refuses while it has changes that are not saved, as mapClose does.
    pub fn map_edit_close(path: String) -> Result<(), String> { map::close_editor(&path) }

    /// Makes a document called this, and answers with its path.
    pub fn add_doc(name: String) -> Result<String, String> {
        let path = format!("docs/{}.md", strobe_core::project::slug(&name)?);
        project()?.add(&path, &format!("# {}\n\n", name.trim()))?;
        history::saved(&path);
        Ok(path)
    }

    /// Makes a scene called this, as the settings say, and answers with its path.
    pub fn add_scene(name: String) -> Result<String, String> {
        let path = format!("scenes/{}.scene.yaml", strobe_core::project::slug(&name)?);
        project()?.add(&path, &strobe_core::scene_text::write(&path, &memory::with(|s| strobe_core::project::new_scene(name.trim(), s)), &Default::default()))?;
        history::saved(&path);
        Ok(path)
    }

    /// Makes a scene the current one, which all other scene calls act on. Scenes opened before stay
    /// open with their undo steps. Answers with everything to show.
    pub fn open_scene(path: String) -> Result<String, String> {
        let mut o = open();
        let scenes = o.as_mut().ok_or(CLOSED)?;
        let error = scenes.open(&path)?;
        *SENT.lock().unwrap_or_else(|e| e.into_inner()) = Value::Null;
        // Read in the background, so that they are there at Play. What is wrong with them is said then.
        let project = scenes.project();
        speaker().prepare(scenes.current().into_iter().flat_map(|e| &e.scene.audio).filter_map(|s| Some((project.info(&s.src).ok()?.0, project.stamp(&s.src).ok()?))));
        Ok(with(scenes.current().ok_or("No scene is open.")?, error))
    }

    /// Lets go of a scene. Fails when it has unsaved changes. After closing the current one, none is current.
    pub fn close_scene(path: String) -> Result<(), String> { open().as_mut().ok_or(CLOSED)?.close(&path) }

    /// Runs one editing command (see strobe-core's Command) and answers with what to show.
    /// "error" says what went wrong, when something did.
    pub fn run(command: String) -> Result<String, String> {
        let command = serde_json::from_str::<Command>(&command).map_err(|e| e.to_string())?;
        let mut o = open();
        let e = o.as_mut().and_then(Scenes::current_mut).ok_or("No scene is open.")?;
        let saves = matches!(command, Command::Save {} | Command::Overwrite {});
        if saves { history::before(&e.path); }
        let error = e.run(command).err();
        if saves && error.is_none() && !e.conflict() { history::saved(&e.path); }
        // Notes go along with their frames.
        for path in e.followed() { history::saved(&path); }
        Ok(with(e, error))
    }

    /// What is wrong in the project's files, as { busy, findings }. findings is a list of { path, line, says },
    /// or null until the first check is done; line is null when it is about the whole file. busy says that a newer
    /// check is running. Never waits: ask about once a second while the answer is on screen. Asking is what starts
    /// a check, at most every 2 seconds, and later in a project where one takes long. Changes that are not saved are not seen.
    pub fn check() -> Result<String, String> {
        let (findings, busy) = CHECKER.lock().unwrap_or_else(|e| e.into_inner()).as_mut().ok_or(CLOSED)?.ask();
        Ok(json!({ "busy": busy, "findings": findings }).to_string())
    }

    /// Makes a picture or video of a scene in the background, from { path, out, from, to, width } as JSON.
    /// path is the scene, with its unsaved changes when it is open. out ends in .png (one frame: from) or .mp4,
    /// and is a full path or one from the project's folder. The rest may be left out: all frames, the scene's own width.
    /// Fails at once for wrong input or when an export is busy. What goes wrong later is in exportState.
    pub fn export_start(options: String) -> Result<(), String> {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Options { path: String, out: String, from: Option<u32>, to: Option<u32>, width: Option<u32> }
        let o: Options = serde_json::from_str(&options).map_err(|e| e.to_string())?;
        if ![".png", ".mp4"].iter().any(|e| o.out.to_lowercase().ends_with(e)) { return Err("Choose a name that ends in .png or .mp4.".into()) }
        let mut last = EXPORT.lock().unwrap_or_else(|e| e.into_inner());
        if last.as_ref().is_some_and(|e| e.state().busy) { return Err("An export is still running. Wait for it, or cancel it first.".into()) }
        let (project, copy) = { let s = open(); let s = s.as_ref().ok_or(CLOSED)?; (s.project().clone(), s.get(&o.path).map(|e| (e.scene.clone(), Some(e.art.clone())))) };
        let (scene, art) = match copy { Some(c) => c, None => (project.scene(&o.path)?.0, None) };
        let out = project.root().join(&o.out);
        *last = Some(Export::start(Job { project, scene, art, out, from: o.from.unwrap_or(1), to: o.to, width: o.width, gentle: true })?);
        Ok(())
    }

    /// The last export, as { busy, done, total, out, error }: frames done of total, the file's full path, and what went wrong
    /// or null. It worked when busy is false, error is null and out is a path. After a cancel, or before any export, out is null.
    pub fn export_state() -> String {
        let state = EXPORT.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map_or_else(State::default, Export::state);
        json!(state).to_string()
    }

    /// Stops the export and removes what it had made. exportState stays busy for a moment.
    pub fn export_cancel() { if let Some(e) = EXPORT.lock().unwrap_or_else(|e| e.into_inner()).as_ref() { e.cancel(); } }

    /// Plays the open scene's sound from this frame, with the files and what is set for them as they are now. A file
    /// that is still being read comes in at the right place once it is ready.
    pub fn sound(frame: u32) -> Result<(), String> {
        // Copied out, so opening the sound does not hold up the stage.
        let (project, scene) = { let o = open(); let s = o.as_ref().ok_or(CLOSED)?; (s.project().clone(), s.current().ok_or("No scene is open.")?.scene.clone()) };
        speaker().play(|p| Ok(File { path: project.info(p)?.0, stamp: project.stamp(p)?, tuning: project.tuning(p)? }), &scene, frame)
    }

    /// Stops the sound.
    pub fn silence() { speaker().stop(); }

    /// Starts a scene of the project as a game, with its code, from the files, in place of the one that runs. It does not
    /// wait: gameState tells when something is wrong.
    pub fn game_start(scene: String) -> Result<(), String> { game::start(project()?, scene) }

    /// Tells the game something, as JSON: {"do":"stop"|"pause"|"go"|"step"|"restart"|"skip"}. "step" pauses, too. "skip"
    /// goes on behind a mistake in the code. "stop" ends the game, and when it returns nothing of it goes on. Without a
    /// game nothing happens.
    pub fn game_do(what: String) -> Result<(), String> { serde_json::from_str(&what).map(game::act).map_err(|e| e.to_string()) }

    /// Tells the game what the mouse, its wheel, a finger or a key did, as JSON. Places are parts of the view, from 0 to 1.
    /// {"do":"pointer","id":0,"x":0.5,"y":0.5,"down":true,"here":true,"touch":false}: the mouse is 0.
    /// {"do":"key","code":"KeyA","key":"a","typed":"a","down":true}: code as in browsers, or "" when it is not known.
    /// {"do":"wheel","by":1}: turned by so many notches, down above 0.
    /// {"do":"leave"}: the keys go elsewhere now, so all are let go. It all waits until the next step.
    pub fn game_input(what: String) -> Result<(), String> { serde_json::from_str(&what).map(game::input).map_err(|e| e.to_string()) }

    /// The game now, as { on, paused, scene, step, used, trouble, wrong, error, lines, voices }: steps since the start, the part of a
    /// step's time that stepping and painting take, and what went wrong last beside the code, or null. wrong lists what
    /// kept it from starting, and error is the mistake in the code that it stands at, or null, both as
    /// { path, line, column, says } with line 0 when it is not known. lines are what the code wrote since this was last
    /// asked: { kind: "log"|"warn"|"error", path, line, column, says, count }. voices is how many of its sounds the speaker plays.
    pub fn game_state() -> String { game::state().to_string() }

    /// Whether games in the Play tab have saved something.
    pub fn has_saves() -> bool { project().is_ok_and(|p| !Saves::of(&p).names().is_empty()) }

    /// Forgets all of it. A game that runs goes on and finds nothing the next time it asks.
    pub fn forget_saves() -> Result<(), String> { Saves::of(&project()?).forget_all() }

    /// What is selected on the open scene, as a list of { id, name }. The name is the one that somebody gave it, or null.
    pub fn selection() -> String {
        let all = open().as_ref().and_then(Scenes::current).map(Editor::selected_names).unwrap_or_default();
        json!(all.into_iter().map(|(id, name)| json!({ "id": id, "name": name })).collect::<Vec<_>>()).to_string()
    }

    /// The project's notes, as { notes: [{ id, path, on, state, says: [{ who, at, text }], place, gone }] }. on is as in the
    /// file, or null for the whole one. Nothing when nothing changed since this was last asked, unless again.
    pub fn notes_new(again: bool) -> Result<Option<String>, String> { Ok(notes::news(again)?.map(|v| v.to_string())) }

    /// Where the marked words of a file's notes are in its text now, as { id: { from, to } }, null for those that are gone.
    /// from and to are { line, column } from 0.
    pub fn note_find(path: String, text: String) -> String { notes::find(&path, &text).to_string() }

    /// Pins a note to a file, and answers with its id. on is as in notesNew, or { doc, from, to } for words of a text.
    pub fn note_add(path: String, on: String, text: String) -> Result<String, String> { notes::add(&path, &serde_json::from_str(&on).map_err(|e| e.to_string())?, &text) }

    /// The person says more, which opens the note again.
    pub fn note_say(id: String, text: String) -> Result<(), String> { notes::say(&id, &text) }

    /// Sets a note to done.
    pub fn note_done(id: String) -> Result<(), String> { notes::done(&id) }

    /// Where the scene is on a stage of this size, as [x, y, scale].
    pub fn stage_fit(w: f64, h: f64) -> Option<String> {
        let o = open();
        let ([x, y], k) = strobe_core::editor::fit(o.as_ref()?.current()?.scene.size, w as f32, h as f32, strobe_core::editor::MARGIN);
        Some(json!([x, y, k]).to_string())
    }

    /// Starts the person's own agent in their own terminal, in the project's folder: the settings agent.run and
    /// agent.terminal. It is free of Strobe from then on.
    pub fn open_agent() -> Result<(), String> {
        let get = |n: &str| memory::with(|s| s.get(n)).map(|g| g.value.as_str().unwrap_or_default().to_owned());
        let run = strobe_core::terminal::words(&get("agent.run")?).map_err(|e| format!("agent.run {e}"))?;
        strobe_core::terminal::open(project()?.root(), &run, Some(&get("agent.terminal")?))
    }

    /// Waits for the next thing an agent asks the window, and gives it as { ask, do, ... }, ask being its number. The first call opens the door, unless
    /// the setting outside.window is off. src/door.ts does what is asked.
    pub async fn asked() -> String { door::asked().await }

    /// Answers one of them, as JSON: whatever came of it, or { error, message, hint }.
    pub fn answer(ask: u32, json: String) { door::answer(ask.into(), json); }

    /// Lets nobody in any more, at the end of the program.
    pub fn close_door() { door::close(); }

    /// Draws a frame of the open scene, with what is not saved, into a PNG at this full path.
    pub async fn stage_picture(out: String, frame: u32) -> Result<(), String> {
        let job = {
            let o = open();
            let s = o.as_ref().ok_or(CLOSED)?;
            let e = s.current().ok_or("No scene is open.")?;
            Job { project: s.project().clone(), scene: e.scene.clone(), art: Some(e.art.clone()), out: out.into(), from: frame, to: None, width: Some(e.scene.size[0].clamp(1.0, 1280.0) as u32), gentle: false }
        };
        door::beside(move || strobe_export::export(&job).map(|_| ())).await.unwrap_or(Err("The picture could not be drawn.".into()))
    }

    /// Draws the whole window as it is now into a PNG at this full path. Only Linux can do that yet.
    pub async fn window_picture(out: String) -> Result<(), String> { door::window_picture(out.into()).await }

    /// How agents are connected, as { program, agents: [{ name, title, command, file, lines, then }], found }. found is "path" when the
    /// strobe command is on the PATH, "beside" when it is only beside this program, and "no" when it is neither.
    pub fn connect() -> String {
        let (program, found) = strobe_cli::connect::from_window();
        json!({ "program": program, "agents": strobe_cli::connect::with(&program), "found": found }).to_string()
    }

    /// How the skill named strobe stands with each agent we know, as a list of { name, title, here, state, path, reads }. state is "missing",
    /// "installed", "older", "changed" or "link", and reads the folder of another agent whose skill it reads, or null.
    pub fn skills() -> Result<String, String> { Ok(json!(strobe_cli::skill::rows(&memory::agents()?)).to_string()) }

    /// What strobe doctor says, seen from this window, as a text to give to others. It changes nothing and sends nothing.
    pub async fn doctor() -> Result<String, String> {
        let around = doctor::Around { project: project().ok(), home: memory::with(|s| s.home().clone()), folders: memory::agents()?, history: memory::history(), window: true, sound: || Speaker::default().open(),
            ..doctor::Around::here(None).map_err(|w| w.to_string())? };
        door::beside(move || doctor::run(around, false).text).await.ok_or("Strobe could not look.".into())
    }

    /// Puts the skill in for every agent that is here, or only for this one, over what somebody changed. Fails when a file
    /// could not be written; one that was left as it is shows in skills.
    pub fn install_skill(over: Option<String>) -> Result<(), String> {
        let done = strobe_cli::skill::install(&memory::agents()?, &over.as_deref().into_iter().collect::<Vec<_>>(), over.is_some()).map_err(|w| w.to_string())?;
        let failed: Vec<&str> = done.data.iter().flat_map(|d| d["failed"].as_array()).flatten().filter_map(Value::as_str).collect();
        if failed.is_empty() { Ok(()) } else { Err(failed.join("\n")) }
    }

    /// For such a test: knocks at the door from outside, as src/door.rs of strobe-native says. Fails outside a test.
    pub async fn test_door(what: String) -> Result<String, String> { door::trying(what).await }

    /// Keeps the versions before of the project's files, beside the window. Never waits: ask about once a second, for asking is
    /// what starts a look. The answer is { folder, gone, error } or null without a project. folder is how many files there
    /// were when the project's folder is gone, or null. gone is { step, count } when somebody took many files away, or null.
    /// error is what went wrong with the history, told once.
    pub fn history_look() -> String { history::look().to_string() }

    /// Puts back what is gone: the files that this step took away, or without one the whole folder. Answers with a list of
    /// the paths that had not been kept.
    pub async fn put_back(step: Option<String>) -> Result<String, String> {
        door::beside(move || history::put_back(step).map(|left| json!(left).to_string())).await.unwrap_or(Err("The files could not be put back.".into()))
    }

    /// Picks up changes made to the open scene's file by others. Nothing when there are none.
    pub fn refresh() -> Option<String> {
        let mut o = open();
        let e = o.as_mut()?.current_mut()?;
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn json(text: String) -> Value { serde_json::from_str(&text).unwrap() }

    /// The calls as the window makes them, in one test because they share what is open.
    #[test]
    fn exports_and_checks_while_editing_goes_on() {
        let _alone = game::alone();
        assert_eq!(json(Studio::export_state()), json!({ "busy": false, "done": 0, "total": 0, "out": null, "error": null }));
        assert!(Studio::check().is_err());
        let dir = std::env::temp_dir().join(format!("strobe-native-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Studio::create(dir.to_string_lossy().into()).unwrap();
        assert_eq!(json(Studio::check().unwrap()), json!({ "busy": true, "findings": null }));
        const ONE: &str = "scenes/scene-1.scene.yaml";
        Studio::open_scene(ONE.into()).unwrap();
        assert_eq!(json(Studio::scene_size(ONE.into()).unwrap()), json!([1280.0, 720.0]));
        // Not saved, and still in the picture.
        Studio::run(r##"{"do":"set_background","color":"#ff0000"}"##.into()).unwrap();
        for (options, says) in [(r#"{"path":"X","out":"a.gif"}"#, ".mp4"), (r#"{"path":"gone.json","out":"a.png"}"#, "gone.json"), (r#"{"path":"X","out":"a.png","form":1}"#, "form"), (r#"{"path":"X","out":"a.png","from":99}"#, "48 frames")] {
            let e = Studio::export_start(options.replace('X', ONE)).unwrap_err();
            assert!(e.contains(says), "{e}");
        }
        Studio::export_start(json!({ "path": ONE, "out": "a.png", "from": 2, "to": null, "width": 64 }).to_string()).unwrap();
        Studio::run(r##"{"do":"set_background","color":"#00ff00"}"##.into()).unwrap();
        while json(Studio::export_state())["busy"] == true { std::thread::sleep(Duration::from_millis(5)); }
        let end = json(Studio::export_state());
        if end["error"].as_str().is_some_and(|e| e.contains("graphics card")) { eprintln!("skipped: no graphics card"); }
        else {
            let full = dir.canonicalize().unwrap().join("a.png");
            assert_eq!(end, json!({ "busy": false, "done": 1, "total": 1, "out": full, "error": null }));
            let mut r = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(full).unwrap())).read_info().unwrap();
            let mut px = vec![0; r.output_buffer_size().unwrap()];
            r.next_frame(&mut px).unwrap();
            assert_eq!(px[..4], [255, 0, 0, 255]);
        }
        Studio::export_cancel();
        while json(Studio::check().unwrap())["findings"].is_null() { std::thread::sleep(Duration::from_millis(5)); }
        std::fs::remove_dir_all(dir).unwrap();
    }
}
