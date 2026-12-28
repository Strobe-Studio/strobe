//! What a symbol is called when its .swf does not say: proven by the words it shares with one of the .fla, or written
//! into a list by the maker. Also the list itself, and a picture of the clips that wait for a name.
use super::clips::{Book, Sort};
use super::older::{On, Stream};
use super::words;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use strobe_core::Project;
use strobe_player::{Kind, Layer, Play, Scene, Shape};
use swf::avm1::{read::Reader, types::{Action, Value}};
use swf::avm2::{read::Reader as Newer, types::{AbcFile, Index, Method, Multiname, Op, TraitKind}};

pub const LIST: &str = "references/flash/names.csv";
const PICTURES: &str = "references/flash/pictures/names";
/// How many words a clip and a symbol have to share.
const ENOUGH: usize = 5;
/// How many names are told that a clip may have.
const TOLD: usize = 6;

// --- The words of compiled scripts ---------------------------------------------------

/// What can be known of a script without understanding it.
#[derive(Clone, Debug, Default)]
pub struct Said {
    /// Every name and every text in it.
    pub words: BTreeSet<String>,
    /// It sends its own timeline to a frame that is worked out.
    pub goes: bool,
    /// It lets its own timeline play, or stops it.
    pub plays: bool, pub stops: bool }

/// Reads the actions of ActionScript 1 and 2.
pub fn said(data: &[u8]) -> Said {
    let mut s = Said::default();
    read(data, &mut vec![], 0, &mut s);
    s
}

fn read(data: &[u8], pool: &mut Vec<String>, deep: usize, s: &mut Said) {
    if deep > 32 { return }
    let mut r = Reader::new(data);
    while !r.get_ref().is_empty() {
        match r.read_action() {
            Err(_) | Ok(Action::End) => break,
            Ok(Action::ConstantPool(p)) => *pool = p.map(|s| s.map(words).unwrap_or_default()).collect(),
            Ok(Action::Push(values)) => s.words.extend(values.filter_map(|v| match v { Ok(Value::Str(t)) => Some(words(t)), Ok(Value::ConstantPool(i)) => pool.get(i as usize).cloned(), _ => None })),
            Ok(Action::GotoLabel(l)) => { s.words.insert(words(l.label)); }
            Ok(Action::SetTarget(t)) => { s.words.insert(words(t.target)); }
            Ok(Action::GetUrl(u)) => s.words.extend([words(u.url), words(u.target)]),
            Ok(Action::DefineFunction(f)) => { s.words.insert(words(f.name)); read(f.actions, &mut pool.clone(), deep + 1, s); }
            Ok(Action::DefineFunction2(f)) => { s.words.insert(words(f.name)); read(f.actions, &mut pool.clone(), deep + 1, s); }
            Ok(Action::With(w)) => read(w.actions, pool, deep + 1, s),
            Ok(Action::Try(t)) => for body in [Some(t.try_body), t.catch_body.map(|c| c.1), t.finally_body].into_iter().flatten() { read(body, pool, deep + 1, s); },
            Ok(Action::GotoFrame2(g)) => if g.set_playing { s.plays = true } else { s.goes = true },
            Ok(Action::Play) => s.plays = true,
            Ok(Action::Stop) => s.stops |= deep == 0,
            _ => {}
        }
    }
    s.words.remove("");
}

