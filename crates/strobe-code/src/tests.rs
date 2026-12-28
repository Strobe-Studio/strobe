//! Runs all tests of a project: `strobe check`, the rule tests (*.test.ts) and the play scripts. The answer is data, for
//! the command and whoever else asks. Each rule test has an engine of its own, so none can lean on another.
use crate::modules::is_rules;
use crate::play::{With, play_text};
use crate::{Program, with_tests};
use serde::{Serialize, Serializer};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};
use strobe_core::{Finding, Live, Project, check, script};
use strobe_game::World;
use strobe_game::quick::{Fault, Found, Halt, Tests};

/// How long one rule test may take when it does not say so itself, and one play script.
const RULE: Duration = Duration::from_secs(120);
const SCRIPT: Duration = Duration::from_secs(60);
/// A game's code needs some room, also on threads of our own.
const STACK: usize = 8 << 20;
/// How many lines of what a failed test printed are kept.
const PRINTED: usize = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part { Check, Rules, Play }

/// What to run.
#[derive(Clone)]
pub struct What {
    /// Parts of paths or names. Tests with any of them are run, or all when there are none.
    pub words: Vec<String>,
    /// Only this part.
    pub only: Option<Part>,
    /// How long all of it may take.
    pub most: Duration,
    /// Set from another thread, it ends the run. What was found stays.
    pub halt: Halt,
    /// Draws the pictures of play scripts. An error that begins with `script::NO_CARD` means that nothing can be drawn here.
    pub draw: fn(&mut World, &Path) -> Result<(), String> }

impl Default for What {
    fn default() -> Self { What { words: vec![], only: None, most: Duration::from_secs(300), halt: Halt::default(), draw: |_, _| Err("Pictures are not drawn here.".into()) } }
}

impl What {
    fn has(&self, part: Part) -> bool { self.only.is_none_or(|o| o == part) }
    fn chooses(&self, text: &str) -> bool { let text = text.to_lowercase(); self.words.is_empty() || self.words.iter().any(|w| text.contains(&w.to_lowercase())) }
}

/// How far it is: so many are done, of so many.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Progress { pub part: Part, pub done: usize, pub of: usize }

/// The answer. A part that was not asked for is not there.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Tested {
    pub ok: bool,
    pub check: Option<Vec<Finding>>, pub rules: Option<Rules>, pub play: Option<Plays>,
    /// Files whose tests were not run, or not all of them, because the time was over or somebody stopped it.
    #[serde(rename = "notRun", skip_serializing_if = "Vec::is_empty")]
    pub not_run: Vec<String>,
    #[serde(serialize_with = "tenths")]
    pub seconds: f64 }

/// `count` are all tests that were chosen, `only` how many of them were run when some say `only`.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Rules { pub count: usize, #[serde(skip_serializing_if = "Option::is_none")] pub only: Option<usize>, pub skipped: usize, pub failed: Vec<Failure> }

/// A rule test that failed, or a file that could not be loaded. Then `name` is LOADING.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Failure { pub path: String, pub line: u32, pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub came: Option<String>,
    pub says: String,
    /// The test's own place, "tests/a.test.ts:12", when the error came from somewhere else.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// What the code printed, at most ten lines.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub printed: Vec<String> }

/// The name of a failure while a file was loading.
pub const LOADING: &str = "while loading";

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Plays { pub count: usize, pub failed: Vec<Played> }

/// A play script that failed, with all that went wrong.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Played { pub path: String, pub wrong: Vec<Step> }

/// A step that failed, or an error in the game's code. That has no step, and the path is that of the code.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Step { pub path: String, pub line: u32, #[serde(skip_serializing_if = "Option::is_none")] pub step: Option<u32>, pub says: String }

fn tenths<S: Serializer>(seconds: &f64, s: S) -> Result<S::Ok, S::Error> { s.serialize_f64((seconds * 10.0).round() / 10.0) }

