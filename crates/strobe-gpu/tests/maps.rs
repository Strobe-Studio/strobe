//! Maps, as they come out of the graphics card.
mod common;
use common::{SIZE, Shot, draw};
use serde_json::{Value, json};
use std::sync::Arc;
use strobe_gpu::{Board, wgpu};
use strobe_player::strobe_map::{Look, Map, TileSet, View};
use strobe_player::{Art, Kind, Library, Mark, Painter, Picture, Placed, Scene, Shape, Sign, Step};

const ISO: View = View { kind: Look::Iso, size: [16.0, 8.0], up: 4.0 };
const SQUARE: View = View { kind: Look::Square, size: [16.0, 8.0], up: 4.0 };
const GREEN: [u8; 3] = [0, 200, 0];
const BLUE: [u8; 3] = [0, 0, 250];
const GREY: [u8; 3] = [100; 3];
const BROWN: [u8; 3] = [150, 75, 0];
const RED: [u8; 3] = [250, 0, 0];

fn hex(c: [u8; 3]) -> String { format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]) }

/// The ground of one cell, or a plain box, in one colour.
fn flat(view: View, c: [u8; 3]) -> Arc<Art> {
    let d = if view.kind == Look::Iso { "M8 0L16 4L8 8L0 4Z" } else { "M0 0L16 0L16 8L0 8Z" };
    Arc::new(Art::parse(&format!("<svg viewBox=\"0 0 16 8\"><path d=\"{d}\" fill=\"{}\"/></svg>", hex(c))).unwrap())
}
fn tall(w: u32, h: u32, c: [u8; 3]) -> Arc<Art> { Arc::new(Art::parse(&format!("<svg viewBox=\"0 0 {w} {h}\"><path d=\"M0 0L{w} 0L{w} {h}L0 {h}Z\" fill=\"{}\"/></svg>", hex(c))).unwrap()) }

/// A clip in one colour, which is a setting.
fn block(w: u32, h: u32) -> Arc<Scene> {
    Arc::new(Scene::parse(&json!({ "strobe": 1, "name": "Block", "size": [w, h], "fps": 24, "length": 1, "settings": [{ "name": "tone", "type": "color", "value": hex(RED) }],
        "layers": [{ "id": "l", "name": "L", "keys": [{ "at": 1, "shapes": [{ "id": "b", "kind": "rect", "x": 0, "y": 0, "w": w, "h": h, "fill": "#000000", "tie": { "fill": "tone" } }] }] }] }).to_string()).unwrap())
}

const TILES: &str = "tile,show,covers,high,slope,set
grass,grass.svg,,,,
road,road.svg,,,,
ramp,grass.svg,,,north,
tree,tree.svg,,3,,
house,house.svg,3x2,4,,
rug,rug.svg,2x2,,,
plate,Plate.clip.yaml,,,,tone=#0000fa
plain,Plate.clip.yaml,,,,
";

fn library(view: View, map: Value) -> Library {
    let mut l = Library::default();
    for (name, art) in [("grass", flat(view, GREEN)), ("road", flat(view, BLUE)), ("tree", tall(4, 14, BROWN)), ("house", tall(if view.kind == Look::Iso { 40 } else { 48 }, 32, GREY)), ("rug", tall(32, 16, GREY))] { l.art.insert(format!("{name}.svg"), art); }
    l.clips.insert("Plate.clip.yaml".into(), block(16, 8));
    l.clips.insert("Hero.clip.yaml".into(), block(4, 8));
    l.tiles.insert("a.tiles.csv".into(), Arc::new(TileSet::parse(TILES).unwrap()));
    let mut all = json!({ "strobe": 1, "name": "A", "tiles": "a.tiles.csv", "view": { "kind": if view.kind == Look::Iso { "iso" } else { "square" }, "size": view.size, "up": view.up } });
    all.as_object_mut().unwrap().extend(map.as_object().unwrap().clone());
    l.maps.insert("a.map.yaml".into(), Arc::new(Map::from_value(&all).unwrap()));
    l
}

