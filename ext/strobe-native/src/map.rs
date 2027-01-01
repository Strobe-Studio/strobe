//! Maps to look at and to edit: strobe-core's Look for each one that is open, the editor that changes them, and the view
//! that draws both. The editor's state stays here, behind these few calls; only what the window needs to draw and to
//! know what it may do crosses the door, never rows of cells.
//!
//! Props: path, ratio, and the editor's pointer, grid, overlay, layer, tool, tile and selection, which ask for a new
//! picture. Revision only asks for one too.
use crate::stage::{Sheet, around};
use lyon::math::point;
use lyon::path::Path;
use nsh_core::JsonValue;
use nsh_gpu::{GpuFrame, GpuRenderer};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};
use strobe_core::{Project, look::Look, maps::MapFile};
use strobe_player::Painter;

static MAPS: Mutex<Option<HashMap<String, Look>>> = Mutex::new(None);
fn maps() -> MutexGuard<'static, Option<HashMap<String, Look>>> { MAPS.lock().unwrap_or_else(|e| e.into_inner()) }

/// The maps being edited. Their state stays here; the window is told only what it needs to draw and to act.
static EDITORS: Mutex<Option<HashMap<String, MapFile>>> = Mutex::new(None);
fn editors() -> MutexGuard<'static, Option<HashMap<String, MapFile>>> { EDITORS.lock().unwrap_or_else(|e| e.into_inner()) }

/// Another project: how the maps of the one before were looked at and edited is forgotten.
pub fn enter() { *maps() = None; *editors() = None; }
pub fn close(path: &str) { if let Some(m) = maps().as_mut() { m.remove(path); } }

/// Forgets the editor of a map. Refuses while it has changes that are not saved, so that nothing is lost.
pub fn close_editor(path: &str) -> Result<(), String> {
    let mut all = editors();
    let all = all.as_mut().ok_or(CLOSED)?;
    if let Some(f) = all.get(path) { if f.dirty() { return Err(format!("{} has changes that are not saved. Save it first.", f.path())) } }
    all.remove(path);
    Ok(())
}

/// What to show of a map, read again when its files have changed. With `only_new` nothing when they have not.
pub fn state(p: &Project, path: &str, only_new: bool) -> Option<Value> {
    let mut all = maps();
    let all = all.get_or_insert_default();
    let new = match all.get_mut(path) { Some(l) => l.refresh(), None => { all.insert(path.into(), Look::open(p, path)); true } };
    if only_new && !new { None } else { all.get(path).map(Look::state) }
}

const CLOSED: &str = "This map is not open.";
pub fn act(path: &str, ask: &str) -> Result<Value, String> {
    let ask = serde_json::from_str(ask).map_err(|e| e.to_string())?;
    let mut all = maps();
    let l = all.as_mut().and_then(|m| m.get_mut(path)).ok_or(CLOSED)?;
    l.run(ask);
    Ok(l.state())
}
pub fn at(path: &str, x: f32, y: f32) -> Value { maps().as_ref().and_then(|m| Some(m.get(path)?.at([x, y]))).unwrap_or(Value::Null) }

/// The editor of a map, opened if it is not, and its state. A change the file took outside is taken in first, so that
/// a conflict with work unsaved is seen; a file that cannot be read leaves the editor as it was.
pub fn edit_state(p: &Project, path: &str) -> Result<Value, String> {
    let mut all = editors();
    let all = all.get_or_insert_default();
    if !all.contains_key(path) { all.insert(path.into(), MapFile::open(p, path)?); }
    let f = all.get_mut(path).ok_or(CLOSED)?;
    let _ = f.refresh();
    sync(path, f);
    Ok(f.state())
}

