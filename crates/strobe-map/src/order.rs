//! What is in front on a map. Only sums: nothing is drawn here.
use crate::{Look, View};
use std::cmp::Ordering;

/// A box standing on the map: the columns, rows and heights it takes up, and which layer it is from. The cell [2, 3]
/// goes from [1.5, 2.5] to [2.5, 3.5].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Item { pub from: [f32; 3], pub to: [f32; 3], pub layer: u16, pub what: u32 }

/// Less than this is no distance, since places have fractions that cannot be written exactly.
const NEAR: f32 = 1e-4;
const NONE: u32 = u32::MAX;

/// Puts them in the order to draw them in, back to front.
pub fn order(view: &View, items: &mut Vec<Item>) {
    let (cells, more) = sorted(view, items);
    if more.is_empty() { *items = cells; return }
    let all = weave(view, &cells, &more);
    items.clear();
    items.extend(all.into_iter().map(|i| cells.get(i as usize).copied().unwrap_or_else(|| more[i as usize - cells.len()])));
}

/// Those that stand on exactly one cell, sorted, which is right for them; and all others.
fn sorted(view: &View, items: &[Item]) -> (Vec<Item>, Vec<Item>) {
    let cell = |i: &Item| [0, 1].map(|n| ((i.from[n] + i.to[n]) / 2.0).round() as i32);
    let whole = |i: &Item| { let c = cell(i); [0, 1].iter().all(|n| (i.from[*n] - c[*n] as f32 + 0.5).abs() < NEAR && (i.to[*n] - c[*n] as f32 - 0.5).abs() < NEAR) };
    let (mut ones, mut more): (Vec<Item>, Vec<Item>) = items.iter().partition(|i| whole(i));
    ones.sort_by(|a, b| {
        let (p, q) = (cell(a), cell(b));
        let row = |c: [i32; 2]| if view.kind == Look::Iso { c[0] + c[1] } else { c[1] };
        row(p).cmp(&row(q)).then(p[0].cmp(&q[0])).then(a.from[2].total_cmp(&b.from[2])).then(a.layer.cmp(&b.layer)).then(a.what.cmp(&b.what))
    });
    // On one cell heights can overlap so that this is not what the rule says. Those are looked at one by one.
    let (mut out, mut begins): (Vec<Item>, usize) = (Vec::with_capacity(ones.len()), 0);
    for i in ones {
        if out.last().is_none_or(|o| cell(o) != cell(&i)) { begins = out.len(); }
        if out[begins..].iter().any(|o| behind(view, &i, o)) { more.push(i); } else { out.push(i); }
    }
    (out, more)
}

/// Whether a has to be drawn before b, given that their pictures overlap on the screen.
pub(crate) fn behind(view: &View, a: &Item, b: &Item) -> bool {
    let (mut first, mut last) = (false, false);
    // On a square map things beside each other never cover each other, so columns say nothing.
    for d in if view.kind == Look::Iso { 0..3 } else { 1..3 } {
        let (before, after) = (a.to[d] <= b.from[d] + NEAR, b.to[d] <= a.from[d] + NEAR);
        // Two flat things at one height say both, which is nothing.
        if before != after { if before { first = true } else { last = true } }
    }
    if first != last { return first }
    !first && by_middle(view, a, b).is_lt()
}

/// What decides when no direction does.
fn by_middle(view: &View, a: &Item, b: &Item) -> Ordering {
    let far = |i: &Item| if view.kind == Look::Iso { i.from[0] + i.to[0] + i.from[1] + i.to[1] } else { i.to[1] * 2.0 };
    let (p, q) = (far(a), far(b));
    if (p - q).abs() > NEAR { p.total_cmp(&q) } else { a.layer.cmp(&b.layer).then(a.what.cmp(&b.what)) }
}

/// From where to where it goes on the screen, in the directions of its sides. Two boxes overlap there when they do in
/// each of these: along the line of sight, none of the three changes.
fn spans(view: &View, i: &Item) -> [[f32; 2]; 3] {
    let ([_, long], up) = (view.size, view.up);
    let rise = |d: usize| [i.from[2] * up - i.to[d] * long, i.to[2] * up - i.from[d] * long].map(|n| n / long);
    if view.kind == Look::Iso { [[i.from[0] - i.to[1], i.to[0] - i.from[1]], rise(0), rise(1)] } else { [[i.from[0], i.to[0]], rise(1), rise(1)] }
}

