//! The changing texts of a .swf come into the project: each DefineEditText as a text shape with its setting,
//! and its glow or shadow as an outline when it acts as one.
use std::path::PathBuf;
use std::process::{Command, Output};
use strobe_player::{Scene, settings::Type, words};
use swf::{Color, Fixed8, Fixed16, Matrix, PlaceObject, PlaceObjectAction, Point, PointDelta, Rectangle, ShapeRecord, StyleChangeData, SwfStr, Tag, Twips};

// --- Making a movie -----------------------------------------------------------------

fn tw(n: f64) -> Twips { Twips::from_pixels(n) }
fn at(x: f64, y: f64) -> Matrix { mat([1.0, 0.0, 0.0, 1.0, x, y]) }
fn mat(m: [f64; 6]) -> Matrix { Matrix { a: Fixed16::from_f64(m[0]), b: Fixed16::from_f64(m[1]), c: Fixed16::from_f64(m[2]), d: Fixed16::from_f64(m[3]), tx: tw(m[4]), ty: tw(m[5]) } }
fn bounds(b: [f64; 4]) -> Rectangle<Twips> { Rectangle { x_min: tw(b[0]), y_min: tw(b[1]), x_max: tw(b[0] + b[2]), y_max: tw(b[1] + b[3]) } }
const SHOW: Tag<'static> = Tag::ShowFrame;

fn movie(tags: &[Tag]) -> Vec<u8> {
    let head = swf::Header { compression: swf::Compression::None, version: 8, stage_size: bounds([0.0, 0.0, 550.0, 400.0]), frame_rate: Fixed8::from_f32(24.0), num_frames: tags.iter().filter(|t| matches!(t, Tag::ShowFrame)).count() as u16 };
    let mut out = vec![];
    swf::write_swf(&head, tags, &mut out).unwrap();
    out
}

// --- Edit texts -----------------------------------------------------------------

/// One DefineEditText. An empty variable means it was tied to none.
fn text(id: u16, b: [f64; 4], variable: &'static str, initial: &'static str) -> Tag<'static> {
    let mut e = swf::EditText::new().with_id(id).with_bounds(bounds(b)).with_initial_text(Some(SwfStr::from_utf8_str(initial)));
    if !variable.is_empty() { e = e.with_variable_name(SwfStr::from_utf8_str(variable)); }
    Tag::DefineEditText(Box::new(e))
}
/// A text a person could type into: not static and not read-only.
fn input(id: u16, b: [f64; 4], variable: &'static str, initial: &'static str) -> Tag<'static> {
    Tag::DefineEditText(Box::new(swf::EditText::new().with_id(id).with_bounds(bounds(b)).with_variable_name(SwfStr::from_utf8_str(variable)).with_initial_text(Some(SwfStr::from_utf8_str(initial))).with_is_read_only(false).with_was_static(false)))
}
/// Places a thing on a frame. Filters need version 3; a name is the instance's own.
fn placed(id: u16, depth: u16, m: Matrix, name: Option<&'static str>, filters: Vec<swf::Filter>) -> Tag<'static> {
    Tag::PlaceObject(Box::new(PlaceObject { version: if filters.is_empty() { 2 } else { 3 }, action: PlaceObjectAction::Place(id), depth, matrix: Some(m), color_transform: None, ratio: None, name: name.map(|n| SwfStr::from_utf8_str(n)), clip_depth: None, class_name: None, filters: if filters.is_empty() { None } else { Some(filters) }, background_color: None, blend_mode: None, clip_actions: None, has_image: false, is_bitmap_cached: None, is_visible: None, amf_data: None }))
}

/// A DefineFont2 whose glyphs are `chars` in order, so a DefineText can point at them by position.
fn font(id: u16, chars: &[char]) -> Tag<'static> {
    let glyphs: Vec<swf::Glyph> = chars.iter().map(|&c| swf::Glyph { shape_records: vec![], code: c as u16, advance: 600, bounds: None }).collect();
    Tag::DefineFont2(Box::new(swf::Font { version: 2, id, name: SwfStr::from_utf8_str("Test"), language: swf::Language::Unknown, layout: None, glyphs, flags: swf::FontFlag::empty() }))
}
/// A DefineText whose glyphs are positions in the font's glyphs, giving its words.
fn define_text(id: u16, font_id: u16, indices: &[u32]) -> Tag<'static> {
    let glyphs: Vec<swf::GlyphEntry> = indices.iter().map(|&i| swf::GlyphEntry { index: i, advance: 600 }).collect();
    Tag::DefineText(Box::new(swf::Text { id, bounds: bounds([0.0, 0.0, 120.0, 30.0]), matrix: mat([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]), records: vec![swf::TextRecord { font_id: Some(font_id), color: Some(Color::BLACK), x_offset: None, y_offset: None, height: Some(tw(24.0)), glyphs }] }))
}
/// A DefineFont2 whose one glyph is a filled rectangle, so a DefineText has a shape to draw and outline.
fn rect_font(id: u16) -> Tag<'static> {
    let records = vec![
        ShapeRecord::StyleChange(Box::new(StyleChangeData { move_to: Some(Point::from_pixels(0.0, 0.0)), fill_style_0: Some(1), fill_style_1: None, line_style: None, new_styles: None })),
        ShapeRecord::StraightEdge { delta: PointDelta::from_pixels(10.0, 0.0) },
        ShapeRecord::StraightEdge { delta: PointDelta::from_pixels(0.0, 10.0) },
        ShapeRecord::StraightEdge { delta: PointDelta::from_pixels(-10.0, 0.0) },
        ShapeRecord::StraightEdge { delta: PointDelta::from_pixels(0.0, -10.0) },
    ];
    Tag::DefineFont2(Box::new(swf::Font { version: 2, id, name: SwfStr::from_utf8_str("Test"), language: swf::Language::Unknown, layout: None, glyphs: vec![swf::Glyph { shape_records: records, code: 'h' as u16, advance: 600, bounds: None }], flags: swf::FontFlag::empty() }))
}

