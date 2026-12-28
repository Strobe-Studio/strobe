//! Every setting, in one list, and the short YAML files they lie in: yours in the config folder, the project's in its
//! own. How the files behave is in docs/design/settings.md. A new setting is one entry in SETTINGS and nothing else.
use crate::check::Finding;
use crate::project::{CHANGED, FILE, Project, folder_name, own_file, put_file, slug, stamp_of};
use crate::yaml;
use serde::Serialize;
use serde_json::{Map, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use strobe_game::hint;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum File { Preferences, Grids, Layouts, Shortcuts, Agents, Models, Keys, Project }

/// Whose a setting is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place { Mine, Project, Both }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind { YesNo, Number { min: f64, max: f64, whole: bool }, Words, Color { none: bool }, Choice(&'static [&'static str]),
    /// A share of the whole, or none.
    Part { min: f64, max: f64 },
    /// Two whole numbers.
    Size { min: f64, max: f64 } }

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
    /// The part of the Preferences page: General, Look, Stage and grids, Layouts, Shortcuts, Agents, Models or Export.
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

/// The project's name. Its default is the folder's name, so the list cannot hold it.
const NAME: &str = "name";
/// What stands in a project's file without being a setting: that it is one.
const MARK: &str = "strobe";

/// A file is taken when it looked the same twice, this far apart: some programs empty a file before they fill it.
const APART: Duration = Duration::from_millis(100);

impl File {
    pub const ALL: [File; 8] = [File::Preferences, File::Grids, File::Layouts, File::Shortcuts, File::Agents, File::Models, File::Keys, File::Project];

    pub fn name(self) -> &'static str {
        match self { File::Preferences => "preferences.yaml", File::Grids => "grids.yaml", File::Layouts => "layouts.yaml", File::Shortcuts => "shortcuts.yaml", File::Agents => "agents.yaml", File::Models => "models.yaml", File::Keys => "keys.yaml", File::Project => FILE }
    }

    /// The word for it in names of settings and in the command: preferences, grids, project.
    pub fn word(self) -> &'static str { if self == File::Project { "project" } else { self.name().trim_end_matches(".yaml") } }

    /// Yours that a setting lies in, by the first part of its name, and the path in there.
    fn of(name: &[String]) -> (File, &[String]) {
        match File::ALL[1..7].iter().find(|f| name.first().is_some_and(|n| n == f.word())) { Some(f) => (*f, &name[1..]), None => (File::Preferences, name) }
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
        }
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
            _ => return None,
        };
        Some((v, true))
    }
}

impl Setting {
    /// The default as a value, for a name without one of its own in NAMED.
    pub fn usual(&self) -> Value { yaml::read(self.default).unwrap_or(Value::Null) }
    fn parts(&self) -> Vec<String> { self.name.split('.').map(str::to_owned).collect() }
    /// Whether this is the setting for a name, or, when the name is shorter, whether it is a section around it.
    fn fits(&self, name: &[String]) -> bool { self.name.split('.').zip(name).all(|(a, b)| a == "*" || a == b) }
    fn is(&self, name: &[String]) -> bool { self.name.split('.').count() == name.len() && self.fits(name) }
}

/// The parts of a name: grids."Pixel 16".size has three.
fn split(name: &str) -> Result<Vec<String>, String> {
    let (mut out, mut part, mut quotes) = (vec![], String::new(), false);
    for c in name.chars() { match c { '"' => quotes = !quotes, '.' if !quotes => out.push(std::mem::take(&mut part)), c => part.push(c) } }
    out.push(part);
    if quotes || out.iter().any(String::is_empty) { return Err(format!("{name} is no name of a setting. One looks like drawing.width, or grids.\"Pixel 16\".size.")) }
    Ok(out)
}

fn joined(parts: &[String]) -> String { parts.iter().map(|p| if p.contains(['.', ' ']) { format!("\"{p}\"") } else { p.clone() }).collect::<Vec<_>>().join(".") }

