//! What a map holds. It is made of a value and gives one: the YAML of a project and the JSON of a finished game both
//! come down to that.
use crate::{Look, View};
use serde_json::{Map as Values, Value};
use std::collections::HashMap;

/// The version of the format.
const VERSION: u64 = 1;
/// The longest text of a map or a tile set that is read.
pub const MAX_TEXT: usize = 8 * 1024 * 1024;
/// The most single values, lists and sections in the text of a map. Whoever reads the text counts them, since each takes
/// far more room in memory than in the text.
pub const MAX_VALUES: usize = 200_000;
pub(crate) const MAX_SIDE: u64 = 1024;
pub(crate) const MAX_LAYERS: usize = 32;
/// In all layers together.
pub(crate) const MAX_CELLS: usize = 4_000_000;
/// The largest number a place can have. Beyond it, small steps get lost.
const FAR: f64 = 1e6;

#[derive(Clone, Debug, PartialEq)]
pub struct Map {
    pub name: String,
    /// Columns and rows.
    pub size: [u32; 2],
    pub view: View,
    /// The path of the tile set.
    pub tiles: String,
    /// One for each cell, row by row.
    heights: Vec<u8>,
    /// The first is at the bottom.
    pub layers: Vec<Layer>,
    pub objects: Vec<Object>,
    /// For the game's own use, in the order of the file.
    pub data: Vec<(String, Data)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    pub id: String,
    pub name: Option<String>,
    pub hidden: bool,
    pub locked: bool,
    /// Characters and the names of tiles.
    legend: Vec<(char, String)>,
    /// One for each cell, row by row. 0 is empty, otherwise the place in the legend, from 1.
    cells: Vec<u16>,
}

/// A clip at a place, or a place without one, which is never seen in the game.
#[derive(Clone, Debug, PartialEq)]
pub struct Object {
    pub id: String,
    /// What code calls it. Left out, the id is.
    pub name: Option<String>,
    pub clip: Option<String>,
    pub kind: Option<String>,
    /// Column and row. Whole numbers are the middle of a tile.
    pub at: [f32; 2],
    /// Steps above the ground.
    pub high: f32,
    /// Columns and rows it takes.
    pub covers: Option<[u32; 2]>,
    /// As on an instance of a clip.
    pub set: Values<String, Value>,
    pub data: Vec<(String, Data)>,
}

/// A value for the game's own use.
#[derive(Clone, Debug, PartialEq)]
pub enum Data { Text(String), Number(f64), Yes(bool),
    /// The id of another object.
    Link(String) }

/// What is wrong, and the names that lead to it. In the rows and heights, the last name is the row, from 0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bad { pub at: Vec<String>, pub says: String }

