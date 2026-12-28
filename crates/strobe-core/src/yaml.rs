//! YAML for everything people and agents write by hand: read with the line of each mistake, and changed without
//! touching anything else in the file. Which words count as what is in docs/design/settings.md, "Traps of YAML".
use saphyr_parser::{Event, Parser, ScalarStyle, ScanError};
use serde_json::{Map, Number, Value};
use std::borrow::Cow;
use std::ops::Range;

/// What is wrong in a text, and in which line, from 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wrong { pub line: usize, pub says: String }

impl std::fmt::Display for Wrong {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "line {}: {}", self.line, self.says) }
}

/// A change: the names that lead to a place, and what is to stand there. None takes it out.
pub type Change = (Vec<String>, Option<Value>);

const MAX_TEXT: usize = 8 * 1024 * 1024;
/// A scene with shapes as deep in each other as they go needs 71.
const MAX_DEPTH: usize = 96;
/// How far a new section stands in, when the file does not show it.
const STEP: usize = 2;

fn wrong<T>(line: usize, says: impl Into<String>) -> Result<T, Wrong> { Err(Wrong { line, says: says.into() }) }

/// Reads a text. An empty file is an empty object.
pub fn read(text: &str) -> Result<Value, Wrong> { Ok(value(&tree(&ended(text))?, false)) }

/// The same, but what stands there without quotes is always text, as it is written: off, 1, 050, null.
pub fn read_words(text: &str) -> Result<Value, Wrong> { Ok(value(&tree(&ended(text))?, true)) }

/// The same content as JSON, with every value on the line where it stands in the YAML.
pub fn as_json(text: &str) -> Result<String, Wrong> {
    let text = ended(text);
    json(&text, &tree(&text)?, &|_| None)
}

/// The line a name stands on. "3" is also the fourth entry of a list.
pub fn line(text: &str, path: &[&str]) -> Option<usize> {
    let text = ended(text);
    line_in(&text, &tree(&text).ok()?, path)
}

/// The same for a text that was read already.
pub(crate) fn line_in(text: &str, tree: &Node, path: &[&str]) -> Option<usize> {
    let (mut node, mut at) = (tree, 0);
    for name in path {
        let e = &node.entries()[node.find(name)?];
        (node, at) = (&e.node, e.start);
    }
    Some(line_at(text, at))
}

/// The line of one row of a text after a |, from 0. In a text written another way, the line of its name.
pub(crate) fn row_in(text: &str, tree: &Node, path: &[&str], row: usize) -> Option<usize> {
    let mut node = tree;
    for name in path { node = &node.entries()[node.find(name)?].node; }
    if matches!(node.what, What::One(Style::Rows, _)) && text[node.start..].starts_with('|') { Some(line_at(text, node.start) + 1 + row) } else { line_in(text, tree, path) }
}

/// Changes one value, or takes it out. Every other line stays as it is.
pub fn set(text: &str, path: &[&str], new: Option<&Value>) -> Result<String, Wrong> {
    set_all(text, &[(path.iter().map(|p| p.to_string()).collect(), new.cloned())])
}

/// Many changes, one after the other. What comes out is read again: it says what was meant, or this is an error.
pub fn set_all(text: &str, changes: &[Change]) -> Result<String, Wrong> {
    let mut now = ended(text).into_owned();
    let mut tree = tree(&now)?;
    let mut meant = value(&tree, false);
    let (mut left, mut any) = (changes, false);
    while !left.is_empty() {
        // As many at once as do not get in each other's way, since reading a large file takes a while.
        let mut round = Round::default();
        let mut n = 0;
        for (path, new) in left {
            let plan = match Writer::new(&now, &tree).plan(path, new.as_ref()) {
                Ok(Some(p)) => p,
                // An earlier change may make it possible, or give it something to do.
                Ok(None) | Err(_) if !round.plans.is_empty() => break,
                Ok(None) => { n += 1; continue }
                Err(e) => return Err(e),
            };
            if !round.takes(&plan) { break }
            apply(&mut meant, path, new.as_ref());
            round.plans.push(plan);
            n += 1;
        }
        left = &left[n..];
        if round.plans.is_empty() { continue }
        any = true;
        now = round.write(&now);
        tree = self::tree(&now).map_err(|w| Wrong { line: w.line, says: "This cannot be changed here without breaking the file. Nothing was written. Change it by hand.".into() })?;
    }
    if !any { return Ok(text.into()) }
    if value(&tree, false) != meant {
        let line = changes.first().and_then(|(path, _)| self::line(text, &path.iter().map(String::as_str).collect::<Vec<_>>())).unwrap_or(1);
        return wrong(line, "This cannot be changed here without changing something else. Nothing was written. Change it by hand.")
    }
    Ok(now)
}

/// Gives a name in a section another one. What stands under it stays, letter for letter.
pub fn rename(text: &str, path: &[&str], to: &str) -> Result<String, Wrong> {
    let now = ended(text);
    let tree = tree(&now)?;
    let Some((last, around)) = path.split_last() else { return wrong(1, "There is no name here.") };
    let mut node = &tree;
    for n in around { match node.find(n) { Some(i) => node = &node.entries()[i].node, None => return wrong(1, format!("There is no {n} here.")) } }
    let Some(e) = node.find(last).filter(|_| !node.list()).map(|i| &node.entries()[i]) else { return wrong(1, format!("There is no {last} here.")) };
    if node.find(to).is_some() { return wrong(line_at(&now, e.start), format!("There is already a {to} here.")) }
    let new = format!("{}{}{}", &now[..e.start], name(to, !node.is(Shape::Block)), &now[e.named..]);
    let place = [around, &[to]].concat();
    let get = |v: &Value, path: &[&str]| path.iter().try_fold(v, |v, n| v.get(*n)).cloned();
    if read(&new).ok().and_then(|v| get(&v, &place)) != get(&value(&tree, false), path) { return wrong(line_at(&now, e.start), "This name cannot be changed here. Nothing was written. Change it by hand.") }
    Ok(new)
}

