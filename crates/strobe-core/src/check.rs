//! Finds what is wrong in a project: broken scenes, missing files, links to nowhere, files in the wrong folder.
use crate::{maps, pins, script, settings, yaml};
use crate::project::{Entry, FONT, NO_FONT, Project, STYLES, fonts_of, read_art, read_font, read_picture, usual_styles, within};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use strobe_game::near;
use strobe_player::{Library, text::{self, Fit}, names::{both, stem}, Kind, Scene, Setting, Shape, Type, format::every, settings::{self as filling, reachable, reserved}, tween::shapes_at, words::{Names, Piece, pieces}};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Finding { pub path: String,
    /// The line in a document, a play script or settings, from 1.
    pub line: Option<u32>,
    pub says: String }

impl std::fmt::Display for Finding {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self.line { Some(n) => write!(f, "{}:{n}: {}", self.path, self.says), None => write!(f, "{}: {}", self.path, self.says) }
    }
}

/// Everything that is wrong, by path.
pub fn check(project: &Project) -> Vec<Finding> {
    let files = project.list(usize::MAX);
    let mut out = vec![];
    let mut say = |path: &str, line: Option<u32>, says: String| out.push(Finding { path: path.into(), line, says });
    let there: HashSet<&str> = files.iter().map(|f| f.path.as_str()).collect();
    let small: HashMap<String, &str> = files.iter().map(|f| (f.path.to_lowercase(), f.path.as_str())).collect();
    // What is wrong with a file that a scene or clip names, if anything.
    let missing = |name: &str| -> Option<String> {
        if there.contains(name) { return None }
        if let Some(f) = small.get(&name.to_lowercase()) { return Some(format!("uses {name}, but the file is called {f}")) }
        match project.info(name) { Ok(_) => None, Err(e) if e.contains("outside") => Some(format!("uses {name}, which is outside the project")), Err(_) => Some(format!("uses {name}, which does not exist")) }
    };
    let (mut art, mut pictures) = (BTreeSet::new(), BTreeSet::new());
    let mut scenes: BTreeMap<&str, (&str, Scene)> = BTreeMap::new();
    for f in files.iter().filter(|f| matches!(f.kind, "scene" | "clip")) {
        match project.scene(&f.path) { Ok((s, _)) => { scenes.insert(&f.path, (f.kind, s)); } Err(e) => say(&f.path, None, e) }
    }
    let mut twins: BTreeMap<(&str, &str), Vec<&str>> = BTreeMap::new();
    for f in files.iter().filter(|f| matches!(f.kind, "scene" | "clip")) { twins.entry((f.kind, stem(&f.path))).or_default().push(&f.path); }
    for ((kind, _), same) in twins.iter().filter(|t| t.1.len() > 1) { say(same[0], None, format!("{} are the same {kind} twice. Keep one.", same.join(" and "))); }
    for (path, (_, scene)) in &scenes {
        let (wrong, words) = fillings(scene, |clip| scenes.get(clip).map(|(_, s)| s));
        for e in wrong.into_iter().chain(names(path, scene)) { say(path, None, e); }
        for name in scene.art().chain(scene.pictures()).chain(scene.clips()).chain(scene.maps()).chain(scene.sounds()).filter(|n| !words.contains(n)).collect::<BTreeSet<_>>() {
            if let Some(e) = missing(name) { say(path, None, e); }
        }
        art.extend(scene.art().filter(|n| missing(n).is_none()).map(str::to_owned));
        pictures.extend(scene.pictures().filter(|n| missing(n).is_none()).map(str::to_owned));
    }
    // What a tile shows, or an object: the same questions as for an instance in a scene.
    let mut shown = |scene: &Scene| -> BTreeSet<String> {
        let (mut wrong, words) = fillings(scene, |clip| scenes.get(clip).map(|(_, s)| s));
        let who = scene.name.as_str();
        wrong.extend(scene.art().chain(scene.pictures()).chain(scene.clips()).chain(scene.maps()).chain(scene.sounds()).filter(|n| !words.contains(n)).filter_map(|n| Some(format!("{who} {}", missing(n)?))));
        art.extend(scene.art().filter(|n| missing(n).is_none()).map(str::to_owned));
        pictures.extend(scene.pictures().filter(|n| missing(n).is_none()).map(str::to_owned));
        wrong
    };
    let mut sets = HashMap::new();
    for f in files.iter().filter(|f| f.kind == "tiles") {
        match project.tiles(&f.path) {
            Ok((set, _)) => { for e in maps::tiles_wrong(&set, &mut shown) { say(&f.path, None, e); } sets.insert(f.path.as_str(), set); }
            Err(e) => say(&f.path, None, e),
        }
    }
    let mut casts = HashMap::new();
    for f in files.iter().filter(|f| f.kind == "map") {
        let text = match project.read(&f.path) { Ok((t, _)) => t, Err(e) => { say(&f.path, None, e); continue } };
        match maps::open(&text) {
            Err(w) => say(&f.path, Some(w.line as u32), w.says),
            Ok((map, tree)) => {
                if let Some(e) = missing(&map.tiles) { say(&f.path, maps::line(&text, &tree, &["tiles"]), e); }
                for (line, e) in maps::wrong(&map, sets.get(map.tiles.as_str()), &text, &tree, &mut shown) { say(&f.path, line, e); }
                casts.insert(f.path.as_str(), maps::cast(&map, sets.get(map.tiles.as_str())));
            }
        }
    }
    let within = within(&scenes.iter().map(|(path, (_, s))| (*path, s)).chain(casts.iter().map(|(path, s)| (*path, s))).collect());
    for name in scenes.iter().filter(|(_, (kind, _))| *kind == "clip").map(|(path, _)| *path) {
        let (mut left, mut seen) = (vec![name], HashSet::new());
        while let Some(n) = left.pop() { left.extend(within.get(n).into_iter().flatten().map(String::as_str).filter(|n| seen.insert(*n))); }
        if seen.contains(name) { say(name, None, "is inside itself".into()); }
    }
    for name in art { if let Err(e) = read_art(project, &name) { say(&name, None, e); } }
    for name in pictures { if let Err(e) = read_picture(project, &name) { say(&name, None, e); } }
    for f in files.iter().filter(|f| f.kind == "doc") {
        let text = match project.read(&f.path) { Ok((t, _)) => t, Err(e) => { say(&f.path, None, e); continue } };
        for (line, name) in links(&text) { if !leads(&files, &name) { say(&f.path, Some(line), format!("[[{name}]] leads nowhere")); } }
    }
    for f in files.iter().filter(|f| f.path.starts_with("tests/") && script::is(&f.path)) {
        match project.read(&f.path) { Ok((text, _)) => for w in script::read(&text, &files).err().into_iter().flatten() { say(&f.path, Some(w.line), w.says); }, Err(e) => say(&f.path, None, e) }
    }
    // Once for all of them.
    if let Some(f) = files.iter().find(|f| f.path.starts_with("tests/") && f.path.ends_with(script::OLD)) { say(&f.path, None, "play scripts are YAML now. strobe to-yaml changes them over.".into()); }
    // The styles of texts. Without a file of them, those of a new project count, with their font.
    let (styles, own) = match project.styles() {
        Ok(Some((styles, wrong))) => { for w in wrong { say(STYLES, Some(w.line as u32), w.says); } (styles, true) }
        Ok(None) => (usual_styles(), false),
        Err(w) => { say(STYLES, Some(w.line as u32), w.says); (usual_styles(), false) }
    };
    let source = if own { project.read(STYLES).map(|t| t.0).unwrap_or_default() } else { String::new() };
    let mut fonts = BTreeSet::new();
    for (i, s) in styles.list.iter().enumerate().filter(|_| own) {
        for (n, name) in s.letters.fonts().enumerate() {
            let field = if s.letters.font.is_some() && n == 0 { "font" } else { "also" };
            match missing(name) { Some(e) => say(STYLES, yaml::line(&source, &["styles", &i.to_string(), field]).map(|n| n as u32), format!("The style {} {e}", s.name)), None => { fonts.insert(name.to_owned()); } }
        }
    }
    let library = Library { styles, ..Default::default() };
    for (path, (_, scene)) in &scenes {
        for s in scene.texts().collect::<Vec<_>>() { if let Some(l) = &s.letters { for e in l.fonts().filter_map(&missing).collect::<BTreeSet<_>>() { say(path, None, format!("{} {e}", s.id)); } } }
        fonts.extend(fonts_of(&library.styles, scene.texts()));
    }
    for name in &fonts {
        let read = match read_font(project, name) { Err(_) if !own && name == FONT.0 && !there.contains(name.as_str()) => Ok(FONT.1.into()), r => r };
        match read { Ok(b) => if !library.fonts().add(name, b) { say(name, None, NO_FONT.into()); }, Err(e) => if missing(name).is_none() { say(name, None, e); } }
    }
    for (path, (_, scene)) in &scenes {
        let values = filling::of(scene, &Default::default());
        let (mut unknown, mut lacks) = (BTreeSet::new(), BTreeMap::<&str, BTreeSet<char>>::new());
        for s in scene.texts() {
            unknown.extend(shows(s, scene, &library.names));
            let style = s.style.as_deref().unwrap_or(text::USUAL);
            if s.style.is_some() && library.styles.find(style).is_none() { unknown.insert(format!("{} uses the style {style}, which {STYLES} does not have", s.id)); }
            if let Some(l) = library.lay_with(&Shape { fit: Fit::Line, ..s.clone() }, &values) && !l.missing.is_empty() { lacks.entry(style).or_default().extend(&l.missing); }
        }
        for e in unknown { say(path, None, e); }
        for (style, chars) in lacks { say(path, None, format!("the fonts of the style {style} do not have {}. Add a font that does to its \"also\"", chars.iter().map(char::to_string).collect::<Vec<_>>().join(" "))); }
    }
    // Settings beside a sound or a song. In references/ anything may lie.
    for f in files.iter().filter(|f| !f.path.starts_with("references/")) {
        let Some(of) = f.path.strip_suffix(".yaml").filter(|of| Project::beside(of).is_some()) else { continue };
        if !there.contains(of) { say(&f.path, None, format!("holds the settings of {}, which does not exist", of.rsplit('/').next().unwrap_or(of))); }
        // What stands beside a song is not a sound's.
        else if crate::project::kind(of) == "sound" && let Err(w) = project.tuned(of) { say(&w.path, w.line, w.says); }
    }
    for f in pins::all(project).1 { say(&f.path, f.line, f.says); }
    // Yours are not the project's business.
    for f in settings::in_project(project) { say(&f.path, f.line, f.says); }
    for f in &files { if let Some(e) = misplaced(f, &there) { say(&f.path, None, e); } }
    // Folders count too: on Windows and Mac, Docs and docs are one.
    let mut names: BTreeMap<String, BTreeSet<&str>> = BTreeMap::new();
    for f in &files {
        for end in f.path.match_indices('/').map(|(i, _)| i).chain([f.path.len()]) { names.entry(f.path[..end].to_lowercase()).or_default().insert(&f.path[..end]); }
    }
    for same in names.values().filter(|s| s.len() > 1) {
        // Names inside two such folders differ in the folder only, which is said once.
        let ends: BTreeSet<&str> = same.iter().map(|p| p.rsplit('/').next().unwrap_or(p)).collect();
        if ends.len() < 2 { continue }
        let mut same = same.iter();
        let first = same.next().unwrap_or(&"");
        for other in same { say(other, None, format!("differs from {first} only in capital letters")); }
    }
    out.sort();
    out
}

