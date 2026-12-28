//! Finds a project's code, follows the imports and puts the modules in order.
use crate::strip::{Code, Wrong, read, wrong};
use std::collections::{BTreeMap, BTreeSet, HashSet, VecDeque};
use strobe_core::Project;
use strobe_game::apart;
use strobe_game::quick::{TEST_END, TEST_MODULES};
use strobe_player::names::{both, is_scene};

/// One file as JavaScript. `needs` names the project's modules it imports, not "strobe".
#[derive(Clone, Debug, PartialEq)]
pub struct Module { pub name: String, pub code: String, pub needs: Vec<String> }

/// All code of a project. A module comes after those it needs. `classes` leads from the path of a clip or scene to the
/// module with its class. With anything in `wrong`, the rest is not whole: files with mistakes are missing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Program { pub modules: Vec<Module>, pub classes: BTreeMap<String, String>, pub wrong: Vec<Wrong> }

/// A file that could be read: its module, and the place of the word for each one it needs.
struct File { path: String, module: Module, places: Vec<(String, Wrong)> }

/// The code of the game, without its tests.
pub fn program(project: &Project) -> Program { gather(project, false) }

/// The same with its rule tests. Those may import some modules of Node, which strobe-game brings, and "strobe/test".
pub fn with_tests(project: &Project) -> Program { gather(project, true) }

/// Whether a file holds rule tests, or helps those that do.
pub(crate) fn is_rules(path: &str) -> bool { path.ends_with(TEST_END) && ["tests/", "logic/"].iter().any(|f| path.starts_with(f)) }

fn gather(project: &Project, tests: bool) -> Program {
    let files = project.list(usize::MAX);
    let there: BTreeSet<&str> = files.iter().map(|f| f.path.as_str()).collect();
    let code: BTreeSet<&str> = files.iter().filter(|f| f.kind == "code" && !f.path.ends_with(".d.ts")).map(|f| f.path.as_str()).collect();
    let mut out = Program::default();
    let mut left: VecDeque<String> = code.iter().filter(|p| if is_test(p) { tests && is_rules(p) } else { p.starts_with("logic/") || !owners(p, &there).is_empty() }).map(|p| p.to_string()).collect();
    let mut seen: HashSet<String> = left.iter().cloned().collect();
    let mut done: BTreeMap<String, File> = BTreeMap::new();
    while let Some(path) = left.pop_front() {
        let source = match project.read(&path) { Ok((text, _)) => text, Err(e) => { out.wrong.push(wrong(&path, "", 0, e)); continue } };
        let Code { mut text, words, takes, default } = match read(&path, &source) { Ok(c) => c, Err(e) => { out.wrong.extend(e); continue } };
        let name = stem(&path).to_owned();
        for owner in owners(&path, &there) {
            match default {
                Some((_, true)) => { out.classes.insert(owner, name.clone()); }
                _ => out.wrong.push(wrong(&path, &text, default.map_or(0, |d| d.0), needs_class(&owner))),
            }
        }
        let mut module = Module { name: name.clone(), code: String::new(), needs: vec![] };
        let (mut places, mut changes) = (vec![], vec![]);
        let is_rules = tests && is_rules(&path);
        if is_rules {
            for (at, module, name) in takes {
                let Some((_, names)) = TEST_MODULES.iter().find(|m| m.0 == module) else { continue };
                if !names.contains(&name.as_str()) { out.wrong.push(wrong(&path, &text, at, format!("{module}'s {name} is not here. These are: {}.", names.iter().filter(|n| **n != "default").copied().collect::<Vec<_>>().join(", ")))); }
            }
        }
        for (place, word) in words.into_iter().filter(|w| w.1 != "strobe" && !(is_rules && TEST_MODULES.iter().any(|m| m.0 == w.1))) {
            if is_rules && (word.starts_with("node:") || word.starts_with("strobe/")) {
                out.wrong.push(wrong(&path, &text, place.start, format!("{word} is not here. A test can import {} and strobe.", TEST_MODULES.iter().map(|m| m.0).collect::<Vec<_>>().join(", "))));
                continue
            }
            match find(project, &path, &word, &code, &there) {
                Ok(file) => {
                    let need = stem(&file).to_owned();
                    if seen.insert(file.clone()) { left.push_back(file); }
                    if !module.needs.contains(&need) { module.needs.push(need.clone()); places.push((need.clone(), wrong(&path, &text, place.start, String::new()))); }
                    changes.push((place, format!("{:?}", format!("strobe:{need}"))));
                }
                Err(says) => out.wrong.push(wrong(&path, &text, place.start, says)),
            }
        }
        // From the back, so the places in front stay right.
        for (place, new) in changes.into_iter().rev() { text.replace_range(place, &new); }
        module.code = text;
        if let Some(other) = done.get(&name) { out.wrong.push(wrong(&path, "", 0, format!("{} has the same name. Give one of them another.", other.path))); continue }
        done.insert(name, File { path, module, places });
    }
    let mut order = Order { files: &done, on: vec![], seen: HashSet::new(), names: vec![], wrong: vec![] };
    for name in done.keys() { order.put(name); }
    let Order { names, wrong, .. } = order;
    out.wrong.extend(wrong);
    out.wrong.sort();
    // A clip that is there twice needs its class once.
    out.wrong.dedup();
    out.modules = names.iter().filter_map(|n| done.remove(n)).map(|f| f.module).collect();
    out
}

