//! Clips, layers and blend modes, as they come out of the graphics card. Without one these tests fail.
mod common;
use common::{SIZE, Shot, draw};
use strobe_player::format::color;
use std::sync::Arc;
use strobe_player::{Blend, Kind, Library, Painter, Picture, Scene, Shape, Step};

const RED: [f32; 4] = [1.0, 0.0, 0.0, 1.0];
const GREEN: [f32; 4] = [0.0, 1.0, 0.0, 1.0];
const GREY: [f32; 4] = [0.5, 0.5, 0.5, 1.0];

/// Fills the square from a to b, both ways.
fn square(p: &mut Painter, a: f32, b: f32, c: [f32; 4]) { p.fill(&Shape::new("s", Kind::Rect, a, a, b - a, b - a).path(), c); }

#[test]
fn clips_nest_and_end() {
    let [p, empty] = draw([&|p| {
        p.clip(|p| square(p, 10.0, 50.0, RED));
        square(p, 0.0, 64.0, RED);
        p.clip(|p| { square(p, 20.0, 40.0, RED); square(p, 30.0, 60.0, RED); });
        square(p, 0.0, 64.0, GREEN);
        p.unclip();
        square(p, 12.0, 14.0, GREY);
        p.unclip();
        square(p, 0.0, 4.0, GREEN);
    }, &|_| {}]);
    for at in [2, 25, 35, 48] { p.has(at, at, [0, 255, 0]); }
    for at in [7, 55] { p.has(at, at, [255; 3]); }
    p.has(15, 40, [255, 0, 0]);
    p.has(13, 13, [128; 3]);
    // Nothing to draw still clears what was there.
    for at in [2, 13, 35] { empty.has(at, at, [255; 3]); }
}

#[test]
fn a_layer_is_seen_through_as_one() {
    let [p] = draw([&|p| {
        square(p, 0.0, 64.0, GREY);
        p.push(0.5, Blend::Normal);
        square(p, 10.0, 40.0, RED);
        square(p, 30.0, 60.0, RED);
        p.pop();
    }]);
    for at in [20, 35, 50] { p.has(at, at, [191, 64, 64]); }
    p.has(5, 5, [128; 3]);
}

#[test]
fn layers_and_clips_go_inside_each_other() {
    let [p] = draw([&|p| {
        square(p, 0.0, 64.0, GREY);
        p.clip(|p| square(p, 10.0, 50.0, RED));
        p.push(0.5, Blend::Normal);
        square(p, 0.0, 30.0, RED);
        // Multiplies with the red of its own layer, and not with the grey below that.
        p.clip(|p| square(p, 20.0, 64.0, RED));
        p.push(1.0, Blend::Multiply);
        square(p, 0.0, 64.0, GREEN);
        p.pop();
        p.unclip();
        p.pop();
        square(p, 40.0, 64.0, RED);
        p.unclip();
    }]);
    for at in [5, 55] { p.has(at, at, [128; 3]); }
    p.has(15, 15, [191, 64, 64]);
    p.has(25, 25, [64; 3]);
    p.has(35, 35, [64, 191, 64]);
    p.has(45, 45, [255, 0, 0]);
}

#[test]
fn blend_modes() {
    let on = |blend| move |p: &mut Painter| {
        square(p, 0.0, 64.0, [0.25, 0.5, 0.75, 1.0]);
        p.push(1.0, blend);
        square(p, 10.0, 50.0, GREY);
        p.pop();
    };
    let all = [
        (Blend::Normal, [128, 128, 128]), (Blend::Multiply, [32, 64, 96]), (Blend::Screen, [160, 192, 223]), (Blend::Overlay, [64, 128, 191]), (Blend::Hard, [64, 128, 191]),
        (Blend::Darken, [64, 128, 128]), (Blend::Lighten, [128, 128, 191]), (Blend::Add, [192, 255, 255]), (Blend::Subtract, [0, 0, 63]), (Blend::Difference, [64, 0, 63]),
    ];
    let paints = all.map(|(blend, _)| on(blend));
    let pictures = draw(std::array::from_fn::<&dyn Fn(&mut Painter), 10, _>(|i| &paints[i]));
    for ((blend, want), p) in all.iter().zip(&pictures) {
        println!("{blend:?}");
        p.has(30, 30, *want);
        p.has(5, 5, [64, 128, 191]);
    }
}

