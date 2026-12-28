//! strobe test: checks a project, runs its rule tests and plays its scripts, with one short answer.
use crate::play::{data, draw, place};
use serde_json::json;
use std::path::Path;
use std::time::Duration;
use strobe_code::tests::{Part, Rules, Tested, What, run as test};
use strobe_core::Project;

const NOT_STARTED: i32 = 2;

fn args(list: &[String]) -> Result<(Vec<String>, What, bool), String> {
    let (mut plain, mut what, mut json) = (vec![], What { draw, ..Default::default() }, false);
    let mut it = list.iter();
    while let Some(word) = it.next() {
        match word.as_str() {
            "--json" => json = true,
            "--only" => what.only = Some(match it.next().map(String::as_str) { Some("check") => Part::Check, Some("rules") => Part::Rules, Some("play") => Part::Play, _ => return Err("--only needs check, rules or play.".into()) }),
            "--seconds" => what.most = it.next().and_then(|n| n.parse().ok()).filter(|n| (0.0..=86400.0).contains(n)).map(Duration::from_secs_f64).ok_or("--seconds needs a number from 0 to 86400.")?,
            "--seed" => what.seed = Some(it.next().and_then(|n| n.parse().ok()).ok_or("--seed needs a whole number from 0 to 4294967295.")?),
            "--games" => what.games = Some(it.next().and_then(|n| n.parse().ok()).filter(|n| (1..=1_000_000).contains(n)).ok_or("--games needs a whole number from 1 to 1000000.")?),
            w if w.starts_with("--") => return Err(format!("strobe test does not know {w}. It takes --only, --seed, --games, --seconds and --json.")),
            w => plain.push(w.to_owned()),
        }
    }
    if what.seed.is_some() && what.games.is_some() { return Err("--seed plays one game and --games many. Give one of them.".into()) }
    if what.seed.is_some() && what.only.is_some_and(|o| o != Part::Rules) { return Err("--seed plays one game of a rule test. Leave out --only.".into()) }
    Ok((plain, what, json))
}

/// The project, and the words after it. The first word may be a folder, but one inside the project we are in is a word.
fn choose(mut plain: Vec<String>) -> Result<(Project, Vec<String>), String> {
    let here = crate::around(Path::new("."));
    let folder = plain.first().filter(|w| Path::new(w).is_dir()).cloned();
    let project = match (folder, here) {
        (Some(f), here) => {
            let there = crate::around(Path::new(&f))?;
            let inside = here.is_ok_and(|h| h.root() == there.root()) && std::fs::canonicalize(&f).is_ok_and(|f| f != there.root()) && !f.split('/').all(|p| matches!(p, "" | "." | ".."));
            if !inside { plain.remove(0); }
            there
        }
        (None, here) => here?,
    };
    let words = plain.into_iter().map(|w| w.strip_prefix("./").unwrap_or(&w).to_owned()).filter(|w| !w.is_empty()).collect();
    Ok((project, words))
}

/// Does it and gives the exit code: 0 when all is well, 1 when there is something to mend, 2 when it could not start.
pub fn run(list: &[String]) -> i32 {
    let told = args(list).and_then(|(plain, what, json)| { let (project, words) = choose(plain)?; Ok((project, What { words, ..what }, json)) });
    let refuse = |says: String| { if list.iter().any(|a| a == "--json") { say!("{}", json!({ "ok": false, "error": says })); } else { complain!("{says}"); } NOT_STARTED };
    let (project, what, json) = match told { Ok(t) => t, Err(e) => return refuse(e) };
    let t = test(&project, &what, &mut |_| {});
    if let Some(seed) = what.seed && t.count() == 0 && t.not_run.is_empty() && t.rules.as_ref().is_none_or(|r| r.failed.is_empty()) {
        return refuse(format!("No test here{} plays many games, so there is none with the seed {seed}. See: .agents/skills/game-testing/SKILL.md", if what.words.is_empty() { String::new() } else { format!(" with {} in its path or name", what.words.join(" or ")) }))
    }
    // A word with a mistake in it must not look as if all were well.
    if !what.words.is_empty() && what.only != Some(Part::Check) && t.count() == 0 && t.not_run.is_empty() && t.rules.as_ref().is_none_or(|r| r.failed.is_empty()) {
        return refuse(format!("No test has {} in its path or name.", what.words.join(" or ")))
    }
    let note = strobe_core::guides::untold(&project).then_some(crate::tools::UNTOLD);
    if json {
        let mut all = data(&t);
        // It is no finding, so it stands beside them.
        if let Some(note) = note && let Some(end) = all.trim_end().strip_suffix('}').map(str::len) { all.truncate(end); all += &format!(",\"note\":{}}}", json!(note)); }
        say!("{all}");
    } else { say!("{}{}", answer(&t, &what), note.map_or(String::new(), |n| format!("{n}\n"))); }
    i32::from(!t.ok)
}

