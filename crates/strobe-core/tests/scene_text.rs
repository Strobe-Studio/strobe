//! Scenes and clips read from YAML: the same as from JSON, and each mistake on its line.
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use strobe_core::{Command, Editor, Project, check, project::rename_clip, scene_text::read, yaml::as_json};
use strobe_player::Scene;

// ---- A small writer: a line for each layer, key and shape ----

fn word(s: &str) -> String {
    let plain = s.starts_with(|c: char| c.is_ascii_alphabetic()) && s.chars().all(|c| c.is_ascii_alphanumeric() || "-_/.".contains(c)) && !["true", "false", "null"].contains(&s);
    if plain { s.into() } else { serde_json::to_string(s).unwrap() }
}
fn flow(v: &Value) -> String {
    match v {
        Value::String(s) => word(s),
        Value::Array(a) => format!("[{}]", a.iter().map(flow).collect::<Vec<_>>().join(", ")),
        Value::Object(o) => format!("{{ {} }}", o.iter().map(|(k, v)| format!("{}: {}", word(k), flow(v))).collect::<Vec<_>>().join(", ")),
        v => v.to_string(),
    }
}
/// What stands `at` spaces in, with a name and a colon for each.
fn lines(v: &Value, at: usize) -> String {
    let pad = " ".repeat(at);
    v.as_object().unwrap().iter().map(|(name, v)| match v.as_array() {
        Some(list) if !list.is_empty() && ["layers", "keys", "shapes", "inside", "settings", "calls"].contains(&name.as_str()) => {
            let each = |v: &Value| if ["keys", "shapes", "inside"].iter().any(|n| v.get(n).is_some()) { lines(v, at + 4).trim_start().to_owned() } else { flow(v) + "\n" };
            format!("{pad}{name}:\n{}", list.iter().map(|v| format!("{pad}  - {}", each(v))).collect::<String>())
        }
        _ => format!("{pad}{}: {}\n", word(name), flow(v)),
    }).collect()
}
fn yaml(json: &str) -> String { format!("# Written by a test\n{}", lines(&serde_json::from_str(json).unwrap(), 0)) }

// ---- Reading ----

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).unwrap().flatten() {
        let (path, name) = (e.path(), e.file_name());
        if path.is_dir() { if name != "target" && name != "node_modules" { files(&path, out); } } else { out.push(path); }
    }
}

/// The scenes in the example, in the guides, and between r#" and "# in the engine's code and tests.
fn scenes() -> Vec<(String, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut all = vec![];
    for dir in ["examples", "crates"] { files(&root.join(dir), &mut all); }
    let mut out = vec![];
    for path in all {
        let name = path.to_string_lossy().into_owned();
        let Ok(text) = fs::read_to_string(&path) else { continue };
        let mut parts: Vec<&str> = vec![];
        if name.ends_with(".json") { parts.push(&text); }
        if name.ends_with(".md") { parts.extend(text.split("```json").skip(1).filter_map(|p| p.split("```").next())); }
        if name.ends_with(".rs") { for marks in ["#", "##"] { parts.extend(text.split(&format!("r{marks}\"")).skip(1).filter_map(|p| p.split(&format!("\"{marks}")).next())); } }
        out.extend(parts.into_iter().filter(|p| Scene::parse(p).is_ok()).map(|p| (name.clone(), p.to_owned())));
    }
    out
}

#[test]
fn yaml_gives_the_same_scene_as_json() {
    let all = scenes();
    println!("{} scenes", all.len());
    assert!(all.len() >= 8 && all.iter().any(|s| s.0.contains("first-bounce")), "{:?}", all.iter().map(|s| &s.0).collect::<Vec<_>>());
    for (name, json) in all {
        let want = Scene::parse(&json);
        // As the writer has it, as yaml.rs has it, and JSON itself, which is YAML too.
        for text in [yaml(&json), strobe_core::yaml::text(&serde_json::from_str(&json).unwrap()), json.clone(), yaml(&json).replace('\n', "\r\n"), format!("\u{feff}{}", yaml(&json))] {
            assert_eq!(read("a.scene.yaml", &text), want, "{name}\n{text}");
            assert_eq!(read("a.clip.YAML", &text), want);
        }
        assert_eq!(read("a.scene.json", &json), want);
        assert!(read("a.scene.json", &yaml(&json)).is_err());
    }
}

