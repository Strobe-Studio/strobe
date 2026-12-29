//! A running game, with files made in memory.
use serde_json::json;
use std::cell::Cell;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::Arc;
use strobe_game::{Files, From, How, Id, Input, News, Prop, Value, World};
use strobe_player::format::{Label, find, hex};
use strobe_player::play::{self, Place};
use strobe_player::{names, Ease, Edge, Key, Kind, Layer, Library, Now, Painter, Play, Resize, Scene, Shape, Values};

const MAIN: &str = "scenes/main.scene.json";

/// Files in memory. The library of each has all of them, but for those in "apart", which only their own has.
struct Memory { files: BTreeMap<String, Arc<Scene>>, libraries: BTreeMap<String, Library>, reads: Rc<Cell<u32>> }
impl Files for Memory {
    fn scene(&mut self, path: &str) -> Result<Arc<Scene>, String> { self.reads.set(self.reads.get() + 1); self.files.get(path).cloned().ok_or(format!("{path} is not there.")) }
    fn find(&mut self, stem: &str, what: &str) -> Option<String> { names::both(stem, what).into_iter().find(|p| self.files.contains_key(p)) }
    fn library(&mut self, path: &str) -> &Library { &self.libraries[path] }
    fn text(&mut self, path: &str) -> Result<String, String> { Err(format!("{path} is not there.")) }
}

fn path(name: &str) -> String { format!("library/{name}.clip.json") }
fn library(clips: &[(&str, Scene)]) -> Library {
    let mut l = Library::default();
    for (n, c) in clips { l.clips.insert(path(n), Arc::new(c.clone())); }
    l
}
fn files(scene: &Scene, clips: &[(&str, Scene)]) -> Memory {
    let files: BTreeMap<_, _> = clips.iter().map(|(n, c)| (path(n), Arc::new(c.clone()))).chain([(MAIN.to_owned(), Arc::new(scene.clone()))]).collect();
    for f in files.values() { f.check().unwrap(); }
    Memory { libraries: files.keys().map(|f| (f.clone(), library(clips))).collect(), files, reads: Default::default() }
}
fn open(scene: &Scene, clips: &[(&str, Scene)], step: u32) -> World { World::open(Box::new(files(scene, clips)), MAIN, step).unwrap() }

fn on(name: &str) -> Shape { Shape { src: Some(path(name)), name: Some(name.to_lowercase()), ..Shape::new(name.to_lowercase(), Kind::Clip, 0.0, 0.0, 100.0, 100.0) } }
fn layer(id: &str, keys: &[(u32, &[Shape])]) -> Layer { Layer { keys: keys.iter().map(|(at, shapes)| Key { at: *at, tween: None, shapes: shapes.to_vec() }).collect(), ..Layer::new(id, id) } }
fn timeline(length: u32, fps: f32, layers: Vec<Layer>) -> Scene { Scene { size: [100.0, 100.0], length, fps, background: String::new(), layers, ..Scene::new("T") } }
fn dot(color: &str) -> Shape { Shape { fill: Some(color.into()), ..Shape::new("dot", Kind::Rect, 0.0, 0.0, 100.0, 100.0) } }
fn plain(length: u32, fps: f32) -> Scene { timeline(length, fps, vec![layer("l", &[(1, &[dot("#ff0000")])])]) }
fn labelled(mut c: Scene, labels: &[(u32, &str)]) -> Scene { c.labels = labels.iter().map(|(at, n)| Label { at: *at, name: (*n).into() }).collect(); c }
fn ball() -> Scene { labelled(plain(6, 60.0), &[(1, "idle"), (4, "squash")]) }

fn frame(w: &World, id: Id) -> u32 { w.get(id, Prop::Frame) as u32 }
fn steps(w: &mut World, n: usize) { for _ in 0..n { w.step(&Input::default()); } }
fn run() -> How { How { run: true, ..Default::default() } }
fn label(l: &str) -> From { From::Label(l.into()) }

/// The frames of all instances, outer before inner, back to front.
fn living(w: &World, id: Id, out: &mut Vec<(String, u32)>) {
    for c in w.children(id) { out.push((w.get(c, Prop::X).to_string(), frame(w, c))); living(w, c, out); }
}
/// The same for a film.
fn film(shapes: &[(Shape, Place)], l: &Library, out: &mut Vec<(String, u32)>) {
    for (s, place) in shapes {
        if s.kind == Kind::Clip {
            let clip = &l.clips[s.src.as_ref().unwrap()];
            out.push(((s.x as f64 + s.w as f64 / 2.0).to_string(), play::inside(s, clip, place.layer, place.now).frame));
            film(&play::open(s, l, *place, &Values::new()).unwrap().shapes, l, out);
        }
        let inside: Vec<_> = s.inside.iter().map(|s| (s.clone(), *place)).collect();
        film(&inside, l, out);
    }
}

