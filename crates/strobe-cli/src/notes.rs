//! strobe notes: what the person wants different and where, and the answers. What a note is stands in pins.rs of strobe-core.
use crate::tools::{Answer, Place, Wrong, beside, listed, quoted, scene, there};
use crate::{history::when, render, window};
use serde_json::{Value, json};
use strobe_core::Project;
use strobe_core::pins::{self, AGENT, Note, On, PERSON, State};
use strobe_core::project::kind;
use strobe_core::summary::thousands;
use strobe_game::hint;
use strobe_player::format::Layer;

pub const WAYS: [&str; 5] = ["list", "show", "answer", "add", "done"];
pub const STATES: [&str; 4] = ["open", "answered", "done", "all"];
/// The yellow of the marks in the window.
const YELLOW: &str = "#ffcf3f";

pub const MORE: &str = "strobe notes                         the open ones: id, place and words
strobe notes <path>                  only those on this file; --state answered, done or all shows others
strobe notes show <id>               all that was said, and the words with their paragraph, or a picture of the frames
strobe notes answer <id> <text>      what you did, in one or two sentences. - or --text-file for a long one
strobe notes add <path> <text>       a new one, on the whole file or with --words, --frame, --area, --shot or --cells
strobe notes add <id> <text>         goes on with one, and opens it again
strobe notes done <id>               normally the person does this
A note is a wish of the person. Do it when you are asked to, answer it, and leave done to the person.";

/// The words after "strobe notes", as the names of fields.
pub fn args(first: Option<&str>) -> &'static [&'static str] {
    match first { Some("show" | "done") => &["do", "id"], Some("answer") => &["do", "id", "text"], Some("add") => &["do", "path", "text"], Some("list") => &["do", "path"], _ => &["path"] }
}

pub fn run(place: &Place, input: &Value) -> Result<Answer, Wrong> {
    let way = input["do"].as_str().unwrap_or("list");
    let takes: &[&str] = match way {
        "list" => &["path", "state", "all"],
        "answer" => &["id", "text", "as"],
        "add" => &["path", "text", "as", "words", "line", "frame", "to", "layer", "area", "shot", "cells"],
        _ => &["id"],
    };
    if let Some(odd) = input.as_object().and_then(|o| o.keys().find(|k| *k != "do" && !takes.contains(&k.as_str()))) {
        return Err(Wrong::written(format!("notes {way} does not take {odd}."), format!("It takes {}.", listed(takes))))
    }
    let p = place.project()?;
    let word = |name: &str| input[name].as_str().filter(|w| !w.trim().is_empty()).ok_or_else(|| Wrong::new("missing-field", format!("notes {way} needs {}.", match name { "id" => "the id of a note", "path" => "a file", _ => "a text" }), Some(if name == "id" { "See: strobe notes" } else { "See: strobe help notes" }.into())));
    match way {
        "list" => list(p, input, 20),
        "show" => show(p, &one(p, word("id")?)?),
        "answer" => {
            let (note, text) = (one(p, word("id")?)?, word("text")?);
            pins::say(p, &note.id, input["as"].as_str().unwrap_or(AGENT), text, State::Answered)?;
            window::look(p);
            Ok(Answer::new(format!("Answered {}. The person sees it beside the place.", note.id), json!({ "id": note.id, "state": "answered" })))
        }
        "done" => {
            let note = one(p, word("id")?)?;
            pins::set(p, &note.id, State::Done)?;
            window::look(p);
            Ok(Answer::new("Set to done. Normally the person does this.", json!({ "id": note.id, "state": "done" })))
        }
        _ => add(p, input, word("path")?, word("text")?),
    }
}

/// The note with this id. If there is none: the nearest.
fn one(p: &Project, id: &str) -> Result<Note, Wrong> {
    let id = id.trim();
    if pins::is(p, id) { return Ok(pins::get(p, id)?) }
    let (all, _) = pins::all(p);
    Err(Wrong::new("unknown-note", format!("There is no note {id}.{}", hint(id, all.iter().map(|n| n.id.as_str()))), Some("See: strobe notes --state all".into())))
}

fn data(p: &Project, n: &Note) -> (pins::Place, Value) {
    let at = pins::place(p, n);
    let mut v = json!(n);
    (v["place"], v["gone"], v["lines"]) = (at.says.clone().into(), at.gone.into(), json!(at.lines));
    if n.on == On::File { v["on"] = Value::Null; }
    (at, v)
}

/// In one line, and not too long.
fn short(text: &str) -> String {
    const MOST: usize = 200;
    let one = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if one.chars().count() > MOST { one.chars().take(MOST).collect::<String>() + "…" } else { one }
}

/// The open ones, at most so many.
pub(crate) fn open(p: &Project, most: usize) -> Answer { list(p, &Value::Null, most).unwrap_or_default() }

