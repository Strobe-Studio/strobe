//! strobe window: the window that is open on this computer, asked and steered from outside. The window's side is
//! ext/strobe-native/src/door.rs, and what it does there is in src/door.ts.
//!
//! The window writes open.yaml with its port and a secret word. One line of JSON goes in, one comes out.
use crate::tools::{Answer, Wrong, command};
use serde_json::{Map, Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use strobe_core::Project;
use strobe_core::settings::{SETTINGS, recall};

const WAYS: [&str; 12] = ["state", "open", "close", "project", "frame", "select", "edit", "play", "stop", "layout", "run", "picture"];
const LAYOUT: [&str; 6] = ["panel", "width", "show", "share", "split", "footer"];

pub const MORE: &str = "strobe window                            what is open, in front, selected and playing
strobe window open <path>                --line, --side left or right; strobe:preferences is the settings, strobe:notes the notes
strobe window close [path]               the tab in front, or this one
strobe window project <folder>           opens another project, after saving everything
strobe window frame <number> [path]
strobe window select [ids ...]           shapes on this frame of the current layer; without ids nothing is selected
strobe window edit <commands ...>        editing commands on the scene in view, each a step to undo; undo and redo too
strobe window play [path]                plays the timeline; stop ends it, or the game
strobe window layout [name]              or a part of it: --panel left, --width 300, --show both, --split 0.5
strobe window run <id>                   anything in the menus: strobe commands lists the ids
strobe window picture [stage or window]  --out <file.png>. The stage shows what is not saved yet, too
It works only while Strobe is open, and never starts it. A person may be working there: change what they look at only when it helps them.";

/// How long the window itself waits before it says that it is busy.
const LONG: Duration = Duration::from_secs(12);
/// What asks beside a command must not hold it up.
const SHORT: Duration = Duration::from_secs(1);
/// The longest line either side takes.
pub const LARGEST: u64 = 1024 * 1024;

pub fn not_open() -> Wrong { Wrong::new("not-open", "Strobe is not open. Everything but window works without it.", None) }

/// The words after "strobe window", as the names of fields.
pub fn args(way: Option<&str>) -> &'static [&'static str] {
    match way.unwrap_or_default() {
        "project" => &["do", "folder"],
        "frame" => &["do", "frame", "path"],
        "select" => &["do", "ids"],
        "edit" => &["do", "commands"],
        "layout" => &["do", "name"],
        "run" => &["do", "id"],
        "picture" => &["do", "of"],
        "state" | "stop" => &["do"],
        // Also what is no way at all: then that is told, and not that there are too many words.
        _ => &["do", "path"],
    }
}

// --- The window --------------------------------------------------------------------------

/// Where the window writes how it is reached. Only the home folder counts: some agents start commands without the rest of
/// the environment, and both sides have to look in the same place.
pub fn file(home: &Path) -> PathBuf { home.join(if cfg!(windows) { "AppData/Local/strobe" } else { ".local/state/strobe" }).join("open.yaml") }

/// How the open window is reached.
#[derive(Clone, Debug, PartialEq)]
pub struct Door { pub port: u16, pub token: String, pub project: Option<PathBuf> }

impl Door {
    /// What the file says. One that a crash left behind is only told from others by asking.
    pub fn read(file: &Path) -> Option<Door> {
        let v = recall(file)?;
        Some(Door { port: u16::try_from(v["port"].as_u64()?).ok()?, token: v["token"].as_str()?.into(), project: v["project"].as_str().map(PathBuf::from) })
    }

    fn here() -> Option<Door> { Door::read(&file(&std::env::home_dir()?)) }

