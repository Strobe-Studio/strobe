//! The old game's scripts as files to read, one for each symbol. They are never run and never translated.
use super::{clips::{Notes, SCRIPTS}, fresh, game, keys::{self, Row}, library::{begin, report}, older::{self, Fla, On, Stream}, title};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use strobe_core::project::file_name;

/// Where they lie in the project.
pub const FOLDER: &str = "references/flash/scripts";
const NO_SWF: &str = "Drawings and sounds of a .fla from before Flash CS5 cannot be read. Add its .swf: --swf game.swf";

/// A .fla that is brought in: what the project is called, and the layers of each of its streams.
pub struct Old { pub title: String, pub fla: Fla, pub rows: Vec<Vec<Row>> }

/// A clip that a symbol surely is: its number in the .swf and its place, such as `library/units/Soldier`.
pub struct Link { pub id: u16, pub clip: String }

#[derive(Default)]
pub struct Sheets {
    /// Each file's place inside the folder of scripts, and its text.
    pub files: Vec<(String, String)>,
    /// The files that belong to a clip, by its number in the .swf.
    pub of: BTreeMap<u16, Vec<String>>,
    /// The line at the end of the import.
    pub says: String }

impl Sheets {
    /// What the report says about them.
    pub fn about(&self) -> String { format!("`scripts/` is for the scripts of the `.fla` as the maker wrote them, one file for each symbol. They are there to be read: nothing runs them.\n\n{}", self.says) }
}

/// A script, what it stands on, and how often the same one is in the symbol.
struct Script { text: String, on: On, times: usize,
    /// The frames and layers it stands on, as far as they are known.
    at: Vec<(u32, String)> }

fn lines(text: &str) -> String { text.replace("\r\n", "\n").replace('\r', "\n") }

/// A name on one line.
pub fn tidy(name: &str) -> String { name.chars().map(|c| if c.is_control() { ' ' } else { c }).collect() }

/// The scripts of a timeline, equal ones once: by their frames, and those without one after that, in the order of the file.
fn own(s: &Stream, rows: &[Row]) -> Vec<Script> {
    let (mut out, mut seen) = (Vec::<Script>::new(), HashMap::<_, usize>::new());
    let places: HashMap<usize, (u32, String)> = rows.iter().filter(|r| !r.broken).flat_map(|r| r.keys.iter().filter_map(|k| Some((k.script?, (k.at, tidy(&r.name)))))).collect();
    for (i, on) in &s.scripts {
        let text = lines(&s.texts[*i].text);
        let at = places.get(&s.texts[*i].from).cloned();
        // The same text on a frame that is known and on one that is not are told apart.
        let who = (text.clone(), *on, at.is_some());
        match seen.get(&who) {
            Some(n) => { let same: &mut Script = &mut out[*n]; same.times += 1; same.at.extend(at); }
            None => { seen.insert(who, out.len()); out.push(Script { text, on: *on, times: 1, at: at.into_iter().collect() }); }
        }
    }
    for s in &mut out { s.at.sort_by_key(|a| a.0); }
    out.sort_by_key(|s| s.at.first().map_or(u32::MAX, |a| a.0));
    out
}

/// How a timeline is called: by the maker, or by its number.
fn called(s: &Stream) -> String {
    match &s.listed {
        Some(l) if !l.name.trim().is_empty() => tidy(&l.name),
        _ => format!("{} {}", if s.scene { "Scene" } else { "Symbol" }, s.number),
    }
}
fn kind(s: &Stream) -> &'static str { if s.scene { "Scene" } else { "Symbol" } }
fn code(s: &Stream) -> String { format!("{}-{}", if s.scene { "P" } else { "S" }, s.number) }

/// 6300 as "6,300".
fn thousands(n: usize) -> String {
    let s = n.to_string();
    s.char_indices().flat_map(|(i, c)| (i > 0 && (s.len() - i).is_multiple_of(3)).then_some(',').into_iter().chain([c])).collect()
}
pub fn many(n: usize, one: &str) -> String { format!("{} {one}{}", thousands(n), if n == 1 { "" } else { "s" }) }

fn sheet(head: &str, scripts: &[Script]) -> String {
    let lost = scripts.iter().filter(|s| s.on == On::Frame && s.at.is_empty()).count();
    let known = scripts.iter().any(|s| !s.at.is_empty());
    let mut o = format!("{head} {}, in the order of the {}.\n", many(scripts.len(), "script"), if known { "frames" } else { "file" });
    if lost > 0 || !known { let _ = writeln!(o, "// The frames {} stood on are not known.", if known { "some" } else { "they" }); }
    for (i, s) in scripts.iter().enumerate() {
        let on = match s.on { On::Frame => "on a frame", On::Thing => "on a button or an instance" };
        let times = if s.times > 1 { format!(", {} times", s.times) } else { String::new() };
        let head = if s.at.is_empty() { format!("{} of {}, {on}{times}", i + 1, scripts.len()) } else { s.at.iter().map(|(f, l)| format!("frame {f}, layer \"{l}\"")).collect::<Vec<_>>().join("; ") };
        let _ = write!(o, "\n// ---- {head}\n{}{}", s.text, if s.text.ends_with('\n') { "" } else { "\n" });
    }
    o
}

