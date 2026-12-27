//! Clips whose frames are looks to choose from, such as the things in a hand: found by what stands on the frames and by
//! what the scripts do, then made into one frame with a setting. All of this works on the finished scenes, so that the
//! list can be followed again later, in files that were changed meanwhile.
use super::clips::{Act, Book, Sort};
use super::names::{Said, Table, Token, tokens};
use super::scripts::many;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::Path;
use strobe_player::{Ease, Key, Kind, Layer, Play, Scene, Setting, Shape, Type, format::{Label, every}, settings::reserved, tween::shapes_at};

pub const LIST: &str = "references/flash/choices.csv";
pub const HEAD: &str = "clip,frames,choice,why,setting,options";
const BETWEEN: &str = " / ";
const LOOK: &str = "look";
/// Nothing is on that frame.
const NONE: &str = "none";
const MAX_SCRIPT: u64 = 8 * 1024 * 1024;

pub type Files = BTreeMap<String, Scene>;

fn stem(path: &str) -> &str { path.rsplit('/').next().unwrap_or(path).trim_end_matches(".clip.json") }

// --- What the scripts do -------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
enum Does { Show, PlayFrom, Play, Stop }

#[derive(Clone, Debug, PartialEq)]
enum To { Frame(u32), Label(String),
    /// It is worked out.
    Any }

#[derive(Clone, Debug)]
struct Call {
    /// The name before the dot. Empty: the timeline that the script stands on.
    who: String, does: Does, to: To,
    /// The clip with this script on its frames.
    on: Option<String>,
    /// The frames, when the script calls a part of its own timeline there and nowhere else.
    at: Vec<u32> }

/// What all scripts together say about timelines, as far as it can be seen in their text.
#[derive(Default)]
pub struct Scripts { calls: Vec<Call>, pub any: bool }

impl Scripts {
    /// One script, or a file with many.
    fn add(&mut self, text: &str, on: Option<&str>, frames: &[u32]) {
        self.any = true;
        let t = tokens(text);
        let name = |i: usize| match t.get(i) { Some(Token::Name(n)) => n.as_str(), _ => "" };
        let sign = |i: usize, c: char| t.get(i) == Some(&Token::Sign(c));
        let mut deep = 0;
        for i in 0..t.len() {
            if sign(i, '{') { deep += 1; }
            if sign(i, '}') { deep -= 1; }
            let does = match name(i) { "gotoAndStop" => Does::Show, "gotoAndPlay" => Does::PlayFrom, "play" => Does::Play, "stop" => Does::Stop, _ => continue };
            if !sign(i + 1, '(') || i > 0 && name(i - 1) == "function" { continue }
            let mut from = i;
            let who = if i > 0 && sign(i - 1, '.') {
                // hand.stop(), this.hand.stop(), hands["left"].stop()
                match (i > 1).then(|| &t[i - 2]) {
                    Some(Token::Name(n)) => { from = i - 2; if n == "this" { String::new() } else { n.clone() } }
                    Some(Token::Sign(']')) if i > 3 && sign(i - 4, '[') => match &t[i - 3] { Token::Text(n) => n.clone(), _ => continue },
                    _ => continue,
                }
            } else { String::new() };
            if from > 1 && sign(from - 1, '.') && name(from - 2) == "this" { from -= 2; }
            let first = from < i && deep == 0 && (from == 0 || sign(from - 1, ';') || sign(from - 1, '}'));
            let to = match (&t.get(i + 2), sign(i + 3, ')')) { (Some(Token::Number(n)), true) if *n >= 1.0 => To::Frame(*n as u32), (Some(Token::Text(l)), true) => To::Label(l.clone()), _ => To::Any };
            self.calls.push(Call { who, does, to, on: on.map(str::to_owned), at: if first { frames.to_vec() } else { vec![] } });
        }
    }

    /// A file that the import made: the scripts of one symbol, each under a line that says where it stood. `clip` is the
    /// file of the clip that it belongs to, when that is known.
    pub fn sheet(&mut self, text: &str, clip: Option<&str>) {
        for part in text.split("\n// ---- ").skip(1) {
            let (head, script) = part.split_once('\n').unwrap_or((part, ""));
            let frames: Vec<u32> = head.split("; ").filter_map(|p| p.strip_prefix("frame ")?.split(',').next()?.parse().ok()).collect();
            // What an instance does to itself is not about the timeline it stands on.
            self.add(script, clip.filter(|_| !head.contains("on a button or an instance")), &frames);
        }
    }

    /// Every .as file in a folder.
    pub fn folder(&mut self, folder: &str) -> Result<(), String> {
        let mut left = vec![Path::new(folder).to_owned()];
        if !left[0].is_dir() { return Err(format!("There is no folder {folder}. --as needs the folder with the .as files.")) }
        while let Some(dir) = left.pop() {
            let mut all: Vec<_> = std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?.flatten().collect();
            all.sort_by_key(|e| e.path());
            for e in all {
                let Ok(kind) = e.file_type() else { continue };
                let path = e.path();
                if kind.is_dir() { left.push(path); continue }
                if !kind.is_file() || !path.extension().is_some_and(|x| x.eq_ignore_ascii_case("as")) || e.metadata().is_ok_and(|m| m.len() > MAX_SCRIPT) { continue }
                let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
                self.add(&letters(&bytes), None, &[]);
            }
        }
        Ok(())
    }

