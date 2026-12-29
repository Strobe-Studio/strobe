//! For tests of games with code: clips made in memory, and a game of them.
#![allow(dead_code)]
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use strobe_code::program;
use strobe_core::Project;
use strobe_game::quick::{Game, Out, Trouble};
use strobe_game::{Files, Finger, Id, Input, Prop, Value};
use strobe_player::format::Label;
use strobe_player::strobe_map::TileSet;
use strobe_player::{names, Action, FrameCall, Key, Kind, Layer, Library, Scene, Setting, Shape};

pub const MAIN: &str = "scenes/main.scene.json";

pub struct Memory { pub files: BTreeMap<String, Arc<Scene>>, pub library: Library, pub texts: BTreeMap<String, String>,
    /// Sounds and how long they are.
    pub sounds: BTreeMap<String, f64> }
impl Files for Memory {
    fn scene(&mut self, path: &str) -> Result<Arc<Scene>, String> { self.files.get(path).cloned().ok_or(format!("{path} is not there.")) }
    fn find(&mut self, stem: &str, what: &str) -> Option<String> { names::both(stem, what).into_iter().find(|p| self.files.contains_key(p)) }
    fn library(&mut self, _: &str) -> &Library { &self.library }
    fn text(&mut self, path: &str) -> Result<String, String> { self.texts.get(path).cloned().ok_or(format!("{path} is not there.")) }
    fn tables(&mut self) -> Option<Vec<String>> { Some(self.texts.keys().cloned().collect()) }
    fn sounds(&mut self) -> Vec<String> { self.sounds.keys().cloned().collect() }
    fn sound(&mut self, path: &str, _: u32) -> Result<f64, String> { Ok(self.sounds[path]) }
    fn clips(&mut self) -> Option<Vec<String>> { Some(self.files.keys().filter(|f| f.starts_with("library/")).cloned().collect()) }
}

pub fn path(name: &str) -> String { format!("library/{name}.clip.json") }
pub fn named(clip: &str, name: &str, x: f32) -> Shape { Shape { src: Some(path(clip)), name: Some(name.into()), ..Shape::new(name, Kind::Clip, x, 0.0, 100.0, 100.0) } }
pub fn on(clip: &str) -> Shape { named(clip, &clip.to_lowercase(), 0.0) }
pub fn layer(keys: &[(u32, &[Shape])]) -> Layer { Layer { keys: keys.iter().map(|(at, shapes)| Key { at: *at, tween: None, shapes: shapes.to_vec() }).collect(), ..Layer::new("l", "l") } }
pub fn timeline(length: u32, fps: f32, keys: &[(u32, &[Shape])]) -> Scene { Scene { size: [100.0, 100.0], length, fps, background: String::new(), layers: vec![layer(keys)], ..Scene::new("T") } }
pub fn holding(shapes: &[Shape]) -> Scene { timeline(1, 60.0, &[(1, shapes)]) }
pub fn plain(length: u32) -> Scene { timeline(length, 60.0, &[(1, &[Shape { fill: Some("#ff0000".into()), ..Shape::new("dot", Kind::Rect, 0.0, 0.0, 100.0, 100.0) }])]) }
pub fn labelled(mut c: Scene, labels: &[(u32, &str)]) -> Scene { c.labels = labels.iter().map(|(at, n)| Label { at: *at, name: (*n).into() }).collect(); c }
pub fn calling(mut c: Scene, at: u32, action: Action) -> Scene { c.calls.push(FrameCall { at, action }); c }
pub fn ball() -> Scene { labelled(plain(6), &[(1, "idle"), (4, "squash")]) }
pub fn with_settings(mut c: Scene, settings: Value) -> Scene { c.settings = serde_json::from_value::<Vec<Setting>>(settings).unwrap(); c }

