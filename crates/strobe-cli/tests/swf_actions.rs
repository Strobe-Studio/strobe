//! The actions a frame ran on its own become calls, or a note when they are too complicated. Plan 594.
use std::path::PathBuf;
use std::process::{Command, Output};
use strobe_player::{Action, Play, Scene, Shape, tween::shapes_at};
use swf::avm1::{
    types::{Action as Avm, GotoFrame, GotoLabel, If, Value},
    write::Writer,
};
use swf::{FillStyle, Fixed8, Fixed16, Matrix, PlaceObject, PlaceObjectAction, Point, PointDelta, Rectangle, ShapeRecord, ShapeStyles, SwfStr, Tag, Twips};

// --- Making a movie -----------------------------------------------------------------

fn tw(n: f64) -> Twips { Twips::from_pixels(n) }
fn at(x: f64, y: f64) -> Matrix { mat([1.0, 0.0, 0.0, 1.0, x, y]) }
fn mat(m: [f64; 6]) -> Matrix { Matrix { a: Fixed16::from_f64(m[0]), b: Fixed16::from_f64(m[1]), c: Fixed16::from_f64(m[2]), d: Fixed16::from_f64(m[3]), tx: tw(m[4]), ty: tw(m[5]) } }
fn bounds(b: [f64; 4]) -> Rectangle<Twips> { Rectangle { x_min: tw(b[0]), y_min: tw(b[1]), x_max: tw(b[0] + b[2]), y_max: tw(b[1] + b[3]) } }
const SHOW: Tag<'static> = Tag::ShowFrame;
fn exports(all: &[(u16, &'static str)]) -> Tag<'static> { Tag::ExportAssets(all.iter().map(|(id, n)| swf::ExportedAsset { id: *id, name: SwfStr::from_utf8_str(n) }).collect()) }
fn sprite(id: u16, tags: Vec<Tag<'static>>) -> Tag<'static> { Tag::DefineSprite(swf::Sprite { id, num_frames: tags.iter().filter(|t| matches!(t, Tag::ShowFrame)).count() as u16, tags }) }

fn movie(tags: &[Tag]) -> Vec<u8> {
    let head = swf::Header { compression: swf::Compression::None, version: 8, stage_size: bounds([0.0, 0.0, 550.0, 400.0]), frame_rate: Fixed8::from_f32(24.0), num_frames: tags.iter().filter(|t| matches!(t, Tag::ShowFrame)).count() as u16 };
    let mut out = vec![];
    swf::write_swf(&head, tags, &mut out).unwrap();
    out
}

// A drawing of one rectangle, so a clip has something to place and an instance to read.
fn edges([x, y, w, h]: [f64; 4], first: bool) -> Vec<ShapeRecord> {
    let line = |dx: f64, dy: f64| ShapeRecord::StraightEdge { delta: PointDelta::new(tw(dx), tw(dy)) };
    let style = first.then_some(1);
    vec![ShapeRecord::StyleChange(Box::new(swf::StyleChangeData { move_to: Some(Point::new(tw(x), tw(y))), fill_style_0: None, fill_style_1: style, line_style: None, new_styles: None })), line(w, 0.0), line(0.0, h), line(-w, 0.0), line(0.0, -h)]
}
fn fill(rgb: u32) -> Vec<FillStyle> { vec![FillStyle::Color(swf::Color::from_rgb(rgb, 255))] }
fn rect(id: u16, b: [f64; 4], rgb: u32) -> Tag<'static> {
    Tag::DefineShape(Box::new(swf::Shape { version: 3, id, shape_bounds: bounds(b), edge_bounds: bounds(b), flags: swf::ShapeFlag::empty(), styles: ShapeStyles { fill_styles: fill(rgb), line_styles: vec![] }, shape: edges(b, true) }))
}
fn put(action: PlaceObjectAction, depth: u16) -> PlaceObject<'static> {
    PlaceObject { version: 2, action, depth, matrix: None, color_transform: None, ratio: None, name: None, clip_depth: None, class_name: None, filters: None, background_color: None, blend_mode: None, clip_actions: None, has_image: false, is_bitmap_cached: None, is_visible: None, amf_data: None }
}
fn place(id: u16, depth: u16, m: Matrix) -> Tag<'static> { Tag::PlaceObject(Box::new(PlaceObject { matrix: Some(m), ..put(PlaceObjectAction::Place(id), depth) })) }

// --- Frame scripts -----------------------------------------------------------------

/// One piece of a frame's script: an action, or a push of values.
enum Thing {
    Act(Avm<'static>),
    Push(Vec<Value<'static>>),
}

/// A frame's script as a DoAction tag, ending with End the way Flash ends one.
fn script(things: &[Thing]) -> Tag<'static> {
    let mut out = vec![];
    let mut w = Writer::new(&mut out);
    for t in things {
        match t {
            Thing::Act(a) => w.write_action(a).unwrap(),
            Thing::Push(vals) => w.write_push(vals).unwrap(),
        }
    }
    w.write_action(&Avm::End).unwrap();
    Tag::DoAction(out.leak())
}

fn stop() -> Tag<'static> { script(&[Thing::Act(Avm::Stop)]) }
fn play() -> Tag<'static> { script(&[Thing::Act(Avm::Play)]) }
fn goto_stop_frame(frame: u16) -> Tag<'static> { script(&[Thing::Act(Avm::GotoFrame(GotoFrame { frame }))]) }
fn goto_play_frame(frame: u16) -> Tag<'static> { script(&[Thing::Act(Avm::GotoFrame(GotoFrame { frame })), Thing::Act(Avm::Play)]) }
fn goto_stop_label(label: &'static str) -> Tag<'static> { script(&[Thing::Act(Avm::GotoLabel(GotoLabel { label: SwfStr::from_utf8_str(label) }))]) }
fn goto_play_label(label: &'static str) -> Tag<'static> { script(&[Thing::Act(Avm::GotoLabel(GotoLabel { label: SwfStr::from_utf8_str(label) })), Thing::Act(Avm::Play)]) }

/// The pieces of one call without arguments, the way Flash compiles `obj.name()`: the object is pushed and got, the
/// name is pushed, it is called, and the result is popped.
fn call_pieces(obj: &'static str, name: &'static str) -> Vec<Thing> {
    vec![
        Thing::Push(vec![Value::Double(0.0), Value::Str(SwfStr::from_utf8_str(obj))]),
        Thing::Act(Avm::GetVariable),
        Thing::Push(vec![Value::Str(SwfStr::from_utf8_str(name))]),
        Thing::Act(Avm::CallMethod),
        Thing::Act(Avm::Pop),
    ]
}
/// One call without arguments on `this`, the way Flash compiles `knife()`.
fn call(name: &'static str) -> Tag<'static> { script(&call_pieces("this", name)) }
/// A call on `_root`, the way Flash compiles `_root.shoot()`.
fn root_call(name: &'static str) -> Tag<'static> { script(&call_pieces("_root", name)) }
/// An `if`, which is too complicated to become a call.
fn some_if() -> Tag<'static> { script(&[Thing::Act(Avm::If(If { offset: 2 }))]) }

// --- Bringing it in -----------------------------------------------------------------

struct Got { dir: PathBuf }
impl Drop for Got { fn drop(&mut self) { if !std::thread::panicking() { let _ = std::fs::remove_dir_all(&self.dir); } } }

fn strobe(args: &[&str]) -> Output { Command::new(env!("CARGO_BIN_EXE_strobe")).args(args).output().unwrap() }
fn text(b: &[u8]) -> String { String::from_utf8_lossy(b).into_owned() }

/// Imports a movie made of these tags as a game, and says the check found nothing.
fn import(name: &str, tags: &[Tag]) -> Got {
    let dir = std::env::temp_dir().join(format!("strobe-swf-actions-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("game.swf"), movie(tags)).unwrap();
    let (file, to) = (dir.join("game.swf"), dir.join("made"));
    let r = strobe(&["import-swf", file.to_str().unwrap(), to.to_str().unwrap(), "--game"]);
    assert!(r.status.success(), "{}", text(&r.stderr));
    let got = Got { dir };
    let check = strobe(&["check", to.to_str().unwrap()]);
    assert_eq!((check.status.code(), text(&check.stdout)), (Some(0), String::new()), "the check found something: {}", text(&check.stdout));
    got
}

impl Got {
    fn read(&self, path: &str) -> String { std::fs::read_to_string(self.dir.join("made").join(path)).unwrap_or_else(|e| panic!("{path}: {e}")) }
    fn main(&self) -> Scene { strobe_core::scene_text::read("a.scene.yaml", &self.read("scenes/main.scene.yaml")).unwrap() }
    fn clip(&self, name: &str) -> Scene { strobe_core::scene_text::read("a.scene.yaml", &self.read(&format!("library/{name}.clip.yaml"))).unwrap() }
    fn notes(&self) -> String { self.read("references/flash/README.md") }
    /// The shapes of the first layer that has one on this frame.
    fn on(&self, scene: &Scene, frame: u32) -> Vec<Shape> {
        scene.layers.iter().find(|l| !shapes_at(l, frame).is_empty()).map(|l| shapes_at(l, frame)).unwrap_or_default()
    }
}

// --- The tests -----------------------------------------------------------------

/// A frame whose only action is stop() keeps 584's hold or once, and gets no call.
#[test]
fn a_stop_keeps_its_hold_or_once_and_gets_no_call() {
    // The clip stops on its first frame and has a frame after it, so 584 holds it.
    let clip = sprite(20, vec![place(1, 1, at(0.0, 0.0)), stop(), SHOW, SHOW]);
    let got = import("hold", &[exports(&[(20, "myclip")]), rect(1, [0.0, 0.0, 40.0, 40.0], 0xC81E1E), clip, place(20, 1, at(0.0, 0.0)), SHOW]);
    let shapes = got.on(&got.main(), 1);
    assert_eq!(shapes.len(), 1, "the clip is placed once");
    assert_eq!(shapes[0].play, Play::Hold, "584 holds a clip that stops on its first frame");
    assert!(!shapes[0].once);
    assert!(got.clip("myclip").calls.is_empty(), "the covered stop gets no call");
}

/// A frame whose only action is a call without arguments becomes a call.
#[test]
fn a_call_without_arguments_becomes_a_call() {
    let got = import("knife", &[call("knife"), SHOW]);
    let calls = got.main().calls;
    assert_eq!(calls.len(), 1, "one call on the main scene");
    assert_eq!(calls[0].at, 1);
    assert_eq!(calls[0].action, Action::Call("knife".into()));
}

/// A call on _root becomes a call too.
#[test]
fn a_call_on_root_becomes_a_call() {
    let got = import("root-call", &[root_call("shoot"), SHOW]);
    let calls = got.main().calls;
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].action, Action::Call("shoot".into()));
}

/// Several calls in a row on one frame are several calls.
#[test]
fn several_calls_in_a_row_are_several_calls() {
    let mut things = call_pieces("this", "knife");
    things.extend(call_pieces("this", "stab"));
    let got = import("two-calls", &[script(&things), SHOW]);
    let calls = got.main().calls;
    assert_eq!(calls.len(), 2, "two calls on the frame");
    assert_eq!(calls[0].action, Action::Call("knife".into()));
    assert_eq!(calls[1].action, Action::Call("stab".into()));
}

/// A frame with stop() and a call: on the main timeline the stop is never covered, so both are written.
#[test]
fn a_stop_and_a_call_write_the_call_when_the_stop_is_not_covered() {
    let mut things = vec![Thing::Act(Avm::Stop)];
    things.extend(call_pieces("this", "knife"));
    let got = import("stop-and-call", &[script(&things), SHOW]);
    let calls = got.main().calls;
    assert_eq!(calls.len(), 2, "the stop and the call are both written");
    assert_eq!(calls[0].action, Action::Stop(true));
    assert_eq!(calls[1].action, Action::Call("knife".into()));
}

/// A frame with stop() and a call on a clip of one frame: the stop is covered, so only the call is written.
#[test]
fn a_covered_stop_leaves_only_the_call() {
    // A clip of one frame has nothing to stop, so its stop is covered and gets no call; the call is still written.
    let mut things = vec![Thing::Act(Avm::Stop)];
    things.extend(call_pieces("this", "knife"));
    let clip = sprite(20, vec![place(1, 1, at(0.0, 0.0)), script(&things), SHOW]);
    let got = import("covered", &[exports(&[(20, "myclip")]), rect(1, [0.0, 0.0, 40.0, 40.0], 0xC81E1E), clip, place(20, 1, at(0.0, 0.0)), SHOW]);
    let calls = got.clip("myclip").calls;
    assert_eq!(calls.len(), 1, "only the call is written, the covered stop is not");
    assert_eq!(calls[0].action, Action::Call("knife".into()));
}

/// A gotoAndPlay to a label becomes a play call; a gotoAndStop to a frame number becomes a goto.
#[test]
fn a_goto_becomes_a_play_or_goto_call() {
    let got = import("goto", &[goto_play_label("run"), SHOW, goto_stop_frame(3), SHOW]);
    let calls = got.main().calls;
    assert_eq!(calls.len(), 2, "both gotos are written");
    assert_eq!(calls[0].at, 1);
    assert_eq!(calls[0].action, Action::Play("run".into()));
    assert_eq!(calls[1].at, 2);
    assert_eq!(calls[1].action, Action::Goto("3".into()));
}

/// A gotoAndStop to a label becomes a goto call.
#[test]
fn a_goto_to_a_label_becomes_a_goto_call() {
    let got = import("goto-label", &[goto_stop_label("end"), SHOW]);
    let calls = got.main().calls;
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].action, Action::Goto("end".into()));
}

/// A gotoAndPlay to a fixed frame number becomes a play call with that number.
#[test]
fn a_goto_play_to_a_frame_number_becomes_a_play_call() {
    let got = import("goto-play-frame", &[goto_play_frame(5), SHOW]);
    let calls = got.main().calls;
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].action, Action::Play("5".into()));
}

/// A frame with anything else gets a note and no call.
#[test]
fn a_complicated_frame_gets_a_note_and_no_call() {
    let got = import("if", &[some_if(), SHOW]);
    assert!(got.main().calls.is_empty(), "a complicated frame gets no call");
    assert!(got.notes().contains("A frame has a script."), "the note is missing");
}

/// A play() on its own goes on by itself, so it is not a call.
#[test]
fn a_play_on_its_own_is_not_a_call() {
    let got = import("play-only", &[play(), SHOW]);
    assert!(got.main().calls.is_empty(), "a bare play() goes on by itself");
}