    fn of<'a>(&'a self, names: &'a BTreeSet<String>, does: &'a [Does]) -> impl Iterator<Item = &'a Call> { self.calls.iter().filter(move |c| does.contains(&c.does) && names.contains(&c.who)) }
    /// What a clip's own frames do to it.
    fn own<'a>(&'a self, clip: &'a str, does: &'a [Does]) -> impl Iterator<Item = &'a Call> { self.calls.iter().filter(move |c| c.who.is_empty() && c.on.as_deref() == Some(clip) && does.contains(&c.does)) }
    /// Whether a clip chooses its frame itself, by something it is told.
    fn chooses(&self, clip: &str) -> bool { self.own(clip, &[Does::Show]).any(|c| c.to == To::Any) }
}

/// Old scripts are in UTF-8, in UTF-16 or in the letters of the computer they were written on.
fn letters(b: &[u8]) -> String {
    match b {
        [0xFF, 0xFE, rest @ ..] => String::from_utf16_lossy(&rest.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>()),
        [0xFE, 0xFF, rest @ ..] => String::from_utf16_lossy(&rest.chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect::<Vec<_>>()),
        _ => String::from_utf8_lossy(b).trim_start_matches('\u{FEFF}').to_owned(),
    }
}

/// What the old scripts may call an instance. The import puts "Clip" or a number behind some names.
fn called(name: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::from([name.to_owned()]);
    if let Some(n) = name.strip_suffix("Clip").filter(|n| reserved(n)) { out.insert(n.into()); }
    let bare = name.trim_end_matches(|c: char| c.is_ascii_digit());
    if !bare.is_empty() { out.insert(bare.into()); }
    out
}

// --- Finding them --------------------------------------------------------------------

/// A clip whose frames are, or may be, looks to choose from.
pub struct Found { pub clip: String, pub frames: u32, pub sure: bool, pub why: String, pub options: Vec<String>, names: BTreeSet<String> }

fn instances<'a>(files: &'a Files, clip: &'a str) -> impl Iterator<Item = (&'a String, &'a Shape)> { files.iter().flat_map(move |(f, s)| s.instances().filter(move |i| i.src.as_deref() == Some(clip)).map(move |i| (f, i))) }