/// Puts what is in a section into another order. Each takes its lines along, and the comments right above them.
pub(crate) fn order(text: &str, path: &[&str], names: &[&str]) -> Result<String, Wrong> {
    let now = ended(text);
    let tree = tree(&now)?;
    let mut node = &tree;
    for n in path { match node.find(n) { Some(i) => node = &node.entries()[i].node, None => return wrong(1, format!("There is no {n} here.")) } }
    let entries = node.entries();
    let cannot = || wrong(line_at(&now, node.start), "What is here cannot be put into another order. Nothing was written. Change it by hand.");
    let (Some(first), Some(last)) = (entries.first(), entries.last()) else { return cannot() };
    if !node.is(Shape::Block) || node.list() || names.len() != entries.len() || !now[line_start(&now, first.start)..first.start].trim().is_empty() { return cannot() }
    // Where the lines of each begin. What is before the first one stays.
    let mut from = vec![];
    let mut least = 0;
    for e in entries {
        let mut at = line_start(&now, e.start);
        while at > least {
            let above = line_start(&now, at - 1);
            if above < least || !now[above..at].trim_start().starts_with('#') { break }
            at = above;
        }
        from.push(at);
        least = next_line(&now, e.end());
    }
    from.push(next_line(&now, last.end()));
    let mut out = String::with_capacity(now.len());
    out += &now[..from[0]];
    for n in names { let Some(i) = node.find(n) else { return cannot() }; out += &now[from[i]..from[i + 1]]; }
    Ok(out + &now[from[entries.len()]..])
}

/// A whole new file, with a line for each name.
pub fn text(value: &Value) -> String {
    let form = Form { nl: "\n", step: STEP };
    match value {
        Value::Object(o) if o.is_empty() => String::new(),
        Value::Object(_) => form.lines(value, 0) + "\n",
        Value::Array(_) if one_line(value).is_none() => form.lines(value, 0) + "\n",
        v => form.after(v, 0, 0, "").trim_start().to_owned() + "\n",
    }
}

// ---- Reading ----

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Style {
    /// Nothing is written there.
    Nothing,
    Plain,
    Quoted,
    /// Rows after a | or >.
    Rows,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    /// A line for each.
    Block,
    /// Between brackets.
    Flow,
    /// `a: b` in a list between brackets, without brackets of its own.
    Pair,
}

#[derive(Debug)]
enum What { One(Style, String), Many { list: bool, shape: Shape, entries: Vec<Entry> } }

/// A value and its bytes in the text.
#[derive(Debug)]
pub(crate) struct Node { start: usize, end: usize, what: What }

/// One of a section or a list.
#[derive(Debug)]
struct Entry {
    /// Empty in a list.
    name: String,
    /// Where the name begins, or the dash.
    start: usize,
    /// The end of the name.
    named: usize,
    /// After the colon or the dash.
    after: Option<usize>,
    node: Node,
}

impl Entry {
    fn end(&self) -> usize { self.node.end.max(self.after.unwrap_or(self.named)) }
}

impl Node {
    fn entries(&self) -> &[Entry] { match &self.what { What::Many { entries, .. } => entries, _ => &[] } }
    fn find(&self, name: &str) -> Option<usize> {
        match &self.what {
            What::Many { list: true, entries, .. } => place(name).filter(|i| *i < entries.len()),
            What::Many { entries, .. } => entries.iter().position(|e| e.name == name),
            What::One(..) => None,
        }
    }
    fn is(&self, s: Shape) -> bool { matches!(&self.what, What::Many { shape, .. } if *shape == s) }
    fn list(&self) -> bool { matches!(&self.what, What::Many { list: true, .. }) }
    fn nothing(&self) -> bool { matches!(self.what, What::One(Style::Nothing, _)) }
}

/// A place in a list, as it is written: 0, 1, 2.
fn place(name: &str) -> Option<usize> { name.parse().ok().filter(|i: &usize| i.to_string() == name) }

/// The text with an end to its last line.
pub(crate) fn ended(text: &str) -> Cow<'_, str> {
    if text.is_empty() || text.ends_with('\n') { Cow::Borrowed(text) } else { Cow::Owned(format!("{text}{}", line_end(text))) }
}

fn line_end(text: &str) -> &'static str { if text.split_once('\n').is_some_and(|(a, _)| a.ends_with('\r')) { "\r\n" } else { "\n" } }
fn line_at(text: &str, at: usize) -> usize { text.as_bytes()[..at].iter().filter(|b| **b == b'\n').count() + 1 }

/// Where the line of a place begins. The mark that some editors put before a file is no part of it.
fn line_start(text: &str, at: usize) -> usize {
    match text[..at].rfind('\n') { Some(i) => i + 1, None if text.starts_with('\u{feff}') => at.min(3), None => 0 }
}
/// Where the line of a place ends, before its line break.
fn line_stop(text: &str, at: usize) -> usize {
    let end = text[at..].find('\n').map_or(text.len(), |i| at + i);
    if text[at..end].ends_with('\r') { end - 1 } else { end }
}
fn next_line(text: &str, at: usize) -> usize { text[at..].find('\n').map_or(text.len(), |i| at + i + 1) }

/// Goes over spaces, empty lines and comments.
fn over(text: &str, mut at: usize) -> usize {
    loop {
        at += text[at..].len() - text[at..].trim_start_matches([' ', '\t', '\r', '\n']).len();
        if !text[at..].starts_with('#') { return at }
        at = line_stop(text, at);
    }
}

/// What is being read: a section or a list that is not at its end yet.
struct Open { list: bool, shape: Shape, start: usize, line: usize, entries: Vec<Entry>, names: std::collections::HashSet<String>,
    /// A name that waits for its value: itself, its bytes and what is after the colon.
    name: Option<(String, usize, usize, Option<usize>)> }

pub(crate) fn tree(text: &str) -> Result<Node, Wrong> { tree_of(text, usize::MAX) }

/// The same for a text from strangers: with more than `most` values it is refused, before they fill the memory.
pub(crate) fn tree_of(text: &str, most: usize) -> Result<Node, Wrong> {
    if text.len() > MAX_TEXT { return wrong(1, "This file is larger than 8 MB.") }
    // The lines between them would be read as something else.
    if text.contains("<<<<<<<") && let Some(i) = text.lines().position(|l| l.starts_with("<<<<<<<")) {
        return wrong(i + 1, "Two versions of this file were put together here and nobody chose. Keep one, and delete the lines with <<<<<<<, ======= and >>>>>>>.")
    }
    // The parser counts characters, and here bytes count.
    let bytes: Option<Vec<u32>> = (!text.is_ascii()).then(|| {
        let mut all = Vec::with_capacity(text.chars().count() + 1);
        all.extend(text.char_indices().map(|(i, _)| i as u32).chain([text.len() as u32]));
        all
    });
    match events(text, text, bytes.as_deref(), most) {
        // JSON writes a character such as 😀 as two halves, which YAML does not know.
        Err(w) if text.contains("\\ud") || text.contains("\\uD") => match joined(text) { Some((other, places)) => { drop(bytes); events(text, &other, Some(&places), most) }, None => Err(w) },
        done => done,
    }
}