/// What is wrong with the values that a text shows: a name that nobody knows, or one of a setting that is no words.
fn shows(s: &Shape, scene: &Scene, names: &Names) -> BTreeSet<String> {
    let can = |s: &&Setting| !matches!(s.kind, Type::Picture | Type::Clip | Type::Sound);
    pieces(s.text.as_deref().unwrap_or_default()).into_iter().filter_map(|p| {
        let Piece::Value { name, .. } = p else { return None };
        match scene.settings.iter().find(|o| o.name == name) {
            Some(o) if can(&o) => None,
            Some(o) => Some(format!("the text {} shows {{{name}}}, which is a {}. A text shows only text, number, yesno, color and choice", s.id, o.kind.word())),
            None if names.contains_key(name) => None,
            None => {
                let meant = near(name, scene.settings.iter().filter(can).map(|o| o.name.as_str()).chain(names.keys().map(String::as_str)));
                Some(format!("the text {} shows {{{name}}}, but there is no such setting.{}", s.id, meant.map_or(String::new(), |n| format!(" Did you mean {{{n}}}?"))))
            }
        }
    }).collect()
}

/// What is wrong with what a scene or clip fills in on its instances. Also the values that are words there, which are
/// no files, however they end.
fn fillings<'a>(scene: &'a Scene, clip: impl Fn(&str) -> Option<&'a Scene>) -> (BTreeSet<String>, HashSet<&'a str>) {
    let (mut wrong, mut words) = (BTreeSet::new(), HashSet::new());
    for s in scene.instances() {
        let Some((src, of)) = s.src.as_deref().and_then(|src| Some((src, clip(src)?))) else { continue };
        let (who, what) = (s.name.as_ref().unwrap_or(&s.id), src.rsplit('/').next().unwrap_or(src).split('.').next().unwrap_or(src));
        let find = |name: &str| -> Option<&'a Setting> { of.settings.iter().find(|o| o.name == name) };
        let none = |name: &str| format!("{who} sets {name}, but {what} has no such setting");
        for (name, value) in &s.set {
            match find(name) {
                None => { wrong.insert(none(name)); }
                Some(o) if !o.takes(value) => { wrong.insert(format!("{who} sets {name} to {value}, but in {what} it has to be {}", o.wants())); }
                Some(o) => if matches!(o.kind, Type::Text | Type::Choice) { words.extend(value.as_str()); }
            }
        }
        for (name, from) in s.tie.iter().filter_map(|(part, from)| Some((part.strip_prefix("set.")?, from))) {
            match (find(name), scene.settings.iter().find(|o| o.name == *from)) {
                (None, _) => { wrong.insert(none(name)); }
                (Some(a), Some(b)) if a.kind != b.kind => { wrong.insert(format!("{who} ties {name} to {from}, which is a {}, but in {what} it is a {}", b.kind.word(), a.kind.word())); }
                _ => {}
            }
        }
    }
    (wrong, words)
}

