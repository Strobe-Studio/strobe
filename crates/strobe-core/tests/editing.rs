//! Works the way a person does: a project in a real folder, and the pointer on the stage.
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use strobe_core::{Command, Editor, Project, Scenes, check, fit};
use strobe_player::{Kind, Painter, Scene, Shape};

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
    assert_eq!(p.files().iter().map(|f| f.path.as_str()).collect::<Vec<_>>(), ["AGENTS.md", "CLAUDE.md", "docs/art-style.md", "docs/game-design.md", SCENE, "strobe.json"]);
    // Opening it as a project again keeps what is there.
    p.write("docs/game-design.md", "mine", None).unwrap();
    d.project();
    assert_eq!(p.read("docs/game-design.md").unwrap().0, "mine");
    assert!(p.add("docs/game-design.md", "").unwrap_err().contains("already exists"));
}

#[test]
fn every_file_is_listed_with_its_kind() {
    let d = Dir::new();
    let p = Project::open(d.0.to_str().unwrap()).unwrap();
    let files = [("LICENSE", "text"), ("a.PNG", "image"), ("a.csv", "table"), ("a.glb", "model"), ("a.json", "text"), ("a.mid", "music"), ("a.mp3", "sound"), ("a.mp4", "video"), ("a.srt", "text"), ("a.svg", "image"), ("a.toml", "text"), ("a.ts", "code"), ("a.ttf", "font"), ("a.yml", "text"), ("deep/1/2/3/4/5/6/7/8/9/a.md", "doc"), ("noend", "other"), ("scenes/a.scene.json", "scene")];
    for path in files.map(|f| f.0).into_iter().chain([".hidden", ".gitignore", ".git/a.md", "target/a.md", "deep/node_modules/a.js", "deep/.x/a.md"]) {
        fs::create_dir_all(d.0.join(path).parent().unwrap()).unwrap();
        fs::write(d.0.join(path), "x").unwrap();
    }
    assert_eq!(p.files().iter().map(|f| (f.path.as_str(), f.kind)).collect::<Vec<_>>(), files);
    let (full, bytes) = p.info("a.mp3").unwrap();
    assert_eq!((full, bytes), (p.root().join("a.mp3"), 1));
    for path in ["../x", "/etc/hostname", "gone.md", "deep"] { assert!(p.info(path).is_err(), "{path}"); }
}

#[test]
fn text_is_edited_and_other_files_are_refused() {
    let d = Dir::new();
    let p = d.project();
    let stamp = p.write("logic/a.ts", "let a = 1\r\n// é", None).unwrap();
    assert_eq!(p.read("logic/a.ts").unwrap(), ("let a = 1\r\n// é".into(), stamp.clone()));
    p.write("logic/a.ts", "let a = 2", Some(&stamp)).unwrap();
    for bytes in [&b"\x89PNG\r\n\x1a\n\0"[..], b"RIFF\0\0\0\0"] {
        fs::write(d.0.join("a.png"), bytes).unwrap();
        assert!(p.read("a.png").unwrap_err().contains("not a text file"));
        assert!(p.write("a.png", "x", Some(&p.stamp("a.png").unwrap())).unwrap_err().contains("not a text file"));
        assert_eq!(fs::read(d.0.join("a.png")).unwrap(), bytes);
    }
    // Text in an older encoding is not damaged either.
    fs::write(d.0.join("a.srt"), b"caf\xe9").unwrap();
    assert!(p.read("a.srt").unwrap_err().contains("UTF-8") && p.write("a.srt", "x", None).is_err());
}

#[test]
fn a_new_project_has_guides_and_keeps_what_is_there() {
    let d = Dir::new();
    fs::create_dir_all(d.0.join(".agents/skills/drawing")).unwrap();
    fs::write(d.0.join("AGENTS.md"), "mine").unwrap();
    fs::write(d.0.join(".agents/skills/drawing/SKILL.md"), "mine too").unwrap();
    let p = d.project();
    assert_eq!(p.read("AGENTS.md").unwrap().0, "mine");
    assert_eq!(p.read(".agents/skills/drawing/SKILL.md").unwrap().0, "mine too");
    assert_eq!(p.read("CLAUDE.md").unwrap().0.trim(), "@AGENTS.md");
    assert!(p.read(".agents/skills/scenes/SKILL.md").unwrap().0.contains("name: scenes"));
    assert!(p.read("docs/game-design.md").unwrap().0.starts_with(&format!("# {}\n", p.name())));
    assert_eq!(check(&p), []);
}

