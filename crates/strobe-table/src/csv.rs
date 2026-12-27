//! CSV as in RFC 4180, and what a cell is.
use std::sync::Arc;

/// What stands in a cell.
#[derive(Clone, Debug, PartialEq)]
pub enum Value { Empty, Number(f64), Text(Arc<str>), Yes(bool) }

/// The cells of a table. Row 0 has the names of the columns. A name used twice counts for the first one.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Table { rows: Vec<Vec<String>>, columns: usize }

impl Table {
    /// Never an error: every text is a table. Commas are between the cells, or tabs or semicolons when the first line
    /// has more of those.
    pub fn read(text: &str) -> Table {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let mut read = Read { text, at: 0, between: between(text) };
        let mut rows = vec![];
        while read.at < text.len() { rows.push(read.row()); }
        Table { columns: rows.iter().map(Vec::len).max().unwrap_or(0), rows }
    }

    /// How many there are, with the row of names.
    pub fn rows(&self) -> usize { self.rows.len() }

    /// As many as the longest row has.
    pub fn columns(&self) -> usize { self.columns }

    /// The text of a cell without the quotes around it. Empty where there is none.
    pub fn raw(&self, row: usize, column: usize) -> &str { self.rows.get(row).and_then(|r| r.get(column)).map_or("", String::as_str) }

    /// What the text of a cell is.
    pub fn plain(&self, row: usize, column: usize) -> Value {
        let raw = self.raw(row, column);
        if raw.is_empty() { return Value::Empty }
        if let Some(n) = number(raw) { return Value::Number(n) }
        if raw.eq_ignore_ascii_case("true") { return Value::Yes(true) }
        if raw.eq_ignore_ascii_case("false") { return Value::Yes(false) }
        Value::Text(raw.into())
    }
}

/// What stands between two cells, from the first line.
fn between(text: &str) -> u8 {
    let (mut commas, mut tabs, mut semicolons) = (0, 0, 0);
    // A quote counts only where a cell begins, as in Read::cell.
    let (mut quoted, mut begins) = (false, true);
    let mut bytes = text.bytes().peekable();
    while let Some(b) = bytes.next() {
        if quoted {
            if b == b'"' && bytes.next_if_eq(&b'"').is_none() { quoted = false; }
            continue
        }
        match b {
            b'"' if begins => { quoted = true; begins = false; continue }
            b'\n' => break,
            b',' => commas += 1,
            b'\t' => tabs += 1,
            b';' => semicolons += 1,
            _ => { begins = false; continue }
        }
        begins = true;
    }
    if tabs > commas && tabs >= semicolons { b'\t' } else if semicolons > commas { b';' } else { b',' }
}

struct Read<'a> { text: &'a str, at: usize, between: u8 }

impl Read<'_> {
    /// The next row, and goes behind the end of its line.
    fn row(&mut self) -> Vec<String> {
        let mut row = vec![];
        loop {
            row.push(self.cell());
            let end = self.text.as_bytes().get(self.at).copied();
            self.at += 1;
            if end != Some(self.between) { return row }
        }
    }

    /// The next cell, up to what stands behind it. What follows a closed quote belongs to the cell too, and a quote that
    /// is never closed goes on to the end of the text.
    fn cell(&mut self) -> String {
        let mut cell = String::new();
        if self.text[self.at..].starts_with('"') {
            self.at += 1;
            loop {
                let rest = &self.text[self.at..];
                let Some(end) = rest.find('"') else { cell += rest; self.at = self.text.len(); return cell };
                cell += &rest[..end];
                self.at += end + 1;
                if !self.text[self.at..].starts_with('"') { break }
                cell.push('"');
                self.at += 1;
            }
        }
        let rest = &self.text[self.at..];
        let end = rest.bytes().position(|b| b == self.between || b == b'\n').unwrap_or(rest.len());
        self.at += end;
        let part = &rest[..end];
        cell += if rest[end..].starts_with('\n') { part.strip_suffix('\r').unwrap_or(part) } else { part };
        cell
    }
}

/// A text that is a number and nothing else, written as in JSON. 007 is none, and neither is one too large to hold.
fn number(text: &str) -> Option<f64> {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let (size, power) = text.split_once(['e', 'E']).map_or((text, None), |(a, b)| (a, Some(b)));
    let (whole, part) = size.split_once('.').map_or((size, None), |(a, b)| (a, Some(b)));
    let whole = whole.strip_prefix('-').unwrap_or(whole);
    let fits = digits(whole) && (whole == "0" || !whole.starts_with('0')) && part.is_none_or(digits)
        && power.is_none_or(|p| digits(p.strip_prefix(['+', '-']).unwrap_or(p)));
    if fits { text.parse().ok().filter(|n: &f64| n.is_finite()) } else { None }
}
