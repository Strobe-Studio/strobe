//! strobe to-yaml: makes the scenes, clips and play scripts of a project YAML files, and changes everything that names them.
use crate::tools::Answer;
use serde_json::json;
use std::collections::{BTreeMap, HashSet};
use std::path::Path;
use strobe_core::{Project, project::Together, script};

/// The files in which people and agents name others.
const TEXTS: [&str; 5] = [".ts", ".md", ".csv", ".json", ".yaml"];

/// Changes a project over, or with `tries` only says what would change.
pub fn run(folder: &str, tries: bool) -> Result<Answer, String> {
    let project = crate::around(Path::new(folder))?;
    let mut all = Together::read(&project)?;
    let (moves, named) = all.to_yaml()?;
    if moves.is_empty() { return Ok(Answer::new("Nothing to change.", json!({ "changed": false, "moves": {}, "mentions": {} }))) }
    // Those that are YAML already are other files, too.
    let mut others: BTreeMap<String, usize> = named.into_iter().filter(|(p, _)| !moves.contains_key(p)).collect();
    let names = Names::new(moves.keys());
    let (mut paths, mut unread) = (guides(&project), vec![]);
    paths.extend(project.list(usize::MAX).into_iter().filter(|f| !matches!(f.kind, "scene" | "clip")).map(|f| f.path));
    for path in paths.into_iter().filter(|p| TEXTS.iter().any(|e| p.to_lowercase().ends_with(e))) {
        // A play script that changes over is read already.
        if let Some(to) = moves.get(&path) {
            if let Some(text) = all.texts.get_mut(to) { *text = names.changed(text).0; }
            continue
        }
        // One that is no text, or too large, is nothing that this changes.
        let Ok(Some(text)) = all.text(&path) else { unread.push(path); continue };
        let (new, n) = names.changed(&text);
        if n > 0 { all.texts.insert(path.clone(), new); others.insert(path, n); }
    }
    let says = said(&moves, &others);
    let mut out = vec![];
    if tries {
        all.check()?;
        out.extend(moves.iter().map(|(from, to)| format!("{from} becomes {to}")));
        out.extend(others.iter().map(|(path, n)| format!("{path}: {}", many(*n, "mention"))));
        out.push(format!("This would change {says}. Nothing was changed."));
    } else { all.write()?; out.push(format!("Changed {says}.")); }
    out.extend(unread.iter().map(|p| format!("{p} could not be read as text. If it names a scene or a clip, change that by hand.")));
    Ok(Answer::new(out.join("\n"), json!({ "changed": !tries, "moves": moves, "mentions": others, "unread": unread })))
}

fn many(n: usize, one: &str) -> String { format!("{n} {one}{}", if n == 1 { "" } else { "s" }) }

/// "41 clips, 3 scenes and 1 play script to YAML, and 12 mentions in 5 other files"
fn said(moves: &BTreeMap<String, String>, others: &BTreeMap<String, usize>) -> String {
    let count = |is: fn(&str) -> bool| moves.keys().filter(|p| is(p)).count();
    let kinds = [(count(strobe_player::names::is_clip), "clip"), (count(strobe_player::names::is_scene), "scene"), (count(script::is), "play script")];
    let mut kinds: Vec<String> = kinds.into_iter().filter(|k| k.0 > 0).map(|(n, one)| many(n, one)).collect();
    let last = kinds.pop().unwrap_or_default();
    let kinds = if kinds.is_empty() { last } else { format!("{} and {last}", kinds.join(", ")) };
    let more = if others.is_empty() { String::new() } else { format!(", and {} in {}", many(others.values().sum(), "mention"), many(others.len(), "other file")) };
    format!("{kinds} to YAML{more}")
}

/// The files in .agents/, which the list of a project's files goes without. Links are left out, as they are there.
fn guides(project: &Project) -> Vec<String> {
    let (mut out, mut left) = (vec![], vec![".agents".to_owned()]);
    while let Some(at) = left.pop() {
        let full = project.root().join(&at);
        if full.is_symlink() { continue }
        for e in std::fs::read_dir(full).into_iter().flatten().flatten() {
            let Ok(what) = e.file_type() else { continue };
            let path = format!("{at}/{}", e.file_name().to_string_lossy());
            if what.is_dir() { left.push(path); } else if what.is_file() { out.push(path); }
        }
    }
    out
}

