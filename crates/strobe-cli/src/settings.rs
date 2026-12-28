//! strobe settings: lists, reads, changes and checks the settings, yours and the project's.
use serde_json::{Value, json};
use std::path::Path;
use strobe_core::settings::{File, From, Got, Home, Kind, Place, Setting};
use strobe_core::{Settings, yaml};

const WAYS: &str = "strobe settings                          what is not the default, and where it is written
strobe settings list [word]              all of them, or those with a word in the name or explanation
strobe settings get <name>
strobe settings set <name> <value>       --here: for this project
strobe settings unset <name>             back to the default, or to yours with --here; also a whole layouts.<name>
strobe settings rename <name> <new>      another name for something you named: layouts.Night Evening
strobe settings check                    every mistake, with its line
strobe settings example <file>           a whole file with explanations: preferences, layouts, shortcuts or project
strobe settings files                    where each file lies, and whether it is there
--json goes with each";

/// Does it and gives the exit code: 0 when all went well, 1 for an error or when the check found something.
pub fn run(list: &[String]) -> i32 {
    let json = list.iter().any(|a| a == "--json");
    match done(list, json) {
        Ok(code) => code,
        Err(e) => { if json { println!("{}", json!({ "error": e })); } else { eprintln!("{e}"); } 1 }
    }
}

fn done(list: &[String], json: bool) -> Result<i32, String> {
    let (mut words, mut here) = (vec![], false);
    for a in list {
        match a.as_str() { "--json" => {} "--here" => here = true, a if a.starts_with("--") => return Err(format!("strobe settings does not know {a}. It takes --here and --json.")), a => words.push(a) }
    }
    if here && !matches!(words.first(), Some(&("set" | "unset"))) { return Err("--here goes with set and unset.".into()) }
    let project = crate::around(Path::new("."));
    if here && let Err(e) = &project { return Err(e.clone()) }
    let mut all = Settings::open(&Home::here(), project.as_ref().ok());
    let place = if here { Place::Project } else { Place::Mine };
    match words.as_slice() {
        [] => {
            let changed: Vec<Got> = all.all().into_iter().filter(|g| g.changed).collect();
            if json { println!("{}", json!(changed)); return Ok(0) }
            if changed.is_empty() { println!("Everything is at its default. strobe settings list shows what there is."); }
            let wide = changed.iter().map(|g| g.name.chars().count() + shown(&g.value).chars().count()).max().unwrap_or(0) + 2;
            for g in &changed { println!("{:wide$}   {}", format!("{}: {}", g.name, shown(&g.value)), written(g)); }
            for f in all.wrong() { eprintln!("{f}"); }
        }
        ["list", word @ ..] => {
            let word = word.join(" ").to_lowercase();
            let found: Vec<(&Setting, Got)> = all.all().into_iter().filter_map(|g| Some((all.setting(&g.name).ok()?, g))).filter(|(s, g)| g.name.to_lowercase().contains(&word) || s.about(&g.name).to_lowercase().contains(&word)).collect();
            if json { println!("{}", Value::from(found.iter().map(|(s, g)| whole(&all, s, g)).collect::<Vec<_>>())); return Ok(0) }
            if found.is_empty() { return Err(format!("No setting has \"{word}\" in its name or explanation. strobe settings list shows them all.")) }
            for (s, g) in found { println!("{}: {}{}\n    {} It takes {}.", g.name, shown(&g.value), if g.from == From::Default { String::new() } else { format!("   {}", written(&g)) }, s.about(&g.name), s.kind.takes()); }
        }
        ["get", name] => { let g = all.get(name)?; if json { println!("{}", whole(&all, all.setting(name)?, &g)); } else { println!("{}", shown(&g.value)); } }
        ["set", name, value] => {
            let value = read(all.setting(name)?.kind, value);
            all.set(name, Some(value), place)?;
            tell(&all, name, here, json)?;
        }
        ["unset", name] => {
            all.set(name, None, place)?;
            if all.setting(name).is_ok() { tell(&all, name, here, json)?; }
            else if json { println!("{}", json!({ "unset": name })); }
            else { println!("{name} is out of your file."); }
        }
        ["rename", name, to] => {
            all.rename(name, to)?;
            if json { println!("{}", json!({ "renamed": name, "to": to })); } else { println!("{name} is called {to} now."); }
        }
        ["check"] => {
            let wrong = all.wrong();
            if json { println!("{}", json!(wrong)); } else { for f in &wrong { println!("{f}"); } }
            return Ok(i32::from(!wrong.is_empty()))
        }
        ["example", word] => {
            let file = File::ALL.into_iter().find(|f| f.word() == *word || f.name() == *word || f.name().strip_suffix(".yaml") == Some(word)).ok_or_else(|| format!("There is no settings file {word}. There are {}.", File::ALL.map(File::word).join(", ")))?;
            let text = all.explained(file);
            if json { println!("{}", json!({ "file": file.name(), "text": text })); } else { print!("{text}"); }
        }
        ["files"] => {
            let files = all.places();
            if json { println!("{}", Value::from(files.iter().map(|(f, p)| json!({ "file": f.name(), "path": p, "there": p.exists() })).collect::<Vec<_>>())); return Ok(0) }
            for (_, p) in files { println!("{}{}", p.display(), if p.exists() { "" } else { "   not there" }); }
        }
        _ => return Err(WAYS.into()),
    }
    Ok(0)
}

/// A value from the shell, as YAML. There, #fff would be a comment.
fn read(kind: Kind, text: &str) -> Value {
    let quoted = text.len() > 1 && ['"', '\''].iter().any(|q| text.starts_with(*q) && text.ends_with(*q));
    // Keys are words too, but for a list of them: [ctrl+z, ctrl+y].
    let keys = kind == Kind::Keys && !text.contains(' ') && !text.ends_with(']');
    if text.trim().is_empty() || text.starts_with('#') || ((kind == Kind::Words || keys) && !quoted) { return text.into() }
    yaml::read(text).unwrap_or_else(|_| text.into())
}

/// A value for people and shells: words without quotes.
fn shown(v: &Value) -> String { match v { Value::String(s) => s.clone(), v => yaml::text(v).trim_end().into() } }

fn written(g: &Got) -> String { match (&g.file, g.line) { (Some(f), Some(n)) => format!("{}:{n}", f.display()), (Some(f), None) => f.display().to_string(), _ => "the default".into() } }

/// All there is to know about a setting.
fn whole(all: &Settings, s: &Setting, g: &Got) -> Value {
    let mut v = json!(g);
    (v["default"], v["about"], v["takes"], v["part"]) = (all.usual(s, &g.name), s.about(&g.name).into(), s.kind.takes().into(), s.part.into());
    v["place"] = match s.place { Place::Mine => "mine", Place::Project => "project", Place::Both => "both" }.into();
    v
}

/// Says what counts after a change.
fn tell(all: &Settings, name: &str, here: bool, json: bool) -> Result<(), String> {
    let g = all.get(name)?;
    if json { println!("{}", whole(all, all.setting(name)?, &g)); return Ok(()) }
    println!("{} is {} now: {}.{}", g.name, shown(&g.value), written(&g), if !here && g.from == From::Project { " In this project, its own value wins." } else { "" });
    Ok(())
}
