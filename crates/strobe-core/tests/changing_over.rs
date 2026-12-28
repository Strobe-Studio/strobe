//! A project's own settings: the file of a new project, and an older strobe.json that becomes strobe.yaml.
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use strobe_core::settings::{From, Home, Place};
use strobe_core::{Project, Settings, check, yaml};

struct Dir(PathBuf);
impl Dir {
    fn new(name: &str) -> Dir {
        let dir = std::env::temp_dir().join(format!("strobe-over-{}", std::process::id())).join(name);
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Dir(dir)
    }
    /// An older project.
    fn old(name: &str, json: &str) -> Dir { let d = Dir::new(name); d.put("strobe.json", json); d }
    fn put(&self, path: &str, text: &str) { fs::write(self.0.join(path), text).unwrap(); }
    fn read(&self, path: &str) -> String { fs::read_to_string(self.0.join(path)).unwrap() }
    fn open(&self) -> Project { Project::open(self.0.to_str().unwrap()).unwrap() }
    fn create(&self) -> Project { Project::create(self.0.to_str().unwrap()).unwrap() }
    fn files(&self) -> BTreeMap<String, String> { fs::read_dir(&self.0).unwrap().map(|e| e.unwrap()).filter(|e| e.path().is_file()).map(|e| { let n = e.file_name().into_string().unwrap(); let t = self.read(&n); (n, t) }).collect() }
    fn settings(&self) -> Settings { Settings::open(&Home { config: self.0.join(".config"), state: self.0.join(".state") }, Some(&self.open())) }
}
impl Drop for Dir { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }

fn told(p: &Project) -> Vec<String> { check(p).iter().map(|f| f.to_string()).collect() }

#[test]
fn a_new_project_has_its_name() {
    for (name, line) in [("First bounce", "name: First bounce"), ("1.10", "name: \"1.10\""), ("no", "name: \"no\""), ("a: b #c", "name: \"a: b #c\"")] {
        // Windows takes no colon in a name.
        if cfg!(windows) && name.contains(':') { continue }
        let d = Dir::new(name);
        let p = d.create();
        assert_eq!(d.read("strobe.yaml"), format!("# Settings of this project. \"strobe settings\" lists what else can stand here.\nstrobe: 1\n{line}\n"));
        assert_eq!((told(&p), p.name().as_str(), p.news()), (vec![], name, None));
        assert!(!d.0.join("strobe.json").exists());
    }
    assert!(Project::around(&std::env::temp_dir()).unwrap_err() == "This is not in a Strobe project: there is no strobe.yaml.");
}

#[test]
fn the_name_is_what_the_file_says() {
    let d = Dir::new("folder");
    // Neither file: nothing is written.
    assert_eq!((d.open().name().as_str(), d.files().len()), ("folder", 0));
    for (text, name) in [("strobe: 1\nname: Hill\n", "Hill"), ("strobe: 1\n", "folder"), ("name: \"  \"\n", "folder"), ("name: 1.10\n", "folder"), ("a: b: c\n", "folder")] {
        d.put("strobe.yaml", text);
        let got = d.settings().get("name").unwrap();
        assert_eq!((d.open().name().as_str(), &got.value, got.from), (name, &json!(name), if name == "Hill" { From::Project } else { From::Default }), "{text}");
    }
    // Making a project of it again keeps what is there.
    d.put("strobe.yaml", "strobe: 1\nname: Hill\n");
    assert!(d.create().name() == "Hill" && d.read("strobe.yaml") == "strobe: 1\nname: Hill\n" && d.read("docs/game-design.md").starts_with("# Hill\n"));
}

#[test]
fn everything_in_an_old_file_is_kept() {
    let all = [
        r#"{"strobe": 1, "name": "First bounce"}"#,
        "{}",
        r#"{"strobe": 1, "name": "no", "a": [{"b": [1, {"c": "d"}]}, [], {}, [[1, 2], []]], "empty": {}, "none": [], "nothing": null, "yes": true}"#,
        r#"{"whole": 1.0, "large": 1e9, "larger": 1e21, "small": 1.5e-7, "minus": -0.25, "long": 18446744073709551615, "word": "1e9"}"#,
        r#"{"text": "one\ntwo\n\n  three\n", "end": "a\nb", "tab": "a\tb", "odd": "\u0007 # : é 😀", "lone": "\n", "wide": " a "}"#,
        r##"{"a: b": 1, "#c": "#fff", "1.10": "1.10", "": "", "~": "~", "- x": "- x", "drawing": {"width": 6}, "Z": 1, "A": 2}"##,
        r#"{"one": {"two": {"three": {"four": {"five": [{"six": "deep"}]}}}}}"#,
        "{\n\t\"strobe\": 1,\r\n\t\"path\": \"a\\/b\"\r\n}\r\n",
    ];
    for (i, json) in all.iter().enumerate() {
        let d = Dir::old(&format!("kept-{i}"), json);
        let p = d.open();
        assert_eq!(p.news().as_deref(), Some("strobe.json is now strobe.yaml."), "{json}");
        let files = d.files();
        assert_eq!(files.keys().collect::<Vec<_>>(), ["strobe.yaml"], "{json}");
        let (now, was): (Value, Value) = (yaml::read(&files["strobe.yaml"]).unwrap(), serde_json::from_str(json).unwrap());
        // As text, so that the order counts, and 1.0 is not 1.
        assert_eq!((now.to_string(), &now), (was.to_string(), &was), "{}", files["strobe.yaml"]);
        assert_eq!(d.open().news(), None);
        assert_eq!(d.files(), files);
    }
}

