//! Draws maps made of tiles: what is seen of one, back to front, with the things that stand on it.
//! Tiles that do not move are kept as triangles in blocks of 16 by 16 cells, and copied from there.
use crate::art::{Art, Library, Paint};
use crate::format::{Kind, Scene, Shape};
use crate::paint::{At, Painter, Step, Vertex, toned};
use crate::picture::Picture;
use crate::play::{DEPTH, Place};
use lyon::math::{Transform, point, vector};
use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::sync::Arc;
use strobe_map::{Item, Look, Map, TileSet, ground, order, slope, weave};

type P = [f32; 2];

/// Something that moves on a map, handed over by a running game for each picture. It is never in a file.
#[derive(Clone, Debug)]
pub struct Placed {
    /// The id of the shape that shows the map.
    pub map: String,
    /// Column, row and steps above the ground there. The lower middle of the clip stands on it.
    pub at: [f32; 3],
    /// How many columns and rows it takes, around its place.
    pub covers: P,
    /// An instance of a clip. Its place is not used, its size is. Only one that `Living` gives is where its place says, in
    /// the map's own coordinates.
    pub clip: Shape,
}

/// Cells that are coloured for a while, such as those one can walk to. Never in a file either.
#[derive(Clone, Debug)]
pub struct Mark { pub map: String, pub cells: Vec<[i32; 2]>, pub color: [u8; 4] }

/// A drawing from the library that lies in the middle of a cell for a while, such as a number: over its colours, and under
/// all that stands. `zoom` 1 shows it at its own size.
#[derive(Clone, Debug)]
pub struct Sign { pub map: String, pub cell: [i32; 2], pub art: String, pub zoom: f32 }

/// How many columns and rows a block has.
const SIDE: i32 = 16;
/// The most memory that blocks take, in bytes. The oldest go first.
const ROOM: usize = 64 << 20;
/// The most maps that are known at a time.
const MAPS: usize = 16;
/// What lies flat over several cells is this much above the ground for each layer, so that it is over all of them.
const LIES: f32 = 0.002;
/// Coloured cells are over all that lies, and what stands is over those.
const MARKED: f32 = 0.066;
const STANDS: f32 = 0.07;
/// What an object takes when nothing says it: two of them side by side on a cell's edge do not overlap.
const USUAL: P = [0.6; 2];
/// How tall an object counts as, in steps, whatever its picture shows. So it goes under what is higher up.
const TALL: f32 = 1.0;

#[derive(Clone)]
enum Show { Nothing, Art(String, Arc<Art>), Picture(Arc<Picture>), Clip(Arc<Scene>, Box<Shape>) }

impl Show {
    fn same(&self, o: &Show) -> bool {
        match (self, o) { (Show::Nothing, Show::Nothing) => true, (Show::Art(_, a), Show::Art(_, b)) => Arc::ptr_eq(a, b), (Show::Picture(a), Show::Picture(b)) => Arc::ptr_eq(a, b), (Show::Clip(a, _), Show::Clip(b, _)) => Arc::ptr_eq(a, b), _ => false }
    }
}

/// A tile with what it shows.
struct Tile { show: Show, size: P, covers: [i32; 2], high: f32, shift: P,
    /// The tiles for the left and the right side of a cliff, or else their colours.
    sides: Result<[usize; 2], [[f32; 4]; 2]> }

/// An object of the map: the ground it takes, and its clip as it is to be drawn.
struct Thing { item: Item, shape: Shape }

/// What is worked out once for a map and its tile set.
struct Known { id: u64, map: Arc<Map>, set: Arc<TileSet>, tiles: Vec<Tile>,
    /// The layers that show, each with the tiles of its legend.
    layers: Vec<(usize, Vec<Option<usize>>)>,
    objects: Vec<Thing>,
    /// The clips of all objects, also those that are missing.
    clips: Vec<Option<Arc<Scene>>>,
    /// How far something can reach from the middle of its first cell: left, up, right, down.
    margin: [f32; 4],
    /// Whether tiles are pictures made of pixels, which have to meet pixel by pixel.
    pixels: bool,
    /// The cells under flat tiles that cover several.
    under: HashSet<[i32; 2]> }

/// A corner of a triangle, in the map's own coordinates.
struct Spot { at: P, push: P, grad: P, paint: u32 }
#[derive(PartialEq)]
enum Ink { Solid([f32; 4]), Gradient { radial: bool, stops: Vec<(f32, [f32; 4])> } }

/// A part of what an item shows: triangles of the block, or a tile that is drawn anew each time, with its upper left corner.
enum Piece { Mesh { spots: Range<u32>, indices: Range<u32> }, Tile(usize, P) }

/// 16 by 16 cells, for one step of zoom. The pieces lie in the order of the items.
#[derive(Default)]
struct Block { items: Vec<Item>, starts: Vec<u32>, pieces: Vec<Piece>,
    /// Which item is the ground of a cell, row by row.
    grounds: Vec<u32>,
    /// What goes over the block's edge, with its pieces.
    loose: Vec<(Item, Range<u32>)>,
    spots: Vec<Spot>, indices: Vec<u32>, inks: Vec<Ink> }

impl Block {
    fn bytes(&self) -> usize { self.items.capacity() * size_of::<Item>() + self.pieces.capacity() * size_of::<Piece>() + self.spots.capacity() * size_of::<Spot>() + (self.indices.capacity() + self.starts.capacity() + self.grounds.capacity()) * 4 + size_of::<Block>() }

    fn ink(&mut self, ink: Ink) -> u32 {
        let at = self.inks.iter().position(|i| *i == ink).unwrap_or_else(|| { self.inks.push(ink); self.inks.len() - 1 });
        at as u32
    }

