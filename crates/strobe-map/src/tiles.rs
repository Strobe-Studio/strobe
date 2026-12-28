//! A tile set: a table with a row for each tile.
use crate::format::{MAX_TEXT, inside, lettered, number};
use serde_json::{Map as Values, Value};
use std::collections::HashMap;
use std::sync::Arc;
use strobe_table::Table;

/// The most cells of a table that are read, so that a hostile one does not fill the memory.
const MAX_CELLS: usize = 200_000;
/// The most cells a tile covers each way.
const MAX_COVERS: u32 = 16;

/// The columns that Strobe knows itself. All others are the game's own.
const KNOWN: [&str; 9] = ["tile", "letter", "show", "covers", "high", "slope", "set", "dx", "dy"];

/// A side of a tile. North is towards smaller rows, east towards larger columns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side { North, East, South, West }

impl Side {
    /// How much higher a sloping tile is at a place on it than at its low side. 0, 0 is its north-west corner.
    pub fn part(self, x: f64, y: f64) -> f64 { match self { Side::North => 1.0 - y, Side::East => x, Side::South => y, Side::West => 1.0 - x } }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tile {
    pub name: String,
    /// The character a new map uses for it.
    pub letter: Option<char>,
    /// A clip, a PNG or an SVG.
    pub show: Option<String>,
    /// Columns and rows.
    pub covers: [u32; 2],
    /// How many steps tall it is.
    pub high: f32,
    /// The side that is one step higher.
    pub slope: Option<Side>,
    /// Settings for a clip in `show`.
    pub set: Values<String, Value>,
    /// Moves the picture, in scene units.
    pub dx: f32,
    pub dy: f32,
    values: Vec<(Arc<str>, Value)>,
}

impl Tile {
    /// What stands in any column: yes or no, a number or text. None where nothing is set.
    pub fn value(&self, name: &str) -> Option<&Value> { self.values.iter().find(|v| &*v.0 == name).map(|v| &v.1) }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TileSet { tiles: Vec<Tile>, places: HashMap<String, usize>, columns: Vec<Arc<str>> }

/// Yes or no, a number, or else text.
fn plain(word: &str) -> Value {
    if ["yes", "true"].iter().any(|w| word.eq_ignore_ascii_case(w)) { return true.into() }
    if ["no", "false"].iter().any(|w| word.eq_ignore_ascii_case(w)) { return false.into() }
    // Only what is written as a number everywhere: 007 is text.
    match serde_json::from_str(word) { Ok(Value::Number(n)) => n.as_f64().map_or(Value::Null, number), _ => word.into() }
}

/// `look=water; tone=#336699`. In quotes, a value is text whatever it is.
fn settings(text: &str) -> Result<Values<String, Value>, String> {
    let mut out = Values::new();
    for part in text.split(';').map(str::trim).filter(|p| !p.is_empty()) {
        let Some((name, value)) = part.split_once('=').map(|(a, b)| (a.trim(), b.trim())).filter(|(a, _)| !a.is_empty()) else { return Err(format!("set has \"{part}\". Write it as look=water; tone=#336699.")) };
        let value = value.strip_prefix('"').and_then(|v| v.strip_suffix('"')).map_or_else(|| plain(value), Value::from);
        if out.insert(name.into(), value).is_some() { return Err(format!("set names {name} twice. Keep one.")) }
    }
    Ok(out)
}

fn covers(text: &str) -> Option<[u32; 2]> {
    let (a, b) = text.split_once(['x', 'X', '×'])?;
    let [a, b] = [a, b].map(|n| n.trim().parse().ok().filter(|n| (1..=MAX_COVERS).contains(n)));
    Some([a?, b?])
}

fn tile(name: String, values: Vec<(Arc<str>, Value)>, raw: &dyn Fn(&str) -> String) -> Result<Tile, String> {
    let size = |column: &str, least: f32, most: f32| {
        let text = raw(column);
        if text.is_empty() { return Ok(0.0) }
        text.parse().ok().filter(|n: &f32| (least..=most).contains(n)).ok_or_else(|| format!("{column} is \"{text}\". It has to be a number from {least} to {most}."))
    };
    let (letter, show, wide, slope) = (raw("letter"), raw("show"), raw("covers"), raw("slope"));
    let mut chars = letter.chars();
    let letter = match (chars.next(), chars.next()) {
        (None, _) => None,
        (Some(c), None) if lettered(c) => Some(c),
        _ => return Err(format!("letter is \"{letter}\". It has to be one character, and no dot, quote or backslash.")),
    };
    if !show.is_empty() {
        let small = show.to_lowercase();
        if ![".clip.yaml", ".clip.json", ".png", ".svg"].iter().any(|e| small.ends_with(e)) { return Err(format!("show is \"{show}\". It has to be a clip, a .png or an .svg.")) }
        if !inside(&show) { return Err(format!("show is \"{show}\". Write the path from the project's folder, such as library/tiles/grass.png.")) }
    }
    Ok(Tile {
        letter,
        covers: if wide.is_empty() { [1, 1] } else { covers(&wide).ok_or_else(|| format!("covers is \"{wide}\". Write columns by rows, such as 3x2, at most {MAX_COVERS}x{MAX_COVERS}."))? },
        high: size("high", 0.0, 1000.0)?,
        slope: match slope.to_lowercase().as_str() {
            "" => None,
            "north" => Some(Side::North),
            "east" => Some(Side::East),
            "south" => Some(Side::South),
            "west" => Some(Side::West),
            _ => return Err(format!("slope is \"{slope}\". It has to be north, east, south or west.")),
        },
        set: settings(&raw("set"))?,
        dx: size("dx", -1e6, 1e6)?,
        dy: size("dy", -1e6, 1e6)?,
        show: Some(show).filter(|s| !s.is_empty()),
        name,
        values,
    })
}

impl TileSet {
    /// Reads the text of a table. A mistake is told with its row, the names of the columns being row 1.
    pub fn parse(csv: &str) -> Result<TileSet, String> {
        if csv.len() > MAX_TEXT { return Err("This tile set is larger than 8 MB.".into()) }
        if csv.bytes().filter(|b| matches!(b, b',' | b';' | b'\t' | b'\n')).count() > MAX_CELLS { return Err(format!("This tile set has more than {MAX_CELLS} cells.")) }
        let table = Table::read(csv);
        let mut columns: Vec<(usize, Arc<str>)> = vec![];
        let mut known = HashMap::new();
        for i in 0..table.columns() {
            let name = table.raw(0, i).trim();
            // A name used twice counts for the first one.
            if !name.is_empty() && !known.contains_key(name) { known.insert(name, i); columns.push((i, name.into())); }
        }
        if !known.contains_key("tile") { return Err("This tile set has no column \"tile\" for the names. The first row holds the names of the columns.".into()) }
        let mut out = TileSet { columns: columns.iter().map(|c| c.1.clone()).collect(), ..Default::default() };
        let mut letters: HashMap<char, usize> = HashMap::new();
        for row in 1..table.rows() {
            let raw = |column: &str| known.get(column).map_or("", |i| table.raw(row, *i).trim()).to_owned();
            let values: Vec<_> = columns.iter().map(|(i, name)| (name, table.raw(row, *i).trim())).filter(|v| !v.1.is_empty()).map(|(name, v)| (name.clone(), plain(v))).collect();
            if values.is_empty() { continue }
            let name = raw("tile");
            let bad = |says: String| format!("Row {}{}: {says}", row + 1, if name.is_empty() { String::new() } else { format!(", {name}") });
            if name.is_empty() { return Err(bad("the tile has no name.".into())) }
            if !name.chars().all(|c| c.is_alphanumeric() || c == '-') { return Err(bad("a tile's name has only letters, digits and dashes.".into())) }
            if let Some(i) = out.places.get(&name) { return Err(bad(format!("tile {} has this name too. Give one another name.", i + 1))) }
            let tile = tile(name.clone(), values, &raw).map_err(&bad)?;
            if let Some(i) = tile.letter.and_then(|c| letters.insert(c, out.tiles.len())) { return Err(bad(format!("its letter {} is that of {} too. Choose another one.", raw("letter"), out.tiles[i].name))) }
            out.places.insert(name, out.tiles.len());
            out.tiles.push(tile);
        }
        Ok(out)
    }