/// Runs one command of the editor and answers with the state of the map. See MapCommand in maps.rs of strobe-core.
pub fn edit_do(p: &Project, path: &str, command: &str) -> Result<Value, String> {
    let command = serde_json::from_str(command).map_err(|e| e.to_string())?;
    let mut all = editors();
    let all = all.get_or_insert_default();
    if !all.contains_key(path) { all.insert(path.into(), MapFile::open(p, path)?); }
    {
        let f = all.get_mut(path).ok_or(CLOSED)?;
        sync(path, f);
    }
    let f = all.get_mut(path).ok_or(CLOSED)?;
    f.run(command)?;
    // The view that draws it follows, so that drawing and picking agree.
    if let Some(l) = maps().as_ref().and_then(|m| m.get(path)) {
        let (middle, zoom) = l.seen(f.room());
        f.set_view(middle, zoom);
    }
    Ok(f.state())
}

/// Puts the editor's view where the one that draws it is, so that picking and drawing agree, unless the editor has
/// moved the view itself since.
fn sync(path: &str, f: &mut MapFile) {
    if let Some(l) = maps().as_ref().and_then(|m| m.get(path)) {
        let (middle, zoom) = l.seen(f.room());
        let (m, z) = f.view_now();
        if (m[0] - middle[0]).abs() > 1e-3 || (m[1] - middle[1]).abs() > 1e-3 || (z - zoom).abs() > 1e-4 { f.set_view(middle, zoom); }
    }
}

// ---- What is drawn over the map ----

/// The accent of the window, in the editor's ink.
const ACCENT: [f32; 4] = [59.0 / 255.0, 130.0 / 255.0, 246.0 / 255.0, 1.0];
const RED: [f32; 4] = [239.0 / 255.0, 68.0 / 255.0, 68.0 / 255.0, 89.0 / 255.0];
const YELLOW: [f32; 4] = [250.0 / 255.0, 204.0 / 255.0, 21.0 / 255.0, 0.6];
/// The thin yellow of a note's area, at full strength so the outline reads.
const NOTE: [f32; 4] = [250.0 / 255.0, 204.0 / 255.0, 21.0 / 255.0, 1.0];
const WORDS: [[f32; 4]; 8] = [
    [59.0 / 255.0, 130.0 / 255.0, 246.0 / 255.0, 140.0 / 255.0],
    [249.0 / 255.0, 115.0 / 255.0, 22.0 / 255.0, 140.0 / 255.0],
    [168.0 / 255.0, 85.0 / 255.0, 247.0 / 255.0, 140.0 / 255.0],
    [20.0 / 255.0, 184.0 / 255.0, 166.0 / 255.0, 140.0 / 255.0],
    [236.0 / 255.0, 72.0 / 255.0, 153.0 / 255.0, 140.0 / 255.0],
    [234.0 / 255.0, 179.0 / 255.0, 8.0 / 255.0, 140.0 / 255.0],
    [120.0 / 255.0, 53.0 / 255.0, 15.0 / 255.0, 140.0 / 255.0],
    [71.0 / 255.0, 85.0 / 255.0, 105.0 / 255.0, 140.0 / 255.0],
];
/// The page behind everything, laid over the layers in front while a tool paints under them.
const VEIL: [f32; 4] = [23.0 / 255.0, 24.0 / 255.0, 28.0 / 255.0, 0.55];
/// A tile is drawn with its grid from so many points wide.
const GRID_AT: f32 = 8.0;

pub struct Canvas {
    painter: Painter,
    sheet: Sheet,
    path: String,
    ratio: f32,
    pointer: Option<[i32; 2]>,
    grid: bool,
    overlay: Option<String>,
    layer: Option<String>,
    tool: String,
    tile: Option<String>,
    selection: Option<([i32; 2], [i32; 2])>,
    /// The areas of the notes that stand on this map, as [x, y, w, h] in cells, for thin yellow outlines.
    notes: Vec<[i32; 4]>,
}

impl Canvas {
    pub fn new() -> Self {
        Canvas { painter: Painter::new(), sheet: Sheet::default(), path: String::new(), ratio: 1.0, pointer: None, grid: false, overlay: None, layer: None, tool: String::new(), tile: None, selection: None, notes: Vec::new() }
    }

