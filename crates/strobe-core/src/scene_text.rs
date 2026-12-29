//! Reads and writes the files of scenes and clips. To be read, YAML is made into JSON with every value on its old line,
//! so what `strobe-player` says about a mistake names the right one. Written, it always has the same form, and the
//! comments that people and agents put into it stay with what they are about.
use crate::yaml::{self, Beside, Met, Node};
use serde_json::{Map, Number, Value};
use std::collections::HashMap;
use strobe_player::format::color;
use strobe_player::{Scene, Shape, names};

/// Reads and checks a scene or a clip. The end of its path says whether it is YAML or JSON.
pub fn read(path: &str, text: &str) -> Result<Scene, String> {
    if names::is_yaml(path) { parsed(&yaml::ended(text)).map(|p| p.0) } else { Scene::parse(text) }
}

/// The same, and the comments in it.
pub fn open(path: &str, text: &str) -> Result<(Scene, Notes), String> {
    if !names::is_yaml(path) { return Ok((Scene::parse(text)?, Notes::default())) }
    let text = yaml::ended(text);
    let (scene, tree) = parsed(&text)?;
    let notes = Notes::found(&text, &tree, &scene);
    Ok((scene, notes))
}

fn parsed(text: &str) -> Result<(Scene, Node), String> {
    let said = |line: usize, says: &str| format!("Line {line}: {says}");
    // A colour without quotes hides the rest of its line, so what the reader finds wrong comes later.
    let tree = yaml::tree(text).map_err(|w| hidden(text).map_or_else(|| said(w.line, &w.says), |(line, says)| said(line, &says)))?;
    let json = yaml::json(text, &tree, &slip).map_err(|w| said(w.line, &w.says))?;
    Ok((Scene::parse(&json).map_err(|e| placed(&json, e))?, tree))
}

// ---- Writing ----

/// The whole file of a scene or a clip: JSON for a path that ends so, else YAML with a line for each shape and with
/// the comments where they belong.
pub fn write(path: &str, scene: &Scene, notes: &Notes) -> String {
    let json = scene.to_text();
    if !names::is_yaml(path) { return json }
    let mut out = String::with_capacity(json.len());
    let end = Step::Field(END.into());
    let mut all = Spot::default();
    for (i, n) in notes.0.iter().enumerate() { all.put(&n.path, n.own, (i, &n.text)); }
    line(&mut out, 0, false, "", all.own.clone(), vec![]);
    // The order, the rounding and what is left out are those of the JSON.
    if let Ok(Value::Object(o)) = serde_json::from_str(&json) { block(&mut out, &o, 0, false, Some(&all)); }
    line(&mut out, 0, false, "", all.sub.get(&end).map_or(vec![], |s| s.own.clone()), vec![]);
    out
}

/// Whether the text of a file says the same as a scene, whose numbers are rounded in the file.
pub(crate) fn says(path: &str, text: &str, scene: &Scene) -> Result<(), String> {
    let mut want = Scene::parse(&scene.to_text())?;
    let mut got = read(path, text)?;
    // 5.0 is written as 5.
    for s in [&mut want, &mut got] {
        s.settings.iter_mut().for_each(|s| even(&mut s.value));
        for k in s.layers.iter_mut().flat_map(|l| &mut l.keys) { evened(&mut k.shapes); }
    }
    if want == got { Ok(()) } else { Err("What was written does not say the same as the scene. This is a mistake in Strobe".into()) }
}

fn evened(shapes: &mut [Shape]) { for s in shapes { s.set.values_mut().for_each(even); evened(&mut s.inside); } }
fn even(v: &mut Value) {
    match v {
        Value::Number(n) => *v = yaml::plain(&digits(n)),
        Value::Array(a) => a.iter_mut().for_each(even),
        Value::Object(o) => o.values_mut().for_each(even),
        _ => {}
    }
}

/// A number without an end that says nothing, and without an exponent.
fn digits(n: &Number) -> String {
    match n.as_f64() { Some(0.0) => "0".into(), Some(f) if n.is_f64() => f.to_string(), _ => n.to_string() }
}

/// A value on one line. `chosen`: the names in it are somebody's own, so they may need quotes.
pub(crate) fn flow(v: &Value, chosen: bool, o: &mut String) {
    match v {
        Value::Number(n) => *o += &digits(n),
        Value::String(s) => *o += &yaml::word(s, true),
        Value::Array(a) => {
            o.push('[');
            for (i, v) in a.iter().enumerate() { if i > 0 { *o += ", "; } flow(v, chosen, o); }
            o.push(']');
        }
        Value::Object(m) => {
            o.push('{');
            for (i, (k, v)) in m.iter().enumerate() {
                if i > 0 { *o += ", "; }
                if chosen { *o += &yaml::name(k, true); } else { *o += k; }
                *o += ": ";
                flow(v, chosen || matches!(k.as_str(), "set" | "tie" | "value"), o);
            }
            o.push('}');
        }
        v => *o += &v.to_string(),
    }
}