#[test]
fn two_files() {
    let json = r#"{"strobe": 1, "name": "Film"}"#;
    // The same in both: a crash left the old one.
    let d = Dir::old("same", json);
    d.put("strobe.yaml", "# mine\nname: Film\nstrobe: 1\n");
    assert_eq!(told(&d.open()), Vec::<String>::new());
    assert_eq!(d.files(), BTreeMap::from([("strobe.yaml".into(), "# mine\nname: Film\nstrobe: 1\n".into())]));
    // Different, or one that cannot be read: both stay, and the new one counts.
    let says = "strobe.json: is not used any more, strobe.yaml is. Look whether something in it is missing there, then delete it.";
    for (old, new, name) in [(json, "strobe: 1\nname: Another\n", "Another"), ("{", "name: Another\n", "Another"), (json, "a: b: c\n", "different")] {
        let d = Dir::old("different", old);
        d.put("strobe.yaml", new);
        let (was, p) = (d.files(), d.open());
        assert_eq!((p.news(), p.name().as_str()), (None, name));
        assert_eq!(told(&p).iter().filter(|t| *t == says).count(), 1, "{:?}", told(&p));
        assert_eq!(d.files(), was);
    }
}

#[test]
fn a_broken_old_file_stays() {
    for (text, says) in [("{\n  \"strobe\": 1,\n  \"name\" \"Film\"\n}", "strobe.json:3: This is not JSON: expected `:`."), ("[1]", "strobe.json:1: This file has no names and values"), ("", "strobe.json:1: This is not JSON: ")] {
        let d = Dir::old("broken", text);
        let was = d.files();
        let p = d.open();
        assert!(told(&p).len() == 1 && told(&p)[0].starts_with(says), "{:?}", told(&p));
        assert_eq!((p.news(), p.name().as_str()), (None, "broken"));
        // Nothing can be set in it, and the rest works with the defaults.
        let mut s = d.settings();
        assert_eq!(s.get("scene.speed").unwrap().from, From::Default);
        assert!(s.set("scene.speed", Some(json!(12)), Place::Project).unwrap_err().starts_with("strobe.json could not be changed over"));
        assert_eq!(d.files(), was);
        // A new project is not begun over it.
        d.create();
        assert!(!d.0.join("strobe.yaml").exists() && d.read("strobe.json") == text);
    }
}

#[cfg(unix)]
#[test]
fn a_folder_that_may_only_be_read_opens() {
    use std::os::unix::fs::PermissionsExt;
    let d = Dir::old("read-only", "{\"strobe\": 1, \"name\": \"Film\",\n\t\"scene\": {\"speed\": 12}, \"drawing\": {\"width\": 900}}");
    let was = d.files();
    let rights = |mode| fs::set_permissions(&d.0, fs::Permissions::from_mode(mode)).unwrap();
    rights(0o555);
    // For the user root every folder can be written.
    if fs::write(d.0.join("probe"), "").is_ok() { rights(0o755); return }
    let p = d.open();
    let (news, name, found) = (p.news(), p.name(), told(&p));
    let got = ["scene.speed", "name"].map(|n| { let g = d.settings().get(n).unwrap(); (g.value, g.from) });
    let after = d.files();
    rights(0o755);
    assert_eq!((news, name.as_str()), (None, "Film"));
    assert_eq!(got, [(json!(12), From::Project), (json!("Film"), From::Project)]);
    assert!(found.len() == 1 && found[0].starts_with("strobe.json") && found[0].contains("drawing.width is 900."), "{found:?}");
    assert_eq!(after, was);
    // As soon as it may be written, it is changed over.
    assert!(d.open().news().is_some());
}
