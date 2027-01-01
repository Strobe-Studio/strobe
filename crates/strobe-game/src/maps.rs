//! Maps in a running game: what stands on one, how it walks, and what code asks.
//!
//! An instance that shows a map holds what stands on it as an instance of a clip holds its parts. Where such a thing is
//! says its column and row. Its x and y follow from them, in the map's own coordinates.
use crate::host::numbers;
use crate::node::{Clip, Clock, Node, Prop, listed};
use crate::words::hint;
use crate::world::{Files, GONE, Id, News, World};
use serde::Deserialize;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;
use strobe_map::{Data, How, Map, Object, Reach, Step, TileSet, ground, hides, path, path_by, reach, sees, slope, tile_at, tile_over, usual};
use strobe_player::format::color;
use strobe_player::map::{foot_at, window};
use strobe_player::play::{DEPTH, Since};
use strobe_player::{Kind, Mark, Placed, Play, Resize, Scene, Shape, Transform, point};

/// The map that an instance shows, with its tile set.
pub(crate) struct Ground { pub map: Arc<Map>, pub set: Arc<TileSet>,
    /// Its objects are on the stage.
    made: bool,
    /// The cells that code has coloured, the lowest first, and what it calls each of these sets.
    pub marks: Vec<Mark>, names: Vec<String> }

/// What something takes of the ground when its object does not say it, in columns and rows.
const USUAL: [f32; 2] = [0.6; 2];
/// Less than this part of a tile is only rounding.
const NEAR: f64 = 1e-9;
/// How many sets of coloured cells a map can have.
const MARKS: usize = 16;
/// How much of its colour a set has when nothing says it.
const FAINT: f64 = 0.35;
/// How many answers to what can be reached are kept for a scene.
const AREAS: usize = 64;

/// Where something is on the map that holds it.
pub(crate) struct Stand {
    /// Column, row and steps above the ground.
    pub at: [f64; 3],
    /// The lower middle of the clip, in the map's own coordinates.
    pub foot: [f32; 2],
    /// The columns and rows that its object takes, from its place on. It stands on them as a tile does.
    covers: Option<[u32; 2]>,
    /// The id of its object in the map's file, and that object's data.
    object: Option<String>, pub data: Option<Value>,
    /// Who held it before it came here, where it still goes by its name.
    pub lender: Option<Id>,
    /// Where it looks: 0 is north, and so on by eighths to the right.
    pub facing: u8,
    pub walk: Option<Walk> }

/// A walk from the middle of one tile to that of the next.
pub(crate) struct Walk { way: Vec<[i32; 2]>, next: usize,
    /// In tiles a step.
    speed: f64,
    number: u32,
    /// The tile it was on last.
    cell: [i32; 2],
    halted: bool }

fn cell_of(at: &[f64; 3]) -> [i32; 2] { [at[0], at[1]].map(|n| (n + 0.5).floor() as i32) }

/// Where it looks on its way to a tile. A place between two tiles counts as the nearer one, so that who only goes along
/// rows and columns never looks across.
fn towards(at: &[f64; 3], to: [i32; 2]) -> Option<u8> {
    let cell = cell_of(at);
    let [mut x, mut y] = [0, 1].map(|i| to[i] as f64 - cell[i] as f64);
    let within = x == 0.0 && y == 0.0;
    if within { [x, y] = [0, 1].map(|i| to[i] as f64 - at[i]); }
    if x == 0.0 && y == 0.0 { return None }
    let (wide, long) = (x.abs(), y.abs());
    // Nearer to a side than to a corner: the tangent of 22.5 degrees.
    let steep = |a: f64, b: f64| if within { a < b } else { a < b * 0.4142 };
    if steep(wide, long) { x = 0.0; } else if steep(long, wide) || within { y = 0.0; }
    let sign = |n: f64| if n > 0.0 { 2 } else if n < 0.0 { 0 } else { 1 };
    // The middle one is not reached.
    Some([[7, 0, 1], [6, 4, 2], [5, 4, 3]][sign(y)][sign(x)])
}

impl Stand {
    fn new(at: [f64; 3]) -> Stand { Stand { at, foot: [0.0; 2], covers: None, object: None, data: None, lender: None, facing: 4, walk: None } }

    /// Works out where it is on the screen of the map.
    fn settle(&mut self, g: &Ground) {
        let [c, r, high] = self.at.map(|n| n as f32);
        let high = ground(&g.map, &g.set, c, r) + high;
        self.foot = match self.covers { None => g.map.view.to_screen(c, r, high), Some(n) => foot_at(&g.map, [c, r], n.map(|n| n as i32), high) };
    }

