//! Reads a .fla of before Flash CS5: which symbols it has, and the scripts the maker wrote on frames and buttons.
//! Such a file is a compound file with one stream for each timeline. What is in a stream was never described, so
//! only its strings are read. Nothing in here needs the rest of the import: the tests take it as it is.
use std::collections::HashMap;
use std::io::{Cursor, Read};

const MAX_FILE: u64 = 500 * 1024 * 1024;
const MAX_STREAM: u64 = 200 * 1024 * 1024;
const MAX_SCRIPTS: usize = 100_000;
/// How many strings after a symbol's name may hold its linkage name.
const NEAR_NAME: usize = 12;
/// What comes before every string.
pub const MARK: [u8; 3] = [0xFF, 0xFE, 0xFF];

pub const NEWER: &str = "This .fla is from Flash CS5 or later and cannot be read yet. Use its .swf: strobe import-swf game.swf <folder> --game";
pub const TOO_OLD: &str = "This .fla is older than Flash 8; its scripts were not found.";

/// A string, and where in the stream it begins and ends, its mark and length included.
#[derive(Clone, Debug, PartialEq)]
pub struct Text { pub from: usize, pub to: usize, pub text: String }

/// What a script stands on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum On { Frame, Thing }

/// What the library's list says about a timeline.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Listed { pub name: String,
    /// The strings after the name. One of them can be the name it is exported by.
    pub near: Vec<String> }

/// One timeline: `S 12 1230000000` is symbol 12, `P 1 1230000000` is scene 1.
#[derive(Debug)]
pub struct Stream { pub scene: bool, pub number: u32, pub bytes: Vec<u8>, pub texts: Vec<Text>,
    /// None for one that an earlier save left behind.
    pub listed: Option<Listed>,
    /// Which of the texts are scripts.
    pub scripts: Vec<(usize, On)> }

impl Stream {
    /// Strings that are no scripts as far as we know, but have words of one in them.
    pub fn unsure(&self) -> impl Iterator<Item = &str> {
        self.texts.iter().enumerate().filter(|(i, t)| self.scripts.binary_search_by_key(i, |s| s.0).is_err() && ["gotoAnd", "_root", "function", "var "].iter().any(|w| t.text.contains(w))).map(|(_, t)| t.text.as_str())
    }
}

#[derive(Debug, Default)]
pub struct Fla {
    /// Scenes first, then symbols, by their numbers.
    pub streams: Vec<Stream>,
    /// What could not be read: what to say, and where.
    pub notes: Vec<(String, String)>,
    /// No timeline has a string of the kind that Flash 8 writes.
    pub too_old: bool }

/// Reads a file from the disk. It is never opened for writing.
pub fn open(file: &str) -> Result<Fla, String> {
    let mut data = vec![];
    let from = std::fs::File::open(file).map_err(|e| format!("{file}: {e}"))?;
    from.take(MAX_FILE + 1).read_to_end(&mut data).map_err(|e| format!("{file}: {e}"))?;
    if data.len() as u64 > MAX_FILE { return Err("This .fla is larger than 500 MB, which is too much to read.".into()) }
    read(&data)
}

pub fn read(data: &[u8]) -> Result<Fla, String> {
    if data.starts_with(b"PK") { return Err(NEWER.into()) }
    if !data.starts_with(&[0xD0, 0xCF, 0x11, 0xE0]) { return Err("This is not a .fla file.".into()) }
    let mut file = cfb::CompoundFile::open(Cursor::new(data)).map_err(|e| format!("This .fla is damaged. {e}"))?;
    let all: Vec<(String, u64)> = file.read_root_storage().filter(|e| e.is_stream()).map(|e| (e.name().to_owned(), e.len())).collect();
    let mut fla = Fla::default();
    let mut names = vec![];
    let mut contents = vec![];
    for (name, long) in all {
        let line = timeline(&name);
        if line.is_none() && name != "Contents" { continue }
        if long > MAX_STREAM { fla.notes.push(("A part of the .fla is larger than 200 MB and was not read.".into(), name)); continue }
        // A damaged file can claim any length. What it holds cannot be longer than itself.
        let mut bytes = vec![];
        let done = if long > data.len() as u64 { Err("it is longer than the file".to_owned()) } else { file.open_stream(format!("/{name}")).and_then(|s| s.take(MAX_STREAM).read_to_end(&mut bytes)).map_err(|e| e.to_string()) };
        if let Err(e) = done { fla.notes.push((format!("A part of the .fla could not be read: {e}."), name)); continue }
        match line {
            Some((scene, number)) => { names.push(name); fla.streams.push(Stream { scene, number, texts: strings(&bytes), bytes, listed: None, scripts: vec![] }); }
            None => contents = bytes,
        }
    }
    let mut listed = list(&contents);
    let mut count = 0;
    for (s, name) in fla.streams.iter_mut().zip(&names) {
        s.listed = listed.remove(name);
        s.scripts = scripts(&s.bytes, &s.texts);
        count += s.scripts.len();
        s.scripts.truncate((MAX_SCRIPTS + s.scripts.len()).saturating_sub(count));
    }
    if count > MAX_SCRIPTS { fla.notes.push(("The .fla has more than 100,000 scripts. The rest was left out.".into(), "the whole file".into())); }
    if fla.streams.is_empty() && contents.is_empty() && fla.notes.is_empty() { return Err("This is not a .fla file: it has no scenes and no library.".into()) }
    fla.too_old = fla.notes.is_empty() && fla.streams.iter().all(|s| s.texts.is_empty());
    fla.streams.sort_by_key(|s| (!s.scene, s.number));
    Ok(fla)
}

