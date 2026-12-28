//! Scenes and clips in YAML: read the same as from JSON, each mistake told with its line, written in one form, and with
//! the comments kept.
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use strobe_core::{Command, Editor, Project, check, project::rename_clip, scene_text::{Notes, read, write}, yaml::as_json};
use strobe_player::format::{Action, Caption, FrameCall, Label, Sound, every};
use strobe_player::{Ease, Key, Kind, Layer, Scene, Shape};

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

/// As JSON, the scenes in the example, in the guides, and between r#" and "# in the engine's code and tests.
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
        if name.ends_with(".rs") { for marks in ["#", "##"] { parts.extend(text.split(&format!("r{marks}\"")).skip(1).filter_map(|p| p.split(&format!("\"{marks}")).next())); } }
        let mut written: Vec<&str> = vec![];
        if name.ends_with(".scene.yaml") || name.ends_with(".clip.yaml") { written.push(&text); }
        if name.ends_with(".md") { written.extend(text.split("```yaml\n").skip(1).filter_map(|p| p.split("```").next())); }
        out.extend(written.into_iter().filter_map(|p| read("a.yaml", p).ok()).map(|s| (name.clone(), s.to_text())));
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
    let mut scene = Scene::parse(&scenes().into_iter().find(|s| s.0.ends_with("first-bounce.scene.yaml")).unwrap().1).unwrap();
    let key = scene.layers[0].keys[0].clone();
    let mut fill = |keys: usize| { scene.layers[0].keys = (1..=keys as u32).map(|at| strobe_player::Key { at, ..key.clone() }).collect(); yaml(&scene.to_text()) };
    // As many keys as make 640 KB.
    let text = { let some = fill(200).len() - fill(100).len(); fill(100 * 640_000 / some) };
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


fn run(e: &mut Editor, json: &str) { e.run(serde_json::from_str::<Command>(json).unwrap()).unwrap_or_else(|w| panic!("{json}: {w}")); }

// ---- Writing ----

const FORM: &str = r##"strobe: 1
name: Arm
size: [1280, 720]
fps: 24
length: 24
background: "#ffffff"
audio:
  - {src: audio/bounce.wav, at: 13}
captions:
  - {at: 1, text: Look out!}
layers:
  - id: layer-1
    name: Arm
    keys:
      - at: 1
        tween: smooth
        shapes:
          - {id: shadow, kind: ellipse, x: 380, y: 400, w: 160, h: 20, fill: "#00000033"}
          - id: arm
            kind: group
            x: 400
            y: 200
            w: 120
            h: 60
            rot: -30
            pivot: [0, 0.5]
            inside:
              - {id: sleeve, kind: rect, x: 0, y: 10, w: 80, h: 40, fill: "#3b82f6"}
              - {id: hand, kind: ellipse, x: 70, y: 5, w: 50, h: 50, fill: "#fca5a5"}
      - at: 9
        shapes: []
"##;
const ARM: &str = "scenes/arm.scene.yaml";

/// The text written again, with its comments.
fn again(text: &str) -> String { write("a.scene.yaml", &read("a.scene.yaml", text).unwrap(), &Notes::of(text)) }