/// The options that something shows for: a setting and one of what it can be.
type Shows = Vec<(String, String)>;

/// The instances with a name, at every depth: id, name and what they show for.
fn instances(shapes: &[Shape], around: &Shows, out: &mut Vec<(String, String, Shows)>) {
    for s in shapes {
        let mut shows = around.clone();
        if let Some((a, b)) = s.tie.get("show").and_then(|t| t.split_once('=')) { shows.push((a.into(), b.into())); }
        instances(&s.inside, &shows, out);
        if s.kind == Kind::Clip && let Some(n) = &s.name { out.push((s.id.clone(), n.clone(), shows)); }
    }
}

/// What code could not reach by name in a scene or clip, or would take for something else.
fn names(path: &str, scene: &Scene) -> BTreeSet<String> {
    let file = path.rsplit('/').next().unwrap_or(path).split('.').next().unwrap_or(path);
    let taken = |what: &str, name: &str| format!("The {what} {name} in {file} has the name of something every clip has. Choose another name.");
    let mut wrong: BTreeSet<String> = scene.settings.iter().filter(|s| reserved(&s.name)).map(|s| taken("setting", &s.name)).collect();
    wrong.extend(scene.instances().filter_map(|s| s.name.as_deref()).filter(|n| reserved(n)).map(|n| taken("instance", n)));
    // Something new shows on a key, or on the frame after one when it fades in.
    let named: Vec<_> = scene.layers.iter().filter(|l| l.keys.iter().any(|k| every(&k.shapes).any(|s| s.kind == Kind::Clip && s.name.is_some()))).collect();
    let frames: BTreeSet<u32> = named.iter().flat_map(|l| &l.keys).flat_map(|k| [Some(k.at), k.tween.map(|_| k.at + 1)]).flatten().filter(|f| *f <= scene.length).collect();
    let mut twice = BTreeSet::new();
    for frame in frames {
        let mut met: HashMap<String, Vec<(&str, String, Shows)>> = HashMap::new();
        for l in &named {
            let mut all = vec![];
            instances(&shapes_at(l, frame), &vec![], &mut all);
            for (id, name, shows) in all.into_iter().filter(|a| reachable(&a.1)) {
                let others = met.entry(name.clone()).or_default();
                // The same id on the same layer is one thing that moves into a group or out of one. Two that show for
                // different options of one choice are never there together.
                let clash = others.iter().any(|o| (o.0, &o.1) != (l.id.as_str(), &id) && !o.2.iter().any(|(s, a)| shows.iter().any(|(t, b)| s == t && a != b)));
                others.push((l.id.as_str(), id, shows));
                if clash && twice.insert(name.clone()) {
                    wrong.insert(format!("Two instances are called {name} on frame {frame}. Code reaches only the one in front. Give one another name."));
                }
            }
        }
    }
    wrong
}

