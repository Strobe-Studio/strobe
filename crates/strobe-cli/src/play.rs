//! strobe play: a game played by a script, without a screen.
use serde::Serialize;
use serde_json::json;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};
use strobe_code::play::{Report, With, play, shown};
use strobe_code::Wrong;
use strobe_core::{Project, script};
use strobe_game::World;

/// A game's code needs some room, also on threads of our own.
const STACK: usize = 8 << 20;
const FAILED: i32 = 1;
const NOT_STARTED: i32 = 2;

#[derive(Default)]
struct Args { folder: Option<String>, script: Option<String>, scene: Option<String>, steps: Option<u32>, hold: Option<String>, picture: Option<String>, seconds: Option<f64>, seed: Option<u32>, json: bool, all: bool }

fn args(list: &[String]) -> Result<Args, String> {
    let mut a = Args::default();
    let mut it = list.iter();
    while let Some(word) = it.next() {
        let mut next = |what: &str| it.next().cloned().ok_or(format!("{word} needs {what}."));
        match word.as_str() {
            "--json" => a.json = true,
            "--all" => a.all = true,
            "--script" => a.script = Some(next("a file, or - to read it from the pipe")?),
            "--scene" => a.scene = Some(next("the name of a scene")?),
            "--steps" => a.steps = Some(next("a number")?.parse().ok().filter(|n| *n > 0).ok_or("--steps needs a whole number from 1.")?),
            "--hold" => a.hold = Some(next("a key, or several with commas")?),
            "--picture" => a.picture = Some(next("the path of a .png")?),
            "--seed" => a.seed = Some(next("a number")?.parse().map_err(|_| format!("--seed needs a whole number from 0 to {}.", u32::MAX))?),
            "--seconds" => a.seconds = Some(next("a number")?.parse().ok().filter(|n| (0.0..=86400.0).contains(n)).ok_or("--seconds needs a number from 0 to 86400.")?),
            w if w.starts_with("--") => return Err(format!("strobe play does not know {w}. It takes --script, --all, --scene, --steps, --hold, --picture, --seed, --seconds and --json.")),
            w if a.folder.is_none() => a.folder = Some(w.into()),
            w => return Err(format!("strobe play takes one folder, and {w} is one too many. A script goes after --script.")),
        }
    }
    let ways = [a.script.is_some(), a.all, a.scene.is_some()].into_iter().filter(|w| *w).count();
    if ways != 1 { return Err("Say what to play: --script <file>, --all, or --scene <name>.".into()) }
    if a.scene.is_none() && (a.steps.is_some() || a.hold.is_some() || a.picture.is_some()) { return Err("--steps, --hold and --picture go with --scene. In a script they are steps.".into()) }
    Ok(a)
}

/// Does it and gives the exit code: 0 when all went well, 1 for a failure or an error in the code, 2 when it could not start.
pub fn run(list: &[String]) -> i32 {
    let told = args(list).and_then(|a| Project::around(Path::new(a.folder.as_deref().unwrap_or("."))).map(|p| (a, p)));
    let (a, project) = match told {
        Ok(t) => t,
        Err(e) => {
            if list.iter().any(|a| a == "--json") { println!("{}", data(&refused(vec![Wrong { path: String::new(), line: 0, column: 0, says: e }]))); } else { eprintln!("{e}"); }
            return NOT_STARTED
        }
    };
    let most = Duration::from_secs_f64(a.seconds.unwrap_or(60.0));
    if a.all { return all(&project, How { most, seed: a.seed }, a.json) }
    let one = one(&project, &a, How { most, seed: a.seed });
    if a.json { println!("{}", data(&one.report)); } else { tell(&one); }
    code(&one.report)
}

/// What the options say for every script.
#[derive(Clone, Copy)]
struct How { most: Duration, seed: Option<u32> }

/// A script that was played, or not.
struct Played { path: String, scene: String, took: Duration, report: Report }

/// The answer of --all as JSON.
#[derive(Serialize)]
struct All<'a> { ok: bool, scripts: Vec<Named<'a>> }
#[derive(Serialize)]
struct Named<'a> { path: &'a str, #[serde(flatten)] report: &'a Report }

fn data(what: &impl Serialize) -> String { serde_json::to_string(what).unwrap_or_else(|e| json!({ "ok": false, "error": e.to_string() }).to_string()) }

fn refused(errors: Vec<Wrong>) -> Report { Report { errors, ..Report::default() } }
fn code(r: &Report) -> i32 { if !r.started { NOT_STARTED } else if r.ok { 0 } else { FAILED } }

/// Plays one from its text. `path` is what to call it, and is empty for what the options say.
fn from_text(project: &Project, path: &str, text: Result<String, String>, beside: &Path, how: How) -> Played {
    let began = Instant::now();
    let wrong = |line, says| Wrong { path: path.into(), line, column: 0, says };
    let read = text.map_err(|e| vec![wrong(0, e)]).and_then(|t| script::read(&t, &project.list(usize::MAX)).map_err(|f| f.into_iter().map(|f| wrong(if path.is_empty() { 0 } else { f.line }, f.says)).collect()));
    let (scene, report) = match read {
        Ok(s) => { let r = play(project, &s, With { draw: &mut draw, beside, most: how.most, seed: how.seed }); (s.scene, r) }
        Err(errors) => (String::new(), refused(errors)),
    };
    Played { path: path.into(), scene, took: began.elapsed(), report }
}