/// A black glow of the given blur and strength, not inner and not knockout.
fn glow(blur: f32, strength: f32) -> swf::Filter {
    swf::Filter::GlowFilter(Box::new(swf::GlowFilter { color: Color::BLACK, blur_x: Fixed16::from_f32(blur), blur_y: Fixed16::from_f32(blur), strength: Fixed8::from_f32(strength), flags: swf::GlowFilterFlags::from_passes(4) }))
}
/// A black shadow of the given blur, distance and strength.
fn shadow(blur: f32, distance: f32, strength: f32) -> swf::Filter {
    swf::Filter::DropShadowFilter(Box::new(swf::DropShadowFilter { color: Color::BLACK, blur_x: Fixed16::from_f32(blur), blur_y: Fixed16::from_f32(blur), angle: Fixed16::from_f32(45.0), distance: Fixed16::from_f32(distance), strength: Fixed8::from_f32(strength), flags: swf::DropShadowFilterFlags::from_passes(4) }))
}

// --- Bringing it in -----------------------------------------------------------------

struct Got { dir: PathBuf }
impl Drop for Got { fn drop(&mut self) { if !std::thread::panicking() { let _ = std::fs::remove_dir_all(&self.dir); } } }

fn strobe(args: &[&str]) -> Output { Command::new(env!("CARGO_BIN_EXE_strobe")).args(args).output().unwrap() }
fn text_of(b: &[u8]) -> String { String::from_utf8_lossy(b).into_owned() }

