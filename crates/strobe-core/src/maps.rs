//! Maps as YAML: read with the line of a mistake, and written so that comments stay. What a map is, and what may stand
//! in one, is in `strobe-map`, which knows no YAML.
use crate::project::{slug, CHANGED, Project};
use crate::scene_text::flow;
use crate::yaml::{self, Change, Node, Wrong};
use serde::Deserialize;
use serde_json::{Map as Values, Value, json};
use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;
use strobe_map::{Bad, Cells, Data, Map, MapEditor, Object, MAX_TEXT, MAX_VALUES, Stamp, TileSet, tile_at, tile_over};
use strobe_player::{Kind, Scene, Shape, names};

/// How the name of a map ends, and that of a tile set.
pub const END: &str = ".map.yaml";
pub const TILES: &str = ".tiles.csv";

/// The most that is said about one file. Whoever has more has one mistake many times.
const MOST: usize = 50;

/// Reads and checks a map.
pub fn read_map(text: &str) -> Result<Map, Wrong> { open(text).map(|m| m.0) }

/// The same, and the places in the text, for `line`.
pub(crate) fn open(text: &str) -> Result<(Map, Node), Wrong> {
    if text.len() > MAX_TEXT { return Err(Wrong { line: 1, says: "This map is larger than 8 MB.".into() }) }
    let text = yaml::ended(text);
    let tree = yaml::tree_of(&text, MAX_VALUES)?;
    // A row of digits is no number, and a tile may be called 1 or no.
    let value = yaml::value_where(&tree, &|way| matches!(way, ["name" | "heights"] | ["layers", _, "name" | "rows"] | ["layers", _, "legend", _] | ["objects", _, "name" | "kind"]));
    let map = Map::from_value(&value).map_err(|b| placed(&text, &tree, b))?;
    Ok((map, tree))
}

/// The line of a mistake: that of the row, of the name, or of the nearest thing around it that is there.
fn placed(text: &str, tree: &Node, bad: Bad) -> Wrong {
    let way: Vec<&str> = bad.at.iter().map(String::as_str).collect();
    let row = match way[..] { ["heights", r] | ["layers", _, "rows", r] => r.parse().ok().and_then(|r| yaml::row_in(text, tree, &way[..way.len() - 1], r)), _ => None };
    let line = row.or_else(|| (1..=way.len()).rev().find_map(|n| yaml::line_in(text, tree, &way[..n]))).unwrap_or(1);
    Wrong { line, says: bad.says }
}

pub(crate) fn line(text: &str, tree: &Node, way: &[&str]) -> Option<u32> { yaml::line_in(&yaml::ended(text), tree, way).map(|n| n as u32) }

// ---- Writing ----

/// The text of a map. With the old text only what differs is changed in it, so comments stay.
pub fn map_text(map: &Map, old: Option<&str>) -> Result<String, Wrong> {
    let new = map.to_value();
    let text = match old {
        None => whole(&new),
        Some(old) => {
            let was = read_map(old)?.to_value();
            let mut changes = vec![];
            differ(&was, &new, &mut vec![], &mut changes);
            let mut text = yaml::set_all(old, &changes)?;
            for section in ["layers", "objects"] { text = in_order(text, section, &new)?; }
            text
        }
    };
    // Nothing is written that would not be read again as the same map. The order counts, so the texts are compared.
    match read_map(&text) {
        Ok(m) if m.to_value().to_string() == new.to_string() => Ok(text),
        Ok(_) => Err(Wrong { line: 1, says: "This map cannot be changed here without changing something else. Nothing was written. Change it by hand.".into() }),
        Err(w) => Err(Wrong { line: w.line, says: format!("{} Nothing was written.", w.says) }),
    }
}

/// A whole new file: a line for each object, and a line for each row.
fn whole(map: &Value) -> String {
    let mut out = String::new();
    let one = |out: &mut String, pad: &str, name: &str, v: &Value| {
        *out += &format!("{pad}{}:", yaml::name(name, false));
        match v {
            Value::String(rows) if matches!(name, "heights" | "rows") => {
                *out += " |\n";
                for row in rows.lines() { *out += &format!("{pad}  {row}\n"); }
            }
            Value::String(s) => *out += &format!(" {}\n", yaml::word(s, false)),
            v => { out.push(' '); flow(v, true, out); out.push('\n'); }
        }
    };
    for (name, v) in map.as_object().into_iter().flatten() {
        match v {
            Value::Object(all) if name == "layers" => {
                out += "layers:\n";
                for (id, layer) in all {
                    if layer.as_object().is_none_or(Values::is_empty) { one(&mut out, "  ", id, layer); continue }
                    out += &format!("  {}:\n", yaml::name(id, false));
                    for (name, v) in layer.as_object().into_iter().flatten() { one(&mut out, "    ", name, v); }
                }
            }
            Value::Object(all) if name == "objects" => { out += "objects:\n"; for (id, v) in all { one(&mut out, "  ", id, v); } }
            v => one(&mut out, "", name, v),
        }
    }
    out
}