fn meet(a: &[[f32; 2]; 3], b: &[[f32; 2]; 3]) -> bool { a.iter().zip(b).all(|(a, b)| a[0] + 10.0 * NEAR < b[1] && b[0] + 10.0 * NEAR < a[1]) }

/// Whether their pictures overlap on the screen.
#[cfg(test)]
fn overlap(view: &View, a: &Item, b: &Item) -> bool { meet(&spans(view, a), &spans(view, b)) }

/// The strips of the screen, one column wide, with the things that are in each.
struct Strips { first: i32, starts: Vec<u32>, holds: Vec<u32> }

impl Strips {
    fn range(s: &[f32; 2]) -> (i32, i32) { (s[0].floor() as i32, s[1].ceil() as i32) }

    fn new(spans: &[[[f32; 2]; 3]]) -> Strips {
        let first = spans.iter().map(|s| Strips::range(&s[0]).0).min().unwrap_or(0);
        let last = spans.iter().map(|s| Strips::range(&s[0]).1).max().unwrap_or(0);
        let mut starts = vec![0u32; (last - first).max(0) as usize + 1];
        let of = |s: &[[f32; 2]; 3]| { let (a, b) = Strips::range(&s[0]); (a - first) as usize..(b - first) as usize };
        // Counted first, then put in their places, so there is one list and not many.
        for s in spans { for n in of(s) { starts[n + 1] += 1; } }
        for n in 1..starts.len() { starts[n] += starts[n - 1]; }
        let mut next = starts.clone();
        let mut holds = vec![0; starts[starts.len() - 1] as usize];
        for (i, s) in spans.iter().enumerate() { for n in of(s) { holds[next[n] as usize] = i as u32; next[n] += 1; } }
        Strips { first, starts, holds }
    }

    /// All in the strips that something is in, some of them more than once.
    fn near(&self, s: &[[f32; 2]; 3]) -> impl Iterator<Item = u32> + '_ {
        let ((a, b), most) = (Strips::range(&s[0]), self.starts.len() as i32 - 1);
        let (a, b) = ((a - self.first).clamp(0, most), (b - self.first).clamp(0, most));
        let range = if a < b { self.starts[a as usize]..self.starts[b as usize] } else { 0..0 };
        self.holds[range.start as usize..range.end as usize].iter().copied()
    }
}

/// Puts more things among those that are in order already, which costs little when they are few. Gives places in the
/// first list, and after its end those in the second. The first keeps its order, where nothing makes it change.
pub fn weave(view: &View, cells: &[Item], more: &[Item]) -> Vec<u32> {
    if more.is_empty() { return (0..cells.len() as u32).collect() }
    let there: Vec<_> = cells.iter().map(|i| spans(view, i)).collect();
    let here: Vec<_> = more.iter().map(|i| spans(view, i)).collect();
    let n = cells.len();
    let mut w = Weave { view, cells, more, strips: Strips::new(&there), there, before: vec![vec![]; more.len()], heads: vec![NONE; n], links: vec![], done: vec![false; n + more.len()], reached: 0, out: Vec::with_capacity(n + more.len()) };
    let strips = Strips::new(&here);
    let mut met = vec![NONE; n];
    for (i, item) in more.iter().enumerate() {
        for c in w.strips.near(&here[i]) {
            if std::mem::replace(&mut met[c as usize], i as u32) == i as u32 || !meet(&here[i], &w.there[c as usize]) { continue }
            if behind(view, &cells[c as usize], item) { w.before[i].push(c); } else { w.links.push((w.heads[c as usize], (n + i) as u32)); w.heads[c as usize] = w.links.len() as u32 - 1; }
        }
        let mut others: Vec<u32> = strips.near(&here[i]).filter(|o| *o as usize != i && meet(&here[i], &here[*o as usize]) && behind(view, &more[*o as usize], item)).collect();
        others.sort_unstable();
        others.dedup();
        w.before[i].extend(others.into_iter().map(|o| o + n as u32));
    }
    let mut walk = Walk::default();
    for i in 0..n { w.reached = i as u32; if !w.done[i] { w.from(i as u32, &mut walk); } }
    w.reached = n as u32;
    let mut rest: Vec<u32> = (0..more.len() as u32).collect();
    rest.sort_by(|a, b| by_middle(view, &more[*a as usize], &more[*b as usize]));
    for i in rest { if !w.done[n + i as usize] { w.from(n as u32 + i, &mut walk); } }
    w.out
}

