//! Words with values in them: "Score {score:,}". What stands in braces is replaced just before the text is laid out.
use crate::settings::Values;
use serde_json::Value;
use std::borrow::Cow;
use std::collections::BTreeMap;

/// The project's named values, for `{NAME}` in a text.
pub type Names = BTreeMap<String, f64>;

/// How many decimals a number has when nothing says how to write it.
const DECIMALS: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece<'a> { Plain(&'a str),
    /// "how" is what stands after the colon, or nothing.
    Value { name: &'a str, how: &'a str } }

/// What a text shows in braces that begin at its start: the name, how to write it, and how long that is with the braces.
fn value(text: &str) -> Option<(&str, &str, usize)> {
    let inner = &text[1..text.find('}')?];
    let (name, how) = match inner.split_once(':') { Some((_, "")) => return None, Some(both) => both, None => (inner, "") };
    let named = name.starts_with(|c: char| c.is_ascii_alphabetic()) && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    (named && !how.contains('{')).then_some((name, how, inner.len() + 2))
}

/// Cuts a text into pieces. Two braces are one, and braces that hold no name are plain.
pub fn pieces(text: &str) -> Vec<Piece<'_>> {
    let (mut out, mut from, mut at) = (vec![], 0, 0);
    while let Some(i) = text[at..].find(['{', '}']) {
        let i = at + i;
        let rest = &text[i..];
        if rest.starts_with("{{") || rest.starts_with("}}") {
            out.push(Piece::Plain(&text[from..=i]));
            (from, at) = (i + 2, i + 2);
        } else if rest.starts_with('{') && let Some((name, how, long)) = value(rest) {
            if from < i { out.push(Piece::Plain(&text[from..i])); }
            out.push(Piece::Value { name, how });
            (from, at) = (i + long, i + long);
        } else { at = i + 1; }
    }
    if from < text.len() { out.push(Piece::Plain(&text[from..])); }
    out
}

/// The words as they are shown. Borrowed when there is nothing to replace.
pub fn filled<'a>(text: &'a str, values: &Values, names: &Names) -> Cow<'a, str> {
    if !text.contains('{') && !text.contains("}}") { return Cow::Borrowed(text) }
    let pieces = pieces(text);
    if let [Piece::Plain(all)] = pieces[..] && all.len() == text.len() { return Cow::Borrowed(text) }
    let mut out = String::with_capacity(text.len());
    for p in pieces {
        match p {
            Piece::Plain(t) => out += t,
            Piece::Value { name, how } => match shown(name, how, values, names) {
                Some(t) => out += &t,
                None if how.is_empty() => out.extend(["{", name, "}"]),
                None => out.extend(["{", name, ":", how, "}"]),
            },
        }
    }
    Cow::Owned(out)
}

/// A value in words. None: there is none with this name. A setting goes before a named value.
fn shown<'a>(name: &str, how: &str, values: &'a Values, names: &Names) -> Option<Cow<'a, str>> {
    match values.get(name) {
        Some(Value::String(s)) => Some(Cow::Borrowed(s)),
        Some(Value::Bool(b)) => Some(Cow::Borrowed(if *b { "yes" } else { "no" })),
        Some(Value::Number(n)) => Some(number(n.as_f64().unwrap_or(f64::NAN), how).into()),
        Some(_) => None,
        None => names.get(name).map(|n| number(*n, how).into()),
    }
}

/// A number, written as "how" says, or plainly when that is nothing we know.
fn number(n: f64, how: &str) -> String {
    if !n.is_finite() { return "?".into() }
    let size = n.abs();
    let text = match how {
        "m:ss" | "h:mm:ss" => {
            let all = size.round();
            let (minutes, seconds) = ((all / 60.0).floor(), all % 60.0);
            if how == "m:ss" { format!("{minutes}:{seconds:02}") } else { format!("{}:{:02}:{seconds:02}", (minutes / 60.0).floor(), minutes % 60.0) }
        }
        _ => {
            let (commas, zeros) = how.strip_prefix(',').map_or((false, how), |h| (true, h));
            let (long, places) = zeros.split_once('.').map_or((zeros, None), |(a, b)| (a, Some(b)));
            let all = |z: &str| !z.is_empty() && z.bytes().all(|b| b == b'0');
            let known = all(long) && places.is_none_or(all);
            let (mut whole, part) = if known { digits(size, places.map_or(0, str::len)) } else {
                let (whole, part) = digits(size, DECIMALS);
                (whole, part.trim_end_matches('0').to_owned())
            };
            if known { whole = format!("{whole:0>0$}", long.len()); }
            if commas && (known || zeros.is_empty()) { whole = grouped(&whole); }
            if part.is_empty() { whole } else { format!("{whole}.{part}") }
        }
    };
    // Nothing is less than nothing: what was rounded to 0 has no minus.
    if n < 0.0 && text.bytes().any(|b| (b'1'..=b'9').contains(&b)) { format!("-{text}") } else { text }
}

/// The digits of a number before and after the point, rounded as people do: half goes up. They are those that it is
/// written with, so 1.005 is halfway.
fn digits(n: f64, places: usize) -> (String, String) {
    // This never writes an exponent.
    let text = n.to_string();
    let (whole, part) = text.split_once('.').unwrap_or((&text, ""));
    let mut all: Vec<u8> = whole.bytes().chain(part.bytes().chain(std::iter::repeat(b'0')).take(places)).collect();
    if part.as_bytes().get(places).is_some_and(|d| *d >= b'5') {
        match all.iter().rposition(|d| *d != b'9') {
            Some(i) => { all[i] += 1; all[i + 1..].fill(b'0'); }
            None => { all.fill(b'0'); all.insert(0, b'1'); }
        }
    }
    let part = all.split_off(all.len() - places);
    let text = |d: Vec<u8>| d.into_iter().map(char::from).collect();
    (text(all), text(part))
}

