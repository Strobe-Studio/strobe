//! Every setting, in one list, and the short YAML files they lie in: yours in the config folder, the project's in its
//! own. How the files behave is in docs/design/settings.md. A new setting is one entry in SETTINGS and nothing else.
use crate::check::Finding;
use crate::project::{CHANGED, FILE, Project, folder_name, own_file, put_file, slug, stamp_of};
use crate::{keys, models, yaml};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::{Duration, Instant};
use strobe_game::hint;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum File { Preferences, Grids, Layouts, Shortcuts, Models, Keys, Project }

/// Whose a setting is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place { Mine, Project, Both }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind { YesNo, Number { min: f64, max: f64, whole: bool }, Words, Color { none: bool }, Choice(&'static [&'static str]),
    /// A share of the whole, or none.
    Part { min: f64, max: f64 },
    /// Two whole numbers.
    Size { min: f64, max: f64 },
    /// What to press: a stroke such as ctrl+shift+d, a list of at most 3, or none.
    Keys,
    /// A program to run: its path, or a list with what it is given.
    Command,
    /// Any value, such as what is sent to a service.
    Free,
    /// A key for a service. It is written, and never shown.
    Key }

#[derive(Clone, Debug)]
pub struct Setting {
    /// The path in the file. A * is a name that people choose themselves: layouts.*.width.
    pub name: &'static str,
    /// One sentence for people.
    pub about: &'static str,
    pub kind: Kind,
    /// As it is written in YAML.
    pub default: &'static str,
    pub place: Place,
    /// The part of the Preferences page: General, Look, Stage and grids, Layouts, Shortcuts, Agents, Models, Keys or Export.
    pub part: &'static str,
}

const fn one(name: &'static str, about: &'static str, kind: Kind, default: &'static str, place: Place, part: &'static str) -> Setting { Setting { name, about, kind, default, place, part } }
const fn number(min: f64, max: f64) -> Kind { Kind::Number { min, max, whole: false } }
const fn whole(min: f64, max: f64) -> Kind { Kind::Number { min, max, whole: true } }

pub const SETTINGS: &[Setting] = &[
    one("look.text", "The size of the text in documents and code.", number(10.0, 28.0), "14", Place::Mine, "Look"),
    one("saving.after", "How many seconds after the last change it is saved.", number(0.2, 60.0), "0.8", Place::Mine, "General"),
    one("playback.loop", "Whether playing begins again at the end.", Kind::YesNo, "true", Place::Mine, "General"),
    one("playback.captions", "Whether captions show while it plays.", Kind::YesNo, "true", Place::Mine, "General"),
    one("sound.on", "Whether Strobe makes sound.", Kind::YesNo, "true", Place::Mine, "General"),
    one("outside.window", "Whether agents on this computer may use the open window.", Kind::YesNo, "true", Place::Mine, "General"),
    one("history.on", "Whether the version before of each file is kept, so that it can be put back.", Kind::YesNo, "true", Place::Mine, "General"),
    one("history.days", "How many days a change can be put back.", whole(1.0, 3650.0), "30", Place::Mine, "General"),
    one("history.room", "How many GB the versions of one project may take. The oldest go first.", number(0.1, 1000.0), "2", Place::Mine, "General"),
    one("stage.around", "The color around the picture.", Kind::Color { none: false }, "\"#17181c\"", Place::Mine, "Stage and grids"),
    one("drawing.fill", "What new shapes are filled with.", Kind::Color { none: true }, "\"#3b82f6\"", Place::Both, "General"),
    one("drawing.outline", "The color of the line around new shapes.", Kind::Color { none: true }, "none", Place::Both, "General"),
    one("drawing.width", "How wide the line of new shapes is.", number(0.0, 200.0), "4", Place::Both, "General"),
    one("drawing.opacity", "How solid new shapes are: 1 is solid, 0 cannot be seen.", number(0.0, 1.0), "1", Place::Both, "General"),
    one("scene.size", "The width and height of new scenes.", Kind::Size { min: 1.0, max: 8192.0 }, "[1280, 720]", Place::Both, "General"),
    one("scene.speed", "How many frames a second new scenes have.", number(1.0, 120.0), "24", Place::Both, "General"),
    one("scene.length", "How many frames new scenes are long.", whole(1.0, 100_000.0), "48", Place::Both, "General"),
    one("export.width", "How wide exported pictures and videos are.", whole(16.0, 7680.0), "1920", Place::Both, "Export"),
    one("layouts.*.panel", "Where the panel stands.", Kind::Choice(&["right", "left", "hidden"]), "right", Place::Mine, "Layouts"),
    one("layouts.*.width", "How wide the panel is.", whole(200.0, 480.0), "276", Place::Mine, "Layouts"),
    one("layouts.*.show", "What the panel shows.", Kind::Choice(&["files", "properties", "both"]), "files", Place::Mine, "Layouts"),
    one("layouts.*.share", "How much of the panel's height the files have when it shows both.", number(0.2, 0.8), "0.45", Place::Mine, "Layouts"),
    one("layouts.*.split", "How much of the width the left side has. With none there is one side.", Kind::Part { min: 0.2, max: 0.8 }, "none", Place::Mine, "Layouts"),
    one("layouts.*.footer", "Whether the row at the bottom shows.", Kind::YesNo, "true", Place::Mine, "Layouts"),
    one("shortcuts.*", "The keys for a command of the window.", Kind::Keys, "none", Place::Mine, "Shortcuts"),
    one("agent.run", "Which command starts your agent? For example: claude, codex, opencode, hermes.", Kind::Words, "\"\"", Place::Mine, "Agents"),
    one("agent.terminal", "The command that opens your terminal, such as foot -D {folder} {run}. Left out, it is the computer's own.", Kind::Words, "\"\"", Place::Mine, "Agents"),
    one("models.image.use", "What makes pictures: the name of one of the entries here. Left out, it is the first.", Kind::Words, "\"\"", Place::Both, "Models"),
    one("models.video.use", "What makes videos: the name of one of the entries here. Left out, it is the first.", Kind::Words, "\"\"", Place::Both, "Models"),
    one("models.sound.use", "What makes sounds: the name of one of the entries here. Left out, it is the first.", Kind::Words, "\"\"", Place::Both, "Models"),
    one("models.music.use", "What makes music: the name of one of the entries here. Left out, it is the first.", Kind::Words, "\"\"", Place::Both, "Models"),
    one("models.voice.use", "What speaks a text: the name of one of the entries here. Left out, it is the first.", Kind::Words, "\"\"", Place::Both, "Models"),
    one("models.cutout.use", "What cuts a figure out of a picture: the name of one of the entries here. Left out, it is the first.", Kind::Words, "\"\"", Place::Both, "Models"),
    one("models.between.use", "What draws the pictures between two others: the name of one of the entries here. Left out, it is the first.", Kind::Words, "\"\"", Place::Both, "Models"),
    one("models.lipsync.use", "What moves a mouth to a voice: the name of one of the entries here. Left out, it is the first.", Kind::Words, "\"\"", Place::Both, "Models"),
    one("models.*.*.url", "The web address to send to.", Kind::Words, "\"\"", Place::Mine, "Models"),
    one("models.*.*.model", "The model's name, as the service calls it.", Kind::Words, "\"\"", Place::Mine, "Models"),
    one("models.*.*.key", "The name of a key in keys.yaml.", Kind::Words, "\"\"", Place::Mine, "Models"),
    one("models.*.*.headers", "The lines sent along. Left out, it is the key: { Authorization: \"Bearer {key}\" }.", Kind::Free, "{}", Place::Mine, "Models"),
    one("models.*.*.as", "How it is sent: as JSON, or as a form with fields and files.", Kind::Choice(&["json", "form"]), "json", Place::Mine, "Models"),
    one("models.*.*.send", "What is sent. Strobe fills in words such as {prompt}.", Kind::Free, "{ model: \"{model}\", prompt: \"{prompt}\" }", Place::Mine, "Models"),
    one("models.*.*.result", "Where the result lies in the answer, such as data.*.url. With body, the answer itself is the file.", Kind::Words, "body", Place::Mine, "Models"),
    one("models.*.*.later.id", "Where the number to ask with lies in the first answer.", Kind::Words, "\"\"", Place::Mine, "Models"),
    one("models.*.*.later.ask", "The address that says how far it is, with {id} in it.", Kind::Words, "\"\"", Place::Mine, "Models"),
    one("models.*.*.later.done", "How the answer looks when it is done, such as status = finished.", Kind::Words, "\"\"", Place::Mine, "Models"),
    one("models.*.*.later.failed", "How the answer looks when it went wrong, such as status = failed.", Kind::Words, "\"\"", Place::Mine, "Models"),
    one("models.*.*.later.why", "Where the reason lies when it went wrong.", Kind::Words, "\"\"", Place::Mine, "Models"),
    one("models.*.*.later.every", "How many seconds to wait between two questions.", number(0.1, 600.0), "5", Place::Mine, "Models"),
    one("models.*.*.comfy", "The address of ComfyUI.", Kind::Words, "\"\"", Place::Mine, "Models"),
    one("models.*.*.workflow", "The file with the workflow, saved from ComfyUI for its API. It lies beside models.yaml, or has a whole path.", Kind::Words, "\"\"", Place::Mine, "Models"),
    one("models.*.*.fill", "What goes where in the workflow, such as { prompt: 6.text }.", Kind::Free, "{}", Place::Mine, "Models"),
    one("models.*.*.run", "The program to run.", Kind::Command, "\"\"", Place::Mine, "Models"),
    one("keys.*", "A key for a service. It is never shown. In the environment, STROBE_KEY_ and the name in capital letters wins.", Kind::Key, "\"\"", Place::Mine, "Keys"),
    one(NAME, "What the project is called. Left out, it is the name of its folder.", Kind::Words, "\"\"", Place::Project, "General"),
];

