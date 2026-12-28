//! strobe skill, in home folders made for the test. The real one is never touched.
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use strobe_cli::skill;

mod pretended;
use pretended::Window;

const CLAUDE: &str = ".claude/skills/strobe/SKILL.md";
const CODEX: &str = ".agents/skills/strobe/SKILL.md";
const OPENCODE: &str = ".config/opencode/skills/strobe/SKILL.md";
const PI: &str = ".pi/agent/skills/strobe/SKILL.md";
const HERMES: &str = ".hermes/skills/strobe/SKILL.md";
const NAMES: &str = "claude, codex, opencode, pi, hermes.";

/// A home folder that goes away again.
struct Home(PathBuf);
impl Drop for Home { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
impl Home {
    /// With the folders of these agents in it.
    fn new(name: &str, agents: &[&str]) -> Home {
        let dir = std::env::temp_dir().join(format!("strobe-skill-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let h = Home(fs::canonicalize(dir).unwrap());
        for a in agents { fs::create_dir_all(h.at(a)).unwrap(); }
        h
    }
    fn at(&self, path: &str) -> PathBuf { self.0.join(path) }
    fn put(&self, path: &str, text: &str) { fs::create_dir_all(self.at(path).parent().unwrap()).unwrap(); fs::write(self.at(path), text).unwrap(); }
    fn read(&self, path: &str) -> String { fs::read_to_string(self.at(path)).unwrap() }
    fn command(&self, program: &str) -> Command {
        let mut c = Command::new(program);
        c.current_dir(&self.0).env_clear().env("HOME", &self.0).env("PATH", std::env::var_os("PATH").unwrap_or_default());
        c
    }
    /// The exit code, and all that it says.
    fn run(&self, args: &[&str]) -> (i32, String) { said(self.command(env!("CARGO_BIN_EXE_strobe")).arg("skill").args(args).output().unwrap()) }
    #[track_caller]
    fn says(&self, args: &[&str]) -> String { let (code, says) = self.run(args); assert_eq!(code, 0, "{args:?} {says}"); says }
    /// Every file and link, by its path.
    fn all(&self) -> Vec<String> {
        let (mut out, mut left) = (vec![], vec![self.0.clone()]);
        while let Some(dir) = left.pop() { for e in fs::read_dir(dir).unwrap().flatten() { if e.file_type().unwrap().is_dir() { left.push(e.path()) } else { out.push(e.path().strip_prefix(&self.0).unwrap().to_string_lossy().into_owned()) } } }
        out.sort();
        out
    }
}
fn said(o: Output) -> (i32, String) { (o.status.code().unwrap(), String::from_utf8(o.stdout).unwrap() + &String::from_utf8(o.stderr).unwrap()) }

/// As a Strobe before this one would have written it.
fn older() -> String { let text = "---\nname: strobe\n---\nOlder words.\n"; format!("{text}<!-- strobe 0.0.9 {} -->\n", &blake3::hash(text.as_bytes()).to_hex()[..16]) }

#[test]
fn one_agent_and_twice_the_same() {
    let h = Home::new("one", &[".codex"]);
    assert_eq!(h.says(&["install", "--agent", "claude"]), format!("Installed the strobe skill for Claude Code: ~/{CLAUDE}\n"));
    assert_eq!(h.all(), [CLAUDE]);
    let (first, time) = (h.read(CLAUDE), fs::metadata(h.at(CLAUDE)).unwrap().modified().unwrap());
    assert_eq!(h.says(&["install", "--agent", "claude"]), format!("The strobe skill for Claude Code is up to date: ~/{CLAUDE}\n"));
    assert_eq!((h.read(CLAUDE), fs::metadata(h.at(CLAUDE)).unwrap().modified().unwrap()), (first, time));
    // Two of them, each with the option.
    h.says(&["install", "--agent", "codex", "--agent", "hermes"]);
    assert_eq!(h.all(), [CODEX, CLAUDE, HERMES]);
}

#[test]
fn those_that_are_here() {
    let h = Home::new("here", &[]);
    assert_eq!(h.run(&["install"]), (1, format!("No agent was found on this computer. Name one with --agent: {NAMES}\n")));
    let (code, says) = h.run(&["install", "--agent", "claude", "--agent", "hermse"]);
    assert_eq!((code, says), (2, format!("There is no agent \"hermse\". Did you mean hermes? Name one with --agent: {NAMES}\n")));
    assert!(h.all().is_empty());
    let h = Home::new("some", &[".codex", ".hermes"]);
    assert_eq!(h.says(&["install"]), format!("Installed the strobe skill for Codex: ~/{CODEX}\nInstalled the strobe skill for Hermes: ~/{HERMES}\n"));
    assert_eq!(h.all(), [CODEX, HERMES]);
    let list = h.says(&["list"]);
    assert_eq!(list, format!("claude    not found here\ncodex     up to date: ~/{CODEX}\nopencode  not found here\npi        not found here\nhermes    up to date: ~/{HERMES}\n"));
    // What goes with what.
    for args in [&["--agent", "codex"][..], &["list", "--agent", "codex"], &["remove", "--force"], &["--force"]] { assert_eq!(h.run(args).0, 2, "{args:?}"); }
    let json: Value = serde_json::from_str(&h.says(&["list", "--json"])).unwrap();
    assert_eq!((&json["agents"][1]["state"], &json["agents"][0]["here"]), (&Value::from("installed"), &Value::from(false)));
}

#[test]
fn the_two_variables_count() {
    let h = Home::new("moved", &["work/claude", "work/codex"]);
    let run = |args: &[&str]| said(h.command(env!("CARGO_BIN_EXE_strobe")).arg("skill").args(args).env("CLAUDE_CONFIG_DIR", h.at("work/claude")).env("CODEX_HOME", h.at("work/codex")).output().unwrap());
    assert_eq!(run(&["install"]).0, 0);
    // Codex reads the skills of the home folder, wherever its own folder is.
    assert_eq!(h.all(), [CODEX, "work/claude/skills/strobe/SKILL.md"]);
    // opencode looks in ~/.claude only, so there it needs its own.
    fs::remove_file(h.at(CODEX)).unwrap();
    assert_eq!(run(&["install", "--agent", "opencode"]).0, 0);
    assert!(h.at(OPENCODE).exists());
}

#[test]
fn no_agent_gets_it_twice() {
    let h = Home::new("alone", &[".config/opencode"]);
    h.says(&["install"]);
    assert_eq!(h.all(), [OPENCODE]);
    // Claude Code came later. Then its own would win over the newer one, so it goes.
    fs::create_dir(h.at(".claude")).unwrap();
    assert_eq!(h.says(&["install"]), format!("Installed the strobe skill for Claude Code: ~/{CLAUDE}\nopencode reads the one in ~/.claude, so its own is gone: ~/{OPENCODE}\n"));
    assert_eq!(h.all(), [CLAUDE]);
    assert!(h.says(&["install"]).ends_with("opencode reads the one in ~/.claude.\n"));
    assert!(h.says(&["install", "--agent", "opencode"]).ends_with("opencode reads the one in ~/.claude.\n"));
    assert!(h.says(&["list"]).contains("opencode  reads the one in ~/.claude\n"));
    assert_eq!(h.all(), [CLAUDE]);
    // pi and opencode read what Codex reads.
    let h = Home::new("codex", &[".codex", ".config/opencode", ".pi/agent"]);
    assert!(h.says(&["install"]).ends_with("opencode reads the one in ~/.agents.\npi reads the one in ~/.agents.\n"));
    assert_eq!(h.all(), [CODEX]);
    let h = Home::new("pi", &[".pi/agent"]);
    h.says(&["install"]);
    assert_eq!(h.all(), [PI]);
}

#[test]
fn nothing_of_anybody_is_written_over() {
    let h = Home::new("changed", &[".claude", ".codex", ".hermes"]);
    let today = skill::whole();
    let mine = today.replace("cartoons", "films");
    h.put(CLAUDE, &older());
    h.put(CODEX, &mine);
    assert!(h.says(&["list"]).contains(&format!("claude    older: ~/{CLAUDE}\ncodex     changed by hand: ~/{CODEX}\n")));
    let (code, says) = h.run(&["install"]);
    assert_eq!((code, says), (1, format!("Updated the strobe skill for Claude Code: ~/{CLAUDE}\n~/{CODEX} was changed by hand. --force writes over it.\nInstalled the strobe skill for Hermes: ~/{HERMES}\n")));
    assert_eq!((h.read(CLAUDE), h.read(CODEX), h.read(HERMES)), (today.clone(), mine, today.clone()));
    h.says(&["install", "--force"]);
    assert_eq!(h.read(CODEX), today);
    // Other line ends are no change.
    h.put(CODEX, &older().replace('\n', "\r\n"));
    h.says(&["install", "--agent", "codex"]);
    assert_eq!(h.read(CODEX), today);
}

#[test]
fn one_that_fails_does_not_stop_the_others() {
    let h = Home::new("fails", &[".claude", ".hermes"]);
    // A file where the folder belongs.
    h.put(".claude/skills", "mine\n");
    let (code, says) = h.run(&["install"]);
    assert!(code == 1 && says.starts_with(&format!("~/{CLAUDE} could not be saved: ")) && says.ends_with(&format!("Installed the strobe skill for Hermes: ~/{HERMES}\n")), "{says}");
    assert_eq!((h.read(".claude/skills").as_str(), h.read(HERMES)), ("mine\n", skill::whole()));
}

#[cfg(unix)]
#[test]
fn a_link_stays_a_link() {
    let h = Home::new("link", &[".claude/skills", ".codex", ".hermes/skills/strobe"]);
    h.put("mine/strobe/SKILL.md", &older());
    h.put("mine/one.md", "mine\n");
    std::os::unix::fs::symlink(h.at("mine/strobe"), h.at(".claude/skills/strobe")).unwrap();
    std::os::unix::fs::symlink(h.at("mine/one.md"), h.at(HERMES)).unwrap();
    for args in [&["install"][..], &["install", "--force"], &["remove"]] {
        let (code, says) = h.run(args);
        assert!(code == 1 && says.contains(&format!("~/{CLAUDE} is a link, so it is left as it is.\n")) && says.contains(&format!("~/{HERMES} is a link")) && says.contains("strobe skill for Codex"), "{says}");
        assert!(fs::symlink_metadata(h.at(".claude/skills/strobe")).unwrap().is_symlink() && fs::symlink_metadata(h.at(HERMES)).unwrap().is_symlink());
        assert_eq!((h.read("mine/strobe/SKILL.md"), h.read("mine/one.md").as_str()), (older(), "mine\n"));
    }
    // Two agents with one folder for all skills: it is no second one, and nothing is taken away.
    let h = Home::new("both", &[".claude/skills", ".config/opencode"]);
    std::os::unix::fs::symlink(h.at(".claude/skills"), h.at(".config/opencode/skills")).unwrap();
    for _ in 0..2 { h.says(&["install"]); assert_eq!(h.read(CLAUDE), skill::whole()); }
}

#[test]
fn removing_takes_only_ours() {
    let h = Home::new("remove", &[".claude", ".codex", ".hermes"]);
    assert_eq!(h.says(&["remove"]), "No agent has the strobe skill.\n");
    h.says(&["install"]);
    h.put(".claude/skills/other/SKILL.md", "other\n");
    h.put(".hermes/skills/strobe/notes.md", "mine\n");
    h.put(CODEX, "mine\n");
    assert_eq!(h.says(&["remove", "--agent", "hermes"]), format!("Removed the strobe skill for Hermes: ~/{HERMES}\n"));
    assert!(h.at(CLAUDE).exists());
    let (code, says) = h.run(&["remove"]);
    assert_eq!((code, says), (1, format!("Removed the strobe skill for Claude Code: ~/{CLAUDE}\n~/{CODEX} was changed by hand, so it stays.\n")));
    assert_eq!(h.all(), [CODEX, ".claude/skills/other/SKILL.md", ".hermes/skills/strobe/notes.md"]);
    assert!(!h.at(".claude/skills/strobe").exists());
}

#[test]
fn what_it_prints_is_what_is_installed() {
    let h = Home::new("print", &[".claude"]);
    h.says(&["install"]);
    let (printed, file) = (h.says(&[]), h.read(CLAUDE));
    let last = file.strip_prefix(&printed).unwrap();
    assert_eq!(last, format!("<!-- strobe {} {} -->\n", env!("CARGO_PKG_VERSION"), &blake3::hash(printed.as_bytes()).to_hex()[..16]));
    assert!(file.lines().count() <= 90, "{}", file.lines().count());
    let head = strobe_core::yaml::read(printed.strip_prefix("---\n").unwrap().split_once("\n---\n").unwrap().0).unwrap();
    assert_eq!(head["name"], "strobe");
    assert!(head["description"].as_str().is_some_and(|d| d.starts_with("Use when making") && d.contains("strobe.yaml")));
    assert_eq!(head.as_object().unwrap().len(), 2);
}

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap().flatten() { if e.path().is_dir() { copy(&e.path(), &to.join(e.file_name())) } else { fs::copy(e.path(), to.join(e.file_name())).unwrap(); } }
}

#[test]
fn every_line_in_it_runs() {
    let h = Home::new("lines", &[]);
    copy(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/first-bounce"), &h.at("film"));
    let _window = Window::willing(&h.0, &h.at("film"));
    let bin = Path::new(env!("CARGO_BIN_EXE_strobe")).parent().unwrap().to_owned();
    let paths = std::env::join_paths([bin].into_iter().chain(std::env::split_paths(&std::env::var_os("PATH").unwrap()))).unwrap();
    let mut seen = vec![];
    for line in skill::TEXT.lines().filter(|l| l.starts_with("strobe ")) {
        // A new project is made where there is none yet.
        let from = if line.starts_with("strobe new") { h.0.clone() } else { h.at("film") };
        let (code, says) = said(h.command("sh").current_dir(from).env("PATH", &paths).env("TMPDIR", &h.0).args(["-c", line]).output().unwrap());
        seen.push(line.split(' ').nth(1).unwrap());
        if says.contains("graphics card") { eprintln!("skipped: {says}"); continue }
        assert_eq!(code, 0, "{line}\n{says}");
    }
    assert_eq!(seen, ["new", "project", "look", "change", "picture", "check", "commands", "window"]);
}
