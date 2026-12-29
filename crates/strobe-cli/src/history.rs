//! strobe history: the versions before, and putting them back. Every command looks for changes from outside before it runs.
use crate::tools::{Answer, Place, Wrong, beside, listed, quoted};
use jiff::{Timestamp, ToSpan, ZonedDateTime, tz::TimeZone};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use strobe_core::history::{self, By, Moved, Step, Would, is_kept};
use strobe_core::project::kind;
use strobe_core::summary::{difference, many, thousands};
use strobe_core::{History, Project, scene_text};
use strobe_game::hint;

pub const WAYS: [&str; 4] = ["steps", "show", "back", "lost"];

pub const MORE: &str = "strobe history                       the last 20 steps: what changed in one go, from outside or by you
strobe history <path>                only the steps of this file
strobe history show <step>           its files, and what changed in words
strobe history back <step> [paths]   its files as they were before it, or only these. Try it first with --try
strobe history lost                  the projects whose folder is gone
strobe history back --folder <path>  the whole project as it was last seen; --into another folder
Putting back is a step too, so it can be put back itself. Put back only what you changed yourself, unless the person asks.
Every command keeps what changed since the one before, and so does the open window. .git, published, node_modules and target are left out, and files over 50 MB are only listed.";

/// The words after "strobe history", as the names of fields.
pub fn args(first: Option<&str>) -> &'static [&'static str] {
    match first { Some("show" | "back") => &["do", "step", "paths"], Some("steps") => &["do", "path"], Some("lost") => &["do"], _ => &["path"] }
}

// --- Looking, before and after every command -----------------------------------------------

/// What goes wrong with the history never stops the work, and is said once.
fn quietly<T>(done: Result<T, String>) -> Option<T> {
    static SAID: AtomicBool = AtomicBool::new(false);
    done.inspect_err(|e| if !SAID.swap(true, Ordering::Relaxed) { complain!("{e}"); }).ok()
}

/// Keeps what changed since the last time.
pub fn looked(p: &Project) -> Option<History> { quietly(History::open(p).and_then(|mut h| h.look().map(|_| h))) }

/// The same after a command that writes.
pub fn look_again(h: &mut History) { quietly(h.look()); }

// --- The command -------------------------------------------------------------------------------

pub fn run(place: &Place, input: &Value) -> Result<Answer, Wrong> {
    let way = input["do"].as_str().unwrap_or("steps");
    let takes: &[&str] = match way { "steps" => &["path", "all"], "show" => &["step", "paths", "all"], "back" => &["step", "paths", "folder", "into", "try"], _ => &[] };
    if let Some(odd) = input.as_object().and_then(|o| o.keys().find(|k| *k != "do" && !takes.contains(&k.as_str()))) {
        return Err(Wrong::written(format!("history {way} does not take {odd}."), if takes.is_empty() { "It takes nothing more.".into() } else { format!("It takes {}.", listed(takes)) }))
    }
    if way == "lost" { return Ok(lost()) }
    if !input["folder"].is_null() || !input["into"].is_null() { return folder(input) }
    let p = place.project()?;
    let mut h = History::open(p)?;
    let is_off = || Wrong::new("history-off", "The history is off, so nothing is kept.", Some("Turn it on: strobe settings set history.on true".into()));
    if way == "steps" {
        if !h.rules.on && h.steps(None).is_empty() { return Err(is_off()) }
        return steps(p, &h, input)
    }
    if way == "back" && !h.rules.on { return Err(is_off()) }
    let id = input["step"].as_str().ok_or_else(|| Wrong::new("missing-field", format!("history {way} needs a step."), Some("See: strobe history".into())))?;
    let all = h.steps(None);
    let step = all.iter().find(|s| s.id == id).ok_or_else(|| Wrong::new("unknown-step", format!("There is no step {id}.{}", hint(id, all.iter().map(|s| s.id.as_str()))), Some("See: strobe history".into())))?;
    let paths = input["paths"].as_array().into_iter().flatten().filter_map(Value::as_str).map(|path| named(p, path, step.files.iter().map(|m| m.path.as_str())).map_err(|near| Wrong::new("no-file", format!("{path} is not in step {id}.{near}"), Some(format!("See: strobe history show {id}"))))).collect::<Result<Vec<_>, _>>()?;
    if way == "show" { Ok(show(&h, step, &paths, input["all"] == true)) } else { beside(p, input, |_| back(&mut h, id, &paths, input["try"] == true)) }
}