    /// Keeps the triangles since then as a piece.
    fn piece(&mut self, spots: usize, indices: usize) { self.pieces.push(Piece::Mesh { spots: spots as u32..self.spots.len() as u32, indices: indices as u32..self.indices.len() as u32 }); }

    fn quad(&mut self, corners: [P; 4], color: [f32; 4]) {
        let (first, begins, paint) = (self.spots.len(), self.indices.len(), self.ink(Ink::Solid(color)));
        self.spots.extend(corners.map(|at| Spot { at, push: [0.0; 2], grad: [0.0; 2], paint }));
        self.indices.extend([0, 1, 2, 0, 2, 3].map(|i| i + first as u32));
        self.piece(first, begins);
    }
}

/// Something drawn by itself, to be put in many places of the same picture.
pub(crate) struct Stamp { vertices: Vec<Vertex>, indices: Vec<u32>, steps: Vec<Step> }

/// The maps and blocks that a painter keeps.
#[derive(Default)]
pub(crate) struct Kept { ids: u64, turn: u64, maps: HashMap<String, Arc<Known>>, blocks: HashMap<(u64, i8, i32, i32), (Arc<Block>, u64)>, bytes: usize }

impl Kept {
    fn drop_blocks(&mut self, gone: impl Fn(&(u64, i8, i32, i32), u64) -> bool) {
        let bytes = &mut self.bytes;
        self.blocks.retain(|k, (b, turn)| { let stays = !gone(k, *turn); if !stays { *bytes -= b.bytes(); } stays });
    }
}

fn show(src: Option<&str>, set: impl Iterator<Item = (String, serde_json::Value)>, library: &Library) -> Show {
    let Some(src) = src else { return Show::Nothing };
    if let Some(c) = library.clips.get(src) {
        let shape = Shape { src: Some(src.into()), set: set.collect(), ..Shape::new("", Kind::Clip, 0.0, 0.0, c.size[0], c.size[1]) };
        return Show::Clip(c.clone(), Box::new(shape))
    }
    library.pictures.get(src).map(|p| Show::Picture(p.clone())).or_else(|| library.art.get(src).map(|a| Show::Art(src.into(), a.clone()))).unwrap_or(Show::Nothing)
}

fn shown(t: &strobe_map::Tile, library: &Library) -> Show { show(t.show.as_deref(), t.set.iter().map(|(k, v)| (k.clone(), v.clone())), library) }

impl Known {
    /// Whether nothing it was made of has changed.
    fn fresh(&self, map: &Arc<Map>, set: &Arc<TileSet>, library: &Library) -> bool {
        // Only looked up here: making the instances anew for every picture would cost too much.
        let now = |t: &strobe_map::Tile, was: &Show| match (t.show.as_deref(), was) {
            (None, w) => matches!(w, Show::Nothing),
            (Some(n), Show::Clip(c, _)) => library.clips.get(n).is_some_and(|o| Arc::ptr_eq(o, c)),
            // One of these has no settings, so nothing is copied.
            (Some(n), w) => !library.clips.contains_key(n) && show(Some(n), std::iter::empty(), library).same(w),
        };
        Arc::ptr_eq(&self.map, map) && Arc::ptr_eq(&self.set, set) && set.iter().zip(&self.tiles).all(|(t, k)| now(t, &k.show))
            && map.objects.iter().zip(&self.clips).all(|(o, was)| match (o.clip.as_ref().and_then(|c| library.clips.get(c)), was) { (None, None) => true, (Some(a), Some(b)) => Arc::ptr_eq(a, b), _ => false })
    }

    fn foot(&self, [c, r]: [i32; 2], [w, h]: [i32; 2], high: f32) -> P { foot(&self.map, [c, r], [w, h], high) }

    /// The cells of a block: its first one, and the one after its last.
    fn cells(&self, [x, y]: [i32; 2]) -> [[i32; 2]; 2] { let [w, h] = self.map.size.map(|n| n as i32); [[x * SIDE, y * SIDE], [((x + 1) * SIDE).min(w), ((y + 1) * SIDE).min(h)]] }

    /// The tiles on a cell with their layers, the lowest first.
    fn on(&self, c: i32, r: i32) -> impl Iterator<Item = (usize, usize)> + '_ {
        let place = r as usize * self.map.size[0] as usize + c as usize;
        self.layers.iter().filter_map(move |(l, tiles)| Some((*l, tiles[self.map.layers[*l].sign(place)?]?)))
    }

    fn has(&self, cell: [i32; 2]) -> bool { cell.iter().zip(self.map.size).all(|(c, n)| (0..n as i32).contains(c)) }

    fn corners(&self, c: i32, r: i32) -> [P; 4] {
        let (high, side) = (self.map.height(c, r) as f32, slope(&self.map, &self.set, c, r));
        [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)].map(|(x, y)| self.map.view.to_screen(c as f32 - 0.5 + x, r as f32 - 0.5 + y, high + side.map_or(0.0, |s| s.part(x as f64, y as f64) as f32)))
    }
}

/// Where the foot of something stands that covers these cells: their front corner, or in the square view the middle of their lower edge.
pub fn foot(map: &Map, cell: [i32; 2], covers: [i32; 2], high: f32) -> P { foot_at(map, cell.map(|n| n as f32), covers, high) }

/// The same for something on its way from one cell to another.
pub fn foot_at(map: &Map, [c, r]: P, [w, h]: [i32; 2], high: f32) -> P {
    let front = r + h as f32 - 0.5;
    match map.view.kind { Look::Iso => map.view.to_screen(c + w as f32 - 0.5, front, high), Look::Square => map.view.to_screen(c + (w - 1) as f32 / 2.0, front, high) }
}