/// The text with characters in two halves made whole, and the byte in the old text for each of its characters.
fn joined(text: &str) -> Option<(String, Vec<u32>)> {
    let half = |at: usize| text.get(at..at + 6).and_then(|s| s.strip_prefix("\\u")).and_then(|s| u32::from_str_radix(s, 16).ok());
    let (mut out, mut places, mut at, mut any) = (String::with_capacity(text.len()), vec![], 0, false);
    while let Some(c) = text[at..].chars().next() {
        places.push(at as u32);
        let pair = (c == '\\').then(|| Some((half(at)?, half(at + 6)?))).flatten().filter(|(a, b)| (0xD800..0xDC00).contains(a) && (0xDC00..0xE000).contains(b));
        if let Some((a, b)) = pair {
            out.extend(char::from_u32(0x10000 + ((a - 0xD800) << 10) + (b - 0xDC00)));
            (at, any) = (at + 12, true);
        } else if c == '\\' && let Some(next) = text[at + 1..].chars().next() {
            // Whatever is after it belongs to it, also another one.
            places.push(at as u32 + 1);
            out.extend([c, next]);
            at += 1 + next.len_utf8();
        } else { out.push(c); at += c.len_utf8(); }
    }
    places.push(text.len() as u32);
    any.then_some((out, places))
}

/// Reads `parsed`, whose characters are at `places` in `text`.
fn events(text: &str, parsed: &str, places: Option<&[u32]>, most: usize) -> Result<Node, Wrong> {
    let byte = |i: usize| match places { Some(p) => p[i.min(p.len() - 1)] as usize, None => i.min(text.len()) };
    let (mut open, mut root, mut documents, mut values): (Vec<Open>, Option<Node>, usize, usize) = (vec![], None, 0, 0);
    for event in Parser::new_from_str(parsed) {
        let (event, span) = event.map_err(|e| explained(text, &e, &open))?;
        let (line, start, end) = (span.start.line(), byte(span.start.index()), byte(span.end.index()));
        let (anchor, tag) = match &event { Event::Scalar(_, _, a, t) | Event::SequenceStart(a, t) | Event::MappingStart(a, t) => (*a, t.is_some()), Event::Alias(_) => (1, false), _ => (0, false) };
        if anchor > 0 { return wrong(line, "A word that begins with & or * is a mark, and marks are not used here. Put quotes around it.") }
        if tag { return wrong(line, "A word that begins with ! is a mark, and marks are not used here. Put quotes around it.") }
        let node = match event {
            Event::DocumentStart(_) => {
                documents += 1;
                if documents > 1 { return wrong(line, "A second --- begins another file here. Keep one.") }
                continue
            }
            Event::SequenceStart(..) | Event::MappingStart(..) => {
                if open.len() >= MAX_DEPTH { return wrong(line, format!("This is more than {MAX_DEPTH} levels deep.")) }
                let list = matches!(event, Event::SequenceStart(..));
                let around = open.last();
                if around.is_some_and(|o| !o.list && o.name.is_none()) { return wrong(line, "A list or section cannot be a name. Put quotes around it if it is text.") }
                let shape = if end > start { Shape::Flow } else if around.is_some_and(|o| o.shape != Shape::Block) { Shape::Pair } else { Shape::Block };
                // A list may stand no further in than its name. Then its place is told after the dash.
                let start = match around.and_then(|o| o.name.as_ref()?.3) { Some(after) if list && shape == Shape::Block => over(text, after), _ => start };
                open.push(Open { list, shape, start, line, entries: vec![], names: Default::default(), name: None });
                continue
            }
            Event::SequenceEnd | Event::MappingEnd => {
                let Some(o) = open.pop() else { continue };
                let end = if o.shape == Shape::Flow { end } else { o.entries.last().map_or(o.start, Entry::end) };
                Node { start: o.start, end, what: What::Many { list: o.list, shape: o.shape, entries: o.entries } }
            }
            Event::Scalar(word, style, ..) => {
                let style = match style {
                    ScalarStyle::Plain if word.is_empty() => Style::Nothing,
                    ScalarStyle::Plain => Style::Plain,
                    ScalarStyle::SingleQuoted | ScalarStyle::DoubleQuoted => Style::Quoted,
                    ScalarStyle::Literal | ScalarStyle::Folded => Style::Rows,
                };
                let end = if style == Style::Quoted { closed(text, start).unwrap_or(end) } else { end };
                if let Some(o) = open.last_mut().filter(|o| !o.list && o.name.is_none()) {
                    if style == Style::Nothing { return wrong(line, "A name is missing before the colon.") }
                    if style == Style::Plain && word == "<<" { return wrong(line, "<< is a mark, and marks are not used here. Put quotes around it.") }
                    if !o.names.insert(word.to_string()) { return wrong(line, format!("{word} is here twice. Keep one.")) }
                    if o.shape == Shape::Block && text[line_start(text, start)..start].contains('\t') { return wrong(line, TAB) }
                    let colon = over(text, end);
                    o.name = Some((word.into_owned(), start, end, text[colon..].starts_with(':').then_some(colon + 1)));
                    continue
                }
                let end = if style != Style::Rows { end } else {
                    // The parser stops after the spaces of the next line. The empty lines before are only its own with a +.
                    let body = &text[start..end];
                    let body = &body[..body.rfind('\n').map_or(body.len(), |i| i + 1)];
                    let head = body.lines().next().unwrap_or("").split('#').next().unwrap_or("").len();
                    let cut = if body[..head].contains('+') { body.strip_suffix('\n').unwrap_or(body) } else { body.trim_end_matches(['\n', '\r']) };
                    start + cut.len().max(head)
                };
                Node { start, end, what: What::One(style, word.into_owned()) }
            }
            _ => continue,
        };
        values += 1;
        if values > most { return wrong(line, format!("This file has more than {most} values.")) }
        let Some(o) = open.last_mut() else { root = Some(node); continue };
        let entry = match o.name.take() {
            Some((name, start, named, after)) => Entry { name, start, named, after, node: at(node, after.unwrap_or(named)) },
            None if o.shape == Shape::Block => {
                let dash = over(text, o.entries.last().map_or(o.start, Entry::end));
                Entry { name: String::new(), start: dash, named: dash, after: Some(dash + 1), node: at(node, dash + 1) }
            }
            None => Entry { name: String::new(), start: node.start, named: node.start, after: None, node },
        };
        o.entries.push(entry);
    }
    Ok(root.unwrap_or(Node { start: text.len(), end: text.len(), what: What::One(Style::Nothing, String::new()) }))
}

