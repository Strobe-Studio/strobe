//! Changing a map: every change, then undo, and the rules the editor keeps.
use serde_json::{json, Value};
use std::process::Command;
use std::sync::Arc;
use std::time::Instant;
use strobe_map::{Map, TileSet, Cells, MapEditor};

const TILES: &str = include_str!("../../../examples/first-bounce/levels/meadow.tiles.csv");

fn tiles() -> Arc<TileSet> { Arc::new(TileSet::parse(TILES).unwrap()) }

/// The example map: 8 by 5, ground all grass, things empty.
fn map() -> Map {
    Map::from_value(&json!({
        "strobe": 1, "name": "Hill", "size": [8, 5], "view": { "kind": "iso", "size": [64, 32], "up": 16 }, "tiles": "levels/meadow.tiles.csv",
        "heights": "00000000\n00011100\n00012100\n00011100\n00000000\n",
        "layers": { "ground": { "name": "Ground", "legend": { "g": "grass", "w": "water", "r": "road" }, "rows": "gggggggg\ngggggggg\ngggggggg\ngggggggg\ngggggggg\n" }, "things": { "name": "Things", "legend": { "t": "tree", "H": "house" }, "rows": "........\n........\n........\n........\n........\n" } },
    })).unwrap()
}

/// A 12 by 12 map with one empty layer, for lines and random changes.
fn map12() -> Map {
    Map::from_value(&json!({
        "strobe": 1, "name": "Grid", "size": [12, 12], "view": { "kind": "square", "size": [32, 32], "up": 8 }, "tiles": "levels/meadow.tiles.csv",
        "layers": { "ground": {} }
    })).unwrap()
}

fn editor() -> MapEditor { MapEditor::new(map(), tiles()) }

fn run(ed: &mut MapEditor, change: Value) -> Result<(), String> { ed.run(serde_json::from_value(change).unwrap()) }

/// 1. Each change, then undo: the map is as before. Then redo.
#[test]
fn each_change_undoes_and_redoes() {
    let changes = [
        json!({"do":"paint","layer":"ground","cells":[[3,2]],"tile":"water"}),
        json!({"do":"paint","layer":"ground","cells":[[3,2],[4,2]],"tile":null}),
        json!({"do":"line","layer":"ground","from":[0,0],"to":[3,0],"tile":"road"}),
        json!({"do":"box","layer":"ground","from":[0,0],"to":[2,2],"tile":"water","outline":false}),
        json!({"do":"box","layer":"ground","from":[0,0],"to":[2,2],"tile":"water","outline":true}),
        json!({"do":"fill","layer":"ground","at":[0,0],"tile":"water","everywhere":false}),
        json!({"do":"fill","layer":"ground","at":[0,0],"tile":"road","everywhere":true}),
        json!({"do":"height","cells":[[0,0]],"by":1}),
        json!({"do":"height","cells":[[4,2]],"to":5}),
        json!({"do":"level","from":[0,0],"to":[4,4]}),
        json!({"do":"clear","layer":"ground","from":[0,0],"to":[2,2]}),
        json!({"do":"resize","size":[12,8],"at":[2,0]}),
        json!({"do":"add_layer","name":"Roofs"}),
        json!({"do":"remove_layer","layer":"things"}),
        json!({"do":"rename_layer","layer":"ground","name":"Soil"}),
        json!({"do":"move_layer","layer":"things","to":0}),
        json!({"do":"layer_flags","layer":"ground","hidden":true,"locked":true}),
        json!({"do":"set_view","kind":"square","size":[32,32],"up":8}),
        json!({"do":"rename_tile","from":"grass","to":"meadow"}),
    ];
    for change in changes {
        let mut ed = editor();
        let before = ed.map().clone();
        run(&mut ed, change.clone()).unwrap_or_else(|e| panic!("{change}: {e}"));
        let after = ed.map().clone();
        assert_ne!(&before, &after, "{change}: nothing changed");
        assert!(ed.undo(), "{change}: undo failed");
        assert_eq!(&before, ed.map(), "{change}: undo did not put the map back");
        assert!(ed.redo(), "{change}: redo failed");
        assert_eq!(&after, ed.map(), "{change}: redo did not put the change back");
    }
}