/// What comes with Strobe under a name of this setting, and those names.
fn named(s: &Setting) -> impl Iterator<Item = (Vec<String>, &'static str)> { NAMED.iter().map(|(n, v)| (n.split('.').map(str::to_owned).collect::<Vec<_>>(), *v)).filter(|(n, _)| s.is(n)) }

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

/// Where a value comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum From { Default, Mine, Project }

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Got { pub name: String, pub value: Value, pub from: From, pub file: Option<PathBuf>, pub line: Option<usize>,
    /// Whether it is another value than the default.
    pub changed: bool }

/// A file as it was last taken.
struct Held { file: File, path: PathBuf, stamp: String,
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
    fn within<'a>(&self, name: &'a [String]) -> &'a [String] { if matches!(self.file, File::Project | File::Preferences) { name } else { File::of(name).1 } }
    fn find(&self, name: &[String]) -> Option<&Value> { self.within(name).iter().try_fold(&self.value, |v, n| v.as_object()?.get(n)) }
    fn line(&self, name: &[String]) -> Option<usize> { yaml::line(&self.text, &self.within(name).iter().map(String::as_str).collect::<Vec<_>>()) }

    /// Everything that is wrong in it.
    fn wrong(&self, list: &[Setting]) -> Vec<Finding> {
        if let Some((line, says)) = &self.broken { return vec![Finding { path: self.called(), line: line.map(|n| n as u32), says: format!("{says} Until this is mended, what was read before counts.") }] }
        let mut out = vec![];
        let at = if matches!(self.file, File::Project | File::Preferences) { vec![] } else { vec![self.file.word().to_owned()] };
        if let Value::Object(o) = &self.value { self.walk(list, o, &at, &mut out); }
        out
    }

    fn walk(&self, list: &[Setting], section: &Map<String, Value>, around: &[String], out: &mut Vec<Finding>) {
        for (n, v) in section {
            let name = [around, &[n.clone()]].concat();
            let mut say = |says: String| out.push(Finding { path: self.called(), line: self.line(&name).map(|n| n as u32), says });
            let (shown, home) = (joined(&name), File::of(&name).0);
            let of: Vec<&Setting> = list.iter().filter(|s| s.name.split('.').count() >= name.len() && s.fits(&name)).collect();
            if self.file == File::Project && around.is_empty() && n == MARK { continue }
            if self.file == File::Preferences && home != File::Preferences { say(format!("{shown} does nothing here. It belongs in {}.", home.name())); continue }
            if let Some(s) = of.iter().find(|s| s.is(&name)) {
                match (s.place, self.file) {
                    (Place::Mine, File::Project) => { say(format!("{shown} does nothing here. It is each person's own, and belongs in {}.", home.name())); continue }
                    (Place::Project, f) if f != File::Project => { say(format!("{shown} does nothing here. It is the project's, and belongs in {FILE}.")); continue }
                    _ => {}
                }
                match s.kind.read(v) {
                    Some((_, true)) => {}
                    Some((v, false)) => say(format!("{shown} takes true or false. Write {v}.")),
                    None if v.is_null() => say(format!("{shown} is empty. It takes {}.{}", s.kind.takes(), if matches!(s.kind, Kind::Color { .. }) { " Without quotes, # begins a comment." } else { "" })),
                    None => say(format!("{shown} is {v}. It takes {}.", s.kind.takes())),
                }
            } else if !of.is_empty() {
                match v {
                    Value::Object(o) => self.walk(list, o, &name, out),
                    Value::Null => {}
                    v => say(format!("{shown} is {v}, but it is a section. {} stands in it.", of[0].name)),
                }
            } else {
                say(format!("{shown} is not a setting.{}", nearest(list, &name)));
            }
        }
    }
}

/// The nearest name there is, as a question.
fn nearest(list: &[Setting], name: &[String]) -> String {
    let known: Vec<String> = list.iter().map(|s| { let p = s.parts(); joined(&p[..name.len().min(p.len())]) }).collect();
    hint(&joined(name), known.iter().map(String::as_str))
}