/// Looks at every sprite. `paths` are the files of the clips, `named` gives the name of a clip that has one.
pub fn find(book: &Book, paths: &BTreeMap<u16, String>, files: &Files, scripts: &Scripts, named: &dyn Fn(&str) -> Option<String>) -> Vec<Found> {
    let names: BTreeMap<u16, BTreeSet<String>> = paths.iter().map(|(id, p)| (*id, instances(files, p).filter_map(|(_, i)| i.name.as_deref()).flat_map(called).collect())).collect();
    let none = BTreeSet::new();
    let stops = |id: u16| { let l = &book.lines[&id]; l.acts.get(&1) == Some(&Act::Stop) || l.tells.iter().any(|(at, s)| *at == 1 && s.stops && !s.plays) };
    let stands = |id: u16| {
        stops(id) || scripts.of(names.get(&id).unwrap_or(&none), &[Does::Stop, Does::Show]).next().is_some()
    };
    // Which clips move by themselves, or have one in them that does. A movement that a script sets to a frame once is a movement still.
    let mut moving: HashSet<u16> = book.lines.iter().filter(|(id, l)| **id != 0 && book.sorts.get(id) == Some(&Sort::Sprite) && l.frames.len() > 1 && !stops(**id) && (moves(book, **id) || !stands(**id))).map(|(id, _)| *id).collect();
    for id in book.inner_first().0 { if book.on(id).any(|t| moving.contains(&t.what)) { moving.insert(id); } }
    let all: Vec<&Said> = book.lines.values().flat_map(|l| l.tells.iter().map(|t| &t.1).chain(&l.handlers)).chain(&book.classes).collect();

    let mut out = vec![];
    for (id, path) in paths.iter().filter(|(id, _)| book.sorts.get(id) == Some(&Sort::Sprite)) {
        let (Some(line), Some(scene), names) = (book.lines.get(id), files.get(path), &names[id]) else { continue };
        if line.frames.len() < 2 || moves(book, *id) || scene.layers.iter().flat_map(|l| &l.keys).any(|k| k.tween.is_some()) { continue }
        let looks = looks(scene, named);
        if looks.len() < 2 || looks.iter().all(|l| shown(scene, l.from) == shown(scene, 1)) { continue }
        let stands = stands(*id);
        let mut calls: BTreeMap<&str, usize> = BTreeMap::new();
        for c in scripts.of(names, &[Does::Show]) { *calls.entry(&c.who).or_default() += 1; }
        let proven = !calls.is_empty() || scripts.chooses(path);
        // Compiled, only the words are known.
        let weak = names.iter().find(|n| all.iter().any(|s| s.words.contains(*n) && s.words.contains("gotoAndStop")));
        let own = line.tells.iter().any(|t| t.1.goes);
        let played = scripts.of(names, &[Does::Play, Does::PlayFrom]).next().is_some() || scripts.own(path, &[Does::Play, Does::PlayFrom]).next().is_some() || line.tells.iter().any(|t| t.1.plays);
        let alive = book.on(*id).any(|t| moving.contains(&t.what));
        let sure = stands && proven && !played && !alive;
        if !sure && !stands && !proven && weak.is_none() && !own { continue }
        let mut why = if !calls.is_empty() { calls.iter().map(|(n, c)| format!("{n}.gotoAndStop in {}", many(*c, "place"))).collect::<Vec<_>>().join(", ") }
            else if proven { "its own script chooses the frame".into() }
            else if let Some(n) = weak { format!("{n} and gotoAndStop are in one script of the .swf") }
            else if own { "a script on its frames chooses, in the .swf".into() }
            else { "no script found that chooses".into() };
        if !stands { why += "; nothing stops it"; }
        if played { why += "; a script plays it"; }
        if alive { why += "; a clip in it moves by itself"; }
        out.push(Found { clip: path.clone(), frames: line.frames.len() as u32, sure, why, options: looks.into_iter().map(|l| l.name).collect(), names: instances(files, path).filter_map(|(_, i)| i.name.clone()).collect() });
    }
    // Whether these belong together is for the maker to say.
    let mut same: BTreeMap<Vec<String>, Vec<usize>> = BTreeMap::new();
    for (i, f) in out.iter().enumerate() { same.entry(f.options.clone()).or_default().push(i); }
    for (options, who) in same.into_iter().filter(|s| s.1.len() > 1) {
        let mut all: Vec<String> = who.iter().flat_map(|i| if out[*i].names.is_empty() { vec![stem(&out[*i].clip).to_owned()] } else { out[*i].names.iter().cloned().collect() }).collect();
        all.dedup();
        let says = match &all[..] { [a] => format!("{} clips called {a}", who.len()), [a, b] => format!("{a} and {b}"), [a, b, more @ ..] => format!("{a}, {b} and {} more", more.len()), [] => continue };
        for i in who { out[i].why += &format!("; {says} have the same {} options", options.len()); }
    }
    out
}

/// Whether something on this timeline changes its place, its size or its form from one frame to the next.
fn moves(book: &Book, id: u16) -> bool {
    book.lines[&id].frames.windows(2).any(|w| {
        let same = |a: &super::Thing, b: &super::Thing| a.place == b.place && a.ratio == b.ratio;
        w[1].values().any(|b| {
            let before: Vec<_> = w[0].values().filter(|a| a.what == b.what).collect();
            if let Some(a) = before.iter().find(|a| a.serial == b.serial) { return !same(a, b) }
            // Put there anew, but it was there already. One more of it is no movement.
            !before.is_empty() && !before.iter().any(|a| same(a, b)) && before.iter().any(|a| !w[1].values().any(|c| c.what == a.what && same(a, c)))
        })
    })
}

/// One look: the frames it had, and its name.
#[derive(Clone, Debug)]
struct Look { from: u32, to: u32, name: String }

/// What a clip shows on a frame, without the layers that are hidden.
fn shown(scene: &Scene, frame: u32) -> Vec<Shape> { scene.layers.iter().filter(|l| !l.hidden).flat_map(|l| shapes_at(l, frame)).collect() }

fn looks(scene: &Scene, named: &dyn Fn(&str) -> Option<String>) -> Vec<Look> {
    let starts: BTreeSet<u32> = scene.layers.iter().filter(|l| !l.hidden).flat_map(|l| l.keys.iter().map(|k| k.at)).chain(scene.labels.iter().map(|l| l.at)).chain([1]).filter(|f| *f <= scene.length).collect();
    let (mut out, mut last) = (Vec::<Look>::new(), None);
    for from in starts {
        let now = shown(scene, from);
        let label = scene.labels.iter().find(|l| l.at == from).map(|l| l.name.as_str());
        if label.is_none() && last.as_ref() == Some(&now) { continue }
        let name = match (label, &now[..]) {
            (Some(l), _) => l.to_owned(),
            (_, []) => NONE.into(),
            (_, [one]) if one.kind == Kind::Clip => one.src.as_deref().and_then(named).unwrap_or_default(),
            _ => String::new(),
        };
        let name: String = name.replace(['/', '\n', '\r'], "-").trim().into();
        out.push(Look { from, to: scene.length, name: if name.is_empty() { format!("{LOOK}-{from:02}") } else { name } });
        last = Some(now);
    }
    for i in 1..out.len() { out[i - 1].to = out[i].from - 1; }
    let mut taken = HashSet::new();
    for l in &mut out {
        if !taken.insert(l.name.clone()) { l.name = format!("{}-{:02}", l.name, l.from); }
        while !taken.contains(&l.name) && !taken.insert(l.name.clone()) { l.name.push('+'); }
    }
    out
}