    pub fn get(&self, name: &str) -> Option<&Tile> { self.places.get(name).map(|i| &self.tiles[*i]) }
    /// All of them, in the order of the table.
    pub fn iter(&self) -> impl Iterator<Item = &Tile> { self.tiles.iter() }
    /// The names of the columns, in their order.
    pub fn columns(&self) -> impl Iterator<Item = &str> { self.columns.iter().map(|c| &**c) }
    /// Those that are the game's own, such as walk.
    pub fn own(&self) -> impl Iterator<Item = &str> { self.columns().filter(|c| !KNOWN.contains(c)) }

    /// The same tiles, changed, and bare ones for `more` names that it has not. For an editor, which shows something for each tile.
    pub fn with<'a>(&self, more: impl Iterator<Item = &'a str>, mut change: impl FnMut(&mut Tile)) -> TileSet {
        let mut out = self.clone();
        for name in more {
            if out.places.contains_key(name) { continue }
            out.places.insert(name.into(), out.tiles.len());
            out.tiles.push(Tile { name: name.into(), letter: None, show: None, covers: [1, 1], high: 0.0, slope: None, set: Values::new(), dx: 0.0, dy: 0.0, values: vec![] });
        }
        for t in &mut out.tiles { let name = t.name.clone(); change(t); t.name = name; }
        out
    }
}
