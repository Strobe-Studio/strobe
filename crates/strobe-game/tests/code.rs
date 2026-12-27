//! A game's TypeScript, running in QuickJS. Clips are made in memory; only the code lies in a folder, for strobe-code.
use serde_json::json;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};
use strobe_code::program;
use strobe_core::Project;
use strobe_game::quick::{Game, Kind as Say, Out, Trouble};
use strobe_game::{Files, Finger, Id, Input, Prop, Value, host};
use strobe_player::format::Label;
use strobe_player::{Action, FrameCall, Key, Kind, Layer, Library, Play, Scene, Setting, Shape};

const MAIN: &str = "scenes/main.scene.json";

struct Memory { files: BTreeMap<String, Arc<Scene>>, library: Library }
impl Files for Memory {
    fn scene(&mut self, path: &str) -> Result<Arc<Scene>, String> { self.files.get(path).cloned().ok_or(format!("{path} is not there.")) }
    fn library(&mut self, _: &str) -> &Library { &self.library }
}

fn path(name: &str) -> String { format!("library/{name}.clip.json") }
fn named(clip: &str, name: &str, x: f32) -> Shape { Shape { src: Some(path(clip)), name: Some(name.into()), ..Shape::new(name, Kind::Clip, x, 0.0, 100.0, 100.0) } }
fn on(clip: &str) -> Shape { named(clip, &clip.to_lowercase(), 0.0) }
fn layer(keys: &[(u32, &[Shape])]) -> Layer { Layer { keys: keys.iter().map(|(at, shapes)| Key { at: *at, tween: None, shapes: shapes.to_vec() }).collect(), ..Layer::new("l", "l") } }
fn timeline(length: u32, fps: f32, keys: &[(u32, &[Shape])]) -> Scene { Scene { size: [100.0, 100.0], length, fps, background: String::new(), layers: vec![layer(keys)], ..Scene::new("T") } }
fn holding(shapes: &[Shape]) -> Scene { timeline(1, 60.0, &[(1, shapes)]) }
fn plain(length: u32) -> Scene { timeline(length, 60.0, &[(1, &[Shape { fill: Some("#ff0000".into()), ..Shape::new("dot", Kind::Rect, 0.0, 0.0, 100.0, 100.0) }])]) }
fn labelled(mut c: Scene, labels: &[(u32, &str)]) -> Scene { c.labels = labels.iter().map(|(at, n)| Label { at: *at, name: (*n).into() }).collect(); c }
fn calling(mut c: Scene, at: u32, action: Action) -> Scene { c.calls.push(FrameCall { at, action }); c }
fn ball() -> Scene { labelled(plain(6), &[(1, "idle"), (4, "squash")]) }
fn with_settings(mut c: Scene, settings: Value) -> Scene { c.settings = serde_json::from_value::<Vec<Setting>>(settings).unwrap(); c }