/// Whether a word can be the name of a setting.
pub fn fits(word: &str) -> bool { word.starts_with(|c: char| c.is_ascii_alphabetic()) && word.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && !reserved(word) }

/// Which frames each option had, for library.csv: "1 none, 2 rifle, 3-4 knife".
fn frames(looks: &[Look]) -> String { looks.iter().map(|l| if l.from == l.to { format!("{} {}", l.from, l.name) } else { format!("{}-{} {}", l.from, l.to, l.name) }).collect::<Vec<_>>().join(", ") }

/// The way back. An option can have a comma in its name, so they have to be known.
fn read_frames(cell: &str, options: &[String]) -> Option<Vec<Look>> {
    let (mut rest, mut out) = (cell, vec![]);
    for (i, o) in options.iter().enumerate() {
        if i > 0 { rest = rest.strip_prefix(", ")?; }
        let (at, after) = rest.split_once(' ')?;
        let (from, to) = at.split_once('-').unwrap_or((at, at));
        out.push(Look { from: from.parse().ok()?, to: to.parse().ok()?, name: o.clone() });
        rest = after.strip_prefix(o.as_str())?;
    }
    rest.is_empty().then_some(out)
}

/// The clips it was made from, as the list that people change.
pub fn list(found: &[Found]) -> Table {
    let mut t = Table::new(HEAD);
    for f in found { t.add([f.clip.clone(), f.frames.to_string(), if f.sure { "yes" } else { "unsure" }.into(), f.why.clone(), String::new(), f.options.join(BETWEEN)]); }
    t
}

/// The line at the end of the import.
pub fn says(found: &[Found]) -> Option<String> {
    let (sure, all) = (found.iter().filter(|f| f.sure).count(), found.len());
    let more = match all - sure { 0 => format!("They are in {LIST}."), n => format!("{n} more may be: look at {LIST}.") };
    (all > 0).then(|| format!("{} {more}", if sure == 1 { "1 clip is a choice.".into() } else { format!("{sure} clips are choices.") }))
}

// --- Making them ---------------------------------------------------------------------

/// A clip that is to become a choice.
pub struct Want { pub clip: String,
    /// The names of its looks. Empty: as they are found.
    pub options: Vec<String>,
    /// The setting that the clips around it get. Empty: named after the instance.
    pub word: String }

/// All that the work goes on.
pub struct Work<'a> { pub files: &'a mut Files, pub scripts: &'a Scripts, pub named: &'a dyn Fn(&str) -> Option<String>,
    /// Clips that code makes by their name: what is chosen in them is passed no further out.
    pub exported: BTreeSet<String>,
    /// Which choice a setting is for: file and setting, then the clip.
    of: BTreeMap<(String, String), String> }

/// The setting of a clip that is a choice already.
fn look_of(scene: &Scene) -> Option<&Setting> {
    let shows = |s: &Setting| { let start = format!("{}=", s.name); scene.layers.iter().flat_map(|l| &l.keys).flat_map(|k| &k.shapes).any(|g| g.kind == Kind::Group && g.id.starts_with("look-") && g.tie.get("show").is_some_and(|t| t.starts_with(&start))) };
    scene.settings.iter().find(|s| s.kind == Type::Choice && shows(s))
}

fn each(shapes: &mut [Shape], go: &mut dyn FnMut(&mut Shape)) { for s in shapes { go(s); each(&mut s.inside, go); } }
fn all(scene: &mut Scene, go: &mut dyn FnMut(&mut Shape)) { for k in scene.layers.iter_mut().flat_map(|l| &mut l.keys) { each(&mut k.shapes, go); } }

/// A name as one of a setting.
fn setting_name(name: &str) -> String {
    // The import put "Clip" behind the instance's name for the same reason.
    let name = name.strip_suffix("Clip").filter(|n| reserved(n)).unwrap_or(name);
    let n: String = name.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
    let n = if n.starts_with(|c: char| c.is_ascii_alphabetic()) { n } else { format!("{LOOK}{n}") };
    if reserved(&n) { format!("{n}Look") } else { n }
}

impl<'a> Work<'a> {
    pub fn new(files: &'a mut Files, scripts: &'a Scripts, named: &'a dyn Fn(&str) -> Option<String>, exported: BTreeSet<String>) -> Self {
        let mut w = Work { files, scripts, named, exported, of: BTreeMap::new() };
        // What was made before, or by hand.
        for (f, s) in w.files.iter() { if let Some(l) = look_of(s) { w.of.insert((f.clone(), l.name.clone()), f.clone()); } }
        loop {
            let mut new = vec![];
            for (f, s) in w.files.iter() {
                for i in s.instances() {
                    for (part, to) in &i.tie {
                        let Some((src, set)) = i.src.as_ref().zip(part.strip_prefix("set.")) else { continue };
                        if let Some(c) = w.of.get(&(src.clone(), set.into())) && !w.of.contains_key(&(f.clone(), to.clone())) { new.push(((f.clone(), to.clone()), c.clone())); }
                    }
                }
            }
            if new.is_empty() { return w }
            w.of.extend(new);
        }
    }