fn picture(p: &Painter) -> (Vec<([f32; 2], [f32; 4], [f32; 3])>, Vec<u32>, Vec<strobe_player::Step>) {
    (p.mesh.vertices.iter().map(|v| (v.pos, v.color, v.grad)).collect(), p.mesh.indices.clone(), p.steps.clone())
}
fn painted(w: &mut World) -> Painter { let mut p = Painter::new(); let [x, y] = w.scene().size; w.paint(&mut p, x, y); p.finish(); p }
/// The colours of the shapes as drawn, back to front.
fn colors(w: &mut World) -> Vec<String> { let mut c: Vec<_> = painted(w).mesh.vertices.iter().map(|v| hex(v.color)).collect(); c.dedup(); c }

#[test]
fn each_timeline_keeps_its_own_speed() {
    let scene = timeline(100_000, 24.0, vec![layer("l", &[(1, &[on("Slow")])])]);
    let mut w = open(&scene, &[("Slow", plain(100_000, 12.0))], 60);
    let slow = w.child(0, "slow").unwrap();
    steps(&mut w, 60);
    assert_eq!((frame(&w, 0), frame(&w, slow)), (25, 13));
    steps(&mut w, 5940);
    assert_eq!((frame(&w, 0), frame(&w, slow)), (2401, 1201));
    // One that code plays is as exact, and so is what is in a scene that stands.
    w.play(slow, From::Frame(1), run()).unwrap();
    w.stop(0);
    steps(&mut w, 6000);
    assert_eq!((frame(&w, 0), frame(&w, slow)), (2401, 1201));
}

