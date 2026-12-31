//! Changing a map: every change is a `Change`, read from JSON as commands of scenes are, and undo takes one back.
//! A wide tile stands at its first cell and covers the cells to the east and south of it, as in the player.
use crate::format::{MAX_CELLS, MAX_LAYERS, MAX_SIDE, lettered};
use crate::shapes;
use crate::{Layer, Look, Map, TileSet, View};
use serde::Deserialize;
use std::collections::HashSet;
use std::sync::Arc;

/// The most undo steps kept, and the most room they take. The plan's rules say 500 steps, but its test makes 5,000
/// changes and undoes every one of them, so the history holds that many; the room still bounds the memory.
const STEPS: usize = 5_000;
const ROOM: usize = 16 << 20;
/// The highest a cell can be, as the heights of a map are read.
const MOST_HIGH: u8 = 35;

/// A box of cells, both ends in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cells { pub from: [i32; 2], pub to: [i32; 2] }

impl Cells {
    /// The box between two corners, whichever way round they are given.
    pub fn new(from: [i32; 2], to: [i32; 2]) -> Cells {
        Cells { from: [from[0].min(to[0]), from[1].min(to[1])], to: [from[0].max(to[0]), from[1].max(to[1])] }
    }

    /// Whether a cell is in the box.
    pub fn holds(&self, [col, row]: [i32; 2]) -> bool { self.from[0] <= col && col <= self.to[0] && self.from[1] <= row && row <= self.to[1] }

    /// Its cells, row by row.
    pub fn iter(&self) -> impl Iterator<Item = [i32; 2]> {
        let (from, to) = (self.from, self.to);
        (from[1]..=to[1]).flat_map(move |row| (from[0]..=to[0]).map(move |col| [col, row]))
    }

    /// The box of both together.
    fn or(self, other: Cells) -> Cells {
        Cells { from: [self.from[0].min(other.from[0]), self.from[1].min(other.from[1])], to: [self.to[0].max(other.to[0]), self.to[1].max(other.to[1])] }
    }

    /// The part of the box that is on the map, or None when none of it is.
    fn inside(&self, map: &Map) -> Option<Cells> {
        let [cols, rows] = map.size.map(|n| n as i32);
        let box_ = Cells { from: [self.from[0].max(0), self.from[1].max(0)], to: [self.to[0].min(cols - 1), self.to[1].min(rows - 1)] };
        (box_.from[0] <= box_.to[0] && box_.from[1] <= box_.to[1]).then_some(box_)
    }

    /// The box of a set of cells.
    fn of(cells: &[[i32; 2]]) -> Cells {
        let mut box_ = Cells::new(cells[0], cells[0]);
        for c in cells { box_ = box_.or(Cells::new(*c, *c)) }
        box_
    }
}

/// Cells run-length packed: a value and how many cells in a row have it, row by row over a box.
#[derive(Clone, Debug, PartialEq)]
struct Runs<T> { runs: Vec<(T, u32)> }

impl<T: Copy + PartialEq> Runs<T> {
    /// Packs values taken row by row from a box.
    fn new(values: impl IntoIterator<Item = T>) -> Runs<T> {
        let mut runs: Vec<(T, u32)> = vec![];
        for v in values {
            match runs.last_mut() { Some(last) if last.0 == v => last.1 += 1, _ => runs.push((v, 1)) }
        }
        Runs { runs }
    }

    /// The room it takes, counted so that the history can be kept within its room.
    fn bytes(&self) -> usize { self.runs.len() * (std::mem::size_of::<T>() + 4) + 64 }

    /// Puts the runs into the cells of a box, row by row. `cells` are all of a layer's cells or all of the heights,
    /// and `cols` is how many columns the map has. A cell past the end, after a map has been made smaller, is left
    /// alone; the undo of that making smaller puts the whole map back.
    fn put(self, cells: &mut [T], cols: usize, box_: Cells) {
        let width = (box_.to[0] - box_.from[0] + 1) as usize;
        let mut i = 0;
        for (v, n) in self.runs {
            for _ in 0..n {
                let (col, row) = (box_.from[0] + (i % width) as i32, box_.from[1] + (i / width) as i32);
                let place = row as usize * cols + col as usize;
                if place < cells.len() { cells[place] = v; }
                i += 1;
            }
        }
    }
}

