//! Lines and boxes of cells, for the changes that cover more than one cell.
use std::cmp::{max, min};

/// The cells of a line from one cell to another: each touches the next by its sides, so a road has no gaps. Both ends
/// are in it, and none is outside the box between them.
pub(crate) fn line(from: [i32; 2], to: [i32; 2]) -> Vec<[i32; 2]> {
    let mut out = vec![from];
    let mut at = from;
    while at != to {
        // One step towards `to`, in the axis that has further to go, so each cell touches the last by its sides.
        let (dx, dy) = (to[0] as i64 - at[0] as i64, to[1] as i64 - at[1] as i64);
        if dx.abs() >= dy.abs() { at[0] += dx.signum() as i32 } else { at[1] += dy.signum() as i32 }
        out.push(at);
    }
    out
}

/// The cells of a box from one corner to another, whichever way round they are given: all of them, or only its edge.
/// Row by row.
pub(crate) fn box_of(from: [i32; 2], to: [i32; 2], outline: bool) -> Vec<[i32; 2]> {
    let (from, to) = ([min(from[0], to[0]), min(from[1], to[1])], [max(from[0], to[0]), max(from[1], to[1])]);
    let mut out = vec![];
    for row in from[1]..=to[1] {
        for col in from[0]..=to[0] {
            if !outline || col == from[0] || col == to[0] || row == from[1] || row == to[1] { out.push([col, row]) }
        }
    }
    out
}
