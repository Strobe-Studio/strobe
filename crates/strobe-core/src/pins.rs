//! Notes that a person pins to a place: words in a document, frames, an area of the stage. Any agent reads and answers them.
//! Each is a file of its own, .strobe/notes/<id>.yaml, read and changed only here. The format is in docs/design/agents.md.
//! In code they are pins, because `Notes` are the comments of a YAML file.
use crate::check::Finding;
use crate::history::utc_fine;
use crate::project::{CHANGED, kind};
use crate::yaml::{self, Node, Wrong};
use crate::Project;
use serde::Serialize;
use serde_json::{Map, Value, json};
use std::collections::HashMap;
use std::hash::{BuildHasher, Hasher, RandomState};
use std::ops::Range;
use std::time::SystemTime;
use strobe_game::hint;

/// Where they lie.
pub const FOLDER: &str = ".strobe/notes";
const END: &str = ".yaml";
/// As many letters of the marked words as a place shows.
const MOST: usize = 200;

/// What a note is about.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum On {
    /// Words, with what stood before and after them, and the line they were in, from 1.
    Words { text: String, #[serde(skip_serializing_if = "String::is_empty")] before: String, #[serde(skip_serializing_if = "String::is_empty")] after: String, #[serde(skip_serializing_if = "Option::is_none")] line: Option<u32> },
    /// x, y, width and height, in the scene's own units.
    Area { frame: u32, area: [f64; 4] },
    Frames { frame: u32, #[serde(skip_serializing_if = "Option::is_none")] to: Option<u32>, #[serde(skip_serializing_if = "Option::is_none")] layer: Option<String> },
    Shot { shot: String },
    Cells { cells: [u32; 4] },
    /// The whole file. It is left out.
    File,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum State { Open, Answered, Done }
impl State {
    pub const ALL: [(&'static str, State); 3] = [("open", State::Open), ("answered", State::Answered), ("done", State::Done)];
    pub fn word(self) -> &'static str { match self { State::Open => "open", State::Answered => "answered", State::Done => "done" } }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Said { pub who: String, pub at: String, pub text: String }

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Note { pub id: String, pub path: String, pub on: On, pub state: State, pub says: Vec<Said> }

/// The one who marks things in the window.
pub const PERSON: &str = "you";
pub const AGENT: &str = "agent";

// ---- Reading ----

fn file(id: &str) -> String { format!("{FOLDER}/{id}{END}") }
fn wrong<T>(line: usize, says: impl Into<String>) -> Result<T, Wrong> { Err(Wrong { line, says: says.into() }) }

/// A section, and where it stands.
struct Part<'a> { text: &'a str, tree: &'a Node, way: Vec<String>, has: &'a Map<String, Value> }

impl<'a> Part<'a> {
    fn line(&self, more: &str) -> usize {
        let way: Vec<&str> = self.way.iter().map(String::as_str).chain([more]).collect();
        (1..=way.len()).rev().find_map(|n| yaml::line_in(self.text, self.tree, &way[..n])).unwrap_or(1)
    }
    fn wrong<T>(&self, name: &str, says: impl Into<String>) -> Result<T, Wrong> { wrong(self.line(name), says) }
    /// Only these names may stand here.
    fn only(&self, names: &[&str]) -> Result<(), Wrong> {
        match self.has.keys().find(|k| !names.contains(&k.as_str())) {
            Some(odd) => self.wrong(odd, format!("There is no \"{odd}\" here.{} There are {}.", hint(odd, names.iter().copied()), names.join(", "))),
            None => Ok(()),
        }
    }
    fn words(&self, name: &str) -> Result<Option<String>, Wrong> {
        match self.has.get(name) { None | Some(Value::Null) => Ok(None), Some(Value::String(s)) => Ok(Some(s.clone())), Some(_) => self.wrong(name, format!("{name} takes words.")) }
    }
    fn needs(&self, name: &str) -> Result<String, Wrong> {
        match self.words(name)? { Some(w) if !w.trim().is_empty() => Ok(w), _ => self.wrong(name, format!("{name} is missing here.")) }
    }
    fn number(&self, name: &str) -> Result<Option<u32>, Wrong> {
        match self.has.get(name) {
            None | Some(Value::Null) => Ok(None),
            Some(v) => match v.as_u64().and_then(|n| u32::try_from(n).ok()).filter(|n| *n > 0) { Some(n) => Ok(Some(n)), None => self.wrong(name, format!("{name} is {v}. It takes a whole number from 1.")) },
        }
    }
    fn four(&self, name: &str, takes: &str) -> Result<[f64; 4], Wrong> {
        let all: Vec<f64> = self.has[name].as_array().into_iter().flatten().filter_map(Value::as_f64).filter(|n| n.is_finite()).collect();
        let whole = self.has[name].as_array().is_some_and(|a| a.len() == all.len());
        match all.try_into() { Ok(four) if whole => Ok(four), _ => self.wrong(name, format!("{name} takes {takes}.")) }
    }
}

/// What a note is about, from its part of the file.
fn on(p: &Part) -> Result<On, Wrong> {
    let forms = ["text", "frame", "shot", "cells"];
    let given: Vec<&str> = forms.into_iter().filter(|f| p.has.contains_key(*f)).collect();
    match given[..] {
        ["text"] => {
            p.only(&["text", "before", "after", "line"])?;
            Ok(On::Words { text: p.needs("text")?, before: p.words("before")?.unwrap_or_default(), after: p.words("after")?.unwrap_or_default(), line: p.number("line")? })
        }
        ["frame"] => {
            let Some(frame) = p.number("frame")? else { return p.wrong("frame", "frame is missing here.") };
            if p.has.contains_key("area") {
                p.only(&["frame", "area"])?;
                let area = p.four("area", "four numbers: x, y, width and height")?;
                if area[2] <= 0.0 || area[3] <= 0.0 { return p.wrong("area", "The width and the height of an area have to be more than 0.") }
                return Ok(On::Area { frame, area })
            }
            p.only(&["frame", "to", "layer", "area"])?;
            let to = p.number("to")?;
            if to.is_some_and(|to| to < frame) { return p.wrong("to", "to comes before frame.") }
            Ok(On::Frames { frame, to, layer: p.words("layer")? })
        }
        ["shot"] => { p.only(&["shot"])?; Ok(On::Shot { shot: p.needs("shot")? }) }
        ["cells"] => {
            const TAKES: &str = "four whole numbers from 0";
            p.only(&["cells"])?;
            let four = p.four("cells", TAKES)?;
            if four.iter().any(|n| n.fract() != 0.0 || !(0.0..=f64::from(u32::MAX)).contains(n)) { return p.wrong("cells", format!("cells takes {TAKES}.")) }
            Ok(On::Cells { cells: four.map(|n| n as u32) })
        }
        [] => { p.only(&["text", "before", "after", "line", "frame", "to", "layer", "area", "shot", "cells"])?; p.wrong("", "on takes one of text, frame, shot or cells. For the whole file, leave on out.") }
        _ => p.wrong(given[1], format!("on takes one of {}, not both.", given.join(" and "))),
    }
}

/// What a note is about, from the same as JSON. Null is the whole file.
pub fn on_of(v: &Value) -> Result<On, String> {
    if v.is_null() { return Ok(On::File) }
    read("", &yaml::text(&json!({ "path": "-", "on": v, "says": [{ "who": "-", "text": "-" }] }))).map(|n| n.on).map_err(|w| w.says)
}

/// Reads and checks a note. Its id is the name of the file.
pub fn read(id: &str, text: &str) -> Result<Note, Wrong> {
    let text = yaml::ended(text);
    let tree = yaml::tree(&text)?;
    // What people say may be a number, and so may words that they mark.
    let value = yaml::value_where(&tree, &|way| matches!(way, ["path" | "state"] | ["on", "text" | "before" | "after" | "layer" | "shot"] | ["says", "who" | "at" | "text"]));
    let Value::Object(all) = &value else { return wrong(1, "A note is a section with path and says.") };
    let part = |way: &[&str], has| Part { text: &text, tree: &tree, way: way.iter().map(|w| w.to_string()).collect(), has };
    let top = part(&[], all);
    top.only(&["strobe", "path", "on", "state", "says"])?;
    if all.get("strobe").is_some_and(|v| *v != 1) { return top.wrong("strobe", "This note was made by a newer Strobe. strobe is 1 here.") }
    let path = top.needs("path")?;
    let on = match all.get("on") { None | Some(Value::Null) => On::File, Some(Value::Object(o)) => on(&part(&["on"], o))?, Some(_) => return top.wrong("on", "on is a section, such as { frame: 12 }.") };
    let state = match top.words("state")? {
        None => State::Open,
        Some(s) => match State::ALL.iter().find(|(w, _)| *w == s) { Some((_, state)) => *state, None => return top.wrong("state", format!("state is {s}. It takes open, answered or done.")) },
    };
    let Some(Value::Array(list)) = all.get("says") else { return top.wrong("says", "says is a list of who, at and text.") };
    if list.is_empty() { return top.wrong("says", "Nothing is said in this note.") }
    let says = list.iter().enumerate().map(|(i, v)| {
        let i = i.to_string();
        let Value::Object(o) = v else { return wrong(part(&["says"], all).line(&i), "Each of says has who, at and text.") };
        let p = part(&["says", &i], o);
        p.only(&["who", "at", "text"])?;
        Ok(Said { who: p.needs("who")?, at: p.words("at")?.unwrap_or_default(), text: p.needs("text")? })
    }).collect::<Result<_, _>>()?;
    Ok(Note { id: id.into(), path, on, state, says })
}

/// The text of a new note.
pub fn text(note: &Note) -> String {
    let mut v = json!({ "strobe": 1, "path": note.path, "on": note.on, "state": note.state, "says": note.says });
    if note.on == On::File && let Some(o) = v.as_object_mut() { o.shift_remove("on"); }
    whole(&mut v);
    yaml::text(&v)
}
/// 420 and not 420.0.
fn whole(v: &mut Value) {
    match v {
        Value::Number(n) => if let Some(f) = n.as_f64().filter(|f| n.is_f64() && f.fract() == 0.0 && f.abs() < 1e15) { *n = (f as i64).into(); },
        Value::Array(a) => a.iter_mut().for_each(whole),
        Value::Object(o) => o.values_mut().for_each(whole),
        _ => {}
    }
}

/// The files of all notes, by their ids.
fn ids(p: &Project) -> Vec<String> {
    let Ok(dir) = p.resolve(FOLDER) else { return vec![] };
    let mut out: Vec<String> = std::fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| e.file_name().to_str()?.strip_suffix(END).filter(|n| !n.is_empty() && !n.starts_with('.')).map(str::to_owned)).collect();
    out.sort_unstable();
    out
}

fn load(p: &Project, id: &str) -> Result<(Note, String, String), Finding> {
    let path = file(id);
    let (text, stamp) = p.read(&path).map_err(|says| Finding { path: path.clone(), line: None, says })?;
    let note = read(id, &text).map_err(|w| Finding { path, line: Some(w.line as u32), says: w.says })?;
    Ok((note, text, stamp))
}

/// All notes, the oldest first, and what is wrong with those that cannot be read.
pub fn all(p: &Project) -> (Vec<Note>, Vec<Finding>) {
    let (mut notes, mut wrong) = (vec![], vec![]);
    for id in ids(p) { match load(p, &id) { Ok((n, ..)) => notes.push(n), Err(f) => wrong.push(f) } }
    // Without the Z, a whole second comes before its parts.
    fn begun(n: &Note) -> (&str, &str) { (n.says[0].at.trim_end_matches('Z'), &n.id) }
    notes.sort_by(|a, b| begun(a).cmp(&begun(b)));
    (notes, wrong)
}

/// What changes whenever a note does, or a file that one is about.
pub fn trace(p: &Project) -> Vec<(String, String)> {
    let stamp = |path: &str| p.stamp(path).unwrap_or_default();
    let mut out: Vec<(String, String)> = ids(p).iter().map(|id| file(id)).map(|f| { let s = stamp(&f); (f, s) }).collect();
    let about: std::collections::BTreeSet<String> = all(p).0.into_iter().map(|n| n.path).collect();
    out.extend(about.into_iter().map(|f| { let s = stamp(&f); (f, s) }));
    out
}

/// Whether there is a note with this id, readable or not.
pub fn is(p: &Project, id: &str) -> bool { ids(p).iter().any(|i| i == id) }

pub fn get(p: &Project, id: &str) -> Result<Note, String> {
    if !is(p, id) { return Err(format!("There is no note {id}.{}", hint(id, ids(p).iter().map(String::as_str)))) }
    load(p, id).map(|n| n.0).map_err(|f| f.to_string())
}

// ---- Writing ----

/// Four letters and digits that no other note has.
fn new_id(p: &Project) -> String {
    const LETTERS: &[u8] = b"23456789abcdefghjkmnpqrstuvwxyz";
    let there = ids(p);
    loop {
        let mut n = RandomState::new().build_hasher().finish();
        let id: String = (0..4).map(|_| { let c = LETTERS[(n % LETTERS.len() as u64) as usize]; n /= LETTERS.len() as u64; c as char }).collect();
        // One of digits alone would be taken for a number.
        if id.contains(|c: char| c.is_ascii_alphabetic()) && !there.contains(&id) { return id }
    }
}

fn said(who: &str, text: &str) -> Result<Said, String> {
    let text = text.replace("\r\n", "\n");
    if text.trim().is_empty() { return Err("A note needs a few words.".into()) }
    let who = if who.trim().is_empty() { AGENT } else { who.trim() };
    Ok(Said { who: who.into(), at: utc_fine(SystemTime::now()), text: text.trim().into() })
}

/// Pins a note to a place. Gives its id.
pub fn add(p: &Project, path: &str, on: On, who: &str, text: &str) -> Result<String, String> {
    p.info(path)?;
    let note = Note { id: new_id(p), path: path.into(), on, state: State::Open, says: vec![said(who, text)?] };
    let new = self::text(&note);
    // Nothing is written that could not be read again.
    match read(&note.id, &new) { Ok(n) if n == note => {} Ok(_) => return Err("This note cannot be written. Try other words.".into()), Err(w) => return Err(w.says) }
    p.add(&file(&note.id), &new)?;
    Ok(note.id)
}

/// Changes a note in its file, whose comments stay. When somebody writes it meanwhile, it is done again on what is there then.
fn change(p: &Project, id: &str, what: impl Fn(&Note) -> Vec<yaml::Change>) -> Result<bool, String> {
    get(p, id)?;
    for _ in 0..5 {
        let (note, text, stamp) = load(p, id).map_err(|f| f.to_string())?;
        let new = yaml::set_all(&text, &what(&note)).map_err(|w| format!("{}:{w}", file(id)))?;
        if new == text { return Ok(false) }
        read(id, &new).map_err(|w| w.says)?;
        match p.write(&file(id), &new, Some(&stamp)) { Err(e) if e == CHANGED => {} done => return done.map(|_| true) }
    }
    Err(format!("The note {id} is being changed by someone else right now. Try again in a moment."))
}

fn way(names: &[&str]) -> Vec<String> { names.iter().map(|n| n.to_string()).collect() }

/// Adds what somebody says, and sets how the note stands then.
pub fn say(p: &Project, id: &str, who: &str, text: &str, state: State) -> Result<(), String> {
    let new = json!(said(who, text)?);
    change(p, id, |n| vec![(way(&["state"]), Some(state.word().into())), (way(&["says", &n.says.len().to_string()]), Some(new.clone()))]).map(|_| ())
}

pub fn set(p: &Project, id: &str, state: State) -> Result<(), String> { change(p, id, |_| vec![(way(&["state"]), Some(state.word().into()))]).map(|_| ()) }

/// The file of a note, for whoever keeps the versions before.
pub fn file_of(id: &str) -> String { file(id) }

// ---- Frames that were put in or taken out ----

/// Frames that were put in before the frame `at`, or taken out from it on when `by` is less than 0, on one layer.
#[derive(Clone, Debug, PartialEq)]
pub struct Shift { pub layer: String, pub at: u32, pub by: i64 }

impl Shift {
    pub fn back(&self) -> Shift { Shift { by: -self.by, ..self.clone() } }
    /// Where a frame is after it. One that was taken out is at the last one before.
    pub fn moves(&self, frame: u32) -> u32 {
        let (n, at) = (i64::from(frame), i64::from(self.at));
        let to = if n < at { n } else if self.by < 0 && n < at - self.by { at - 1 } else { n + self.by };
        to.clamp(1, i64::from(u32::MAX)) as u32
    }
}

/// Moves the notes on the frames of a scene along. Those on another layer stay. Gives the files that were written.
pub fn follow(p: &Project, path: &str, shifts: &[Shift]) -> Vec<String> {
    let moved = |on: &On| -> Option<(u32, Option<u32>)> {
        let (frame, to, layer) = match on { On::Frames { frame, to, layer } => (*frame, *to, layer.as_deref()), On::Area { frame, .. } => (*frame, None, None), _ => return None };
        Some(shifts.iter().filter(|s| layer.is_none_or(|l| l == s.layer)).fold((frame, to), |(f, t), s| (s.moves(f), t.map(|t| s.moves(t)))))
    };
    all(p).0.into_iter().filter(|n| n.path == path).filter(|n| change(p, &n.id, |n| {
        let Some((frame, to)) = moved(&n.on) else { return vec![] };
        [(way(&["on", "frame"]), Some(frame.into()))].into_iter().chain(to.map(|to| (way(&["on", "to"]), Some(to.into())))).collect()
    }).unwrap_or(false)).map(|n| file(&n.id)).collect()
}

// ---- Finding the words again ----

/// These words of a document, with a little of their own line around them, to find them by later.
pub fn words_at(doc: &str, at: Range<usize>) -> On {
    const AROUND: usize = 24;
    let line = doc.as_bytes()[..at.start].iter().filter(|b| **b == b'\n').count() as u32 + 1;
    let before = doc[..at.start].rsplit('\n').next().unwrap_or_default();
    let after = doc[at.end..].split(['\r', '\n']).next().unwrap_or_default();
    let before = before.char_indices().rev().take(AROUND).last().map_or("", |(i, _)| &before[i..]);
    On::Words { text: doc[at].replace("\r\n", "\n"), before: before.into(), after: after.chars().take(AROUND).collect(), line: Some(line) }
}

/// Where the marked words of a note are in a document now, in bytes. None: they are gone, or it is about something else.
pub fn find(doc: &str, on: &On) -> Option<Range<usize>> {
    let On::Words { text, before, after, line } = on else { return None };
    if !doc.contains("\r\n") { return found(doc, text, before, after, *line) }
    // In the window and in the note a line ends with one character.
    let plain = doc.replace("\r\n", "\n");
    let at = found(&plain, text, before, after, *line)?;
    let mut ends = vec![];
    for (i, _) in doc.match_indices("\r\n") { ends.push(i - ends.len()); }
    let back = |i: usize| i + ends.partition_point(|e| *e < i);
    Some(back(at.start)..back(at.end))
}

fn found(doc: &str, text: &str, before: &str, after: &str, line: Option<u32>) -> Option<Range<usize>> {
    if text.trim().is_empty() { return None }
    let far = |at: usize| line.map_or(0, |l| (doc.as_bytes()[..at].iter().filter(|b| **b == b'\n').count() as i64 + 1 - i64::from(l)).abs());
    let nearest = |what: &str| doc.match_indices(what).map(|m| m.0).min_by_key(|at| if line.is_some() { far(*at) } else { 0 });
    if let Some(at) = nearest(&format!("{before}{text}{after}")) { return Some(at + before.len()..at + before.len() + text.len()) }
    if let Some(at) = nearest(text) { return Some(at..at + text.len()) }
    // The stretch of one paragraph that has the most of the words.
    let wanted = words(text, 0);
    let long = (wanted.len() * 3 / 2 + 2).min(600);
    let mut times: HashMap<&str, usize> = HashMap::new();
    for (_, w) in &wanted { *times.entry(w).or_default() += 1; }
    // How many words it has, how short it is and how near.
    let mut best: Option<((usize, i64, i64), Range<usize>)> = None;
    for part in paragraphs(doc) {
        let there = words(&doc[part.clone()], part.start);
        for i in (0..there.len()).filter(|i| times.contains_key(there[*i].1.as_str())) {
            let (mut left, mut has, mut last) = (times.clone(), 0, i);
            for (j, (_, w)) in there.iter().enumerate().skip(i).take(long) {
                if let Some(n) = left.get_mut(w.as_str()).filter(|n| **n > 0) { *n -= 1; has += 1; last = j; }
            }
            if has * 10 < wanted.len() * 6 { continue }
            let at = there[i].0.start..there[last].0.end;
            let good = (has, -((last - i) as i64), -far(at.start));
            if best.as_ref().is_none_or(|b| good > b.0) { best = Some((good, at)); }
        }
    }
    best.map(|b| b.1)
}

/// The words of a text in small letters, and where they are.
fn words(text: &str, from: usize) -> Vec<(Range<usize>, String)> {
    let mut out = vec![];
    let mut start = None;
    for (i, c) in text.char_indices().chain([(text.len(), ' ')]) {
        match (c.is_alphanumeric(), start) {
            (true, None) => start = Some(i),
            (false, Some(s)) => { out.push((from + s..from + i, text[s..i].to_lowercase())); start = None; }
            _ => {}
        }
    }
    out
}

/// What stands between empty lines.
fn paragraphs(doc: &str) -> Vec<Range<usize>> {
    let (mut out, mut at): (Vec<Range<usize>>, usize) = (vec![], 0);
    let mut open = false;
    for l in doc.split_inclusive('\n') {
        let end = at + l.len();
        if l.trim().is_empty() { open = false; } else if open && let Some(p) = out.last_mut() { p.end = end; } else { out.push(at..end); open = true; }
        at = end;
    }
    out
}

// ---- The place in words ----

/// Where a note is now.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Place {
    /// As Copy for AI says it, without the project's path.
    pub says: String,
    /// The file is not there any more, or what was marked in it.
    pub gone: bool,
    /// The lines of the words, the first and the last.
    pub lines: Option<(u32, u32)>,
    /// The paragraph around them.
    pub paragraph: Option<String> }

pub fn place(p: &Project, note: &Note) -> Place {
    let path = &note.path;
    let at = |says: String, gone| Place { says, gone, lines: None, paragraph: None };
    if p.info(path).is_err() { return at(format!("{path} (the file is gone)"), true) }
    let scene = || matches!(kind(path), "scene" | "clip").then(|| p.scene(path).ok()).flatten().map(|s| s.0);
    let short = |n: f64| (n * 10.0).round() / 10.0;
    match &note.on {
        On::File => at(path.clone(), false),
        On::Shot { shot } => at(format!("{path}, shot {shot}"), false),
        On::Cells { cells: [a, b, c, d] } => at(format!("{path}, cells {a}, {b}, {c}, {d}"), false),
        On::Area { frame, area: [x, y, w, h] } => {
            let gone = scene().is_some_and(|s| *frame > s.length);
            at(format!("{path}, frame {frame}, area {}, {}, {}, {}{}", short(*x), short(*y), short(*w), short(*h), if gone { " (the frame is gone)" } else { "" }), gone)
        }
        On::Frames { frame, to, layer } => {
            let scene = scene();
            let gone = scene.as_ref().is_some_and(|s| *frame > s.length);
            let frames = match to { Some(to) if to > frame => format!("frames {frame} to {to}"), _ => format!("frame {frame}") };
            let layer = layer.as_ref().map_or(String::new(), |id| format!(", layer {}", scene.as_ref().and_then(|s| s.layers.iter().find(|l| l.id == *id)).map_or(id, |l| &l.name)));
            at(format!("{path}, {frames}{layer}{}", if gone { " (gone)" } else { "" }), gone)
        }
        On::Words { text, .. } => {
            let one = |s: &str| {
                let all: Vec<char> = s.split_whitespace().collect::<Vec<_>>().join(" ").chars().collect();
                all.iter().take(MOST).collect::<String>() + if all.len() > MOST { "…" } else { "" }
            };
            let doc = p.read(path).map(|d| d.0).unwrap_or_default();
            let Some(r) = find(&doc, &note.on) else { return at(format!("{path}: \"{}\" (the words are gone)", one(text)), true) };
            let line = |at: usize| doc.as_bytes()[..at].iter().filter(|b| **b == b'\n').count() as u32 + 1;
            // Whole lines are often marked to the start of the next one.
            let body = doc[r.clone()].trim_end();
            let (from, to) = (line(r.start), line(r.start + body.len()));
            let paragraph = paragraphs(&doc).into_iter().filter(|p| p.start < r.end && r.start < p.end).reduce(|a, b| a.start..b.end).map(|p| doc[p].trim_end().to_owned());
            Place { says: format!("{path}, {}: \"{}\"", if from == to { format!("line {from}") } else { format!("lines {from} to {to}") }, one(body)), gone: false, lines: Some((from, to)), paragraph }
        }
    }
}