/// 2. A wide tile over parts of two others removes both, and undo brings both back.
#[test]
fn a_wide_tile_over_two_others_and_undo() {
    let mut ed = editor();
    run(&mut ed, json!({"do":"paint","layer":"ground","cells":[[0,0]],"tile":"grass"})).unwrap();
    run(&mut ed, json!({"do":"paint","layer":"ground","cells":[[2,0]],"tile":"road"})).unwrap();
    assert_eq!(ed.map().get(0, 0, 0), Some("grass"));
    assert_eq!(ed.map().get(0, 2, 0), Some("road"));
    // The house stands at its first cell and covers 3 by 2, so it takes the grass and the road under it.
    run(&mut ed, json!({"do":"paint","layer":"ground","cells":[[0,0]],"tile":"house"})).unwrap();
    assert_eq!(ed.map().get(0, 0, 0), Some("house"));
    assert_eq!(ed.map().get(0, 2, 0), None, "the road under the house is gone");
    assert_eq!(ed.map().get(0, 1, 0), None, "the cell under the house is gone");
    assert!(ed.undo());
    assert_eq!(ed.map().get(0, 0, 0), Some("grass"), "undo brings the grass back");
    assert_eq!(ed.map().get(0, 2, 0), Some("road"), "undo brings the road back");
    assert!(ed.redo());
    assert_eq!(ed.map().get(0, 0, 0), Some("house"));
    assert_eq!(ed.map().get(0, 2, 0), None);
}

/// 3. Fill on 1024 by 1024 takes under 100 ms in a release build and does not use recursion.
#[test]
fn fill_on_a_large_map_is_quick_and_not_recursive() {
    if cfg!(debug_assertions) { return } // Only a release build is held to it.
    let rows = std::iter::repeat_n("g".repeat(1024), 1024).collect::<Vec<_>>().join("\n");
    let big = Map::from_value(&json!({
        "strobe": 1, "name": "Big", "size": [1024, 1024], "view": { "kind": "square", "size": [32, 32], "up": 8 }, "tiles": "levels/meadow.tiles.csv",
        "layers": { "ground": { "legend": { "g": "grass" }, "rows": rows } }
    })).unwrap();
    let mut ed = MapEditor::new(big, tiles());
    let start = Instant::now();
    run(&mut ed, json!({"do":"fill","layer":"ground","at":[0,0],"tile":"water","everywhere":false})).unwrap();
    let took = start.elapsed();
    assert!(took.as_millis() < 100, "fill took {took:?}, over 100 ms");
    // The whole map is water now, so the flood visited every cell without recursion.
    assert_eq!(ed.map().get(0, 1023, 1023), Some("water"));
    assert_eq!(ed.take_changed(), Some(Cells { from: [0, 0], to: [1023, 1023] }));
}

/// 4. A line between any two cells of a 12 by 12 map is joined by sides.
#[test]
fn a_line_between_any_two_cells_is_joined_by_sides() {
    let base = map12();
    let tiles = tiles();
    for from in (0..12).flat_map(|row| (0..12).map(move |col| [col, row])) {
        for to in (0..12).flat_map(|row| (0..12).map(move |col| [col, row])) {
            let mut ed = MapEditor::new(base.clone(), Arc::clone(&tiles));
            run(&mut ed, json!({"do":"line","layer":"ground","from":from,"to":to,"tile":"grass"})).unwrap();
            // The grass cells are the line. Walk them from the first cell; each must touch the last by its sides.
            let mut seen = [[false; 12]; 12];
            let mut queue = vec![from];
            let mut count = 0;
            seen[from[1] as usize][from[0] as usize] = true;
            while let Some([col, row]) = queue.pop() {
                count += 1;
                for (x, y) in [(col - 1, row), (col + 1, row), (col, row - 1), (col, row + 1)] {
                    if (0..12).contains(&x) && (0..12).contains(&y) && !seen[y as usize][x as usize] && ed.map().get(0, x, y) == Some("grass") {
                        seen[y as usize][x as usize] = true;
                        queue.push([x, y]);
                    }
                }
            }
            let painted: usize = (0..12).map(|row| (0..12).filter(|col| ed.map().get(0, *col, row) == Some("grass")).count()).sum();
            assert_eq!(count, painted, "line {from:?} to {to:?} has a cell the walk cannot reach");
            assert!(seen[to[1] as usize][to[0] as usize], "line {from:?} to {to:?} does not reach its end");
        }
    }
}

/// 5. 5,000 random changes on a small map: every one gives a map that `from_value` takes, and undoing all gives the first map.
#[test]
fn random_changes_stay_valid_and_undo() {
    let mut rng = Rng(0x5eed_c0ffee);
    let mut ed = MapEditor::new(map12(), tiles());
    let first = ed.map().clone();
    for _ in 0..5_000 {
        let change = random_change(&mut rng);
        let _ = run(&mut ed, change);
        assert!(Map::from_value(&ed.map().to_value()).is_ok(), "a random change left a map that cannot be read");
    }
    while ed.undo() {}
    assert_eq!(&first, ed.map(), "undoing every change does not give the first map");
}

