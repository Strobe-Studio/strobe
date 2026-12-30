//! Which clip of the .swf is which symbol of the .fla, and the maker's own keys where they say the same as the .swf.
//! Every frame that is worked out from the keys is held against the one in the .swf. A layer that differs anywhere
//! keeps the keys that were found in the frames.
use super::*;
use super::clips::{Book, Line, Maker, NEAR, Sort, boxed};
use super::keys::{Move, Row, eased, goes, inside, stands};
use super::older::Fla;
use strobe_player::{settings::Setting, tween::shapes_at};

/// How far a corner may be from where the .swf has it, in pixels; for what is smaller than SMALL; and colours.
const FAR: f64 = 0.5;
const FAR_SMALL: f64 = 0.25;
const SMALL: f64 = 20.0;
const TONE: f32 = 0.02;
/// How far along a shape tween may be from where the .swf has it.
const MIX: f32 = 0.005;
/// A new tween has to be this much closer than that, since numbers are rounded in the file.
const SURE: f64 = 0.8;

/// A symbol's number. None: the scenes, one after the other.
pub type Symbol = Option<u32>;
/// A timeline of the .fla.
pub struct Timeline { pub name: String, pub long: u32, pub rows: Vec<Row> }

/// What the .fla has. `rows` are those of each of its streams.
pub fn timelines(fla: &Fla, rows: &[Vec<Row>]) -> BTreeMap<Symbol, Timeline> {
    let mut out: BTreeMap<Symbol, Timeline> = BTreeMap::new();
    // What an earlier save left behind says nothing about the .swf.
    for (s, rows) in fla.streams.iter().zip(rows) {
        let Some(listed) = &s.listed else { continue };
        let line = out.entry((!s.scene).then_some(s.number)).or_insert_with(|| Timeline { name: scripts::tidy(&listed.name), long: 0, rows: vec![] });
        if !s.scene && !line.rows.is_empty() { continue }
        let before = line.long;
        for r in rows {
            let mut r = Row { name: scripts::tidy(&r.name), ..r.clone() };
            for k in &mut r.keys { k.at += before; }
            line.long = line.long.max(r.long());
            line.rows.push(r);
        }
    }
    out
}

/// A clip and its symbol, and how that was found.
#[derive(Clone, Debug)]
pub struct Pair { pub symbol: Symbol, pub how: String,
    /// The same in a few words, for a list.
    pub place: String }

#[derive(Default)]
pub struct Pairs { pub of: BTreeMap<u16, Pair>,
    /// Clips that would have had two symbols, and which.
    pub twice: BTreeMap<u16, BTreeSet<String>> }

type Tone4 = ([f32; 4], [f32; 4]);

/// What everything in the .swf covers, from its own zero point.
pub struct Boxes<'a> { book: &'a Book, all: HashMap<u16, [f64; 4]> }