/// Comments with their places in the file, to keep them in order.
type Said<'a> = Vec<(usize, &'a str)>;

/// A line `at` spaces in, with the comments before it and at its end. Without a body, only the comments.
fn line(o: &mut String, at: usize, dash: bool, body: &str, mut own: Said, mut end: Said) {
    let pad = " ".repeat(at);
    own.sort_unstable();
    end.sort_unstable();
    for (_, c) in own { *o += &pad; *o += c; o.push('\n'); }
    if body.is_empty() { return }
    *o += &pad;
    if dash { *o += "- "; }
    *o += body;
    for (_, c) in end { o.push(' '); *o += c; }
    o.push('\n');
}

/// The lists with a line for each. All others stand on the line of their name.
const ROWS: [&str; 9] = ["audio", "captions", "labels", "calls", "settings", "layers", "keys", "shapes", "inside"];

/// Whether something in a list is written over several lines: a layer, a key, or a shape that holds others.
fn tall(o: &Map<String, Value>) -> bool { ["keys", "shapes", "inside"].iter().any(|n| o.contains_key(*n)) }

/// A line for each name, `at` spaces in. With a dash, the first one stands beside it, two spaces further out.
fn block(o: &mut String, map: &Map<String, Value>, at: usize, dash: bool, spot: Option<&Spot>) {
    for (i, (name, v)) in map.iter().enumerate() {
        let sub = spot.and_then(|s| s.sub.get(&Step::Field(name.clone())));
        let beside = dash && i == 0;
        let (mut own, mut end) = if beside { spot.map_or_else(Default::default, |s| (s.own.clone(), s.end.clone())) } else { Default::default() };
        let mut body = format!("{name}:");
        let rows = v.as_array().filter(|a| !a.is_empty() && ROWS.contains(&name.as_str()));
        match rows {
            Some(_) => if let Some(s) = sub { own.extend(&s.own); end.extend(&s.end); },
            None => {
                if let Some(s) = sub { s.all(&mut own, &mut end); }
                body.push(' ');
                if let Value::String(s) = v { body += &yaml::word(s, false); } else { flow(v, matches!(name.as_str(), "set" | "tie"), &mut body); }
            }
        }
        line(o, if beside { at - 2 } else { at }, beside, &body, own, end);
        for (v, step) in rows.into_iter().flat_map(|a| a.iter().zip(steps(name, a))) {
            let spot = sub.and_then(|s| s.sub.get(&step));
            match v {
                Value::Object(m) if tall(m) => block(o, m, at + 4, true, spot),
                v => {
                    let (mut own, mut end, mut body) = (vec![], vec![], String::new());
                    if let Some(s) = spot { s.all(&mut own, &mut end); }
                    flow(v, false, &mut body);
                    line(o, at + 2, true, &body, own, end);
                }
            }
        }
    }
}

// ---- Comments ----

/// The comments of a file, each with what it belongs to.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Notes(Vec<Note>);

#[derive(Clone, Debug, PartialEq)]
struct Note { path: Vec<Step>, text: String,
    /// On a line of its own, before what it belongs to. Otherwise at the end of its line.
    own: bool }

/// A part of the way to something in a scene. It says what a thing is, not where it stands.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Step { Field(String), Layer(String), Key(u64), Shape(String),
    /// One in another list: its frame or its name, and how many like it come before.
    Row(String, usize) }

/// The name of what comes after everything. No field is called so.
const END: &str = "";

/// What each one in a list is called on the way.
fn steps(list: &str, all: &[Value]) -> Vec<Step> {
    let mut seen: HashMap<String, usize> = HashMap::new();
    let word = |v: &Value, name: &str| match &v[name] { Value::String(s) => s.clone(), v => v.to_string() };
    all.iter().map(|v| match list {
        "layers" => Step::Layer(word(v, "id")),
        "keys" => Step::Key(v["at"].as_u64().unwrap_or(0)),
        "shapes" | "inside" => Step::Shape(word(v, "id")),
        _ => {
            let is = word(v, if list == "settings" { "name" } else { "at" });
            let n = seen.entry(is.clone()).or_default();
            *n += 1;
            Step::Row(is, *n - 1)
        }
    }).collect()
}