/// The point of the map that is in the middle of the box of a shape, in the map's own coordinates: those of its view.
fn middle(s: &Shape, map: &Map) -> P {
    let home = map.size.map(|n| (n as f32 - 1.0) / 2.0);
    let look = s.look.map_or(home, |l| [0, 1].map(|i| l[i] + (home[i] - l[i]) * s.homeward));
    map.view.to_screen(look[0], look[1], 0.0)
}

/// From the map's own coordinates to those of the box that shows it, whose upper left corner is 0, 0.
pub fn window(s: &Shape, map: &Map) -> Transform {
    let [x, y] = middle(s, map);
    Transform::translation(-x, -y).then_scale(s.zoom, s.zoom).then_translate(vector(s.w / 2.0, s.h / 2.0))
}

/// The ground that something of a game takes.
fn item(map: &Map, set: &TileSet, p: &Placed) -> Item {
    let [c, r, high] = p.at;
    standing([c, r], p.covers, ground(map, set, c, r) + high, 1)
}

/// The order in which things of a game are drawn on a map, back to front, as their places in the list.
pub(crate) fn ranks(map: &Map, set: &TileSet, placed: &[Placed]) -> Vec<usize> {
    let mut items: Vec<Item> = placed.iter().zip(0..).map(|(p, what)| Item { what, ..item(map, set, p) }).collect();
    order(&map.view, &mut items);
    items.iter().map(|i| i.what as usize).collect()
}

fn darker(c: [f32; 4]) -> [[f32; 4]; 2] { [0.8, 0.6].map(|k| [c[0] * k, c[1] * k, c[2] * k, 1.0]) }

fn meets(a: [f32; 4], b: [f32; 4]) -> bool { a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3] }

/// What stands on a map beside the blocks.
enum More { Loose(usize, usize), Object(usize), Placed(usize), Mark([i32; 2]) }

/// What is handed over for a map from outside.
struct Extra<'a> { placed: &'a [Placed], marks: &'a [Mark], signs: &'a [Sign] }

/// One drawing of a map.
struct Draw<'a> { known: &'a Known, at: At<'a>, blocks: Vec<Arc<Block>>,
    /// The colours of each block's inks in this picture, once they are needed.
    inks: Vec<Vec<([f32; 4], f32)>>,
    stamps: HashMap<usize, Stamp>,
    marks: HashMap<[i32; 2], Vec<[f32; 4]>>,
    signs: HashMap<[i32; 2], Vec<&'a Sign>> }

impl Painter {
    /// Draws what the box of a shape shows of its map.
    pub(crate) fn map(&mut self, s: &Shape, at: At) {
        let Some((src, map)) = s.src.as_ref().and_then(|n| at.library.maps.get_key_value(n)) else { return };
        let Some(set) = at.library.tiles.get(&map.tiles) else { return };
        if s.w <= 0.0 || s.h <= 0.0 || at.place.deep >= DEPTH { return }
        // A map inside of what stands on this one is another one.
        let (placed, marks, signs) = (std::mem::take(&mut self.placed), std::mem::take(&mut self.marks), std::mem::take(&mut self.signs));
        // A running game says itself what stands on its map, also of the map's own objects, and what is coloured.
        let given = at.living.map(|(l, id)| (l.placed(id), l.marks(id)));
        let (placed_now, marks_now) = given.as_ref().map_or((&placed[..], &marks[..]), |(p, m)| (p, m));
        let before = (self.view, self.scale, self.tone);
        let outline = s.path();
        self.clip(|p| p.fill(&outline, [1.0; 4]));
        self.tint(s);
        let known = self.know(src, map, set, at);
        let middle = middle(s, map);
        self.enter(window(s, map).then(&s.placing([s.w, s.h])));
        if known.pixels { self.settle(middle); }
        // A little more than the box, since the zoom may have been rounded.
        let half = [s.w, s.h].map(|n| n / s.zoom * 0.52);
        let seen = [middle[0] - half[0], middle[1] - half[1], middle[0] + half[0], middle[1] + half[1]];
        self.seen(&known, seen, s, Extra { placed: placed_now, marks: marks_now, signs: &signs }, at);
        (self.view, self.scale, self.tone) = before;
        self.unclip();
        (self.placed, self.marks, self.signs) = (placed, marks, signs);
    }

    /// Puts pictures on whole pixels, unless they are turned: the map's corner always, and the zoom when it is nearly a whole number.
    fn settle(&mut self, middle: P) {
        let v = self.view;
        if v.m12.abs() + v.m21.abs() > 1e-4 || v.m11 <= 0.0 || (v.m11 - v.m22).abs() > 1e-3 * v.m11 { return }
        let (at, whole) = (v.transform_point(point(middle[0], middle[1])), v.m11.round());
        let k = if whole >= 1.0 && (v.m11 - whole).abs() <= 0.02 * whole { whole } else { v.m11 };
        self.view = Transform::scale(k, k).then_translate(vector((at.x - middle[0] * k).round(), (at.y - middle[1] * k).round()));
        self.scale = k;
    }

    fn know(&mut self, src: &str, map: &Arc<Map>, set: &Arc<TileSet>, at: At) -> Arc<Known> {
        self.maps.turn += 1;
        if let Some(k) = self.maps.maps.get(src).filter(|k| k.fresh(map, set, at.library)) { return k.clone() }
        if let Some(old) = self.maps.maps.remove(src) { self.maps.drop_blocks(|k, _| k.0 == old.id); }
        if self.maps.maps.len() >= MAPS { self.maps.maps.clear(); self.maps.drop_blocks(|_, _| true); }
        self.maps.ids += 1;
        let known = Arc::new(self.learn(self.maps.ids, map, set, at));
        self.maps.maps.insert(src.into(), known.clone());
        known
    }