impl<'a> Boxes<'a> {
    pub fn new(book: &'a Book) -> Self {
        let mut b = Boxes { book, all: HashMap::new() };
        for id in book.inner_first().0 {
            let seen = book.on(id).filter_map(|t| Some(boxed(t.place, b.of(t)?))).filter(|b| b.iter().all(|n| n.is_finite())).reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]);
            if let Some(seen) = seen { b.all.insert(id, seen); }
        }
        b
    }
    fn of(&self, t: &Thing) -> Option<[f64; 4]> { self.all.get(&t.what).copied().or_else(|| self.book.ink(t.what, t.ratio)) }

    /// How far what the .fla has is from what the .swf has, and whether that is the same.
    fn apart(&self, t: &Thing, place: &M, tone: &Tone4, name: Option<&str>) -> (f64, Option<String>) {
        // What has no size here still has a place and a turn.
        let b = self.of(t).unwrap_or([-10.0, -10.0, 10.0, 10.0]);
        let to = |m: &M, x: f64, y: f64| [m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]];
        let far = [[b[0], b[1]], [b[2], b[1]], [b[0], b[3]], [b[2], b[3]]].into_iter().map(|[x, y]| { let (p, q) = (to(place, x, y), to(&t.place, x, y)); (p[0] - q[0]).hypot(p[1] - q[1]) }).fold(0.0, f64::max);
        let size = boxed(t.place, b);
        let may = if (size[2] - size[0]).max(size[3] - size[1]) < SMALL { FAR_SMALL } else { FAR };
        let colors = |a: &[f32; 4], b: &[f32; 4]| a.iter().zip(b).all(|(a, b)| (a - b).abs() <= TONE);
        let said = |n: Option<&str>| n.map(str::to_owned).filter(|n| !n.is_empty());
        let why = if far.is_nan() || far > may { Some(format!("{far:.1} pixels away")) }
            else if !colors(&tone.0, &t.tone.0) || !colors(&tone.1, &t.tone.1) { Some("another colour".into()) }
            else if matches!((said(name), said(t.name.as_deref())), (Some(a), Some(b)) if a != b) { Some("another instance name".into()) }
            else { None };
        (far, why)
    }

    /// Where one thing on a key is in the .swf: every depth and character that agrees with it in all of its frames.
    /// Otherwise the frame where the nearest one is furthest away, and why.
    fn find(&self, line: &Line, row: &Row, key: usize, part: usize) -> Result<Vec<(u16, u16)>, (f64, String)> {
        let (k, p) = (&row.keys[key], &row.keys[key].parts[part]);
        let last = (k.at + k.long - 1).min(line.frames.len() as u32);
        let want: Vec<_> = (k.at..=last).map(|f| (f, stands(row, key, part, f))).collect();
        let (mut out, mut best) = (vec![], None::<(f64, String)>);
        for (depth, first) in line.frames.get(k.at as usize - 1).into_iter().flatten() {
            let mut worst = (0.0, None);
            for (f, (place, tone)) in &want {
                let (far, why) = match line.frames[*f as usize - 1].get(depth).filter(|t| t.what == first.what) {
                    Some(t) => self.apart(t, place, tone, p.name.as_deref()),
                    None => (f64::MAX, Some("nothing stands there".into())),
                };
                if let Some(why) = why && (worst.1.is_none() || far > worst.0) { worst = (far, Some(format!("frame {f}: {why}"))); }
            }
            match worst.1 {
                None => out.push((*depth, first.what)),
                Some(why) => if best.as_ref().is_none_or(|b| worst.0 < b.0) { best = Some((worst.0, why)); },
            }
        }
        if out.is_empty() { Err(best.unwrap_or_else(|| (f64::MAX, format!("frame {}: nothing stands there", k.at)))) } else { Ok(out) }
    }

    /// For each symbol on a timeline, the characters it can be, and on how many of its frames it was found.
    fn symbols(&self, line: &Line, t: &Timeline) -> Vec<Seen> {
        let mut out: BTreeMap<(u32, bool), Seen> = BTreeMap::new();
        if line.frames.len() as u32 != t.long { return vec![] }
        for row in t.rows.iter().filter(|r| !r.broken) {
            for (i, k) in row.keys.iter().enumerate().filter(|(_, k)| k.moves != Move::Other) {
                for (n, p) in k.parts.iter().enumerate() {
                    let s = out.entry((p.symbol as u32, p.graphic)).or_insert_with(|| Seen { symbol: p.symbol as u32, can: None, found: 0, frames: 0, first: u32::MAX, last: 0 });
                    s.frames += k.long;
                    let Ok(at) = self.find(line, row, i, n) else { continue };
                    s.found += k.long;
                    (s.first, s.last) = (s.first.min(k.at), s.last.max(k.at + k.long - 1));
                    let can: BTreeSet<u16> = at.into_iter().map(|a| a.1).collect();
                    s.can = Some(s.can.take().map_or(can.clone(), |c| &c & &can));
                }
            }
        }
        out.into_values().collect()
    }

    /// Goes from the exported names and the main timeline to all that is placed there, and on from there.
    pub fn pairs(&self, lines: &BTreeMap<Symbol, Timeline>, roots: &[(u16, u32, String)]) -> Pairs {
        let mut known: HashMap<(u16, Symbol), Vec<Seen>> = HashMap::new();
        let mut twice = BTreeMap::<u16, BTreeSet<String>>::new();
        let called = |s: Symbol| lines.get(&s).map(|l| l.name.clone()).filter(|n| !n.trim().is_empty()).unwrap_or_else(|| s.map_or("the scenes".into(), |n| format!("symbol {n}")));
        // What hangs on a clip with two symbols goes with it, so everything is begun again without that clip.
        'again: loop {
            let mut of: BTreeMap<u16, Pair> = BTreeMap::new();
            let mut new: Vec<(u16, Pair)> = roots.iter().map(|(id, s, name)| (*id, Pair { symbol: Some(*s), how: format!("exported as {name}"), place: format!("exported as {name}") })).collect();
            if lines.contains_key(&None) { new.push((0, Pair { symbol: None, how: "the main timeline".into(), place: "the main timeline".into() })); }
            loop {
                let (mut clash, before) = (false, of.len());
                for (id, pair) in new.drain(..).filter(|(id, _)| !twice.contains_key(id)).collect::<Vec<_>>() {
                    match of.get(&id) {
                        Some(o) if o.symbol != pair.symbol => { twice.entry(id).or_default().extend([called(o.symbol), called(pair.symbol)]); clash = true; }
                        Some(_) => {}
                        None => { of.insert(id, pair); }
                    }
                }
                if clash { continue 'again }
                if of.len() == before { return Pairs { of, twice } }
                for (id, pair) in &of {
                    let (Some(line), Some(t)) = (self.book.lines.get(id), lines.get(&pair.symbol)) else { continue };
                    for s in known.entry((*id, pair.symbol)).or_insert_with(|| self.symbols(line, t)).iter() {
                        let mut can: Vec<u16> = s.can.iter().flatten().copied().collect();
                        // One that is known to be another symbol is not this one.
                        if can.len() > 1 { can.retain(|c| of.get(c).is_none_or(|p| p.symbol == Some(s.symbol))); }
                        if let [one] = can[..] && self.book.sorts.contains_key(&one) { new.push((one, Pair { symbol: Some(s.symbol), how: format!("placed in {} at {} of {} frames", called(pair.symbol), s.found, s.frames), place: format!("in {}, frame {}", called(pair.symbol), if s.first == s.last { s.first.to_string() } else { format!("{} to {}", s.first, s.last) }) })); }
                    }
                }
            }
        }
    }
}