/// Own, follow, hold, once, parts, groups, several keys, fading in and out, and clips in clips, which play
/// these numbers of frames a second.
fn everything([deep, outer, six]: [f32; 3]) -> (Scene, Vec<(&'static str, Scene)>) {
    let at = |s: Shape, id: &str, x: f32| Shape { id: id.into(), x, ..s };
    let (deep_fps, outer_fps, six) = (deep, outer, plain(6, six));
    let button = labelled(plain(6, 24.0), &[(1, "up"), (3, "over"), (5, "down")]);
    let inner = |x| at(on("Six"), "inner", x);
    let outer = timeline(9, outer_fps, vec![
        layer("always", &[(1, &[inner(1.0)]), (4, &[inner(2.0)])]),
        layer("some", &[(1, &[]), (3, &[at(on("Six"), "late", 3.0)]), (7, &[])]),
        layer("held", &[(1, &[Shape { play: Play::Hold, first: 4, ..at(on("Six"), "held", 4.0) }])])]);
    let deep = timeline(5, deep_fps, vec![layer("l", &[(1, &[at(on("Outer"), "o", 5.0)]), (3, &[at(on("Outer"), "o", 6.0), at(on("Six"), "s", 7.0)])])]);
    let own = |x| at(on("Outer"), "own", x);
    let follow = |x| Shape { play: Play::Follow, ..at(on("Outer"), "follow", x) };
    let group = |inside| Shape { inside, ..Shape::new("group", Kind::Group, 0.0, 0.0, 9.0, 9.0) };
    let mut fades = layer("fades", &[(1, &[]), (11, &[at(on("Six"), "in", 60.0)]), (21, &[])]);
    fades.keys[0].tween = Some(Ease::Linear);
    fades.keys[1].tween = Some(Ease::Smooth);
    let scene = timeline(48, 24.0, vec![
        layer("own", &[(1, &[own(10.0)]), (13, &[own(20.0)]), (30, &[own(30.0)])]),
        layer("follow", &[(1, &[follow(10.0)]), (13, &[follow(20.0)]), (30, &[follow(30.0)])]),
        layer("hold", &[(1, &[Shape { play: Play::Hold, first: 5, ..at(on("Outer"), "hold", 40.0) }]), (20, &[Shape { play: Play::Hold, first: 2, ..at(on("Outer"), "hold", 40.0) }])]),
        layer("once", &[(1, &[Shape { once: true, ..at(on("Outer"), "once", 50.0) }]), (25, &[Shape { once: true, play: Play::Follow, ..at(on("Outer"), "once", 50.0) }]), (40, &[])]),
        layer("from", &[(5, &[Shape { first: 5, ..at(on("Deep"), "from", 55.0) }]), (40, &[])]),
        layer("group", &[(1, &[group(vec![at(on("Deep"), "deep", 70.0), at(on("Button"), "button", 71.0)])]), (31, &[at(on("Deep"), "deep", 72.0)])]),
        fades]);
    (scene, vec![("Six", six), ("Button", button), ("Outer", outer), ("Deep", deep)])
}

#[test]
fn without_code_a_game_shows_what_a_film_shows() {
    // Between two frames of its holder, a clip that is faster shows frames that a film has no time for. So such clips are
    // compared only at steps that end on whole frames of every holder, and slower ones at any.
    for (step, speeds) in [(12, [12.0, 48.0, 24.0]), (12, [12.0, 24.0, 60.0]), (24, [24.0, 48.0, 24.0]), (24, [24.0; 3]), (60, [24.0; 3]), (60, [24.0, 12.0, 6.0]), (7, [12.0, 12.0, 4.0])] {
        let (scene, clips) = everything(speeds);
        let l = library(&clips);
        let mut w = open(&scene, &clips, step);
        for n in 0..=200u32 {
            let passed = n * 24 / step;
            let now = Now { frame: passed % 48 + 1, passed, fps: 24.0 };
            let (mut game, mut want) = (vec![], vec![]);
            living(&w, 0, &mut game);
            film(&play::shown(&scene, now, 0, scene.size, &Values::new()), &l, &mut want);
            assert_eq!(frame(&w, 0), now.frame);
            assert_eq!(game, want, "step {n} of {step} a second, frame {}, clips at {speeds:?}", now.frame);
            let mut p = Painter::new();
            p.begin([0.0; 2], 1.0);
            p.scene_at(&scene, now, &l);
            p.finish();
            assert!(picture(&p) == picture(&painted(&mut w)), "step {n} of {step} a second looks different");
            w.step(&Input::default());
        }
        assert!(w.news().iter().all(|n| !matches!(n, News::Trouble(_))));
    }
}

#[test]
fn a_fast_clip_shows_the_frames_between() {
    let mut w = open(&timeline(48, 12.0, vec![layer("l", &[(1, &[on("Fast")])])]), &[("Fast", plain(100, 60.0))], 60);
    let fast = w.child(0, "fast").unwrap();
    for n in 1..90 { w.step(&Input::default()); assert_eq!(frame(&w, fast), n + 1); }
}

#[test]
fn instances_come_and_go_with_the_timeline() {
    let scene = timeline(20, 24.0, vec![layer("some", &[(1, &[on("Ball")]), (11, &[])]), layer("all", &[(1, &[on("Box")]), (5, &[on("Box")]), (11, &[on("Box")])])]);
    let mut w = open(&scene, &[("Ball", timeline(4, 24.0, vec![layer("l", &[(1, &[on("Box")])])])), ("Box", plain(6, 24.0))], 24);
    let new = |id, name: &str, holder| News::New { id, file: path(name), holder, name: Some(name.to_lowercase()) };
    assert_eq!(w.news(), [News::New { id: 0, file: MAIN.into(), holder: 0, name: None }, new(1, "Ball", 0), new(3, "Box", 1), new(2, "Box", 0)]);
    steps(&mut w, 9);
    assert_eq!((frame(&w, 0), w.news()), (10, vec![]));
    w.step(&Input::default());
    assert_eq!((frame(&w, 0), w.news(), w.children(0)), (11, vec![News::Gone(3), News::Gone(1)], vec![2]));
    // What was known of it is gone too.
    assert_eq!((w.get(1, Prop::X), w.values(1).len(), w.children(1).len(), w.child(0, "ball")), (0.0, 0, 0, None));
    assert!(w.set(1, Prop::X, 1.0).unwrap_err().contains("gone"));
    steps(&mut w, 10);
    assert_eq!((frame(&w, 0), w.news()), (1, vec![new(4, "Ball", 0), new(5, "Box", 4)]));
    assert_eq!((frame(&w, 4), frame(&w, 2)), (1, 20 % 6 + 1));
}

#[test]
fn a_part_plays_once_and_goes_on_with_another() {
    let scene = timeline(1, 24.0, vec![layer("l", &[(1, &[on("Ball")])])]);
    let mut w = open(&scene, &[("Ball", ball())], 60);
    let b = w.child(0, "ball").unwrap();
    steps(&mut w, 4);
    assert_eq!(frame(&w, b), 5);
    w.news();
    let watch = |w: &mut World, n: usize| (0..n).map(|_| { w.step(&Input::default()); (frame(w, b), w.news().len()) }).collect::<Vec<_>>();
    w.play(b, label("squash"), How { run: true, once: true, then: Some("idle".into()) }).unwrap();
    assert_eq!(frame(&w, b), 4);
    assert_eq!(watch(&mut w, 8), [(5, 0), (6, 0), (1, 1), (2, 0), (3, 0), (1, 0), (2, 0), (3, 0)]);
    // A part by itself goes round and round.
    w.play(b, label("squash"), run()).unwrap();
    assert_eq!(watch(&mut w, 4), [(5, 0), (6, 0), (4, 0), (5, 0)]);
    // Once, without another one: it stays on the last frame.
    w.play(b, label("squash"), How { run: true, once: true, then: None }).unwrap();
    steps(&mut w, 3);
    assert_eq!((w.news(), w.get(b, Prop::Playing)), (vec![News::End { id: b, label: Some("squash".into()) }], 0.0));
    assert_eq!(watch(&mut w, 2), [(6, 0), (6, 0)]);
    // From a frame, and from here, it goes through everything. The nearest frame counts.
    w.play(b, From::Frame(3), run()).unwrap();
    assert_eq!(watch(&mut w, 5), [(4, 0), (5, 0), (6, 0), (1, 0), (2, 0)]);
    w.stop(b);
    assert_eq!((watch(&mut w, 2), w.get(b, Prop::Playing)), (vec![(2, 0), (2, 0)], 0.0));
    w.play(b, From::Here, run()).unwrap();
    assert_eq!((watch(&mut w, 2), w.get(b, Prop::Playing)), (vec![(3, 0), (4, 0)], 1.0));
    w.play(b, label("squash"), How::default()).unwrap();
    assert_eq!(watch(&mut w, 2), [(4, 0), (4, 0)]);
    for (from, at) in [(0, 1), (99, 6)] { w.play(b, From::Frame(from), How::default()).unwrap(); assert_eq!(frame(&w, b), at); }
    // As numbers.
    w.set(b, Prop::Frame, 2.0).unwrap();
    assert_eq!(watch(&mut w, 1), [(2, 0)]);
    w.set(b, Prop::Playing, 1.0).unwrap();
    assert_eq!(watch(&mut w, 1), [(3, 0)]);
}

#[test]
fn several_frames_in_one_step_lose_nothing() {
    // 12 frames a step: two of the part are left, then the other part begins and goes round.
    let mut w = open(&timeline(1, 24.0, vec![layer("l", &[(1, &[on("Ball")])])]), &[("Ball", ball())], 5);
    let b = w.child(0, "ball").unwrap();
    w.news();
    w.play(b, label("squash"), How { run: true, once: true, then: Some("idle".into()) }).unwrap();
    w.step(&Input::default());
    assert_eq!((frame(&w, b), w.news()), (1, vec![News::End { id: b, label: Some("squash".into()) }]));
    // An instance that the file plays once ends once as well.
    let mut w = open(&timeline(1, 24.0, vec![layer("l", &[(1, &[Shape { once: true, ..on("Ball") }])])]), &[("Ball", ball())], 60);
    w.news();
    steps(&mut w, 5);
    assert_eq!((frame(&w, 1), w.news()), (6, vec![]));
    steps(&mut w, 30);
    assert_eq!((frame(&w, 1), w.news(), w.get(1, Prop::Playing)), (6, vec![News::End { id: 1, label: None }], 0.0));
}

#[test]
fn what_follows_or_is_held_runs_by_itself_once_played() {
    let holder = timeline(4, 60.0, vec![layer("l", &[(1, &[on("Ball")])])]);
    let scene = timeline(9, 60.0, vec![layer("l", &[(1, &[Shape { play: Play::Hold, ..on("Holder") }, Shape { play: Play::Follow, ..on("Ball") }]), (5, &[Shape { play: Play::Hold, ..on("Holder") }, Shape { play: Play::Follow, ..on("Ball") }])])]);
    let mut w = open(&scene, &[("Ball", ball()), ("Holder", holder)], 60);
    let (held, follows) = (w.child(0, "holder").unwrap(), w.child(0, "ball").unwrap());
    let inner = w.child(held, "ball").unwrap();
    steps(&mut w, 4);
    assert_eq!([held, follows, inner].map(|c| frame(&w, c)), [1, 1, 1]);
    for c in [held, follows] { w.play(c, From::Here, run()).unwrap(); }
    steps(&mut w, 5);
    assert_eq!([held, follows, inner].map(|c| frame(&w, c)), [2, 6, 6]);
    // What is in a clip that stands plays on.
    w.stop(held);
    steps(&mut w, 1);
    assert_eq!([held, inner].map(|c| frame(&w, c)), [2, 1]);
}

#[test]
fn jumping_brings_and_takes_instances_at_once() {
    let scene = timeline(30, 60.0, vec![layer("l", &[(1, &[]), (11, &[on("Ball")]), (21, &[])])]);
    let mut w = open(&scene, &[("Ball", ball())], 60);
    w.news();
    w.play(0, From::Frame(15), run()).unwrap();
    let b = w.child(0, "ball").unwrap();
    // It has just appeared, however long it would have been there.
    assert_eq!((frame(&w, b), w.news().len()), (1, 1));
    steps(&mut w, 2);
    assert_eq!((frame(&w, 0), frame(&w, b)), (17, 3));
    w.play(0, From::Frame(1), How::default()).unwrap();
    assert_eq!((w.news(), w.children(0).len()), (vec![News::Gone(b)], 0));
}

#[test]
fn what_code_sets_stays_until_the_instance_goes() {
    let from = Shape { x: 0.0, pivot: Some([0.0, 0.5]), ..on("Ball") };
    let mut scene = timeline(20, 60.0, vec![layer("l", &[(1, std::slice::from_ref(&from)), (11, &[Shape { x: 100.0, rot: 100.0, ..from.clone() }]), (13, &[])])]);
    scene.layers[0].keys[0].tween = Some(Ease::Linear);
    let mut w = open(&scene, &[("Ball", ball())], 60);
    let b = w.child(0, "ball").unwrap();
    let see = |w: &World, id| [Prop::X, Prop::Y, Prop::W, Prop::Turn, Prop::Scale].map(|p| w.get(id, p).round());
    assert_eq!(see(&w, b), [0.0, 50.0, 100.0, 0.0, 1.0]);
    w.set(b, Prop::X, 7.0).unwrap();
    steps(&mut w, 5);
    assert_eq!(see(&w, b), [7.0, 50.0, 100.0, 50.0, 1.0]);
    // Both sides grow around the pivot, which is on the left here.
    w.set(b, Prop::Scale, 2.0).unwrap();
    assert_eq!((see(&w, b), w.get(b, Prop::H)), ([7.0, 50.0, 200.0, 50.0, 2.0], 200.0));
    w.set(b, Prop::Turn, 0.0).unwrap();
    let xs: Vec<f32> = painted(&mut w).mesh.vertices.iter().flat_map(|v| v.pos).collect();
    assert_eq!((xs.iter().copied().fold(f32::MAX, f32::min), xs.iter().copied().fold(f32::MIN, f32::max)), (-50.0, 207.0));
    steps(&mut w, 15);
    let again = w.child(0, "ball").unwrap();
    assert_ne!(again, b);
    assert_eq!(see(&w, again), [0.0, 50.0, 100.0, 0.0, 1.0]);
}

#[test]
fn alpha_and_visible() {
    let mut scene = timeline(5, 60.0, vec![layer("back", &[(1, &[on("Red")])]), layer("hidden", &[(1, &[dot("#00ff00"), Shape { inside: vec![Shape { id: "other".into(), ..dot("#00ff00") }, on("Blue")], ..Shape::new("g", Kind::Group, 0.0, 0.0, 100.0, 100.0) }])])]);
    scene.layers[1].hidden = true;
    let mut w = open(&scene, &[("Red", plain(1, 24.0)), ("Blue", timeline(1, 24.0, vec![layer("l", &[(1, &[dot("#0000ff")])])]))], 60);
    let (red, blue) = (w.child(0, "red").unwrap(), w.child(0, "blue").unwrap());
    assert_eq!((w.get(blue, Prop::Visible), colors(&mut w)), (0.0, vec!["#ff0000".into()]));
    w.set(blue, Prop::Visible, 1.0).unwrap();
    // Only the instance, not what lies beside it on the hidden layer.
    assert_eq!(colors(&mut w), ["#ff0000", "#0000ff"]);
    w.set(red, Prop::Visible, 0.0).unwrap();
    w.set(blue, Prop::Alpha, 0.5).unwrap();
    assert_eq!(colors(&mut w), ["#0000ff80"]);
    w.set(blue, Prop::Alpha, 7.0).unwrap();
    assert_eq!(w.get(blue, Prop::Alpha), 1.0);
    w.set(0, Prop::Visible, 0.0).unwrap();
    assert!(colors(&mut w).is_empty());
}

fn setting(v: Value) -> Vec<strobe_player::Setting> { serde_json::from_value(v).unwrap() }
fn button() -> Scene {
    let tied = Shape { tie: [("fill".into(), "color".into())].into(), pin: vec![Edge::Left, Edge::Right], ..dot("#000000") };
    let icon = Shape { tie: [("src".into(), "icon".into())].into(), ..on("Star") };
    Scene { settings: setting(json!([{"name":"label","type":"text","value":"Button"},{"name":"color","type":"color","value":"#ffcf3f"},{"name":"icon","type":"clip","value":null}])), resize: Resize::Pins, ..timeline(40, 60.0, vec![layer("l", &[(1, &[tied, icon])])]) }
}

#[test]
fn settings_are_passed_on_at_once() {
    let ok = Shape { tie: [("set.label".into(), "okLabel".into()), ("set.color".into(), "color".into())].into(), ..on("Button") };
    let dialog = Scene { settings: setting(json!([{"name":"okLabel","type":"text","value":"OK"},{"name":"color","type":"color","value":"#0000ff"}])), ..timeline(1, 24.0, vec![layer("l", &[(1, &[ok])])]) };
    let mut scene = timeline(48, 60.0, vec![layer("l", &[(1, &[on("Dialog")])])]);
    scene.settings = setting(json!([{"name":"sky","type":"color","value":"#ffffff"}]));
    scene.layers[0].keys[0].shapes.insert(0, Shape { id: "sky".into(), tie: [("fill".into(), "sky".into())].into(), ..dot("#112233") });
    let mut w = open(&scene, &[("Dialog", dialog), ("Button", button()), ("Star", plain(9, 60.0))], 60);
    let d = w.child(0, "dialog").unwrap();
    let ok = w.child(d, "button").unwrap();
    assert_eq!((w.values(ok)["label"].as_str(), w.values(0)["sky"].as_str()), (Some("OK"), Some("#ffffff")));
    assert_eq!(colors(&mut w), ["#ffffff", "#0000ff"]);
    w.set_value(d, "okLabel", json!("Fine")).unwrap();
    w.set_value(d, "color", json!("#00ff00")).unwrap();
    w.set_value(0, "sky", json!("#00ffff")).unwrap();
    assert_eq!((w.values(ok)["label"].as_str(), w.child(d, "button")), (Some("Fine"), Some(ok)));
    assert_eq!(colors(&mut w), ["#00ffff", "#00ff00"]);
    // What code sets on the inner one itself wins, and stays.
    w.set_value(ok, "label", json!("Mine")).unwrap();
    w.set_value(d, "okLabel", json!("Other")).unwrap();
    steps(&mut w, 60);
    assert_eq!((w.values(ok)["label"].as_str(), w.values(ok)["color"].as_str(), w.values(0)["sky"].as_str()), (Some("Mine"), Some("#00ff00"), Some("#00ffff")));
    // A clip put into a slot begins now, and goes with the setting.
    steps(&mut w, 7);
    w.news();
    w.set_value(ok, "icon", json!(path("Star"))).unwrap();
    let star = w.child(ok, "star").unwrap();
    assert_eq!(frame(&w, star), 1);
    steps(&mut w, 2);
    assert_eq!(frame(&w, star), 3);
    w.set_value(ok, "icon", Value::Null).unwrap();
    assert_eq!((w.news().last(), w.children(ok).len()), (Some(&News::Gone(star)), 0));
}

fn words(id: &str, text: &str, y: f32) -> Shape { Shape { text: Some(text.into()), fill: Some("#000000".into()), ..Shape::new(id, Kind::Text, 0.0, y, 100.0, 30.0) } }

#[test]
fn texts_show_the_settings_as_they_are_now() {
    let number = |name: &str| setting(json!([{"name":name,"type":"number","value":5}]));
    let clip = Scene { settings: number("value"), ..timeline(1, 24.0, vec![layer("l", &[(1, &[words("t", "+{value}", 50.0)])])]) };
    let scene = Scene { settings: number("score"), ..timeline(48, 60.0, vec![layer("l", &[(1, &[words("t", "{score:,}", 0.0), on("Number")])])]) };
    let mut m = files(&scene, &[("Number", clip)]);
    let mut letters = Library { styles: strobe_core::project::usual_styles(), ..Default::default() };
    assert!(letters.fonts().add(strobe_core::project::FONT.0, strobe_core::project::FONT.1.into()));
    letters.names.insert("score".into(), 1.0);
    for l in m.libraries.values_mut() { l.letters_from(&letters); }
    let l = m.libraries[MAIN].clone();
    let mut w = World::open(Box::new(m), MAIN, 60).unwrap();
    let want = |score: &str, value: &str| {
        let mut p = Painter::new();
        p.begin([0.0; 2], 1.0);
        p.shape(&words("t", score, 0.0), &l);
        p.shape(&words("t", value, 50.0), &l);
        p.finish();
        assert!(!p.mesh.vertices.is_empty());
        picture(&p)
    };
    let n = w.child(0, "number").unwrap();
    assert!(picture(&painted(&mut w)) == want("5", "+5"));
    w.set_value(0, "score", json!(12500)).unwrap();
    assert!(picture(&painted(&mut w)) == want("12,500", "+5"));
    w.set_value(n, "value", json!(25.5)).unwrap();
    assert!(picture(&painted(&mut w)) == want("12,500", "+25.5"));
    steps(&mut w, 60);
    assert!(picture(&painted(&mut w)) == want("12,500", "+25.5"));
}

#[test]
fn a_clip_that_only_code_brings_in_is_drawn_from_its_own_library() {
    let scene = timeline(1, 24.0, vec![layer("l", &[(1, &[on("Button")])])]);
    let art = strobe_player::Art::parse(r##"<svg viewBox="0 0 10 10"><path d="M0 0H10V10H0Z" fill="#123456"/></svg>"##).unwrap();
    let star = timeline(1, 24.0, vec![layer("l", &[(1, &[Shape::art("a", "library/a.svg", 0.0, 0.0, 9.0, 9.0)])])]);
    let mut m = files(&scene, &[("Button", button()), ("Star", star)]);
    m.libraries.get_mut(MAIN).unwrap().clips.remove(&path("Star"));
    m.libraries.get_mut(&path("Star")).unwrap().art.insert("library/a.svg".into(), Arc::new(art));
    let mut w = World::open(Box::new(m), MAIN, 60).unwrap();
    w.set_value(1, "icon", json!(path("Star"))).unwrap();
    assert_eq!(colors(&mut w), ["#ffcf3f", "#123456"]);
}

#[test]
fn a_clip_with_pins_is_laid_out_for_the_size_code_gives() {
    let wide = Shape { pin: vec![Edge::Right], w: 10.0, x: 90.0, ..on("Star") };
    let panel = Scene { resize: Resize::Pins, ..timeline(1, 24.0, vec![layer("l", &[(1, &[wide])])]) };
    let mut w = open(&timeline(1, 24.0, vec![layer("l", &[(1, &[on("Panel")])])]), &[("Panel", panel), ("Star", plain(1, 24.0))], 60);
    let p = w.child(0, "panel").unwrap();
    let star = w.child(p, "star").unwrap();
    assert_eq!(w.get(star, Prop::X), 95.0);
    w.set(p, Prop::W, 300.0).unwrap();
    assert_eq!(w.get(star, Prop::X), 295.0);
}

#[test]
fn depth_sorts_those_that_have_one() {
    let color = |c: &str| (timeline(1, 24.0, vec![layer("l", &[(1, &[dot(c)])])]), c.to_owned());
    let (a, b, c, d) = (color("#aa0000"), color("#00bb00"), color("#0000cc"), color("#dddddd"));
    let loose = Shape { id: "loose".into(), ..dot("#eeeeee") };
    let scene = timeline(1, 24.0, vec![layer("one", &[(1, &[on("D"), on("A"), loose])]), layer("two", &[(1, &[on("B"), on("C")])])]);
    let mut w = open(&scene, &[("A", a.0), ("B", b.0), ("C", c.0), ("D", d.0)], 60);
    let [ia, ib, ic, id] = ["a", "b", "c", "d"].map(|n| w.child(0, n).unwrap());
    for (i, depth) in [(ia, 3.0), (ib, 1.0), (ic, 2.0)] { w.set(i, Prop::Depth, depth).unwrap(); }
    assert_eq!((w.children(0), w.get(ia, Prop::Depth)), (vec![id, ib, ic, ia], 3.0));
    assert_eq!(colors(&mut w), ["#dddddd", "#00bb00", "#0000cc", "#aa0000", "#eeeeee"]);
    // Equal ones keep their order.
    for i in [ia, ib, ic] { w.set(i, Prop::Depth, 5.0).unwrap(); }
    assert_eq!(w.children(0), [id, ia, ib, ic]);
}

#[test]
fn of_two_with_one_name_the_front_one_is_found() {
    let twice = Shape { id: "other".into(), ..on("Ball") };
    let w = open(&timeline(1, 24.0, vec![layer("l", &[(1, &[on("Ball"), Shape { inside: vec![twice], ..Shape::new("g", Kind::Group, 0.0, 0.0, 9.0, 9.0) }])])]), &[("Ball", ball())], 60);
    assert_eq!((w.children(0), w.child(0, "ball"), w.child(0, "box")), (vec![1, 2], Some(2), None));
}

#[test]
fn mistakes_are_explained() {
    let gone = Shape { id: "x".into(), ..on("Gone") };
    let scene = timeline(4, 60.0, vec![layer("l", &[(1, &[on("Ball"), on("Button"), gone.clone()]), (3, &[on("Ball"), on("Button")])])]);
    let m = files(&scene, &[("Ball", ball()), ("Button", button())]);
    let reads = m.reads.clone();
    let mut w = World::open(Box::new(m), MAIN, 60).unwrap();
    let (ball, button) = (w.child(0, "ball").unwrap(), w.child(0, "button").unwrap());
    let e = w.play(ball, label("sqash"), run()).unwrap_err();
    assert_eq!(e, "library/Ball.clip.json has no label \"sqash\". It has idle and squash.");
    assert_eq!(w.play(ball, label("idle"), How { then: Some("sqash".into()), ..run() }).unwrap_err(), e);
    assert_eq!(w.play(button, label("up"), run()).unwrap_err(), "library/Button.clip.json has no label \"up\". It has none.");
    assert_eq!(w.set_value(button, "lable", json!("Go")).unwrap_err(), "Button has no setting \"lable\". It has label, color and icon.");
    assert_eq!(w.set_value(button, "label", json!(3)).unwrap_err(), "label takes text, not a number.");
    assert_eq!(w.set_value(button, "color", json!("red")).unwrap_err(), "color takes a colour like #ff8800, not \"red\".");
    for p in [Prop::X, Prop::Y, Prop::W, Prop::H, Prop::Scale, Prop::Turn] { assert_eq!(w.set(0, p, 1.0).unwrap_err(), "A scene cannot be moved. Put the things in a clip and move that."); }
    assert_eq!([Prop::X, Prop::Y, Prop::W, Prop::H].map(|p| w.get(0, p)), [0.0, 0.0, 100.0, 100.0]);
    assert_eq!(w.set(ball, Prop::X, f64::NAN).unwrap_err(), "x has to be a number.");
    // A clip that is not there is told once, though it comes back in every round, and is looked for once.
    steps(&mut w, 40);
    assert_eq!(w.news().into_iter().filter(|n| matches!(n, News::Trouble(_))).collect::<Vec<_>>(), [News::Trouble("library/Gone.clip.json is not there.".into())]);
    assert_eq!(reads.get(), 4);
    assert_eq!(World::open(Box::new(files(&scene, &[])), "scenes/no.scene.json", 60).err().unwrap(), "scenes/no.scene.json is not there.");
}

#[test]
fn a_clip_inside_itself_comes_to_an_end() {
    let mut w = open(&timeline(1, 24.0, vec![layer("l", &[(1, &[on("Loop")])])]), &[("Loop", timeline(1, 24.0, vec![layer("l", &[(1, &[on("Loop")])])]))], 60);
    assert_eq!(w.news().len(), 33);
    steps(&mut w, 3);
    assert!(w.news().is_empty());
}

#[test]
fn a_thing_that_fades_from_one_group_to_another_is_one() {
    let grouped = Shape { inside: vec![on("Ball")], ..Shape::new("g", Kind::Group, 0.0, 0.0, 100.0, 100.0) };
    let mut scene = timeline(20, 60.0, vec![layer("l", &[(1, &[on("Ball")]), (11, &[grouped])])]);
    scene.layers[0].keys[0].tween = Some(Ease::Linear);
    let mut w = open(&scene, &[("Ball", ball())], 60);
    w.news();
    steps(&mut w, 15);
    assert_eq!((w.news(), w.children(0), find(&w.scene().layers[0].keys[1].shapes, "ball").is_some()), (vec![], vec![1], true));
}

#[test]
fn the_same_steps_give_the_same_news() {
    let (scene, clips) = everything([12.0, 30.0, 24.0]);
    let go = || {
        let mut w = open(&scene, &clips, 60);
        for n in 0..1000 {
            w.step(&Input::default());
            if n % 90 == 7 { for c in w.children(0) { w.play(c, From::Frame(n % 5), How { run: true, once: n % 2 == 1, then: None }).unwrap(); } }
        }
        let mut frames = vec![];
        living(&w, 0, &mut frames);
        (w.news(), frames)
    };
    let one = go();
    assert!(one.0.len() > 200);
    assert_eq!(one, go());
}

#[test]
fn the_example_looks_the_same() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/first-bounce/scenes/first-bounce.scene.yaml")).unwrap();
    let scene = strobe_core::scene_text::read("a.yaml", &text).unwrap();
    let mut w = open(&scene, &[], 60);
    steps(&mut w, 20);
    assert_eq!(frame(&w, 0), 9);
    let mut p = Painter::new();
    p.begin([0.0; 2], 1.0);
    p.scene(&scene, 9, &Library::default());
    p.finish();
    assert!(!p.mesh.vertices.is_empty() && picture(&p) == picture(&painted(&mut w)));
    // In a room of another form it is in the middle.
    w.paint(&mut p, 2560.0, 2000.0);
    let ground = p.mesh.vertices[..4].iter().map(|v| v.pos).fold([f32::MAX, f32::MIN], |m, [_, y]| [m[0].min(y), m[1].max(y)]);
    assert_eq!(ground, [1120.0 + 280.0, 1440.0 + 280.0]);
}

/// Says how long a step takes: cargo test --release -p strobe-game -- --nocapture thousand
#[test]
fn a_thousand_instances() {
    let many: Vec<Shape> = (0..1000).map(|i| Shape { id: format!("s{i}"), x: i as f32, ..on(if i % 2 == 0 { "Ball" } else { "Holder" }) }).collect();
    let far: Vec<Shape> = many.iter().map(|s| Shape { y: 500.0, ..s.clone() }).collect();
    let mut scene = timeline(48, 24.0, vec![layer("l", &[(1, &many), (40, &far)])]);
    scene.layers[0].keys[0].tween = Some(Ease::Linear);
    let holder = timeline(12, 24.0, vec![layer("l", &[(1, &[dot("#ff0000")])])]);
    let mut w = open(&scene, &[("Ball", ball()), ("Holder", holder)], 60);
    let (start, mut worst) = (std::time::Instant::now(), 0.0f64);
    for _ in 0..600 { let t = std::time::Instant::now(); w.step(&Input::default()); worst = worst.max(t.elapsed().as_secs_f64() * 1000.0); }
    println!("1,000 instances: {:.3} ms a step, {worst:.3} ms at most", start.elapsed().as_secs_f64() * 1000.0 / 600.0);
    assert_eq!(w.children(0).len(), 1000);
}