    pub fn is_choice(&self, clip: &str) -> bool { self.files.get(clip).is_some_and(|s| look_of(s).is_some()) }

    /// Makes choices of these clips. Gives which frame was which option, for the list of all clips.
    pub fn make(&mut self, wants: &[Want]) -> Result<BTreeMap<String, String>, String> {
        let (mut plans, mut told) = (vec![], BTreeMap::new());
        for w in wants {
            let scene = self.files.get(&w.clip).ok_or_else(|| format!("there is no {}", w.clip))?;
            let mut found = looks(scene, self.named);
            if found.len() < 2 { return Err(format!("{} looks the same on all of its frames, so there is nothing to choose", w.clip)) }
            if !w.options.is_empty() {
                right(&w.options, found.len(), &w.clip)?;
                for (l, o) in found.iter_mut().zip(&w.options) { l.name.clone_from(o); }
            }
            let options: Vec<String> = found.iter().map(|l| l.name.clone()).collect();
            let name = (1..).map(|n| if n == 1 { LOOK.to_owned() } else { format!("{LOOK}{n}") }).find(|n| !scene.settings.iter().any(|s| s.name == *n)).unwrap_or_default();
            told.insert(w.clip.clone(), frames(&found));
            plans.push((w, found, name, options));
        }
        // The settings come first, so nothing else takes their names.
        for (w, _, name, options) in &plans {
            self.of.insert((w.clip.clone(), name.clone()), w.clip.clone());
            if let Some(s) = self.files.get_mut(&w.clip) { s.settings.push(choice(name, options, &options[0])); }
        }
        for (w, found, name, _) in &plans { self.connect(w, found, name)?; }
        for (w, found, name, _) in &plans { if let Some(s) = self.files.get_mut(&w.clip) { fold(s, found, name); } }
        Ok(told)
    }

    /// Goes to every instance of a clip and settles what it shows, or who says so.
    fn connect(&mut self, w: &Want, looks: &[Look], look: &str) -> Result<(), String> {
        let clip = w.clip.as_str();
        // The label is one of the clip, which still has them.
        let labels: Vec<Label> = self.files[clip].labels.clone();
        let at = |frame: u32| looks.iter().rposition(|l| l.from <= frame).unwrap_or(0);
        let goes = |to: &To| match to { To::Frame(n) => Some(at(*n)), To::Label(l) => labels.iter().find(|o| o.name == *l).map(|o| at(o.at)), To::Any => None };
        let options: Vec<String> = looks.iter().map(|l| l.name.clone()).collect();
        let alone = self.scripts.chooses(clip);
        let around: BTreeSet<String> = instances(self.files, clip).map(|i| i.0.clone()).collect();
        for file in around {
            let names: BTreeSet<Option<String>> = self.files[&file].instances().filter(|i| i.src.as_deref() == Some(clip)).map(|i| i.name.clone()).collect();
            for name in names {
                let mine = |s: &Shape| s.kind == Kind::Clip && s.src.as_deref() == Some(clip) && s.name == name;
                let first = self.files[&file].instances().find(|i| mine(i)).map_or(0, |i| at(i.first));
                let who = name.as_deref().map(called).unwrap_or_default();
                let calls: Vec<&Call> = self.scripts.of(&who, &[Does::Show]).collect();
                let fixed: Vec<Option<usize>> = calls.iter().map(|c| goes(&c.to)).collect();
                // Each call is about a part that has this name on the timeline the script stands on. Then the frames there say
                // which look comes when, and nobody else does.
                let nearby = !calls.is_empty() && !alone && calls.iter().all(|c| !c.at.is_empty() && c.on.as_ref().and_then(|f| self.files.get(f)).is_some_and(|s| s.instances().any(|i| i.name == name)));
                let mut keyed: Vec<(u32, Option<usize>)> = calls.iter().zip(&fixed).filter(|(c, _)| nearby && c.on.as_ref() == Some(&file)).flat_map(|(c, f)| c.at.iter().map(|a| (*a, *f))).collect();
                keyed.sort_unstable();
                let quiet = nearby && keyed.is_empty();
                let keyed: Vec<(u32, usize)> = keyed.iter().map(|(a, f)| Some((*a, (*f)?))).collect::<Option<_>>().unwrap_or_default();
                let one = fixed.first().copied().flatten().filter(|f| !alone && fixed.iter().all(|o| *o == Some(*f)));
                let scene = self.files.get_mut(&file).ok_or("a file is gone")?;
                if !keyed.is_empty() && key(scene, &mine, &keyed) {
                    for k in scene.layers.iter_mut().flat_map(|l| &mut l.keys) {
                        let now = keyed.iter().rev().find(|c| c.0 <= k.at).map_or(first, |c| c.1);
                        each(&mut k.shapes, &mut |s| if mine(s) { put(s, look, &options, now); });
                    }
                    continue
                }
                let still = one.or_else(|| (name.is_none() && !alone || quiet).then_some(first));
                // In a scene, code reaches the instance itself.
                if still.is_some() || file.ends_with(".scene.json") {
                    all(scene, &mut |s| if mine(s) { let now = still.unwrap_or_else(|| at(s.first)); put(s, look, &options, now); });
                    continue
                }
                let base = if w.word.is_empty() { setting_name(name.as_deref().unwrap_or(stem(clip))) } else { w.word.clone() };
                let to = self.need(&file, &base, clip, &options, first, !w.word.is_empty())?;
                if let Some(scene) = self.files.get_mut(&file) { all(scene, &mut |s| if mine(s) { put(s, look, &options, 0); s.tie.insert(format!("set.{look}"), to.clone()); }); }
                self.pass_on(&file, &to, &base, clip, &options, first, !w.word.is_empty())?;
            }
        }
        Ok(())
    }