/// Defaults for whole names, where a name that people choose comes with Strobe. What is left out has the default of its
/// setting, but each name stands here at least once: that is what makes it be there.
pub const NAMED: &[(&str, &str)] = &[
    ("layouts.Drawing.show", "both"),
    ("layouts.Code.panel", "left"),
    ("layouts.Code.width", "260"),
    ("layouts.Directing.split", "0.45"),
];

/// A command of the window: something its menus, its finder and its keys can do.
#[derive(Clone, Debug, Deserialize)]
pub struct Action { pub id: String, pub label: String, pub menu: String,
    /// The keys it comes with, as in shortcuts.yaml.
    pub keys: Value,
    /// What does the same without the window: an editing command (edit:undo), a command (tool:add) or a setting
    /// (setting:playback.loop). "window": it is about the window alone, and strobe window run does it.
    pub outside: String }

/// The window's commands. The file is a copy of what the window says about itself, and bin/test compares the two.
pub static ACTIONS: LazyLock<Vec<Action>> = LazyLock::new(|| serde_json::from_str(include_str!("window.json")).expect("window.json is a list of commands"));

/// Every name that comes with Strobe where people can choose names, with what it is there: NAMED, and the window's keys.
static OURS: LazyLock<Vec<(Vec<String>, Value)>> = LazyLock::new(|| {
    let named = NAMED.iter().map(|(n, v)| (n.split('.').map(str::to_owned).collect(), yaml::read(v).unwrap_or(Value::Null)));
    named.chain(ACTIONS.iter().map(|a| (vec![File::Shortcuts.word().into(), a.id.clone()], a.keys.clone()))).collect()
});

const NOT_SET: &str = "not set";
/// The project's name. Its default is the folder's name, so the list cannot hold it.
const NAME: &str = "name";
/// What stands in a project's file without being a setting: that it is one.
const MARK: &str = "strobe";

/// A file is taken when it looked the same twice, this far apart: some programs empty a file before they fill it.
const APART: Duration = Duration::from_millis(100);

impl File {
    pub const ALL: [File; 7] = [File::Preferences, File::Grids, File::Layouts, File::Shortcuts, File::Models, File::Keys, File::Project];

    pub fn name(self) -> &'static str {
        match self { File::Preferences => "preferences.yaml", File::Grids => "grids.yaml", File::Layouts => "layouts.yaml", File::Shortcuts => "shortcuts.yaml", File::Models => "models.yaml", File::Keys => "keys.yaml", File::Project => FILE }
    }

    /// The word for it in names of settings and in the command: preferences, grids, project.
    pub fn word(self) -> &'static str { if self == File::Project { "project" } else { self.name().trim_end_matches(".yaml") } }

    /// Yours that a setting lies in, by the first part of its name, and the path in there.
    fn of(name: &[String]) -> (File, &[String]) {
        match File::ALL[1..6].iter().find(|f| name.first().is_some_and(|n| n == f.word())) { Some(f) => (*f, &name[1..]), None => (File::Preferences, name) }
    }
}

impl Kind {
    /// What it takes, to go on from "It takes".
    pub fn takes(self) -> String {
        match self {
            Kind::YesNo => "true or false".into(),
            Kind::Number { min, max, whole } => format!("a {}number from {min} to {max}", if whole { "whole " } else { "" }),
            Kind::Words => "words".into(),
            Kind::Color { none } => format!("a color in quotes, such as \"#3b82f6\"{}", if none { ", or none" } else { "" }),
            Kind::Choice(of) => format!("one of {}", of.join(", ")),
            Kind::Part { min, max } => format!("a number from {min} to {max}, or none"),
            Kind::Size { min, max } => format!("two whole numbers from {min} to {max}, such as [1280, 720]"),
            Kind::Keys => "keys such as ctrl+shift+d, a list of at most 3 of them, or none".into(),
            Kind::Command => "the path of a program, or a list such as [python3, /home/me/cutout.py]".into(),
            Kind::Free => "any value".into(),
            Kind::Key => "a key in one line, in quotes when it is only a number".into(),
        }
    }

    /// For the window: which kind it is, and its limits.
    pub fn told(self) -> Value {
        match self {
            Kind::YesNo => json!({ "is": "yesno" }),
            Kind::Number { min, max, whole } => json!({ "is": "number", "min": min, "max": max, "whole": whole }),
            Kind::Words => json!({ "is": "words" }),
            Kind::Color { none } => json!({ "is": "color", "none": none }),
            Kind::Choice(of) => json!({ "is": "choice", "of": of }),
            Kind::Part { min, max } => json!({ "is": "part", "min": min, "max": max }),
            Kind::Size { min, max } => json!({ "is": "size", "min": min, "max": max }),
            Kind::Keys => json!({ "is": "keys" }),
            Kind::Command => json!({ "is": "command" }),
            Kind::Free => json!({ "is": "free" }),
            Kind::Key => json!({ "is": "key" }),
        }
    }