/// What is wrong with the project's own settings.
pub(crate) fn in_project(project: &Project) -> Vec<Finding> {
    let mut out = Held::open(File::Project, own_file(project.root())).wrong(SETTINGS);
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
        if let Some(s) = self.list.iter().find(|s| s.is(&parts)) { return Ok(s) }
        let inside: Vec<&str> = self.list.iter().filter(|s| s.name.split('.').count() > parts.len() && s.fits(&parts)).map(|s| s.name).collect();
        if !inside.is_empty() { return Err(format!("{name} is a section. In it are {}.", inside.join(", "))) }
        let near = nearest(self.list, &parts);
        Err(format!("There is no setting {name}.{}", if near.is_empty() { " strobe settings list shows them all." } else { &near }))
    }

    pub fn get(&self, name: &str) -> Result<Got, String> { Ok(self.find(self.setting(name)?, &split(name)?)) }

    /// Every setting. Those with a free name are there once for each name that is written or comes with Strobe.
    pub fn all(&self) -> Vec<Got> { self.names().into_iter().map(|(s, n)| self.find(s, &n)).collect() }

    fn held(&self, file: File) -> Option<&Held> { self.files.iter().find(|h| h.file == file) }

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
            _ => named(s).find(|(n, _)| n == name).and_then(|(_, v)| yaml::read(v).ok()).unwrap_or_else(|| s.usual()),
        }
    }

    fn find(&self, s: &Setting, name: &[String]) -> Got {
        let usual = self.unwritten(s, name);
        for (from, h) in self.sources(s, name) {
            let Some((value, _)) = h.find(name).and_then(|v| s.kind.read(v)).filter(|(v, _)| !v.as_str().is_some_and(blank)) else { continue };
            return Got { name: joined(name), changed: !same(&value, &usual), value, from, file: Some(h.path.clone()), line: h.line(name) }
        }
        Got { name: joined(name), value: usual, from: From::Default, file: None, line: None, changed: false }
    }

    fn names(&self) -> Vec<(&'static Setting, Vec<String>)> {
        let mut out = vec![];
        for s in self.list {
            let parts = s.parts();
            let mut names: Vec<Vec<String>> = vec![vec![]];
            for (i, p) in parts.iter().enumerate() {
                names = names.into_iter().flat_map(|n| {
                    let next: Vec<String> = if p != "*" { vec![p.clone()] } else {
                        // Those that come with Strobe are first, and there without a file.
                        let ours: Vec<String> = NAMED.iter().map(|(name, _)| name.split('.').map(str::to_owned).collect::<Vec<_>>()).filter(|name| name.len() == parts.len() && name[..i] == n[..] && s.name.split('.').take(i).eq(name[..i].iter())).map(|name| name[i].clone()).collect();
                        let written = self.sources(s, &parts).filter_map(|(_, h)| Some(h.find(&n)?.as_object()?.keys().cloned().collect::<Vec<_>>())).flatten();
                        let mut all: Vec<String> = ours.iter().cloned().chain(written).collect();
                        let mut seen = std::collections::HashSet::new();
                        // Only a section can have more in it.
                        all.retain(|k| seen.insert(k.clone()) && (ours.contains(k) || i + 1 == parts.len() || self.sources(s, &parts).any(|(_, h)| h.find(&[n.as_slice(), &[k.clone()]].concat()).is_some_and(Value::is_object))));
                        all
                    };
                    next.into_iter().map(move |k| [n.as_slice(), &[k]].concat()).collect::<Vec<_>>()
                }).collect();
            }
            out.extend(names.into_iter().map(|n| (s, n)));
        }
        out
    }

    /// Writes a value into your file, or the project's. None takes it out, so that what is below counts again.
    pub fn set(&mut self, name: &str, value: Option<Value>, place: Place) -> Result<(), String> {
        let (s, parts) = (self.setting(name)?, split(name)?);
        let here = place == Place::Project;
        if here && s.place == Place::Mine { return Err(format!("{name} is each person's own, so a project cannot set it.")) }
        if !here && s.place == Place::Project { return Err(format!("{name} is the project's, so it can only be set there.")) }
        let value = match value { None => None, Some(v) => Some(s.kind.read(&v).ok_or_else(|| format!("{name} takes {}, not {v}.", s.kind.takes()))?.0) };
        let file = if here { File::Project } else { File::of(&parts).0 };
        let i = self.files.iter().position(|h| h.file == file).ok_or("There is no project here.")?;
        let held = &mut self.files[i];
        let lock = match &self.project { Some(p) if here => self.home.about(p, ".lock"), _ => self.home.config.join(".lock") };
        if here && held.json() { return Err(format!("{} could not be changed over to {FILE}, so nothing can be set here. Look at what strobe check says, and whether this folder may be written to.", held.called())) }
        if here && stamp_of(&held.path).is_empty() { return Err(format!("This project has no {FILE} yet.")) }
        // Nothing to take out, and no folder to make for it.
        if value.is_none() && stamp_of(&held.path).is_empty() { return Ok(()) }
        let path: Vec<&str> = held.within(&parts).iter().map(String::as_str).collect();
        let told = |line: Option<usize>, says: String| format!("{}{}: {says}", file.name(), line.map_or(String::new(), |n| format!(":{n}")));
        change(&held.path, file, &lock, |text| {
            understood(text, false).map_err(|(line, says)| told(line, format!("{says} Mend this first. Nothing was changed.")))?;
            yaml::set(text, &path, value.as_ref()).map_err(|w| told(Some(w.line), w.says))
        })?;
        // Ours is whole. If somebody wrote after us, the next look finds it.
        let stamp = stamp_of(&held.path);
        held.take(stamp);
        Ok(())
    }

    /// Every mistake in the files, with its line.
    pub fn wrong(&self) -> Vec<Finding> { self.files.iter().flat_map(|h| h.wrong(self.list)).collect() }

    /// A whole file with every default, each with what it is and what it takes.
    pub fn explained(&self, file: File) -> String {
        let of: Vec<(&Setting, Vec<String>)> = self.list.iter().filter_map(|s| {
            let parts: Vec<String> = s.parts().into_iter().map(|p| if p == "*" { "my-own".into() } else { p }).collect();
            let (home, path) = if file == File::Project { (if s.place == Place::Mine { File::Preferences } else { file }, &parts[..]) } else { File::of(&parts) };
            (home == file && (file == File::Project || s.place != Place::Project)).then(|| (s, path.to_vec()))
        }).collect();
        if of.is_empty() && file != File::Project { return format!("# {}: Strobe has no settings for this file yet.\n", file.name()) }
        let mut out = format!("# {}: every setting that can stand here, with its default. Keep only the lines you change.\n", file.name());
        if file == File::Project { out += "strobe: 1\n"; }
        section(&of.iter().map(|(s, p)| (*s, &p[..])).collect::<Vec<_>>(), 0, &mut out);
        out
    }
}