/// Opens a game of clips, scenes and code. Names without a folder are clips.
fn open(files: &[(&str, Scene)], code: &[(&str, &str)]) -> Result<Game, Trouble> {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    struct Temp(PathBuf);
    impl Drop for Temp { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
    let dir = Temp(std::env::temp_dir().join(format!("strobe-game-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed))));
    let put = |path: &str, text: &str| { let p = dir.0.join(path); fs::create_dir_all(p.parent().unwrap()).unwrap(); fs::write(p, text).unwrap(); };
    fs::create_dir_all(&dir.0).unwrap();
    let mut memory = Memory { files: BTreeMap::new(), library: Library::default() };
    for (name, scene) in files {
        scene.check().unwrap();
        let file = if name.starts_with("scenes/") { format!("{name}.scene.json") } else { path(name) };
        put(&file, "{}");
        if file.starts_with("library/") { memory.library.clips.insert(file.clone(), Arc::new(scene.clone())); }
        memory.files.insert(file, Arc::new(scene.clone()));
    }
    for (path, text) in code { put(path, text); }
    let p = program(&Project::open(dir.0.to_str().unwrap()).unwrap());
    assert_eq!(p.wrong, []);
    Game::open(Box::new(memory), p.modules.into_iter().map(|m| (m.name, m.code)).collect(), p.classes, MAIN, 60)
}
fn game(files: &[(&str, Scene)], code: &[(&str, &str)]) -> Game { open(files, code).unwrap() }

fn steps(g: &mut Game, n: usize) -> Vec<Out> { (0..n).flat_map(|_| g.step(Input::default())).collect() }
fn lines(out: &[Out]) -> Vec<&str> { out.iter().filter_map(|o| if let Out::Line { at, .. } = o { Some(at.says.as_str()) } else { None }).collect() }
/// "library/Ball.ts:12:9 what it says".
fn troubles(out: &[Out]) -> Vec<String> { out.iter().filter_map(|o| if let Out::Trouble(t) = o { Some(format!("{}:{}:{} {}", t.path, t.line, t.column, t.says)) } else { None }).collect() }
fn child(g: &mut Game, name: &str) -> Id { g.world().child(0, name).unwrap() }
fn get(g: &mut Game, name: &str, what: Prop) -> f64 { let id = child(g, name); g.world().get(id, what) }
/// Steps, and nothing may be wrong.
fn well(g: &mut Game, n: usize) -> Vec<Out> { let out = steps(g, n); assert_eq!(troubles(&out), [""; 0]); out }
fn mouse(down: bool) -> Input { Input { fingers: vec![Finger { x: 50.0, y: 50.0, down, here: true, ..Default::default() }], ..Default::default() } }

/// A class for library/<name>.ts.
fn class(name: &str, body: &str) -> String { format!("import {{ Clip }} from \"strobe\";\nexport default class {name} extends Clip {{\n{body}\n}}\n") }
fn scene_class(body: &str) -> String { format!("import {{ Scene }} from \"strobe\";\nexport default class Main extends Scene {{\n{body}\n}}\n") }

#[test]
fn the_numbers_of_prop_are_those_of_the_library() {
    let line = host::LIBRARY.lines().find_map(|l| l.strip_prefix("const PROPS = ")).unwrap();
    let names: Vec<String> = serde_json::from_str(line.trim_end_matches(';')).unwrap();
    assert_eq!(names, Prop::ALL.map(Prop::word));
    for (i, p) in Prop::ALL.iter().enumerate() { assert_eq!(*p as usize, i); }
}

#[test]
fn a_ball_starts_moves_and_is_pressed() {
    let code = class("Ball", r#"  speed: number = 240;
  start() { this.play("idle"); console.log("start", this.name, this.x); }
  update(dt: number) { this.x += this.speed * dt; }
  onOver() { console.log("over"); }
  onPress() { this.bounce(); }
  bounce() { this.play("squash", { once: true, then: "idle" }); console.log("bounce", this.part); }
  onEnd(label: string) { console.log("end", label); }"#);
    let mut g = game(&[("scenes/main", holding(&[on("Ball")])), ("Ball", ball())], &[("library/Ball.ts", &code)]);
    let out = well(&mut g, 60);
    assert_eq!(lines(&out), ["start ball 50"]);
    assert_eq!(get(&mut g, "ball", Prop::X).round(), 290.0);
    g.world().set(1, Prop::X, 50.0).unwrap();
    let mut out = g.step(mouse(true));
    out.extend(g.step(mouse(false)));
    assert_eq!((lines(&out), troubles(&out)), (vec!["over", "bounce squash"], vec![]));
    assert_eq!(lines(&well(&mut g, 10)), ["end squash"]);
}

#[test]
fn clips_reach_each_other() {
    let code = [
        ("scenes/main.ts", &*scene_class("  points = 1;\n  start() { this.sign.label = \"Go\"; console.log(this.sign.label, this.sign.size, this.name, this.parent); }")),
        ("library/Ball.ts", &*class("Ball", "  jumps = 0;\n  start() { this.eye.stop(); }\n  bounce(n: number) { this.jumps += n; this.scene.points += n; return this; }")),
        ("library/Foot.ts", &*class("Foot", "  update() {\n    this.scene.ball.bounce(2);\n    if (this.scene.ball.jumps === 4) console.log(this.scene.points, this.parent === this.scene, this.scene.ball.eye.parent === this.scene.ball, this.scene.nobody, this.scene.scene === this.scene);\n  }")),
        ("library/Sign.ts", &*class("Sign", "  label!: string;\n  onPress() { this.size = \"big\"; }")),
    ];
    let sign = with_settings(plain(1), json!([{ "name": "label", "type": "text", "value": "Button" }, { "name": "size", "type": "number", "value": 3 }]));
    let files = [("scenes/main", holding(&[on("Ball"), named("Foot", "foot", 300.0), named("Sign", "sign", 0.0)])), ("Ball", holding(&[on("Eye")])), ("Eye", plain(50)), ("Foot", plain(1)), ("Sign", sign)];
    let mut g = game(&files, &code);
    assert_eq!(lines(&well(&mut g, 3)), ["Go 3 null null", "5 true true undefined true"]);
    let (ball, sign) = (child(&mut g, "ball"), child(&mut g, "sign"));
    let eye = g.world().child(ball, "eye").unwrap();
    assert_eq!(g.world().get(eye, Prop::Playing), 0.0);
    assert_eq!(g.world().values(sign)["label"], "Go");
    g.step(mouse(true));
    assert_eq!(troubles(&g.step(mouse(false))), ["library/Sign.ts:4:15 size takes a number, not text."]);
}

#[test]
fn a_named_clip_is_there_as_soon_as_its_part_plays() {
    let main = scene_class(r#"  start() {
    const b = this.box;
    console.log(b.door === undefined);
    b.play("open");
    const door = b.door;
    door.x = 7; door.word = "kept";
    b.play("shut");
    console.log(b.door === undefined, door.x, door.word, door.name, door.parent === b);
    door.x = 9; door.play(); door.stop();
    console.log(door.x);
    b.play("open");
    this.second = b.door;
    console.log(b.door !== door);
  }
  update() { if (this.second) { console.log(this.second.started, this.second === this.box.door); this.second = null; } }"#);
    let door = class("Door", "  start() { this.started = true; console.log(\"door starts\"); }\n  onRemove() { console.log(\"door goes\", this.x); }");
    let boxed = labelled(timeline(2, 1.0, &[(1, &[]), (2, &[on("Door")])]), &[(1, "shut"), (2, "open")]);
    let mut g = game(&[("scenes/main", holding(&[on("Box")])), ("Box", boxed), ("Door", plain(1))], &[("scenes/main.ts", &main), ("library/Door.ts", &door)]);
    // The first one came and went before it could start, so nothing of it is told.
    assert_eq!(lines(&well(&mut g, 3)), ["true", "true 7 kept door true", "7", "true", "undefined true", "door starts"]);
}

#[test]
fn frames_call_methods() {
    let code = [("library/Ball.ts", &*class("Ball", "  land() { console.log(\"land\", this.frame); }"))];
    let ball = calling(calling(plain(20), 13, Action::Call("land".into())), 15, Action::Call("fly".into()));
    let main = calling(timeline(60, 60.0, &[(1, &[on("Ball")])]), 5, Action::Call("begin".into()));
    let mut g = game(&[("scenes/main", main), ("Ball", ball)], &code);
    let out = steps(&mut g, 60);
    assert_eq!(lines(&out), ["land 13"; 3]);
    assert_eq!(troubles(&out), [
        "scenes/main.scene.json:0:0 The scene has no method begin. Frame 5 of scenes/main.scene.json calls it.",
        "library/Ball.clip.json:0:0 Ball has no method fly. Frame 15 of library/Ball.clip.json calls it."]);
}

#[test]
fn a_press_calls_a_method_and_opens_a_scene() {
    let button = |press| holding(&[Shape { press: Some(press), ..on("Button") }]);
    let files = [("scenes/main", button(Action::Call("go".into()))), ("scenes/next", button(Action::Call("lost".into()))), ("Button", labelled(plain(1), &[(1, "up")]))];
    let note = |s: &str| format!("  start() {{ console.log(\"{s} starts\"); }}\n  onRemove() {{ console.log(\"{s} goes\", this.x, this.scene.word); }}");
    let main = scene_class(&format!("  word = \"main\";\n  go() {{ console.log(\"go\"); this.goto(\"next\"); }}\n{}", note("main")));
    let next = main.replace("main", "next");
    let mut g = game(&files, &[("scenes/main.ts", &main), ("scenes/next.ts", &next), ("library/Button.ts", &class("Button", &note("button")))]);
    assert_eq!(lines(&well(&mut g, 1)), ["main starts", "button starts"]);
    g.step(mouse(true));
    assert_eq!(lines(&g.step(mouse(false))), ["go"]);
    // It opens at the end of the step, and its code begins in the next one.
    assert_eq!(g.world().file(), "scenes/next.scene.json");
    assert_eq!(lines(&well(&mut g, 2)), ["button goes 50 main", "main goes 0 main", "next starts", "button starts"]);
    g.step(mouse(true));
    assert_eq!(troubles(&g.step(mouse(false))), ["scenes/next.scene.json:0:0 The scene has no method lost. A press in scenes/next.scene.json calls it."]);
}

#[test]
fn a_scene_that_is_not_there_leaves_the_old_one() {
    let main = scene_class("  steps = 0;\n  start() { this.goto(\"nowhere\"); }\n  update() { this.steps++; console.log(this.steps, this.frame); }");
    let mut g = game(&[("scenes/main", plain(9))], &[("scenes/main.ts", &main)]);
    let out = steps(&mut g, 3);
    assert_eq!((lines(&out), troubles(&out)), (vec!["1 2", "2 3", "3 4"], vec![":0:0 scenes/nowhere.scene.json is not there.".into()]));
}

#[test]
fn outer_before_inner_back_to_front() {
    let log = "import { Clip } from \"strobe\";\nimport { log } from \"../logic/log\";\nexport default class A extends Clip {\n  start() { log.push(`start ${this.name}`); }\n  update() { log.push(`update ${this.name}`); }\n}\n";
    let main = "import { Scene } from \"strobe\";\nimport { log } from \"../logic/log\";\nexport default class Main extends Scene {\n  start() { log.push(\"start scene\"); }\n  update() { log.push(\"update scene\"); if (this.frame === 3) console.log(log.join()); }\n}\n";
    let files = [("scenes/main", timeline(9, 60.0, &[(1, &[named("Outer", "a", 0.0), named("Outer", "b", 0.0)])])),
        ("Outer", holding(&[named("Middle", "c", 0.0), named("Inner", "d", 0.0)])), ("Middle", holding(&[named("Inner", "e", 0.0)])), ("Inner", plain(1))];
    let mut g = game(&files, &[("logic/log.ts", "export const log: string[] = [];\n"), ("scenes/main.ts", main), ("library/Outer.ts", log), ("library/Middle.ts", log), ("library/Inner.ts", log)]);
    let order = ["scene", "a", "c", "e", "d", "b", "c", "e", "d"];
    let all = |what: &str| order.map(|n| format!("{what} {n}")).join(",");
    assert_eq!(lines(&well(&mut g, 2)), [format!("{},{},update scene", all("start"), all("update"))]);
}

#[test]
fn a_mistake_ends_one_call_and_is_told_once() {
    let bad = class("Bad", "  update(dt: number) {\n    const far: number = 3;\n    if (far) this.y = speeed * dt;\n    this.x += 1;\n  }");
    let good = class("Good", "  update() { this.x += 1; }");
    let files = [("scenes/main", holding(&[on("Bad"), named("Bad", "two", 0.0), on("Good")])), ("Bad", plain(1)), ("Good", plain(1))];
    let mut g = game(&files, &[("library/Bad.ts", &bad), ("library/Good.ts", &good)]);
    assert_eq!(troubles(&steps(&mut g, 10)), ["library/Bad.ts:5:23 speeed is not defined"]);
    assert_eq!((get(&mut g, "bad", Prop::X), get(&mut g, "good", Prop::X)), (50.0, 60.0));
}

#[test]
fn an_endless_loop_is_stopped() {
    let bad = class("Bad", "  update() {\n    while (true) { try { this.x += 1; } catch {} finally { continue; } }\n  }");
    let good = class("Good", "  update() { this.x += 1; }");
    let files = [("scenes/main", holding(&[on("Bad"), named("Bad", "two", 0.0), on("Good")])), ("Bad", plain(1)), ("Good", plain(1))];
    let mut g = game(&files, &[("library/Bad.ts", &bad), ("library/Good.ts", &good)]);
    g.set_limit(Duration::from_millis(200));
    let start = Instant::now();
    let out = steps(&mut g, 1);
    // Only one of the two used up the time.
    assert!((200..390).contains(&start.elapsed().as_millis()), "{:?}", start.elapsed());
    let said = troubles(&out);
    assert!(said.len() == 1 && said[0].starts_with("library/Bad.ts:4:") && said[0].ends_with(" update in library/Bad.ts took longer than 0.2 seconds. Is there a loop that never ends?"), "{said:?}");
    // The step went on behind it, and so does the game.
    assert_eq!(get(&mut g, "good", Prop::X), 51.0);
    assert_eq!(troubles(&steps(&mut g, 1)), [""; 0]);
    assert_eq!(get(&mut g, "good", Prop::X), 52.0);
}

#[test]
fn endless_loops_elsewhere() {
    let one = |code: &str| { let mut g = game(&[("scenes/main", holding(&[on("Bad"), on("Good")])), ("Bad", plain(1)), ("Good", plain(1))], &[("library/Bad.ts", code), ("library/Good.ts", &class("Good", "  update() { this.x += 1; }"))]); g.set_limit(Duration::from_millis(100)); g };
    // In a field, so while the object is made.
    let mut g = one(&class("Bad", "  n = (() => { while (true); })();"));
    let said = troubles(&steps(&mut g, 2));
    assert!(said.len() == 1 && said[0].contains(" library/Bad.ts took longer than 0.1 seconds."), "{said:?}");
    assert_eq!(get(&mut g, "good", Prop::X), 52.0);
    // Behind an await.
    let mut g = one(&class("Bad", "  async start() { await 1; while (true); }"));
    let said = troubles(&steps(&mut g, 2));
    assert!(said.len() == 1 && said[0].starts_with("library/Bad.ts:3:") && said[0].contains(" library/Bad.ts took longer than 0.1 seconds."), "{said:?}");
    assert_eq!(get(&mut g, "good", Prop::X), 52.0);
}

#[test]
fn what_is_not_allowed_says_so() {
    let bad = class("Bad", r#"  x = 5;
  start() { this.turn = 0 / 0; }
  onRemove() {}
  update() {
    if (this.tries === undefined) this.tries = 0;
    const all = [
      () => { this.y = "5"; },
      () => { this.visible = 1; },
      () => { new Bad(); },
      () => { setTimeout(() => {}, 5); },
      () => { this.play("sqash"); },
      () => { this.goto(); },
      () => { this.scene.x = 3; },
      () => { this.play = () => {}; },
      () => { Clip.prototype.play = null; },
      () => { throw "words"; },
      () => { const deep = () => deep(); deep(); },
    ];
    all[this.tries++]?.();
  }"#);
    let mut g = game(&[("scenes/main", holding(&[on("Bad")])), ("Bad", labelled(plain(1), &[(1, "idle")]))], &[("library/Bad.ts", &bad)]);
    let said = troubles(&steps(&mut g, 20));
    let says: Vec<&str> = said.iter().map(|s| s.split_once(' ').unwrap().1).collect();
    assert_eq!(says[..9], [
        "library/Bad.ts sets x as a field. Set this.x in start() instead.",
        "turn became NaN in library/Bad.ts:4.",
        "y takes a number, not \"5\".",
        "visible takes true or false, not 1.",
        "Use this.add(\"Bad\") to make one.",
        "setTimeout is not here, because a paused game would go on. Count time in update.",
        "library/Bad.clip.json has no label \"sqash\". It has idle.",
        "goto takes a label or a frame, not undefined.",
        "A scene cannot be moved. Put the things in a clip and move that."]);
    assert_eq!((says.len(), says[11]), (13, "words"));
    assert!(said[0].starts_with("library/Bad.ts:0:0 ") && said[1].starts_with("library/Bad.ts:4:") && said[5].starts_with("library/Bad.ts:12:"), "{said:?}");
    assert_eq!(get(&mut g, "bad", Prop::X), 50.0);
}

#[test]
fn a_file_that_cannot_be_loaded_says_where() {
    let files = [("scenes/main", holding(&[on("Ball")])), ("Ball", plain(1))];
    let wrong = |code: &[(&str, &str)]| { let t = open(&files, code).err().unwrap(); format!("{}:{} {}", t.path, t.line, t.says) };
    assert_eq!(wrong(&[("logic/score.ts", "export const a = 1;\nnothing.here;\n")]), "logic/score.ts:2 nothing is not defined");
    let missing = wrong(&[("library/Ball.ts", "import { Clip, Clop } from \"strobe\";\nexport default class Ball extends Clip {}\n")]);
    assert!(missing.starts_with("library/Ball.ts:") && missing.contains("Clop"), "{missing}");
    // A class that is no clip is told once, and the clip stays a plain one.
    let mut g = game(&files, &[("library/Ball.ts", "export default class Ball { update() {} }\n")]);
    assert_eq!(troubles(&steps(&mut g, 3)), ["library/Ball.ts:0:0 library/Ball.ts needs: export default class Ball extends Clip"]);
}

#[test]
fn code_has_no_way_out() {
    let code = "const all = [\"std\", \"os\", \"process\", \"require\", \"fetch\", \"eval\", \"strobe\"].filter((n) => n in globalThis);\nif (all.length) throw new Error(all.join());\nfor (const n of [\"std\", \"os\", \"qjs:std\", \"/etc/passwd\"]) { let there = true; try { await import(n + \"\"); } catch { there = false; } if (there) throw new Error(n); }\n";
    // Written as a module of the engine: strobe-code would not let such an import through.
    let memory = Memory { files: [(MAIN.to_owned(), Arc::new(plain(1)))].into(), library: Library::default() };
    Game::open(Box::new(memory), vec![("logic/out".into(), code.into())], BTreeMap::new(), MAIN, 60).unwrap();
}

#[test]
fn async_methods_go_on_at_the_end_of_the_step() {
    let main = scene_class("  async start() { console.log(\"a\"); await null; console.log(\"c\"); for (let i = 0; i < 1500; i++) await i; console.log(\"d\"); null.x; }\n  update() { console.log(\"b\"); }");
    let mut g = game(&[("scenes/main", plain(1))], &[("scenes/main.ts", &main)]);
    assert_eq!(lines(&steps(&mut g, 1)), ["a", "b", "c"]);
    let out = steps(&mut g, 1);
    assert_eq!(lines(&out), ["b", "d"]);
    assert!(troubles(&out)[0].starts_with("scenes/main.ts:3:"), "{out:?}");
}

#[test]
fn what_code_writes_has_its_place() {
    let main = scene_class("  start() {\n    console.warn(\"low\", Math.random() < 1 ? Math.max(0, 1) : 5, { a: [2] }, undefined);\n  }");
    let mut g = game(&[("scenes/main", plain(1))], &[("scenes/main.ts", &main)]);
    let out = steps(&mut g, 1);
    assert!(matches!(&out[..], [Out::Line { kind: Say::Warn, at }] if at.path == "scenes/main.ts" && at.line == 4 && at.says == "low 1 {\"a\":[2]} undefined"), "{out:?}");
}

#[test]
fn one_that_goes_in_a_step_is_left_out() {
    let main = scene_class("  update() { if (this.frame === 3) this.box.play(\"shut\"); }");
    let door = class("Door", "  update() { console.log(\"door\"); }\n  onRemove() { console.log(\"gone\"); this.x = 3; this.label = \"no\"; console.log(this.x, this.label); }");
    let boxed = labelled(timeline(2, 1.0, &[(1, &[on("Door")]), (2, &[])]), &[(1, "open"), (2, "shut")]);
    let door_clip = with_settings(plain(1), json!([{ "name": "label", "type": "text", "value": "in" }]));
    let mut g = game(&[("scenes/main", timeline(9, 60.0, &[(1, &[on("Box")])])), ("Box", boxed), ("Door", door_clip)], &[("scenes/main.ts", &main), ("library/Door.ts", &door)]);
    // The scene comes first in the second step, and takes the door away before its turn.
    assert_eq!(lines(&well(&mut g, 4)), ["door", "gone", "50 in"]);
}

/// Many clips that come on one frame and go on the next.
fn flicker(count: usize) -> Game {
    let balls: Vec<Shape> = (0..count).map(|i| named("Ball", &format!("b{i}"), i as f32)).collect();
    let code = class("Ball", "  list = [1, 2, 3];\n  start() { this.me = this; this.mother = this.parent; }\n  update() { this.x += 1; }");
    game(&[("scenes/main", timeline(2, 60.0, &[(1, &balls), (2, &[])])), ("Ball", plain(1))], &[("library/Ball.ts", &code)])
}

#[test]
fn a_hundred_thousand_objects_leave_nothing_behind() {
    // Each engine counts its own memory, so four games can share the work.
    let games: Vec<_> = (0..4).map(|_| std::thread::spawn(|| {
        let mut g = flicker(100);
        well(&mut g, 100);
        let before = g.memory();
        well(&mut g, 500);
        let after = g.memory();
        assert!(after < before + 5_000, "{before} bytes, then {after}");
    })).collect();
    for g in games { g.join().unwrap(); }
}

#[test]
fn the_same_game_twice() {
    let play = || {
        let ball = class("Ball", "  vx = 3; vy = 0;\n  update(dt: number) {\n    this.vy += 900 * dt; this.x += this.vx; this.y += this.vy * dt; this.turn += Math.sin(this.x);\n    if (this.y > 400) { this.vy *= -0.9; this.y = 400; this.play(\"squash\", { once: true, then: \"idle\" }); }\n    if (this.x > 500 || this.x < 0) this.vx *= -1;\n    this.eye.alpha = Math.abs(Math.cos(this.x));\n  }");
        let all: Vec<Shape> = (0..9).map(|i| named("Ball", &format!("b{i}"), i as f32 * 37.0)).collect();
        let body = labelled(timeline(6, 24.0, &[(1, &[on("Eye")]), (5, &[on("Eye"), named("Eye", "other", 5.0)])]), &[(1, "idle"), (4, "squash")]);
        let mut g = game(&[("scenes/main", timeline(100, 24.0, &[(1, &all), (50, &all[3..])])), ("Ball", body), ("Eye", Scene { fps: 10.0, ..plain(7) })], &[("library/Ball.ts", &ball)]);
        let mut places = vec![];
        for _ in 0..1000 {
            well(&mut g, 1);
            let w = g.world();
            let mut left = vec![0];
            while let Some(id) = left.pop() { places.push((id, Prop::ALL.map(|p| w.get(id, p).to_bits()))); left.extend(w.children(id)); }
        }
        places
    };
    let one = play();
    assert!(one.len() > 10_000 && one == play());
}

#[test]
fn a_held_clip_and_one_without_code_have_objects_too() {
    let main = scene_class("  start() { console.log(this.still.frame, this.still.playing, this.still.part, typeof this.still.play); }");
    let mut g = game(&[("scenes/main", holding(&[Shape { play: Play::Hold, first: 5, ..named("Ball", "still", 0.0) }])), ("Ball", ball())], &[("scenes/main.ts", &main)]);
    assert_eq!(lines(&well(&mut g, 1)), ["5 false squash function"]);
}

/// Prints what a step takes: `cargo test --release -p strobe-game --features quick --test code -- --ignored --nocapture`.
#[test]
#[ignore = "only measures"]
fn a_thousand_clips() {
    let all: Vec<Shape> = (0..1000).map(|i| named("Ball", &format!("b{i}"), i as f32)).collect();
    let mut g = game(&[("scenes/main", holding(&all)), ("Ball", plain(1))], &[("library/Ball.ts", &class("Ball", "  update(dt: number) { this.x += dt; }"))]);
    well(&mut g, 60);
    let start = Instant::now();
    well(&mut g, 600);
    println!("{:?} a step", start.elapsed() / 600);
}