#[test]
fn a_shape_uses_a_layer_only_for_a_blend_mode() {
    let shape = |blend, opacity| {
        let mut s = Shape::new("s", Kind::Rect, 10.0, 10.0, 40.0, 40.0);
        (s.fill, s.stroke, s.blend, s.opacity) = (Some("#ff0000".into()), Some("#ff0000".into()), blend, opacity);
        s
    };
    let steps = |shapes: Vec<Shape>| {
        let mut scene = Scene::new("Test");
        scene.layers[0].keys[0].shapes = shapes;
        let mut p = Painter::new();
        p.begin([0.0, 0.0], 1.0);
        p.scene(&scene, 1, &Library::default());
        p.finish();
        (p.steps, p.mesh.indices.len() as u32)
    };
    let (plain, n) = steps(vec![shape(Blend::Normal, 0.5), Shape { id: "t".into(), ..shape(Blend::Normal, 1.0) }]);
    assert_eq!(plain, [Step::Draw(0..n)]);
    let (mixed, n) = steps(vec![shape(Blend::Multiply, 0.5)]);
    assert_eq!(mixed, [Step::Push { opacity: 0.5, blend: Blend::Multiply }, Step::Draw(0..n), Step::Pop]);
    // The outline lies half over the fill, and is still seen through as one.
    let [p] = draw([&|p| { p.fill(&Shape::new("b", Kind::Rect, 0.0, 0.0, 64.0, 64.0).path(), color("#808080").unwrap()); p.shape(&shape(Blend::Multiply, 0.5), &Library::default()); }]);
    for at in [9, 11, 30] { p.has(at, at, [128, 64, 64]); }
}

/// A red circle with a black outline, holding a larger blue square.
fn holder() -> Shape {
    let mut s = Shape::new("circle", Kind::Ellipse, 10.0, 10.0, 44.0, 44.0);
    (s.fill, s.stroke) = (Some("#ff0000".into()), Some("#000000".into()));
    let mut blue = Shape::new("square", Kind::Rect, -10.0, 5.0, 100.0, 100.0);
    blue.fill = Some("#0000ff".into());
    s.inside = vec![blue];
    s
}

#[test]
fn a_shape_cuts_off_what_is_inside() {
    let see = |s: Shape| move |p: &mut Painter| p.shape(&s, &Library::default());
    let half = Shape { opacity: 0.5, ..holder() };
    let mut group = Shape { kind: Kind::Group, fill: None, stroke: None, view: Some([88.0, 44.0]), tint: Some("#ffffff".into()), tinted: 0.5, ..holder() };
    (group.inside[0].x, group.inside[0].y, group.inside[0].w, group.inside[0].h) = (-20.0, 0.0, 40.0, 44.0);
    let [p, half, group] = draw([&see(holder()), &see(half), &see(group)]);
    p.has(32, 32, [0, 0, 255]);
    p.has(32, 13, [255, 0, 0]);
    p.has(32, 10, [0; 3]);
    for at in [2, 12, 60] { p.has(at, at, [255; 3]); }
    // Seen through as one: the red does not show under the blue.
    half.has(32, 32, [128, 128, 255]);
    // A group cuts nothing off, stretches what is inside to half as wide, and lays its tint over it.
    for x in [2, 18] { group.has(x, 32, [128, 128, 255]); }
    group.has(22, 32, [255; 3]);

    let mut p = Painter::new();
    p.begin([0.0, 0.0], 1.0);
    p.shape(&holder(), &Library::default());
    p.finish();
    assert!(matches!(p.steps.as_slice(), [Step::Draw(_), Step::Clip(a), Step::Draw(_), Step::Unclip(b), Step::Draw(_)] if a == b), "{:?}", p.steps);
}

/// Red and green over blue and half see-through white, filling the whole view.
fn pixels() -> (Shape, Library) {
    let whole = [[255, 0, 0, 255], [0, 255, 0, 255], [0, 0, 255, 255], [128; 4]].concat();
    let mut library = Library::default();
    library.pictures.insert("a.png".into(), Arc::new(Picture { size: [2, 2], levels: vec![whole, vec![96, 96, 96, 223]] }));
    (Shape { src: Some("a.png".into()), crisp: true, ..Shape::new("p", Kind::Pixels, 0.0, 0.0, 64.0, 64.0) }, library)
}