#[test]
fn a_scene_is_written_in_one_form() {
    assert_eq!(again(FORM), FORM);
    // Whatever it was before, and a file with the old ending stays JSON.
    let scene = read("a.scene.yaml", FORM).unwrap();
    for text in [yaml(&scene.to_text()).replacen("# Written by a test\n", "", 1), scene.to_text(), FORM.replace('\n', "\r\n")] { assert_eq!(again(&text), FORM); }
    assert_eq!(write("a.scene.json", &scene, &Notes::of(FORM)), scene.to_text());
    // More of what a clip has.
    let clip = "strobe: 1\nname: \"no\"\nsize: [9, 9]\nfps: 23.98\nlength: 9\nresize: pins\nlabels:\n  - {at: 1, name: \"1.10\"}\nmenu: true\ncalls:\n  - {at: 2, stop: true}\n  - {at: 2, goto: \"a: b\"}\nsettings:\n  - {name: \"off\", type: number, value: 0.5, min: 0, max: 5}\n  - {name: look, type: choice, value: \"on\", options: [\"on\", \"a, b\"]}\nlayers:\n  - id: l\n    name: L\n    hidden: true\n    locked: true\n    keys:\n      - at: 1\n        shapes:\n          - {id: b, kind: clip, x: 0, y: 0, w: 9, h: 9, src: library/B.clip.yaml, set: {\"off\": 3, \"on\": null}, press: {goto: a}, off: true, pin: [left, top]}\n";
    assert_eq!(again(&clip.replace("\"off\"", "off").replace("\"on\": null", "on: null")).replace("name: off, type", "name: \"off\", type"), clip);
}

