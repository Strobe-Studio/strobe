//! Ways over a map, against `reach`, which has a slow search of its own to be held against.
use serde_json::{Value, json};
use std::collections::HashSet;
use std::time::Instant;
use strobe_map::{How, Map, Step, TileSet, path, path_by, reach, usual};

type Cell = [i32; 2];
const TILES: &str = "tile,covers,slope,walk,cost\nroad,,,yes,0.5\ngrass,,,,\nmud,,,yes,2\nwater,,,no,\nnorth,,north,yes,\neast,,east,yes,\nhouse,3x2,,no,\ncarpet,2x3,,yes,0.5\n";

fn map(heights: &str, layers: &[&str]) -> Map {
    let rows: Vec<&str> = layers[0].lines().collect();
    let legend = json!({ "r": "road", "g": "grass", "m": "mud", "w": "water", "n": "north", "e": "east", "H": "house", "c": "carpet" });
    let layers: serde_json::Map<String, Value> = layers.iter().enumerate().map(|(i, rows)| (format!("l{i}"), json!({ "legend": legend, "rows": rows }))).collect();
    Map::from_value(&json!({ "strobe": 1, "name": "a", "size": [rows[0].len(), rows.len()], "view": { "kind": "square", "size": [32, 32] }, "tiles": "levels/a.tiles.csv", "heights": heights, "layers": layers })).unwrap()
}
fn tiles() -> TileSet { TileSet::parse(TILES).unwrap() }

struct Chance(u32);
impl Chance { fn upto(&mut self, n: usize) -> usize { self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); (self.0 >> 8) as usize % n } }

/// What a way costs. Every step has to be possible.
fn cost(map: &Map, tiles: &TileSet, from: Cell, way: &[Cell], corners: bool, rule: &dyn Fn(&Step) -> Option<f32>) -> f32 {
    let mut at = from;
    way.iter().map(|to| {
        let step = Step::new(map, tiles, at, *to).unwrap();
        let [x, y] = [0, 1].map(|i| to[i] - at[i]);
        if x != 0 && y != 0 { assert!(corners && [[at[0] + x, at[1]], [at[0], at[1] + y]].iter().any(|c| rule(&Step::new(map, tiles, at, *c).unwrap()).is_some())); }
        at = *to;
        rule(&step).unwrap()
    }).sum()
}

#[test]
fn a_way_costs_what_reach_says() {
    let (tiles, mut chance) = (tiles(), Chance(572));
    let (mut found, mut none, mut longest) = (0, 0, 0);
    for n in 0..500 {
        let (cols, rows) = (1 + chance.upto(14), 1 + chance.upto(14));
        let mut text = |of: &str| -> String { (0..rows).map(|_| (0..cols).map(|_| of.as_bytes()[chance.upto(of.len())] as char).collect::<String>() + "\n").collect() };
        let map = map(&text("0000000001123"), &[&text("rrrggggmmwne."), &text("....................wrHc")]);
        let mut cell = || [chance.upto(cols) as i32, chance.upto(rows) as i32];
        let (from, to, blocked) = (cell(), cell(), HashSet::from([cell(), cell(), cell()]));
        let corners = n % 2 == 1;
        let blocks = |s: &Step| if blocked.contains(&s.to) { None } else { usual(s) };
        // Costs that have nothing to do with the tiles, other ones for each way over an edge.
        let own = |s: &Step| if (s.to[0] * 5 + s.to[1] * 3) % 7 == 0 { None } else { Some(((s.to[0] * 3 + s.from[1]) % 4) as f32 / 4.0 + 0.25) };
        let told = format!("{from:?} to {to:?}, corners {corners}: {}", map.to_value());
        let how = How { corners, ..How::default() };
        let mut check = |way: Option<Vec<Cell>>, rule: &dyn Fn(&Step) -> Option<f32>| {
            let r = reach(&map, &tiles, from, f32::INFINITY, corners, &mut |s| rule(s));
            assert_eq!(way.as_ref().map(|w| cost(&map, &tiles, from, w, corners, rule)), r.cost(to), "{told}");
            match way { Some(w) => { assert_eq!(w.last().copied().unwrap_or(from), to); found += 1; longest = longest.max(w.len()); } None => none += 1 }
        };
        check(path(&map, &tiles, from, to, &how), &usual);
        check(path(&map, &tiles, from, to, &How { avoid: blocked.clone(), ..how.clone() }), &blocks);
        for rule in [&blocks as &dyn Fn(&Step) -> Option<f32>, &own] {
            let mut asked = HashSet::new();
            check(path_by(&map, &tiles, from, to, &how, &mut |s| { assert!(asked.insert((s.from, s.to))); rule(s) }), rule);
        }
        // Without a way it goes to one of the nearest that can be reached, and with one it is the same way.
        let near = path(&map, &tiles, from, to, &How { near: true, ..how.clone() }).unwrap();
        match path(&map, &tiles, from, to, &how) {
            Some(way) => assert_eq!(near, way),
            None => {
                let r = reach(&map, &tiles, from, f32::INFINITY, corners, &mut usual);
                let far = |c: Cell| (0..2).map(|i| (c[i] - to[i]).pow(2)).sum::<i32>();
                let end = near.last().copied().unwrap_or(from);
                assert_eq!(far(end), r.cells().into_iter().chain([from]).map(far).min().unwrap(), "{told}");
                assert_eq!(Some(cost(&map, &tiles, from, &near, corners, &usual)), r.cost(end), "{told}");
            }
        }
    }
    assert!(found > 500 && none > 300 && longest > 15, "{found} {none} {longest}");
}

