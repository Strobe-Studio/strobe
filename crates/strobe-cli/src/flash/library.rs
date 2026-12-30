//! What each symbol of a game is called and where it goes, the list of them all, and the notes.
use super::*;
use super::agree::{self, Boxes, Pairs};
use super::clips::{Book, Fit, Line, KEYS, LEFT, Maker, NAMES, Notes, SCRIPTS, Sort, sounds_on};
use super::media;
use super::scripts::{FOLDER, Link, Old, sheets};
use super::words;
use super::{choices::{self, Scripts, Want, Work}, names::{self, Table, Waits}};
use strobe_core::{scene_text, project::{FILE, FONT, STYLES, Together, file_name, usual_styles}};
use strobe_player::names::stem;
use strobe_player::{Letters, text::Style};

pub const LIST: &str = "references/flash/library.csv";
const MAIN: &str = "scenes/main.scene.yaml";

/// How the names of Flash's own components begin.
const COMPONENTS: &[&str] = &["UI", "Scroll", "Brdr", "__Packages.mx"];

/// Files that are taken. Capital letters do not tell two apart on every computer.
#[derive(Default)]
struct Shelf { taken: BTreeSet<String>, folders: HashMap<String, String> }
impl Shelf {
    /// The place of a clip in the library, without its ending. With folders, each dot in the name begins one.
    fn place(&mut self, name: &str, folders: bool) -> Option<String> { self.put(name, folders, None) }

    /// With a number, which tells two of one name apart.
    fn put(&mut self, name: &str, folders: bool, number: Option<u32>) -> Option<String> {
        let parts: Vec<String> = if folders { name.split('.').filter_map(|p| file_name(p).ok()).collect() } else { vec![file_name(name).ok()?] };
        let (last, before) = parts.split_last()?;
        let mut at = "library".to_owned();
        for f in before {
            // Projects do not look into folders of these names.
            let next = format!("{at}/{f}{}", if matches!(f.as_str(), "target" | "node_modules") { "_" } else { "" });
            at = self.folders.entry(next.to_lowercase()).or_insert(next).clone();
        }
        (1..).map(|n| {
            let end = match (n, number) { (1, _) => String::new(), (2, Some(o)) => format!("-{o}"), (_, Some(o)) => format!("-{o} {n}"), _ => format!(" {n}") };
            format!("{at}/{}{end}", last.chars().take(80 - end.len()).collect::<String>())
        }).find(|p| self.taken.insert(p.to_lowercase()))
    }
}