    /// A closed path through points, in the room's points.
    fn outline(points: &[[f32; 2]]) -> Path {
        let mut b = Path::builder();
        if let Some(first) = points.first() {
            b.begin(point(first[0], first[1]));
            for p in &points[1..] { b.line_to(point(p[0], p[1])); }
            b.end(true);
        }
        b.build()
    }

    /// A line through two points, in the room's points.
    fn line(a: [f32; 2], b: [f32; 2]) -> Path {
        let mut p = Path::builder();
        p.begin(point(a[0], a[1]));
        p.line_to(point(b[0], b[1]));
        p.end(false);
        p.build()
    }

    /// The cells of a selection, from one corner to the other.
    fn cells_of(from: [i32; 2], to: [i32; 2]) -> Vec<[i32; 2]> {
        let (c0, c1) = (from[0].min(to[0]), from[0].max(to[0]));
        let (r0, r1) = (from[1].min(to[1]), from[1].max(to[1]));
        (r0..=r1).flat_map(|r| (c0..=c1).map(move |c| [c, r])).collect()
    }

    /// Draws what is over the map: the grid, the layers in front while painting under them, the overlay, the selection
    /// and the cell under the pointer with the tile in hand.
    fn overlays(&mut self, look: &Look, f: &MapFile, room: [f32; 2]) {
        // The overlay's own settings, read into locals so the painter can be borrowed on its own.
        let (tool, layer, grid, overlay, selection, pointer, tile, notes) =
            (self.tool.clone(), self.layer.clone(), self.grid, self.overlay.clone(), self.selection, self.pointer, self.tile.clone(), self.notes.clone());
        let (middle, zoom) = look.seen(room);
        let map = f.map();
        let view = &map.view;
        let tiles = f.tiles();
        let near = |col: i32, row: i32| {
            let at = view.to_screen(col as f32, row as f32, map.height(col, row) as f32);
            let at = [(at[0] - middle[0]) * zoom + room[0] / 2.0, (at[1] - middle[1]) * zoom + room[1] / 2.0];
            (0..2).all(|i| (-view.size[i] * zoom..room[i] + view.size[i] * zoom).contains(&at[i]))
        };
        let painter = &mut self.painter;

        // The layers in front of the one being painted on, at a third of their strength while a tool paints under them.
        let painting = matches!(tool.as_str(), "pencil" | "box" | "line" | "fill" | "eraser" | "height" | "stamp");
        if painting {
            if let Some(layer) = &layer {
                if let Some(at) = map.layers.iter().position(|l| &l.id == layer) {
                    for i in (at + 1)..map.layers.len() {
                        if map.layers[i].hidden { continue }
                        for col in 0..map.size[0] as i32 {
                            for row in 0..map.size[1] as i32 {
                                if map.get(i, col, row).is_none() || !near(col, row) { continue }
                                let top = top_cells(view, map, middle, zoom, room, col, row);
                                painter.fill(&Self::outline(&top), VEIL);
                            }
                        }
                    }
                }
            }
        }

        // The grid: thin lines on the tops of the cells, following their heights.
        if grid && view.size[0] * zoom >= GRID_AT {
            let ink = [1.0, 1.0, 1.0, 0.12];
            for col in 0..map.size[0] as i32 {
                for row in 0..map.size[1] as i32 {
                    if !near(col, row) { continue }
                    let top = top_cells(view, map, middle, zoom, room, col, row);
                    painter.stroke(&Self::outline(&top), 1.0, ink);
                }
            }
        }

        // The overlay of 922, following each stroke while one paints.
        if let Some(column) = &overlay {
            let what = strobe_map::Overlay::Column(column.clone());
            for (cell, has) in strobe_map::overlay(map, tiles, &what) {
                let [col, row] = cell;
                if !near(col, row) { continue }
                let ink = match has {
                    strobe_map::Seen::No => RED,
                    strobe_map::Seen::Word(n) => WORDS[n.min(WORDS.len() - 1)],
                    strobe_map::Seen::Share(k, _) => [YELLOW[0], YELLOW[1], YELLOW[2], k * 0.6],
                };
                if ink[3] > 0.0 {
                    let top = top_cells(view, map, middle, zoom, room, col, row);
                    painter.fill(&Self::outline(&top), ink);
                }
            }
        }

        // The areas of the notes, as thin yellow outlines: the edge cells of each area, so the area reads as an outline.
        for [x, y, w, h] in &notes {
            for row in 0..*h {
                for col in 0..*w {
                    // Only the edge of the area.
                    if col != 0 && row != 0 && col != *w - 1 && row != *h - 1 { continue }
                    let (c, r) = (x + col, y + row);
                    if !near(c, r) { continue }
                    let top = top_cells(view, map, middle, zoom, room, c, r);
                    painter.stroke(&Self::outline(&top), 1.5, NOTE);
                }
            }
        }

        // The selection, as a dashed outline.
        if let Some((from, to)) = selection {
            for cell in Self::cells_of(from, to) {
                if !near(cell[0], cell[1]) { continue }
                let top = top_cells(view, map, middle, zoom, room, cell[0], cell[1]);
                Self::dashed(painter, &top, ACCENT);
            }
        }

        // The cell under the pointer, and the tile in hand in its place.
        if let Some([col, row]) = pointer {
            if near(col, row) {
                let covers = tile.as_ref().and_then(|t| tiles.get(t)).map_or([1, 1], |t| t.covers);
                let fits = fits(map, col, row, covers);
                let ink = if fits { ACCENT } else { RED };
                for dc in 0..covers[0].max(1) as i32 {
                    for dr in 0..covers[1].max(1) as i32 {
                        let (c, r) = (col + dc, row + dr);
                        if !near(c, r) { continue }
                        let top = top_cells(view, map, middle, zoom, room, c, r);
                        if tile.is_some() { painter.fill(&Self::outline(&top), [ink[0], ink[1], ink[2], 0.5]); }
                        painter.stroke(&Self::outline(&top), 2.0, ink);
                    }
                }
            }
        }

        // The stamp in hand, under the pointer while the stamp tool places it: a translucent fill of each cell it holds.
        if tool == "stamp" {
            if let (Some(hand), Some([col, row])) = (f.hand(), pointer) {
                let ink = [ACCENT[0], ACCENT[1], ACCENT[2], 0.5];
                for dr in 0..hand.size[1] as i32 {
                    for dc in 0..hand.size[0] as i32 {
                        let (c, r) = (col + dc, row + dr);
                        if !near(c, r) { continue }
                        let held = hand.layers.values().any(|rows| {
                            rows.get(dr as usize).and_then(|text| text.chars().nth(dc as usize)).map_or(false, |ch| ch != '.' && ch != ' ')
                        });
                        if !held { continue }
                        let top = top_cells(view, map, middle, zoom, room, c, r);
                        painter.fill(&Self::outline(&top), ink);
                        painter.stroke(&Self::outline(&top), 1.5, [ACCENT[0], ACCENT[1], ACCENT[2], 1.0]);
                    }
                }
            }
        }
    }

