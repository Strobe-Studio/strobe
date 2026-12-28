//! What can be reached on a map.
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use strobe_map::{Map, Reach, Step, TileSet, can_walk, reach, usual};

const TILES: &str = include_str!("../../../examples/first-bounce/levels/meadow.tiles.csv");
type Cell = [i32; 2];

/// A map of layers with one legend.
fn map(heights: &str, legend: Value, layers: &[&str]) -> Map {
    let rows: Vec<&str> = layers[0].lines().collect();
    let layers: serde_json::Map<_, _> = layers.iter().enumerate().map(|(i, rows)| (format!("l{i}"), json!({ "legend": legend, "rows": rows }))).collect();
    Map::from_value(&json!({ "strobe": 1, "name": "a", "size": [rows[0].len(), rows.len()], "view": { "kind": "square", "size": [32, 32] }, "tiles": "levels/a.tiles.csv", "heights": heights, "layers": layers })).unwrap()
}

fn meadow(heights: &str, layers: &[&str]) -> Map { map(heights, json!({ "g": "grass", "w": "water", "r": "road", "n": "ramp-north", "t": "tree", "H": "house" }), layers) }

/// The map `levels/hill.map.yaml` of the example. This crate reads no YAML.
fn hill() -> Map {
    meadow("00000000\n00011100\n00012100\n00011100\n00000000\n", &["ggggggww\nggggggww\nrrrrgggw\ngggrgggg\ngggrgggg\n", "t.......\n....t...\n........\nH.......\n........\n"])
}

fn all(map: &Map) -> impl Iterator<Item = Cell> { let [cols, rows] = map.size.map(|n| n as i32); (0..rows).flat_map(move |r| (0..cols).map(move |c| [c, r])) }

/// Every way leads to its cell and costs what is said.
fn ways_hold(r: &Reach, from: Cell, cost: impl Fn(Cell, Cell) -> f32) {
    for cell in r.cells() {
        let way = r.way(cell).unwrap();
        assert_eq!(way.last(), Some(&cell));
        let mut at = from;
        let sum: f32 = way.iter().map(|to| { let c = cost(at, *to); at = *to; c }).sum();
        assert_eq!(Some(sum), r.cost(cell), "{cell:?} by {way:?}");
    }
}

#[test]
fn the_road_of_the_example_is_reached_and_the_water_is_not() {
    let (map, tiles) = (hill(), TileSet::parse(TILES).unwrap());
    let r = reach(&map, &tiles, [1, 2], f32::INFINITY, false, &mut usual);
    assert_eq!((r.cost([3, 4]), r.way([3, 4])), (Some(2.0), Some(vec![[2, 2], [3, 2], [3, 3], [3, 4]])));
    assert_eq!((r.cost([1, 2]), r.way([1, 2])), (Some(0.0), Some(vec![])));
    // The tree, the house on all its six cells, and the water. The grass behind the water is reached around it.
    let not = [[0, 0], [6, 0], [7, 0], [4, 1], [6, 1], [7, 1], [7, 2], [0, 3], [1, 3], [2, 3], [0, 4], [1, 4], [2, 4]];
    assert_eq!(r.cells(), all(&map).filter(|c| *c != [1, 2] && !not.contains(c)).collect::<Vec<_>>());
    for cell in not.into_iter().chain([[-1, 0], [8, 0], [0, 5], [i32::MIN, i32::MAX]]) { assert_eq!((r.cost(cell), r.way(cell)), (None, None), "{cell:?}"); }
    ways_hold(&r, [1, 2], |_, to| if map.get(0, to[0], to[1]) == Some("road") { 0.5 } else { 1.0 });
    // Water from side to side cannot be crossed, but with a road in a layer above it can.
    let across = |bridge: &str| reach(&meadow("", &["ggg\nwww\nggg\n", bridge]), &tiles, [0, 0], f32::INFINITY, true, &mut usual).cost([2, 2]);
    assert_eq!((across("...\n...\n...\n"), across("...\n.r.\n...\n")), (None, Some(1.5)));
}

