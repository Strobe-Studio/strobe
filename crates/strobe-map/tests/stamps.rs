//! Stamps, the changes to objects, and the limits a map keeps to.
use serde_json::{json, Value};
use std::sync::Arc;
use strobe_map::{Cells, Limits, Map, MapEditor, Stamp, TileSet, problems};

const TILES: &str = include_str!("../../../examples/first-bounce/levels/meadow.tiles.csv");

fn tiles() -> Arc<TileSet> { Arc::new(TileSet::parse(TILES).unwrap()) }

/// A tile set with a ramp for each side, for turning and flipping.
const RAMPS: &str = "tile,letter,show,covers,high,slope,set,walk,cost\n\
grass,g,,,,,,yes,1\n\
ramp-north,n,,,,north,,yes,2\n\
ramp-east,e,,,,east,,yes,2\n\
ramp-south,s,,,,south,,yes,2\n\
ramp-west,w,,,,west,,yes,2\n";

fn ramps() -> Arc<TileSet> { Arc::new(TileSet::parse(RAMPS).unwrap()) }

/// The example map: 8 by 5, ground all grass, things empty.
fn map() -> Map {
    Map::from_value(&json!({
        "strobe": 1, "name": "Hill", "size": [8, 5], "view": { "kind": "iso", "size": [64, 32], "up": 16 }, "tiles": "levels/meadow.tiles.csv",
        "heights": "00000000\n00011100\n00012100\n00011100\n00000000\n",
        "layers": { "ground": { "name": "Ground", "legend": { "g": "grass", "w": "water", "r": "road" }, "rows": "gggggggg\ngggggggg\ngggggggg\ngggggggg\ngggggggg\n" }, "things": { "name": "Things", "legend": { "t": "tree", "H": "house" }, "rows": "........\n........\n........\n........\n........\n" } },
    })).unwrap()
}

fn editor() -> MapEditor { MapEditor::new(map(), tiles()) }

fn run(ed: &mut MapEditor, change: Value) -> Result<(), String> { ed.run(serde_json::from_value(change).unwrap()) }

/// 1. A stamp puts its tiles, and undo and redo go back and forth.
#[test]
fn stamp_places_and_undoes() {
    let mut ed = editor();
    let before = ed.map().clone();
    run(&mut ed, json!({"do":"stamp","at":[1,1],"stamp":{
        "size":[2,2],"legend":{"g":"grass","w":"water"},"layers":{"ground":["gg","ww"]},"empty":false
    }})).unwrap();
    assert_eq!(ed.map().get(0, 1, 1), Some("grass"));
    assert_eq!(ed.map().get(0, 2, 2), Some("water"));
    assert_eq!(ed.map().get(0, 1, 2), Some("water"));
    assert!(ed.undo(), "undo failed");
    assert_eq!(ed.map(), &before, "undo did not put the map back");
    assert!(ed.redo(), "redo failed");
    assert_eq!(ed.map().get(0, 2, 2), Some("water"), "redo did not put the stamp back");
}

/// 2. Empty cells of a stamp leave what is there, unless the stamp says `empty`.
#[test]
fn empty_cells_leave_what_is_there() {
    let mut ed = editor();
    run(&mut ed, json!({"do":"stamp","at":[0,0],"stamp":{
        "size":[2,2],"legend":{"w":"water"},"layers":{"ground":["w.",".."]},"empty":false
    }})).unwrap();
    assert_eq!(ed.map().get(0, 0, 0), Some("water"), "the w should put water");
    assert_eq!(ed.map().get(0, 1, 0), Some("grass"), "the dot should leave the grass");
    assert_eq!(ed.map().get(0, 0, 1), Some("grass"), "the dot should leave the grass");
}

/// 3. A stamp with `empty` true clears the cells its dots stand on.
#[test]
fn empty_stamp_clears() {
    let mut ed = editor();
    run(&mut ed, json!({"do":"stamp","at":[0,0],"stamp":{
        "size":[2,2],"legend":{},"layers":{"ground":["..",".."]},"empty":true
    }})).unwrap();
    assert_eq!(ed.map().get(0, 0, 0), None, "the dot did not clear the cell");
    assert_eq!(ed.map().get(0, 1, 1), None);
}

/// 4. A stamp's heights go down with its tiles.
#[test]
fn stamp_heights() {
    let mut ed = editor();
    run(&mut ed, json!({"do":"stamp","at":[0,0],"stamp":{
        "size":[2,1],"legend":{"w":"water"},"layers":{"ground":["ww"]},"heights":["22"],"empty":false
    }})).unwrap();
    assert_eq!(ed.map().height(0, 0), 2);
    assert_eq!(ed.map().height(1, 0), 2);
}