type Way<'a> = &'a [&'a str];

fn bad<T>(at: Way, says: impl Into<String>) -> Result<T, Bad> { Err(Bad { at: at.iter().map(|s| s.to_string()).collect(), says: says.into() }) }

/// Whether a character can stand for a tile: it is seen, and is no dot, quote or backslash.
pub(crate) fn lettered(c: char) -> bool {
    !(c.is_whitespace() || c.is_control() || matches!(c, '.' | '"' | '\'' | '\\' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}' | '\u{fffe}' | '\u{ffff}'))
}

/// Whether a path stays in the project's folder.
pub(crate) fn inside(path: &str) -> bool { !path.contains(['\\', ':']) && path.split('/').all(|p| !matches!(p, "" | "." | "..")) }

fn is_id(s: &str) -> bool { !s.is_empty() && s.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_') }

/// A number without a fraction that says nothing, so that 5.0 and 5 are the same.
pub(crate) fn number(n: f64) -> Value { if n.fract() == 0.0 && n.abs() < 9e15 { (n as i64).into() } else { n.into() } }
/// The shortest number that is this one: 4.1 and not 4.099999904632568.
pub(crate) fn short(n: f32) -> Value { number(n.to_string().parse().unwrap_or(n as f64)) }

/// The same value with all its numbers so.
fn even(v: &Value) -> Value {
    match v {
        Value::Number(n) if n.is_f64() => n.as_f64().map_or(Value::Null, number),
        Value::Array(a) => a.iter().map(even).collect(),
        Value::Object(o) => Value::Object(o.iter().map(|(k, v)| (k.clone(), even(v))).collect()),
        v => v.clone(),
    }
}

/// The character of a height: 0 to 9, then a to z.
pub fn letter(height: u8) -> char { char::from_digit(height as u32, 36).unwrap_or('z') }

/// A section of the file, whose names are taken one after the other.
struct Section<'a> { fields: &'a Values<String, Value>, way: Vec<&'a str>,
    /// What it is called in a sentence.
    who: String }

impl<'a> Section<'a> {
    /// Refuses names that are not known, before anything else is looked at.
    fn new(v: &'a Value, way: Vec<&'a str>, who: String, known: &[&str]) -> Result<Section<'a>, Bad> {
        let Some(fields) = v.as_object() else { return bad(&way, format!("{who} has to be a section with names and values.")) };
        if let Some(k) = fields.keys().find(|k| !known.contains(&k.as_str())) {
            return bad(&[&way[..], &[k]].concat(), format!("{who} has no field \"{k}\". It has {}.", known.join(", ")))
        }
        Ok(Section { fields, way, who })
    }

    fn get(&self, name: &str) -> Option<&'a Value> { self.fields.get(name).filter(|v| !v.is_null()) }
    fn way<'b>(&'b self, name: &'b str) -> Vec<&'b str> { [&self.way[..], &[name]].concat() }
    fn wrong<T>(&self, name: &str, wants: &str) -> Result<T, Bad> { bad(&self.way(name), format!("{}: {name} has to be {wants}.", self.who)) }
    fn missing<T>(&self, name: &str) -> Result<T, Bad> { bad(&self.way, format!("{}: {name} is missing.", self.who)) }

    fn text(&self, name: &str) -> Result<Option<&'a str>, Bad> {
        match self.get(name) { None => Ok(None), Some(Value::String(s)) if !s.trim().is_empty() => Ok(Some(s)), _ => self.wrong(name, "text") }
    }
    fn yes(&self, name: &str) -> Result<bool, Bad> { match self.get(name) { None => Ok(false), Some(Value::Bool(b)) => Ok(*b), _ => self.wrong(name, "true or false") } }

    fn numbers<const N: usize>(&self, name: &str, wants: &str, fits: impl Fn(f64) -> bool) -> Result<Option<[f32; N]>, Bad> {
        let Some(v) = self.get(name) else { return Ok(None) };
        let all = if N == 1 { std::slice::from_ref(v) } else { v.as_array().map_or(&[][..], Vec::as_slice) };
        if all.len() != N { return self.wrong(name, wants) }
        let mut out = [0.0; N];
        for (to, v) in out.iter_mut().zip(all) { match v.as_f64().filter(|n| fits(*n)) { Some(n) => *to = n as f32, None => return self.wrong(name, wants) } }
        Ok(Some(out))
    }

    /// Two whole numbers from 1 on.
    fn cells(&self, name: &str) -> Result<Option<[u32; 2]>, Bad> {
        let whole = |v: &Value| v.as_f64().filter(|n| n.fract() == 0.0 && (1.0..=MAX_SIDE as f64).contains(n)).map(|n| n as u32);
        match self.get(name) {
            None => Ok(None),
            Some(v) => match v.as_array().map(|a| a.iter().map(whole).collect::<Vec<_>>()).as_deref() {
                Some([Some(a), Some(b)]) => Ok(Some([*a, *b])),
                _ => self.wrong(name, &format!("columns and rows, such as [8, 5], each from 1 to {MAX_SIDE}")),
            },
        }
    }

    fn path(&self, name: &str, ends: &[&str]) -> Result<Option<&'a str>, Bad> {
        let Some(path) = self.text(name)? else { return Ok(None) };
        let small = path.to_lowercase();
        if inside(path) && ends.iter().any(|e| small.ends_with(e)) { return Ok(Some(path)) }
        self.wrong(name, &format!("a file that ends in {}, with its path from the project's folder", ends[0]))
    }

    fn data(&self) -> Result<Vec<(String, Data)>, Bad> {
        let Some(v) = self.get("data") else { return Ok(vec![]) };
        let Some(all) = v.as_object() else { return self.wrong("data", "names with values") };
        data(all, &self.way[..], &self.who)
    }
}