impl Notes {
    /// The comments in the text of a YAML file. None in one that cannot be read.
    pub fn of(text: &str) -> Notes {
        let text = yaml::ended(text);
        parsed(&text).map_or_else(|_| Notes::default(), |(scene, tree)| Notes::found(&text, &tree, &scene))
    }

    fn found(text: &str, tree: &Node, scene: &Scene) -> Notes {
        let all = yaml::comments(text, tree);
        if all.is_empty() { return Notes::default() }
        let (file, written) = (yaml::value(tree, false), serde_json::from_str(&scene.to_text()).unwrap_or_default());
        let mut ways = Ways { file: &file, written: &written, lists: HashMap::new() };
        Notes(all.into_iter().map(|(place, text)| {
            let end = || vec![Step::Field(END.into())];
            let (path, own) = match place {
                Beside::Top => (vec![], true),
                Beside::End => (end(), true),
                Beside::Before(p) => ways.to(&p, true),
                Beside::After(p) => ways.to(&p, false),
            };
            Note { path, own, text }
        }).collect())
    }

    /// The comments for a scene after a change. What is gone takes its comments along. A key that was moved is known
    /// by its place among as many keys as before.
    pub fn follow(&self, was: &Scene, now: &Scene) -> Notes { Notes(self.0.iter().filter_map(|n| n.follow(was, now)).collect()) }

    /// These comments belong to `scene`, and somebody wrote others into the file, which now has `now`. Takes those, and
    /// keeps the ones of what is gone from the file.
    pub(crate) fn renew(&self, scene: &Scene, now: &Scene, others: &Notes) -> Notes {
        let gone = self.0.iter().filter(|n| n.follow(scene, now).is_none()).cloned();
        Notes(others.follow(now, scene).0.into_iter().chain(gone).collect())
    }
}

impl Note {
    fn follow(&self, was: &Scene, now: &Scene) -> Option<Note> {
        let mut path = self.path.clone();
        let (mut layers, mut shapes): (_, Option<&[Shape]>) = (None, None);
        for step in &mut path {
            match step {
                Step::Layer(id) => { let of = |s: &'_ Scene| s.layers.iter().position(|l| l.id == *id); layers = Some((&was.layers[of(was)?], &now.layers[of(now)?])); }
                Step::Key(at) => {
                    let (was, now) = layers?;
                    let i = was.keys.iter().position(|k| u64::from(k.at) == *at)?;
                    let key = if was.keys.len() == now.keys.len() { &now.keys[i] } else { now.keys.iter().find(|k| u64::from(k.at) == *at)? };
                    *at = key.at.into();
                    shapes = Some(&key.shapes);
                }
                Step::Shape(id) => shapes = Some(&shapes?.iter().find(|s| s.id == *id)?.inside),
                Step::Field(_) | Step::Row(..) => {}
            }
        }
        Some(Note { path, ..self.clone() })
    }
}

/// Finds what comments belong to, in a file and in what is written of it.
struct Ways<'a> { file: &'a Value, written: &'a Value,
    /// Each list of the file that was gone through, by its path: what its things are called, and what is written of each.
    lists: HashMap<Vec<Step>, Vec<(Step, Option<&'a Value>)>> }

impl Ways<'_> {
    /// The way to what a comment belongs to, and whether it stands before it. `path` leads there in the file.
    fn to(&mut self, path: &[String], own: bool) -> (Vec<Step>, bool) {
        let (mut file, mut written, mut out, mut names) = (self.file, Some(self.written), vec![], path.iter());
        while let Some(name) = names.next() {
            let Some(fields) = file.as_object() else { break };
            let holder = written.and_then(Value::as_object);
            if let Some(h) = holder.filter(|h| !h.contains_key(name) && (out.is_empty() || tall(h))) {
                // It says what is so anyway, so it is not written. Its comment goes before what comes next.
                let next = fields.keys().skip_while(|k| *k != name).find(|k| h.contains_key(*k));
                match next { Some(n) => out.push(Step::Field(n.clone())), None if out.is_empty() => out.push(Step::Field(END.into())), None => {} }
                return (out, true)
            }
            out.push(Step::Field(name.clone()));
            (file, written) = (&file[name], written.and_then(|w| w.get(name)));
            let Some(all) = file.as_array().filter(|_| ROWS.contains(&name.as_str())) else { break };
            let Some(i) = names.next().and_then(|i| i.parse::<usize>().ok()).filter(|i| *i < all.len()) else { break };
            if !self.lists.contains_key(&out) {
                // What stands in the file in another order was sorted.
                let w = written.and_then(Value::as_array).map_or(&[][..], Vec::as_slice);
                let of: HashMap<Step, &Value> = steps(name, w).into_iter().zip(w).collect();
                self.lists.insert(out.clone(), steps(name, all).into_iter().map(|s| { let w = of.get(&s).copied(); (s, w) }).collect());
            }
            let (step, w) = &self.lists[&out][i];
            (file, written) = (&all[i], *w);
            out.push(step.clone());
        }
        (out, own)
    }
}

/// The comments of one thing, and of what is in it.
#[derive(Default)]
struct Spot<'a> { own: Said<'a>, end: Said<'a>, sub: HashMap<Step, Spot<'a>> }

