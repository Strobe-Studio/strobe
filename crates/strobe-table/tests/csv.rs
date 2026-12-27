//! Texts and the tables that they are.
use strobe_table::{Table, Value};

fn cells(text: &str) -> Vec<Vec<String>> {
    let t = Table::read(text);
    (0..t.rows()).map(|r| (0..t.columns()).map(|c| t.raw(r, c).to_owned()).collect()).collect()
}

#[test]
fn texts_become_cells() {
    let two: &[&[&str]] = &[&["a", "b"], &["1", "2"]];
    let all: &[(&str, &[&[&str]])] = &[
        ("a,b\n1,2\n", two), ("a,b\n1,2", two), ("a,b\r\n1,2\r\n", two), ("\u{feff}a,b\n1,2\n", two), ("a;b\n1;2", two), ("a\tb\n1\t2", two), ("\"a\",\"b\"\r\n\"1\",2", two),
        // Quotes, doubled ones, separators and line breaks in them.
        ("a,b\n\"x, \"\"y\"\"\",\"1\n2\r\n3\"\n", &[&["a", "b"], &["x, \"y\"", "1\n2\r\n3"]]),
        // One inside a cell, one with something behind it, and one that is never closed.
        ("5\" gun,\"a\"b,c\n\"x,1\n2", &[&["5\" gun", "ab", "c"], &["x,1\n2", "", ""]]),
        // Uneven rows, an empty line and empty cells.
        ("a,b,c\n1\n\n1,2,3,4\n,", &[&["a", "b", "c", ""], &["1", "", "", ""], &["", "", "", ""], &["1", "2", "3", "4"], &["", "", "", ""]]),
        ("ä;ö\n😀;\"ü;\"", &[&["ä", "ö"], &["😀", "ü;"]]),
        ("", &[]), ("\u{feff}", &[]), ("\n", &[&[""]]),
    ];
    for (text, want) in all { assert_eq!(cells(text), *want, "{text:?}"); }
}

#[test]
fn the_first_line_tells_what_is_between() {
    for (text, want) in [("a;b,c;d\n", 3), ("a;b,c\n", 2), ("a,b\n1;2;3;4\n", 2), ("\"a;b;c;\",d\n", 2), ("\"a\"\";;\n;\";b\n", 2), ("5\";b;c,d\n", 3), ("a\tb\tc;d,e\n", 3), ("a b\n", 1)] {
        assert_eq!(Table::read(text).columns(), want, "{text:?}");
    }
}

#[test]
fn a_cell_is_what_its_text_is() {
    let of = |text: &str| Table::read(&format!("name\n\"{text}\"")).plain(1, 0);
    for (text, n) in [("12", 12.0), ("-0.5", -0.5), ("1e3", 1000.0), ("0", 0.0), ("0.25", 0.25), ("1.50", 1.5), ("2E-2", 0.02), ("1e+2", 100.0)] { assert_eq!(of(text), Value::Number(n), "{text}"); }
    for text in ["007", "1,5", "+4", "1_000", " 12", "12 ", "NaN", "inf", "-", ".5", "5.", "1e", "1e999", "0x10", "-01", "1.2.3", "٣", "yes", "true ", "=A1"] { assert_eq!(of(text), Value::Text(text.into()), "{text}"); }
    for (text, is) in [("true", true), ("TRUE", true), ("False", false)] { assert_eq!(of(text), Value::Yes(is), "{text}"); }
    let t = Table::read("a,b\n1");
    assert_eq!([t.plain(1, 1), t.plain(9, 9), of("")], [Value::Empty, Value::Empty, Value::Empty]);
}

#[test]
fn every_text_is_a_table() {
    const PARTS: [&str; 16] = ["\"", "\"", ",", ";", "\t", "\n", "\r\n", "\r", "a", "ä", "😀", "=", "-1.5", "e", " ", "\u{feff}"];
    let mut n = 1u32;
    let mut next = || { n ^= n << 13; n ^= n >> 17; n ^= n << 5; n as usize };
    for _ in 0..10_000 {
        let text: String = (0..next() % 40).map(|_| PARTS[next() % PARTS.len()]).collect();
        let t = Table::read(&text);
        let mut long = 0;
        for r in 0..t.rows() { for c in 0..t.columns() { t.plain(r, c); long += t.raw(r, c).len(); } }
        assert!(long <= text.len(), "{text:?}");
        // Written with quotes around every cell, it is the same table.
        if t.columns() > 0 {
            let again: String = (0..t.rows()).map(|r| (0..t.columns()).map(|c| format!("\"{}\"", t.raw(r, c).replace('"', "\"\""))).collect::<Vec<_>>().join(",") + "\n").collect();
            assert_eq!(cells(&again), cells(&text), "{text:?}");
        }
    }
}