impl Tested {
    /// How many things there are to mend.
    pub fn to_mend(&self) -> usize {
        self.check.as_ref().map_or(0, Vec::len) + self.rules.as_ref().map_or(0, |r| r.failed.len()) + self.play.as_ref().map_or(0, |p| p.failed.len()) + usize::from(!self.not_run.is_empty())
    }
    /// How many rule tests and play scripts there are among those that were asked for.
    pub fn count(&self) -> usize { self.rules.as_ref().map_or(0, |r| r.count) + self.play.as_ref().map_or(0, |p| p.count) }
}

/// Does work that has `count` parts, as many at once as there are processors. `done` gets each answer on this thread.
pub fn at_once<T: Send>(count: usize, work: impl Fn(usize) -> T + Sync, mut done: impl FnMut(usize, T)) {
    let next = AtomicUsize::new(0);
    let (give, take) = mpsc::channel();
    let work = |give: mpsc::Sender<(usize, T)>| loop {
        let i = next.fetch_add(1, Ordering::Relaxed);
        if i >= count || give.send((i, work(i))).is_err() { return }
    };
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).min(count);
    std::thread::scope(|s| {
        let started = (0..threads).filter(|_| { let give = give.clone(); std::thread::Builder::new().stack_size(STACK).spawn_scoped(s, || work(give)).is_ok() }).count();
        if started == 0 { work(give); } else { drop(give); }
        for (i, answer) in take { done(i, answer); }
    });
}

/// How long there still is.
struct Clock<'a> { end: Option<Instant>, halt: &'a Halt }
impl Clock<'_> {
    fn is_over(&self) -> bool { self.halt.load(Ordering::Relaxed) || self.left(Duration::MAX).is_zero() }
    fn left(&self, most: Duration) -> Duration { self.end.map_or(most, |e| e.saturating_duration_since(Instant::now()).min(most)) }
}

/// Runs the tests of a project. The answer is always in the same order and, but for the time, always the same.
pub fn run(project: &Project, what: &What, told: &mut dyn FnMut(&Progress)) -> Tested {
    let began = Instant::now();
    let clock = Clock { end: began.checked_add(what.most), halt: &what.halt };
    let mut out = Tested { ok: false, check: None, rules: None, play: None, not_run: vec![], seconds: 0.0 };
    let mut not_run = BTreeSet::new();
    if what.has(Part::Check) {
        out.check = Some(check(project));
        told(&Progress { part: Part::Check, done: 1, of: 1 });
    }
    if what.has(Part::Rules) { out.rules = Some(rules(project, what, &clock, &mut not_run, told)); }
    if what.has(Part::Play) { out.play = Some(plays(project, what, &clock, &mut not_run, told)); }
    out.not_run = not_run.into_iter().collect();
    out.ok = out.to_mend() == 0;
    out.seconds = began.elapsed().as_secs_f64();
    out
}

/// A file with rule tests, and its modules in order.
struct File<'a> { path: &'a str, modules: Vec<&'a (String, String)> }

/// The files that can be loaded, and how many need each file that is wrong.
fn files<'a>(paths: &'a [String], p: &Program, modules: &'a [(String, String)]) -> (Vec<File<'a>>, BTreeMap<String, usize>) {
    let needs: BTreeMap<&str, &[String]> = p.modules.iter().map(|m| (m.name.as_str(), m.needs.as_slice())).collect();
    let stem = |path: &str| path.strip_suffix(".ts").or_else(|| path.strip_suffix(".js")).unwrap_or(path).to_owned();
    let wrong: BTreeMap<String, &str> = p.wrong.iter().map(|w| (stem(&w.path), w.path.as_str())).collect();
    let mut stopped = BTreeMap::new();
    let files = paths.iter().filter_map(|path| {
        let name = stem(path);
        let (mut left, mut all) = (vec![name.as_str()], HashSet::new());
        while let Some(n) = left.pop() { if all.insert(n) { left.extend(needs.get(n).into_iter().copied().flatten().map(String::as_str)); } }
        let bad: Vec<&str> = all.iter().filter_map(|n| wrong.get(*n).copied()).collect();
        for b in bad.iter().filter(|b| *b != path) { *stopped.entry(b.to_string()).or_default() += 1; }
        bad.is_empty().then(|| File { path, modules: modules.iter().filter(|m| all.contains(m.0.as_str())).collect() })
    }).collect();
    (files, stopped)
}

