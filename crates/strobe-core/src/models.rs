//! What makes pictures, video and sound for you: the slots in models.yaml, what is wrong with an entry, and which one
//! counts. The files are settings like any other: see settings.rs. The format is in docs/design/settings.md, "models.yaml".
use crate::Settings;
use crate::keys;
use crate::settings::{File, Held, Home, Kind, Mistake, Setting};
use crate::yaml;
use crate::web::{self, Ask, Later, Web};
use serde::Serialize;
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};
use strobe_game::hint;

/// Each with the words that a try asks for. A voice is given a text to say.
pub const SLOTS: [(&str, &str); 8] = [("image", PICTURE), ("video", PICTURE), ("sound", KNOCK), ("music", KNOCK), ("voice", "Hello"), ("cutout", PICTURE), ("between", PICTURE), ("lipsync", PICTURE)];
const PICTURE: &str = "a red ball on a white ground";
const KNOCK: &str = "a short knock";

/// In a slot, the name that is no entry: it says which one is the usual one.
pub(crate) const USE: &str = "use";
/// An entry has exactly one of these.
const HOWS: [&str; 3] = ["url", "comfy", "run"];

/// Something in a slot that can be used.
#[derive(Clone, Debug, PartialEq)]
pub enum Model {
    Web(Box<Web>),
    /// Its address, the file with the workflow, and what goes where in it.
    Comfy { address: String, workflow: PathBuf, fill: Value },
    /// A program and what it is given.
    Program(Vec<String>),
}

/// An entry of a slot, as the page shows it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Entry { pub name: String,
    /// url, comfy or run. None: it has none of them yet.
    pub how: Option<&'static str>,
    /// Whether nothing is wrong with it.
    pub good: bool,
    /// What may be written over several lines, as it would stand in a file of its own.
    pub texts: Map<String, Value> }

fn word() -> &'static str { File::Models.word() }
fn slots() -> impl Iterator<Item = &'static str> { SLOTS.iter().map(|s| s.0) }
fn named(slot: &str, more: &[&str]) -> Vec<String> { [word(), slot].iter().chain(more).map(|s| s.to_string()).collect() }

/// Whether this is a slot, or which entry it uses: models.image or models.image.use.
pub(crate) fn is_slot(name: &[String]) -> bool { name.len() >= 2 && name[0] == word() && slots().any(|s| s == name[1]) && match name.len() { 2 => true, 3 => name[2] == USE, _ => false } }

/// Says when a name is in a slot that there is not.
pub(crate) fn known(name: &[String]) -> Result<(), String> {
    match name { [m, slot, ..] if m == word() && !slots().any(|s| s == slot) => Err(format!("There is no {slot} among the models.{} There are {}.", hint(slot, slots()), slots().collect::<Vec<_>>().join(", "))), _ => Ok(()) }
}

fn section<'a>(all: &'a Settings, slot: &str) -> Option<(&'a Held, &'a Map<String, Value>)> { let h = all.held(File::Models)?; Some((h, h.find(&named(slot, &[]))?.as_object()?)) }
fn entries<'a>(all: &'a Settings, slot: &str) -> Vec<(&'a String, &'a Map<String, Value>)> { section(all, slot).map_or(vec![], |(_, s)| s.iter().filter(|(n, _)| *n != USE).filter_map(|(n, v)| Some((n, v.as_object()?))).collect()) }

/// Whether a slot has an entry of this name.
pub(crate) fn there(all: &Settings, slot: &str, name: &Value) -> bool { name.as_str().is_some_and(|name| entries(all, slot).iter().any(|e| e.0 == name)) }

pub(crate) fn no_entry(all: &Settings, slot: &str, name: &Value) -> String {
    let names: Vec<&str> = entries(all, slot).iter().map(|e| e.0.as_str()).collect();
    let says = format!("There is no {} in {}.{slot}.", name.as_str().unwrap_or_default(), word());
    if names.is_empty() { format!("{says} Nothing is in it yet.") } else { format!("{says} In it are {}.", names.join(", ")) }
}

/// The first entry that can be used, which is the usual one when nobody says another.
pub(crate) fn first(all: &Settings, slot: &str) -> Option<String> { let bad = wrong(all); entries(all, slot).into_iter().find(|(n, _)| good(&bad, slot, n)).map(|e| e.0.clone()) }

/// Everything that is wrong in models.yaml.
fn wrong(all: &Settings) -> Vec<Mistake> { let mut out = all.held(File::Models).map_or(vec![], |h| h.wrong(all.list())); out.extend(mistakes(all)); out }
fn path(slot: &str, entry: &str) -> String { crate::settings::joined(&named(slot, &[entry])) }
fn good(bad: &[Mistake], slot: &str, entry: &str) -> bool { let path = path(slot, entry); !bad.iter().any(|m| m.within(&path)) }