const LEGEND: [(char, &str); 8] = [('g', "grass"), ('r', "road"), ('n', "ramp"), ('t', "tree"), ('H', "house"), ('u', "rug"), ('p', "plate"), ('q', "plain")];
fn layer(rows: &str) -> Value { json!({ "legend": LEGEND.iter().map(|(c, n)| (c.to_string(), Value::from(*n))).collect::<serde_json::Map<_, _>>(), "rows": rows }) }

fn shape(look: [f32; 2]) -> Shape { Shape { src: Some("a.map.yaml".into()), look: Some(look), ..Shape::new("m", Kind::Map, 0.0, 0.0, 64.0, 64.0) } }
/// Where a place is in the picture, moved by some pixels.
fn spot(view: View, look: [f32; 2], [c, r, h]: [f32; 3], [dx, dy]: [f32; 2]) -> (u32, u32) {
    let (p, m) = (view.to_screen(c, r, h), view.to_screen(look[0], look[1], 0.0));
    ((p[0] - m[0] + 32.0 + dx) as u32, (p[1] - m[1] + 32.0 + dy) as u32)
}
fn hero(at: [f32; 3]) -> Placed { Placed { map: "m".into(), at, covers: [0.6; 2], clip: Shape { src: Some("Hero.clip.yaml".into()), ..Shape::new("hero", Kind::Clip, 0.0, 0.0, 4.0, 8.0) } } }
fn mark(cells: &[[i32; 2]], color: [u8; 4]) -> Mark { Mark { map: "m".into(), cells: cells.to_vec(), color } }

#[test]
fn blocks_of_different_heights_hide_each_other() {
    let map = |view| {
        let mut l = library(view, json!({ "size": [3, 3], "heights": "000\n020\n001\n", "layers": { "a": layer("grr\nrgr\nrrg\n") } }));
        // The one behind the high one has a colour of its own.
        l.art.insert("road.svg".into(), flat(view, BLUE));
        l
    };
    let (iso, square) = (map(ISO), map(SQUARE));
    let mid = [1.0, 1.0];
    let [a, b] = draw([&|p| p.shape(&shape(mid), &iso), &|p| p.shape(&shape(mid), &square)]);
    let see = |shot: &Shot, view, place, by, want| { let (x, y) = spot(view, mid, place, by); shot.has(x, y, want); };
    let dark = |k: f32| [0, (200.0 * k) as u8, 0];
    // The top of the middle one, its two sides, a low one beside it, one further in front, and nothing beyond the map.
    see(&a, ISO, [1.0, 1.0, 2.0], [0.0; 2], GREEN);
    see(&a, ISO, [1.0, 1.5, 1.0], [0.0; 2], dark(0.8));
    see(&a, ISO, [1.5, 1.0, 1.0], [0.0; 2], dark(0.6));
    see(&a, ISO, [2.0, 0.0, 0.0], [0.0; 2], BLUE);
    see(&a, ISO, [2.0, 2.0, 1.0], [0.0; 2], GREEN);
    see(&a, ISO, [3.0, 0.0, 0.0], [4.0, 0.0], [255; 3]);
    see(&b, SQUARE, [1.0, 1.0, 2.0], [0.0; 2], GREEN);
    see(&b, SQUARE, [1.0, 1.5, 1.0], [0.0; 2], dark(0.8));
    see(&b, SQUARE, [2.0, 2.5, 0.5], [0.0; 2], dark(0.8));
    see(&b, SQUARE, [0.0, 1.0, 0.0], [0.0; 2], BLUE);
    see(&b, SQUARE, [2.0, 0.0, 0.0], [0.0; 2], BLUE);
    see(&b, SQUARE, [3.0, 1.0, 0.0], [0.0; 2], [255; 3]);
}

