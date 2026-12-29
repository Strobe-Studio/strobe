//! strobe doctor, in home folders made for the test.
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};
use strobe_cli::doctor::{self, Around, Mark, Row};
use strobe_cli::skill::{self, Folders};
use strobe_core::Project;
use strobe_core::settings::Home;

mod pretended;
use pretended::Window;

const SKILL: &str = "home/.claude/skills/strobe/SKILL.md";

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap().flatten() { if e.path().is_dir() { copy(&e.path(), &to.join(e.file_name())) } else { fs::copy(e.path(), to.join(e.file_name())).unwrap(); } }
}

/// A home folder with Claude Code and the skill in it, and a copy of the example.
struct Room(PathBuf);
impl Drop for Room { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
impl Room {
    fn new(name: &str) -> Room {
        let dir = std::env::temp_dir().join(format!("strobe-doctor-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        copy(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/first-bounce"), &dir.join("home/film"));
        let r = Room(fs::canonicalize(dir).unwrap());
        r.put(SKILL, &skill::whole());
        r.put("home/.config/strobe/preferences.yaml", "look: { text: 14 }\n");
        r
    }
    fn at(&self, path: &str) -> PathBuf { self.0.join(path) }
    fn put(&self, path: &str, text: &str) { fs::create_dir_all(self.at(path).parent().unwrap()).unwrap(); fs::write(self.at(path), text).unwrap(); }
    /// All of it as it would be here, with a graphics card and a speaker that work.
    fn around(&self) -> Around {
        let home = self.at("home");
        Around { project: Some(Project::seen(&self.at("home/film")).unwrap()), home: Home { config: home.join(".config/strobe"), state: home.join(".local/state/strobe") }, folders: Folders::of(home.clone()),
            history: home.join(".local/share/strobe/history"), window: false, graphics: || Ok(()), sound: || Ok(()), wait: Duration::from_secs(5) }
    }
    /// The real command: its exit code and all that it says.
    fn run(&self, from: &str, args: &[&str]) -> (i32, String) {
        let mut c = Command::new(env!("CARGO_BIN_EXE_strobe"));
        c.current_dir(self.at(from)).env_clear().env("HOME", self.at("home")).env("PATH", std::env::var_os("PATH").unwrap_or_default());
        // Where the sound server is.
        if let Some(run) = std::env::var_os("XDG_RUNTIME_DIR") { c.env("XDG_RUNTIME_DIR", run); }
        let o = c.args(args).output().unwrap();
        (o.status.code().unwrap(), String::from_utf8(o.stdout).unwrap() + &String::from_utf8(o.stderr).unwrap())
    }
    /// Every file with its time and text.
    fn all(&self) -> BTreeMap<PathBuf, (SystemTime, Vec<u8>)> {
        let (mut out, mut left) = (BTreeMap::new(), vec![self.0.clone()]);
        while let Some(dir) = left.pop() { for e in fs::read_dir(&dir).unwrap().flatten() { if e.path().is_dir() { left.push(e.path()); } else { out.insert(e.path(), (e.metadata().unwrap().modified().unwrap(), fs::read(e.path()).unwrap())); } } 
            // A folder has no text, and its time says nothing that its files do not.
            out.insert(dir, (SystemTime::UNIX_EPOCH, vec![]));
        }
        out
    }
}
fn look(a: Around) -> Vec<Row> { doctor::look(&Arc::new(a)) }
#[track_caller]
fn row<'a>(rows: &'a [Row], name: &str) -> &'a Row { rows.iter().find(|r| r.name == name).unwrap_or_else(|| panic!("no {name} in {}", doctor::text(rows))) }
#[track_caller]
fn is(rows: &[Row], name: &str, mark: Mark, says: &str) { let r = row(rows, name); assert_eq!((r.state, r.says.as_str()), (mark, says)); assert_eq!(r.hint.is_some(), mark == Mark::Wrong, "{r:?}"); }