/// A path as the history has it. It may be a whole one, or count from a folder in the project. Otherwise what is near.
fn named<'a>(p: &Project, path: &str, all: impl Iterator<Item = &'a str> + Clone) -> Result<String, String> {
    let rel = Path::new(path).strip_prefix(p.root()).map_or_else(|_| path.trim_start_matches("./").to_owned(), |r| r.to_string_lossy().replace('\\', "/"));
    if all.clone().any(|f| f == rel) { return Ok(rel) }
    let mut ends: Vec<&str> = all.clone().filter(|f| f.strip_suffix(&rel).is_some_and(|b| b.ends_with('/'))).collect();
    ends.sort_unstable();
    ends.dedup();
    match ends[..] { [one] => Ok(one.into()), _ => Err(hint(&rel, all)) }
}

fn by(s: &Step) -> String { match &s.by { By::Outside => "from outside".into(), By::You => "you".into(), By::Back { of } => format!("put back {of}"), By::Together { what } => what.clone() } }

/// "today 10:02", where the person is.
pub(crate) fn when(at: &str) -> String {
    let Ok(t) = at.parse::<Timestamp>() else { return at.into() };
    said(&t.to_zoned_datetime(TimeZone::system()), &ZonedDateTime::now())
}
fn said(t: &ZonedDateTime, now: &ZonedDateTime) -> String {
    let day = if t.date() == now.date() { "today".into() } else if now.date().checked_sub(1.day()).is_ok_and(|d| d == t.date()) { "yesterday".into() } else { t.date().to_string() };
    format!("{day} {:02}:{:02}", t.hour(), t.minute())
}

/// What happened to a file. A new name stands with the old one, and the old one alone is left out.
struct One<'a> { file: &'a Moved, how: &'static str, from: Option<&'a str> }

fn each(s: &Step) -> Vec<One<'_>> {
    let renamed = s.renamed();
    s.files.iter().filter(|m| !renamed.iter().any(|r| r.0 == m.path)).map(|m| {
        let from = renamed.iter().find(|r| r.1 == m.path).map(|r| r.0);
        One { file: m, from, how: match (&m.was, &m.now) { _ if from.is_some() => "renamed", (None, _) => "new", (_, None) => "removed", _ => "changed" } }
    }).collect()
}

fn counts(all: &[One]) -> String {
    ["changed", "new", "renamed", "removed"].iter().filter_map(|how| { let n = all.iter().filter(|o| o.how == *how).count(); (n > 0).then(|| format!("{} {how}", thousands(n))) }).collect::<Vec<_>>().join(", ")
}

fn is_kept_before(m: &Moved) -> bool { m.was.as_deref().is_none_or(is_kept) }

fn data(s: &Step) -> Value {
    let mut v = json!({ "id": s.id, "at": s.at, "by": match s.by { By::Outside => "outside", By::You => "you", By::Back { .. } => "back", By::Together { .. } => "together" },
        "files": each(s).iter().map(|o| json!({ "path": o.file.path, "how": o.how, "from": o.from, "kept": is_kept_before(o.file) })).collect::<Vec<_>>() });
    match &s.by { By::Back { of } => v["of"] = of.clone().into(), By::Together { what } => v["what"] = what.clone().into(), _ => {} }
    v
}