#[test]
fn the_scenes_of_the_example_stay_as_they_are() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let mut all = vec![];
    files(&root, &mut all);
    let all: Vec<String> = all.iter().filter(|p| strobe_player::names::is_scene(&p.to_string_lossy()) || strobe_player::names::is_clip(&p.to_string_lossy())).map(|p| p.to_string_lossy().into_owned()).collect();
    assert!(!all.is_empty());
    for name in all {
        let text = fs::read_to_string(&name).unwrap();
        let (scene, notes) = strobe_core::scene_text::open(&name, &text).unwrap();
        for (path, text) in [("scenes/a.scene.yaml", write("a.yaml", &scene, &notes)), ("scenes/b.scene.json", scene.to_text())] {
            let (_dir, p) = project("example", &[(path, &text)]);
            let mut e = Editor::open(p.clone(), path, Default::default()).unwrap();
            assert_eq!(e.scene, scene);
            for save in ["save", "overwrite"] { run(&mut e, &format!(r#"{{"do":"{save}"}}"#)); assert_eq!(p.read(path).unwrap().0, text, "{name}"); }
        }
    }
}

#[test]
fn a_change_to_one_shape_changes_one_line() {
    let (_dir, p) = project("line", &[(ARM, FORM)]);
    let mut e = Editor::open(p.clone(), ARM, Default::default()).unwrap();
    for c in [r#"{"do":"select","ids":["shadow"]}"#, r#"{"do":"place","x":12.345}"#, r#"{"do":"save"}"#] { run(&mut e, c); }
    assert_eq!(p.read(ARM).unwrap().0, FORM.replace("x: 380", "x: 12.35"));
    // A new one is a line more.
    for c in [r#"{"do":"add_shape","shape":{"id":"","kind":"rect","x":1,"y":2,"w":3,"h":4}}"#, r#"{"do":"save"}"#] { run(&mut e, c); }
    assert_eq!(p.read(ARM).unwrap().0, FORM.replace("x: 380", "x: 12.35").replace("      - at: 9\n", "          - {id: shape-1, kind: rect, x: 1, y: 2, w: 3, h: 4}\n      - at: 9\n"));
}

#[test]
fn an_old_scene_is_still_saved_as_json() {
    const OLD: &str = "scenes/old.scene.json";
    let (_dir, p) = project("old", &[(OLD, &Scene::new("Old").to_text())]);
    let mut e = Editor::open(p.clone(), OLD, Default::default()).unwrap();
    for c in [r#"{"do":"set_length","length":20}"#, r#"{"do":"save"}"#] { run(&mut e, c); }
    assert_eq!(p.read(OLD).unwrap().0, Scene { length: 20, ..Scene::new("Old") }.to_text());
    // A new one beside it would be the same scene twice.
    assert_eq!(p.add("scenes/old.scene.yaml", ""), Err(format!("{OLD} already exists.")));
}

// ---- Scenes made by chance ----

/// Numbers that come out the same each time (xorshift).
struct Chance(u64);
impl Chance {
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn to(&mut self, n: usize) -> usize { (self.next() >> 8) as usize % n }
    fn yes(&mut self, one_in: usize) -> bool { self.to(one_in) == 0 }
    fn num(&mut self) -> f32 { let n = self.to(200_000) as f32 / 100.0 - 1000.0; if self.yes(3) { n.round() } else { (n * 100.0).round() / 100.0 } }
    fn size(&mut self) -> f32 { self.num().abs() }
    fn part(&mut self) -> f32 { self.to(1001) as f32 / 1000.0 }
    fn word(&mut self) -> String {
        const ODD: [&str; 40] = ["no", "yes", "off", "y", "true", "null", "~", "1.10", "010", "1e3", "-5", "a: b", "a:b", "a:", ":a", " #", "x #y", "#fff", "é", "日本 語", "😀", "two\nlines", "\nfirst", "end\n", "tab\there", " in front", "behind ", "", "- a", "-", "? a", "{a}", "[a, b]", "a, b", "it's", "\"q\"", "back\\slash", "*a", "&a", "\u{85}\u{2028}\u{feff}\u{7}"];
        const SIGNS: [char; 30] = ['a', 'b', 'Z', '0', '9', ' ', ' ', ':', '#', ',', '{', '}', '[', ']', '-', '"', '\'', '\\', '\n', '\t', '!', '%', '@', '`', '|', '>', '=', '<', 'é', '\u{a0}'];
        match self.to(4) { 0 => (0..self.to(9)).map(|_| SIGNS[self.to(SIGNS.len())]).collect(), 1 => format!("{}{}", ODD[self.to(ODD.len())], ODD[self.to(ODD.len())]), _ => ODD[self.to(ODD.len())].into() }
    }
    /// A word of its own.
    fn own(&mut self, n: usize) -> String { format!("{}{n}", self.word()) }
    fn color(&mut self) -> Option<String> { let n = self.next() as u32; [None, Some(format!("#{:06x}", n >> 8)), Some(format!("#{n:08x}"))][self.to(3)].clone() }
    fn value(&mut self) -> Value {
        match self.to(7) { 0 => Value::Null, 1 => self.yes(2).into(), 2 => (self.next() as i64 >> self.to(60)).into(), 3 => (f64::from_bits(self.next() >> 2)).into(), 4 => (self.num() as f64).into(), 5 => serde_json::json!([self.word(), { self.word(): 1.0 }]), _ => self.word().into() }
    }
    fn shape(&mut self, n: &mut usize, deep: usize) -> Shape {
        *n += 1;
        let kind = [Kind::Rect, Kind::Ellipse, Kind::Path, Kind::Clip, Kind::Group][self.to(if deep < 4 { 5 } else { 4 })];
        let mut s = Shape::new(self.own(*n), kind, self.num(), self.num(), self.size(), self.size());
        if self.yes(3) { s.name = Some(self.word()); }
        if self.yes(4) { (s.rot, s.opacity, s.pivot) = (self.num(), self.part(), Some([self.part(), self.part()])); }
        if self.yes(6) { (s.tint, s.tinted, s.tone) = (Some("#abc".into()), self.part(), Some([0.001; 6])); }
        match kind {
            Kind::Path => {
                let points: Vec<_> = (0..2 + self.to(4)).map(|_| [self.num(), self.num()]).collect();
                s = Shape { id: s.id, name: s.name, ..Shape::from_points("", &points, true) };
            }
            Kind::Clip => {
                s.src = Some(format!("library/{}.clip.yaml", self.word()));
                for _ in 0..self.to(4) { let v = self.value(); s.set.insert(self.word(), v); }
                if self.yes(3) { (s.press, s.says, s.off) = (Some(Action::Play(self.own(1))), Some(self.word()), self.yes(2)); }
            }
            _ => {}
        }
        if !matches!(kind, Kind::Clip | Kind::Group) { (s.fill, s.stroke, s.width) = (self.color(), self.color(), self.part()); }
        if kind == Kind::Group || (deep < 4 && kind != Kind::Clip && self.yes(4)) { s.inside = (0..1 + self.to(3)).map(|_| self.shape(n, deep + 1)).collect(); }
        s
    }
    fn scene(&mut self) -> Scene {
        let mut s = Scene::new(self.word());
        (s.length, s.menu, s.background) = (99, self.yes(3), self.color().unwrap_or_default());
        s.audio = (0..self.to(3)).map(|_| Sound { src: self.word(), at: self.to(9) as u32, skip: self.part() }).collect();
        s.captions = (1..1 + self.to(4)).map(|i| Caption { at: 1 + i as u32 / 2, text: self.word() }).collect();
        s.labels = (1..1 + self.to(4)).map(|i| Label { at: i as u32, name: self.own(i) }).collect();
        s.calls = (1..1 + self.to(4)).map(|i| FrameCall { at: 1 + i as u32 / 2, action: if self.yes(2) { Action::Stop(true) } else { Action::Play(self.own(i)) } }).collect();
        for i in 0..self.to(3) { s.settings.push(serde_json::from_value(serde_json::json!({ "name": format!("s{i}"), "type": "choice", "value": "no", "options": ["no", self.word()] })).unwrap()); }
        s.layers = (0..1 + self.to(3)).map(|i| {
            let mut l = Layer::new(self.own(i), self.word());
            (l.hidden, l.locked) = (self.yes(4), self.yes(4));
            l.keys = (0..self.to(4)).map(|k| { let mut n = 0; Key { at: 1 + 7 * k as u32, tween: if self.yes(2) { Some(Ease::Smooth) } else { None }, shapes: (0..self.to(4)).map(|_| self.shape(&mut n, 1)).collect() } }).collect();
            l
        }).collect();
        s
    }
}

/// Without the difference between 5 and 5.0 in what is set: both are the number 5.
fn even(s: &Scene) -> Scene {
    fn value(v: &mut Value) { match v { Value::Number(n) => *v = n.as_f64().into(), Value::Array(a) => a.iter_mut().for_each(value), Value::Object(o) => o.values_mut().for_each(value), _ => {} } }
    fn shapes(all: &mut [Shape]) { for s in all { s.set.values_mut().for_each(value); shapes(&mut s.inside); } }
    let mut s = s.clone();
    s.layers.iter_mut().flat_map(|l| &mut l.keys).for_each(|k| shapes(&mut k.shapes));
    s
}

/// Writes and reads so many scenes. Gives how many shapes they had, and how many of them hold others.
fn survive(seed: u64, scenes: usize) -> (usize, usize) {
    let mut c = Chance(seed);
    let (mut shapes, mut held) = (0, 0);
    for n in 0..scenes {
        // As it is in a file: numbers are rounded there.
        let scene = Scene::parse(&c.scene().to_text()).unwrap_or_else(|e| panic!("{n}: {e}"));
        let text = write("a.scene.yaml", &scene, &Notes::default());
        let back = read("a.scene.yaml", &text).unwrap_or_else(|e| panic!("{n}: {e}\n{text}"));
        assert_eq!(even(&back), even(&scene), "{n}\n{text}");
        assert_eq!(write("a.scene.yaml", &back, &Notes::default()), text, "{n}");
        // A # in a word is no comment. And with a comment on every line, each stays on its line.
        assert_eq!(Notes::of(&text), Notes::default(), "{n}\n{text}");
        let noted: String = text.lines().enumerate().map(|(i, l)| format!("{}# before {i}\n{l} # beside {i}\n", &l[..l.len() - l.trim_start().len()])).collect::<String>() + "# the end\n";
        assert_eq!(again(&noted), noted, "{n}");
        for k in scene.layers.iter().flat_map(|l| &l.keys) { shapes += every(&k.shapes).count(); held += every(&k.shapes).filter(|s| !s.inside.is_empty()).count(); }
    }
    (shapes, held)
}

#[test]
fn scenes_made_by_chance_survive() {
    // Side by side, since it takes a while.
    let parts: Vec<_> = (0..8).map(|i| std::thread::spawn(move || survive(0x5eed_0057 + i * 0x9e37_79b9, 250))).collect();
    let (shapes, held) = parts.into_iter().map(|p| p.join().unwrap()).fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
    println!("2000 scenes with {shapes} shapes, {held} of which hold others");
    assert!(shapes > 5000 && held > 1000);
}

// ---- Comments ----

const NOTED: &str = r##"# The arm of the hero
# Drawn by Ada
strobe: 1
name: Arm # not the leg
size: [1280, 720]
fps: 24
length: 24
# Paper
background: "#ffffff" # white
audio:
  # Loud
  - {src: audio/bounce.wav, at: 13} # the bounce
layers: # back to front
  # Everything is on one layer
  - id: layer-1 # the only one
    name: Arm
    keys:
      # The start
      - at: 1 # rest
        # Slow at both ends
        tween: smooth
        shapes:
          # Lies on the floor
          - {id: shadow, kind: ellipse, x: 380, y: 400, w: 160, h: 20, fill: "#00000033"} # soft
          # It turns
          - id: arm # at the shoulder
            kind: group
            x: 400
            y: 200
            w: 120
            h: 60
            # Up
            rot: -30
            pivot: [0, 0.5] # the shoulder
            inside: # two
              # Blue
              - {id: sleeve, kind: rect, x: 0, y: 10, w: 80, h: 40, fill: "#3b82f6"}
              - {id: hand, kind: ellipse, x: 70, y: 5, w: 50, h: 50, fill: "#fca5a5"} # five fingers
      # The end
      - at: 9 # gone
        shapes: [] # nothing
# That is all
"##;

/// The text without the lines that have one of these in them.
fn without(text: &str, words: &[&str]) -> String { text.lines().filter(|l| !words.iter().any(|w| l.contains(w))).map(|l| format!("{l}\n")).collect() }

#[test]
fn comments_stay_where_they_belong() {
    assert_eq!(again(NOTED), NOTED);
    // However somebody had written it.
    let loose = "\n# Top\n\n---\nname: L # its name\n# one\nstrobe: 1\nsize: [\n  9, # wide\n  9 ]\nfps: 24\nlength: 9\nmenu: false # no menu\ncaptions:\n- {at: 5, text: \"b # no\"} # second\n- {at: 1, text: a} # first\n\nlayers:\n- name: Back\n  hidden: false # seen\n  id: l\n  keys:\n    - shapes:\n        - id: a # A\n          kind: rect\n          # left\n          x: 0\n          y: 0\n          w: 9\n          h: 9\n          opacity: 1 # all of it\n        - {\n            id: b, # B\n            kind: rect, x: 0, y: 0, w: 9, h: 9\n            # last\n          } # closed\n      at: 1\n    # behind the keys\n# end";
    let tidy = "# Top\n# one\nstrobe: 1\nname: L # its name\nsize: [9, 9] # wide\nfps: 24\nlength: 9\ncaptions:\n  - {at: 1, text: a} # first\n  # no menu\n  - {at: 5, text: \"b # no\"} # second\nlayers:\n  # seen\n  - id: l\n    name: Back\n    keys:\n      - at: 1\n        shapes:\n          # left\n          - {id: a, kind: rect, x: 0, y: 0, w: 9, h: 9} # A # all of it\n          # last\n          - {id: b, kind: rect, x: 0, y: 0, w: 9, h: 9} # B # closed\n# behind the keys\n# end\n";
    let tidy = tidy.replace("captions:\n  - {at: 1, text: a} # first\n  # no menu\n", "# no menu\ncaptions:\n  - {at: 1, text: a} # first\n");
    assert_eq!(again(loose), tidy);
    assert_eq!(again(&tidy), tidy);
}

#[test]
fn comments_follow_what_the_window_does() {
    let (_dir, p) = project("notes", &[(ARM, NOTED)]);
    let mut e = Editor::open(p.clone(), ARM, Default::default()).unwrap();
    let text = |e: &mut Editor| { run(e, r#"{"do":"overwrite"}"#); p.read(ARM).unwrap().0 };
    assert_eq!(text(&mut e), NOTED);
    // Another place, and in front of the arm.
    for c in [r#"{"do":"select","ids":["shadow"]}"#, r#"{"do":"place","x":1}"#] { run(&mut e, c); }
    let moved = NOTED.replace("x: 380", "x: 1");
    assert_eq!(text(&mut e), moved);
    run(&mut e, r#"{"do":"order","front":true}"#);
    let line = moved.lines().find(|l| l.contains("shadow")).unwrap();
    let front = without(&moved, &["shadow", "Lies on"]).replace("      # The end\n", &format!("          # Lies on the floor\n{line}\n      # The end\n"));
    assert_eq!(text(&mut e), front);
    run(&mut e, r#"{"do":"undo"}"#);
    // Deleted, with its comments. A new one of the same name does not get them.
    run(&mut e, r#"{"do":"delete"}"#);
    assert_eq!(text(&mut e), without(&moved, &["shadow", "Lies on"]));
    run(&mut e, r#"{"do":"add_shape","shape":{"id":"shadow","kind":"rect","x":0,"y":0,"w":1,"h":1}}"#);
    assert!(!text(&mut e).contains("soft"));
    for _ in 0..2 { run(&mut e, r#"{"do":"undo"}"#); }
    assert_eq!(text(&mut e), moved);
    run(&mut e, r#"{"do":"redo"}"#);
    assert!(!text(&mut e).contains("Lies on"));
    for _ in 0..2 { run(&mut e, r#"{"do":"undo"}"#); }
    assert_eq!(text(&mut e), NOTED);
    // A key further back, then taken away.
    run(&mut e, r#"{"do":"add_frames","count":3}"#);
    assert_eq!(text(&mut e), NOTED.replace("at: 9", "at: 12"));
    for c in [r#"{"do":"set_frame","frame":12}"#, r#"{"do":"remove_key"}"#] { run(&mut e, c); }
    assert_eq!(text(&mut e), without(NOTED, &["The end", "at: 9", "nothing"]));
    for _ in 0..2 { run(&mut e, r#"{"do":"undo"}"#); }
    assert_eq!(text(&mut e), NOTED);
    // A key more in between, and a layer more.
    for c in [r#"{"do":"set_frame","frame":5}"#, r#"{"do":"add_key","empty":true}"#, r#"{"do":"add_layer"}"#, r#"{"do":"remove_layer","layer":"layer-1"}"#] { run(&mut e, c); }
    let left = text(&mut e);
    assert!(left.contains("# Paper\n") && left.contains("layers: # back to front\n") && left.ends_with("# That is all\n") && !left.contains("Everything") && !left.contains("Blue"), "{left}");
    for _ in 0..2 { run(&mut e, r#"{"do":"undo"}"#); }
    assert_eq!(text(&mut e), NOTED.replace("      # The end\n", "      - at: 5\n        tween: smooth\n        shapes: []\n      # The end\n"));
}

#[test]
fn a_drag_and_others_keep_the_comments() {
    let (_dir, p) = project("others", &[(ARM, NOTED)]);
    let mut e = Editor::open(p.clone(), ARM, Default::default()).unwrap();
    // 1280 by 720 in a view of the same size and its margins: a point is a unit.
    let at = |phase: &str, x: u32| format!(r#"{{"do":"pointer","phase":"{phase}","x":{x},"y":438,"w":1336,"h":776}}"#);
    for c in [at("down", 488), at("move", 500), at("move", 508), at("up", 508), r#"{"do":"save"}"#.into()] { run(&mut e, &c); }
    let moved = NOTED.replace("x: 380", "x: 400");
    assert_eq!(p.read(ARM).unwrap().0, moved);
    for c in [r#"{"do":"delete"}"#, r#"{"do":"save"}"#] { run(&mut e, c); }
    // Somebody writes only a comment. It is no step, and undo leaves it and brings back the ones of the shape.
    let gone = p.read(ARM).unwrap().0;
    p.write(ARM, &gone.replace("# Paper", "# Paper from an agent"), None).unwrap();
    assert_eq!((e.refresh(), e.dirty()), (Ok(true), false));
    for c in [r#"{"do":"undo"}"#, r#"{"do":"save"}"#] { run(&mut e, c); }
    assert_eq!(p.read(ARM).unwrap().0, moved.replace("# Paper", "# Paper from an agent"));
}

#[test]
fn a_clip_with_a_new_name_leaves_the_comments() {
    let user = NOTED.replace("id: hand, kind: ellipse,", "id: hand, kind: clip,").replace(", fill: \"#fca5a5\"", ", src: library/Hand.clip.yaml");
    let clip = NOTED.replace("name: Arm # not the leg", "name: Hand # five fingers");
    let old = Scene::new("Old").to_text();
    let (_dir, p) = project("rename", &[("library/Hand.clip.yaml", &clip), ("library/Old.clip.json", &old), (ARM, &user)]);
    rename_clip(&p, "library/Hand.clip.yaml", "library/hero/Fist.clip.yaml").unwrap();
    assert_eq!(p.read(ARM).unwrap().0, user.replace("library/Hand.", "library/hero/Fist."));
    assert_eq!(p.read("library/hero/Fist.clip.yaml").unwrap().0, clip.replace("name: Hand", "name: Fist"));
    // A file keeps its form, and the other form of a name is the same name.
    for (from, to, says) in [("library/Old.clip.json", "library/New.clip.yaml", "keeps its ending"), ("library/hero/Fist.clip.yaml", "library/Fist.clip.json", "keeps its ending"), ("library/Old.clip.json", "library/hero/fist.clip.json", "is there already")] {
        let e = rename_clip(&p, from, to).unwrap_err();
        assert!(e.contains(says), "{e}");
    }
    rename_clip(&p, "library/Old.clip.json", "library/New.clip.json").unwrap();
    assert_eq!(p.read("library/New.clip.json").unwrap().0, old.replace("Old", "New"));
}

#[test]
fn a_large_scene_is_written_quickly() {
    let mut scene = read("a.scene.yaml", FORM).unwrap();
    let key = scene.layers[0].keys[0].clone();
    let mut fill = |keys: usize| { scene.layers[0].keys = (1..=keys as u32).map(|at| Key { at, ..key.clone() }).collect(); write("a.yaml", &scene, &Notes::default()) };
    let text = { let some = fill(100).len(); fill(100 * 600_000 / some) };
    let noted: String = text.lines().map(|l| format!("{l} # a comment\n")).collect();
    let best = |f: &dyn Fn()| (0..5).map(|_| { let t = Instant::now(); f(); t.elapsed() }).min().unwrap();
    let notes = Notes::of(&noted);
    println!("{} KB of YAML with {} lines, and {} KB as JSON. Written in {:?}, as JSON in {:?}, with a comment on each line in {:?}. Those are read in {:?}", text.len() / 1000, text.lines().count(), scene.to_text().len() / 1000,
        best(&|| { write("a.yaml", &scene, &Notes::default()); }), best(&|| { scene.to_text(); }), best(&|| { write("a.yaml", &scene, &notes); }), best(&|| { Notes::of(&noted); }));
    assert_eq!(write("a.yaml", &scene, &notes), noted);
    if !cfg!(debug_assertions) { assert!(best(&|| { write("a.yaml", &scene, &Notes::default()); }) < Duration::from_millis(100)); }
}
