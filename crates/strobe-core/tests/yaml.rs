//! Reading and changing YAML, with files as people write them and with thousands of random ones.
use serde_json::{Map, Value, json};
use std::time::Instant;
use strobe_core::yaml::{self, read, read_words, set, set_all};

/// Chance that is the same each time.
struct Chance(u64);
impl Chance {
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn below(&mut self, n: usize) -> usize { (self.next() >> 11) as usize % n }
    fn one<T: Clone>(&mut self, of: &[T]) -> T { of[self.below(of.len())].clone() }
}

/// STROBE_SEED and STROBE_ROUNDS try other files, and more of them.
fn seed(usual: u64) -> u64 { std::env::var("STROBE_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(usual) }
fn rounds() -> usize { std::env::var("STROBE_ROUNDS").ok().and_then(|s| s.parse().ok()).unwrap_or(5000) }

const FILE: &str = "\
# Mine, since é
look:
  # big letters
  text: 18   # was 14
drawing: { fill: \"#3b82f6\", width: 4 }  # blue

playback:
sizes:
  - 1
  - 2
list: [a, b]
last: x
";

#[track_caller]
fn changed(text: &str, path: &[&str], new: Option<Value>, want: &str) {
    let got = set(text, path, new.as_ref()).unwrap();
    assert_eq!(got, want, "\n{got}");
}

#[test]
fn a_change_touches_only_its_place() {
    let with = |from: &str, to: &str| { assert!(FILE.contains(from), "{from}"); FILE.replacen(from, to, 1) };
    // One line.
    changed(FILE, &["look", "text"], Some(json!(20)), &with("text: 18 ", "text: 20 "));
    changed(FILE, &["list"], Some(json!(["c", "1.10"])), &with("[a, b]", "[c, \"1.10\"]"));
    changed(FILE, &["sizes", "1"], Some(json!("no")), &with("- 2", "- \"no\""));
    // Several lines.
    changed(FILE, &["sizes"], Some(json!([1280, 720])), &with("sizes:\n  - 1\n  - 2", "sizes: [1280, 720]"));
    changed(FILE, &["last"], Some(json!({ "a": 1, "b": { "c": [] } })), &with("last: x", "last:\n  a: 1\n  b:\n    c: []"));
    changed("a: 1 # note\nb: 2\n", &["a"], Some(json!({ "x": 1 })), "a: # note\n  x: 1\nb: 2\n");
    // Nothing after the colon.
    changed(FILE, &["playback"], Some(json!(true)), &with("playback:", "playback: true"));
    changed(FILE, &["playback", "loop"], Some(json!(true)), &with("playback:", "playback:\n  loop: true"));
    // A new name: in a section, at the end, between brackets, in one that is not there.
    changed(FILE, &["look", "wide"], Some(json!(false)), &with("# was 14\n", "# was 14\n  wide: false\n"));
    changed(FILE, &["name"], Some(json!("First: bounce")), &(FILE.to_owned() + "name: \"First: bounce\"\n"));
    changed(FILE, &["drawing", "outline"], Some(json!("a, b")), &with("width: 4", "width: 4, outline: \"a, b\""));
    changed(FILE, &["scene", "at", "size"], Some(json!([1, 2])), &(FILE.to_owned() + "scene:\n  at:\n    size: [1, 2]\n"));
    changed(FILE, &["sizes", "2"], Some(json!(3)), &with("  - 2\n", "  - 2\n  - 3\n"));
    // In the way.
    let e = set(FILE, &["last", "a"], Some(&json!(1))).unwrap_err();
    assert_eq!((e.line, e.says.as_str()), (12, "last is a single value here, so a cannot stand in it. Take it out first."));
    assert_eq!(set(FILE, &["sizes", "7"], Some(&json!(1))).unwrap_err().line, 9);
    // Taken out: a line, a section with the last thing in it, one of several between brackets, what is not there.
    changed(FILE, &["last"], None, &with("last: x\n", ""));
    changed(FILE, &["look", "text"], None, &with("look:\n  # big letters\n  text: 18   # was 14\n", "  # big letters\n"));
    changed(FILE, &["drawing", "fill"], None, &with("fill: \"#3b82f6\", ", ""));
    changed(FILE, &["drawing", "width"], None, &with(", width: 4", ""));
    changed(FILE, &["sizes", "0"], None, &with("  - 1\n", ""));
    changed(FILE, &["nothing", "here"], None, FILE);
    changed("a: {b: 1}\nc: 2\n", &["a", "b"], None, "c: 2\n");
    changed("- a: 1\n  b: 2\n", &["0", "a"], None, "- b: 2\n");
    changed("- a: 1\n", &["0", "a"], None, "- {}\n");
    changed("a:\n  - 1\n", &["a", "0"], None, "a: []\n");
}

#[test]
fn line_ends_comments_and_letters_stay() {
    changed("a: 1\r\nb:\r\n  c: 2\r\n", &["b", "d"], Some(json!("x\ny\n")), "a: 1\r\nb:\r\n  c: 2\r\n  d: |\r\n    x\r\n    y\r\n");
    changed("a: 1", &["b"], Some(json!(2)), "a: 1\nb: 2\n");
    changed("a: 1\r\nb: 1", &["c"], Some(json!(2)), "a: 1\r\nb: 1\r\nc: 2\r\n");
    changed("# only this\n\n# and this\n", &["a", "b"], Some(json!(1)), "# only this\n\n# and this\na:\n  b: 1\n");
    changed("", &["a"], Some(json!(1)), "a: 1\n");
    changed("é: ü # ß\n漢字: {ö: 1}\nb: 2\n", &["漢字", "ö"], Some(json!("ä")), "é: ü # ß\n漢字: {ö: ä}\nb: 2\n");
    changed("\u{feff}a: 1\nb: 2\n", &["a"], None, "\u{feff}b: 2\n");
    changed("a:\n    b: 1\n", &["c", "d"], Some(json!(1)), "a:\n    b: 1\nc:\n    d: 1\n");
    assert_eq!(set("a: 1", &["b"], None).unwrap(), "a: 1");
}

#[test]
fn a_line_is_found() {
    for (path, want) in [(&["look", "text"][..], Some(4)), (&["look"], Some(2)), (&["drawing", "width"], Some(5)), (&["sizes", "1"], Some(10)), (&["sizes", "2"], None), (&["last"], Some(12)), (&["none"], None)] { assert_eq!(yaml::line(FILE, path), want, "{path:?}"); }
    assert_eq!(yaml::line("a:\n-\n  b: 1\n- 2\n", &["a", "0"]), Some(2));
}

#[test]
fn words_without_quotes() {
    let v = read("a: no\nb: 010\nc: 1e3\nd: 0x1F\ne: 12:30\nf: ~\ng:\nh: null\ni: -1.50\nj: true\nk: True\nl: 1.10\nm: \"1.10\"\n1: x\n").unwrap();
    assert_eq!(v, json!({ "a": "no", "b": "010", "c": "1e3", "d": "0x1F", "e": "12:30", "f": null, "g": null, "h": null, "i": -1.5, "j": true, "k": "True", "l": 1.1, "m": "1.10", "1": "x" }));
    assert_eq!((read(""), read("# x\n")), (Ok(json!({})), Ok(json!({}))));
    let v = read_words("a: off\nno: 1\n1-2: A4 1/4, r 1/8\nb: [050, null]\nc:\n").unwrap();
    assert_eq!(v, json!({ "a": "off", "no": "1", "1-2": "A4 1/4, r 1/8", "b": ["050", "null"], "c": null }));
    // As songs have them, also when Strobe writes.
    changed("bars:\n  1-2: r\n", &["bars", "1,3"], Some(json!("A4 1/4, [C D] 3:2")), "bars:\n  1-2: r\n  1,3: A4 1/4, [C D] 3:2\n");
}

#[test]
fn rows_of_text() {
    let map = "# a level\nrows: |\n  t.......\n  ........\n\n# end\nname: Hill\n";
    assert_eq!(read_words(map).unwrap()["rows"], "t.......\n........\n");
    changed(map, &["rows"], Some(json!("..\n\n t")), "# a level\nrows: |-\n  ..\n\n   t\n\n# end\nname: Hill\n");
    changed(map, &["name"], Some(json!("A\nB\n")), "# a level\nrows: |\n  t.......\n  ........\n\n# end\nname: |\n  A\n  B\n");
    changed("a: \"it's \\\" #\" # keep\nb: 'it''s' # this\n", &["a"], Some(json!(1)), "a: 1 # keep\nb: 'it''s' # this\n");
    changed("a: \"x\" # keep\nb: 'it''s' # this\n", &["b"], Some(json!("z")), "a: \"x\" # keep\nb: z # this\n");
    changed("a: | # keep\n  x\nb: 1\n", &["a"], Some(json!("z")), "a: z # keep\nb: 1\n");
    changed("a: x # keep\nb: 1\n", &["a"], Some(json!("y\nz")), "a: |- # keep\n  y\n  z\nb: 1\n");
    changed("a: |\n  x\n  y\n", &["b"], Some(json!(1)), "a: |\n  x\n  y\nb: 1\n");
    // A last line without an end is a line all the same.
    changed("a: |\n  x\n  y", &["b"], Some(json!(1)), "a: |\n  x\n  y\nb: 1\n");
    let v = json!({ "rows": "a\nb\n", "list": ["x\ny", { "k": "1\n2", "l": [1] }], "o": { "p": {}, "q": [[1, 2], [3]] } });
    let text = yaml::text(&v);
    assert_eq!(text, "rows: |\n  a\n  b\nlist:\n  - |-\n    x\n    y\n  - k: |-\n      1\n      2\n    l: [1]\no:\n  p: {}\n  q:\n    - [1, 2]\n    - [3]\n");
    assert_eq!(read(&text).unwrap(), v);
}

/// The words that need quotes, and some that do not.
const WORDS: &[&str] = &["", " a", "a ", "1", "010", "1.10", "1e3", "+1", "-", "-a", ".5", "...", "---", "!a", "&a", "*a", "?", "? a", "|", ">", "@a", "%a", "'a", "\"a", "#a", "=", ":a", "~", "`a", "a: b", "a #b", "a#b", "a:b", "a:", "<<", "[a", "a]", "a[b]", "{a", "a}", "a, b", ",a",
    "true", "FALSE", "Null", "none", "Yes", "no", "ON", "off", "y", "N", "nan", "NaN", ".inf", "a\tb", "a\nb", "a\nb\n", "a\r\nb", "\n", "a\n\n", "\n a\nb", "a\n  ", "a\u{7}b", "a\u{85}b", "a\u{2028}b", "\u{feff}a", "\u{ffff}", "back\\slash", "é", "漢字", "😀", "<<<<<<< a", "2024-01-01", "12:30", "a 'b' \"c\"", "null null", "\u{a0}a", "a\u{7f}"];

#[test]
fn every_word_comes_back() {
    for w in WORDS {
        for v in [json!({ "a": w, "b": "z" }), json!({ "a": [w, w], "b": "z" }), json!({ *w: w }), json!({ "a": [{ *w: w }, "z"] }), json!([w]), json!({ "a": { "b": [[w], { "c": w }] } })] {
            let text = yaml::text(&v);
            assert_eq!(read(&text).as_ref(), Ok(&v), "{w:?}\n{text}");
            assert_eq!(read_words(&text).unwrap().to_string().matches(&serde_json::to_string(w).unwrap()).count(), v.to_string().matches(&serde_json::to_string(w).unwrap()).count(), "{w:?}\n{text}");
        }
        for file in ["a: 1 # c\nb: 2\n", "a: {x: 1} # c\nb: 2\n", "a: [1,\n  2]\nb: 2\n", "a:\n  - 1\nb: 2\n"] {
            let out = set(file, &["a"], Some(&json!(w))).unwrap();
            assert_eq!(read(&out).unwrap(), json!({ "a": w, "b": 2 }), "{w:?}\n{out}");
            let out = set("a: {b: 1}\n", &["a", w], Some(&json!([w]))).unwrap();
            assert_eq!(read(&out).unwrap()["a"][w], json!([w]), "{w:?}\n{out}");
        }
    }
    for n in [json!(4.0), json!(1e30), json!(-0.5), json!(1e-7), json!(u64::MAX), json!(i64::MIN), json!(0.1)] { assert_eq!(read(&yaml::text(&json!({ "a": n }))).unwrap()["a"], n); }
}

#[test]
fn mistakes_have_their_line() {
    for (text, line, says) in [
        ("x: 1\na: b: c\n", 2, "second colon"), ("a:\n  b: 1\n c: 2\n", 3, "does not fit"), ("a:\n\tb: 1\n", 2, "tab"), ("\ta: 1\n", 1, "tab"), ("a: 1\nb: 2\na: 3\n", 3, "a is here twice"),
        ("a: 1\n<<<<<<< HEAD\nb: 1\n=======\nb: 2\n>>>>>>> other\n", 2, "Two versions"), ("a: 1\nb: \"x\nc: 2\n", 2, "never closed"), ("a: 1\nb: 'x\n", 2, "never closed"),
        ("a: [1, 2\n", 1, "] or a comma"), ("a: [1, 2\nb: 3\n", 2, "line 1"), ("a: {x: 1\n", 1, "} or a comma"), ("a: &x 1\n", 1, "mark"), ("a: 1\nb: *x\n", 2, "mark"), ("a: !x 1\n", 1, "mark"), ("<<: {a: 1}\n", 1, "mark"),
        ("a: 1\n---\nb: 2\n", 2, "second ---"), ("a: 1\nfoo\nb: 1\n", 2, "no name"), ("a: 1\n\nfoo\n", 3, "no name"), ("a: @x\n", 1, "begin with @"), ("a: \"x\" y\n", 1, "after the closing quote"), ("a: - b\n", 1, "line of its own"), ("{a: 1}: 2\n", 1, "name"), (": 1\n", 1, "name is missing"), ("- a\nb: 1\n", 2, "does not fit"), ("a: \"\\q\"\n", 1, "After a \\"),
    ] {
        match read(text) { Ok(v) => panic!("{text:?} was read as {v}"), Err(w) => assert!(w.line == line && w.says.contains(says), "{text:?}: {w}") }
        assert!(set(text, &["z"], Some(&json!(1))).is_err(), "{text:?}");
    }
    assert!(read("--- # one is well\na: 1\n...\n").is_ok());
}

#[test]
fn strange_files_get_an_answer() {
    let deep = |n: usize| "[".repeat(n) + &"]".repeat(n);
    assert!(read(&deep(96)).is_ok());
    assert!(read(&deep(97)).unwrap_err().says.contains("96 levels"));
    for t in ["[".repeat(100_000), "- ".repeat(100_000), "{a: ".repeat(5000), "? ".repeat(5000), (0..200).map(|n| " ".repeat(n) + "a:\n").collect(), " ".repeat(8 * 1024 * 1024 + 1)] { assert!(read(&t).is_err()); }
    let mut c = Chance(7);
    let parts = ["a", "b: ", ":", "- ", "\n", "\n  ", "\n ", "\t", "{", "}", "[", "]", ", ", "\"", "'", "#", " # x", "|", ">", "|+\n", "&", "*", "!", "%", "---", "...", "é", "😀", "\\", "\\ud83d", "\\ude00", "\r\n", "\r", "\u{feff}", "\u{85}", "? ", "<<", "~", "1", "\0", "\u{2028}"];
    for _ in 0..5000 {
        let text: String = (0..c.below(24) + 1).map(|_| c.one(&parts)).collect();
        let _ = (read_words(&text), yaml::line(&text, &["a"]), yaml::line(&text, &["0"]));
        for path in [&["a"][..], &["b", "a"], &["0"]] {
            for new in [None, Some(json!(1)), Some(json!({ "a": "x\ny" }))] { if let Ok(out) = set(&text, path, new.as_ref()) { assert!(read(&out).is_ok(), "{text:?}\n{out:?}"); } }
        }
    }
}

#[test]
fn json_is_yaml_too() {
    let text = "{\n\t\"a\": [1, 2.5, -3, true, null, \"\\u00e9\\n\\/\", \"\\ud83d\\ude00 \\\\ud83d\"],\r\n  \"b\" : {\"c\":{}, \"d\":[]},\"1\":\"no\", \"long\": \"x: y # z\"\n}\n";
    assert_eq!(read(text).unwrap(), serde_json::from_str::<Value>(text).unwrap());
    let out = set(text, &["b", "e"], Some(&json!(1))).unwrap();
    assert_eq!(out, text.replace("\"d\":[]", "\"d\":[], e: 1"));
    let scene = strobe_core::scene_text::read("a.yaml", include_str!("../../../examples/first-bounce/scenes/first-bounce.scene.yaml")).unwrap().to_text();
    assert_eq!(read(&scene).unwrap(), serde_json::from_str::<Value>(&scene).unwrap());
}

/// A random file and what it says. Each entry of the top has its lines.
struct File { text: String, value: Value, tops: Vec<(String, usize, usize)> }

const NAMES: &[&str] = &["a", "b", "look", "size", "é", "1-2", "no", "with space", "x.y"];

fn single(c: &mut Chance) -> (String, Value) {
    match c.below(9) {
        0 => ("18".into(), json!(18)), 1 => ("true".into(), json!(true)), 2 => ("1.5".into(), json!(1.5)), 3 => ("off".into(), json!("off")), 4 => ("\"#fff\"".into(), json!("#fff")), 5 => ("'it''s'".into(), json!("it's")),
        6 => ("some words".into(), json!("some words")), 7 => ("~".into(), Value::Null), _ => ("ü".into(), json!("ü")),
    }
}

fn between(c: &mut Chance, deep: usize) -> (String, Value) {
    match c.below(if deep > 2 { 1 } else { 3 }) {
        0 => single(c),
        1 => { let l: Vec<_> = (0..c.below(4)).map(|_| between(c, deep + 1)).collect(); (format!("[{}]", l.iter().map(|x| x.0.as_str()).collect::<Vec<_>>().join(c.one(&[", ", ",", ",\n                                        "]))), l.into_iter().map(|x| x.1).collect()) }
        _ => {
            let (mut parts, mut map, wide) = (vec![], Map::new(), c.one(&["", " "]));
            for _ in 0..c.below(4) { let n = c.one(NAMES); if !map.contains_key(n) { let (t, v) = between(c, deep + 1); parts.push(format!("{n}: {t}")); map.insert(n.into(), v); } }
            (format!("{{{wide}{}{wide}}}", parts.join(", ")), Value::Object(map))
        }
    }
}

/// Lines for what is around, `at` spaces in.
fn noise(c: &mut Chance, at: usize) -> String { match c.below(6) { 0 => "\n".into(), 1 => format!("{}# note {}\n", " ".repeat(at), c.below(100)), _ => String::new() } }
fn note(c: &mut Chance) -> String { if c.below(4) == 0 { format!("  # c{}", c.below(100)) } else { String::new() } }

/// What stands after a colon or a dash, with the end of its line.
fn after(c: &mut Chance, at: usize, dash: bool, deep: usize) -> (String, Value) {
    match c.below(if deep > 3 { 7 } else { 11 }) {
        0 => { let n = note(c); (format!("{n}\n"), Value::Null) }
        1..=3 => { let ((t, v), n) = (single(c), note(c)); (format!(" {t}{n}\n"), v) }
        4 | 5 => { let ((t, v), n) = (between(c, 0), note(c)); (format!(" {t}{n}\n"), v) }
        6 => {
            let pad = " ".repeat(at + 2);
            let (mark, end) = c.one(&[("|", "\n"), ("|-", ""), ("| # rows", "\n")]);
            (format!(" {mark}\n{pad}t..\n\n{pad} .. # no comment\n"), json!(format!("t..\n\n .. # no comment{end}")))
        }
        7 | 8 => {
            let (inner, n) = (at + if dash { 2 } else { c.one(&[0, 2, 2]) }, note(c));
            let (mut out, mut list) = (format!("{n}\n"), vec![]);
            for _ in 0..c.below(3) + 1 { out += &noise(c, inner); let (t, v) = after(c, inner, true, deep + 1); out += &format!("{}-{t}", " ".repeat(inner)); list.push(v); }
            (out, Value::Array(list))
        }
        _ => { let (n, step) = (note(c), c.one(&[2, 2, 4])); let (t, v, _) = section(c, at + step, deep + 1); (format!("{n}\n{t}"), v) }
    }
}

fn section(c: &mut Chance, at: usize, deep: usize) -> (String, Value, Vec<(String, usize, usize)>) {
    let (mut out, mut map, mut tops) = (noise(c, at), Map::new(), vec![]);
    for _ in 0..c.below(4) + 1 {
        let n = c.one(NAMES);
        if map.contains_key(n) { continue }
        out += &noise(c, at);
        let from = out.lines().count();
        let (t, v) = after(c, at, false, deep);
        out += &format!("{}{n}:{t}", " ".repeat(at));
        tops.push((n.to_owned(), from, out.lines().count()));
        map.insert(n.into(), v);
    }
    (out, Value::Object(map), tops)
}

fn file(c: &mut Chance) -> File {
    let (text, value, tops) = section(c, 0, 0);
    let text = text + &noise(c, 0);
    File { text: match c.below(8) { 0 => text.replace('\n', "\r\n"), 1 => text.trim_end_matches('\n').into(), _ => text }, value, tops }
}

fn new_value(c: &mut Chance) -> Option<Value> {
    Some(match c.below(12) {
        0..=2 => return None, 3 | 4 => single(c).1, 5 | 6 => json!(c.one(WORDS)), 7 => json!([1, "1.10", c.one(WORDS)]), 8 => json!({ "p": c.one(WORDS), "q": { "r": 1 } }), 9 => json!([{ "p": 1, "q": ["x"] }, "t\nu"]), 10 => json!({}), _ => json!(c.below(1000)),
    })
}

/// A place that is there or could be.
fn path(c: &mut Chance, v: &Value) -> Vec<String> {
    let (mut out, mut v) = (vec![], v);
    loop {
        let next = match v {
            Value::Object(o) if !o.is_empty() && c.below(5) > 0 => o.keys().nth(c.below(o.len())).unwrap().clone(),
            Value::Array(a) if !a.is_empty() && c.below(5) > 0 => c.below(a.len()).to_string(),
            Value::Array(a) => a.len().to_string(),
            _ => c.one(NAMES).to_owned(),
        };
        let inner = match v { Value::Object(o) => o.get(&next), Value::Array(a) => next.parse::<usize>().ok().and_then(|i| a.get(i)), _ => None };
        out.push(next);
        match inner { Some(i) if c.below(3) > 0 => v = i, None if c.below(3) > 0 || out.len() > 5 => return out, Some(_) => return out, None => { out.push(c.one(NAMES).into()); return out } }
    }
}

/// What a change means, written apart from the code it tests. None: it has to be refused.
fn meant(v: &Value, path: &[String], new: Option<&Value>) -> Option<Value> {
    let Some((first, rest)) = path.split_first() else { return new.cloned() };
    let mut out = v.clone();
    match (&mut out, new) {
        (Value::Null, None) => {}
        (Value::Null, Some(_)) => out = json!({ first: meant(&Value::Null, rest, new)? }),
        (Value::Object(o), Some(_)) => { let inner = meant(o.get(first).unwrap_or(&Value::Null), rest, new)?; o.insert(first.clone(), inner); }
        (Value::Object(o), None) => if let Some(old) = o.get(first) {
            let left = if rest.is_empty() { None } else { meant(old, rest, None) };
            if left.is_none() || (left == Some(json!({})) && *old != json!({})) { o.shift_remove(first); } else { o.insert(first.clone(), left.unwrap()); }
        },
        (Value::Array(a), _) => {
            let i: usize = first.parse().ok().filter(|i| *i <= a.len()).or(if new.is_none() { Some(usize::MAX) } else { None })?;
            match (a.get(i).cloned(), new) {
                (None, None) => {}
                (Some(_), None) if rest.is_empty() => { a.remove(i); }
                (None, Some(_)) => a.push(meant(&Value::Null, rest, new)?),
                (Some(old), _) => a[i] = meant(&old, rest, new)?,
            }
        }
        (_, None) => {}
        (_, Some(_)) => return None,
    }
    Some(out)
}

#[test]
fn random_changes_do_what_was_meant() {
    let mut c = Chance(seed(0x5eed));
    let (mut refused, mut kept, mut done) = (vec![], 0, 0);
    for n in 0..rounds() {
        let f = file(&mut c);
        assert_eq!(read(&f.text).as_ref(), Ok(&f.value), "file {n}\n{}", f.text);
        let (path, new) = (path(&mut c, &f.value), new_value(&mut c));
        let names: Vec<&str> = path.iter().map(String::as_str).collect();
        let told = format!("file {n}, {path:?} to {new:?}\n{}", f.text);
        let out = match (set(&f.text, &names, new.as_ref()), meant(&f.value, &path, new.as_ref())) {
            (Err(_), None) => { kept += 1; continue }
            (Err(e), Some(_)) => { refused.push(format!("{e}: {told}")); continue }
            (Ok(out), want) => { assert_eq!(read(&out).ok(), want, "{told}---\n{out}"); out }
        };
        done += 1;
        // Outside of the entry, every line is as it was.
        let (old, now): (Vec<&str>, Vec<&str>) = (f.text.split_inclusive('\n').collect(), out.split_inclusive('\n').collect());
        let (from, to) = f.tops.iter().find(|t| t.0 == path[0]).map_or((f.text.lines().count(), f.text.lines().count()), |t| (t.1, t.2));
        let same = |a: &[&str], b: &[&str]| a.iter().map(|l| l.trim_end_matches(['\r', '\n'])).eq(b.iter().map(|l| l.trim_end_matches(['\r', '\n'])));
        assert!(now.len() >= from + old.len() - to && same(&old[..from], &now[..from]) && same(&old[to..], &now[now.len() - (old.len() - to)..]), "{told}---\n{out}");
        assert!(!f.text.contains("\r\n") || out.matches('\n').count() == out.matches("\r\n").count(), "{told}---\n{out}");
    }
    println!("{done} changed, {kept} rightly refused, {} refused: {}", refused.len(), refused.join("\n====\n"));
    assert!(refused.len() <= rounds() / 1000 && done > rounds() / 2, "{done} were changed. Refused: {refused:?}");
}

#[test]
fn many_random_changes_at_once_are_the_same_as_one_by_one() {
    let mut c = Chance(seed(0xbeef));
    let mut done = 0;
    for n in 0..rounds() {
        let f = file(&mut c);
        let changes: Vec<yaml::Change> = (0..c.below(6) + 2).map(|_| (path(&mut c, &f.value), new_value(&mut c))).collect();
        let one_by_one = changes.iter().try_fold(f.text.clone(), |t, (p, v)| set(&t, &p.iter().map(String::as_str).collect::<Vec<_>>(), v.as_ref()));
        if let Ok(want) = one_by_one {
            match set_all(&f.text, &changes) { Ok(got) => assert_eq!(read(&got), read(&want), "file {n}, {changes:?}\n{}---\n{got}", f.text), Err(e) => panic!("file {n}: {e}, {changes:?}\n{}", f.text) }
            done += 1;
        }
    }
    assert!(done > rounds() / 5, "{done}");
}

/// Measured in a release build: `cargo test --release -p strobe-core --test yaml forty`.
#[test]
fn forty_changes_in_a_large_file() {
    let mut text = String::from("name: Hill\nlayers:\n");
    let mut n = 0;
    while text.len() < 2 << 20 { text += &format!("  layer-{n}: # one\n    rows: |\n      {}\n    at: [{n}, 2]\n    shape: {{ x: 1, y: {n}, fill: \"#fff\" }}\n", "t.......".repeat(8)); n += 1; }
    let at = |i: usize| format!("layer-{}", i * (n / 50));
    let changes: Vec<yaml::Change> = (0..40).map(|i| {
        let l = |p: &[&str]| [&["layers", &at(i)][..], p].concat().iter().map(|s| s.to_string()).collect();
        match i % 4 { 0 => (l(&["shape", "y"]), Some(json!(5))), 1 => (l(&["shape", "w"]), Some(json!(5))), 2 => (l(&["rows"]), Some(json!("..\n..\n"))), _ => (l(&["at"]), None) }
    }).collect();
    let start = Instant::now();
    let out = set_all(&text, &changes).unwrap();
    let took = start.elapsed();
    println!("40 changes in {} KB took {took:?}", text.len() / 1024);
    assert_eq!(yaml::line(&out, &["layers", &at(0), "shape", "y"]), Some(7));
    if !cfg!(debug_assertions) { assert!(took.as_secs_f32() < 1.0, "{took:?}"); }
}