fn steps(p: &Project, h: &History, input: &Value) -> Result<Answer, Wrong> {
    const MOST: usize = 20;
    let every = h.steps(None);
    let path = match input["path"].as_str() {
        None => None,
        Some(path) => match named(p, path, every.iter().flat_map(|s| &s.files).map(|m| m.path.as_str())) {
            Ok(path) => Some(path),
            Err(_) if p.resolve(path).is_ok_and(|f| f.is_file()) => Some(path.to_owned()),
            Err(near) => return Err(Wrong::new("no-file", format!("There is no {path}, and none in the history.{near}"), Some("See: strobe history".into()))),
        },
    };
    let found = h.steps(path.as_deref());
    let shown = &found[..if input["all"] == true { found.len() } else { found.len().min(MOST) }];
    let rows: Vec<[String; 4]> = shown.iter().map(|s| [s.id.clone(), when(&s.at), by(s), counts(&each(s))]).collect();
    let wide = |i: usize| rows.iter().map(|r| r[i].chars().count()).max().unwrap_or(0);
    let (a, b, c) = (wide(0), wide(1), wide(2));
    let mut out = vec![];
    for (s, [id, at, by, counts]) in shown.iter().zip(&rows) {
        out.push(format!("{id:a$}   {at:b$}   {by:c$}   {counts}"));
        let files = each(s);
        let first = if files.len() > 3 { 2 } else { 3 };
        let mut names: Vec<String> = files.iter().take(first).map(|o| o.from.map_or(o.file.path.clone(), |f| format!("{f} → {}", o.file.path)) + if is_kept_before(o.file) && o.file.now.as_deref().is_none_or(is_kept) { "" } else { " (over 50 MB, not kept)" }).collect();
        if files.len() > first { names.push(format!("… {} more", thousands(files.len() - first))); }
        out.push(format!("{:a$}   {}", "", names.join(", ")));
    }
    if found.is_empty() { out.push(match &path { Some(p) => format!("{p} has not changed since the history began."), None => "Nothing has changed since the history began.".into() }); }
    if shown.len() < found.len() { out.push(format!("{} of {}. All: strobe history{} --all", shown.len(), thousands(found.len()), path.as_ref().map_or(String::new(), |p| format!(" {}", quoted(p))))); }
    if !h.rules.on { out.push("The history is off, so nothing new is kept. Turn it on: strobe settings set history.on true".into()); }
    Ok(Answer::new(out.join("\n"), json!({ "steps": shown.iter().map(data).collect::<Vec<_>>(), "truncated": shown.len() < found.len(), "total": found.len(), "on": h.rules.on })))
}

fn show(h: &History, s: &Step, paths: &[String], all: bool) -> Answer {
    const MOST: usize = 20;
    let files: Vec<One> = each(s).into_iter().filter(|o| paths.is_empty() || paths.iter().any(|p| *p == o.file.path || o.from == Some(p))).collect();
    let shown = &files[..if all { files.len() } else { files.len().min(MOST) }];
    let mut out = vec![format!("{}   {}   {}   {}", s.id, when(&s.at), by(s), counts(&files))];
    let mut rows = vec![];
    for o in shown {
        let says = what(h, o, all);
        out.push(format!("{}: {}", o.file.path, says.join("\n  ")));
        rows.push(json!({ "path": o.file.path, "how": o.how, "from": o.from, "kept": is_kept_before(o.file), "says": says }));
    }
    if shown.len() < files.len() { out.push(format!("{} of {}. All: strobe history show {} --all", shown.len(), thousands(files.len()), s.id)); }
    out.push(format!("What putting it back would do. See: strobe history back {} --try", s.id));
    let mut v = data(s);
    (v["files"], v["truncated"], v["total"]) = (rows.into(), (shown.len() < files.len()).into(), files.len().into());
    Answer::new(out.join("\n"), v)
}

