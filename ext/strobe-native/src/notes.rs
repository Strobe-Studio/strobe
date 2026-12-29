//! The notes of the open project, for the marks and the list in the window. What a note is stands in pins.rs of strobe-core.
use crate::{history, project};
use serde_json::{Map, Value, json};
use std::ops::Range;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};
use strobe_core::pins::{self, Note, On, PERSON, State};

struct Known { root: PathBuf, trace: Vec<(String, String)>, notes: Vec<Note> }
static KNOWN: Mutex<Option<Known>> = Mutex::new(None);

/// All of them as { notes: [{ id, path, on, state, says, place, gone }] }, the oldest first. Nothing when none changed since
/// this was last asked, and no file that one is about.
pub fn news(again: bool) -> Result<Option<Value>, String> {
    let p = project()?;
    let trace = pins::trace(&p);
    let mut known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    if !again && known.as_ref().is_some_and(|k| k.root == p.root() && k.trace == trace) { return Ok(None) }
    let notes = pins::all(&p).0;
    let rows: Vec<Value> = notes.iter().map(|n| {
        let at = pins::place(&p, n);
        let mut v = json!(n);
        if n.on == On::File { v["on"] = Value::Null; }
        (v["place"], v["gone"]) = (at.says.into(), at.gone.into());
        v
    }).collect();
    *known = Some(Known { root: p.root().into(), trace, notes });
    Ok(Some(json!({ "notes": rows })))
}

/// A place in a text as the window counts: lines from 0, and letters of 16 bits.
fn spot(doc: &str, at: usize) -> Value {
    let start = doc[..at].rfind('\n').map_or(0, |i| i + 1);
    json!({ "line": doc[..start].matches('\n').count(), "column": doc[start..at].encode_utf16().count() })
}
fn byte(doc: &str, at: &Value) -> Option<usize> {
    let (line, column) = (at["line"].as_u64()? as usize, at["column"].as_u64()? as usize);
    let start = if line == 0 { 0 } else { doc.match_indices('\n').nth(line - 1)?.0 + 1 };
    let mut left = column;
    for (i, c) in doc[start..].char_indices() { if left == 0 || c == '\n' { return Some(start + i) } left = left.saturating_sub(c.len_utf16()); }
    Some(doc.len())
}

/// Where the words of a file's notes are in this text, as { id: { from, to } or null }.
pub fn find(path: &str, doc: &str) -> Value {
    let known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    known.iter().flat_map(|k| &k.notes).filter(|n| n.path == path && n.state != State::Done && matches!(n.on, On::Words { .. }))
        .map(|n| (n.id.clone(), pins::find(doc, &n.on).map_or(Value::Null, |Range { start, end }| json!({ "from": spot(doc, start), "to": spot(doc, end) })))).collect::<Map<_, _>>().into()
}

/// Pins a new note. on is null for the whole file, { doc, from, to } for words in a text as the window has it, or as in the file.
pub fn add(path: &str, on: &Value, text: &str) -> Result<String, String> {
    let p = project()?;
    let on = match on["doc"].as_str() {
        Some(doc) => match (byte(doc, &on["from"]), byte(doc, &on["to"])) { (Some(a), Some(b)) if a < b => pins::words_at(doc, a..b), _ => return Err("No words are selected.".into()) },
        None => pins::on_of(on)?,
    };
    pins::add(&p, path, on, PERSON, text).inspect(|id| history::saved(&pins::file_of(id)))
}

/// The person says more, which opens the note again.
pub fn say(id: &str, text: &str) -> Result<(), String> {
    history::before(&pins::file_of(id));
    pins::say(&project()?, id, PERSON, text, State::Open).inspect(|()| history::saved(&pins::file_of(id)))
}

pub fn done(id: &str) -> Result<(), String> {
    history::before(&pins::file_of(id));
    pins::set(&project()?, id, State::Done).inspect(|()| history::saved(&pins::file_of(id)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_there_and_back() {
        let doc = "Größe 🎈 ab\nzwei\n";
        for at in [0, doc.find("ab").unwrap(), doc.find("zwei").unwrap(), doc.len()] { assert_eq!(byte(doc, &spot(doc, at)), Some(at), "{at}"); }
        assert_eq!(spot(doc, doc.find("ab").unwrap()), json!({ "line": 0, "column": 9 }));
    }
}