    /// The ground it takes: its middle with the steps above the ground there, and how many columns and rows.
    fn takes(&self, g: &Ground) -> ([f32; 3], [f32; 2]) {
        let [c, r, high] = self.at.map(|n| n as f32);
        let Some([w, h]) = self.covers.map(|n| n.map(|n| n as f32)) else { return ([c, r, high], USUAL) };
        let (x, y) = (c + (w - 1.0) / 2.0, r + (h - 1.0) / 2.0);
        ([x, y, ground(&g.map, &g.set, c, r) + high - ground(&g.map, &g.set, x, y)], [w, h])
    }

    /// One step of its walk, which may bring it over several tiles.
    fn stroll(&mut self, id: Id, news: &mut Vec<News>) {
        let Some(w) = &mut self.walk else { return };
        let mut left = w.speed;
        while let Some(to) = w.way.get(w.next).copied() {
            let [x, y] = [0, 1].map(|i| to[i] as f64 - self.at[i]);
            let far = x.hypot(y);
            if far > left + NEAR { self.at[0] += x / far * left; self.at[1] += y / far * left; return }
            left = (left - far).max(0.0);
            [self.at[0], self.at[1]] = to.map(f64::from);
            w.next += 1;
            if let Some(f) = w.way.get(w.next).and_then(|to| towards(&self.at, *to)) { self.facing = f; }
            if std::mem::replace(&mut w.cell, to) != to { news.push(News::Step { id, col: to[0], row: to[1] }); }
        }
        let (number, halted) = (w.number, w.halted);
        self.walk = None;
        news.push(if halted { News::Halted { id, number } } else { News::Arrive { id, number } });
    }
}

/// The map as its file has it, with its tile set. `scene` is the scene or clip that shows it.
fn read(files: &mut dyn Files, scene: &str, map: &str) -> Option<Ground> {
    let library = files.library(scene);
    let map = library.maps.get(map)?.clone();
    let set = library.tiles.get(&map.tiles)?.clone();
    Some(Ground { map, set, made: false, marks: vec![], names: vec![] })
}

/// A number of a file as it is written there: 4.1 and not 4.099999904632568.
fn exact(n: f32) -> f64 { n.to_string().parse().unwrap_or(n as f64) }

/// Values for the game's own use. A link is the id it leads to.
fn data(all: &[(String, Data)]) -> Value {
    Value::Object(all.iter().map(|(name, v)| (name.clone(), match v { Data::Text(s) | Data::Link(s) => s.as_str().into(), Data::Number(n) => plain(*n), Data::Yes(b) => (*b).into() })).collect())
}
fn plain(n: f64) -> Value { if n.fract() == 0.0 && n.abs() < 9e15 { (n as i64).into() } else { n.into() } }

/// One object as a description: its id, the name code calls it by, its kind, the cell it stands on, how much ground it
/// takes and the values for the game, in the order of the file. A link is the id it leads to.
fn describe(o: &Object) -> Value {
    let [col, row] = o.at.map(|n| plain(exact(n)));
    json!({ "id": o.id, "name": o.called(), "kind": o.kind, "col": col, "row": row, "covers": o.covers, "data": data(&o.data) })
}

impl Node {
    /// From the coordinates of the map it shows to its own, which are those of its box.
    pub fn window(&self) -> Option<Transform> { let g = self.ground.as_ref()?; Some(window(&self.set_over(&self.shape), &g.map)) }

    /// All that stands on the map it shows, as the painter wants it.
    pub fn placed<'a>(&self, all: impl Iterator<Item = &'a Node>) -> Vec<Placed> {
        let Some(g) = &self.ground else { return vec![] };
        all.filter(|n| n.visible()).filter_map(|n| {
            let (at, covers) = n.stand.as_ref()?.takes(g);
            Some(Placed { map: self.shape.id.clone(), at, covers, clip: n.set_over(&n.shape) })
        }).collect()
    }
}

impl World {
    /// The node for a shape that shows a map. Err says why there is none.
    pub(crate) fn ground(&mut self, scene: &str, file: String, holder: Id, deep: usize, shape: Shape) -> Result<Node, String> {
        let Some(ground) = read(&mut *self.files, scene, &file) else { return Err(format!("{file} cannot be shown. strobe check says why.")) };
        // It has nothing of a clip but its size, which follows that of its box.
        let clip = Scene { size: [shape.w, shape.h], length: 1, layers: vec![], resize: Resize::Pins, ..Scene::new(ground.map.name.as_str()) };
        let mut n = Node::new(file, holder, Clip { scene: Arc::new(clip), holds: false }, deep, shape);
        n.ground = Some(Box::new(ground));
        Ok(n)
    }

