//! Maps as YAML: read with the line of a mistake, and written so that comments stay. What a map is, and what may stand
//! in one, is in `strobe-map`, which knows no YAML.
use crate::scene_text::flow;
use crate::yaml::{self, Change, Node, Wrong};
use serde_json::{Map as Values, Value};
use std::collections::{BTreeSet, HashSet};
use strobe_map::{Bad, Data, MAX_TEXT, MAX_VALUES, Map, TileSet};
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
        if [0, 1].iter().any(|i| first[*i] < 0 || first[*i] + wide[*i] as i64 > map.size[*i] as i64) {
            let covers = if wide == [1, 1] { String::new() } else { format!(" and covers {} by {}", wide[0], wide[1]) };
            out.push((here(), format!("{} is at [{}, {}]{covers}, which is outside the map: columns go from 0 to {}, rows from 0 to {}", o.id, o.at[0], o.at[1], cols - 1, rows - 1)));
        }
        out.extend(lost(&o.id, &o.data).into_iter().map(|says| (here(), says)));
        if let Some(clip) = &o.clip { out.extend(shown(&stand_in(&o.id, clip, &o.set)).into_iter().map(|says| (here(), says))); }
    }
    let found = shortened(out, |n| (vec![], format!("has {n} more mistakes like these")));
    found.into_iter().map(|(way, says)| (if way.is_empty() { None } else { line(text, tree, &way.iter().map(String::as_str).collect::<Vec<_>>()) }, says)).collect()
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