/// Checks a project in the background, over and over, for whoever asks.
pub struct Checker { project: Project, last: Arc<Mutex<Last>>, work: Option<JoinHandle<()>>, pause: Duration }
#[derive(Default)]
struct Last { found: Option<Vec<Finding>>,
    /// The files as they were, to see whether anything changed since.
    files: u64,
    took: Duration, ended: Option<Instant> }

impl Checker {
    pub fn new(project: Project) -> Self { Checker { project, last: Default::default(), work: None, pause: Duration::from_secs(2) } }

    /// What was found last, None before the first check is done, and whether a newer check is running.
    /// Never waits. Starts a check when the last one is a while ago, longer for a project that takes long.
    pub fn ask(&mut self) -> (Option<Vec<Finding>>, bool) {
        let mut busy = self.work.as_ref().is_some_and(|w| !w.is_finished());
        let last = self.last.lock().unwrap_or_else(|e| e.into_inner());
        if !busy && last.ended.is_none_or(|t| t.elapsed() >= self.pause.max(last.took * 10)) {
            let (project, last) = (self.project.clone(), self.last.clone());
            self.work = std::thread::Builder::new().name("strobe-check".into()).spawn(move || {
                let start = Instant::now();
                let files = trace(&project);
                let known = { let l = last.lock().unwrap_or_else(|e| e.into_inner()); l.found.is_some() && l.files == files };
                let found = (!known).then(|| check(&project));
                let mut l = last.lock().unwrap_or_else(|e| e.into_inner());
                if found.is_some() { l.found = found; }
                (l.files, l.took, l.ended) = (files, start.elapsed(), Some(Instant::now()));
            }).ok();
            busy = self.work.is_some();
        }
        (last.found.clone(), busy)
    }
}