    /// Gives a file the setting for a choice, or finds the one it has. `given`: the maker wrote this name for several.
    fn need(&mut self, file: &str, base: &str, clip: &str, options: &[String], first: usize, given: bool) -> Result<String, String> {
        for n in 1.. {
            let name = if n == 1 { base.to_owned() } else { format!("{base}{n}") };
            let scene = self.files.get_mut(file).ok_or("a file is gone")?;
            let Some(old) = scene.settings.iter().find(|s| s.name == name) else {
                scene.settings.push(choice(&name, options, &options[first]));
                self.of.insert((file.into(), name.clone()), clip.into());
                return Ok(name)
            };
            let same = old.kind == Type::Choice && old.options == options;
            if same && (given || self.of.get(&(file.to_owned(), name.clone())).is_some_and(|c| c == clip)) { return Ok(name) }
            if given { return Err(format!("the setting {name} is there in {} already, with other options. Clips that share a word under \"setting\" need the same options in the same order", stem(file))) }
        }
        Err("there is no free name".into())
    }

    /// Lets the clips around a clip say what is chosen in it, out to those that code can reach by themselves.
    #[allow(clippy::too_many_arguments)]
    fn pass_on(&mut self, file: &str, setting: &str, base: &str, clip: &str, options: &[String], first: usize, given: bool) -> Result<(), String> {
        let part = format!("set.{setting}");
        if self.exported.contains(file) || instances(self.files, file).any(|(f, _)| f.ends_with(".scene.json")) { return Ok(()) }
        let around: BTreeSet<String> = instances(self.files, file).filter(|(_, i)| !i.tie.contains_key(&part)).map(|i| i.0.clone()).collect();
        for f in around {
            let to = self.need(&f, base, clip, options, first, given)?;
            if let Some(s) = self.files.get_mut(&f) { all(s, &mut |s| if s.kind == Kind::Clip && s.src.as_deref() == Some(file) { s.tie.entry(part.clone()).or_insert_with(|| to.clone()); }); }
            self.pass_on(&f, &to, base, clip, options, first, given)?;
        }
        Ok(())
    }

    /// A setting and all those further out that say what it is, by file and name.
    fn chain(&self, file: &str, setting: &str) -> Vec<(String, String)> {
        let mut out = vec![(file.to_owned(), setting.to_owned())];
        let mut i = 0;
        while i < out.len() {
            let (f, s) = out[i].clone();
            for (around, shape) in instances(self.files, &f) {
                if let Some(t) = shape.tie.get(&format!("set.{s}")) { let next = (around.clone(), t.clone()); if !out.contains(&next) { out.push(next); } }
            }
            i += 1;
        }
        out
    }

    /// Gives the options of clips that are choices already new names, everywhere. All of them at once: they may share a setting.
    pub fn call(&mut self, wants: &[Want]) -> Result<(), String> {
        let mut done = BTreeSet::new();
        for w in wants.iter().filter(|w| !w.options.is_empty()) {
            let Some(look) = look_of(&self.files[&w.clip]).cloned() else { continue };
            right(&w.options, look.options.len(), &w.clip)?;
            if look.options == w.options { continue }
            let new = |o: &str| look.options.iter().position(|n| n == o).map(|i| w.options[i].clone());
            for (file, setting) in self.chain(&w.clip, &look.name) {
                if !done.insert((file.clone(), setting.clone())) { continue }
                for (f, scene) in self.files.iter_mut() {
                    let own = *f == file;
                    if own { for s in scene.settings.iter_mut().filter(|s| s.name == setting) { for o in &mut s.options { if let Some(n) = new(o) { *o = n; } } if let Some(n) = s.value.as_str().and_then(&new) { s.value = n.into(); } } }
                    all(scene, &mut |s| {
                        if own && let Some((n, o)) = s.tie.get("show").and_then(|t| t.split_once('=')) && n == setting && let Some(o) = new(o) { s.tie.insert("show".into(), format!("{setting}={o}")); }
                        if s.kind == Kind::Clip && s.src.as_ref() == Some(&file) && let Some(v) = s.set.get_mut(&setting) && let Some(n) = v.as_str().and_then(&new) { *v = n.into(); }
                    });
                }
            }
        }
        for w in wants {
            let Some(look) = look_of(&self.files[&w.clip]) else { continue };
            for (file, setting) in self.chain(&w.clip, &look.name) {
                if self.files[&file].settings.iter().any(|s| s.name == setting && s.options != look.options) { return Err(format!("{} follows the setting {setting} in {}, which has other options. Clips that share a setting need the same options in the same order", stem(&w.clip), stem(&file))) }
            }
        }
        Ok(())
    }