/// Behind the closing quote of what begins here. The parser counts the comment after it as well.
fn closed(text: &str, start: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let (quote, mut at) = (*bytes.get(start)?, start + 1);
    loop {
        match *bytes.get(at)? {
            b'\\' if quote == b'"' => at += 1,
            // Two single quotes are one that belongs to the text.
            b if b == quote => if quote == b'\'' && bytes.get(at + 1) == Some(&quote) { at += 1 } else { return Some(at + 1) },
            _ => {}
        }
        at += 1;
    }
}

/// Where nothing is written, its place is right after the colon or the dash.
fn at(node: Node, after: usize) -> Node { if node.nothing() { Node { start: after, end: after, ..node } } else { node } }

const TAB: &str = "There is a tab before the first word. Use spaces.";

/// Says in plain words what the parser found.
fn explained(text: &str, e: &ScanError, open: &[Open]) -> Wrong {
    let (line, info) = (e.marker().line().min(text.lines().count().max(1)), e.info());
    let has = |s: &str| info.contains(s);
    let says = match open.last() {
        _ if has("tab") => {
            // The parser may stop at the end of the line before.
            let is = |l: &str| l[..l.len() - l.trim_start().len()].contains('\t');
            return Wrong { line: text.lines().skip(line - 1).position(is).map_or(line, |i| line + i), says: TAB.into() }
        }
        _ if has("quote") && has("escape") => "After a \\ in double quotes comes one of n, t, \", \\ or u with four digits. In single quotes a \\ is just a \\.".into(),
        _ if has("trailing content") => "There is something after the closing quote. Put quotes around all of it.".into(),
        _ if has("quote") => "A quote that begins here is never closed.".into(),
        _ if has("recursion") => return Wrong { line, says: format!("This is more than {MAX_DEPTH} levels deep.") },
        _ if has("anchor") || has("alias") => "A word that begins with & or * is a mark, and marks are not used here. Put quotes around it.".into(),
        _ if has("unexpected character") => format!("A word cannot begin with {}. Put quotes around it.", info.chars().rev().nth(1).unwrap_or('@')),
        Some(o) if o.shape != Shape::Block => {
            let end = if o.list { ']' } else { '}' };
            // At the end of the file, the line to look at is the first one.
            let line = if text.lines().skip(line - 1).all(|l| l.trim().is_empty()) { o.line } else { line };
            return Wrong { line, says: if o.line == line { format!("A {end} or a comma is missing.") } else { format!("A comma is missing before this, or the {end} of what begins in line {}.", o.line) } }
        }
        _ if has("simple key") => {
            // Told where the next name begins.
            let line = text.lines().enumerate().take(e.marker().line() - 1).filter(|(_, l)| !l.trim().is_empty() && !l.trim_start().starts_with('#')).last().map_or(line, |(i, _)| i + 1);
            return Wrong { line, says: "This is no name with a colon and a value.".into() }
        }
        _ if has("mapping values") => "There is a second colon in this line, or it stands further in than the line before. A value with a colon and a space needs quotes: \"a: b\".".into(),
        _ if has("sequence entries") => "A list begins on a line of its own, below its name.".into(),
        _ if has("bracket") => "There is a closing bracket without an opening one. Put quotes around it if it is text.".into(),
        _ if has("expected key") || has("collection") || has("document start") || has("indent") => "This line does not fit the lines before it. Give everything that belongs together the same spaces in front.".into(),
        _ => format!("This cannot be read: {info}."),
    };
    Wrong { line, says }
}

pub(crate) fn value(node: &Node, words: bool) -> Value {
    fn inner(node: &Node, words: bool) -> Value {
        match &node.what {
            What::One(Style::Nothing, _) => Value::Null,
            What::One(Style::Plain, w) if !words => plain(w),
            What::One(_, w) => Value::String(w.clone()),
            What::Many { list: true, entries, .. } => entries.iter().map(|e| inner(&e.node, words)).collect(),
            What::Many { entries, .. } => Value::Object(entries.iter().map(|e| (e.name.clone(), inner(&e.node, words))).collect()),
        }
    }
    if node.nothing() { Value::Object(Map::new()) } else { inner(node, words) }
}

/// The same, but `words` says by the way to a value whether it is text as it is written, without quotes too.
pub(crate) fn value_where(node: &Node, words: &dyn Fn(&[&str]) -> bool) -> Value {
    fn inner<'a>(node: &'a Node, way: &mut Vec<&'a str>, words: &dyn Fn(&[&str]) -> bool) -> Value {
        match &node.what {
            What::Many { list: false, entries, .. } => Value::Object(entries.iter().map(|e| {
                way.push(&e.name);
                let v = inner(&e.node, way, words);
                way.pop();
                (e.name.clone(), v)
            }).collect()),
            What::Many { entries, .. } => entries.iter().map(|e| inner(&e.node, way, words)).collect(),
            What::One(Style::Plain, w) if !words(way) => plain(w),
            What::One(Style::Nothing, _) => Value::Null,
            What::One(_, w) => Value::String(w.clone()),
        }
    }
    if node.nothing() { Value::Object(Map::new()) } else { inner(node, &mut vec![], words) }
}

/// A name with its value, for whoever looks for slips.
pub(crate) struct Met<'a> {
    /// The name of the section it is in. Empty on the outside and in a list.
    pub around: &'a str,
    pub name: &'a str,
    /// The value as it is written, if it is a word without quotes. Empty when nothing is written.
    pub word: Option<&'a str>,
    /// What stands on the line after the colon.
    pub rest: &'a str }

/// What was read from a text as JSON, as `as_json` gives it. `slip` may say of any name what is wrong with it.
pub(crate) fn json(text: &str, tree: &Node, slip: &dyn Fn(&Met) -> Option<String>) -> Result<String, Wrong> {
    let mut j = Json { text, slip, out: String::with_capacity(text.len() + text.len() / 4), at: 0, line: 1 };
    if tree.nothing() { return Ok("{}".into()) }
    j.put(tree, "")?;
    Ok(j.out)
}