/// What is different in a file, in words. The first goes on after its name.
fn what(h: &History, o: &One, all: bool) -> Vec<String> {
    const MOST: usize = 10;
    let lost = |of: &str| vec![format!("{}. {of} was not kept: it is larger than 50 MB, or could not be read.", o.how)];
    let read = |hash: &Option<String>| hash.as_ref().and_then(|h2| h.read(h2).ok());
    if !is_kept_before(o.file) { return lost("The version before") }
    if o.file.now.as_deref().is_some_and(|n| !is_kept(n)) { return lost("It") }
    let (was, is) = (read(&o.file.was), read(&o.file.now));
    let words = |b: &Option<Vec<u8>>| b.as_ref().filter(|b| !b.contains(&0)).and_then(|b| std::str::from_utf8(b).ok()).map(str::to_owned);
    let size = |b: &Option<Vec<u8>>| words(b).map_or_else(|| b.as_ref().map_or(String::new(), |b| many(b.len(), "byte")), |t| many(t.lines().count(), "line"));
    match o.how {
        "renamed" => return vec![format!("the new name of {}", o.from.unwrap_or_default())],
        "new" => return vec![format!("new, {}", size(&is))],
        "removed" => return vec![format!("removed, {}", size(&was))],
        _ => {}
    }
    let (Some(a), Some(b)) = (words(&was), words(&is)) else { return vec![format!("changed, {} (was {})", size(&is), size(&was))] };
    let path = &o.file.path;
    if matches!(kind(path), "scene" | "clip") && let (Ok(a), Ok(b)) = (scene_text::read(path, &a), scene_text::read(path, &b)) {
        let mut says: Vec<String> = difference(&a, &b).into_iter().map(|d| d.says).collect();
        if !says.is_empty() {
            let more = says.len().saturating_sub(MOST);
            if more > 0 && !all { says.truncate(MOST); says.push(format!("And {} more differences.", thousands(more))); }
            return ["changed".to_owned()].into_iter().chain(says).collect()
        }
    }
    let (came, went) = lines(&a, &b);
    vec![if came + went == 0 { "changed, only in its line ends".into() } else { format!("{} came, {} went", many(came, "line"), many(went, "line")) }]
}

/// How many lines came and went, by the longest way through both that keeps lines.
fn lines(a: &str, b: &str) -> (usize, usize) {
    let (a, b): (Vec<&str>, Vec<&str>) = (a.lines().collect(), b.lines().collect());
    let start = a.iter().zip(&b).take_while(|(a, b)| a == b).count();
    let end = a[start..].iter().rev().zip(b[start..].iter().rev()).take_while(|(a, b)| a == b).count();
    let (a, b) = (&a[start..a.len() - end], &b[start..b.len() - end]);
    let same = if a.len() * b.len() <= 4_000_000 {
        let mut row = vec![0usize; b.len() + 1];
        for x in a { let mut before = 0; for (i, y) in b.iter().enumerate() { let up = row[i + 1]; row[i + 1] = if x == y { before + 1 } else { up.max(row[i]) }; before = up; } }
        row[b.len()]
    } else {
        // Too long for that: lines that are in both, wherever they stand.
        let mut there = std::collections::HashMap::new();
        for x in a { *there.entry(x).or_insert(0usize) += 1; }
        b.iter().filter(|y| there.get_mut(*y).filter(|n| **n > 0).map(|n| *n -= 1).is_some()).count()
    };
    (b.len() - same, a.len() - same)
}

fn back(h: &mut History, id: &str, paths: &[String], tries: bool) -> Result<Answer, Wrong> {
    let plan = h.plan(id, paths)?;
    let (go, stay): (Vec<&Would>, Vec<&Would>) = plan.iter().partition(|w| w.to.as_deref().is_none_or(is_kept));
    let done = if tries || go.is_empty() { None } else { Some(h.back(id, paths)?) };
    let is = if tries { "would be" } else { "is" };
    let mut out: Vec<String> = go.iter().map(|w| match (&w.now, &w.to) {
        (None, _) => format!("{} {is} there again.", w.path),
        (_, None) => format!("{} {is} gone: before step {id} there was none.", w.path),
        _ => format!("{} {is} as it was before step {id}.", w.path),
    }).collect();
    if plan.is_empty() { out.push(format!("Nothing is different: it is all as it was before step {id}.")); }
    out.extend(stay.iter().map(|w| format!("{} stays as it is: the version before was not kept, for it is larger than 50 MB or could not be read.", w.path)));
    if tries { out.push("Nothing was written.".into()); }
    if let Some(s) = &done { out.push(format!("This is step {}, which can be put back too. See: strobe history show {}", s.id, s.id)); }
    let names = |all: &[&Would]| all.iter().map(|w| w.path.clone()).collect::<Vec<_>>();
    Ok(Answer { found: !stay.is_empty(), ..Answer::new(out.join("\n"), json!({ "of": id, "step": done.map(|s| s.id), "written": !tries && !go.is_empty(), "files": names(&go), "notKept": names(&stay) })) })
}