#[test]
fn when_all_is_well() {
    let r = Room::new("well");
    let rows = look(r.around());
    assert!(rows.iter().all(|r| r.state != Mark::Wrong), "{}", doctor::text(&rows));
    assert!(row(&rows, "graphics card").says.starts_with("drew a small picture in "));
    is(&rows, "preferences.yaml", Mark::Ok, "~/.config/strobe/preferences.yaml");
    is(&rows, "found", Mark::Fact, "~/film, named, or open in the window");
    is(&rows, "check", Mark::Ok, "nothing found");
    is(&rows, "history", Mark::Fact, "nothing is kept yet. It begins with the next command");
    is(&rows, "Claude Code", Mark::Ok, concat!("skill ", env!("CARGO_PKG_VERSION")));
    is(&rows, "window", Mark::Fact, "not open");
    let text = doctor::text(&rows);
    assert!(text.starts_with(concat!("strobe ", env!("CARGO_PKG_VERSION"), "\n\nThis computer\n")) && text.contains("\nProject\n  ..  found             ~/film") && text.contains("\n  ok  check             nothing found\n"), "{text}");
    let _window = Window::willing(&r.at("home"), &r.at("home/film"));
    is(&look(r.around()), "window", Mark::Fact, "open, with this project");
    is(&look(Around { window: true, ..r.around() }), "found", Mark::Fact, "~/film, open in this window");
}

#[test]
fn what_is_wrong_says_what_to_do() {
    let r = Room::new("wrong");
    r.put("home/.config/strobe/models.yaml", "image:\n  use: a\n  a:\n    key: example\n");
    let old = "---\nname: strobe\n---\nOlder words.\n";
    r.put(SKILL, &format!("{old}<!-- strobe 0.0.9 {} -->\n", &blake3::hash(old.as_bytes()).to_hex()[..16]));
    r.put("home/film/docs/broken.md", "[[nowhere]]\n");
    r.put("home/.config/strobe/preferences.yaml", "agent:\n  run: no-such-agent --word\n  terminal: no-such-terminal {run}\n");
    let rows = look(Around { graphics: || Err("No graphics card to draw with: none".into()), sound: || Err("no device was found".into()), ..r.around() });
    is(&rows, "models.yaml", Mark::Wrong, "line 3: models.image.a has no url, comfy or run. Give it one of them.");
    assert_eq!(row(&rows, "models.yaml").hint.as_deref(), Some("See: strobe settings check"));
    is(&rows, "Claude Code", Mark::Wrong, "skill 0.0.9 is older");
    assert_eq!(row(&rows, "Claude Code").hint.as_deref(), Some("Run: strobe skill install"));
    is(&rows, "check", Mark::Wrong, "1 thing is wrong");
    is(&rows, "graphics card", Mark::Wrong, "No graphics card to draw with: none");
    is(&rows, "sound", Mark::Wrong, "no device was found");
    is(&rows, "agent.run", Mark::Wrong, "no-such-agent was not found");
    is(&rows, "terminal", Mark::Wrong, "No terminal was found");
    let text = doctor::text(&rows);
    assert!(text.contains("\n  !!  Claude Code       skill 0.0.9 is older\n                        Run: strobe skill install\n"), "{text}");
    // One that cannot be read at all.
    r.put("home/.config/strobe/models.yaml", "image: a: b\n");
    assert!(row(&look(r.around()), "models.yaml").says.starts_with("line 1 cannot be read"));
}

#[test]
fn the_exit_code_is_1_only_when_asked() {
    let r = Room::new("exit");
    r.put("home/.config/strobe/models.yaml", "image:\n  a: { key: b }\n");
    for (args, code) in [(&["doctor"][..], 0), (&["doctor", "--json"], 0), (&["doctor", "--fail"], 1), (&["doctor", "--fail", "--json"], 1)] { assert_eq!(r.run("home/film", args).0, code, "{args:?}"); }
    let mut well = r.around();
    well.home.config = r.at("nothing");
    assert!(!doctor::run(well, true).found);
    assert!(doctor::run(r.around(), true).found && !doctor::run(r.around(), false).found);
    let (_, says) = r.run("home/film/docs", &["doctor", "--json"]);
    let v: Value = serde_json::from_str(&says).unwrap();
    assert_eq!(v["version"], env!("CARGO_PKG_VERSION"));
    let one = |name: &str| v["parts"].as_array().unwrap().iter().find(|p| p["name"] == name).unwrap_or_else(|| panic!("no {name}: {says}")).clone();
    assert_eq!(one("found"), json!({ "part": "Project", "name": "found", "state": "fact", "says": "~/film, above the current folder", "hint": null }));
    assert_eq!((&one("models.yaml")["state"], &one("models.yaml")["hint"]), (&json!("wrong"), &json!("See: strobe settings check")));
    // Whatever there is on this computer, it is said.
    for name in ["graphics card", "sound"] { assert!(one(name)["says"].as_str().is_some_and(|s| !s.is_empty())); }
    // Outside of a project.
    let (code, says) = r.run("home", &["doctor"]);
    assert!(code == 0 && says.contains("none: there is no strobe.yaml in the current folder or above it") && !says.contains("  check  "), "{says}");
}