/// Writes settings with their sections, `deep` levels in.
fn section(of: &[(&Setting, &[String])], deep: usize, out: &mut String) {
    let pad = "  ".repeat(deep);
    let mut done: Vec<&str> = vec![];
    for (s, path) in of {
        let name = path[0].as_str();
        if done.contains(&name) { continue }
        done.push(name);
        if path.len() == 1 { *out += &format!("{pad}# {} It takes {}.\n{pad}{name}: {}\n", s.about, s.kind.takes(), s.default); continue }
        if deep == 0 { out.push('\n'); }
        *out += &format!("{pad}{name}:\n");
        section(&of.iter().filter(|(_, p)| p.len() > 1 && p[0] == name).map(|(s, p)| (*s, &p[1..])).collect::<Vec<_>>(), deep + 1, out);
    }
}

/// Changes a file while nobody else with Strobe does. An editor that knows no lock is seen by the stamp: then it begins again.
fn change(path: &Path, file: File, lock: &Path, new: impl Fn(&str) -> Result<String, String>) -> Result<(), String> {
    let why = |e: std::io::Error| format!("{} could not be saved: {e}", file.name());
    if let Some(dir) = lock.parent() { fs::create_dir_all(dir).map_err(why)?; }
    let lock = fs::OpenOptions::new().write(true).create(true).truncate(false).open(lock).map_err(why)?;
    // Some network drives have no locks. The stamp still helps there.
    let _ = lock.lock();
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