    /// The value as it counts, or nothing when this cannot be one.
    pub fn value(self, v: &Value) -> Option<Value> { self.read(v).map(|r| r.0) }

    /// The value in a message. A key is in none.
    fn quoted(self, v: &Value) -> String { if self == Kind::Key { "not one that can be used".into() } else { v.to_string() } }

    /// Why a value cannot be one, as a sentence. For a stroke there may be more to say than what it takes.
    fn refuses(self, v: &Value) -> String {
        let more = if self == Kind::Keys { strokes(v).err().flatten() } else { None };
        more.unwrap_or_else(|| format!("It takes {}.", self.takes()))
    }

    /// The value as it counts, if this can be one. The second is false when it was understood but should be written otherwise.
    fn read(self, v: &Value) -> Option<(Value, bool)> {
        let within = |v: &Value, min: f64, max: f64, whole: bool| {
            let n = v.as_f64().filter(|n| (min..=max).contains(n) && (!whole || n.fract() == 0.0))?;
            Some(if whole { Value::from(n as i64) } else { v.clone() })
        };
        let v = match (self, v) {
            (Kind::YesNo, Value::Bool(_)) => v.clone(),
            (Kind::YesNo, Value::String(s)) => return match s.to_ascii_lowercase().as_str() { "yes" | "on" | "true" => Some((true.into(), false)), "no" | "off" | "false" => Some((false.into(), false)), _ => None },
            (Kind::Number { min, max, whole }, v) => within(v, min, max, whole)?,
            (Kind::Words, Value::String(_)) => v.clone(),
            (Kind::Color { none }, Value::String(s)) if (none && s == "none") || strobe_player::format::color(s).is_some() => v.clone(),
            (Kind::Choice(of), Value::String(s)) if of.contains(&s.as_str()) => v.clone(),
            (Kind::Part { .. }, Value::String(s)) if s == "none" => v.clone(),
            (Kind::Part { min, max }, v) => within(v, min, max, false)?,
            (Kind::Size { min, max }, Value::Array(a)) if a.len() == 2 => a.iter().map(|v| within(v, min, max, true)).collect::<Option<_>>()?,
            (Kind::Keys, v) => strokes(v).ok()?,
            (Kind::Command, Value::String(_)) => v.clone(),
            (Kind::Command, Value::Array(a)) if !a.is_empty() => a.iter().map(|w| match w { Value::String(s) => Some(s.clone().into()), Value::Number(n) => Some(n.to_string().into()), _ => None }).collect::<Option<Vec<Value>>>()?.into(),
            (Kind::Free, v) if !v.is_null() => v.clone(),
            (Kind::Key, Value::String(s)) => keys::whole(s)?.into(),
            _ => return None,
        };
        Some((v, true))
    }
}

/// The keys that have a name. The others are what they type without Shift on an American keyboard.
const KEYS: &[&str] = &["space", "enter", "escape", "tab", "backspace", "delete", "insert", "up", "down", "left", "right", "home", "end", "pageup", "pagedown", "plus", "minus"];
const MOST_STROKES: usize = 3;

/// Keys as they count: one, a list, or none. Otherwise what is wrong with them, when there is something special to say.
fn strokes(v: &Value) -> Result<Value, Option<String>> {
    let list = match v { Value::Array(a) => a.as_slice(), v => std::slice::from_ref(v) };
    if list.len() == 1 && list[0] == "none" { return Ok("none".into()) }
    if list.len() > MOST_STROKES { return Err(Some(format!("A command has at most {MOST_STROKES} of them."))) }
    let mut out: Vec<Value> = vec![];
    for one in list {
        // Without quotes, the key 1 is a number.
        let one = match one { Value::String(s) => stroke(s)?, Value::Number(n) => stroke(&n.to_string())?, _ => return Err(None) };
        if !out.contains(&one) { out.push(one); }
    }
    Ok(match out.len() { 0 => "none".into(), 1 => out.remove(0), _ => out.into() })
}

/// One stroke in the one way it is written: ctrl, shift, alt, then the key.
fn stroke(text: &str) -> Result<Value, Option<String>> {
    let text = text.trim().to_lowercase();
    if text.ends_with("++") || text == "+" { return Err(Some("The key + is called plus here.".into())) }
    let mut parts: Vec<&str> = text.split('+').map(str::trim).collect();
    let key = match parts.pop().unwrap_or("") { "=" => "plus", "-" => "minus", k => k };
    if key.strip_prefix('f').is_some_and(|n| n.parse::<u8>().is_ok_and(|n| (1..=24).contains(&n))) { return Err(Some("Strobe does not use function keys. Pick another.".into())) }
    let known = KEYS.contains(&key) || (key.len() == 1 && key.contains(|c: char| c.is_ascii_alphanumeric() || "`[]\\;',./".contains(c)));
    if !known || parts.iter().any(|p| !["ctrl", "mod", "shift", "alt"].contains(p)) { return Err(None) }
    let has = |names: &[&str]| parts.iter().any(|p| names.contains(p));
    let held: String = [(has(&["ctrl", "mod"]), "ctrl+"), (has(&["shift"]), "shift+"), (has(&["alt"]), "alt+")].iter().filter(|h| h.0).map(|h| h.1).collect();
    let whole = held + key;
    if whole == "ctrl+q" || (cfg!(target_os = "macos") && ["ctrl+h", "ctrl+m"].contains(&whole.as_str())) { return Err(Some(format!("{whole} belongs to the system. Pick another."))) }
    Ok(whole.into())
}

impl Setting {
    /// The default as a value, for a name without one of its own in NAMED.
    pub fn usual(&self) -> Value { yaml::read(self.default).unwrap_or(Value::Null) }
    fn parts(&self) -> Vec<String> { self.name.split('.').map(str::to_owned).collect() }
    /// The same with what people chose in the place of each *, as far as this name goes.
    fn parts_for(&self, name: &[String]) -> Vec<String> { self.parts().into_iter().enumerate().map(|(i, p)| if p == "*" { name.get(i).cloned().unwrap_or(p) } else { p }).collect() }
    /// Whether this is the setting for a name, or, when the name is shorter, whether it is a section around it.
    fn fits(&self, name: &[String]) -> bool { self.name.split('.').zip(name).all(|(a, b)| a == "*" || a == b) }
    fn is(&self, name: &[String]) -> bool { self.name.split('.').count() == name.len() && self.fits(name) }
    /// Whether its free names are the window's commands and no others.
    fn of_actions(&self) -> bool { self.kind == Kind::Keys && self.name.contains('*') }
    /// The sentence for one name of it.
    pub fn about(&self, name: &str) -> String {
        let action = self.of_actions().then(|| split(name).ok().and_then(|n| action(n.last()?))).flatten();
        action.map_or_else(|| self.about.into(), |a| format!("The keys for {}.", a.label))
    }
    /// Whether a scene has a value of its own for it, which wins over all others while it is open.
    pub fn in_scenes(&self) -> bool { self.name.starts_with("scene.") }
}

fn action(id: &str) -> Option<&'static Action> { ACTIONS.iter().find(|a| a.id == id) }
/// What to say about a command that is not there.
fn no_action(id: &str) -> String { format!("There is no command {id} in the window.{}", hint(id, ACTIONS.iter().map(|a| a.id.as_str()))) }