    /// Draws the outline of a cell as dashes.
    fn dashed(painter: &mut Painter, top: &[[f32; 2]], ink: [f32; 4]) {
        for i in 0..4 {
            let a = top[i];
            let b = top[(i + 1) % 4];
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let len = (dx * dx + dy * dy).sqrt();
            if len < 1e-3 { continue }
            let (ux, uy) = (dx / len, dy / len);
            let mut t = 0.0;
            let mut on = true;
            while t < len {
                let step = 3.0;
                if on {
                    let end = (t + step).min(len);
                    painter.stroke(&Self::line([a[0] + ux * t, a[1] + uy * t], [a[0] + ux * end, a[1] + uy * end]), 1.5, ink);
                }
                t += step;
                on = !on;
            }
        }
    }
}

/// The four corners of a cell's top, in the room's points.
fn top_cells(view: &strobe_map::View, map: &strobe_map::Map, middle: [f32; 2], zoom: f32, room: [f32; 2], col: i32, row: i32) -> [[f32; 2]; 4] {
    let high = map.height(col, row) as f32;
    view.corners(col, row, high).map(|c| [(c[0] - middle[0]) * zoom + room[0] / 2.0, (c[1] - middle[1]) * zoom + room[1] / 2.0])
}

/// Whether a tile of `covers` stands at a cell without leaving the map.
fn fits(map: &strobe_map::Map, col: i32, row: i32, covers: [u32; 2]) -> bool {
    let [w, h] = map.size.map(|n| n as i32);
    col >= 0 && row >= 0 && col + covers[0] as i32 <= w && row + covers[1] as i32 <= h
}