#[test]
fn sides_can_be_tiles_and_one_clip_can_be_many() {
    let mut l = library(ISO, json!({ "size": [3, 1], "heights": "200\n", "layers": { "a": layer("gpq\n") } }));
    // Half a tile wide each, so they are moved to their half.
    l.tiles.insert("a.tiles.csv".into(), Arc::new(TileSet::parse("tile,show,set,dx\ngrass,grass.svg,,\nplate,Plate.clip.yaml,tone=#0000fa,\nplain,Plate.clip.yaml,,\ngrass-side-left,left.svg,,-4\ngrass-side-right,right.svg,,4\n").unwrap()));
    l.art.insert("left.svg".into(), tall(8, 4, BROWN));
    l.art.insert("right.svg".into(), tall(8, 4, GREY));
    let look = [0.0, 0.0];
    let [p] = draw([&|p| p.shape(&shape(look), &l)]);
    for (place, by, want) in [([0.5, 0.5, 0.0], [-3.0, -2.0], BROWN), ([0.5, 0.5, 1.0], [-3.0, -2.0], BROWN), ([1.0, 0.0, 0.0], [-4.0, 1.0], BLUE), ([2.0, 0.0, 0.0], [0.0, 1.0], RED)] { let (x, y) = spot(ISO, look, place, by); p.has(x, y, want); }
}

#[test]
fn a_house_over_the_edge_of_a_block() {
    // Blocks end after column 15, and the house is on 14 to 16.
    let row = "g".repeat(24) + "\n";
    let house = format!("{}{}H\n", "\n".repeat(4), ".".repeat(14));
    let map = json!({ "size": [24, 24], "layers": { "a": layer(&row.repeat(24)), "b": layer(&house) } });
    let look = [15.0, 4.0];
    for view in [ISO, SQUARE] {
        let l = library(view, map.clone());
        let see = |at: [f32; 3]| { let l = &l; move |p: &mut Painter| { p.placed.push(hero(at)); p.shape(&shape(look), l); } };
        // Behind it one cannot be seen, before it one can: on both sides of the edge.
        let behind = [[14.6, 3.0, 0.0], [15.5, 3.0, 0.0], [16.0, 3.0, 0.0]];
        let before = [[14.0, 6.0, 0.0], [15.5, 6.0, 0.0], [16.0, 6.0, 0.0]];
        let [a, b, c, d, e, f] = draw([&see(behind[0]), &see(behind[1]), &see(behind[2]), &see(before[0]), &see(before[1]), &see(before[2])]);
        for (shot, at, want) in [(a, behind[0], GREY), (b, behind[1], GREY), (c, behind[2], GREY), (d, before[0], RED), (e, before[1], RED), (f, before[2], RED)] {
            println!("{view:?} {at:?}");
            let (x, y) = spot(view, look, at, [0.0, -4.0]);
            shot.has(x, y, want);
        }
    }
}

