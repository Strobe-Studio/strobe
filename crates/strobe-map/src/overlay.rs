//! What can be shown over a map: a column of its tile set, its heights, or what can be reached from a cell. Only what each
//! cell has; colours are up to whoever draws it.
use crate::reach::Tops;
use crate::{Map, TileSet, reach, usual};
use serde_json::Value;
use std::collections::HashSet;

/// How many words are told apart. All that are left share the last place.
pub const MOST_WORDS: usize = 8;

/// What to show.
#[derive(Clone, Debug, PartialEq)]
pub enum Overlay {
    /// A column of the tile set.
    Column(String),
    Heights,
    /// Where one can walk from a cell.
    From([i32; 2]) }

/// What a cell has.
#[derive(Clone, Debug, PartialEq)]
pub enum Seen { No,
    /// Where a number is between the lowest, 0, and the highest on the map, 1, and the number as it is written. What can be reached is 1 without a number.
    Share(f32, String),
    /// Its place in `words`.
    Word(usize) }

/// What a cell has in a column: that of the top tile with something in it. A tile over several cells counts on each of them,
/// and one in a hidden layer counts too.
pub fn value<'a>(map: &'a Map, tiles: &'a TileSet, [col, row]: [i32; 2], column: &str) -> Option<&'a Value> {
    if !map.holds(col, row) { return None }
    Tops::new(map, tiles, &|t| t.value(column).is_some()).at(col as u32, row as u32)?.value(column)
}

/// The name of the tile over a cell in one layer, also when it stands at another cell and covers this one, or is in no tile set.
pub fn tile_over<'a>(map: &'a Map, tiles: &'a TileSet, layer: usize, [col, row]: [i32; 2]) -> Option<&'a str> {
    if !map.holds(col, row) || layer >= map.layers.len() { return None }
    map.get(layer, col, row).or_else(|| Some(Tops::new(map, tiles, &|_| true).on(layer, col as u32, row as u32)?.name.as_str()))
}

/// What all cells have in a column, row by row.
fn values<'a>(map: &'a Map, tiles: &'a TileSet, column: &str) -> Vec<Option<&'a Value>> {
    let mut tops = Tops::new(map, tiles, &|t| t.value(column).is_some());
    let [cols, rows] = map.size;
    (0..rows).flat_map(|r| (0..cols).map(move |c| (c, r))).map(|(c, r)| tops.at(c, r)?.value(column)).collect()
}

/// The words that a column has on the map, in the order of the table. In `Seen` those from the eighth on are all 7.
pub fn words(map: &Map, tiles: &TileSet, column: &str) -> Vec<String> { in_order(tiles, column, &values(map, tiles, column)) }

fn in_order(tiles: &TileSet, column: &str, all: &[Option<&Value>]) -> Vec<String> {
    let there: HashSet<&str> = all.iter().filter_map(|v| v.and_then(Value::as_str)).collect();
    let mut out: Vec<String> = vec![];
    for w in tiles.iter().filter_map(|t| t.value(column)?.as_str()) { if there.contains(w) && !out.iter().any(|o| o == w) { out.push(w.into()); } }
    out
}

/// What each cell has, row by row. Cells with nothing to say are left out, and so is a yes.
pub fn overlay(map: &Map, tiles: &TileSet, what: &Overlay) -> Vec<([i32; 2], Seen)> {
    let cols = map.size[0] as usize;
    let cell = |i: usize| [(i % cols) as i32, (i / cols) as i32];
    match what {
        Overlay::From(from) => reach(map, tiles, *from, f32::INFINITY, false, &mut usual).cells().into_iter().map(|c| (c, Seen::Share(1.0, String::new()))).collect(),
        Overlay::Heights => {
            let all: Vec<f64> = (0..cols * map.size[1] as usize).map(|i| { let [c, r] = cell(i); map.height(c, r) as f64 }).collect();
            let share = shares(all.iter().copied());
            all.iter().enumerate().map(|(i, h)| (cell(i), Seen::Share(share(*h), h.to_string()))).collect()
        }
        Overlay::Column(name) => {
            let all = values(map, tiles, name);
            let share = shares(all.iter().filter_map(|v| v.and_then(Value::as_f64)));
            let words = in_order(tiles, name, &all);
            all.iter().enumerate().filter_map(|(i, v)| Some((cell(i), match (*v)? {
                Value::Bool(false) => Seen::No,
                Value::Number(n) => Seen::Share(share(n.as_f64()?), n.to_string()),
                Value::String(s) => Seen::Word(words.iter().position(|w| w == s)?.min(MOST_WORDS - 1)),
                _ => return None,
            }))).collect()
        }
    }
}

/// Where a number is between the lowest and the highest. When all are equal, each of them is the highest.
fn shares(all: impl Iterator<Item = f64>) -> impl Fn(f64) -> f32 {
    let (low, high) = all.fold((f64::MAX, f64::MIN), |(a, b), n| (a.min(n), b.max(n)));
    // Halved first, since the two can be as far from each other as numbers go.
    move |n| if high > low { ((n / 2.0 - low / 2.0) / (high / 2.0 - low / 2.0)) as f32 } else { 1.0 }
}