impl GpuRenderer for Canvas {
    fn set_prop(&mut self, name: &str, value: Option<&JsonValue>) {
        match name {
            "path" => self.path = value.and_then(JsonValue::as_str).unwrap_or_default().into(),
            "ratio" => self.ratio = value.and_then(JsonValue::as_f64).unwrap_or(1.0) as f32,
            "pointer" => self.pointer = value.and_then(JsonValue::as_array).and_then(|a| if a.len() == 2 { Some([a[0].as_i64()? as i32, a[1].as_i64()? as i32]) } else { None }),
            "grid" => self.grid = value.and_then(JsonValue::as_bool).unwrap_or(false),
            "overlay" => self.overlay = value.and_then(JsonValue::as_str).map(str::to_string),
            "layer" => self.layer = value.and_then(JsonValue::as_str).map(str::to_string),
            "tool" => self.tool = value.and_then(JsonValue::as_str).unwrap_or_default().into(),
            "tile" => self.tile = value.and_then(JsonValue::as_str).map(str::to_string),
            "selection" => self.selection = value.and_then(JsonValue::as_array).and_then(|a| {
                if a.len() != 2 { return None }
                let cell = |v: &JsonValue| {
                    let c = v.as_array()?;
                    if c.len() != 2 { return None }
                    Some([c[0].as_i64()? as i32, c[1].as_i64()? as i32])
                };
                match (cell(&a[0]), cell(&a[1])) { (Some(from), Some(to)) => Some((from, to)), _ => None }
            }),
            "notes" => self.notes = value.and_then(JsonValue::as_array).map(|a| a.iter().filter_map(|v| {
                let c = v.as_array()?;
                if c.len() != 4 { return None }
                Some([c[0].as_i64()? as i32, c[1].as_i64()? as i32, c[2].as_i64()? as i32, c[3].as_i64()? as i32])
            }).collect()).unwrap_or_default(),
            _ => {}
        }
    }

    fn render(&mut self, frame: &mut GpuFrame<'_>) {
        let (w, h) = (frame.width().max(1) as f32, frame.height().max(1) as f32);
        let room = [w / self.ratio.max(0.0001), h / self.ratio.max(0.0001)];
        let (seen, edited) = (maps(), editors());
        let look = seen.as_ref().and_then(|m| m.get(&self.path));
        let editor = edited.as_ref().and_then(|m| m.get(&self.path));
        match (look, editor) {
            (Some(l), Some(f)) => {
                l.paint(&mut self.painter, w, h, self.ratio);
                self.overlays(l, f, room);
            }
            (Some(l), None) => l.paint(&mut self.painter, w, h, self.ratio),
            (None, _) => self.painter.begin([0.0, 0.0], 1.0),
        }
        self.sheet.draw(frame, around(), &mut self.painter);
    }
}