/// The rows of a text. The line break at its end begins no other.
fn rows(text: &str) -> impl Iterator<Item = &str> { text.strip_suffix('\n').unwrap_or(text).split('\n') }

/// Reads rows of characters into cells. `who` begins each sentence, `what` is what a row has too many of.
fn fill<T: Copy>(text: &str, size: [u32; 2], way: Way, who: &str, what: &str, none: T, mut cell: impl FnMut(char) -> Result<T, String>) -> Result<Vec<T>, Bad> {
    let [cols, high] = size.map(|n| n as usize);
    let mut out = vec![none; cols * high];
    for (r, row) in rows(text).enumerate() {
        let place = r.to_string();
        let wrong = |says: String| bad(&[way, &[&place]].concat(), says);
        if r >= high { return wrong(format!("{who} has {} rows, but the map is {high} high.", rows(text).count())) }
        for (c, letter) in row.chars().enumerate() {
            if c >= cols { return wrong(format!("{who}, row {r} has {} {what}, but the map is {cols} wide.", row.chars().count())) }
            match cell(letter) { Ok(v) => out[r * cols + c] = v, Err(e) => return wrong(format!("{who}, row {r}, column {c}: {e}")) }
        }
    }
    Ok(out)
}

fn layer(id: &str, v: &Value, size: [u32; 2]) -> Result<Layer, Bad> {
    let way = vec!["layers", id];
    if !is_id(id) { return bad(&way, format!("The id of a layer has only letters, digits, - and _, but one is \"{id}\".")) }
    let called = v["name"].as_str().filter(|n| !n.trim().is_empty()).unwrap_or(id);
    let s = Section::new(v, way, called.into(), &["name", "hidden", "locked", "legend", "rows"])?;
    let mut legend: Vec<(char, String)> = vec![];
    if let Some(all) = s.get("legend") {
        let Some(all) = all.as_object() else { return s.wrong("legend", "characters with the names of tiles, such as {g: grass}") };
        if all.len() > u16::MAX as usize { return s.wrong("legend", "shorter: it has more than 65535 characters") }
        for (key, name) in all {
            let wrong = |says: String| bad(&["layers", id, "legend", key], format!("{called}, legend: {says}"));
            let mut chars = key.chars();
            let (Some(c), None) = (chars.next(), chars.next()) else { return wrong(format!("\"{key}\" is not one character.")) };
            if !lettered(c) { return wrong(format!("{key:?} cannot stand for a tile. A dot and a space are empty cells, and quotes and backslashes are not used.")) }
            match name.as_str() {
                Some(n) if !n.is_empty() && n.chars().all(|c| c.is_alphanumeric() || c == '-') => legend.push((c, n.into())),
                _ => return wrong(format!("{key} has to be the name of a tile: letters, digits and dashes.")),
            }
        }
    }
    let places: HashMap<char, u16> = legend.iter().zip(1..).map(|(l, i)| (l.0, i)).collect();
    let cells = fill(match s.get("rows") { None => "", Some(Value::String(t)) => t, _ => return s.wrong("rows", "text, a line for each row after a |") }, size, &["layers", id, "rows"], called, "tiles", 0, |c| match c {
        '.' | ' ' => Ok(0),
        c => places.get(&c).copied().ok_or_else(|| format!("{c} is not in the legend.")),
    })?;
    Ok(Layer { id: id.into(), name: s.text("name")?.map(str::to_owned), hidden: s.yes("hidden")?, locked: s.yes("locked")?, legend, cells })
}

/// The `data` of a section: names with values, each its own kind. `way` and `who` name the section in a sentence.
fn data(all: &Values<String, Value>, way: &[&str], who: &str) -> Result<Vec<(String, Data)>, Bad> {
    all.iter().map(|(name, v)| {
        let says = |what: &str| bad(&[way, &["data", name]].concat(), format!("{who}: {name} in data {what}"));
        Ok((name.clone(), match v {
            Value::Bool(b) => Data::Yes(*b),
            Value::Number(n) => Data::Number(n.as_f64().unwrap_or_default()),
            Value::String(s) => match s.strip_prefix('@') {
                None => Data::Text(s.clone()),
                Some(rest) if rest.starts_with('@') => Data::Text(rest.into()),
                Some(id) if is_id(id) => Data::Link(id.into()),
                Some(_) => return says("begins with @, but no id follows. For text that begins with @, write @@."),
            },
            _ => return says("has to be text, a number, or true or false."),
        }))
    }).collect()
}

