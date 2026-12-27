//! Buttons, presses and actions without code, with files made in memory.
use std::collections::BTreeMap;
use std::sync::Arc;
use strobe_game::{Files, Finger, From, How, Id, Input, Key as Press, News, Pad, Prop, World};
use strobe_player::format::{Label, hex};
use strobe_player::{names, Action, Art, FrameCall, Key, Kind, Layer, Library, Painter, Play, Scene, Shape};

const MAIN: &str = "scenes/main.scene.json";

struct Memory { files: BTreeMap<String, Arc<Scene>>, library: Library }
impl Files for Memory {
    fn scene(&mut self, path: &str) -> Result<Arc<Scene>, String> { self.files.get(path).cloned().ok_or(format!("{path} is not there.")) }
    fn find(&mut self, stem: &str, what: &str) -> Option<String> { names::both(stem, what).into_iter().find(|p| self.files.contains_key(p)) }
    fn library(&mut self, _: &str) -> &Library { &self.library }
    fn text(&mut self, path: &str) -> Result<String, String> { Err(format!("{path} is not there.")) }
}

fn path(name: &str) -> String { if name.starts_with(char::is_lowercase) { format!("scenes/{name}.scene.json") } else { format!("library/{name}.clip.json") } }
/// Clips have names with a capital, scenes without.
fn memory(files: &[(&str, Scene)]) -> Memory {
    let files: BTreeMap<_, _> = files.iter().map(|(n, c)| (path(n), Arc::new(c.clone()))).collect();
    for f in files.values() { f.check().unwrap(); }
    let mut library = Library { clips: files.iter().map(|(n, c)| (n.clone(), c.clone())).collect(), ..Default::default() };
    library.art.insert("library/disc.svg".into(), Arc::new(Art::parse(r##"<svg viewBox="0 0 100 100"><path d="M50 0L100 50L50 100L0 50Z" fill="#123456"/></svg>"##).unwrap()));
    Memory { files, library }
}
/// 60 steps a second.
fn open(files: &[(&str, Scene)]) -> World { slow(files, 60) }
fn slow(files: &[(&str, Scene)], step: u32) -> World { let mut w = World::open(Box::new(memory(files)), MAIN, step).unwrap(); w.news(); w }

fn on(name: &str, x: f32) -> Shape { Shape { src: Some(path(name)), name: Some(name.to_lowercase()), ..Shape::new(name.to_lowercase(), Kind::Clip, x, 0.0, 100.0, 100.0) } }
fn dot(color: &str) -> Shape { Shape { fill: Some(color.into()), ..Shape::new("dot", Kind::Rect, 0.0, 0.0, 100.0, 100.0) } }
fn layer(id: &str, keys: &[(u32, &[Shape])]) -> Layer { Layer { keys: keys.iter().map(|(at, shapes)| Key { at: *at, tween: None, shapes: shapes.to_vec() }).collect(), ..Layer::new(id, id) } }
/// 60 frames a second.
fn timeline(length: u32, layers: Vec<Layer>) -> Scene { Scene { size: [100.0, 100.0], length, fps: 60.0, background: String::new(), layers, ..Scene::new("T") } }
fn scene(shapes: &[Shape]) -> Scene { Scene { size: [800.0, 100.0], ..timeline(1, vec![layer("l", &[(1, shapes)])]) } }
/// One frame for each label, each in a colour of its own.
fn button(labels: &[&str]) -> Scene {
    const COLORS: [&str; 4] = ["#111111", "#222222", "#333333", "#444444"];
    let keys: Vec<(u32, [Shape; 1])> = (1..).zip(COLORS).take(labels.len()).map(|(at, c)| (at, [dot(c)])).collect();
    let keys: Vec<(u32, &[Shape])> = keys.iter().map(|(at, s)| (*at, &s[..])).collect();
    Scene { labels: (1..).zip(labels).map(|(at, n)| Label { at, name: (*n).into() }).collect(), ..timeline(labels.len() as u32, vec![layer("l", &keys)]) }
}
fn full() -> Scene { button(&["up", "over", "down", "off"]) }
fn call(at: u32, action: Action) -> FrameCall { FrameCall { at, action } }
fn named(n: &str) -> Action { Action::Call(n.into()) }
fn label(l: &str) -> From { From::Label(l.into()) }
fn run() -> How { How { run: true, ..Default::default() } }

fn mouse(x: f32, down: bool) -> Finger { Finger { x, y: 50.0, down, here: true, ..Default::default() } }
fn touch(id: u32, x: f32, down: bool) -> Finger { Finger { id, x, y: 50.0, down, touch: true, here: false } }
fn go(w: &mut World, fingers: &[Finger]) -> Vec<News> { w.step(&Input { fingers: fingers.to_vec(), ..Default::default() }); w.news() }
/// The step's news, and the frame of an instance after it.
fn see(w: &mut World, id: Id, fingers: &[Finger]) -> (Vec<News>, u32) { let n = go(w, fingers); (n, w.get(id, Prop::Frame) as u32) }
fn still(w: &mut World) -> Vec<News> { go(w, &[]) }
fn told(id: Id, name: &str) -> News { News::Call { id, name: name.into(), by: None } }

fn painted(w: &mut World) -> Painter { let mut p = Painter::new(); let [x, y] = w.scene().size; w.paint(&mut p, x, y); p.finish(); p }
fn colors(p: &Painter) -> Vec<String> { let mut c: Vec<_> = p.mesh.vertices.iter().map(|v| hex(v.color)).collect(); c.dedup(); c }

#[test]
fn a_button_shows_its_states_and_tells_them() {
    let b = Shape { press: Some(named("begin")), ..on("Button", 100.0) };
    let mut w = open(&[("main", scene(&[b])), ("Button", full())]);
    let b = w.child(0, "button").unwrap();
    assert_eq!(see(&mut w, b, &[mouse(50.0, false)]), (vec![], 1));
    assert_eq!(see(&mut w, b, &[mouse(150.0, false)]), (vec![News::Over(b)], 2));
    assert_eq!(see(&mut w, b, &[mouse(151.0, false)]), (vec![], 2));
    assert_eq!(see(&mut w, b, &[mouse(150.0, true)]), (vec![], 3));
    assert_eq!(see(&mut w, b, &[]), (vec![], 3));
    // Held and slid off, it shows "over". Letting go there does not press.
    assert_eq!(see(&mut w, b, &[mouse(300.0, true)]), (vec![News::Out(b)], 2));
    assert_eq!(see(&mut w, b, &[mouse(300.0, false)]), (vec![News::Release(b)], 1));
    assert_eq!(see(&mut w, b, &[mouse(150.0, false), mouse(150.0, true)]), (vec![News::Over(b)], 3));
    let press = News::Call { id: 0, name: "begin".into(), by: Some(b) };
    assert_eq!(see(&mut w, b, &[mouse(150.0, false)]), (vec![News::Release(b), News::Press(b), press], 2));
    // Slid off and back on, it is still pressed.
    assert_eq!(see(&mut w, b, &[mouse(150.0, true), mouse(300.0, true), mouse(150.0, true)]), (vec![News::Out(b), News::Over(b)], 3));
    assert_eq!(go(&mut w, &[mouse(150.0, false)])[..2], [News::Release(b), News::Press(b)]);
    // The mouse leaves the window.
    assert_eq!(see(&mut w, b, &[Finger { here: false, ..mouse(150.0, false) }]), (vec![News::Out(b)], 1));
}

#[test]
fn what_went_down_beside_it_does_not_press_it() {
    let mut w = open(&[("main", scene(&[on("Button", 0.0), Shape { id: "two".into(), name: Some("two".into()), ..on("Button", 100.0) }])), ("Button", full())]);
    let (a, b) = (w.child(0, "button").unwrap(), w.child(0, "two").unwrap());
    go(&mut w, &[mouse(300.0, true)]);
    assert_eq!(see(&mut w, a, &[mouse(50.0, true)]), (vec![News::Over(a)], 2));
    assert_eq!(see(&mut w, a, &[mouse(50.0, false)]), (vec![], 2));
    // While one is held, another does not react until it is let go.
    go(&mut w, &[mouse(50.0, true)]);
    assert_eq!(see(&mut w, b, &[mouse(150.0, true)]), (vec![News::Out(a)], 1));
    assert_eq!(see(&mut w, b, &[mouse(150.0, false)]), (vec![News::Release(a), News::Over(b)], 2));
}

#[test]
fn a_press_within_one_step_is_not_lost() {
    let mut w = open(&[("main", scene(&[on("Button", 0.0)])), ("Button", full())]);
    let pressed = vec![News::Over(1), News::Release(1), News::Press(1)];
    assert_eq!(see(&mut w, 1, &[mouse(50.0, true), mouse(50.0, false)]), (pressed.clone(), 2));
    assert_eq!(go(&mut w, &[mouse(50.0, true), mouse(50.0, false), mouse(50.0, true), mouse(50.0, false)]), [&pressed[1..], &pressed[1..]].concat());
}

#[test]
fn a_finger_has_no_over() {
    let mut w = open(&[("main", scene(&[on("Button", 0.0)])), ("Button", full())]);
    assert_eq!(see(&mut w, 1, &[touch(1, 50.0, true)]), (vec![], 3));
    // Two fingers on one: it stays down until both are gone.
    assert_eq!(see(&mut w, 1, &[touch(2, 60.0, true)]), (vec![], 3));
    assert_eq!(see(&mut w, 1, &[touch(1, 50.0, false)]), (vec![News::Release(1), News::Press(1)], 3));
    assert_eq!(see(&mut w, 1, &[touch(2, 300.0, true)]), (vec![], 1));
    assert_eq!(see(&mut w, 1, &[touch(2, 300.0, false)]), (vec![News::Release(1)], 1));
    assert_eq!(see(&mut w, 1, &[touch(3, 50.0, true), touch(3, 50.0, false)]), (vec![News::Release(1), News::Press(1)], 1));
}

#[test]
fn states_that_are_missing_are_left_out() {
    let mut w = open(&[("main", scene(&[on("Button", 0.0), on("Plain", 100.0)])), ("Button", button(&["up", "down"])), ("Plain", button(&["up", "over"]))]);
    assert_eq!([mouse(50.0, false), mouse(50.0, true), mouse(50.0, false), mouse(300.0, false)].map(|m| see(&mut w, 1, &[m]).1), [1, 2, 1, 1]);
    assert_eq!([mouse(150.0, false), mouse(150.0, true), mouse(150.0, false), mouse(300.0, false)].map(|m| see(&mut w, 2, &[m]).1), [2, 2, 2, 1]);
    // A finger that presses one without "down" does not make it show "over".
    assert_eq!(see(&mut w, 2, &[touch(1, 150.0, true)]).1, 1);
}

#[test]
fn the_front_one_reacts() {
    let front = Shape { id: "front".into(), name: Some("front".into()), ..on("Button", 50.0) };
    let glass = Shape { name: Some("glass".into()), ..on("Glass", 0.0) };
    let mut w = open(&[("main", scene(&[on("Button", 0.0), front, glass])), ("Button", full()), ("Glass", timeline(1, vec![layer("l", &[(1, &[dot("#ffffff")])])]))]);
    let (back, front, glass) = (w.child(0, "button").unwrap(), w.child(0, "front").unwrap(), w.child(0, "glass").unwrap());
    // What lies over them does not react, so it lets the mouse through.
    assert_eq!(go(&mut w, &[mouse(75.0, false)]), [News::Over(front)]);
    w.set(back, Prop::Depth, 2.0).unwrap();
    w.set(front, Prop::Depth, 1.0).unwrap();
    // The mouse stands still, and still notices.
    assert_eq!(still(&mut w), [News::Out(front), News::Over(back)]);
    // Once code listens, it does react, but shows nothing else.
    w.listen(glass, true);
    assert_eq!(see(&mut w, glass, &[]), (vec![News::Out(back), News::Over(glass)], 1));
    w.listen(glass, false);
    assert_eq!(still(&mut w), [News::Over(back)]);
    // Those that cannot be seen do not.
    w.set(back, Prop::Visible, 0.0).unwrap();
    assert_eq!(still(&mut w), [News::Out(back), News::Over(front)]);
    w.set(front, Prop::Alpha, 0.0).unwrap();
    assert_eq!(still(&mut w), [News::Out(front)]);
    // One that is taken away while it is held is forgotten.
    let mut w = open(&[("main", Scene { length: 4, layers: vec![layer("l", &[(1, &[on("Button", 0.0)]), (3, &[])])], ..scene(&[]) }), ("Button", full())]);
    assert_eq!(go(&mut w, &[mouse(50.0, true)]), [News::Over(1)]);
    assert_eq!(still(&mut w), [News::Gone(1)]);
    assert_eq!(go(&mut w, &[mouse(50.0, false)]), []);
}

#[test]
fn behind_an_open_menu_nothing_reacts() {
    let menu = Scene { menu: true, ..timeline(1, vec![layer("l", &[(1, &[Shape { w: 50.0, ..on("Ok", 0.0) }])])]) };
    let mut w = open(&[("main", scene(&[on("Menu", 100.0), on("Button", 0.0)])), ("Menu", menu), ("Button", full()), ("Ok", full())]);
    let (menu, b) = (w.child(0, "menu").unwrap(), w.child(0, "button").unwrap());
    let ok = w.child(menu, "ok").unwrap();
    // Also when it lies in front, or beside it.
    assert_eq!(go(&mut w, &[mouse(50.0, false)]), []);
    assert_eq!(go(&mut w, &[mouse(125.0, false)]), [News::Over(ok)]);
    assert_eq!(go(&mut w, &[mouse(175.0, false)]), [News::Out(ok)]);
    w.set(menu, Prop::Visible, 0.0).unwrap();
    assert_eq!(go(&mut w, &[mouse(125.0, false)]), []);
    assert_eq!(go(&mut w, &[mouse(50.0, false)]), [News::Over(b)]);
    w.set(menu, Prop::Visible, 1.0).unwrap();
    assert_eq!(still(&mut w), [News::Out(b)]);
}

#[test]
fn what_is_inside_other_things_is_found() {
    // Turned, stretched, in a group, and cut off by an ellipse that holds it.
    let turned = Shape { inside: vec![on("Button", 0.0)], view: Some([200.0, 100.0]), rot: 90.0, ..Shape::new("g", Kind::Group, 100.0, 0.0, 100.0, 100.0) };
    let window = Shape { inside: vec![Shape { id: "cut".into(), name: Some("cut".into()), ..on("Button", 0.0) }], fill: Some("#ffffff".into()), ..Shape::new("e", Kind::Ellipse, 300.0, 0.0, 100.0, 100.0) };
    let mut w = open(&[("main", scene(&[turned, window])), ("Button", full())]);
    let (a, cut) = (w.child(0, "button").unwrap(), w.child(0, "cut").unwrap());
    let at = |x, y| [Finger { y, ..mouse(x, false) }];
    // The left half, turned to the right, is the upper half.
    assert_eq!(go(&mut w, &at(150.0, 25.0)), [News::Over(a)]);
    assert_eq!(go(&mut w, &at(150.0, 75.0)), [News::Out(a)]);
    assert_eq!(go(&mut w, &at(350.0, 50.0)), [News::Over(cut)]);
    assert_eq!(go(&mut w, &at(303.0, 3.0)), [News::Out(cut)]);
    // A drawing counts where it is painted, also in a group, and one in a clip in the button.
    let art = Shape::art("a", "library/disc.svg", 0.0, 0.0, 100.0, 100.0);
    let group = Shape { inside: vec![art], ..Shape::new("g", Kind::Group, 0.0, 0.0, 100.0, 100.0) };
    let disc = Scene { labels: full().labels[..1].to_vec(), ..timeline(1, vec![layer("l", &[(1, &[group])])]) };
    let holder = Scene { labels: full().labels[..1].to_vec(), ..timeline(1, vec![layer("l", &[(1, &[Shape { w: 50.0, ..on("Picture", 0.0) }])])]) };
    let picture = Scene { labels: vec![], ..disc.clone() };
    let mut w = open(&[("main", scene(&[on("Disc", 0.0), on("Holder", 200.0)])), ("Disc", disc), ("Holder", holder), ("Picture", picture)]);
    let (disc, holder) = (w.child(0, "disc").unwrap(), w.child(0, "holder").unwrap());
    assert_eq!(go(&mut w, &at(50.0, 50.0)), [News::Over(disc)]);
    assert_eq!(go(&mut w, &at(3.0, 3.0)), [News::Out(disc)]);
    assert_eq!(go(&mut w, &at(225.0, 50.0)), [News::Over(holder)]);
    assert_eq!(go(&mut w, &at(275.0, 50.0)), [News::Out(holder)]);
}

#[test]
fn a_layer_called_hit_sets_the_area_and_is_not_drawn() {
    let area = Shape { fill: None, ..Shape::new("area", Kind::Rect, -50.0, 0.0, 200.0, 100.0) };
    let mut b = full();
    // Only the first frame has a drawing on it: that one counts for all.
    b.layers.push(layer("hit", &[(1, &[Shape { fill: Some("#ff00ff".into()), ..area.clone() }]), (2, &[])]));
    let mut w = open(&[("main", scene(&[on("Button", 100.0)])), ("Button", b.clone())]);
    for (x, frame) in [(60.0, 2), (240.0, 2), (260.0, 1)] { assert_eq!(see(&mut w, 1, &[mouse(x, false)]).1, frame, "{x}"); }
    let game = painted(&mut w);
    assert_eq!(colors(&game), ["#111111"]);
    assert!(game.mesh.vertices.iter().all(|v| (100.0..=200.0).contains(&v.pos[0])));
    // In a film neither, as an instance and as the scene itself. Whoever edits the clip sees it.
    let library = memory(&[("Button", b.clone())]).library;
    let film = |draw: &dyn Fn(&mut Painter)| { let mut p = Painter::new(); p.begin([0.0; 2], 1.0); draw(&mut p); colors(&p) };
    assert_eq!(film(&|p| p.scene(&scene(&[on("Button", 0.0)]), 1, &library)), ["#111111"]);
    assert_eq!(film(&|p| p.scene(&b, 1, &library)), ["#111111"]);
    assert_eq!(film(&|p| p.edited(&b, strobe_player::Now { frame: 1, passed: 0, fps: 60.0 }, &library)), ["#111111", "#ff00ff"]);
    // Its outline counts without paint and on a hidden layer, and a smaller one makes the area smaller.
    b.layers[1] = Layer { hidden: true, ..layer("hit", &[(1, &[Shape { x: 0.0, w: 10.0, ..area }])]) };
    let mut w = open(&[("main", scene(&[on("Button", 100.0)])), ("Button", b)]);
    for (x, frame) in [(105.0, 2), (150.0, 1)] { assert_eq!(see(&mut w, 1, &[mouse(x, false)]).1, frame, "{x}"); }
}

#[test]
fn switched_off_it_tells_nothing() {
    let off = |name, x| Shape { off: true, ..on(name, x) };
    let mut w = open(&[("main", scene(&[off("Button", 0.0), off("Plain", 100.0)])), ("Button", full()), ("Plain", button(&["up", "over", "down"]))]);
    assert_eq!((w.get(1, Prop::Off), w.get(1, Prop::Frame), colors(&painted(&mut w))), (1.0, 4.0, vec!["#444444".into(), "#11111180".into()]));
    for x in [50.0, 150.0] { assert_eq!(go(&mut w, &[mouse(x, true), mouse(x, false)]), []); }
    assert_eq!(colors(&painted(&mut w)), ["#444444", "#11111180"]);
    // On again under the mouse.
    w.set(2, Prop::Off, 0.0).unwrap();
    assert_eq!(see(&mut w, 2, &[]), (vec![News::Over(2)], 2));
    // Off while it is held: nothing is told any more.
    go(&mut w, &[mouse(150.0, true)]);
    w.set(2, Prop::Off, 1.0).unwrap();
    assert_eq!(colors(&painted(&mut w)), ["#444444", "#11111180"]);
    assert_eq!(see(&mut w, 2, &[mouse(150.0, false)]), (vec![], 1));
    // The timeline can do it too.
    let mut w = open(&[("main", Scene { length: 9, layers: vec![layer("l", &[(1, &[on("Button", 0.0)]), (3, &[off("Button", 0.0)]), (5, &[on("Button", 0.0)])])], ..scene(&[]) }), ("Button", full())]);
    assert_eq!((0..5).map(|_| see(&mut w, 1, &[]).1).collect::<Vec<_>>(), [1, 4, 4, 1, 1]);
}

#[test]
fn a_press_does_its_action() {
    let act = |id: &str, x, a| Shape { id: id.into(), name: Some(id.into()), press: Some(a), ..on("Button", x) };
    let inner = Scene { size: [800.0, 100.0], labels: vec![Label { at: 1, name: "shut".into() }, Label { at: 5, name: "open".into() }], ..timeline(9, vec![layer("l", &[(1, &[
        act("stop", 0.0, Action::Stop(true)), act("play", 100.0, Action::Play("open".into())), act("goto", 200.0, Action::Goto("open".into())),
        act("sound", 300.0, Action::Sound("click".into())), act("link", 400.0, Action::Link("https://example.com".into())), act("wrong", 500.0, Action::Play("opne".into()))])])]) };
    let mut w = open(&[("main", scene(&[Shape { w: 800.0, ..on("Panel", 0.0) }])), ("Panel", inner), ("Button", full())]);
    let panel = w.child(0, "panel").unwrap();
    let mut click = |x: f32| { let news = go(&mut w, &[mouse(x, true), mouse(x, false)]); let f = w.get(panel, Prop::Frame); still(&mut w); (news.last().cloned().unwrap(), f, w.get(panel, Prop::Frame)) };
    let id = |n: u32| News::Press(panel + n);
    assert_eq!(click(50.0), (id(1), 1.0, 1.0));
    // The step in which it is pressed is its first.
    assert_eq!(click(150.0), (id(2), 6.0, 7.0));
    assert_eq!(click(250.0), (id(3), 5.0, 5.0));
    assert_eq!(click(350.0).0, News::Sound { name: "click".into(), volume: 1.0 });
    assert_eq!(click(450.0).0, News::Link("https://example.com".into()));
    assert_eq!(click(550.0).0, News::Trouble("library/Panel.clip.json has no label \"opne\". It has shut and open.".into()));
}

#[test]
fn a_press_opens_another_scene() {
    let b = |to: &str| Shape { press: Some(Action::Goto(to.into())), ..on("Button", 0.0) };
    let mut w = open(&[("main", scene(&[b("level-1")])), ("level-1", scene(&[on("Ball", 100.0), b("nowhere")])), ("Button", full()), ("Ball", timeline(3, vec![layer("l", &[(1, &[dot("#ff0000")])])]))]);
    let news = go(&mut w, &[mouse(50.0, true), mouse(50.0, false)]);
    let new = |id, name: &str| News::New { id, file: path(name), holder: 0, name: Some(name.to_lowercase()) };
    assert_eq!(news, [News::Over(1), News::Release(1), News::Press(1), News::Scene("level-1".into()), News::Gone(1), News::Gone(0),
        News::New { id: 0, file: "scenes/level-1.scene.json".into(), holder: 0, name: None }, new(2, "Ball"), new(3, "Button")]);
    assert_eq!((w.file(), w.children(0), w.get(1, Prop::W)), ("scenes/level-1.scene.json", vec![2, 3], 0.0));
    // The mouse is still where it was. A scene that is not there leaves this one as it is.
    assert_eq!(still(&mut w), [News::Over(3)]);
    let news = go(&mut w, &[mouse(50.0, true), mouse(50.0, false)]);
    assert_eq!(news[2..], [News::Scene("nowhere".into()), News::Trouble("scenes/nowhere.scene.json is not there.".into())]);
    assert_eq!((w.children(0), w.get(2, Prop::Frame)), (vec![2, 3], 3.0));
}

/// A clip of 9 frames with calls, in a scene of its own.
fn calls(calls: Vec<FrameCall>, labels: &[(u32, &str)]) -> [(&'static str, Scene); 2] {
    let labels = labels.iter().map(|(at, n)| Label { at: *at, name: (*n).into() }).collect();
    [("main", scene(&[on("Ball", 0.0)])), ("Ball", Scene { calls, labels, ..timeline(9, vec![layer("l", &[(1, &[dot("#ff0000")])])]) })]
}

#[test]
fn frames_call_when_the_timeline_comes_to_them() {
    let every = || (1..=9).map(|n| call(n, named(&format!("f{n}")))).collect::<Vec<_>>();
    let f = |n: u32| told(1, &format!("f{n}"));
    // Frame 1 when it appears, which is told with the first step.
    let mut w = open(&calls(every(), &[]));
    assert_eq!(still(&mut w), [f(1), f(2)]);
    assert_eq!(still(&mut w), [f(3)]);
    // Four frames in each step: none is left out, also round the end.
    let mut w = slow(&calls(every(), &[]), 15);
    assert_eq!([still(&mut w), still(&mut w), still(&mut w)], [vec![f(1), f(2), f(3), f(4), f(5)], vec![f(6), f(7), f(8), f(9)], vec![f(1), f(2), f(3), f(4)]]);
    // The same when code plays it.
    w.play(1, From::Frame(8), run()).unwrap();
    assert_eq!(still(&mut w), [f(8), f(9), f(1), f(2), f(3)]);
    // Jumped over: only the frame it lands on. Standing still: not again.
    w.play(1, From::Frame(7), How::default()).unwrap();
    assert_eq!([still(&mut w), still(&mut w)], [vec![f(7)], vec![]]);
    w.play(1, From::Frame(7), How::default()).unwrap();
    assert_eq!(still(&mut w), []);
    // A clip of one frame stands still.
    let mut one = calls(vec![call(1, named("once"))], &[]);
    one[1].1.length = 1;
    let mut w = open(&one);
    assert_eq!([still(&mut w), still(&mut w)], [vec![told(1, "once")], vec![]]);
    // One that is held comes to no frame, and one that follows does with its holder.
    let mut files = calls(every(), &[]);
    files[0].1 = Scene { length: 30, ..scene(&[Shape { play: Play::Hold, first: 3, ..on("Ball", 0.0) }, Shape { id: "b".into(), play: Play::Follow, ..on("Ball", 0.0) }]) };
    let mut w = open(&files);
    let f = |n: u32| told(2, &format!("f{n}"));
    assert_eq!([still(&mut w), still(&mut w)], [vec![f(1), f(2)], vec![f(3)]]);
    w.play(0, From::Frame(8), run()).unwrap();
    assert_eq!(still(&mut w), [f(8), f(9)]);
}

#[test]
fn a_scene_has_calls_too() {
    let main = Scene { length: 5, calls: vec![call(1, named("start")), call(3, Action::Goto("end".into()))], labels: vec![Label { at: 5, name: "end".into() }], ..scene(&[]) };
    let mut w = open(&[("main", main)]);
    assert_eq!(still(&mut w), [told(0, "start")]);
    still(&mut w);
    assert_eq!((w.get(0, Prop::Frame), w.get(0, Prop::Playing)), (5.0, 0.0));
    // From the last frame on to another scene, once.
    let main = Scene { length: 3, calls: vec![call(3, Action::Goto("next".into()))], ..scene(&[]) };
    let mut w = open(&[("main", main), ("next", scene(&[]))]);
    assert_eq!(still(&mut w), []);
    assert_eq!(still(&mut w)[0], News::Scene("next".into()));
    assert_eq!((still(&mut w), w.file()), (vec![], "scenes/next.scene.json"));
}

#[test]
fn a_call_can_stop_and_turn_the_timeline() {
    let ball = |w: &World| (w.get(1, Prop::Frame) as u32, w.get(1, Prop::Playing) != 0.0);
    // It stops on the frame itself, however many the step would have passed. The others on that frame still run.
    let stop = vec![call(3, named("before")), call(3, Action::Stop(true)), call(3, named("after")), call(4, named("never"))];
    let mut w = slow(&calls(stop, &[]), 10);
    assert_eq!((still(&mut w), ball(&w)), (vec![told(1, "before"), told(1, "after")], (3, false)));
    assert_eq!((still(&mut w), ball(&w)), (vec![], (3, false)));
    // Played on from there, it goes round to it again.
    w.play(1, From::Here, run()).unwrap();
    assert_eq!((still(&mut w), ball(&w)), (vec![told(1, "never")], (9, true)));
    // It goes on in the same step: 1, 2, 3, then 6 and on to 7, 8.
    let play = vec![call(3, Action::Play("run".into())), call(6, named("six")), call(4, named("never"))];
    let mut w = slow(&calls(play, &[(6, "run")]), 15);
    assert_eq!((still(&mut w), ball(&w)), (vec![told(1, "six")], (8, true)));
    // Round and round in its part.
    assert_eq!((still(&mut w), ball(&w)), (vec![told(1, "six")], (8, true)));
    // What is told when code plays a label whose first frame stops it.
    let mut w = open(&calls(vec![call(6, Action::Stop(true)), call(6, Action::Sound("thud".into()))], &[(6, "run")]));
    w.play(1, label("run"), run()).unwrap();
    assert_eq!((still(&mut w), ball(&w)), (vec![News::Sound { name: "thud".into(), volume: 1.0 }], (6, false)));
    // A part of a frame is not lost on the way: 24 frames a second, sent back from 5 to 2 each time.
    let mut files = calls(vec![call(5, Action::Play("run".into()))], &[(2, "run")]);
    files[1].1.fps = 24.0;
    let mut w = open(&files);
    for _ in 0..600 { still(&mut w); }
    // 240 frames: 4 to come to 5, which is 2 at once, and then each 3 the same.
    assert_eq!(ball(&w), (2 + (240 - 4) % 3, true));
    // A label that is not there is told once.
    let mut w = open(&calls(vec![call(2, Action::Play("walk".into()))], &[(1, "run")]));
    assert_eq!((still(&mut w), (0..30).flat_map(|_| still(&mut w)).count()), (vec![News::Trouble("library/Ball.clip.json has no label \"walk\". It has run.".into())], 0));
}

#[test]
fn calls_that_go_round_without_end_are_told() {
    let mut w = open(&calls(vec![call(5, Action::Play("b".into())), call(9, Action::Play("a".into()))], &[(5, "a"), (9, "b")]));
    let news: Vec<News> = (0..20).flat_map(|_| still(&mut w)).collect();
    assert_eq!(news, [News::Trouble("library/Ball.clip.json: frame 5 and frame 9 send it back and forth without end.".into())]);
    assert_eq!(w.get(1, Prop::Playing), 0.0);
    // Sent to the frame it is on, it just goes on from there.
    let mut w = open(&calls(vec![call(5, Action::Play("a".into()))], &[(5, "a")]));
    let news: Vec<News> = (0..20).flat_map(|_| still(&mut w)).collect();
    assert_eq!((news, w.get(1, Prop::Playing)), (vec![], 1.0));
}

#[test]
fn keys_do_nothing_yet() {
    let mut w = open(&[("main", scene(&[on("Button", 0.0)])), ("Button", full())]);
    w.step(&Input { keys_down: vec![Press::Enter, Press::Tab], keys_up: vec![Press::Enter], typed: "a".into(), pads: vec![Pad { buttons: 1, ..Default::default() }], ..Default::default() });
    assert_eq!((w.news(), w.get(1, Prop::Frame)), (vec![], 1.0));
    assert_eq!(Press::ALL.len(), 48);
    for k in Press::ALL { assert_eq!(Press::parse(k.word()), Some(*k)); }
    assert_eq!((Press::parse("7"), Press::parse("arrowleft")), (Some(Press::N7), None));
}

#[test]
fn the_same_input_gives_the_same_news() {
    let files = [("main", scene(&[on("Button", 0.0), on("Ball", 100.0)])), ("Button", full()), calls((1..=9).map(|n| call(n, named("hop"))).collect(), &[])[1].clone()];
    let play = || { let mut w = open(&files); (0..500u32).flat_map(|n| go(&mut w, &[mouse((n * 37 % 300) as f32, n % 5 < 2), touch(1, (n * 53 % 300) as f32, n % 7 < 3)])).collect::<Vec<_>>() };
    assert!(play().len() > 500);
    assert_eq!(play(), play());
}