#[test]
fn a_drawing_is_held_longer_or_shorter() {
    let d = Dir::new();
    let mut e = d.editor();
    let keys = |e: &Editor| (e.scene.layers[0].keys.iter().map(|k| k.at).collect::<Vec<_>>(), e.scene.length);
    run(&mut e, r##"{"do":"add_shape","shape":{"id":"a","kind":"rect","x":0,"y":0,"w":9,"h":9,"fill":"#ff0000"}}"##);
    for f in [10, 47] { run(&mut e, &format!(r#"{{"do":"set_frame","frame":{f}}}"#)); run(&mut e, r#"{"do":"add_key"}"#); }
    run(&mut e, r#"{"do":"add_layer"}"#);
    run(&mut e, r#"{"do":"set_frame","frame":20}"#);
    run(&mut e, r#"{"do":"add_key"}"#);
    run(&mut e, r#"{"do":"set_layer","layer":"layer-1"}"#);
    run(&mut e, r#"{"do":"set_frame","frame":5}"#);
    run(&mut e, r#"{"do":"add_frames"}"#);
    assert_eq!(keys(&e), (vec![1, 11, 48], 48));
    run(&mut e, r#"{"do":"add_frames","count":3}"#);
    assert_eq!(keys(&e), (vec![1, 14, 51], 51));
    assert_eq!(e.scene.layers[1].keys[1].at, 20);
    run(&mut e, r#"{"do":"undo"}"#);
    assert_eq!(keys(&e), (vec![1, 11, 48], 48));
    // As short as one frame, and the playhead stays on it.
    run(&mut e, r#"{"do":"remove_frames","count":99}"#);
    assert_eq!((keys(&e), e.frame()), ((vec![1, 2, 39], 48), 1));
    assert!(fails(&mut e, r#"{"do":"remove_frames"}"#).contains("one frame already"));
    run(&mut e, r#"{"do":"undo"}"#);
    assert_eq!(keys(&e), (vec![1, 11, 48], 48));
    // The last drawing lasts as long as the scene does, which never cuts off a drawing.
    run(&mut e, r#"{"do":"set_frame","frame":48}"#);
    run(&mut e, r#"{"do":"add_frames","count":2}"#);
    assert_eq!(keys(&e), (vec![1, 11, 48], 50));
    run(&mut e, r#"{"do":"remove_frames","count":9}"#);
    assert_eq!(keys(&e), (vec![1, 11, 48], 48));
    assert!(fails(&mut e, r#"{"do":"add_frames","count":4000000000}"#).contains("length"));
    run(&mut e, r#"{"do":"layer_flags","layer":"layer-1","locked":true}"#);
    assert!(fails(&mut e, r#"{"do":"add_frames"}"#).contains("locked"));
}

#[test]
fn several_scenes_stay_open() {
    let d = Dir::new();
    let p = d.project();
    const TWO: &str = "scenes/two.scene.json";
    p.add(TWO, &Scene::new("Two").to_text()).unwrap();
    let mut s = Scenes::new(p.clone());
    s.open(SCENE).unwrap();
    run(s.current_mut().unwrap(), r#"{"do":"set_length","length":60}"#);
    s.open(TWO).unwrap();
    assert_eq!(s.current().unwrap().scene.name, "Two");
    // Unsaved work stays in memory, and cannot be closed by mistake.
    assert!(s.close(SCENE).unwrap_err().contains("not saved"));
    s.open(SCENE).unwrap();
    let e = s.current_mut().unwrap();
    assert_eq!(e.scene.length, 60);
    run(e, r#"{"do":"undo"}"#);
    assert_eq!(e.scene.length, 48);
    run(e, r#"{"do":"redo"}"#);
    // Someone else writes both files while they are open: the saved one is read again, the other asks.
    let agent = |path: &str| { let mut s = Scene::new("From an agent"); s.length = 99; p.write(path, &s.to_text(), None).unwrap(); };
    agent(SCENE);
    agent(TWO);
    s.open(TWO).unwrap();
    assert_eq!(s.current().unwrap().scene.length, 99);
    s.open(SCENE).unwrap();
    assert_eq!((s.current().unwrap().scene.length, s.current().unwrap().state()["conflict"].clone()), (60, true.into()));
    // A broken file says so, and the scene stays.
    p.write(TWO, "{ oops", None).unwrap();
    assert!(s.open(TWO).unwrap().unwrap().contains("could not be read"));
    assert_eq!(s.current().unwrap().scene.length, 99);
    s.close(TWO).unwrap();
    assert!(s.current().is_none());
    assert!(s.open("scenes/gone.scene.json").is_err() && s.current().is_none());
}

#[test]
fn art_changed_by_others_is_read_again() {
    let d = Dir::new();
    let p = d.project();
    let svg = |w: u32| format!(r##"<svg viewBox="0 0 {w} 10"><path d="M0 0L9 9"/></svg>"##);
    p.write("library/a.svg", &svg(10), None).unwrap();
    let mut s = Scenes::new(p.clone());
    s.open(SCENE).unwrap();
    run(s.current_mut().unwrap(), r#"{"do":"add_shape","shape":{"id":"a","kind":"art","src":"library/a.svg","x":0,"y":0,"w":10,"h":10}}"#);
    run(s.current_mut().unwrap(), r#"{"do":"save"}"#);
    s.open(SCENE).unwrap();
    assert_eq!(s.current().unwrap().art.art["library/a.svg"].size, [10.0, 10.0]);
    p.write("library/a.svg", &svg(2000), None).unwrap();
    s.open(SCENE).unwrap();
    assert_eq!(s.current().unwrap().art.art["library/a.svg"].size, [2000.0, 10.0]);
}

/// A picture as a PNG file, from its RGBA pixels.
fn png(w: u32, h: u32, pixels: &[u8]) -> Vec<u8> {
    let mut out = vec![];
    let mut e = png::Encoder::new(&mut out, w, h);
    e.set_color(png::ColorType::Rgba);
    e.write_header().unwrap().write_image_data(pixels).unwrap();
    out
}

#[test]
fn a_picture_painted_elsewhere_shows_by_itself() {
    const FILE: &str = "library/a.png";
    let d = Dir::new();
    let (p, mut e) = (d.project(), d.editor());
    fs::create_dir_all(d.0.join("library")).unwrap();
    fs::write(d.0.join(FILE), png(1, 1, &[255; 4])).unwrap();
    run(&mut e, r#"{"do":"add_shape","shape":{"id":"a","kind":"pixels","src":"library/a.png","x":100,"y":100,"w":200,"h":100}}"#);
    // It is read although the scene has changes that are not saved.
    assert!(e.refresh().unwrap() && e.dirty());
    let first = e.art.pictures[FILE].clone();
    assert!(!e.refresh().unwrap() && Arc::ptr_eq(&first, &e.art.pictures[FILE]));
    // The left half can be seen, the right half cannot.
    fs::write(d.0.join(FILE), png(2, 1, &[9, 9, 9, 255, 9, 9, 9, 20])).unwrap();
    assert!(e.refresh().unwrap() && !Arc::ptr_eq(&first, &e.art.pictures[FILE]));
    assert_eq!(e.art.pictures[FILE].size, [2, 1]);
    for (at, selected) in [([250.0, 150.0], 0), ([150.0, 150.0], 1)] {
        drag(&mut e, &[at, at]);
        assert_eq!(e.state()["selected"], selected);
    }
    drag(&mut e, &[[150.0, 150.0], [160.0, 170.0]]);
    assert!(close(e.scene.layers[0].keys[0].shapes[0].y, 120.0));
    let (library, problems) = strobe_core::project::library(&p, &e.scene);
    assert_eq!((library.pictures.len(), problems.len()), (1, 0));
    fs::remove_file(d.0.join(FILE)).unwrap();
    assert!(e.refresh().unwrap() && e.art.pictures.is_empty());
}

#[test]
fn check_looks_at_pictures() {
    let d = Dir::new();
    let p = d.project();
    let mut s = Scene::new("A");
    s.layers[0].keys[0].shapes = ["gone", "bad", "good"].map(|n| Shape { src: Some(format!("library/{n}.png")), ..Shape::new(n, Kind::Pixels, 0.0, 0.0, 9.0, 9.0) }).to_vec();
    p.write(SCENE, &s.to_text(), None).unwrap();
    fs::create_dir_all(d.0.join("library")).unwrap();
    fs::write(d.0.join("library/bad.png"), "x").unwrap();
    fs::write(d.0.join("library/good.png"), png(1, 1, &[0; 4])).unwrap();
    let found: Vec<String> = check(&p).iter().map(|f| f.to_string()).collect();
    assert!(found.len() == 2 && found[0].starts_with("library/bad.png: The picture could not be read") && found[1] == format!("{SCENE}: uses library/gone.png, which does not exist"), "{found:#?}");
}

#[test]
fn check_finds_what_is_wrong() {
    let d = Dir::new();
    let p = d.project();
    let put = |path: &str, text: &str| { p.write(path, text, None).unwrap(); };
    put("scenes/broken.scene.json", "{ oops");
    put("scenes/a.scene.json", r#"{"strobe":1,"name":"A","size":[9,9],"fps":24,"length":1,"background":"\#fff","audio":[{"src":"audio/gone.wav","at":1},{"src":"audio/hit.wav","at":1}],"layers":[{"id":"l","name":"L","keys":[{"at":1,"shapes":[{"id":"a","kind":"art","src":"library/bad.svg","x":0,"y":0,"w":1,"h":1},{"id":"b","kind":"art","src":"../out.svg","x":0,"y":0,"w":1,"h":1}]}]}]}"#.replace("\\#", "#").as_str());
    put("audio/Hit.wav", "x");
    put("library/bad.svg", "<svg/>");
    put("docs/a.md", "[[game-design]] [[A.md#top|this]]\n\n[[nobody]]");
    put("hero.svg", "x");
    put("Data/b.txt", "x");
    put("data/a.csv", "x");
    let found: Vec<String> = check(&p).iter().map(|f| f.to_string()).collect();
    let want = ["data: differs from Data only in capital letters", "docs/a.md:3: [[nobody]] leads nowhere", "hero.svg: pictures belong in library/", "library/bad.svg: The drawing has no viewBox.",
        "scenes/a.scene.json: uses ../out.svg, which is outside the project", "scenes/a.scene.json: uses audio/gone.wav, which does not exist", "scenes/a.scene.json: uses audio/hit.wav, but the file is called audio/Hit.wav"];
    assert_eq!(&found[..7], &want, "{found:#?}");
    assert!(found.len() == 8 && found[7].starts_with("scenes/broken.scene.json: The scene file could not be read"), "{found:#?}");
}