struct Seen { symbol: u32, can: Option<BTreeSet<u16>>, found: u32, frames: u32,
    /// The first and the last frame it was found on.
    first: u32, last: u32 }

/// Where a layer's things are: for each key, the depth of each part.
type Depths = Vec<Vec<u16>>;

/// The layers of a clip with the maker's keys, as far as they agree.
pub struct Made { pub layers: Vec<Layer>,
    /// Why some layers are not the maker's. Empty when all are.
    pub why: Vec<String>,
    /// Movements that needed more keys than the maker had.
    pub more: Vec<String> }

/// One timeline on both sides.
struct Work<'a> { m: &'a Maker<'a>, boxes: &'a Boxes<'a>, id: u16, line: &'a Line, t: &'a Timeline, pairs: &'a Pairs, names: BTreeMap<u32, String>, settings: BTreeMap<u32, Setting>,
    /// What can be seen on each frame, by depth, as it is without the .fla.
    seen: Vec<BTreeMap<u16, Shape>> }

/// Which layer has what is at a depth, on each frame.
type Owned = Vec<BTreeMap<u16, usize>>;

pub fn layers(m: &Maker, boxes: &Boxes, id: u16, t: &Timeline, pairs: &Pairs) -> Result<Made, String> {
    let line = &m.book.lines[&id];
    let long = line.frames.len();
    if t.rows.is_empty() { return Err("its layers could not be read".into()) }
    if t.long as usize != long { return Err(format!("{} in the .fla, {long} in the .swf", scripts::many(t.long as usize, "frame"))) }
    // What there is to say about names is said once, by who writes the file.
    let names = m.names(id, &mut clips::Notes::default());
    let settings = m.settings(id, &mut clips::Notes::default());
    let zero = m.fits[&id].zero;
    let seen = line.frames.iter().map(|s| s.iter().filter(|(_, t)| m.shows(id, t)).filter_map(|(d, t)| m.shape(t, zero, names.get(&t.serial), None, &settings).and_then(|mut shapes| shapes.pop().map(|s| (*d, s)))).collect()).collect();
    Work { m, boxes, id, line, t, pairs, names, settings, seen }.layers()
}