/// Reads the classes of ActionScript 3: the scripts of the frames of each class that is a timeline, by its name. The
/// words of every method go to `all`.
pub fn newer(data: &[u8], all: &mut Vec<Said>) -> HashMap<String, Vec<(u32, Said)>> {
    let Ok(abc) = Newer::new(data).read() else { return HashMap::new() };
    let pool = &abc.constant_pool;
    let text = |i: u32| (i > 0).then(|| pool.strings.get(i as usize - 1)).flatten().map(|s| String::from_utf8_lossy(s).into_owned());
    let name = |i: Index<Multiname>| match (i.0 > 0).then(|| pool.multinames.get(i.0 as usize - 1)).flatten()? {
        Multiname::QName { name, .. } | Multiname::QNameA { name, .. } | Multiname::RTQName { name } | Multiname::RTQNameA { name } | Multiname::Multiname { name, .. } | Multiname::MultinameA { name, .. } => text(name.0),
        _ => None,
    };
    let full = |i: Index<Multiname>| {
        use swf::avm2::types::Namespace as N;
        let own = name(i)?;
        let Some(Multiname::QName { namespace, .. }) = pool.multinames.get(i.0 as usize - 1) else { return Some(own) };
        let folder = (namespace.0 > 0).then(|| pool.namespaces.get(namespace.0 as usize - 1)).flatten().and_then(|n| match n { N::Namespace(s) | N::Package(s) | N::PackageInternal(s) | N::Protected(s) | N::Explicit(s) | N::StaticProtected(s) | N::Private(s) => text(s.0) });
        Some(folder.filter(|f| !f.is_empty()).map_or(own.clone(), |f| format!("{f}.{own}")))
    };
    let mut said: HashMap<u32, Said> = HashMap::new();
    for b in &abc.method_bodies {
        let mut s = Said::default();
        for op in ops(&b.code) {
            match op {
                Op::PushString { value } => s.words.extend(text(value.0)),
                Op::GetLex { index } | Op::GetProperty { index } | Op::SetProperty { index } | Op::InitProperty { index } | Op::FindProperty { index } | Op::FindPropStrict { index } | Op::CallProperty { index, .. } | Op::CallPropVoid { index, .. } | Op::CallPropLex { index, .. } | Op::ConstructProp { index, .. } => s.words.extend(name(index)),
                _ => {}
            }
        }
        s.words.remove("");
        s.stops = s.words.contains("stop");
        s.plays = ["play", "gotoAndPlay"].iter().any(|w| s.words.contains(*w));
        all.push(s.clone());
        said.insert(b.method.0, s);
    }
    let body = |m: Index<Method>, abc: &AbcFile| abc.method_bodies.iter().find(|b| b.method == m).map(|b| ops(&b.code));
    let mut out = HashMap::new();
    for class in &abc.instances {
        // The constructor gives each frame its method: addFrameScript(0, this.frame1, 4, this.frame5).
        let (mut at, mut frames) = (0, vec![]);
        let code = body(class.init_method, &abc).unwrap_or_default();
        if !code.iter().any(|o| matches!(o, Op::CallProperty { index, .. } | Op::CallPropVoid { index, .. } if name(*index).as_deref() == Some("addFrameScript"))) { continue }
        for op in &code {
            match op {
                Op::PushByte { value } => at = *value as u32,
                Op::PushShort { value } => at = (*value).max(0) as u32,
                Op::PushInt { value } => at = (value.0 > 0).then(|| pool.ints.get(value.0 as usize - 1)).flatten().map_or(0, |n| (*n).max(0) as u32),
                Op::GetProperty { index } | Op::GetLex { index } => {
                    let method = class.traits.iter().find_map(|t| match t.kind { TraitKind::Method { method, .. } if name(t.name) == name(*index) => Some(method), _ => None });
                    if let Some(s) = method.and_then(|m| said.get(&m.0)) { frames.push((at.saturating_add(1), s.clone())); }
                }
                _ => {}
            }
        }
        if let Some(n) = full(class.name) { out.insert(n, frames); }
    }
    out
}

fn ops(code: &[u8]) -> Vec<Op> { let mut r = Newer::new(code); std::iter::from_fn(|| r.read_op().ok()).collect() }

// --- The words of written scripts ----------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub enum Token { Name(String), Text(String), Number(f64), Sign(char) }

/// The names, texts, numbers and signs of a script, without its comments.
pub fn tokens(script: &str) -> Vec<Token> {
    let c: Vec<char> = script.chars().collect();
    let (mut out, mut i) = (vec![], 0);
    while i < c.len() {
        let next = c.get(i + 1).copied();
        match c[i] {
            '/' if next == Some('/') => while i < c.len() && !matches!(c[i], '\n' | '\r') { i += 1; },
            '/' if next == Some('*') => { i += 2; while i < c.len() && !(c[i] == '*' && c.get(i + 1) == Some(&'/')) { i += 1; } i += 2; }
            q @ ('"' | '\'') => {
                let mut t = String::new();
                i += 1;
                while i < c.len() && c[i] != q {
                    if c[i] == '\\' && i + 1 < c.len() { i += 1; t.push(match c[i] { 'n' => '\n', 't' => '\t', 'r' => '\r', o => o }); } else { t.push(c[i]); }
                    i += 1;
                }
                i += 1;
                out.push(Token::Text(t));
            }
            a if a.is_alphabetic() || matches!(a, '_' | '$') => {
                let from = i;
                while i < c.len() && (c[i].is_alphanumeric() || matches!(c[i], '_' | '$')) { i += 1; }
                out.push(Token::Name(c[from..i].iter().collect()));
            }
            a if a.is_ascii_digit() => {
                let from = i;
                while i < c.len() && (c[i].is_ascii_alphanumeric() || c[i] == '.') { i += 1; }
                out.push(Token::Number(c[from..i].iter().collect::<String>().parse().unwrap_or(f64::NAN)));
            }
            a if a.is_whitespace() => i += 1,
            a => { out.push(Token::Sign(a)); i += 1; }
        }
    }
    out
}