/// The changes that make one value of another.
fn differ(was: &Value, new: &Value, way: &mut Vec<String>, out: &mut Vec<Change>) {
    if was == new && was.to_string() == new.to_string() { return }
    let (Value::Object(a), Value::Object(b)) = (was, new) else { out.push((way.clone(), Some(new.clone()))); return };
    // One more comes last. Where another order is wanted, only layers and objects are moved: the rest is short.
    let after = a.keys().filter(|k| b.contains_key(*k)).chain(b.keys().filter(|k| !a.contains_key(*k)));
    if b.is_empty() || (matches!(way.last().map(String::as_str), Some("legend" | "data" | "set")) && !after.eq(b.keys())) { out.push((way.clone(), Some(new.clone()))); return }
    for (name, v) in b {
        way.push(name.clone());
        match a.get(name) { Some(old) => differ(old, v, way, out), None => out.push((way.clone(), Some(v.clone()))) }
        way.pop();
    }
    // Last, since a section goes with the last thing in it.
    for name in a.keys().filter(|k| !b.contains_key(*k)) { out.push((way.iter().chain([name]).cloned().collect(), None)); }
}

/// Puts layers or objects into the order of the map.
fn in_order(text: String, section: &str, map: &Value) -> Result<String, Wrong> {
    let Some(all) = map[section].as_object() else { return Ok(text) };
    let names: Vec<&str> = all.keys().map(String::as_str).collect();
    let now = yaml::read(&text)?;
    if now[section].as_object().is_some_and(|o| o.keys().eq(names.iter())) { return Ok(text) }
    // Between brackets there are no lines to move.
    yaml::order(&text, &[section], &names).or_else(|_| yaml::set(&text, &[section], Some(&map[section])))
}

// ---- What is wrong between files ----

/// What a tile or an object shows, as a scene with one shape, so that the same is asked of it as of any other.
fn stand_in(who: &str, show: &str, set: &Values<String, Value>) -> Scene {
    let kind = if names::is_clip(show) { Kind::Clip } else if show.to_lowercase().ends_with(".svg") { Kind::Art } else { Kind::Pixels };
    let mut shape = Shape { src: Some(show.into()), ..Shape::new(who, kind, 0.0, 0.0, 1.0, 1.0) };
    if kind == Kind::Clip { shape.set = set.iter().map(|(k, v)| (k.clone(), v.clone())).collect(); }
    let mut scene = Scene::new(who);
    scene.layers[0].keys[0].shapes = vec![shape];
    scene
}

/// Everything a map can show, as a scene, so that what a scene needs is found the same way for both: each tile of its
/// set, and the clips of its objects.
pub(crate) fn cast(map: &Map, tiles: Option<&TileSet>) -> Scene {
    let mut all = Scene::new(map.name.as_str());
    let of_tiles = tiles.into_iter().flat_map(TileSet::iter).filter_map(|t| Some(stand_in(&t.name, t.show.as_ref()?, &t.set)));
    let of_objects = map.objects.iter().filter_map(|o| Some(stand_in(&o.id, o.clip.as_ref()?, &o.set)));
    all.layers[0].keys[0].shapes = of_tiles.chain(of_objects).flat_map(|mut s| std::mem::take(&mut s.layers[0].keys[0].shapes)).collect();
    all
}

/// Says what is wrong with the files and settings in a `stand_in`.
type Shown<'a> = &'a mut dyn FnMut(&Scene) -> BTreeSet<String>;

/// What is wrong with a tile set, seen with the other files.
pub(crate) fn tiles_wrong(set: &TileSet, shown: Shown) -> Vec<String> {
    let mut out = vec![];
    for t in set.iter() {
        if !t.set.is_empty() && !t.show.as_deref().is_some_and(names::is_clip) { out.push(format!("{} has something in set, but shows no clip that could take it", t.name)); }
        if let Some(show) = &t.show { out.extend(shown(&stand_in(&t.name, show, &t.set))); }
    }
    shortened(out, |n| format!("has {n} more mistakes like these"))
}

fn shortened<T>(mut all: Vec<T>, more: impl Fn(usize) -> T) -> Vec<T> {
    let left = all.len().saturating_sub(MOST);
    all.truncate(MOST);
    if left > 0 { all.push(more(left)); }
    all
}

/// What is wrong with a map, seen with its tile set and the other files, and the line of each.
pub(crate) fn wrong(map: &Map, tiles: Option<&TileSet>, text: &str, tree: &Node, shown: Shown) -> Vec<(Option<u32>, String)> {
    let mut out: Vec<(Vec<String>, String)> = vec![];
    let way = |names: &[&str]| -> Vec<String> { names.iter().map(|n| n.to_string()).collect() };
    if let Some(tiles) = tiles {
        for (l, layer) in map.layers.iter().enumerate() {
            for (letter, name) in layer.legend() {
                if tiles.get(name).is_none() { out.push((way(&["layers", &layer.id, "legend", &letter.to_string()]), format!("{}: {letter} is {name}, but {} has no such tile", layer.called(), map.tiles))); }
            }
            out.extend(crowded(map, tiles, l).into_iter().map(|says| (way(&["layers", &layer.id, "rows"]), says)));
        }
    }
    let ids: HashSet<&str> = map.objects.iter().map(|o| o.id.as_str()).collect();
    let lost = |who: &str, data: &[(String, Data)]| -> Vec<String> {
        data.iter().filter_map(|(name, v)| match v { Data::Link(id) if !ids.contains(id.as_str()) => Some(format!("{who}: {name} links to @{id}, but there is no such object")), _ => None }).collect()
    };
    out.extend(lost("The map", &map.data).into_iter().map(|says| (way(&["data"]), says)));
    for o in &map.objects {
        let here = || way(&["objects", &o.id]);
        // A clip stands on one cell here. What it covers is its own business.
        let wide = o.covers.unwrap_or([1, 1]);
        let first = o.at.map(|n| (n + 0.5).floor() as i64);
        let [cols, rows] = map.size;
        let outside = [0, 1].iter().any(|i| first[*i] < 0 || first[*i] + wide[*i] as i64 > map.size[*i] as i64);
        if outside {
            let covers = if wide == [1, 1] { String::new() } else { format!(" and covers {} by {}", wide[0], wide[1]) };
            out.push((here(), format!("{} is at [{}, {}]{covers}, which is outside the map: columns go from 0 to {}, rows from 0 to {}", o.id, o.at[0], o.at[1], cols - 1, rows - 1)));
        }
        // An object on a cell where walk is no is a note. One that is outside the map has its own finding already.
        if let (Some(tiles), false) = (tiles, outside) {
            if let Some((name, cell)) = walk_no(map, tiles, first, wide) {
                out.push((here(), format!("{} is at [{}, {}], where {} has walk no", o.id, cell[0], cell[1], name)));
            }
        }
        out.extend(lost(&o.id, &o.data).into_iter().map(|says| (here(), says)));
        if let Some(clip) = &o.clip { out.extend(shown(&stand_in(&o.id, clip, &o.set)).into_iter().map(|says| (here(), says))); }
    }
    let found = shortened(out, |n| (vec![], format!("has {n} more mistakes like these")));
    found.into_iter().map(|(way, says)| (if way.is_empty() { None } else { line(text, tree, &way.iter().map(String::as_str).collect::<Vec<_>>()) }, says)).collect()
}

