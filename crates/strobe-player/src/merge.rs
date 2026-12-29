//! The outline around a letter. Fonts put letters together from parts that lie over each other, which nobody sees until
//! a line is drawn around them.
use lyon::math::{Point, Vector, point};
use lyon::path::iterator::PathIterator;
use lyon::path::{Event, Path};
use std::collections::{HashMap, HashSet};

/// A path whose outlines come in groups, of so many each: those of one group as one shape, without the lines inside it.
/// Groups where nothing crosses stay as they are, with their curves.
pub fn merged(path: &Path, groups: &[usize], tolerance: f32) -> Path {
    let (mut out, mut all) = (Path::builder(), path.iter());
    for n in groups {
        let mut events: Vec<Event<Point, Point>> = vec![];
        for _ in 0..*n { for e in all.by_ref() { events.push(e); if matches!(e, Event::End { .. }) { break } } }
        let lines: Vec<[Point; 2]> = events.iter().copied().flattened(tolerance).filter_map(|e| match e { Event::Line { from, to } => Some([from, to]), Event::End { last, first, .. } => Some([last, first]), _ => None }).filter(|[a, b]| a != b).collect();
        match around(&lines, tolerance) {
            None => for e in events { out.path_event(e); },
            Some(runs) => for run in runs {
                out.begin(run[0]);
                let closed = run.len() > 2 && run[0] == run[run.len() - 1];
                for p in &run[1..run.len() - closed as usize] { out.line_to(*p); }
                out.end(closed);
            }
        }
    }
    out.build()
}

fn cross(a: Vector, b: Vector) -> f32 { a.x * b.y - a.y * b.x }

/// How often the lines go round a point.
fn turns(lines: &[[Point; 2]], p: Point) -> i32 {
    lines.iter().map(|[a, b]| if (a.y > p.y) == (b.y > p.y) || (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x <= p.x { 0 } else if b.y > a.y { 1 } else { -1 }).sum()
}

/// The lines between inside and outside, one after the other. None: no two of them cross.
fn around(lines: &[[Point; 2]], tolerance: f32) -> Option<Vec<Vec<Point>>> {
    let mut cuts: Vec<Vec<(f32, Point)>> = vec![vec![]; lines.len()];
    for i in 0..lines.len() {
        let [a, b] = lines[i];
        for j in i + 1..lines.len() {
            let [c, d] = lines[j];
            if a.x.max(b.x) < c.x.min(d.x) || c.x.max(d.x) < a.x.min(b.x) || a.y.max(b.y) < c.y.min(d.y) || c.y.max(d.y) < a.y.min(b.y) { continue }
            let (u, v) = (b - a, d - c);
            let area = cross(u, v);
            if area.abs() <= u.length() * v.length() * 1e-5 {
                // Along each other: each is cut where the other begins and ends.
                if cross(u, c - a).abs() > u.length() * tolerance * 0.05 { continue }
                for p in [c, d] { let s = (p - a).dot(u) / u.square_length(); if s > 0.0 && s < 1.0 && p != a && p != b { cuts[i].push((s, p)); } }
                for p in [a, b] { let t = (p - c).dot(v) / v.square_length(); if t > 0.0 && t < 1.0 && p != c && p != d { cuts[j].push((t, p)); } }
                continue
            }
            // One after the other.
            if b == c || d == a { continue }
            let (s, t) = (cross(c - a, v) / area, cross(c - a, u) / area);
            if !(0.0..=1.0).contains(&s) || !(0.0..=1.0).contains(&t) { continue }
            // The same point for both, to find the way on by it.
            let p = a + u * s;
            cuts[i].push((s, p));
            cuts[j].push((t, p));
        }
    }
    if cuts.iter().all(Vec::is_empty) { return None }
    let key = |p: Point| (p.x.to_bits(), p.y.to_bits());
    let (mut pieces, mut met) = (vec![], HashSet::new());
    for ([a, b], mut cuts) in lines.iter().zip(cuts) {
        cuts.sort_by(|x, y| x.0.total_cmp(&y.0));
        let mut from = *a;
        for to in cuts.into_iter().map(|c| c.1).chain([*b]) {
            let way = to - from;
            if way.length() > 0.0 {
                let (middle, side) = (from + way * 0.5, way.normalize() * (tolerance * 0.1));
                let [left, right] = [point(middle.x - side.y, middle.y + side.x), point(middle.x + side.y, middle.y - side.x)].map(|p| turns(lines, p) != 0);
                if left != right && met.insert((key(from), key(to))) { pieces.push([from, to]); }
            }
            from = to;
        }
    }
    let mut next: HashMap<_, Vec<usize>> = HashMap::new();
    for (i, [from, _]) in pieces.iter().enumerate().rev() { next.entry(key(*from)).or_default().push(i); }
    let (mut used, mut runs) = (vec![false; pieces.len()], vec![]);
    for first in 0..pieces.len() {
        if used[first] { continue }
        let mut run = vec![pieces[first][0]];
        let mut at = Some(first);
        while let Some(i) = at {
            used[i] = true;
            run.push(pieces[i][1]);
            at = if pieces[i][1] == run[0] { None } else { next.get(&key(pieces[i][1])).and_then(|n| n.iter().copied().find(|n| !used[*n])) };
        }
        runs.push(run);
    }
    Some(runs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use lyon::algorithms::length::approximate_length;
    use lyon::math::Box2D;
    use lyon::path::Winding;

    fn squares(list: &[(f32, f32, f32, Winding)]) -> Path {
        let mut b = Path::builder();
        for (x, y, size, way) in list { b.add_rectangle(&Box2D::new(point(*x, *y), point(x + size, y + size)), *way); }
        b.build()
    }

    #[test]
    fn parts_over_each_other_have_one_line_around_them() {
        use Winding::{Negative, Positive};
        let two = squares(&[(0.0, 0.0, 10.0, Positive), (5.0, 5.0, 10.0, Positive)]);
        let one = merged(&two, &[2], 0.01);
        assert!((approximate_length(one.iter(), 0.01) - 60.0).abs() < 0.01 && one.iter().filter(|e| matches!(e, Event::End { close: true, .. })).count() == 1, "{one:?}");
        // As two letters they stay two.
        assert!(merged(&two, &[1, 1], 0.01).iter().eq(two.iter()));
        // A hole is no part that crosses.
        let ring = squares(&[(0.0, 0.0, 10.0, Positive), (2.0, 2.0, 5.0, Negative)]);
        assert!(merged(&ring, &[2], 0.01).iter().eq(ring.iter()));
        // Two that share a part of an edge.
        let beside = squares(&[(0.0, 0.0, 10.0, Positive), (5.0, 0.0, 10.0, Positive)]);
        let one = merged(&beside, &[2], 0.01);
        assert!((approximate_length(one.iter(), 0.01) - 50.0).abs() < 0.01 && one.iter().all(|e| !matches!(e, Event::End { close: false, .. })), "{one:?}");
        // A hole that a third part cuts through.
        let cut = squares(&[(0.0, 0.0, 10.0, Positive), (2.0, 2.0, 5.0, Negative), (5.0, 5.0, 10.0, Positive)]);
        assert!((approximate_length(merged(&cut, &[3], 0.01).iter(), 0.01) - 80.0).abs() < 0.01);
    }
}