    fn learn(&mut self, id: u64, map: &Arc<Map>, set: &Arc<TileSet>, at: At) -> Known {
        let (view, [cols, rows]) = (map.view, map.size.map(|n| n as i32));
        let names: HashMap<&str, usize> = set.iter().enumerate().map(|(i, t)| (t.name.as_str(), i)).collect();
        let highest = (0..rows).flat_map(|r| (0..cols).map(move |c| (c, r))).map(|(c, r)| map.height(c, r)).max().unwrap_or(0);
        let mut tiles: Vec<Tile> = vec![];
        for t in set.iter() {
            let show = shown(t, at.library);
            let size = match &show { Show::Nothing => [0.0; 2], Show::Art(_, a) => a.size, Show::Picture(p) => p.size.map(|n| n as f32), Show::Clip(c, _) => c.size };
            let side = |end: &str| names.get(format!("{}-side-{end}", t.name).as_str()).copied();
            let sides = match (side("left"), side("right")) { (Some(a), Some(b)) => Ok([a, b]), _ => Err(if highest > 0 { darker(self.average(&show, at)) } else { [[0.0; 4]; 2] }) };
            tiles.push(Tile { show, size, covers: t.covers.map(|n| n as i32), high: t.high, shift: [t.dx, t.dy], sides });
        }
        let layers: Vec<_> = map.layers.iter().enumerate().filter(|(_, l)| !l.hidden).map(|(i, l)| (i, l.legend().iter().map(|(_, n)| names.get(n.as_str()).copied()).collect::<Vec<Option<usize>>>())).collect();
        // The cell itself, then each tile of the set as it stands on the cell [0, 0].
        let (from, [w, h]) = (view.to_screen(0.0, 0.0, 0.0), view.size);
        let mut margin = [-w / 2.0, -h / 2.0, w / 2.0, h / 2.0];
        for t in &tiles {
            let [x, y] = foot(map, [0, 0], t.covers, 0.0);
            let (x, y) = (x - from[0] + t.shift[0], y - from[1] + t.shift[1]);
            margin = [margin[0].min(x - t.size[0] / 2.0), margin[1].min(y - t.size[1]), margin[2].max(x + t.size[0] / 2.0), margin[3].max(y)];
        }
        margin[1] -= (highest as f32 + 1.0) * view.up;
        let clips: Vec<Option<Arc<Scene>>> = map.objects.iter().map(|o| at.library.clips.get(o.clip.as_ref()?).cloned()).collect();
        let objects = map.objects.iter().zip(&clips).filter_map(|(o, clip)| {
            let [w, h] = clip.as_ref()?.size;
            let high = ground(map, set, o.at[0], o.at[1]) + o.high;
            // Without a size of its own on the map its foot is its place. With one it stands as a tile does.
            let (item, at) = match o.covers {
                None => (standing(o.at, USUAL, high, 0), view.to_screen(o.at[0], o.at[1], high)),
                Some(n) => {
                    let (cell, n) = (o.at.map(|n| (n + 0.5).floor() as i32), n.map(|n| n as i32));
                    (stands(cell, n, high, high + TALL, 0), foot(map, cell, n, high))
                }
            };
            let shape = Shape { src: o.clip.clone(), set: o.set.iter().map(|(k, v)| (k.clone(), v.clone())).collect(), ..Shape::new(o.id.as_str(), Kind::Clip, at[0] - w / 2.0, at[1] - h, w, h) };
            Some(Thing { item, shape })
        }).collect();
        let pixels = tiles.iter().any(|t| matches!(t.show, Show::Picture(_)));
        let mut known = Known { id, map: map.clone(), set: set.clone(), tiles, layers, objects, clips, margin, pixels, under: HashSet::new() };
        let rug = |t: &Tile| t.high == 0.0 && t.covers != [1, 1];
        if known.layers.iter().flat_map(|(_, all)| all).flatten().any(|t| rug(&known.tiles[*t])) {
            let mut under = HashSet::new();
            for (c, r) in (0..rows).flat_map(|r| (0..cols).map(move |c| (c, r))) {
                for (_, t) in known.on(c, r) { let t = &known.tiles[t]; if rug(t) { under.extend((0..t.covers[1]).flat_map(|y| (0..t.covers[0]).map(move |x| [c + x, r + y]))); } }
            }
            known.under = under;
        }
        known
    }

    /// The colour of what something shows, all in all.
    fn average(&mut self, show: &Show, at: At) -> [f32; 4] {
        if let Show::Picture(p) = show { return whole(p) }
        let before = (self.view, self.scale, self.tone);
        (self.view, self.scale, self.tone) = (Transform::identity(), 1.0, crate::paint::PLAIN);
        let stamp = self.record(|p| match show {
            Show::Clip(c, s) => p.standing(s, c, at),
            Show::Art(name, a) => p.art(&Shape::art("", name.as_str(), 0.0, 0.0, a.size[0], a.size[1]), 1.0, at.library),
            _ => {}
        });
        (self.view, self.scale, self.tone) = before;
        // Each triangle counts by its surface.
        let mut sum = [0.0; 4];
        let mut add = |c: [f32; 4], by: f32| for (s, c) in sum.iter_mut().zip([c[0] * c[3], c[1] * c[3], c[2] * c[3], c[3]]) { *s += c * by; };
        for step in &stamp.steps {
            let (range, color) = match step { Step::Draw(r) => (r, None), Step::Picture { range, picture, .. } => (range, Some(whole(&self.pictures[*picture]))), _ => continue };
            for t in stamp.indices[range.start as usize..range.end as usize].as_chunks::<3>().0 {
                let [a, b, c] = t.map(|i| stamp.vertices[i as usize]);
                let size = ((b.pos[0] - a.pos[0]) * (c.pos[1] - a.pos[1]) - (b.pos[1] - a.pos[1]) * (c.pos[0] - a.pos[0])).abs();
                let own = if a.grad[2] == 0.0 { a.color } else { self.ramps[a.grad[2].abs() as usize - 1][128].map(|n| n as f32 / 255.0) };
                add(color.unwrap_or(own), size);
            }
        }
        if sum[3] <= 0.0 { return [0.5, 0.5, 0.5, 1.0] }
        [sum[0] / sum[3], sum[1] / sum[3], sum[2] / sum[3], 1.0]
    }