/// The first cell of an object whose top tile has walk no, and that tile's name. `first` is the cell it stands on,
/// `wide` how many columns and rows it takes.
fn walk_no<'a>(map: &'a Map, tiles: &'a TileSet, first: [i64; 2], wide: [u32; 2]) -> Option<(&'a str, [i32; 2])> {
    let top = |cell: [i32; 2]| (0..map.layers.len()).rev().find_map(|l| tile_over(map, tiles, l, cell));
    for dr in 0..wide[1] {
        for dc in 0..wide[0] {
            let cell = [first[0] + dc as i64, first[1] + dr as i64];
            let [col, row] = [cell[0] as i32, cell[1] as i32];
            let Some(name) = top([col, row]) else { continue };
            if tiles.get(name).and_then(|t| t.value("walk")) == Some(&Value::Bool(false)) { return Some((name, [col, row])) }
        }
    }
    None
}

/// The tiles of a layer that stand where a wide one is already.
fn crowded(map: &Map, tiles: &TileSet, layer: usize) -> Vec<String> {
    let of = &map.layers[layer];
    if !of.legend().iter().any(|(_, n)| tiles.get(n).is_some_and(|t| t.covers != [1, 1])) { return vec![] }
    let [cols, rows] = map.size.map(|n| n as i32);
    let mut out = vec![];
    // For each cell, the first cell of the tile that has it.
    let mut taken: Vec<Option<(u16, u16)>> = vec![None; (cols * rows) as usize];
    for (row, col) in (0..rows).flat_map(|r| (0..cols).map(move |c| (r, c))) {
        let Some(name) = map.get(layer, col, row) else { continue };
        let [w, h] = tiles.get(name).map_or([1, 1], |t| t.covers).map(|n| n as i32);
        let cells = (row..(row + h).min(rows)).flat_map(|r| (col..(col + w).min(cols)).map(move |c| (c, r)));
        let mut met = None;
        for (c, r) in cells { if let Some(other) = taken[(r * cols + c) as usize].replace((col as u16, row as u16)) { met = met.or(Some(((c, r), other))); } }
        if let Some((cell, other)) = met {
            out.push(format!("{}: {name} at [{col}, {row}] and {} at [{}, {}] are both on [{}, {}]. Move one, or put it on another layer", of.called(), map.get(layer, other.0 as i32, other.1 as i32).unwrap_or("a tile"), other.0, other.1, cell.0, cell.1));
            if out.len() >= 10 { break }
        }
    }
    out
}

// ---- The open map file ----

/// The tools of the map editor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tool {
    Pencil, Box, Line, Fill, Eraser, Pick, Select, Height, Stamp, Object, Pan,
}

/// The phases of the pointer. `hover` is a pointer with no button down.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase { Down, Move, Up, Hover }

/// What the window asks of a map file. Every change of strobe-map is also one here, so a single change and a stroke
/// are asked the same way.
#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub enum Command {
    Editor(MapCommand),
    Change(strobe_map::Change),
}

impl Command {
    /// Reads a command from its JSON, as the window sends it.
    pub fn parse(text: &str) -> Result<Command, String> { serde_json::from_str(text).map_err(|e| e.to_string()) }
}