    /// Brings what stands on a map to its place in the map's box. The first time, the clips of its objects come.
    pub(crate) fn look_at_map(&mut self, id: Id, n: &mut Node) {
        let Some(way) = n.window() else { return };
        for c in &n.children { if let Some(c) = self.stage.0.get_mut(c) { c.way = way; c.placed.set(None); } }
        let Some(g) = n.ground.as_mut().filter(|g| !g.made && n.deep < DEPTH) else { return };
        g.made = true;
        for o in &g.map.objects {
            let Some(file) = &o.clip else { continue };
            let clip = match self.shelf.get(&mut *self.files, file) { Ok(c) => c, Err(e) => { self.news.extend(e.map(News::Trouble)); continue } };
            // On cells of its own it stands on whole ones.
            let at = if o.covers.is_some() { o.at.map(|n| (n + 0.5).floor()) } else { o.at };
            let mut stand = Stand { covers: o.covers, object: Some(o.id.clone()), data: Some(data(&o.data)), ..Stand::new([at[0], at[1], o.high].map(exact)) };
            stand.settle(g);
            let [w, h] = clip.scene.size;
            let new = self.number();
            let shape = Shape { src: Some(file.clone()), name: Some(o.called().into()), set: o.set.iter().map(|(k, v)| (k.clone(), v.clone())).collect(), ..Shape::new(format!("+{new}"), Kind::Clip, 0.0, 0.0, w, h) };
            let mut c = Node::new(file.clone(), id, clip, n.deep + 1, shape);
            (c.clock, c.since, c.way, c.stand) = (Clock::Free { steps: 0, had: 0.0 }, Since::Always, way, Some(Box::new(stand)));
            c.fill(&Default::default());
            n.by.insert(c.shape.id.clone(), vec![new]);
            n.children.push(new);
            n.added.push(new);
            self.stage.0.insert(new, Box::new(c));
            self.mixed = true;
        }
    }

    fn map(&self, id: Id) -> Result<&Ground, String> { self.stage.0.get(&id).ok_or(GONE)?.ground.as_deref().ok_or_else(|| "This is no map.".into()) }

    /// How something stands on a map that code has just put there.
    pub(crate) fn stand_on(&self, map: Id, at: [f64; 3]) -> Result<Box<Stand>, String> {
        let mut stand = Stand::new(at);
        stand.settle(self.map(map)?);
        Ok(Box::new(stand))
    }

    /// Something has another column, row or height.
    pub(crate) fn settle_on_map(&mut self, id: Id) {
        let Some(mut n) = self.stage.0.remove(&id) else { return };
        if let Some(s) = &mut n.stand && let Ok(g) = self.map(n.holder) { s.settle(g); n.placed.set(None); }
        self.stage.0.insert(id, n);
    }

    /// Goes on with the walk of what stands on the map of its holder, by a step.
    pub(crate) fn stroll(id: Id, n: &mut Node, holder: &Node, news: &mut Vec<News>) {
        if let Some(s) = n.stand.as_mut().filter(|s| s.walk.is_some()) && let Some(g) = &holder.ground { s.stroll(id, news); s.settle(g); n.placed.set(None); }
    }

    /// Puts an instance on a map, whoever holds it now. There it stays, and its old holder still finds it by its name.
    pub fn stand(&mut self, id: Id, map: Id, [col, row]: [f64; 2]) -> Result<(), String> {
        let n = self.stage.0.get(&id).ok_or(GONE)?;
        let mut stand = self.stand_on(map, [col, row, 0.0])?;
        if id == 0 || n.ground.is_some() { return Err("Only a clip can stand on a map.".into()) }
        if self.stage.is_in(map, id) { return Err(format!("{} holds this map, so it cannot stand on it.", self.called(id))) }
        if n.holder == map {
            if let Some(s) = self.stage.0.get_mut(&id).and_then(|n| n.stand.as_mut()) { (s.at, s.walk) = (stand.at, None); }
            self.settle_on_map(id);
            return Ok(())
        }
        if self.stage.0[&map].deep >= DEPTH { return Err(format!("This map is in {DEPTH} clips, which is the most.")) }
        let way = self.stage.0[&map].window().unwrap_or_default();
        let holder = n.holder;
        stand.lender = match &n.stand { None => Some(holder), Some(s) => s.lender };
        if n.stand.is_none() && let Some(h) = self.stage.0.get_mut(&holder) { h.lent.push(id); }
        self.pass(id, map);
        if let Some(n) = self.stage.0.get_mut(&id) {
            n.way = way;
            n.stand = Some(stand);
            for p in [Prop::X, Prop::Y, Prop::Depth] { n.let_be(p); }
        }
        Ok(())
    }