#[test]
fn coloured_cells_lie_on_the_ground() {
    // A road on the second layer, a slope, a tree, and a high cell with one behind it.
    let mid = [1.0, 1.0];
    for view in [ISO, SQUARE] {
        let l = library(view, json!({ "size": [3, 3], "heights": "000\n020\n000\n", "layers": { "a": layer("ggg\nggg\nngg\n"), "b": layer("..r\n...\n..t\n") } }));
        let red = [250, 0, 0, 255];
        let hidden = if view.kind == Look::Iso { [0, 0] } else { [1, 0] };
        let marks = [mark(&[[2, 0], [0, 2], [2, 2], hidden, [-1, 0], [3, 3]], red)];
        let half = [250, 0, 0, 128];
        let others = [mark(&[[2, 0], [2, 0]], half), mark(&[[0, 2]], red), mark(&[[0, 2]], [0, 0, 250, 255])];
        let see = |marks: Vec<Mark>, who: Option<Placed>| { let l = &l; move |p: &mut Painter| { p.marks = marks.clone(); p.placed.extend(who.clone()); p.shape(&shape(mid), l); } };
        let blue_hero = || { let mut h = hero([1.6, 2.0, 0.0]); h.clip.set.insert("tone".into(), "#640064".into()); h };
        let [first, all, more, last] = draw([&see(vec![], None), &see(marks.to_vec(), Some(blue_hero())), &see(others.to_vec(), None), &see(vec![], None)]);
        let has = |shot: &Shot, place, by, want| { println!("{view:?} {place:?}"); let (x, y) = spot(view, mid, place, by); shot.has(x, y, want); };
        has(&first, [2.0, 0.0, 0.0], [0.0; 2], BLUE);
        has(&all, [2.0, 0.0, 0.0], [0.0; 2], RED);
        // The far edge of the slope is a step up.
        has(&all, [0.0, 1.6, 0.9], [0.0; 2], RED);
        has(&all, [2.0, 2.0, 0.0], [4.0, 0.0], RED);
        has(&all, [1.6, 2.0, 0.0], [-1.0, -2.0], [100, 0, 100]);
        has(&first, [2.0, 2.0, 0.0], [0.0, 1.0], BROWN);
        has(&all, [2.0, 2.0, 0.0], [0.0, 2.0], BROWN);
        has(&all, [hidden[0] as f32, hidden[1] as f32, 0.0], [0.0; 2], GREEN);
        // The same cell twice in a mark is filled once. Of two marks the later one is on top.
        has(&more, [2.0, 0.0, 0.0], [0.0; 2], [125, 0, 124]);
        has(&more, [0.0, 2.0, 0.5], [0.0; 2], BLUE);
        assert!(first.0 == last.0, "a mark was left");
    }
}

#[test]
fn a_flat_tile_over_several_cells_lies_under_what_is_on_it() {
    let look = [1.0, 1.0];
    let l = library(SQUARE, json!({ "size": [3, 3], "layers": { "a": layer("ggg\nggg\nggg\n"), "b": layer("u\n") } }));
    let [p] = draw([&|p| { p.marks.push(mark(&[[1, 1]], [250, 0, 0, 255])); p.placed.push(hero([0.0, 0.0, 0.0])); p.shape(&shape(look), &l); }]);
    for (place, by, want) in [([0.0, 0.0, 0.0], [0.0, -1.0], RED), ([0.0, 0.0, 0.0], [5.0, 1.0], GREY), ([0.0, 1.0, 0.0], [0.0; 2], GREY), ([1.0, 1.0, 0.0], [0.0; 2], RED), ([2.0, 2.0, 0.0], [0.0; 2], GREEN)] { let (x, y) = spot(SQUARE, look, place, by); p.has(x, y, want); }
}

#[test]
fn a_sign_lies_on_its_cell_under_what_stands_there() {
    let mid = [1.0, 1.0];
    for view in [ISO, SQUARE] {
        let mut l = library(view, json!({ "size": [3, 3], "heights": "000\n020\n000\n", "layers": { "a": layer("ggg\nggg\nggg\n") } }));
        l.art.insert("?sign".into(), tall(4, 4, BLUE));
        let sign = |cell, art: &str, zoom| Sign { map: "m".into(), cell, art: art.into(), zoom };
        let signs = [sign([2, 1], "?sign", 1.0), sign([1, 1], "?sign", 0.5), sign([1, 2], "?sign", 1.0), sign([5, 5], "?sign", 1.0), sign([0, 2], "?gone", 1.0)];
        let [with, bare] = draw([&|p| { p.signs = signs.to_vec(); p.marks.push(mark(&[[2, 1]], [250, 0, 0, 255])); p.placed.push(hero([1.0, 2.0, 0.0])); p.shape(&shape(mid), &l); }, &|p| p.shape(&shape(mid), &l)]);
        let has = |shot: &Shot, place, by, want| { println!("{view:?} {place:?}"); let (x, y) = spot(view, mid, place, by); shot.has(x, y, want); };
        // Over the colour of its cell, at its height and its zoom, and under the hero.
        has(&with, [2.0, 1.0, 0.0], [0.0; 2], BLUE);
        has(&with, [2.0, 1.0, 0.0], [4.0, 0.0], RED);
        has(&with, [1.0, 1.0, 2.0], [0.0; 2], BLUE);
        has(&with, [1.0, 1.0, 2.0], [3.0, 0.0], GREEN);
        has(&with, [1.0, 2.0, 0.0], [0.0, -1.0], RED);
        has(&with, [0.0, 2.0, 0.0], [0.0; 2], GREEN);
        // They are for one picture.
        has(&bare, [2.0, 1.0, 0.0], [0.0; 2], GREEN);
    }
}