/// Words of the language itself. Many of them are gone when a script is compiled, and the others say nothing.
const LANGUAGE: &str = "var function if else for while do return new this true false null undefined in instanceof typeof delete switch case break continue default with on onClipEvent void and or not eq ne lt gt le ge add \
    super arguments _root _parent _global _this class extends implements interface import package public private protected internal static dynamic override final const get set try catch finally throw each is as NaN Infinity newline \
    stop play gotoAndStop gotoAndPlay nextFrame prevFrame nextScene prevScene stopAllSounds trace getTimer random int Number String Boolean Object Array Function Void MovieClip Button TextField Sound Color Date XML eval chr ord length substring \
    mbchr mbord mblength mbsubstring loadMovie loadMovieNum unloadMovie unloadMovieNum loadVariables loadVariablesNum duplicateMovieClip removeMovieClip startDrag stopDrag getURL fscommand tellTarget ifFrameLoaded call toggleHighQuality \
    print printNum targetPath setProperty getProperty updateAfterEvent isNaN isFinite parseInt parseFloat escape unescape \
    _x _y _xscale _yscale _alpha _rotation _visible _width _height _name _currentframe _totalframes _target _framesloaded _droptarget _url _quality _focusrect _soundbuftime _xmouse _ymouse \
    addFrameScript flash display events";

