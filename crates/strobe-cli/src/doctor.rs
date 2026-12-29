//! strobe doctor: what is there and what is not, for when something does not work. It only looks: it changes no file, starts
//! nothing and does not use the network. What it says can be given to others, so no key, nothing that stands in the project
//! and no home folder is in it. A new part is one function in PARTS.
use crate::connect;
use crate::skill::{self, Folders, State};
use crate::tools::{Answer, Wrong};
use crate::window::{self, Door};
use serde::Serialize;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::time::{Duration, Instant};
use strobe_core::settings::{File, Home};
use strobe_core::summary::{many, thousands};
use strobe_core::{Project, Settings, check, history, terminal, yaml};

pub const MORE: &str = "ok is well, .. is only a fact, and !! has a line below it that says what to do.
It mends nothing, starts nothing, sends nothing and does not use the network. Each part has 5 seconds.
You can give the answer to others: no key and nothing out of the project is in it, and your home folder is ~.
The exit code is 0 also with !!, for it did its work. --fail makes it 1.";

/// How long one part may take.
const LONG: Duration = Duration::from_secs(5);

/// What it looks at. The window and the tests say something else than the command does.
pub struct Around {
    pub project: Option<Project>,
    pub home: Home,
    pub folders: Folders,
    /// Where the histories of all projects lie.
    pub history: PathBuf,
    /// Whether the window itself asks.
    pub window: bool,
    /// Draws something, or says what is wrong.
    pub graphics: fn() -> Result<(), String>,
    /// Opens the way to the speaker.
    pub sound: fn() -> Result<(), String>,
    pub wait: Duration,
}