/// A number that changes when a file is added, removed or written.
fn trace(project: &Project) -> u64 {
    let mut h = DefaultHasher::new();
    for f in project.list(usize::MAX) { f.path.hash(&mut h); project.stamp(&f.path).unwrap_or_default().hash(&mut h); }
    pins::trace(project).hash(&mut h);
    h.finish()
}

/// The [[links]] in a document with their lines, without a "|label" or "#heading". Code is left alone.
fn links(text: &str) -> Vec<(u32, String)> {
    let mut out = vec![];
    let mut fence: Option<(char, usize)> = None;
    for (n, line) in text.lines().enumerate() {
        let start = line.trim_start_matches([' ', '\t', '>']);
        let mark = start.chars().next().filter(|c| matches!(c, '`' | '~'));
        let long = mark.map_or(0, |m| start.chars().take_while(|c| *c == m).count());
        match (fence, mark) {
            (Some((m, l)), _) => { if mark == Some(m) && long >= l && start[long..].trim().is_empty() { fence = None; } continue }
            // Three marks with another one further on are code within the line.
            (None, Some(m)) if long >= 3 && !(m == '`' && start[long..].contains('`')) => { fence = Some((m, long)); continue }
            _ => {}
        }
        let line = without_code(line);
        let mut rest = line.as_str();
        while let Some(i) = rest.find("[[") {
            rest = &rest[i + 2..];
            let Some(end) = rest.find("]]") else { break };
            // A [[ inside is where the link really starts.
            if rest[..end].contains('[') { continue }
            let name = rest[..end].split(['|', '#']).next().unwrap_or("").trim();
            // [[#heading]] stays on the page.
            if !name.is_empty() { out.push((n as u32 + 1, name.to_owned())); }
            rest = &rest[end + 2..];
        }
    }
    out
}