fn is_test(path: &str) -> bool { path.ends_with(".test.ts") || path.ends_with(".test.js") }

/// A path without the ending of code.
fn stem(path: &str) -> &str { path.strip_suffix(".ts").or_else(|| path.strip_suffix(".js")).unwrap_or(path) }

/// The clip or scene that a file holds the class of: the one beside it with the same name.
fn owners(path: &str, there: &BTreeSet<&str>) -> Vec<String> {
    let Some(stem) = path.strip_suffix(".ts").filter(|p| p.starts_with("library/") || p.starts_with("scenes/")) else { return vec![] };
    ["clip", "scene"].iter().flat_map(|what| both(stem, what)).filter(|p| there.contains(p.as_str())).collect()
}

/// "library/play button.clip.yaml" needs a class PlayButton.
fn needs_class(owner: &str) -> String {
    let base = if is_scene(owner) { "Scene" } else { "Clip" };
    let file = owner.rsplit('/').next().unwrap_or(owner).split('.').next().unwrap_or("");
    let mut name: String = file.split(|c: char| !c.is_alphanumeric()).flat_map(|w| { let mut c = w.chars(); c.next().into_iter().flat_map(char::to_uppercase).chain(c).collect::<Vec<_>>() }).collect();
    if !name.starts_with(char::is_alphabetic) { name = format!("{base}{name}"); }
    format!("needs: export default class {name} extends {base}")
}

/// The file that a word in an import means, or what is wrong with it.
fn find(project: &Project, from: &str, word: &str, code: &BTreeSet<&str>, there: &BTreeSet<&str>) -> Result<String, String> {
    if !matches!(word, "." | "..") && !["./", "../", "/"].iter().any(|s| word.starts_with(s)) { return Err("Strobe has no packages. Put the code in logic/ and import it from there.".into()) }
    let outside = || format!("\"{word}\" is outside the project.");
    if word.starts_with('/') { return Err(outside()) }
    let mut parts: Vec<&str> = from.split('/').collect();
    parts.pop();
    for part in word.split('/') {
        match part { "" | "." => {} ".." => { parts.pop().ok_or_else(outside)?; } p => parts.push(p) }
    }
    let path = parts.join("/");
    let bare = stem(&path);
    let folder = if path.is_empty() { String::new() } else { format!("{path}/") };
    // A word that ends in / or . is a folder.
    let only_folder = matches!(word.rsplit('/').next(), Some("" | "." | ".."));
    let mut ways = if only_folder { vec![] } else { vec![path.clone(), format!("{bare}.ts"), format!("{bare}.js"), format!("{path}.ts"), format!("{path}.js"), format!("{path}.tsx"), format!("{path}.jsx")] };
    ways.extend([format!("{folder}index.ts"), format!("{folder}index.js")]);
    if let Some(file) = ways.iter().find(|w| code.contains(w.as_str())) { return Ok(file.clone()) }
    // A link that leads out.
    if ways.iter().any(|w| project.resolve(w).is_err()) { return Err(outside()) }
    if there.contains(path.as_str()) { return Err(format!("{word} is no code. Only .ts and .js files can be imported.")) }
    // The nearest name, where at least one letter is the same.
    let near = code.iter().filter(|f| **f != from && !is_test(f)).flat_map(|f| [Some(stem(f)), stem(f).strip_suffix("/index")]).flatten()
        .map(|name| (apart(&name.to_lowercase(), &bare.to_lowercase()), apart(name, bare), name))
        .filter(|(d, _, name)| *d <= 2 && *d < name.rsplit('/').next().unwrap_or("").chars().count()).min();
    Err(match near { Some((_, _, name)) => format!("{word} does not exist. Did you mean {}?", way(from, name)), None => format!("{word} does not exist.") })
}

/// How a file writes the way to a module.
fn way(from: &str, to: &str) -> String {
    let (mut a, mut b): (Vec<_>, Vec<_>) = (from.split('/').collect(), to.split('/').collect());
    a.pop();
    let same = a.iter().zip(&b[..b.len() - 1]).take_while(|(a, b)| a == b).count();
    let up = a.len() - same;
    b.drain(..same);
    format!("{}{}", if up == 0 { "./".into() } else { "../".repeat(up) }, b.join("/"))
}

/// Puts each module after those it needs, and finds the rings.
struct Order<'a> { files: &'a BTreeMap<String, File>,
    /// The way from the first module to the one we are at.
    on: Vec<&'a str>,
    seen: HashSet<&'a str>, names: Vec<String>, wrong: Vec<Wrong> }

impl<'a> Order<'a> {
    fn put(&mut self, name: &'a str) {
        let Some(file) = self.files.get(name) else { return };
        if let Some(i) = self.on.iter().position(|n| *n == name) { self.ring(i); return }
        if !self.seen.insert(name) { return }
        self.on.push(name);
        for need in &file.module.needs { self.put(need); }
        self.on.pop();
        self.names.push(name.to_owned());
    }

    fn ring(&mut self, from: usize) {
        let ring = &self.on[from..];
        let next = ring.get(1).unwrap_or(&ring[0]);
        let Some((_, place)) = self.files.get(ring[0]).and_then(|f| f.places.iter().find(|(n, _)| n == next)) else { return };
        let says = match ring {
            [one] => format!("{one} imports itself."),
            [before @ .., last] => format!("{} and {last} import each other. If it is only for types, write import type.", before.join(", ")),
            [] => return,
        };
        self.wrong.push(Wrong { says, ..place.clone() });
    }
}