struct Json<'a> { text: &'a str, slip: &'a dyn Fn(&Met) -> Option<String>, out: String,
    /// How far the text was followed, and the line of it.
    at: usize, line: usize }

impl Json<'_> {
    /// Goes on to the line of a place.
    fn follow(&mut self, to: usize) {
        if to <= self.at { return }
        let lines = self.text.as_bytes()[self.at..to].iter().filter(|b| **b == b'\n').count();
        self.out.extend(std::iter::repeat_n('\n', lines));
        (self.at, self.line) = (to, self.line + lines);
    }

    fn word(&mut self, word: &str) { self.out += &serde_json::to_string(word).unwrap_or_default(); }

    fn put(&mut self, node: &Node, around: &str) -> Result<(), Wrong> {
        self.follow(node.start);
        match &node.what {
            What::One(Style::Nothing, _) => self.out += "null",
            What::One(Style::Plain, w) => match plain(w) {
                Value::String(w) => self.word(&w),
                // As it is written, so that no digit changes.
                Value::Number(_) => self.out += w,
                v => self.out += &v.to_string(),
            },
            What::One(_, w) => self.word(w),
            What::Many { list, entries, .. } => {
                self.out.push(if *list { '[' } else { '{' });
                for (i, e) in entries.iter().enumerate() {
                    if i > 0 { self.out.push(','); }
                    if !list {
                        self.follow(e.start);
                        self.word(&e.name);
                        self.out.push(':');
                        let after = e.after.unwrap_or(e.named);
                        let word = match &e.node.what { What::One(Style::Nothing, _) => Some(""), What::One(Style::Plain, w) => Some(w.as_str()), _ => None };
                        if let Some(says) = (self.slip)(&Met { around, name: &e.name, word, rest: &self.text[after..line_stop(self.text, after)] }) { return wrong(self.line, says) }
                    }
                    self.put(&e.node, &e.name)?;
                }
                self.out.push(if *list { ']' } else { '}' });
            }
        }
        Ok(())
    }
}

// ---- Comments ----

/// What a comment belongs to, as the names that lead there. "3" is also the fourth of a list.
#[derive(Debug, PartialEq)]
pub(crate) enum Beside {
    /// Before the first name, on lines of its own.
    Top,
    /// Behind everything.
    End,
    /// On a line of its own, before this.
    Before(Vec<String>),
    /// At the end of the line on which this begins.
    After(Vec<String>),
}

/// Every comment of a text from its # on, in the order of the file.
pub(crate) fn comments(text: &str, tree: &Node) -> Vec<(Beside, String)> {
    let (mut out, mut from) = (vec![], 0);
    let mut words = vec![];
    spans(text, tree, &mut words);
    // Between the words are only brackets, dashes, colons and comments.
    for (start, end) in words.into_iter().chain([(text.len(), text.len())]) {
        while let Some(at) = text.get(from..start).and_then(|gap| gap.find('#')).map(|i| from + i) {
            let (line, stop) = (line_start(text, at), line_stop(text, at));
            let own = text[line..at].trim().is_empty();
            let first = tree.entries().first().is_none_or(|e| at < e.start);
            let place = match own {
                true if first => Beside::Top,
                true => before(tree, at).map_or(Beside::End, Beside::Before),
                false => match on_line(tree, line, at) { Some(p) => Beside::After(p), None if first => Beside::Top, None => Beside::End },
            };
            out.push((place, text[at..stop].trim_end().to_owned()));
            from = stop;
        }
        from = from.max(end);
    }
    out
}

/// The bytes of all names and single values, in order.
fn spans(text: &str, node: &Node, out: &mut Vec<(usize, usize)>) {
    if let What::One(style, _) = &node.what {
        let head = &text[node.start..line_stop(text, node.start).max(node.start)];
        match head.find('#') {
            // Beside the | of a text with rows stands a comment, and not in the text.
            Some(i) if *style == Style::Rows => out.extend([(node.start, node.start + i), (node.start + head.len(), node.end)]),
            _ => out.push((node.start, node.end)),
        }
    }
    for e in node.entries() {
        if e.named > e.start { out.push((e.start, e.named)); }
        spans(text, &e.node, out);
    }
}

/// The outermost thing that begins after a place, or else what the place is in.
fn before(node: &Node, at: usize) -> Option<Vec<String>> {
    let i = node.entries().partition_point(|e| e.end() <= at);
    let e = node.entries().get(i)?;
    let inner = if e.start >= at { None } else { before(&e.node, at) };
    Some(std::iter::once(called(node, i)).chain(inner.into_iter().flatten()).collect())
}

/// What begins first on a line, or else what the line is in.
fn on_line(node: &Node, line: usize, at: usize) -> Option<Vec<String>> {
    let i = node.entries().partition_point(|e| e.end() <= line);
    let e = node.entries().get(i).filter(|e| e.start < at)?;
    // Beside a dash stands the first name of what it holds.
    let inner = if e.start < line || e.node.is(Shape::Block) { on_line(&e.node, line, at) } else { None };
    Some(std::iter::once(called(node, i)).chain(inner.into_iter().flatten()).collect())
}

fn called(node: &Node, i: usize) -> String { if node.list() { i.to_string() } else { node.entries()[i].name.clone() } }

/// What a word without quotes is.
pub(crate) fn plain(word: &str) -> Value {
    match word { "true" => return true.into(), "false" => return false.into(), "null" | "~" => return Value::Null, _ => {} }
    number(word).map_or_else(|| word.into(), Value::Number)
}

/// Only what is written as a number everywhere: not 010, 1e3 or 0x1F.
fn number(word: &str) -> Option<Number> {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let (whole, part) = match word.split_once('.') { Some((a, b)) => (a, Some(b)), None => (word, None) };
    let whole = whole.strip_prefix('-').unwrap_or(whole);
    if !digits(whole) || (whole.len() > 1 && whole.starts_with('0')) || part.is_some_and(|p| !digits(p)) { return None }
    let exact = || if part.is_some() || word == "-0" { None } else { word.parse::<u64>().map(Number::from).or_else(|_| word.parse::<i64>().map(Number::from)).ok() };
    exact().or_else(|| Number::from_f64(word.parse().ok()?))
}

// ---- Writing ----

