//! strobe history through the real command, and two programs that look at once.
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

const SCENE: &str = "scenes/first-bounce.scene.yaml";
const STROBE: &str = env!("CARGO_BIN_EXE_strobe");

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap().flatten() { if e.path().is_dir() { copy(&e.path(), &to.join(e.file_name())) } else { fs::copy(e.path(), to.join(e.file_name())).unwrap(); } }
}

fn files(root: &Path, dir: &Path, out: &mut BTreeMap<PathBuf, Vec<u8>>) {
    for p in fs::read_dir(dir).unwrap().flatten().map(|e| e.path()) {
        if p.ends_with(".git") { continue }
        if p.is_dir() { files(root, &p, out) } else { out.insert(p.strip_prefix(root).unwrap().into(), fs::read(&p).unwrap()); }
    }
}
fn all(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> { let mut out = BTreeMap::new(); files(root, root, &mut out); out }

/// A copy of the example with a history of its own.
struct Room(PathBuf);
impl Drop for Room { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
impl Room {
    fn new(name: &str) -> Room {
        let dir = std::env::temp_dir().join(format!("strobe-history-cli-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        copy(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/first-bounce"), &dir.join("film"));
        Room(fs::canonicalize(dir).unwrap())
    }
    fn film(&self) -> PathBuf { self.0.join("film") }
    fn at(&self, path: &str) -> PathBuf { self.film().join(path) }
    fn read(&self, path: &str) -> String { fs::read_to_string(self.at(path)).unwrap() }
    fn command(&self, from: &str, args: &[&str]) -> Command {
        let mut c = Command::new(STROBE);
        c.args(args).current_dir(self.0.join(from)).env("HOME", &self.0).env("STROBE_CONFIG", self.0.join("config")).env("STROBE_STATE", self.0.join("state")).env("STROBE_HISTORY", self.0.join("history"));
        c
    }
    fn from(&self, from: &str, args: &[&str]) -> (i32, String, String) {
        let o = self.command(from, args).output().unwrap();
        (o.status.code().unwrap(), String::from_utf8(o.stdout).unwrap(), String::from_utf8(o.stderr).unwrap())
    }
    #[track_caller]
    fn says(&self, args: &[&str]) -> String { let (code, out, err) = self.from("film", args); assert_eq!((code, err.as_str()), (0, ""), "{args:?} {out}"); out }
    #[track_caller]
    fn refused(&self, args: &[&str]) -> String { let (code, out, err) = self.from("film", args); assert!(code != 0 && out.is_empty(), "{args:?} {out}"); err }
    fn steps(&self) -> Vec<Value> { serde_json::from_str::<Value>(&self.says(&["history", "--json"])).unwrap()["steps"].as_array().unwrap().clone() }
}

/// Until what was written just now is old enough to be looked at.
fn older() { std::thread::sleep(Duration::from_millis(560)); }

#[test]
fn what_changed_while_nothing_ran() {
    let r = Room::new("told");
    assert_eq!(r.says(&["history"]), "Nothing has changed since the history began.\n");
    let old = r.read("docs/ball.md");
    let scene = r.read(SCENE);
    fs::write(r.at("docs/ball.md"), format!("{old}\nOne more.\n")).unwrap();
    fs::write(r.at(SCENE), scene.replacen("length: 48", "length: 50", 1)).unwrap();
    fs::remove_file(r.at("docs/game-design.md")).unwrap();
    fs::rename(r.at("audio/bounce.wav"), r.at("audio/hit.wav")).unwrap();
    older();
    r.says(&["look", SCENE]);
    let steps = r.steps();
    let id = steps[0]["id"].as_str().unwrap();
    assert_eq!((steps.len(), steps[0]["by"].as_str(), steps[0]["files"].as_array().unwrap().len()), (1, Some("outside"), 4));
    let list = r.says(&["history"]);
    assert!(list.starts_with(&format!("{id}   ")) && list.contains("   from outside   2 changed, 1 renamed, 1 removed\n      audio/bounce.wav → audio/hit.wav, docs/ball.md, … 2 more\n"), "{list}");
    assert_eq!(r.from("film/docs", &["history", "ball.md"]).1, r.says(&["history", "docs/ball.md"]));
    assert_eq!(r.says(&["history", "strobe.yaml"]), "strobe.yaml has not changed since the history began.\n");
    let show = r.says(&["history", "show", id]);
    assert!(show.contains("docs/ball.md: 2 lines came, 0 lines went\n") && show.contains(&format!("{SCENE}: changed\n  The scene is 50 frames long (was 48).\n")) && show.contains("docs/game-design.md: removed, ") && show.contains("audio/hit.wav: the new name of audio/bounce.wav\n"), "{show}");
    let tried = r.says(&["history", "back", id, "docs/ball.md", "--try"]);
    assert_eq!(tried, format!("docs/ball.md would be as it was before step {id}.\nNothing was written.\n"));
    assert_ne!(r.read("docs/ball.md"), old);
    // From where one stands, also a file that is gone.
    let (code, said, _) = r.from("film/docs", &["history", "back", id, "ball.md", "game-design.md"]);
    assert!(code == 0 && said.contains("docs/game-design.md is there again.\n"), "{said}");
    assert!(r.read("docs/ball.md") == old && r.read(SCENE) != scene && r.at("docs/game-design.md").exists());
    r.says(&["history", "back", id]);
    assert_eq!((r.read(SCENE), r.at("audio/bounce.wav").exists(), r.at("audio/hit.wav").exists()), (scene, true, false));
    assert!(r.says(&["history", "back", id]).starts_with("Nothing is different"));

    assert!(r.refused(&["history", "back"]).contains("needs a step") && r.refused(&["history", "show", "zzz"]).contains("There is no step zzz."));
    assert!(r.refused(&["history", "show", id, "docs/art-style.md"]).contains("is not in step") && r.refused(&["history", "docs/bal.md"]).contains("Did you mean docs/ball.md?"));
    assert!(r.refused(&["history", "lost", "--all"]).contains("history lost does not take all."));
    r.says(&["settings", "set", "history.on", "false"]);
    let n = r.steps().len();
    fs::write(r.at("docs/ball.md"), "x").unwrap();
    older();
    assert!(r.says(&["history"]).ends_with("strobe settings set history.on true\n") && r.steps().len() == n && r.refused(&["history", "back", id]).contains("The history is off"));
}

#[test]
fn a_whole_project_comes_back() {
    let r = Room::new("lost");
    fs::create_dir(r.at(".git")).unwrap();
    fs::write(r.at(".git/HEAD"), "ref\n").unwrap();
    assert_eq!(r.says(&["history", "lost"]), "No project is gone.\n");
    let before = all(&r.film());
    fs::remove_dir_all(r.film()).unwrap();
    let film = r.film().display().to_string();
    let (code, lost, err) = r.from("", &["history", "lost"]);
    assert!(code == 0 && err.is_empty() && lost.starts_with(&format!("{film}   {} files   last seen today ", before.len())), "{lost}{err}");
    assert!(r.from("", &["history", "back", "--folder", "film", "--try"]).1.contains("Nothing was written.") && !r.film().exists());
    let (code, said, err) = r.from("", &["history", "back", "--folder", &film]);
    assert!(code == 0 && said.starts_with(&format!("{} files are in {film} again.", before.len())), "{said}{err}");
    assert!(all(&r.film()) == before);
    let (code, _, err) = r.from("", &["history", "back", "--folder", &film]);
    assert!(code == 1 && err.contains("is not empty, so nothing was written. Name another folder with --into <folder>."), "{err}");
    assert_eq!(r.from("", &["history", "back", "--folder", "film", "--into", "second"]).0, 0);
    assert!(all(&r.0.join("second")) == before && r.steps().is_empty());
    assert!(r.from("", &["history", "back", "--folder", "nowhere"]).2.contains("See: strobe history lost"));
}

#[test]
fn a_command_and_a_hand_make_one_step() {
    let r = Room::new("both");
    let (scene, doc) = (r.read(SCENE), r.read("docs/ball.md"));
    r.says(&["change", SCENE, r##"{"do":"set_background","color":"#dbeafe"}"##]);
    std::thread::sleep(Duration::from_millis(600));
    fs::write(r.at("docs/ball.md"), "by hand\n").unwrap();
    older();
    let steps = r.steps();
    assert_eq!((steps.len(), steps[0]["files"].as_array().unwrap().len()), (1, 2), "{steps:?}");
    r.says(&["history", "back", steps[0]["id"].as_str().unwrap()]);
    assert_eq!((r.read(SCENE), r.read("docs/ball.md")), (scene, doc));
}

#[test]
fn two_programs_at_once() {
    let r = Room::new("twice");
    r.says(&["project"]);
    std::thread::scope(|s| for who in 0..2 { let r = &r; s.spawn(move || for i in 0..50 {
        let path = format!("docs/{who}-{i}.md");
        r.says(&["write", &path, "--text", "# One\n"]);
        let steps = fs::read_to_string(steps_of(r)).unwrap_or_default();
        for l in steps.lines() { serde_json::from_str::<Value>(l).unwrap_or_else(|e| panic!("{e}: {l}")); }
    }); });
    older();
    let mut found: Vec<String> = r.steps().iter().flat_map(|s| s["files"].as_array().unwrap()).map(|f| f["path"].as_str().unwrap().to_owned()).collect();
    found.sort();
    let mut want: Vec<String> = (0..2).flat_map(|w| (0..50).map(move |i| format!("docs/{w}-{i}.md"))).collect();
    want.sort();
    assert_eq!(found, want);
}
fn steps_of(r: &Room) -> PathBuf { fs::read_dir(r.0.join("history")).unwrap().flatten().map(|e| e.path()).find(|p| p.is_dir()).unwrap().join("steps.jsonl") }

#[test]
fn a_history_that_cannot_be_kept_stops_nothing() {
    let r = Room::new("broken");
    fs::write(r.0.join("history"), "a file where the folder should be").unwrap();
    let (code, out, err) = r.from("film", &["look", SCENE]);
    assert!(code == 0 && out.starts_with("First bounce") && err.starts_with("The history could not be kept: ") && err.lines().count() == 1, "{out}{err}");
}

#[test]
fn over_mcp_too() {
    let r = Room::new("mcp");
    r.says(&["project"]);
    let old = r.read("docs/ball.md");
    fs::write(r.at("docs/ball.md"), "over\n").unwrap();
    older();
    let mut child = r.command("film", &["mcp"]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let (mut to, mut from) = (child.stdin.take().unwrap(), BufReader::new(child.stdout.take().unwrap()));
    let mut ask = |v: Value| -> Value { writeln!(to, "{v}").unwrap(); if v["id"].is_null() { return Value::Null } let mut l = String::new(); from.read_line(&mut l).unwrap(); serde_json::from_str(&l).unwrap() };
    ask(json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "t", "version": "1" } } }));
    ask(json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }));
    let mut run = |input: Value| ask(json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": { "name": "strobe_do", "arguments": { "command": "history", "input": input } } }));
    // The look comes before the command, so the step is there already.
    let steps = run(json!({}));
    let id = steps["result"]["structuredContent"]["steps"][0]["id"].as_str().unwrap_or_else(|| panic!("{steps}")).to_owned();
    let show = run(json!({ "do": "show", "step": id }));
    assert!(show["result"]["content"][0]["text"].as_str().unwrap().contains(&format!(r#"Call strobe_do with {{"command":"history","input":{{"do":"back","step":"{id}","try":true}}}}"#)), "{show}");
    run(json!({ "do": "back", "step": id, "paths": [r.at("docs/ball.md")] }));
    assert_eq!(r.read("docs/ball.md"), old);
    drop(to);
    child.wait().unwrap();
}