/// The parts of a name of a setting. models.image, as it stands in a project, is models.image.use.
fn split(name: &str) -> Result<Vec<String>, String> {
    let mut parts = pieces(name)?;
    if parts.len() == 2 && models::is_slot(&parts) { parts.push(models::USE.into()); }
    Ok(parts)
}

/// The parts of a name: grids."Pixel 16".size has three.
fn pieces(name: &str) -> Result<Vec<String>, String> {
    let (mut out, mut part, mut quotes) = (vec![], String::new(), false);
    for c in name.chars() { match c { '"' => quotes = !quotes, '.' if !quotes => out.push(std::mem::take(&mut part)), c => part.push(c) } }
    out.push(part);
    if quotes || out.iter().any(String::is_empty) { return Err(format!("{name} is no name of a setting. One looks like drawing.width, or grids.\"Pixel 16\".size.")) }
    Ok(out)
}

pub(crate) fn joined(parts: &[String]) -> String { parts.iter().map(|p| if p.contains(['.', ' ']) { format!("\"{p}\"") } else { p.clone() }).collect::<Vec<_>>().join(".") }

/// What comes with Strobe under a name of this setting, and those names.
fn named(s: &Setting) -> impl Iterator<Item = &'static (Vec<String>, Value)> { OURS.iter().filter(|(n, _)| s.is(n)) }

/// Where Strobe keeps what is yours: settings, and what it only remembers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Home { pub config: PathBuf, pub state: PathBuf }

impl Home {
    /// From the environment.
    pub fn here() -> Home { Home::of(|n| std::env::var_os(n).filter(|v| !v.is_empty()).map(PathBuf::from), std::env::home_dir().unwrap_or_default(), cfg!(windows)) }

    fn of(var: impl Fn(&str) -> Option<PathBuf>, home: PathBuf, windows: bool) -> Home {
        let folder = |own, system, usual| var(own).unwrap_or_else(|| var(system).filter(|p| windows || p.is_absolute()).unwrap_or_else(|| home.join(usual)).join("strobe"));
        if windows { Home { config: folder("STROBE_CONFIG", "APPDATA", "AppData/Roaming"), state: folder("STROBE_STATE", "LOCALAPPDATA", "AppData/Local") } }
        else { Home { config: folder("STROBE_CONFIG", "XDG_CONFIG_HOME", ".config"), state: folder("STROBE_STATE", "XDG_STATE_HOME", ".local/state") } }
    }

    /// One of your own files, by its name. The one with the keys is not read or written as text.
    fn own(&self, name: &str) -> Result<(File, PathBuf), String> {
        match File::ALL[..6].iter().find(|f| f.name() == name) {
            Some(File::Keys) => Err(format!("{name} holds your keys, so its text is not shown.")),
            Some(f) => Ok((*f, self.config.join(name))),
            None => Err(format!("There is no settings file {name}.")),
        }
    }
    /// The text and the stamp of one of your files. One that is not there is empty, and so is its stamp.
    pub fn read(&self, name: &str) -> Result<(String, String), String> {
        let (_, path) = self.own(name)?;
        let stamp = stamp_of(&path);
        Ok((load(&path).map_err(|e| format!("{name}: {e}"))?, stamp))
    }
    pub fn stamp(&self, name: &str) -> Result<String, String> { Ok(stamp_of(&self.own(name)?.1)) }
    /// Writes one that still has this stamp, or whatever it has without one. The answer is the new stamp.
    pub fn write(&self, name: &str, text: &str, stamp: Option<&str>) -> Result<String, String> {
        let (file, path) = self.own(name)?;
        let _lock = locked(&self.config.join(".lock"), file)?;
        put_file(&path, name, text, stamp, false)?;
        Ok(stamp_of(&path))
    }

    /// The file with what is remembered of the window.
    pub fn window(&self) -> PathBuf { self.state.join("window.yaml") }
    /// The file with what is remembered of a project.
    pub fn project(&self, root: &Path) -> PathBuf { self.about(root, ".yaml") }

    /// The file about a project in the state folder: its name, and a number made from the whole path, for two with one name.
    fn about(&self, project: &Path, end: &str) -> PathBuf {
        let number = project.to_string_lossy().bytes().fold(0x811c_9dc5_u32, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193));
        let name = project.file_name().and_then(|n| slug(&n.to_string_lossy()).ok()).unwrap_or("project".into());
        self.state.join("projects").join(format!("{name}-{number:08x}{end}"))
    }
}

/// What a file in the state folder says. One that cannot be read is as good as none.
pub fn recall(path: &Path) -> Option<Value> { understood(&load(path).ok().filter(|t| !blank(t))?, false).ok() }

/// Writes a file in the state folder, whole.
pub fn keep(path: &Path, value: &Value) -> Result<(), String> { put_file(path, &path.file_name().unwrap_or_default().to_string_lossy(), &yaml::text(value), None, false) }

/// The same for a file that nobody else may read.
pub fn keep_private(path: &Path, value: &Value) -> Result<(), String> { put_file(path, &path.file_name().unwrap_or_default().to_string_lossy(), &yaml::text(value), None, true) }

/// Where a value comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum From { Default, Mine, Project }

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Got { pub name: String, pub value: Value, pub from: From, pub file: Option<PathBuf>, pub line: Option<usize>,
    /// Whether it is another value than the default.
    pub changed: bool }

/// Something wrong in a file, and the setting or section it is about. None there: the whole file cannot be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mistake { pub file: File, pub name: Option<String>, pub found: Finding }

impl Mistake {
    /// Whether it is about this name, or something in it.
    pub(crate) fn within(&self, name: &str) -> bool { self.name.as_ref().and_then(|n| n.strip_prefix(name)).is_some_and(|rest| rest.is_empty() || rest.starts_with('.')) }
}

/// A file as it was last taken.
pub(crate) struct Held { file: File, path: PathBuf, stamp: String,
    /// Another stamp, and since when.
    seen: Option<(String, Instant)>,
    /// The last that could be read, and what it says.
    text: String, value: Value,
    /// What is wrong with it now, and in which line.
    broken: Option<(Option<usize>, String)> }

/// How long ago a file was written, when that is not long.
fn young(path: &Path) -> Option<Duration> { fs::metadata(path).ok()?.modified().ok()?.elapsed().ok().filter(|t| *t < APART) }

/// The text of a file. None there is an empty one.
fn load(path: &Path) -> Result<String, String> {
    let bytes = match fs::read(path) { Ok(b) => b, Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(String::new()), Err(e) => return Err(format!("This file could not be read: {e}.")) };
    String::from_utf8(bytes).map_err(|_| "This file is not saved as UTF-8 text. Save it as UTF-8.".into())
}

/// Words that say nothing count as not written.
pub(crate) fn blank(words: &str) -> bool { words.trim().is_empty() }

/// What a file says, or what is wrong with it. Only a project's old file is JSON.
pub(crate) fn understood(text: &str, json: bool) -> Result<Value, (Option<usize>, String)> {
    if json {
        return match serde_json::from_str(text) {
            Ok(v @ Value::Object(_)) => Ok(v),
            Ok(_) => Err((Some(1), "This file has no names and values in { }, such as { \"strobe\": 1 }.".into())),
            Err(e) => { let says = e.to_string(); Err((Some(e.line().max(1)), format!("This is not JSON: {}.", says.split(" at line ").next().unwrap_or(&says)))) }
        }
    }
    match yaml::read(text) {
        Ok(v @ Value::Object(_)) => Ok(v),
        Ok(_) => Err((Some(1), "This file has no names with a colon and a value, such as sound: { on: true }.".into())),
        Err(w) => Err((Some(w.line), w.says)),
    }
}