    /// Takes something off a map. It stays where it is in the scene, with whoever held it before. Gives who that is.
    pub fn leave(&mut self, id: Id, map: Id) -> Result<Id, String> {
        let n = self.stage.0.get(&id).ok_or(GONE)?;
        let Some(s) = n.stand.as_ref().filter(|_| n.holder == map) else { return Err(self.elsewhere(id)) };
        let (lender, at) = (s.lender.filter(|l| self.stage.0.contains_key(l)), [Prop::X, Prop::Y].map(|p| self.get(id, p) as f32));
        let holder = lender.unwrap_or(self.stage.0[&map].holder);
        let at = n.way.then(&self.matrix(map)).transform_point(point(at[0], at[1])).to_array();
        let [x, y] = self.from_scene(holder, at);
        self.pass(id, holder);
        if let Some(h) = lender.and_then(|l| self.stage.0.get_mut(&l)) { h.lent.retain(|l| *l != id); }
        if let Some(n) = self.stage.0.get_mut(&id) {
            (n.way, n.stand) = (Transform::identity(), None);
            n.keep(Prop::X, x as f64);
            n.keep(Prop::Y, y as f64);
        }
        Ok(holder)
    }

    fn elsewhere(&self, id: Id) -> String { format!("{} does not stand on this map. Put it there first: stand(clip, col, row).", self.sentence(id)) }

    /// Gives an instance to another holder, which has it as if code had added it. What it plays goes on.
    fn pass(&mut self, id: Id, holder: Id) {
        self.unlink(id);
        let Some(deep) = self.stage.0.get(&holder).map(|h| h.deep + 1) else { return };
        let was = self.stage.0.get(&id).map_or(deep, |n| n.deep);
        for c in self.tree(id) { if let Some(c) = self.stage.0.get_mut(&c) { c.deep = c.deep + deep - was; } }
        let Some(n) = self.stage.0.get_mut(&id) else { return };
        // Of no layer, so it is never taken for a shape in a file.
        (n.shape.id, n.layer, n.list, n.holder) = (format!("+{id}"), String::new(), 0, holder);
        if n.shape.play != Play::Hold {
            // Its new holder's clock says nothing about how long it has been there.
            if matches!(n.clock, Clock::Holder) { n.clock = Clock::Free { steps: 0, had: n.beat.now.passed as f64 + n.beat.rest }; }
            (n.shape.play, n.since) = (Play::Own, Since::Always);
        }
        n.placed.set(None);
        self.came.extend(n.shape.name.clone().map(|name| (holder, name)));
        if let Some(h) = self.stage.0.get_mut(&holder) {
            h.children.push(id);
            h.added.push(id);
            h.by.insert(format!("+{id}"), vec![id]);
        }
        self.mixed = true;
    }

    /// Sends something along these tiles, with so many of them in a second. Gives the number of the walk, which the news
    /// tells when it ends. It takes the place of the one before.
    pub fn walk_along(&mut self, id: Id, map: Id, way: Vec<[i32; 2]>, speed: f64) -> Result<u32, String> {
        let number = self.number();
        let step = self.rate() as f64;
        if !(speed.is_finite() && speed > 0.0) { return Err("speed takes a number above 0, such as 3 for three tiles in a second.".into()) }
        self.map(map)?;
        let Some(s) = self.stage.0.get_mut(&id).ok_or(GONE)?.on(map) else { return Err(self.elsewhere(id)) };
        if let Some(f) = way.iter().find_map(|to| towards(&s.at, *to)) { s.facing = f; }
        s.walk = Some(Walk { way, next: 0, speed: speed / step, number, cell: cell_of(&s.at), halted: false });
        Ok(number)
    }

    /// Ends a walk in the middle of the next tile, or now.
    pub fn halt(&mut self, id: Id, now: bool) {
        let Some(s) = self.stage.0.get_mut(&id).and_then(|n| n.stand.as_mut()) else { return };
        if now { s.walk = None; return }
        let still = s.at[0].fract() == 0.0 && s.at[1].fract() == 0.0;
        if let Some(w) = &mut s.walk { w.halted = true; w.way.truncate(w.next + usize::from(!still)); }
    }
}

impl Node {
    /// How it stands on this map, if it does.
    fn on(&mut self, map: Id) -> Option<&mut Stand> { if self.holder == map { self.stand.as_deref_mut() } else { None } }
}