impl Work<'_> {
    fn layers(&self) -> Result<Made, String> {
        let mut rows = self.place();
        // Each time round, one layer less is the maker's.
        loop {
            let owned = self.own(&rows);
            if let Some((r, why)) = self.lacks(&owned) { rows[r] = Err(why); continue }
            let (mut made, mut more, mut lost) = (vec![], vec![], None);
            for (r, _) in rows.iter().enumerate().filter(|(_, d)| d.is_ok()) {
                if !owned.iter().any(|o| o.values().any(|n| *n == r)) { continue }
                match self.write(r, rows[r].as_ref().map_or(&[], Vec::as_slice), &owned, &mut more) {
                    Ok(keys) => made.push((r, keys)),
                    Err(why) => { lost = Some((r, why)); break }
                }
            }
            if let Some((r, why)) = lost { rows[r] = Err(why); continue }
            if made.is_empty() { return Err(self.why(&rows, &owned).into_iter().next().unwrap_or_else(|| "nothing in it agrees".into())) }
            let layers = self.join(made, &owned);
            match self.differs(&layers) {
                None => return Ok(Made { why: self.why(&rows, &owned), layers: layers.into_iter().map(|l| l.1).collect(), more }),
                Some((Some(r), why)) => rows[r] = Err(why),
                Some((None, why)) => return Err(why),
            }
        }
    }

    /// Finds the depths of what stands on the layers, in the same order from back to front.
    fn place(&self) -> Vec<Result<Depths, String>> {
        // The depth that the layers so far have reached, on each frame.
        let mut top = vec![0u16; self.line.frames.len()];
        self.t.rows.iter().map(|row| {
            if row.broken { return Err("a key could not be read".into()) }
            if let Some(k) = row.keys.iter().find(|k| k.moves == Move::Other) { return Err(format!("frame {}: a motion of Flash CS4", k.at)) }
            let mut now = top.clone();
            let mut depths = vec![];
            // What is furthest away is what is told.
            let all: Vec<Vec<_>> = row.keys.iter().enumerate().map(|(i, k)| (0..k.parts.len()).map(|n| self.boxes.find(self.line, row, i, n)).collect()).collect();
            if let Some(worst) = all.iter().flatten().filter_map(|f| f.as_ref().err()).reduce(|a, b| if b.0 > a.0 { b } else { a }) { return Err(worst.1.clone()) }
            for (i, k) in row.keys.iter().enumerate() {
                let mut here = vec![];
                let frames = k.at as usize - 1..(k.at + k.long - 1) as usize;
                for (n, p) in k.parts.iter().enumerate() {
                    let below = now[frames.clone()].iter().max().copied().unwrap_or(0);
                    let can: Vec<(u16, u16)> = all[i][n].iter().flatten().copied().filter(|c| c.0 > below).collect();
                    // Several can be at one place. The one that is known to be this symbol comes first, then one of its kind.
                    let known = |c: &&(u16, u16)| self.pairs.of.get(&c.1).is_some_and(|o| o.symbol == Some(p.symbol as u32));
                    let kind = |c: &&(u16, u16)| matches!(self.m.book.sorts.get(&c.1), Some(Sort::Sprite | Sort::Button)) != p.graphic;
                    let Some((depth, _)) = can.iter().find(known).or_else(|| can.iter().find(kind)).or(can.first()) else { return Err(format!("frame {}: it is in another order", k.at)) };
                    now[frames.clone()].fill(*depth);
                    here.push(*depth);
                }
                depths.push(here);
            }
            top = now;
            Ok(depths)
        }).collect()
    }

    /// Which layer everything belongs to: what was found on it, and the drawings and texts between that.
    fn own(&self, rows: &[Result<Depths, String>]) -> Owned {
        let mut owned: Owned = vec![BTreeMap::new(); self.line.frames.len()];
        for (r, depths) in rows.iter().enumerate() {
            for (k, d) in self.t.rows[r].keys.iter().zip(depths.iter().flatten()) { for f in k.at..k.at + k.long { for d in d { owned[f as usize - 1].insert(*d, r); } } }
        }
        // Drawings, from the frame they come to the one they go.
        let drawn = |f: usize, d: u16| self.line.frames[f].get(&d).filter(|t| self.seen[f].contains_key(&d) && matches!(self.m.book.sorts.get(&t.what), Some(Sort::Shape | Sort::Morph | Sort::Text))).map(|t| (t.serial, t.what));
        // It does not move on the way. What does is an instance.
        let still = |f: usize, to: usize, d: u16| { let t = &self.line.frames[f][&d]; (f..=to).all(|n| self.line.frames[n].get(&d).is_some_and(|o| o.place == t.place && o.tone == t.tone)) };
        let mut runs: Vec<(usize, u16, usize, u16)> = vec![];
        for (f, s) in self.seen.iter().enumerate() {
            for d in s.keys().filter(|d| !owned[f].contains_key(d)) {
                let Some(who) = drawn(f, *d) else { continue };
                if f > 0 && !owned[f - 1].contains_key(d) && drawn(f - 1, *d) == Some(who) { continue }
                let to = (f..owned.len()).take_while(|n| !owned[*n].contains_key(d) && drawn(*n, *d) == Some(who)).last().unwrap_or(f);
                if still(f, to, *d) { runs.push((f, *d, to, who.1)); }
            }
        }
        for (from, depth, to, what) in runs {
            let low = (from..=to).filter_map(|f| owned[f].range(..depth).next_back().map(|o| *o.1)).max().unwrap_or(0);
            let high = (from..=to).filter_map(|f| owned[f].range(depth..).next().map(|o| *o.1)).min().unwrap_or(rows.len() - 1);
            if low > high { continue }
            let morph = self.m.book.sorts.get(&what) == Some(&Sort::Morph);
            let key = |r: usize| self.t.rows[r].keys.iter().rposition(|k| k.at as usize <= from + 1);
            // A drawing comes and goes with the keys of its layer. Nothing else is on a key with something that moves.
            let fits: Vec<usize> = (low..=high).filter(|r| {
                let row = &self.t.rows[*r];
                row.broken || key(*r).is_some_and(|k| !goes(row, k) && row.keys[k].moves != Move::Other) && row.keys.iter().any(|k| k.at as usize == from + 1) && (row.long() as usize == to + 1 || row.keys.iter().any(|k| k.at as usize == to + 2))
            }).collect();
            // It may be on one that does not agree.
            if fits.iter().any(|r| rows[*r].is_err()) { continue }
            let best = fits.into_iter().max_by_key(|r| {
                let key = key(*r).map(|k| &self.t.rows[*r].keys[k]);
                let empty = key.is_none_or(|k| k.parts.is_empty()) && !owned[from].values().any(|o| o == r);
                // Drawings are behind the instances of their own layer.
                (morph == key.is_some_and(|k| k.moves == Move::Shape), empty, if empty { rows.len() - r } else { *r })
            });
            if let Some(r) = best { for f in &mut owned[from..=to] { f.insert(depth, r); } }
        }
        owned
    }

    /// A layer that lacks something: what stands in the middle of it, or is there on other frames, was not found on it.
    /// Gives what that is, and on which frame.
    fn lacks(&self, owned: &Owned) -> Option<(usize, String)> {
        let who = |f: usize, d: &u16| { let t = &self.line.frames[f][d]; (*d, t.serial, t.what) };
        // An instance is on one layer from when it comes until it goes.
        let of: HashMap<_, usize> = owned.iter().enumerate().flat_map(|(f, o)| o.iter().map(move |(d, r)| (who(f, d), *r))).collect();
        self.seen.iter().zip(owned).enumerate().find_map(|(f, (s, o))| s.keys().filter(|d| !o.contains_key(d)).find_map(|d| {
            let around = || { let under = o.range(..d).next_back()?.1; (o.range(d..).next()?.1 == under).then_some(*under) };
            let r = of.get(&who(f, d)).copied().or_else(around)?;
            Some((r, format!("frame {}: it does not have {}", f + 1, (self.m.called)(self.line.frames[f][d].what))))
        }))
    }

    /// The keys of a layer.
    fn write(&self, r: usize, depths: &[Vec<u16>], owned: &Owned, more: &mut Vec<String>) -> Result<Vec<Key>, String> {
        let (row, long, zero) = (&self.t.rows[r], owned.len(), self.m.fits[&self.id].zero);
        let mut frames: Vec<Vec<Shape>> = vec![vec![]; long];
        let mut last: Option<(u16, [f64; 2], String)> = None;
        for (i, k) in row.keys.iter().enumerate() {
            let first = k.at as usize - 1;
            // The turning point as a part of its box. It stays the same while the thing stays fixed to it.
            let turns: Vec<Option<[f64; 2]>> = k.parts.iter().zip(&depths[i]).map(|(p, d)| {
                let t = &self.line.frames[first][d];
                let kept = last.as_ref().filter(|l| k.parts.len() == 1 && l.0 == t.what).map(|l| l.1).filter(|q| self.m.turned(t, *q).is_some_and(|[x, y]| (x - p.turn[0]).hypot(y - p.turn[1]) < 0.1));
                kept.or_else(|| self.m.turning(t, inside(&t.place, p.turn)?))
            }).collect();
            let one = match depths[i][..] { [d] => Some(&self.line.frames[first][&d]), _ => None };
            // What a movement ends with is the same thing as what it began with.
            let id = one.map(|t| last.as_ref().filter(|l| l.0 == t.what && i > 0 && goes(row, i - 1)).map_or_else(|| format!("{}-{}", t.what, t.serial), |l| l.2.clone()));
            for f in first..first + k.long as usize {
                for d in owned[f].iter().filter(|o| *o.1 == r && self.seen[f].contains_key(o.0)).map(|o| o.0) {
                    let t = &self.line.frames[f][d];
                    let part = depths[i].iter().position(|n| n == d);
                    let Some(shapes) = self.m.shape(t, zero, self.names.get(&t.serial), part.and_then(|p| turns[p]), &self.settings) else { continue };
                    for mut s in shapes {
                        if part.is_some() && let Some(id) = &id { s.id.clone_from(id); }
                        frames[f].push(s);
                    }
                }
            }
            last = one.zip(id).and_then(|(t, id)| Some((t.what, turns[0]?, id)));
        }
        unwind(&mut frames);

        let mut out = vec![];
        for (i, k) in row.keys.iter().enumerate() {
            let (from, end) = (k.at as usize - 1, (k.at + k.long) as usize - 1);
            let shape = k.moves == Move::Shape && frames[from].iter().any(|s| s.to.is_some());
            if shape && let Some(f) = (from..end).find(|f| frames[*f].iter().any(|s| s.to.is_some() && (eased(k.ease, (f - from) as f64 / k.long as f64) as f32 - s.mix).abs() > MIX)) { return Err(format!("frame {}: its shape tween is not as far", f + 1)) }
            if !shape && !goes(row, i) {
                if let Some(f) = (from..end).find(|f| frames[*f].len() != frames[from].len() || !frames[*f].iter().zip(&frames[from]).all(|(a, b)| close(a, b, 1.0))) { return Err(format!("frame {}: it changes without a key", f + 1)) }
                out.push(Key { at: k.at, tween: None, shapes: frames[from].clone() });
                continue
            }
            let before = out.len();
            fill(&frames, from, end, k.ease, &mut out);
            // One that ends before the next key has a key there, whatever its ease.
            let extra = out[before..].iter().filter(|k| k.at < end as u32).count().saturating_sub(1);
            if extra > 0 { more.push(format!("layer {}, frame {}: ease {} became {} more", row.name, k.at, k.ease, scripts::many(extra, "key"))); }
        }
        if (row.long() as usize) < long { out.push(Key { at: row.long() + 1, tween: None, shapes: vec![] }); }
        Ok(out)
    }

    /// Puts the maker's layers and the rest into one order. The rest gets a layer for each depth, as without a .fla.
    fn join(&self, made: Vec<(usize, Vec<Key>)>, owned: &Owned) -> Vec<(Option<usize>, Layer)> {
        let nth: HashMap<usize, usize> = made.iter().enumerate().map(|(n, m)| (m.0, n)).collect();
        // Between which two of the maker's layers, and at which depth.
        let mut rest: BTreeMap<(usize, u16), Vec<Vec<Shape>>> = BTreeMap::new();
        for depth in self.seen.iter().flat_map(|s| s.keys().copied()).collect::<BTreeSet<_>>() {
            let (mut part, mut low, mut high) = (vec![], 0, made.len());
            let mut put = |part: &mut Vec<usize>, gap: usize| {
                if part.is_empty() { return }
                let to = rest.entry((gap, depth)).or_insert_with(|| vec![vec![]; owned.len()]);
                for f in part.drain(..) { to[f] = vec![self.seen[f][&depth].clone()]; }
            };
            for f in (0..owned.len()).filter(|f| self.seen[*f].contains_key(&depth) && !owned[*f].contains_key(&depth)) {
                let under = owned[f].range(..depth).filter_map(|o| nth.get(o.1)).max().map_or(0, |n| n + 1);
                let over = owned[f].range(depth..).filter_map(|o| nth.get(o.1)).min().map_or(made.len(), |n| *n);
                if low.max(under) > high.min(over) { put(&mut part, low); (low, high) = (0, made.len()); }
                (low, high) = (low.max(under), high.min(over));
                part.push(f);
            }
            put(&mut part, low);
        }
        let grain = Grain { finer: 1, far: self.m.far, near: Some(NEAR) };
        let taken: BTreeSet<&str> = made.iter().map(|m| self.t.rows[m.0].name.as_str()).collect();
        let mut free = (1..).map(|n| format!("Layer {n}")).filter(|n| !taken.contains(n.as_str()));
        let mut all: Vec<(Option<usize>, String, Vec<Key>)> = vec![];
        let mut rest = rest.into_iter().peekable();
        for (n, m) in made.into_iter().map(Some).chain([None]).enumerate() {
            while let Some((_, frames)) = rest.next_if(|r| r.0.0 == n) { all.push((None, free.next().unwrap_or_default(), keys(frames, &grain))); }
            if let Some((r, keys)) = m { all.push((Some(r), self.t.rows[r].name.clone(), keys)); }
        }
        all.into_iter().enumerate().map(|(i, (r, name, keys))| (r, Layer { keys, ..Layer::new(format!("layer-{}", i + 1), name) })).collect()
    }

    /// The check that counts: what the finished file shows on each frame, held against the .swf. Gives the maker's layer
    /// that differs, if it is one of those.
    fn differs(&self, layers: &[(Option<usize>, Layer)]) -> Option<(Option<usize>, String)> {
        let text = Scene { length: self.seen.len() as u32, layers: layers.iter().map(|l| l.1.clone()).collect(), ..Scene::new("") }.to_text();
        let scene = match Scene::parse(&text) { Ok(s) => s, Err(e) => return Some((None, e)) };
        self.seen.iter().enumerate().find_map(|(f, want)| {
            let got: Vec<(Option<usize>, Shape)> = scene.layers.iter().zip(layers).flat_map(|(l, o)| shapes_at(l, f as u32 + 1).into_iter().map(|s| (o.0, s))).collect();
            if let Some(((r, s), w)) = got.iter().zip(want.values()).find(|((_, s), w)| !close(s, w, 1.0)) { return Some((*r, format!("frame {}: {}", f + 1, if s.src == w.src { format!("{:.1} pixels away", apart(s, w)) } else { "it is in another order".into() }))) }
            (got.len() != want.len()).then(|| (None, format!("frame {}: {} in place of {}", f + 1, scripts::many(got.len(), "thing"), want.len())))
        })
    }

    /// Why something is not the maker's. Empty when all that can be seen is.
    fn why(&self, rows: &[Result<Depths, String>], owned: &Owned) -> Vec<String> {
        let mut left: Vec<(u16, usize)> = vec![];
        for (f, s) in self.seen.iter().enumerate() { for d in s.keys().filter(|d| !owned[f].contains_key(d)) { let what = self.line.frames[f][d].what; if !left.iter().any(|l| l.0 == what) { left.push((what, f + 1)); } } }
        if left.is_empty() { return vec![] }
        let bad: Vec<String> = self.t.rows.iter().zip(rows).filter_map(|(r, d)| Some(format!("layer {}, {}", r.name, d.as_ref().err()?))).collect();
        if bad.is_empty() { left.into_iter().map(|(what, f)| format!("frame {f}: no layer has {}", (self.m.called)(what))).collect() } else { bad }
    }
}