fn list(p: &Project, input: &Value, most: usize) -> Result<Answer, Wrong> {
    let (all, broken) = pins::all(p);
    let path = input["path"].as_str().map(|f| f.trim_start_matches("./"));
    // Its file may be gone while the note is not.
    if let Some(path) = path && !all.iter().any(|n| n.path == path) { there(p, path)?; }
    let here: Vec<&Note> = all.iter().filter(|n| path.is_none_or(|p| p == n.path)).collect();
    let state = input["state"].as_str().unwrap_or("open");
    let mut found: Vec<&Note> = here.iter().copied().filter(|n| state == "all" || n.state.word() == state).collect();
    // By file, and each file's in the order they were made.
    found.sort_by(|a, b| a.path.cmp(&b.path));
    let shown = &found[..if input["all"] == true { found.len() } else { found.len().min(most) }];
    let (mut out, mut rows) = (vec![], vec![]);
    for n in shown {
        let (at, v) = data(p, n);
        out.push(format!("{}   {}{}", n.id, if state == "all" { format!("{:8}   ", n.state.word()) } else { String::new() }, at.says));
        if let Some(last) = n.says.last() { out.push(format!("       {}: {}", last.who, short(&last.text))); }
        if n.says.len() > 1 { out.push(format!("       {} said before. See: strobe notes show {}", n.says.len() - 1, n.id)); }
        rows.push(v);
    }
    if found.is_empty() {
        let answered = here.iter().filter(|n| n.state == State::Answered).count();
        out.push(format!("No {}notes{}.{}", if state == "all" { String::new() } else { format!("{state} ") }, path.map_or(String::new(), |p| format!(" on {p}")), if state == "open" && answered > 0 { format!(" Answered: {answered}. See: strobe notes{} --state answered", path.map_or(String::new(), |p| format!(" {}", quoted(p)))) } else { String::new() }));
    }
    if shown.len() < found.len() { out.push(format!("{} of {}. All: strobe notes{}{} --all", shown.len(), thousands(found.len()), path.map_or(String::new(), |p| format!(" {}", quoted(p))), if state == "open" { String::new() } else { format!(" --state {state}") })); }
    out.extend(broken.iter().map(|f| format!("Not readable: {f}")));
    Ok(Answer::new(out.join("\n"), json!({ "notes": rows, "total": found.len(), "truncated": shown.len() < found.len(), "broken": broken })))
}

fn show(p: &Project, n: &Note) -> Result<Answer, Wrong> {
    let (at, mut v) = data(p, n);
    let mut out = vec![format!("{}   {}   {}", n.id, n.state.word(), at.says)];
    out.extend(n.says.iter().map(|s| format!("{}{}: {}", s.who, if s.at.is_empty() { String::new() } else { format!(", {}", when(&s.at)) }, s.text.replace('\n', "\n  "))));
    if let On::Words { text, .. } = &n.on {
        if at.gone { out.push(format!("The words were:\n{text}")); }
        if let Some(around) = &at.paragraph { out.push(format!("The paragraph:\n{around}")); v["paragraph"] = around.clone().into(); }
    }
    let mut pictures = vec![];
    if !at.gone && matches!(kind(&n.path), "scene" | "clip") && matches!(n.on, On::Frames { .. } | On::Area { .. }) {
        match picture(p, n) {
            Ok(a) => { out.push(a.text); v["picture"] = json!(a.pictures.first()); pictures = a.pictures; }
            Err(e) => out.push(format!("There is no picture: {e}")),
        }
    }
    Ok(Answer { pictures, ..Answer::new(out.join("\n"), v) })
}

/// The frames of a note, or its frame with the area outlined.
fn picture(p: &Project, n: &Note) -> Result<Answer, Wrong> {
    const MOST: u32 = 12;
    let (mut scene, _) = scene(p, &n.path)?;
    let which = match &n.on {
        On::Frames { frame, to, .. } => {
            let last = to.unwrap_or(*frame).clamp(*frame, scene.length);
            // Of many, some from the first to the last.
            let step = (last - frame + 1).div_ceil(MOST);
            (*frame..=last).step_by(step as usize).map(|f| f.to_string()).collect::<Vec<_>>().join(",")
        }
        On::Area { frame, area: [x, y, w, h] } => {
            let line = (scene.size[0] / 320.0).max(2.0);
            let shape = json!({ "id": "note", "kind": "rect", "x": x, "y": y, "w": w, "h": h, "stroke": YELLOW, "width": line });
            let layer: Layer = serde_json::from_value(json!({ "id": "strobe-note", "name": "Note", "keys": [{ "at": 1, "shapes": [shape] }] })).map_err(|e| e.to_string())?;
            scene.layers.push(layer);
            frame.to_string()
        }
        _ => return Err(Wrong::from(String::from("This note is not on frames."))),
    };
    let out = std::env::temp_dir().join(format!("strobe-note-{}-{}.png", n.id, std::process::id()));
    render::picture(p, scene, &which, None, Some(&out.to_string_lossy()))
}

