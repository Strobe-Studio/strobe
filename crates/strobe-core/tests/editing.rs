//! Works the way a person does: a project in a real folder, and the pointer on the stage.
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use strobe_core::{Command, Editor, Project, Scenes, check, fit};
use strobe_player::{Kind, Library, Now, Painter, Scene, Setting, Shape};

struct Dir(PathBuf);
impl Dir {
    fn new() -> Self {
        static N: AtomicU32 = AtomicU32::new(0);
        let d = std::env::temp_dir().join(format!("strobe-test-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
        fs::create_dir_all(&d).unwrap();
        Dir(d)
    }
    fn project(&self) -> Project { Project::create(self.0.to_str().unwrap()).unwrap() }
    fn editor(&self) -> Editor { Editor::open(self.project(), SCENE, Default::default()).unwrap() }
}
impl Drop for Dir { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }

const SCENE: &str = "scenes/scene-1.scene.yaml";
/// The color around a scene.
const DARK: [f32; 3] = [0.1, 0.3, 0.2];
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
    e.paint(&mut p, 2000.0, 1400.0, 2.0, DARK, None);
    assert!(p.mesh.indices.len() > 100 && p.mesh.vertices.iter().all(|v| v.pos.iter().all(|n| n.is_finite())));
    // What is outside the scene takes the color around it: faint while editing, solid while playing.
    let around = |p: &Painter, solid: f32| p.mesh.vertices.iter().filter(|v| v.color == [DARK[0], DARK[1], DARK[2], solid]).count();
    assert!(around(&p, 0.8) >= 16);
    e.paint(&mut p, 2000.0, 1400.0, 2.0, DARK, Some(Now { frame: 1, passed: 0, fps: 24.0 }));
    assert!(around(&p, 1.0) >= 16);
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
    assert_eq!((p.scene(SCENE).map(|s| s.0).unwrap().length, e.state()["conflict"].clone()), (60, false.into()));
    // A broken file says so and leaves the scene alone.
    p.write(SCENE, "{ oops", None).unwrap();
    assert!(e.refresh().unwrap_err().contains("is missing"));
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
    assert_eq!(p.files().iter().map(|f| f.path.as_str()).collect::<Vec<_>>(), ["AGENTS.md", "CLAUDE.md", "docs/art-style.md", "docs/game-design.md", "fonts/Inter-OFL.txt", "fonts/Inter.ttf", "fonts/styles.yaml", "opencode.json", SCENE, "strobe.yaml", "tests/opens.play.yaml"]);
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
    let files = [("LICENSE", "text"), ("a.PNG", "image"), ("a.csv", "table"), ("a.glb", "model"), ("a.json", "text"), ("a.mid", "music"), ("a.mp3", "sound"), ("a.mp4", "video"), ("a.srt", "text"), ("a.svg", "image"), ("a.toml", "text"), ("a.ts", "code"), ("a.ttf", "font"), ("a.yml", "text"), ("deep/1/2/3/4/5/6/7/8/9/a.md", "doc"), ("library/A.clip.json", "clip"), ("noend", "other"), ("scenes/a.scene.json", "scene")];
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
    assert!(found.len() == 8 && found[7].starts_with("scenes/broken.scene.json: The file could not be read"), "{found:#?}");
}

/// A clip of 100 by 100 with a red square in its left half, and these instances.
fn clip(uses: &[&str]) -> String {
    let mut s = Scene { size: [100.0, 100.0], length: 6, background: String::new(), ..Scene::new("Clip") };
    s.layers[0].keys[0].shapes = vec![Shape { fill: Some("#ff0000".into()), ..Shape::new("red", Kind::Rect, 0.0, 0.0, 50.0, 100.0) }];
    s.layers[0].keys[0].shapes.extend(uses.iter().map(|n| instance(n, 0.0)));
    s.to_text()
}
fn instance(name: &str, x: f32) -> Shape { Shape { src: Some(format!("library/{name}.clip.json")), ..Shape::new(name, Kind::Clip, x, 100.0, 100.0, 100.0) } }
fn uses(p: &Project, names: &[&str]) -> Scene {
    let mut s = Scene::new("A");
    s.layers[0].keys[0].shapes = names.iter().map(|n| instance(n, 100.0)).collect();
    p.write(SCENE, &s.to_text(), None).unwrap();
    s
}
fn held(l: &Library) -> Vec<&str> { let mut n: Vec<_> = l.clips.keys().map(String::as_str).collect(); n.sort(); n }

#[test]
fn clips_bring_what_is_in_them() {
    let d = Dir::new();
    let p = d.project();
    let mut ear: Scene = Scene::parse(&clip(&[])).unwrap();
    ear.layers[0].keys[0].shapes.push(Shape::art("a", "library/a.svg", 0.0, 0.0, 9.0, 9.0));
    p.write("library/Ear.clip.json", &ear.to_text(), None).unwrap();
    p.write("library/a.svg", "<svg viewBox=\"0 0 9 9\"/>", None).unwrap();
    p.write("library/Dog.clip.json", &clip(&["Ear"]), None).unwrap();
    let s = uses(&p, &["Dog"]);
    let (library, problems) = strobe_core::project::library(&p, &s);
    assert_eq!((held(&library), library.art.len(), problems.len()), (vec!["library/Dog.clip.json", "library/Ear.clip.json"], 1, 0));
    assert_eq!(check(&p), []);
    let mut e = Editor::open(p.clone(), SCENE, Default::default()).unwrap();
    assert_eq!((held(&e.art), e.art.art.len()), (held(&library), 1));
    // The inner clip changes on disk, and the outer one stays as it was read.
    let dog = e.art.clips["library/Dog.clip.json"].clone();
    assert!(!e.back().unwrap());
    p.write("library/Ear.clip.json", &clip(&[]).replace("#ff0000", "#00ff0080"), None).unwrap();
    assert!(e.back().unwrap());
    assert_eq!(e.art.clips["library/Ear.clip.json"].layers[0].keys[0].shapes[0].fill.as_deref(), Some("#00ff0080"));
    // Its drawing is not used any more, so it is forgotten.
    assert!(Arc::ptr_eq(&dog, &e.art.clips["library/Dog.clip.json"]) && e.art.art.is_empty());
    // What was taken away is there at once when undo brings it back.
    run(&mut e, r#"{"do":"select","ids":["Dog"]}"#);
    run(&mut e, r#"{"do":"delete"}"#);
    assert!(e.back().unwrap() && e.art.clips.is_empty());
    run(&mut e, r#"{"do":"undo"}"#);
    assert_eq!(e.art.clips.len(), 2);
}

#[test]
fn a_clip_inside_itself_is_left_out_and_said() {
    let d = Dir::new();
    let p = d.project();
    let put = |name: &str, inside: &[&str]| { p.write(&format!("library/{name}.clip.json"), &clip(inside), None).unwrap(); };
    put("Ball", &["Ball"]);
    let s = uses(&p, &["Ball"]);
    let (library, problems) = strobe_core::project::library(&p, &s);
    assert_eq!((library.clips.len(), problems), (0, vec!["library/Ball.clip.json is inside itself".to_owned()]));
    // Around a corner too. Once the other clip is mended, both are back.
    put("Ball", &["Box"]);
    put("Box", &["Ball"]);
    let mut e = Editor::open(p.clone(), SCENE, Default::default()).unwrap();
    assert_eq!(held(&e.art), ["library/Box.clip.json"]);
    let says = |p: &Project| check(p).iter().map(|f| f.to_string()).collect::<Vec<_>>();
    assert_eq!(says(&p), ["library/Ball.clip.json: is inside itself", "library/Box.clip.json: is inside itself"]);
    put("Box", &[]);
    assert!(e.back().unwrap());
    assert_eq!(held(&e.art), ["library/Ball.clip.json", "library/Box.clip.json"]);
    // The same clip twice is no loop.
    put("Ball", &["Box", "Pot"]);
    put("Pot", &["Box"]);
    assert_eq!((says(&p), strobe_core::project::library(&p, &s).1), (vec![], vec![]));
    put("Pot", &["Gone"]);
    assert_eq!(says(&p), ["library/Pot.clip.json: uses library/Gone.clip.json, which does not exist"]);
}

#[test]
fn an_instance_is_picked_where_its_clip_is_drawn() {
    let d = Dir::new();
    let p = d.project();
    let mut c = Scene::parse(&clip(&[])).unwrap();
    // From frame 4 the square is in the other half.
    let mut late = c.layers[0].keys[0].clone();
    (late.at, late.shapes[0].x) = (4, 50.0);
    c.layers[0].keys.push(late);
    p.write("library/Ball.clip.json", &c.to_text(), None).unwrap();
    uses(&p, &["Ball"]);
    let mut e = Editor::open(p, SCENE, Default::default()).unwrap();
    for (frame, [left, right]) in [(1, [1, 0]), (3, [1, 0]), (4, [0, 1]), (7, [1, 0])] {
        run(&mut e, &format!(r#"{{"do":"set_frame","frame":{frame}}}"#));
        for (x, want) in [(120.0, left), (180.0, right)] {
            drag(&mut e, &[[x, 150.0]; 2]);
            assert_eq!(e.state()["selected"], want, "{x} on frame {frame}");
        }
    }
    // A clip opens like a scene. Nothing is behind it, so it is drawn on white.
    let mut e = Editor::open(Project::open(d.0.to_str().unwrap()).unwrap(), "library/Ball.clip.json", Default::default()).unwrap();
    let mut p = Painter::new();
    e.paint(&mut p, 200.0, 200.0, 1.0, DARK, None);
    assert_eq!(p.mesh.vertices[0].color, [1.0; 4]);
    drag(&mut e, &[[20.0, 20.0], [30.0, 20.0]]);
    run(&mut e, r#"{"do":"save"}"#);
    assert!(!fs::read_to_string(d.0.join("library/Ball.clip.json")).unwrap().contains("background"));
}

/// The clip of `clip`, 100 by 100, with these settings and a slot that is tied to the setting "icon".
fn slotted(settings: &str) -> Scene {
    let mut c = Scene::parse(&clip(&[])).unwrap();
    c.settings = serde_json::from_str::<Vec<Setting>>(settings).unwrap();
    c.layers[0].keys[0].shapes.push(Shape { tie: [("src".into(), "icon".into())].into(), ..instance("Star", 0.0) });
    c
}
fn with(s: Shape, set: &str) -> Shape { Shape { set: serde_json::from_str(set).unwrap(), ..s } }
fn says(p: &Project) -> Vec<String> { check(p).iter().map(|f| f.to_string()).collect() }

#[test]
fn files_that_settings_name_are_read() {
    let d = Dir::new();
    let p = d.project();
    let mut c = slotted(r#"[{"name":"icon","type":"clip","value":"library/Star.clip.json"},{"name":"face","type":"picture","value":"library/a.png"},{"name":"label","type":"text","value":""},{"name":"hit","type":"sound","value":null}]"#);
    c.layers[0].keys[0].shapes[1].src = Some("library/Star.clip.json".into());
    p.write("library/Card.clip.json", &c.to_text(), None).unwrap();
    for n in ["Star", "Play"] { p.write(&format!("library/{n}.clip.json"), &clip(&[]), None).unwrap(); }
    for n in ["a", "b"] { fs::write(d.0.join(format!("library/{n}.png")), png(1, 1, &[0; 4])).unwrap(); }
    let mut s = uses(&p, &["Card"]);
    s.layers[0].keys[0].shapes[0] = with(instance("Card", 0.0), r#"{"icon":"library/Play.clip.json","face":"library/b.png","label":"Export .png"}"#);
    p.write(SCENE, &s.to_text(), None).unwrap();
    let e = Editor::open(p.clone(), SCENE, Default::default()).unwrap();
    assert_eq!((held(&e.art), e.art.pictures.len()), (vec!["library/Card.clip.json", "library/Play.clip.json", "library/Star.clip.json"], 2));
    // Words are no file, however they end.
    assert_eq!(says(&p), Vec::<String>::new());
    s.layers[0].keys[0].shapes[0] = with(instance("Card", 0.0), r#"{"icon":"library/No.clip.json","hit":"audio/no.wav"}"#);
    p.write(SCENE, &s.to_text(), None).unwrap();
    assert_eq!(says(&p), ["library/No.clip.json", "audio/no.wav"].map(|n| format!("{SCENE}: uses {n}, which does not exist")).into_iter().rev().collect::<Vec<_>>());
}

#[test]
fn check_looks_at_what_instances_set() {
    let d = Dir::new();
    let p = d.project();
    let mut b = Scene::parse(&clip(&[])).unwrap();
    b.settings = serde_json::from_str(r##"[{"name":"color","type":"color","value":"#ffffff"},{"name":"label","type":"text","value":""}]"##).unwrap();
    p.write("library/Button.clip.json", &b.to_text(), None).unwrap();
    let mut s = Scene::new("Menu");
    let button = |name: &str, set: &str| with(Shape { id: name.into(), name: Some(name.into()), ..instance("Button", 0.0) }, set);
    let mut tied = button("okButton", "{}");
    tied.tie = [("set.label", "tone"), ("set.color", "tone"), ("set.sound", "tone")].map(|(a, b)| (a.into(), b.into())).into();
    s.settings = serde_json::from_str(r##"[{"name":"tone","type":"color","value":"#ffffff"}]"##).unwrap();
    s.layers[0].keys[0].shapes = vec![button("playButton", r##"{"colour":"#ff0000","label":"Play"}"##), button("quitButton", r#"{"color":5}"#), tied];
    p.write("scenes/menu.scene.json", &s.to_text(), None).unwrap();
    assert_eq!(says(&p), [
        "scenes/menu.scene.json: okButton sets sound, but Button has no such setting",
        "scenes/menu.scene.json: okButton ties label to tone, which is a color, but in Button it is a text",
        "scenes/menu.scene.json: playButton sets colour, but Button has no such setting",
        "scenes/menu.scene.json: quitButton sets color to 5, but in Button it has to be a colour like #ff8800",
    ]);
}

#[test]
fn check_tells_about_names_that_code_cannot_use() {
    let d = Dir::new();
    let p = d.project();
    let mut b = Scene::parse(&clip(&[])).unwrap();
    b.settings = serde_json::from_str(r#"[{"name":"depth","type":"number","value":1},{"name":"label","type":"text","value":""}]"#).unwrap();
    p.write("library/Button.clip.json", &b.to_text(), None).unwrap();
    let called = |id: &str, name: &str| Shape { id: id.into(), name: Some(name.into()), ..instance("Button", 0.0) };
    let mut s = Scene::new("Menu");
    // One in a group and one on another layer, two that code cannot reach anyhow, and one that never meets its double.
    s.layers.push(strobe_player::Layer::new("layer-2", "Layer 2"));
    s.layers[0].keys[0].shapes = vec![Shape { inside: vec![called("a", "ball")], ..Shape::new("g", Kind::Group, 0.0, 0.0, 9.0, 9.0) }, called("b", "the sun"), called("c", "the sun"), called("d", "play"), called("e", "eye")];
    s.layers[1].keys[0].shapes = vec![called("a", "ball")];
    s.layers[0].keys.push(strobe_player::Key { at: 10, tween: None, shapes: vec![] });
    s.layers[1].keys.push(strobe_player::Key { at: 10, tween: None, shapes: vec![called("e", "eye")] });
    p.write("scenes/menu.scene.json", &s.to_text(), None).unwrap();
    assert_eq!(says(&p), [
        "library/Button.clip.json: The setting depth in Button has the name of something every clip has. Choose another name.",
        "scenes/menu.scene.json: The instance play in menu has the name of something every clip has. Choose another name.",
        "scenes/menu.scene.json: Two instances are called ball on frame 1. Code reaches only the one in front. Give one another name.",
    ]);
}

#[test]
fn a_loop_through_a_setting_is_found() {
    let d = Dir::new();
    let p = d.project();
    let icon = |value: &str| format!(r#"[{{"name":"icon","type":"clip","value":{value}}}]"#);
    let put = |name: &str, c: &Scene| { p.write(&format!("library/{name}.clip.json"), &c.to_text(), None).unwrap(); };
    let lost = |s: &Scene| strobe_core::project::library(&p, s).1;
    put("Star", &Scene::parse(&clip(&[])).unwrap());
    // By its own default.
    put("Card", &slotted(&icon(r#""library/Card.clip.json""#)));
    let s = uses(&p, &["Card"]);
    assert_eq!((says(&p), lost(&s)), (vec!["library/Card.clip.json: is inside itself".to_owned()], vec!["library/Card.clip.json is inside itself".to_owned()]));
    // By what a scene sets.
    put("Card", &slotted(&icon("null")));
    assert_eq!((says(&p), lost(&s)), (vec![], vec![]));
    let mut s = s;
    s.layers[0].keys[0].shapes[0] = with(instance("Card", 0.0), r#"{"icon":"library/Card.clip.json"}"#);
    p.write(SCENE, &s.to_text(), None).unwrap();
    assert_eq!((says(&p).len(), lost(&s).len()), (1, 1));
    // Passed on: the box gives its thing to the card, which shows it.
    let mut thing = Scene::parse(&clip(&[])).unwrap();
    thing.settings = serde_json::from_str(&icon("null").replace("icon", "thing")).unwrap();
    thing.layers[0].keys[0].shapes.push(Shape { tie: [("set.icon".into(), "thing".into())].into(), ..instance("Card", 0.0) });
    put("Box", &thing);
    s.layers[0].keys[0].shapes = vec![with(instance("Box", 0.0), r#"{"thing":"library/Star.clip.json"}"#)];
    p.write(SCENE, &s.to_text(), None).unwrap();
    assert_eq!((says(&p), lost(&s)), (vec![], vec![]));
    s.layers[0].keys[0].shapes = vec![with(instance("Box", 0.0), r#"{"thing":"library/Box.clip.json"}"#)];
    p.write(SCENE, &s.to_text(), None).unwrap();
    assert_eq!((says(&p).len(), lost(&s).len()), (2, 1));
}

#[test]
fn an_instance_is_picked_where_its_pins_and_ties_put_it() {
    let d = Dir::new();
    let p = d.project();
    let mut c = Scene::parse(&clip(&[]).replace(r#""w":50.0"#, r#""w":20.0,"pin":["right"],"tie":{"show":"on_"}"#).replace("\"layers\"", "\"settings\": [{\"name\":\"on_\",\"type\":\"yesno\",\"value\":true}],\n\"layers\"")).unwrap();
    c.resize = strobe_player::Resize::Pins;
    p.write("library/Ball.clip.json", &c.to_text(), None).unwrap();
    let mut s = uses(&p, &["Ball"]);
    let wide = Shape { w: 300.0, ..instance("Ball", 100.0) };
    let hidden = Shape { id: "off".into(), y: 400.0, ..with(wide.clone(), r#"{"on_":false}"#) };
    s.layers[0].keys[0].shapes = vec![wide, hidden];
    p.write(SCENE, &s.to_text(), None).unwrap();
    let mut e = Editor::open(p, SCENE, Default::default()).unwrap();
    // 200 wider, so the bar is at 200 to 220 of it. Stretched, it would be at 0 to 60.
    for ([x, y], want) in [([310.0, 150.0], 1), ([140.0, 150.0], 0), ([330.0, 150.0], 0), ([310.0, 450.0], 0)] {
        drag(&mut e, &[[x, y]; 2]);
        assert_eq!(e.state()["selected"], want, "{x} {y}");
    }
}