/// What can be asked of the editor, as JSON: {"do": "paint", "layer": "ground", "cells": [[3, 2]], "tile": "water"}.
/// All cells are `[col, row]`.
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "do", rename_all = "snake_case", deny_unknown_fields)]
pub enum Change {
    /// Puts a tile in cells. No tile clears them.
    Paint { layer: String, cells: Vec<[i32; 2]>, tile: Option<String> },
    /// Puts a tile in the cells of a line between two cells, each touching the next by its sides.
    Line { layer: String, from: [i32; 2], to: [i32; 2], tile: Option<String> },
    /// Puts a tile in a box of cells, all of it, or only its edge with `outline`.
    Box { layer: String, from: [i32; 2], to: [i32; 2], tile: Option<String>, #[serde(default)] outline: bool },
    /// Puts a tile over everything that touches a cell and has the same tile, by its four sides. With `everywhere`,
    /// over all of the map that has the same tile.
    Fill { layer: String, at: [i32; 2], tile: Option<String>, #[serde(default)] everywhere: bool },
    /// Raises or lowers cells by a number of steps, `by`, or makes them a height, `to`. One of the two. 0 to 35.
    Height { cells: Vec<[i32; 2]>, by: Option<i32>, to: Option<u8> },
    /// Makes all of a box of cells as high as its first cell.
    Level { from: [i32; 2], to: [i32; 2] },
    /// Clears the cells of a box in a layer.
    Clear { layer: String, from: [i32; 2], to: [i32; 2] },
    /// Makes the map another size, with the old map at a place in it. What falls outside is lost.
    Resize { size: [u32; 2], at: [i32; 2] },
    /// Adds an empty layer at the top.
    AddLayer { name: String },
    RemoveLayer { layer: String },
    /// Gives a layer another name. Its id stays.
    RenameLayer { layer: String, name: String },
    /// Moves a layer to another place in the list, 0 for the bottom one.
    MoveLayer { layer: String, to: usize },
    /// Hides, shows, locks or unlocks a layer. What is left out stays.
    LayerFlags { layer: String, hidden: Option<bool>, locked: Option<bool> },
    SetView { kind: Look, size: [f32; 2], up: f32 },
    /// Gives a tile another name, in every legend.
    RenameTile { from: String, to: String },
}

/// One change, and what it touched before and after. Undo puts the first back, redo the last.
#[derive(Clone, Debug)]
enum Step {
    /// The cells of one layer in a box: what they were and what they are, run-length packed. `legend` are the entries
    /// the paint added to the layer's legend, so undo takes them away and redo puts them back.
    Cells { layer: usize, box_: Cells, legend: Vec<(char, String)>, before: Runs<u16>, after: Runs<u16> },
    /// The heights of a box of cells, run-length packed.
    Heights { box_: Cells, before: Runs<u8>, after: Runs<u8> },
    View { was: View, now: View },
    /// What the layers became and what they were before, for each layer the change touched.
    Layers(Vec<LayerChange>),
    /// A tile's new name, and the places in the legends where its old name was: the layer, the place, the old name.
    Tile { to: String, places: Vec<(usize, usize, String)> },
    /// The whole map before a resize, and the resize itself, since every cell of it moves.
    Whole { was: Box<Map>, size: [u32; 2], at: [i32; 2] },
    /// The steps of a stroke, as one.
    Stroke(Vec<Step>),
}

/// One layer as a change left it, with what it was before.
#[derive(Clone, Debug)]
enum LayerChange {
    Added { at: usize, layer: Layer },
    Removed { at: usize, layer: Layer },
    /// The old name, or none where it had none, and the new one.
    Renamed { at: usize, was: Option<String>, now: String },
    /// Where the layer is now and where it was before, so undo puts it back.
    Moved { to: usize, from: usize },
    Flags { at: usize, was: (bool, bool), now: (bool, bool) },
}

impl Step {
    fn bytes(&self) -> usize {
        match self {
            Step::Cells { before, after, .. } => before.bytes() + after.bytes() + 64,
            Step::Heights { before, after, .. } => before.bytes() + after.bytes() + 64,
            Step::View { .. } => 2 * std::mem::size_of::<View>() + 64,
            Step::Layers(all) => all.len() * 256 + all.iter().map(|c| match c {
                LayerChange::Added { layer, .. } | LayerChange::Removed { layer, .. } => layer.cells().len() * 2,
                LayerChange::Renamed { was, now, .. } => was.as_ref().map_or(0, |w| w.len()) + now.len(),
                _ => 0,
            }).sum::<usize>(),
            Step::Tile { to, places } => to.len() + places.len() * 64 + places.iter().map(|(_, _, was)| was.len()).sum::<usize>(),
            Step::Whole { was, .. } => was.size[0] as usize * was.size[1] as usize * 4 + was.layers.iter().map(|l| l.cells().len() * 2).sum::<usize>() + 1024,
            Step::Stroke(steps) => steps.iter().map(Step::bytes).sum::<usize>() + 64,
        }
    }

    /// Puts the map as it was before this change.
    fn undo(&self, map: &mut Map) {
        match self {
            Step::Cells { layer, box_, legend, before, .. } => {
                let cols = map.size[0] as usize;
                if !legend.is_empty() { let n = map.layers[*layer].legend().len(); map.layers[*layer].legend_mut().truncate(n - legend.len()); }
                before.clone().put(map.layers[*layer].cells_mut(), cols, *box_)
            }
            Step::Heights { box_, before, .. } => { let cols = map.size[0] as usize; before.clone().put(map.heights_mut(), cols, *box_) },
            Step::View { was, .. } => map.view = *was,
            Step::Layers(all) => for c in all.iter().rev() {
                match c {
                    LayerChange::Added { at, .. } => { map.layers.remove(*at); }
                    LayerChange::Removed { at, layer } => { map.layers.insert(*at, layer.clone()); }
                    LayerChange::Renamed { at, was, .. } => { map.layers[*at].name = was.clone(); }
                    LayerChange::Moved { to, from } => { let layer = map.layers.remove(*to); map.layers.insert(*from, layer); }
                    LayerChange::Flags { at, was, .. } => { let l = &mut map.layers[*at]; l.hidden = was.0; l.locked = was.1; }
                }
            },
            Step::Tile { places, .. } => for (layer, at, was) in places { if let Some(entry) = map.layers[*layer].legend_mut().get_mut(*at) { entry.1 = was.clone(); } }
            Step::Whole { was, .. } => { *map = (**was).clone(); }
            Step::Stroke(steps) => for step in steps.iter().rev() { step.undo(map); }
        }
    }

    /// Puts the map as it is after this change.
    fn redo(&self, map: &mut Map) {
        match self {
            Step::Cells { layer, box_, legend, after, .. } => {
                let cols = map.size[0] as usize;
                if !legend.is_empty() { map.layers[*layer].legend_mut().extend(legend.iter().cloned()); }
                after.clone().put(map.layers[*layer].cells_mut(), cols, *box_)
            }
            Step::Heights { box_, after, .. } => { let cols = map.size[0] as usize; after.clone().put(map.heights_mut(), cols, *box_) },
            Step::View { now, .. } => map.view = *now,
            Step::Layers(all) => for c in all {
                match c {
                    LayerChange::Added { at, layer } => { map.layers.insert(*at, layer.clone()); }
                    LayerChange::Removed { at, .. } => { map.layers.remove(*at); }
                    LayerChange::Renamed { at, now, .. } => { map.layers[*at].name = Some(now.clone()); }
                    LayerChange::Moved { to, from } => { let layer = map.layers.remove(*from); map.layers.insert(*to, layer); }
                    LayerChange::Flags { at, now, .. } => { let l = &mut map.layers[*at]; l.hidden = now.0; l.locked = now.1; }
                }
            },
            Step::Tile { to, places } => for (layer, at, _) in places { if let Some(entry) = map.layers[*layer].legend_mut().get_mut(*at) { entry.1 = to.clone(); } }
            Step::Whole { was, size, at, .. } => { *map = resize(was, *size, *at); }
            Step::Stroke(steps) => for step in steps { step.redo(map); }
        }
    }
}

/// The map with the old one at a place in a new one of the new size. What falls outside is lost.
fn resize(was: &Map, size: [u32; 2], at: [i32; 2]) -> Map {
    let (cols, rows) = (was.size[0], was.size[1]);
    let cells = size[0] as usize * size[1] as usize;
    let mut out = was.clone();
    out.size = size;
    *out.heights_mut() = vec![0; cells];
    for l in out.layers.iter_mut() { *l.cells_mut() = vec![0; cells]; }
    for (row, col) in (0..rows).flat_map(|r| (0..cols).map(move |c| (r, c))) {
        // Where the old cell goes in the new map, when it is on it.
        let (x, y) = (col as i32 + at[0], row as i32 + at[1]);
        if !(0..size[0] as i32).contains(&x) || !(0..size[1] as i32).contains(&y) { continue }
        let (from, to) = (row as usize * cols as usize + col as usize, y as usize * size[0] as usize + x as usize);
        out.heights_mut()[to] = was.heights()[from];
        for (l, new) in out.layers.iter_mut().zip(was.layers.iter()) { l.cells_mut()[to] = new.cells()[from]; }
    }
    // Objects move with the map; the ones that fall outside are lost.
    for o in out.objects.iter_mut() { o.at[0] += at[0] as f32; o.at[1] += at[1] as f32; }
    out.objects.retain(|o| { let pos = o.at.map(|n| n as i64); (0..2).all(|i| (0..size[i] as i64).contains(&pos[i])) });
    out
}

/// What the editor changes a map with, and undoes.
pub struct MapEditor {
    map: Map,
    tiles: Arc<TileSet>,
    /// The steps taken back, oldest first, and those put back again.
    undo: Vec<Step>,
    redo: Vec<Step>,
    /// The room the undo steps take.
    room: usize,
    /// The box of cells changed since it was last asked.
    changed: Option<Cells>,
    /// The stroke begun with `begin` and ended with `end`: its steps, and the boxes of the wide tiles put in it.
    stroke: Option<(Vec<Step>, Vec<Cells>)>,
}

impl MapEditor {
    pub fn new(map: Map, tiles: Arc<TileSet>) -> MapEditor { MapEditor { map, tiles, undo: vec![], redo: vec![], room: 0, changed: None, stroke: None } }

    pub fn map(&self) -> &Map { &self.map }

    /// Makes one change, as one undo step, unless a stroke is open: then it joins the stroke.
    pub fn run(&mut self, c: Change) -> Result<(), String> {
        let step = self.apply(c)?;
        match &mut self.stroke {
            Some((steps, _)) => steps.push(step),
            None => self.keep(vec![step]),
        }
        Ok(())
    }

    /// Begins a stroke: everything until `end` is one undo step.
    pub fn begin(&mut self) { if self.stroke.is_none() { self.stroke = Some((vec![], vec![])) } }

    /// Ends the stroke, as one undo step.
    pub fn end(&mut self) {
        if let Some((steps, _)) = self.stroke.take() && !steps.is_empty() { self.keep(steps) }
    }

    /// Takes the last change back. False when there is none.
    pub fn undo(&mut self) -> bool {
        let Some(step) = self.undo.pop() else { return false };
        step.undo(&mut self.map);
        self.redo.push(step);
        true
    }

    /// Makes a change again that was taken back. False when there is none.
    pub fn redo(&mut self) -> bool {
        let Some(step) = self.redo.pop() else { return false };
        step.redo(&mut self.map);
        self.undo.push(step);
        true
    }

    /// The box of cells changed since it was last asked, and takes that box away. None when nothing changed.
    pub fn take_changed(&mut self) -> Option<Cells> { self.changed.take() }

    /// Keeps steps for undo as one, and clears what can be redone.
    fn keep(&mut self, steps: Vec<Step>) {
        self.redo.clear();
        let step = if steps.len() == 1 { steps.into_iter().next().unwrap() } else { Step::Stroke(steps) };
        // The room added is what the kept step reports, so trimming takes back exactly that.
        self.room += step.bytes();
        self.undo.push(step);
        while (self.undo.len() > STEPS || self.room > ROOM) && !self.undo.is_empty() {
            let old = self.undo.remove(0);
            self.room -= old.bytes();
        }
    }

    /// Notes that cells changed, so that the window knows what to draw anew.
    fn note(&mut self, box_: Cells) { self.changed = Some(match self.changed { Some(was) => was.or(box_), None => box_ }) }

    fn layer(&self, id: &str) -> Result<usize, String> {
        self.map.layers.iter().position(|l| l.id == id).ok_or_else(|| format!("There is no layer \"{id}\"."))
    }

    /// The layer a change draws on, refusing a locked or hidden one in the words of scenes.
    fn open(&self, id: &str) -> Result<usize, String> {
        let at = self.layer(id)?;
        let l = &self.map.layers[at];
        if l.locked { Err(format!("\"{}\" is locked. Unlock it to draw on it.", l.called())) } else if l.hidden { Err(format!("\"{}\" is hidden. Show it to draw on it.", l.called())) } else { Ok(at) }
    }

    /// Makes one change and gives its undo step. Nothing is changed when it is refused.
    fn apply(&mut self, c: Change) -> Result<Step, String> {
        match c {
            Change::Paint { layer, cells, tile } => {
                let at = self.open(&layer)?;
                let cells: Vec<_> = cells.into_iter().filter(|c| self.map.holds(c[0], c[1])).collect();
                if cells.is_empty() { return Err("There is nothing to paint.".into()) }
                self.paint_or_clear(at, &cells, tile.as_deref())
            }
            Change::Line { layer, from, to, tile } => {
                let at = self.open(&layer)?;
                let cells: Vec<_> = shapes::line(from, to).into_iter().filter(|c| self.map.holds(c[0], c[1])).collect();
                if cells.is_empty() { return Err("There is nothing to paint.".into()) }
                self.paint_or_clear(at, &cells, tile.as_deref())
            }
            Change::Box { layer, from, to, tile, outline } => {
                let at = self.open(&layer)?;
                let cells: Vec<_> = shapes::box_of(from, to, outline).into_iter().filter(|c| self.map.holds(c[0], c[1])).collect();
                if cells.is_empty() { return Err("There is nothing to paint.".into()) }
                self.paint_or_clear(at, &cells, tile.as_deref())
            }
            Change::Fill { layer, at: start, tile, everywhere } => {
                let at = self.open(&layer)?;
                if !self.map.holds(start[0], start[1]) { return Err("There is nothing to fill.".into()) }
                let cells = self.same_cells(at, start, everywhere);
                if cells.is_empty() { return Err("There is nothing to fill.".into()) }
                self.paint_or_clear(at, &cells, tile.as_deref())
            }
            Change::Height { cells, by, to } => {
                let (by, to) = match (by, to) {
                    (Some(by), None) => (Some(by), None),
                    (None, Some(to)) => (None, Some(to)),
                    _ => return Err("Height wants by or to, not both.".into()),
                };
                if let Some(to) = to.filter(|h| *h > MOST_HIGH) { return Err(format!("Heights are 0 to {MOST_HIGH}, and {to} is more.")) }
                let cells: Vec<_> = cells.into_iter().filter(|c| self.map.holds(c[0], c[1])).collect();
                if cells.is_empty() { return Err("There are no cells to change.".into()) }
                // The box of the cells, and the heights before and after over that box, row by row, so undo and redo
                // put them back where they came from. A cell of the box not in the change keeps its height.
                let box_ = Cells::of(&cells);
                let width = (box_.to[0] - box_.from[0] + 1) as usize;
                let before: Vec<u8> = box_.iter().map(|c| self.map.height(c[0], c[1])).collect();
                let mut after = before.clone();
                for c in &cells {
                    let h = match by {
                        Some(by) => (self.map.height(c[0], c[1]) as i32 + by).clamp(0, MOST_HIGH as i32) as u8,
                        None => to.unwrap(),
                    };
                    after[(c[1] - box_.from[1]) as usize * width + (c[0] - box_.from[0]) as usize] = h;
                }
                if before == after { return Err("Nothing would change.".into()) }
                let cols = self.map.size[0] as usize;
                for c in &cells {
                    let h = after[(c[1] - box_.from[1]) as usize * width + (c[0] - box_.from[0]) as usize];
                    let p = c[1] as usize * cols + c[0] as usize;
                    self.map.heights_mut()[p] = h;
                }
                self.note(box_);
                Ok(Step::Heights { box_, before: Runs::new(before), after: Runs::new(after) })
            }
            Change::Level { from, to } => {
                let Some(box_) = Cells::new(from, to).inside(&self.map) else { return Err("There are no cells to change.".into()) };
                let cells: Vec<_> = box_.iter().collect();
                let Some(first) = cells.first() else { return Err("There are no cells to change.".into()) };
                let high = self.map.height(first[0], first[1]);
                let before: Vec<u8> = cells.iter().map(|c| self.map.height(c[0], c[1])).collect();
                if before.iter().all(|h| *h == high) { return Err("Nothing would change.".into()) }
                let after = vec![high; before.len()];
                let cols = self.map.size[0] as usize;
                for (c, h) in cells.iter().zip(&after) { let p = c[1] as usize * cols + c[0] as usize; self.map.heights_mut()[p] = *h; }
                self.note(box_);
                Ok(Step::Heights { box_, before: Runs::new(before), after: Runs::new(after) })
            }
            Change::Clear { layer, from, to } => {
                let at = self.open(&layer)?;
                let Some(box_) = Cells::new(from, to).inside(&self.map) else { return Err("There is nothing to clear.".into()) };
                let cells: Vec<_> = box_.iter().collect();
                self.clear_tiles(at, &cells)
            }
            Change::Resize { size, at } => {
                if size[0] == 0 || size[1] == 0 || [size[0], size[1]].iter().any(|n| *n > MAX_SIDE as u32) {
                    return Err(format!("The map has to be columns and rows, such as [8, 5], each from 1 to {MAX_SIDE}."))
                }
                if size[0] as usize * size[1] as usize * self.map.layers.len().max(1) > MAX_CELLS {
                    return Err(format!("{} layers of {} by {} are more than {MAX_CELLS} cells. Make the map smaller, or use fewer layers.", self.map.layers.len(), size[0], size[1]))
                }
                let was = Box::new(self.map.clone());
                self.map = resize(&self.map, size, at);
                self.note(Cells { from: [0, 0], to: [size[0] as i32 - 1, size[1] as i32 - 1] });
                Ok(Step::Whole { was, size, at })
            }
            Change::AddLayer { name } => {
                let name = name.trim();
                if name.is_empty() { return Err("A layer needs a name.".into()) }
                if self.map.layers.len() >= MAX_LAYERS { return Err(format!("The map has {} layers. It can have {MAX_LAYERS}.", self.map.layers.len())) }
                let id = self.free_id();
                let cells = self.map.size[0] as usize * self.map.size[1] as usize;
                let layer = Layer::empty(id, Some(name.into()), cells);
                let at = self.map.layers.len();
                self.map.layers.push(layer);
                Ok(Step::Layers(vec![LayerChange::Added { at, layer: self.map.layers[at].clone() }]))
            }
            Change::RemoveLayer { layer } => {
                let at = self.layer(&layer)?;
                if self.map.layers.len() == 1 { return Err("A map needs at least one layer.".into()) }
                let removed = self.map.layers.remove(at);
                self.note(Cells { from: [0, 0], to: [self.map.size[0] as i32 - 1, self.map.size[1] as i32 - 1] });
                Ok(Step::Layers(vec![LayerChange::Removed { at, layer: removed }]))
            }
            Change::RenameLayer { layer, name } => {
                let at = self.layer(&layer)?;
                let name = name.trim();
                if name.is_empty() { return Err("A layer needs a name.".into()) }
                let was = self.map.layers[at].name.clone();
                let now = name.to_string();
                self.map.layers[at].name = Some(now.clone());
                Ok(Step::Layers(vec![LayerChange::Renamed { at, was, now }]))
            }
            Change::MoveLayer { layer, to } => {
                let at = self.layer(&layer)?;
                let to = to.min(self.map.layers.len() - 1);
                if at == to { return Err("Nothing would change.".into()) }
                let layer = self.map.layers.remove(at);
                self.map.layers.insert(to, layer);
                Ok(Step::Layers(vec![LayerChange::Moved { to, from: at }]))
            }
            Change::LayerFlags { layer, hidden, locked } => {
                let at = self.layer(&layer)?;
                let l = &mut self.map.layers[at];
                let (was_hidden, was_locked) = (l.hidden, l.locked);
                l.hidden = hidden.unwrap_or(l.hidden);
                l.locked = locked.unwrap_or(l.locked);
                if (was_hidden, was_locked) == (l.hidden, l.locked) { return Err("Nothing would change.".into()) }
                Ok(Step::Layers(vec![LayerChange::Flags { at, was: (was_hidden, was_locked), now: (l.hidden, l.locked) }]))
            }
            Change::SetView { kind, size, up } => {
                if !size[0].is_finite() || !size[1].is_finite() || !(1.0..=4096.0).contains(&size[0]) || !(1.0..=4096.0).contains(&size[1]) {
                    return Err("The view: size has to be the width and height of a tile, such as [64, 32], each from 1 to 4096.".into())
                }
                if !up.is_finite() || !(0.0..=4096.0).contains(&up) { return Err("The view: up has to be a number from 0 to 4096.".into()) }
                let was = self.map.view;
                self.map.view = View { kind, size, up };
                Ok(Step::View { was, now: self.map.view })
            }
            Change::RenameTile { from, to } => {
                if !valid_name(&to) { return Err(format!("\"{to}\" is not a tile's name. A name has only letters, digits and dashes.")) }
                let mut places = vec![];
                for (li, l) in self.map.layers.iter().enumerate() {
                    for (pi, (_, name)) in l.legend().iter().enumerate() { if name == &from { places.push((li, pi, name.clone())) } }
                }
                if places.is_empty() { return Err(format!("No layer has a tile named {from}.")) }
                for (li, pi, _) in &places { self.map.layers[*li].legend_mut()[*pi].1 = to.clone(); }
                Ok(Step::Tile { to, places })
            }
        }
    }

    /// Puts a tile in each of the cells, as one undo step. Each cell is the first cell of the tile.
    /// Puts a tile in the cells, or clears them when there is no tile, as `clear` does.
    fn paint_or_clear(&mut self, at: usize, cells: &[[i32; 2]], tile: Option<&str>) -> Result<Step, String> {
        match tile {
            Some(name) => self.put_tiles(at, cells, Some(name)),
            None => self.clear_tiles(at, cells),
        }
    }

    fn put_tiles(&mut self, at: usize, cells: &[[i32; 2]], tile: Option<&str>) -> Result<Step, String> {
        let wide = tile.and_then(|name| self.tiles.get(name)).filter(|t| t.covers != [1, 1]).map(|t| t.covers).unwrap_or([1, 1]);
        // A wide tile is refused when it would stick out of the map, or would touch one put before in this stroke.
        if let Some(name) = tile && wide != [1, 1] {
            for c in cells {
                if c[0] + wide[0] as i32 > self.map.size[0] as i32 || c[1] + wide[1] as i32 > self.map.size[1] as i32 {
                    return Err(format!("The {name} is {} by {} and does not fit here.", wide[0], wide[1]))
                }
            }
            if let Some((_, put)) = &self.stroke {
                for c in cells {
                    let here = Cells::new(*c, [c[0] + wide[0] as i32 - 1, c[1] + wide[1] as i32 - 1]);
                    // A tile touches another when its box is on it or right against it, a cell away at most.
                    if put.iter().any(|was| here.from[0] <= was.to[0] + 1 && was.from[0] <= here.to[0] + 1 && here.from[1] <= was.to[1] + 1 && was.from[1] <= here.to[1] + 1) {
                        return Err(format!("The {name} would touch one put before in this stroke."))
                    }
                }
            }
        }
        // The cells of every tile the new ones touch, so none is left half under. Clearing any cell of a wide tile
        // takes the whole tile, so each is cleared by its first cell. When no tile of the layer is wide and the new
        // tile is not either, every cell is simply put over, and there is nothing to clear.
        let mut clear: Vec<[i32; 2]> = vec![];
        let most = self.most_covers(at);
        if most != [1, 1] || wide != [1, 1] {
            let mut seen: HashSet<[i32; 2]> = HashSet::new();
            for c in cells {
                for dy in 0..wide[1] {
                    for dx in 0..wide[0] {
                        let cell = [c[0] + dx as i32, c[1] + dy as i32];
                        if let Some((anchor, [w, h])) = self.tile_over(at, cell, most) && seen.insert(anchor) {
                            for yy in 0..h { for xx in 0..w { clear.push([anchor[0] + xx as i32, anchor[1] + yy as i32]); } }
                        }
                    }
                }
            }
        }
        // The box of everything the change touches: the cells painted and the cells of the tiles cleared away, cut to
        // the map, so undo and redo touch the very cells the change did.
        let mut box_ = Cells::of(cells);
        for c in &clear { box_ = box_.or(Cells::new(*c, *c)) }
        let Some(box_) = box_.inside(&self.map) else { return Err("There is nothing to paint.".into()) };
        // The legend first, so the sign is there; then the cells.
        let legend_at = self.map.layers[at].legend().len();
        if let Some(name) = tile { self.add_to_legend(at, name) }
        let legend: Vec<(char, String)> = self.map.layers[at].legend()[legend_at..].to_vec();
        let sign = tile.and_then(|name| self.sign_for(at, name));
        let cols = self.map.size[0] as usize;
        let before = read(&self.map, at, box_);
        let clear_places: Vec<usize> = clear.iter().filter(|[col, row]| self.map.holds(*col, *row)).map(|[col, row]| *row as usize * cols + *col as usize).collect();
        let cell_places: Vec<usize> = cells.iter().map(|[col, row]| *row as usize * cols + *col as usize).collect();
        let l = &mut self.map.layers[at];
        for p in &clear_places { l.cells_mut()[*p] = 0; }
        if let Some(sign) = sign { for p in &cell_places { l.cells_mut()[*p] = sign; } }
        if let Some((_, put)) = &mut self.stroke && wide != [1, 1] {
            for c in cells { put.push(Cells::new(*c, [c[0] + wide[0] as i32 - 1, c[1] + wide[1] as i32 - 1])) }
        }
        let after = read(&self.map, at, box_);
        if before != after { self.note(box_); }
        Ok(Step::Cells { layer: at, box_, legend, before: Runs::new(before), after: Runs::new(after) })
    }

    /// Clears each of the cells, taking whole wide tiles away, as one undo step.
    fn clear_tiles(&mut self, at: usize, cells: &[[i32; 2]]) -> Result<Step, String> {
        let mut clear: Vec<[i32; 2]> = vec![];
        let mut seen: HashSet<[i32; 2]> = HashSet::new();
        let most = self.most_covers(at);
        for c in cells {
            if let Some((anchor, [w, h])) = self.tile_over(at, *c, most) && seen.insert(anchor) {
                for yy in 0..h { for xx in 0..w { clear.push([anchor[0] + xx as i32, anchor[1] + yy as i32]); } }
            }
        }
        let mut box_ = Cells::of(cells);
        for c in &clear { box_ = box_.or(Cells::new(*c, *c)) }
        let Some(box_) = box_.inside(&self.map) else { return Err("There is nothing to clear.".into()) };
        let cols = self.map.size[0] as usize;
        let before = read(&self.map, at, box_);
        let clear_places: Vec<usize> = clear.iter().filter(|[col, row]| self.map.holds(*col, *row)).map(|[col, row]| *row as usize * cols + *col as usize).collect();
        let l = &mut self.map.layers[at];
        for p in &clear_places { l.cells_mut()[*p] = 0; }
        let after = read(&self.map, at, box_);
        if before != after { self.note(box_); }
        Ok(Step::Cells { layer: at, box_, legend: vec![], before: Runs::new(before), after: Runs::new(after) })
    }

    /// The most columns and rows any tile of a layer's legend covers, so a search to the west and north is bounded.
    fn most_covers(&self, at: usize) -> [u32; 2] {
        self.map.layers[at].legend().iter().filter_map(|(_, n)| self.tiles.get(n)).map(|t| t.covers).fold([1, 1], |most, c| [0, 1].map(|i| c[i].max(most[i])))
    }

    /// The tile over a cell, as its first cell and how many cells it covers. A wide one stands at its first cell, so
    /// it is looked for to the west and north, as in `reach`.
    fn tile_over(&self, at: usize, [col, row]: [i32; 2], most: [u32; 2]) -> Option<([i32; 2], [u32; 2])> {
        let l = &self.map.layers[at];
        (0..(most[1] as i32).min(row + 1)).find_map(|y| (0..(most[0] as i32).min(col + 1)).find_map(|x| {
            let place = (row - y) as usize * self.map.size[0] as usize + (col - x) as usize;
            let name = l.sign(place).and_then(|i| l.legend().get(i)).map(|e| &e.1)?;
            let t = self.tiles.get(name)?;
            (t.covers[0] > x as u32 && t.covers[1] > y as u32).then(|| ([col - x, row - y], t.covers))
        }))
    }

    /// The sign a tile takes in a layer's legend, when it is there.
    fn sign_for(&self, at: usize, name: &str) -> Option<u16> {
        self.map.layers[at].legend().iter().position(|(_, n)| n == name).map(|i| i as u16 + 1)
    }

    /// Puts a tile in a layer's legend when it is not there. The character is the tile's letter from the tile set when
    /// it is free, else the next free one: letters first, then digits, then other printable ones.
    fn add_to_legend(&mut self, at: usize, name: &str) {
        if self.sign_for(at, name).is_some() { return }
        let used: Vec<char> = self.map.layers[at].legend().iter().map(|(c, _)| *c).collect();
        let free = |c: char| lettered(c) && !used.contains(&c);
        let letter = self.tiles.get(name).and_then(|t| t.letter).filter(|c| free(*c))
            .or_else(|| ('a'..='z').chain('A'..='Z').chain('0'..='9').chain('!'..='~').find(|c| free(*c)))
            .expect("a legend has more than 65535 characters");
        self.map.layers[at].legend_mut().push((letter, name.into()));
    }

    /// The cells that have the same tile as one, touching it by their sides, or all of the map with `everywhere`.
    fn same_cells(&self, at: usize, start: [i32; 2], everywhere: bool) -> Vec<[i32; 2]> {
        let here = self.map.layers[at].cells()[place(&self.map, start)];
        let [cols, rows] = self.map.size;
        let mut out = vec![];
        if everywhere {
            out = (0..rows).flat_map(|r| (0..cols).map(move |c| [c as i32, r as i32])).filter(|c| self.map.layers[at].cells()[place(&self.map, *c)] == here).collect();
        } else {
            let mut seen = vec![false; (cols * rows) as usize];
            let mut stack = vec![start];
            while let Some(c) = stack.pop() {
                let place = place(&self.map, c);
                if seen[place] || self.map.layers[at].cells()[place] != here { continue }
                seen[place] = true;
                out.push(c);
                for (x, y) in [(c[0] - 1, c[1]), (c[0] + 1, c[1]), (c[0], c[1] - 1), (c[0], c[1] + 1)] {
                    if self.map.holds(x, y) { stack.push([x, y]) }
                }
            }
        }
        out
    }

    /// An id no layer has, so two layers never match by accident.
    fn free_id(&self) -> String {
        let used: Vec<&str> = self.map.layers.iter().map(|l| l.id.as_str()).collect();
        let n = (1..).find(|n| !used.contains(&format!("layer-{n}").as_str())).unwrap_or(1);
        format!("layer-{n}")
    }
}

/// Whether a name can stand for a tile: letters, digits and dashes.
fn valid_name(name: &str) -> bool { !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '-') }

/// The cells of a box, row by row.
fn read(map: &Map, at: usize, box_: Cells) -> Vec<u16> {
    let l = &map.layers[at];
    let cols = map.size[0] as usize;
    box_.iter().map(|[col, row]| l.cells()[row as usize * cols + col as usize]).collect()
}

/// The place of a cell in the cells of the whole map.
fn place(map: &Map, [col, row]: [i32; 2]) -> usize { row as usize * map.size[0] as usize + col as usize }