pub(crate) fn object(id: &str, v: &Value) -> Result<Object, Bad> {
    let way = vec!["objects", id];
    if !is_id(id) { return bad(&way, format!("The id of an object has only letters, digits, - and _, but one is \"{id}\".")) }
    let s = Section::new(v, way, id.into(), &["name", "clip", "kind", "at", "high", "covers", "set", "data"])?;
    let set = match s.get("set") { None => Values::new(), Some(v @ Value::Object(_)) => match even(v) { Value::Object(o) => o, _ => Values::new() }, _ => return s.wrong("set", "names with values") };
    let clip = s.path("clip", &[".clip.yaml", ".clip.json"])?.map(str::to_owned);
    if clip.is_none() && !set.is_empty() { return s.wrong("set", "left out without a clip. Values for the game go in data") }
    let Some(at) = s.numbers("at", "a column and a row, such as [4.5, 1]", |n| n.abs() <= FAR)? else { return s.missing("at") };
    Ok(Object {
        id: id.into(), clip, at, set,
        name: s.text("name")?.map(str::to_owned),
        kind: s.text("kind")?.map(str::to_owned),
        high: s.numbers::<1>("high", "a number of steps, 0 or more", |n| (0.0..=FAR).contains(&n))?.map_or(0.0, |n| n[0]),
        covers: s.cells("covers")?,
        data: s.data()?,
    })
}

fn view(v: &Value) -> Result<View, Bad> {
    let s = Section::new(v, vec!["view"], "The view".into(), &["kind", "size", "up"])?;
    let kind = match s.text("kind")? { Some("square") => Look::Square, Some("iso") => Look::Iso, None => return s.missing("kind"), _ => return s.wrong("kind", "square or iso") };
    let Some(size) = s.numbers("size", "the width and height of a tile, such as [64, 32], each from 1 to 4096", |n| (1.0..=4096.0).contains(&n))? else { return s.missing("size") };
    let up = s.numbers::<1>("up", "a number from 0 to 4096", |n| (0.0..=4096.0).contains(&n))?.map_or(0.0, |n| n[0]);
    Ok(View { kind, size, up })
}

pub(crate) fn data_value(data: &[(String, Data)]) -> Value {
    Value::Object(data.iter().map(|(name, v)| (name.clone(), match v {
        Data::Text(s) if s.starts_with('@') => format!("@{s}").into(),
        Data::Text(s) => s.as_str().into(),
        Data::Number(n) => number(*n),
        Data::Yes(b) => (*b).into(),
        Data::Link(id) => format!("@{id}").into(),
    })).collect())
}

impl Layer {
    /// An empty layer with this id and name, with room for `cells` cells.
    #[cfg(feature = "edit")]
    pub(crate) fn empty(id: String, name: Option<String>, cells: usize) -> Layer {
        Layer { id, name, hidden: false, locked: false, legend: vec![], cells: vec![0; cells] }
    }
    /// What people call it.
    pub fn called(&self) -> &str { self.name.as_deref().unwrap_or(&self.id) }
    /// The characters with the names of their tiles.
    pub fn legend(&self) -> &[(char, String)] { &self.legend }
    /// Which tile of the legend stands in a cell, counted row by row. None where it is empty.
    pub fn sign(&self, place: usize) -> Option<usize> { (*self.cells.get(place)? as usize).checked_sub(1) }
    /// How many of its cells hold a tile.
    pub fn count(&self) -> usize { self.cells.iter().filter(|n| **n > 0).count() }
    /// One for each cell, row by row, to read. 0 is empty, otherwise the place in the legend, from 1.
    #[cfg(feature = "edit")]
    pub(crate) fn cells(&self) -> &[u16] { &self.cells }