impl Held {
    /// Reads a file. One that was written just now is given its moment.
    fn open(file: File, path: PathBuf) -> Held {
        let mut h = Held { file, path, stamp: String::new(), seen: None, text: String::new(), value: Value::Object(Map::new()), broken: None };
        for _ in 0..10 {
            let stamp = stamp_of(&h.path);
            if let Some(t) = young(&h.path) { std::thread::sleep(APART - t); }
            if stamp_of(&h.path) == stamp && h.take(stamp) { break }
        }
        h
    }

    /// Reads it now. False when it is written in this moment.
    fn take(&mut self, stamp: String) -> bool {
        let text = load(&self.path);
        if stamp_of(&self.path) != stamp { return false }
        match text.map_err(|e| (None, e)).and_then(|t| understood(&t, self.json()).map(|v| (t, v))) {
            Ok((text, value)) => (self.text, self.value, self.broken) = (text, value, None),
            Err(e) => self.broken = Some(e),
        }
        (self.stamp, self.seen) = (stamp, None);
        true
    }

    /// Takes it when it is another, and looks the same as before.
    fn look(&mut self) {
        let stamp = stamp_of(&self.path);
        if stamp == self.stamp { self.seen = None; return }
        match &self.seen {
            Some((s, since)) if *s == stamp => if since.elapsed() >= APART && !self.take(stamp) { self.seen = None; },
            _ => self.seen = Some((stamp, Instant::now())),
        }
    }

    /// Whether it is a project's old file, which stays when it could not be changed over.
    fn json(&self) -> bool { self.path.extension().is_some_and(|e| e == "json") }
    fn called(&self) -> String { if self.json() { self.path.file_name().unwrap_or_default().to_string_lossy().into_owned() } else { self.file.name().into() } }

    /// The path of a setting in this file.
    fn within<'a>(&self, name: &'a [String]) -> &'a [String] {
        match self.file {
            // A project says only the name: models: { image: drawings }.
            File::Project if name.len() == 3 && models::is_slot(name) => &name[..2],
            File::Project | File::Preferences => name,
            _ => File::of(name).1,
        }
    }
    pub(crate) fn find(&self, name: &[String]) -> Option<&Value> { self.within(name).iter().try_fold(&self.value, |v, n| v.as_object()?.get(n)) }
    pub(crate) fn line(&self, name: &[String]) -> Option<usize> { yaml::line(&self.text, &self.within(name).iter().map(String::as_str).collect::<Vec<_>>()) }

    /// Something to say about a name in it.
    pub(crate) fn says(&self, name: &[String], says: String) -> Mistake { Mistake { file: self.file, name: Some(joined(name)), found: Finding { path: self.called(), line: self.line(name).map(|n| n as u32), says } } }

    /// Everything that is wrong in it.
    pub(crate) fn wrong(&self, list: &[Setting]) -> Vec<Mistake> {
        if let Some((line, says)) = &self.broken { return vec![Mistake { file: self.file, name: None, found: Finding { path: self.called(), line: line.map(|n| n as u32), says: format!("{says} Until this is mended, what was read before counts.") } }] }
        let mut out = vec![];
        let at = if matches!(self.file, File::Project | File::Preferences) { vec![] } else { vec![self.file.word().to_owned()] };
        if let Value::Object(o) = &self.value { self.walk(list, o, &at, &mut out); }
        out
    }

    fn walk(&self, list: &[Setting], section: &Map<String, Value>, around: &[String], out: &mut Vec<Mistake>) {
        for (n, v) in section {
            let name = [around, &[n.clone()]].concat();
            let mut say = |says: String| out.push(Mistake { file: self.file, name: Some(joined(&name)), found: Finding { path: self.called(), line: self.line(&name).map(|n| n as u32), says } });
            let (shown, home) = (joined(&name), File::of(&name).0);
            let of: Vec<&Setting> = list.iter().filter(|s| s.name.split('.').count() >= name.len() && s.fits(&name)).collect();
            if self.file == File::Project && around.is_empty() && n == MARK { continue }
            if self.file == File::Project && around.is_empty() && matches!(home, File::Models | File::Keys) { self.out_of_place(&name, v, out); continue }
            if let Err(says) = models::known(&name) { say(says); continue }
            if self.file == File::Preferences && home != File::Preferences { say(format!("{shown} does nothing here. It belongs in {}.", home.name())); continue }
            if let Some(s) = of.iter().find(|s| s.is(&name)) {
                match (s.place, self.file) {
                    (Place::Mine, File::Project) => { say(format!("{shown} does nothing here. It is each person's own, and belongs in {}.", home.name())); continue }
                    (Place::Project, f) if f != File::Project => { say(format!("{shown} does nothing here. It is the project's, and belongs in {FILE}.")); continue }
                    _ => {}
                }
                if s.of_actions() && action(n).is_none() { say(no_action(n)); continue }
                match s.kind.read(v) {
                    Some((_, true)) => {}
                    Some((v, false)) => say(format!("{shown} takes true or false. Write {v}.")),
                    None if v.is_null() => say(format!("{shown} is empty. It takes {}.{}", s.kind.takes(), if matches!(s.kind, Kind::Color { .. }) { " Without quotes, # begins a comment." } else { "" })),
                    None => say(format!("{shown} is {}. {}", s.kind.quoted(v), s.kind.refuses(v))),
                }
            } else if !of.is_empty() {
                match v {
                    Value::Object(o) => self.walk(list, o, &name, out),
                    Value::Null => {}
                    v => say(format!("{shown} is {v}, but it is a section. {} stands in it.", joined(&of[0].parts_for(&name)))),
                }
            } else {
                say(format!("{shown} is not a setting.{}", nearest(list, &name)));
            }
        }
    }
}

impl Held {
    /// What a project says about models and keys. It may only name one of yours. No value is repeated here.
    fn out_of_place(&self, name: &[String], v: &Value, out: &mut Vec<Mistake>) {
        let mut no = |name: &[String], what: &str, file: File| out.push(self.says(name, format!("{what} does not belong in a project. Put it into your own {}{}", file.name(), if file == File::Models { ", and only its name here." } else { "." })));
        if name[0] == File::Keys.word() { return match v { Value::Object(o) if !o.is_empty() => for n in o.keys() { no(&[name, &[n.clone()]].concat(), "a key", File::Keys) }, _ => no(name, "a key", File::Keys) } }
        match (name.len(), v) {
            (_, Value::Null) => {}
            (1, Value::Object(o)) => for (n, v) in o { self.out_of_place(&[name, &[n.clone()]].concat(), v, out) },
            (1, _) => out.push(self.says(name, "models is a section. In it stands the name of one of your models, such as image: drawings.".into())),
            (2, v) => {
                if let Err(says) = models::known(name) { out.push(self.says(name, says)); return }
                if v.is_string() { return }
                let before = out.len();
                self.not_here(name, v, out);
                if out.len() == before { out.push(self.says(name, format!("{} takes the name of one of your models, such as drawings.", joined(name)))); }
            }
            _ => {}
        }
    }
    fn not_here(&self, name: &[String], v: &Value, out: &mut Vec<Mistake>) {
        let Value::Object(o) = v else { return };
        for (n, v) in o {
            let name = [name, &[n.clone()]].concat();
            let what = match n.as_str() { "url" | "comfy" | "ask" => "an address", "run" => "a program", "key" | "headers" => "a key", _ => { self.not_here(&name, v, out); continue } };
            out.push(self.says(&name, format!("{what} does not belong in a project. Put it into your own {}, and only its name here.", File::Models.name())));
        }
    }
}

