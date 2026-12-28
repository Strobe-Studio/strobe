//! `strobe import-fla old.fla <folder>`, on small files of before Flash CS5 made here.
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{Duration, Instant};
use swf::{Fixed8, SwfStr, Tag, Twips};

// The reader by itself, for thousands of damaged files.
#[allow(dead_code)]
#[path = "../src/flash/older.rs"]
mod older;

// --- Making a file --------------------------------------------------------------------

/// A string as Flash writes it, with each of its three lengths.
fn string(s: &str) -> Vec<u8> {
    let letters: Vec<u16> = s.encode_utf16().collect();
    let mut b = vec![0xFF, 0xFE, 0xFF];
    match letters.len() {
        n @ 0..0xFF => b.push(n as u8),
        n @ 0xFF..0xFFFF => { b.push(0xFF); b.extend((n as u16).to_le_bytes()); }
        n => { b.extend([0xFF; 3]); b.extend((n as u32).to_le_bytes()); }
    }
    b.extend(letters.iter().flat_map(|l| l.to_le_bytes()));
    b
}
/// Bytes that mean nothing.
const NOISE: &[u8] = &[0x03, 0x80, 0x05, 0x00, 0x1D, 0x01, 0x00, 0xFF, 0xFF, 0x3F, 0x41, 0x00, 0xFE, 0xFF];

/// What stands in a timeline.
enum Bit<'a> { Frame(&'a str), Text(&'a str), Raw(&'a [u8]) }
use Bit::{Frame, Raw, Text};
fn line(bits: &[Bit]) -> Vec<u8> {
    let mut b = NOISE.to_vec();
    for bit in bits {
        match bit {
            Frame(s) => { b.extend(string(s)); b.extend([0; 20]); b.extend(string("")); }
            Text(s) => b.extend(string(s)),
            Raw(r) => b.extend(*r),
        }
        b.extend(NOISE);
    }
    b.extend(string("Layer 1"));
    b.extend(NOISE);
    b
}

/// An entry of the library's list: the stream, the name, and the strings after it.
fn entry(stream: &str, name: &str, near: &[&str]) -> Vec<u8> {
    let mut b = NOISE.to_vec();
    b.push(stream.len() as u8);
    b.extend(stream.encode_utf16().flat_map(|l| l.to_le_bytes()));
    b.extend(NOISE);
    for s in [&[name], near].concat() { b.extend(string(s)); b.extend(NOISE); }
    b
}

fn fla(streams: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let mut f = cfb::CompoundFile::create(Cursor::new(vec![])).unwrap();
    for (name, bytes) in streams { f.create_stream(name).unwrap().write_all(bytes).unwrap(); }
    f.flush().unwrap();
    f.into_inner().into_inner()
}