/// What code asks of a map. Cells are any numbers: the tile that a place is on is meant, and outside there is nothing.
#[derive(Deserialize)]
#[serde(tag = "ask", rename_all = "snake_case")]
pub(crate) enum Ask {
    /// All that stays the same: columns, rows, name, data and places.
    About,
    /// The name of a tile. Without a layer, that of the top one.
    Tile { col: f64, row: f64, layer: Option<String> },
    /// The row of a tile in the tile set.
    Row { tile: String },
    /// Whether this column of the top tile says yes.
    Is { column: String, col: f64, row: f64 },
    Height { col: f64, row: f64 },
    Find { tile: String },
    /// The clips of its objects that are still on it, or those of one clip.
    Objects { clip: Option<String> },
    /// The one with this name or id.
    Object { name: String },
    /// Every object whose name or id is this one, in the order of the file.
    Named { name: String },
    /// Every object of this kind, in the order of the file.
    OfKind { kind: String },
    /// Every object and area over a cell, in the order of the file.
    At { col: f64, row: f64 },
    /// Where a place is in the scene. Without "high" on the ground there.
    ToScene { col: f64, row: f64, high: Option<f64> },
    ToTile { x: f64, y: f64 },
    ToPlace { x: f64, y: f64 },
    /// What the usual rule says of a step, or false.
    Step { to: Place, from: Place },
    /// Whether by the usual rule a cell hides what is behind it from a line that is so high there.
    Hides { col: f64, row: f64, line: f64 },
    /// Colours cells. Without cells the set with this name goes, and without a name all of them.
    Mark { name: Option<String>, cells: Option<Vec<Place>>, color: Option<String>, alpha: Option<f64> },
    /// Of what could be reached: all cells, and the cost and the way of one.
    AreaCells { area: u32 },
    AreaCost { area: u32, col: f64, row: f64 },
    AreaWay { area: u32, col: f64, row: f64 },
}

/// A column and a row, as code gives them.
type Place = [f64; 2];

impl Ask {
    /// Whether it does more than ask.
    pub fn changes(&self) -> bool { matches!(self, Ask::Mark { .. }) }
}

/// What the game's own rule can decide.
#[derive(Deserialize)]
#[serde(tag = "ask", rename_all = "snake_case")]
pub(crate) enum Search {
    /// The cells of the cheapest way, or nothing. "most" is how many cells are looked at.
    Path { from: Place, to: Place, corners: bool, near: bool, most: Option<usize>, avoid: Vec<Place> },
    /// The number of an answer that `Ask::AreaCells` and the others know. Without "steps" there is no end.
    Reach { from: Place, steps: Option<f64>, corners: bool, avoid: Vec<Place> },
    Sees { from: Place, to: Place },
}

/// The nearest cell, also outside of the map.
fn nearest(at: Place) -> [i32; 2] { at.map(|n| (n + 0.5).floor() as i32) }
fn cells(all: &[Place]) -> HashSet<[i32; 2]> { all.iter().map(|c| nearest(*c)).collect() }
fn cost(n: f32) -> f64 { if n.fract() == 0.0 { n as f64 } else { exact(n) } }

/// Answers it. `own` is the game's rule, if it has one: for a step it gets the cell stepped on, the one before and what the
/// usual rule says, below 0 for no, and gives the same. For a line of sight it gets the cell, how high the line is there, 0,
/// and 1 when the usual rule says that it is hidden, else 0, which is also what it gives. Meanwhile nobody holds the world,
/// so that the rule can ask it. The first error of the rule ends all.
pub(crate) fn search<E>(world: &RefCell<World>, id: Id, ask: Search, own: Option<&mut dyn FnMut([f64; 5]) -> Result<f64, E>>) -> Result<Result<Value, String>, E> {
    let (map, set) = match world.borrow().recall(id).map(|n| &n.ground) {
        None => return Ok(Ok(Value::Null)),
        Some(None) => return Ok(Err("This is no map.".into())),
        Some(Some(g)) => (g.map.clone(), g.set.clone()),
    };
    let (map, set) = (&*map, &*set);
    let (mut own, mut failed) = (own, None);
    let is_own = own.is_some();
    // After an error nothing is possible any more, which soon ends the search.
    let mut call = |what: [f64; 5]| -> Option<f64> {
        if failed.is_some() { return None }
        own.as_mut()?(what).map_err(|e| failed = Some(e)).ok()
    };
    let mut rule = |s: &Step| -> Option<f32> {
        let known = usual(s);
        if !is_own { return known }
        let [to, from] = [s.to, s.from].map(|c| c.map(f64::from));
        call([to[0], to[1], from[0], from[1], known.map_or(-1.0, cost)]).filter(|n| *n >= 0.0).map(|n| n as f32)
    };
    world.borrow_mut().asking += 1;
    let mut area = None;
    let out = match ask {
        Search::Path { from, to, corners, near, most, avoid } => {
            let (from, to, how) = (nearest(from), nearest(to), How { corners, near, most: most.unwrap_or(usize::MAX), avoid: cells(&avoid) });
            json!(if is_own { path_by(map, set, from, to, &how, &mut rule) } else { path(map, set, from, to, &how) })
        }
        Search::Reach { from, steps, corners, avoid } => {
            let avoid = cells(&avoid);
            area = Some(reach(map, set, nearest(from), steps.map_or(f32::INFINITY, |n| n as f32), corners, &mut |s| if avoid.contains(&s.to) { None } else { rule(s) }));
            Value::Null
        }
        Search::Sees { from, to } => {
            let mut hidden = hides(map, set);
            sees(map, set, nearest(from), nearest(to), &mut |c, line| {
                let known = hidden(c, line);
                if !is_own { return known }
                call([c[0] as f64, c[1] as f64, cost(line), 0.0, known as u8 as f64]).is_none_or(|n| n != 0.0)
            }).into()
        }
    };
    let world = &mut *world.borrow_mut();
    world.asking -= 1;
    if let Some(e) = failed { return Err(e) }
    Ok(Ok(area.map_or(out, |a| world.keep(a).into())))
}