/// The nearest name there is, as a question.
fn nearest(list: &[Setting], name: &[String]) -> String {
    let known: Vec<String> = list.iter().map(|s| { let p = s.parts_for(name); joined(&p[..name.len().min(p.len())]) }).collect();
    hint(&joined(name), known.iter().map(String::as_str))
}

/// What is wrong with the project's own settings.
pub(crate) fn in_project(project: &Project) -> Vec<Finding> {
    let mut out: Vec<Finding> = Held::open(File::Project, own_file(project.root())).wrong(SETTINGS).into_iter().map(|m| m.found).collect();
    out.extend(project.left_over().map(|(path, says)| Finding { path: path.into(), line: None, says }));
    out
}

/// Whether two values are the same, also when one is written 4 and the other 4.0.
fn same(a: &Value, b: &Value) -> bool { a == b || matches!((a.as_f64(), b.as_f64()), (Some(a), Some(b)) if a == b) }

pub struct Settings { list: &'static [Setting], home: Home, project: Option<PathBuf>, files: Vec<Held> }

impl Settings {
    /// Reads all there is. What is wrong counts as not written, and is told by `wrong`.
    pub fn open(home: &Home, project: Option<&Project>) -> Settings { Settings::with(SETTINGS, home, project) }

    /// The same with another list.
    pub fn with(list: &'static [Setting], home: &Home, project: Option<&Project>) -> Settings {
        let mut s = Settings { list, home: home.clone(), project: project.map(|p| p.root().to_owned()), files: vec![] };
        // A file that no setting lies in yet is nobody's business here.
        s.files = s.places().into_iter().filter(|(f, _)| matches!(f, File::Preferences | File::Project) || list.iter().any(|s| File::of(&s.parts()).0 == *f)).map(|(f, p)| Held::open(f, p)).collect();
        s
    }

    /// Where each file is, or would be. The project's only when there is one.
    pub fn places(&self) -> Vec<(File, PathBuf)> {
        File::ALL.into_iter().filter_map(|f| Some((f, if f == File::Project { own_file(self.project.as_ref()?) } else { self.home.config.join(f.name()) }))).collect()
    }

    pub fn list(&self) -> &'static [Setting] { self.list }

    /// Looks whether a file was changed. It never waits: a change is taken the second time it is seen. True when a
    /// value is another.
    pub fn look(&mut self) -> bool {
        let values = |s: &Settings| s.names().into_iter().map(|(s2, n)| (s.find(s2, &n).value, n)).collect::<Vec<_>>();
        let before: Vec<String> = self.files.iter().map(|h| h.stamp.clone()).collect();
        let was = values(self);
        for h in &mut self.files { h.look(); }
        self.files.iter().map(|h| &h.stamp).ne(&before) && values(self) != was
    }

    /// The setting for a name.
    pub fn setting(&self, name: &str) -> Result<&'static Setting, String> {
        let parts = split(name)?;
        models::known(&parts)?;
        if let Some(s) = self.list.iter().find(|s| s.is(&parts)) {
            let id = &parts[parts.len() - 1];
            return if s.of_actions() && action(id).is_none() { Err(no_action(id)) } else { Ok(s) }
        }
        let inside: Vec<&str> = self.list.iter().filter(|s| s.name.split('.').count() > parts.len() && s.fits(&parts)).map(|s| s.name).collect();
        if !inside.is_empty() { return Err(format!("{name} is a section. In it are {}.", inside.join(", "))) }
        let near = nearest(self.list, &parts);
        Err(format!("There is no setting {name}.{}", if near.is_empty() { " strobe settings list shows them all." } else { &near }))
    }

    pub fn get(&self, name: &str) -> Result<Got, String> { Ok(self.find(self.setting(name)?, &split(name)?)) }

    /// Every setting. Those with a free name are there once for each name that is written or comes with Strobe.
    pub fn all(&self) -> Vec<Got> { self.names().into_iter().map(|(s, n)| self.find(s, &n)).collect() }

    pub(crate) fn held(&self, file: File) -> Option<&Held> { self.files.iter().find(|h| h.file == file) }

    /// The files a setting may stand in. The first that has it wins.
    fn sources(&self, s: &Setting, name: &[String]) -> impl Iterator<Item = (From, &Held)> {
        let project = if s.place == Place::Mine { None } else { self.held(File::Project) };
        let mine = if s.place == Place::Project { None } else { self.held(File::of(name).0) };
        project.map(|h| (From::Project, h)).into_iter().chain(mine.map(|h| (From::Mine, h)))
    }

    /// What counts for a name when nobody wrote anything.
    pub fn usual(&self, s: &Setting, name: &str) -> Value { self.unwritten(s, &split(name).unwrap_or_default()) }
    fn unwritten(&self, s: &Setting, name: &[String]) -> Value {
        match &self.project {
            Some(root) if s.name == NAME => folder_name(root).into(),
            _ if name.len() == 3 && models::is_slot(name) && s.name.ends_with(models::USE) => models::first(self, &name[1]).unwrap_or_default().into(),
            _ if s.kind == Kind::Key => NOT_SET.into(),
            _ => named(s).find(|(n, _)| n == name).map_or_else(|| s.usual(), |(_, v)| v.clone()),
        }
    }

    fn find(&self, s: &Setting, name: &[String]) -> Got {
        let usual = self.unwritten(s, name);
        // The environment wins, and it has no line.
        if s.kind == Kind::Key && keys::from_environment(&name[name.len() - 1]).is_some() { return Got { name: joined(name), value: format!("set, in {}", keys::variable(&name[name.len() - 1])).into(), from: From::Mine, file: None, line: None, changed: true } }
        for (from, h) in self.sources(s, name) {
            let Some(value) = self.read(s, h, name) else { continue };
            // One that is not on this computer does not count.
            if name.len() == 3 && models::is_slot(name) && !models::there(self, &name[1], &value) { continue }
            return Got { name: joined(name), changed: !same(&value, &usual), value, from, file: Some(h.path.clone()), line: h.line(name) }
        }
        Got { name: joined(name), value: usual, from: From::Default, file: None, line: None, changed: false }
    }

    /// What a file says for a setting, if it counts. Of a key, only that it is there.
    fn read(&self, s: &Setting, h: &Held, name: &[String]) -> Option<Value> {
        let (value, _) = h.find(name).and_then(|v| s.kind.read(v)).filter(|(v, _)| !v.as_str().is_some_and(blank))?;
        Some(if s.kind == Kind::Key { format!("set, in {}", h.file.name()).into() } else { value })
    }

    /// What is written in your file, or the project's, and in which line, whether it wins or not.
    pub fn own(&self, s: &Setting, name: &str, place: Place) -> Option<(Value, Option<usize>)> {
        let name = split(name).ok()?;
        let from = if place == Place::Project { From::Project } else { From::Mine };
        let (_, h) = self.sources(s, &name).find(|(f, _)| *f == from)?;
        Some((self.read(s, h, &name)?, h.line(&name)))
    }

    /// The file one of yours stands in.
    pub fn file_of(&self, name: &str) -> File { split(name).map_or(File::Preferences, |n| File::of(&n).0) }

