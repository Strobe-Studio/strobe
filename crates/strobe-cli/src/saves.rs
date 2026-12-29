//! strobe saves: what games have saved in the Play tab.
use crate::tools::{Answer, Wrong, listed, quoted};
use serde_json::{Value, json};
use std::time::{SystemTime, UNIX_EPOCH};
use strobe_core::saves::Saved;
use strobe_core::summary::{many};
use strobe_core::{Project, Saves};
use strobe_game::hint;

/// "2026-12-28 23:19 UTC"
fn date(when: SystemTime) -> String {
    let s = when.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let (mut days, mut year) = (s / 86400, 1970);
    let leap = |y: u64| y.is_multiple_of(4) && (!y.is_multiple_of(100) || y.is_multiple_of(400));
    while days >= 365 + u64::from(leap(year)) { days -= 365 + u64::from(leap(year)); year += 1; }
    let mut month = 1;
    for long in [31, 28 + u64::from(leap(year)), 31, 30, 31, 30, 31, 31, 30, 31, 30, 31] { if days < long { break } days -= long; month += 1; }
    format!("{year}-{month:02}-{:02} {:02}:{:02} UTC", days + 1, s / 3600 % 24, s / 60 % 60)
}

pub fn run(p: &Project, input: &Value) -> Result<Answer, Wrong> {
    let saves = Saves::of(p);
    let mut all = saves.list();
    if let Some(name) = input["name"].as_str() {
        if !all.iter().any(|s| s.name == name) {
            let near = hint(name, all.iter().map(|s| s.name.as_str()));
            return Err(Wrong::new("unknown-save", format!("Nothing is saved as \"{name}\".{near}"), Some("See: strobe saves".into())))
        }
        all.retain(|s| s.name == name);
    }
    let (forget, tries) = (input["forget"] == true, input["try"] == true);
    if forget && !tries { for s in &all { saves.forget(&s.name)?; } }
    let when = |s: &Saved| s.when.map(date);
    let names: Vec<String> = all.iter().map(|s| quoted(&s.name)).collect();
    let text = if all.is_empty() { "Nothing is saved.".into() } else if forget { format!("{} {}.", listed(&names), match (tries, all.len()) { (true, _) => "would be forgotten", (_, 1) => "is forgotten", _ => "are forgotten" }) } else {
        let sizes: Vec<String> = all.iter().map(|s| many(s.bytes as usize, "byte")).collect();
        let wide = |of: &[String]| of.iter().map(|t| t.chars().count()).max().unwrap_or(0);
        let (a, b) = (wide(&names), wide(&sizes));
        names.iter().zip(&sizes).zip(&all).map(|((n, size), s)| format!("{n:a$}   {size:>b$}   {}", when(s).unwrap_or_default())).collect::<Vec<_>>().join("\n")
    };
    Ok(Answer::new(text, json!({ "saves": all.iter().map(|s| json!({ "name": s.name, "bytes": s.bytes, "saved": when(s) })).collect::<Vec<_>>(), "forgotten": forget && !tries })))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn days_are_counted() {
        for (s, says) in [(0, "1970-01-01 00:00 UTC"), (951_782_399, "2000-02-28 23:59 UTC"), (951_782_400, "2000-02-29 00:00 UTC"), (1_735_689_599, "2024-12-31 23:59 UTC"), (1_798_499_976, "2026-12-28 23:19 UTC")] { assert_eq!(date(UNIX_EPOCH + Duration::from_secs(s)), says); }
    }
}