/// The commands that belong to the map editor alone. The view commands — room, zoom, move, own and whole — are those
/// 922 already uses for looking at a map, so that zoom and pan keep working as they do.
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "do", rename_all = "snake_case", deny_unknown_fields)]
pub enum MapCommand {
    /// The tool the next pointer does.
    Tool { tool: Tool },
    /// The tile in hand, for pencil, box, line, fill and eraser.
    Hold { tile: Option<String> },
    /// The layer the next change draws on. Its id must be one of the map's.
    SetLayer { layer: String },
    /// A pointer, in view points as for scenes. `hover` is a pointer with no button down.
    Pointer { phase: Phase, x: f32, y: f32, w: f32, h: f32, #[serde(default)] shift: bool, #[serde(default)] alt: bool },
    /// The view's room in points, and the pixels of one point.
    Room { w: f32, h: f32, ratio: f32 },
    /// Zooms by a factor, keeping the map point at `x`, `y` still.
    Zoom { by: f32, x: f32, y: f32 },
    /// Moves the view by points.
    Move { x: f32, y: f32 },
    /// Fits the room to the window.
    Own {},
    /// Fits the whole map in the room.
    Whole {},
    /// Copies the selection, or the stamp in hand.
    Copy {},
    /// Cuts the selection, or the stamp in hand.
    Cut {},
    /// Puts the stamp in hand down at the pointer.
    Paste {},
    /// Turns the stamp in hand a quarter turn clockwise.
    Turn {},
    /// Turns the stamp in hand a quarter turn the other way.
    TurnBack {},
    /// Turns the stamp in hand over sideways.
    Flip {},
    /// Lets go of the stamp in hand.
    Drop {},
    /// Deletes the selection.
    Delete {},
    /// Shows or hides the grid, and sets the overlay of 922.
    Show { #[serde(default)] grid: bool, overlay: Option<String> },
    Undo {},
    Redo {},
    /// Saves the map, keeping comments.
    Save {},
    /// Reads the map again from its file, when it changed outside and there is nothing unsaved.
    Reload {},
    /// Saves over what is on disk, when there is a conflict.
    Overwrite {},
    /// Writes the stamp in hand to levels/stamps/<name>.stamp.yaml, so it can be used again.
    SaveStamp { name: String },
}

/// What a pointer drag is doing.
#[derive(Clone, Copy)]
enum Drag {
    /// A stroke of pencil, eraser or height: its first cell and the last cell done. A height drag levels the cells to
    /// the first one.
    Stroke { from: [i32; 2], last: [i32; 2] },
    /// A box, a line or a fill: its first cell, the height kept that the box stays level over a hill, and whether Alt
    /// was held, so a box is only an outline and a fill spreads over all of the tile.
    Box { from: [i32; 2], high: f32, alt: bool },
    /// A selection box: its first corner.
    Select { from: [i32; 2] },
    /// Panning the view: the last point, in points.
    Pan { last: [f32; 2] },
}

/// A map file that is open: its editor, its file, and how it is looked at and edited.
pub struct MapFile {
    project: Project,
    path: String,
    /// The text of the file as it was read or last saved, so that comments stay when it is saved again.
    text: String,
    /// The stamp of the file when it was read or last saved, to know when it changed outside.
    stamp: String,
    /// The map as it was when read or last saved, to know what is unsaved.
    saved: Map,
    editor: MapEditor,
    tiles: Arc<TileSet>,
    /// Whether the file changed outside with work unsaved.
    conflict: bool,
    /// The view, as 922 does it: the room in points, the pixels of one point, whether the whole map is shown, the
    /// middle of the map in map units, and the zoom.
    room: [f32; 2],
    ratio: f32,
    whole: bool,
    middle: [f32; 2],
    zoom: f32,
    /// The tool, the tile in hand, the layer drawn on, the selection, the stamp in hand and the cell under the pointer.
    tool: Tool,
    tile: Option<String>,
    layer: Option<String>,
    selection: Option<Cells>,
    hand: Option<Stamp>,
    pointer: Option<[i32; 2]>,
    drag: Option<Drag>,
    /// The grid and the overlay of 922.
    grid: bool,
    overlay: Option<String>,
    /// Counts every change, so that the window knows when to look again.
    revision: u64,
}

/// The least a zoom may be, and the most.
const LEAST: f32 = 0.05;
const MOST_ZOOM: f32 = 16.0;

impl MapFile {
    /// Opens a map file. Its tile set is read from beside it, as its name says.
    pub fn open(project: &Project, path: &str) -> Result<MapFile, String> {
        project.resolve(path)?;
        let (text, stamp) = project.read(path)?;
        let map = read_map(&text).map_err(|w| format!("Line {}: {}", w.line, w.says))?;
        let tiles = Arc::new(project.tiles(&map.tiles)?.0);
        let mut file = MapFile {
            project: project.clone(),
            path: path.to_owned(),
            text,
            stamp,
            saved: map.clone(),
            editor: MapEditor::new(map, tiles.clone()),
            tiles,
            conflict: false,
            room: [640.0, 480.0],
            ratio: 1.0,
            whole: true,
            middle: [0.0, 0.0],
            zoom: 1.0,
            tool: Tool::Pencil,
            tile: None,
            layer: None,
            selection: None,
            hand: None,
            pointer: None,
            drag: None,
            grid: false,
            overlay: None,
            revision: 0,
        };
        let [cols, rows] = file.saved.size.map(|n| n as f32);
        file.middle = file.saved.view.to_screen(cols / 2.0, rows / 2.0, 0.0);
        file.layer = file.editor.map().layers.first().map(|l| l.id.clone());
        Ok(file)
    }

    /// The path of the map file.
    pub fn path(&self) -> &str { &self.path }

    /// The map as it is now, with the changes that are not saved.
    pub fn map(&self) -> &Map { self.editor.map() }

    /// Whether the map has changes that are not saved.
    pub fn dirty(&self) -> bool { *self.editor.map() != self.saved }

    /// The stamp in hand, for the view that draws it under the pointer. None when there is none.
    pub fn hand(&self) -> Option<&Stamp> { self.hand.as_ref() }

    /// Takes in a change the file changed outside, when there is nothing unsaved. With work unsaved, it sets the
    /// conflict instead, so that nothing is lost. False when there is nothing to take in.
    pub fn refresh(&mut self) -> Result<bool, String> {
        let now = self.project.stamp(&self.path)?;
        if now == self.stamp || now.is_empty() || self.conflict { return Ok(false) }
        if self.dirty() || self.drag.is_some() {
            self.conflict = true;
            return Ok(true)
        }
        self.reload()?;
        Ok(true)
    }

    /// Reads the map again from its file.
    fn reload(&mut self) -> Result<(), String> {
        let (text, stamp) = self.project.read(&self.path)?;
        let map = read_map(&text).map_err(|w| format!("Line {}: {}", w.line, w.says))?;
        self.tiles = Arc::new(self.project.tiles(&map.tiles)?.0);
        self.editor.replace(map.clone());
        self.text = text;
        self.stamp = stamp;
        self.saved = map;
        self.conflict = false;
        self.drag = None;
        self.selection = None;
        self.revision += 1;
        Ok(())
    }

    /// Saves the map, keeping the comments of the file it was read from. Without `over`, it refuses when the file
    /// changed outside since it was read, and sets the conflict.
    fn save(&mut self, over: bool) -> Result<(), String> {
        let new = map_text(self.editor.map(), Some(&self.text)).map_err(|w| format!("This map could not be written. Line {}: {}", w.line, w.says))?;
        let was = if over { None } else { Some(self.stamp.as_str()) };
        match self.project.write(&self.path, &new, was) {
            Ok(stamp) => {
                self.text = new;
                self.stamp = stamp;
                self.saved = self.editor.map().clone();
                self.conflict = false;
                Ok(())
            }
            Err(e) if e == CHANGED && !over => {
                self.conflict = true;
                Err("This map changed outside with changes unsaved. Save over it, or reload it.".into())
            }
            Err(e) => Err(e),
        }
    }

    /// Writes the stamp in hand to levels/stamps/<name>.stamp.yaml, so it can be used again. Needs a stamp in hand.
    fn save_stamp(&self, name: &str) -> Result<(), String> {
        let Some(hand) = &self.hand else { return Err("There is no stamp in hand to save.".into()) };
        let slug = slug(name)?;
        let value = serde_json::to_value(hand).map_err(|e| format!("The stamp could not be written: {e}"))?;
        let text = yaml::text(&value);
        let path = format!("levels/stamps/{slug}.stamp.yaml");
        self.project.write(&path, &text, None).map(|_| ())
    }

    /// The map point under a view point, in the map's own units.
    fn map_point(&self, at: [f32; 2]) -> [f32; 2] {
        let (middle, zoom) = self.view();
        [0, 1].map(|i| middle[i] + (at[i] - self.room[i] / 2.0) / zoom)
    }

    /// The cell under a view point, with heights and slopes: the one in front wins. None outside the map.
    fn cell(&self, at: [f32; 2]) -> Option<[i32; 2]> { tile_at(self.editor.map(), &self.tiles, self.map_point(at)).map(|(col, row)| [col, row]) }

    /// The cell under a view point at a kept height, for a box or a line that stays level over a hill.
    fn cell_at(&self, at: [f32; 2], high: f32) -> Option<[i32; 2]> {
        let p = self.map_point(at);
        let view = &self.editor.map().view;
        let g = view.to_ground([p[0], p[1] + high * view.up]);
        let cell = [g[0].floor() as i32, g[1].floor() as i32];
        self.inside(cell).then_some(cell)
    }

    /// Whether a cell is on the map.
    fn inside(&self, [col, row]: [i32; 2]) -> bool {
        let [w, h] = self.editor.map().size.map(|n| n as i32);
        (0..w).contains(&col) && (0..h).contains(&row)
    }

    /// The middle and the zoom the view shows now.
    fn view(&self) -> ([f32; 2], f32) {
        if self.whole { self.whole_in() } else { (self.middle, self.zoom) }
    }

    /// The middle and the zoom that fit the whole map in the room.
    fn whole_in(&self) -> ([f32; 2], f32) {
        let bounds = self.bounds();
        let [bw, bh] = [bounds[2] - bounds[0], bounds[3] - bounds[1]];
        if bw <= 0.0 || bh <= 0.0 { return ([0.0, 0.0], 1.0) }
        let [w, h] = self.room;
        let zoom = ((w / bw).min(h / bh) * 0.9).clamp(LEAST, MOST_ZOOM);
        let middle = [(bounds[0] + bounds[2]) / 2.0, (bounds[1] + bounds[3]) / 2.0];
        (middle, zoom)
    }

    /// The box of the map on the screen, in map units, at height 0.
    fn bounds(&self) -> [f32; 4] {
        let view = &self.editor.map().view;
        let [cols, rows] = self.editor.map().size.map(|n| n as f32);
        let mut out = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        for (col, row) in [(0.0, 0.0), (cols - 1.0, 0.0), (0.0, rows - 1.0), (cols - 1.0, rows - 1.0)] {
            for corner in view.corners(col as i32, row as i32, 0.0) {
                out[0] = out[0].min(corner[0]);
                out[1] = out[1].min(corner[1]);
                out[2] = out[2].max(corner[0]);
                out[3] = out[3].max(corner[1]);
            }
        }
        out
    }

    /// The tiles this map is read with, for drawing what stands over it.
    pub fn tiles(&self) -> &strobe_map::TileSet { &self.tiles }

    /// Puts the view where the one that draws it is, so that picking and drawing agree.
    pub fn set_view(&mut self, middle: [f32; 2], zoom: f32) {
        self.middle = [middle[0], middle[1]];
        self.zoom = zoom;
        self.whole = false;
    }

    /// The room the view is shown in, in points.
    pub fn room(&self) -> [f32; 2] { self.room }

    /// The middle and the zoom the view shows now.
    pub fn view_now(&self) -> ([f32; 2], f32) { self.view() }

    /// The layer a change draws on: the one named, or the top one.
    fn layer(&self) -> Result<String, String> {
        if let Some(id) = &self.layer {
            if self.editor.map().layers.iter().any(|l| &l.id == id) { return Ok(id.clone()) }
        }
        self.editor.map().layers.first().map(|l| l.id.clone()).ok_or_else(|| "This map has no layer.".to_string())
    }

    /// Runs a command, and gives the state of the map file.
    pub fn run(&mut self, command: Command) -> Result<Value, String> {
        match command {
            Command::Editor(c) => self.editor_command(c)?,
            Command::Change(c) => self.change(c)?,
        }
        self.refresh()?;
        Ok(self.state())
    }

    /// Runs one of the map editor's own commands.
    fn editor_command(&mut self, c: MapCommand) -> Result<(), String> {
        match c {
            MapCommand::Tool { tool } => { self.tool = tool; self.drag = None; self.cancel(); }
            MapCommand::Hold { tile } => { self.tile = tile; }
            MapCommand::SetLayer { layer } => {
                if !self.editor.map().layers.iter().any(|l| l.id == layer) { return Err(format!("There is no layer \"{layer}\".")); }
                self.cancel();
                self.layer = Some(layer);
            }
            MapCommand::Pointer { phase, x, y, w, h, alt, .. } => {
                self.room = [w, h];
                self.pointer_command(phase, [x, y], alt)?;
            }
            MapCommand::Room { w, h, ratio } => { self.room = [w, h]; self.ratio = ratio; }
            MapCommand::Zoom { by, x, y } => self.zoom(by, [x, y]),
            MapCommand::Move { x, y } => self.move_by([x, y]),
            MapCommand::Own {} => { self.whole = false; }
            MapCommand::Whole {} => { self.whole = true; }
            MapCommand::Copy {} => self.copy(),
            MapCommand::Cut {} => self.cut()?,
            MapCommand::Paste {} => self.paste()?,
            MapCommand::Turn {} => { if let Some(hand) = self.hand.take() { self.hand = Some(hand.turn(&self.tiles)) } }
            MapCommand::TurnBack {} => { if let Some(hand) = self.hand.take() { self.hand = Some(hand.turn(&self.tiles).turn(&self.tiles).turn(&self.tiles)) } }
            MapCommand::SaveStamp { name } => self.save_stamp(&name)?,
            MapCommand::Flip {} => { if let Some(hand) = self.hand.take() { self.hand = Some(hand.flip(&self.tiles)) } }
            MapCommand::Drop {} => { self.hand = None; }
            MapCommand::Delete {} => self.delete()?,
            MapCommand::Show { grid, overlay } => { self.grid = grid; self.overlay = overlay; }
            MapCommand::Undo {} => { if self.editor.undo() { self.revision += 1; self.selection = None; } }
            MapCommand::Redo {} => { if self.editor.redo() { self.revision += 1; self.selection = None; } }
            MapCommand::Save {} => self.save(false)?,
            MapCommand::Reload {} => self.reload()?,
            MapCommand::Overwrite {} => self.save(true)?,
        }
        Ok(())
    }

    /// Ends a drag without changing anything, as a right-click or an Escape does.
    fn cancel(&mut self) {
        if self.drag.take().is_some() { self.editor.cancel(); }
    }

    /// Runs one change of strobe-map, as one undo step.
    fn change(&mut self, c: strobe_map::Change) -> Result<(), String> {
        self.editor.run(c)?;
        self.revision += 1;
        Ok(())
    }

    /// The pointer, in one of its phases. `alt` is held, so a box is an outline, a fill spreads and the height tool
    /// lowers.
    fn pointer_command(&mut self, phase: Phase, at: [f32; 2], alt: bool) -> Result<(), String> {
        match phase {
            Phase::Hover => { self.pointer = self.cell(at); Ok(()) }
            Phase::Down => self.down(at, alt),
            Phase::Move => self.move_to(at),
            Phase::Up => self.up(at),
        }
    }

    /// Takes the tile and the layer under a cell, the front layer first and past the hidden ones. What the pick tool
    /// and Alt with the pencil do.
    fn take(&mut self, cell: [i32; 2]) {
        let (c, r) = (cell[0], cell[1]);
        let found = {
            let map = self.map();
            (0..map.layers.len()).rev().find_map(|l| {
                if map.layers[l].hidden { return None }
                map.get(l, c, r).map(|tile| (tile.to_string(), map.layers[l].id.clone()))
            })
        };
        if let Some((tile, layer)) = found {
            self.tile = Some(tile);
            self.layer = Some(layer);
        }
    }

    /// The pointer went down: start what the tool does. `alt` is held.
    fn down(&mut self, at: [f32; 2], alt: bool) -> Result<(), String> {
        match self.tool {
            Tool::Pan => { self.drag = Some(Drag::Pan { last: at }); }
            Tool::Pick => { if let Some(cell) = self.cell(at) { self.pointer = Some(cell); self.take(cell); } }
            Tool::Object => { if let Some(cell) = self.cell(at) { self.pointer = Some(cell); } }
            Tool::Select => { if let Some(cell) = self.cell(at) { self.drag = Some(Drag::Select { from: cell }); self.selection = Some(Cells::new(cell, cell)); } }
            Tool::Pencil | Tool::Eraser | Tool::Height => {
                let Some(cell) = self.cell(at) else { return Ok(()) };
                // Alt with the pencil picks the tile and the layer under the pointer, as the pick tool does.
                if alt && self.tool == Tool::Pencil { self.pointer = Some(cell); self.take(cell); return Ok(()) }
                self.editor.begin();
                let layer = self.layer()?;
                match self.tool {
                    Tool::Pencil => self.editor.run(strobe_map::Change::Paint { layer, cells: vec![cell], tile: self.tile.clone() })?,
                    Tool::Eraser => self.editor.run(strobe_map::Change::Paint { layer, cells: vec![cell], tile: None })?,
                    _ => self.editor.run(strobe_map::Change::Height { cells: vec![cell], by: Some(if alt { -1 } else { 1 }), to: None })?,
                }
                self.revision += 1;
                self.drag = Some(Drag::Stroke { from: cell, last: cell });
            }
            Tool::Box | Tool::Line => {
                let Some(cell) = self.cell(at) else { return Ok(()) };
                let high = self.editor.map().height(cell[0], cell[1]) as f32;
                self.drag = Some(Drag::Box { from: cell, high, alt });
            }
            Tool::Fill => { if let Some(cell) = self.cell(at) { self.drag = Some(Drag::Box { from: cell, high: self.editor.map().height(cell[0], cell[1]) as f32, alt }); } }
            Tool::Stamp => {
                let Some(cell) = self.cell(at) else { return Ok(()) };
                if let Some(hand) = self.hand.clone() {
                    self.editor.run(strobe_map::Change::Stamp { stamp: hand, at: cell })?;
                    self.revision += 1;
                }
            }
        }
        Ok(())
    }

    /// The pointer moved with a button down.
    fn move_to(&mut self, at: [f32; 2]) -> Result<(), String> {
        let Some(drag) = self.drag else { self.pointer = self.cell(at); return Ok(()) };
        match drag {
            Drag::Pan { last } => {
                let (middle, zoom) = self.view();
                self.middle = [middle[0] - (at[0] - last[0]) / zoom, middle[1] - (at[1] - last[1]) / zoom];
                self.whole = false;
                self.drag = Some(Drag::Pan { last: at });
            }
            Drag::Stroke { from, last } => {
                let Some(cell) = self.cell(at) else { return Ok(()) };
                if cell != last {
                    let layer = self.layer()?;
                    match self.tool {
                        Tool::Pencil => self.editor.run(strobe_map::Change::Line { layer, from: last, to: cell, tile: self.tile.clone() })?,
                        Tool::Eraser => self.editor.run(strobe_map::Change::Line { layer, from: last, to: cell, tile: None })?,
                        // A height drag makes the cells as high as the first one.
                        _ => self.editor.run(strobe_map::Change::Level { from, to: cell })?,
                    }
                    self.revision += 1;
                    self.drag = Some(Drag::Stroke { from, last: cell });
                }
            }
            Drag::Box { high, .. } => {
                if let Some(cell) = self.cell_at(at, high) { self.pointer = Some(cell); }
            }
            Drag::Select { from } => {
                if let Some(cell) = self.cell(at) { self.selection = Some(Cells::new(from, cell)); self.pointer = Some(cell); }
            }
        }
        Ok(())
    }

    /// The pointer went up: finish what the tool does.
    fn up(&mut self, at: [f32; 2]) -> Result<(), String> {
        let Some(drag) = self.drag.take() else { return Ok(()) };
        match drag {
            Drag::Pan { .. } => {}
            Drag::Stroke { .. } => { self.editor.end(); }
            Drag::Box { from, high, alt } => {
                let Some(to) = self.cell_at(at, high).or(Some(from)) else { return Ok(()) };
                let layer = self.layer()?;
                match self.tool {
                    // Alt with the box leaves only its edge; Alt with the fill spreads over all of the tile.
                    Tool::Box => self.editor.run(strobe_map::Change::Box { layer, from, to, tile: self.tile.clone(), outline: alt })?,
                    Tool::Line => self.editor.run(strobe_map::Change::Line { layer, from, to, tile: self.tile.clone() })?,
                    _ => self.editor.run(strobe_map::Change::Fill { layer, at: from, tile: self.tile.clone(), everywhere: alt })?,
                }
                self.revision += 1;
            }
            Drag::Select { from } => {
                if let Some(cell) = self.cell(at) { self.selection = Some(Cells::new(from, cell)); }
            }
        }
        Ok(())
    }

    /// Zooms by a factor, keeping the map point at `at` still.
    fn zoom(&mut self, by: f32, at: [f32; 2]) {
        let (middle, zoom) = self.view();
        let zoom = (zoom * by).clamp(LEAST, MOST_ZOOM);
        if self.whole { self.whole = false; }
        // Keep the map point under `at` still: the room point `at` maps to a map point, and that map point stays there.
        let before = self.map_point(at);
        self.zoom = zoom;
        let after = self.map_point(at);
        self.middle = [middle[0] + before[0] - after[0], middle[1] + before[1] - after[1]];
    }

    /// Moves the view by points.
    fn move_by(&mut self, by: [f32; 2]) {
        let (middle, zoom) = self.view();
        self.middle = [middle[0] - by[0] / zoom, middle[1] - by[1] / zoom];
        self.whole = false;
    }

    /// Copies the selection into the stamp in hand. With no selection the stamp in hand is left as it is.
    fn copy(&mut self) {
        if let Some(selection) = self.selection {
            let layers: Vec<&str> = self.editor.map().layers.iter().map(|l| l.id.as_str()).collect();
            self.hand = Some(self.editor.copy(selection, &layers));
        }
    }

    /// Cuts the selection, or the stamp in hand.
    fn cut(&mut self) -> Result<(), String> {
        self.copy();
        if self.selection.is_some() { self.delete()?; }
        Ok(())
    }

    /// Puts the stamp in hand down at the pointer.
    fn paste(&mut self) -> Result<(), String> {
        let Some(hand) = self.hand.clone() else { return Ok(()) };
        let Some(cell) = self.pointer else { return Err("There is no place to put the stamp.".into()) };
        self.editor.run(strobe_map::Change::Stamp { stamp: hand, at: cell })?;
        self.revision += 1;
        Ok(())
    }

    /// Deletes the selection.
    fn delete(&mut self) -> Result<(), String> {
        let Some(selection) = self.selection else { return Ok(()) };
        let layers: Vec<String> = self.editor.map().layers.iter().filter(|l| !l.locked && !l.hidden).map(|l| l.id.clone()).collect();
        for layer in layers {
            self.editor.run(strobe_map::Change::Clear { layer, from: selection.from, to: selection.to })?;
        }
        self.revision += 1;
        self.selection = None;
        Ok(())
    }

    /// The state of the map file, for the window. Small: no rows of cells, only what the window needs to draw and to
    /// know what it may do.
    pub fn state(&self) -> Value {
        let map = self.editor.map();
        json!({
            "path": self.path,
            "name": map.name,
            "size": map.size,
            "tiles": map.tiles,
            "view": { "kind": map.view.kind, "size": map.view.size, "up": map.view.up },
            "layers": map.layers.iter().rev().map(|l| json!({ "id": l.id, "name": l.called(), "hidden": l.hidden, "locked": l.locked, "count": l.count() })).collect::<Vec<_>>(),
            "layer": self.layer,
            "tool": self.tool,
            "tile": self.tile,
            "hand": self.hand.is_some(),
            "canUndo": self.editor.can_undo(),
            "canRedo": self.editor.can_redo(),
            "dirty": self.dirty(),
            "conflict": self.conflict,
            "revision": self.revision,
            "zoom": self.view().1,
            "middle": self.view().0,
            "room": self.room,
            "grid": self.grid,
            "overlay": self.overlay,
            "pointer": self.pointer_cell(),
            "selection": self.selection.map(|s| json!({ "from": s.from, "to": s.to })),
        })
    }

    /// The cell under the pointer: where it is, how high it is, the tiles that stand in it from the front layer to
    /// the back, and the objects over it. None when the pointer is off the map.
    fn pointer_cell(&self) -> Value {
        let Some([c, r]) = self.pointer else { return Value::Null };
        let map = self.editor.map();
        let tiles: Vec<Value> = (0..map.layers.len()).rev().filter_map(|l| {
            let tile = map.get(l, c, r)?;
            Some(json!({ "layer": map.layers[l].called(), "tile": tile }))
        }).collect();
        let over = |o: &Object| {
            let first = [(o.at[0] + 0.5).floor() as i32, (o.at[1] + 0.5).floor() as i32];
            let wide = o.covers.unwrap_or([1, 1]);
            (0..2).all(|i| (first[i]..first[i].saturating_add(wide[i] as i32)).contains(&[c, r][i]))
        };
        let objects: Vec<Value> = map.objects.iter().filter(|o| over(o)).take(40).map(|o| json!(o.called())).collect();
        json!({ "column": c, "row": r, "height": map.height(c, r), "tiles": tiles, "objects": objects })
    }
}

/// All the map files that are open.
pub struct Maps {
    project: Project,
    open: Vec<MapFile>,
    current: Option<usize>,
}

impl Maps {
    pub fn new(project: Project) -> Maps { Maps { project, open: vec![], current: None } }

    /// The project the maps belong to.
    pub fn project(&self) -> &Project { &self.project }

    /// The map file that is open, or None when none is.
    pub fn current(&self) -> Option<&MapFile> { self.current.and_then(|i| self.open.get(i)) }

    pub fn current_mut(&mut self) -> Option<&mut MapFile> { self.current.and_then(|i| self.open.get_mut(i)) }

    /// Finds an open map file by its path.
    pub fn find(&self, path: &str) -> Option<&MapFile> {
        self.open.iter().find(|f| std::path::Path::new(&f.path) == std::path::Path::new(path))
    }

    /// Opens a map file, or brings its window to the front when it is open. Gives the wrongness of a wrong path.
    pub fn open(&mut self, path: &str) -> Result<Option<String>, String> {
        if let Some(at) = self.at(path) {
            self.current = Some(at);
            return Ok(None)
        }
        let file = MapFile::open(&self.project, path)?;
        self.open.push(file);
        self.current = Some(self.open.len() - 1);
        Ok(None)
    }

    /// Closes a map file. Refuses when it has changes that are not saved.
    pub fn close(&mut self, path: &str) -> Result<(), String> {
        let Some(at) = self.at(path) else { return Ok(()) };
        if self.open[at].dirty() {
            return Err(format!("{} has changes that are not saved. Save it first.", self.open[at].path))
        }
        self.open.remove(at);
        self.current = match self.current {
            Some(c) if c == at => None,
            Some(c) if c > at => Some(c - 1),
            other => other,
        };
        Ok(())
    }

    /// Where an open map file is, by its path.
    fn at(&self, path: &str) -> Option<usize> {
        self.open.iter().position(|f| std::path::Path::new(&f.path) == std::path::Path::new(path))
    }
}
