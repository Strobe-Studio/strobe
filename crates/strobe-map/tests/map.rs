//! Maps and tile sets: what is refused, and where tiles are on the screen.
use serde_json::{Value, json};
use strobe_map::{Data, Look, Map, Side, TileSet, View, ground, tile_at};

const TILES: &str = include_str!("../../../examples/first-bounce/levels/meadow.tiles.csv");

fn hill() -> Value {
    json!({
        "strobe": 1, "name": "Hill", "size": [8, 5], "view": { "kind": "iso", "size": [64, 32], "up": 16 }, "tiles": "levels/meadow.tiles.csv",
        "heights": "00000000\n00011100\n00012100\n00011100\n00000000\n",
        "layers": { "ground": { "name": "Ground", "legend": { "g": "grass", "n": "ramp-north" }, "rows": "ggggnggg\ngggggggg\ngggggggg\ngg\n" }, "things": { "hidden": true, "legend": { "t": "tree" }, "rows": "t.......\n" } },
        "objects": { "start": { "clip": "library/Hero.clip.yaml", "at": [1, 2], "set": { "a": 5, "b": null } }, "trap": { "kind": "danger", "at": [4.5, 1.1], "high": 2.5, "covers": [2, 1], "data": { "damage": 10, "on": true, "stops": "@start", "says": "@@home" } } },
        "data": { "wind": 0.5 }
    })
}

#[test]
fn a_map_goes_through_its_value_and_json() {
    let map = Map::from_value(&hill()).unwrap();
    assert_eq!((map.get(0, 0, 0), map.get(0, 4, 0), map.get(0, 7, 3), map.get(1, 0, 0), map.get(1, 1, 0), map.get(2, 0, 0)), (Some("grass"), Some("ramp-north"), None, Some("tree"), None, None));
    for (c, r) in [(-1, 0), (8, 0), (0, 5), (0, -1), (i32::MIN, i32::MAX)] { assert_eq!((map.get(0, c, r), map.height(c, r)), (None, 0)); }
    assert_eq!((map.height(4, 2), map.height(3, 1), map.height(0, 0)), (2, 1, 0));
    assert_eq!(map.layers.iter().map(|l| (l.called(), l.hidden)).collect::<Vec<_>>(), [("Ground", false), ("things", true)]);
    assert_eq!(map.objects[1].data, [("damage".into(), Data::Number(10.0)), ("on".into(), Data::Yes(true)), ("stops".into(), Data::Link("start".into())), ("says".into(), Data::Text("@home".into()))]);
    // The short row is written in full, all else as it was.
    let mut want = hill();
    want["layers"]["ground"]["rows"] = "ggggnggg\ngggggggg\ngggggggg\ngg......\n".into();
    assert_eq!(map.to_value().to_string(), want.to_string());
    assert_eq!(Map::parse(&map.to_value().to_string()).as_ref(), Ok(&map));
}