#[test]
fn a_picture_shows_its_pixels() {
    let (s, library) = pixels();
    let see = |shapes: Vec<Shape>| { let library = &library; move |p: &mut Painter| { square(p, 0.0, 64.0, [0.0, 0.0, 0.0, 1.0]); for s in &shapes { p.shape(s, library); } } };
    let one = |s: Shape| see(vec![s]);
    let circle = Shape { inside: vec![s.clone()], ..Shape::new("c", Kind::Ellipse, 0.0, 0.0, 64.0, 64.0) };
    let small = |x: f32, flip| Shape { x, flip, w: 32.0, h: 32.0, ..s.clone() };
    let [plain, clipped, tinted, faint, smooth, two, mixed] = draw([
        &one(s.clone()), &one(circle), &one(Shape { tint: Some("#000000".into()), tinted: 0.5, ..s.clone() }), &one(Shape { opacity: 0.5, ..s.clone() }), &one(Shape { crisp: false, ..s.clone() }),
        &see(vec![small(0.0, false), small(32.0, true)]),
        // On black, multiply leaves black. A shape after it is drawn as before.
        &see(vec![Shape { blend: Blend::Multiply, ..s.clone() }, Shape { fill: Some("#ff0000".into()), ..Shape::new("r", Kind::Rect, 0.0, 0.0, 9.0, 9.0) }]),
    ]);
    let quarters = |p: &Shot, want: [[u8; 3]; 4]| for ((x, y), want) in [(20, 20), (44, 20), (20, 44), (44, 44)].into_iter().zip(want) { p.has(x, y, want); };
    quarters(&plain, [[255, 0, 0], [0, 255, 0], [0, 0, 255], [128; 3]]);
    // Hard edges, up to the middle and the rim.
    for x in [0, 31] { plain.has(x, x, [255, 0, 0]); }
    plain.has(32, 31, [0, 255, 0]);
    quarters(&clipped, [[255, 0, 0], [0, 255, 0], [0, 0, 255], [128; 3]]);
    for x in [2, 61] { clipped.has(x, x, [0; 3]); }
    quarters(&tinted, [[128, 0, 0], [0, 128, 0], [0, 0, 128], [64; 3]]);
    quarters(&faint, [[128, 0, 0], [0, 128, 0], [0, 0, 128], [64; 3]]);
    // Between red and green there is some of both.
    let i = (8 * SIZE as usize + 32) * 4;
    assert!(smooth.0[i] > 90 && smooth.0[i + 1] > 90, "{:?}", &smooth.0[i..i + 4]);
    // The second one is mirrored.
    for (x, want) in [(8, [255, 0, 0]), (24, [0, 255, 0]), (40, [0, 255, 0]), (56, [255, 0, 0])] { two.has(x, 8, want); }
    mixed.has(44, 20, [0; 3]);
    mixed.has(4, 4, [255, 0, 0]);
}

#[test]
fn a_picture_is_held_once() {
    let (s, library) = pixels();
    let mut p = Painter::new();
    p.begin([0.0, 0.0], 1.0);
    p.shape(&Shape { opacity: 0.5, ..s.clone() }, &library);
    p.shape(&s, &library);
    p.shape(&Shape { src: Some("gone.png".into()), ..s }, &library);
    p.finish();
    assert_eq!(p.pictures.len(), 1);
    assert!(matches!(p.steps.as_slice(), [Step::Picture { picture: 0, opacity: 0.5, .. }, Step::Picture { picture: 0, crisp: true, .. }]), "{:?}", p.steps);
}

#[test]
fn a_clip_is_seen_through_as_one() {
    let square = |id: &str, at: f32| Shape { fill: Some("#ff0000".into()), ..Shape::new(id, Kind::Rect, at, at, 30.0, 30.0) };
    let mut clip = Scene { size: [32.0, 32.0], background: String::new(), ..Scene::new("Two") };
    clip.layers[0].keys[0].shapes = vec![square("a", 0.0), square("b", 20.0)];
    let mut one = clip.clone();
    one.layers[0].keys[0].shapes.pop();
    let mut library = Library::default();
    library.clips.insert("Two.clip.json".into(), Arc::new(clip));
    library.clips.insert("One.clip.json".into(), Arc::new(one));
    let show = |src: &str| Shape { src: Some(src.into()), opacity: 0.5, ..Shape::new("c", Kind::Clip, 0.0, 0.0, 32.0, 32.0) };
    let [two, tinted] = draw([&|p| p.shape(&show("Two.clip.json"), &library), &|p| p.shape(&Shape { tint: Some("#0000ff".into()), tinted: 1.0, w: 64.0, ..show("One.clip.json") }, &library)]);
    // The second square goes past the clip's size, and is not cut off.
    for at in [10, 25, 45] { two.has(at, at, [255, 128, 128]); }
    two.has(55, 55, [255; 3]);
    // Twice as wide.
    tinted.has(55, 10, [128, 128, 255]);
    // One plain shape needs no layer.
    for (src, n) in [("Two.clip.json", 3), ("One.clip.json", 1), ("Gone.clip.json", 0)] {
        let mut p = Painter::new();
        p.begin([0.0, 0.0], 1.0);
        p.shape(&show(src), &library);
        p.finish();
        assert_eq!(p.steps.len(), n, "{src}: {:?}", p.steps);
    }
}