    /// Asks one thing. None: no window of Strobe is there. The time is for all of it.
    pub fn ask(&self, mut what: Value, within: Duration) -> Option<Result<Value, Wrong>> {
        let until = Instant::now() + within;
        let left = || until.saturating_duration_since(Instant::now()).max(Duration::from_millis(1));
        let mut stream = TcpStream::connect_timeout(&SocketAddr::from((Ipv4Addr::LOCALHOST, self.port)), left()).ok()?;
        what["token"] = self.token.clone().into();
        stream.set_write_timeout(Some(left())).ok()?;
        stream.write_all(format!("{what}\n").as_bytes()).ok()?;
        stream.set_read_timeout(Some(left())).ok()?;
        let mut line = String::new();
        let busy = || Wrong::new("busy", "The window is busy or shows a question.", Some("Try again in a moment.".into()));
        if let Err(e) = BufReader::new(stream.take(LARGEST)).read_line(&mut line) {
            return if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) { Some(Err(busy())) } else { None }
        }
        // Something else has this port now, or the word is an old one.
        let v: Value = serde_json::from_str(&line).ok().filter(Value::is_object)?;
        Some(match v["error"].as_str() {
            Some(code) => Err(Wrong::new(known(code), v["message"].as_str().unwrap_or("It did not work."), v["hint"].as_str().map(str::to_owned))),
            None => Ok(v),
        })
    }
}

/// The short names of mistakes that the window may answer with.
fn known(code: &str) -> &'static str {
    const ALL: [&str; 13] = ["busy", "no-file", "no-frame", "no-project", "other-project", "no-scene", "no-way", "not-possible", "not-saved", "unknown-command", "unknown-shape", "unknown-layout", "wrong-value"];
    ALL.into_iter().find(|k| *k == code).unwrap_or("failed")
}

/// The folder of the project that the window has open.
pub fn project() -> Option<Project> {
    let v = Door::here()?.ask(json!({ "do": "ping" }), SHORT)?.ok()?;
    Project::open(v["project"].as_str()?).ok()
}

/// What is in front and selected in the window that has this project open. None: there is none, or it is busy.
pub(crate) fn shown(p: &Project) -> Option<String> {
    let v = with(p)?.ask(json!({ "do": "state", "in": p.root() }), SHORT)?.ok()?;
    let pointed = v["state"]["pointed"].as_str().map_or(String::new(), |at| format!("\nWhat the person points at: {at}"));
    Some(short(&v["state"]) + &pointed)
}

/// The window that has this project open, if there is one.
fn with(p: &Project) -> Option<Door> { Door::here().filter(|d| d.project.as_deref() == Some(p.root())) }

/// Before a command writes into a project: the window writes what it still holds, so that both do not write at once.
pub fn save(p: &Project) { if let Some(d) = with(p) { let _ = d.ask(json!({ "do": "save" }), SHORT); } }
/// And after it: the window looks at the files now, and not only within its next second.
pub fn look(p: &Project) { if let Some(d) = with(p) { let _ = d.ask(json!({ "do": "look" }), SHORT); } }
/// After a change of the settings, which count in every project.
pub fn look_at_settings() { if let Some(d) = Door::here() { let _ = d.ask(json!({ "do": "look" }), SHORT); } }

// --- The command -------------------------------------------------------------------------

pub fn input() -> Value {
    json!({ "type": "object", "required": [], "additionalProperties": false, "properties": {
        "do": { "type": "string", "enum": WAYS, "description": "What to do. Left out: state." },
        "path": { "type": "string", "description": "For open, close, frame and play: a file of the project, strobe:preferences or strobe:notes." },
        "line": { "type": "integer", "minimum": 1, "description": "With open: the line to go to in a text." },
        "side": { "type": "string", "enum": ["left", "right"], "description": "With open: the side of the window it opens in." },
        "folder": { "type": "string", "description": "For project: its folder." },
        "frame": { "type": "integer", "minimum": 1, "description": "For frame: where to go. Frames count from 1." },
        "ids": { "type": "array", "items": { "type": "string" }, "description": "For select: the shapes, by their ids. Left out: nothing is selected." },
        "commands": { "type": "array", "items": { "type": "object" }, "description": "For edit: editing commands as JSON, run in order, such as {\"do\":\"undo\"}." },
        "name": { "type": "string", "description": "For layout: one that has a name, such as Drawing." },
        "panel": { "type": "string", "enum": ["right", "left", "hidden"], "description": "For layout: where the panel stands." },
        "width": { "type": "integer", "minimum": 1, "description": "For layout: how wide the panel is, from 200 to 480." },
        "show": { "type": "string", "enum": ["files", "properties", "both"], "description": "For layout: what the panel shows." },
        "share": { "type": "number", "description": "For layout: the files' part of the panel's height with both, from 0.2 to 0.8." },
        "split": { "description": "For layout: the left side's part of the width, from 0.2 to 0.8, or none for one side." },
        "footer": { "type": "boolean", "description": "For layout: whether the row at the bottom shows." },
        "id": { "type": "string", "description": "For run: an entry of the menus, such as split. strobe commands lists them." },
        "of": { "type": "string", "enum": ["stage", "window"], "description": "For picture: the scene as it is on the stage, or the whole window. Left out: stage." },
        "out": { "type": "string", "description": "For picture: the file to make, ending in .png. Left out, it goes to the system's temporary folder." } } })
}