#[test]
fn no_way_and_there_already() {
    let (tiles, how) = (tiles(), How::default());
    let near = How { near: true, ..How::default() };
    let river = map("", &["ggwgg\nggwgg\nggwgg\n"]);
    let go = |from, to, how: &How| path(&river, &tiles, from, to, how);
    assert_eq!(go([0, 1], [4, 1], &how), None);
    assert_eq!(go([0, 1], [4, 1], &near), Some(vec![[1, 1]]));
    // Into the water one does not get, but to its side, and one that is there already stays.
    assert_eq!((go([0, 1], [2, 1], &how), go([0, 1], [2, 1], &near), go([1, 1], [2, 1], &near)), (None, Some(vec![[1, 1]]), Some(vec![])));
    assert_eq!((go([1, 1], [1, 1], &how), go([2, 1], [2, 1], &how), go([2, 1], [3, 1], &how)), (Some(vec![]), Some(vec![]), Some(vec![[3, 1]])));
    // A goal outside is not reached, and nothing leads from there.
    for out in [[-1, 1], [5, 1], [1, 3], [i32::MIN, i32::MAX]] { assert_eq!((go([1, 1], out, &how), go(out, [1, 1], &how), go(out, [1, 1], &near)), (None, None, None)); }
    assert_eq!(go([3, 1], [9, 1], &near), Some(vec![[4, 1]]));
    assert!(go([0, 0], [i32::MAX, i32::MAX], &near).is_some_and(|w| w.last() == Some(&[1, 2])));
    // Equal ways: always the same one.
    let open = map("", &["gggg\ngggg\ngggg\n"]);
    let ways: Vec<_> = (0..5).map(|_| path(&open, &tiles, [0, 0], [3, 2], &how)).collect();
    assert!(ways[0].as_ref().unwrap().len() == 5 && ways.iter().all(|w| *w == ways[0]));
    // Too few cells looked at: no way, or as near as it came.
    let most = |most, near| path(&open, &tiles, [0, 0], [3, 0], &How { most, near, ..How::default() }).map(|w| w.len());
    assert_eq!((most(3, false), most(4, false), most(3, true), most(0, true)), (None, Some(3), Some(2), None));
}

#[test]
fn corners_slopes_and_costs() {
    let tiles = tiles();
    let go = |m: &Map, from, to, corners| path(m, &tiles, from, to, &How { corners, ..How::default() });
    let open = map("", &["ggg\nggg\nggg\n"]);
    assert_eq!((go(&open, [0, 0], [2, 2], true), go(&open, [0, 0], [2, 2], false).unwrap().len()), (Some(vec![[1, 1], [2, 2]]), 4));
    // Past one blocked cell, but not between two.
    assert_eq!(go(&map("", &["gw\ngg\n"]), [0, 0], [1, 1], true), Some(vec![[1, 1]]));
    assert_eq!(go(&map("", &["gw\nwg\n"]), [0, 0], [1, 1], true), None);
    // Two steps up are too many without a slope that leads there.
    assert_eq!(go(&map("02\n", &["gg\n"]), [0, 0], [1, 0], false), None);
    assert_eq!(go(&map("012\n", &["ggg\n"]), [0, 0], [2, 0], false).unwrap().len(), 2);
    assert_eq!(go(&map("002\n", &["geg\n"]), [0, 0], [2, 0], false).unwrap().len(), 2);
    // A long road costs less than the short way through the mud.
    assert_eq!(go(&map("", &["gmmg\nrrrr\n"]), [0, 0], [3, 0], false), Some(vec![[0, 1], [1, 1], [2, 1], [3, 1], [3, 0]]));
    assert!(Step::new(&open, &tiles, [0, 0], [2, 0]).is_none() && Step::new(&open, &tiles, [0, 0], [0, 0]).is_none() && Step::new(&open, &tiles, [0, 0], [-1, 0]).is_none());
}

#[test]
fn the_longest_way_is_quick() {
    let (side, tiles) = (256, tiles());
    let open = "g".repeat(side) + "\n";
    let wall = |r: usize| if r % 2 == 0 { open.clone() } else { let w = "w".repeat(side - 1); if r % 4 == 1 { format!("{w}g\n") } else { format!("g{w}\n") } };
    let last = side as i32 - 1;
    for (what, map, to, steps) in [("open", map("", &[&open.repeat(side)]), [last, last], 510), ("one long way", map("", &[&(0..side).map(wall).collect::<String>()]), [0, last - 1], 32_894)] {
        let took = (0..5).map(|_| { let begun = Instant::now(); assert_eq!(path(&map, &tiles, [0, 0], to, &How::default()).unwrap().len(), steps); begun.elapsed() }).min().unwrap();
        println!("256 by 256, {what}: {took:?}");
        // What a release build has to keep. Others are many times slower.
        if !cfg!(debug_assertions) { assert!(took.as_millis() < 10, "{what}: {took:?}"); }
    }
}
