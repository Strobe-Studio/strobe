//! The tables and data of a project, for its code. They are plain values: formulas are not worked out.
use crate::world::Files;
use crate::words::hint;
use serde_json::{Value, json};
use std::collections::HashSet;
use strobe_table::{Table, Value as Cell};

/// Gives a table for js/strobe.js: "names" of the columns, "rows" with a cell for each of them, and "formulas", the row
/// and place of each cell that is one, with "first", where the first one is in the file. The first column is always
/// there. Others are left out without a name, or with one that was there before.
pub(crate) fn table(files: &mut dyn Files, name: &str) -> Result<Value, String> {
    let path = path(name, ".csv");
    let t = Table::read(&read(files, &path, name, ".csv")?);
    let mut seen = HashSet::new();
    let columns: Vec<usize> = (0..t.columns()).filter(|c| { let n = t.raw(0, *c); seen.insert(n) && (*c == 0 || !n.is_empty()) }).collect();
    // An empty line is no row.
    let lines: Vec<usize> = (1..t.rows()).filter(|r| (0..t.columns()).any(|c| !t.raw(*r, c).is_empty())).collect();
    let mut rows: Vec<Vec<Value>> = lines.iter().map(|_| Vec::with_capacity(columns.len())).collect();
    let mut formulas = vec![];
    for (place, c) in columns.iter().enumerate() {
        let is_formula = |r: usize| t.raw(r, *c).starts_with('=');
        let cells: Vec<Cell> = lines.iter().map(|r| if is_formula(*r) { Cell::Empty } else { t.plain(*r, *c) }).collect();
        let any = |is: fn(&Cell) -> bool| cells.iter().any(is);
        // A column has one type, so "007" stays what it is beside a word.
        let words = any(|c| matches!(c, Cell::Text(_))) || (any(|c| matches!(c, Cell::Number(_))) && any(|c| matches!(c, Cell::Yes(_))));
        for (i, (cell, line)) in cells.into_iter().zip(&lines).enumerate() {
            if is_formula(*line) { formulas.push((i, place)); }
            rows[i].push(match cell { Cell::Empty => Value::Null, _ if words => t.raw(*line, *c).into(), Cell::Number(n) => n.into(), Cell::Yes(is) => is.into(), Cell::Text(text) => (*text).into() });
        }
    }
    let first = formulas.iter().min().map(|(row, place)| format!("{path} {}{}", letters(columns[*place]), lines[*row] + 1));
    let names: Vec<&str> = columns.iter().map(|c| t.raw(0, *c)).collect();
    Ok(json!({ "names": names, "rows": rows, "formulas": formulas, "first": first }))
}

/// Gives the text of a .json file, which is right JSON.
pub(crate) fn data(files: &mut dyn Files, name: &str) -> Result<String, String> {
    let path = path(name, ".json");
    let text = read(files, &path, name, ".json")?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    serde_json::from_str::<serde::de::IgnoredAny>(text).map_err(|e| format!("{path} is not right JSON: {e}."))?;
    Ok(text.into())
}

/// The file that code means: one in data/, or with a folder in its name one from the project's folder on.
fn path(name: &str, ending: &str) -> String { if name.contains('/') { format!("{name}{ending}") } else { format!("data/{name}{ending}") } }

/// What code calls a file.
fn called<'a>(path: &'a str, ending: &str) -> Option<&'a str> {
    let name = path.strip_suffix(ending)?;
    Some(name.strip_prefix("data/").filter(|n| !n.contains('/')).unwrap_or(name))
}

fn read(files: &mut dyn Files, path: &str, name: &str, ending: &str) -> Result<String, String> {
    let why = match files.text(path) { Ok(text) => return Ok(text), Err(why) => why };
    // It is there and cannot be read, or nobody knows.
    let Some(all) = files.tables().filter(|all| !all.iter().any(|f| f == path)) else { return Err(why) };
    let what = if ending == ".csv" { format!("table {name}") } else { format!("{name}.json") };
    let place = if name.contains('/') { "" } else { " in data/" };
    // Its ending is no part of its name.
    let near = hint(name.strip_suffix(ending).unwrap_or(name), all.iter().filter_map(|f| called(f, ending)));
    Err(format!("There is no {what}{place}.{near}"))
}

/// What a spreadsheet calls a column: A to Z, then AA.
fn letters(column: usize) -> String {
    let (mut out, mut left) = (String::new(), column + 1);
    while left > 0 { out.insert(0, (b'A' + ((left - 1) % 26) as u8) as char); left = (left - 1) / 26; }
    out
}

#[test]
fn columns_have_letters() { assert_eq!([0, 2, 25, 26, 51, 52, 701, 702].map(letters), ["A", "C", "Z", "AA", "AZ", "BA", "ZZ", "AAA"]); }