#[test]
fn every_rule_has_a_sentence() {
    let long = "g".repeat(9);
    let cases: Vec<(&str, Value, &[&str], &str)> = vec![
        ("/layers/ground/rows", format!("gg\ngg\n\n{long}\n").into(), &["layers", "ground", "rows", "3"], "Ground, row 3 has 9 tiles, but the map is 8 wide."),
        ("/layers/ground/rows", "g\n".repeat(6).into(), &["layers", "ground", "rows", "5"], "Ground has 6 rows, but the map is 5 high."),
        ("/layers/ground/rows", "gg\ngxg\n".into(), &["layers", "ground", "rows", "1"], "Ground, row 1, column 1: x is not in the legend."),
        ("/layers/things/rows", 5.into(), &["layers", "things", "rows"], "rows has to be text"),
        ("/heights", "0000000000\n".into(), &["heights", "0"], "Heights, row 0 has 10 characters, but the map is 8 wide."),
        ("/heights", "0A".into(), &["heights", "0"], "Heights, row 0, column 1: 'A' is no height."),
        ("/layers/ground/legend", json!({ "gg": "grass" }), &["layers", "ground", "legend", "gg"], "Ground, legend: \"gg\" is not one character."),
        ("/layers/ground/legend", json!({ ".": "grass" }), &["layers", "ground", "legend", "."], "Ground, legend: \".\" cannot stand for a tile."),
        ("/layers/ground/legend", json!({ "\\": "grass" }), &["layers", "ground", "legend", "\\"], "cannot stand for a tile"),
        ("/layers/ground/legend", json!({ "g": "green grass" }), &["layers", "ground", "legend", "g"], "Ground, legend: g has to be the name of a tile"),
        ("/layers/ground/legend", json!({ "g": 1 }), &["layers", "ground", "legend", "g"], "the name of a tile"),
        ("/layers/ground/color", "red".into(), &["layers", "ground", "color"], "Ground has no field \"color\". It has name, hidden, locked, legend, rows."),
        ("/layers/ground/hidden", "yes".into(), &["layers", "ground", "hidden"], "Ground: hidden has to be true or false."),
        ("/layers/a b", json!({}), &["layers", "a b"], "The id of a layer has only"),
        ("/layers/things", Value::Null, &["layers", "things"], "things has to be a section"),
        ("/layers", json!([1]), &["layers"], "a section"),
        ("/layers", (0..33).map(|n| (n.to_string(), json!({}))).collect::<serde_json::Map<_, _>>().into(), &["layers"], "The map has 33 layers. It can have 32."),
        ("/size", json!([0, 5]), &["size"], "The map: size has to be columns and rows, such as [8, 5], each from 1 to 1024."),
        ("/size", json!([8, 1025]), &["size"], "from 1 to 1024"),
        ("/size", json!([8.5, 5]), &["size"], "from 1 to 1024"),
        ("/size", json!([8]), &["size"], "from 1 to 1024"),
        ("/view/kind", "round".into(), &["view", "kind"], "The view: kind has to be square or iso."),
        ("/view/size", json!([64, 0]), &["view", "size"], "The view: size has to be"),
        ("/view/up", (-1).into(), &["view", "up"], "The view: up has to be"),
        ("/view/zoom", 1.into(), &["view", "zoom"], "The view has no field \"zoom\""),
        ("/tiles", "levels/meadow.csv".into(), &["tiles"], "ends in .tiles.csv"),
        ("/tiles", "../meadow.tiles.csv".into(), &["tiles"], "from the project's folder"),
        ("/strobe", 2.into(), &["strobe"], "newer Strobe"),
        ("/strobe", "1".into(), &["strobe"], "strobe has to be 1"),
        ("/name", 5.into(), &["name"], "The map: name has to be text."),
        ("/tile", 5.into(), &["tile"], "The map has no field \"tile\""),
        ("/objects/a.b", json!({ "at": [1, 1] }), &["objects", "a.b"], "The id of an object has only"),
        ("/objects/trap/at", json!([1]), &["objects", "trap", "at"], "trap: at has to be a column and a row"),
        ("/objects/trap/at", json!([1, 1e300]), &["objects", "trap", "at"], "a column and a row"),
        ("/objects/trap", json!({ "kind": "a" }), &["objects", "trap"], "trap: at is missing."),
        ("/objects/trap/high", (-1).into(), &["objects", "trap", "high"], "trap: high has to be"),
        ("/objects/trap/covers", json!([0, 1]), &["objects", "trap", "covers"], "trap: covers has to be"),
        ("/objects/trap/set", json!({ "a": 1 }), &["objects", "trap", "set"], "without a clip"),
        ("/objects/start/clip", "library/Hero.png".into(), &["objects", "start", "clip"], "start: clip has to be a file that ends in .clip.yaml"),
        ("/objects/start/size", 5.into(), &["objects", "start", "size"], "start has no field \"size\""),
        ("/objects/trap/data/more", json!([1]), &["objects", "trap", "data", "more"], "trap: more in data has to be text, a number, or true or false."),
        ("/objects/trap/data/more", "@".into(), &["objects", "trap", "data", "more"], "For text that begins with @, write @@."),
        ("/data", json!(5), &["data"], "The map: data has to be names with values."),
    ];
    for (place, new, at, says) in cases {
        let mut v = hill();
        let (around, name) = place.rsplit_once('/').unwrap();
        v.pointer_mut(around).unwrap()[name] = new;
        let bad = Map::from_value(&v).expect_err(place);
        assert_eq!(bad.at, at, "{place}: {}", bad.says);
        assert!(bad.says.contains(says), "{place}: {}", bad.says);
        assert_eq!(Map::parse(&v.to_string()).unwrap_err(), bad.says);
    }
    for name in ["strobe", "name", "size", "view", "tiles"] {
        let mut v = hill();
        v.as_object_mut().unwrap().remove(name);
        assert_eq!(Map::from_value(&v).unwrap_err().says, format!("The map: {name} is missing."));
    }
    // Four layers of the largest map are too much, three are not.
    let large = |n: usize| { let mut v = hill(); v["size"] = json!([1024, 1024]); v["layers"] = (0..n).map(|n| (n.to_string(), json!({}))).collect::<serde_json::Map<_, _>>().into(); Map::from_value(&v) };
    assert!(large(3).is_ok() && large(4).unwrap_err().says.contains("more than 4000000 cells"));
}