impl Ground {
    /// The cell that a place is on. None: it is outside.
    fn cell(&self, col: f64, row: f64) -> Option<[i32; 2]> {
        let cell = [col, row].map(|n| (n + 0.5).floor());
        cell.iter().zip(self.map.size).all(|(n, most)| (0.0..most as f64).contains(n)).then(|| cell.map(|n| n as i32))
    }

    fn top(&self, cell: [i32; 2]) -> Option<&str> { (0..self.map.layers.len()).rev().find_map(|l| tile_over(&self.map, &self.set, l, cell)) }

    fn layer(&self, name: &str) -> Result<usize, String> {
        let layers = &self.map.layers;
        layers.iter().position(|l| l.id == name).or_else(|| layers.iter().position(|l| l.called() == name)).ok_or_else(|| format!("This map has no layer {name}. It has {}.", listed(layers.iter().map(|l| l.id.as_str()))))
    }

    fn row(&self, tile: &str) -> Value {
        let known = self.set.get(tile);
        let mut row: serde_json::Map<String, Value> = self.set.columns().map(|c| (c.into(), known.and_then(|t| t.value(c)).cloned().unwrap_or(Value::Null))).collect();
        // Also of one that is only in the map, or whose name looks like a number.
        row.insert("tile".into(), tile.into());
        Value::Object(row)
    }

    /// The cells that a tile is on, row by row.
    fn find(&self, tile: &str) -> Result<Vec<[i32; 2]>, String> {
        let used = || self.map.layers.iter().flat_map(|l| l.legend().iter().map(|(_, n)| n.as_str()));
        if self.set.get(tile).is_none() && !used().any(|n| n == tile) { return Err(format!("There is no tile {tile} in {}.{}", self.map.tiles, hint(tile, self.set.iter().map(|t| t.name.as_str())))) }
        let [w, h] = self.set.get(tile).map_or([1, 1], |t| t.covers.map(|n| n as i32));
        let [cols, rows] = self.map.size.map(|n| n as i32);
        let mut out = BTreeSet::new();
        for l in 0..self.map.layers.len() {
            if !self.map.layers[l].legend().iter().any(|(_, n)| n == tile) { continue }
            for (c, r) in (0..rows).flat_map(|r| (0..cols).map(move |c| (c, r))).filter(|(c, r)| self.map.get(l, *c, *r) == Some(tile)) {
                // Another tile of the layer may stand where a wide one lies.
                for (c, r) in (r..(r + h).min(rows)).flat_map(|y| (c..(c + w).min(cols)).map(move |x| (x, y))) { if tile_over(&self.map, &self.set, l, [c, r]) == Some(tile) { out.insert((r, c)); } }
            }
        }
        Ok(out.into_iter().map(|(r, c)| [c, r]).collect())
    }

    /// The place on the ground that one sees at a point of the map's own coordinates. On the side of a cliff it is the edge above.
    fn place(&self, p: [f32; 2]) -> Option<[f64; 2]> {
        let (map, view) = (&self.map, &self.map.view);
        let (c, r) = tile_at(map, &self.set, p)?;
        let at = |high: f32| view.to_ground([p[0], p[1] + high * view.up]).map(f64::from);
        // How much higher the ground is than the point would be there. Both are straight on one tile.
        let low = map.height(c, r) as f32;
        let above = |high: f32| { let [x, y] = at(high); low as f64 + slope(map, &self.set, c, r).map_or(0.0, |s| s.part(x + 0.5 - c as f64, y + 0.5 - r as f64)) - high as f64 };
        let (a, b) = (above(low), above(low + 1.0));
        let high = if (a - b).abs() > 1e-6 { low + (a / (a - b)) as f32 } else { low };
        let [x, y] = at(high);
        Some([x.clamp(c as f64 - 0.5, c as f64 + 0.5), y.clamp(r as f64 - 0.5, r as f64 + 0.5)])
    }