    /// One for each cell, row by row, to change. 0 is empty, otherwise the place in the legend, from 1.
    #[cfg(feature = "edit")]
    pub(crate) fn cells_mut(&mut self) -> &mut Vec<u16> { &mut self.cells }
    /// The characters with the names of tiles, to change.
    #[cfg(feature = "edit")]
    pub(crate) fn legend_mut(&mut self) -> &mut Vec<(char, String)> { &mut self.legend }

    fn to_value(&self, cols: usize) -> Value {
        let mut o = Values::new();
        if let Some(n) = &self.name { o.insert("name".into(), n.as_str().into()); }
        for (name, yes) in [("hidden", self.hidden), ("locked", self.locked)] { if yes { o.insert(name.into(), true.into()); } }
        if !self.legend.is_empty() { o.insert("legend".into(), Value::Object(self.legend.iter().map(|(c, n)| (c.to_string(), n.as_str().into())).collect())); }
        // Empty rows at the end are left out.
        let full = self.cells.iter().rposition(|c| *c > 0).map_or(0, |i| i / cols + 1);
        if full > 0 { o.insert("rows".into(), text(&self.cells[..full * cols], cols, |c| c.checked_sub(1).map_or('.', |i| self.legend[i as usize].0)).into()); }
        Value::Object(o)
    }
}

/// Cells as rows of characters.
fn text<T: Copy>(cells: &[T], cols: usize, letter: impl Fn(T) -> char) -> String {
    let mut out = String::with_capacity(cells.len() + cells.len() / cols);
    for row in cells.chunks(cols) { out.extend(row.iter().map(|c| letter(*c))); out.push('\n'); }
    out
}

impl Object {
    /// What code calls it.
    pub fn called(&self) -> &str { self.name.as_deref().unwrap_or(&self.id) }

    fn to_value(&self) -> Value {
        let mut o = Values::new();
        for (name, v) in [("name", &self.name), ("clip", &self.clip), ("kind", &self.kind)] { if let Some(v) = v { o.insert(name.into(), v.as_str().into()); } }
        o.insert("at".into(), self.at.map(short).to_vec().into());
        if self.high != 0.0 { o.insert("high".into(), short(self.high)); }
        if let Some(c) = self.covers { o.insert("covers".into(), c.to_vec().into()); }
        if !self.set.is_empty() { o.insert("set".into(), even(&Value::Object(self.set.clone()))); }
        if !self.data.is_empty() { o.insert("data".into(), data_value(&self.data)); }
        Value::Object(o)
    }
}

/// Whether a JSON text has more values than anybody's map.
fn crowded(json: &str) -> bool {
    let (mut quoted, mut escaped, mut n) = (false, false, 0);
    for b in json.bytes() {
        match b {
            _ if escaped => escaped = false,
            b'\\' if quoted => escaped = true,
            b'"' => quoted = !quoted,
            b',' | b'[' | b'{' if !quoted => n += 1,
            _ => {}
        }
    }
    n > MAX_VALUES
}

impl Map {
    /// Makes a map of what a file holds, and checks everything that this one file can tell.
    pub fn from_value(v: &Value) -> Result<Map, Bad> {
        let s = Section::new(v, vec![], "The map".into(), &["strobe", "name", "size", "view", "tiles", "heights", "layers", "objects", "data"])?;
        match s.get("strobe") {
            None => return s.missing("strobe"),
            Some(v) if v.as_u64() == Some(VERSION) => {}
            Some(v) if v.as_u64().is_some_and(|n| n > VERSION) => return bad(&["strobe"], "This map was made with a newer Strobe. Update Strobe to open it."),
            _ => return s.wrong("strobe", "1"),
        }
        let Some(name) = s.text("name")? else { return s.missing("name") };
        let Some(size) = s.cells("size")? else { return s.missing("size") };
        let Some(view) = s.get("view").map(view).transpose()? else { return s.missing("view") };
        let Some(tiles) = s.path("tiles", &[".tiles.csv"])? else { return s.missing("tiles") };
        // Both before any room is made for cells.
        let none = Values::new();
        let section = |name: &str| match s.get(name) { None => Ok(&none), Some(Value::Object(o)) => Ok(o), _ => s.wrong(name, "a section, with a name for each") };
        let (layers, objects) = (section("layers")?, section("objects")?);
        if layers.len() > MAX_LAYERS { return bad(&["layers"], format!("The map has {} layers. It can have {MAX_LAYERS}.", layers.len())) }
        let cells = size[0] as usize * size[1] as usize;
        if cells * layers.len() > MAX_CELLS { return bad(&["size"], format!("{} layers of {} by {} are more than {MAX_CELLS} cells. Make the map smaller, or use fewer layers.", layers.len(), size[0], size[1])) }
        let heights = match s.get("heights") { None => "", Some(Value::String(t)) => t, _ => return s.wrong("heights", "text, a line for each row after a |") };
        let heights = fill(heights, size, &["heights"], "Heights", "characters", 0, |c| match c {
            '0'..='9' => Ok(c as u8 - b'0'),
            'a'..='z' => Ok(c as u8 - b'a' + 10),
            c => Err(format!("{c:?} is no height. Heights are 0 to 9, then a to z.")),
        })?;
        let mut out = Map { name: name.into(), size, view, tiles: tiles.into(), heights, layers: vec![], objects: vec![], data: s.data()? };
        for (id, v) in layers { out.layers.push(layer(id, v, size)?); }
        for (id, v) in objects { out.objects.push(object(id, v)?); }
        Ok(out)
    }

