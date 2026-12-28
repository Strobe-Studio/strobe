//! Looking at a map: places and tiles that have nothing to show, how it is looked at, and what the window is told.
use serde_json::{Value, json};
use std::fs;
use std::path::PathBuf;
use strobe_core::Project;
use strobe_core::look::{Ask, Look};
use strobe_player::{Painter, Shape};

const EXAMPLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/first-bounce");
const HILL: &str = "levels/hill.map.yaml";

/// A project with some files of the example.
struct Room(PathBuf);
impl Drop for Room { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
impl Room {
    fn new(name: &str) -> Room {
        let r = Room(std::env::temp_dir().join(format!("strobe-look-{name}-{}", std::process::id())));
        let _ = fs::remove_dir_all(&r.0);
        for f in ["strobe.yaml", HILL, "levels/meadow.tiles.csv", "levels/kinds.yaml", "library/Hero.clip.yaml", "library/Coin.clip.yaml", "library/tiles/Water.clip.yaml", "library/tiles/grass.svg", "library/tiles/road.svg", "library/tiles/tree.svg", "library/tiles/house.svg", "library/tiles/ramp-north.svg"] {
            r.write(f, &fs::read_to_string(PathBuf::from(EXAMPLE).join(f)).unwrap());
        }
        r
    }
    fn write(&self, path: &str, text: &str) { let to = self.0.join(path); fs::create_dir_all(to.parent().unwrap()).unwrap(); fs::write(to, text).unwrap(); }
    fn change(&self, path: &str, from: &str, to: &str) { let t = fs::read_to_string(self.0.join(path)).unwrap(); assert!(t.contains(from), "{from}"); self.write(path, &t.replace(from, to)); }
    fn look(&self) -> Look { Look::open(&Project::open(self.0.to_str().unwrap()).unwrap(), HILL) }
}

fn ask(l: &mut Look, v: Value) { l.run(serde_json::from_value::<Ask>(v).unwrap()); }
/// What the painter was handed for a view of 800 by 600.
fn painted(l: &Look) -> Painter { let mut p = Painter::new(); l.paint(&mut p, 800.0, 600.0, 1.0); p }
fn clips(p: &Painter) -> Vec<(&str, f32)> { p.placed.iter().map(|p| { let s: &Shape = &p.clip; (s.src.as_deref().unwrap(), s.opacity) }).collect() }
fn room(l: &mut Look) { ask(l, json!({ "do": "room", "w": 800, "h": 600, "ratio": 1 })); }
/// All cells that can be pointed at.
fn cells(l: &Look) -> Vec<(i32, i32)> { let mut all = vec![]; for y in (0..600).step_by(4) { for x in (0..800).step_by(4) { let v = l.at([x as f32, y as f32]); if v != Value::Null { all.push((v["column"].as_i64().unwrap() as i32, v["row"].as_i64().unwrap() as i32)); } } } all.sort(); all.dedup(); all }

#[test]
fn places_look_like_their_kind() {
    let r = Room::new("kinds");
    let l = r.look();
    assert!(l.wrong().is_none() && l.notes().next().is_none());
    let p = painted(&l);
    // Two starts stand in as the hero, see-through. A danger has a flag of its color.
    assert_eq!(clips(&p), [("library/Hero.clip.yaml", 0.6), ("?flag-#ef4444", 1.0), ("library/Hero.clip.yaml", 0.6)]);
    // One without a kind, and one whose kind nobody described, get a color from their names: always the same.
    r.change(HILL, "kind: danger, ", "");
    r.change(HILL, "way-in: {kind: start", "way-in: {kind: goal");
    let l = r.look();
    let all = painted(&l);
    let flags: Vec<_> = clips(&all).iter().map(|c| c.0.to_owned()).collect();
    assert!(flags[0].starts_with("?flag-#") && flags[1].starts_with("?flag-#") && flags[0] != flags[1], "{flags:?}");
    assert_eq!(clips(&painted(&r.look())), clips(&all));
    // More than one on a cell: side by side on the screen, and smaller.
    r.change(HILL, "at: [5, 2], covers: [2, 1]", "at: [6, 4]");
    let p = painted(&r.look());
    let [a, b] = [&p.placed[1], &p.placed[2]];
    assert!(a.at[0] < b.at[0] && a.at[1] > b.at[1] && (a.at[0] + a.at[1] - 10.0).abs() < 1e-4 && b.clip.h < 48.0, "{a:?} {b:?}");
}

#[test]
fn kinds_may_say_more_or_be_broken() {
    let r = Room::new("words");
    r.write("levels/kinds.yaml", "strobe: 1\nlater: 4\nkinds:\n  start:\n    stand_in: {clip: library/Gone.clip.yaml, set: {a: 1}, other: 2}\n    color: \"#0000ff\"\n    fields: {side: {type: text}}\n  danger: 5\n");
    let mut l = r.look();
    assert_eq!(l.notes().next(), None);
    let p = painted(&l);
    assert_eq!(clips(&p)[0], ("?flag-#0000ff", 1.0));
    r.write("levels/kinds.yaml", "strobe: 1\nkinds:\n  start: {color: [\n");
    assert!(l.refresh());
    let says = l.state()["note"].as_str().unwrap().to_owned();
    assert!(says.starts_with("levels/kinds.yaml, line ") && l.wrong().is_none(), "{says}");
    // Without the file, everything has a flag.
    fs::remove_file(r.0.join("levels/kinds.yaml")).unwrap();
    assert!(l.refresh() && l.state()["note"].is_null() && clips(&painted(&l)).iter().all(|c| c.0.starts_with("?flag-")));
}

#[test]
fn a_tile_without_a_picture_is_seen() {
    let r = Room::new("tiles");
    let whole = painted(&r.look()).mesh.vertices.len();
    r.change(HILL, "H......k", "H.......");
    assert!(painted(&r.look()).mesh.vertices.len() < whole);
    // A road whose file is gone lies flat with its letters, which make room for numbers.
    fs::remove_file(r.0.join("library/tiles/road.svg")).unwrap();
    let mut l = r.look();
    room(&mut l);
    let signs = |l: &Look| painted(l).signs.iter().map(|s| s.art.clone()).collect::<Vec<_>>();
    // One of the six is under the name of a place.
    assert_eq!(signs(&l), vec!["?letters-roa"; 5]);
    ask(&mut l, json!({ "do": "show", "column": "cost" }));
    let with = signs(&l);
    assert!(with.iter().all(|s| s.starts_with("?number-")) && with.contains(&"?number-0.5".into()), "{with:?}");
    // A tile that the set does not have is seen too, and so is everything without the set.
    fs::remove_file(r.0.join("levels/meadow.tiles.csv")).unwrap();
    assert!(l.refresh() && l.wrong().is_none() && l.state()["note"].as_str().unwrap().starts_with("levels/meadow.tiles.csv: "), "{}", l.state());
    assert!(signs(&l).contains(&"?letters-gra".into()), "{:?}", signs(&l));
}

#[test]
fn it_is_moved_and_stays_there() {
    let r = Room::new("view");
    let mut l = r.look();
    room(&mut l);
    let zoom = |l: &Look| l.state()["zoom"].as_f64().unwrap();
    // Every cell can be pointed at, unless the hill is before it.
    assert!(cells(&l).len() >= 39, "{:?}", cells(&l));
    let whole = zoom(&l);
    assert!(whole > 1.0);
    // It does not move when something higher stands on the map, only when the map gets another size.
    let before = cells(&l);
    r.change(HILL, "t.......", "H.......");
    assert!(l.refresh() && zoom(&l) == whole);
    assert!(before.iter().filter(|c| cells(&l).contains(c)).count() >= 39);
    r.change(HILL, "size: [8, 5]", "size: [12, 5]");
    assert!(l.refresh() && zoom(&l) < whole);
    r.change(HILL, "size: [12, 5]", "size: [8, 5]");
    r.change(HILL, "H.......", "t.......");
    assert!(l.refresh() && zoom(&l) == whole);
    // It zooms at the pointer: the cell there stays the same.
    let at = [500.0, 330.0];
    let was = l.at(at);
    assert!(was["column"].is_number());
    for by in [1.4, 1.4, 0.8, 0.5, 2.0] { ask(&mut l, json!({ "do": "zoom", "by": by, "x": at[0], "y": at[1] })); assert_eq!(l.at(at), was); }
    ask(&mut l, json!({ "do": "move", "x": 100, "y": -40 }));
    assert_eq!(l.at([at[0] + 100.0, at[1] - 40.0]), was);
    // Neither a change of the file nor an eye moves it.
    let before = cells(&l);
    r.change(HILL, "gggrgggg\n      gggrgggg", "gggrgggg\n      wwwrgggg");
    assert!(l.refresh() && !l.refresh());
    ask(&mut l, json!({ "do": "layer", "id": "things", "on": false }));
    assert_eq!(cells(&l), before);
    ask(&mut l, json!({ "do": "own" }));
    assert_eq!(zoom(&l), 1.0);
    ask(&mut l, json!({ "do": "whole" }));
    assert!((zoom(&l) - whole).abs() < 0.01 * whole);
    // It cannot be lost, nor zoomed away.
    for _ in 0..50 { ask(&mut l, json!({ "do": "move", "x": 5000, "y": 5000 })); ask(&mut l, json!({ "do": "zoom", "by": 0.1, "x": 0, "y": 0 })); }
    assert!(zoom(&l) >= 0.05 && painted(&l).mesh.vertices.len() > 100);
}

#[test]
fn it_says_what_is_on_a_cell() {
    let r = Room::new("cell");
    let mut l = r.look();
    room(&mut l);
    let find = |l: &Look, want: [i64; 2]| (0..60 * 80).map(|i| l.at([(i % 80) as f32 * 10.0, (i / 80) as f32 * 10.0])).find(|v| v["column"] == want[0] && v["row"] == want[1]).unwrap();
    assert_eq!(find(&l, [4, 2]), json!({ "column": 4, "row": 2, "height": 2, "tiles": [{ "layer": "Ground", "tile": "grass" }], "objects": [] }));
    // A house covers more than its own cell, and so does a place.
    assert_eq!(find(&l, [2, 4])["tiles"][0], json!({ "layer": "Things", "tile": "house" }));
    assert_eq!(find(&l, [6, 2])["objects"], json!(["trap"]));
    assert_eq!(l.at([1.0, 1.0]), Value::Null);
    // From a cell: how many can be reached, until it ends.
    ask(&mut l, json!({ "do": "from" }));
    assert_eq!(l.state()["from"], json!({ "cell": null, "count": 0 }));
    let at = (0..60 * 80).map(|i| [(i % 80) as f32 * 10.0, (i / 80) as f32 * 10.0]).find(|p| { let v = l.at(*p); v["column"] == 6 && v["row"] == 4 }).unwrap();
    ask(&mut l, json!({ "do": "press", "x": at[0], "y": at[1] }));
    assert_eq!(l.state()["from"]["cell"], json!([6, 4]));
    let count = l.state()["from"]["count"].as_u64().unwrap();
    assert!((8..30).contains(&count), "{count}");
    assert_eq!(painted(&l).marks.iter().map(|m| m.cells.len()).sum::<usize>(), count as usize + 1);
    ask(&mut l, json!({ "do": "show", "column": null }));
    assert!(l.state()["from"].is_null() && painted(&l).marks.is_empty());
}

#[test]
fn an_eye_is_only_for_looking() {
    let r = Room::new("eyes");
    let mut l = r.look();
    let text = fs::read(r.0.join(HILL)).unwrap();
    let s = l.state();
    assert_eq!(s["layers"], json!([{ "id": "things", "name": "Things", "on": true }, { "id": "ground", "name": "Ground", "on": true }]));
    assert_eq!((&s["columns"], &s["view"], &s["size"], &s["objects"]), (&json!(["walk", "cost"]), &json!("isometric"), &json!([8, 5]), &json!(true)));
    let all = painted(&l).mesh.vertices.len();
    ask(&mut l, json!({ "do": "layer", "id": "things", "on": false }));
    ask(&mut l, json!({ "do": "objects", "on": false }));
    assert_eq!((l.state()["layers"][0]["on"].clone(), painted(&l).placed.len()), (json!(false), 0));
    assert!(painted(&l).mesh.vertices.len() < all);
    assert_eq!(fs::read(r.0.join(HILL)).unwrap(), text);
    // What the file hides is hidden at first.
    r.change(HILL, "    name: Ground\n", "    name: Ground\n    hidden: true\n");
    assert_eq!(r.look().state()["layers"][1]["on"], false);
}

#[test]
fn a_mistake_is_told_with_its_line_and_the_last_good_one_stays() {
    let r = Room::new("wrong");
    let mut l = r.look();
    let good = painted(&l).mesh.vertices.len();
    r.change(HILL, "      ....t...\n", "      ....t....\n");
    assert!(l.refresh());
    assert_eq!(l.state()["wrong"]["line"], l.wrong().unwrap().line);
    let line = fs::read_to_string(r.0.join(HILL)).unwrap().lines().position(|x| x == "      ....t....").unwrap() + 1;
    assert_eq!(l.wrong().unwrap().line, line, "{:?}", l.wrong());
    assert_eq!(painted(&l).mesh.vertices.len(), good);
    r.change(HILL, "      ....t....\n", "      ....t...\n");
    assert!(l.refresh() && l.wrong().is_none());
    fs::remove_file(r.0.join(HILL)).unwrap();
    assert!(l.refresh() && l.wrong().is_some());
}

#[test]
fn what_the_window_is_told_stays_small() {
    let r = Room::new("small");
    let long = "very-long-name-".repeat(20);
    let columns: Vec<String> = (0..200).map(|i| format!("column-{i}")).collect();
    let tiles: String = (0..200).map(|i| format!("tile-{i},{long}{i}{}\n", ",x".repeat(199))).collect();
    r.write("levels/meadow.tiles.csv", &format!("tile,{}\n{tiles}", columns.join(",")));
    let letters: Vec<char> = ('a'..='z').chain('A'..='Z').collect();
    let layers: String = (0..32).map(|l| format!("  layer-{l}:\n    name: {long}\n    legend: {{{}}}\n    rows: |\n      {}\n", letters.iter().enumerate().map(|(i, c)| format!("{c}: tile-{}", (i + l * 3) % 200)).collect::<Vec<_>>().join(", "), letters.iter().collect::<String>())).collect();
    let objects: String = (0..300).map(|i| format!("  {long}{i}: {{at: [1, 0]}}\n")).collect();
    r.write(HILL, &format!("strobe: 1\nname: {long}\nsize: [52, 40]\nview: {{kind: square, size: [16, 16]}}\ntiles: levels/meadow.tiles.csv\nlayers:\n{layers}objects:\n{objects}"));
    let mut l = r.look();
    assert!(l.wrong().is_none(), "{:?}", l.wrong());
    ask(&mut l, json!({ "do": "show", "column": "column-0" }));
    let s = l.state();
    assert!(s["words"].as_array().unwrap().len() > 8 && s["words"][20]["color"] == s["words"][7]["color"], "{s}");
    assert!(s.to_string().len() < 20_000, "{}", s.to_string().len());
    room(&mut l);
    let most = (0..30).map(|x| l.at([20.0 + x as f32, 60.0]).to_string().len()).max().unwrap();
    assert!(most < 20_000, "{most}");
}