#[test]
fn a_rule_of_ones_own() {
    let (map, tiles) = (hill(), TileSet::parse(TILES).unwrap());
    // One cell more is blocked: the end of the road is reached over the grass beside it.
    let r = reach(&map, &tiles, [1, 2], f32::INFINITY, false, &mut |s| if s.to == [3, 3] { None } else { usual(s) });
    assert_eq!((r.cost([3, 3]), r.cost([3, 4]), r.way([3, 4])), (None, Some(4.5), Some(vec![[2, 2], [3, 2], [4, 2], [4, 3], [4, 4], [3, 4]])));
    // All is blocked: the start alone. So with nothing to spend, and with what is no number.
    let alone = |most: f32, rule: &mut dyn FnMut(&Step) -> Option<f32>| { let r = reach(&map, &tiles, [1, 2], most, true, rule); (r.cells().len(), r.cost([1, 2]), r.way([1, 2])) };
    assert_eq!(alone(f32::INFINITY, &mut |_| None), (0, Some(0.0), Some(vec![])));
    for most in [0.0, -1.0, f32::NAN] { assert_eq!(alone(most, &mut usual).0, 0); }
    // From a cell that cannot be walked on one gets away. From outside there is nothing.
    assert_eq!(reach(&map, &tiles, [6, 0], 1.0, false, &mut usual).cells(), [[5, 0]]);
    let out = reach(&map, &tiles, [8, 0], f32::INFINITY, false, &mut usual);
    assert_eq!((out.cells().len(), out.cost([8, 0]), out.cost([0, 0])), (0, None, None));
    // Costs too small to count, and no numbers.
    for cost in [0.0, -5.0, f32::NAN, f32::NEG_INFINITY] { assert_eq!(reach(&map, &tiles, [1, 2], 1.0, false, &mut |_| Some(cost)).cost([3, 2]), Some(0.02)); }
    // What costs without end is not reached. Ten steps of 0.1 are 1.
    assert_eq!(reach(&map, &tiles, [1, 2], f32::INFINITY, false, &mut |_| Some(f32::INFINITY)).cells().len(), 0);
    let row = meadow("", &["ggggggggggggg\n"]);
    assert_eq!(reach(&row, &tiles, [0, 0], 1.0, false, &mut |_| Some(0.1)).cells().len(), 10);
    // No step is asked for twice.
    for corners in [false, true] {
        let mut asked = HashSet::new();
        reach(&map, &tiles, [1, 2], f32::INFINITY, corners, &mut |s| { assert!(asked.insert((s.from, s.to)), "{s:?}"); usual(s) });
    }
}

#[test]
fn costs_of_the_table() {
    let tiles = TileSet::parse("tile,walk,cost\na,,\nb,yes,-3\nc,yes,much\nd,maybe,2.5\ne,no,1\n").unwrap();
    let cost = |name| usual(&Step { from: [0, 0], to: [1, 0], heights: [0, 0], tiles: [tiles.get("e"), tiles.get(name)] });
    assert_eq!(["a", "b", "c", "d", "e", "nothing"].map(cost), [Some(1.0), Some(0.01), Some(0.01), Some(2.5), None, Some(1.0)]);
}

#[test]
fn across_but_not_between_two_blocked_cells() {
    let tiles = TileSet::parse(TILES).unwrap();
    let go = |rows: &str, corners| reach(&meadow("", &[rows]), &tiles, [0, 0], f32::INFINITY, corners, &mut usual).way([1, 1]);
    assert_eq!(go("gg\ngg\n", true), Some(vec![[1, 1]]));
    assert_eq!(go("gw\ngg\n", true), Some(vec![[1, 1]]));
    assert_eq!(go("gg\nwg\n", true), Some(vec![[1, 1]]));
    assert_eq!(go("gw\nwg\n", true), None);
    assert_eq!(go("gg\ngg\n", false), Some(vec![[1, 0], [1, 1]]));
    // In all four directions, and cells blocked by their height.
    for (from, to) in [([0, 0], [1, 1]), ([1, 1], [0, 0]), ([1, 0], [0, 1]), ([0, 1], [1, 0])] {
        let walls = |both: bool| { let mut h = [['0'; 2]; 2]; h[from[1] as usize][to[0] as usize] = '5'; if both { h[to[1] as usize][from[0] as usize] = '5'; } h.map(|r| r.iter().collect::<String>()).join("\n") };
        let go = |both| reach(&meadow(&walls(both), &["gg\ngg\n"]), &tiles, from, f32::INFINITY, true, &mut usual).cost(to);
        assert_eq!((go(false), go(true)), (Some(1.0), None), "{from:?}");
    }
}