/// A movie of empty sprites with these exported names.
fn movie(names: &[(u16, &'static str)]) -> Vec<u8> {
    let mut tags: Vec<Tag> = names.iter().map(|(id, _)| Tag::DefineSprite(swf::Sprite { id: *id, num_frames: 1, tags: vec![Tag::ShowFrame] })).collect();
    tags.push(Tag::ExportAssets(names.iter().map(|(id, n)| swf::ExportedAsset { id: *id, name: SwfStr::from_utf8_str(n) }).collect()));
    tags.push(Tag::ShowFrame);
    let [zero, w, h] = [0.0, 550.0, 400.0].map(Twips::from_pixels);
    let head = swf::Header { compression: swf::Compression::None, version: 8, stage_size: swf::Rectangle { x_min: zero, y_min: zero, x_max: w, y_max: h }, frame_rate: Fixed8::from_f32(24.0), num_frames: 1 };
    let mut out = vec![];
    swf::write_swf(&head, &tags, &mut out).unwrap();
    out
}

// --- Bringing it in -------------------------------------------------------------------

struct Got { dir: PathBuf, says: String }
impl Drop for Got { fn drop(&mut self) { if !std::thread::panicking() { let _ = std::fs::remove_dir_all(&self.dir); } } }
fn strobe(args: &[&str]) -> Output { Command::new(env!("CARGO_BIN_EXE_strobe")).args(args).output().unwrap() }
fn text(b: &[u8]) -> String { String::from_utf8_lossy(b).into_owned() }
fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("strobe-fla-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn import(name: &str, data: &[u8], swf: Option<Vec<u8>>) -> Got {
    let dir = folder(name);
    let at = |n: &str| dir.join(n).to_str().unwrap().to_owned();
    std::fs::write(at("old_game.fla"), data).unwrap();
    let (file, made, movie) = (at("old_game.fla"), at("made"), at("game.swf"));
    let mut args = vec!["import-fla", &file, &made];
    if let Some(s) = swf { std::fs::write(&movie, s).unwrap(); args.extend(["--swf", &movie]); }
    let r = strobe(&args);
    assert_eq!(r.status.code(), Some(0), "{}", text(&r.stderr));
    assert!(std::fs::read(&file).unwrap() == data, "the .fla was changed");
    let check = strobe(&["check", &made]);
    assert_eq!((check.status.code(), text(&check.stdout)), (Some(0), String::new()));
    Got { dir, says: text(&r.stdout) }
}
fn refused(name: &str, data: &[u8]) -> String {
    let dir = folder(name);
    std::fs::write(dir.join("a.fla"), data).unwrap();
    let r = strobe(&["import-fla", dir.join("a.fla").to_str().unwrap(), dir.join("made").to_str().unwrap()]);
    assert_eq!(r.status.code(), Some(1));
    assert!(!dir.join("made").exists());
    std::fs::remove_dir_all(dir).unwrap();
    text(&r.stderr).trim_end().to_owned()
}

impl Got {
    fn made(&self) -> PathBuf { self.dir.join("made") }
    fn read(&self, path: &str) -> String { std::fs::read_to_string(self.made().join(path)).unwrap_or_else(|e| panic!("{path}: {e}")) }
    fn script(&self, path: &str) -> String { self.read(&format!("references/flash/scripts/{path}")) }
    /// The files of scripts, by their places.
    fn files(&self) -> Vec<String> {
        fn go(at: &Path, root: &Path, out: &mut Vec<String>) {
            let Ok(all) = std::fs::read_dir(at) else { return };
            for e in all.map(|e| e.unwrap().path()) { if e.is_dir() { go(&e, root, out) } else { out.push(e.strip_prefix(root).unwrap().to_str().unwrap().replace('\\', "/")) } }
        }
        let root = self.made().join("references/flash/scripts");
        let mut out = vec![];
        go(&root, &root, &mut out);
        out.sort();
        out
    }
    fn last(&self) -> &str { self.says.lines().last().unwrap() }
}

// --- The tests ------------------------------------------------------------------------

#[test]
fn every_length_comes_out_letter_by_letter() {
    let middle = format!("// Größe\n{}", "\tspeed += 1; // はやい 😀\n".repeat(12));
    let long: String = "trace(\"é\");\n".chars().cycle().take(70_000).collect();
    assert!((255..65_535).contains(&middle.encode_utf16().count()) && long.encode_utf16().count() == 70_000);
    for (i, s) in ["play;", &middle, &long, &"x".repeat(254), &"y".repeat(255), &"z".repeat(65_535)].into_iter().enumerate() {
        let g = import(&format!("length-{i}"), &fla(&[("Contents", entry("S 1 1230000000", "one", &[])), ("S 1 1230000000", line(&[Frame(s)]))]), None);
        let want = format!("// Symbol \"one\". 1 script, in the order of the file.\n// The frames they stood on are not known.\n\n// ---- 1 of 1, on a frame\n{s}{}", if s.ends_with('\n') { "" } else { "\n" });
        assert!(g.script("library/one.as") == want, "script {i} differs");
    }
}

#[test]
fn a_mark_without_a_string_is_passed_over() {
    // One claims more letters than there are, one holds half of a pair, one mark follows another.
    let half = [0xFF, 0xFE, 0xFF, 2, 0x00, 0xD8, 0x41, 0x00];
    let s = line(&[Raw(&[0xFF, 0xFE, 0xFF, 0xFF, 0xFF, 0xFF, 0xF0, 0xFF, 0xFF, 0x7F]), Raw(&[0xFF, 0xFE, 0xFF, 0xFF, 0xF0, 0xFF]), Raw(&half), Raw(&[0xFF, 0xFE]), Frame("stop();")]);
    let g = import("marks", &fla(&[("Contents", entry("S 1 1230000000", "one", &[])), ("S 1 1230000000", s)]), None);
    assert!(g.script("library/one.as").ends_with("// ---- 1 of 1, on a frame\nstop();\n"));
    // A mark inside a string belongs to the string.
    let inside = "a\u{FEFF}\u{01FF}b";
    let b = [string(inside), string("next")].concat();
    assert_eq!(older::strings(&b).iter().map(|t| t.text.as_str()).collect::<Vec<_>>(), [inside, "next"]);
}

#[test]
fn only_what_stands_like_a_script_is_one() {
    let g = import("kinds", &fla(&[
        ("Contents", [entry("P 1 1230000000", "Scene 1", &[]), entry("S 7 1230000000", "door", &[]), string("intrinsic class mx.controls.Button { function secret(); }"), string("on (press) { secret(); }")].concat()),
        ("P 1 1230000000", line(&[Frame("var a = 1;\r\nstop();\r"), Text("function follows form")])),
        ("S 7 1230000000", line(&[Text("// opens\n/* twice */ on (release) {\n}"), Text("function follows form"), Text("onClipEvent(load) {}"), Frame("stop();"), Text("only (once)"), Frame(""), Frame("stop();")])),
        ("M 3 1230000000", line(&[Frame("secret();")])),
    ]), None);
    assert_eq!(g.files(), ["library/door.as", "scenes/Scene 1.as", "unsure.txt"]);
    assert_eq!(g.script("scenes/Scene 1.as"), "// Scene \"Scene 1\". 1 script, in the order of the file.\n// The frames they stood on are not known.\n\n// ---- 1 of 1, on a frame\nvar a = 1;\nstop();\n");
    assert_eq!(g.script("library/door.as"), "// Symbol \"door\". 3 scripts, in the order of the file.\n// The frames they stood on are not known.\n
// ---- 1 of 3, on a button or an instance\n// opens\n/* twice */ on (release) {\n}\n
// ---- 2 of 3, on a button or an instance\nonClipEvent(load) {}\n
// ---- 3 of 3, on a frame, 2 times\nstop();\n");
    let unsure = g.script("unsure.txt");
    assert!(unsure.ends_with("\n==== 1 of 1, in scene \"Scene 1\" (P-1), symbol \"door\" (S-7)\nfunction follows form\n"), "{unsure}");
    assert_eq!(g.last(), "Scripts: 4 from 1 symbol and 1 scene, 7 lines.");
    // Flash's own components are nowhere, and neither is what stands beside a sound.
    for f in g.files() { assert!(!g.script(&f).contains("secret") && !g.script(&f).contains("intrinsic"), "{f}"); }
    assert!(!g.read("references/flash/README.md").contains("secret") && !g.says.contains("secret"));
}

#[test]
fn what_an_earlier_save_left_is_kept_only_when_it_differs() {
    let g = import("left-over", &fla(&[
        ("Contents", entry("S 1 1230000000", "one", &[])),
        ("S 1 1230000000", line(&[Frame("a();\nb();")])),
        ("S 86 1230000000", line(&[Frame("a();\r\nb();")])),
        ("S 87 1230000000", line(&[Frame("a();\nb();"), Frame("lost();")])),
    ]), None);
    assert_eq!(g.files(), ["left-over/S-87.as", "library/one.as"]);
    let left = g.script("left-over/S-87.as");
    assert!(left.starts_with("// Symbol 87, left behind by an earlier save.") && left.ends_with("// ---- 1 of 1, on a frame\nlost();\n") && !left.contains("a();"), "{left}");
    assert_eq!(g.last(), "Scripts: 1 from 1 symbol, 2 lines. 1 more from an earlier save is in left-over.");
}

#[test]
fn a_script_belongs_to_the_clip_with_its_linkage_name() {
    let s = |t: &str| line(&[Frame(t)]);
    let far: Vec<&str> = (0..12).map(|_| "x").chain(["Tree"]).collect();
    let data = fla(&[
        ("Contents", [
            entry("S 5 1230000000", "walk", &["", "units.Soldier"]), entry("S 12 1230000000", "Walk", &["", "not.There"]),
            // Its name is like that of an export, but nothing says that it is the same.
            entry("S 13 1230000000", "Tree", &[]), entry("S 14 1230000000", "far", &far), entry("S 15 1230000000", "a/b: \"c\"", &["Rock, big"]), entry("S 16 1230000000", "", &[]),
        ].concat()),
        ("S 5 1230000000", s("five();")), ("S 12 1230000000", s("twelve();")), ("S 13 1230000000", s("thirteen();")), ("S 14 1230000000", s("fourteen();")), ("S 15 1230000000", s("fifteen();")), ("S 16 1230000000", s("sixteen();")),
    ]);
    let g = import("links", &data, Some(movie(&[(1, "units.Soldier"), (2, "Tree"), (3, "Rock, big")])));
    assert_eq!(g.files(), ["library/Symbol 16.as", "library/Tree.as", "library/Walk-12.as", "library/ab c.as", "library/far.as", "library/walk.as"]);
    assert!(g.script("library/walk.as").starts_with("// Symbol \"walk\", clip library/units/Soldier. 1 script,"));
    assert!(g.script("library/Walk-12.as").starts_with("// Symbol \"Walk\". 1 script,") && g.script("library/Walk-12.as").contains("twelve();"));
    for f in ["Tree", "far"] { assert!(!g.script(&format!("library/{f}.as")).contains(", clip"), "{f}"); }
    let list = g.read("references/flash/library.csv");
    assert_eq!(list.lines().collect::<Vec<_>>(), [
        "symbol,name,from,kind,file,frames,labels,used,script,keys",
        "1,units.Soldier,export,sprite,library/units/Soldier.clip.yaml,1,,0,references/flash/scripts/library/walk.as,baked",
        "2,Tree,export,sprite,library/Tree.clip.yaml,1,,0,,baked",
        "3,\"Rock, big\",export,sprite,\"library/Rock, big.clip.yaml\",1,,0,references/flash/scripts/library/ab c.as,baked",
    ]);
    assert_eq!(g.last(), "Scripts: 6 from 6 symbols, 6 lines.");
    assert!(!g.says.contains("Add its .swf") && g.read("strobe.yaml").contains("old game") && g.read("references/flash/README.md").contains("Scripts: 6 from 6 symbols"));
}

#[test]
fn without_a_swf_there_are_the_scripts() {
    let g = import("alone", &fla(&[("Contents", entry("S 1 1230000000", "one", &[])), ("S 1 1230000000", line(&[Frame("stop();")]))]), None);
    assert!(g.says.contains("Drawings and sounds of a .fla from before Flash CS5 cannot be read. Add its .swf: --swf game.swf\n"), "{}", g.says);
    assert_eq!(g.files(), ["library/one.as"]);
    assert!(!g.made().join("library").exists() && !g.made().join("references/flash/library.csv").exists());
}

#[test]
fn what_cannot_be_read_is_said() {
    let newer = refused("newer", b"PK\x03\x04 and more");
    assert_eq!(newer, "This .fla is from Flash CS5 or later and cannot be read yet. Use its .swf: strobe import-swf game.swf <folder> --game");
    assert_eq!(refused("other", b"GIF89a"), "This is not a .fla file.");
    assert!(refused("damaged", &[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1]).starts_with("This .fla is damaged. "));
    assert!(refused("document", &fla(&[("WordDocument", vec![1; 9000])])).starts_with("This is not a .fla file"));
    // One byte a letter: there is no mark anywhere.
    assert_eq!(refused("too-old", &fla(&[("Contents", vec![0; 50]), ("S 1 1230000000", b"\x07stop();".to_vec())])), "This .fla is older than Flash 8; its scripts were not found.");
}

#[test]
fn one_bad_stream_does_not_stop_the_others() {
    let mut data = fla(&[("Contents", [entry("S 1 1230000000", "one", &[]), entry("S 2 1230000000", "two", &[])].concat()), ("S 1 1230000000", line(&[Frame("one();")])), ("S 2 1230000000", line(&[Frame("two();")]))]);
    // The list of streams says for the second that it is far longer than the file.
    let name: Vec<u8> = "S 2 1230000000".encode_utf16().flat_map(|l| l.to_le_bytes()).collect();
    let at = (0..data.len() / 128).map(|i| i * 128).find(|i| data[*i..].starts_with(&name)).unwrap();
    data[at + 120..at + 124].copy_from_slice(&0x7000_0000u32.to_le_bytes());
    let g = import("one-bad", &data, None);
    assert_eq!(g.files(), ["library/one.as"]);
    assert!(g.read("references/flash/README.md").contains("`S 2 1230000000`") && g.says.contains("S 2 1230000000"), "{}", g.says);
}

#[test]
fn damaged_files_are_no_danger() {
    let whole = fla(&[
        ("Contents", [entry("P 1 1230000000", "Scene 1", &[]), entry("S 1 1230000000", "one", &["", "One"]), entry("S 2 1230000000", "two", &[])].concat()),
        ("P 1 1230000000", line(&[Frame("stop();"), Text("function follows form")])),
        ("S 1 1230000000", line(&[Frame(&"go(); ".repeat(900)), Text("on (release) {}")])),
        ("S 2 1230000000", line(&[Frame("a();"), Frame("b();")])),
        ("S 9 1230000000", line(&[Frame("c();")])),
    ]);
    // Always the same numbers.
    let mut seed = 0x2545_F491_4F6C_DD1Du64;
    let mut some = |below: usize| { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; (seed >> 16) as usize % below };
    let (dir, mut read) = (folder("fuzz"), 0);
    for i in 0..5000 {
        let mut data = whole.clone();
        if some(4) == 0 { data.truncate(some(whole.len())); }
        // Half of the damage goes to the first part, where the file says how it is put together.
        for _ in 0..=some(12) { if !data.is_empty() { let end = if some(2) == 0 { data.len().min(1536) } else { data.len() }; let at = some(end); data[at] = [0, 0xFF, 0xFE, 1, some(256) as u8][some(5)]; } }
        // A computer with other work to do may be late once, not three times.
        let fast = (0..3).any(|_| { let now = Instant::now(); let done = older::read(&data); let took = now.elapsed(); read += done.is_ok() as usize; took < Duration::from_millis(50) });
        assert!(fast, "file {i} takes too long");
        // Some go all the way.
        if i % 100 == 0 {
            let (file, to) = (dir.join("a.fla"), dir.join(format!("made-{i}")));
            std::fs::write(&file, &data).unwrap();
            let r = strobe(&["import-fla", file.to_str().unwrap(), to.to_str().unwrap()]);
            assert!(matches!(r.status.code(), Some(0 | 1)), "file {i}: {}", text(&r.stderr));
        }
    }
    assert!((500..5000).contains(&read), "{read} of the files could still be read");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn options_that_do_not_fit_are_refused() {
    let says = |args: &[&str]| { let r = strobe(args); assert_eq!(r.status.code(), Some(2)); text(&r.stderr) };
    assert!(says(&["import-fla", "a.fla", "b", "--components"]).contains("--components goes with --swf"));
    assert!(says(&["import-fla", "a.fla", "b", "--from", "3"]).contains("Leave out"));
    assert!(says(&["import-swf", "a.swf", "b", "--swf", "c.swf"]).contains("--swf goes with import-fla"));
    assert!(says(&["import-fla", "a.fla", "b", "--swf"]).contains("--swf needs a file"));
}