/// A line without what stands between backticks.
fn without_code(line: &str) -> String {
    let (mut out, mut rest) = (String::new(), line);
    while let Some(i) = rest.find('`') {
        let long = rest[i..].bytes().take_while(|b| *b == b'`').count();
        let after = &rest[i + long..];
        // It ends at the next run of as many backticks.
        let (mut at, mut end) = (0, None);
        while let Some(j) = after[at..].find('`') {
            let run = after[at + j..].bytes().take_while(|b| *b == b'`').count();
            if run == long { end = Some(at + j + run); break }
            at += j + run;
        }
        out += &rest[..i];
        // A space, so what stood on both sides does not become a link.
        match end { Some(e) => { out.push(' '); rest = &after[e..]; } None => rest = after }
    }
    out + rest
}

/// Whether a link finds a file, the way the window looks for it: a document's name, with or without
/// its folder and ".md". Other files need their whole name.
fn leads(files: &[Entry], name: &str) -> bool {
    let want = name.to_lowercase();
    let page = want.strip_suffix(".md").unwrap_or(&want);
    let is = |path: &str, want: &str| path.strip_suffix(want).is_some_and(|before| before.is_empty() || before.ends_with('/'));
    files.iter().any(|f| { let p = f.path.to_lowercase(); if f.kind == "doc" { is(&p[..p.len() - 3], page) } else { is(&p, &want) } })
}