fn rules(project: &Project, what: &What, clock: &Clock, not_run: &mut BTreeSet<String>, told: &mut dyn FnMut(&Progress)) -> Rules {
    let paths: Vec<String> = project.list(usize::MAX).into_iter().map(|f| f.path).filter(|p| is_rules(p)).collect();
    let p = with_tests(project);
    let modules: Vec<(String, String)> = p.modules.iter().map(|m| (m.name.clone(), m.code.clone())).collect();
    let (files, stopped) = files(&paths, &p, &modules);
    // A failure, and the file and line to sort it by: those of its test.
    let mut failed: Vec<((String, u32), Failure)> = p.wrong.iter().map(|w| {
        let need = stopped.get(&w.path).map_or(String::new(), |n| format!("   ({n} test file{} not run because of it)", if *n == 1 { " was" } else { "s were" }));
        ((w.path.clone(), w.line), Failure { path: w.path.clone(), line: w.line, name: LOADING.into(), expected: None, came: None, says: format!("{}{need}", w.says), from: None, printed: vec![] })
    }).collect();
    let load = |f: &File| open(project, f, clock)?.list().map_err(|says| Fault { path: f.path.into(), says, ..Default::default() });
    let mut lists: Vec<Vec<Found>> = files.iter().map(|_| vec![]).collect();
    at_once(files.len(), |i| if clock.is_over() { None } else { Some(load(&files[i])) }, |i, got| match got {
        Some(Ok(list)) => lists[i] = list,
        Some(Err(_)) | None if clock.is_over() => { not_run.insert(files[i].path.into()); }
        Some(Err(fault)) => failed.push(failure(files[i].path, 0, LOADING, no_export(fault, &modules), vec![])),
        None => {}
    });
    let mut all: Vec<(usize, usize, &Found)> = lists.iter().enumerate().flat_map(|(f, l)| l.iter().enumerate().map(move |(t, found)| (f, t, found))).collect();
    all.retain(|(f, _, found)| what.chooses(files[*f].path) || what.chooses(&found.name));
    let mut out = Rules { count: all.len(), ..Default::default() };
    if all.iter().any(|t| t.2.only) { all.retain(|t| t.2.only); out.only = Some(all.len()); }
    out.skipped = all.iter().filter(|t| t.2.skip).count();
    all.retain(|t| !t.2.skip);
    if let Some(only) = &mut out.only { *only -= out.skipped; }
    let mut done = 0;
    at_once(all.len(), |i| {
        let (f, index, found) = all[i];
        if clock.is_over() { return None }
        let mut tests = match open(project, &files[f], clock) { Ok(t) => t, Err(e) => return Some(Err((e, vec![]))) };
        let limit = found.limit.unwrap_or(RULE);
        Some(tests.run(index, found, clock.left(limit)).map_err(|e| (e, tests.printed())))
    }, |i, got| {
        let (f, _, found) = all[i];
        done += 1;
        told(&Progress { part: Part::Rules, done, of: all.len() });
        match got {
            Some(Ok(())) => {}
            // One that was stopped in the middle did not fail.
            Some(Err(_)) | None if clock.is_over() => { not_run.insert(files[f].path.into()); }
            Some(Err((fault, printed))) => failed.push(failure(files[f].path, found.line, &found.name, fault, printed)),
            None => {}
        }
    });
    failed.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| (&a.1.name, &a.1.path, a.1.line).cmp(&(&b.1.name, &b.1.path, b.1.line))));
    out.failed = failed.into_iter().map(|f| f.1).collect();
    // A file that stops all that need it is told once.
    let mut seen = HashSet::new();
    out.failed.retain(|f| f.name != LOADING || seen.insert((f.path.clone(), f.line, f.says.clone())));
    out
}