    /// Draws something apart from the picture, in the coordinates there are now.
    fn record(&mut self, paint: impl FnOnce(&mut Self)) -> Stamp {
        let before = (std::mem::take(&mut self.mesh), std::mem::take(&mut self.steps), std::mem::take(&mut self.clips), std::mem::take(&mut self.drawn));
        paint(self);
        self.finish();
        let out = Stamp { vertices: std::mem::take(&mut self.mesh.vertices), indices: std::mem::take(&mut self.mesh.indices), steps: std::mem::take(&mut self.steps) };
        (self.mesh, self.steps, self.clips, self.drawn) = before;
        out
    }

    /// Puts it somewhere in the picture, moved by so many pixels.
    fn paste(&mut self, s: &Stamp, by: P) {
        let plain = matches!(s.steps[..], [Step::Draw(_)]);
        if !plain { self.finish(); }
        let (first, from) = (self.mesh.vertices.len() as u32, self.mesh.indices.len() as u32);
        self.mesh.vertices.extend(s.vertices.iter().map(|v| Vertex { pos: [v.pos[0] + by[0], v.pos[1] + by[1]], ..*v }));
        self.mesh.indices.extend(s.indices.iter().map(|i| i + first));
        if plain { return }
        let moved = |r: &Range<u32>| r.start + from..r.end + from;
        self.steps.extend(s.steps.iter().map(|s| match s {
            Step::Draw(r) => Step::Draw(moved(r)),
            Step::Clip(r) => Step::Clip(moved(r)),
            Step::Unclip(r) => Step::Unclip(moved(r)),
            Step::Picture { range, picture, crisp, opacity, tone } => Step::Picture { range: moved(range), picture: *picture, crisp: *crisp, opacity: *opacity, tone: *tone },
            Step::Push { .. } | Step::Pop => s.clone(),
        }));
        self.drawn = self.mesh.indices.len() as u32;
    }