/// Says where a file belongs, when it is not there. The same rules as in the template's AGENTS.md.
/// references/ may hold anything, and what we do not know is left alone.
fn misplaced(f: &Entry, there: &HashSet<&str>) -> Option<String> {
    let (folder, name) = match f.path.split_once('/') { Some((a, _)) => (a, f.path.rsplit('/').next().unwrap_or("")), None => ("", f.path.as_str()) };
    if folder == "references" { return None }
    let stem = name.split('.').next().unwrap_or("");
    let (what, home): (_, &[&str]) = match f.kind {
        _ if script::is(name) => ("play scripts belong", &["tests"]),
        // README.md, AGENTS.md, LICENSE.md and such explain the folder they are in.
        "doc" if stem.chars().all(|c| !c.is_lowercase()) => return None,
        "doc" => ("documents belong", &["docs", "boards"]),
        "scene" => ("scenes belong", &["scenes"]),
        "clip" => ("clips belong", &["library"]),
        // A frame exported from a scene may lie beside an exported film.
        "image" if folder.is_empty() && name.to_lowercase().ends_with(".png") => return None,
        // art/ is what the Flash import makes.
        "image" => ("pictures belong", &["library", "docs", "boards", "art"]),
        "sound" => ("sounds belong", &["audio", "music"]),
        "music" => ("MIDI files belong", &["music"]),
        "font" => ("fonts belong", &["fonts"]),
        // A finished film may lie in the project's own folder.
        "video" if folder.is_empty() => return None,
        "video" => ("videos belong", &["references"]),
        "model" => ("3D files belong", &["references"]),
        "table" => ("tables belong", &["data", "levels"]),
        "map" => ("maps belong", &["levels"]),
        "tiles" => ("tile sets belong", &["levels"]),
        // Settings of tools, such as vite.config.ts.
        "code" if folder.is_empty() && name.contains(".config.") => return None,
        // Tests of rules, and what helps them. The game never loads them.
        "code" if name.ends_with(".test.ts") => return (!matches!(folder, "tests" | "logic")).then(|| "belongs in tests/".into()),
        "code" if name.ends_with(".test.js") => return Some("tests are TypeScript and end in .test.ts".into()),
        "code" if folder == "tests" => return Some(format!("only tests are in tests/. What helps them is called {stem}.test.ts, and game code belongs in logic/")),
        // The class of a clip or scene lies beside it.
        "code" if matches!(folder, "library" | "scenes") => {
            let (path, end) = f.path.rsplit_once('.').unwrap_or((&f.path, ""));
            let what = if folder == "library" { "clip" } else { "scene" };
            if !["clip", "scene"].iter().flat_map(|what| both(path, what)).any(|p| there.contains(p.as_str())) { return Some(format!("belongs to no {what}. Code of its own goes in logic/.")) }
            return (end != "ts").then(|| format!("the code of a {what} is TypeScript and ends in .ts"));
        }
        "code" => ("game code belongs", &["logic"]),
        "text" if folder == "scenes" && [".json", ".yaml"].iter().any(|e| name.to_lowercase().ends_with(e)) => return Some("scenes end in .scene.yaml or .scene.json, and other data belongs in data/".into()),
        _ => return None,
    };
    if home.contains(&folder) { return None }
    Some(format!("{what} in {}/", home[0]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_in_the_background_and_sees_changes() {
        let dir = std::env::temp_dir().join(format!("strobe-checker-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = Project::create(dir.to_str().unwrap()).unwrap();
        let mut c = Checker::new(p.clone());
        c.pause = Duration::ZERO;
        assert_eq!(c.ask(), (None, true));
        let mut until = |n: usize| (0..500).any(|_| { std::thread::sleep(Duration::from_millis(10)); c.ask().0.is_some_and(|f| f.len() == n) });
        assert!(until(0));
        p.write("docs/a.md", "[[nobody]]", None).unwrap();
        assert!(until(1));
        p.write("docs/a.md", "nobody", None).unwrap();
        assert!(until(0));
        // With a pause, asking again gives the same answer and starts nothing.
        c.pause = Duration::from_secs(60);
        while c.work.as_ref().is_some_and(|w| !w.is_finished()) { std::thread::sleep(Duration::from_millis(5)); }
        assert_eq!(c.ask(), (Some(vec![]), false));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn links_are_found_outside_code() {
        let text = "See [[ball]] and [[docs/sun.md|the sun]].\n`[[no]]` ``a ` [[no]]`` ![[pic.png]] [[#top]] [[hill#top]]\n```md\n[[no]]\n```\n> [[quoted]] lone ` tick [[after]]\n[[ [1, 2] ]] [[open";
        let want = [(1, "ball"), (1, "docs/sun.md"), (2, "pic.png"), (2, "hill"), (6, "quoted"), (6, "after")];
        assert_eq!(links(text), want.map(|(n, l)| (n, l.to_owned())));
    }

    #[test]
    fn everything_has_a_folder() {
        let there = HashSet::from(["library/Ball.clip.json", "library/ui/Button.clip.json", "scenes/level-1.scene.json"]);
        let at = |path: &str| misplaced(&Entry { path: path.into(), kind: crate::project::kind(path) }, &there);
        for good in ["README.md", "CLAUDE.md", "docs/a.md", "docs/art/a.png", "library/hero/README.md", "library/a.svg", "library/Ball.clip.json", "library/hero/Arm.clip.json", "art/1.svg", "scenes/a.scene.json", "audio/a.mp3", "music/a.mid", "music/a.ogg", "data/a.csv", "levels/a.csv", "levels/a.map.yaml", "levels/b/a.tiles.csv", "references/a.map.yaml", "fonts/a.ttf", "fonts/OFL.txt", "references/walk.mp4", "references/a.md", "film.mp4", "film.srt", "film-1.png", "logic/a.ts", "logic/ai/b.js", "library/Ball.ts", "library/ui/Button.ts", "scenes/level-1.ts", "references/old.ts", "vite.config.ts", "strobe.yaml", "levels/a.json", "opencode.json", "art.psd", "tests/a.test.ts", "tests/ai/help.test.ts", "logic/a.test.ts"] { assert_eq!(at(good), None, "{good}"); }
        for (bad, home) in [("notes.md", "docs/"), ("library/ball.md", "docs/"), ("a.scene.json", "scenes/"), ("scenes/Ball.clip.json", "library/"), ("hero.svg", "library/"), ("scenes/hero.png", "library/"), ("library/hit.wav", "audio/"), ("audio/song.mid", "music/"), ("docs/a.ttf", "fonts/"), ("library/walk.mp4", "references/"), ("a.glb", "references/"), ("docs/items.csv", "data/"), ("data/a.map.yaml", "maps belong in levels/"), ("data/a.tiles.csv", "tile sets belong in levels/"), ("data/rules.ts", "logic/"), ("library/Bal.ts", "belongs to no clip. Code of its own goes in logic/."), ("library/Button.ts", "logic/"), ("scenes/level-2.ts", "belongs to no scene. Code of its own goes in logic/."), ("library/Ball.js", "ends in .ts"), ("scenes/one.json", ".scene.json"), ("Docs/a.md", "docs/"), ("library/Ball.test.ts", "belongs in tests/"), ("a.test.ts", "belongs in tests/"), ("tests/help.ts", "called help.test.ts"), ("logic/a.test.js", ".test.ts")] { assert!(at(bad).is_some_and(|s| s.contains(home)), "{bad}"); }
    }
}
