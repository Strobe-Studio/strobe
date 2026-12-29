//! What can be reached on a map, for what cost, and the cheapest way there.
use crate::{Map, Tile, TileSet};
use serde_json::Value;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// The least a step costs, so that every step makes a way dearer.
const LEAST: f32 = 0.01;

/// From one cell to one beside it. Both are on the map.
#[derive(Clone, Copy, Debug)]
pub struct Step<'a> { pub from: [i32; 2], pub to: [i32; 2],
    /// How high the two cells are.
    pub heights: [u8; 2],
    /// Their top tiles. A tile over several cells counts on each of them, and one in a hidden layer counts too.
    pub tiles: [Option<&'a Tile>; 2] }

impl<'a> Step<'a> {
    /// The step between two cells beside each other, also across. None for any others, and when one is outside the map.
    pub fn new(map: &'a Map, tiles: &'a TileSet, from: [i32; 2], to: [i32; 2]) -> Option<Step<'a>> {
        let beside = from != to && (0..2).all(|i| from[i].abs_diff(to[i]) <= 1);
        if !beside || ![from, to].iter().all(|c| map.holds(c[0], c[1])) { return None }
        let mut tops = Tops::new(map, tiles, &|_| true);
        Some(Step { from, to, heights: [from, to].map(|c| map.height(c[0], c[1])), tiles: [from, to].map(|c| tops.at(c[0] as u32, c[1] as u32)) })
    }
}

/// Whether a step is possible by the tile set: the column `walk` of the cell stepped on is not no, and the two heights
/// differ by at most 1, or a slope brings the ground that close where the cells meet. A cell without a tile can be walked on.
pub fn can_walk(step: &Step) -> bool {
    if step.tiles[1].and_then(|t| t.value("walk")) == Some(&Value::Bool(false)) { return false }
    if step.heights[0].abs_diff(step.heights[1]) <= 1 { return true }
    // The ground of both cells at the middle of the side, or at the corner, between them.
    let [x, y] = [0, 1].map(|i| (step.to[i] as f64 - step.from[i] as f64) / 2.0);
    let ground = |i: usize, x: f64, y: f64| step.heights[i] as f64 + step.tiles[i].and_then(|t| t.slope).map_or(0.0, |s| s.part(0.5 + x, 0.5 + y));
    (ground(0, x, y) - ground(1, -x, -y)).abs() <= 1.0
}

/// What a step costs by the tile set: None when `can_walk` says no, else the column `cost` of the cell stepped on, 1 when empty.
pub fn usual(step: &Step) -> Option<f32> {
    can_walk(step).then(|| step.tiles[1].and_then(|t| t.value("cost")).map_or(1.0, |v| at_least(v.as_f64().map_or(f32::NAN, |n| n as f32))))
}

/// Also for what is no number.
pub(crate) fn at_least(cost: f32) -> f32 { if cost >= LEAST { cost } else { LEAST } }

/// How many columns and rows a block has.
const SIDE: u32 = 16;

/// Something for each cell of a map, in blocks that take room only once something is put in them.
#[derive(Clone, Debug)]
struct Blocks<T> {
    /// How many blocks there are side by side.
    wide: u32,
    none: T, blocks: Vec<Option<Box<[T; (SIDE * SIDE) as usize]>>> }

impl<T: Copy> Blocks<T> {
    fn new(size: [u32; 2], none: T) -> Blocks<T> { Blocks { wide: size[0].div_ceil(SIDE), none, blocks: vec![None; (size[0].div_ceil(SIDE) * size[1].div_ceil(SIDE)) as usize] } }
    /// The block of a cell and the place in it.
    fn place(&self, [col, row]: [u32; 2]) -> (usize, usize) { ((row / SIDE * self.wide + col / SIDE) as usize, (row % SIDE * SIDE + col % SIDE) as usize) }
    fn get(&self, cell: [u32; 2]) -> T { let (b, i) = self.place(cell); self.blocks[b].as_ref().map_or(self.none, |b| b[i]) }
    fn put(&mut self, cell: [u32; 2], v: T) {
        let ((b, i), none) = (self.place(cell), self.none);
        self.blocks[b].get_or_insert_with(|| Box::new([none; (SIDE * SIDE) as usize]))[i] = v;
    }
}