/// 6. Without the feature, `cargo tree -p strobe-map` shows only `serde`, `serde_json` and `strobe-table`, and theirs.
#[test]
fn the_edit_feature_adds_no_dependencies() {
    let tree = |edit: bool| {
        let mut args = vec!["tree", "--offline", "-p", "strobe-map"];
        if edit { args.extend(["--features", "edit"]); }
        let out = Command::new(env!("CARGO")).args(&args).current_dir(env!("CARGO_MANIFEST_DIR")).output().unwrap();
        assert!(out.status.success(), "cargo tree failed: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let without = tree(false);
    assert_eq!(without, tree(true), "the edit feature brings a dependency with it");
    for want in ["serde", "serde_json", "strobe-table"] { assert!(without.contains(want), "the tree lacks {want}:\n{without}"); }
}

/// A stroke is one undo step: everything between `begin` and `end` goes back together.
#[test]
fn a_stroke_is_one_step() {
    let mut ed = editor();
    let before = ed.map().clone();
    ed.begin();
    run(&mut ed, json!({"do":"paint","layer":"ground","cells":[[0,0]],"tile":"water"})).unwrap();
    run(&mut ed, json!({"do":"paint","layer":"ground","cells":[[1,0]],"tile":"road"})).unwrap();
    run(&mut ed, json!({"do":"paint","layer":"ground","cells":[[2,0]],"tile":"tree"})).unwrap();
    ed.end();
    assert_eq!(ed.map().get(0, 0, 0), Some("water"));
    assert_eq!(ed.map().get(0, 1, 0), Some("road"));
    assert_eq!(ed.map().get(0, 2, 0), Some("tree"));
    // One undo takes the whole stroke back.
    assert!(ed.undo());
    assert_eq!(&before, ed.map());
    assert!(ed.redo());
    assert_eq!(ed.map().get(0, 1, 0), Some("road"));
}

/// In a stroke, a wide tile is put only where it does not touch the one before.
#[test]
fn wide_tiles_in_a_stroke_do_not_touch() {
    let mut ed = editor();
    ed.begin();
    run(&mut ed, json!({"do":"paint","layer":"ground","cells":[[0,0]],"tile":"house"})).unwrap();
    // The house covers 3 by 2, so [3, 0] would touch it; [4, 0] does not.
    let touching = run(&mut ed, json!({"do":"paint","layer":"ground","cells":[[3,0]],"tile":"house"}));
    assert!(touching.is_err(), "a house at [3, 0] touches the one at [0, 0]");
    run(&mut ed, json!({"do":"paint","layer":"ground","cells":[[4,0]],"tile":"house"})).unwrap();
    ed.end();
    assert_eq!(ed.map().get(0, 0, 0), Some("house"));
    assert_eq!(ed.map().get(0, 4, 0), Some("house"));
}

/// A wide tile that would stick out of the map is refused, in the words of the plan.
#[test]
fn a_wide_tile_that_does_not_fit_is_refused() {
    let mut ed = editor();
    // The map is 8 by 5; a house is 3 by 2, so at [6, 4] it would stick out.
    let err = run(&mut ed, json!({"do":"paint","layer":"ground","cells":[[6,4]],"tile":"house"})).unwrap_err();
    assert_eq!(err, "The house is 3 by 2 and does not fit here.");
}

/// Locked and hidden layers refuse, in the words of scenes.
#[test]
fn locked_and_hidden_layers_refuse() {
    let mut ed = editor();
    run(&mut ed, json!({"do":"layer_flags","layer":"ground","locked":true})).unwrap();
    assert_eq!(run(&mut ed, json!({"do":"paint","layer":"ground","cells":[[0,0]],"tile":"water"})).unwrap_err(), "\"Ground\" is locked. Unlock it to draw on it.");
    run(&mut ed, json!({"do":"layer_flags","layer":"ground","locked":false,"hidden":true})).unwrap();
    assert_eq!(run(&mut ed, json!({"do":"paint","layer":"ground","cells":[[0,0]],"tile":"water"})).unwrap_err(), "\"Ground\" is hidden. Show it to draw on it.");
    // An unknown layer is named.
    assert_eq!(run(&mut ed, json!({"do":"paint","layer":"nowhere","cells":[[0,0]],"tile":"water"})).unwrap_err(), "There is no layer \"nowhere\".");
}

/// A cell change outside the map is ignored, not an error.
#[test]
fn cells_outside_the_map_are_ignored() {
    let mut ed = editor();
    // Some cells are outside; the ones inside are still painted.
    run(&mut ed, json!({"do":"paint","layer":"ground","cells":[[0,0],[100,100]],"tile":"water"})).unwrap();
    assert_eq!(ed.map().get(0, 0, 0), Some("water"));
    // A change whose every cell is outside does nothing and says so.
    assert!(run(&mut ed, json!({"do":"paint","layer":"ground","cells":[[100,100]],"tile":"water"})).is_err());
}

/// `take_changed` gives the box of cells changed since it was last asked, and takes it away.
#[test]
fn take_changed_gives_the_box_and_takes_it_away() {
    let mut ed = editor();
    assert_eq!(ed.take_changed(), None, "nothing has changed yet");
    run(&mut ed, json!({"do":"paint","layer":"ground","cells":[[3,2],[4,2]],"tile":"water"})).unwrap();
    assert_eq!(ed.take_changed(), Some(Cells { from: [3, 2], to: [4, 2] }));
    assert_eq!(ed.take_changed(), None, "it was taken away");
    // Two changes widen the box.
    run(&mut ed, json!({"do":"paint","layer":"ground","cells":[[0,0]],"tile":"road"})).unwrap();
    run(&mut ed, json!({"do":"paint","layer":"ground","cells":[[7,4]],"tile":"tree"})).unwrap();
    assert_eq!(ed.take_changed(), Some(Cells { from: [0, 0], to: [7, 4] }));
}

/// A small deterministic pseudo-random number, so the test is the same every time.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn below(&mut self, n: u64) -> u64 { self.next() % n }
}

fn cell(rng: &mut Rng) -> [i32; 2] { [rng.below(14) as i32 - 1, rng.below(14) as i32 - 1] }
fn cells(rng: &mut Rng) -> Vec<[i32; 2]> { (0..rng.below(3) + 1).map(|_| cell(rng)).collect() }
fn layer(rng: &mut Rng) -> &'static str { ["ground", "things", "layer-9", "nowhere"][rng.below(4) as usize] }
fn tile(rng: &mut Rng) -> Option<&'static str> { [Some("grass"), Some("water"), Some("road"), Some("tree"), Some("house"), Some("rock"), None][rng.below(7) as usize] }

fn random_change(rng: &mut Rng) -> Value {
    match rng.below(15) {
        0 => json!({"do":"paint","layer":layer(rng),"cells":cells(rng),"tile":tile(rng)}),
        1 => json!({"do":"line","layer":layer(rng),"from":cell(rng),"to":cell(rng),"tile":tile(rng)}),
        2 => json!({"do":"box","layer":layer(rng),"from":cell(rng),"to":cell(rng),"tile":tile(rng),"outline":rng.below(2)==0}),
        3 => json!({"do":"fill","layer":layer(rng),"at":cell(rng),"tile":tile(rng),"everywhere":rng.below(4)==0}),
        4 => json!({"do":"height","cells":cells(rng),"by":rng.below(7) as i32 - 3}),
        5 => json!({"do":"height","cells":cells(rng),"to":rng.below(36)}),
        6 => json!({"do":"level","from":cell(rng),"to":cell(rng)}),
        7 => json!({"do":"clear","layer":layer(rng),"from":cell(rng),"to":cell(rng)}),
        8 => json!({"do":"resize","size":[rng.below(12)+4,rng.below(12)+4],"at":[rng.below(5) as i32,rng.below(5) as i32]}),
        9 => json!({"do":"add_layer","name":format!("Layer{}", rng.below(100))}),
        10 => json!({"do":"remove_layer","layer":layer(rng)}),
        11 => json!({"do":"rename_layer","layer":layer(rng),"name":format!("Layer{}", rng.below(100))}),
        12 => json!({"do":"move_layer","layer":layer(rng),"to":rng.below(4)}),
        13 => json!({"do":"layer_flags","layer":layer(rng),"hidden":rng.below(2)==0,"locked":rng.below(2)==0}),
        _ => {
            let from = ["grass", "water", "road", "tree", "house", "rock"][rng.below(6) as usize];
            let to = ["grass", "water", "road", "meadow", "stone"][rng.below(5) as usize];
            json!({"do":"rename_tile","from":from,"to":to})
        }
    }
}