//! What each symbol of a game is called and where it goes, the list of them all, and the notes.
use super::*;
use super::agree::{self, Boxes, Pairs};
use super::clips::{Book, Fit, KEYS, LEFT, Maker, NAMES, Notes, SCRIPTS, Sort};
use super::scripts::{FOLDER, Link, Old, sheets};
use strobe_core::project::file_name;

/// How the names of Flash's own components begin.
const COMPONENTS: &[&str] = &["UI", "Scroll", "Brdr", "__Packages.mx"];

/// Files that are taken. Capital letters do not tell two apart on every computer.
#[derive(Default)]
struct Shelf { taken: BTreeSet<String>, folders: HashMap<String, String> }
impl Shelf {
    /// The place of a clip in the library, without its ending. With folders, each dot in the name begins one.
    fn place(&mut self, name: &str, folders: bool) -> Option<String> {
        let parts: Vec<String> = if folders { name.split('.').filter_map(|p| file_name(p).ok()).collect() } else { vec![file_name(name).ok()?] };
        let (last, before) = parts.split_last()?;
        let mut at = "library".to_owned();
        for f in before {
            // Projects do not look into folders of these names.
            let next = format!("{at}/{f}{}", if matches!(f.as_str(), "target" | "node_modules") { "_" } else { "" });
            at = self.folders.entry(next.to_lowercase()).or_insert(next).clone();
        }
        (1..).map(|n| {
            let end = if n == 1 { String::new() } else { format!(" {n}") };
            format!("{at}/{}{end}", last.chars().take(80 - end.len()).collect::<String>())
        }).find(|p| self.taken.insert(p.to_lowercase()))
    }
}