/// What goes with what.
fn fields(way: &str) -> &'static [&'static str] {
    match way { "open" => &["path", "line", "side"], "close" | "play" => &["path"], "project" => &["folder"], "frame" => &["frame", "path"], "select" => &["ids"], "edit" => &["commands"],
        "layout" => &["name", "panel", "width", "show", "share", "split", "footer"], "run" => &["id"], "picture" => &["of", "out"], _ => &[] }
}
fn needs(way: &str) -> Option<&'static str> { match way { "open" => Some("path"), "project" => Some("folder"), "frame" => Some("frame"), "edit" => Some("commands"), "run" => Some("id"), _ => None } }

pub fn run(project: Option<&Project>, input: &Value) -> Result<Answer, Wrong> {
    let door = Door::here().ok_or_else(not_open)?;
    let ask = checked(project, input)?;
    let v = door.ask(ask.clone(), LONG).ok_or_else(not_open)??;
    let way = ask["do"].as_str().unwrap_or_default();
    let mut text = if way == "state" { whole(&v["state"]) } else { short(&v["state"]) };
    let mut answer = Answer::default();
    if way == "picture" {
        let out = PathBuf::from(v["out"].as_str().unwrap_or_default());
        text = format!("The picture is {}.\n{text}", out.display());
        answer.pictures.push(out);
    }
    if let Some(says) = v["says"].as_str() { text = format!("{says}\n{text}"); }
    Ok(Answer { text, data: Some(v), ..answer })
}

/// What is sent to the window, when all that can be known here is right.
fn checked(project: Option<&Project>, input: &Value) -> Result<Value, Wrong> {
    let empty = Map::new();
    let given = input.as_object().unwrap_or(&empty);
    let way = given.get("do").and_then(Value::as_str).unwrap_or("state");
    let see = || Some("See: strobe help window".to_owned());
    if let Some(odd) = given.keys().find(|k| *k != "do" && !fields(way).contains(&k.as_str())) {
        let takes = fields(way);
        return Err(Wrong::new("unknown-field", format!("window {way} does not take {odd}."), Some(if takes.is_empty() { "It takes nothing more.".into() } else { format!("It takes {}.", crate::tools::listed(takes)) })))
    }
    if let Some(need) = needs(way).filter(|n| !given.contains_key(*n)) { return Err(Wrong::new("missing-field", format!("window {way} needs {need}."), see())) }
    let mut ask = Value::from(given.clone());
    ask["do"] = way.into();
    // Whoever stands in one project must not change another by accident.
    if let Some(p) = project { ask["in"] = json!(p.root()); }
    match way {
        "project" => {
            let folder = given["folder"].as_str().unwrap_or_default();
            ask["folder"] = json!(std::fs::canonicalize(folder).map_err(|_| Wrong::new("no-project", format!("There is no folder {folder}."), Some("strobe new makes a project.".into())))?);
        }
        "edit" => {
            let list = given["commands"].as_array().map_or(&[][..], Vec::as_slice);
            if list.is_empty() { return Err(Wrong::new("missing-field", "There are no commands to run.", Some("strobe commands lists them.".into()))) }
            let all = list.iter().enumerate().map(|(i, v)| command(v, true).map(|c| c.0).map_err(|w| Wrong { message: format!("Command {}: {}", i + 1, w.message), ..w })).collect::<Result<Vec<_>, _>>()?;
            ask["commands"] = all.into();
        }
        "layout" => {
            let parts: Vec<&str> = LAYOUT.into_iter().filter(|f| given.contains_key(*f)).collect();
            if given.contains_key("name") != parts.is_empty() { return Err(Wrong::written(if parts.is_empty() { "window layout needs a name, or a part of a layout." } else { "window layout takes a name or parts of a layout, not both." }, "For example: strobe window layout Drawing, or strobe window layout --panel left")) }
            for part in parts {
                let kind = SETTINGS.iter().find(|s| s.name.strip_prefix("layouts.*.") == Some(part)).map(|s| s.kind).ok_or("There is no such part.".to_owned())?;
                // In the shell everything is a word.
                let v = match &given[part] { Value::String(s) => s.parse::<f64>().map_or_else(|_| given[part].clone(), Value::from), v => v.clone() };
                ask[part] = kind.value(&v).ok_or_else(|| Wrong::written(format!("The layout's {part} cannot be {}.", given[part]), format!("It takes {}.", kind.takes())))?;
            }
        }
        "picture" => {
            let out = given.get("out").and_then(Value::as_str).map_or_else(|| std::env::temp_dir().join(format!("strobe-window-{}.png", std::process::id())), PathBuf::from);
            if !out.extension().is_some_and(|e| e.eq_ignore_ascii_case("png")) { return Err(Wrong::written(format!("{} is not the name of a picture.", out.display()), "It has to end in .png.")) }
            // The window was started in another folder.
            ask["out"] = json!(std::path::absolute(out).map_err(|e| e.to_string())?);
            if ask["of"].is_null() { ask["of"] = "stage".into(); }
        }
        _ => {}
    }
    Ok(ask)
}

