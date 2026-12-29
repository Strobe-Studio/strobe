//! strobe play: the real command plays small games made for it.
use serde_json::{Value, json};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};
use strobe_core::{Project, check, project::Entry, script, yaml};

const EXAMPLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/first-bounce");
const SKILL: &str = include_str!("../../strobe-core/template/.agents/skills/game-code/SKILL.md");

/// A project in a folder that goes away again.
struct Temp(PathBuf);
impl Drop for Temp { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
impl Temp {
    fn new(files: &[(&str, &str)]) -> Temp {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let t = Temp(std::env::temp_dir().join(format!("strobe-play-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed))));
        t.put("strobe.yaml", "strobe: 1\nname: Test\n");
        for (path, text) in files { t.put(path, text); }
        t
    }
    fn put(&self, path: &str, text: &str) { let p = self.0.join(path); fs::create_dir_all(p.parent().unwrap()).unwrap(); fs::write(p, text).unwrap(); }
    fn at(&self) -> &str { self.0.to_str().unwrap() }
    fn found(&self) -> Vec<String> { check(&Project::open(self.at()).unwrap()).iter().map(|f| f.to_string()).collect() }
    /// Plays these steps in the scene "main", from the pipe. Gives the exit code and the answer.
    fn play(&self, steps: Value) -> (i32, Value) { self.script(&yaml::text(&json!({ "scene": "main", "steps": steps }))) }
    fn script(&self, script: &str) -> (i32, Value) {
        let mut c = Command::new(env!("CARGO_BIN_EXE_strobe")).args(["play", self.at(), "--script", "-", "--json"]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        c.stdin.take().unwrap().write_all(script.as_bytes()).unwrap();
        let out = c.wait_with_output().unwrap();
        (out.status.code().unwrap(), serde_json::from_slice(&out.stdout).unwrap())
    }
    /// Plays steps that go well.
    fn well(&self, steps: Value) -> Value { let (code, r) = self.play(steps); assert!(code == 0 && r["ok"] == true, "{r:#}"); r }
    /// What the first failure says.
    fn fails(&self, steps: Value) -> String { let (code, r) = self.play(steps); assert_eq!((code, &r["ok"]), (1, &json!(false)), "{r:#}"); r["failed"][0]["says"].as_str().unwrap_or_else(|| panic!("{r:#}")).to_owned() }
}
fn strobe(args: &[&str]) -> Output { Command::new(env!("CARGO_BIN_EXE_strobe")).args(args).output().unwrap() }
fn text(bytes: &[u8]) -> String { String::from_utf8(bytes.to_vec()).unwrap() }

/// A scene or clip of one frame.
fn film(size: [u32; 2], more: &str, shapes: &[String]) -> String {
    format!("{{\"strobe\":1,\"name\":\"T\",\"size\":{size:?},\"fps\":60,\"length\":1,{more}\"layers\":[{{\"id\":\"l\",\"name\":\"l\",\"keys\":[{{\"at\":1,\"shapes\":[{}]}}]}}]}}", shapes.join(","))
}
fn square(color: &str) -> String { film([100, 100], "", &[format!(r##"{{"id":"s","kind":"rect","x":0,"y":0,"w":100,"h":100,"fill":"{color}"}}"##)]) }
/// An instance of 100 by 100, called as its clip but small.
fn on(clip: &str, x: i32, y: i32, more: &str) -> String { let id = clip.to_lowercase(); format!(r#"{{"id":"{id}","kind":"clip","src":"library/{clip}.clip.json","name":"{id}","x":{x},"y":{y},"w":100,"h":100{more}}}"#) }
fn class(name: &str, base: &str, body: &str) -> String { format!("import {{ {base}, keys, pointer, game }} from \"strobe\";\nexport default class {name} extends {base} {{\n{body}\n}}\n") }

/// A hero who walks with the arrows, and a scene that tells what it hears.
fn hero() -> Temp {
    Temp::new(&[
        ("scenes/main.scene.json", &film([800, 600], "", &[on("Hero", 0, 0, "")])),
        ("scenes/other.scene.json", &film([800, 600], "", &[])),
        ("library/Hero.clip.json", &square("#ff0000")),
        ("library/Hero.ts", &class("Hero", "Clip", "  lives = 3; bag = { gold: 5 }; list = [1]; label = \"Well done, Ada\"; target = null; pressed = 0;\n  update() { if (keys.down(\"right\")) this.x += 5; }\n  onPress() { this.pressed++; }\n  die() {}")),
        ("scenes/main.ts", &class("Main", "Scene", "  most = 3; given = 0; heard = \"\"; down = 0; way = \"\";\n  start(data) { this.given = data?.lives ?? 0; }\n  update() {\n    this.heard += keys.typed;\n    for (const k of [\"space\", \"a\", \"right\"]) { if (keys.hit(k)) this.heard += `[${k}`; if (keys.up(k)) this.heard += `]`; }\n    if (keys.down(\"space\")) this.down++;\n    if (pointer.down) this.way += `${pointer.x} `;\n  }")),
    ])
}

#[test]
fn sounds_are_written_down() {
    let t = hero();
    fs::create_dir_all(t.0.join("audio")).unwrap();
    fs::copy(Path::new(EXAMPLE).join("audio/bounce.wav"), t.0.join("audio/bounce.wav")).unwrap();
    t.put("scenes/main.ts", "import { Scene, game } from \"strobe\";\nexport default class Main extends Scene {\n  update() {\n    if (game.steps === 2) this.sound(\"bounce\", { volume: 0.5, pan: 0.25 });\n    if (game.steps === 3) this.hum = this.sound(\"bounce\", { loop: true });\n    if (game.steps === 6) this.hum.stop();\n  }\n}\n");
    let r = t.well(json!([{ "wait": 10 }]));
    assert_eq!(r["sounds"], json!([
        { "step": 2, "path": "audio/bounce.wav", "volume": 0.5, "pan": 0.25, "speed": 1.0, "loop": false, "music": false },
        { "step": 3, "path": "audio/bounce.wav", "volume": 1.0, "pan": 0.0, "speed": 1.0, "loop": true, "music": false, "ended": 6 },
    ]));
}

#[test]
fn the_ball_of_the_example_is_on_the_ground() {
    let r = strobe(&["play", EXAMPLE, "--script", "tests/bounce.play.yaml"]);
    assert!(r.status.success(), "{}{}", text(&r.stdout), text(&r.stderr));
    // The same in a picture: the ball is flat and touches the ground, and is not where it began.
    let t = Temp::new(&[]);
    let out = t.0.join("ground.png");
    let r = strobe(&["play", EXAMPLE, "--scene", "first-bounce", "--steps", "33", "--picture", out.to_str().unwrap()]);
    assert!(r.status.success(), "{}{}", text(&r.stdout), text(&r.stderr));
    let (size, pixels) = picture(&out);
    let at = |x: usize, y: usize| &pixels[(y * size[0] as usize + x) * 4..][..3];
    assert_eq!((size, at(560, 555), at(560, 200)), ([1280, 720], &[0xef, 0x44, 0x44][..], &[0xfd, 0xe7, 0xc3][..]));
}

fn picture(path: &Path) -> ([u32; 2], Vec<u8>) {
    let mut r = png::Decoder::new(std::io::BufReader::new(fs::File::open(path).unwrap())).read_info().unwrap();
    let mut pixels = vec![0; r.output_buffer_size().unwrap()];
    let info = r.next_frame(&mut pixels).unwrap();
    ([info.width, info.height], pixels)
}

#[test]
fn every_kind_of_step() {
    let t = hero();
    let r = t.well(json!([
        { "wait": 1 }, { "expect": "hero.x == 50" }, { "expect": "step == 1" },
        { "hold": ["right"], "for": 60 }, { "expect": "hero.x == 350" }, { "expect": "time == 1.0166" },
        // Held on without a gap, and let go in the next step.
        { "hold": ["right"], "for": 2 }, { "expect": "heard == '[right'" }, { "wait": 1 }, { "expect": "heard == '[right]'" }, { "expect": "hero.x == 360" },
        { "tap": "space" }, { "tap": "space" }, { "expect": "down == 4" }, { "expect": "heard == '[right][space][space]'" },
        { "hold": ["space"], "for": 1 }, { "tap": "space" }, { "expect": "heard == '[right][space][space][space][space]'" },
        { "press": "hero" }, { "expect": "hero.pressed == 1" }, { "press": [360, 50] }, { "expect": "hero.pressed == 2" }, { "press": [10, 10] }, { "expect": "hero.pressed == 2" },
        { "until": "step == 100" }, { "say": "step" }, { "say": "hero.label" }, { "say": "hero.target" },
    ]));
    assert_eq!(r["said"], json!([{ "step": 26, "line": 31, "what": "step", "value": 100 }, { "step": 27, "line": 32, "what": "hero.label", "value": "Well done, Ada" }, { "step": 28, "line": 33, "what": "hero.target", "value": null }]));
    assert_eq!((&r["steps"], &r["seconds"]), (&json!(100), &json!(100.0 / 60.0)));
    t.well(json!([{ "type": "Aa b" }, { "wait": 1 }, { "expect": "heard == 'A[a]a[a] [space]b'" }]));
    t.well(json!([{ "drag": [[100, 300], [400, 300]], "for": 3 }, { "expect": "way == '100 200 300 400 '" }]));
    t.well(json!([{ "goto": "other" }, { "expect": "scene == other" }, { "expect": "count(Hero) == 0" }]));
    let (code, _) = t.script("scene: main\ndata: {lives: 7}\nsteps:\n  - wait: 1\n  - expect: given == 7\n");
    assert_eq!(code, 0);
}

#[test]
fn comparisons_look_names_up() {
    let t = hero();
    t.well(json!(["hero.lives == 3", "3 <= hero.lives", "hero.bag.gold > 4", "hero.list.length == 1", "hero.lives == scene.most", "hero.label == 'Well done, Ada'", "hero.visible == true", "hero.target == null", "hero.target != 3", "count(Hero) == 1", "scene != other", "hero.x > -3"].map(|e| json!({ "expect": e }))));
    for (expect, says) in [
        ("hero.x > 400", "it is 50"), ("400 < hero.x", "hero.x is 50"), ("hero.x > hero.lives.x", "hero.lives is 3, so it has no x."), ("hero.lives > scene.most", "it is 3, and scene.most is 3"), ("1 == 2", "it is never true"),
        ("hero.lifes == 3", "Hero has no lifes. Did you mean lives?"), ("heroo.x == 3", "The scene has no heroo. Did you mean hero?"), ("hero.die == 3", "hero.die is a method and has no value."), ("hero == 3", "hero is a clip. Ask for something of it, such as hero.x."), ("hero.bag == 3", "hero.bag is an object. Ask for something in it."),
        ("hero.bag.glod == 5", "hero.bag has no glod. Did you mean gold?"), ("hero.label == 3", "it cannot be compared: the text \"Well done, Ada\" and the number 3"), ("hero.label > 3", "only numbers are smaller or larger, not the text \"Well done, Ada\" and the number 3"),
        // Nothing of it is ever run.
        ("hero.die() == 3", "Hero has no die()."),
    ] { assert_eq!(t.fails(json!([{ "wait": 1 }, { "expect": expect }])), format!("expect {expect}   {says}")); }
    // A failed "expect" does not end the play, and another failure does.
    let (_, r) = t.play(json!([{ "expect": "1 == 2" }, { "until": "hero.x > 60", "most": 5 }, { "wait": 50 }]));
    assert_eq!(r["failed"], json!([{ "step": 1, "line": 3, "says": "expect 1 == 2   it is never true" }, { "step": 2, "line": 4, "says": "until hero.x > 60   not true after 5 steps: it is 50" }]));
    assert_eq!(r["steps"], 5);
    assert_eq!(t.fails(json!([{ "until": "dialog.x > 60" }])), "until dialog.x > 60   not true after 600 steps: The scene has no dialog.");
}

#[test]
fn a_press_that_cannot_be_says_why() {
    let presses = |name: &str| (format!("library/{name}.clip.json"), square("#00ff00"));
    let clips = ["Free", "Under", "Half", "Panel", "Off", "Hidden", "Clear", "Plain", "Away"].map(presses);
    let shapes = [on("Free", 0, 0, ""), on("Under", 200, 0, ""), on("Half", 330, 0, ""), on("Panel", 200, 0, "").replace("\"w\":100", "\"w\":200"), on("Off", 0, 200, ",\"off\":true"), on("Hidden", 200, 200, ""), on("Clear", 400, 200, ",\"opacity\":0"), on("Plain", 600, 200, ""), on("Away", 900, 200, ""), on("Box", 0, 400, "")];
    let main = class("Main", "Scene", "  got = \"\"; seen = 0;\n  start() {\n    for (const n of [\"free\", \"under\", \"half\", \"panel\", \"off\", \"hidden\", \"clear\", \"away\"]) this[n].on(\"press\", () => { this.got += n + \" \"; });\n    this.box.okButton.on(\"press\", () => { this.got += \"ok \"; });\n    this.hidden.visible = false;\n  }\n  update() { if (keys.hit(\"a\")) this.free.remove(); if (keys.hit(\"p\")) game.pause(); if (pointer.hit) this.seen = pointer.x; }").replace("\"off\"", "\"off\" as any");
    let ok = on("Free", 0, 0, "").replace("\"name\":\"free\"", "\"name\":\"okButton\"");
    let mut files: Vec<(&str, String)> = clips.iter().map(|(p, t)| (p.as_str(), t.clone())).collect();
    files.extend([("scenes/main.scene.json", film([800, 600], "", &shapes)), ("scenes/main.ts", main.replace("this[n]", "(this.all().find((c: any) => c.name === n) as any)")), ("library/Box.clip.json", film([100, 100], "", &[ok]))]);
    let t = Temp::new(&files.iter().map(|(p, s)| (*p, s.as_str())).collect::<Vec<_>>());
    // The middle of the half one is covered, but not all of it.
    t.well(json!([{ "wait": 2 }, { "press": "free" }, { "press": "half" }, { "press": "box.okButton" }, { "press": "panel" }, { "expect": "got == 'free half ok panel '" }, { "press": "plain" }, { "expect": "seen == 650" }]));
    for (name, says) in [
        ("under", "panel is in front of it."), ("off", "it is off."), ("hidden", "it is hidden."), ("clear", "it is hidden."), ("away", "it is outside the picture."),
        ("fre", "there is no fre in main now. Did you mean free?"), ("box.ok", "there is no ok in box now."),
    ] { assert_eq!(t.fails(json!([{ "wait": 2 }, { "press": name }])), format!("press {name}   {name} was not pressed: {says}")); }
    assert_eq!(t.fails(json!([{ "wait": 2 }, { "tap": "a" }, { "press": "free" }])), "press free   free was not pressed: there is no free in main now.");
    assert_eq!(t.fails(json!([{ "wait": 2 }, { "tap": "a" }, { "expect": "free.x == 1" }])), "expect free.x == 1   There is no free on the stage now.");
    assert_eq!(t.fails(json!([{ "wait": 2 }, { "tap": "p" }, { "press": "free" }])), "press free   free was not pressed: the game is paused, and no menu is open.");
}

#[test]
fn a_failure_has_the_line_of_its_step() {
    let t = hero();
    t.put("tests/first.play.yaml", "scene: main\nsteps:\n  - wait: 1\n  - expect: hero.x > 400\n\n  -\n    expect:\n      hero.x > 500\n  - wait: 1\n  - press: nobody\n");
    let r = strobe(&["play", t.at(), "--script", t.0.join("tests/first.play.yaml").to_str().unwrap()]);
    let out = text(&r.stdout);
    assert_eq!(r.status.code(), Some(1));
    let (first, rest) = out.split_once('\n').unwrap();
    assert!(first.starts_with("main, 2 steps, 0.0 seconds of play in "), "{first}");
    assert_eq!(rest, "  tests/first.play.yaml:4  step 2  expect hero.x > 400   it is 50\n  tests/first.play.yaml:6  step 3  expect hero.x > 500   it is 50\n  tests/first.play.yaml:10  step 5  press nobody   nobody was not pressed: there is no nobody in main now.\n");
}

#[test]
fn a_script_with_mistakes_does_not_start_and_the_check_says_the_same() {
    let t = hero();
    t.put("tests/sub/bad.play.yaml", "scene: main\nsteps:\n  - wait: 1\n  - pres: hero\n  - goto: othr\n");
    let says = ["tests/sub/bad.play.yaml:4", "Step 2 has \"pres\". Did you mean press?", "tests/sub/bad.play.yaml:5", "Step 3 has goto. There is no scene othr in scenes/. Did you mean other?"];
    let r = strobe(&["play", t.at(), "--script", "tests/sub/bad.play.yaml"]);
    assert_eq!((r.status.code(), text(&r.stderr)), (Some(2), format!("{}  {}\n{}  {}\n", says[0], says[1], says[2], says[3])));
    assert_eq!(t.found(), [format!("{}: {}", says[0], says[1]), format!("{}: {}", says[2], says[3])]);
    fs::rename(t.0.join("tests/sub/bad.play.yaml"), t.0.join("logic.play.yaml")).unwrap();
    assert_eq!(t.found(), ["logic.play.yaml: play scripts belong in tests/"]);
    // Neither do these.
    for args in [&[][..], &["--scene", "man"], &["--script", "nowhere.json"], &["--scene", "main", "--hold", "rigt"], &["--scene", "main", "--fast"], &["--all", "--steps", "3"], &["--scene", "main", "--steps", "0"]] {
        let r = strobe(&[&["play", t.at()], args].concat());
        assert!(r.status.code() == Some(2) && !r.stderr.is_empty() && r.stdout.is_empty(), "{args:?} {}", text(&r.stderr));
    }
    // Code that cannot be loaded.
    t.put("library/Hero.ts", "import { Clip } from \"strobe\";\nexport default class Hero extends Clip {\n  a = ;\n}\n");
    let (code, r) = t.play(json!([{ "wait": 1 }]));
    assert_eq!((code, &r["ok"], &r["errors"][0]["path"], &r["errors"][0]["line"]), (2, &json!(false), &json!("library/Hero.ts"), &json!(3)));
}

#[test]
fn an_error_in_the_code_ends_the_play() {
    let t = hero();
    t.put("library/Hero.ts", &class("Hero", "Clip", "  update() {\n    if (game.steps === 1) console.log(\"here\");\n    if (game.steps === 5) this.speeed.x = 1;\n  }"));
    let (code, r) = t.play(json!([{ "wait": 100 }]));
    assert_eq!((code, &r["steps"], &r["failed"]), (1, &json!(5), &json!([])));
    let e = &r["errors"][0];
    assert!(e["path"] == "library/Hero.ts" && e["line"] == 5 && e["column"].as_u64() > Some(1) && e["says"].as_str().unwrap().contains("undefined"), "{e}");
    let r = strobe(&["play", t.at(), "--scene", "main", "--steps", "9"]);
    let out = text(&r.stdout);
    assert!(r.status.code() == Some(1) && out.contains("\n  library/Hero.ts:5:") && out.ends_with("Console:\n  step 1  library/Hero.ts:4  here\n"), "{out}");
    // Another scene that is not there, asked for in the last step.
    t.put("library/Hero.ts", &class("Hero", "Clip", "  update() { this.scene.goto(\"nowhere\"); }"));
    let (code, r) = t.play(json!([{ "wait": 1 }]));
    assert!(code == 1 && r["errors"][0]["says"].as_str().unwrap().contains("nowhere"), "{r}");
}

#[test]
fn a_loop_without_end_is_stopped() {
    let t = hero();
    t.put("library/Hero.ts", &class("Hero", "Clip", "  update() {\n    while (true) {}\n  }"));
    let began = Instant::now();
    let (code, r) = t.play(json!([{ "wait": 100 }]));
    let e = &r["errors"][0];
    assert!(code == 1 && r["steps"] == 1 && e["path"] == "library/Hero.ts" && matches!(e["line"].as_u64(), Some(3 | 4)) && e["says"].as_str().unwrap().contains("longer than 2 seconds"), "{r}");
    assert!((Duration::from_secs(2)..Duration::from_secs(8)).contains(&began.elapsed()));
    // So is a play that takes too long.
    let t = hero();
    let r = strobe(&["play", t.at(), "--scene", "main", "--steps", "4000000000", "--seconds", "0.2", "--json"]);
    let r: Value = serde_json::from_slice(&r.stdout).unwrap();
    assert_eq!(r["failed"][0]["says"], "The play was stopped after 0.2 seconds of real time.");
}

#[test]
fn the_same_script_gives_the_same_report() {
    let t = hero();
    t.put("scenes/main.ts", &class("Main", "Scene", "  update() {\n    if (game.steps % 7 === 0) this.add(\"Hero\", { x: Math.sin(game.steps) * 300, y: 200 }).to({ x: 700, turn: 90 }, 1.3, { ease: \"in-out-bounce\" });\n    if (game.steps % 50 === 0) console.log(this.all(\"Hero\").map((h) => h.x));\n  }"));
    let script = "scene: main\nsteps:\n  - hold: [right]\n    for: 90\n  - press: hero\n  - wait: 60\n  - say: hero.x\n  - expect: hero.x > 9999\n  - say: count(Hero)\n";
    let first = t.script(script);
    assert!(first.0 == 1 && first.1["console"].as_array().unwrap().len() == 3, "{}", first.1);
    for _ in 0..4 { assert_eq!(t.script(script), first); }
    std::thread::scope(|s| {
        let all: Vec<_> = (0..8).map(|_| s.spawn(|| (0..2).map(|_| t.script(script)).collect::<Vec<_>>())).collect();
        for one in all { for r in one.join().unwrap() { assert_eq!(r, first); } }
    });
}

#[test]
fn a_seed_is_a_game_and_tables_are_read() {
    let t = hero();
    t.put("data/guns.csv", "name,price\nrifle,12\npistol,=B2/2\n");
    t.put("scenes/main.ts", "import { Scene, random, table } from \"strobe\";\nexport default class Main extends Scene {\n  luck = random(); seed = random.seed; price = 0;\n  start() { this.price = table(\"guns\").get(\"rifle\").price; }\n}\n");
    let steps = json!([{ "wait": 1 }, { "say": "luck" }, { "say": "seed" }, { "say": "price" }]);
    let said = |r: &Value| [0, 1, 2].map(|i| r["said"][i]["value"].as_f64().unwrap());
    let one = t.well(steps.clone());
    assert_eq!((said(&one), one["console"][0]["says"].as_str()), ([0.15070555242709816, 1.0, 12.0], Some("data/guns.csv B3 has a formula. Those are not worked out yet.")));
    let seven = yaml::text(&json!({ "scene": "main", "seed": 7, "steps": steps }));
    let (code, r) = t.script(&seven);
    assert!(code == 0 && said(&r)[0] != said(&one)[0] && said(&r)[1] == 7.0, "{r:#}");
    // What the command says wins, also for all scripts.
    t.put("tests/a.play.yaml", &seven);
    for how in [&["--script", "tests/a.play.yaml"][..], &["--all"], &["--scene", "main"]] {
        let r = strobe(&[&["play", t.at(), "--seed", "9", "--json"], how].concat());
        let r: Value = serde_json::from_slice(&r.stdout).unwrap();
        if how[0] == "--scene" { assert_eq!(r["ok"], true, "{r:#}"); continue }
        assert_eq!(said(if how[0] == "--all" { &r["scripts"][0] } else { &r })[1], 9.0, "{r:#}");
    }
    let (code, r) = t.script(&seven.replace("seed: 7", "seed: 4294967295"));
    assert!(code == 0 && said(&r)[1] == 4294967295.0, "{r:#}");
    let r = strobe(&["play", t.at(), "--all", "--seed", "-1"]);
    assert_eq!((r.status.code(), text(&r.stderr).trim_end()), (Some(2), "--seed needs a whole number from 0 to 4294967295."));
    // A wrong name is told with its place.
    t.put("scenes/main.ts", "import { Scene, table } from \"strobe\";\nexport default class Main extends Scene {\n  start() { table(\"gun\"); }\n}\n");
    let (code, r) = t.play(json!([{ "wait": 1 }]));
    assert_eq!((code, &r["errors"][0]), (1, &json!({ "path": "scenes/main.ts", "line": 3, "column": 13, "says": "There is no table gun in data/. Did you mean guns?" })), "{r:#}");
}

#[test]
fn all_scripts_at_once() {
    let t = hero();
    let none = strobe(&["play", t.at(), "--all"]);
    assert!(none.status.success() && text(&none.stdout).starts_with("There are no play scripts"));
    for i in 0..12 { t.put(&format!("tests/many/{i:02}.play.yaml"), "scene: main\nsteps:\n  - hold: [right]\n    for: 30\n  - expect: hero.x == 200\n"); }
    let r = strobe(&["play", t.at(), "--all"]);
    let out = text(&r.stdout);
    assert!(r.status.success() && out.starts_with("tests/many/00.play.yaml  ok, 30 steps\ntests/many/01.play.yaml  ok") && out.contains("\n12 of 12 went well, in "), "{out}");
    t.put("tests/a.play.yaml", "scene: main\nsteps:\n  - expect: 1 == 2\n  - expect: 1 == 3\n");
    let r = strobe(&["play", t.at(), "--all"]);
    let out = text(&r.stdout);
    assert!(r.status.code() == Some(1) && out.starts_with("tests/a.play.yaml:3  step 1  expect 1 == 2   it is never true   and 1 more\n") && out.contains("\n12 of 13 went well"), "{out}");
    let r = strobe(&["play", t.at(), "--all", "--json"]);
    let r: Value = serde_json::from_slice(&r.stdout).unwrap();
    assert_eq!((&r["ok"], &r["scripts"][0]["path"], &r["scripts"][0]["failed"][1]["line"], &r["scripts"][12]["ok"]), (&json!(false), &json!("tests/a.play.yaml"), &json!(4), &json!(true)));
}

#[test]
fn the_answer_as_json() {
    let t = hero();
    t.put("library/Hero.ts", &class("Hero", "Clip", "  update() {\n    if (game.steps === 2) console.warn(\"taken\", 3);\n    if (game.steps === 4) throw new Error(\"broken\");\n  }"));
    t.put("tests/a.play.yaml", "scene: main\nsteps:\n  - wait: 2\n  - expect: hero.x > 400\n  - say: hero.x\n  - wait: 9\n");
    let r = strobe(&["play", t.at(), "--script", "tests/a.play.yaml", "--json"]);
    let kept = concat!(
        r#"{"ok":false,"steps":4,"seconds":0.06666666666666667,"failed":[{"step":2,"line":4,"says":"expect hero.x > 400   it is 50"}],"#,
        r#""errors":[{"path":"library/Hero.ts","line":5,"column":37,"says":"broken"}],"#,
        r#""console":[{"step":2,"kind":"warn","path":"library/Hero.ts","line":4,"column":35,"says":"taken 3"}],"#,
        r#""said":[{"step":3,"line":5,"what":"hero.x","value":50}],"pictures":[]}"#, "\n");
    assert_eq!((r.status.code(), text(&r.stdout).as_str()), (Some(1), kept));
}

#[test]
fn pictures_show_the_game_as_it_is() {
    let t = hero();
    t.put("tests/a.play.yaml", "scene: main\nsteps:\n  - picture: one.png\n  - hold: [right]\n    for: 60\n  - picture: two.png\n");
    let r = strobe(&["play", t.at(), "--script", "tests/a.play.yaml"]);
    assert!(r.status.success(), "{}{}", text(&r.stdout), text(&r.stderr));
    // Beside the script. The hero has walked 300 to the right.
    for (name, red) in [("one", 50), ("two", 350)] {
        let (size, pixels) = picture(&t.0.join(format!("tests/{name}.png")));
        let is_red = |x: usize| pixels[(50 * size[0] as usize + x) * 4..][..3] == [255, 0, 0];
        assert_eq!((size, is_red(red), is_red(400 - red)), ([800, 600], true, false), "{name}");
    }
    if let Some(dir) = std::env::var_os("STROBE_KEEP") { for n in ["one", "two"] { fs::copy(t.0.join(format!("tests/{n}.png")), Path::new(&dir).join(format!("play-{n}.png"))).unwrap(); } }
    assert!(t.fails(json!([{ "picture": "/no/such/folder/a.png" }])).contains("There is no folder /no/such/folder."));
}

#[test]
fn a_hundred_clips_are_quick() {
    let t = hero();
    let many: Vec<String> = (0..100).map(|i| on("Hero", i * 7, i * 5, "").replace("\"id\":\"hero\"", &format!("\"id\":\"h{i}\"")).replace("\"name\":\"hero\"", &format!("\"name\":\"h{i}\""))).collect();
    t.put("scenes/main.scene.json", &film([800, 600], "", &many));
    let began = Instant::now();
    let r = strobe(&["play", t.at(), "--scene", "main", "--hold", "right"]);
    let took = began.elapsed();
    assert!(r.status.success(), "{}{}", text(&r.stdout), text(&r.stderr));
    println!("600 steps of 100 clips: {took:?}, {}", text(&r.stdout).trim());
    if !cfg!(debug_assertions) { assert!(took < Duration::from_millis(300), "{took:?}"); }
}

/// The blocks of code in the skill, each with the file that the line before it names.
fn blocks() -> Vec<(&'static str, &'static str)> {
    SKILL.split("\n```").collect::<Vec<_>>().chunks(2).filter_map(|two| {
        let [before, block] = two else { return None };
        let path = before.trim_end().rsplit('\n').next()?.strip_prefix('`')?.strip_suffix("`:")?;
        Some((path, block.split_once('\n')?.1))
    }).collect()
}

#[test]
fn the_examples_of_the_skill_work() {
    assert!(SKILL.lines().count() <= 170);
    let button = square("#0000ff");
    let main = film([800, 600], "", &[on("Hero", 150, 310, ""), on("Button", 0, 0, "").replace("\"name\":\"button\"", "\"name\":\"homeButton\"")]);
    let labels = square("#ff0000").replace("\"layers\"", "\"labels\":[{\"at\":1,\"name\":\"idle\"}],\"layers\"");
    let empty = film([800, 600], "", &[]);
    let mut files = vec![("library/Hero.clip.json", labels.as_str()), ("library/Coin.clip.json", button.as_str()), ("library/Button.clip.json", button.as_str()), ("scenes/level-1.scene.json", main.as_str()), ("scenes/level-2.scene.json", empty.as_str()), ("scenes/home.scene.json", empty.as_str())];
    let found = blocks();
    assert_eq!(found.iter().map(|b| b.0).collect::<Vec<_>>(), ["library/Hero.ts", "logic/rules.ts", "scenes/level-1.ts", "logic/progress.ts", "tests/level-1.play.yaml"]);
    files.extend(&found);
    let t = Temp::new(&files);
    assert_eq!(t.found(), [""; 0]);
    let r = strobe(&["play", t.at(), "--all"]);
    assert!(r.status.success(), "{}", text(&r.stdout));
    let (code, r) = t.script("scene: level-1\nsteps:\n  - wait: 1\n  - expect: lives == 3\n  - press: homeButton\n  - expect: scene == home\n");
    assert_eq!(code, 0, "{r}");
    // Progress of an older version does not get through.
    t.put("tests/progress.test.ts", "import test from \"node:test\";\nimport assert from \"node:assert/strict\";\nimport { save } from \"strobe\";\nimport { load, keep } from \"../logic/progress.ts\";\ntest(\"progress\", () => {\n  assert.deepEqual(load(), { level: 1, coins: 0 });\n  assert.equal(keep(3, 20), true);\n  assert.deepEqual(load(), { level: 3, coins: 20 });\n  save.set(\"progress\", { level: \"three\" });\n  assert.deepEqual(load(), { level: 1, coins: 0 });\n});\n");
    let r = strobe(&["test", t.at()]);
    assert!(r.status.success(), "{}", text(&r.stdout));
}

/// The steps in the table of the skill. A word that is no step of its own belongs to the one before it.
fn table() -> Vec<String> {
    let rows = SKILL.split("| Step | |\n|---|---|\n").nth(1).unwrap().lines().take_while(|l| l.starts_with('|'));
    let mut out: Vec<String> = vec![];
    for row in rows {
        for part in row.split('|').nth(1).unwrap().split('`').skip(1).step_by(2) {
            if part.starts_with("for:") || part.starts_with("most:") { *out.last_mut().unwrap() += &format!("\n    {part}"); } else { out.push(part.into()); }
        }
    }
    out
}

#[test]
fn the_steps_in_the_table_of_the_skill_are_read() {
    let files = [Entry { path: "scenes/level-3.scene.yaml".into(), kind: "scene" }];
    let steps = table();
    let kinds: Vec<&str> = steps.iter().map(|s| s.split(':').next().unwrap()).collect();
    assert_eq!(kinds, ["wait", "hold", "tap", "type", "press", "drag", "until", "expect", "say", "picture", "goto"]);
    for step in steps {
        let text = format!("scene: level-3\nsteps:\n  - {step}\n");
        let s = script::read(&text, &files).unwrap_or_else(|e| panic!("{text}{e:?}"));
        assert_eq!((s.steps.len(), s.steps[0].line), (1, 3), "{text}");
    }
}

#[test]
fn a_script_from_the_pipe_may_be_json() {
    let t = hero();
    let (code, r) = t.script("{ \"scene\": \"main\", \"data\": { \"lives\": 7 }, \"steps\": [\n\t{ \"hold\": [\"right\"], \"for\": 60 },\n\t{ \"expect\": \"given == 7\" }, { \"expect\": \"hero.x > 400\" } ] }");
    assert_eq!((code, &r["failed"]), (1, &json!([{ "step": 3, "line": 3, "says": "expect hero.x > 400   it is 350" }])), "{r:#}");
}

#[test]
fn scripts_with_the_old_name_are_played_and_the_check_says_it_once() {
    let t = hero();
    let old = "{ \"scene\": \"main\", \"steps\": [ { \"hold\": [\"right\"], \"for\": 60 },\n  { \"expect\": \"hero.x == 350\" } ] }";
    for name in ["a", "sub/b"] { t.put(&format!("tests/{name}.play.json"), old); }
    t.put("tests/c.play.yaml", "scene: main\nsteps:\n  - wait: 1\n");
    let r = strobe(&["play", t.at(), "--all"]);
    let out = text(&r.stdout);
    assert!(r.status.success() && out.starts_with("tests/a.play.json  ok, 60 steps\ntests/c.play.yaml  ok, 1 steps\ntests/sub/b.play.json  ok, 60 steps\n3 of 3 went well"), "{out}");
    assert_eq!(t.found(), ["tests/a.play.json: play scripts are YAML now. strobe to-yaml changes them over."]);
    t.put("tests/sub/b.play.json", &old.replace("expect", "expct"));
    assert_eq!(t.found()[1], "tests/sub/b.play.json:2: Step 2 has \"expct\". Did you mean expect?");
}

#[test]
fn what_the_play_tab_has_saved_does_not_count() {
    const KEPT: &str = ".strobe/play/saves/progress.json";
    let t = Temp::new(&[
        ("scenes/main.scene.json", &film([800, 600], "", &[])),
        ("scenes/main.ts", "import { Scene, save } from \"strobe\";\nexport default class Main extends Scene {\n  level = 0;\n  start() { this.level = save.get(\"progress\", { level: 1 }).level; save.set(\"progress\", { level: this.level + 1 }); this.level += save.get(\"progress\").level * 10; }\n}\n"),
        (KEPT, "{\"level\":7}"),
        ("tests/save.play.yaml", "scene: main\nsteps:\n  - wait: 2\n  - expect: level == 21\n"),
        ("tests/save.test.ts", "import test from \"node:test\";\nimport assert from \"node:assert/strict\";\nimport { save } from \"strobe\";\nimport { many } from \"strobe/test\";\nfor (const n of [1, 2]) test(`empty ${n}`, () => { assert.equal(save.get(\"progress\"), null); save.set(\"progress\", n); assert.equal(save.get(\"progress\"), n); });\nmany(\"always empty\", 20, () => { assert.deepEqual(save.names(), []); save.set(\"progress\", 1); });\n"),
    ]);
    let steps = json!([{ "wait": 2 }, { "expect": "level == 21" }]);
    assert_eq!(t.well(steps.clone()), t.well(steps));
    let r = strobe(&["test", t.at()]);
    assert!(r.status.success(), "{}{}", text(&r.stdout), text(&r.stderr));
    let files: Vec<_> = fs::read_dir(t.0.join(".strobe/play/saves")).unwrap().flatten().map(|f| f.file_name()).collect();
    assert_eq!((files, fs::read_to_string(t.0.join(KEPT)).unwrap()), (vec!["progress.json".into()], "{\"level\":7}".into()));
    assert!(!t.0.join(".strobe/.gitignore").exists());
}