/// Whether a word needs quotes. `strict`: between brackets, where a comma or a bracket would end it.
fn quoted(word: &str, strict: bool) -> bool {
    let first = |c: char| c.is_ascii_digit() || "+-.!&*?|>@%'\"#=:~`[]{},".contains(c);
    let small = word.to_ascii_lowercase();
    word.is_empty() || word.starts_with(first) || word.starts_with(char::is_whitespace) || word.ends_with(char::is_whitespace) || word.ends_with(':')
        || word.contains(": ") || word.contains(" #") || word.contains(special) || (strict && word.contains(['[', ']', '{', '}', ',']))
        || word.starts_with("<<") || matches!(small.as_str(), "true" | "false" | "null" | "none" | "yes" | "no" | "on" | "off" | "y" | "n" | "nan" | ".inf")
}

/// Characters that are not seen, or that some programs take for the end of a line.
fn special(c: char) -> bool { c.is_control() || matches!(c, '\u{2028}' | '\u{2029}' | '\u{feff}' | '\u{fffe}' | '\u{ffff}') }

fn in_quotes(word: &str) -> String {
    let mut out = String::new();
    for c in serde_json::to_string(word).unwrap_or_default().chars() { if special(c) { out += &format!("\\u{:04x}", c as u32); } else { out.push(c); } }
    out
}

pub(crate) fn word(word: &str, strict: bool) -> String { if quoted(word, strict) { in_quotes(word) } else { word.into() } }

pub(crate) fn name(name: &str, strict: bool) -> String {
    // Bars of a song: 1-2, or 1,3.
    let bars = name.starts_with(|c: char| c.is_ascii_digit()) && name.contains(['-', ',']) && name.bytes().all(|b| b.is_ascii_digit() || b == b'-' || b == b',');
    if bars && !strict { name.into() } else { word(name, strict) }
}

/// A number without an exponent, which would be a word.
fn digits(n: &Number) -> String {
    if !n.is_f64() { return n.to_string() }
    let s = n.as_f64().unwrap_or(0.0).to_string();
    if s.contains('.') { s } else { s + ".0" }
}

/// Text of several lines that can be written as rows after a |.
fn rows(s: &str) -> bool {
    let body = s.strip_suffix('\n').unwrap_or(s);
    (body.contains('\n') || s.ends_with('\n')) && !body.starts_with(char::is_whitespace) && !body.is_empty() && !body.rsplit('\n').next().unwrap_or("").trim().is_empty() && !s.contains(|c| c != '\n' && special(c))
}

/// A value on one line, between brackets if it has several parts.
fn flow(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => digits(n),
        Value::String(s) => word(s, true),
        Value::Array(a) => format!("[{}]", a.iter().map(flow).collect::<Vec<_>>().join(", ")),
        Value::Object(o) if o.is_empty() => "{}".into(),
        Value::Object(o) => format!("{{ {} }}", o.iter().map(|(k, v)| format!("{}: {}", name(k, true), flow(v))).collect::<Vec<_>>().join(", ")),
    }
}

/// How a value is written on the line of its name, when it can stand there.
fn one_line(v: &Value) -> Option<String> {
    match v {
        Value::String(s) if rows(s) => None,
        Value::String(s) => Some(word(s, false)),
        Value::Array(a) => a.iter().all(|v| match v { Value::String(s) => !rows(s), Value::Array(a) => a.is_empty(), Value::Object(o) => o.is_empty(), _ => true }).then(|| flow(v)),
        Value::Object(o) => o.is_empty().then(|| "{}".into()),
        v => Some(flow(v)),
    }
}

/// How a file is written.
#[derive(Clone, Copy)]
struct Form { nl: &'static str, step: usize }

impl Form {
    /// A section or a list with a line for each, `at` spaces in, without a line break at the end.
    fn lines(self, v: &Value, at: usize) -> String {
        let pad = " ".repeat(at);
        match v {
            Value::Object(o) => o.iter().map(|(k, v)| format!("{pad}{}:{}", name(k, false), self.after(v, at, at + self.step, ""))).collect::<Vec<_>>().join(self.nl),
            Value::Array(a) => a.iter().map(|v| format!("{pad}-{}", self.item(v, at, ""))).collect::<Vec<_>>().join(self.nl),
            _ => String::new(),
        }
    }

    /// What comes after a dash that is `at` spaces in.
    fn item(self, v: &Value, at: usize, note: &str) -> String {
        match v {
            // The first name stands beside the dash.
            Value::Object(o) if !o.is_empty() && note.is_empty() => format!(" {}", self.lines(v, at + 2).trim_start()),
            v => self.after(v, at, at + 2, note),
        }
    }

    /// What comes after a colon. What needs lines of its own is `into` spaces in. `note` is the comment of this line.
    fn after(self, v: &Value, at: usize, into: usize, note: &str) -> String {
        let note = if note.is_empty() { String::new() } else { format!(" {note}") };
        match (one_line(v), v) {
            (Some(s), _) => format!(" {s}{note}"),
            (None, Value::String(s)) => {
                let (mark, body) = match s.strip_suffix('\n') { Some(b) => ("|", b), None => ("|-", s.as_str()) };
                let pad = " ".repeat(into.max(at + 1));
                body.split('\n').fold(format!(" {mark}{note}"), |out, l| out + self.nl + if l.is_empty() { "" } else { &pad } + l)
            }
            _ => format!("{note}{}{}", self.nl, self.lines(v, into)),
        }
    }
}

/// Bytes to be replaced. `tight`: what is right beside them counts too, such as a comma.
struct Edit { at: Range<usize>, new: String, tight: bool }

/// What one change does. `path` leads to all that is touched.
struct Plan { path: Vec<String>, edits: Vec<Edit>, takes: bool,
    /// One more in what has some already. Several of them stand in the order they came.
    adds: bool,
    /// How many there are around it.
    of: usize }

/// Changes that are written together.
#[derive(Default)]
struct Round { plans: Vec<Plan> }

impl Round {
    /// Whether a change can be made without reading the text again.
    fn takes(&self, new: &Plan) -> bool {
        let around = |p: &Plan| p.path.len().saturating_sub(1);
        let gone = self.plans.iter().filter(|p| p.takes && p.path[..around(p)] == new.path[..around(new)]).count();
        // The last one takes its section with it.
        if new.takes && gone + 1 >= new.of && !self.plans.is_empty() { return false }
        self.plans.iter().all(|old| {
            let siblings = old.path[..around(old)] == new.path[..around(new)];
            !old.path.starts_with(&new.path) && !new.path.starts_with(&old.path) && old.edits.iter().all(|a| new.edits.iter().all(|b| {
                let (x, y) = (&a.at, &b.at);
                let apart = x.end <= y.start || y.end <= x.start;
                let beside = x.end == y.start || y.end == x.start;
                let (into_x, into_y) = (x.is_empty(), y.is_empty());
                if into_x && into_y { x.start != y.start || (siblings && old.adds && new.adds) } else { apart && !(beside && (a.tight || b.tight)) }
            }))
        })
    }