/// The pixels of one cell with hard edges, which fit those around them.
fn pixels(view: View) -> Picture {
    let raw: Vec<u8> = (0..8).flat_map(|y| (0..16).map(move |x| (x, y))).flat_map(|(x, y)| {
        let p = view.to_ground([x as f32 + 0.5 + if view.kind == Look::Iso { -8.0 } else { 0.0 }, y as f32 + 0.5]);
        if p.map(f32::round) == [0.0; 2] { [0, 200, 0, 255] } else { [0; 4] }
    }).collect();
    picture([16, 8], raw)
}

/// A picture with all its smaller levels, which nothing here looks at closely.
fn picture(size: [u32; 2], raw: Vec<u8>) -> Picture {
    let (mut levels, mut at) = (vec![raw], size);
    while at != [1, 1] { at = at.map(|n| (n / 2).max(1)); levels.push(vec![200; (at[0] * at[1] * 4) as usize]); }
    Picture { size, levels }
}

#[test]
fn neighbours_meet_without_a_line() {
    let row = "g".repeat(40) + "\n";
    let map = json!({ "size": [40, 40], "layers": { "a": layer(&row.repeat(40)) } });
    for view in [ISO, SQUARE] {
        let mut kinds = vec![library(view, map.clone())];
        // The same as pictures made of pixels, and as clips.
        let mut p = library(view, map.clone());
        p.tiles.insert("a.tiles.csv".into(), Arc::new(TileSet::parse("tile,show\ngrass,grass.png\n").unwrap()));
        p.pictures.insert("grass.png".into(), Arc::new(pixels(view)));
        kinds.push(p);
        let mut c = library(view, map.clone());
        let mut clip = Scene { size: [16.0, 8.0], background: String::new(), ..Scene::new("Grass") };
        clip.layers[0].keys[0].shapes = vec![Shape::art("a", "grass.svg", 0.0, 0.0, 16.0, 8.0)];
        c.clips.insert("Grass.clip.yaml".into(), Arc::new(clip));
        c.tiles.insert("a.tiles.csv".into(), Arc::new(TileSet::parse("tile,show\ngrass,Grass.clip.yaml\n").unwrap()));
        kinds.push(c);
        for (k, l) in kinds.iter().enumerate() {
            let at = |zoom: f32, look: [f32; 2]| Shape { zoom, ..shape(look) };
            let shots = [at(1.0, [20.0, 20.0]), at(1.37, [20.0, 20.0]), at(2.0, [20.3, 19.1]), at(1.0, [19.77, 20.4]), at(1.37, [18.1, 20.21]), at(0.99, [20.0, 20.0])];
            let paints = shots.map(|s| move |p: &mut Painter| p.shape(&s, l));
            for (n, shot) in draw(std::array::from_fn::<&dyn Fn(&mut Painter), 6, _>(|i| &paints[i])).iter().enumerate() {
                for y in 0..SIZE { for x in 0..SIZE { let i = ((y * SIZE + x) * 4) as usize; assert!(shot.0[i..i + 3].iter().zip(GREEN).all(|(a, b)| a.abs_diff(b) <= 1), "{view:?}, kind {k}, picture {n}: a line at {x}, {y}: {:?}", &shot.0[i..i + 3]); } }
            }
        }
        // Many of one picture are one step for the graphics card.
        let mut p = Painter::new();
        p.begin([0.0, 0.0], 1.0);
        p.shape(&shape([20.0, 20.0]), &kinds[1]);
        p.finish();
        assert!(matches!(p.steps[..], [Step::Clip(_), Step::Picture { crisp: true, .. }, Step::Unclip(_)]), "{:?}", p.steps);
    }
}

