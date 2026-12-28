//! A project's files as a running game gets them.
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use strobe_core::{Live, Project};
use strobe_game::{Files, News, World};
use strobe_player::{Kind, Scene, Shape};

const SCENE: &str = "scenes/scene-1.scene.yaml";
const DOT: &str = "library/Dot.clip.json";

struct Dir(PathBuf);
impl Dir {
    /// A project whose scene shows a clip with a drawing in it.
    fn new(name: &str) -> (Dir, Project) {
        let d = std::env::temp_dir().join(format!("strobe-live-{name}-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        let p = Project::create(d.to_str().unwrap()).unwrap();
        p.write("art/dot.svg", &svg(10), None).unwrap();
        p.write(DOT, &with(Shape::art("a", "art/dot.svg", 0.0, 0.0, 50.0, 50.0)), None).unwrap();
        p.write(SCENE, &with(Shape { src: Some(DOT.into()), ..Shape::new("dot", Kind::Clip, 0.0, 0.0, 50.0, 50.0) }), None).unwrap();
        (Dir(d), p)
    }
}
impl Drop for Dir { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }

fn svg(size: u32) -> String { format!(r##"<svg viewBox="0 0 {size} {size}"><path d="M0 0H{size}V{size}H0z" fill="#ff0000"/></svg>"##) }
fn with(s: Shape) -> String {
    let mut scene = Scene::new("Test");
    if scene.layers.is_empty() { scene.layers.push(strobe_player::Layer::new("l", "L")); }
    if scene.layers[0].keys.is_empty() { scene.layers[0].keys.push(strobe_player::Key { at: 1, tween: None, shapes: vec![] }); }
    scene.layers[0].keys[0].shapes.push(s);
    scene.to_text()
}

#[test]
fn a_drawing_changed_outside_is_read_again_at_the_next_start() {
    let (_dir, p) = Dir::new("again");
    let mut first = Live::new(p.clone());
    let (clip, art) = (first.scene(DOT).unwrap(), first.library(SCENE).art["art/dot.svg"].clone());
    assert_eq!(art.size, [10.0, 10.0]);
    p.write("art/dot.svg", &svg(200), None).unwrap();
    // Not while it runs.
    assert!(Arc::ptr_eq(&first.library(SCENE).art["art/dot.svg"], &art));
    let mut second = first.again();
    assert_eq!(second.library(SCENE).art["art/dot.svg"].size, [200.0, 200.0]);
    // What has not changed is not read a second time.
    assert!(Arc::ptr_eq(&second.scene(DOT).unwrap(), &clip));
    assert_eq!(second.problems(), Vec::<String>::new());
    // The same for the clip itself.
    p.write(DOT, &with(Shape::new("b", Kind::Rect, 0.0, 0.0, 5.0, 5.0)), None).unwrap();
    let mut third = second.again();
    assert!(!Arc::ptr_eq(&third.scene(DOT).unwrap(), &clip));
    assert!(third.library(SCENE).art.is_empty());
}

#[test]
fn what_is_broken_is_told_with_its_path() {
    let (_dir, p) = Dir::new("broken");
    let live = Live::new(p.clone());
    p.write(DOT, "{ broken", None).unwrap();
    for _ in 0..2 {
        let mut w = World::open(Box::new(live.again()), SCENE, 60).unwrap();
        let said: Vec<_> = w.news().into_iter().filter_map(|n| if let News::Trouble(t) = n { Some(t) } else { None }).collect();
        assert_eq!(said.len(), 1);
        assert!(said[0].starts_with(DOT), "{said:?}");
    }
    p.write(DOT, &with(Shape::art("a", "art/dot.svg", 0.0, 0.0, 50.0, 50.0)), None).unwrap();
    p.write("art/dot.svg", "<svg", None).unwrap();
    // Each start says it, also when nothing changed since the last.
    for _ in 0..2 {
        let mut files = live.again();
        assert!(files.library(SCENE).art.is_empty());
        assert!(live.problems().iter().any(|t| t.starts_with("art/dot.svg")), "{:?}", live.problems());
    }
    // Nothing is written, whatever happens.
    assert_eq!(p.read("art/dot.svg").unwrap().0, "<svg");
    assert!(live.again().scene("scenes/none.scene.json").unwrap_err().contains("scenes/none.scene.json"));
}