#[test]
fn a_tile_set_is_read() {
    let t = TileSet::parse(TILES).unwrap();
    assert_eq!(t.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(), ["grass", "water", "road", "ramp-north", "tree", "house", "rock"]);
    assert_eq!(t.columns().collect::<Vec<_>>(), ["tile", "letter", "show", "covers", "high", "slope", "set", "walk", "cost"]);
    let house = t.get("house").unwrap();
    assert_eq!((house.letter, house.covers, house.high, house.slope), (Some('H'), [3, 2], 4.0, None));
    assert_eq!((house.value("walk"), house.value("cost"), house.value("no")), (Some(&json!(false)), None, None));
    assert_eq!((t.get("road").unwrap().value("cost"), t.get("ramp-north").unwrap().slope, t.get("water").unwrap().set["tone"].clone()), (Some(&json!(0.5)), Some(Side::North), json!("#4aa8d8")));
    let one = |head: &str, row: &str| TileSet::parse(&format!("tile,{head}\na,{row}\n")).map(|t| t.get("a").unwrap().clone());
    assert_eq!(Value::Object(one("set,dx", "look=water; n = 5;on=yes;label=\"\"5\"\",-2.5").unwrap().set), json!({ "look": "water", "n": 5, "on": true, "label": "\"5\"" }));
    assert_eq!(one("set", "\"label=\"\"5\"\"\"").unwrap().set["label"], "5");
    assert_eq!((one("no", "007").unwrap().value("no").cloned(), one("no", "TRUE").unwrap().value("no").cloned()), (Some(json!("007")), Some(json!(true))));
    for (head, row, says) in [("covers", "3", "Row 2, a: covers is \"3\". Write columns by rows"), ("covers", "17x1", "at most 16x16"), ("covers", "0x1", "covers"), ("high", "tall", "high is \"tall\""), ("high", "-1", "from 0"), ("slope", "up", "north, east, south or west"), ("letter", "gg", "one character"), ("letter", ".", "no dot"), ("show", "a.jpg", "a clip, a .png or an .svg"), ("show", "../a.png", "from the project's folder"), ("set", "look", "set has \"look\""), ("set", "a=1;a=2", "a twice"), ("dx", "NaN", "dx is")] {
        let e = one(head, row).expect_err(row);
        assert!(e.contains(says), "{e}");
    }
    for (text, says) in [("name\na\n", "no column \"tile\""), ("", "no column \"tile\""), ("tile,high\n,3\n", "Row 2: the tile has no name."), ("tile\na b\n", "letters, digits and dashes"), ("tile\na\na\n", "Row 3, a: tile 1 has this name too"), ("tile,letter\na,x\nb,x\n", "its letter x is that of a too"), (&",".repeat(200_001), "more than 200000 cells")] {
        let e = TileSet::parse(text).expect_err(says);
        assert!(e.contains(says), "{e}");
    }
}

const VIEWS: [View; 2] = [View { kind: Look::Square, size: [32.0, 24.0], up: 12.0 }, View { kind: Look::Iso, size: [64.0, 32.0], up: 16.0 }];

#[test]
fn places_go_to_the_screen_and_back() {
    let iso = VIEWS[1];
    assert_eq!([(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)].map(|(c, r)| iso.to_screen(c, r, 0.0)), [[0.0, 16.0], [32.0, 32.0], [-32.0, 32.0]]);
    assert_eq!(iso.corners(0, 0, 0.0), [[0.0, 0.0], [32.0, 16.0], [0.0, 32.0], [-32.0, 16.0]]);
    assert_eq!(VIEWS[0].to_screen(2.0, 1.0, 1.0), [80.0, 24.0]);
    assert_eq!(VIEWS[0].corners(1, 0, 0.0), [[32.0, 0.0], [64.0, 0.0], [64.0, 24.0], [32.0, 24.0]]);
    let mut chance = Chance(7);
    for view in VIEWS {
        for _ in 0..1000 {
            let place = [chance.upto(1024.0), chance.upto(1024.0)];
            let back = view.to_ground(view.to_screen(place[0], place[1], 0.0));
            assert!((0..2).all(|i| (back[i] - place[i]).abs() < 0.001), "{place:?} {back:?}");
        }
    }
}

/// Always the same chance.
struct Chance(u64);
impl Chance {
    fn next(&mut self) -> u64 { self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15); let z = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xbf58476d1ce4e5b9); let z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb); z ^ (z >> 31) }
    fn upto(&mut self, most: f32) -> f32 { (self.next() % 1_000_003) as f32 / 1_000_003.0 * most }
}

fn within(p: [f32; 2], shape: &[[f32; 2]]) -> bool {
    let sides: Vec<f64> = (0..shape.len()).map(|i| { let (a, b) = (shape[i], shape[(i + 1) % shape.len()]); let [ax, ay, bx, by, x, y] = [a[0], a[1], b[0], b[1], p[0], p[1]].map(f64::from); (bx - ax) * (y - ay) - (by - ay) * (x - ax) }).collect();
    // A shape without a surface holds nothing.
    sides.iter().any(|s| *s != 0.0) && (sides.iter().all(|s| *s >= 0.0) || sides.iter().all(|s| *s <= 0.0))
}