/// The files that get another ending, as they may stand in a text.
struct Names { paths: Vec<String>, whole: HashSet<String> }

impl Names {
    fn new<'a>(files: impl Iterator<Item = &'a String>) -> Names {
        // In the links of documents, a space may be written as %20.
        let paths: Vec<String> = files.flat_map(|f| if f.contains(' ') { vec![f.clone(), f.replace(' ', "%20")] } else { vec![f.clone()] }).collect();
        Names { whole: paths.iter().cloned().collect(), paths }
    }

    /// The text with the new endings, and how many there are.
    fn changed(&self, text: &str) -> (String, usize) {
        const OLD: &str = "json";
        let small = text.to_ascii_lowercase();
        let (mut out, mut done, mut n) = (String::new(), 0, 0);
        for (dot, _) in small.match_indices(".json") {
            let end = dot + 1 + OLD.len();
            if ![".scene", ".clip", ".play"].iter().any(|e| small[..dot].ends_with(e)) || !self.named(&text[done..end]) { continue }
            // A longer ending is another file.
            let mut after = text[end..].chars();
            let next = after.next();
            if next.is_some_and(|c| c != '.' && part(c)) || (next == Some('.') && after.next().is_some_and(char::is_alphanumeric)) { continue }
            out += &text[done..end - OLD.len()];
            out += "yaml";
            (done, n) = (end, n + 1);
        }
        (out + &text[done..], n)
    }

    /// Whether a text ends with one of the files: with its path, or with its name alone.
    fn named(&self, text: &str) -> bool {
        self.paths.iter().any(|p| {
            // library/A stands in ../library/A as well.
            if let Some(before) = text.strip_suffix(p.as_str()) { return !before.chars().next_back().is_some_and(part) }
            let name = p.rsplit('/').next().unwrap_or(p);
            let Some(before) = text.strip_suffix(name) else { return false };
            match before.chars().next_back() {
                Some('/') => {
                    // With folders before it, they have to be the right ones.
                    let folders = before.rsplit(|c: char| c.is_whitespace() || "\"'`()[]<>{},;:=|*".contains(c)).next().unwrap_or("");
                    let path: Vec<&str> = folders.split('/').filter(|f| !matches!(*f, "" | "." | "..")).chain([name]).collect();
                    let path = path.join("/");
                    self.whole.contains(&path) || p.ends_with(&format!("/{path}"))
                }
                c => !c.is_some_and(part),
            }
        })
    }
}

/// Whether a character goes on with a file's name.
fn part(c: char) -> bool { c.is_alphanumeric() || "_-.@%".contains(c) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_names_of_these_files_change() {
        let files = ["library/Ball.clip.json", "library/hero/Arm.clip.json", "library/Play button.clip.json", "library/é.clip.json", "scenes/a.scene.json", "tests/a.play.json"].map(String::from);
        let names = Names::new(files.iter());
        for yes in ["library/Ball.clip.json", "Ball.clip.json", "../library/Ball.clip.json", "./Ball.clip.json", "\"hero/Arm.clip.json\"", "[ball](../library/hero/Arm.clip.json#top)", "the Play button.clip.json.", "[p](../library/Play%20button.clip.json)", "[[a.scene.json]]", "strobe play --script tests/a.play.json", "1,Ball,library/é.clip.json,2", "it is Ball.clip.json. Then"] {
            assert_eq!(names.changed(yes), (yes.replace(".json", ".yaml"), 1), "{yes}");
        }
        for no in ["BigBall.clip.json", "Ball.clip.jsonl", "Ball.clip.json.bak", "other/Ball.clip.json", "library/Hat.clip.json", "Ball.json", "b.play.json", "Ball.scene.json", "my-Ball.clip.json", ".clip.json", "library/<name>.clip.json"] {
            assert_eq!(names.changed(no), (no.to_owned(), 0), "{no}");
        }
        assert_eq!(names.changed("Ball.clip.json, Hat.clip.json and a.scene.json, é"), ("Ball.clip.yaml, Hat.clip.json and a.scene.yaml, é".into(), 2));
    }
}