/// "420, 510, 180, 90" as four numbers.
fn four(name: &str, text: &str) -> Result<[f64; 4], Wrong> {
    let all: Option<Vec<f64>> = text.split([',', ' ']).filter(|t| !t.is_empty()).map(|t| t.parse().ok().filter(|n: &f64| n.is_finite())).collect();
    all.and_then(|a| a.try_into().ok()).ok_or_else(|| Wrong::written(format!("{name} is \"{text}\"."), "It takes four numbers: x, y, width and height, such as 420,510,180,90."))
}

fn add(p: &Project, input: &Value, path: &str, text: &str) -> Result<Answer, Wrong> {
    const PLACES: [&str; 8] = ["words", "line", "frame", "to", "layer", "area", "shot", "cells"];
    let who = input["as"].as_str().unwrap_or(PERSON);
    if pins::is(p, path) {
        if let Some(odd) = PLACES.iter().find(|f| !input[**f].is_null()) { return Err(Wrong::written(format!("The note {path} has its place already, so it does not take {odd}."), "Name a file to make a new note.")) }
        pins::say(p, path, who, text, State::Open)?;
        window::look(p);
        return Ok(Answer::new(format!("Added to {path}. It is open again."), json!({ "id": path, "state": "open" })))
    }
    there(p, path)?;
    beside(p, input, |p| {
        let id = pins::add(p, path, on(p, input, path)?, who, text)?;
        let (at, v) = data(p, &pins::get(p, &id)?);
        Ok(Answer::new(format!("Note {id}: {}", at.says), v))
    })
}

/// Where a new note goes, after a look at whether there is such a place.
fn on(p: &Project, input: &Value, path: &str) -> Result<On, Wrong> {
    let given: Vec<&str> = ["words", "frame", "shot", "cells"].into_iter().filter(|f| !input[*f].is_null()).collect();
    if given.len() > 1 { return Err(Wrong::written(format!("A note is about one place, and here are {}.", listed(&given)), "Make one note for each.")) }
    let with = |needs: &str, names: &[&str]| match names.iter().find(|n| !input[**n].is_null()) { Some(n) if given != [needs] => Err(Wrong::written(format!("{n} goes with {needs}."), "See: strobe help notes")), _ => Ok(()) };
    with("words", &["line"])?;
    with("frame", &["to", "layer", "area"])?;
    let number = |n: &str| input[n].as_u64().map(|n| n as u32);
    match given.first() {
        Some(&"words") => {
            let words = input["words"].as_str().unwrap_or_default();
            let (doc, _) = p.read(path)?;
            let on = On::Words { text: words.into(), before: String::new(), after: String::new(), line: number("line") };
            let at = pins::find(&doc, &on).ok_or_else(|| Wrong::new("no-words", format!("\"{}\" is not in {path}.", short(words)), Some(format!("See: strobe read {}", quoted(path)))))?;
            Ok(pins::words_at(&doc, at))
        }
        Some(&"frame") => {
            let (scene, _) = scene(p, path)?;
            let (frame, to) = (number("frame").unwrap_or(1), number("to"));
            if let Some(f) = [Some(frame), to].into_iter().flatten().find(|f| *f > scene.length) { return Err(Wrong::new("no-frame", format!("There is no frame {f}. The scene has {}.", scene.length), None)) }
            if to.is_some_and(|to| to < frame) { return Err(Wrong::written("to comes before frame.", "Give the first frame with frame, and the last one with to.")) }
            if let Some(area) = input["area"].as_str() {
                if !input["to"].is_null() || !input["layer"].is_null() { return Err(Wrong::written("An area is on one frame, so it takes neither to nor layer.", "See: strobe help notes")) }
                let area = four("area", area)?;
                if area[2] <= 0.0 || area[3] <= 0.0 { return Err(Wrong::written("The width and the height of an area have to be more than 0.", "Such as 420,510,180,90.")) }
                return Ok(On::Area { frame, area })
            }
            let layer = input["layer"].as_str().map(|name| scene.layers.iter().find(|l| l.id == name).or_else(|| scene.layers.iter().find(|l| l.name == name)).map(|l| l.id.clone())
                .ok_or_else(|| Wrong::written(format!("There is no layer {name}.{}", hint(name, scene.layers.iter().map(|l| l.id.as_str()))), format!("See: strobe look {}", quoted(path))))).transpose()?;
            Ok(On::Frames { frame, to: to.filter(|to| *to > frame), layer })
        }
        Some(&"shot") => Ok(On::Shot { shot: input["shot"].as_str().unwrap_or_default().trim().into() }),
        Some(_) => {
            let four = four("cells", input["cells"].as_str().unwrap_or_default())?;
            if four.iter().any(|n| n.fract() != 0.0 || !(0.0..=1e6).contains(n)) { return Err(Wrong::written("cells takes four whole numbers from 0.", "Such as 10,4,20,12.")) }
            Ok(On::Cells { cells: four.map(|n| n as u32) })
        }
        None => Ok(On::File),
    }
}