impl Around {
    /// From the environment.
    pub fn here(project: Option<Project>) -> Result<Around, Wrong> {
        Ok(Around { project, home: Home::here(), folders: Folders::here()?, history: history::folder(), window: false, graphics: strobe_export::try_card, sound: speaker::opened, wait: LONG })
    }
    fn settings(&self) -> Settings { Settings::open(&self.home, self.project.as_ref()) }
    /// A path as it may be given to others.
    fn shown(&self, path: &Path) -> String { self.hidden(&path.display().to_string()) }
    /// A text without the home folder.
    fn hidden(&self, text: &str) -> String {
        let home = &self.folders.home;
        let mut all: Vec<String> = [Some(home.clone()), std::fs::canonicalize(home).ok()].into_iter().flatten().map(|h| h.display().to_string()).filter(|h| h.len() > 1).collect();
        all.sort_by_key(|h| std::cmp::Reverse(h.len()));
        all.iter().fold(text.to_owned(), |text, home| {
            let mut out = String::new();
            let mut rest = text.as_str();
            while let Some(at) = rest.find(home.as_str()) {
                let after = &rest[at + home.len()..];
                // /home/me is not in /home/meg.
                let whole = !after.starts_with(|c: char| c.is_alphanumeric() || "-_".contains(c));
                out += &rest[..at];
                out += if whole { "~" } else { home };
                rest = after;
            }
            out + rest
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Mark { Ok, Fact, Wrong }

#[derive(Clone, Debug, Serialize)]
pub struct Row {
    /// The heading it stands under.
    pub part: &'static str,
    pub name: String,
    pub state: Mark,
    pub says: String,
    /// What to do. Always there when something is wrong.
    pub hint: Option<String>,
}

/// A row before its heading is known.
type Line = (String, Mark, String, Option<String>);
fn ok(name: &str, says: impl Into<String>) -> Line { (name.into(), Mark::Ok, says.into(), None) }
fn fact(name: &str, says: impl Into<String>) -> Line { (name.into(), Mark::Fact, says.into(), None) }
fn wrong(name: &str, says: impl Into<String>, hint: impl Into<String>) -> Line { (name.into(), Mark::Wrong, says.into(), Some(hint.into())) }

/// The heading, what to call it when it gives no answer, and what looks.
type Part = (&'static str, &'static str, fn(&Around) -> Vec<Line>);
const PARTS: &[Part] = &[
    ("This computer", "strobe", program),
    ("This computer", "graphics card", graphics),
    ("This computer", "sound", sound),
    ("Settings", "settings", settings),
    ("Project", "found", found),
    ("Project", "check", checked),
    ("Project", "history", kept),
    ("Agents", "skill", skills),
    ("Agents", "window", opened),
    ("Agents", "agent.run", agent),
];

/// Looks at everything at the same time, each part on a thread of its own, so that one that hangs holds up nothing.
pub fn look(around: &Arc<Around>) -> Vec<Row> {
    let until = Instant::now() + around.wait;
    let begun: Vec<_> = PARTS.iter().map(|(part, name, work)| {
        let (tell, told) = channel();
        let (around, work) = (around.clone(), *work);
        // As much room as the main thread has, for deep scenes.
        let thread = std::thread::Builder::new().name(format!("strobe-doctor-{name}")).stack_size(8 << 20).spawn(move || { let _ = tell.send(work(&around)); });
        (*part, *name, thread, told)
    }).collect();
    begun.into_iter().flat_map(|(part, name, thread, told)| {
        let lines = match told.recv_timeout(until.saturating_duration_since(Instant::now())) {
            Ok(lines) => {
                // Some graphics drivers crash when the program ends while a thread that drew is still ending.
                if let Ok(t) = thread { let _ = t.join(); }
                lines
            }
            Err(RecvTimeoutError::Timeout) => vec![wrong(name, format!("gave no answer in {}", many(around.wait.as_secs().max(1) as usize, "second")), "What it asks hangs, or this computer is very busy. Everything else here counts all the same.")],
            Err(RecvTimeoutError::Disconnected) => vec![wrong(name, "could not be looked at", "This is a mistake in Strobe. Everything else here counts all the same.")],
        };
        lines.into_iter().map(|(name, state, says, hint)| Row { part, name: one_line(&around.hidden(&name)), state, says: one_line(&around.hidden(&says)), hint: hint.map(|h| one_line(&around.hidden(&h))) }).collect::<Vec<_>>()
    }).collect()
}

fn one_line(text: &str) -> String { text.split_whitespace().collect::<Vec<_>>().join(" ") }

/// The rows as a person reads them.
pub fn text(rows: &[Row]) -> String {
    let wide = rows.iter().map(|r| r.name.chars().count()).max().unwrap_or(0);
    let (mut out, mut part) = (format!("strobe {}\n", env!("CARGO_PKG_VERSION")), "");
    for r in rows {
        if r.part != part { out += &format!("\n{}\n", r.part); part = r.part; }
        let mark = match r.state { Mark::Ok => "ok", Mark::Fact => "..", Mark::Wrong => "!!" };
        out += &format!("  {mark}  {:wide$}  {}\n", r.name, r.says);
        if let Some(h) = &r.hint { out += &format!("      {:wide$}  {h}\n", ""); }
    }
    out
}

pub fn run(around: Around, fail: bool) -> Answer {
    let rows = look(&Arc::new(around));
    Answer { found: fail && rows.iter().any(|r| r.state == Mark::Wrong), ..Answer::new(text(&rows), json!({ "version": env!("CARGO_PKG_VERSION"), "parts": rows })) }
}

/// Graphics drivers keep in the home folder what they have worked out, and doctor leaves nothing behind.
///
/// Call it before anything else runs: no other thread may read the environment at the same time.
pub fn leave_nothing() {
    // SAFETY: the command calls this at its start, when there is only one thread.
    unsafe { for (name, value) in [("MESA_SHADER_CACHE_DISABLE", "true"), ("__GL_SHADER_DISK_CACHE", "0")] { std::env::set_var(name, value); } }
}

// --- This computer -----------------------------------------------------------------------

fn program(a: &Around) -> Vec<Line> {
    let there = connect::on_path();
    let real = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.into());
    if a.window {
        return vec![match there {
            Some(p) => ok("strobe", format!("the command is {}", a.shown(&p))),
            None => fact("strobe", "the command is not on the PATH. Agents in new projects look for it there"),
        }]
    }
    let me = std::env::current_exe().map(|p| real(&p)).unwrap_or_else(|_| "strobe".into());
    vec![match there {
        Some(p) if real(&p) == me => ok("strobe", a.shown(&p)),
        Some(p) => wrong("strobe", format!("this is {}, but strobe on the PATH is {}", a.shown(&me), a.shown(&p)), "Agents start the one on the PATH. Take away the one that you do not want."),
        None => fact("strobe", format!("{}, not on the PATH. Agents in new projects look for it there", a.shown(&me))),
    }]
}

fn graphics(a: &Around) -> Vec<Line> {
    let began = Instant::now();
    vec![match (a.graphics)() {
        Ok(()) => ok("graphics card", format!("drew a small picture in {} ms", began.elapsed().as_millis())),
        Err(e) => wrong("graphics card", e, "Pictures and videos need one. Install or update its driver. On Linux that is a driver for Vulkan. Everything else works."),
    }]
}

fn sound(a: &Around) -> Vec<Line> {
    vec![match (a.sound)() {
        Ok(()) => ok("sound", "the speaker can be used"),
        Err(e) => wrong("sound", e, "Everything else works. Rendering writes sound all the same."),
    }]
}

/// The way to the speaker, really opened, without a sound.
mod speaker {
    /// On Linux not with strobe-sound: that needs a library of the system, without which no command would start any more.
    #[cfg(target_os = "linux")]
    pub fn opened() -> Result<(), String> {
        match pulse() {
            Err(None) => device(),
            done => done.map_err(Option::unwrap_or_default),
        }
    }
    #[cfg(not(target_os = "linux"))]
    pub fn opened() -> Result<(), String> { strobe_sound::Speaker::default().open() }

    const NONE: &str = "no device was found";

    /// PulseAudio or PipeWire, which is where the sound of Strobe goes. None: neither is running.
    #[cfg(target_os = "linux")]
    fn pulse() -> Result<(), Option<String>> {
        use pulseaudio::{AsPlaybackSource, Client, protocol};
        let client = Client::from_env(c"strobe-doctor").map_err(|_| None)?;
        let why = |e: pulseaudio::ClientError| Some(format!("the sound server says: {e}"));
        let runtime = tokio::runtime::Builder::new_current_thread().build().map_err(|e| Some(e.to_string()))?;
        runtime.block_on(async {
            // Without a device, both have one that swallows everything.
            let sink = client.server_info().await.map_err(why)?.default_sink_name.filter(|n| !n.is_empty() && n.as_c_str() != c"auto_null").ok_or_else(|| Some(NONE.to_owned()))?;
            let info = client.sink_info_by_name(sink).await.map_err(why)?;
            let params = protocol::PlaybackStreamParams { sink_index: Some(info.index), sample_spec: info.sample_spec, channel_map: info.channel_map, flags: protocol::stream::StreamFlags { start_corked: true, ..Default::default() }, ..Default::default() };
            let quiet = |out: &mut [u8]| { out.fill(0); out.len() };
            client.create_playback_stream(params, quiet.as_playback_source()).await.map_err(why)?.delete().await.map_err(why)
        })
    }

    /// The first device of the kernel that lets itself be opened, when there is no server.
    #[cfg(target_os = "linux")]
    fn device() -> Result<(), String> {
        let list = std::fs::read_to_string("/proc/asound/pcm").unwrap_or_default();
        // "00-03: HDMI 0 : HDMI 0 : playback 1"
        let paths = list.lines().filter(|l| l.contains("playback")).filter_map(|l| { let (card, device) = l.split_once(':')?.0.split_once('-')?; Some(format!("/dev/snd/pcmC{}D{}p", card.parse::<u32>().ok()?, device.parse::<u32>().ok()?)) });
        let mut last = NONE.to_owned();
        for path in paths { match std::fs::File::options().write(true).open(&path) { Ok(_) => return Ok(()), Err(e) => last = format!("{path} could not be opened: {e}") } }
        Err(last)
    }
}

// --- Settings ----------------------------------------------------------------------------

fn settings(a: &Around) -> Vec<Line> {
    let all = a.settings();
    let (wrongs, remarks) = (all.mistakes(), all.remarks());
    let mut out = vec![];
    // What is wrong in the project's own file is in its check.
    for (file, path) in all.places().into_iter().filter(|(f, _)| *f != File::Project) {
        let mine: Vec<_> = wrongs.iter().filter(|m| m.file == file).collect();
        if let Some(first) = mine.first() {
            let says = if first.name.is_some() && quotes_nothing(file, &path, &first.found.says) { first.found.says.clone() } else if first.name.is_none() { "cannot be read".into() } else { "is wrong".into() };
            let line = first.found.line.map_or(String::new(), |n| format!("line {n}{} ", if says.starts_with("is ") || says.starts_with("cannot ") { "" } else { ":" }));
            let more = if mine.len() > 1 { format!(" And {} more.", thousands(mine.len() - 1)) } else { String::new() };
            out.push(wrong(file.name(), format!("{line}{says}{more}"), "See: strobe settings check"));
        } else if path.exists() {
            let noted = remarks.iter().filter(|m| m.file == file).count();
            out.push(if noted > 0 { fact(file.name(), format!("{}, with {}: strobe settings check", a.shown(&path), many(noted, "remark"))) } else { ok(file.name(), a.shown(&path)) });
        }
    }
    if out.is_empty() { out.push(fact("files", format!("none in {}, so everything is at its default", a.shown(&a.home.config)))); }
    out
}

/// Whether a mistake can be given to others: some repeat what stands in the file, and somebody may have put a key there.
fn quotes_nothing(file: File, path: &Path, says: &str) -> bool {
    fn none(v: &Value, says: &str) -> bool {
        match v {
            // A short one is no key, and its letters are in any sentence.
            Value::String(s) => s.trim().len() < 5 || !says.contains(s.trim()),
            Value::Array(all) => all.iter().all(|v| none(v, says)),
            Value::Object(all) => all.values().all(|v| none(v, says)),
            _ => true,
        }
    }
    file != File::Keys && std::fs::read_to_string(path).ok().and_then(|t| yaml::read(&t).ok()).is_some_and(|v| none(&v, says))
}

// --- Project -----------------------------------------------------------------------------

fn found(a: &Around) -> Vec<Line> {
    let Some(p) = &a.project else { return vec![fact("found", "none: there is no strobe.yaml in the current folder or above it")] };
    let from = std::env::current_dir().and_then(std::fs::canonicalize).ok();
    let why = match &from {
        _ if a.window => "open in this window",
        Some(f) if f == p.root() => "the current folder",
        Some(f) if f.starts_with(p.root()) => "above the current folder",
        _ => "named, or open in the window",
    };
    vec![fact("found", format!("{}, {why}", a.shown(p.root())))]
}

/// Only how much is wrong. The rest would be words of the project.
fn checked(a: &Around) -> Vec<Line> {
    let Some(p) = &a.project else { return vec![] };
    vec![match check(p).len() {
        0 => ok("check", "nothing found"),
        n => wrong("check", if n == 1 { "1 thing is wrong".into() } else { format!("{} things are wrong", thousands(n)) }, "See: strobe check"),
    }]
}

fn kept(a: &Around) -> Vec<Line> {
    let Some(p) = &a.project else { return vec![] };
    let kept = history::of_folder(&a.history, p.root()).map(|h| format!("{}, {}", many(h.steps(None).len(), "step"), size(h.room())));
    let on = history::Rules::of(&a.settings()).on;
    vec![fact("history", match (on, kept) {
        (true, Some(k)) => k,
        (true, None) => "nothing is kept yet. It begins with the next command".into(),
        (false, Some(k)) => format!("off. From before: {k}"),
        (false, None) => "off".into(),
    })]
}

fn size(bytes: u64) -> String { match bytes { 0..1_000 => many(bytes as usize, "byte"), 1_000..1_000_000 => format!("{} KB", bytes / 1_000), _ => format!("{} MB", thousands((bytes / 1_000_000) as usize)) } }

// --- Agents ------------------------------------------------------------------------------

fn skills(a: &Around) -> Vec<Line> {
    let rows: Vec<_> = skill::rows(&a.folders).into_iter().filter(|r| r.here).collect();
    if rows.is_empty() { return vec![fact("agents", "none was found that Strobe knows. Any that can run a command works too")] }
    rows.iter().map(|r| {
        let version = r.version.as_deref().unwrap_or_default();
        match (r.state, &r.reads) {
            (State::Installed, _) => ok(r.title, format!("skill {version}")),
            (State::Older, _) => wrong(r.title, format!("skill {version} is older"), "Run: strobe skill install"),
            (State::Missing, Some(other)) => ok(r.title, format!("reads the skill in {other}")),
            (State::Missing, None) => fact(r.title, "has no skill about Strobe. strobe skill install puts it in"),
            (State::Changed, _) => fact(r.title, "its skill was changed by hand"),
            (State::Link, _) => fact(r.title, "its skill is a link"),
        }
    }).collect()
}

fn opened(a: &Around) -> Vec<Line> {
    let off = a.settings().get("outside.window").is_ok_and(|g| g.value == false);
    if a.window { return vec![fact("window", if off { "open. Commands do not reach it: outside.window is off" } else { "open" })] }
    let answer = Door::read(&window::file(&a.folders.home)).and_then(|d| d.ask(json!({ "do": "ping" }), Duration::from_secs(1)));
    vec![fact("window", match (answer, &a.project) {
        (None, _) if off => "not open, or not to be reached: outside.window is off".into(),
        (None, _) => "not open".into(),
        (Some(Err(_)), _) => "open, but busy".into(),
        (Some(Ok(v)), p) => match (v["project"].as_str(), p) {
            (None, _) => "open, without a project".into(),
            (Some(open), Some(p)) if Path::new(open) == p.root() => "open, with this project".into(),
            (Some(open), _) => format!("open, with {}", a.shown(Path::new(open))),
        },
    })]
}

/// What Open my agent would start. Only the names of the programs: what they are given may be private.
fn agent(a: &Around) -> Vec<Line> {
    let all = a.settings();
    let get = |n: &str| all.get(n).ok().and_then(|g| g.value.as_str().map(str::to_owned)).unwrap_or_default();
    let run = get("agent.run");
    let program = match terminal::words(&run) {
        Ok(w) => match w.into_iter().next() { Some(p) => p, None => return vec![fact("agent.run", "not set, so Open my agent cannot start one")] },
        Err(e) => return vec![wrong("agent.run", e, "Set it in Preferences, such as: claude")],
    };
    let there = terminal::program(&program);
    vec![
        if there.is_some() { ok("agent.run", program) } else { wrong("agent.run", format!("{program} was not found"), "Install it, or name another one: strobe settings set agent.run claude") },
        match terminal::which(Some(&get("agent.terminal"))) { Ok(t) => ok("terminal", t), Err(e) => { let (says, hint) = e.split_once(". ").unwrap_or((&e, "Set agent.terminal in Preferences.")); wrong("terminal", says, hint) } },
    ]
}