#[test]
fn steps_of_height_and_slopes() {
    let tiles = TileSet::parse("tile,slope\nf,\nn,north\ne,east\ns,south\nw,west\n").unwrap();
    let can = |a: &str, b: &str, heights, to| can_walk(&Step { from: [1, 1], to, heights, tiles: [tiles.get(a), tiles.get(b)] });
    let east = [2, 1];
    assert_eq!([[0, 1], [1, 0], [0, 2], [2, 0], [35, 0]].map(|h| can("f", "f", h, east)), [true, true, false, false, false]);
    // Two steps up are joined by a slope whose high side is there, on the way up and on the way down.
    assert_eq!(["n", "e", "s", "w"].map(|s| can(s, "f", [0, 2], east)), [false, true, false, false]);
    assert_eq!(["n", "e", "s", "w"].map(|s| can("f", s, [2, 0], east)), [false, false, false, true]);
    // The low side of the higher one does not help, and three steps are too many for one slope.
    assert_eq!((can("f", "e", [0, 2], east), can("e", "f", [0, 3], east)), (false, false));
    // Across, at the corner.
    assert_eq!(["n", "e", "s", "w"].map(|s| can(s, "f", [0, 2], [2, 2])), [false, true, true, false]);
    // On a map: up the ramp and further, and nowhere else.
    let legend = json!({ "f": "f", "e": "e" });
    let up = |rows: &str| reach(&map("0022\n0022\n", legend.clone(), &[rows]), &tiles, [0, 0], f32::INFINITY, false, &mut usual).way([3, 0]);
    assert_eq!((up("ffff\nffff\n"), up("ffff\nfeff\n")), (None, Some(vec![[1, 0], [1, 1], [2, 1], [2, 0], [3, 0]])));
}

/// Always the same chance.
struct Chance(u64);
impl Chance { fn upto(&mut self, n: usize) -> usize { self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (self.0 >> 33) as usize % n } }

const RANDOM: &str = "tile,covers,slope,walk,cost\nroad,,,yes,0.5\ngrass,,,,\nmud,,,yes,2\nwater,,,no,\nnorth,,north,yes,\neast,,east,yes,\nhouse,3x2,,no,\ncarpet,2x3,,yes,0.5\n";

/// The tile over a cell, found by laying down every tile of the map, the lower layers first.
fn laid(map: &Map, tiles: &TileSet) -> HashMap<Cell, String> {
    let mut out = HashMap::new();
    for layer in 0..map.layers.len() {
        // The nearest first cell wins in one layer, and it is the last one laid down.
        for [c, r] in all(map) {
            let Some(name) = map.get(layer, c, r) else { continue };
            let [w, h] = tiles.get(name).unwrap().covers.map(|n| n as i32);
            for y in 0..h { for x in 0..w { out.insert([c + x, r + y], name.to_owned()); } }
        }
    }
    out
}

