//! strobe skill: one short skill that tells the agents on this computer about Strobe. It lies in their own folders, so it
//! never writes over what somebody changed: the last line of the file says what we wrote.
//! Where each one reads skills was looked up in its own documentation on 28 December 2026.
use crate::tools::{Answer, Wrong, listed};
use serde::Serialize;
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use strobe_core::project::{put_file, stamp_of};

/// The skill, without the line at its end.
pub const TEXT: &str = include_str!("skill.md");
pub const WAYS: [&str; 3] = ["install", "list", "remove"];
pub const MORE: &str = "Without --agent, install takes every agent that is found here, and remove every one that has the skill. The names are claude, codex, opencode, pi and hermes.\nAfter an update of Strobe, install again: list says which ones are older. One that somebody changed stays as it is, and the exit code is 1. A link always stays as it is.";

/// The environment variables that move an agent's folder, by their place in Folders.
const MOVES: [&str; 2] = ["CLAUDE_CONFIG_DIR", "CODEX_HOME"];
const CLAUDE: Option<usize> = Some(0);
const CODEX: Option<usize> = Some(1);

struct Agent {
    name: &'static str,
    title: &'static str,
    /// It is on this computer when there is this folder, in the home folder.
    own: &'static str,
    /// Which of MOVES names another folder in its place.
    moved: Option<usize>,
    /// The folder with its skills: within its own, or else in the home folder.
    skills: Skills,
    /// Folders of others, in the home folder, that it reads too. It wants each name once.
    reads: &'static [&'static str],
}
enum Skills { Own(&'static str), Home(&'static str) }

const FOR_ALL: &str = ".agents/skills";
/// Those whose skills others read come first.
const AGENTS: &[Agent] = &[
    Agent { name: "claude", title: "Claude Code", own: ".claude", moved: CLAUDE, skills: Skills::Own("skills"), reads: &[] },
    Agent { name: "codex", title: "Codex", own: ".codex", moved: CODEX, skills: Skills::Home(FOR_ALL), reads: &[] },
    Agent { name: "opencode", title: "opencode", own: ".config/opencode", moved: None, skills: Skills::Own("skills"), reads: &[".claude/skills", FOR_ALL] },
    Agent { name: "pi", title: "pi", own: ".pi/agent", moved: None, skills: Skills::Own("skills"), reads: &[FOR_ALL] },
    Agent { name: "hermes", title: "Hermes", own: ".hermes", moved: None, skills: Skills::Own("skills"), reads: &[] },
];

/// Where the agents' folders are.
pub struct Folders { pub home: PathBuf, moved: [Option<PathBuf>; 2] }

impl Folders {
    /// From the environment.
    pub fn here() -> Result<Folders, Wrong> {
        let home = std::env::home_dir().filter(|h| !h.as_os_str().is_empty()).ok_or_else(|| Wrong::from("There is no home folder.".to_owned()))?;
        Ok(Folders { home, moved: MOVES.map(|n| std::env::var_os(n).filter(|v| !v.is_empty()).map(PathBuf::from)) })
    }
    /// Only this home folder counts, whatever the environment says.
    pub fn of(home: PathBuf) -> Folders { Folders { home, moved: [None, None] } }

    fn own(&self, a: &Agent) -> PathBuf { a.moved.and_then(|i| self.moved[i].clone()).unwrap_or_else(|| self.home.join(a.own)) }
    /// The folder of the skill. Only SKILL.md in it is ours.
    fn skill(&self, a: &Agent) -> PathBuf { match a.skills { Skills::Own(at) => self.own(a).join(at), Skills::Home(at) => self.home.join(at) }.join("strobe") }
    /// The folder of another agent whose skill named strobe this one reads: "~/.claude".
    fn shared(&self, a: &Agent) -> Option<String> {
        let mine = fs::canonicalize(self.skill(a)).ok();
        a.reads.iter().find_map(|at| {
            let other = self.home.join(at).join("strobe");
            // Two agents may have one folder for their skills, by a link.
            let is_mine = mine.is_some() && fs::canonicalize(&other).ok() == mine;
            (!is_mine && other.join("SKILL.md").is_file()).then(|| format!("~/{}", at.trim_end_matches("/skills")))
        })
    }
    /// A path as a person writes it.
    fn shown(&self, path: &Path) -> String { path.strip_prefix(&self.home).map_or_else(|_| path.display().to_string(), |p| Path::new("~").join(p).display().to_string()) }
}

/// What lies where an agent's skill belongs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Missing,
    /// Ours, as this Strobe writes it.
    Installed,
    /// Ours, from another Strobe, and nobody changed it.
    Older,
    Changed,
    /// The folder or the file is a link.
    Link,
}