#[test]
fn a_box_is_a_window_onto_the_map() {
    let row = "g".repeat(9) + "\n";
    let l = library(SQUARE, json!({ "size": [9, 9], "layers": { "a": layer(&row.repeat(9)), "b": { "hidden": true, "legend": { "r": "road" }, "rows": "rrrrrrrrr\n".repeat(9) } } }));
    let small = Shape { x: 10.0, y: 20.0, w: 30.0, h: 20.0, look: None, ..shape([0.0; 2]) };
    let mut scene = Scene::new("Move");
    scene.layers[0].keys[0].shapes = vec![Shape { look: Some([-20.0, 0.0]), ..small.clone() }];
    let mut end = scene.layers[0].keys[0].clone();
    scene.layers[0].keys[0].tween = Some(strobe_player::Ease::Linear);
    (end.at, end.shapes[0].look) = (11, Some([28.0, 8.0]));
    scene.layers[0].keys.push(end);
    let tinted = Shape { opacity: 0.5, tint: Some("#0000fa".into()), tinted: 1.0, ..small.clone() };
    let [a, b, start, half] = draw([&|p| p.shape(&small, &l), &|p| p.shape(&tinted, &l), &|p| p.scene(&scene, 1, &l), &|p| p.scene(&scene, 6, &l)]);
    for (x, y, want) in [(11, 21, GREEN), (38, 38, GREEN), (8, 30, [255; 3]), (42, 30, [255; 3]), (25, 18, [255; 3]), (25, 42, [255; 3])] { a.has(x, y, want); half.has(x, y, want); start.has(x, y, [255; 3]); }
    b.has(25, 30, [128, 128, 253]);
}