/// Opens a game of clips, scenes and code. Names without a folder are clips. Maps and tile sets are among the code. What else is no .ts
/// there is a table or other data, or in audio/ and music/ how many seconds a sound is long.
pub fn open(files: &[(&str, Scene)], code: &[(&str, &str)]) -> Result<Game, Trouble> {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    struct Temp(PathBuf);
    impl Drop for Temp { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
    let dir = Temp(std::env::temp_dir().join(format!("strobe-game-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed))));
    let put = |path: &str, text: &str| { let p = dir.0.join(path); fs::create_dir_all(p.parent().unwrap()).unwrap(); fs::write(p, text).unwrap(); };
    fs::create_dir_all(&dir.0).unwrap();
    let mut memory = Memory { files: BTreeMap::new(), library: Library::default(), texts: BTreeMap::new(), sounds: BTreeMap::new() };
    for (name, scene) in files {
        scene.check().unwrap();
        let file = if name.starts_with("scenes/") { format!("{name}.scene.json") } else { path(name) };
        put(&file, "{}");
        if file.starts_with("library/") { memory.library.clips.insert(file.clone(), Arc::new(scene.clone())); }
        memory.files.insert(file, Arc::new(scene.clone()));
    }
    if memory.files.values().any(|s| s.texts().next().is_some()) {
        memory.library.styles = strobe_core::project::usual_styles();
        assert!(memory.library.fonts().add(strobe_core::project::FONT.0, strobe_core::project::FONT.1.into()));
    }
    for (path, text) in code { if path.ends_with(".map.yaml") { memory.library.maps.insert((*path).into(), Arc::new(strobe_core::maps::read_map(text).unwrap())); } else if path.ends_with(".tiles.csv") { memory.library.tiles.insert((*path).into(), Arc::new(TileSet::parse(text).unwrap())); } else if path.ends_with(".ts") { put(path, text); } else if path.starts_with("audio/") || path.starts_with("music/") { memory.sounds.insert((*path).into(), text.parse().unwrap()); } else { memory.texts.insert((*path).into(), (*text).into()); } }
    let p = program(&Project::open(dir.0.to_str().unwrap()).unwrap());
    assert_eq!(p.wrong, []);
    Game::open(Box::new(memory), p.modules.into_iter().map(|m| (m.name, m.code)).collect(), p.classes, MAIN, 60)
}
pub fn game(files: &[(&str, Scene)], code: &[(&str, &str)]) -> Game { open(files, code).unwrap() }

pub fn steps(g: &mut Game, n: usize) -> Vec<Out> { (0..n).flat_map(|_| g.step(Input::default())).collect() }
pub fn lines(out: &[Out]) -> Vec<&str> { out.iter().filter_map(|o| if let Out::Line { at, .. } = o { Some(at.says.as_str()) } else { None }).collect() }
/// "library/Ball.ts:12:9 what it says".
pub fn troubles(out: &[Out]) -> Vec<String> { out.iter().filter_map(|o| if let Out::Trouble(t) = o { Some(format!("{}:{}:{} {}", t.path, t.line, t.column, t.says)) } else { None }).collect() }
pub fn child(g: &mut Game, name: &str) -> Id { g.world().child(0, name).unwrap() }
pub fn get(g: &mut Game, name: &str, what: Prop) -> f64 { let id = child(g, name); g.world().get(id, what) }
/// Steps, and nothing may be wrong.
pub fn well(g: &mut Game, n: usize) -> Vec<Out> { let out = steps(g, n); assert_eq!(troubles(&out), [""; 0]); out }
pub fn mouse(down: bool) -> Input { Input { fingers: vec![Finger { x: 50.0, y: 50.0, down, here: true, ..Default::default() }], ..Default::default() } }

/// A class for library/<name>.ts.
pub fn class(name: &str, body: &str) -> String { format!("import {{ Clip }} from \"strobe\";\nexport default class {name} extends Clip {{\n{body}\n}}\n") }
pub fn scene_class(body: &str) -> String { format!("import {{ Scene }} from \"strobe\";\nexport default class Main extends Scene {{\n{body}\n}}\n") }