    /// Colours these cells under a name, in place of those it had. None takes them away.
    fn mark(&mut self, map: &str, name: String, cells: Option<Vec<Place>>, look: [u8; 4]) -> Result<(), String> {
        let known = self.names.iter().position(|n| *n == name);
        let Some(cells) = cells else {
            if let Some(i) = known { self.names.remove(i); self.marks.remove(i); }
            return Ok(())
        };
        let mut had = HashSet::new();
        let cells = cells.into_iter().filter_map(|[col, row]| self.cell(col, row)).filter(|c| had.insert(*c)).collect();
        let mark = Mark { map: map.into(), cells, color: look };
        match known {
            Some(i) => self.marks[i] = mark,
            None if self.marks.len() >= MARKS => return Err(format!("A map can have {MARKS} marks, and there are {}. Take one away first: mark(\"{}\", null).", listed(self.names.iter().map(String::as_str)), self.names[0])),
            None => { self.names.push(name); self.marks.push(mark); }
        }
        Ok(())
    }

    fn about(&self) -> Value {
        let places: Vec<Value> = self.map.objects.iter().filter(|o| o.clip.is_none()).map(describe).collect();
        json!({ "cols": self.map.size[0], "rows": self.map.size[1], "name": self.map.name, "data": data(&self.map.data), "places": places })
    }

    /// Every object whose name or id is this one, in the order of the file. A name wins over an id, as in `object`.
    fn named(&self, name: &str) -> Vec<Value> {
        self.map.objects.iter().filter(|o| o.called() == name).map(describe).collect()
    }

    /// Every object of this kind, areas and clips alike, in the order of the file.
    fn of_kind(&self, kind: &str) -> Vec<Value> {
        self.map.objects.iter().filter(|o| o.kind.as_deref() == Some(kind)).map(describe).collect()
    }

    /// Every object and area over a cell, in the order of the file. An object covers the cells from the one it stands
    /// on east and south, as much as its `covers` says, or one cell when it has none.
    fn at(&self, col: f64, row: f64) -> Vec<Value> {
        let Some(cell) = self.cell(col, row) else { return vec![] };
        self.map.objects.iter().filter(|o| {
            let [c, r] = o.at.map(|n| (n + 0.5).floor() as i32);
            let [wide_c, wide_r] = o.covers.unwrap_or([1, 1]);
            (c..c + wide_c as i32).contains(&cell[0]) && (r..r + wide_r as i32).contains(&cell[1])
        }).map(describe).collect()
    }
}