/// Digits with a comma before every three.
fn grouped(digits: &str) -> String {
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) { out.push(','); }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use Piece::{Plain, Value as Is};
    use serde_json::json;

    fn fill(text: &str, values: Value) -> String { filled(text, &serde_json::from_value(values).unwrap(), &Names::new()).into_owned() }

    #[test]
    fn a_text_is_cut_into_pieces() {
        let of = |name, how| Is { name, how };
        for (text, want) in [
            ("", vec![]), ("a b", vec![Plain("a b")]), ("{a}", vec![of("a", "")]), ("{a:0.0}", vec![of("a", "0.0")]), ("{left:m:ss}", vec![of("left", "m:ss")]),
            ("{{a}}", vec![Plain("{"), Plain("a}")]), ("{ a }", vec![Plain("{ a }")]), ("a {", vec![Plain("a {")]), ("{", vec![Plain("{")]), ("a}", vec![Plain("a}")]),
            ("漢{a}字", vec![Plain("漢"), of("a", ""), Plain("字")]), ("{漢}", vec![Plain("{漢}")]), ("{a_1}{B}", vec![of("a_1", ""), of("B", "")]),
            ("{{{a}}}", vec![Plain("{"), of("a", ""), Plain("}")]), ("{a {b}", vec![Plain("{a "), of("b", "")]), ("{a:{b}", vec![Plain("{a:"), of("b", "")]),
            ("{1a}{_a}{}{a:}", vec![Plain("{1a}{_a}{}{a:}")]),
        ] { assert_eq!(pieces(text), want, "{text}"); }
    }

    #[test]
    fn numbers_are_written_as_asked() {
        for (how, n, want) in [
            ("", 12500.0, "12500"), (",", 12500.0, "12,500"), ("0000", 42.0, "0042"), ("0.00", 4.5, "4.50"), (",0.00", 1234.5, "1,234.50"), ("m:ss", 65.4, "1:05"), ("h:mm:ss", 3725.0, "1:02:05"),
            ("", 0.0, "0"), (",", 0.0, "0"), ("0.0", 0.0, "0.0"), ("m:ss", 0.0, "0:00"), ("", -5.0, "-5"), ("0000", -42.0, "-0042"), (",", -1234.5, "-1,234.5"), ("m:ss", -5.0, "-0:05"),
            ("", 0.1 + 0.2, "0.3"), ("", 1e20, "100000000000000000000"), (",", 1e20, "100,000,000,000,000,000,000"), ("", 1e-9, "0"), ("", 0.1234565, "0.123457"),
            ("", f64::NAN, "?"), ("0.00", f64::INFINITY, "?"), ("m:ss", f64::NEG_INFINITY, "?"),
            // Half goes away from zero, and what is rounded to nothing has no minus.
            ("0", 2.5, "3"), ("0", -2.5, "-3"), ("0.00", 1.005, "1.01"), ("0.0", 9.96, "10.0"), (",0", 999.5, "1,000"), ("0", -0.4, "0"), ("m:ss", 59.5, "1:00"), ("m:ss", 3725.0, "62:05"),
            (",", 999.0, "999"), (",", 1_000_000.0, "1,000,000"), (",0000", 42.0, "0,042"),
            // Another way to write is none.
            (".2f", 12500.5, "12500.5"), ("0.", 1.5, "1.5"), (",x", 1500.0, "1500"),
        ] { assert_eq!(number(n, how), want, "{n} as {how:?}"); }
    }

    #[test]
    fn values_stand_in_the_words() {
        let all = json!({ "score": 12500, "left": 65.4, "label": "{score}", "mood": "calm", "on": true, "off": false, "color": "#ff8800", "icon": null });
        for (text, want) in [
            ("Score {score:,}  {left:m:ss}", "Score 12,500  1:05"), ("漢{score}字", "漢12500字"), ("{{score}} {{ }}", "{score} { }"), ("}}", "}"),
            // What a value says is not looked through again, and only a number is written in some way.
            ("{label}", "{score}"), ("{label:0.00}{on:,}", "{score}yes"), ("{mood} {on} {off} {color}", "calm yes no #ff8800"),
            ("{Score} {nobody:0.0} {icon} {score", "{Score} {nobody:0.0} {icon} {score"),
        ] { assert_eq!(fill(text, all.clone()), want); }
    }

    #[test]
    fn a_setting_goes_before_a_named_value() {
        let names = Names::from([("LEVEL".to_owned(), 7.0), ("score".to_owned(), 1.0), ("lost".to_owned(), f64::NAN)]);
        let values: Values = serde_json::from_value(json!({ "score": 2 })).unwrap();
        assert_eq!(filled("{LEVEL:00} {score} {lost}", &values, &names), "07 2 ?");
        assert_eq!(filled("{score}", &Values::new(), &names), "1");
    }

    #[test]
    fn plain_words_are_not_copied() {
        let values: Values = serde_json::from_value(json!({ "a": 2 })).unwrap();
        for text in ["", "Hello", "a } b", "{ a }", "a {"] { assert!(matches!(filled(text, &values, &Names::new()), Cow::Borrowed(t) if t == text), "{text}"); }
    }
}