#[test]
fn instances_of_one_clip_have_colours_of_their_own() {
    let clip = Scene::parse(r##"{"strobe":1,"name":"Bar","size":[20,20],"fps":24,"length":1,"resize":"pins","settings":[{"name":"color","type":"color","value":"#ff0000"}],
        "layers":[{"id":"l","name":"L","keys":[{"at":1,"shapes":[
            {"id":"back","kind":"rect","x":0,"y":0,"w":20,"h":20,"fill":"#ff0000","tie":{"fill":"color"},"pin":["left","right","top","bottom"]},
            {"id":"end","kind":"rect","x":14,"y":0,"w":6,"h":20,"fill":"#000000","pin":["right","top"]}]}]}]}"##).unwrap();
    let mut library = Library::default();
    library.clips.insert("Bar.clip.json".into(), Arc::new(clip));
    let bar = |y, w, color: Option<&str>| Shape { src: Some("Bar.clip.json".into()), set: color.map(|c| ("color".to_owned(), c.into())).into_iter().collect(), ..Shape::new("b", Kind::Clip, 0.0, y, w, 20.0) };
    let [p] = draw([&|p| { p.shape(&bar(0.0, 60.0, Some("#00ff00")), &library); p.shape(&bar(20.0, 40.0, Some("#0000ff")), &library); p.shape(&bar(40.0, 20.0, None), &library); }]);
    for (y, end, color) in [(10, 54, [0, 255, 0]), (30, 34, [0, 0, 255]), (50, 14, [255, 0, 0])] {
        p.has(2, y, color);
        // The end stays 6 wide, however wide the bar is.
        p.has(end - 2, y, color);
        for x in [end + 1, end + 4] { p.has(x, y, [0; 3]); }
        if end + 8 < SIZE { p.has(end + 8, y, [255; 3]); }
    }
}

#[test]
fn buttons_have_labels_of_their_own() {
    let clip = Scene::parse(r##"{"strobe":1,"name":"Button","size":[64,20],"fps":24,"length":1,"settings":[{"name":"label","type":"text","value":"OK"}],
        "layers":[{"id":"l","name":"L","keys":[{"at":1,"shapes":[{"id":"words","kind":"text","x":0,"y":0,"w":64,"h":20,"text":"{label}","fill":"#000000"}]}]}]}"##).unwrap();
    let mut library = Library::default();
    assert!(library.fonts().add("fonts/Inter.ttf", std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../strobe-core/template/fonts/Inter.ttf")).unwrap().into()));
    library.styles = strobe_player::Styles::parse(&serde_json::json!({ "strobe": 1, "styles": [{ "name": "Text", "font": "fonts/Inter.ttf", "size": 16 }] })).unwrap();
    library.clips.insert("Button.clip.json".into(), Arc::new(clip));
    let button = |label: &str| { let (library, label) = (&library, label.to_owned()); move |p: &mut Painter| p.shape(&Shape { src: Some("Button.clip.json".into()), set: [("label".to_owned(), label.as_str().into())].into(), ..Shape::new("b", Kind::Clip, 0.0, 0.0, 64.0, 20.0) }, library) };
    let [play, quit, again] = draw([&button("Play"), &button("Quit"), &button("Play")]);
    assert!(play.0 != quit.0 && play.0 == again.0);
    assert!(play.0.iter().any(|b| *b < 50));
}

#[test]
fn letters_have_holes_and_hold_a_picture() {
    let font = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../strobe-core/template/fonts/Inter.ttf")).unwrap();
    let (s, mut library) = pixels();
    assert!(library.fonts().add("fonts/Inter.ttf", font.into()));
    library.styles = strobe_player::Styles::parse(&serde_json::json!({ "strobe": 1, "styles": [{ "name": "Text", "font": "fonts/Inter.ttf", "size": 80, "weight": 900, "align": "center", "valign": "middle" }] })).unwrap();
    let text = |words: &str| Shape { text: Some(words.into()), fill: Some("#ff0000".into()), ..Shape::new("t", Kind::Text, 0.0, 0.0, 64.0, 64.0) };
    let see = |s: Shape| { let library = &library; move |p: &mut Painter| p.shape(&s, library) };
    let [o, i, none] = draw([
        &see(text("O")),
        &see(Shape { fill: None, inside: vec![s.clone()], ..text("I") }),
        &see(Shape { inside: vec![s.clone()], ..text("") }),
    ]);
    o.has(32, 32, [255; 3]);
    for at in [8, 56] { o.has(at, 32, [255, 0, 0]); }
    // Red and green above, blue and white below, and only where the letter is.
    i.has(29, 20, [255, 0, 0]);
    i.has(35, 20, [0, 255, 0]);
    i.has(29, 44, [0, 0, 255]);
    for at in [10, 54] { i.has(at, 20, [255; 3]); }
    none.has(32, 32, [255; 3]);
}