/// Run it by hand: cargo test --release -p strobe-gpu --test maps -- --ignored --nocapture
#[test]
#[ignore = "measures the time"]
fn a_large_map_is_quick() {
    let n = 256;
    for kind in ["svg", "clips", "png"] {
        let view = View { kind: Look::Iso, size: [64.0, 32.0], up: 16.0 };
        let mut l = library(ISO, json!({ "size": [1, 1] }));
        let line = |pick: &dyn Fn(usize, usize) -> char| (0..n).flat_map(|r| (0..n).map(move |c| (c, r)).chain([(n, r)])).map(|(c, r)| if c == n { '\n' } else { pick(c, r) }).collect::<String>();
        let ground = line(&|c, r| if (c / 5 + r / 7) % 4 == 0 { 'p' } else { 'g' });
        let roads = line(&|c, r| if c % 9 == 0 || r % 11 == 0 { 'r' } else { '.' });
        let things = line(&|c, r| if c % 12 == 5 && r % 10 == 3 { 'H' } else if (c * 7 + r * 3) % 13 == 0 && c % 12 < 4 { 't' } else { '.' });
        let heights = line(&|c, r| if (c / 8) % 3 == 1 && (r / 8) % 2 == 1 { '2' } else { '0' });
        let map = json!({ "strobe": 1, "name": "Large", "size": [n, n], "tiles": "a.tiles.csv", "view": view, "heights": heights, "layers": { "a": layer(&ground), "b": layer(&roads), "c": layer(&things) } });
        l.maps.insert("a.map.yaml".into(), Arc::new(Map::from_value(&map).unwrap()));
        let svg = |w: u32, h: u32, d: &str, c| Arc::new(Art::parse(&format!("<svg viewBox=\"0 0 {w} {h}\"><path d=\"{d}\" fill=\"{}\"/></svg>", hex(c))).unwrap());
        l.art.insert("grass.svg".into(), svg(64, 32, "M32 0L64 16L32 32L0 16Z", GREEN));
        l.art.insert("road.svg".into(), svg(64, 32, "M32 0L64 16L32 32L0 16Z", BLUE));
        l.art.insert("tree.svg".into(), svg(64, 80, "M32 0C50 0 58 16 52 28C60 40 50 52 37 52L37 64L27 64L27 52C14 52 4 40 12 28C6 16 14 0 32 0Z", BROWN));
        l.art.insert("house.svg".into(), tall(160, 144, GREY));
        l.clips.insert("Plate.clip.yaml".into(), block(64, 32));
        let mut tiles = TILES.to_owned();
        if kind != "clips" { tiles = tiles.replace("Plate.clip.yaml", "road.svg").replace("tone=#0000fa", ""); }
        if kind == "png" {
            tiles = tiles.replace(".svg", ".png");
            for (name, w, h) in [("grass", 64, 32), ("road", 64, 32), ("tree", 64, 80), ("house", 160, 144)] {
                l.pictures.insert(format!("{name}.png"), Arc::new(picture([w, h], vec![200; (w * h * 4) as usize])));
            }
        }
        l.tiles.insert("a.tiles.csv".into(), Arc::new(TileSet::parse(&tiles).unwrap()));
        let adapter = pollster::block_on(wgpu::Instance::default().request_adapter(&wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, ..Default::default() })).unwrap();
        let (d, q) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
        let size = (1920, 1080);
        let target = d.create_texture(&wgpu::TextureDescriptor { label: None, size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: common::FORMAT, usage: wgpu::TextureUsages::RENDER_ATTACHMENT, view_formats: &[] });
        let (mut board, mut painter) = (Board::new(&d, common::FORMAT), Painter::new());
        let mut times: Vec<[f64; 2]> = vec![];
        for f in 0..400 {
            let t = f as f32 / 400.0;
            let look = [60.0 + 130.0 * t, 90.0 + 60.0 * (t * 9.0).sin()];
            let start = std::time::Instant::now();
            painter.begin([0.0, 0.0], 1.0);
            painter.placed.extend((0..50).map(|i| { let mut h = hero([look[0] - 12.0 + (i % 10) as f32 * 2.7 + t, look[1] - 10.0 + (i / 10) as f32 * 4.3 + t * 2.0, 0.0]); (h.clip.w, h.clip.h) = (32.0, 48.0); h }));
            painter.marks.push(mark(&(0..400).map(|i| [look[0] as i32 - 10 + i % 20, look[1] as i32 - 10 + i / 20]).collect::<Vec<_>>(), [250, 220, 0, 90]));
            painter.shape(&Shape { w: 1920.0, h: 1080.0, ..shape(look) }, &l);
            let painted = start.elapsed().as_secs_f64() * 1000.0;
            let mut e = d.create_command_encoder(&Default::default());
            board.draw(&d, &q, &mut e, &target.create_view(&Default::default()), size, [1.0; 3], &mut painter);
            q.submit([e.finish()]);
            d.poll(wgpu::PollType::wait_indefinitely()).unwrap();
            times.push([painted, start.elapsed().as_secs_f64() * 1000.0]);
        }
        let of = |i: usize| { let mut all: Vec<f64> = times.iter().map(|t| t[i]).collect(); all.sort_by(f64::total_cmp); format!("middle {:.2} ms, 1 in 100 over {:.2}, most {:.2}", all[200], all[396], all[399]) };
        println!("{kind} on {}: {} corners, {} steps", adapter.get_info().name, painter.mesh.vertices.len(), painter.steps.len());
        println!("  painting: {}\n  with the graphics card: {}", of(0), of(1));
    }
}