/// What is in a slot, in the order of the file.
pub fn listed(all: &Settings, slot: &str) -> Vec<Entry> {
    let bad = wrong(all);
    entries(all, slot).into_iter().map(|(name, e)| Entry { name: name.clone(), how: HOWS.into_iter().find(|h| e.contains_key(*h)), good: good(&bad, slot, name),
        texts: ["headers", "send", "fill", "run"].into_iter().filter_map(|n| Some((n.to_owned(), yaml::text(e.get(n).filter(|v| !v.is_null())?).trim_end().into()))).collect() }).collect()
}

/// A field of an entry as words. An empty one is none.
fn text<'a>(e: &'a Map<String, Value>, name: &str) -> Option<&'a str> { e.get(name)?.as_str().filter(|t| !t.trim().is_empty()) }

/// The mistakes that need more than one value: see "models.yaml" in the design.
pub(crate) fn mistakes(all: &Settings) -> Vec<Mistake> {
    let mut out = vec![];
    for slot in slots() {
        let Some((h, section)) = section(all, slot) else { continue };
        if let Some(name) = section.get(USE).filter(|n| n.is_string() && *n != "" && !there(all, slot, n)) { out.push(h.says(&named(slot, &[USE]), no_entry(all, slot, name))); }
        for (n, v) in section.iter().filter(|(n, _)| *n != USE) {
            // Any other value is told already, for it is no section.
            if let Value::Object(e) = v { look(all, h, &named(slot, &[n]), e, &mut out); }
        }
    }
    out
}

fn look(all: &Settings, h: &Held, name: &[String], e: &Map<String, Value>, out: &mut Vec<Mistake>) {
    let shown = crate::settings::joined(name);
    let mut say = |more: &[&str], says: String| out.push(h.says(&[name, &more.iter().map(|m| m.to_string()).collect::<Vec<_>>()].concat(), says));
    let has: Vec<&str> = HOWS.into_iter().filter(|n| e.contains_key(*n)).collect();
    match has[..] {
        [] => say(&[], format!("{shown} has no url, comfy or run. Give it one of them.")),
        [_] => {}
        _ => say(&[], format!("{shown} has {}. Keep one of them.", has.join(" and "))),
    }
    let is_address = |t: &str| t.get(..7).is_some_and(|b| b.eq_ignore_ascii_case("http://")) || t.get(..8).is_some_and(|b| b.eq_ignore_ascii_case("https://"));
    for n in ["url", "comfy"] {
        if let Some(Value::String(t)) = e.get(n) && !is_address(t.trim()) { say(&[n], format!("{shown}.{n} is no web address. One begins with https:// or http://.")); }
    }
    // The words between { and }.
    let odd = |t: &str, also: &[&str]| web::unknown(t, also).into_iter().next().map(|w| format!("Strobe does not fill in {{{w}}}.{}", hint(&w, web::WORDS.into_iter().chain(also.iter().copied()))));
    if let Some(says) = text(e, "url").and_then(|t| odd(t, &[])) { say(&["url"], says); }
    for n in ["send", "headers"] {
        let Some(v) = e.get(n).filter(|v| !v.is_null()) else { continue };
        if !v.is_object() { say(&[n], format!("{shown}.{n} is a section with names and values.")); continue }
        let mut texts = vec![];
        gather(v, &mut vec![n.to_owned()], &mut texts);
        for (at, t) in texts { if let Some(says) = odd(t, &[]) { say(&at.iter().map(String::as_str).collect::<Vec<_>>(), says); } }
    }
    match e.get("later") {
        None | Some(Value::Null) => {}
        Some(Value::Object(l)) => {
            for n in ["id", "ask", "done"] { if text(l, n).is_none() { say(&["later"], format!("{shown}.later has no {n}.")); } }
            for n in ["done", "failed"] { if let Some(t) = text(l, n) && same(t).is_none() { say(&["later", n], format!("{shown}.later.{n} is \"{t}\". It takes one place in the answer and its value, such as status = finished.")); } }
            if let Some(t) = text(l, "ask") {
                if !is_address(t) { say(&["later", "ask"], format!("{shown}.later.ask is no web address. One begins with https:// or http://.")); }
                if let Some(says) = odd(t, &["id"]) { say(&["later", "ask"], says); }
            }
        }
        // It is told that this is no section.
        Some(_) => {}
    }
    let folder = &all.home().config;
    if e.contains_key("comfy") && text(e, "workflow").is_none() { say(&[], format!("{shown} has no workflow. Save one from ComfyUI for its API and write its name here.")); }
    if let Some(w) = text(e, "workflow") && !folder.join(w).is_file() { say(&["workflow"], format!("There is no file {}.", folder.join(w).display())); }
    if let Some(run) = e.get("run").and_then(|v| Kind::Command.value(v)) {
        let words = command(&run);
        match words.first().filter(|w| !w.trim().is_empty()) {
            None => say(&["run"], format!("{shown}.run is empty. It takes {}.", Kind::Command.takes())),
            Some(p) if program(folder, p).is_none() => say(&["run"], format!("There is no program {p}.")),
            _ => {}
        }
    }
}