    /// Lets the settings that say what a clip shows be one, with the name the maker gave.
    pub fn join(&mut self, clip: &str, word: &str) -> Result<(), String> {
        let Some(look) = look_of(&self.files[clip]).map(|l| l.name.clone()) else { return Ok(()) };
        for (file, old) in self.chain(clip, &look).into_iter().skip(1).filter(|c| c.1 != word) {
            let Some(scene) = self.files.get_mut(&file) else { continue };
            let Some(i) = scene.settings.iter().position(|s| s.name == old) else { continue };
            match scene.settings.iter().find(|s| s.name == word) {
                None => scene.settings[i].name = word.into(),
                Some(s) if s.kind == Type::Choice && s.options == scene.settings[i].options => { scene.settings.remove(i); }
                Some(_) => return Err(format!("the setting {word} is there in {} already, with other options. Clips that share a word under \"setting\" need the same options in the same order", stem(&file))),
            }
            all(scene, &mut |s| for t in s.tie.values_mut() {
                if *t == old { *t = word.into(); } else if let Some((n, o)) = t.split_once('=') && n == old { *t = format!("{word}={o}"); }
            });
            for scene in self.files.values_mut() {
                all(scene, &mut |s| if s.kind == Kind::Clip && s.src.as_ref() == Some(&file) {
                    if let Some(v) = s.set.remove(&old) { s.set.entry(word.into()).or_insert(v); }
                    if let Some(t) = s.tie.remove(&format!("set.{old}")) { s.tie.entry(format!("set.{word}")).or_insert(t); }
                });
            }
        }
        Ok(())
    }

    /// Gives a choice its frames back. `cell` says which frame was which option.
    pub fn undo(&mut self, clip: &str, cell: &str) -> Result<u32, String> {
        let Some(look) = look_of(&self.files[clip]).cloned() else { return Err(format!("{clip} is no choice")) };
        let looks = read_frames(cell, &look.options).ok_or_else(|| format!("{} no longer says which frame was which option, so {} cannot get its frames back. Import the game into a new folder and write \"no\" there", super::library::LIST, stem(clip)))?;
        let chain = self.chain(clip, &look.name);
        let value = |s: &Scene, name: &str| s.settings.iter().find(|o| o.name == name).and_then(|o| o.value.as_str().map(str::to_owned));
        let part = format!("set.{}", look.name);
        for scene in self.files.values_mut() {
            let values: BTreeMap<String, String> = scene.settings.iter().filter_map(|o| Some((o.name.clone(), value(scene, &o.name)?))).collect();
            all(scene, &mut |s| if s.kind == Kind::Clip && s.src.as_deref() == Some(clip) {
                let set = s.set.remove(&look.name);
                let now = s.tie.remove(&part).and_then(|t| values.get(&t).cloned()).or_else(|| set?.as_str().map(str::to_owned)).or_else(|| look.value.as_str().map(str::to_owned));
                (s.play, s.first) = (Play::Hold, looks.iter().find(|l| Some(&l.name) == now.as_ref()).map_or(1, |l| l.from));
            });
        }
        // Settings that nothing follows any more go too, from the inside out.
        for (file, setting) in chain.into_iter().skip(1) {
            let Some(scene) = self.files.get_mut(&file) else { continue };
            if scene.layers.iter().flat_map(|l| &l.keys).flat_map(|k| every(&k.shapes)).flat_map(|s| s.tie.values()).any(|t| t.split('=').next() == Some(setting.as_str())) { continue }
            scene.settings.retain(|s| s.name != setting);
            for scene in self.files.values_mut() { all(scene, &mut |s| if s.kind == Kind::Clip && s.src.as_ref() == Some(&file) { s.set.remove(&setting); s.tie.remove(&format!("set.{setting}")); }); }
        }
        let Some(scene) = self.files.get_mut(clip) else { return Err(format!("there is no {clip}")) };
        let start = format!("{}=", look.name);
        let mut back = Layer { keys: vec![], ..Layer::new("looks", "Looks") };
        for l in &looks { back.keys.push(Key { at: l.from, tween: None, shapes: vec![] }); }
        for k in scene.layers.iter_mut().flat_map(|l| &mut l.keys) {
            k.shapes.retain_mut(|g| {
                let Some(i) = g.tie.get("show").and_then(|t| t.strip_prefix(&start)).and_then(|o| looks.iter().position(|l| l.name == o)).filter(|_| g.kind == Kind::Group) else { return true };
                back.keys[i].shapes.append(&mut g.inside);
                false
            });
        }
        scene.layers.retain(|l| l.keys.iter().any(|k| !k.shapes.is_empty()));
        scene.layers.push(back);
        scene.settings.retain(|s| s.name != look.name);
        scene.length = looks.last().map_or(1, |l| l.to);
        scene.labels = looks.iter().map(|l| Label { at: l.from, name: l.name.clone() }).collect();
        Ok(scene.length)
    }