/// How it stands with one agent.
#[derive(Clone, Debug, Serialize)]
pub struct Row {
    pub name: &'static str,
    pub title: &'static str,
    /// Whether the agent is on this computer.
    pub here: bool,
    pub state: State,
    /// Which Strobe wrote it, when it is still as it was written.
    pub version: Option<String>,
    pub path: String,
    /// The folder of another agent whose skill it reads: "~/.claude".
    pub reads: Option<String>,
}

/// What is written: the skill, and a last line with the version and a hash of all above it.
pub fn whole() -> String { signed(TEXT, env!("CARGO_PKG_VERSION")) }
fn signed(text: &str, version: &str) -> String { format!("{text}{}\n", mark(text, version)) }
fn mark(text: &str, version: &str) -> String { format!("<!-- strobe {version} {} -->", &blake3::hash(text.as_bytes()).to_hex()[..16]) }

/// Whether a file is as some Strobe wrote it.
fn is_ours(text: &str) -> bool { written_by(text).is_some() }

/// The version of the Strobe that wrote it. None: somebody changed it.
fn written_by(text: &str) -> Option<&str> {
    let end = text.trim_end_matches('\n').rfind('\n').map_or(0, |at| at + 1);
    let (above, last) = text.split_at(end);
    let version = last.strip_prefix("<!-- strobe ").and_then(|l| l.split(' ').next()).unwrap_or_default();
    (last == format!("{}\n", mark(above, version))).then_some(version)
}

fn state(folder: &Path) -> State {
    let file = folder.join("SKILL.md");
    let is_link = |p: &Path| fs::symlink_metadata(p).is_ok_and(|m| m.is_symlink());
    if is_link(folder) || is_link(&file) { return State::Link }
    match fs::read(&file) {
        Ok(bytes) => {
            let text = String::from_utf8_lossy(&bytes).replace("\r\n", "\n");
            if text == whole() { State::Installed } else if is_ours(&text) { State::Older } else { State::Changed }
        }
        Err(e) if matches!(e.kind(), std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory) => State::Missing,
        // Something is there that we did not write.
        Err(_) => State::Changed,
    }
}

fn row(f: &Folders, a: &Agent) -> Row {
    let folder = f.skill(a);
    let version = fs::read(folder.join("SKILL.md")).ok().and_then(|b| written_by(&String::from_utf8_lossy(&b).replace("\r\n", "\n")).map(str::to_owned));
    Row { name: a.name, title: a.title, here: f.own(a).is_dir(), state: state(&folder), version, path: f.shown(&folder.join("SKILL.md")), reads: f.shared(a) }
}

/// Every agent we know, found here or not.
pub fn rows(f: &Folders) -> Vec<Row> { AGENTS.iter().map(|a| row(f, a)).collect() }

fn names() -> String { AGENTS.iter().map(|a| a.name).collect::<Vec<_>>().join(", ") }

/// Those that are meant, in the order of the list. None: nobody was named.
fn named(given: &[&str]) -> Result<Option<Vec<&'static Agent>>, Wrong> {
    for name in given {
        if !AGENTS.iter().any(|a| a.name == *name) {
            let near = strobe_game::hint(name, AGENTS.iter().map(|a| a.name));
            return Err(Wrong::written(format!("There is no agent \"{name}\".{near}"), format!("Name one with --agent: {}.", names())))
        }
    }
    Ok((!given.is_empty()).then(|| AGENTS.iter().filter(|a| given.contains(&a.name)).collect()))
}

/// What was done for each agent, in sentences. `left`: one is as it was, though it was asked for. `failed`: files that
/// could not be written or removed.
#[derive(Default)]
struct Done { lines: Vec<String>, rows: Vec<Row>, left: bool, failed: Vec<String> }
impl Done {
    fn say(&mut self, line: String) { self.lines.push(line); }
    fn leave(&mut self, line: String) { self.left = true; self.say(line); }
    fn fail(&mut self, line: String) { self.failed.push(line.clone()); self.leave(line); }
    fn answer(self) -> Answer { Answer { found: self.left, ..Answer::new(self.lines.join("\n"), json!({ "agents": self.rows, "says": self.lines, "failed": self.failed })) } }
}