/// Every text in a value, and where it is.
fn gather<'v>(v: &'v Value, at: &mut Vec<String>, out: &mut Vec<(Vec<String>, &'v str)>) {
    let mut inside = |n: String, v: &'v Value| { at.push(n); gather(v, at, out); at.pop(); };
    match v {
        Value::Object(o) => for (n, v) in o { inside(n.clone(), v) },
        Value::Array(a) => for (i, v) in a.iter().enumerate() { inside(i.to_string(), v) },
        Value::String(s) => out.push((at.clone(), s)),
        _ => {}
    }
}

/// status = finished
fn same(text: &str) -> Option<(String, String)> { let (place, value) = text.split_once('=')?; let (place, value) = (place.trim(), value.trim()); (!place.is_empty() && !value.is_empty()).then(|| (place.into(), value.into())) }

fn command(v: &Value) -> Vec<String> { match v { Value::Array(a) => a.iter().filter_map(Value::as_str).map(str::to_owned).collect(), v => vec![v.as_str().unwrap_or_default().into()] } }

/// Where a program is: by its path, seen from beside models.yaml, or by its name on the PATH.
pub(crate) fn program(folder: &Path, name: &str) -> Option<PathBuf> {
    if name.contains(['/', '\\']) { return Some(folder.join(name)).filter(|p| p.is_file()) }
    std::env::split_paths(&std::env::var_os("PATH")?).flat_map(|d| [d.join(name), d.join(format!("{name}.exe"))]).find(|p| p.is_file())
}

/// What is worth knowing, and no mistake.
pub(crate) fn remarks(all: &Settings) -> Vec<Mistake> {
    let mut out = vec![];
    for slot in slots() {
        let place = named(slot, &[USE]);
        if let Some((h, name)) = all.held(File::Project).and_then(|h| Some((h, h.find(&place)?))).filter(|(_, n)| n.as_str().is_some_and(|n| !n.trim().is_empty()) && !there(all, slot, n)) {
            let instead = all.get(&crate::settings::joined(&place)).ok().and_then(|g| g.value.as_str().filter(|v| !v.is_empty()).map(str::to_owned));
            out.push(h.says(&place, format!("This project wants {} for {slot}, and this computer has none of that name. {}", name.as_str().unwrap_or_default(), instead.map_or("You have none for it yet.".into(), |i| format!("Yours is used: {i}.")))));
        }
        let Some((h, _)) = section(all, slot) else { continue };
        for (n, e) in entries(all, slot) {
            if let Some(k) = text(e, "key") && keys::key_of(all.home(), k).is_none() { out.push(h.says(&named(slot, &[n, "key"]), format!("There is no key {k} yet. Put it in with: strobe settings set keys.{k} -"))); }
        }
    }
    out
}

/// An entry of a slot, ready to be used, or why it cannot be.
pub fn entry(all: &Settings, slot: &str, name: &str) -> Result<Model, String> {
    known(&named(slot, &[]))?;
    let Some((_, e)) = entries(all, slot).into_iter().find(|e| e.0 == name) else { return Err(no_entry(all, slot, &name.into())) };
    let place = path(slot, name);
    if let Some(m) = wrong(all).into_iter().find(|m| m.within(&place)) { return Err(m.found.to_string()) }
    let own = |n: &str| text(e, n).map(|t| t.trim().to_owned());
    if let Some(address) = own("comfy") { return Ok(Model::Comfy { address, workflow: all.home().config.join(own("workflow").unwrap_or_default()), fill: e.get("fill").cloned().unwrap_or_else(|| Map::new().into()) }) }
    if let Some(run) = e.get("run").and_then(|v| Kind::Command.value(v)) {
        let mut words = command(&run);
        if let Some(p) = program(&all.home().config, &words[0]) { words[0] = p.to_string_lossy().into(); }
        return Ok(Model::Program(words))
    }
    let later = e.get("later").and_then(Value::as_object).and_then(|l| {
        let own = |n: &str| text(l, n).map(|t| t.trim().to_owned());
        Some(Later { id: own("id")?, ask: own("ask")?, done: same(&own("done")?)?, failed: own("failed").and_then(|f| same(&f)), why: own("why"), every: l.get("every").and_then(Value::as_f64).unwrap_or(5.0) })
    });
    Ok(Model::Web(Box::new(Web {
        url: own("url").unwrap_or_default(), model: own("model"), key: own("key").map(|k| { let key = keys::key_of(all.home(), &k); (k, key) }),
        headers: e.get("headers").and_then(Value::as_object).cloned(), form: text(e, "as") == Some("form"), send: e.get("send").filter(|s| !s.is_null()).cloned(), result: own("result"), later,
    })))
}

