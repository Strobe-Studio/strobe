//! A map to look at: moving over it, layers that are hidden for the moment, what can be shown over it, and something to see
//! in the place of everything without a picture. Only the editor and `strobe map picture` have this. A game draws none of it.
use crate::letters;
use crate::project::{Shelf, gather};
use crate::{Project, maps, yaml};
use serde::Deserialize;
use serde_json::{Map as Values, Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write;
use std::sync::Arc;
use strobe_map::{Look as Seen, Map, Object, Overlay, Seen as Has, TileSet, View, tile_at, tile_over};
use strobe_player::format::{color, hex};
use strobe_player::map::foot;
use strobe_player::{Art, Kind, Library, Mark, Painter, Placed, Scene, Shape, Sign, names};

/// What each kind of object looks like in the editor.
pub const KINDS: &str = "levels/kinds.yaml";

type P = [f32; 2];
type Rect = [f32; 4];

/// The names in the painter's library of what is only here. No file can be called so.
const MAP: &str = "?map";
const TILES: &str = "?tiles";
/// Numbers and names are drawn on tiles that are at least so many points wide.
const LEGIBLE: f32 = 28.0;
/// Free around a map that is seen as a whole, and in `picture` around the area, for its numbers.
const MARGIN: f32 = 28.0;
const CLOSEST: f32 = 16.0;
/// A small map does not fill the whole window.
const GROWN: f32 = 4.0;
/// The size of names and of the numbers along the edges, in points for a fifth of a letter.
const SMALL: f32 = 1.7;
/// The most names that are drawn, words that are listed, and letters of each in what the window is told.
const MOST: usize = 400;
const LISTED: usize = 40;
const LONG: usize = 60;

const RED: [u8; 4] = [239, 68, 68, 89];
const YELLOW: [u8; 3] = [250, 204, 21];
const GREEN: [u8; 4] = [34, 197, 94, 115];
const START: [u8; 4] = [255, 255, 255, 140];
/// For words. The last one is for all that are left.
const WORDS: [[u8; 3]; strobe_map::MOST_WORDS] = [[59, 130, 246], [249, 115, 22], [168, 85, 247], [20, 184, 166], [236, 72, 153], [234, 179, 8], [120, 53, 15], [71, 85, 105]];
const WORD: u8 = 140;
/// Laid over what is beside the area of a picture.
const BESIDE: [u8; 4] = [23, 24, 28, 170];

/// What is read of a kind so far. The rest is left alone.
#[derive(Clone, Debug, Default, PartialEq)]
struct Like { clip: Option<String>, set: BTreeMap<String, Value>, color: Option<[f32; 4]> }

/// What is shown over the map.
#[derive(Clone, Debug, Default, PartialEq)]
enum Over { #[default] Nothing, Column(String), Heights,
    /// Where one can walk from a cell. None: it is still to be pressed.
    From(Option<[i32; 2]>) }

/// What the window asks, as JSON such as {"do":"zoom","by":1.2,"x":10,"y":20}. Places are points in the view.
#[derive(Debug, Deserialize)]
#[serde(tag = "do", rename_all = "snake_case", deny_unknown_fields)]
pub enum Ask {
    /// How large the view is, and how many pixels a point has.
    Room { w: f32, h: f32, ratio: f32 },
    Zoom { by: f32, x: f32, y: f32 },
    Move { x: f32, y: f32 },
    /// Its own size, and as much as shows all of it.
    Own, Whole,
    Layer { id: String, on: bool },
    Objects { on: bool },
    Heights { on: bool },
    /// Shows a column of the tile set, or nothing.
    Show { column: Option<String> },
    /// The next cell that is pressed shows what can be reached from it.
    From,
    Press { x: f32, y: f32 },
}

/// A map with its tiles as they are drawn here.
struct Ready { map: Arc<Map>, tiles: Arc<TileSet>, library: Library, placed: Vec<Placed>,
    /// Names, and where the middle of each is, just below what it belongs to.
    names: Vec<(String, P)>,
    /// The cells whose uppermost tile lies there without a picture, and the drawing with its letters.
    letters: Vec<([i32; 2], Arc<str>)>,
    bounds: Rect,
    /// Whether tiles are pictures made of pixels, which are shown at whole sizes.
    pixels: bool }

/// The cells of an overlay by their colour, and the numbers on them.
#[derive(Default)]
struct Shown { marks: Vec<([u8; 4], Vec<[i32; 2]>)>, signs: Vec<([i32; 2], Arc<str>)>, words: Vec<String>, count: usize }

pub struct Look { project: Project, path: String, shelf: Shelf, files: Library, kinds_stamp: Option<String>, kinds: HashMap<String, Like>,
    /// The map and its tile set as they are in the files.
    map: Arc<Map>, tiles: Arc<TileSet>,
    /// What is wrong with the map, with its line, and with what else it needs.
    wrong: Option<yaml::Wrong>, note: Option<String>, kinds_note: Option<String>,
    ready: Ready, shown: Shown,
    /// The layers that were switched here, by their id.
    eyes: HashMap<String, bool>, objects: bool, over: Over,
    room: P, ratio: f32, whole: bool, middle: P, zoom: f32 }

/// A picture for `strobe map picture`: how large it is, and what it shows.
pub struct Frame { pub size: P, area: [i32; 4], cut: bool, middle: P, zoom: f32 }

fn short(text: &str) -> String { if text.chars().count() > LONG { text.chars().take(LONG - 1).chain(['…']).collect() } else { text.into() } }

/// Always the same colour for the same name.
fn color_of(name: &str) -> [f32; 4] {
    let n = name.bytes().fold(0x811c_9dc5u32, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193));
    let hue = (n ^ n >> 15) as f32 % 360.0 / 60.0;
    let (light, strong) = (0.62, 0.45);
    let part = |at: f32| { let d = (hue - at).rem_euclid(6.0); light - strong / 2.0 + strong * (if d < 3.0 { 2.0 - d } else { d - 4.0 }).clamp(0.0, 1.0) };
    [part(0.0), part(2.0), part(4.0), 1.0]
}