    /// What library.csv says about the frames of a choice, after its options got other names.
    pub fn again(&self, clip: &str, cell: &str, before: &[String]) -> Option<String> {
        let mut looks = read_frames(cell, before)?;
        for (l, o) in looks.iter_mut().zip(&look_of(self.files.get(clip)?)?.options) { l.name.clone_from(o); }
        Some(frames(&looks))
    }
    pub fn options(&self, clip: &str) -> Option<Vec<String>> { look_of(self.files.get(clip)?).map(|l| l.options.clone()) }
}

/// What is written under "options".
pub fn split(cell: &str) -> Vec<String> { if cell.trim().is_empty() { vec![] } else { cell.split('/').map(|o| o.trim().to_owned()).collect() } }

fn right(options: &[String], looks: usize, clip: &str) -> Result<(), String> {
    if options.len() != looks { return Err(format!("{} has {looks} looks, and there are {} under \"options\". Write one for each, with / between them", stem(clip), many(options.len(), "name"))) }
    let mut met = HashSet::new();
    match options.iter().find(|o| o.is_empty() || !met.insert(*o)) { Some(o) if o.is_empty() => Err("an option has no name".into()), Some(o) => Err(format!("two options are called {o}")), None => Ok(()) }
}

fn choice(name: &str, options: &[String], value: &str) -> Setting { Setting { name: name.into(), kind: Type::Choice, value: Value::from(value), min: None, max: None, options: options.to_vec() } }

/// Lets an instance show one option. What the clip shows anyway is not written.
fn put(s: &mut Shape, look: &str, options: &[String], now: usize) {
    if now == 0 { s.set.remove(look); } else { s.set.insert(look.into(), Value::from(options[now].as_str())); }
    // One frame has nothing to hold.
    (s.play, s.first, s.once) = (Play::Own, 1, false);
}

/// Gives the layers with a thing a key on each of these frames. False, and nothing is done, when a movement would change by that.
fn key(scene: &mut Scene, mine: &dyn Fn(&Shape) -> bool, at: &[(u32, usize)]) -> bool {
    let mut new: Vec<(usize, Key)> = vec![];
    for (i, l) in scene.layers.iter().enumerate() {
        for frame in at.iter().map(|a| a.0).filter(|f| *f <= scene.length).collect::<BTreeSet<_>>() {
            let Some(k) = l.key_index(frame).map(|k| &l.keys[k]) else { continue };
            if k.at == frame || !every(&k.shapes).any(mine) { continue }
            if !matches!(k.tween, None | Some(Ease::Linear)) { return false }
            new.push((i, Key { at: frame, tween: k.tween, shapes: shapes_at(l, frame) }));
        }
    }
    for (i, k) in new { let keys = &mut scene.layers[i].keys; let to = keys.partition_point(|o| o.at < k.at); keys.insert(to, k); }
    true
}

/// Puts all frames of a clip into one: a group for each look, which shows when it is chosen.
fn fold(scene: &mut Scene, looks: &[Look], name: &str) {
    let mut taken: HashSet<String> = looks.iter().map(|l| format!("look-{}", l.from)).collect();
    let mut groups = vec![];
    for l in looks {
        let mut inside = shown(scene, l.from);
        // Nothing to show is an option too, but a group cannot be empty.
        if inside.is_empty() { continue }
        each(&mut inside, &mut |s| {
            if taken.insert(s.id.clone()) { return }
            s.id = (1..).map(|n| if n == 1 { format!("{}-{}", s.id, l.from) } else { format!("{}-{}-{n}", s.id, l.from) }).find(|n| !taken.contains(n)).unwrap_or_default();
            taken.insert(s.id.clone());
        });
        let mut g = Shape { inside, ..Shape::new(format!("look-{}", l.from), Kind::Group, 0.0, 0.0, scene.size[0], scene.size[1]) };
        g.tie.insert("show".into(), format!("{name}={}", l.name));
        groups.push(g);
    }
    // A hidden layer is somebody's own and stays as it is.
    scene.layers.retain(|l| l.hidden);
    let id = (1..).map(|n| if n == 1 { "looks".to_owned() } else { format!("looks-{n}") }).find(|n| !scene.layers.iter().any(|l| l.id == *n)).unwrap_or_default();
    let mut layer = Layer::new(id, "Looks");
    layer.keys[0].shapes = groups;
    scene.layers.push(layer);
    (scene.length, scene.labels) = (1, vec![]);
}