/// Imports a movie made of these tags as a game, and says the check found nothing.
fn import(name: &str, tags: &[Tag]) -> Got {
    let dir = std::env::temp_dir().join(format!("strobe-swf-text-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("game.swf"), movie(tags)).unwrap();
    let (file, to) = (dir.join("game.swf"), dir.join("made"));
    let r = strobe(&["import-swf", file.to_str().unwrap(), to.to_str().unwrap(), "--game"]);
    assert!(r.status.success(), "{}", text_of(&r.stderr));
    let got = Got { dir };
    let check = strobe(&["check", to.to_str().unwrap()]);
    assert_eq!((check.status.code(), text_of(&check.stdout)), (Some(0), String::new()), "the check found something: {}", text_of(&check.stdout));
    got
}

impl Got {
    fn read(&self, path: &str) -> String { std::fs::read_to_string(self.dir.join("made").join(path)).unwrap_or_else(|e| panic!("{path}: {e}")) }
    fn main(&self) -> Scene { strobe_core::scene_text::read("a.scene.yaml", &self.read("scenes/main.scene.yaml")).unwrap() }
    fn notes(&self) -> String { self.read("references/flash/README.md") }
    /// The setting of this name, or None.
    fn setting(&self, name: &str) -> Option<strobe_player::settings::Setting> { self.main().settings.into_iter().find(|s| s.name == name) }
}

// --- The tests -----------------------------------------------------------------

/// An edit text tied to a variable becomes a setting, and its text shows that setting.
#[test]
fn an_edit_text_with_a_variable_becomes_a_setting() {
    let got = import("variable", &[text(1, [10.0, 10.0, 120.0, 30.0], "_root.score", "0"), placed(1, 1, at(20.0, 20.0), None, vec![]), SHOW]);
    let scene = got.main();
    let setting = got.setting("score").expect("a setting named score");
    assert_eq!(setting.kind, Type::Text);
    assert_eq!(setting.value, serde_json::json!("0"), "the setting begins with the words it had");
    let texts: Vec<_> = scene.texts().collect();
    assert_eq!(texts.len(), 1, "one text shape");
    assert_eq!(texts[0].text.as_deref(), Some("{score}"), "the text shows the setting");
    // Changing the setting changes the picture: the text resolves through the setting's value.
    let shown = |value: serde_json::Value| {
        let set = std::collections::BTreeMap::from([("score".to_owned(), value)]);
        let values = strobe_player::settings::of(&scene, &set);
        words::filled(texts[0].text.as_deref().unwrap(), &values, &Default::default()).into_owned()
    };
    assert_eq!(shown(serde_json::json!("0")), "0", "the picture shows the setting's value");
    assert_eq!(shown(serde_json::json!("42")), "42", "a changed setting changes the picture");
}

/// An edit text whose name every clip already has gets "Text" behind it, with a note.
#[test]
fn an_edit_text_whose_name_every_clip_already_has_gets_text_behind_it() {
    let got = import("taken", &[text(1, [10.0, 10.0, 120.0, 30.0], "", "hi"), placed(1, 1, at(20.0, 20.0), Some("name"), vec![]), SHOW]);
    assert!(got.setting("name").is_none(), "the reserved name is not used as it is");
    let setting = got.setting("nameText").expect("the setting got Text behind it");
    assert_eq!(setting.value, serde_json::json!("hi"));
    assert!(got.notes().contains("so the setting got \"Text\" behind it"), "the note is missing:\n{}", got.notes());
}

/// A setting whose "Text" name another setting already has gets "Text" behind it again.
#[test]
fn a_setting_whose_text_name_is_taken_gets_text_again() {
    let got = import("collide", &[text(1, [10.0, 10.0, 120.0, 30.0], "_root.txtGold", "0"), placed(1, 1, at(20.0, 20.0), None, vec![]), text(2, [10.0, 50.0, 120.0, 30.0], "_root.txtGoldText", "0"), placed(2, 2, at(20.0, 60.0), None, vec![]), text(3, [10.0, 90.0, 120.0, 30.0], "_root.txtGold", "0"), placed(3, 3, at(20.0, 100.0), None, vec![]), SHOW]);
    assert!(got.setting("txtGold").is_some(), "the first keeps its name");
    assert!(got.setting("txtGoldText").is_some(), "the second keeps its own name");
    assert!(got.setting("txtGoldTextText").is_some(), "the third gets Text behind it twice");
}

/// A black glow of blur 4 and strength 10 becomes an outline 2 pixels out, both texts showing the setting.
#[test]
fn a_glow_becomes_an_outline() {
    let got = import("glow", &[text(1, [10.0, 10.0, 120.0, 30.0], "_root.score", "0"), placed(1, 1, at(20.0, 20.0), None, vec![glow(4.0, 10.0)]), SHOW]);
    let scene = got.main();
    let texts: Vec<_> = scene.texts().collect();
    assert_eq!(texts.len(), 2, "two text shapes: the outline behind and the text in front");
    let (back, front) = if texts[0].stroke.is_some() { (texts[0], texts[1]) } else { (texts[1], texts[0]) };
    assert_eq!(back.stroke.as_deref(), Some("#000000"), "the outline is stroked in the glow's colour");
    assert_eq!(back.fill.as_deref(), Some("#000000"), "the outline is filled in the glow's colour");
    assert_eq!(back.width, 4.0, "the stroke is the blur, which reaches 2 pixels out");
    assert_eq!(front.stroke, None, "the text in front is as it was");
    assert_eq!(front.text.as_deref(), Some("{score}"), "both show the setting");
    assert_eq!(back.text.as_deref(), Some("{score}"));
}

/// The same with a shadow at distance 0.
#[test]
fn a_shadow_at_distance_0_becomes_an_outline() {
    let got = import("shadow", &[text(1, [10.0, 10.0, 120.0, 30.0], "_root.score", "0"), placed(1, 1, at(20.0, 20.0), None, vec![shadow(4.0, 0.0, 10.0)]), SHOW]);
    let scene = got.main();
    let texts: Vec<_> = scene.texts().collect();
    assert_eq!(texts.len(), 2, "two text shapes");
    assert!(texts.iter().any(|t| t.stroke.as_deref() == Some("#000000")), "the outline is there");
}

/// A soft glow (strength 1) and a shadow at distance 5 are only noted, with no outline shapes.
#[test]
fn a_soft_glow_and_a_far_shadow_are_only_noted() {
    let got = import("soft", &[text(1, [10.0, 10.0, 120.0, 30.0], "_root.score", "0"), placed(1, 1, at(20.0, 20.0), None, vec![glow(4.0, 1.0), shadow(4.0, 5.0, 10.0)]), SHOW]);
    let scene = got.main();
    let texts: Vec<_> = scene.texts().collect();
    assert_eq!(texts.len(), 1, "one text shape, no outline");
    assert!(texts[0].stroke.is_none(), "no outline stroke");
    let notes = got.notes();
    assert!(notes.contains("a glow in #000000"), "the glow is noted:\n{notes}");
    assert!(notes.contains("a shadow in #000000"), "the shadow is noted:\n{notes}");
}

/// Input text gets the note that typing is not possible here.
#[test]
fn input_text_gets_a_note() {
    let got = import("input", &[input(1, [10.0, 10.0, 120.0, 30.0], "_root.name", "ask"), placed(1, 1, at(20.0, 20.0), None, vec![]), SHOW]);
    assert!(got.notes().contains("Typing is not possible here."), "the note is missing:\n{}", got.notes());
}

/// A DefineText stays a drawing, and its words are put into the notes.
#[test]
fn a_define_text_stays_a_drawing() {
    let got = import("define_text", &[font(5, &['h', 'i', '!']), define_text(7, 5, &[0, 1, 2]), placed(7, 1, at(20.0, 20.0), None, vec![]), SHOW]);
    let scene = got.main();
    assert!(scene.texts().next().is_none(), "a DefineText is not a text shape");
    assert!(got.notes().contains("Its words: hi!"), "the words are in the notes:\n{}", got.notes());
}

/// A DefineText with a glow is drawn with its outline baked into the drawing, in the glow's colour.
#[test]
fn a_define_text_with_a_glow_gets_an_outline() {
    let got = import("define_text_glow", &[rect_font(5), define_text(7, 5, &[0]), placed(7, 1, at(20.0, 20.0), None, vec![glow(4.0, 10.0)]), SHOW]);
    let svg = got.read("art/7.svg");
    assert!(svg.contains("stroke=\"#000000\""), "the outline is stroked in the glow's colour:\n{svg}");
    assert!(svg.contains("stroke-width=\"4\""), "the stroke is the blur, 4 pixels:\n{svg}");
    assert!(!got.notes().contains("A filter is left out"), "the glow is drawn, not left out:\n{}", got.notes());
}