    fn names(&self) -> Vec<(&'static Setting, Vec<String>)> {
        let mut out = vec![];
        for s in self.list {
            let parts = s.parts();
            let mut names: Vec<Vec<String>> = vec![vec![]];
            for (i, p) in parts.iter().enumerate() {
                names = names.into_iter().flat_map(|n| {
                    let next: Vec<String> = if p != "*" { vec![p.clone()] } else {
                        // Those that come with Strobe are first, and there without a file.
                        let ours: Vec<String> = OURS.iter().map(|(name, _)| name).filter(|name| name.len() == parts.len() && name[..i] == n[..] && s.name.split('.').take(i).eq(name[..i].iter())).map(|name| name[i].clone()).collect();
                        let written = self.sources(s, &parts).filter_map(|(_, h)| Some(h.find(&n)?.as_object()?.keys().cloned().collect::<Vec<_>>())).flatten();
                        let mut all: Vec<String> = ours.iter().cloned().chain(written).collect();
                        let mut seen = std::collections::HashSet::new();
                        // Only a section can have more in it.
                        all.retain(|k| seen.insert(k.clone()) && (!s.of_actions() || ours.contains(k)) && (ours.contains(k) || i + 1 == parts.len() || self.sources(s, &parts).any(|(_, h)| h.find(&[n.as_slice(), &[k.clone()]].concat()).is_some_and(Value::is_object))));
                        all
                    };
                    next.into_iter().map(move |k| [n.as_slice(), &[k]].concat()).collect::<Vec<_>>()
                }).collect();
            }
            // Of a model, only what is written. A key may also be only in the environment.
            if parts[0] == File::Models.word() && s.name.contains('*') { names.retain(|n| models::known(n).is_ok() && self.sources(s, n).any(|(_, h)| h.find(n).is_some())); }
            if s.kind == Kind::Key { for n in keys::in_environment() { if !names.iter().any(|k| keys::variable(&k[1]) == keys::variable(&n)) { names.push(vec![parts[0].clone(), n]); } } }
            out.extend(names.into_iter().map(|n| (s, n)));
        }
        out
    }

    /// Whether this is a name that somebody chose, with settings in it: layouts.Night.
    fn chosen(&self, name: &[String]) -> bool { !self.list.iter().any(|s| s.is(name)) && self.list.iter().any(|s| s.fits(name) && s.name.split('.').count() > name.len() && s.name.split('.').nth(name.len() - 1) == Some("*")) }

    /// Writes a value into your file, or the project's. None takes it out, so that what is below counts again; then the
    /// name may also be one that somebody chose, such as layouts.Night, and all that is in it goes.
    pub fn set(&mut self, name: &str, value: Option<Value>, place: Place) -> Result<(), String> {
        let parts = split(name)?;
        let here = place == Place::Project;
        if value.is_none() && !here && self.chosen(&parts) {
            // The usual model of a slot goes with its entry.
            if self.uses(&parts) { self.edit(&[&parts[..2], &[models::USE.into()]].concat(), false, true, |text, path| yaml::set(text, path, None))?; }
            return self.edit(&parts, false, true, |text, path| yaml::set(text, path, None))
        }
        let s = self.setting(name)?;
        if here && s.place == Place::Mine { return Err(format!("{name} is each person's own, so a project cannot set it.")) }
        if !here && s.place == Place::Project { return Err(format!("{name} is the project's, so it can only be set there.")) }
        let value = match value { None => None, Some(v) => Some(s.kind.read(&v).ok_or_else(|| match s.kind { Kind::Keys => s.kind.refuses(&v), Kind::Key => "This is no key. A key is one word in one line.".into(), k => format!("{name} takes {}, not {v}.", k.takes()) })?.0) };
        if let Some(Value::String(k)) = value.as_ref().filter(|_| s.kind == Kind::Key) {
            if blank(k) { return Err("There is no key in this. Nothing was changed.".into()) }
            keys::know(k);
        }
        if !here && parts.len() == 3 && models::is_slot(&parts) && let Some(v) = &value && !models::there(self, &parts[1], v) { return Err(models::no_entry(self, &parts[1], v)) }
        self.edit(&parts, here, value.is_none(), |text, path| yaml::set(text, path, value.as_ref()))
    }

    /// Gives another name to something that somebody named: layouts.Night. All that is in it stays, with its comments.
    pub fn rename(&mut self, name: &str, to: &str) -> Result<(), String> {
        let (parts, to) = (split(name)?, to.trim());
        if !self.chosen(&parts) { return Err(format!("{name} is no name that can be changed. One looks like layouts.Night.")) }
        let (last, around) = parts.split_last().unwrap();
        if last == to { return Ok(()) }
        if to.is_empty() || to.contains('"') { return Err("Give it a name with letters or numbers, and without quotes.".into()) }
        if parts[0] == File::Models.word() && to == models::USE { return Err(format!("{to} says which one is the usual one, so it cannot be a name. Pick another.")) }
        let there = |n: &str| self.names().iter().any(|(_, name)| name.len() > parts.len() && name.starts_with(around) && name[around.len()] == n);
        if !there(last) { return Err(format!("There is no {name}.")) }
        if OURS.iter().any(|(n, _)| n.starts_with(&parts)) { return Err(format!("{last} comes with Strobe, so it keeps its name.")) }
        if there(to) { return Err(format!("There is already one called {to}. Pick another name.")) }
        let usual = self.uses(&parts);
        self.edit(&parts, false, false, |text, path| yaml::rename(text, path, to))?;
        if usual { self.edit(&[&parts[..2], &[models::USE.into()]].concat(), false, false, |text, path| yaml::set(text, path, Some(&to.into())))?; }
        Ok(())
    }

    /// Whether this is an entry of models.yaml that is named as the usual one of its slot.
    fn uses(&self, name: &[String]) -> bool { name.len() == 3 && models::is_slot(&name[..2]) && self.held(File::Models).and_then(|h| h.find(&[&name[..2], &[models::USE.into()]].concat())).is_some_and(|v| *v == name[2]) }

    /// Changes the file that a name stands in.
    fn edit(&mut self, name: &[String], here: bool, takes_out: bool, new: impl Fn(&str, &[&str]) -> Result<String, yaml::Wrong>) -> Result<(), String> {
        let file = if here { File::Project } else { File::of(name).0 };
        let i = self.files.iter().position(|h| h.file == file).ok_or("There is no project here.")?;
        let held = &mut self.files[i];
        let lock = match &self.project { Some(p) if here => self.home.about(p, ".lock"), _ => self.home.config.join(".lock") };
        if here && held.json() { return Err(format!("{} could not be changed over to {FILE}, so nothing can be set here. Look at what strobe check says, and whether this folder may be written to.", held.called())) }
        if here && stamp_of(&held.path).is_empty() { return Err(format!("This project has no {FILE} yet.")) }
        // Nothing to take out, and no folder to make for it.
        if takes_out && stamp_of(&held.path).is_empty() { return Ok(()) }
        let path: Vec<&str> = held.within(name).iter().map(String::as_str).collect();
        let told = |line: Option<usize>, says: String| format!("{}{}: {says}", file.name(), line.map_or(String::new(), |n| format!(":{n}")));
        change(&held.path, file, &lock, |text| {
            understood(text, false).map_err(|(line, says)| told(line, format!("{says} Mend this first. Nothing was changed.")))?;
            new(text, &path).map_err(|w| told(Some(w.line), w.says))
        })?;
        // Ours is whole. If somebody wrote after us, the next look finds it.
        let stamp = stamp_of(&held.path);
        held.take(stamp);
        Ok(())
    }

