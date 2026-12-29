//! The cheapest way from one cell to another.
use crate::reach::{at_least, search};
use crate::{Map, Step, TileSet, usual};
use std::collections::HashSet;

/// How to look for a way.
#[derive(Clone, Debug)]
pub struct How {
    /// Also steps across, but not between two cells that are blocked.
    pub corners: bool,
    /// When there is no way: one to the cell nearest to the goal.
    pub near: bool,
    /// How many cells are looked at. What was not found by then counts as not there.
    pub most: usize,
    /// Cells that are blocked besides.
    pub avoid: HashSet<[i32; 2]> }

impl Default for How { fn default() -> How { How { corners: false, near: false, most: usize::MAX, avoid: HashSet::new() } } }

/// The cheapest way by the tile set, without the start. None when there is none, and empty when one is there already. Of equal
/// ways it is always the same.
pub fn path(map: &Map, tiles: &TileSet, from: [i32; 2], to: [i32; 2], how: &How) -> Option<Vec<[i32; 2]>> {
    // What a step costs at least. A cell with nothing on it costs 1.
    let least = tiles.iter().filter_map(|t| t.value("cost")).map(|v| at_least(v.as_f64().map_or(f32::NAN, |n| n as f32))).fold(1.0, f32::min) as f64;
    let closed = |s: &Step| how.avoid.contains(&s.to) || usual(s).is_none();
    // Nobody gets onto such a goal from any side, so not all of the map has to be looked at to know it.
    if !how.near && from != to && sides(to).all(|side| Step::new(map, tiles, side, to).is_none_or(|s| closed(&s))) { return None }
    find(map, tiles, from, to, how, &mut usual, least, |cell| {
        let [x, y] = [0, 1].map(|i| cell[i].abs_diff(to[i]) as f64);
        least * if how.corners { x.max(y) } else { x + y }
    })
}

/// The same by a rule, as for `reach`. It is asked at most once for each step. Nothing is known of its costs, so more cells
/// are looked at.
pub fn path_by(map: &Map, tiles: &TileSet, from: [i32; 2], to: [i32; 2], how: &How, rule: &mut dyn FnMut(&Step) -> Option<f32>) -> Option<Vec<[i32; 2]>> {
    find(map, tiles, from, to, how, rule, at_least(0.0) as f64, |_| 0.0)
}

/// The cells around one.
fn sides([col, row]: [i32; 2]) -> impl Iterator<Item = [i32; 2]> { (-1..=1).flat_map(move |y| (-1..=1).map(move |x| [col.saturating_add(x), row.saturating_add(y)])) }

#[allow(clippy::too_many_arguments)]
fn find(map: &Map, tiles: &TileSet, from: [i32; 2], to: [i32; 2], how: &How, rule: &mut dyn FnMut(&Step) -> Option<f32>, least: f64, guess: impl Fn([i32; 2]) -> f64) -> Option<Vec<[i32; 2]>> {
    let (mut left, mut there) = (how.most, false);
    // The nearest cell so far: how far it is, what it costs, its row and column.
    let mut best: Option<(u64, f64, [i32; 2])> = None;
    let r = search(map, tiles, from, f32::INFINITY, how.corners, &mut |s| if how.avoid.contains(&s.to) { None } else { rule(s) }, least, guess, |cell, cost| {
        if left == 0 { return true }
        left -= 1;
        there = cell == to;
        if how.near {
            let far = [0, 1].map(|i| (cell[i].abs_diff(to[i]) as u64).pow(2)).iter().sum();
            let this = (far, cost, [cell[1], cell[0]]);
            if best.is_none_or(|b| this < b) { best = Some(this); }
        }
        there
    });
    if there { return r.way(to) }
    r.way(best.map(|(_, _, [row, col])| [col, row])?)
}