fn draw(world: &mut World, out: &Path) -> Result<(), String> {
    let (size, back) = (world.scene().size, world.scene().background.clone());
    strobe_export::still(size, &back, out, |p, w, h| world.paint(p, w, h))
}

fn one(project: &Project, a: &Args, how: How) -> Played {
    let Some(name) = &a.script else {
        let steps = a.steps.unwrap_or(600);
        let mut list = vec![match &a.hold { Some(keys) => json!({ "hold": keys.split(',').collect::<Vec<_>>(), "for": steps }), None => json!({ "wait": steps }) }];
        list.extend(a.picture.iter().map(|p| json!({ "picture": p })));
        return from_text(project, "", Ok(json!({ "scene": a.scene, "steps": list }).to_string()), Path::new(""), how)
    };
    if name == "-" {
        let mut text = String::new();
        let read = std::io::stdin().read_to_string(&mut text).map_err(|e| format!("The script could not be read from the pipe: {e}")).map(|_| text);
        return from_text(project, "-", read, Path::new(""), how)
    }
    // From here, or else from the project's folder.
    let (here, there) = (PathBuf::from(name), project.root().join(name));
    let file = if here.exists() || !there.exists() { here } else { there };
    let text = std::fs::read_to_string(&file).map_err(|e| format!("The script could not be read: {e}"));
    let full = std::fs::canonicalize(&file).unwrap_or(file.clone());
    let path = full.strip_prefix(project.root()).unwrap_or(&file).to_string_lossy().replace('\\', "/");
    from_text(project, &path, text, file.parent().unwrap_or(Path::new("")), how)
}

/// Plays every script in tests/, as many at once as there are processors.
fn all(project: &Project, how: How, json: bool) -> i32 {
    let began = Instant::now();
    let paths: Vec<String> = project.list(usize::MAX).into_iter().map(|f| f.path).filter(|p| p.starts_with("tests/") && p.ends_with(script::END)).collect();
    let (next, done) = (AtomicUsize::new(0), Mutex::new(vec![]));
    let work = || while let Some(path) = paths.get(next.fetch_add(1, Ordering::Relaxed)) {
        let file = project.root().join(path);
        let one = from_text(project, path, project.read(path).map(|t| t.0), file.parent().unwrap_or(project.root()), how);
        done.lock().unwrap_or_else(|e| e.into_inner()).push(one);
    };
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).min(paths.len());
    std::thread::scope(|s| {
        let started = (0..threads).filter(|_| std::thread::Builder::new().stack_size(STACK).spawn_scoped(s, work).is_ok()).count();
        if started == 0 { work(); }
    });
    let mut done = done.into_inner().unwrap_or_else(|e| e.into_inner());
    done.sort_by(|a, b| a.path.cmp(&b.path));
    let well = done.iter().filter(|d| d.report.ok).count();
    if json {
        println!("{}", data(&All { ok: well == done.len(), scripts: done.iter().map(|d| Named { path: &d.path, report: &d.report }).collect() }));
    } else if done.is_empty() {
        println!("There are no play scripts in tests/. Their names end in {}.", script::END);
    } else {
        for d in &done {
            let wrong = wrong(d);
            match wrong.first() {
                None => println!("{}  ok, {} steps", d.path, d.report.steps),
                Some(w) => println!("{w}{}", if wrong.len() > 1 { format!("   and {} more", wrong.len() - 1) } else { String::new() }),
            }
        }
        println!("{well} of {} went well, in {:.1} seconds", done.len(), began.elapsed().as_secs_f32());
    }
    done.iter().map(|d| code(&d.report)).max().unwrap_or(0)
}

fn place(path: &str, line: u32, column: u32) -> String {
    let mut out = path.to_owned();
    for n in [line, column] { if n == 0 { break } if !out.is_empty() { out.push(':'); out += &n.to_string(); } }
    out
}

/// "place  what", or only what.
fn at(place: String, what: &str) -> String { if place.is_empty() { what.into() } else { format!("{place}  {what}") } }

/// A line for each thing that went wrong.
fn wrong(d: &Played) -> Vec<String> {
    let failed = d.report.failed.iter().map(|f| at(place(&d.path, f.line, 0), &format!("step {}  {}", f.step, f.says)));
    failed.chain(d.report.errors.iter().map(|e| {
        let line = at(place(&e.path, e.line, e.column), &e.says);
        // The line has to say which script it was too.
        if e.path == d.path || d.path.is_empty() || !d.report.started { line } else { format!("{line}   in {}", d.path) }
    })).collect()
}

fn tell(d: &Played) {
    let r = &d.report;
    if !r.started { for w in wrong(d) { eprintln!("{w}"); } return }
    println!("{}, {} step{}, {:.1} seconds of play in {:.1} seconds", d.scene, r.steps, if r.steps == 1 { "" } else { "s" }, r.seconds, d.took.as_secs_f32());
    for f in &r.failed { println!("  {}", at(place(&d.path, f.line, 0), &format!("step {}  {}", f.step, f.says))); }
    for e in &r.errors { println!("  {}", at(place(&e.path, e.line, e.column), &e.says)); }
    for s in &r.said { println!("  {}", at(place(&d.path, s.line, 0), &format!("step {}  {} is {}", s.step, s.what, shown(&s.value)))); }
    for p in &r.pictures { println!("  {p}"); }
    if !r.console.is_empty() { println!("Console:"); }
    for l in &r.console { println!("  step {}  {}", l.step, at(place(&l.path, l.line, 0), &l.says)); }
}