/// 5. Copying an area and stamping it again puts the same cells.
#[test]
fn copy_then_stamp_reproduces() {
    let mut ed = editor();
    run(&mut ed, json!({"do":"box","layer":"ground","from":[2,2],"to":[3,3],"tile":"water","outline":false})).unwrap();
    let stamp = ed.copy(Cells::new([2, 2], [3, 3]), &["ground"]);
    assert_eq!(stamp.size, [2, 2]);
    run(&mut ed, json!({"do":"stamp","at":[5,1],"stamp":serde_json::to_value(&stamp).unwrap()})).unwrap();
    assert_eq!(ed.map().get(0, 5, 1), Some("water"));
    assert_eq!(ed.map().get(0, 6, 2), Some("water"));
    // The patch it was copied from is still there.
    assert_eq!(ed.map().get(0, 2, 2), Some("water"));
}

/// 6. A quarter turn turns a slope tile's name to the direction it faces, and four turns change nothing.
#[test]
fn turn_renames_slope_tiles() {
    let ramps = ramps();
    let stamp = Stamp {
        size: [1, 1],
        legend: [('n', "ramp-north".to_string())].into_iter().collect(),
        layers: [("ground".to_string(), vec!["n".to_string()])].into_iter().collect(),
        heights: None, objects: vec![], empty: false,
    };
    let turned = stamp.turn(&ramps);
    assert_eq!(turned.legend[&'n'], "ramp-east", "north should turn to east");
    let twice = turned.turn(&ramps);
    assert_eq!(twice.legend[&'n'], "ramp-south");
    let four = twice.turn(&ramps).turn(&ramps);
    assert_eq!(four.legend[&'n'], "ramp-north", "four turns should come back");
}

/// 7. A tile with no slope keeps its name through a turn, and a turned name the tile set has not keeps the old one.
#[test]
fn turn_leaves_what_it_cannot_turn() {
    let ramps = ramps();
    let stamp = Stamp {
        size: [1, 1],
        legend: [('g', "grass".to_string())].into_iter().collect(),
        layers: [("ground".to_string(), vec!["g".to_string()])].into_iter().collect(),
        heights: None, objects: vec![], empty: false,
    };
    assert_eq!(stamp.turn(&ramps).legend[&'g'], "grass", "grass has no slope to turn");
    // The meadow tile set has no ramp-east, so a turned ramp-north keeps its name.
    let meadow = tiles();
    let north = Stamp {
        size: [1, 1],
        legend: [('n', "ramp-north".to_string())].into_iter().collect(),
        layers: [("ground".to_string(), vec!["n".to_string()])].into_iter().collect(),
        heights: None, objects: vec![], empty: false,
    };
    assert_eq!(north.turn(&meadow).legend[&'n'], "ramp-north", "ramp-east is not in the tile set");
}

/// 8. Copy, turn four times, stamp: nothing changed.
#[test]
fn copy_turn_four_times_stamp_changes_nothing() {
    let mut ed = editor();
    run(&mut ed, json!({"do":"box","layer":"ground","from":[2,2],"to":[3,3],"tile":"water","outline":false})).unwrap();
    let stamp = ed.copy(Cells::new([2, 2], [3, 3]), &["ground"]);
    let t = tiles();
    let turned = stamp.turn(&t).turn(&t).turn(&t).turn(&t);
    let before = ed.map().clone();
    run(&mut ed, json!({"do":"stamp","at":[2,2],"stamp":serde_json::to_value(&turned).unwrap()})).unwrap();
    assert_eq!(ed.map(), &before, "copy, turn four times, stamp should change nothing");
}

/// 9. A flip turns a slope tile's name the other way.
#[test]
fn flip_renames_slope_tiles() {
    let ramps = ramps();
    let stamp = Stamp {
        size: [2, 1],
        legend: [('e', "ramp-east".to_string())].into_iter().collect(),
        layers: [("ground".to_string(), vec!["ee".to_string()])].into_iter().collect(),
        heights: None, objects: vec![], empty: false,
    };
    let flipped = stamp.flip(&ramps);
    assert_eq!(flipped.legend[&'e'], "ramp-west", "east should flip to west");
    assert_eq!(flipped.layers["ground"], vec!["ee".to_string()]);
}

/// 10. An object can be added, changed and taken away, each as one undo step.
#[test]
fn objects_change_and_undo() {
    let mut ed = editor();
    let before = ed.map().clone();
    run(&mut ed, json!({"do":"add_object","object":{"id":"coin","name":"Coin","clip":"coin.clip.yaml","kind":"pickup","at":[2.0,2.0],"high":0.5}})).unwrap();
    assert_eq!(ed.map().objects.len(), 1);
    assert_eq!(ed.map().objects[0].called(), "Coin");
    assert!(ed.undo(), "undo of add failed");
    assert_eq!(ed.map(), &before);
    assert!(ed.redo());

    run(&mut ed, json!({"do":"change_object","id":"coin","name":"Gem"})).unwrap();
    assert_eq!(ed.map().objects[0].called(), "Gem");
    assert!(ed.undo(), "undo of change failed");
    assert_eq!(ed.map().objects[0].called(), "Coin");

    run(&mut ed, json!({"do":"remove_object","id":"coin"})).unwrap();
    assert_eq!(ed.map().objects.len(), 0);
    assert!(ed.undo(), "undo of remove failed");
    assert_eq!(ed.map().objects.len(), 1);
}