/// Makes the files. `links` are the exported names of the .swf that became clips, and `known` the symbols, by their
/// numbers, that were found to be one.
pub fn sheets(old: &Old, links: &HashMap<String, Link>, known: &HashMap<u32, Link>, notes: &mut Notes) -> Sheets {
    let (fla, mut out) = (&old.fla, Sheets::default());
    for (says, place) in &fla.notes { notes.add(SCRIPTS, says.clone(), place.clone()); }
    if fla.too_old { notes.add(SCRIPTS, older::TOO_OLD, "the whole file"); }
    // What an earlier save left behind is mostly an old copy of what is there.
    let saved: HashSet<String> = fla.streams.iter().filter(|s| s.listed.is_some()).flat_map(|s| s.scripts.iter().map(|(i, _)| lines(&s.texts[*i].text))).collect();
    let mut taken = HashSet::new();
    let mut place = |folder: &str, name: &str, number: u32| {
        let mut path = format!("{folder}/{name}");
        // Capital letters do not tell two files apart on every computer.
        while !taken.insert(path.to_lowercase()) { let _ = write!(path, "-{number}"); }
        format!("{path}.as")
    };
    let (mut count, mut long, mut symbols, mut scenes, mut left) = (0, 0, 0, 0, 0);
    for (s, rows) in fla.streams.iter().zip(&old.rows) {
        let mut scripts = own(s, rows);
        if s.listed.is_none() { scripts.retain(|t| !saved.contains(&t.text)); }
        if scripts.is_empty() { continue }
        let Some(listed) = &s.listed else {
            left += scripts.len();
            out.files.push((place("left-over", &code(s), s.number), sheet(&format!("// {} {}, left behind by an earlier save. Its name is not known.", kind(s), s.number), &scripts)));
            continue
        };
        count += scripts.len();
        long += scripts.iter().map(|s| s.text.lines().count()).sum::<usize>();
        *if s.scene { &mut scenes } else { &mut symbols } += 1;
        let name = called(s);
        let file = file_name(&name).unwrap_or_else(|_| format!("{} {}", kind(s), s.number));
        let path = place(if s.scene { "scenes" } else { "library" }, &file, s.number);
        let link = listed.near.iter().find_map(|n| links.get(n)).or_else(|| known.get(&s.number)).filter(|_| !s.scene);
        let clip = link.map_or(String::new(), |l| format!(", clip {}", l.clip));
        if let Some(l) = link { out.of.entry(l.id).or_default().push(format!("{FOLDER}/{path}")); }
        out.files.push((path, sheet(&format!("// {} \"{name}\"{clip}.", kind(s)), &scripts)));
    }

    // Each text once, with all the places it was found in.
    let (mut order, mut places) = (vec![], HashMap::<String, Vec<String>>::new());
    let all: HashSet<String> = fla.streams.iter().flat_map(|s| s.scripts.iter().map(|(i, _)| lines(&s.texts[*i].text))).collect();
    for s in &fla.streams {
        for t in s.unsure().map(lines).filter(|t| !all.contains(t)) {
            let at = places.entry(t.clone()).or_insert_with(|| { order.push(t); vec![] });
            let here = if s.listed.is_some() { format!("{} \"{}\" ({})", kind(s).to_lowercase(), called(s), code(s)) } else { format!("{}, from an earlier save", code(s)) };
            if !at.contains(&here) { at.push(here); }
        }
    }
    if !order.is_empty() {
        let mut o = String::from("These texts have words of a script in them, but do not stand where scripts stand.\nThey may be scripts, or only words on the stage.\n");
        for (i, t) in order.iter().enumerate() { let _ = write!(o, "\n==== {} of {}, in {}\n{t}{}", i + 1, order.len(), places[t].join(", "), if t.ends_with('\n') { "" } else { "\n" }); }
        out.files.push(("unsure.txt".into(), o));
        notes.add(SCRIPTS, format!("{} may be scripts or only words on the stage.", many(order.len(), "text")), "scripts/unsure.txt");
    }

    let from = [(symbols, "symbol"), (scenes, "scene")].into_iter().filter(|n| n.0 > 0).map(|(n, w)| many(n, w)).collect::<Vec<_>>().join(" and ");
    out.says = if count == 0 { "Scripts: none were found.".into() } else { format!("Scripts: {} from {from}, {}.", thousands(count), many(long, "line")) };
    if left > 0 { let _ = write!(out.says, " {} more from {} in left-over.", thousands(left), if left == 1 { "an earlier save is" } else { "earlier saves are" }); }
    out
}

/// Makes a project from a .fla of before Flash CS5: its scripts, and the rest from the .swf when there is one.
pub fn import_fla(file: &str, folder: &str, swf: Option<&str>, components: bool, more: &[String]) -> Result<String, String> {
    let fla = older::open(file)?;
    let old = Old { title: title(file), rows: fla.streams.iter().map(|s| keys::read(&s.bytes)).collect(), fla };
    let (title, fla) = (&old.title, &old.fla);
    if let Some(swf) = swf {
        let says = game(swf, folder, components, Some(&old), more)?;
        return Ok(if fla.too_old { format!("{says}\n{}", older::TOO_OLD) } else { says })
    }
    if fla.too_old { return Err(older::TOO_OLD.into()) }
    let mut notes = Notes::default();
    let sheets = sheets(&old, &HashMap::new(), &HashMap::new(), &mut notes);
    let project = fresh(folder)?;
    let name = begin(&project, title)?;
    for (path, text) in &sheets.files { project.add(&format!("{FOLDER}/{path}"), text)?; }
    project.add("references/flash/README.md", &report(&name, NO_SWF.trim_end_matches(": --swf game.swf"), &[], &notes, &sheets.about()))?;
    let lines = notes.0.iter().map(|((_, says), places)| format!("  {says} {}", places.join("; ")));
    Ok(lines.chain([NO_SWF.into(), sheets.says]).collect::<Vec<_>>().join("\n"))
}