fn svg([x, y, r, b]: Rect, inside: &str) -> Option<Arc<Art>> { Art::parse(&format!("<svg viewBox=\"{x} {y} {} {}\">{inside}</svg>", (r - x).max(0.1), (b - y).max(0.1))).ok().map(Arc::new) }

fn around(points: impl IntoIterator<Item = P>) -> Rect { points.into_iter().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, [x, y]| [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)]) }
fn meet(a: &Rect, b: &Rect) -> bool { a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3] }

/// Letters with an edge around them, so that they can be read on every colour. The first point is their upper left corner.
fn outlined(text: &str, at: P, size: f32, ink: &str, edge: &str) -> String {
    let d = letters::path(text, at, size);
    format!("<path d=\"{d}\" fill=\"none\" stroke=\"{edge}\" stroke-width=\"{}\"/><path d=\"{d}\" fill=\"none\" stroke=\"{ink}\" stroke-width=\"{}\"/>", size * 2.4, size * 0.85)
}

/// Words as a drawing by themselves.
fn label(text: &str, size: f32, ink: &str, edge: &str) -> Option<Arc<Art>> { svg([-size * 1.5, -size * 1.5, (letters::wide(text) + 1.5) * size, (letters::HIGH + 1.5) * size], &outlined(text, [0.0, 0.0], size, ink, edge)) }

/// A number on a light plate. There may be thousands, so it has as few corners as can be.
fn plate(text: &str, size: f32) -> Option<Arc<Art>> {
    let b = [-size * 1.5, -size * 1.5, (letters::wide(text) + 1.5) * size, (letters::HIGH + 1.5) * size];
    svg(b, &format!("<path d=\"M{0} {1}H{2}V{3}H{0}Z\" fill=\"#ffffffa0\"/><path d=\"{4}\" fill=\"none\" stroke=\"#1f2430\" stroke-width=\"{size}\"/>", b[0], b[1], b[2], b[3], letters::path(text, [0.0, 0.0], size)))
}

/// How large words can be on top of a tile.
fn fits(view: &View, text: &str) -> f32 {
    let (w, h) = (letters::wide(text).max(1.0) / view.size[0], letters::HIGH / view.size[1]);
    // The top of an isometric tile gets narrower up and down.
    match view.kind { Seen::Iso => 0.8 / (w + h), Seen::Square => (0.8 / w).min(0.6 / h) }
}

/// The letters that tell one tile without a picture from another.
fn first(name: &str) -> String { name.chars().filter(|c| c.is_alphanumeric()).take(3).collect() }
/// Whether it is one flat cell. Its letters are put on it like numbers, so that they are never over each other.
fn lies(t: &strobe_map::Tile) -> bool { t.high <= 0.0 && t.slope.is_none() && t.covers == [1, 1] }

/// A flat cell or a plain box in the place of a tile's picture, with the first letters of its name, and how it is moved.
fn plain_box(map: &Map, t: &strobe_map::Tile) -> Option<(Arc<Art>, P)> {
    let view = &map.view;
    let [w, h] = t.covers.map(|n| n as f32);
    let corner = |x: f32, y: f32, high: f32| view.to_screen(x * w - 0.5, y * h - 0.5, high);
    let top = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)].map(|(x, y)| corner(x, y, t.high + t.slope.map_or(0.0, |s| s.part(x as f64, y as f64) as f32)));
    let bottom = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)].map(|(x, y)| corner(x, y, 0.0));
    let ink = color_of(&t.name);
    let mut inside = String::new();
    let mut face = |points: [P; 4], k: f32| { let _ = write!(inside, "<path d=\"M{}Z\" fill=\"{}\"/>", points.map(|[x, y]| format!("{x} {y}")).join("L"), hex([ink[0] * k, ink[1] * k, ink[2] * k, 1.0])); };
    if top != bottom {
        face([top[3], top[2], bottom[2], bottom[3]], 0.8);
        if view.kind == Seen::Iso { face([top[2], top[1], bottom[1], bottom[2]], 0.6); }
    }
    face(top, 1.0);
    if !lies(t) {
        let first = first(&t.name);
        let size = fits(view, &first);
        let middle = [0, 1].map(|i| top.iter().map(|p| p[i]).sum::<f32>() / 4.0);
        inside += &format!("<path d=\"{}\" fill=\"none\" stroke=\"#1f2430\" stroke-width=\"{size}\"/>", letters::path(&first, [middle[0] - letters::wide(&first) * size / 2.0, middle[1] - letters::HIGH * size / 2.0], size));
    }
    let b = around(top.into_iter().chain(bottom));
    let at = foot(map, [0, 0], t.covers.map(|n| n as i32), 0.0);
    Some((svg(b, &inside)?, [(b[0] + b[2]) / 2.0 - at[0], b[3] - at[1]]))
}

