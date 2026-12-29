//! The one list of commands, called directly and through the real command.
use serde_json::{Value, json};
use std::fs;
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use strobe_cli::tools::{self, Group, Place, TOOLS, call};
use strobe_cli::words::WORDS;
use strobe_cli::shell;
use strobe_core::Project;

mod pretended;
use pretended::Window;

const SCENE: &str = "scenes/first-bounce.scene.yaml";
const PLACE_BALL: [&str; 3] = [r#"{"do":"set_frame","frame":13}"#, r#"{"do":"select","ids":["ball"]}"#, r#"{"do":"place","h":40}"#];

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap().flatten() { if e.path().is_dir() { copy(&e.path(), &to.join(e.file_name())) } else { fs::copy(e.path(), to.join(e.file_name())).unwrap(); } }
}

/// A copy of the example, in a folder with room beside it.
struct Room(PathBuf);
impl Drop for Room { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
impl Room {
    fn new(name: &str) -> Room {
        let dir = std::env::temp_dir().join(format!("strobe-tools-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        copy(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/first-bounce"), &dir.join("film"));
        Room(fs::canonicalize(dir).unwrap())
    }
    fn at(&self, path: &str) -> PathBuf { self.0.join("film").join(path) }
    fn read(&self, path: &str) -> String { fs::read_to_string(self.at(path)).unwrap() }
    fn place(&self) -> Place { Place { project: Some(Project::open(self.at("").to_str().unwrap()).unwrap()) } }
    fn command(&self, program: &str, from: &str) -> Command {
        let mut c = Command::new(program);
        c.current_dir(self.0.join(from)).env("HOME", &self.0).env("STROBE_CONFIG", self.0.join("config")).env("STROBE_STATE", self.0.join("state")).env("TMPDIR", &self.0).env_remove("CLAUDE_CONFIG_DIR").env_remove("CODEX_HOME");
        c
    }
    /// The exit code, what it prints and what it says is wrong.
    fn from(&self, from: &str, args: &[&str], pipe: &[u8]) -> (i32, String, String) {
        let mut child = self.command(env!("CARGO_BIN_EXE_strobe"), from).args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        let _ = child.stdin.take().unwrap().write_all(pipe);
        let r = child.wait_with_output().unwrap();
        (r.status.code().unwrap(), String::from_utf8(r.stdout).unwrap(), String::from_utf8(r.stderr).unwrap())
    }
    fn run(&self, args: &[&str]) -> (i32, String, String) { self.from("film", args, b"") }
    #[track_caller]
    fn says(&self, args: &[&str]) -> String { let (code, out, err) = self.run(args); assert_eq!((code, err.as_str()), (0, ""), "{args:?} {out}"); out }
    #[track_caller]
    fn refused(&self, args: &[&str]) -> (i32, String) { let (code, out, err) = self.run(args); assert_eq!(out, "", "{args:?}"); (code, err.trim_end().into()) }
    fn json(&self, args: &[&str]) -> Value { let out = self.run(&[args, &["--json"]].concat()); serde_json::from_str(&out.1).unwrap_or_else(|e| panic!("{e}: {out:?}")) }
}

/// Without a graphics card or FFmpeg, what needs them is left out.
fn cannot(says: &str) -> bool { let no = says.contains("graphics card") || says.contains("needs FFmpeg"); if no { eprintln!("skipped: {says}"); } no }

fn size(png: &Path) -> (u32, u32) { let r = png::Decoder::new(std::io::BufReader::new(fs::File::open(png).unwrap())).read_info().unwrap(); (r.info().width, r.info().height) }

#[test]
fn looking_is_short_and_says_what_is_there() {
    let r = Room::new("look");
    let says = r.says(&["project"]);
    assert!(says.starts_with("First bounce, in ") && says.contains("Files: 1 scene, 3 clips, 5 docs, 4 text, 1 map, 1 tile set, 5 images, 1 sound") && says.contains("docs/ball.md          Ball\n") && says.ends_with("(2.0 s)\nNothing is wrong.\n"), "{says}");
    assert_eq!(r.says(&["files", "--kind", "scene"]), format!("{SCENE}\n"));
    assert_eq!(r.says(&["files", "audio"]), "audio/bounce.wav\n");
    assert_eq!(r.says(&["look", SCENE]), "First bounce, 1280 by 720, 48 frames at 24 a second (2.0 s)
Layers, front first:
  Ball         layer-3   keys 1 (in) 12 (out) 14 (out) 17 (out) 28 (in) 38 (out) 48   2 shapes
  Sun          layer-2   keys 1 (smooth) 24 (smooth) 48                               1 shape
  Background   layer-1   key 1                                                        1 shape
Sound: audio/bounce.wav at 13
");
    let frame = r.says(&["look", SCENE, "--frame", "13"]);
    assert!(frame.contains("  Ball (layer-3)\n    ball   ellipse at 486, 477.5   148 by 96   filled #ef4444   between keys 12 and 14\n") && frame.contains("since key 1\n"), "{frame}");
    // From a folder inside the project, and from outside with the file's own path.
    assert_eq!(r.from("film/scenes", &["look", "first-bounce.scene.yaml", "--frame", "13"], b"").1, frame);
    assert_eq!(r.from("film/docs", &["look", SCENE, "--frame=13"], b"").1, frame);
    assert_eq!(r.from("", &["look", &format!("film/{SCENE}"), "--frame", "13"], b"").1, frame);
    for args in [["--project", "film", "look", SCENE, "--frame", "13"], ["look", SCENE, "--project", "film", "--frame", "13"]] { assert_eq!(r.from("", &args, b"").1, frame); }
    assert_eq!(r.json(&["look", SCENE, "--frame", "13"])["layers"][0]["shapes"][0]["id"], "ball");
    assert_eq!(r.refused(&["look", SCENE, "--frame", "99"]), (1, "There is no frame 99. The scene has 48.".into()));
    assert_eq!(r.refused(&["look", "scenes/first-bounse.scene.yaml"]), (1, format!("There is no scenes/first-bounse.scene.yaml. Did you mean {SCENE}? See: strobe files")));
    assert_eq!(r.refused(&["look", "docs/ball.md"]), (1, "docs/ball.md is not a scene or a clip. See: strobe files --kind scene".into()));
    // More than are told.
    fs::create_dir(r.at("data")).unwrap();
    for i in 0..230 { fs::write(r.at(&format!("data/{i}.csv")), "a\n").unwrap(); }
    let all = r.says(&["files", "data"]);
    assert!(all.lines().count() == 201 && all.ends_with("\n200 of 230. All: strobe files data --all\n"), "{all}");
    assert_eq!(r.says(&["files", "data", "--all"]).lines().count(), 230);
    let data = r.json(&["files", "data"]);
    assert_eq!((&data["truncated"], &data["total"], data["files"].as_array().unwrap().len()), (&json!(true), &json!(230), 200));
}

#[test]
fn a_change_is_saved_and_told() {
    let r = Room::new("change");
    let was = r.read(SCENE);
    let args = |more: &[&'static str]| [&["change", SCENE], &PLACE_BALL[..], more].concat();
    // Trying says the same, and leaves the file alone.
    let tried = r.says(&args(&["--try"]));
    assert_eq!(r.read(SCENE), was);
    let says = r.says(&args(&[]));
    assert_eq!((says.as_str(), tried), ("Frame 13 on Ball has a drawing of its own now.\nFrame 13 on Ball: ball is 40 high (was 96).\n", says.clone()));
    assert!(r.read(SCENE).contains("- at: 13\n") && r.read(SCENE).contains("w: 148, h: 40"));
    let again = r.json(&["change", SCENE, PLACE_BALL[0], PLACE_BALL[1], r#"{"do":"place","h":84}"#]);
    assert_eq!((&again["differences"], &again["saved"]), (&json!([{ "layer": "layer-3", "frame": 13, "id": "ball", "says": "Frame 13 on Ball: ball is 84 high (was 40)." }]), &json!(true)));
    // From the pipe, one in each line, and from a file.
    let back = PLACE_BALL.join("\n") + "\n\n";
    assert_eq!(r.from("film", &["change", SCENE, "-"], back.as_bytes()).1, "Frame 13 on Ball: ball is 40 high (was 84).\n");
    fs::write(r.0.join("list"), &back).unwrap();
    assert_eq!(r.says(&["change", SCENE, "--commands-file", "../list"]), "Nothing is different.\n");
    assert_eq!(r.from("film", &["change", SCENE, "-", "--commands-file", "../list"], back.as_bytes()).0, 2);
    // At most 20 lines.
    let many: Vec<String> = (0..30).map(|i| format!(r#"{{"do":"add_shape","shape":{{"id":"n{i}","kind":"rect","x":0,"y":0,"w":1,"h":1}}}}"#)).collect();
    let says = r.says(&[&["change", SCENE][..], &many.iter().map(String::as_str).collect::<Vec<_>>()].concat());
    assert!(says.lines().count() == 20 && says.contains("And 11 more differences."), "{says}");
}

#[test]
fn a_wrong_command_changes_nothing() {
    let r = Room::new("wrong");
    let was = fs::read(r.at(SCENE)).unwrap();
    let bad = |commands: &[&str]| r.refused(&[&["change", SCENE], commands].concat());
    let length = r#"{"do":"set_length","length":90}"#;
    assert_eq!(bad(&[length, r#"{"do":"select","ids":["bal"]}"#]), (1, format!("Command 2: there is no shape called \"bal\" on frame 1. On Ball there are ball and shadow. See: strobe look {SCENE} --frame 1")));
    assert_eq!(bad(&[length, r#"{"do":"select","ids":["sun"]}"#]).1, "Command 2: there is no shape called \"sun\" on Ball, but on Sun. Go there first: {\"do\":\"set_layer\",\"layer\":\"layer-2\"}");
    assert_eq!(bad(&[length, r#"{"do":"place","h":4}"#]), (1, "Command 2: select one shape first.".into()));
    assert!(bad(&[length, r#"{"do":"plase"}"#]).1.starts_with("Command 2: there is no editing command \"plase\". Did you mean place?"));
    assert!(bad(&[length, r#"{"do":"set_frame","frme":2}"#]).1.ends_with(r#"An example: {"do":"set_frame","frame":13}"#));
    assert!(bad(&[length, r#"{"do":"set_frame","frame":91}"#]).1.contains("Command 2: there is no frame 91. The scene has 90."));
    assert_eq!(bad(&[length, "{do:x}"]).0, 2);
    for name in ["pointer", "undo", "redo", "save", "reload", "overwrite", "state"] {
        let (code, says) = bad(&[length, &format!(r#"{{"do":"{name}"}}"#)]);
        assert!(code == 2 && says.starts_with(&format!("Command 2: {name} ")), "{says}");
    }
    assert_eq!(fs::read(r.at(SCENE)).unwrap(), was);
    let wrong = r.json(&["change", SCENE, r#"{"do":"select","ids":["bal"]}"#]);
    assert_eq!(wrong["error"], "unknown-shape");
    assert!(wrong["message"].is_string() && wrong["hint"].is_string());
}

#[test]
fn nobody_s_change_is_lost() {
    let r = Room::new("both");
    let place = r.place();
    let p = place.project.as_ref().unwrap();
    let input = json!({ "path": SCENE, "commands": [{ "do": "set_length", "length": 60 }] });
    let mut times = 0;
    let theirs = |n: i32| { let t = r.read(SCENE); fs::write(r.at(SCENE), format!("# Theirs {n}\n{}", t.replace("name: Sun", "name: Moon"))).unwrap(); };
    let a = tools::change(p, &input, &mut || { times += 1; if times == 1 { theirs(1); } }).unwrap();
    assert_eq!((times, a.text.as_str()), (2, "The scene is 60 frames long (was 48)."));
    let now = r.read(SCENE);
    assert!(now.contains("length: 60") && now.contains("name: Moon") && now.contains("# Theirs 1"), "{now}");
    // Somebody who does not stop.
    let input = json!({ "path": SCENE, "commands": [{ "do": "set_length", "length": 70 }] });
    let w = tools::change(p, &input, &mut || { times += 1; theirs(times); }).unwrap_err();
    assert!(w.code == "changed-on-disk" && w.message.contains("someone else") && r.read(SCENE).contains("length: 60"));
}

#[test]
fn a_large_scene_is_told_shortly_and_soon() {
    let r = Room::new("large");
    let keys: String = (1..=5000).map(|i| format!("      - at: {i}\n        shapes:\n          - {{id: a, kind: rect, x: {i}, y: 0, w: 9, h: 9}}\n")).collect();
    fs::write(r.at("scenes/large.scene.yaml"), format!("strobe: 1\nname: Large\nsize: [1280, 720]\nfps: 24\nlength: 5000\nlayers:\n  - id: l\n    name: L\n    keys:\n{keys}")).unwrap();
    let place = r.place();
    let read = Instant::now();
    let scene = place.project.as_ref().unwrap().scene("scenes/large.scene.yaml").unwrap().0;
    let read = read.elapsed();
    let began = Instant::now();
    let a = call(&place, "look", json!({ "path": "scenes/large.scene.yaml" })).unwrap();
    let whole = began.elapsed();
    let began = Instant::now();
    strobe_core::summary::scene(&scene);
    assert!(began.elapsed() < Duration::from_millis(100));
    // Reading the file is slow in a build for tests. What a person gets has to be quick.
    if !cfg!(debug_assertions) { assert!(whole < Duration::from_millis(500), "{whole:?}, reading alone {read:?}"); }
    eprintln!("look took {whole:?}, reading alone {read:?}");
    assert!(a.text.lines().count() < 60 && a.text.contains("… 4,993 more …") && a.text.contains("All: strobe look scenes/large.scene.yaml --all"), "{}", a.text);
    assert_eq!((&a.data.as_ref().unwrap()["truncated"], &a.data.as_ref().unwrap()["total"]), (&json!(true), &json!(5001)));
}

#[test]
fn a_picture_of_several_frames() {
    let r = Room::new("picture");
    let (code, out, err) = r.run(&["picture", SCENE, "--frames", "11-16", "--width", "240", "--out", "../look.png"]);
    if cannot(&err) { return }
    assert_eq!((code, out.as_str()), (0, "Frames 11-16 of First bounce, 3 in a row and 2 down: ../look.png\n"), "{err}");
    // 240 by 135 with a band of 26 above, and 4 between them.
    assert_eq!(size(&r.0.join("look.png")), (3 * 240 + 2 * 4, 2 * (135 + 26) + 4));
    if let Some(keep) = std::env::var_os("STROBE_KEEP_PICTURES") { fs::copy(r.0.join("look.png"), Path::new(&keep).join("look.png")).unwrap(); }
    let one = r.json(&["picture", SCENE, "13"]);
    let path = PathBuf::from(one["out"].as_str().unwrap());
    assert!(path.starts_with(&r.0) && size(&path) == (1280, 720), "{one}");
    assert_eq!(r.refused(&["picture", SCENE, "40-50"]).1, "There is no frame 49. The scene has 48.");
    for bad in ["x", "0", "5-2", "1-900"] { assert_eq!(r.refused(&["picture", SCENE, bad]).0, 2, "{bad}"); }
}

#[test]
fn text_arrives_as_it_is() {
    let r = Room::new("write");
    let odd = "It's \"quoted\", $HOME and `this` \\ é\n\nlast line\n\n";
    fs::write(r.0.join("odd"), odd).unwrap();
    assert!(r.says(&["write", "docs/a.md", "--text-file", "../odd"]).starts_with("docs/a.md is new, 4 lines.\nIts stamp is "));
    let (code, _, err) = r.from("film", &["write", "docs/b.md", "-"], odd.as_bytes());
    assert_eq!((code, err.as_str()), (0, ""));
    assert_eq!(r.from("film", &["write", "docs/c.md", "--text", "-"], odd.as_bytes()).0, 0);
    r.says(&["write", "docs/d.md", odd]);
    for f in ["a", "b", "c", "d"] { assert_eq!(r.read(&format!("docs/{f}.md")), odd, "{f}"); }
    assert_eq!(r.json(&["read", "docs/a.md"])["text"], odd);
    let (code, says) = r.refused(&["write", "docs/e.md", "--text", "x", "--text-file", "../odd"]);
    assert!(code == 2 && says.contains("one of them") && !r.at("docs/e.md").exists(), "{says}");
}

#[test]
fn an_old_stamp_writes_nothing() {
    let r = Room::new("stamp");
    let place = r.place();
    let does = |name: &str, input: Value| call(&place, name, input);
    let stamp = does("read", json!({ "path": "docs/ball.md" })).unwrap().data.unwrap()["stamp"].clone();
    let mine = r.read("docs/ball.md") + "Mine.\n";
    assert_eq!(does("write", json!({ "path": "docs/ball.md", "text": mine })).unwrap_err().code, "exists");
    let tried = does("write", json!({ "path": "docs/ball.md", "text": mine, "stamp": stamp, "try": true })).unwrap();
    assert!(tried.text.starts_with("docs/ball.md is different in line ") && !r.read("docs/ball.md").contains("Mine."), "{}", tried.text);
    let new = does("write", json!({ "path": "docs/ball.md", "text": mine, "stamp": stamp })).unwrap().data.unwrap()["stamp"].clone();
    assert_eq!(r.read("docs/ball.md"), mine);
    let old = does("write", json!({ "path": "docs/ball.md", "text": "old", "stamp": stamp })).unwrap_err();
    assert_eq!((old.code, r.read("docs/ball.md")), ("changed-on-disk", mine));
    assert!(does("write", json!({ "path": "docs/ball.md", "text": "new", "stamp": new })).is_ok());
    for path in ["../a.md", "/tmp/a.md", "docs/../../a.md"] { for name in ["read", "write"] {
        let input = if name == "read" { json!({ "path": path }) } else { json!({ "path": path, "text": "x" }) };
        assert_eq!(does(name, input).unwrap_err().code, "outside", "{path}");
    } }
    fs::write(r.at("docs/p.png"), [0x89, b'P', 0, 1]).unwrap();
    assert_eq!(does("read", json!({ "path": "docs/p.png" })).unwrap_err().code, "not-text");
    // What does not load is written, and said.
    assert!(does("write", json!({ "path": "scenes/b.scene.yaml", "text": "strobe: 1\n" })).unwrap().text.contains("But it does not load: "));
}

#[test]
fn an_export_goes_on_by_itself() {
    let r = Room::new("export");
    let began = Instant::now();
    let (code, out, err) = r.run(&["export", SCENE, "../film.mp4", "--width", "320", "--wait", "false"]);
    let took = began.elapsed();
    assert_eq!((code, err.as_str()), (0, ""));
    assert!(took < Duration::from_secs(1) && out.starts_with("Started: 48 frames into "), "{took:?} {out}");
    let log = r.0.join("film.mp4.log");
    let last = || fs::read_to_string(&log).unwrap().lines().last().unwrap_or_default().to_owned();
    let until = Instant::now() + Duration::from_secs(60);
    while last() == "0 of 48 frames" || last().ends_with("of 48 frames") { assert!(Instant::now() < until, "{}", last()); std::thread::sleep(Duration::from_millis(50)); }
    if cannot(&last()) { return }
    assert_eq!(last(), "done");
    assert!(fs::metadata(r.0.join("film.mp4")).unwrap().len() > 1000);
    // What cannot be done is said at once.
    assert_eq!(r.refused(&["export", SCENE, "../no/film.mp4", "--wait", "false"]).0, 1);
    assert!(!r.0.join("no").exists());
}

#[test]
fn saved_values_are_listed_and_forgotten() {
    let r = Room::new("saves");
    assert_eq!((r.says(&["saves"]), r.says(&["saves", "--forget"])), ("Nothing is saved.\n".into(), "Nothing is saved.\n".into()));
    let saves = strobe_core::Saves::of(&Project::open(r.at("").to_str().unwrap()).unwrap());
    for (name, text) in [("progress", "{\"level\":3}"), ("best times", "1"), ("sound", "false")] { saves.keep(name, text).unwrap(); }
    let says = r.says(&["saves"]);
    let rows: Vec<&str> = says.lines().collect();
    assert!(rows.len() == 3 && rows[0].starts_with("'best times'     1 byte   20") && rows[1].starts_with("progress       11 bytes   20") && rows[1].ends_with(" UTC"), "{says}");
    assert!(r.says(&["saves", "progress"]).starts_with("progress   11 bytes   20"));
    let data = r.json(&["saves"]);
    assert_eq!((&data["saves"][1]["name"], &data["saves"][1]["bytes"], &data["forgotten"]), (&json!("progress"), &json!(11), &json!(false)));
    assert_eq!(r.refused(&["saves", "--forget", "progres"]), (1, "Nothing is saved as \"progres\". Did you mean progress? See: strobe saves".into()));
    assert_eq!(r.says(&["saves", "--forget", "--try"]), "'best times', progress and sound would be forgotten.\n");
    assert_eq!(saves.names().len(), 3);
    assert_eq!(r.says(&["saves", "--forget", "progress"]), "progress is forgotten.\n");
    assert_eq!(saves.names(), ["best times", "sound"]);
    assert_eq!(r.says(&["saves", "--forget"]), "'best times' and sound are forgotten.\n");
    assert_eq!((saves.names().len(), fs::read_dir(r.at(".strobe/play/saves")).unwrap().count()), (0, 0));
}

#[test]
fn every_tool_is_whole() {
    let r = Room::new("whole");
    assert!(TOOLS.iter().filter(|t| t.front).count() <= 9);
    let place = r.place();
    for t in TOOLS {
        let schema = (t.input)();
        let fields = schema["properties"].as_object().unwrap();
        let w = call(&place, t.name, json!({ "nonsense": 1 })).unwrap_err();
        assert_eq!((w.code, w.exit()), ("unknown-field", 2));
        for (name, f) in fields {
            assert!(w.hint.as_ref().unwrap().contains(name.as_str()), "{}: {w}", t.name);
            assert!(f["description"].as_str().is_some_and(|d| d.ends_with('.')), "{} {name}", t.name);
        }
        for a in t.args { assert!(fields.contains_key(*a), "{} {a}", t.name); }
        for n in schema["required"].as_array().unwrap() { assert!(fields.contains_key(n.as_str().unwrap())); }
        serde_json::from_str::<Value>(t.example).unwrap();
        // Every field can be given in the shell, by its name: what is wrong then is not the option.
        for (name, f) in fields {
            let value = match (f["enum"][0].as_str(), f["type"].as_str()) { (Some(v), _) => v, (_, Some("integer")) => "1", (_, Some("number")) => "0.5", (_, Some("array")) if f["items"]["type"] == "object" => r#"{"do":"x"}"#, _ => "x" };
            let option = format!("--{name}");
            // Of these, the word alone is enough.
            let args = if f["type"] == "boolean" { vec![t.name, &option] } else { vec![t.name, &option, value] };
            let says = r.from("", &[&args[..], &["--json"]].concat(), b"").1;
            assert!(!says.contains("unknown-field") && !says.contains(&format!("{name} is ")), "{args:?} {says}");
        }
    }
    // Numbers written as words, and one where a list belongs.
    assert!(call(&place, "look", json!({ "path": SCENE, "frame": "13", "all": "true" })).is_ok());
    assert!(call(&place, "commands", json!({ "about": "tween" })).unwrap().text.contains("set_tween"));
    assert_eq!(call(&place, "look", json!({})).unwrap_err().code, "missing-field");
    assert_eq!(call(&place, "lok", json!({})).unwrap_err().to_string(), "There is no command \"lok\". Did you mean look? \"strobe commands\" lists all.");
}

#[test]
fn outside_of_a_project_it_asks_which_one() {
    let r = Room::new("outside");
    for args in [&["project"][..], &["files"], &["look", SCENE], &["check"], &["settings", "set", "drawing.width", "3", "--here"]] {
        assert_eq!(r.from("", args, b""), (1, String::new(), "Which project? Say it with --project <folder>.\n".into()), "{args:?}");
    }
    let (code, out, _) = r.from("", &["project", "--json"], b"");
    assert_eq!((code, serde_json::from_str::<Value>(&out).unwrap()["error"].as_str()), (1, Some("no-project")));
}

#[test]
fn a_key_is_in_no_answer() {
    let r = Room::new("key");
    fs::create_dir(r.0.join("config")).unwrap();
    fs::write(r.0.join("config/keys.yaml"), "example: my-secret-key\n").unwrap();
    for args in [&["settings"][..], &["settings", "list"], &["settings", "check"], &["settings", "files"], &["settings", "get", "keys.example"], &["settings", "example", "keys"], &["read", "../config/keys.yaml"], &["commands", "--json"], &["project"]] {
        let (_, out, err) = r.run(args);
        assert!(!(out + &err).contains("my-secret-key"), "{args:?}");
    }
}

#[test]
fn keys_are_set_and_never_shown() {
    let r = Room::new("setkey");
    const KEY: &str = "my-very-secret-key";
    // From the pipe, so that it stands in no history.
    assert_eq!(r.from("film", &["settings", "set", "keys.example", "-"], format!("{KEY}\n").as_bytes()), (0, "keys.example is set, in keys.yaml.\n".into(), String::new()));
    assert_eq!(fs::read_to_string(r.0.join("config/keys.yaml")).unwrap(), format!("example: {KEY}\n"));
    let (code, out, err) = r.run(&["settings", "set", "keys.other", KEY]);
    assert!(code == 0 && out == "keys.other is set, in keys.yaml.\n" && err.starts_with("The key stands in the history of your shell now."), "{out}{err}");
    assert_eq!(r.from("film", &["settings", "set", "keys.example", "-"], b" \n").0, 1);
    fs::write(r.0.join("config/models.yaml"), "image:\n  a: { url: \"http://127.0.0.1:9/{key}\", key: example }\n  b: { run: [\"/no/thing\"] }\n").unwrap();
    fs::write(r.at("strobe.yaml"), r.read("strobe.yaml") + &format!("keys: {{ example: {KEY} }}\n")).unwrap();
    let commands: &[&[&str]] = &[&[], &["list"], &["list", "keys"], &["get", "keys.example"], &["get", "models.image.a.key"], &["check"], &["files"], &["changed"], &["example", "keys"], &["example", "models"], &["set", "keys.example", "a", KEY], &["set", "keys.example", KEY], &["set", "keys.example", KEY, "--here"], &["rename", "keys.example", "x"], &["try", "models.image.a"], &["try", "models.image.b"], &["try", "keys.example"], &["unset", "keys.other"], &["unset", "keys.example"]];
    for args in commands {
        for json in [&["--json"][..], &[]] {
            let (_, out, err) = r.run(&[&["settings"], *args, json].concat());
            assert!(!(out.clone() + &err).contains(KEY), "{args:?} {out}{err}");
        }
    }
    let (_, out, err) = r.run(&["check"]);
    assert!(out.contains("a key does not belong in a project") && !(out + &err).contains(KEY));
    // It is in no file but its own.
    fs::write(r.at("strobe.yaml"), "strobe: 1\n").unwrap();
    r.run(&["settings", "set", "keys.example", KEY]);
    fn look(dir: &Path, key: &str) { for e in fs::read_dir(dir).unwrap().flatten() { let p = e.path(); if p.is_dir() { look(&p, key) } else if !p.ends_with("config/keys.yaml") { assert!(!fs::read(&p).unwrap().windows(key.len()).any(|w| w == key.as_bytes()), "{}", p.display()) } } }
    look(&r.0, KEY);
    #[cfg(unix)]
    assert_eq!(std::os::unix::fs::PermissionsExt::mode(&fs::metadata(r.0.join("config/keys.yaml")).unwrap().permissions()) & 0o777, 0o600);
}

#[test]
fn a_model_is_tried_once() {
    let r = Room::new("try");
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let at = l.local_addr().unwrap();
    let asked = std::thread::spawn(move || {
        let mut all = vec![];
        for body in [&b"\x89PNG\r\n\x1a\n..."[..], b"{\"data\":[{\"url\":\"https://example.com/a.png\"}]}"] {
            let mut s = l.accept().unwrap().0;
            let mut b = [0; 8192];
            let mut text = String::new();
            while !text.contains("ground\"}") { let n = s.read(&mut b).unwrap(); text += &String::from_utf8_lossy(&b[..n]); }
            all.push(text);
            write!(s, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).unwrap();
            s.write_all(body).unwrap();
        }
        all
    });
    r.says(&["settings", "set", "models.image.a.url", &format!("http://{at}/make")]);
    r.says(&["settings", "set", "models.image.a.send", r#"{ about: "{prompt}" }"#]);
    let made = r.says(&["settings", "try", "models.image.a"]);
    assert!(Path::new(made.trim()).starts_with(r.0.join("state/tries")) && made.trim().ends_with(".png") && Path::new(made.trim()).is_file(), "{made}");
    let (code, says) = r.refused(&["settings", "try", "models.image"]);
    assert!(code == 1 && says.starts_with("The answer has data, a list of 1, with url (text). Add result: data.*.url The answer was:"), "{says}");
    assert!(asked.join().unwrap()[0].contains(r#"{"about":"a red ball on a white ground"}"#));
    r.says(&["settings", "set", "models.cutout.b.run", "sh"]);
    assert!(r.refused(&["settings", "try", "models.cutout.b"]).1.contains("Only a model behind a web address can be tried yet."));
}

#[test]
fn manners() {
    let r = Room::new("manners");
    assert_eq!(r.refused(&["chek"]), (2, "There is no command \"chek\". Did you mean check? \"strobe help\" lists all.".into()));
    assert_eq!(r.refused(&["check", "--foo"]), (2, "strobe check does not know --foo. It takes --json and --project.".into()));
    assert_eq!(r.refused(&["render", "--foo"]), (2, "strobe render does not know --foo. Did you mean --from? It takes --from, --to, --width and --json.".into()));
    assert_eq!(r.refused(&["look"]).0, 2);
    assert_eq!(r.refused(&["look", SCENE, "--frame", "soon"]), (2, "frame is \"soon\". It takes a whole number from 1.".into()));
    for v in ["--version", "-V"] { assert_eq!(r.says(&[v]), concat!("strobe ", env!("CARGO_PKG_VERSION"), "\n")); }
    let help = r.says(&[]);
    assert!(help.lines().count() <= 40 && help.lines().all(|l| l.chars().count() <= 100), "{help}");
    for h in [&["--help"][..], &["-h"], &["help"]] { assert_eq!(r.says(h), help); }
    let (names, groups): (Vec<_>, Vec<_>) = shell::all().map(|c| (c.0, c.2)).unzip();
    for (name, about, _) in shell::all() {
        assert_eq!(names.iter().filter(|n| **n == name).count(), 1, "{name}");
        assert!(about.ends_with('.') && help.contains(about), "{name}");
        let page = r.says(&["help", name]);
        assert!(page.starts_with(about) && page.contains("\nExamples:\n  "), "{page}");
        for h in ["--help", "-h"] { assert_eq!(r.says(&[name, h]), page); }
    }
    for g in Group::ALL { assert!(groups.contains(&g), "{g:?}"); }
    for w in WORDS { for o in w.options { assert!(o.0.starts_with("--") && o.2.ends_with('.'), "{} {}", w.name, o.0); } }
    assert_eq!(r.refused(&["help", "chek"]).0, 2);
    let all = r.says(&["commands"]);
    assert!(all.lines().count() < 80 && all.contains("set_tween") && all.contains("drawing"), "{all}");
    let data = r.json(&["commands"]);
    for part in ["tools", "editing", "settings", "window"] { assert!(data[part].as_array().unwrap().len() > 9, "{part}"); }
    assert!(r.says(&["commands", "shape", "select"]).contains("add_shape, for strobe change:"));
    assert!(r.says(&["commands", "xyzzy"]).starts_with("Nothing has \"xyzzy\""));
}

#[test]
fn when_the_reader_stops_it_ends_quietly() {
    let r = Room::new("head");
    let path = Path::new(env!("CARGO_BIN_EXE_strobe")).parent().unwrap();
    let paths = std::env::join_paths([path.to_owned()].into_iter().chain(std::env::split_paths(&std::env::var_os("PATH").unwrap()))).unwrap();
    for line in ["strobe commands --json", "strobe settings list"] {
        let out = r.command("sh", "film").env("PATH", &paths).args(["-c", &format!("i=0; while [ $i -lt 100 ]; do {line} | head -c 5 >/dev/null; i=$((i+1)); done")]).output().unwrap();
        assert!(out.status.success() && out.stderr.is_empty(), "{line}: {}", String::from_utf8_lossy(&out.stderr));
    }
    // Nobody reads at all.
    let mut c = r.command(env!("CARGO_BIN_EXE_strobe"), "film").arg("commands").stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    drop(c.stdout.take());
    let mut says = String::new();
    c.stderr.take().unwrap().read_to_string(&mut says).unwrap();
    c.wait().unwrap();
    assert_eq!(says, "");
}

/// A film of a square that moves, and a .fla of the time with a script.
fn flash() -> (Vec<u8>, Vec<u8>) {
    use swf::{Color, FillStyle, Fixed8, Matrix, PlaceObject, PlaceObjectAction, Point, PointDelta, Rectangle, ShapeRecord, ShapeStyles, Tag, Twips};
    let tw = Twips::from_pixels;
    let bounds = |w: f64, h: f64| Rectangle { x_min: tw(0.0), y_min: tw(0.0), x_max: tw(w), y_max: tw(h) };
    let line = |dx: f64, dy: f64| ShapeRecord::StraightEdge { delta: PointDelta::new(tw(dx), tw(dy)) };
    let start = ShapeRecord::StyleChange(Box::new(swf::StyleChangeData { move_to: Some(Point::new(tw(0.0), tw(0.0))), fill_style_0: None, fill_style_1: Some(1), line_style: None, new_styles: None }));
    let mut tags = vec![Tag::DefineShape(Box::new(swf::Shape { version: 3, id: 1, shape_bounds: bounds(20.0, 20.0), edge_bounds: bounds(20.0, 20.0), flags: swf::ShapeFlag::empty(), styles: ShapeStyles { fill_styles: vec![FillStyle::Color(Color::from_rgb(0xff8800, 255))], line_styles: vec![] }, shape: vec![start, line(20.0, 0.0), line(0.0, 20.0), line(-20.0, 0.0), line(0.0, -20.0)] }))];
    for i in 0..5 {
        let action = if i == 0 { PlaceObjectAction::Place(1) } else { PlaceObjectAction::Modify };
        tags.push(Tag::PlaceObject(Box::new(PlaceObject { version: 2, action, depth: 1, matrix: Some(Matrix::translate(tw(20.0 * f64::from(i)), tw(9.0))), color_transform: None, ratio: None, name: None, clip_depth: None, class_name: None, filters: None, background_color: None, blend_mode: None, clip_actions: None, has_image: false, is_bitmap_cached: None, is_visible: None, amf_data: None })));
        tags.push(Tag::ShowFrame);
    }
    let head = swf::Header { compression: swf::Compression::None, version: 8, stage_size: bounds(550.0, 400.0), frame_rate: Fixed8::from_f32(24.0), num_frames: 5 };
    let mut film = vec![];
    swf::write_swf(&head, &tags, &mut film).unwrap();
    // Strings as Flash writes them: a mark, how long they are, and two bytes for each letter.
    let string = |s: &str| [&[0xFF, 0xFE, 0xFF, s.len() as u8][..], &s.encode_utf16().flat_map(u16::to_le_bytes).collect::<Vec<_>>()].concat();
    let noise = [0x03, 0x80, 0x05, 0x00, 0x1D, 0x01, 0x00, 0x41, 0x00];
    let mut f = cfb::CompoundFile::create(Cursor::new(vec![])).unwrap();
    let page = [&noise[..], &string("stop();"), &[0; 20], &string(""), &noise, &string("Layer 1"), &noise].concat();
    f.create_stream("P 1 1230000000").unwrap().write_all(&page).unwrap();
    f.create_stream("Contents").unwrap().write_all(&noise).unwrap();
    f.flush().unwrap();
    (film, f.into_inner().into_inner())
}

/// Runs a part of all examples: each command on a copy of its own, its examples one after another.
fn examples(part: usize) {
    const PARTS: usize = 4;
    let (film, fla) = flash();
    let bin = Path::new(env!("CARGO_BIN_EXE_strobe")).parent().unwrap().to_owned();
    let paths = std::env::join_paths([bin].into_iter().chain(std::env::split_paths(&std::env::var_os("PATH").unwrap()))).unwrap();
    let given = TOOLS.iter().map(|t| (t.name, t.shell, Some(t.example))).chain(WORDS.iter().map(|w| (w.name, w.shell, None)));
    for (name, shell, example) in given.enumerate().filter(|(i, _)| i % PARTS == part).map(|(_, c)| c) {
        let r = Room::new(&format!("example-{name}"));
        fs::write(r.0.join("film.swf"), &film).unwrap();
        fs::write(r.0.join("old.fla"), &fla).unwrap();
        let _window = (name == "window").then(|| Window::willing(&r.0, &r.at("")));
        assert!(shell.len() >= if matches!(name, "new") { 1 } else { 2 }, "{name}");
        let own = example.map(|e| format!("strobe do {name} '{e}'"));
        for line in shell.iter().copied().chain(own.as_deref()) {
            assert!(line.contains(&format!("strobe {name}")) || line.starts_with("strobe do "), "{line}");
            let o = r.command("sh", "film").env("PATH", &paths).env("STROBE_MUTE", "1").args(["-c", line]).output().unwrap();
            let err = String::from_utf8_lossy(&o.stderr);
            if cannot(&err) { continue }
            assert!(o.status.success() && err.is_empty(), "{line}\n{}{err}", String::from_utf8_lossy(&o.stdout));
        }
        // One that works on by itself needs its folder a little longer.
        let log = r.0.join("part.mp4.log");
        let until = Instant::now() + Duration::from_secs(60);
        while log.exists() && fs::read_to_string(&log).unwrap().trim_end().ends_with("frames") && Instant::now() < until { std::thread::sleep(Duration::from_millis(50)); }
    }
}
#[test]
fn examples_work_1() { examples(0) }
#[test]
fn examples_work_2() { examples(1) }
#[test]
fn examples_work_3() { examples(2) }
#[test]
fn examples_work_4() { examples(3) }