/// Whether a stream's name is that of a scene, and its number.
fn timeline(name: &str) -> Option<(bool, u32)> {
    let mut parts = name.split(' ');
    let scene = match parts.next()? { "P" => true, "S" => false, _ => return None };
    let number = parts.next()?.parse().ok()?;
    parts.next()?.parse::<u64>().ok()?;
    parts.next().is_none().then_some((scene, number))
}

/// The string that begins here, if one does: `FF FE FF`, its length in letters, and the letters.
pub fn string(bytes: &[u8], from: usize) -> Option<Text> {
    let b = bytes.get(from..)?.strip_prefix(&MARK)?;
    let (letters, head) = match *b.first()? {
        0xFF => match u16::from_le_bytes(b.get(1..3)?.try_into().ok()?) {
            0xFFFF => (u32::from_le_bytes(b.get(3..7)?.try_into().ok()?) as usize, 7),
            n => (n as usize, 3),
        },
        n => (n as usize, 1),
    };
    let end = letters.checked_mul(2)?.checked_add(head)?;
    let text = char::decode_utf16(b.get(head..end)?.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]]))).collect::<Result<String, _>>().ok()?;
    Some(Text { from, to: from + MARK.len() + end, text })
}

/// All strings of a stream, in their order. One is never looked for inside another.
pub fn strings(bytes: &[u8]) -> Vec<Text> {
    let (mut out, mut at) = (vec![], 0);
    while at + MARK.len() < bytes.len() {
        match string(bytes, at) { Some(t) => { at = t.to; out.push(t); } None => at += 1 }
    }
    out
}

fn scripts(bytes: &[u8], texts: &[Text]) -> Vec<(usize, On)> {
    let frame = |t: &Text| bytes.get(t.to..t.to + 20).is_some_and(|z| z.iter().all(|b| *b == 0)) && bytes[t.to + 20..].starts_with(&MARK);
    texts.iter().enumerate().filter(|(_, t)| !t.text.is_empty()).filter_map(|(i, t)| if frame(t) { Some((i, On::Frame)) } else { handler(&t.text).then_some((i, On::Thing)) }).collect()
}

/// Whether a text begins with `on (` or `onClipEvent (`, after spaces and comments.
fn handler(text: &str) -> bool {
    let mut t = text.trim_start();
    loop {
        t = if let Some(c) = t.strip_prefix("//") { c.find(['\n', '\r']).map_or("", |n| &c[n..]) }
            else if let Some(c) = t.strip_prefix("/*") { c.split_once("*/").map_or("", |c| c.1) }
            else { break }.trim_start();
    }
    ["onClipEvent", "on"].iter().any(|w| t.strip_prefix(w).is_some_and(|t| t.trim_start().starts_with('(')))
}

/// What the library's list says about each stream it names. The name of a stream stands there without the mark of
/// a string, behind one byte with its length; the string after it is what the maker called the symbol.
fn list(contents: &[u8]) -> HashMap<String, Listed> {
    let mut found: Vec<(usize, usize, String)> = vec![];
    let mut at = 0;
    while at < contents.len() {
        let name = stream_name(contents, at).filter(|_| !contents[..at].ends_with(&MARK));
        match name { Some(n) => { let to = at + 1 + n.len() * 2; found.push((at, to, n)); at = to; } None => at += 1 }
    }
    let ends: Vec<usize> = found.iter().skip(1).map(|f| f.0).chain([contents.len()]).collect();
    let mut out = HashMap::new();
    for ((_, from, name), end) in found.into_iter().zip(ends) {
        let mut after = strings(&contents[from..end]).into_iter().map(|t| t.text);
        let entry = Listed { name: after.next().unwrap_or_default(), near: after.take(NEAR_NAME).collect() };
        out.entry(name).or_insert(entry);
    }
    out
}

/// The name of a stream at this place, such as `S 12 1230000000`: its length in one byte, then UTF-16.
fn stream_name(b: &[u8], at: usize) -> Option<String> {
    let long = b[at] as usize;
    if long < 5 || !matches!(b.get(at + 1), Some(b'S' | b'P' | b'M')) { return None }
    let letters = b.get(at + 1..at + 1 + long * 2)?;
    if letters.chunks_exact(2).any(|c| c[1] != 0 || !matches!(c[0], b'S' | b'P' | b'M' | b' ' | b'0'..=b'9')) { return None }
    let name: String = letters.chunks_exact(2).map(|c| c[0] as char).collect();
    let numbers = name[1..].strip_prefix(' ')?.split_once(' ')?;
    [numbers.0, numbers.1].iter().all(|n| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit())).then_some(name)
}