/// The engine says which export is missing, but not where it was asked for.
fn no_export(mut fault: Fault, modules: &[(String, String)]) -> Fault {
    let Some((name, from)) = fault.says.strip_prefix("Could not find export '").and_then(|s| s.strip_suffix('\'')?.split_once("' in module '")) else { return fault };
    let code = modules.iter().find(|m| fault.path.strip_suffix(".ts") == Some(&m.0)).map_or("", |m| &m.1);
    let has = |line: &str| line.split(|c: char| !(c.is_alphanumeric() || matches!(c, '_' | '$'))).any(|w| w == name);
    (fault.line, fault.says) = (code.lines().position(has).map_or(0, |i| i as u32 + 1), format!("{from} exports no {name}."));
    fault
}

fn open<'a>(project: &Project, file: &File<'a>, clock: &Clock) -> Result<Tests<'a>, Fault> {
    Tests::load(Box::new(Live::new(project.clone())), &file.modules, file.path, clock.left(RULE), clock.halt.clone())
}

fn failure(file: &str, line: u32, name: &str, fault: Fault, mut printed: Vec<String>) -> ((String, u32), Failure) {
    if printed.len() > PRINTED { let more = printed.len() - PRINTED + 1; printed.truncate(PRINTED - 1); printed.push(format!("and {more} more")); }
    let own = match &fault.from { Some((path, line)) if path == file => *line, _ if fault.path == file && fault.line > 0 => fault.line, _ => line };
    let from = fault.from.map(|(path, line)| format!("{path}:{line}"));
    ((file.into(), own), Failure { path: fault.path, line: fault.line, name: name.into(), expected: fault.expected, came: fault.came, says: fault.says, from, printed })
}

/// The play scripts of a project.
pub fn scripts(project: &Project) -> Vec<String> {
    project.list(usize::MAX).into_iter().map(|f| f.path).filter(|p| p.starts_with("tests/") && p.ends_with(script::END)).collect()
}

fn plays(project: &Project, what: &What, clock: &Clock, not_run: &mut BTreeSet<String>, told: &mut dyn FnMut(&Progress)) -> Plays {
    let paths: Vec<String> = scripts(project).into_iter().filter(|p| what.chooses(p)).collect();
    let mut out = Plays { count: paths.len(), failed: vec![] };
    let mut done = 0;
    at_once(paths.len(), |i| {
        if clock.is_over() { return None }
        let file = project.root().join(&paths[i]);
        let with = With { draw: &mut { what.draw }, beside: file.parent().unwrap_or(project.root()), most: clock.left(SCRIPT), seed: None, halt: what.halt.clone() };
        Some(play_text(project, &paths[i], project.read(&paths[i]).map(|t| t.0), with).1)
    }, |i, report| {
        let path = &paths[i];
        done += 1;
        told(&Progress { part: Part::Play, done, of: paths.len() });
        match report {
            Some(r) if r.ok => {}
            Some(_) | None if clock.is_over() => { not_run.insert(path.clone()); }
            Some(r) => {
                let steps = r.failed.into_iter().map(|f| match f.says.find(script::NO_CARD) {
                    Some(at) => Step { path: path.clone(), line: f.line, step: Some(f.step), says: format!("was not run to its end. {}", &f.says[at..]) },
                    None => Step { path: path.clone(), line: f.line, step: Some(f.step), says: f.says },
                });
                let errors = r.errors.into_iter().map(|e| Step { path: e.path, line: e.line, step: None, says: e.says });
                out.failed.push(Played { path: path.clone(), wrong: steps.chain(errors).collect() });
            }
            None => {}
        }
    });
    out.failed.sort_by(|a, b| a.path.cmp(&b.path));
    out
}