struct Name { name: String, from: &'static str, place: String }

/// Brings in everything a game is made of: each symbol as a clip, also those that only code uses.
/// `older` is the .fla it was made from: it has the scripts and the maker's keys, and the project is called after it.
/// `more` are folders with old scripts, which only say what is chosen.
pub fn game(file: &str, folder: &str, components: bool, older: Option<&Old>, more: &[String]) -> Result<String, String> {
    let buf = unpack(file)?;
    let movie = swf::parse_swf(&buf).map_err(|e| format!("The animation is damaged: {e}"))?;
    let mut notes = Notes::default();
    let mut scripts = Scripts::default();
    for f in more { scripts.folder(f)?; }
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
    // Sounds have names too, and they are not symbols. An ActionScript 3 class names the sound by its name.
    let mut sound_names: BTreeMap<u16, String> = BTreeMap::new();
    let mut sound_classes: BTreeMap<String, u16> = BTreeMap::new();
    for t in &movie.tags {
        match t {
            Tag::ExportAssets(all) => for e in all { sound_names.entry(e.id).or_insert_with(|| words(e.name)); },
            Tag::SymbolClass(all) => for l in all { sound_classes.entry(words(l.class_name)).or_insert(l.id); },
            _ => {}
        }
    }
    sound_names.retain(|id, _| book.sounds.contains_key(id));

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
    // What has no pair is looked up by its words, among the symbols that have none either.
    let paired: BTreeSet<u32> = pairs.of.values().filter_map(|p| p.symbol).collect();
    let left: Vec<u16> = here.iter().filter(|(id, s)| *s == Sort::Sprite && !pairs.of.contains_key(id)).map(|c| c.0).collect();
    let symbols: Vec<_> = older.iter().flat_map(|o| &o.fla.streams).filter(|s| !s.scene && s.listed.is_some() && !paired.contains(&s.number)).collect();
    let mut heard = names::told(&book, &left, &symbols);
    for (id, all) in &pairs.twice { heard.insert(*id, names::Told { maybe: all.iter().cloned().collect(), why: "stands where both do".into(), symbol: None }); }
    let symbol = |id: &u16| -> Option<(u32, String)> {
        let pair = pairs.of.get(id).filter(|_| *id != 0).and_then(|p| Some((p.symbol?, lines.get(&p.symbol)?.name.clone())));
        pair.or_else(|| heard.get(id)?.symbol.clone()).filter(|n| !n.1.trim().is_empty())
    };

    // --- Names. The surest ones choose first.
    let (mut shelf, mut names) = (Shelf::default(), BTreeMap::<u16, Name>::new());
    for (id, _) in &clips {
        if let Some(n) = exported.get(id) && let Some(place) = shelf.place(n, true) { names.insert(*id, Name { name: n.clone(), from: "export", place }); }
    }
    for (id, _) in &clips {
        if !names.contains_key(id) && let Some((number, n)) = symbol(id) && let Some(place) = shelf.put(&n, false, Some(number)) { names.insert(*id, Name { name: n, from: "fla", place }); }
    }
    for (id, _) in &clips {
        let one = own.get(id).filter(|n| n.len() == 1).and_then(|n| n.first().copied().flatten());
        if !names.contains_key(id) && let Some(n) = one && let Some(place) = shelf.place(n, false) { names.insert(*id, Name { name: n.into(), from: "instance", place }); }
    }
    for (id, sort) in &clips {
        let name = format!("{} {id}", sort.word());
        if !names.contains_key(id) && let Some(place) = shelf.place(&name, false) { names.insert(*id, Name { name, from: "number", place }); }
    }
    let files: BTreeMap<u16, String> = names.iter().map(|(id, n)| (*id, format!("{}.clip.yaml", n.place))).collect();
    let called = |id: u16| -> String {
        if id == 0 { return "main".into() }
        if let Some(n) = names.get(&id) { return n.place.trim_start_matches("library/").into() }
        exported.get(&id).cloned().unwrap_or_else(|| format!("{} {id}", book.sorts.get(&id).map_or("Symbol", |s| s.word())))
    };

    for (id, n) in names.iter().filter(|n| n.1.from == "fla") {
        let place = n.place.trim_start_matches("library/");
        match pairs.of.get(id) {
            Some(p) => notes.add(NAMES, "Named after its symbol in the .fla, which was found by where it stands.", format!("{place}: {}", p.how)),
            None => notes.add(NAMES, "Named after its symbol in the .fla, which was found by its words.", format!("{place}: {}", heard.get(id).map_or("", |t| &t.why))),
        }
    }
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

    // --- Sounds. Each DefineSound as a file of its own, and each StartSound a call on its clip.
    let mut calls: BTreeMap<u16, String> = BTreeMap::new();
    let mut rows: Vec<(u16, String, String, &'static str)> = vec![];
    let mut writes: Vec<(String, Vec<u8>)> = vec![];
    let mut taken: BTreeSet<String> = BTreeSet::new();
    for (id, sound) in &book.sounds {
        let file = match media::file(sound) {
            Ok(f) => f,
            Err(why) => { notes.add(LEFT, format!("A sound could not be brought in: {why}."), format!("sound-{id}")); continue }
        };
        // A sound with no name is called after its number in the file.
        let base = sound_names.get(id).and_then(|n| file_name(n).ok()).unwrap_or_else(|| format!("sound-{id}"));
        // The game knows sounds by one name, over audio/ and music/ alike, so names do not clash.
        let mut name = base.clone();
        if !taken.insert(name.to_lowercase()) { for n in 2.. { name = format!("{base} {n}"); if taken.insert(name.to_lowercase()) { break } } }
        // A sound over 20 seconds is a song, and songs belong in music/.
        let folder = if file.seconds > 20.0 { "music" } else { "audio" };
        let path = format!("{folder}/{name}.{}", file.end);
        writes.push((path.clone(), file.bytes));
        calls.insert(*id, name.clone());
        rows.push((*id, name, path, if sound_names.contains_key(id) { "export" } else { "number" }));
    }

    let mut scene = maker.scene(0, &title, own.remove(&0), &mut notes);
    scene.background = movie.header.background_color().map_or("#ffffff".into(), css);
    sounds_on(&mut scene, &book.lines[&0], &calls, &sound_classes, "main", &mut notes);
    let mut made = vec![(MAIN.to_owned(), scene)];
    for (id, path) in &files { let mut scene = maker.scene(*id, names[id].place.rsplit('/').next().unwrap_or(""), own.remove(id), &mut notes); sounds_on(&mut scene, book.lines.get(id).unwrap_or(&Line::default()), &calls, &sound_classes, &called(*id), &mut notes); made.push((path.clone(), scene)); }

    let sheets = older.map(|o| {
        let link = |id: &u16| names.get(id).map(|n| Link { id: *id, clip: n.place.clone() });
        let mut to: HashMap<String, Link> = HashMap::new();
        for (id, name) in &links { if let Some(l) = link(id) { to.entry(name.clone()).or_insert(l); } }
        let known: HashMap<u32, Link> = names.keys().filter_map(|id| Some((pairs.of.get(id).and_then(|p| p.symbol).or_else(|| Some(heard.get(id)?.symbol.as_ref()?.0))?, link(id)?))).collect();
        sheets(o, &to, &known, &mut notes)
    });

    // --- Frames that are a choice
    if let Some(s) = &sheets {
        let of: HashMap<&str, &str> = s.of.iter().flat_map(|(id, all)| all.iter().filter_map(|f| Some((f.strip_prefix(FOLDER)?.trim_start_matches('/'), files.get(id)?.as_str())))).collect();
        for (path, text) in s.files.iter().filter(|f| is_sheet(&f.0)) { scripts.sheet(text, of.get(path.as_str()).copied()); }
    }
    let sure: HashMap<&str, String> = names.iter().filter(|n| n.1.from != "number").map(|(id, n)| (files[id].as_str(), last(&n.place).to_owned())).collect();
    let named = |f: &str| sure.get(f).cloned();
    let mut scenes: choices::Files = made.into_iter().collect();
    let found = choices::find(&book, &files, &scenes, &scripts, &named);
    let wants: Vec<Want> = found.iter().filter(|f| f.sure).map(|f| Want { clip: f.clip.clone(), options: vec![], word: String::new() }).collect();
    let open = files.iter().filter(|(id, _)| exported.contains_key(id)).map(|f| f.1.clone()).collect();
    let looks = Work::new(&mut scenes, &scripts, &named, open).make(&wants)?;
    let made = scenes;

    let mut used: BTreeMap<String, usize> = BTreeMap::new();
    for (path, s) in &made {
        s.check().map_err(|e| format!("{path} could not be made: {e}"))?;
        for f in s.clips().chain(s.art()).collect::<BTreeSet<_>>() { *used.entry(f.into()).or_default() += 1; }
    }

    let quote = |s: &str| if s.contains([',', '"', '\n', '\r']) { format!("\"{}\"", s.replace('"', "\"\"")) } else { s.to_owned() };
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
        let _ = writeln!(list, "{id},{},{from},{},{},{},{},{}{script}", quote(&name), sort.word().to_lowercase(), quote(&path), quote(&looks.get(&path).cloned().unwrap_or_else(|| line.map_or(1, |l| l.frames.len()).to_string())), quote(&labels), used.get(&path).unwrap_or(&0));
    }

    for (id, name, path, from) in &rows { let _ = writeln!(list, "{id},{},{from},sound,{},,,0", quote(name), quote(path)); }

    let as3 = movie.header.is_action_script_3();
    if as3 { notes.add(SCRIPTS, "Scripts of ActionScript 3 are not read, so which clips stop, and where, is not known: they all play on.", "the whole game"); }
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

    let mut about = String::from("This is material for making the game anew, not a copy that runs. `library.csv` lists every symbol and sound with its number in the `.swf`, its file, and how many clips and scenes use it. One that nothing uses is placed by the old game's code.");
    about += "\n\n`names.csv` lists what each clip is called and how that is known. Write a name into the column `name`, with `/` for folders, and `strobe import-swf --again <this project>` gives the clip that name everywhere. `pictures/names.png` shows the clips that have only a number.";
    if !found.is_empty() { about += "\n\n`choices.csv` lists clips whose frames are looks to choose from. The ones with `yes` have one frame and a setting. Change `choice` to `yes` or `no`, give the `options` other names, or write one word under `setting` for clips that are chosen together, such as clothes for body and arms. `--again` follows this list too."; }
    if let Some(s) = &sheets { let _ = write!(about, "\n\n{}", s.about()); }
    let project = fresh(folder)?;
    let name = begin(&project, &title)?;
    // The sounds, as files of their own.
    let root = Path::new(folder);
    for (path, bytes) in &writes { std::fs::create_dir_all(root.join(path.rsplit_once('/').map_or("", |(d, _)| d))).and_then(|()| std::fs::write(root.join(path), bytes)).map_err(|e| format!("{path}: {e}"))?; }
    for a in book.movie.art.values() { for (file, text) in a.files.iter().zip(&a.text).filter(|(f, _)| used.contains_key(*f)) { project.add(file, text)?; } }
    for (path, s) in &made { project.add(path, &scene_text::write(path, s, &Default::default()))?; }
    // A style for each font the changing texts used, named after the font. The .swf's font files are
    // left out, so until the maker puts one there each style is the Inter every new project begins
    // with; that Inter is laid down here too, because a style that names a font that is not there
    // would not check. With no changing text naming a font, no styles file is made and the texts keep
    // the usual style of any project.
    let fonts: BTreeSet<String> = book.texts.values().filter_map(words::style).collect();
    if !fonts.is_empty() {
        let mut styles = match project.styles() { Ok(Some((s, _))) => s, _ => usual_styles() };
        for name in &fonts {
            if styles.find(name).is_none() {
                styles.list.push(Style { name: name.clone(), letters: Letters { font: Some(FONT.0.to_owned()), ..Default::default() }, sets: vec![], chars: String::new() });
            }
        }
        let font = root.join(FONT.0);
        if !font.exists() { std::fs::create_dir_all(font.parent().unwrap_or(root)).map_err(|e| e.to_string())?; std::fs::write(&font, FONT.1).map_err(|e| format!("{}: {e}", FONT.0))?; }
        project.write(STYLES, &styles.to_text(), None)?;
    }
    project.add(LIST, &list)?;
    let mut table = Table::new("symbol,file,name,from,maybe,why");
    for (id, n) in &names {
        let t = heard.get(id);
        let why = match (n.from, pairs.of.get(id)) { ("export", _) => format!("exported as {}", n.name), ("fla", Some(p)) => p.place.clone(), ("instance", _) => "all its instances have this name".into(), _ => t.map_or(String::new(), |t| t.why.clone()) };
        let maybe = t.filter(|_| matches!(n.from, "number" | "instance")).map_or(String::new(), |t| names::either(&t.maybe));
        table.add([id.to_string(), files[id].clone(), if n.from == "number" { String::new() } else { n.place.trim_start_matches("library/").into() }, n.from.into(), maybe, why]);
    }
    project.add(names::LIST, &table.to_text())?;
    if !found.is_empty() { project.add(choices::LIST, &choices::list(&found).to_text())?; }
    project.add("references/flash/README.md", &report(&name, &first, &kinds, &notes, &about))?;
    for (path, text) in sheets.iter().flat_map(|s| &s.files) { project.add(&format!("{FOLDER}/{path}"), text)?; }

    let waits: Vec<Waits> = names.iter().filter(|n| n.1.from == "number").map(|(id, _)| { let s = &made[&files[id]]; Waits { number: *id, maybe: heard.get(id).map_or(vec![], |t| t.maybe.clone()), file: files[id].clone(), size: s.size, frames: s.length } }).collect();
    let picture = names::picture(&project, &waits);

    let mut lines = vec![first];
    lines.extend(kinds.iter().map(|k| format!("  {k}")));
    lines.push(format!("  Notes: {} kinds, in {folder}/references/flash/README.md", notes.0.len()));
    // A computer without a graphics card can bring in a game all the same.
    if let Err(e) = picture { lines.push(format!("  The picture of the clips without a name could not be made. {e}")); }
    lines.extend(choices::says(&found));
    lines.extend(sheets.map(|s| s.says));
    Ok(lines.join("\n"))
}

/// Whether a file of scripts says what the game does. What an earlier save left does not.
fn is_sheet(sheet: &str) -> bool { sheet.ends_with(".as") && !sheet.starts_with("left-over/") }
fn last(place: &str) -> &str { place.rsplit('/').next().unwrap_or(place) }

/// Follows the lists of names and choices in a project that was imported before, and touches nothing else.
pub fn again(folder: &str, more: &[String]) -> Result<String, String> {
    let project = crate::around(Path::new(folder))?;
    let mut all = Together::read(&project)?;
    let list = all.text(names::LIST)?.ok_or(format!("{folder} has no {}. Import the game with this version of Strobe first, into a new folder.", names::LIST))?;
    let mut list = Table::read(names::LIST, &list, &["symbol", "file", "name", "from", "why"])?;
    let mut table = all.text(LIST)?.map(|t| Table::read(LIST, &t, &["symbol", "name", "from", "file", "frames"])).transpose()?;

    // --- Names
    let moves = names::asked(&list, |f| all.scenes.contains_key(f))?;
    all.rename(&moves)?;
    for i in 0..list.rows.len() {
        let Some(to) = moves.get(list.get(i, "file")).cloned() else { continue };
        let (symbol, name) = (list.get(i, "symbol").to_owned(), list.get(i, "name").to_owned());
        list.set(i, "file", to.as_str());
        list.set(i, "from", "maker");
        if let Some(t) = &mut table && let Some(r) = (0..t.rows.len()).find(|r| t.get(*r, "symbol") == symbol) { t.set(r, "name", name); t.set(r, "from", "maker"); t.set(r, "file", to); }
    }

    // --- The scripts, and whose they are
    let mut sheets: BTreeMap<String, String> = BTreeMap::new();
    for f in project.files() { if f.path.strip_prefix(FOLDER).is_some_and(|p| is_sheet(p.trim_start_matches('/'))) { sheets.insert(f.path.clone(), project.read(&f.path)?.0); } }
    let mut of: HashMap<String, String> = HashMap::new();
    if let Some(t) = table.as_mut().filter(|t| t.head.iter().any(|h| h == "script")) {
        for r in 0..t.rows.len() { for s in t.get(r, "script").split("; ").filter(|s| !s.is_empty()) { of.insert(s.into(), t.get(r, "file").into()); } }
        for r in 0..t.rows.len() {
            if t.get(r, "from") != "maker" || !t.get(r, "script").is_empty() { continue }
            // The maker says which symbol it is by giving the clip its name.
            let start = format!("// Symbol \"{}\"", last(t.get(r, "name")));
            let mut fit = sheets.iter().filter(|(p, text)| !of.contains_key(*p) && text.strip_prefix(&start).is_some_and(|t| t.starts_with(['.', ','])));
            if let (Some((p, _)), None) = (fit.next(), fit.next()) { of.insert(p.clone(), t.get(r, "file").into()); let p = p.clone(); t.set(r, "script", p); }
        }
        for (path, clip) in &of {
            let Some(text) = sheets.get(path) else { continue };
            let new = headed(text, stem(clip));
            if new != *text && all.text(path)?.is_some() { all.texts.insert(path.clone(), new); }
        }
    }

    // --- Choices
    let mut scripts = Scripts::default();
    for (path, text) in &sheets { scripts.sheet(text, of.get(path).map(String::as_str)); }
    for f in more { scripts.folder(f)?; }
    let (mut new, mut back) = (0, 0);
    if let Some(text) = all.text(choices::LIST)? {
        let mut rows = Table::read(choices::LIST, &text, &["clip", "choice", "setting", "options"])?;
        let sure: HashMap<String, String> = (0..list.rows.len()).filter(|i| list.get(*i, "from") != "number").map(|i| (list.get(i, "file").to_owned(), stem(last(list.get(i, "file"))).to_owned())).collect();
        let named = |f: &str| sure.get(f).cloned();
        let open = (0..list.rows.len()).filter(|i| list.get(*i, "why").starts_with("exported as ")).map(|i| list.get(i, "file").to_owned()).collect();
        let mut work = Work::new(&mut all.scenes, &scripts, &named, open);
        let bad = |line: usize, e: String| format!("{}, line {line}: {e}.", choices::LIST);
        let (mut make, mut call, mut undo) = (vec![], vec![], vec![]);
        for i in 0..rows.rows.len() {
            let line = rows.rows[i].0;
            if let Some(to) = moves.get(rows.get(i, "clip")).cloned() { rows.set(i, "clip", to); }
            let want = Want { clip: rows.get(i, "clip").into(), options: choices::split(rows.get(i, "options")), word: rows.get(i, "setting").into() };
            if !want.word.is_empty() && !choices::fits(&want.word) { return Err(bad(line, format!("\"{}\" cannot be the name of a setting. Use letters, digits and _, and no word that every clip has", want.word))) }
            match (rows.get(i, "choice").to_lowercase().as_str(), work.is_choice(&want.clip)) {
                ("yes", _) if !work.files.contains_key(&want.clip) => return Err(bad(line, format!("there is no {}", want.clip))),
                ("yes", false) => if make.iter().any(|(_, w): &(usize, Want)| w.clip == want.clip) { return Err(bad(line, format!("{} is in the list twice", want.clip))) } else { make.push((i, want)) },
                ("yes", true) => call.push((i, want)),
                ("no", true) => undo.push(want.clip),
                ("no" | "unsure" | "", _) => {}
                (other, _) => return Err(bad(line, format!("the choice is \"{other}\", and it has to be yes, no or unsure"))),
            }
        }
        let row = |t: &Table, clip: &str| (0..t.rows.len()).find(|r| t.get(*r, "file") == clip);
        let say = |e: String| format!("{}: {e}.", choices::LIST);
        back = undo.len();
        for clip in undo {
            let cell = table.as_ref().and_then(|t| Some(t.get(row(t, &clip)?, "frames").to_owned())).unwrap_or_default();
            let long = work.undo(&clip, &cell).map_err(say)?;
            if let Some(t) = &mut table && let Some(r) = row(t, &clip) { t.set(r, "frames", long.to_string()); }
        }
        let (at, call): (Vec<usize>, Vec<Want>) = call.into_iter().unzip();
        let before: Vec<_> = call.iter().map(|w| work.options(&w.clip).unwrap_or_default()).collect();
        work.call(&call).map_err(say)?;
        for ((i, w), before) in at.into_iter().zip(&call).zip(before) {
            if !w.word.is_empty() { work.join(&w.clip, &w.word).map_err(|e| bad(rows.rows[i].0, e))?; }
            if work.options(&w.clip).is_some_and(|o| o != before) && let Some(t) = &mut table && let Some(r) = row(t, &w.clip) && let Some(cell) = work.again(&w.clip, t.get(r, "frames"), &before) { t.set(r, "frames", cell); }
        }
        let (at, make): (Vec<usize>, Vec<Want>) = make.into_iter().unzip();
        new = make.len();
        let frames = work.make(&make).map_err(say)?;
        for (i, w) in at.into_iter().zip(&make) {
            if w.options.is_empty() && let Some(o) = work.options(&w.clip) { rows.set(i, "options", o.join(" / ")); }
            if let Some(t) = &mut table && let Some(r) = row(t, &w.clip) && let Some(cell) = frames.get(&w.clip) { t.set(r, "frames", cell.clone()); }
        }
        keep(&mut all, choices::LIST, &rows)?;
    }
    keep(&mut all, names::LIST, &list)?;
    if let Some(t) = &table { keep(&mut all, LIST, t)?; }
    let changed = all.write()?;
    let many = |n: usize, one: &str, more: &str| format!("{n} {}", if n == 1 { one } else { more });
    let mut says = vec![];
    if !moves.is_empty() { says.push(many(moves.len(), "clip has a new name.", "clips have new names.")); }
    if new > 0 { says.push(many(new, "clip became a choice.", "clips became choices.")); }
    if back > 0 { says.push(many(back, "clip got its frames back.", "clips got their frames back.")); }
    if changed.is_empty() { says = vec!["The project is as the lists say. Nothing was changed.".into()]; } else { says.push(format!("{} written.", many(changed.len(), "file was", "files were"))); }
    Ok(says.join(" "))
}

/// Puts a list back, when something in it is new. Otherwise it stays letter by letter as somebody wrote it.
fn keep(all: &mut Together, path: &str, table: &Table) -> Result<(), String> {
    let Some(old) = all.texts.get(path) else { return Ok(()) };
    let was = Table::read(path, old, &[])?;
    let cells = |t: &Table| t.rows.iter().map(|r| r.1.clone()).collect::<Vec<_>>();
    if cells(&was) != cells(table) { all.texts.insert(path.into(), table.to_text()); }
    Ok(())
}

/// The scripts of a symbol, with the clip in the first line that it belongs to.
fn headed(text: &str, clip: &str) -> String {
    let (first, rest) = text.split_once('\n').unwrap_or((text, ""));
    // `// Symbol "walk", clip library/walk. 3 scripts, in the order of the frames.`
    let Some((name, after)) = first.rsplit_once(". ") else { return text.into() };
    let name = name.rfind("\", clip ").map_or(name, |i| &name[..=i]);
    if !name.ends_with('"') { return text.into() }
    format!("{name}, clip {clip}. {after}\n{rest}")
}

/// Writes the file that makes a folder a project. Gives the name it has in there.
pub fn begin(project: &Project, title: &str) -> Result<String, String> {
    let name: String = title.chars().filter(|c| !c.is_control() && !matches!(c, '"' | '\\')).collect();
    project.add(FILE, &Project::starter(&name))?;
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