/// A flag whose pole stands on the middle of its lower edge.
fn flag(view: &View, ink: [f32; 4]) -> Scene {
    let k = view.size[0].min(view.size[1] * 2.0) / 64.0;
    let mut s = Scene { size: [44.0 * k, 44.0 * k], length: 1, ..Scene::new("Flag") };
    let cloth = Shape { fill: Some(hex(ink)), stroke: Some("#1f2430".into()), width: 1.5 * k, x: 22.0 * k, y: 3.0 * k, ..Shape::from_points("cloth", &[[0.0, 0.0], [19.0 * k, 7.5 * k], [0.0, 15.0 * k]], true) };
    let part = |id: &str, kind, [x, y, w, h]: Rect, fill: &str| Shape { fill: Some(fill.into()), ..Shape::new(id, kind, x * k, y * k, w * k, h * k) };
    s.layers[0].keys[0].shapes = vec![part("shadow", Kind::Ellipse, [15.0, 40.0, 14.0, 4.0], "#1f243066"), part("pole", Kind::Rect, [20.5, 2.0, 3.0, 40.0], "#1f2430"), cloth];
    s
}

/// The kinds in the text of their file. What is not known here is no mistake yet.
fn kinds_in(text: &str) -> Result<HashMap<String, Like>, yaml::Wrong> {
    let all = yaml::read(text)?;
    Ok(all["kinds"].as_object().into_iter().flatten().map(|(name, k)| {
        let stand = &k["stand_in"];
        (name.clone(), Like {
            clip: stand["clip"].as_str().filter(|c| names::is_clip(c)).map(str::to_owned),
            set: stand["set"].as_object().into_iter().flatten().map(|(n, v)| (n.clone(), v.clone())).collect(),
            color: k["color"].as_str().and_then(color),
        })
    }).collect())
}