fn many(n: usize, what: &str) -> String { format!("{n} {what}{}", if n == 1 { "" } else { "s" }) }

/// "300 games in 6.2 seconds"
fn games(t: &Tested) -> Option<String> { t.rules.as_ref()?.games.as_ref().map(|g| format!("{} in {:.1} seconds", many(g.count, "game"), g.seconds)) }

/// "3 of 49 rule tests, because of test.only", or "49 rule tests".
fn counted(r: &Rules, what: &str) -> String {
    match r.only { Some(n) => format!("{n} of {}, because of test.only", many(r.count, what)), None => many(r.count, what) }
}

fn answer(t: &Tested, what: &What) -> String {
    let mut out = String::new();
    let seconds = format!("{:.1} seconds", t.seconds);
    let empty = t.count() == 0 && what.only != Some(Part::Check);
    let none = format!("This project has no {} yet.\n", match what.only { Some(Part::Rules) => "rule tests", Some(Part::Play) => "play scripts", _ => "tests" });
    if t.ok {
        if empty { return none }
        let mut ran = vec![];
        let skipped = t.rules.as_ref().map_or(0, |r| r.skipped);
        if let Some(r) = t.rules.as_ref().filter(|r| r.count > 0) { ran.push(if r.only.is_some() { format!("{},", counted(r, "rule test")) } else { many(r.count - r.skipped, "rule test") }); }
        if let Some(p) = t.play.as_ref().filter(|p| p.count > 0) { ran.push(many(p.count, "play script")); }
        if ran.is_empty() { return format!("Nothing to mend, in {seconds}.\n") }
        let ran = ran.join(" and ");
        return format!("{ran} passed in {seconds}.{}{}\n", games(t).map_or(String::new(), |g| format!(" {g}.")), match skipped { 0 => String::new(), 1 => " 1 was skipped.".into(), n => format!(" {n} were skipped.") })
    }
    let mut line = |text: String| { out += &text; out.push('\n'); };
    if let Some(found) = t.check.as_ref().filter(|f| !f.is_empty()) {
        line(format!("strobe check: {}", many(found.len(), "finding")));
        for f in found { line(format!("  {f}")); }
    }
    let failed = |n: usize| if n == 0 { "none failed".into() } else { format!("{n} failed") };
    if let Some(r) = t.rules.as_ref().filter(|r| r.count > 0 || !r.failed.is_empty()) {
        line(format!("Rules: {}, {}{}{}", counted(r, "test"), failed(r.failed.len()), games(t).map_or(String::new(), |g| format!(", {g}")), if r.skipped > 0 { format!(", {} skipped", r.skipped) } else { String::new() }));
        for f in &r.failed {
            line(format!("  {}  {}", place(&f.path, f.line, 0), f.name));
            line(format!("    {}{}", f.says, f.from.as_ref().map_or(String::new(), |p| format!("   (from {p})"))));
            for p in &f.printed { line(format!("    printed: {p}")); }
        }
    }
    if let Some(p) = t.play.as_ref().filter(|p| p.count > 0) {
        line(format!("Play: {}, {}", many(p.count, "script"), failed(p.failed.len())));
        for script in &p.failed { for w in &script.wrong {
            let step = w.step.map_or(String::new(), |n| format!("step {n}  "));
            let of = if w.path == script.path { String::new() } else { format!("   (in {})", script.path) };
            line(format!("  {}{step}{}{of}", if w.path.is_empty() { String::new() } else { place(&w.path, w.line, 0) + "  " }, w.says));
        } }
    }
    if !t.not_run.is_empty() { line(format!("Stopped before the end, so these were not run, or not all of them: {}", t.not_run.join(", "))); }
    if empty && t.not_run.is_empty() { out += &none; }
    let n = t.to_mend();
    out + &format!("{} to mend. {seconds}.\n", if n == 1 { "1 thing".into() } else { format!("{n} things") })
}