/// Answers what code asks of the map that an instance shows. One that is gone has nothing.
pub(crate) fn answer(world: &mut World, id: Id, ask: Ask) -> Result<Value, String> {
    if let Ask::Objects { clip } = &ask {
        let file = clip.as_ref().map(|c| world.path_of(c, "clip"));
        return Ok(json!(world.objects(id, |n, _| file.as_ref().is_none_or(|f| n.file == *f))))
    }
    if let Ask::Object { name } = &ask {
        // A name wins over an id.
        let by = |id_too: bool| world.objects(id, |n, object| if id_too { object == name } else { n.shape.name.as_ref() == Some(name) }).first().copied();
        return Ok(json!(by(false).or_else(|| by(true))))
    }
    if let Ask::Mark { name, cells, color: hex, alpha } = ask {
        let Some(n) = world.stage.0.get_mut(&id) else { return Ok(Value::Null) };
        let Some(g) = &mut n.ground else { return Err("This is no map.".into()) };
        let Some(name) = name else { g.names.clear(); g.marks.clear(); return Ok(Value::Null) };
        let hex = hex.as_deref().unwrap_or("#ffffff");
        let [r, green, b, a] = color(hex).ok_or_else(|| format!("color takes one such as \"#3b82f6\", not \"{hex}\"."))?;
        let look = [r, green, b, a * alpha.unwrap_or(FAINT).clamp(0.0, 1.0) as f32].map(|v| (v * 255.0).round() as u8);
        return g.mark(&n.shape.id, name, cells, look).map(|()| Value::Null)
    }
    if let Ask::AreaCells { area } | Ask::AreaCost { area, .. } | Ask::AreaWay { area, .. } = ask {
        let (_, r) = world.areas.iter().find(|a| a.0 == area).ok_or("Ask the map again: this answer is too old.")?;
        return Ok(match ask { Ask::AreaCost { col, row, .. } => json!(r.cost(nearest([col, row])).map(cost)), Ask::AreaWay { col, row, .. } => json!(r.way(nearest([col, row]))), _ => json!(r.cells()) })
    }
    let Some(n) = world.recall(id) else { return Ok(Value::Null) };
    let Some(g) = &n.ground else { return Err("This is no map.".into()) };
    // From the map's own coordinates to the scene.
    let way = || n.window().unwrap_or_default().then(&world.matrix(id));
    let under = |x: f64, y: f64| Some(way().inverse()?.transform_point(point(x as f32, y as f32)).to_array()).filter(|p| p.iter().all(|v| v.is_finite()));
    Ok(match ask {
        Ask::About => g.about(),
        Ask::Tile { col, row, layer } => {
            let layer = layer.map(|l| g.layer(&l)).transpose()?;
            json!(g.cell(col, row).and_then(|c| match layer { Some(l) => tile_over(&g.map, &g.set, l, c), None => g.top(c) }))
        }
        Ask::Row { tile } => g.row(&tile),
        Ask::Is { column, col, row } => {
            if !g.set.columns().any(|c| c == column) { return Err(format!("{} has no column {column}.{}", g.map.tiles, hint(&column, g.set.columns()))) }
            json!(g.cell(col, row).and_then(|c| g.set.get(g.top(c)?)?.value(&column)) == Some(&Value::Bool(true)))
        }
        Ask::Height { col, row } => g.cell(col, row).map_or(Value::Null, |_| plain(exact(ground(&g.map, &g.set, col as f32, row as f32)))),
        Ask::Find { tile } => json!(g.find(&tile)?),
        Ask::ToScene { col, row, high } => {
            let (c, r) = (col as f32, row as f32);
            let [x, y] = g.map.view.to_screen(c, r, high.map_or_else(|| ground(&g.map, &g.set, c, r), |h| h as f32));
            numbers(["x", "y"], way().transform_point(point(x, y)).to_array().map(f64::from))
        }
        Ask::ToTile { x, y } => under(x, y).and_then(|p| tile_at(&g.map, &g.set, p)).map_or(Value::Null, |(col, row)| json!({ "col": col, "row": row })),
        Ask::ToPlace { x, y } => under(x, y).and_then(|p| g.place(p)).map_or(Value::Null, |p| numbers(["col", "row"], p)),
        Ask::Step { to, from } => Step::new(&g.map, &g.set, nearest(from), nearest(to)).and_then(|s| usual(&s)).map_or(Value::Bool(false), |n| plain(cost(n))),
        Ask::Hides { col, row, line } => hides(&g.map, &g.set)(nearest([col, row]), line as f32).into(),
        Ask::Named { name } => json!(g.named(&name)),
        Ask::OfKind { kind } => json!(g.of_kind(&kind)),
        Ask::At { col, row } => json!(g.at(col, row)),
        Ask::Objects { .. } | Ask::Object { .. } | Ask::Mark { .. } | Ask::AreaCells { .. } | Ask::AreaCost { .. } | Ask::AreaWay { .. } => Value::Null,
    })
}

impl World {
    /// Keeps what can be reached for whoever asks later, and gives its number. The oldest go.
    fn keep(&mut self, area: Reach) -> u32 {
        let number = self.number();
        if self.areas.len() >= AREAS { self.areas.pop_front(); }
        self.areas.push_back((number, area));
        number
    }

    /// The coloured cells of all maps in the scene: what the map is called, the name of the set and how many cells it has.
    pub fn marks(&self) -> Vec<(String, String, usize)> {
        let of = |id| self.stage.0.get(&id).and_then(|n| n.ground.as_ref()).map(|g| (id, g));
        self.tree(0).into_iter().filter_map(of).flat_map(|(id, g)| g.names.iter().zip(&g.marks).map(move |(name, m)| (self.called(id), name.clone(), m.cells.len()))).collect()
    }

    /// The clips that the objects of a map made and that are still on it, in the order of its file.
    fn objects(&self, map: Id, is: impl Fn(&Node, &str) -> bool) -> Vec<Id> {
        let Some(m) = self.stage.0.get(&map) else { return vec![] };
        let mut out: Vec<Id> = m.children.iter().filter(|c| self.stage.0.get(c).is_some_and(|n| n.stand.as_ref().and_then(|s| s.object.as_ref()).is_some_and(|o| is(n, o)))).copied().collect();
        out.sort_unstable();
        out
    }
}