/// The keys of one movement, from its first frame to the one after its last. Frames count from 0 here.
fn fill(frames: &[Vec<Shape>], from: usize, end: usize, ease: i16, out: &mut Vec<Key>) {
    let key = |f: usize, tween| Key { at: f as u32 + 1, tween, shapes: frames[f].clone() };
    // It goes on to the next key when the same thing is there, or else to its own last frame.
    let on = frames.get(end).is_some_and(|b| alike(&frames[from], b));
    let to = if on { end } else { end - 1 };
    let own = match ease { -100 => Some(Ease::Out), 0 => Some(Ease::Linear), 100 => Some(Ease::In), _ => None };
    if to <= from { out.push(key(from, None)); return }
    if let Some(e) = own && flows_as(frames, from, to, e) { out.push(key(from, Some(e))); } else { halve(frames, from, to, out); }
    if !on { out.push(key(to, None)); }
}

/// Even tweens, each half as long as the one that was not close enough.
fn halve(frames: &[Vec<Shape>], from: usize, to: usize, out: &mut Vec<Key>) {
    if to - from > 1 && !flows_as(frames, from, to, Ease::Linear) {
        let middle = (from + to) / 2;
        halve(frames, from, middle, out);
        halve(frames, middle, to, out);
    } else { out.push(Key { at: from as u32 + 1, tween: (to - from > 1).then_some(Ease::Linear), shapes: frames[from].clone() }); }
}