struct Weave<'a> { view: &'a View, cells: &'a [Item], more: &'a [Item], strips: Strips, there: Vec<[[f32; 2]; 3]>,
    /// What comes before each of the second list.
    before: Vec<Vec<u32>>,
    /// Which of the second list come before each of the first, as chains: the next link and the thing.
    heads: Vec<u32>, links: Vec<(u32, u32)>,
    done: Vec<bool>,
    /// All of the first list up to here have had their turn.
    reached: u32,
    out: Vec<u32> }

/// Finds circles (Tarjan's way), without calling itself: a map can have long chains.
#[derive(Default)]
struct Walk { count: u32, seen: std::collections::HashMap<u32, [u32; 2]>, open: Vec<u32>, path: Vec<(u32, usize)>, left: Vec<u32> }

impl Weave<'_> {
    fn item(&self, i: u32) -> &Item { self.cells.get(i as usize).unwrap_or_else(|| &self.more[i as usize - self.cells.len()]) }

    /// Adds what has to be drawn before something and is not yet.
    fn needs(&self, i: u32, out: &mut Vec<u32>) {
        let from = out.len();
        if let Some(b) = (i as usize).checked_sub(self.cells.len()) { out.extend(self.before[b].iter().filter(|o| !self.done[**o as usize])); return }
        let mut link = self.heads[i as usize];
        while link != NONE { let (next, o) = self.links[link as usize]; if !self.done[o as usize] { out.push(o); } link = next; }
        // In its turn, all before it in its own list are drawn. Asked for earlier, they are looked for.
        if i == self.reached { return }
        let (mine, me) = (&self.there[i as usize], self.item(i));
        out.extend(self.strips.near(mine).filter(|o| *o < i && !self.done[*o as usize] && meet(mine, &self.there[*o as usize]) && behind(self.view, self.item(*o), me)));
        out[from..].sort_unstable();
    }

    /// Draws something, and before it all that has to be.
    fn from(&mut self, start: u32, w: &mut Walk) {
        // Most have nothing before them.
        w.left.clear();
        self.needs(start, &mut w.left);
        if w.left.is_empty() { self.put(start); return }
        w.left.clear();
        w.seen.clear();
        w.count = 0;
        self.enter(start, w);
        while let Some((i, begins)) = w.path.last().copied() {
            if w.left.len() > begins {
                let Some(o) = w.left.pop() else { break };
                if self.done[o as usize] { continue }
                match w.seen.get(&o).copied() { None => self.enter(o, w), Some([at, _]) => lower(w, i, at) }
                continue
            }
            w.path.pop();
            let [at, low] = w.seen[&i];
            if let Some((above, _)) = w.path.last().copied() { lower(w, above, low); }
            if at != low { continue }
            let from = w.open.iter().rposition(|o| *o == i).unwrap_or(0);
            let circle = w.open.split_off(from);
            self.circle(circle);
        }
    }

    fn enter(&self, i: u32, w: &mut Walk) {
        w.seen.insert(i, [w.count; 2]);
        w.count += 1;
        w.open.push(i);
        w.path.push((i, w.left.len()));
        self.needs(i, &mut w.left);
    }

    fn put(&mut self, i: u32) { self.done[i as usize] = true; self.out.push(i); }

    /// Things that are each in front of the next. The one with the smallest middle is taken, then what is free, and so on.
    fn circle(&mut self, mut all: Vec<u32>) {
        if let [one] = all[..] { return self.put(one) }
        all.sort_by(|a, b| by_middle(self.view, self.item(*a), self.item(*b)));
        let spans: Vec<_> = all.iter().map(|i| spans(self.view, self.item(*i))).collect();
        let after: Vec<Vec<usize>> = (0..all.len()).map(|a| (0..all.len()).filter(|b| *b != a && meet(&spans[a], &spans[*b]) && behind(self.view, self.item(all[a]), self.item(all[*b]))).collect()).collect();
        let mut waits = vec![0; all.len()];
        for b in after.iter().flatten() { waits[*b] += 1; }
        let mut left: Vec<usize> = (0..all.len()).collect();
        while !left.is_empty() {
            let i = left.remove(left.iter().position(|i| waits[*i] == 0).unwrap_or(0));
            for b in &after[i] { waits[*b] -= 1; }
            self.put(all[i]);
        }
    }
}

fn lower(w: &mut Walk, i: u32, to: u32) { if let Some(s) = w.seen.get_mut(&i) { s[1] = s[1].min(to); } }

#[cfg(test)]
mod tests {
    use super::*;

    const ISO: View = View { kind: Look::Iso, size: [64.0, 32.0], up: 16.0 };
    const SQUARE: View = View { kind: Look::Square, size: [32.0, 32.0], up: 16.0 };