struct Name { name: String, from: &'static str, place: String }

/// Brings in everything a game is made of: each symbol as a clip, also those that only code uses.
/// `older` is the .fla it was made from: it has the scripts and the maker's keys, and the project is called after it.
pub fn game(file: &str, folder: &str, components: bool, older: Option<&Old>) -> Result<(), String> {
    let buf = unpack(file)?;
    let movie = swf::parse_swf(&buf).map_err(|e| format!("The animation is damaged: {e}"))?;
    let mut notes = Notes::default();
    let book = Book::read(&movie.tags);

    let mut exported: BTreeMap<u16, String> = BTreeMap::new();
    let title = older.map_or_else(|| title(file), |o| o.title.clone());
    let links: Vec<(u16, String)> = movie.tags.iter().flat_map(|t| match t {
        Tag::ExportAssets(all) => all.iter().map(|e| (e.id, words(e.name))).collect(),
        Tag::SymbolClass(all) => all.iter().map(|e| (e.id, words(e.class_name))).collect(),
        _ => vec![],
    }).filter(|(id, _)| book.sorts.contains_key(id)).collect();
    // Number 0 is the main timeline, and sounds and letters have names too.
    for (id, name) in &links {
        match exported.get(id) {
            Some(n) if n != name => notes.add(NAMES, "A symbol has more than one exported name. The first one counts.", format!("{name}, which is also {n}")),
            _ => { exported.insert(*id, name.clone()); }
        }
    }

    // --- What stays out
    let flash = |n: &str| COMPONENTS.iter().any(|c| n.starts_with(c));
    let mut out: BTreeSet<u16> = exported.iter().filter(|(_, n)| !components && flash(n)).map(|(id, _)| *id).collect();
    let mut users: BTreeMap<u16, BTreeSet<u16>> = BTreeMap::new();
    for line in book.lines.keys() { for t in book.on(*line) { users.entry(t.what).or_default().insert(*line); } }
    loop {
        let more: Vec<u16> = book.sorts.keys().filter(|id| !out.contains(id) && !exported.contains_key(id) && users.get(id).is_some_and(|u| u.is_subset(&out))).copied().collect();
        if more.is_empty() { break }
        out.extend(more);
    }
    let parts = out.len();
    for n in out.iter().filter_map(|id| exported.get(id)) { notes.add(LEFT, "Flash's own components are left out, with the symbols only they use. --components brings them.", n.clone()); }
    // Classes of ActionScript 2 are kept in empty sprites that nobody ever sees.
    let classes: Vec<u16> = exported.iter().filter(|(id, n)| !flash(n) && n.starts_with("__Packages.") && !users.contains_key(id) && book.on(**id).next().is_none()).map(|(id, _)| *id).collect();
    for id in &classes { notes.add(SCRIPTS, "A class is only code, so it did not become a clip.", exported[id].trim_start_matches("__Packages.")); }
    out.extend(classes);

    // --- What becomes a clip
    let mut drawn: BTreeMap<u16, BTreeSet<u16>> = BTreeMap::new();
    let (mut moves, mut own) = (BTreeSet::new(), BTreeMap::<u16, BTreeSet<Option<&str>>>::new());
    for line in book.lines.keys().filter(|l| !out.contains(l)) {
        let (mut first, mut named) = (HashMap::new(), BTreeMap::new());
        for t in book.on(*line) {
            let n: &mut Option<&str> = named.entry((t.serial, t.what)).or_default();
            *n = n.or(t.name.as_deref());
            if t.mask { continue }
            drawn.entry(t.what).or_default().insert(*line);
            if *first.entry((t.serial, t.what)).or_insert(t.place) != t.place { moves.insert(t.what); }
        }
        for ((_, what), n) in named { own.entry(what).or_default().insert(n); }
    }
    let clip = |id: u16, s: Sort| match s {
        Sort::Sprite | Sort::Button => true,
        Sort::Shape | Sort::Text => exported.contains_key(&id) || moves.contains(&id) || drawn.get(&id).is_some_and(|l| l.len() > 1),
        Sort::Morph => false,
    };
    let here: Vec<(u16, Sort)> = book.sorts.iter().filter(|(id, _)| !out.contains(id)).map(|(id, s)| (*id, *s)).collect();
    let clips: Vec<(u16, Sort)> = here.iter().copied().filter(|(id, s)| clip(*id, *s)).collect();

    // --- Which symbol of the .fla each one is
    let boxes = Boxes::new(&book);
    let lines = older.map(|o| agree::timelines(&o.fla, &o.rows)).unwrap_or_default();
    let mut first: HashMap<&str, u16> = HashMap::new();
    for (id, name) in &links { first.entry(name).or_insert(*id); }
    let roots: Vec<(u16, u32, String)> = older.iter().flat_map(|o| &o.fla.streams).filter(|s| !s.scene).filter_map(|s| s.listed.as_ref()?.near.iter().find_map(|n| Some((*first.get(n.as_str())?, s.number, n.clone())))).collect();
    let pairs = if older.is_some() { boxes.pairs(&lines, &roots) } else { Pairs::default() };
    let symbol = |id: &u16| pairs.of.get(id).and_then(|p| lines.get(&p.symbol)).filter(|_| *id != 0).map(|l| l.name.as_str()).filter(|n| !n.trim().is_empty());

    // --- Names. The surest ones choose first.
    let (mut shelf, mut names) = (Shelf::default(), BTreeMap::<u16, Name>::new());
    for (id, _) in &clips {
        if let Some(n) = exported.get(id) && let Some(place) = shelf.place(n, true) { names.insert(*id, Name { name: n.clone(), from: "export", place }); }
    }
    for (id, _) in &clips {
        if !names.contains_key(id) && let Some(n) = symbol(id) && let Some(place) = shelf.place(n, false) { names.insert(*id, Name { name: n.into(), from: "fla", place }); }
    }
    for (id, _) in &clips {
        let one = own.get(id).filter(|n| n.len() == 1).and_then(|n| n.first().copied().flatten());
        if !names.contains_key(id) && let Some(n) = one && let Some(place) = shelf.place(n, false) { names.insert(*id, Name { name: n.into(), from: "instance", place }); }
    }
    for (id, sort) in &clips {
        let name = format!("{} {id}", sort.word());
        if !names.contains_key(id) && let Some(place) = shelf.place(&name, false) { names.insert(*id, Name { name, from: "number", place }); }
    }
    let files: BTreeMap<u16, String> = names.iter().map(|(id, n)| (*id, format!("{}.clip.json", n.place))).collect();
    let called = |id: u16| -> String {
        if id == 0 { return "main".into() }
        if let Some(n) = names.get(&id) { return n.place.trim_start_matches("library/").into() }
        exported.get(&id).cloned().unwrap_or_else(|| format!("{} {id}", book.sorts.get(&id).map_or("Symbol", |s| s.word())))
    };

    for (id, n) in names.iter().filter(|n| n.1.from == "fla") { notes.add(NAMES, "Named after its symbol in the .fla, which was found by where it stands.", format!("{}: {}", n.place.trim_start_matches("library/"), pairs.of[id].how)); }
    for (id, all) in &pairs.twice { notes.add(NAMES, "A clip fits two symbols of the .fla, so it is taken for neither, and neither is what was found through it.", format!("{}: {}", called(*id), all.iter().cloned().collect::<Vec<_>>().join(", "))); }

    // --- The files
    let head = movie.header.swf_header();
    let stage = [head.stage_size.x_max - head.stage_size.x_min, head.stage_size.y_max - head.stage_size.y_min].map(|n| n.to_pixels());
    let rate = head.frame_rate.to_f32();
    let fps = rate.clamp(1.0, 120.0);
    if fps != rate { notes.add(LEFT, format!("The game ran at {rate} frames a second. Strobe goes from 1 to 120."), "main"); }
    let (order, loops) = book.inner_first();
    let mut maker = Maker { book: &book, files: &files, called: &called, out: &out, loops: &loops, fits: HashMap::new(), fps, far: (stage[0] / 6.0) as f32 };
    // Drawings first, then what is made of them, from the inside out.
    for id in files.keys().filter(|id| !book.lines.contains_key(id)).chain(order.iter().filter(|id| files.contains_key(id))) { maker.fit(*id); }
    maker.fits.insert(0, Fit::stage(stage.map(|n| n.clamp(1.0, 8192.0))));
    for id in files.keys().filter(|id| maker.fits[id].size.iter().any(|n| *n >= 8192.0)) { notes.add(LEFT, "Larger than a clip can be, which is 8192. Its box holds only a part of it.", called(*id)); }

    // --- The maker's keys, where they agree
    let (mut own, mut keyed, mut counts, mut told, mut more) = (BTreeMap::new(), BTreeMap::<u16, &str>::new(), [0; 3], [vec![], vec![]], vec![]);
    if older.is_some() {
        for (id, line) in book.lines.iter().filter(|(id, _)| **id == 0 || files.contains_key(id)) {
            let got = pairs.of.get(id).ok_or("no symbol of the .fla is surely this one".to_owned()).and_then(|p| agree::layers(&maker, &boxes, *id, lines.get(&p.symbol).ok_or("its layers could not be read")?, &pairs));
            let (n, why) = match &got { Ok(m) if m.why.is_empty() => (0, String::new()), Ok(m) => (1, m.why.join("; ")), Err(e) => (2, e.clone()) };
            keyed.insert(*id, ["maker", "some", "baked"][n]);
            // One frame is no movement, and neither are the states of a button.
            if line.frames.len() > 1 && book.sorts.get(id) != Some(&Sort::Button) {
                counts[n] += 1;
                if n > 0 { told[n - 1].push(format!("{}: {why}", called(*id))); }
            }
            if let Ok(m) = got { more.extend(m.more.iter().map(|s| format!("{}: {s}", called(*id)))); own.insert(*id, m.layers); }
        }
        for (says, all) in ["Only some layers have the maker's own keys. The others were worked out from the frames.", "The keys were worked out from the frames."].into_iter().zip(told) { for t in all { notes.add(KEYS, says, t); } }
        for m in more { notes.add(KEYS, "An ease or a slant that Strobe has no tween for became even tweens.", m); }
    }

    let mut scene = maker.scene(0, &title, own.remove(&0), &mut notes);
    scene.background = movie.header.background_color().map_or("#ffffff".into(), css);
    let mut made = vec![("scenes/main.scene.json".to_owned(), scene)];
    for (id, path) in &files { made.push((path.clone(), maker.scene(*id, names[id].place.rsplit('/').next().unwrap_or(""), own.remove(id), &mut notes))); }
    let mut used: BTreeMap<String, usize> = BTreeMap::new();
    for (path, s) in &made {
        s.check().map_err(|e| format!("{path} could not be made: {e}"))?;
        for f in s.clips().chain(s.art()).collect::<BTreeSet<_>>() { *used.entry(f.into()).or_default() += 1; }
    }

    let quote = |s: &str| if s.contains([',', '"', '\n', '\r']) { format!("\"{}\"", s.replace('"', "\"\"")) } else { s.to_owned() };
    let sheets = older.map(|o| {
        let mut to: HashMap<String, Link> = HashMap::new();
        for (id, name) in &links { if let Some(n) = names.get(id) { to.entry(name.clone()).or_insert(Link { id: *id, clip: n.place.clone() }); } }
        sheets(o, &to, &mut notes)
    });
    let (mut list, mut plain) = (format!("symbol,name,from,kind,file,frames,labels,used{}\n", if sheets.is_some() { ",script,keys" } else { "" }), BTreeMap::<Sort, usize>::new());
    for (id, sort) in &here {
        let line = book.lines.get(id);
        let (name, from, path) = match names.get(id) {
            Some(n) => (n.name.clone(), n.from, files[id].clone()),
            None => {
                let file = &book.movie.art[id].files[0];
                if !used.contains_key(file) {
                    if !book.hit.contains(id) { notes.add(LEFT, "A drawing stands nowhere, or is only a mask.", called(*id)); }
                    continue
                }
                *plain.entry(*sort).or_default() += 1;
                (called(*id), "number", file.clone())
            }
        };
        if book.pictured.contains(id) { notes.add(LEFT, "A drawing is filled with a picture. For now it is grey.", called(*id)); }
        let labels = line.map_or(String::new(), |l| l.labels.iter().map(|l| format!("{} {}", l.at, l.name)).collect::<Vec<_>>().join(", "));
        let script = sheets.as_ref().map_or(String::new(), |s| format!(",{},{}", quote(&s.of.get(id).map_or(String::new(), |f| f.join("; "))), keyed.get(id).unwrap_or(&"")));
        let _ = writeln!(list, "{id},{},{from},{},{},{},{},{}{script}", quote(&name), sort.word().to_lowercase(), quote(&path), line.map_or(1, |l| l.frames.len()), quote(&labels), used.get(&path).unwrap_or(&0));
    }

    let as3 = movie.header.is_action_script_3();
    if as3 { notes.add(SCRIPTS, "Scripts of ActionScript 3 are not read, so which clips stop, and where, is not known: they all play on.", "the whole game"); }
    if book.sounds > 0 { notes.add(LEFT, format!("Sounds: {}. They are left out for now.", book.sounds), "the whole game"); }
    let version = if as3 { 3 } else if head.version >= 7 || movie.tags.iter().any(|t| matches!(t, Tag::DoInitAction { .. })) { 2 } else { 1 };
    let first = format!("ActionScript {version}, Flash {}, {} frames a second, {} by {}, {} symbols", head.version, (rate * 100.0).round() / 100.0, stage[0], stage[1], book.sorts.len() + book.others.len());
    let count = |s: Sort| clips.iter().filter(|c| c.1 == s).count();
    let frames: usize = clips.iter().filter(|c| c.1 == Sort::Sprite).map(|c| book.lines[&c.0].frames.len()).sum();
    let still = |s: Sort| plain.get(&s).copied().unwrap_or(0);
    let mut kinds = vec![format!("Main timeline: {} frames", book.lines[&0].frames.len()), format!("Sprites: {} clips with {frames} frames", count(Sort::Sprite)), format!("Buttons: {} clips", count(Sort::Button))];
    for (word, s) in [("Drawings", Sort::Shape), ("Texts", Sort::Text)] { kinds.push(format!("{word}: {} clips, {} more drawn where they stand", count(s), still(s))); }
    kinds.push(format!("Shape tweens: {}", still(Sort::Morph)));
    let named = |from: &str| names.values().filter(|n| n.from == from).count();
    kinds.push(format!("Names: {} exported, {}{} from instances, {} only a number", named("export"), if older.is_some() { format!("{} from the .fla, ", named("fla")) } else { String::new() }, named("instance"), named("number")));
    if older.is_some() { kinds.push(agree::said(counts)); }
    if parts > 0 { kinds.push(format!("Flash's own components: {parts} symbols left out")); }
    if !book.others.is_empty() { kinds.push(format!("Changing texts, pictures and videos: {} left out", book.others.len())); }

    let mut about = String::from("This is material for making the game anew, not a copy that runs. `library.csv` lists every symbol with its number in the `.swf`, its file, and how many clips and scenes use it. One that nothing uses is placed by the old game's code.");
    if let Some(s) = &sheets { let _ = write!(about, "\n\n{}", s.about()); }
    let project = fresh(folder)?;
    let name = begin(&project, &title)?;
    for a in book.movie.art.values() { for (file, text) in a.files.iter().zip(&a.text).filter(|(f, _)| used.contains_key(*f)) { project.add(file, text)?; } }
    for (path, s) in &made { project.add(path, &s.to_text())?; }
    project.add("references/flash/library.csv", &list)?;
    project.add("references/flash/README.md", &report(&name, &first, &kinds, &notes, &about))?;
    for (path, text) in sheets.iter().flat_map(|s| &s.files) { project.add(&format!("{FOLDER}/{path}"), text)?; }

    println!("{first}");
    for k in &kinds { println!("  {k}"); }
    println!("  Notes: {} kinds, in {folder}/references/flash/README.md", notes.0.len());
    if let Some(s) = &sheets { println!("{}", s.says); }
    Ok(())
}

/// Writes the file that makes a folder a project. Gives the name it has in there.
pub fn begin(project: &Project, title: &str) -> Result<String, String> {
    let name: String = title.chars().filter(|c| !c.is_control() && !matches!(c, '"' | '\\')).collect();
    project.add("strobe.json", &format!("{{\"strobe\": 1, \"name\": \"{name}\"}}\n"))?;
    Ok(name)
}

/// The notes as a document: each once, with how often and the first places.
pub fn report(name: &str, first: &str, kinds: &[String], notes: &Notes, about: &str) -> String {
    let mut o = format!("# From {name}\n\n{first}.\n\n");
    for k in kinds { let _ = writeln!(o, "- {k}"); }
    let _ = write!(o, "{}{about}\n", if kinds.is_empty() { "" } else { "\n" });
    let mut group = "";
    for ((g, says), places) in &notes.0 {
        if *g != group { let _ = write!(o, "\n## {g}\n\n"); group = g; }
        // Names are the maker's own words, and must not turn into links or marks.
        let mut each: Vec<&String> = vec![];
        // Which movements are not the maker's own, and why, is told of every one.
        let most = if *g == KEYS { usize::MAX } else { 5 };
        for p in places { if !each.contains(&p) { each.push(p); } if each.len() > most { break } }
        let more = each.len() > most;
        let shown: Vec<String> = each.iter().take(most).map(|p| format!("`{}`", p.replace(['`', '\n', '\r'], "'"))).collect();
        let _ = writeln!(o, "- {says} {}: {}{}", if places.len() == 1 { "Once".into() } else { format!("{} times", places.len()) }, shown.join("; "), if more { "; and more" } else { "" });
    }
    o
}
