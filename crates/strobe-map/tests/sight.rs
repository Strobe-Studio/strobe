//! What can be seen from a cell.
use serde_json::json;
use strobe_map::{Map, TileSet, hides, sees};

type Cell = [i32; 2];
const TILES: &str = "tile,covers,high,slope,sight\ngrass,,,,\nhedge,,1,,\nwall,,3,,\nwindow,,3,,yes\nsmoke,,,,no\nnorth,,,north,\nhouse,3x2,4,,\n";

fn map(heights: &str, rows: &str) -> Map {
    let lines: Vec<&str> = rows.lines().collect();
    let legend = json!({ "g": "grass", "h": "hedge", "W": "wall", "o": "window", "s": "smoke", "n": "north", "H": "house" });
    Map::from_value(&json!({ "strobe": 1, "name": "a", "size": [lines[0].len(), lines.len()], "view": { "kind": "square", "size": [32, 32] }, "tiles": "levels/a.tiles.csv", "heights": heights, "layers": { "a": { "legend": legend, "rows": rows } } })).unwrap()
}
fn tiles() -> TileSet { TileSet::parse(TILES).unwrap() }
fn see(map: &Map, a: Cell, b: Cell) -> bool {
    let tiles = tiles();
    let [there, back] = [(a, b), (b, a)].map(|(a, b)| sees(map, &tiles, a, b, &mut hides(map, &tiles)));
    assert_eq!(there, back, "{a:?} {b:?}");
    there
}

#[test]
fn the_same_both_ways() {
    let (tiles, mut seed, mut free) = (tiles(), 572u32, 0);
    let mut upto = |n: usize| { seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); (seed >> 8) as usize % n };
    for n in 0..2000 {
        let (cols, rows) = (2 + upto(12), 2 + upto(12));
        let mut text = |of: &str| -> String { (0..rows).map(|_| (0..cols).map(|_| of.as_bytes()[upto(of.len())] as char).collect::<String>() + "\n").collect() };
        let map = map(&text("00000001123"), &text("gggggggggggggggghWosnH"));
        let [a, b] = [0, 1].map(|_| [upto(cols) as i32, upto(rows) as i32]);
        free += see(&map, a, b) as u32;
        // What is asked on the way, and how high the line is there.
        let asked = |a, b| { let mut all = vec![]; assert!(sees(&map, &tiles, a, b, &mut |c, line| { all.push((c, line.to_bits())); false })); all };
        let all = asked(a, b);
        assert_eq!(all, asked(b, a), "{n}");
        assert!(all.iter().all(|(c, _)| *c != a && *c != b && map.size.iter().zip(c).all(|(n, c)| (0..*n as i32).contains(c))));
    }
    assert!((500..1700).contains(&free), "{free}");
}

#[test]
fn every_cell_on_the_line_is_asked() {
    let (map, tiles) = (map("", &("g".repeat(9) + "\n").repeat(9)), tiles());
    // Against many points along the line.
    for (a, b) in (0..81).flat_map(|a| (0..81).map(move |b| ([a % 9, a / 9], [b % 9, b / 9]))) {
        let mut asked = vec![];
        sees(&map, &tiles, a, b, &mut |c, _| { asked.push(c); false });
        let mut want: Vec<Cell> = vec![];
        // So many halves of a power of two never meet an edge.
        for i in 0..1024 {
            let at = |k: usize| a[k] as f64 + (b[k] - a[k]) as f64 * (i as f64 + 0.5) / 1024.0;
            let c = [0, 1].map(|k| (at(k) + 0.5).floor() as i32);
            if c != a && c != b && !want.contains(&c) { want.push(c); }
        }
        // At a corner the first of the two beside it is asked as well.
        for c in &want { assert!(asked.contains(c), "{a:?} {b:?} {c:?} {asked:?}"); }
        let corners = asked.iter().filter(|c| !want.contains(c)).count() as i32;
        let [x, y] = [0, 1].map(|k| (b[k] - a[k]).abs());
        let same = { let (mut m, mut n) = (x, y); while n != 0 { (m, n) = (n, m % n); } m };
        // A line meets corners only when both numbers are odd once what they have in common is taken out.
        assert_eq!(corners, if same > 0 && x / same % 2 == 1 && y / same % 2 == 1 { same } else { 0 }, "{a:?} {b:?}");
    }
}

#[test]
fn walls_corners_and_hills() {
    assert!(see(&map("", "ggggg\n"), [0, 0], [4, 0]) && !see(&map("", "ggWgg\n"), [0, 0], [4, 0]));
    // The walls at the ends do not count, nor does anything between neighbors.
    assert!(see(&map("", "WgW\n"), [0, 0], [2, 0]) && see(&map("", "WW\n"), [0, 0], [1, 0]) && see(&map("", "W\n"), [0, 0], [0, 0]));
    // Past one corner one sees, but not between two.
    assert!(see(&map("", "gW\ngg\n"), [0, 0], [1, 1]) && see(&map("", "gg\nWg\n"), [0, 0], [1, 1]) && !see(&map("", "gW\nWg\n"), [0, 0], [1, 1]));
    // A house hides on all its cells, not only on its first.
    assert!(!see(&map("", "ggggg\ngH..g\ng...g\nggggg\n"), [2, 0], [2, 3]));
    // A hedge is as high as the eyes and hides nobody on flat ground. From below one sees not even over that.
    assert!(see(&map("", "ghg\n"), [0, 0], [2, 0]));
    let hill = |low: &str| map("3000\n", low);
    assert!(see(&hill("ggWg\n"), [0, 0], [1, 0]) && !see(&hill("ggWg\n"), [0, 0], [3, 0]));
    // Over a wall near the hill, and not over the same one far from it.
    assert!(see(&map("30000\n", "gWggg\n"), [0, 0], [4, 0]) && !see(&map("30000\n", "gggWg\n"), [0, 0], [4, 0]));
    assert!(!see(&map("00000\n", "gWggg\n"), [0, 0], [4, 0]) && !see(&map("030\n", "ggg\n"), [0, 0], [2, 0]));
    // The middle of a slope is half a step up.
    let (ramp, tiles) = (map("000\n", "gng\n"), tiles());
    assert!(hides(&ramp, &tiles)([1, 0], 0.4) && !hides(&ramp, &tiles)([1, 0], 0.5));
}

#[test]
fn the_column_sight_and_a_rule_of_ones_own() {
    // Smoke is flat and hides from everywhere. A window never does, but the ground under it.
    assert!(!see(&map("90000\n", "ggsgg\n"), [0, 0], [4, 0]) && see(&map("", "ggogg\n"), [0, 0], [4, 0]) && !see(&map("00300\n", "ggogg\n"), [0, 0], [4, 0]));
    let (walled, tiles) = (map("20000\n", "gWWWg\n"), tiles());
    let mut lines = vec![];
    assert!(sees(&walled, &tiles, [4, 0], [0, 0], &mut |c, line| { lines.push((c, line)); false }));
    assert_eq!(lines, [([1, 0], 2.5), ([2, 0], 2.0), ([3, 0], 1.5)]);
    for out in [[-1, 0], [5, 0], [0, 1], [i32::MAX, i32::MIN]] { assert!(!sees(&walled, &tiles, [0, 0], out, &mut |_, _| false) && !sees(&walled, &tiles, out, [0, 0], &mut |_, _| false)); }
    assert!(!hides(&walled, &tiles)([5, 0], -1.0));
}