#[test]
fn every_value_stays_on_its_line() {
    assert_eq!(as_json("# é\na: 1.10\n\nb:\n  - x # no\n  -   yes: \"é\\n\"\n      no: |\n        two\n        rows\n  - 010\nc: ~\n").unwrap(),
        "\n{\"a\":1.10,\n\n\"b\":\n[\"x\",\n{\"yes\":\"é\\n\",\n\"no\":\"two\\nrows\\n\"},\n\n\n\"010\"],\n\"c\":null}");
    assert_eq!([as_json("").unwrap(), as_json("[1, true, -0, null]").unwrap()], ["{}", "[1,true,-0,null]"]);
    assert_eq!(as_json("a: 1\nb: 2\na: 3").unwrap_err().line, 3);
}

#[test]
fn shapes_go_as_deep_as_in_json() {
    let mut json = r#"{"id":"s0","kind":"rect","x":0,"y":0,"w":9,"h":9}"#.to_owned();
    for i in 1..32 { json = format!(r#"{{"id":"s{i}","kind":"group","x":0,"y":0,"w":9,"h":9,"inside":[{json}]}}"#); }
    let json = format!(r#"{{"strobe":1,"name":"Deep","size":[9,9],"fps":24,"length":1,"layers":[{{"id":"l","name":"L","keys":[{{"at":1,"shapes":[{json}]}}]}}]}}"#);
    let want = Scene::parse(&json);
    assert!(want.is_ok(), "{want:?}");
    assert_eq!(read("a.scene.yaml", &yaml(&json)), want);
}

// ---- Mistakes ----

const GOOD: &str = r##"# A scene for mistakes
strobe: 1
name: Hill
size: [100, 100]
fps: 24
length: 9
background: "#ffffff"
layers:
  - id: back
    name: Back
    keys:
      - at: 1
        shapes:
          - { id: sun, kind: ellipse, x: 1, y: 2, w: 3, h: 4, fill: "#ffcc00" }
          - { id: sky, kind: rect, x: 1, y: 2, w: 3, h: 4, fill: "#0000ff" }
      - at: 5
        shapes: []
  - id: front
    name: Front
    keys:
      - at: 1
        shapes:
          - id: box
            kind: group
            x: 1
            y: 2
            w: 3
            h: 4
            inside:
              - { id: leaf, kind: rect, x: 1, y: 2, w: 3, h: 4 }
"##;

#[test]
fn a_mistake_is_told_with_its_line() {
    assert!(read("a.scene.yaml", GOOD).is_ok(), "{:?}", read("a.scene.yaml", GOOD));
    let sun = r##"kind: ellipse, x: 1, y: 2, w: 3, h: 4, fill: "#ffcc00""##;
    for (from, to, line, says) in [
        // A wrong kind, near the top and near the end.
        ("kind: ellipse", "kind: elipse", 14, "unknown variant `elipse`"),
        ("id: leaf, kind: rect", "id: leaf, kind: box", 30, "unknown variant `box`"),
        ("kind: group", "kind: groop", 24, "unknown variant `groop`"),
        // An unknown field.
        ("fps: 24", "fps: 24\nspeed: 3", 6, "unknown field `speed`"),
        ("id: sky,", "id: sky, colour: red,", 15, "unknown field `colour`"),
        ("    name: Front", "    nam: Front", 19, "unknown field `nam`"),
        // A missing field: the line on which its shape, key or layer begins.
        ("id: sky, ", "", 15, "missing field `id`"),
        ("            x: 1\n", "", 23, "missing field `x`"),
        ("  - id: front\n    name: Front", "  - id: front", 18, "missing field `name`"),
        ("      - at: 5\n        shapes: []", "      - shapes: []", 16, "missing field `at`"),
        // What is no number.
        ("length: 9", "length: 010", 6, "invalid type: string \"010\""),
        // A colour without quotes, on a line of its own and between brackets.
        ("\"#ffffff\"", "#ffffff", 7, "Line 7: a colour needs quotes: \"#ffffff\"."),
        (sun, "kind: ellipse, x: 1, y: 2, w: 3, h: 4, fill: #ffcc00", 14, "Line 14: a colour needs quotes: \"#ffcc00\"."),
        ("kind: group", "kind: group\n            tint: #abc # red", 25, "Line 25: a colour needs quotes: \"#abc\"."),
        // Nothing after the name of a list.
        ("shapes: []", "shapes:", 17, "Line 17: shapes is empty. Write shapes: []."),
        ("            inside:\n              - { id: leaf, kind: rect, x: 1, y: 2, w: 3, h: 4 }\n", "            inside: # later\n", 29, "Line 29: inside is empty. Write inside: []."),
        // Names that are numbers.
        ("name: Hill", "name: 2024", 3, "Line 3: write \"2024\" in quotes."),
        ("id: sky", "id: 1.10", 15, "Line 15: write \"1.10\" in quotes."),
        // Twice, a tab, brackets, a mark.
        ("fps: 24", "fps: 24\nname: Two", 6, "Line 6: name is here twice. Keep one."),
        ("    name: Front", "\tname: Front", 19, "Line 19: There is a tab"),
        ("fill: \"#ffcc00\" }", "fill: \"#ffcc00\"", 15, "Line 15: "),
        ("h: 4 }\n", "h: 4\n", 30, "Line 30: "),
        ("name: Hill", "name: *hill", 3, "Line 3: "),
    ] {
        assert_eq!(GOOD.matches(from).count().max(1), GOOD.matches(from).count(), "{from}");
        let e = read("a.scene.yaml", &GOOD.replacen(from, to, 1)).expect_err(to);
        assert!(e.contains(says) && (e.starts_with(&format!("Line {line}: ")) || e.ends_with(&format!(" at line {line}"))), "{to}: line {line}, {says}\n{e}");
    }
}

#[test]
fn what_only_looks_like_a_slip_is_none() {
    // Comments, words in quotes, and names that somebody chose.
    let clip = GOOD.replace("fps: 24", "fps: 24 # fill: #ffffff\n# fill: #ffffff").replace("name: Hill", "name: \"a: #fff\"")
        .replace("kind: group", "kind: group # layers: #fff").replace("id: leaf, kind: rect,", "id: leaf, kind: clip, src: library/A.clip.yaml, set: { keys: null, name: 7 },");
    let s = read("a.clip.yaml", &clip).unwrap();
    assert_eq!((s.name.as_str(), s.clips().collect::<Vec<_>>()), ("a: #fff", vec!["library/A.clip.yaml"]));
    // The same in a file with another mistake: that one is told.
    let e = read("a.clip.yaml", &clip.replace("x: 1, y: 2, w: 3, h: 4, fill: \"#ffcc00\" }", "x: 1")).unwrap_err();
    assert!(e.starts_with("Line ") && !e.contains("colour"), "{e}");
}

#[test]
fn a_large_scene_is_read_quickly() {
    let mut scene = Scene::parse(&scenes().into_iter().find(|s| s.0.contains("first-bounce")).unwrap().1).unwrap();
    let key = scene.layers[0].keys[0].clone();
    let mut fill = |keys: usize| { scene.layers[0].keys = (1..=keys as u32).map(|at| strobe_player::Key { at, ..key.clone() }).collect(); yaml(&scene.to_text()) };
    // As many keys as make 640 KB.
    let text = { let some = fill(100).len(); fill(100 * 640_000 / some) };
    let json = scene.to_text();
    let best = |f: &dyn Fn()| (0..5).map(|_| { let t = Instant::now(); f(); t.elapsed() }).min().unwrap();
    let took = best(&|| { read("a.scene.yaml", &text).unwrap(); });
    assert!(text.len() > 600_000);
    println!("{} KB of YAML with {} lines: {took:?}. The same as JSON: {:?}", text.len() / 1000, text.lines().count(), best(&|| { Scene::parse(&json).unwrap(); }));
    if !cfg!(debug_assertions) { assert!(took < Duration::from_millis(100), "{took:?}"); }
}

// ---- In a project ----

struct Temp(PathBuf);
impl Drop for Temp { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
fn project(name: &str, files: &[(&str, &str)]) -> (Temp, Project) {
    let dir = Temp(std::env::temp_dir().join(format!("strobe-scene-text-{name}-{}", std::process::id())));
    fs::create_dir_all(&dir.0).unwrap();
    let p = Project::open(dir.0.to_str().unwrap()).unwrap();
    for (path, text) in files { p.write(path, text, None).unwrap(); }
    (dir, p)
}
fn found(p: &Project) -> Vec<String> { check(p).iter().map(|f| f.to_string()).collect() }

#[test]
fn the_check_knows_both_endings() {
    let json = Scene::new("Ball").to_text();
    let (_dir, p) = project("check", &[("library/Ball.clip.yaml", &yaml(&json)), ("library/Ball.ts", ""), ("scenes/a.scene.yaml", GOOD), ("scenes/a.ts", ""), ("scenes/b.scene.json", &json)]);
    assert_eq!(found(&p), Vec::<String>::new());
    p.write("library/Ball.clip.json", &json, None).unwrap();
    assert_eq!(found(&p), ["library/Ball.clip.json: library/Ball.clip.json and library/Ball.clip.yaml are the same clip twice. Keep one."]);
    fs::remove_file(p.root().join("library/Ball.clip.json")).unwrap();
    p.write("scenes/a.scene.yaml", &GOOD.replace("shapes: []", "shapes:"), None).unwrap();
    p.write("scenes/one.yaml", "a: 1", None).unwrap();
    p.write("c.scene.yaml", GOOD, None).unwrap();
    assert_eq!(found(&p), ["c.scene.yaml: scenes belong in scenes/", "scenes/a.scene.yaml: Line 17: shapes is empty. Write shapes: [].", "scenes/one.yaml: scenes end in .scene.yaml or .scene.json, and other data belongs in data/"]);
}

#[test]
fn the_editor_shows_yaml_and_changes_nothing() {
    const PATH: &str = "scenes/a.scene.yaml";
    const ONLY: &str = "This scene is YAML. This version of Strobe can show it but not save it.";
    let (_dir, p) = project("editor", &[(PATH, GOOD)]);
    let mut e = Editor::open(p.clone(), PATH).unwrap();
    let was = e.scene.clone();
    let run = |e: &mut Editor, json: &str| e.run(serde_json::from_str::<Command>(json).unwrap());
    let same = |e: &Editor| { assert!(e.scene == was && !e.dirty()); assert_eq!(p.read(PATH).unwrap().0, GOOD); };
    for ok in [r#"{"do":"set_frame","frame":3}"#, r#"{"do":"set_frame","frame":1}"#, r#"{"do":"set_layer","layer":"front"}"#, r#"{"do":"select","ids":["box"]}"#, r#"{"do":"save"}"#] { assert_eq!(run(&mut e, ok), Ok(()), "{ok}"); same(&e); }
    for no in [r#"{"do":"delete"}"#, r#"{"do":"add_layer"}"#, r#"{"do":"set_length","length":20}"#, r#"{"do":"overwrite"}"#, r#"{"do":"undo"}"#, r#"{"do":"redo"}"#] { assert_eq!(run(&mut e, no), Err(ONLY.into()), "{no}"); same(&e); }
    // A drag: the click chooses, moving is refused, and the rest of it does nothing.
    let at = |phase: &str, x: u32| format!(r#"{{"do":"pointer","phase":"{phase}","x":{x},"y":31,"w":156,"h":156}}"#);
    assert_eq!(run(&mut e, &at("down", 31)), Ok(()));
    assert_eq!(e.state()["selected"].is_null(), false, "{}", e.state());
    assert_eq!(run(&mut e, &at("move", 90)), Err(ONLY.into()));
    assert_eq!([run(&mut e, &at("move", 95)), run(&mut e, &at("up", 95))], [Ok(()), Ok(())]);
    same(&e);
    // What others write is still picked up.
    let new = GOOD.replace("length: 9", "length: 12");
    p.write(PATH, &new, None).unwrap();
    assert_eq!((e.refresh(), e.scene.length, e.dirty()), (Ok(true), 12, false));
    assert_eq!(run(&mut e, r#"{"do":"undo"}"#), Err(ONLY.into()));
    assert_eq!((e.scene.length, p.read(PATH).unwrap().0), (12, new));
}

#[test]
fn renaming_a_clip_never_writes_over_yaml() {
    let json = Scene::new("A").to_text();
    let user = GOOD.replace("id: leaf, kind: rect,", "id: leaf, kind: clip, src: library/A.clip.json,");
    let (_dir, p) = project("rename", &[("library/A.clip.json", &json), ("library/Y.clip.yaml", &yaml(&json)), ("scenes/a.scene.yaml", &user)]);
    for (from, to) in [("library/A.clip.json", "library/B.clip.json"), ("library/Y.clip.yaml", "library/Z.clip.yaml"), ("library/Y.clip.yaml", "library/Z.clip.json")] {
        let e = rename_clip(&p, from, to).unwrap_err();
        assert!(e.contains(" is YAML. ") && e.ends_with("Nothing was changed."), "{e}");
    }
    assert_eq!((p.read("scenes/a.scene.yaml").unwrap().0, p.read("library/A.clip.json").unwrap().0, p.files().len()), (user, json, 3));
}
