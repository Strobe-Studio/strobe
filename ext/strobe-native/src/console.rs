//! What a game's code has written, until the window asks for it.
use serde::Serialize;
use std::collections::{HashMap, VecDeque};
use strobe_game::quick::{Kind, Trouble};

/// More lines than this are not kept. The window keeps as many.
const MOST: usize = 1000;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Line { kind: &'static str, path: String, line: u32, column: u32, says: String }

/// Lines that are equal are counted, so a game that writes in every step fills nothing.
#[derive(Default)]
pub struct Console { lines: VecDeque<(Line, u32)>, places: HashMap<Line, usize>,
    /// How many went at the front.
    gone: usize }

/// A line as the window gets it, with how often it was written since it last asked.
#[derive(Serialize)]
pub struct Told { kind: &'static str, path: String, line: u32, column: u32, says: String, count: u32 }

impl Console {
    pub fn add(&mut self, kind: Kind, at: Trouble) {
        let kind = match kind { Kind::Log => "log", Kind::Warn => "warn", Kind::Error => "error" };
        let line = Line { kind, path: at.path, line: at.line, column: at.column, says: at.says };
        if let Some(i) = self.places.get(&line) { self.lines[i - self.gone].1 += 1; return }
        if self.lines.len() == MOST && let Some((old, _)) = self.lines.pop_front() { self.places.remove(&old); self.gone += 1; }
        self.places.insert(line.clone(), self.gone + self.lines.len());
        self.lines.push_back((line, 1));
    }

    pub fn take(&mut self) -> Vec<Told> {
        std::mem::take(self).lines.into_iter().map(|(l, count)| Told { kind: l.kind, path: l.path, line: l.line, column: l.column, says: l.says, count }).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_lines_are_counted_and_only_the_last_are_kept() {
        let mut c = Console::default();
        let mut add = |n: usize| c.add(Kind::Log, Trouble { says: n.to_string(), ..Default::default() });
        for n in 0..1500 { add(n); add(n); }
        for _ in 0..3 { add(1499); }
        add(3);
        let all = c.take();
        assert_eq!(all.len(), 1000);
        let short = |t: &Told| (t.says.clone(), t.count);
        assert_eq!([short(&all[0]), short(&all[998]), short(&all[999])], [("501".into(), 2), ("1499".into(), 5), ("3".into(), 1)]);
        assert!(c.take().is_empty());
    }
}
