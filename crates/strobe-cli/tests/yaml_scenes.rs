//! Projects with YAML scenes and clips, alone and beside JSON ones, through the real command.
use serde_json::{Value, json};
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

const HILL: &str = r##"# Written by hand
strobe: 1
name: Hill
size: [200, 100]
fps: 60
length: 1
background: "#ffffff"
layers:
  - id: l
    name: Back
    keys:
      - at: 1
        shapes:
          - { id: sky, kind: rect, x: 0, y: 0, w: 200, h: 40, fill: "#3b82f6" }
          - { id: ball, kind: clip, name: ball, src: library/Ball.END, x: 20, y: 30, w: 50, h: 50 }
"##;
const BALL: &str = r##"strobe: 1
name: Ball
size: [100, 100]
fps: 60
length: 1
layers:
  - id: l
    name: Ball
    keys:
      - at: 1
        shapes:
          - { id: red, kind: ellipse, x: 0, y: 0, w: 100, h: 100, fill: "#ef4444" }
"##;
const CODE: &str = "import { Scene } from \"strobe\";\nexport default class A extends Scene {\n  many = 0;\n  start() { this.add(\"Ball\", { x: 150, y: 50, name: \"second\" }); }\n  update() { this.many = this.all(\"Ball\").length; }\n}\n";

fn json_of(yaml: &str) -> String { strobe_core::yaml::read(yaml).unwrap().to_string() }

struct Temp(PathBuf);
impl Drop for Temp { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
impl Temp {
    /// Scenes a and b and a clip, each as YAML or JSON.
    fn new(name: &str, [a, b, ball]: [&str; 3]) -> Temp {
        let t = Temp(std::env::temp_dir().join(format!("strobe-yaml-{name}-{}", std::process::id())));
        let scene = HILL.replace("END", &format!("clip.{ball}"));
        t.put("strobe.json", "{\"strobe\": 1}");
        for (path, text, end) in [("scenes/a.scene", &scene, a), ("scenes/b.scene", &scene, b), ("library/Ball.clip", &BALL.to_owned(), ball)] { t.put(&format!("{path}.{end}"), &if end == "yaml" { text.clone() } else { json_of(text) }); }
        t.put("scenes/a.ts", CODE);
        t.put("library/Ball.ts", "import { Clip } from \"strobe\";\nexport default class Ball extends Clip { mine = 7; }\n");
        t
    }
    fn put(&self, path: &str, text: &str) { let p = self.0.join(path); fs::create_dir_all(p.parent().unwrap()).unwrap(); fs::write(p, text).unwrap(); }
    fn at(&self) -> &str { self.0.to_str().unwrap() }
    fn play(&self, steps: Value) -> Value {
        let mut c = Command::new(env!("CARGO_BIN_EXE_strobe")).args(["play", self.at(), "--script", "-", "--json"]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        c.stdin.take().unwrap().write_all(json!({ "scene": "a", "steps": steps }).to_string().as_bytes()).unwrap();
        serde_json::from_slice(&c.wait_with_output().unwrap().stdout).unwrap()
    }
    /// A picture of a scene, or None without a graphics card.
    fn picture(&self, scene: &str) -> Option<Vec<u8>> {
        let out = self.0.join("out.png");
        let r = strobe(&["render", self.0.join(scene).to_str().unwrap(), out.to_str().unwrap(), "--from", "1"]);
        let says = String::from_utf8(r.stderr).unwrap();
        if says.contains("graphics card") { eprintln!("skipped: no graphics card"); return None }
        assert!(r.status.success() && says.is_empty(), "{says}");
        let mut png = png::Decoder::new(std::io::BufReader::new(fs::File::open(out).unwrap())).read_info().unwrap();
        let mut px = vec![0; png.output_buffer_size().unwrap()];
        png.next_frame(&mut px).unwrap();
        Some(px)
    }
}
fn strobe(args: &[&str]) -> Output { Command::new(env!("CARGO_BIN_EXE_strobe")).args(args).output().unwrap() }

#[test]
fn yaml_and_json_go_together() {
    let mut pictures = vec![];
    for (name, ends) in [("json", ["json"; 3]), ("yaml", ["yaml"; 3]), ("clip", ["json", "json", "yaml"]), ("scene", ["yaml", "json", "json"])] {
        let t = Temp::new(name, ends);
        let r = strobe(&["check", t.at()]);
        assert_eq!((r.status.code(), String::from_utf8(r.stdout).unwrap().as_str()), (Some(0), ""), "{name}");
        // From one scene to the other and back, with a clip added by its name and its class found.
        let r = t.play(json!([{ "wait": 2 }, { "expect": "count(Ball) == 2" }, { "expect": "many == 2" }, { "expect": "second.mine == 7" }, { "goto": "b" }, { "expect": "scene == b" }, { "expect": "count(Ball) == 1" }, { "goto": "a" }, { "expect": "scene == a" }]));
        assert_eq!(r["ok"], true, "{name}: {r:#}");
        for (scene, end) in ["a", "b"].iter().zip(ends) { pictures.extend(t.picture(&format!("scenes/{scene}.scene.{end}"))); }
    }
    assert!(pictures.windows(2).all(|p| p[0] == p[1]));
    // It is the picture: sky, ball and paper.
    if let Some(px) = pictures.first() { let at = |x: usize, y: usize| px[(y * 200 + x) * 4..][..3].to_vec(); assert_eq!([at(100, 10), at(45, 55), at(150, 80)], [vec![0x3b, 0x82, 0xf6], vec![0xef, 0x44, 0x44], vec![255; 3]]); }
}

#[test]
fn of_two_the_yaml_one_counts() {
    let t = Temp::new("two", ["yaml", "yaml", "yaml"]);
    t.put("library/Ball.clip.json", &json_of(BALL).replace("\"Ball\"", "\"Old\"").replace("\"red\"", "\"old\""));
    t.put("scenes/b.scene.json", "{");
    let r = strobe(&["check", t.at()]);
    let says = String::from_utf8(r.stdout).unwrap();
    assert!(r.status.code() == Some(1) && says.contains("library/Ball.clip.json and library/Ball.clip.yaml are the same clip twice. Keep one.") && says.contains("scenes/b.scene.json and scenes/b.scene.yaml are the same scene twice. Keep one."), "{says}");
    let r = t.play(json!([{ "wait": 2 }, { "expect": "count(Ball) == 2" }, { "goto": "b" }, { "expect": "scene == b" }]));
    assert_eq!(r["ok"], true, "{r:#}");
}

#[test]
fn a_mistake_in_yaml_is_told_with_its_line() {
    let t = Temp::new("wrong", ["yaml"; 3]);
    t.put("scenes/a.scene.yaml", &HILL.replace("\"#3b82f6\"", "#3b82f6"));
    let want = "Line 14: a colour needs quotes: \"#3b82f6\".";
    assert!(String::from_utf8(strobe(&["check", t.at()]).stdout).unwrap().starts_with(&format!("scenes/a.scene.yaml: {want}\n")));
    let r = strobe(&["render", t.0.join("scenes/a.scene.yaml").to_str().unwrap(), "out.png", "--from", "1"]);
    assert!(!r.status.success() && String::from_utf8(r.stderr).unwrap().contains(want));
    let r = t.play(json!([{ "wait": 1 }]));
    assert_eq!((&r["errors"][0]["path"], &r["errors"][0]["says"]), (&json!("scenes/a.scene.yaml"), &json!(want)), "{r:#}");
}