    /// The blocks that can be seen, the thing among them, and all of it drawn in its order.
    fn seen<'a>(&mut self, known: &'a Known, seen: [f32; 4], s: &Shape, Extra { placed, marks, signs }: Extra<'a>, at: At<'a>) {
        let (map, view) = (&*known.map, known.map.view);
        // Where the middle of a cell has to be for something on it to be seen.
        let [left, up, right, down] = known.margin;
        let reach = [seen[0] - right, seen[1] - down, seen[2] - left, seen[3] - up];
        let ends = [[0, 1], [2, 1], [2, 3], [0, 3]].map(|[x, y]| view.to_ground([reach[x], reach[y]]));
        let most = map.size.map(|n| (n as i32 - 1) / SIDE);
        let range = |i: usize| { let (a, b) = ends.iter().fold((f32::MAX, f32::MIN), |m, p| (m.0.min(p[i]), m.1.max(p[i]))); ((a / SIDE as f32).floor().max(0.0) as i32, (b / SIDE as f32).floor().min(most[i] as f32) as i32) };
        let step = self.scale.max(1e-6).log2().ceil().clamp(-20.0, 20.0) as i8;
        let ((x0, x1), (y0, y1)) = (range(0), range(1));
        let (mut blocks, mut begins, mut slots) = (vec![], vec![0u32], HashMap::new());
        for place in (y0..=y1).flat_map(|y| (x0..=x1).map(move |x| [x, y])) {
            let [a, b] = known.cells(place);
            let ends = [[a[0], a[1]], [b[0] - 1, a[1]], [b[0] - 1, b[1] - 1], [a[0], b[1] - 1]].map(|[c, r]| view.to_screen(c as f32, r as f32, 0.0));
            let around = ends.iter().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |m, p| [m[0].min(p[0]), m[1].min(p[1]), m[2].max(p[0]), m[3].max(p[1])]);
            if around[0] > reach[2] || around[2] < reach[0] || around[1] > reach[3] || around[3] < reach[1] { continue }
            let block = self.block(known, step, place);
            slots.insert(place, blocks.len());
            begins.push(begins[blocks.len()] + block.items.len() as u32);
            blocks.push(block);
        }
        let mut colors: HashMap<[i32; 2], Vec<[f32; 4]>> = HashMap::new();
        for m in marks.iter().filter(|m| m.map == s.id) {
            let mut had = HashSet::new();
            let color = toned(m.color.map(|n| n as f32 / 255.0), self.tone, 1.0);
            for c in &m.cells { if known.has(*c) && slots.contains_key(&c.map(|n| n / SIDE)) && had.insert(*c) { colors.entry(*c).or_default().push(color); } }
        }
        let mut lying: HashMap<[i32; 2], Vec<&Sign>> = HashMap::new();
        for g in signs.iter().filter(|g| g.map == s.id && known.has(g.cell) && slots.contains_key(&g.cell.map(|n| n / SIDE))) {
            colors.entry(g.cell).or_default();
            lying.entry(g.cell).or_default().push(g);
        }
        // What stands beside the blocks, and which grounds have a colour.
        let (mut more, mut items, mut marked) = (vec![], vec![], HashMap::new());
        let mut add = |m: More, item: Item| { items.push(Item { what: more.len() as u32, ..item }); more.push(m); };
        for (b, block) in blocks.iter().enumerate() { for (i, (item, _)) in block.loose.iter().enumerate() { add(More::Loose(b, i), *item); } }
        for (i, o) in known.objects.iter().enumerate().filter(|_| at.living.is_none()) { let s = &o.shape; if meets([s.x, s.y, s.x + s.w, s.y + s.h], seen) { add(More::Object(i), o.item); } }
        for (i, p) in placed.iter().enumerate().filter(|(_, p)| p.map == s.id) {
            let item = item(map, &known.set, p);
            let [w, h] = [p.clip.w, p.clip.h];
            let [x, y] = if at.living.is_some() { [p.clip.x + w / 2.0, p.clip.y + h] } else { view.to_screen(p.at[0], p.at[1], item.from[2] - STANDS) };
            if meets([x - w, y - h * 2.0, x + w, y + h], seen) { add(More::Placed(i), item); }
        }
        let mut cells: Vec<[i32; 2]> = colors.keys().copied().collect();
        cells.sort_unstable();
        for c in cells {
            let high = map.height(c[0], c[1]) as f32 + MARKED;
            // Under a flat tile over several cells a colour would not be seen, so it comes after that by itself.
            if known.under.contains(&c) { add(More::Mark(c), stands_at(c, [1, 1], high, high, u16::MAX)); continue }
            let place = c.map(|n| n / SIDE);
            let (slot, [a, b]) = (slots[&place], known.cells(place));
            marked.insert(begins[slot] + blocks[slot].grounds[((c[1] - a[1]) * (b[0] - a[0]) + c[0] - a[0]) as usize], c);
        }
        let mut draw = Draw { known, at, inks: vec![vec![]; blocks.len()], blocks, stamps: HashMap::new(), marks: colors, signs: lying };
        if more.is_empty() && marked.is_empty() {
            for b in 0..draw.blocks.len() { let all = 0..draw.blocks[b].starts[draw.blocks[b].items.len()]; self.pieces(&mut draw, b, all); }
            return
        }
        let grounds: Vec<Item> = draw.blocks.iter().flat_map(|b| b.items.iter().copied()).collect();
        let sorted = weave(&view, &grounds, &items);
        // Items of one block that follow each other are drawn at once.
        let (mut i, mut b) = (0, 0);
        while i < sorted.len() {
            let n = sorted[i];
            if let Some(m) = (n as usize).checked_sub(grounds.len()) {
                match &more[m] {
                    More::Loose(b, l) => { let r = draw.blocks[*b].loose[*l].1.clone(); self.pieces(&mut draw, *b, r); }
                    More::Object(o) => { let s = &known.objects[*o].shape; if let Some(c) = s.src.as_ref().and_then(|n| at.library.clips.get(n)) { self.standing(s, c, at); } }
                    More::Placed(p) => self.stand(&placed[*p], known, at),
                    More::Mark(c) => self.mark(&draw, *c),
                }
                i += 1;
                continue
            }
            if !(begins[b]..begins[b + 1]).contains(&n) { b = begins.partition_point(|s| *s <= n) - 1; }
            let mut end = n;
            loop {
                i += 1;
                if marked.contains_key(&end) || end + 1 >= begins[b + 1] || sorted.get(i) != Some(&(end + 1)) { break }
                end += 1;
            }
            let starts = &draw.blocks[b].starts;
            let range = starts[(n - begins[b]) as usize]..starts[(end + 1 - begins[b]) as usize];
            self.pieces(&mut draw, b, range);
            if let Some(c) = marked.get(&end) { self.mark(&draw, *c); }
        }
    }

    /// Something a game has put on the map.
    fn stand(&mut self, p: &Placed, known: &Known, at: At) {
        // The game has worked out where it is, since it asks for that as well.
        if at.living.is_some() { return self.shape_at(&p.clip, At { place: Place { deep: at.place.deep + 1, ..at.place }, ..at }) }
        let [c, r, high] = p.at;
        let [x, y] = known.map.view.to_screen(c, r, ground(&known.map, &known.set, c, r) + high);
        let before = (self.view, self.scale);
        self.enter(Transform::translation(x - p.clip.x - p.clip.w / 2.0, y - p.clip.y - p.clip.h));
        if let Some(c) = p.clip.src.as_ref().and_then(|n| at.library.clips.get(n)) { self.standing(&p.clip, c, at); }
        (self.view, self.scale) = before;
    }

    /// Fills the top of a cell with its colours, the later ones over the earlier, and puts its signs on it.
    fn mark(&mut self, draw: &Draw, cell: [i32; 2]) {
        let top = draw.known.corners(cell[0], cell[1]);
        let corners = top.map(|[x, y]| self.view.transform_point(point(x, y)).to_array());
        for color in draw.marks.get(&cell).into_iter().flatten() {
            let first = self.mesh.vertices.len() as u32;
            self.mesh.vertices.extend(corners.map(|pos| Vertex { pos, color: *color, grad: [0.0; 3] }));
            self.mesh.indices.extend([0, 1, 2, 0, 2, 3].map(|i| i + first));
        }
        for g in draw.signs.get(&cell).into_iter().flatten() {
            let Some(size) = draw.at.library.art.get(&g.art).map(|a| a.size.map(|n| n * g.zoom)) else { continue };
            let [x, y] = [0, 1].map(|i| top.iter().map(|p| p[i]).sum::<f32>() / 4.0 - size[i] / 2.0);
            self.art(&Shape::art("", g.art.as_str(), x, y, size[0], size[1]), 1.0, draw.at.library);
        }
    }

    /// Draws pieces of a block that follow each other.
    fn pieces(&mut self, draw: &mut Draw, block: usize, range: Range<u32>) {
        let b = draw.blocks[block].clone();
        let mut i = range.start as usize;
        while i < range.end as usize {
            let (spots, indices) = match &b.pieces[i] {
                Piece::Tile(tile, at) => { self.tile(draw, *tile, *at); i += 1; continue }
                Piece::Mesh { spots, indices } => (spots, indices),
            };
            let (mut spots, mut indices) = (spots.clone(), indices.clone());
            i += 1;
            while i < range.end as usize && let Piece::Mesh { spots: s, indices: n } = &b.pieces[i] { spots.end = s.end; indices.end = n.end; i += 1; }
            if draw.inks[block].is_empty() { draw.inks[block] = self.inks(&b); }
            let (inks, view, hair) = (&draw.inks[block], self.view, self.hair);
            let first = (self.mesh.vertices.len() as u32).wrapping_sub(spots.start);
            self.mesh.vertices.extend(b.spots[spots.start as usize..spots.end as usize].iter().map(|s| {
                let mut pos = view.transform_point(point(s.at[0], s.at[1]));
                if s.push != [0.0; 2] { let v = view.transform_vector(vector(s.push[0], s.push[1])); if v.length() > 1e-6 { pos += v.normalize() * hair; } }
                let (color, row) = inks[s.paint as usize];
                Vertex { pos: pos.to_array(), color, grad: [s.grad[0], s.grad[1], row] }
            }));
            self.mesh.indices.extend(b.indices[indices.start as usize..indices.end as usize].iter().map(|i| i.wrapping_add(first)));
        }
    }

    fn inks(&mut self, b: &Block) -> Vec<([f32; 4], f32)> {
        let tone = self.tone;
        b.inks.iter().map(|i| match i {
            Ink::Solid(c) => (toned(*c, tone, 1.0), 0.0),
            Ink::Gradient { radial, stops } => {
                let stops: Vec<_> = stops.iter().map(|(at, c)| (*at, toned(*c, tone, 1.0))).collect();
                let row = self.ramp(&stops) as f32 + 1.0;
                ([1.0; 4], if *radial { -row } else { row })
            }
        }).collect()
    }

    /// Draws a tile that is not kept as triangles: a picture, or a clip, which looks the same wherever it is at one moment.
    fn tile(&mut self, draw: &mut Draw, tile: usize, at: P) {
        let t = &draw.known.tiles[tile];
        match &t.show {
            Show::Picture(p) => self.pixels(p, at, t.size),
            Show::Clip(clip, shape) => {
                let stamp = draw.stamps.entry(tile).or_insert_with(|| {
                    let before = self.view;
                    (self.view.m31, self.view.m32) = (0.0, 0.0);
                    let stamp = self.record(|p| p.standing(shape, clip, draw.at));
                    self.view = before;
                    stamp
                });
                let by = self.view.transform_point(point(at[0], at[1])).to_array();
                self.paste(stamp, by);
            }
            _ => {}
        }
    }

    /// Draws a picture with hard pixels. Several of the same one after the other are one step for the graphics card.
    fn pixels(&mut self, p: &Arc<Picture>, at: P, size: P) {
        self.finish();
        let (picture, view) = (self.picture_number(p), self.view);
        let first = self.mesh.vertices.len() as u32;
        let corners = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        let place = |[u, v]: P| view.transform_point(point(at[0] + size[0] * u, at[1] + size[1] * v)).to_array();
        if view.m12 == 0.0 && view.m21 == 0.0 && view.m11 == view.m22 && view.m11 > 0.0 {
            // A pixel wider all around: the shader says which pixels are the tile's own, so that tiles meet at every zoom.
            self.mesh.vertices.extend(corners.map(|c| { let [x, y] = place(c); Vertex { pos: [x + c[0] * 2.0 - 1.0, y + c[1] * 2.0 - 1.0], color: [view.m31, view.m32, 0.0, 0.0], grad: [at[0], at[1], view.m11] } }));
        } else { self.mesh.vertices.extend(corners.map(|c| Vertex { pos: place(c), color: [1.0; 4], grad: [c[0], c[1], 0.0] })); }
        self.mesh.indices.extend([0, 1, 2, 0, 2, 3].map(|i| i + first));
        let range = self.fresh();
        let mine = self.tone;
        if let Some(Step::Picture { range: last, picture: n, crisp: true, opacity: 1.0, tone }) = self.steps.last_mut() && *n == picture && last.end == range.start && *tone == mine { last.end = range.end; return }
        self.steps.push(Step::Picture { range, picture, crisp: true, opacity: 1.0, tone: mine });
    }

    fn block(&mut self, known: &Known, step: i8, place: [i32; 2]) -> Arc<Block> {
        let (key, turn) = ((known.id, step, place[0], place[1]), self.maps.turn);
        if let Some((b, last)) = self.maps.blocks.get_mut(&key) { *last = turn; return b.clone() }
        let block = Arc::new(self.build(known, step, place));
        self.maps.bytes += block.bytes();
        while self.maps.bytes > ROOM && let Some(oldest) = self.maps.blocks.values().map(|b| b.1).min() { self.maps.drop_blocks(|_, last| last == oldest); }
        self.maps.blocks.insert(key, (block.clone(), turn));
        block
    }

    fn build(&mut self, known: &Known, step: i8, place: [i32; 2]) -> Block {
        enum What { Ground([i32; 2]), Tile(usize, [i32; 2]) }
        let [from, to] = known.cells(place);
        let (mut whats, mut items, mut loose) = (vec![], vec![], vec![]);
        for [c, r] in (from[1]..to[1]).flat_map(|r| (from[0]..to[0]).map(move |c| [c, r])) {
            let high = known.map.height(c, r) as f32;
            items.push(Item { what: whats.len() as u32, ..stands_at([c, r], [1, 1], 0.0, high, 0) });
            whats.push(What::Ground([c, r]));
            for (l, t) in known.on(c, r) {
                let Tile { covers, high: tall, .. } = known.tiles[t];
                if tall == 0.0 && covers == [1, 1] { continue }
                let lies = high + LIES * (l + 1) as f32;
                let item = if tall == 0.0 { stands_at([c, r], covers, lies, lies, l as u16) } else { stands([c, r], covers, high, high + tall, l as u16) };
                let item = Item { what: whats.len() as u32, ..item };
                whats.push(What::Tile(t, [c, r]));
                if c + covers[0] > to[0] || r + covers[1] > to[1] { loose.push(item); } else { items.push(item); }
            }
        }
        order(&known.map.view, &mut items);
        let mut b = Block { grounds: vec![0; ((to[0] - from[0]) * (to[1] - from[1])) as usize], ..Block::default() };
        for (n, i) in items.iter().enumerate() {
            b.starts.push(b.pieces.len() as u32);
            match whats[i.what as usize] {
                What::Ground([c, r]) => { b.grounds[((r - from[1]) * (to[0] - from[0]) + c - from[0]) as usize] = n as u32; self.ground(known, step, [c, r], &mut b); }
                What::Tile(t, cell) => self.put(known, step, t, known.foot(cell, known.tiles[t].covers, known.map.height(cell[0], cell[1]) as f32), &mut b),
            }
        }
        b.starts.push(b.pieces.len() as u32);
        for i in loose {
            let begins = b.pieces.len() as u32;
            if let What::Tile(t, cell) = whats[i.what as usize] { self.put(known, step, t, known.foot(cell, known.tiles[t].covers, known.map.height(cell[0], cell[1]) as f32), &mut b); }
            b.loose.push((i, begins..b.pieces.len() as u32));
        }
        b.items = items;
        b
    }

    /// The sides of a cell that is higher than what is before it, then its flat tiles.
    fn ground(&mut self, known: &Known, step: i8, [c, r]: [i32; 2], b: &mut Block) {
        let (map, high) = (&known.map, known.map.height(c, r));
        let flat = |t: usize| known.tiles[t].high == 0.0 && known.tiles[t].covers == [1, 1];
        if high > 0 && let Some((_, t)) = known.on(c, r).find(|(_, t)| flat(*t)).or_else(|| known.on(c, r).next()) {
            // The left side looks along the rows, the right one along the columns. A square map shows only the first.
            let sides: &[(usize, [i32; 2], [usize; 2])] = if map.view.kind == Look::Iso { &[(0, [c, r + 1], [3, 2]), (1, [c + 1, r], [2, 1])] } else { &[(0, [c, r + 1], [3, 2])] };
            for (side, beside, [p, q]) in sides {
                let low = map.height(beside[0], beside[1]);
                if low >= high { continue }
                match &known.tiles[t].sides {
                    Ok(tiles) => for h in low..high { self.put(known, step, tiles[*side], known.foot([c, r], [1, 1], h as f32), b); },
                    Err(colors) => {
                        let (top, bottom) = (map.view.corners(c, r, high as f32), map.view.corners(c, r, low as f32));
                        b.quad([top[*p], top[*q], bottom[*q], bottom[*p]], colors[*side]);
                    }
                }
            }
        }
        for (_, t) in known.on(c, r).filter(|(_, t)| flat(*t)) { self.put(known, step, t, known.foot([c, r], [1, 1], high as f32), b); }
    }

    /// Adds a tile to a block, with the lower middle of its picture at a place.
    fn put(&mut self, known: &Known, step: i8, tile: usize, foot: P, b: &mut Block) {
        let t = &known.tiles[tile];
        let at = [foot[0] - t.size[0] / 2.0 + t.shift[0], foot[1] - t.size[1] + t.shift[1]];
        let (name, art) = match &t.show { Show::Nothing => return, Show::Art(n, a) => (n, a), _ => { b.pieces.push(Piece::Tile(tile, at)); return } };
        let mesh = self.cut_for(name, art, None, 0.0, step);
        let inks: Vec<u32> = mesh.paints.iter().map(|p| b.ink(match p { Paint::Solid(c) => Ink::Solid(*c), Paint::Gradient(g) => Ink::Gradient { radial: g.radial, stops: g.stops.clone() } })).collect();
        let (first, begins) = (b.spots.len(), b.indices.len());
        b.spots.extend(mesh.points.iter().map(|d| Spot {
            at: [d.at.x + at[0], d.at.y + at[1]], push: d.push.to_array(), paint: inks[d.paint as usize],
            grad: match &mesh.paints[d.paint as usize] { Paint::Gradient(g) => g.place.transform_point(d.at).to_array(), _ => [0.0; 2] },
        }));
        b.indices.extend(mesh.indices.iter().map(|i| i + first as u32));
        b.piece(first, begins);
    }
}