    /// The same map always gives the same value.
    pub fn to_value(&self) -> Value {
        let mut o = Values::new();
        let mut put = |name: &str, v: Value| o.insert(name.into(), v);
        put("strobe", VERSION.into());
        put("name", self.name.as_str().into());
        put("size", self.size.to_vec().into());
        let mut view = Values::from_iter([("kind".to_owned(), match self.view.kind { Look::Square => "square", Look::Iso => "iso" }.into()), ("size".into(), self.view.size.map(short).to_vec().into())]);
        if self.view.up != 0.0 { view.insert("up".into(), short(self.view.up)); }
        put("view", Value::Object(view));
        put("tiles", self.tiles.as_str().into());
        let cols = self.size[0] as usize;
        if self.heights.iter().any(|h| *h > 0) { put("heights", text(&self.heights, cols, letter).into()); }
        if !self.layers.is_empty() { put("layers", Value::Object(self.layers.iter().map(|l| (l.id.clone(), l.to_value(cols))).collect())); }
        if !self.objects.is_empty() { put("objects", Value::Object(self.objects.iter().map(|o| (o.id.clone(), o.to_value())).collect())); }
        if !self.data.is_empty() { put("data", data_value(&self.data)); }
        Value::Object(o)
    }

    /// Reads the map of a finished game: the JSON of `to_value`.
    pub fn parse(json: &str) -> Result<Map, String> {
        if json.len() > MAX_TEXT { return Err("This map is larger than 8 MB.".into()) }
        if crowded(json) { return Err(format!("This map has more than {MAX_VALUES} values.")) }
        let value = serde_json::from_str(json).map_err(|e| format!("This map cannot be read: {e}."))?;
        Map::from_value(&value).map_err(|b| b.says)
    }

    pub(crate) fn holds(&self, col: i32, row: i32) -> bool { (0..self.size[0] as i32).contains(&col) && (0..self.size[1] as i32).contains(&row) }

    /// How high each cell is, row by row, to read.
    #[cfg(feature = "edit")]
    pub(crate) fn heights(&self) -> &[u8] { &self.heights }

    /// How high each cell is, row by row, to change.
    #[cfg(feature = "edit")]
    pub(crate) fn heights_mut(&mut self) -> &mut Vec<u8> { &mut self.heights }
    pub(crate) fn place(&self, col: i32, row: i32) -> Option<usize> { self.holds(col, row).then(|| row as usize * self.size[0] as usize + col as usize) }

    /// The name of the tile that stands in a cell of a layer. None where it is empty, and outside.
    pub fn get(&self, layer: usize, col: i32, row: i32) -> Option<&str> {
        let layer = self.layers.get(layer)?;
        let n = *layer.cells.get(self.place(col, row)?)?;
        Some(&layer.legend.get(n.checked_sub(1)? as usize)?.1)
    }

    /// How high a cell is. Outside: 0.
    pub fn height(&self, col: i32, row: i32) -> u8 { self.place(col, row).map_or(0, |i| self.heights[i]) }
}