/// The one that counts for a slot, with its name: the project's, or yours, or the first.
pub fn usual(all: &Settings, slot: &str) -> Result<(String, Model), String> {
    known(&named(slot, &[]))?;
    let name = all.get(&format!("{}.{slot}.{USE}", word()))?.value.as_str().unwrap_or_default().to_owned();
    if name.is_empty() { return Err(format!("There is nothing for {slot} yet. See: strobe settings example models")) }
    Ok((name.clone(), entry(all, slot, &name)?))
}

/// What a try asks for.
pub fn sample(slot: &str) -> Ask {
    let words = SLOTS.iter().find(|s| s.0 == slot).map_or(PICTURE, |s| s.1);
    Ask { prompt: words.into(), count: Some(1), text: (slot == "voice").then(|| words.into()), ..Ask::default() }
}

/// A new folder for what one try brings. It lies with what Strobe only remembers. Those of earlier days go.
pub fn tries(home: &Home) -> PathBuf {
    let all = home.state.join("tries");
    let day = std::time::Duration::from_secs(24 * 60 * 60);
    for d in std::fs::read_dir(&all).into_iter().flatten().flatten() {
        if d.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|t| t > day) { let _ = std::fs::remove_dir_all(d.path()); }
    }
    all.join(format!("{}-{}", std::time::UNIX_EPOCH.elapsed().map_or(0, |t| t.as_millis()), std::process::id()))
}

/// A whole models.yaml in comments, with an example of each kind.
pub(crate) fn explained(list: &[Setting]) -> String {
    let mut out = format!("# {}: what makes pictures, video and sound for you.\n#\n# A slot has one or more entries, each with a name of your own. use says which one is the usual one.\n#\n", File::Models.name());
    for s in list.iter().filter(|s| s.name.starts_with(word()) && s.name.ends_with(USE)) { out += &format!("#   {:8} {}\n", s.name.split('.').nth(1).unwrap_or_default(), s.about.split(':').next().unwrap_or_default()); }
    out += "#\n# An entry has exactly one of url, comfy and run. In it can stand:\n#\n";
    for s in list { if let Some(n) = s.name.strip_prefix("models.*.*.") { out += &format!("#   {n:12} {} It takes {}.\n", s.about, s.kind.takes()); } }
    out += &format!("#\n# Strobe fills in {{{}}}. A field that it knows nothing for is not sent.\n", web::WORDS.join("}, {"));
    out + EXAMPLES
}

const EXAMPLES: &str = r#"#
# A web address:
#
# image:
#   use: drawings
#   drawings:
#     url: https://api.example.com/v1/images
#     model: some-image-model
#     key: example                       # a name in keys.yaml
#     send:
#       model: "{model}"
#       prompt: "{prompt}"
#       n: "{count}"
#       size: "{width}x{height}"
#     result: data.*.b64_json
#
# A web address that answers with a number first:
#
# video:
#   clips:
#     url: https://api.example.com/v1/videos
#     key: example
#     send: { prompt: "{prompt}", seconds: "{seconds}" }
#     later:
#       id: id
#       ask: https://api.example.com/v1/videos/{id}
#       done: status = finished
#       failed: status = failed
#       why: error.message
#     result: output.url
#
# A program on this computer, and ComfyUI:
#
# cutout:
#   mine:
#     run: [python3, /home/me/tools/cutout.py]
#   at-home:
#     comfy: http://127.0.0.1:8188
#     workflow: cutout.json              # beside this file
#     fill: { images: [12.image] }
"#;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::SETTINGS;

    #[test]
    fn each_slot_has_its_setting() { for s in slots() { assert!(SETTINGS.iter().any(|o| o.name == format!("models.{s}.use")), "{s}"); } }
}
