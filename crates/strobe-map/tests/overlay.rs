//! What is shown over a map.
use serde_json::{Value, json};
use strobe_map::{Map, Overlay, Seen, TileSet, overlay, value, words};

fn map(size: [u32; 2], layers: &[(&[(&str, &str)], &str)]) -> Map {
    let layers: serde_json::Map<String, Value> = layers.iter().enumerate().map(|(i, (legend, rows))| (format!("l{i}"), json!({ "legend": legend.iter().map(|(c, n)| (c.to_string(), Value::from(*n))).collect::<serde_json::Map<_, _>>(), "rows": rows }))).collect();
    Map::from_value(&json!({ "strobe": 1, "name": "A", "size": size, "view": { "kind": "square", "size": [8, 8] }, "tiles": "a.tiles.csv", "layers": layers })).unwrap()
}
fn column(map: &Map, tiles: &TileSet, name: &str) -> Vec<([i32; 2], Seen)> { overlay(map, tiles, &Overlay::Column(name.into())) }
fn share(n: f32, says: &str) -> Seen { Seen::Share(n, says.into()) }

#[test]
fn the_top_tile_with_something_in_the_column_counts() {
    let tiles = TileSet::parse("tile,covers,walk,cost,slope\ngrass,,yes,1,\nwater,,no,,\nroad,,,0.5,\nhouse,2x2,no,,\nmat,,,,\n").unwrap();
    assert_eq!(tiles.own().collect::<Vec<_>>(), ["walk", "cost"]);
    let m = map([4, 3], &[(&[("g", "grass"), ("w", "water")], "ggww\ngggg\ng.gg\n"), (&[("r", "road"), ("H", "house"), ("m", "mat"), ("x", "gone")], "r.rm\n..H.\nx...\n")]);
    // A road and a mat say nothing about walking, so what is under them does. The house is on four cells, and its last row is off nothing.
    assert_eq!(column(&m, &tiles, "walk"), [[2, 0], [3, 0], [2, 1], [3, 1], [2, 2], [3, 2]].map(|c| (c, Seen::No)));
    // Grass is 1, the road 0.5, and nothing on water, on the empty cell and under what has no cost.
    let cost = column(&m, &tiles, "cost");
    assert_eq!(cost.len(), 10);
    assert_eq!(cost[..3], [([0, 0], share(0.0, "0.5")), ([1, 0], share(1.0, "1")), ([2, 0], share(0.0, "0.5"))]);
    assert!(!cost.iter().any(|c| c.0 == [1, 2] || c.0 == [3, 0]));
    assert_eq!(column(&m, &tiles, "nobody"), []);
    assert_eq!((value(&m, &tiles, [3, 2], "walk"), value(&m, &tiles, [0, 0], "walk"), value(&m, &tiles, [1, 2], "walk"), value(&m, &tiles, [4, 0], "walk"), value(&m, &tiles, [-1, 0], "walk")), (Some(&json!(false)), Some(&json!(true)), None, None, None));
    // One cell by itself says the same as all of them.
    for name in ["walk", "cost"] { for (c, seen) in column(&m, &tiles, name) { match (value(&m, &tiles, c, name).unwrap(), seen) { (Value::Bool(b), Seen::No) => assert!(!b), (Value::Number(n), Seen::Share(_, s)) => assert_eq!(n.to_string(), s), other => panic!("{other:?}") } } }
}

#[test]
fn numbers_that_are_all_equal_are_seen() {
    let tiles = TileSet::parse("tile,cost\na,3\n").unwrap();
    assert_eq!(column(&map([2, 1], &[(&[("a", "a")], "a.")]), &tiles, "cost"), [([0, 0], share(1.0, "3"))]);
    let flat = overlay(&map([2, 1], &[]), &tiles, &Overlay::Heights);
    assert_eq!(flat, [([0, 0], share(1.0, "0")), ([1, 0], share(1.0, "0"))]);
    let far = TileSet::parse("tile,cost\na,-1.7e308\nb,1.7e308\n").unwrap();
    assert!(column(&map([2, 1], &[(&[("a", "a"), ("b", "b")], "ab")]), &far, "cost").iter().zip([0.0, 1.0]).all(|((_, s), n)| matches!(s, Seen::Share(k, _) if *k == n)));
}

#[test]
fn ten_words_share_eight_places() {
    let names = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j"];
    let csv: String = "tile,kind\nz,unused\n".to_owned() + &names.map(|n| format!("{n},word-{n}\n")).concat();
    let tiles = TileSet::parse(&csv).unwrap();
    let legend = names.map(|n| (n, n));
    let m = map([10, 1], &[(&legend, "jihgfedcba")]);
    assert_eq!(words(&m, &tiles, "kind"), names.map(|n| format!("word-{n}")));
    assert_eq!(column(&m, &tiles, "kind").into_iter().map(|c| c.1).collect::<Vec<_>>(), [7, 7, 7, 6, 5, 4, 3, 2, 1, 0].map(Seen::Word));
}

#[test]
fn from_a_cell_and_heights() {
    let tiles = TileSet::parse("tile,walk\ng,yes\nw,no\n").unwrap();
    let legend: &[(&str, &str)] = &[("g", "g"), ("w", "w")];
    let m = map([4, 2], &[(legend, "ggwg\ngwwg\n")]);
    let cells = |from| overlay(&m, &tiles, &Overlay::From(from)).into_iter().map(|c| c.0).collect::<Vec<_>>();
    assert_eq!((cells([0, 0]), cells([3, 0]), cells([9, 9])), (vec![[1, 0], [0, 1]], vec![[3, 1]], vec![]));
    let mut value = m.to_value();
    value["heights"] = "0120\n".into();
    let heights = overlay(&Map::from_value(&value).unwrap(), &tiles, &Overlay::Heights);
    assert_eq!((heights.len(), &heights[1].1, &heights[2].1), (8, &share(0.5, "1"), &share(1.0, "2")));
}