#[test]
fn as_a_slow_search_finds_it() {
    let tiles = TileSet::parse(RANDOM).unwrap();
    let mut chance = Chance(912);
    let (mut met, mut missed, mut longest) = (0, 0, 0);
    for n in 0..300 {
        let (cols, rows) = (1 + chance.upto(9), 1 + chance.upto(9));
        let mut text = |of: &str| -> String { (0..rows).map(|_| (0..cols).map(|_| of.as_bytes()[chance.upto(of.len())] as char).collect::<String>() + "\n").collect() };
        let map = map(&text("0000011123"), json!({ "r": "road", "g": "grass", "m": "mud", "w": "water", "n": "north", "e": "east", "H": "house", "c": "carpet" }), &[&text("rrgggmmwne."), &text(".................wrHc")]);
        let (from, corners, most) = ([chance.upto(cols) as i32, chance.upto(rows) as i32], n % 2 == 1, if n % 3 == 2 { f32::INFINITY } else { 3.0 });
        let tops = laid(&map, &tiles);
        let step = |a: Cell, b: Cell| -> Option<f32> {
            usual(&Step { from: a, to: b, heights: [a, b].map(|c| map.height(c[0], c[1])), tiles: [a, b].map(|c| tops.get(&c).and_then(|n| tiles.get(n))) })
        };
        let cost = |a: Cell, b: Cell| -> Option<f32> {
            let [x, y] = [b[0] - a[0], b[1] - a[1]];
            if x.abs().max(y.abs()) != 1 || (x != 0 && y != 0 && (!corners || (step(a, [b[0], a[1]]).is_none() && step(a, [a[0], b[1]]).is_none()))) { return None }
            step(a, b)
        };
        // All pairs again and again, until nothing gets cheaper.
        let cells: Vec<Cell> = all(&map).collect();
        let pairs: Vec<(Cell, Cell, f32)> = cells.iter().flat_map(|a| cells.iter().filter_map(|b| Some((*a, *b, cost(*a, *b)?)))).collect();
        let mut best = HashMap::from([(from, 0f32)]);
        loop {
            let mut better = false;
            for (a, b, c) in &pairs {
                let Some(sum) = best.get(a).map(|t| t + c) else { continue };
                if sum <= most && best.get(b).is_none_or(|t| sum < *t) { best.insert(*b, sum); better = true; }
            }
            if !better { break }
        }
        let r = reach(&map, &tiles, from, most, corners, &mut usual);
        let told = format!("{from:?}, corners {corners}, most {most}: {}", map.to_value());
        assert_eq!(r.cells(), cells.iter().copied().filter(|c| *c != from && best.contains_key(c)).collect::<Vec<_>>(), "{told}");
        for cell in &cells {
            assert_eq!(r.cost(*cell), best.get(cell).copied(), "{cell:?} {told}");
            if !best.contains_key(cell) { assert_eq!(r.way(*cell), None); missed += 1; continue }
            // Backwards, always over the first by total, row and column.
            let (mut way, mut at) = (vec![], *cell);
            while at != from {
                way.insert(0, at);
                at = pairs.iter().filter(|(a, b, c)| *b == at && best.get(a).is_some_and(|t| t + c == best[&at])).map(|p| p.0).min_by(|a, b| best[a].total_cmp(&best[b]).then([a[1], a[0]].cmp(&[b[1], b[0]]))).unwrap();
            }
            assert_eq!(r.way(*cell), Some(way.clone()), "{cell:?} {told}");
            (met, longest) = (met + 1, longest.max(way.len()));
        }
        ways_hold(&r, from, |a, b| cost(a, b).unwrap());
    }
    assert!(met > 2000 && missed > 2000 && longest > 8, "{met} {missed} {longest}");
}

#[test]
fn the_largest_map_ends() {
    let side = 1024;
    let open = "g".repeat(side) + "\n";
    // Walls with a gap at one end and then at the other: a single way, over half a million cells long.
    let wall = |r: usize| if r % 2 == 0 { open.clone() } else { let w = "w".repeat(side - 1); if r % 4 == 1 { format!("{w}g\n") } else { format!("g{w}\n") } };
    let maps = [meadow("", &[&open.repeat(side)]), meadow("", &[&(0..side).map(wall).collect::<String>()])];
    // A stack this small ends any recursion.
    std::thread::Builder::new().stack_size(128 * 1024).spawn(move || {
        let tiles = TileSet::parse(TILES).unwrap();
        for (map, what, count, end, cost) in [(&maps[0], "open", side * side, [1023, 1023], 2046.0), (&maps[1], "one long way", side * side / 2 + side / 2, [0, 1022], 524_798.0)] {
            let begun = std::time::Instant::now();
            let r = reach(map, &tiles, [0, 0], f32::INFINITY, false, &mut usual);
            println!("1024 by 1024, {what}: {:?}", begun.elapsed());
            assert_eq!((r.cells().len(), r.cost(end), r.way(end).unwrap().len()), (count - 1, Some(cost), cost as usize));
            let begun = std::time::Instant::now();
            assert_eq!(reach(map, &tiles, [0, 0], 1.0, false, &mut usual).cells()[0], [1, 0]);
            println!("  one step: {:?}", begun.elapsed());
        }
    }).unwrap().join().unwrap();
}