/// Puts the skill in for these agents, or for all that are here. `force`: also over one that somebody changed.
pub fn install(f: &Folders, agents: &[&str], force: bool) -> Result<Answer, Wrong> {
    let all = named(agents)?.unwrap_or_else(|| AGENTS.iter().filter(|a| f.own(a).is_dir()).collect());
    if all.is_empty() { return Err(Wrong::new("no-agent", "No agent was found on this computer.", Some(format!("Name one with --agent: {}.", names())))) }
    let mut done = Done::default();
    for a in all {
        let folder = f.skill(a);
        let file = folder.join("SKILL.md");
        // From before it is looked at: what somebody writes from then on is not written over.
        let stamp = stamp_of(&file);
        let now = row(f, a);
        let (title, path) = (a.title, &now.path);
        match now.state {
            State::Link => done.leave(is_link(&now)),
            State::Changed if !force => done.leave(format!("{path} was changed by hand. --force writes over it.")),
            // Its own would be a second one of the same name.
            State::Missing | State::Installed | State::Older if let Some(other) = &now.reads => {
                if now.state == State::Missing { done.say(format!("{title} reads the one in {other}.")); }
                else { match take_away(&folder) { Ok(()) => done.say(format!("{title} reads the one in {other}, so its own is gone: {path}")), Err(e) => done.fail(format!("{path} could not be removed: {e}")) } }
            }
            State::Installed => done.say(format!("The strobe skill for {title} is up to date: {path}")),
            State::Missing | State::Older | State::Changed => {
                match put_file(&file, path, &whole(), Some(&stamp), false) {
                    Ok(()) => done.say(format!("{} the strobe skill for {title}: {path}", if now.state == State::Older { "Updated" } else { "Installed" })),
                    Err(e) => done.fail(e),
                }
            }
        }
        done.rows.push(row(f, a));
    }
    Ok(done.answer())
}

fn is_link(r: &Row) -> String { format!("{} is a link, so it is left as it is.", r.path) }

/// Removes our file, and its folder when nothing else is in it.
fn take_away(folder: &Path) -> std::io::Result<()> { fs::remove_file(folder.join("SKILL.md"))?; let _ = fs::remove_dir(folder); Ok(()) }

fn remove(f: &Folders, agents: &[&str]) -> Result<Answer, Wrong> {
    let named = named(agents)?;
    let mut done = Done::default();
    for a in named.clone().unwrap_or_else(|| AGENTS.iter().collect()) {
        let now = row(f, a);
        match now.state {
            State::Missing => { if named.is_some() { done.say(format!("{} has no strobe skill of its own.", a.title)); } }
            State::Link => done.leave(is_link(&now)),
            State::Changed => done.leave(format!("{} was changed by hand, so it stays.", now.path)),
            State::Installed | State::Older => match take_away(&f.skill(a)) {
                Ok(()) => done.say(format!("Removed the strobe skill for {}: {}", a.title, now.path)),
                Err(e) => done.fail(format!("{} could not be removed: {e}", now.path)),
            },
        }
        done.rows.push(row(f, a));
    }
    if done.lines.is_empty() { done.say("No agent has the strobe skill.".into()); }
    Ok(done.answer())
}

fn list(f: &Folders) -> Answer {
    let rows = rows(f);
    let wide = AGENTS.iter().map(|a| a.name.len()).max().unwrap_or(0);
    let says = |r: &Row| match (r.state, &r.reads) {
        (State::Missing, _) if !r.here => "not found here".into(),
        (State::Missing, Some(other)) => format!("reads the one in {other}"),
        (State::Missing, None) => "not installed".into(),
        (State::Installed, _) => format!("up to date: {}", r.path),
        (State::Older, _) => format!("older: {}", r.path),
        (State::Changed, _) => format!("changed by hand: {}", r.path),
        (State::Link, _) => format!("a link: {}", r.path),
    };
    let mut lines: Vec<String> = rows.iter().map(|r| format!("{:wide$}  {}", r.name, says(r))).collect();
    if rows.iter().any(|r| r.here && (r.state == State::Older || r.state == State::Missing && r.reads.is_none())) { lines.push("Install it, or make it new: strobe skill install".into()); }
    Answer::new(lines.join("\n"), json!({ "agents": rows }))
}

pub fn run(input: &Value) -> Result<Answer, Wrong> {
    let agents: Vec<&str> = input["agent"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let (way, force) = (input["do"].as_str(), input["force"] == true);
    let goes_with = |option: &str, ways: &[&str]| Wrong::written(format!("--{option} goes with {}.", listed(ways)), "See: strobe help skill");
    if !agents.is_empty() && !matches!(way, Some("install" | "remove")) { return Err(goes_with("agent", &["install", "remove"])) }
    if force && way != Some("install") { return Err(goes_with("force", &["install"])) }
    match way {
        None => Ok(Answer::new(TEXT, json!({ "text": TEXT }))),
        Some("install") => install(&Folders::here()?, &agents, force),
        Some("remove") => remove(&Folders::here()?, &agents),
        Some(_) => Ok(list(&Folders::here()?)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_knows_what_a_strobe_wrote() {
        assert!(is_ours(&whole()) && is_ours(&signed("Older words.\n", "0.0.9")));
        for other in ["", "\n", "words", &whole().replace("cartoons", "films"), &(whole() + "\n"), &(whole() + "more\n"), whole().trim_end(), TEXT] { assert!(!is_ours(other), "{other}"); }
    }
}