fn nothing() -> Map { Map::parse(r#"{"strobe":1,"name":"?","size":[1,1],"view":{"kind":"square","size":[1,1]},"tiles":"a.tiles.csv"}"#).expect("a map with nothing in it") }

fn cell_of(o: &Object) -> [i32; 2] { o.at.map(|n| (n + 0.5).floor() as i32) }

impl Look {
    /// Reads a map with everything it shows. What is wrong is in `wrong`, and the file may be mended later.
    pub fn open(project: &Project, path: &str) -> Look {
        let map = Arc::new(nothing());
        let ready = Ready { map: map.clone(), tiles: Default::default(), library: Library::default(), placed: vec![], names: vec![], letters: vec![], bounds: [0.0, 0.0, 1.0, 1.0], pixels: false };
        let mut out = Look { project: project.clone(), path: path.into(), shelf: Shelf::default(), files: Library::default(), kinds_stamp: None, kinds: HashMap::new(), map, tiles: Default::default(), wrong: None, note: None, kinds_note: None, ready, shown: Shown::default(), eyes: HashMap::new(), objects: true, over: Over::Nothing, room: [1000.0, 600.0], ratio: 1.0, whole: true, middle: [0.0; 2], zoom: 1.0 };
        out.refresh();
        out
    }

    /// Reads again what was changed. Says whether something was. How it is looked at stays.
    pub fn refresh(&mut self) -> bool {
        let stamp = self.project.stamp(KINDS).unwrap_or_default();
        let mut changed = self.kinds_stamp.as_ref() != Some(&stamp);
        if changed {
            let read = if stamp.is_empty() { Ok(HashMap::new()) } else { self.project.read(KINDS).and_then(|(text, _)| kinds_in(&text).map_err(|w| format!("{KINDS}, line {}: {}", w.line, w.says))) };
            self.kinds_note = read.as_ref().err().cloned();
            self.kinds = read.unwrap_or_default();
            self.kinds_stamp = Some(stamp);
        }
        // Everything that is needed, as a scene that shows it.
        let mut all = Scene::new("Look");
        let shape = |kind, src: &str| Shape { src: Some(src.into()), ..Shape::new(src, kind, 0.0, 0.0, 1.0, 1.0) };
        all.layers[0].keys[0].shapes = [shape(Kind::Map, &self.path)].into_iter().chain(self.kinds.values().filter_map(|k| Some(shape(Kind::Clip, k.clip.as_ref()?)))).collect();
        changed |= gather(&self.project, &all, &mut self.shelf, &mut self.files).changed;
        if !changed { return false }
        let mut bounds = None;
        match self.shelf.maps.get(&self.path) {
            Some(map) => {
                // All of it stays where it is in view, unless the map itself has another size now.
                if self.map.size == map.size && self.map.view == map.view { bounds = Some(self.ready.bounds); }
                (self.map, self.wrong) = (map.clone(), None);
                self.note = self.project.tiles(&map.tiles).err().map(|e| format!("{}: {e}", map.tiles));
                self.tiles = self.files.tiles.get(&map.tiles).cloned().unwrap_or_default();
            }
            None => self.wrong = Some(match self.project.read(&self.path) {
                Err(says) => yaml::Wrong { line: 1, says },
                Ok((text, _)) => maps::read_map(&text).err().unwrap_or(yaml::Wrong { line: 1, says: "This map changed while it was read.".into() }),
            }),
        }
        // The last one that could be read stays, for when it is mended.
        if self.wrong.is_none() { self.prepare(); self.ready.bounds = bounds.unwrap_or(self.ready.bounds); self.cover(); }
        true
    }

    /// What is wrong with the map, and its line.
    pub fn wrong(&self) -> Option<&yaml::Wrong> { self.wrong.as_ref() }
    /// What is wrong beside the map.
    pub fn notes(&self) -> impl Iterator<Item = &String> { self.note.iter().chain(&self.kinds_note) }
    pub fn map(&self) -> &Map { &self.map }

    fn on(&self, layer: &strobe_map::Layer) -> bool { self.eyes.get(&layer.id).copied().unwrap_or(!layer.hidden) }

    // ---- What is drawn ----

    /// Makes what the painter gets: the map with the layers that are to be seen, and something for all that has no picture.
    fn prepare(&mut self) {
        let mut library = self.files.clone();
        let mut map = (*self.map).clone();
        map.tiles = TILES.into();
        for l in &mut map.layers { l.hidden = !self.eyes.get(&l.id).copied().unwrap_or(!l.hidden); }
        if !self.objects { map.objects.clear(); }
        let known: HashSet<&str> = library.clips.keys().chain(library.pictures.keys()).chain(library.art.keys()).map(String::as_str).collect();
        let (mut boxes, mut flat) = (vec![], HashMap::<String, Arc<str>>::new());
        let tiles = self.tiles.with(self.map.layers.iter().flat_map(|l| l.legend()).map(|(_, n)| n.as_str()), |t| {
            if t.show.as_deref().is_some_and(|s| known.contains(s)) { return }
            // What belongs to a cliff has a colour already when its picture is missing.
            let Some((art, by)) = plain_box(&self.map, t) else { return };
            let name = format!("?tile-{}", t.name);
            boxes.push((name.clone(), art));
            let text = first(&t.name);
            if lies(t) && let Some(art) = label(&text, fits(&self.map.view, &text) * 0.8, "#1f2430", "#ffffff00") {
                boxes.push((format!("?letters-{text}"), art));
                flat.insert(t.name.clone(), format!("?letters-{text}").into());
            }
            (t.show, t.set, [t.dx, t.dy]) = (Some(name), Values::new(), by);
        });
        library.art.extend(boxes);
        let mut written = vec![];
        if !flat.is_empty() {
            let shown: Vec<_> = map.layers.iter().filter(|l| !l.hidden).map(|l| (l, l.legend().iter().map(|(_, n)| flat.get(n)).collect::<Vec<_>>())).collect();
            for place in 0..map.size[0] as usize * map.size[1] as usize {
                let Some((tiles, i)) = shown.iter().rev().find_map(|(l, tiles)| Some((tiles, l.sign(place)?))) else { continue };
                if let Some(art) = tiles[i] { written.push(([(place % map.size[0] as usize) as i32, (place / map.size[0] as usize) as i32], art.clone())); }
            }
        }
        let (placed, names) = self.places(&map, &mut library);
        for (text, _) in &names { if let Some(a) = label(text, SMALL, "#ffffff", "#17181ccc") { library.art.insert(format!("?name-{text}"), a); } }
        let [cols, rows] = map.size.map(|n| n as i32);
        let pixels = tiles.iter().any(|t| t.show.as_ref().is_some_and(|s| library.pictures.contains_key(s)));
        let (map, tiles) = (Arc::new(map), Arc::new(tiles));
        library.maps.insert(MAP.into(), map.clone());
        library.tiles.insert(TILES.into(), tiles.clone());
        self.ready = Ready { map, tiles, library, placed, names, letters: written, bounds: [0.0; 4], pixels };
        self.ready.bounds = self.bounds([0, 0, cols - 1, rows - 1]);
    }

    /// What stands in the place of objects that a game shows nothing for, and their names.
    fn places(&self, map: &Map, library: &mut Library) -> (Vec<Placed>, Vec<(String, P)>) {
        let without = |o: &&Object| !o.clip.as_ref().is_some_and(|c| library.clips.contains_key(c));
        let all: Vec<&Object> = map.objects.iter().filter(without).collect();
        let mut beside: HashMap<[i32; 2], [usize; 2]> = HashMap::new();
        for o in &all { beside.entry(cell_of(o)).or_default()[0] += 1; }
        let (mut placed, mut names) = (vec![], vec![]);
        for o in all {
            let of = beside.entry(cell_of(o)).or_default();
            let (i, n) = (of[1] as f32, of[0] as f32);
            of[1] += 1;
            // Several on one cell stand side by side on the screen.
            let (k, by) = if n > 1.0 { (1.5 / n, (i - (n - 1.0) / 2.0) * 0.9 / n) } else { (1.0, 0.0) };
            let kind = o.kind.as_ref().and_then(|k| self.kinds.get(k));
            let stand = kind.and_then(|k| Some((k, k.clip.as_ref()?))).filter(|(_, c)| library.clips.contains_key(*c));
            let (src, set, opacity) = match stand {
                Some((k, clip)) => (clip.clone(), k.set.clone(), 0.6),
                None => {
                    let ink = kind.and_then(|k| k.color).unwrap_or_else(|| color_of(o.kind.as_deref().unwrap_or(o.called())));
                    let name = format!("?flag-{}", hex(ink));
                    library.clips.entry(name.clone()).or_insert_with(|| Arc::new(flag(&map.view, ink)));
                    (name, BTreeMap::new(), 1.0)
                }
            };
            let Some(size) = library.clips.get(&src).map(|c| c.size.map(|n| n * k)) else { continue };
            // A stand-in is as large as what it stands for, so it is in the middle of its cells. A flag marks the first one.
            let wide = o.covers.filter(|_| stand.is_some()).map_or([0.0; 2], |c| c.map(|n| (n as f32 - 1.0) / 2.0));
            let across = if map.view.kind == Seen::Iso { [by, -by] } else { [by, 0.0] };
            let at = [0, 1].map(|i| o.at[i] + wide[i] + across[i]);
            let high = strobe_map::ground(map, &self.tiles, at[0], at[1]) + o.high;
            names.push((short(o.called()), map.view.to_screen(at[0], at[1], high)));
            placed.push(Placed { map: MAP.into(), at: [at[0], at[1], o.high], covers: [0.6 * k; 2], clip: Shape { src: Some(src), set, opacity, ..Shape::new(o.id.as_str(), Kind::Clip, 0.0, 0.0, size[0], size[1]) } });
        }
        (placed, names)
    }

    /// What some cells take up on the screen with all that stands on them, in the map's own units.
    fn bounds(&self, [c0, r0, c1, r1]: [i32; 4]) -> Rect {
        let r = &self.ready;
        let (map, view) = (&*r.map, &r.map.view);
        let mut b = around([(c0, r0), (c1, r0), (c1, r1), (c0, r1)].into_iter().flat_map(|(c, r)| view.corners(c, r, 0.0)));
        let mut add = |[x, y]: P, [w, h]: P| b = [b[0].min(x - w / 2.0), b[1].min(y - h), b[2].max(x + w / 2.0), b[3].max(y)];
        let size = |src: &str| r.library.clips.get(src).map(|c| c.size).or_else(|| r.library.pictures.get(src).map(|p| p.size.map(|n| n as f32))).or_else(|| r.library.art.get(src).map(|a| a.size)).unwrap_or_default();
        let layers: Vec<(usize, Vec<Option<(P, P, [i32; 2])>>)> = map.layers.iter().enumerate().filter(|(_, l)| !l.hidden).map(|(i, l)| (i, l.legend().iter().map(|(_, n)| { let t = r.tiles.get(n)?; Some((size(t.show.as_ref()?), [t.dx, t.dy], t.covers.map(|n| n as i32))) }).collect())).collect();
        for (c, r) in (r0..=r1).flat_map(|r| (c0..=c1).map(move |c| (c, r))) {
            let high = map.height(c, r) as f32;
            if high > 0.0 { add(view.to_screen(c as f32, r as f32 + 0.5, high), view.size); }
            for (l, tiles) in &layers {
                let Some((size, by, covers)) = map.layers[*l].sign(r as usize * map.size[0] as usize + c as usize).and_then(|i| tiles[i]) else { continue };
                let [x, y] = foot(map, [c, r], covers, high);
                add([x + by[0], y + by[1]], size);
            }
        }
        let inside = |[c, r]: P| (c0 as f32 - 0.5..=c1 as f32 + 0.5).contains(&c) && (r0 as f32 - 0.5..=r1 as f32 + 0.5).contains(&r);
        let ground = |c: f32, r: f32| strobe_map::ground(map, &self.tiles, c, r);
        for o in map.objects.iter().filter(|o| inside(o.at)) { if let Some(c) = o.clip.as_ref().and_then(|c| r.library.clips.get(c)) { add(view.to_screen(o.at[0], o.at[1], ground(o.at[0], o.at[1]) + o.high), c.size); } }
        for p in r.placed.iter().filter(|p| inside([p.at[0], p.at[1]])) { add(view.to_screen(p.at[0], p.at[1], ground(p.at[0], p.at[1]) + p.at[2]), [p.clip.w, p.clip.h]); }
        b
    }

    /// Works out what lies over the map.
    fn cover(&mut self) {
        if let Over::Column(c) = &self.over && !self.tiles.own().any(|o| o == c) { self.over = Over::Nothing; }
        let what = match &self.over { Over::Nothing | Over::From(None) => { self.shown = Shown::default(); return } Over::Column(c) => Overlay::Column(c.clone()), Over::Heights => Overlay::Heights, Over::From(Some(c)) => Overlay::From(*c) };
        let cells = strobe_map::overlay(&self.map, &self.tiles, &what);
        let mut by: BTreeMap<[u8; 4], Vec<[i32; 2]>> = BTreeMap::new();
        let (mut signs, mut sizes) = (vec![], HashMap::<String, (f32, Arc<str>)>::new());
        let count = cells.len();
        let view = self.map.view;
        for (cell, has) in cells {
            let ink = match (&what, has) {
                (Overlay::From(_), _) => GREEN,
                (_, Has::No) => RED,
                (_, Has::Word(n)) => { let [r, g, b] = WORDS[n]; [r, g, b, WORD] }
                (_, Has::Share(k, text)) => {
                    let text = if text.len() > 6 { text.parse::<f64>().map_or(text, |n| format!("{n:.2}")) } else { text };
                    let of = sizes.entry(text).or_insert_with_key(|text| (fits(&view, text).min(fits(&view, "00")) * 0.8, format!("?number-{text}").into()));
                    signs.push((cell, of.1.clone()));
                    let [r, g, b] = YELLOW;
                    [r, g, b, (k * 153.0).round() as u8]
                }
            };
            if ink[3] > 0 { by.entry(ink).or_default().push(cell); }
        }
        if let Overlay::From(c) = what { by.entry(START).or_default().push(c); }
        let words = if let Overlay::Column(c) = &what { strobe_map::words(&self.map, &self.tiles, c) } else { vec![] };
        for (text, (size, name)) in &sizes { if let Some(a) = plate(text, *size) { self.ready.library.art.insert(name.to_string(), a); } }
        self.shown = Shown { marks: by.into_iter().collect(), signs, words, count };
    }

    // ---- How it is looked at ----

    /// The place in the middle of a view and the zoom.
    fn view(&self, room: P) -> (P, f32) { if self.whole { self.whole_in(self.ready.bounds, room, MARGIN, GROWN) } else { (self.middle, self.zoom) } }

    /// The view that draws a room of `room` points: the middle in the map's own points, and the zoom. The same numbers
    /// the picture uses for that room, so that a line drawn over the map lands on the right cell.
    pub fn seen(&self, room: P) -> (P, f32) { self.view(room) }

    fn whole_in(&self, b: Rect, room: P, margin: f32, most: f32) -> (P, f32) {
        let zoom = [0, 1].map(|i| (room[i] - margin * 2.0).max(1.0) / (b[i + 2] - b[i]).max(1.0));
        let zoom = zoom[0].min(zoom[1]).min(most);
        // Pixels stay equal squares.
        let k = zoom * self.ratio;
        ([(b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0], if self.ready.pixels && k > 1.0 { k.floor() / self.ratio } else { zoom })
    }

    /// The painter shows pictures made of pixels at a whole size when it is near. Here too, so that the pointer means the same.
    fn near(&self, zoom: f32) -> f32 {
        let k = zoom * self.ratio;
        if self.ready.pixels && k >= 0.98 && (k - k.round()).abs() <= 0.02 * k.round() { k.round() / self.ratio } else { zoom }
    }

    fn set_view(&mut self, middle: P, zoom: f32) {
        // Some of the map is always there.
        let b = self.ready.bounds;
        self.middle = [0, 1].map(|i| middle[i].clamp(b[i], b[i + 2].max(b[i])));
        self.zoom = zoom;
        self.whole = false;
    }

    /// The cell under a point of the view.
    fn cell(&self, at: P) -> Option<[i32; 2]> {
        let (middle, zoom) = self.view(self.room);
        let p = [0, 1].map(|i| middle[i] + (at[i] - self.room[i] / 2.0) / zoom);
        tile_at(&self.map, &self.tiles, p).map(|(c, r)| [c, r])
    }

    pub fn run(&mut self, ask: Ask) {
        match ask {
            Ask::Room { w, h, ratio } => { self.room = [w.max(1.0), h.max(1.0)]; self.ratio = if ratio > 0.0 { ratio } else { 1.0 }; }
            Ask::Whole => self.whole = true,
            Ask::Own => { let (middle, _) = self.view(self.room); self.set_view(middle, 1.0); }
            Ask::Move { x, y } => { let (middle, zoom) = self.view(self.room); self.set_view([middle[0] - x / zoom, middle[1] - y / zoom], zoom); }
            Ask::Zoom { by, x, y } => {
                if !(by.is_finite() && by > 0.0) { return }
                let (middle, was) = self.view(self.room);
                let least = self.whole_in(self.ready.bounds, self.room, MARGIN, 1.0).1.min(0.1);
                let zoom = self.near((was * by).clamp(least, CLOSEST));
                let from = [x - self.room[0] / 2.0, y - self.room[1] / 2.0];
                self.set_view([0, 1].map(|i| middle[i] + from[i] / was - from[i] / zoom), zoom);
            }
            Ask::Layer { id, on } => { self.eyes.insert(id, on); self.eyes_moved(); }
            Ask::Objects { on } => { self.objects = on; self.eyes_moved(); }
            Ask::Heights { on } => { self.over = if on { Over::Heights } else { Over::Nothing }; self.cover(); }
            Ask::Show { column } => { self.over = column.map_or(Over::Nothing, Over::Column); self.cover(); }
            Ask::From => { self.over = Over::From(None); self.cover(); }
            Ask::Press { x, y } => if matches!(self.over, Over::From(_)) && let Some(c) = self.cell([x, y]) { self.over = Over::From(Some(c)); self.cover(); }
        }
    }

    fn eyes_moved(&mut self) {
        // The view stays where it is, also when it showed all of the map and less stands on it now.
        let bounds = self.ready.bounds;
        self.prepare();
        self.ready.bounds = bounds;
        self.cover();
    }

    /// Everything the window shows beside the map. It stays small whatever the map is like.
    pub fn state(&self) -> Value {
        let map = &self.map;
        let word = |(i, w): (usize, &String)| { let [r, g, b] = WORDS[i.min(WORDS.len() - 1)]; json!({ "word": short(w), "color": format!("#{r:02x}{g:02x}{b:02x}") }) };
        json!({
            "path": self.path, "name": short(&map.name), "size": map.size, "view": if map.view.kind == Seen::Iso { "isometric" } else { "square" },
            "layers": map.layers.iter().rev().map(|l| json!({ "id": l.id, "name": short(l.called()), "on": self.on(l) })).collect::<Vec<_>>(),
            "objects": self.objects, "columns": self.tiles.own().take(LISTED).collect::<Vec<_>>(),
            "heights": self.over == Over::Heights,
            "column": if let Over::Column(c) = &self.over { Some(c) } else { None },
            "from": if let Over::From(c) = &self.over { json!({ "cell": c, "count": if c.is_some() { self.shown.count } else { 0 } }) } else { Value::Null },
            "words": self.shown.words.iter().enumerate().take(LISTED).map(word).collect::<Vec<_>>(), "more": self.shown.words.len().saturating_sub(LISTED),
            "zoom": self.view(self.room).1,
            "wrong": self.wrong.as_ref().map(|w| json!({ "line": w.line, "says": w.says })),
            "note": self.notes().next(),
        })
    }

    /// What is on the cell under a point of the view. Null outside the map.
    pub fn at(&self, at: P) -> Value {
        let Some([c, r]) = self.cell(at) else { return Value::Null };
        let on = |o: &&Object| { let first = cell_of(o); let wide = o.covers.unwrap_or([1, 1]); (0..2).all(|i| (first[i]..first[i].saturating_add(wide[i] as i32)).contains(&[c, r][i])) };
        let tiles: Vec<Value> = (0..self.map.layers.len()).rev().filter_map(|l| Some(json!({ "layer": short(self.map.layers[l].called()), "tile": short(tile_over(&self.map, &self.tiles, l, [c, r])?) }))).collect();
        json!({ "column": c, "row": r, "height": self.map.height(c, r), "tiles": tiles, "objects": self.map.objects.iter().filter(on).take(LISTED).map(|o| short(o.called())).collect::<Vec<_>>() })
    }

    // ---- Drawing ----

    /// Draws it in a view of w by h pixels, `ratio` of them to a point.
    pub fn paint(&self, p: &mut Painter, w: f32, h: f32, ratio: f32) {
        let room = [w / ratio, h / ratio];
        let (middle, zoom) = self.view(room);
        self.draw(p, room, ratio, middle, zoom, &[]);
    }

    /// Draws the map and names over it. `edge` is what is written beside the map, in points.
    fn draw(&self, p: &mut Painter, room: P, ratio: f32, middle: P, zoom: f32, edge: &[(Arc<Art>, P)]) {
        p.begin([0.0, 0.0], ratio);
        let (r, view) = (&self.ready, &self.ready.map.view);
        let half = room.map(|n| n / zoom / 2.0);
        let near = |c: i32, r: i32, more: f32| { let at = view.to_screen(c as f32, r as f32, self.map.height(c, r) as f32); (0..2).all(|i| (at[i] - middle[i]).abs() <= half[i] + view.size[i] * more) };
        let on_screen = |at: P| [0, 1].map(|i| (at[i] - middle[i]) * zoom + room[i] / 2.0);
        // Names and numbers never lie over each other: what comes first has its place.
        let mut taken: Vec<Rect> = vec![];
        let box_of = |art: &Art, [x, y]: P| [x - art.size[0] / 2.0, y - art.size[1] / 2.0, x + art.size[0] / 2.0, y + art.size[1] / 2.0];
        let free = |b: &Rect, taken: &[Rect]| !taken.iter().any(|t| meet(b, t));
        let mut texts: Vec<(Arc<Art>, Rect)> = vec![];
        for (art, at) in edge {
            let b = box_of(art, *at);
            if free(&b, &taken) { taken.push(b); texts.push((art.clone(), b)); }
        }
        let legible = view.size[0] * zoom >= LEGIBLE;
        if legible {
            for (text, at) in &r.names {
                let Some(art) = r.library.art.get(&format!("?name-{text}")) else { continue };
                let [x, y] = on_screen(*at);
                if texts.len() >= MOST || !(-100.0..room[0] + 100.0).contains(&x) || !(-100.0..room[1] + 100.0).contains(&y) { continue }
                // Below what it belongs to, or a line further down when there is something already.
                let line = art.size[1];
                let place = (0..4).map(|n| box_of(art, [x, y + line * (n as f32 + 0.8)])).find(|b| free(b, &taken));
                if let Some(b) = place { taken.push(b); texts.push((art.clone(), b)); }
            }
        }
        for (color, cells) in &self.shown.marks {
            let cells: Vec<_> = cells.iter().filter(|c| near(c[0], c[1], 1.0)).copied().collect();
            if !cells.is_empty() { p.marks.push(Mark { map: MAP.into(), cells, color: *color }); }
        }
        if legible {
            // A number is before the letters of its tile.
            let mut full = HashSet::new();
            for (cell, name) in self.shown.signs.iter().chain(&r.letters) {
                if !near(cell[0], cell[1], 1.0) || full.contains(cell) { continue }
                let Some(art) = r.library.art.get(&**name) else { continue };
                let at = on_screen(view.to_screen(cell[0] as f32, cell[1] as f32, strobe_map::ground(&self.map, &self.tiles, cell[0] as f32, cell[1] as f32)));
                let half = art.size.map(|n| n * zoom / 2.0);
                if free(&[at[0] - half[0], at[1] - half[1], at[0] + half[0], at[1] + half[1]], &taken) { p.signs.push(Sign { map: MAP.into(), cell: *cell, art: name.to_string(), zoom: 1.0 }); full.insert(*cell); }
            }
        }
        p.placed = r.placed.clone();
        let look = view.to_ground(middle);
        p.shape(&Shape { src: Some(MAP.into()), look: Some(look), zoom, ..Shape::new(MAP, Kind::Map, 0.0, 0.0, room[0], room[1]) }, &r.library);
        if texts.is_empty() { return }
        // What was made for this picture alone has no name in the library yet.
        let mut words = Library::default();
        for (i, (art, [x, y, right, bottom])) in texts.into_iter().enumerate() {
            let name = format!("?text-{i}");
            words.art.insert(name.clone(), art);
            p.shape(&Shape::art(&name, &name, x, y, right - x, bottom - y), &words);
        }
    }

    // ---- A picture for the command ----

    /// The columns that can be shown over the map.
    pub fn columns(&self) -> Vec<&str> { self.tiles.own().collect() }

    /// A picture of the cells from one corner to the other, both with it, whose longer side has so many pixels. None: all of the map.
    pub fn frame(&self, area: Option<[i32; 4]>, longer: f32) -> Frame {
        let [w, h] = self.map.size.map(|n| n as i32);
        let whole = [0, 0, w - 1, h - 1];
        let a = area.unwrap_or(whole);
        let area = [a[0].min(a[2]).clamp(0, w - 1), a[1].min(a[3]).clamp(0, h - 1), a[0].max(a[2]).clamp(0, w - 1), a[1].max(a[3]).clamp(0, h - 1)];
        let b = if area == whole { self.ready.bounds } else { self.bounds(area) };
        let (bw, bh) = ((b[2] - b[0]).max(1.0), (b[3] - b[1]).max(1.0));
        let (middle, zoom) = self.whole_in(b, [longer; 2], MARGIN, CLOSEST);
        Frame { size: [bw, bh].map(|n| ((n * zoom + MARGIN * 2.0) / 2.0).ceil() * 2.0).map(|n| n.min(longer)), area, cut: area != whole, middle, zoom }
    }

    /// Draws such a picture, with the numbers of the columns and rows along its edges.
    pub fn picture(&mut self, p: &mut Painter, f: &Frame) {
        let (view, [c0, r0, c1, r1]) = (self.map.view, f.area);
        if f.cut {
            let [w, h] = self.map.size.map(|n| n as i32);
            let beside = (0..h).flat_map(|r| (0..w).map(move |c| [c, r])).filter(|[c, r]| !((c0..=c1).contains(c) && (r0..=r1).contains(r))).collect();
            self.shown.marks.push((BESIDE, beside));
            self.shown.signs.retain(|([c, r], ..)| (c0..=c1).contains(c) && (r0..=r1).contains(r));
        }
        let on_screen = |at: P| [0, 1].map(|i| (at[i] - f.middle[i]) * f.zoom + f.size[i] / 2.0);
        let mut edge = vec![];
        let iso = view.kind == Seen::Iso;
        // Columns run along the lower edge, and rows along the left one. Isometric: the lower left edge and the lower right one.
        let mut along = |from: i32, to: i32, column: bool| {
            let at = |n: i32| on_screen(match (column, iso) { (true, _) => view.to_screen(n as f32, r1 as f32 + 0.5, 0.0), (false, true) => view.to_screen(c1 as f32 + 0.5, n as f32, 0.0), (false, false) => view.to_screen(c0 as f32 - 0.5, n as f32, 0.0) });
            let by = match (column, iso) { (true, true) => [-13.0, 9.0], (false, true) => [13.0, 9.0], (true, false) => [0.0, 13.0], (false, false) => [-15.0, 0.0] };
            let (a, b) = (at(0), at(1));
            let apart = (b[0] - a[0]).hypot(b[1] - a[1]);
            let step = [1, 2, 5, 10, 20, 50, 100, 200, 500].into_iter().find(|s| *s as f32 * apart >= 24.0).unwrap_or(1000);
            for n in (from..=to).filter(|n| n % step == 0) {
                let Some(art) = label(&n.to_string(), SMALL, "#e5e7eb", "#17181c") else { continue };
                let [x, y] = at(n);
                edge.push((art, [x + by[0], y + by[1]]));
            }
        };
        along(c0, c1, true);
        along(r0, r1, false);
        self.draw(p, f.size, 1.0, f.middle, f.zoom, &edge);
        if f.cut { self.cover(); }
    }
}