/// 11. A stamp's objects go down with it, at their place in the stamp.
#[test]
fn stamp_carries_objects() {
    let mut ed = editor();
    run(&mut ed, json!({"do":"stamp","at":[1,1],"stamp":{
        "size":[2,2],"legend":{"g":"grass"},"layers":{"ground":["gg","gg"]},
        "objects":[{"id":"coin","name":"Coin","clip":"coin.clip.yaml","kind":"pickup","at":[0.5,0.5]}],
        "empty":false
    }})).unwrap();
    assert_eq!(ed.map().objects.len(), 1);
    // The object was at [0.5, 0.5] in the stamp, put at [1, 1]: it stands at [1.5, 1.5].
    assert_eq!(ed.map().objects[0].at, [1.5, 1.5]);
}

/// 12. Limits are kept: a map too large, a tile not allowed, a layer not allowed, too many of a kind.
#[test]
fn limits_are_kept() {
    let mut ed = editor();
    ed.set_limits(Some(Limits { size: [4, 4], tiles: Some(vec!["grass".into()]), layers: Some(vec!["ground".into()]), objects: Some(vec![("coin".into(), 0, 2)]) }));
    // A map larger than the limit cannot be made.
    assert!(run(&mut ed, json!({"do":"resize","size":[8,8],"at":[0,0]})).is_err());
    // A tile not in the list cannot be put.
    assert!(run(&mut ed, json!({"do":"paint","layer":"ground","cells":[[0,0]],"tile":"water"})).is_err());
    // A layer not in the list cannot be added.
    assert!(run(&mut ed, json!({"do":"add_layer","name":"Roofs"})).is_err());
    // A third coin is one too many.
    for n in 0..3 {
        let _ = run(&mut ed, json!({"do":"add_object","object":{"id":format!("c{n}"),"name":"C","clip":"c.clip.yaml","kind":"coin","at":[0.0,0.0]}}));
    }
    assert_eq!(ed.map().objects.len(), 2, "the third coin should not fit");
}

/// 13. `problems` names a map that is too large, has a tile the tile set does not know, or has too many of a kind.
#[test]
fn problems_are_found() {
    let t = tiles();
    // A map larger than the limit.
    let m = map();
    let limits = Limits { size: [4, 4], tiles: None, layers: None, objects: None };
    assert!(problems(&m, &t, &limits).iter().any(|p| p.says.contains("smaller")), "the size should be named");
    // A tile the tile set does not know: a map whose legend holds a tile the tile set has not.
    let lava = Map::from_value(&json!({
        "strobe": 1, "name": "Lava", "size": [8, 5], "view": { "kind": "square", "size": [32, 32], "up": 8 }, "tiles": "levels/meadow.tiles.csv",
        "layers": { "ground": { "name": "Ground", "legend": { "g": "grass", "z": "lava" }, "rows": "gggggggg\nzgzgzgzg\ngggggggg\nzgzgzgzg\ngggggggg\n" } },
    })).unwrap();
    let limits = Limits { size: [8, 5], tiles: None, layers: None, objects: None };
    assert!(problems(&lava, &t, &limits).iter().any(|p| p.says.contains("lava")), "the unknown tile should be named");
    // A tile not in the allowed list, even though the tile set knows it: the meadow is all grass, so a list of water alone forbids it.
    let limits = Limits { size: [8, 5], tiles: Some(vec!["water".into()]), layers: None, objects: None };
    assert!(problems(&m, &t, &limits).iter().any(|p| p.says.contains("grass")), "a tile out of the list should be named");
    // Too many of a kind: three coins when the limit is two.
    let mut ed = editor();
    for n in 0..3 { run(&mut ed, json!({"do":"add_object","object":{"id":format!("c{n}"),"name":"C","clip":"c.clip.yaml","kind":"coin","at":[0.0,0.0]}})).unwrap(); }
    let coins = ed.map().clone();
    let limits = Limits { size: [8, 5], tiles: None, layers: None, objects: Some(vec![("coin".into(), 0, 2)]) };
    assert!(problems(&coins, &t, &limits).iter().any(|p| p.says.contains("coin")), "the too-many kinds should be named");
    // A missing required object is named with what the map needs.
    let empty = editor().map().clone();
    let limits = Limits { size: [8, 5], tiles: None, layers: None, objects: Some(vec![("start".into(), 1, 1)]) };
    assert!(problems(&empty, &t, &limits).iter().any(|p| p.says.contains("needs one start")), "the missing object should be named");
}

/// 14. A map within its limits has no problems.
#[test]
fn a_good_map_has_no_problems() {
    let m = map();
    let t = tiles();
    let limits = Limits { size: [8, 5], tiles: Some(vec!["grass".into(), "water".into(), "road".into(), "tree".into(), "house".into()]), layers: Some(vec!["ground".into(), "things".into()]), objects: None };
    let found = problems(&m, &t, &limits);
    assert!(found.is_empty(), "a map within its limits should have no problems, but: {found:?}");
}