#[test]
fn one_that_hangs_is_given_up() {
    let r = Room::new("hangs");
    fn hangs() -> Result<(), String> { std::thread::sleep(Duration::from_secs(3600)); Ok(()) }
    let began = Instant::now();
    let rows = look(Around { graphics: hangs, sound: || panic!("on purpose, in a test"), ..r.around() });
    let took = began.elapsed();
    assert!(took >= Duration::from_secs(5) && took < Duration::from_secs(8), "{took:?}");
    is(&rows, "graphics card", Mark::Wrong, "gave no answer in 5 seconds");
    is(&rows, "sound", Mark::Wrong, "could not be looked at");
    is(&rows, "check", Mark::Ok, "nothing found");
    is(&rows, "Claude Code", Mark::Ok, concat!("skill ", env!("CARGO_PKG_VERSION")));
}

#[test]
fn it_can_be_given_to_others() {
    let r = Room::new("private");
    const SECRETS: [&str; 5] = ["my-very-secret-key", "another-secret", "The butler did it", "secret-word", "third-secret"];
    r.put("home/.config/strobe/keys.yaml", &format!("example: {}\n{}\n", SECRETS[0], SECRETS[1]));
    // A key where a name belongs, and one in a value that is wrong.
    r.put("home/.config/strobe/models.yaml", &format!("image:\n  a: {{ url: \"https://example.com\", key: {} }}\n  b: {{ run: [\"{}\"] }}\n", SECRETS[1], SECRETS[4]));
    r.put("home/.config/strobe/preferences.yaml", &format!("agent:\n  run: sh --key {}\nlook:\n  text: {}\n", SECRETS[3], SECRETS[4]));
    r.put("home/film/docs/plot.md", &format!("# {}\n\n[[{}]]\n", SECRETS[2], SECRETS[2]));
    r.run("home/film", &["notes", "add", "docs/plot.md", SECRETS[2]]);
    for args in [&["doctor"][..], &["doctor", "--json"]] { for from in ["home/film", "home/film/docs", "home"] {
        let (code, says) = r.run(from, args);
        assert_eq!(code, 0, "{says}");
        for s in SECRETS { assert!(!says.contains(s), "{s} is in {says}"); }
        assert!(!says.contains(r.at("home").to_str().unwrap()) && (from == "home" || says.contains("~/film, ")), "{says}");
        assert!(says.contains("models.yaml") && says.contains("line 3 is wrong") && says.contains("line 4 is wrong"), "{says}");
    } }
    // A folder that only begins like the home folder is another one.
    copy(&r.at("home/film"), &r.at("homes/film"));
    let (_, says) = r.run("homes/film", &["doctor"]);
    assert!(says.contains(&format!("{}, the current folder", r.at("homes/film").display())), "{says}");
}

#[test]
fn it_changes_no_file() {
    let r = Room::new("still");
    // Any other command would change this one over, and keep its history.
    fs::remove_file(r.at("home/film/strobe.yaml")).unwrap();
    r.put("home/film/strobe.json", "{ \"strobe\": 1, \"name\": \"Old\" }\n");
    let before = r.all();
    for args in [&["doctor"][..], &["doctor", "--json"], &["doctor", "--fail"], &["doctor", "--project", "."]] {
        let (_, says) = r.run("home/film", args);
        assert!(says.contains("~/film, the current folder"), "{says}");
        let after = r.all();
        assert_eq!(before.keys().collect::<Vec<_>>(), after.keys().collect::<Vec<_>>());
        assert!(before == after);
    }
    // With a history there is something to tell, and it stays as it is too.
    r.run("home/film", &["project"]);
    let before = r.all();
    assert!(r.run("home/film", &["doctor"]).1.contains("0 steps, "));
    assert!(before == r.all());
}