/// The top tiles of a map's cells, among those that count.
pub(crate) struct Tops<'a> { map: &'a Map, layers: Vec<Tiles<'a>>,
    /// Those already looked for. Only used when there are wide tiles, since only then the search is long.
    known: Option<Blocks<Option<Option<&'a Tile>>>> }

/// The tiles of a layer, by their place in its legend, and the most columns and rows that one covers.
struct Tiles<'a> { legend: Vec<Option<&'a Tile>>, covers: [u32; 2] }

impl<'a> Tops<'a> {
    pub(crate) fn new(map: &'a Map, tiles: &'a TileSet, counts: &dyn Fn(&Tile) -> bool) -> Tops<'a> {
        let layers: Vec<Tiles> = map.layers.iter().map(|l| {
            let legend: Vec<_> = l.legend().iter().map(|(_, name)| tiles.get(name).filter(|t| counts(t))).collect();
            let covers = legend.iter().flatten().fold([1, 1], |most, t| [0, 1].map(|i| t.covers[i].max(most[i])));
            Tiles { legend, covers }
        }).collect();
        let known = layers.iter().any(|l| l.covers != [1, 1]).then(|| Blocks::new(map.size, None));
        Tops { map, layers, known }
    }

    pub(crate) fn at(&mut self, col: u32, row: u32) -> Option<&'a Tile> {
        if let Some(tile) = self.known.as_ref().and_then(|k| k.get([col, row])) { return tile }
        let tile = (0..self.layers.len()).rev().find_map(|l| self.on(l, col, row));
        if let Some(k) = &mut self.known { k.put([col, row], Some(tile)); }
        tile
    }

    /// The tile over a cell in one layer. A wide one stands at its first cell, so it is looked for to the west and north.
    pub(crate) fn on(&self, layer: usize, col: u32, row: u32) -> Option<&'a Tile> {
        let Tiles { legend, covers: [wide, long] } = &self.layers[layer];
        (0..(*long).min(row + 1)).find_map(|y| (0..(*wide).min(col + 1)).find_map(|x| {
            let place = (row - y) * self.map.size[0] + col - x;
            legend[self.map.layers[layer].sign(place as usize)?].filter(|t| t.covers[0] > x && t.covers[1] > y)
        }))
    }
}

/// The cells that can be reached from one, as the map was when it was asked.
#[derive(Clone, Debug)]
pub struct Reach { size: [u32; 2], start: u32,
    /// What each cell costs, and the cell before it on the way. Without end where it is out of reach.
    found: Blocks<(f64, u32)> }

/// Every cell that can be reached for at most `most` in all. `f32::INFINITY`: no limit. With `corners` one also steps
/// across, but not between two cells that the rule blocks. The rule says what a step costs, or None when it cannot be
/// done; it is asked at most once for each step. From outside the map nothing is reached, not even the start.
pub fn reach(map: &Map, tiles: &TileSet, from: [i32; 2], most: f32, corners: bool, rule: &mut dyn FnMut(&Step) -> Option<f32>) -> Reach {
    search(map, tiles, from, most, corners, rule, LEAST as f64, |_| 0.0, |_, _| false)
}