    /// What is worth knowing though it is no mistake: a key that is not there yet, or a model of the project that is not here.
    pub fn remarks(&self) -> Vec<Mistake> { models::remarks(self) }

    /// Every mistake in the files, with its line.
    pub fn wrong(&self) -> Vec<Finding> { self.mistakes().into_iter().map(|m| m.found).collect() }
    /// The same, with what each is about.
    pub fn mistakes(&self) -> Vec<Mistake> { let mut all: Vec<Mistake> = self.files.iter().flat_map(|h| h.wrong(self.list)).collect(); all.extend(models::mistakes(self)); all }

    /// Where your files lie.
    pub fn home(&self) -> &Home { &self.home }

    /// A whole file with every default, each with what it is and what it takes.
    pub fn explained(&self, file: File) -> String {
        if file == File::Models { return models::explained(self.list) }
        let of: Vec<Explained> = self.list.iter().flat_map(|s| {
            // The names of commands are known. Any other free name is an example.
            let names = if s.of_actions() { named(s).map(|(n, _)| n.clone()).collect() } else { vec![s.parts().into_iter().map(|p| if p == "*" { "my-own".into() } else { p }).collect::<Vec<_>>()] };
            names.into_iter().filter_map(move |parts| {
                let (home, path) = if file == File::Project { (if s.place == Place::Mine { File::Preferences } else { file }, &parts[..]) } else { File::of(&parts) };
                let default = if s.of_actions() { yaml::text(&self.unwritten(s, &parts)).trim_end().to_owned() } else { s.default.to_owned() };
                // A project only says a name.
                if file == File::Project && models::is_slot(&parts) { return Some(Explained { says: format!("{}. It takes the name of one of your own entries in models.yaml.", s.about.split(':').next().unwrap_or(s.about)), default: s.default.into(), path: parts[..2].to_vec() }).filter(|_| s.place == Place::Both) }
                (home == file && (file == File::Project || s.place != Place::Project)).then(|| Explained { says: format!("{} It takes {}.", s.about(&joined(&parts)), s.kind.takes()), default, path: path.to_vec() })
            })
        }).collect();
        if of.is_empty() && file != File::Project { return format!("# {}: Strobe has no settings for this file yet.\n", file.name()) }
        let mut out = format!("# {}: every setting that can stand here, with its default. Keep only the lines you change.\n", file.name());
        if file == File::Project { out += "strobe: 1\n"; }
        section(&of.iter().map(|e| (e, &e.path[..])).collect::<Vec<_>>(), 0, &mut out);
        out
    }
}

/// A line of a file with explanations.
struct Explained { says: String, default: String, path: Vec<String> }

/// Writes settings with their sections, `deep` levels in.
fn section(of: &[(&Explained, &[String])], deep: usize, out: &mut String) {
    let pad = "  ".repeat(deep);
    let mut done: Vec<&str> = vec![];
    for (e, path) in of {
        let name = path[0].as_str();
        if done.contains(&name) { continue }
        done.push(name);
        if path.len() == 1 { *out += &format!("{pad}# {}\n{pad}{name}: {}\n", e.says, e.default); continue }
        if deep == 0 { out.push('\n'); }
        *out += &format!("{pad}{name}:\n");
        section(&of.iter().filter(|(_, p)| p.len() > 1 && p[0] == name).map(|(e, p)| (*e, &p[1..])).collect::<Vec<_>>(), deep + 1, out);
    }
}

/// Holds a lock until the answer goes.
fn locked(lock: &Path, file: File) -> Result<fs::File, String> {
    let why = |e: std::io::Error| format!("{} could not be saved: {e}", file.name());
    if let Some(dir) = lock.parent() { fs::create_dir_all(dir).map_err(why)?; }
    let lock = fs::OpenOptions::new().write(true).create(true).truncate(false).open(lock).map_err(why)?;
    // Some network drives have no locks. The stamp still helps there.
    let _ = lock.lock();
    Ok(lock)
}

/// Changes a file while nobody else with Strobe does. An editor that knows no lock is seen by the stamp: then it begins again.
fn change(path: &Path, file: File, lock: &Path, new: impl Fn(&str) -> Result<String, String>) -> Result<(), String> {
    if file == File::Project && !path.parent().is_some_and(Path::is_dir) { return Err("The project's folder is gone.".into()) }
    let _lock = locked(lock, file)?;
    for _ in 0..5 {
        let stamp = stamp_of(path);
        let text = load(path).map_err(|e| format!("{}: {e} Nothing was changed.", file.name()))?;
        // Perhaps a program emptied it a moment ago and has not filled it yet.
        if (text.trim().is_empty() || yaml::read(&text).is_err()) && let Some(t) = young(path) { std::thread::sleep(APART - t); }
        if stamp_of(path) != stamp { continue }
        let new = new(&text)?;
        if new == text { return Ok(()) }
        match put_file(path, file.name(), &new, Some(&stamp), file == File::Keys) { Err(e) if e == CHANGED => continue, done => return done }
    }
    Err(format!("Something else keeps writing to {}. Try again.", file.name()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_is_where_the_system_keeps_such_things() {
        let of = |vars: &[(&str, &str)], windows| { let h = Home::of(|n| vars.iter().find(|v| v.0 == n).map(|v| PathBuf::from(v.1)), "/home/me".into(), windows); [h.config, h.state].map(|p| p.to_string_lossy().replace('\\', "/")) };
        assert_eq!(of(&[], false), ["/home/me/.config/strobe", "/home/me/.local/state/strobe"]);
        assert_eq!(of(&[("XDG_CONFIG_HOME", "/c"), ("XDG_STATE_HOME", "not/whole")], false), ["/c/strobe", "/home/me/.local/state/strobe"]);
        assert_eq!(of(&[("STROBE_CONFIG", "/a"), ("STROBE_STATE", "/b"), ("XDG_CONFIG_HOME", "/c")], false), ["/a", "/b"]);
        assert_eq!(of(&[("APPDATA", "/r"), ("LOCALAPPDATA", "/l")], true), ["/r/strobe", "/l/strobe"]);
        let h = Home { config: "/c".into(), state: "/s".into() };
        let (a, b) = (h.about(Path::new("/x/My Game"), ".lock"), h.about(Path::new("/y/My Game"), ".lock"));
        assert!(a != b && a.to_string_lossy().starts_with("/s/projects/my-game-") && a.to_string_lossy().ends_with(".lock"), "{a:?}");
        // FNV-1a of the whole path. It must never change, or everybody's tabs are gone.
        assert_eq!((h.project(Path::new("/x/My Game")), h.project(Path::new("/y/My Game"))), ("/s/projects/my-game-346f4035.yaml".into(), "/s/projects/my-game-4e576bd2.yaml".into()));
    }

    #[test]
    fn names_have_parts() {
        assert_eq!(split("grids.\"Pixel 1.6\".size").unwrap(), ["grids", "Pixel 1.6", "size"]);
        assert_eq!(joined(&split("grids.\"Pixel 1.6\".size").unwrap()), "grids.\"Pixel 1.6\".size");
        for bad in ["", ".a", "a..b", "a.\"b", "a."] { assert!(split(bad).is_err(), "{bad}"); }
    }
}