/// The same things, so that one can move to where the other is. Mirrored is a cut.
fn alike(a: &[Shape], b: &[Shape]) -> bool { !a.is_empty() && a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a.id == b.id && a.src == b.src && a.to == b.to && a.flip == b.flip) }

/// Whether a tween goes through every frame between two.
fn flows_as(frames: &[Vec<Shape>], from: usize, to: usize, ease: Ease) -> bool {
    let (a, b) = (&frames[from], &frames[to]);
    alike(a, b) && (from + 1..to).all(|f| {
        let t = ease.at((f - from) as f32 / (to - from) as f32);
        frames[f].len() == a.len() && a.iter().zip(b).zip(&frames[f]).all(|((a, b), real)| close(&between(a, b, t), real, SURE))
    })
}

const CORNERS: [[f32; 2]; 4] = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
/// How far the corners of two shapes are apart, at most.
fn apart(a: &Shape, b: &Shape) -> f64 {
    let (p, q) = (a.placing([1.0, 1.0]), b.placing([1.0, 1.0]));
    CORNERS.iter().map(|[x, y]| (p.transform_point(point(*x, *y)) - q.transform_point(point(*x, *y))).length() as f64).fold(0.0, f64::max)
}

/// Whether two shapes look the same. `part` is how much of what is allowed may be used up.
fn close(a: &Shape, b: &Shape, part: f64) -> bool {
    // What is laid over it, multiplied and added: a tone, and a tint over that.
    let color = |s: &Shape| {
        let t = s.tone.unwrap_or([1.0, 1.0, 1.0, 0.0, 0.0, 0.0]);
        let Some(c) = s.tint.as_deref().filter(|_| s.tinted > 0.0).and_then(strobe_player::format::color) else { return t };
        std::array::from_fn(|i| t[i] * (1.0 - s.tinted) + if i < 3 { 0.0 } else { c[i - 3] * s.tinted })
    };
    let far = if b.w.max(b.h) < SMALL as f32 { FAR_SMALL } else { FAR };
    let near = |a: f32, b: f32, by: f32| (a - b).abs() <= by * part as f32;
    a.src == b.src && a.to == b.to && a.blend == b.blend && apart(a, b) <= far * part && near(a.opacity, b.opacity, TONE) && near(a.mix, b.mix, TONE)
        && color(a).iter().zip::<[f32; 6]>(color(b)).all(|(a, b)| near(*a, b, TONE))
}


/// How many movements have the maker's keys, how many in part, and how many none of them.
pub fn said([own, part, baked]: [usize; 3]) -> String {
    let are = |n: usize, one: &str, more: &str| format!("{n} {}", if n == 1 { one } else { more });
    format!("Movements: {} the maker's own keys, {part} in part, {} worked out from the frames", are(own, "clip has", "clips have"), are(baked, "was", "were"))
}
