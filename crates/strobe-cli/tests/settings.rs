//! strobe settings, run for real, with a config folder of its own.
use serde_json::{Value, json};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

struct Room(PathBuf);
impl Room {
    fn new(name: &str) -> Room {
        let dir = std::env::temp_dir().join(format!("strobe-cli-settings-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        for d in ["film/docs", "outside"] { fs::create_dir_all(dir.join(d)).unwrap(); }
        fs::write(dir.join("film/strobe.yaml"), "strobe: 1 # ours\n").unwrap();
        Room(fs::canonicalize(dir).unwrap())
    }
    /// The exit code, what it prints, and what it says is wrong.
    fn run(&self, at: &str, args: &[&str]) -> (i32, String, String) {
        let r = Command::new(env!("CARGO_BIN_EXE_strobe")).arg("settings").args(args).current_dir(self.0.join(at)).env("HOME", &self.0).env("STROBE_CONFIG", self.0.join("config")).env("STROBE_STATE", self.0.join("state")).output().unwrap();
        (r.status.code().unwrap(), String::from_utf8(r.stdout).unwrap(), String::from_utf8(r.stderr).unwrap())
    }
    #[track_caller]
    fn says(&self, at: &str, args: &[&str]) -> String { let (code, out, err) = self.run(at, args); assert_eq!((code, err.as_str()), (0, ""), "{args:?}"); out }
    fn json(&self, at: &str, args: &[&str]) -> Value { serde_json::from_str(&self.run(at, &[args, &["--json"]].concat()).1).unwrap() }
    fn mine(&self) -> String { fs::read_to_string(self.0.join("config/preferences.yaml")).unwrap() }
}
impl Drop for Room { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }

#[test]
fn settings_are_found_changed_and_put_back() {
    let r = Room::new("change");
    assert!(r.says("outside", &[]).starts_with("Everything is at its default."));
    assert!(!r.0.join("config").exists(), "reading writes nothing");
    assert_eq!(r.says("outside", &["get", "drawing.width"]), "4\n");
    let file = r.0.join("config/preferences.yaml");
    assert_eq!(r.says("outside", &["set", "drawing.width", "6"]), format!("drawing.width is 6 now: {}:2.\n", file.display()));
    // From the shell a color is a color, and words are words.
    for (name, value, shown) in [("drawing.fill", "#ff0000", "#ff0000"), ("drawing.outline", "none", "none"), ("scene.size", "[1920, 1080]", "[1920, 1080]"), ("playback.loop", "no", "false")] {
        r.says("outside", &["set", name, value]);
        assert_eq!(r.says("outside", &["get", name]).trim(), shown);
    }
    fs::write(&file, r.mine().replace("width: 6", "width: 6   # thick")).unwrap();
    r.says("outside", &["set", "drawing.width", "7"]);
    assert_eq!(r.mine(), "drawing:\n  width: 7   # thick\n  fill: \"#ff0000\"\n  outline: \"none\"\nscene:\n  size: [1920, 1080]\nplayback:\n  loop: false\n");
    let out = r.says("outside", &[]);
    assert!(out.lines().count() == 4 && out.lines().next().unwrap().starts_with("playback.loop: false ") && out.contains(&format!("{}:2\n", file.display())), "{out}");
    let list = r.json("outside", &["list", "new shapes"]);
    assert_eq!((list.as_array().unwrap().len(), &list[2]["name"], &list[2]["value"], &list[2]["default"], &list[2]["line"], &list[2]["place"]), (4, &json!("drawing.width"), &json!(7), &json!(4), &json!(2), &json!("both")));
    assert!(r.says("outside", &["list"]).matches("It takes").count() == 47 + strobe_core::settings::ACTIONS.len() && r.says("outside", &["list", "captions"]).contains("Whether captions show"));
    assert_eq!(r.says("outside", &["unset", "drawing.width"]), "drawing.width is 4 now: the default.\n");
    assert_eq!(r.json("outside", &["get", "drawing.width"])["from"], "default");
    let (code, _, err) = r.run("outside", &["set", "drawing.width", "wide"]);
    assert_eq!((code, err.as_str()), (1, "drawing.width takes a number from 0 to 200, not \"wide\".\n"));
    assert!(r.json("outside", &["get", "drawing.widht"])["message"].as_str().unwrap().contains("Did you mean drawing.width?"));
}

#[test]
fn a_project_has_its_own() {
    let r = Room::new("here");
    assert_eq!(r.run("outside", &["set", "drawing.width", "3", "--here"]).0, 1);
    // From a folder inside it as well.
    r.says("film/docs", &["set", "drawing.width", "3", "--here"]);
    assert_eq!(fs::read_to_string(r.0.join("film/strobe.yaml")).unwrap(), "strobe: 1 # ours\ndrawing:\n  width: 3\n");
    assert!(r.says("film", &["set", "drawing.width", "9"]).ends_with("In this project, its own value wins.\n"));
    assert_eq!((r.says("film", &["get", "drawing.width"]), r.says("outside", &["get", "drawing.width"])), ("3\n".into(), "9\n".into()));
    assert!(r.says("film", &["unset", "drawing.width", "--here"]).starts_with("drawing.width is 9 now"));
    // Written wrong.
    assert_eq!(r.run("film", &["get", "drawing.width", "--here"]).0, 2);
}

#[test]
fn mistakes_examples_and_files() {
    let r = Room::new("check");
    assert_eq!(r.says("outside", &["check"]), "");
    assert_eq!(r.json("outside", &["check"]), json!([]));
    fs::create_dir(r.0.join("config")).unwrap();
    fs::write(r.0.join("config/preferences.yaml"), "look:\n  text: big\n").unwrap();
    fs::write(r.0.join("film/strobe.yaml"), "strobe: 1\nscene: { speed: 500 }\n").unwrap();
    let wrong = "preferences.yaml:2: look.text is \"big\". It takes a number from 10 to 28.\n";
    assert_eq!(r.run("outside", &["check"]), (1, wrong.into(), String::new()));
    assert_eq!(r.run("film", &["check"]).1.lines().count(), 2);
    assert_eq!((r.run("film", &["check", "--json"]).0, &r.json("film", &["check"])[1]["line"]), (1, &json!(2)));
    // strobe check tells only the project's.
    let c = Command::new(env!("CARGO_BIN_EXE_strobe")).args(["check", r.0.join("film").to_str().unwrap()]).env("HOME", &r.0).env("STROBE_CONFIG", r.0.join("config")).output().unwrap();
    assert_eq!((c.status.code(), String::from_utf8(c.stdout).unwrap().as_str()), (Some(1), "strobe.yaml:2: scene.speed is 500. It takes a number from 1 to 120.\n"));
    for (word, begins) in [("preferences", "# preferences.yaml"), ("project", "# strobe.yaml")] { assert!(r.says("outside", &["example", word]).starts_with(begins)); }
    assert!(r.json("outside", &["example", "preferences"])["text"].as_str().unwrap().contains("width: 4"));
    assert!(r.run("outside", &["example", "nothing"]).2.contains("There are preferences, grids"));
    assert_eq!((r.says("outside", &["files"]).lines().count(), r.says("film", &["files"]).lines().count()), (6, 7));
    let files = r.json("film", &["files"]);
    assert_eq!((&files[0]["there"], &files[1]["there"], &files[6]["file"]), (&json!(true), &json!(false), &json!("strobe.yaml")));
    assert!({ let (code, _, err) = r.run("outside", &["wrong"]); code == 2 && err.contains("do is \"wrong\". It takes one of list, get, set,") });
}

#[test]
fn an_older_project_is_changed_over_by_any_command() {
    const SCENE: &str = "strobe: 1\nname: A\nsize: [20, 10]\nfps: 24\nlength: 1\nlayers:\n  - id: l\n    name: L\n    keys:\n      - at: 1\n        shapes: []\n";
    let news = "strobe.json is now strobe.yaml.\n";
    let r = Room::new("older");
    let strobe = |args: &[&str]| { let o = Command::new(env!("CARGO_BIN_EXE_strobe")).args(args).current_dir(r.0.join("film/docs")).env("HOME", &r.0).env("STROBE_CONFIG", r.0.join("config")).env("STROBE_STATE", r.0.join("state")).output().unwrap(); (o.status.code(), String::from_utf8(o.stdout).unwrap(), String::from_utf8(o.stderr).unwrap()) };
    let old = || { let _ = fs::remove_file(r.0.join("film/strobe.yaml")); fs::write(r.0.join("film/strobe.json"), "{\"strobe\": 1, \"name\": \"Hill\"}").unwrap(); };
    fs::create_dir(r.0.join("film/scenes")).unwrap();
    fs::write(r.0.join("film/scenes/a.scene.yaml"), SCENE).unwrap();
    let ok = |out: &str, err: &str| (Some(0), out.to_owned(), err.to_owned());
    // From a folder inside it. The second time there is nothing to say.
    for (args, out) in [(&["check"][..], ""), (&["render", "../scenes/a.scene.yaml", "../../a.png"], ""), (&["settings", "get", "name"], "Hill\n")] {
        old();
        assert_eq!(strobe(args), ok(out, news), "{args:?}");
        assert!(!r.0.join("film/strobe.json").exists() && r.0.join("film/strobe.yaml").exists());
        assert_eq!(strobe(args), ok(out, ""), "{args:?}");
    }
    assert!(r.0.join("a.png").exists());
    // Setting something keeps the comments.
    fs::write(r.0.join("film/strobe.yaml"), "# Ours\nstrobe: 1\nname: Hill # for now\n").unwrap();
    r.says("film/docs", &["set", "scene.speed", "12", "--here"]);
    assert_eq!(fs::read_to_string(r.0.join("film/strobe.yaml")).unwrap(), "# Ours\nstrobe: 1\nname: Hill # for now\nscene:\n  speed: 12\n");
    assert_eq!(r.json("film", &["get", "name"])["default"], "film");
}
