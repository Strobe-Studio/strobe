//! Tiles to the screen and back. Whole numbers of columns and rows are the middle of a tile.
use crate::{Map, Side, TileSet};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Look { Square, Iso }

/// How a map is seen. Nothing else in the map depends on it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct View { pub kind: Look,
    /// The width and height of one tile on the screen, in scene units.
    pub size: [f32; 2],
    /// How far one height is up.
    pub up: f32 }

impl View {
    /// Where a place is on the screen, `high` steps up.
    pub fn to_screen(&self, col: f32, row: f32, high: f32) -> [f32; 2] {
        let [w, h] = self.size;
        match self.kind {
            Look::Square => [(col + 0.5) * w, (row + 0.5) * h - high * self.up],
            Look::Iso => [(col - row) * w / 2.0, (col + row + 1.0) * h / 2.0 - high * self.up],
        }
    }

    /// The column and row under a point at height 0, with fractions.
    pub fn to_ground(&self, p: [f32; 2]) -> [f32; 2] { self.under(p).map(|n| n as f32) }

    fn under(&self, p: [f32; 2]) -> [f64; 2] {
        let (x, y) = (p[0] as f64 / self.size[0] as f64, p[1] as f64 / self.size[1] as f64);
        match self.kind { Look::Square => [x - 0.5, y - 0.5], Look::Iso => [x + y - 0.5, y - x - 0.5] }
    }

    /// The corners of a tile on the screen, `high` steps up: north-west, north-east, south-east, south-west. In the
    /// isometric view these are the upper, right, lower and left one.
    pub fn corners(&self, col: i32, row: i32, high: f32) -> [[f32; 2]; 4] {
        let (c, r) = (col as f32, row as f32);
        [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)].map(|(x, y)| self.to_screen(c + x, r + y, high))
    }
}

/// The tile whose top is under a point, with heights and slopes: the one in front wins. The side of a cliff belongs to
/// the tile above it. A cell with nothing on it counts too; outside the map there is None.
pub fn tile_at(map: &Map, tiles: &TileSet, p: [f32; 2]) -> Option<(i32, i32)> {
    let view = &map.view;
    let [a, b] = view.under(p).map(|n| n + 0.5);
    if !a.is_finite() || !b.is_finite() { return None }
    // All that can be seen at a point is on one line towards the viewer. It climbs `rise` steps on its way over one
    // row, and in the isometric view over one column at the same time.
    let iso = view.kind == Look::Iso;
    let (cols, rows) = (map.size[0] as f64, map.size[1] as f64);
    let (up, long) = (view.up as f64, view.size[1] as f64);
    let rise = if up > 0.0 { long / up } else { 0.0 };
    // How far along it the map lies, and the highest ground there can be.
    let first = if iso { (-a).max(-b) } else { -b }.max(0.0);
    let last = if iso { (cols - a).min(rows - b) } else { rows - b }.min((MOST_HIGH + 1.0) * up / long);
    if first > last || (!iso && !(0.0..cols).contains(&a)) { return None }
    let mut r = (b + last).floor();
    while r >= (b + first).floor() {
        // The part of the line that is over this row, and in it the one or two columns, the nearest first.
        let (from, to) = ((r - b).max(first), (r + 1.0 - b).min(last));
        let mut c = if iso { (a + to).floor() } else { a.floor() };
        while c >= if iso { (a + from).floor() } else { a.floor() } {
            let (from, to) = if iso { (from.max(c - a), to.min(c + 1.0 - a)) } else { (from, to) };
            let (col, row) = (c as i32, r as i32);
            if from <= to && map.holds(col, row) {
                // Ground and line are both straight here, so the line meets the tile if it does so at an end.
                let height = map.height(col, row) as f64;
                let slope = slope(map, tiles, col, row);
                let under = |at: f64| height + slope.map_or(0.0, |s| s.part(if iso { a + at - c } else { a - c }, b + at - r)) >= at * rise;
                if under(from) || under(to) { return Some((col, row)) }
            }
            c -= 1.0;
        }
        r -= 1.0;
    }
    None
}

/// The highest a cell can be.
pub(crate) const MOST_HIGH: f64 = 35.0;

/// The slope of a cell: that of the uppermost layer with one. A tile over several cells slopes at its first one only.
pub fn slope(map: &Map, tiles: &TileSet, col: i32, row: i32) -> Option<Side> {
    (0..map.layers.len()).rev().find_map(|l| tiles.get(map.get(l, col, row)?)?.slope)
}

/// How high the ground is at a place, with a fraction on slopes. Outside the map: 0.
pub fn ground(map: &Map, tiles: &TileSet, col: f32, row: f32) -> f32 {
    let (c, r) = ((col + 0.5).floor(), (row + 0.5).floor());
    if !map.holds(c as i32, r as i32) || !col.is_finite() || !row.is_finite() { return 0.0 }
    let part = slope(map, tiles, c as i32, r as i32).map_or(0.0, |s| s.part((col + 0.5 - c) as f64, (row + 0.5 - r) as f64));
    map.height(c as i32, r as i32) as f32 + part as f32
}