    /// Always the same chance.
    struct Chance(u64);
    impl Chance {
        fn next(&mut self) -> u64 { self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15); let z = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xbf58476d1ce4e5b9); let z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb); z ^ (z >> 31) }
        fn within(&mut self, from: f32, to: f32) -> f32 { from + (self.next() % 1_000_003) as f32 / 1_000_003.0 * (to - from) }
    }

    /// A cell from the ground to a height.
    fn cell(col: i32, row: i32, from: f32, to: f32, what: u32) -> Item { wide(col, row, [1, 1], from, to, what) }
    fn wide(col: i32, row: i32, covers: [i32; 2], from: f32, to: f32, what: u32) -> Item {
        let at = [col as f32 - 0.5, row as f32 - 0.5];
        Item { from: [at[0], at[1], from], to: [at[0] + covers[0] as f32, at[1] + covers[1] as f32, to], layer: 0, what }
    }
    fn person(col: f32, row: f32, high: f32, what: u32) -> Item { Item { from: [col - 0.3, row - 0.3, high], to: [col + 0.3, row + 0.3, high + 1.0], layer: 9, what } }

    /// The rule once more, written the long way. None: any order.
    fn rule(view: &View, a: &Item, b: &Item) -> Option<bool> {
        let iso = view.kind == Look::Iso;
        let says: Vec<bool> = (0..3).filter(|d| iso || *d > 0).filter_map(|d| match (a.to[d] <= b.from[d], b.to[d] <= a.from[d]) { (true, false) => Some(true), (false, true) => Some(false), _ => None }).collect();
        if says.contains(&true) && says.contains(&false) { return None }
        if let Some(s) = says.first() { return Some(*s) }
        let far = |i: &Item| if iso { (i.from[0] + i.to[0]) / 2.0 + (i.from[1] + i.to[1]) / 2.0 } else { i.to[1] };
        if (far(a) - far(b)).abs() < 5e-5 { return Some((a.layer, a.what) < (b.layer, b.what)) }
        Some(far(a) < far(b))
    }

    /// The corners of a box on the screen lie around it, so its picture is the hull of them.
    fn hull(view: &View, i: &Item) -> Vec<[f32; 2]> {
        let mut all: Vec<[f32; 2]> = (0..8).map(|n| view.to_screen(if n & 1 > 0 { i.to[0] } else { i.from[0] }, if n & 2 > 0 { i.to[1] } else { i.from[1] }, if n & 4 > 0 { i.to[2] } else { i.from[2] })).collect();
        all.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
        let side = |all: &mut dyn Iterator<Item = [f32; 2]>| {
            let mut out: Vec<[f32; 2]> = vec![];
            for p in all {
                while let [.., a, b] = out[..] { if (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]) <= 0.0 { out.pop(); } else { break } }
                out.push(p);
            }
            out.pop();
            out
        };
        let mut out = side(&mut all.iter().copied());
        out.extend(side(&mut all.iter().rev().copied()));
        out
    }

    /// How deep two pictures are in each other, in points: less than nothing when a line fits between them.
    fn deep(a: &[[f32; 2]], b: &[[f32; 2]]) -> f32 {
        [a, b].iter().flat_map(|s| (0..s.len()).map(|i| (s[i], s[(i + 1) % s.len()]))).map(|(p, q)| {
            let n = [q[1] - p[1], p[0] - q[0]];
            let long = n[0].hypot(n[1]).max(1e-6);
            let on = |s: &[[f32; 2]]| s.iter().map(|p| (p[0] * n[0] + p[1] * n[1]) / long).fold([f32::MAX, f32::MIN], |m, v| [m[0].min(v), m[1].max(v)]);
            let (a, b) = (on(a), on(b));
            (a[1] - b[0]).min(b[1] - a[0])
        }).fold(f32::MAX, f32::min)
    }

    /// Every pair that overlaps is as the rule says, unless it is part of a circle. Says how many pairs were looked at, and how many were in circles.
    #[track_caller]
    fn right(view: &View, sorted: &[Item]) -> (usize, usize) {
        let n = sorted.len();
        let hulls: Vec<_> = sorted.iter().map(|i| hull(view, i)).collect();
        let mut leads = vec![vec![false; n]; n];
        for a in 0..n { for b in 0..n { if a != b && rule(view, &sorted[a], &sorted[b]) == Some(true) && deep(&hulls[a], &hulls[b]) > 0.05 { leads[a][b] = true; } } }
        let direct = leads.clone();
        for k in 0..n { for a in 0..n { for b in 0..n { leads[a][b] |= leads[a][k] && leads[k][b]; } } }
        let mut found = (0, 0);
        for a in 0..n { for b in 0..n { if direct[a][b] {
            found.0 += 1;
            if leads[b][a] { found.1 += 1; continue }
            assert!(a < b, "{view:?}: {:?} is behind {:?}, but is drawn later", sorted[a], sorted[b]);
        } } }
        found
    }

    #[test]
    fn it_is_what_a_slow_method_says() {
        let (mut chance, mut found) = (Chance(3), (0, 0));
        for round in 0..2000 {
            for view in [ISO, SQUARE] {
                let mut items: Vec<Item> = (0..2 + chance.next() % 11).map(|n| {
                    let from: [f32; 3] = [6.0, 6.0, 3.0].map(|most| chance.within(0.0, most));
                    Item { from, to: from.map(|n| n + chance.within(0.3, 4.0)), layer: (chance.next() % 3) as u16, what: n as u32 }
                }).collect();
                let was = items.len();
                order(&view, &mut items);
                let mut names: Vec<u32> = items.iter().map(|i| i.what).collect();
                names.sort();
                assert_eq!(names, (0..was as u32).collect::<Vec<_>>(), "round {round}");
                let (pairs, circles) = right(&view, &items);
                found = (found.0 + pairs, found.1 + circles);
            }
        }
        assert!(found.0 > 20_000 && found.1 > 0 && found.1 * 10 < found.0, "{found:?}");
    }

    #[test]
    fn a_map_with_things_on_it_is_too() {
        let mut chance = Chance(5);
        for round in 0..40 { for view in [ISO, SQUARE] {
            let mut items = vec![];
            for (r, c) in (0..5).flat_map(|r| (0..5).map(move |c| (r, c))) {
                let h = [0, 0, 0, 1, 3][(chance.next() % 5) as usize] as f32;
                items.push(cell(c, r, 0.0, h, items.len() as u32));
                if chance.next().is_multiple_of(5) { items.push(Item { layer: 1, ..cell(c, r, h + 0.1, h + 2.0, items.len() as u32) }); }
            }
            let cells = items.len();
            for _ in 0..5 { items.push(person(chance.within(0.0, 4.0), chance.within(0.0, 4.0), 0.1 + (chance.next() % 3) as f32, items.len() as u32)); }
            for _ in 0..2 { items.push(wide((chance.next() % 3) as i32, (chance.next() % 4) as i32, [3, 2], 0.1, 3.0, items.len() as u32)); }
            // Those of the cells first, then the rest among them: the same rule holds.
            let mut first = items[..cells].to_vec();
            order(&view, &mut first);
            right(&view, &first);
            let woven: Vec<Item> = weave(&view, &first, &items[cells..]).into_iter().map(|i| first.get(i as usize).copied().unwrap_or_else(|| items[cells + i as usize - first.len()])).collect();
            assert_eq!(woven.len(), items.len(), "round {round}");
            right(&view, &woven);
            order(&view, &mut items);
            right(&view, &items);
        } }
    }

    /// Whether the first is drawn before the second, or anywhere when they do not meet on the screen.
    #[track_caller]
    fn first(view: &View, items: &[Item], a: u32, b: u32) -> bool {
        let mut all = items.to_vec();
        order(view, &mut all);
        let at = |w: u32| all.iter().position(|i| i.what == w).unwrap();
        at(a) < at(b) || !overlap(view, &all[at(a)], &all[at(b)])
    }

    /// A flat field, a house of 3 by 2 on [3, 3] to [5, 4], and somebody.
    fn village(col: f32, row: f32) -> Vec<Item> {
        let mut all: Vec<Item> = (0..81).map(|n| cell(n % 9, n / 9, 0.0, 0.0, n as u32)).collect();
        all.extend([wide(3, 3, [3, 2], 0.1, 4.0, 100), person(col, row, 0.1, 101)]);
        all
    }

    /// Whether somebody there and the house meet on the screen, so that the order counts.
    fn meets(view: &View, col: f32, row: f32) -> bool { let all = village(col, row); overlap(view, &all[81], &all[82]) }

    #[test]
    fn somebody_stands_on_each_side_of_a_house() {
        for (col, row, in_front) in [(4.0, 2.0, false), (2.0, 3.0, false), (2.0, 4.0, false), (4.0, 5.0, true), (6.0, 3.0, true), (6.0, 4.0, true), (3.0, 5.0, true)] {
            assert!(meets(&ISO, col, row), "{col}, {row}");
            assert_eq!(first(&ISO, &village(col, row), 100, 101), in_front, "{col}, {row}");
        }
        for (col, row, in_front) in [(4.0, 2.0, false), (4.0, 5.0, true)] { assert!(meets(&SQUARE, col, row)); assert_eq!(first(&SQUARE, &village(col, row), 100, 101), in_front, "{col}, {row}"); }
    }

    #[test]
    fn somebody_walks_past_a_house() {
        let mut met = [0; 4];
        for step in 0..40 {
            let at = step as f32 * 0.2;
            for (n, (col, row)) in met.iter_mut().zip([(at, 5.0), (at, 2.0), (6.0, at), (2.0, at)]) { *n += meets(&ISO, col, row) as u32; }
            assert!(first(&ISO, &village(at, 5.0), 100, 101), "in front, {at}");
            assert!(first(&SQUARE, &village(at, 5.0), 100, 101), "in front, {at}");
            // Along the row behind it, until the corner is passed.
            if at < 6.0 { assert!(first(&ISO, &village(at, 2.0), 101, 100), "behind, {at}"); }
            assert!(first(&ISO, &village(6.0, at), 100, 101), "to the right, {at}");
            assert!(first(&ISO, &village(2.0, at), 101, 100) || at > 4.7, "to the left, {at}");
        }
        assert!(met.iter().all(|n| *n > 8), "{met:?}");
    }

    #[test]
    fn cliffs_and_bridges() {
        for view in [ISO, SQUARE] {
            // A cliff of two steps on the cell [2, 2], and somebody behind it, on it and before it.
            let field = |who: Item| { let mut all: Vec<Item> = (0..25).map(|n| cell(n % 5, n / 5, 0.0, if n == 12 { 2.0 } else { 0.0 }, n as u32)).collect(); all.push(who); all };
            assert!(first(&view, &field(person(2.0, 1.0, 0.1, 50)), 50, 12));
            assert!(first(&view, &field(person(2.0, 2.0, 2.1, 50)), 12, 50));
            assert!(first(&view, &field(person(2.0, 3.0, 0.1, 50)), 12, 50));
            // A bridge two steps up, over three cells: under it, on it.
            let bridge = |who: Item| { let mut all = field(who); all[12].to[2] = 0.0; all.push(wide(1, 2, [3, 1], 2.0, 2.2, 60)); all };
            assert!(first(&view, &bridge(person(2.0, 2.0, 0.1, 50)), 50, 60));
            assert!(first(&view, &bridge(person(2.0, 2.0, 2.2, 50)), 60, 50));
        }
        // Two wide things in an L, with somebody in the corner behind both and in front of both.
        let corner = |who: Item| vec![wide(1, 1, [1, 4], 0.0, 3.0, 1), wide(2, 4, [4, 1], 0.0, 3.0, 2), who];
        assert!(first(&ISO, &corner(person(3.0, 2.0, 0.0, 3)), 1, 3) && first(&ISO, &corner(person(3.0, 2.0, 0.0, 3)), 3, 2));
        assert!(first(&ISO, &corner(person(3.0, 6.0, 0.0, 3)), 2, 3) && first(&ISO, &corner(person(0.0, 2.0, 0.0, 3)), 3, 1));
    }

    #[test]
    fn a_circle_comes_to_an_end() {
        // Each lies over the next, as three beams can.
        let beam = |from: [f32; 3], to: [f32; 3], what| Item { from, to, layer: 0, what };
        let beams = [beam([0.0, 2.0, 0.0], [4.0, 3.0, 1.0], 0), beam([3.0, 0.0, 1.0], [4.0, 2.5, 2.0], 1), beam([1.0, 0.0, 0.5], [2.0, 2.0, 4.0], 2)];
        let mut all = beams.to_vec();
        order(&ISO, &mut all);
        assert_eq!(all.len(), 3);
        // A long row, all asked for by a beam over it, and that by the cell before it: nothing calls itself too deep.
        let row = (0..3000).map(|n| cell(n, 0, 0.0, 1.0, n as u32));
        let mut long: Vec<Item> = row.chain([wide(0, 0, [3000, 1], 1.0, 2.0, 5000), cell(0, 1, 0.0, 4.0, 6000)]).collect();
        order(&ISO, &mut long);
        assert_eq!((long.len(), long[3000].what, long[3001].what), (3002, 5000, 6000));
    }
}
