//! strobe window from the outside, with a window that is only pretended, and that nothing in the real one is without a
//! command. The real one is in Door.test.tsx.
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};
use strobe_cli::tools::TOOLS;
use strobe_cli::words::WORDS;
use strobe_core::editor::{EXAMPLES, command_name};
use strobe_core::settings::{ACTIONS, SETTINGS};

mod pretended;
use pretended::{Window, pointed, state};

const SCENE: &str = "scenes/first-bounce.scene.yaml";
const NOT_OPEN: &str = "Strobe is not open. Everything but window works without it.\n";

struct Room(PathBuf);
impl Drop for Room { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
impl Room {
    fn new(name: &str) -> Room {
        let dir = std::env::temp_dir().join(format!("strobe-window-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("film/scenes")).unwrap();
        let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/first-bounce");
        for f in ["strobe.yaml", SCENE] { fs::copy(from.join(f), dir.join("film").join(f)).unwrap(); }
        Room(fs::canonicalize(dir).unwrap())
    }
    fn film(&self) -> PathBuf { self.0.join("film") }
    fn from(&self, at: &str, args: &[&str]) -> (i32, String, String) {
        let o = Command::new(env!("CARGO_BIN_EXE_strobe")).args(args).current_dir(self.0.join(at)).env_clear().env("HOME", &self.0).env("PATH", std::env::var_os("PATH").unwrap_or_default()).output().unwrap();
        (o.status.code().unwrap(), String::from_utf8(o.stdout).unwrap(), String::from_utf8(o.stderr).unwrap())
    }
    #[track_caller]
    fn says(&self, args: &[&str]) -> String { let (code, out, err) = self.from("film", args); assert_eq!((code, err.as_str()), (0, ""), "{args:?}"); out }
    #[track_caller]
    fn refused(&self, args: &[&str]) -> String { let (code, out, err) = self.from("film", args); assert!(code != 0 && out.is_empty(), "{args:?} {out}"); err }
}

#[test]
fn everything_in_the_window_has_a_command() {
    let editing: BTreeSet<String> = EXAMPLES.iter().map(|e| command_name(e.0)).collect();
    let is_there = |what: &str| match what.split_once(':') {
        Some(("edit", n)) => editing.contains(n),
        Some(("tool", n)) => TOOLS.iter().any(|t| t.name == n),
        Some(("setting", n)) => SETTINGS.iter().any(|s| s.name == n),
        Some(("shell", n)) => WORDS.iter().any(|w| w.name == n),
        _ => false,
    };
    for a in ACTIONS.iter() { assert!(a.outside == "window" || is_there(&a.outside) && !a.outside.starts_with("shell:"), "{}: there is no {:?}", a.id, a.outside); }

    // The calls into the engine, by the names that the window has for them.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let native = fs::read_to_string(root.join("ext/strobe-native/src/lib.rs")).unwrap();
    let module = native.split_once("#[module").unwrap().1;
    let named = |snake: &str| { let mut up = false; snake.chars().filter_map(|c| if c == '_' { up = true; None } else if std::mem::take(&mut up) { Some(c.to_ascii_uppercase()) } else { Some(c) }).collect::<String>() };
    let calls: BTreeSet<String> = module.lines().filter_map(|l| l.strip_prefix("    pub fn ").or_else(|| l.strip_prefix("    pub async fn "))).map(|l| named(l.split_once('(').unwrap().0)).collect();
    assert!(calls.len() > 40 && calls.contains("setSetting") && calls.contains("windowPicture"), "{calls:?}");
    let door = fs::read_to_string(root.join("src/door.ts")).unwrap();
    let list = door.split_once("export const CALLS").unwrap().1.split_once("= {\n").unwrap().1.split_once("\n};").unwrap().0;
    let listed: Vec<(String, String)> = list.lines().map(|l| l.trim().trim_end_matches(',').split_once(": ").unwrap()).map(|(n, w)| (n.into(), w.trim_matches('"').into())).collect();
    assert_eq!(listed.iter().map(|c| c.0.clone()).collect::<BTreeSet<_>>(), calls, "CALLS in src/door.ts and the calls of ext/strobe-native are not the same");
    for (name, what) in listed { assert!(matches!(what.as_str(), "window" | "asks" | "own" | "test") || is_there(&what), "{name}: there is no {what:?}"); }
}

#[test]
fn every_way_asks_the_window_and_tells_what_is_there_now() {
    let r = Room::new("ways");
    let w = Window::willing(&r.0, &r.film());
    let now = "In front: scenes/first-bounce.scene.yaml, frame 13 of 48, layer layer-3, selected: ball.\n";
    for (args, ask) in [
        (&["open", SCENE, "--side", "right"][..], json!({ "do": "open", "path": SCENE, "side": "right" })),
        (&["open", "docs/a.md", "--line", "7"], json!({ "do": "open", "path": "docs/a.md", "line": 7 })),
        (&["close"], json!({ "do": "close" })),
        (&["frame", "13", SCENE], json!({ "do": "frame", "frame": 13, "path": SCENE })),
        (&["select", "ball", "sun"], json!({ "do": "select", "ids": ["ball", "sun"] })),
        (&["edit", r#"{"do":"undo"}"#, r#"{"do":"set_frame","frame":2}"#], json!({ "do": "edit", "commands": [{ "do": "undo" }, { "do": "set_frame", "frame": 2 }] })),
        (&["play"], json!({ "do": "play" })),
        (&["stop"], json!({ "do": "stop" })),
        (&["layout", "Drawing"], json!({ "do": "layout", "name": "Drawing" })),
        (&["layout", "--panel", "left", "--split", "0.5", "--footer"], json!({ "do": "layout", "panel": "left", "split": 0.5, "footer": true })),
        (&["layout", "--split", "none"], json!({ "do": "layout", "split": "none" })),
        (&["run", "split"], json!({ "do": "run", "id": "split" })),
        (&["project", "."], json!({ "do": "project", "folder": r.film() })),
    ] {
        assert_eq!(r.says(&[&["window"], args].concat()), now);
        let mut ask = ask;
        ask["in"] = json!(r.film());
        assert_eq!(w.asked(), [ask], "{args:?}");
    }
    assert_eq!(r.says(&["window"]), format!("First bounce, in {}\n{now}What the person points at: {}\nOpen: game-design.md, scenes/first-bounce.scene.yaml\nLayout: panel right, width 256, show both, share 0.5, split none, footer true\nEverything is saved.\n", r.film().display(), pointed(&r.film())));
    let picture = r.says(&["window", "picture", "--of", "window", "--out", "../w.png"]);
    assert_eq!((picture.lines().next().unwrap().starts_with("The picture is "), w.asked()[1]["of"].clone()), (true, json!("window")));
    // From anywhere, and as JSON.
    let (_, out, _) = r.from("", &["window", "--json"]);
    assert_eq!(serde_json::from_str::<Value>(&out).unwrap()["state"], state(&r.film()));
    assert_eq!(w.asked(), [json!({ "do": "state" })]);
}

#[test]
fn what_cannot_be_right_never_gets_to_the_window() {
    let r = Room::new("wrong");
    let w = Window::willing(&r.0, &r.film());
    for (args, says) in [
        (&["fly"][..], "fly"),
        (&["frame"], "window frame needs frame."),
        (&["frame", "0"], "frame is \"0\""),
        (&["stop", "--id", "a"], "window stop does not take id. It takes nothing more."),
        (&["play", "--side", "left"], "window play does not take side. It takes path."),
        (&["edit", r#"{"do":"pointer","phase":"down","x":1,"y":1}"#], "Command 1: pointer is what a hand does."),
        (&["edit", r#"{"do":"undoo"}"#], "undo"),
        (&["layout"], "needs a name"),
        (&["layout", "Drawing", "--width", "300"], "not both"),
        (&["layout", "--split", "7"], "cannot be"),
        (&["picture", "--out", "a.jpg"], "It has to end in .png."),
        (&["project", "nowhere"], "There is no folder nowhere."),
    ] { let told = r.refused(&[&["window"], args].concat()); assert!(told.contains(says), "{args:?} {told}"); }
    assert_eq!(w.asked(), [] as [Value; 0]);
}

#[test]
fn a_change_has_the_window_save_before_and_look_after() {
    let r = Room::new("beside");
    let scene = r.film().join(SCENE);
    let seen = scene.clone();
    let before = fs::read_to_string(&scene).unwrap();
    let w = Window::new(&r.0, &r.film(), move |ask| Some(json!({ "blue": fs::read_to_string(&seen).unwrap().contains("#dbeafe"), "was": ask["do"] })));
    let blue = r##"{"do":"set_background","color":"#dbeafe"}"##;
    let ways = |w: &Window| w.asked().iter().map(|a| a["do"].as_str().unwrap().to_owned()).collect::<Vec<_>>();
    r.says(&["change", SCENE, "--try", blue]);
    assert_eq!((ways(&w), fs::read_to_string(&scene).unwrap()), (vec![], before));
    r.says(&["change", SCENE, blue]);
    assert_eq!(ways(&w), ["save", "look"]);
    r.says(&["write", "docs/new.md", "--text", "a"]);
    assert_eq!(ways(&w), ["save", "look"]);
    r.says(&["settings", "set", "drawing.width", "5"]);
    r.says(&["settings", "get", "drawing.width"]);
    assert_eq!(ways(&w), ["look"]);
    // Another project is none of its business.
    fs::rename(r.film(), r.0.join("moved")).unwrap();
    assert_eq!(r.from("moved", &["change", SCENE, blue]).0, 0);
    assert_eq!(ways(&w), [] as [&str; 0]);
}

#[test]
fn a_window_that_is_busy_holds_nothing_up() {
    let r = Room::new("busy");
    let w = Window::new(&r.0, &r.film(), |_| None);
    let began = Instant::now();
    r.says(&["write", "docs/new.md", "--text", "a"]);
    assert!((Duration::from_secs(2)..Duration::from_secs(5)).contains(&began.elapsed()), "{:?}", began.elapsed());
    assert_eq!((fs::read_to_string(r.film().join("docs/new.md")).unwrap().trim_end(), w.asked().len()), ("a", 2));
    assert_eq!(r.refused(&["window"]), "The window is busy or shows a question. Try again in a moment.\n");
    // What the window says is told as it is.
    let _w = Window::new(&r.0, &r.film(), |_| Some(json!({ "error": "not-possible", "message": "Undo is not possible now.", "hint": null })));
    assert_eq!(r.refused(&["window", "run", "undo"]), "Undo is not possible now.\n");
}

#[test]
fn without_a_window_it_says_so() {
    let r = Room::new("closed");
    assert_eq!(r.refused(&["window"]), NOT_OPEN);
    let file = strobe_cli::window::file(&r.0);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    // Left by a crash, and its port is another program's by now, which hangs up or says something else.
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    for text in ["", "port: 99999999\ntoken: a\n", "- no\n- map\n", &format!("port: {port}\ntoken: abc\npid: 1\n")] {
        fs::write(&file, text).unwrap();
        assert_eq!(r.refused(&["window", "open", SCENE]), NOT_OPEN, "{text}");
    }
    r.says(&["change", SCENE, r##"{"do":"set_background","color":"#dbeafe"}"##]);
    for reply in ["", "HTTP/1.1 400 Bad Request\n"] {
        let other = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        fs::write(&file, format!("port: {}\ntoken: abc\npid: 1\n", other.local_addr().unwrap().port())).unwrap();
        std::thread::spawn(move || { use std::io::{BufRead, Write}; let (s, _) = other.accept().unwrap(); std::io::BufReader::new(&s).read_line(&mut String::new()).unwrap(); let _ = (&s).write_all(reply.as_bytes()); });
        assert_eq!(r.refused(&["window"]), NOT_OPEN, "{reply}");
    }
}