/// The colour of a whole picture: its smallest level.
fn whole(p: &Picture) -> [f32; 4] {
    match p.levels.last().map(Vec::as_slice) { Some([r, g, b, a, ..]) if *a > 0 => { let k = *a as f32; [*r as f32 / k, *g as f32 / k, *b as f32 / k, 1.0] } _ => [0.5, 0.5, 0.5, 1.0] }
}

fn stands_at([c, r]: [i32; 2], [w, h]: [i32; 2], from: f32, to: f32, layer: u16) -> Item {
    let (x, y) = (c as f32 - 0.5, r as f32 - 0.5);
    Item { from: [x, y, from], to: [x + w as f32, y + h as f32, to], layer, what: 0 }
}

/// Something that stands on the ground of its cells.
fn stands(cell: [i32; 2], covers: [i32; 2], from: f32, to: f32, layer: u16) -> Item { stands_at(cell, covers, from + STANDS, to + STANDS, layer) }

/// An object around its place. They are over the tiles of all layers, and those of a game over those of the map.
fn standing(at: P, covers: P, high: f32, over: u16) -> Item {
    let from = high + STANDS;
    Item { from: [at[0] - covers[0] / 2.0, at[1] - covers[1] / 2.0, from], to: [at[0] + covers[0] / 2.0, at[1] + covers[1] / 2.0, from + TALL], layer: 1000 + over, what: 0 }
}