/// The same, as long as it is not `enough`, which is asked for each cell with its cost when that is known for good. `guess`
/// says what the way on from a cell costs at least: cells that seem to lead somewhere come first. `least` is that of one step.
#[allow(clippy::too_many_arguments)]
pub(crate) fn search(map: &Map, tiles: &TileSet, from: [i32; 2], most: f32, corners: bool, rule: &mut dyn FnMut(&Step) -> Option<f32>, least: f64, guess: impl Fn([i32; 2]) -> f64, mut enough: impl FnMut([i32; 2], f64) -> bool) -> Reach {
    let mut out = Reach { size: map.size, start: 0, found: Blocks::new(map.size, (f64::INFINITY, 0)) };
    let Some(start) = out.place(from) else { return out };
    out.start = start;
    out.found.put(from.map(|n| n as u32), (0.0, start));
    let mut tops = Tops::new(map, tiles, &|_| true);
    // The cheapest first, with what is guessed for the rest of the way, then by row and column. The bits of numbers from 0 on have the same order as the numbers.
    let mut next = BinaryHeap::from([Reverse((guess(from).to_bits(), start))]);
    while let Some(Reverse((bits, place))) = next.pop() {
        let from = out.cell(place);
        let total = out.found.get(from.map(|n| n as u32)).0;
        // A cheaper way was found since.
        if (total + guess(from)).to_bits() < bits { continue }
        if enough(from, total) { break }
        let (height, tile) = (map.height(from[0], from[1]), tops.at(from[0] as u32, from[1] as u32));
        let mut blocked = [false; 4];
        for i in 0..if corners { 8 } else { 4 } {
            // North, east, south, west, then the corners, each between two of them.
            let [x, y] = [[0, -1], [1, 0], [0, 1], [-1, 0], [1, -1], [1, 1], [-1, 1], [-1, -1]][i];
            if i >= 4 && blocked[i - 4] && blocked[(i - 3) % 4] { continue }
            let to = [from[0] + x, from[1] + y];
            let Some(there) = out.place(to) else { continue };
            let known = out.found.get(to.map(|n| n as u32)).0;
            // Nothing cheaper can come of it. Whether it is blocked still counts for the corners.
            if known <= total + least && (!corners || i >= 4) { continue }
            let step = Step { from, to, heights: [height, map.height(to[0], to[1])], tiles: [tile, tops.at(to[0] as u32, to[1] as u32)] };
            let Some(cost) = rule(&step) else { if i < 4 { blocked[i] = true } continue };
            let sum = total + at_least(cost) as f64;
            // Compared as the caller wrote it: ten steps of 0.1 are 1.
            if sum < known && sum as f32 <= most {
                out.found.put(to.map(|n| n as u32), (sum, place));
                next.push(Reverse(((sum + guess(to)).to_bits(), there)));
            }
        }
    }
    out
}

impl Reach {
    fn place(&self, [col, row]: [i32; 2]) -> Option<u32> {
        let [col, row] = [u32::try_from(col).ok()?, u32::try_from(row).ok()?];
        (col < self.size[0] && row < self.size[1]).then(|| row * self.size[0] + col)
    }
    fn cell(&self, place: u32) -> [i32; 2] { [place % self.size[0], place / self.size[0]].map(|n| n as i32) }

    /// The place of a cell that was reached and what it costs.
    fn known(&self, cell: [i32; 2]) -> Option<(u32, f64)> { let place = self.place(cell)?; Some((place, self.found.get(cell.map(|n| n as u32)).0)).filter(|k| k.1 < f64::INFINITY) }

    /// By row, then column, without the start.
    pub fn cells(&self) -> Vec<[i32; 2]> {
        let mut out = vec![];
        for (b, block) in self.found.blocks.iter().enumerate() {
            let Some(block) = block else { continue };
            let (left, top) = (b as u32 % self.found.wide * SIDE, b as u32 / self.found.wide * SIDE);
            out.extend((0..).zip(block.iter()).filter(|(_, f)| f.0 < f64::INFINITY).map(|(i, _)| [left + i % SIDE, top + i / SIDE].map(|n| n as i32)));
        }
        out.retain(|c| *c != self.cell(self.start));
        out.sort_unstable_by_key(|c| [c[1], c[0]]);
        out
    }

    /// What it costs to get to a cell. The start: 0. None when it is out of reach.
    pub fn cost(&self, cell: [i32; 2]) -> Option<f32> { self.known(cell).map(|k| k.1 as f32) }

    /// The cheapest way to a cell, without the start. Of equal ones always the same.
    pub fn way(&self, cell: [i32; 2]) -> Option<Vec<[i32; 2]>> {
        let mut place = self.known(cell)?.0;
        let mut out = vec![];
        while place != self.start {
            let cell = self.cell(place);
            out.push(cell);
            place = self.found.get(cell.map(|n| n as u32)).1;
        }
        out.reverse();
        Some(out)
    }
}