impl<'a> Spot<'a> {
    fn put(&mut self, path: &[Step], own: bool, says: (usize, &'a str)) {
        match path.split_first() {
            Some((first, rest)) => self.sub.entry(first.clone()).or_default().put(rest, own, says),
            None => if own { self.own.push(says) } else { self.end.push(says) },
        }
    }

    /// All of them, for what is written on one line.
    fn all(&self, own: &mut Said<'a>, end: &mut Said<'a>) {
        own.extend(&self.own);
        end.extend(&self.end);
        for s in self.sub.values() { s.all(own, end); }
    }
}

// ---- Mistakes ----

const LISTS: [&str; 4] = ["layers", "keys", "shapes", "inside"];
const TEXTS: [&str; 6] = ["id", "name", "text", "style", "says", "goto"];

/// The slips that get a sentence of their own.
fn slip(m: &Met) -> Option<String> {
    // These hold names that somebody chose.
    let own = matches!(m.around, "set" | "tie");
    match m.word? {
        "" if !own && LISTS.contains(&m.name) => Some(format!("{0} is empty. Write {0}: [].", m.name)),
        "" => colour(m.rest),
        w if !own && TEXTS.contains(&m.name) && matches!(yaml::plain(w), serde_json::Value::Number(_) | serde_json::Value::Bool(_)) => Some(format!("write \"{w}\" in quotes.")),
        _ => None,
    }
}

/// What to say when a colour without quotes stands here, which is a comment.
fn colour(rest: &str) -> Option<String> {
    let rest = rest.trim_start();
    let digits = rest.strip_prefix('#')?;
    let end = 1 + digits.find(|c: char| !c.is_alphanumeric()).unwrap_or(digits.len());
    color(&rest[..end]).map(|_| format!("a colour needs quotes: \"{}\".", &rest[..end]))
}

/// The first colour without quotes in a text that is not right YAML, with its line.
fn hidden(text: &str) -> Option<(usize, String)> {
    text.lines().enumerate().find_map(|(n, line)| {
        let (mut quote, mut before, mut chars) = (None, ' ', line.char_indices());
        while let Some((i, c)) = chars.next() {
            match quote {
                Some('"') if c == '\\' => { chars.next(); }
                Some(q) => if c == q { quote = None; },
                None if c == '#' && before.is_whitespace() => {
                    let name = line[..i].trim_end().strip_suffix(':')?;
                    return if LISTS.iter().any(|l| name.ends_with(l)) { None } else { colour(&line[i..]).map(|says| (n + 1, says)) }
                }
                None => if matches!(c, '"' | '\'') && (before.is_whitespace() || "[{,:".contains(before)) { quote = Some(c); },
            }
            before = c;
        }
        None
    })
}

/// The reader's message with the line of the YAML and without the column, which is not the one in the file. What is
/// missing is told at the end of a shape, and a person looks for it where the shape begins.
fn placed(json: &str, says: String) -> String {
    let find = || {
        let (what, place) = says.rsplit_once(" at line ")?;
        let (line, column) = place.split_once(" column ")?;
        let (line, column): (usize, usize) = (line.parse().ok()?, column.parse().ok()?);
        Some(format!("{what} at line {}", begun(json, line, column).unwrap_or(line)))
    };
    find().unwrap_or(says)
}

/// The line on which begins what a bracket at this place closes.
fn begun(json: &str, line: usize, column: usize) -> Option<usize> {
    let start = if line > 1 { json.match_indices('\n').nth(line - 2)?.0 + 1 } else { 0 };
    let end = start + column.checked_sub(1)?;
    if json.as_bytes().get(end) != Some(&b'}') { return None }
    let (mut now, mut open, mut quoted, mut bytes) = (1, vec![], false, json.as_bytes()[..end].iter());
    while let Some(b) = bytes.next() {
        match b {
            b'\\' if quoted => { bytes.next(); }
            b'"' => quoted = !quoted,
            b'\n' => now += 1,
            b'{' | b'[' if !quoted => open.push(now),
            b'}' | b']' if !quoted => { open.pop(); }
            _ => {}
        }
    }
    open.pop()
}
