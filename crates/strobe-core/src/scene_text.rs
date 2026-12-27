//! Reads the files of scenes and clips. YAML is made into JSON with every value on its old line, so what
//! `strobe-player` says about a mistake names the right one.
use crate::yaml::{self, Met};
use strobe_player::format::color;
use strobe_player::{Scene, names};

/// Reads and checks a scene or a clip. The end of its path says whether it is YAML or JSON.
pub fn read(path: &str, text: &str) -> Result<Scene, String> {
    if !names::is_yaml(path) { return Scene::parse(text) }
    let text = yaml::ended(text);
    let said = |line: usize, says: &str| format!("Line {line}: {says}");
    // A colour without quotes hides the rest of its line, so what the reader finds wrong comes later.
    let tree = yaml::tree(&text).map_err(|w| hidden(&text).map_or_else(|| said(w.line, &w.says), |(line, says)| said(line, &says)))?;
    let json = yaml::json(&text, &tree, &slip).map_err(|w| said(w.line, &w.says))?;
    Scene::parse(&json).map_err(|e| placed(&json, e))
}

/// Why nothing can be changed in a file: it is YAML, which is not written yet.
pub(crate) fn only_shown(path: &str) -> Option<String> {
    names::is_yaml(path).then(|| format!("This {} is YAML. This version of Strobe can show it but not save it.", if names::is_clip(path) { "clip" } else { "scene" }))
}

const LISTS: [&str; 4] = ["layers", "keys", "shapes", "inside"];
const TEXTS: [&str; 5] = ["id", "name", "text", "says", "goto"];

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