    fn write(self, text: &str) -> String {
        let mut edits: Vec<Edit> = self.plans.into_iter().flat_map(|p| p.edits).collect();
        // Those for the same place stay in their order.
        edits.sort_by_key(|e| (e.at.start, e.at.end));
        let (mut out, mut done) = (String::with_capacity(text.len() + 64), 0);
        for e in edits {
            out += &text[done..e.at.start];
            out += &e.new;
            done = e.at.end;
        }
        out + &text[done..]
    }
}

/// What a change means, on the value alone.
fn apply(v: &mut Value, path: &[String], new: Option<&Value>) {
    let Some((first, rest)) = path.split_first() else { return };
    let Some(new) = new else { take(v, first, rest); return };
    if v.is_null() { *v = Value::Object(Map::new()); }
    let inner = match v {
        Value::Object(o) => o.entry(first.as_str()).or_insert(Value::Null),
        Value::Array(a) => { let Some(i) = place(first) else { return }; if i == a.len() { a.push(Value::Null); } let Some(v) = a.get_mut(i) else { return }; v }
        _ => return,
    };
    if rest.is_empty() { *inner = new.clone(); } else { apply(inner, rest, Some(new)); }
}

/// Takes one out. True when a section is left with nothing in it, so that its name goes too.
fn take(v: &mut Value, first: &str, rest: &[String]) -> bool {
    let next = rest.split_first();
    match v {
        Value::Object(o) => {
            let gone = match (next, o.get_mut(first)) { (_, None) => false, (None, _) => true, (Some((f, r)), Some(v)) => take(v, f, r) };
            if gone { o.shift_remove(first); }
            gone && o.is_empty()
        }
        Value::Array(a) => {
            let Some(i) = place(first).filter(|i| *i < a.len()) else { return false };
            match next { None => { a.remove(i); } Some((f, r)) => { take(&mut a[i], f, r); } }
            false
        }
        _ => false,
    }
}

struct Writer<'a> { text: &'a str, root: &'a Node, form: Form }

impl<'a> Writer<'a> {
    fn new(text: &'a str, root: &'a Node) -> Self { Writer { text, root, form: Form { nl: line_end(text), step: STEP } } }

    /// How far in something stands.
    fn column(&self, at: usize) -> usize { self.text[line_start(self.text, at)..at].chars().count() }

    /// How much further in a section stands than its name, as this file does it.
    fn step(&self) -> usize {
        fn find(w: &Writer, node: &Node) -> Option<usize> {
            node.entries().iter().find_map(|e| {
                let further = || w.column(e.node.start).checked_sub(w.column(e.start)).filter(|n| (1..=8).contains(n));
                if !node.list() && e.node.is(Shape::Block) && !e.node.list() && let Some(n) = further() { return Some(n) }
                find(w, &e.node)
            })
        }
        find(self, self.root).unwrap_or(STEP)
    }

    fn wrong<T>(&self, at: usize, says: impl Into<String>) -> Result<T, Wrong> { wrong(line_at(self.text, at), says) }

    /// What to write for a change. None when there is nothing to do.
    fn plan(mut self, path: &[String], new: Option<&Value>) -> Result<Option<Plan>, Wrong> {
        if path.is_empty() { return wrong(1, "Say which value is to be changed.") }
        let (mut node, mut trail): (_, Vec<(&Node, usize)>) = (self.root, vec![]);
        for (d, name) in path.iter().enumerate() {
            if let Some(i) = node.find(name) { trail.push((node, i)); node = &node.entries()[i].node; continue }
            let Some(new) = new else { return Ok(None) };
            self.form.step = self.step();
            // What is new begins here, and holds the rest.
            let new = path[d + 1..].iter().rev().fold(new.clone(), |v, name| Value::Object(Map::from_iter([(name.clone(), v)])));
            let edit = match &node.what {
                What::One(Style::Nothing, _) => self.fill(trail.last().map(|(n, i)| (*n, &n.entries()[*i])), Value::Object(Map::from_iter([(name.clone(), new)])))?,
                What::One(Style::Plain, w) if plain(w).is_null() && let Some((n, i)) = trail.last() => self.replace(n, &n.entries()[*i], &Value::Object(Map::from_iter([(name.clone(), new)])))?,
                What::One(..) => return self.wrong(node.start, format!("{} is a single value here, so {name} cannot stand in it. Take it out first.", shown(&path[..d]))),
                What::Many { list: true, entries, .. } if place(name) != Some(entries.len()) => return self.wrong(node.start, format!("{} is a list of {}, so {name} is no place in it.", shown(&path[..d]), entries.len())),
                What::Many { entries, .. } => self.add(node, entries, name, &new)?,
            };
            // Another change may be about the same new section, or the same empty place.
            let path = path[..if node.entries().is_empty() { d } else { d + 1 }].to_vec();
            return Ok(Some(Plan { path, edits: vec![edit], takes: false, adds: !node.entries().is_empty(), of: 0 }))
        }
        let Some(&(around, i)) = trail.last() else { return Ok(None) };
        let Some(new) = new else { return self.take(&trail, path).map(Some) };
        self.form.step = self.step();
        Ok(Some(Plan { path: path.to_vec(), edits: vec![self.replace(around, &around.entries()[i], new)?], takes: false, adds: false, of: 0 }))
    }

    /// One more in a section or a list.
    fn add(&self, node: &Node, entries: &[Entry], called: &str, new: &Value) -> Result<Edit, Wrong> {
        let list = node.list();
        if node.is(Shape::Pair) { return self.wrong(node.start, "This has no brackets of its own, so nothing can be added. Put { } around it.") }
        if node.is(Shape::Flow) {
            let new = if list { flow(new) } else { format!("{}: {}", name(called, true), flow(new)) };
            if let Some(last) = entries.last() { return Ok(Edit { at: last.end()..last.end(), new: format!(", {new}"), tight: true }) }
            let inside = node.start + 1..node.end - 1;
            let new = if list { new } else { format!(" {new} ") };
            return Ok(if self.text[inside.clone()].trim_matches(' ').is_empty() { Edit { at: inside, new, tight: true } } else { Edit { at: inside.start..inside.start, new: format!("{new} "), tight: true } })
        }
        let (Some(first), Some(last)) = (entries.first(), entries.last()) else { return self.wrong(node.start, "Nothing can be added here.") };
        let new = if list { Value::Array(vec![new.clone()]) } else { Value::Object(Map::from_iter([(called.to_owned(), new.clone())])) };
        Ok(self.below(if std::ptr::eq(node, self.root) { self.text.len() } else { last.end() }, &new, self.column(first.start)))
    }