fn lost() -> Answer {
    let all = history::lost(&history::folder());
    let mut out: Vec<String> = all.iter().map(|l| format!("{}   {}   last seen {}", l.folder.display(), many(l.files, "file"), when(&l.seen))).collect();
    out.push(match all.first() { None => "No project is gone.".into(), Some(l) => format!("Put one back, for example: strobe history back --folder {}", quoted(&l.folder.to_string_lossy())) });
    Answer::new(out.join("\n"), json!({ "lost": all }))
}

/// A folder with its real name, also when it is gone itself.
fn real(folder: &str) -> Result<PathBuf, Wrong> {
    let full = std::path::absolute(folder).map_err(|e| format!("{folder}: {e}"))?;
    let mut above = full.as_path();
    while let Some(up) = above.parent() { if let Ok(there) = std::fs::canonicalize(above) { return Ok(full.strip_prefix(above).map_or(there.clone(), |rest| if rest.as_os_str().is_empty() { there.clone() } else { there.join(rest) })) } above = up; }
    Ok(full)
}

fn folder(input: &Value) -> Result<Answer, Wrong> {
    let Some(from) = input["folder"].as_str() else { return Err(Wrong::written("into goes with folder, the project's folder that is gone.", "See: strobe history lost")) };
    if !input["step"].is_null() || !input["paths"].is_null() { return Err(Wrong::written("With folder the whole project is put back, so there can be no step beside it.", "See: strobe help history")) }
    let from = real(from)?;
    let mut h = history::of_folder(&history::folder(), &from).ok_or_else(|| Wrong::new("no-history", format!("Strobe has not seen a project in {}.", from.display()), Some("See: strobe history lost".into())))?;
    let into = input["into"].as_str().map(real).transpose()?;
    let to = into.as_ref().unwrap_or(&from).display().to_string();
    if input["try"] == true { return Ok(Answer::new(format!("{} would be in {to} again. Nothing was written.", many(h.count(), "file")), json!({ "folder": to, "files": h.count(), "written": false }))) }
    let (n, left) = h.back_folder(into.as_deref()).map_err(|e| if e.contains("not empty") { Wrong::new("exists", format!("{to} is not empty, so nothing was written."), Some("Name another folder with --into <folder>.".into())) } else { e.into() })?;
    let mut out = vec![format!("{} in {to} again. .git, published, node_modules and target are never kept.", if n == 1 { "1 file is".into() } else { format!("{} files are", thousands(n)) })];
    out.extend(left.iter().map(|p| format!("{p} is missing: it is larger than 50 MB or could not be read, so it was not kept.")));
    Ok(Answer { found: !left.is_empty(), ..Answer::new(out.join("\n"), json!({ "folder": to, "files": n, "notKept": left, "written": true })) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_that_came_and_went() {
        for (a, b, n) in [("a\nb\nc\n", "a\nx\nc\nd\n", (2, 1)), ("", "a\n", (1, 0)), ("a\nb\n", "b\na\n", (1, 1)), ("a\n", "a", (0, 0)), ("a\nb\nc\nd\n", "a\nd\n", (0, 2))] { assert_eq!(lines(a, b), n, "{a:?} {b:?}"); }
    }

    #[test]
    fn a_day_has_a_word() {
        let at = |s: &str| s.parse::<ZonedDateTime>().unwrap();
        let now = at("2026-03-01T09:00:00+01:00[Europe/Zurich]");
        for (t, says) in [("2026-03-01T00:05:00+01:00[Europe/Zurich]", "today 00:05"), ("2026-02-28T23:59:00+01:00[Europe/Zurich]", "yesterday 23:59"), ("2026-02-27T10:02:00+01:00[Europe/Zurich]", "2026-02-27 10:02")] { assert_eq!(said(&at(t), &now), says); }
    }
}