/// One line: what is in front now.
fn short(s: &Value) -> String {
    let text = |v: &Value| v.as_str().unwrap_or_default().to_owned();
    let Some(front) = s["front"].as_str() else { return if s["project"].is_null() { "No project is open.".into() } else { "No file is open.".into() } };
    let mut out = format!("In front: {front}");
    let scene = &s["scene"];
    if let Some(path) = scene["path"].as_str() {
        if path != front { out += &format!(". On the stage: {path}"); }
        out += &format!(", frame {} of {}, layer {}", scene["frame"], scene["length"], text(&scene["layer"]));
        let ids: Vec<&str> = scene["selected"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        if !ids.is_empty() { out += &format!(", selected: {}", some(&ids)); }
    }
    match s["playing"].as_str() { Some("game") => out += ". The game runs", Some(_) => out += ". The timeline plays", None => {} }
    out + "."
}

/// A list that does not get long.
fn some(all: &[&str]) -> String { const MOST: usize = 20; if all.len() > MOST { format!("{} and {} more", all[..MOST].join(", "), all.len() - MOST) } else { all.join(", ") } }

fn whole(s: &Value) -> String {
    let words = |v: &Value| v.as_str().map_or_else(|| v.to_string(), str::to_owned);
    let mut out = vec![if s["project"].is_null() { "No project is open.".into() } else { format!("{}, in {}", words(&s["project"]["name"]), words(&s["project"]["folder"])) }];
    if !s["front"].is_null() || !s["project"].is_null() { out.push(short(s)); }
    if let Some(p) = s["pointed"].as_str() { out.push(format!("What the person points at: {p}")); }
    let sides = s["sides"].as_array().map_or(&[][..], Vec::as_slice);
    for (side, name) in sides.iter().zip(if sides.len() > 1 { ["Open at the left", "Open at the right"] } else { ["Open", ""] }) {
        let tabs: Vec<&str> = side["tabs"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        if !tabs.is_empty() { out.push(format!("{name}: {}", some(&tabs))); }
    }
    out.push(format!("Layout: {}", LAYOUT.iter().map(|f| format!("{f} {}", words(&s["layout"][*f]))).collect::<Vec<_>>().join(", ")));
    let unsaved: Vec<&str> = s["unsaved"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    out.push(if unsaved.is_empty() { "Everything is saved.".into() } else { format!("Not saved yet: {}", some(&unsaved)) });
    if let Some(m) = s["message"].as_str() { out.push(format!("The window says: {m}")); }
    out.join("\n")
}