    /// New lines after the line of a place.
    fn below(&self, after: usize, new: &Value, column: usize) -> Edit {
        let at = next_line(self.text, after);
        Edit { at: at..at, new: self.form.lines(new, column) + self.form.nl, tight: false }
    }

    /// A section where nothing stands yet: after a name, or in an empty file.
    fn fill(&self, place: Option<(&Node, &Entry)>, new: Value) -> Result<Edit, Wrong> {
        match place {
            None => Ok(self.below(self.text.len(), &new, 0)),
            Some((around, e)) if around.is(Shape::Block) && let Some(after) = e.after => Ok(self.below(after, &new, self.column(e.start) + if around.list() { 2 } else { self.form.step })),
            Some((around, e)) => self.replace(around, e, &new),
        }
    }

    /// Another value in the place of one.
    fn replace(&self, around: &Node, e: &Entry, new: &Value) -> Result<Edit, Wrong> {
        let (text, old) = (self.text, &e.node);
        if !around.is(Shape::Block) {
            let new = flow(new);
            return Ok(match (old.nothing(), e.after) {
                (true, None) if !around.list() => Edit { at: e.named..e.named, new: format!(": {new}"), tight: true },
                (true, Some(after)) => Edit { at: after..after, new: format!(" {new}"), tight: true },
                _ => Edit { at: old.start..old.end, new, tight: true },
            })
        }
        let Some(after) = e.after else { return self.wrong(e.start, "This is no name with a colon and a value.") };
        // What was between brackets stays between brackets.
        let short = if old.is(Shape::Flow) { Some(flow(new)) } else { one_line(new) };
        let rows = matches!(old.what, What::One(Style::Rows, _));
        if let Some(new) = &short && !rows && !text[after..old.end].contains('\n') {
            return Ok(if old.nothing() { Edit { at: after..after, new: format!(" {new}"), tight: false } } else { Edit { at: old.start..old.end, new: new.clone(), tight: false } })
        }
        // From after the colon to the end of its last line. The comment beside the name stays, and one beside a value
        // of several lines, but not one inside a section that goes.
        let comment = |from: usize| Some(text[from..line_stop(text, from)].trim()).filter(|c| c.starts_with('#'));
        let mut notes: Vec<&str> = comment(after).into_iter().collect();
        if rows { let head = &text[old.start..line_stop(text, old.start)]; notes.extend(head.find('#').map(|i| head[i..].trim())); }
        else if !old.nothing() && !old.is(Shape::Block) { notes.extend(comment(old.end)); }
        let (note, column) = (notes.join(" "), self.column(e.start));
        let new = match short {
            Some(s) => format!(" {s}{}{note}", if note.is_empty() { "" } else { " " }),
            None if around.list() => self.form.item(new, column, &note),
            None => self.form.after(new, column, column + self.form.step, &note),
        };
        Ok(Edit { at: after..line_stop(text, old.end), new, tight: false })
    }

    /// Takes the last of the trail out, and the sections that would be left with nothing in them.
    fn take(&self, trail: &[(&Node, usize)], path: &[String]) -> Result<Plan, Wrong> {
        let (mut edits, mut k): (Vec<Edit>, _) = (vec![], trail.len() - 1);
        loop {
            let (around, i) = trail[k];
            let (entries, e) = (around.entries(), &around.entries()[i]);
            // Without the lines of what was in it, when those are taken one by one.
            let own = self.first(e.start) && !edits.is_empty();
            let edit = match e.after { Some(after) if own => Edit { at: line_start(self.text, e.start)..next_line(self.text, after), new: String::new(), tight: false }, _ => { edits.clear(); self.out(around, i) } };
            let plan = |edits, depth: usize, takes| Ok(Plan { path: path[..depth].to_vec(), edits, takes, adds: false, of: entries.len() });
            if entries.len() > 1 {
                edits.push(edit);
                // The places of all the others in a list change.
                return plan(edits, if around.list() { k } else { k + 1 }, !around.list())
            }
            let brackets = if around.list() { Value::Array(vec![]) } else { Value::Object(Map::new()) };
            if k == 0 {
                if around.is(Shape::Block) && !around.list() { edits.push(edit); return plan(edits, 0, false) }
                let end = if around.is(Shape::Block) { line_stop(self.text, around.end) } else { around.end };
                return plan(vec![Edit { at: around.start..end, new: flow(&brackets), tight: true }], 0, false)
            }
            let (outer, o) = trail[k - 1];
            if around.list() || outer.list() { return plan(vec![self.replace(outer, &outer.entries()[o], &brackets)?], k, false) }
            if around.is(Shape::Block) { edits.push(edit); } else { edits.clear(); }
            k -= 1;
        }
    }

    /// Whether nothing stands before it on its line.
    fn first(&self, at: usize) -> bool { self.text[line_start(self.text, at)..at].trim().is_empty() }

    /// Takes one of several out.
    fn out(&self, around: &Node, i: usize) -> Edit {
        let (text, entries) = (self.text, around.entries());
        let (start, end) = (entries[i].start, entries[i].end());
        let next = entries.get(i + 1).map(|n| n.start);
        let gone = |at: Range<usize>, tight| Edit { at, new: String::new(), tight };
        if around.is(Shape::Block) {
            if self.first(start) { return gone(line_start(text, start)..next_line(text, end), false) }
            // It stands beside a dash, so the next one takes its place.
            return gone(start..next.filter(|n| text[end..*n].trim().is_empty()).unwrap_or(line_stop(text, end)), false)
        }
        let comma = over(text, end) + 1;
        match (next, i.checked_sub(1).map(|i| entries[i].end())) {
            (Some(next), _) if text[end..next].contains('#') => gone(start..comma, true),
            (Some(next), _) => gone(start..next, true),
            (None, Some(before)) if !text[before..start].contains('#') => gone(before..end, true),
            _ => gone(start..end, true),
        }
    }
}

/// A path as it is said to people.
fn shown(path: &[String]) -> String { if path.is_empty() { "This file".into() } else { path.join(".") } }