/// Every tile front to back: its top as two triangles, and its two sides towards the viewer down to the ground.
fn slowly(map: &Map, tiles: &TileSet, p: [f32; 2]) -> Option<(i32, i32)> {
    let [cols, rows] = map.size.map(|n| n as i32);
    let mut all: Vec<(i32, i32)> = (0..rows).flat_map(|r| (0..cols).map(move |c| (c, r))).collect();
    all.sort_by_key(|(c, r)| -if map.view.kind == Look::Iso { c + r } else { *r });
    all.into_iter().find(|&(c, r)| {
        let high = map.height(c, r) as f32;
        let mut tops = [high; 4];
        for i in match map.get(0, c, r).and_then(|n| tiles.get(n)?.slope) { None => &[][..], Some(Side::North) => &[0, 1], Some(Side::East) => &[1, 2], Some(Side::South) => &[2, 3], Some(Side::West) => &[3, 0] } { tops[*i] += 1.0; }
        let foot = map.view.corners(c, r, 0.0);
        let top: Vec<[f32; 2]> = (0..4).map(|i| [foot[i][0], foot[i][1] - tops[i] * map.view.up]).collect();
        [vec![top[0], top[1], top[2]], vec![top[0], top[2], top[3]], vec![top[1], top[2], foot[2], foot[1]], vec![top[3], top[2], foot[2], foot[3]]].iter().any(|s| within(p, s))
    })
}

#[test]
fn the_tile_in_front_is_found() {
    let tiles = TileSet::parse("tile,slope\nflat,\nnorth,north\neast,east\nsouth,south\nwest,west\n").unwrap();
    let mut chance = Chance(910);
    let (mut met, mut missed) = (0, 0);
    for n in 0..50 {
        let [cols, rows] = [1 + chance.next() % 12, 1 + chance.next() % 12];
        let mut text = |of: &str| -> String { (0..rows).map(|_| (0..cols).map(|_| of.as_bytes()[chance.next() as usize % of.len()] as char).collect::<String>() + "\n").collect() };
        let (heights, cells) = (text("00001122359"), text("ffffff.nesw"));
        // Also flat ones, and steps higher than a tile is long.
        let up = [0.0, 5.0, 16.0, 40.0][n / 2 % 4];
        let (kind, size) = (["square", "iso"][n % 2], [[64, 32], [20, 30]][n / 8 % 2]);
        let view = json!({ "kind": kind, "size": size, "up": up });
        let map = Map::from_value(&json!({ "strobe": 1, "name": "a", "size": [cols, rows], "view": view, "tiles": "levels/a.tiles.csv", "heights": heights,
            "layers": { "a": { "legend": { "f": "flat", "n": "north", "e": "east", "s": "south", "w": "west" }, "rows": cells } } })).unwrap();
        let ends: Vec<[f32; 2]> = [(0, 0), (cols, 0), (0, rows), (cols, rows)].map(|(c, r)| map.view.to_screen(c as f32 - 0.5, r as f32 - 0.5, 0.0)).to_vec();
        let end = |i: usize, most: bool| ends.iter().map(|e| e[i]).reduce(if most { f32::max } else { f32::min }).unwrap();
        for _ in 0..500 {
            let p = [end(0, false) - 5.0 + chance.upto(end(0, true) - end(0, false) + 10.0), end(1, false) - 100.0 + chance.upto(end(1, true) - end(1, false) + 110.0)];
            let want = slowly(&map, &tiles, p);
            assert_eq!(tile_at(&map, &tiles, p), want, "{p:?} on {}", map.to_value());
            if want.is_some() { met += 1 } else { missed += 1 }
        }
        for p in [[f32::NAN, 0.0], [f32::INFINITY, 0.0], [f32::MAX, f32::MIN], [0.0, 1e30]] { assert_eq!(tile_at(&map, &tiles, p), None); }
    }
    assert!(met > 5000 && missed > 1000, "{met} {missed}");
}

#[test]
fn slopes_rise_by_one_step() {
    let tiles = TileSet::parse(TILES).unwrap();
    let mut v = hill();
    v["heights"] = "00003\n".into();
    let map = Map::from_value(&v).unwrap();
    // The ramp is at 4, 0, and its north side is the higher one.
    assert_eq!([(4.0, 0.0), (4.4, -0.5), (4.0, 0.25), (3.0, 0.3), (-1.0, 0.0), (8.0, 0.0), (f32::NAN, 0.0)].map(|(c, r)| ground(&map, &tiles, c, r)), [3.5, 4.0, 3.25, 0.0, 0.0, 0.0, 0.0]);
}