fn own(word: &str) -> bool { thread_local!(static ALL: std::collections::HashSet<&'static str> = LANGUAGE.split_whitespace().collect()); ALL.with(|a| a.contains(word)) }

/// The names and texts of a script, and which of its names are only for itself: local variables, parameters and types.
fn written(script: &str, handler: bool) -> (BTreeSet<String>, BTreeSet<String>) {
    let mut t = tokens(script);
    // What stands before the first brace of a handler is the event, which is compiled to a number.
    if handler { let from = t.iter().position(|t| *t == Token::Sign('{')).unwrap_or(t.len()); t.drain(..from); }
    let (mut all, mut local, mut params) = (BTreeSet::new(), BTreeSet::new(), 0);
    let name = |i: usize| match t.get(i) { Some(Token::Name(n)) => Some(n), _ => None };
    for i in 0..t.len() {
        match &t[i] {
            Token::Sign('(') if params > 0 || i > 0 && (name(i - 1).is_some_and(|n| n == "function") || i > 1 && name(i - 2).is_some_and(|n| n == "function")) => params += 1,
            Token::Sign(')') if params > 0 => params -= 1,
            // The type of a variable, a parameter or what a function gives.
            Token::Sign(':') if i > 0 && (t[i - 1] == Token::Sign(')') || name(i - 1).is_some_and(|n| local.contains(n))) => local.extend(name(i + 1).cloned()),
            Token::Name(n) => {
                if params > 0 || i > 0 && name(i - 1).is_some_and(|v| v == "var") { local.insert(n.clone()); }
                all.insert(n.clone());
            }
            Token::Text(n) => { all.insert(n.clone()); }
            _ => {}
        }
    }
    all.remove("");
    (all, local)
}

// --- Which symbol fits which sprite --------------------------------------------------

/// A sprite of the .swf, as far as words go.
struct Sprite { labels: BTreeSet<String>, names: BTreeSet<String>, words: BTreeSet<String>, scripts: usize, frames: usize }
/// A symbol of the .fla.
struct Symbol { number: u32, name: String, texts: BTreeSet<String>, words: BTreeSet<String>, local: BTreeSet<String>, scripts: usize }

fn sprite(book: &Book, id: u16) -> Sprite {
    let l = &book.lines[&id];
    let mut s = Sprite { labels: l.labels.iter().map(|l| l.name.clone()).collect(), names: book.on(id).filter_map(|t| t.name.clone()).filter(|n| !n.trim().is_empty()).collect(), words: BTreeSet::new(), scripts: l.tells.len(), frames: l.tells.iter().map(|t| t.0).collect::<BTreeSet<_>>().len() };
    // A script on a button is in the button, and in the .fla in the symbol that the button stands in.
    let buttons: BTreeSet<u16> = book.on(id).map(|t| t.what).filter(|w| book.sorts.get(w) == Some(&Sort::Button)).collect();
    let inside = buttons.iter().filter_map(|b| book.lines.get(b)).flat_map(|b| &b.handlers);
    for said in l.tells.iter().map(|t| &t.1).chain(&l.handlers).chain(inside) { s.words.extend(said.words.iter().filter(|w| !own(w)).cloned()); }
    s
}

fn symbol(s: &Stream) -> Symbol {
    let mut out = Symbol { number: s.number, name: super::scripts::tidy(s.listed.as_ref().map_or("", |l| &l.name)), texts: s.texts.iter().map(|t| t.text.clone()).collect(), words: BTreeSet::new(), local: BTreeSet::new(), scripts: 0 };
    for (i, on) in &s.scripts {
        let text = &s.texts[*i].text;
        // One that is only a comment is not in the .swf.
        out.scripts += (*on == On::Frame && !tokens(text).is_empty()) as usize;
        let (all, local) = written(text, *on == On::Thing);
        out.words.extend(all.into_iter().filter(|w| !own(w)));
        out.local.extend(local);
    }
    out
}

/// How many words a sprite and a symbol share, and how many of them are from a script or a label. None: they do not fit.
fn fits(a: &Sprite, b: &Symbol) -> Option<(usize, usize)> {
    if a.scripts != b.scripts && a.frames != b.scripts || !a.labels.iter().chain(&a.names).all(|n| b.texts.contains(n)) { return None }
    if !a.words.iter().all(|w| b.words.contains(w) || b.local.contains(w)) || !b.words.iter().all(|w| a.words.contains(w) || b.local.contains(w)) { return None }
    let sure: BTreeSet<&String> = a.words.iter().filter(|w| !b.local.contains(*w)).chain(&a.labels).collect();
    Some((sure.iter().copied().chain(&a.names).collect::<BTreeSet<_>>().len(), sure.len()))
}

/// What the words say about a sprite: the number of its symbol when that is proven, or the names it may have.
#[derive(Default)]
pub struct Told { pub symbol: Option<(u32, String)>, pub maybe: Vec<String>, pub why: String }

/// Compares every sprite with every symbol. Both are only those that are not known yet.
pub fn told(book: &Book, sprites: &[u16], symbols: &[&Stream]) -> BTreeMap<u16, Told> {
    let sprites: Vec<(u16, Sprite)> = sprites.iter().map(|id| (*id, sprite(book, *id))).collect();
    let symbols: Vec<Symbol> = symbols.iter().map(|s| symbol(s)).collect();
    // Without any word in common there is nothing to say, though both may be without scripts and names.
    let of: Vec<Vec<(usize, usize, usize)>> = sprites.iter().map(|(_, a)| symbols.iter().enumerate().filter_map(|(i, b)| fits(a, b).map(|(n, sure)| (i, n, sure))).collect()).collect();
    let mut users = vec![0; symbols.len()];
    for (i, ..) in of.iter().flatten() { users[*i] += 1; }
    sprites.iter().zip(of).map(|((id, a), fit)| {
        let many = super::scripts::many;
        let has = format!("{}, {}", many(a.names.len(), "name"), many(a.scripts, "script"));
        let named: Vec<_> = fit.iter().filter(|f| f.1 > 0 && !symbols[f.0].name.trim().is_empty()).collect();
        let t = match (&fit[..], &named[..]) {
            (_, []) => Told { why: has, ..Told::default() },
            ([(i, n, sure)], _) if users[*i] == 1 && *n >= ENOUGH && *sure > 0 => Told { symbol: Some((symbols[*i].number, symbols[*i].name.clone())), why: format!("{has}; fits only this"), ..Told::default() },
            (_, all) => {
                let maybe: Vec<String> = all.iter().map(|f| symbols[f.0].name.clone()).collect();
                let why = match all { [f] if fit.len() == 1 && users[f.0] == 1 => format!("{has}; fits only this, but shares only {}", many(f.1, "word")), [_] => format!("{has}; others fit as well"), [_, _] => format!("{has}; fits both"), _ => format!("{has}; fits all {}", all.len()) };
                Told { maybe, why, symbol: None }
            }
        };
        (*id, t)
    }).collect()
}

/// Names a clip may have, for a cell of the list.
pub fn either(names: &[String]) -> String {
    let mut o = names.iter().take(TOLD).cloned().collect::<Vec<_>>().join(" / ");
    if names.len() > TOLD { o += &format!(" and {} more", names.len() - TOLD); }
    o
}

// --- Lists ---------------------------------------------------------------------------

/// A .csv that people edit: its first line, and each other line with where it begins.
#[derive(Clone, Debug, PartialEq)]
pub struct Table { pub head: Vec<String>, pub rows: Vec<(usize, Vec<String>)> }

impl Table {
    pub fn new(head: &str) -> Table { Table { head: head.split(',').map(str::to_owned).collect(), rows: vec![] } }

    /// Reads one, with the columns it has to have. `path` is for what to say.
    pub fn read(path: &str, text: &str, needs: &[&str]) -> Result<Table, String> {
        let (mut rows, mut row, mut cell) = (vec![], vec![], String::new());
        let (mut line, mut from, mut inside) = (1, 1, false);
        let mut it = text.trim_start_matches('\u{FEFF}').chars().peekable();
        while let Some(c) = it.next() {
            if c == '\n' { line += 1; }
            match c {
                '"' if inside && it.peek() == Some(&'"') => { it.next(); cell.push('"'); }
                '"' if inside => inside = false,
                '"' if cell.is_empty() => inside = true,
                ',' if !inside => row.push(std::mem::take(&mut cell)),
                '\r' if !inside => {}
                '\n' if !inside => { row.push(std::mem::take(&mut cell)); rows.push((from, std::mem::take(&mut row))); from = line; }
                c => cell.push(c),
            }
        }
        if inside { return Err(format!("{path}, line {from}: a quotation mark is not closed.")) }
        if !cell.is_empty() || !row.is_empty() { row.push(cell); rows.push((from, row)); }
        rows.retain(|r| r.1.iter().any(|c| !c.trim().is_empty()));
        if rows.is_empty() { return Err(format!("{path} is empty. Its first line has to have: {}.", needs.join(", "))) }
        let head: Vec<String> = rows.remove(0).1.iter().map(|h| h.trim().to_owned()).collect();
        if let Some(n) = needs.iter().find(|n| !head.iter().any(|h| h == *n)) { return Err(format!("{path} has no column \"{n}\". Its first line has to have: {}.", needs.join(", "))) }
        for (_, r) in &mut rows { while r.len() < head.len() { r.push(String::new()); } }
        Ok(Table { head, rows })
    }

    pub fn column(&self, name: &str) -> usize { self.head.iter().position(|h| h == name).unwrap_or(usize::MAX) }
    pub fn get(&self, row: usize, name: &str) -> &str { self.rows[row].1.get(self.column(name)).map_or("", |c| c.trim()) }
    pub fn set(&mut self, row: usize, name: &str, to: impl Into<String>) { let c = self.column(name); if let Some(cell) = self.rows[row].1.get_mut(c) { *cell = to.into(); } }
    pub fn add<const N: usize>(&mut self, cells: [String; N]) { self.rows.push((self.rows.len() + 2, cells.into())); }

    pub fn to_text(&self) -> String {
        let quote = |s: &String| if s.contains([',', '"', '\n', '\r']) { format!("\"{}\"", s.replace('"', "\"\"")) } else { s.clone() };
        std::iter::once(&self.head).chain(self.rows.iter().map(|r| &r.1)).map(|r| r.iter().map(quote).collect::<Vec<_>>().join(",") + "\n").collect()
    }
}

/// Reads the list of names and what it asks for: from which file to which. Everything is looked at before anything is said to be right.
pub fn asked(list: &Table, there: impl Fn(&str) -> bool) -> Result<BTreeMap<String, String>, String> {
    let (mut moves, mut taken) = (BTreeMap::new(), HashMap::<String, usize>::new());
    for i in 0..list.rows.len() {
        let (line, name, file) = (list.rows[i].0, list.get(i, "name"), list.get(i, "file"));
        if name.is_empty() { continue }
        let to = Project::clip_place(name).map_err(|e| format!("{LIST}, line {line}: \"{name}\" cannot be a name. {e}"))?;
        // A game that was brought in before is JSON, and stays so.
        let to = if file.to_lowercase().ends_with(".json") { format!("{}.clip.json", strobe_player::names::stem(&to)) } else { to };
        if let Some(first) = taken.insert(to.to_lowercase(), line) { return Err(format!("{LIST}: lines {first} and {line} have the same name, {name}. Give each clip a name of its own.")) }
        if to == file { continue }
        if !there(file) { return Err(format!("{LIST}, line {line}: there is no {file}. Write where the clip is now into the column \"file\".")) }
        if moves.insert(file.to_owned(), to).is_some() { return Err(format!("{LIST}, line {line}: {file} is in the list twice.")) }
    }
    for (from, to) in &moves {
        let line = |f: &str| (0..list.rows.len()).find(|i| list.get(*i, "file") == f).map_or(0, |i| list.rows[i].0);
        if there(to) && !moves.contains_key(to) { return Err(format!("{LIST}, line {}: {to} is there already. Choose another name.", line(from))) }
    }
    Ok(moves)
}

// --- The picture ---------------------------------------------------------------------

/// A clip that waits for a name: its number, what it may be, its file, its size and how many frames it has.
pub struct Waits { pub number: u16, pub maybe: Vec<String>, pub file: String, pub size: [f32; 2], pub frames: u32 }

const ACROSS: usize = 8;
const DOWN: usize = 40;
const CELL: [f32; 2] = [160.0, 176.0];
/// How much of a cell is for the clip.
const ROOM: f32 = 116.0;

/// Draws them all into references/flash/pictures/names.png, and more files when they are many. Gives how many files.
pub fn picture(project: &Project, all: &[Waits]) -> Result<usize, String> {
    if all.is_empty() { return Ok(0) }
    let folder = project.resolve(PICTURES)?;
    std::fs::create_dir_all(folder.parent().unwrap_or(project.root())).map_err(|e| e.to_string())?;
    for (n, page) in all.chunks(ACROSS * DOWN).enumerate() {
        let mut shapes = vec![];
        for (i, w) in page.iter().enumerate() {
            let (x, y) = ((i % ACROSS) as f32 * CELL[0], (i / ACROSS) as f32 * CELL[1]);
            shapes.push(Shape { fill: Some("#ffffff".into()), ..Shape::new(format!("cell-{i}"), Kind::Rect, x + 3.0, y + 3.0, CELL[0] - 6.0, CELL[1] - 6.0) });
            // Neither white nor black, so that a white drawing is seen as well as a black one.
            shapes.push(Shape { fill: Some("#a9b1bf".into()), ..Shape::new(format!("room-{i}"), Kind::Rect, x + 3.0, y + 3.0, CELL[0] - 6.0, ROOM - 3.0) });
            let k = ((CELL[0] - 16.0) / w.size[0]).min((ROOM - 12.0) / w.size[1]).min(4.0);
            let (wide, tall) = (w.size[0] * k, w.size[1] * k);
            shapes.push(Shape { src: Some(w.file.clone()), play: Play::Hold, first: w.frames.div_ceil(2).max(1), ..Shape::new(format!("clip-{i}"), Kind::Clip, x + (CELL[0] - wide) / 2.0, y + 3.0 + (ROOM - tall) / 2.0, wide, tall) });
            write(&w.number.to_string(), [x + 9.0, y + ROOM + 6.0], 2.0, "#1f2430", &format!("n-{i}"), &mut shapes);
            for (l, name) in w.maybe.iter().take(3).enumerate() {
                let fits: String = if name.chars().count() > 22 { name.chars().take(20).chain("..".chars()).collect() } else { name.clone() };
                write(&fits, [x + 9.0, y + ROOM + 24.0 + l as f32 * 11.0], 1.2, "#2563eb", &format!("m-{i}-{l}"), &mut shapes);
            }
        }
        let size = [ACROSS as f32 * CELL[0], page.len().div_ceil(ACROSS) as f32 * CELL[1]];
        let mut scene = Scene { size, length: 1, background: "#d4d4d8".into(), layers: vec![Layer::new("layer-1", "Layer 1")], ..Scene::new("Names") };
        scene.layers[0].keys[0].shapes = shapes;
        let out = project.resolve(&if n == 0 { format!("{PICTURES}.png") } else { format!("{PICTURES}-{}.png", n + 1) })?;
        strobe_export::export(&strobe_export::Job { project: project.clone(), scene, art: None, out, from: 1, to: None, width: None, gentle: false })?;
    }
    Ok(all.len().div_ceil(ACROSS * DOWN))
}

/// Capital letters and digits as lines: two digits are a point, across (0 to 4) and down (0 to 6). The player draws no text yet.
const LETTERS: &[(char, &str)] = &[
    ('0', "103041453616050110"), ('1', "112026 1636"), ('2', "01103041420646"), ('3', "0110304142334445361605 1333"), ('4', "36300444"), ('5', "400002324345361605"), ('6', "413010010516364544331304"),
    ('7', "004016"), ('8', "103041423313020110 1304051636454433"), ('9', "423313020110304145361605"), ('A', "0602204246 0444"), ('B', "06003041423303 3344453606"), ('C', "4130100105163645"), ('D', "00304145360600"),
    ('E', "40000646 0333"), ('F', "400006 0333"), ('G', "41301001051636454323"), ('H', "0006 4046 0343"), ('I', "1030 2026 1636"), ('J', "4045361605"), ('K', "0006 400346"),
    ('L', "000646"), ('M', "0600234046"), ('N', "06004640"), ('O', "103041453616050110"), ('P', "06003041423303"), ('Q', "103041453616050110 2446"), ('R', "06003041423303 2346"),
    ('S', "413010010213334445361605"), ('T', "0040 2026"), ('U', "000516364540"), ('V', "002640"), ('W', "0016233640"), ('X', "0046 4006"), ('Y', "002340 2326"),
    ('Z', "00400646"), ('_', "0646"), ('-', "1333"), ('.', "2526"), ('/', "0640"), ('+', "2125 0343"), ('(', "30111530"),
    (')', "10313510"),
];

/// Writes a line of words as shapes. A letter is 4 wide and 6 high, times the size.
pub fn write(text: &str, at: [f32; 2], size: f32, color: &str, id: &str, out: &mut Vec<Shape>) {
    for (n, c) in text.to_uppercase().chars().enumerate() {
        if c == ' ' { continue }
        let strokes = LETTERS.iter().find(|l| l.0 == c).map_or("0040460600", |l| l.1);
        for (i, line) in strokes.split(' ').enumerate() {
            let d: Vec<f32> = line.bytes().map(|b| (b - b'0') as f32).collect();
            let points: Vec<[f32; 2]> = d.chunks_exact(2).map(|p| [at[0] + (n as f32 * 5.6 + p[0]) * size, at[1] + p[1] * size]).collect();
            out.push(Shape { stroke: Some(color.into()), width: (size * 0.75).max(1.0), ..Shape::from_points(format!("{id}-{n}-{i}"), &points, false) });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use swf::avm2::{types::{Instance, MethodBody, MethodFlags, Namespace, Trait}, write::Writer};

    #[test]
    fn frames_of_actionscript_3_are_found_by_their_methods() {
        let strings = ["", "addFrameScript", "frame1", "frame5", "hand", "gotoAndStop", "rifle", "Walk_3", "game_fla", "stop"];
        let at = |s: &str| strings.iter().position(|t| *t == s).unwrap() as u32 + 1;
        // Every string is a name too, and the class is in its package.
        let mut multinames: Vec<Multiname> = (1..=strings.len() as u32).map(|i| Multiname::QName { namespace: Index::new(1), name: Index::new(i) }).collect();
        multinames.push(Multiname::QName { namespace: Index::new(2), name: Index::new(at("Walk_3")) });
        let name = |s: &str| Index::<Multiname>::new(at(s));
        let code = |ops: &[Op]| { let mut b = vec![]; let mut w = Writer::new(&mut b); for o in ops { w.write_op(o).unwrap(); } b };
        let codes = [
            code(&[Op::GetLocal { index: 0 }, Op::PushScope, Op::FindPropStrict { index: name("addFrameScript") }, Op::PushByte { value: 0 }, Op::GetLex { index: name("frame1") }, Op::PushByte { value: 4 }, Op::GetLex { index: name("frame5") }, Op::CallPropVoid { index: name("addFrameScript"), num_args: 4 }, Op::ReturnVoid]),
            code(&[Op::FindPropStrict { index: name("stop") }, Op::CallPropVoid { index: name("stop"), num_args: 0 }, Op::ReturnVoid]),
            code(&[Op::GetLex { index: name("hand") }, Op::PushString { value: Index::new(at("rifle")) }, Op::CallPropVoid { index: name("gotoAndStop"), num_args: 1 }, Op::ReturnVoid]),
        ];
        let method = |i: u32| Method { name: Index::new(0), params: vec![], return_type: Index::new(0), flags: MethodFlags::empty(), body: Some(Index::new(i)) };
        let own = |s: &str, m: u32| Trait { name: name(s), kind: TraitKind::Method { disp_id: 0, method: Index::new(m) }, metadata: vec![], is_final: false, is_override: false };
        let abc = AbcFile {
            major_version: 46, minor_version: 16,
            constant_pool: swf::avm2::types::ConstantPool { ints: vec![], uints: vec![], doubles: vec![], strings: strings.iter().map(|s| s.as_bytes().to_vec()).collect(), namespaces: vec![Namespace::Package(Index::new(1)), Namespace::Package(Index::new(at("game_fla")))], namespace_sets: vec![], multinames },
            methods: (0..3).map(method).collect(), metadata: vec![],
            instances: vec![Instance { name: Index::new(strings.len() as u32 + 1), super_name: Index::new(0), is_sealed: false, is_final: false, is_interface: false, protected_namespace: None, interfaces: vec![], init_method: Index::new(0), traits: vec![own("frame1", 1), own("frame5", 2)] }],
            classes: vec![swf::avm2::types::Class { init_method: Index::new(1), traits: vec![] }], scripts: vec![],
            method_bodies: codes.into_iter().enumerate().map(|(i, code)| MethodBody { method: Index::new(i as u32), max_stack: 5, num_locals: 1, init_scope_depth: 0, max_scope_depth: 2, code, exceptions: vec![], traits: vec![] }).collect(),
        };
        let mut data = vec![];
        Writer::new(&mut data).write(abc).unwrap();
        let mut all = vec![];
        let found = newer(&data, &mut all);
        let frames = &found["game_fla.Walk_3"];
        assert_eq!((frames.iter().map(|f| f.0).collect::<Vec<_>>(), all.len()), (vec![1, 5], 3));
        assert!(frames[0].1.stops && !frames[1].1.stops);
        assert_eq!(frames[1].1.words.iter().map(String::as_str).collect::<Vec<_>>(), ["gotoAndStop", "hand", "rifle"]);
        assert!(newer(&data[..data.len() / 2], &mut vec![]).is_empty() && newer(b"", &mut vec![]).is_empty());
    }

    #[test]
    fn a_list_from_a_spreadsheet_is_read() {
        let t = Table::read("a.csv", "\u{FEFF}name,why\r\n\"a, \"\"b\"\"\",\"two\nlines\"\r\n\r\nc\r\n", &["name", "why"]).unwrap();
        assert_eq!((t.get(0, "name"), t.get(0, "why"), t.rows[0].0, t.get(1, "name"), t.get(1, "why"), t.rows[1].0), ("a, \"b\"", "two\nlines", 2, "c", "", 5));
        assert_eq!(t.to_text(), "name,why\n\"a, \"\"b\"\"\",\"two\nlines\"\nc,\n");
        assert!(Table::read("a.csv", "name\nx\n", &["name", "why"]).unwrap_err().contains("no column \"why\""));
        assert!(Table::read("a.csv", "name\n\"x\n", &["name"]).unwrap_err().contains("line 2"));
    }

    #[test]
    fn only_words_that_are_compiled_count() {
        let (all, local) = written("/* no */ function go(a:Enemy, b) { var i:Speed = 2; this.gun[\"left\"].fire(a, i); } // nor this", false);
        let real: Vec<&str> = all.iter().filter(|w| !own(w) && !local.contains(*w)).map(String::as_str).collect();
        assert_eq!(real, ["fire", "go", "gun", "left"]);
        assert_eq!(written("on (keyPress \"x\") { shoot(); }", true).0.into_iter().collect::<Vec<_>>(), ["shoot"]);
    }
}
