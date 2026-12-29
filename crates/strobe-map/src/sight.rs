//! What can be seen from a cell.
use crate::reach::Tops;
use crate::{Map, TileSet, ground};
use serde_json::Value;

/// How high eyes are above the ground of their cell, in steps.
const EYES: f32 = 1.0;
/// Less than this is only rounding.
const NEAR: f32 = 1e-4;

/// The usual rule for `sees`: whether a cell hides what is behind it from a line that goes over it so high. Its column `sight`
/// is no, or its ground and the `high` of its top tile together are above the line. With `sight` yes only the ground counts, as
/// under a window or a fence. Outside the map nothing hides.
pub fn hides<'a>(map: &'a Map, tiles: &'a TileSet) -> impl FnMut([i32; 2], f32) -> bool + 'a {
    let mut tops = Tops::new(map, tiles, &|_| true);
    move |[col, row], line| {
        if !map.holds(col, row) { return false }
        let tile = tops.at(col as u32, row as u32);
        let high = match tile.and_then(|t| t.value("sight")) { Some(Value::Bool(false)) => return true, Some(Value::Bool(true)) => 0.0, _ => tile.map_or(0.0, |t| t.high) };
        ground(map, tiles, col as f32, row as f32) + high > line + NEAR
    }
}

/// Whether the straight line from the middle of one cell to that of another is free. `blocks` is asked for each cell on the way,
/// but not for the two at the ends, with how high the line is there: in the middle of its part over the cell. Through the
/// very corner between two cells it is blocked only when both block. The same both ways, and never when a cell is outside the map.
pub fn sees(map: &Map, tiles: &TileSet, from: [i32; 2], to: [i32; 2], blocks: &mut dyn FnMut([i32; 2], f32) -> bool) -> bool {
    if ![from, to].iter().all(|c| map.holds(c[0], c[1])) { return false }
    // Always from the smaller cell, by row and column, so that both ways are the same sum.
    let (a, b) = if [from[1], from[0]] <= [to[1], to[0]] { (from, to) } else { (to, from) };
    let [low, high] = [a, b].map(|c| ground(map, tiles, c[0] as f32, c[1] as f32) + EYES);
    let line = |part: f64| low + (high - low) * part as f32;
    let (wide, long) = (b[0].abs_diff(a[0]) as i64, b[1].abs_diff(a[1]) as i64);
    let (right, down) = ((b[0] - a[0]).signum(), (b[1] - a[1]).signum());
    // How many edges between columns and between rows are behind it. The first is half a cell from the start, so the edge
    // after x of them is at (2x + 1) / 2wide of the way. Whole numbers say which one comes first.
    let (mut x, mut y, mut since) = (0, 0, 0.0);
    let cell = |x: i64, y: i64| [a[0] + right * x as i32, a[1] + down * y as i32];
    while (x, y) != (wide, long) {
        let (over, under) = ((2 * x + 1) * long, (2 * y + 1) * wide);
        // Without rows to cross, all edges are between columns, and the other way round.
        let (across, along) = (x < wide && (y == long || over <= under), y < long && (x == wide || under <= over));
        let next = if across { (2 * x + 1) as f64 / (2 * wide) as f64 } else { (2 * y + 1) as f64 / (2 * long) as f64 };
        if (x, y) != (0, 0) && blocks(cell(x, y), line((since + next) / 2.0)) { return false }
        if across && along && blocks(cell(x + 1, y), line(next)) && blocks(cell(x, y + 1), line(next)) { return false }
        since = next;
        x += i64::from(across);
        y += i64::from(along);
    }
    true
}
