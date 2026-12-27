//! Works the way a person does: a project in a real folder, and the pointer on the stage.
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use strobe_core::{Command, Editor, Project, fit};
use strobe_player::{Kind, Painter, Scene};

struct Dir(PathBuf);
impl Dir {
    fn new() -> Self {
        static N: AtomicU32 = AtomicU32::new(0);
        let d = std::env::temp_dir().join(format!("strobe-test-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
        fs::create_dir_all(&d).unwrap();
        Dir(d)
    }
    fn project(&self) -> Project { Project::create(self.0.to_str().unwrap()).unwrap() }
    fn editor(&self) -> Editor { Editor::open(self.project(), SCENE).unwrap() }
}
impl Drop for Dir { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }

const SCENE: &str = "scenes/scene-1.scene.json";
const VIEW: (f32, f32) = (1000.0, 700.0);

fn run(e: &mut Editor, json: &str) { e.run(serde_json::from_str::<Command>(json).unwrap()).unwrap(); }
fn fails(e: &mut Editor, json: &str) -> String { e.run(serde_json::from_str::<Command>(json).unwrap()).unwrap_err() }
/// Drags through points given in the scene.
fn drag(e: &mut Editor, points: &[[f32; 2]]) {
    let (o, k) = fit(e.scene.size, VIEW.0, VIEW.1, 28.0);
    let last = points.len() - 1;
    let mut send = |phase: &str, p: [f32; 2]| run(e, &format!(r#"{{"do":"pointer","phase":"{phase}","x":{},"y":{},"w":{},"h":{}}}"#, o[0] + p[0] * k, o[1] + p[1] * k, VIEW.0, VIEW.1));
    send("down", points[0]);
    for p in &points[1..] { send("move", *p); }
    send("up", points[last]);
}
fn close(a: f32, b: f32) -> bool { (a - b).abs() < 0.5 }

#[test]
fn draw_a_start_and_an_end_and_the_middle_appears() {
    let d = Dir::new();
    let mut e = d.editor();
    run(&mut e, r#"{"do":"tool","tool":"ellipse"}"#);
    drag(&mut e, &[[100.0, 100.0], [200.0, 200.0]]);
    assert!(fails(&mut e, r#"{"do":"set_tween","tween":"linear"}"#).contains("end frame"));
    run(&mut e, r#"{"do":"set_frame","frame":25}"#);
    drag(&mut e, &[[150.0, 150.0], [300.0, 150.0], [550.0, 150.0]]);
    assert_eq!(e.scene.layers[0].keys.iter().map(|k| k.at).collect::<Vec<_>>(), [1, 25]);
    run(&mut e, r#"{"do":"set_tween","tween":"linear"}"#);
    run(&mut e, r#"{"do":"set_frame","frame":13}"#);
    run(&mut e, r#"{"do":"select","ids":["shape-1"]}"#);
    assert!(close(e.state()["shape"]["x"].as_f64().unwrap() as f32, 300.0));
    // Four steps, four undos, and back again.
    for _ in 0..3 { run(&mut e, r#"{"do":"undo"}"#); }
    assert!(e.scene.layers[0].keys[0].shapes.is_empty());
    for _ in 0..3 { run(&mut e, r#"{"do":"redo"}"#); }
    assert!(e.scene.layers[0].keys[0].tween.is_some());
    // What is on screen is made of triangles inside a sensible area.
    let mut p = Painter::new();
    e.paint(&mut p, 2000.0, 1400.0, 2.0, None);
    assert!(p.mesh.indices.len() > 100 && p.mesh.vertices.iter().all(|v| v.pos.iter().all(|n| n.is_finite())));
}

#[test]
fn changing_a_frame_in_between_makes_it_a_drawing() {
    let d = Dir::new();
    let mut e = d.editor();
    run(&mut e, r##"{"do":"add_shape","shape":{"id":"","kind":"rect","x":0,"y":0,"w":100,"h":100,"fill":"#ff0000"}}"##);
    run(&mut e, r#"{"do":"set_frame","frame":21}"#);
    run(&mut e, r#"{"do":"place","x":200}"#);
    run(&mut e, r#"{"do":"set_tween","tween":"smooth"}"#);
    run(&mut e, r#"{"do":"set_frame","frame":11}"#);
    run(&mut e, r#"{"do":"place","y":50}"#);
    let k = &e.scene.layers[0].keys;
    assert_eq!((k.len(), k[1].at, k[1].shapes[0].x, k[1].shapes[0].y, k[1].tween), (3, 11, 100.0, 50.0, k[0].tween));
    run(&mut e, r#"{"do":"remove_key"}"#);
    assert_eq!(e.scene.layers[0].keys.len(), 2);
}

#[test]
fn sizing_a_turned_shape_keeps_the_other_corner_still() {
    let d = Dir::new();
    let mut e = d.editor();
    run(&mut e, r##"{"do":"add_shape","shape":{"id":"a","kind":"rect","x":300,"y":300,"w":200,"h":100,"rot":90,"fill":"#ff0000"}}"##);
    // Turned a quarter, its top left corner is at 450,250 and its bottom right at 350,450.
    drag(&mut e, &[[350.0, 450.0], [330.0, 500.0], [310.0, 550.0]]);
    let s = &e.scene.layers[0].keys[0].shapes[0];
    assert!(close(s.w, 300.0) && close(s.h, 140.0), "{s:?}");
    let c = s.center();
    assert!(close(c[0] + s.h / 2.0, 450.0) && close(c[1] - s.w / 2.0, 250.0), "{s:?}");
}

#[test]
fn the_pencil_closes_a_loop_and_stays_in_hand() {
    let d = Dir::new();
    let mut e = d.editor();
    run(&mut e, r#"{"do":"tool","tool":"pencil"}"#);
    let ring: Vec<[f32; 2]> = (0..=60).map(|i| { let a = i as f32 / 60.0 * std::f32::consts::TAU; [400.0 + a.cos() * 100.0, 300.0 + a.sin() * 100.0] }).collect();
    drag(&mut e, &ring);
    drag(&mut e, &[[600.0, 100.0], [700.0, 160.0], [800.0, 100.0]]);
    let s = &e.scene.layers[0].keys[0].shapes;
    assert!(s[0].closed && s[0].smooth && s[0].fill.is_some() && s[0].points.len() < 40, "{:?}", s[0].points.len());
    assert!(!s[1].closed && s[1].fill.is_none() && s[1].stroke.is_some() && s[1].kind == Kind::Path);
    assert_eq!(e.state()["tool"], "pencil");
}

#[test]
fn locked_layers_and_bad_values_change_nothing() {
    let d = Dir::new();
    let mut e = d.editor();
    run(&mut e, r#"{"do":"layer_flags","layer":"layer-1","locked":true}"#);
    let before = e.scene.clone();
    assert!(fails(&mut e, r#"{"do":"add_shape","shape":{"id":"","kind":"rect","x":0,"y":0,"w":9,"h":9}}"#).contains("locked"));
    assert!(fails(&mut e, r#"{"do":"set_fps","fps":0}"#).contains("fps"));
    assert!(fails(&mut e, r#"{"do":"style","fill":"blue"}"#).contains("not a colour"));
    assert!(fails(&mut e, r#"{"do":"remove_layer","layer":"layer-1"}"#).contains("at least one"));
    assert_eq!(e.scene, before);
}

#[test]
fn work_is_never_overwritten_silently() {
    let d = Dir::new();
    let (p, mut e) = (d.project(), d.editor());
    let agent = |name: &str| { let mut s = Scene::new(name); s.length = 99; p.write(SCENE, &s.to_text(), None).unwrap(); };
    // Nothing unsaved: the agent's version just appears, and undo goes back.
    agent("From an agent");
    assert!(e.refresh().unwrap());
    assert_eq!((e.scene.name.as_str(), e.dirty()), ("From an agent", false));
    // Something unsaved: neither version is lost until the person chooses.
    run(&mut e, r#"{"do":"set_length","length":60}"#);
    agent("Again");
    run(&mut e, r#"{"do":"save"}"#);
    assert_eq!(e.state()["conflict"], true);
    assert!(p.read(SCENE).unwrap().0.contains("Again"));
    run(&mut e, r#"{"do":"overwrite"}"#);
    assert_eq!((Scene::parse(&p.read(SCENE).unwrap().0).unwrap().length, e.state()["conflict"].clone()), (60, false.into()));
    // A broken file says so and leaves the scene alone.
    p.write(SCENE, "{ oops", None).unwrap();
    assert!(e.refresh().unwrap_err().contains("could not be read"));
    assert_eq!(e.scene.length, 60);
}

#[test]
fn files_stay_inside_the_project() {
    let (d, outside) = (Dir::new(), Dir::new());
    let p = d.project();
    fs::write(outside.0.join("secret.md"), "x").unwrap();
    for path in ["../x.md", "/etc/hostname", "docs/../../x", "", "."] { assert!(p.read(path).is_err() && p.write(path, "", None).is_err(), "{path}"); }
    #[cfg(unix)] {
        std::os::unix::fs::symlink(&outside.0, d.0.join("link")).unwrap();
        assert!(p.read("link/secret.md").unwrap_err().contains("outside"));
        assert!(p.write("link/new/file.md", "x", None).unwrap_err().contains("outside"));
    }
    assert_eq!(p.files().iter().map(|f| f.path.as_str()).collect::<Vec<_>>(), ["docs/game-design.md", SCENE, "strobe.json"]);
    // Opening it as a project again keeps what is there.
    p.write("docs/game-design.md", "mine", None).unwrap();
    d.project();
    assert_eq!(p.read("docs/game-design.md").unwrap().0, "mine");
    assert!(p.add("docs/game-design.md", "").unwrap_err().contains("already exists"));
}
