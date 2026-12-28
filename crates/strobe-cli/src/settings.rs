//! strobe settings: lists, reads, changes and checks the settings, yours and the project's.
use crate::tools::{Answer, Wrong, listed};
use serde_json::{Value, json};
use strobe_core::settings::{File, From, Got, Home, Kind, Place, Setting};
use strobe_core::{Project, Settings, models, web, yaml};

/// What can be done, as the first word in the shell and as "do" everywhere else.
pub const WAYS: [&str; 10] = ["list", "get", "set", "unset", "rename", "check", "try", "example", "files", "changed"];

pub const MORE: &str = "strobe settings                          what is not the default, and where it is written
strobe settings list [word]              all of them, or those with a word in the name or explanation
strobe settings get <name>
strobe settings set <name> <value>       --here: for this project
strobe settings unset <name>             back to the default, or to yours with --here; also a whole layouts.<name>
strobe settings rename <name> <new>      another name for something you named: layouts.Night Evening
strobe settings check                    every mistake, with its line; nothing when all is well
strobe settings example <file>           a whole file with explanations: preferences, layouts, shortcuts, models, keys or project
strobe settings set keys.<name> -        asks for a key without showing it, or takes it from the pipe. No key is ever shown
strobe settings try models.<slot>.<name> asks a model behind a web address for one small thing. This may cost something
strobe settings files                    where each file lies, and whether it is there";

/// The words after "strobe settings" as fields: "list new shapes" looks for both words together.
pub fn words(words: &[String]) -> Result<Vec<(&'static str, String)>, Wrong> {
    let Some((way, rest)) = words.split_first() else { return Ok(vec![]) };
    let mut out = vec![("do", way.clone())];
    if way == "list" { if !rest.is_empty() { out.push(("about", rest.join(" "))); } return Ok(out) }
    let most: usize = match way.as_str() { "set" | "rename" => 2, "get" | "unset" | "example" | "try" => 1, _ => 0 };
    // A word that is no way at all is told as that.
    if WAYS.contains(&way.as_str()) && rest.len() > most { return Err(Wrong::written(format!("strobe settings {way} takes {}, and {} is one too many.", ["nothing more", "one name", "a name and a value"][most], if way == "set" && is_key(&rest[0]) { "a word" } else { &rest[most] }), "A value with spaces needs quotes.")) }
    out.extend(["name", "value"].into_iter().zip(rest.iter().cloned()));
    Ok(out)
}

/// Whether this is the name of a key, whose value is never repeated.
pub fn is_key(name: &str) -> bool { name.starts_with("keys.") }

/// Does it, for the project if there is one.
pub fn run(project: Option<&Project>, input: &Value) -> Result<Answer, Wrong> {
    let here = input["here"] == true;
    let way = input["do"].as_str().unwrap_or("changed");
    if here && !matches!(way, "set" | "unset") { return Err(Wrong::written("--here goes with set and unset.", "Without it, the project's own values count already.")) }
    if here && project.is_none() { return Err(Wrong::new("no-project", "Which project?", Some("Say it with --project <folder>.".into()))) }
    let name = || input["name"].as_str().ok_or_else(|| Wrong::new("missing-field", format!("strobe settings {way} needs a name, such as {}.", match way { "example" => "preferences", "try" => "models.image.drawings", _ => "drawing.width" }), Some("strobe settings list shows them all.".into())));
    let mut all = Settings::open(&Home::here(), project);
    let place = if here { Place::Project } else { Place::Mine };
    let known = |all: &Settings, name: &str| all.setting(name).map_err(|e| Wrong::new("unknown-setting", e, None));
    let lines = |l: Vec<String>| l.join("\n");
    Ok(match way {
        "changed" => {
            let changed: Vec<Got> = all.all().into_iter().filter(|g| g.changed).collect();
            let wide = changed.iter().map(|g| g.name.chars().count() + shown(&g.value).chars().count()).max().unwrap_or(0) + 2;
            let mut out: Vec<String> = changed.iter().map(|g| format!("{:wide$}   {}", format!("{}: {}", g.name, shown(&g.value)), written(g))).collect();
            if changed.is_empty() { out.push("Everything is at its default. strobe settings list shows what there is.".into()); }
            out.extend(all.wrong().iter().map(|f| format!("Wrong: {f}")));
            out.extend(all.remarks().iter().map(|m| format!("Note: {}", m.found)));
            Answer::new(lines(out), json!(changed))
        }
        "list" => {
            let word = input["about"].as_str().unwrap_or_default().to_lowercase();
            let found: Vec<(&Setting, Got)> = all.all().into_iter().filter_map(|g| Some((all.setting(&g.name).ok()?, g))).filter(|(s, g)| g.name.to_lowercase().contains(&word) || s.about(&g.name).to_lowercase().contains(&word)).collect();
            let text = if found.is_empty() { format!("No setting has \"{word}\" in its name or explanation. strobe settings list shows them all.") }
                else { lines(found.iter().map(|(s, g)| format!("{}: {}{}\n    {} It takes {}.", g.name, shown(&g.value), if g.from == From::Default { String::new() } else { format!("   {}", written(g)) }, s.about(&g.name), s.kind.takes())).collect()) };
            Answer::new(text, found.iter().map(|(s, g)| whole(&all, s, g)).collect::<Vec<_>>().into())
        }
        "get" => { let name = name()?; let s = known(&all, name)?; let g = all.get(name)?; Answer::new(shown(&g.value), whole(&all, s, &g)) }
        "set" => {
            let name = name()?;
            let kind = known(&all, name)?.kind;
            let value = match &input["value"] {
                Value::Null => return Err(Wrong::new("missing-field", format!("strobe settings set needs a value for {name}."), Some(format!("It takes {}.", kind.takes())))),
                Value::String(s) => read(kind, s),
                v => v.clone(),
            };
            all.set(name, Some(value), place)?;
            tell(&all, name, here)?
        }
        "unset" => {
            let name = name()?;
            all.set(name, None, place)?;
            if all.setting(name).is_ok() { tell(&all, name, here)? } else { Answer::new(format!("{name} is out of your file."), json!({ "unset": name })) }
        }
        "rename" => {
            let name = name()?;
            let to = input["value"].as_str().ok_or_else(|| Wrong::new("missing-field", format!("What is {name} to be called?"), Some("An example: strobe settings rename layouts.Night Evening".into())))?;
            all.rename(name, to)?;
            Answer::new(format!("{name} is called {to} now."), json!({ "renamed": name, "to": to }))
        }
        "check" => {
            let wrong = all.wrong();
            let notes = all.remarks();
            let text = if wrong.is_empty() && notes.is_empty() { "Nothing is wrong.".into() } else { lines(wrong.iter().map(|f| f.to_string()).chain(notes.iter().map(|m| format!("Note: {}", m.found))).collect()) };
            Answer { found: !wrong.is_empty(), ..Answer::new(text, json!(wrong)) }
        }
        "try" => tried(&all, name()?)?,
        "example" => {
            let word = name()?;
            let file = File::ALL.into_iter().find(|f| f.word() == word || f.name() == word || f.name().strip_suffix(".yaml") == Some(word)).ok_or_else(|| Wrong::written(format!("There is no settings file {word}."), format!("There are {}.", listed(&File::ALL.map(File::word)))))?;
            let text = all.explained(file);
            Answer::new(text.clone(), json!({ "file": file.name(), "text": text }))
        }
        _ => {
            let files = all.places();
            Answer::new(lines(files.iter().map(|(_, p)| format!("{}{}", p.display(), if p.exists() { "" } else { "   not there" })).collect()), files.iter().map(|(f, p)| json!({ "file": f.name(), "path": p, "there": p.exists() })).collect::<Vec<_>>().into())
        }
    })
}

/// Asks a model behind a web address for one small thing. The files go into a folder of their own.
fn tried(all: &Settings, name: &str) -> Result<Answer, Wrong> {
    let hint = || Some("An example: strobe settings try models.image.drawings".into());
    let parts: Vec<&str> = name.splitn(3, '.').collect();
    let (slot, entry) = match parts[..] {
        ["models", slot] => (slot, models::usual(all, slot)?.0),
        ["models", slot, entry] => (slot, entry.trim_matches('"').to_owned()),
        _ => return Err(Wrong::new("wrong-value", format!("{name} is no model."), hint())),
    };
    let model = match models::entry(all, slot, &entry)? {
        models::Model::Web(w) => w,
        _ => return Err(Wrong::new("not-possible", "Only a model behind a web address can be tried yet. This one was checked: its file is there.", None)),
    };
    let into = models::tries(all.home());
    match web::try_out(&model, &models::sample(slot), &into, &|_| true) {
        (Ok(files), answer) => Ok(Answer::new(files.iter().map(|f| f.display().to_string()).collect::<Vec<_>>().join("\n"), json!({ "files": files, "answer": answer }))),
        (Err(says), answer) => Err(Wrong::new("failed", says, answer.map(|a| format!("The answer was:\n{a}")))),
    }
}

/// A value from the shell, as YAML. There, #fff would be a comment.
fn read(kind: Kind, text: &str) -> Value {
    let quoted = text.len() > 1 && ['"', '\''].iter().any(|q| text.starts_with(*q) && text.ends_with(*q));
    // Keys are words too, but for a list of them: [ctrl+z, ctrl+y].
    let keys = kind == Kind::Keys && !text.contains(' ') && !text.ends_with(']');
    if text.trim().is_empty() || text.starts_with('#') || kind == Kind::Key || ((kind == Kind::Words || keys) && !quoted) || (kind == Kind::Command && !text.starts_with('[')) { return text.into() }
    yaml::read(text).unwrap_or_else(|_| text.into())
}

/// A value for people and shells: words without quotes.
fn shown(v: &Value) -> String { match v { Value::String(s) if s.is_empty() => "\"\"".into(), Value::String(s) => s.clone(), v => yaml::text(v).trim_end().into() } }

fn written(g: &Got) -> String { match (&g.file, g.line) { (Some(f), Some(n)) => format!("{}:{n}", f.display()), (Some(f), None) => f.display().to_string(), _ if g.from != From::Default => "the environment".into(), _ => "the default".into() } }

/// All there is to know about a setting.
fn whole(all: &Settings, s: &Setting, g: &Got) -> Value {
    let mut v = json!(g);
    (v["default"], v["about"], v["takes"], v["part"]) = (all.usual(s, &g.name), s.about(&g.name).into(), s.kind.takes().into(), s.part.into());
    v["place"] = match s.place { Place::Mine => "mine", Place::Project => "project", Place::Both => "both" }.into();
    v
}

/// Says what counts after a change.
fn tell(all: &Settings, name: &str, here: bool) -> Result<Answer, Wrong> {
    let g = all.get(name)?;
    if is_key(name) {
        // It may be in the environment, which wins.
        let wins = if g.from != From::Default && g.file.is_none() { " That wins over keys.yaml." } else { "" };
        return Ok(Answer::new(format!("{} is {}.{wins}", g.name, shown(&g.value)), whole(all, all.setting(name)?, &g)))
    }
    let text = format!("{} is {} now: {}.{}", g.name, shown(&g.value), written(&g), if !here && g.from == From::Project { " In this project, its own value wins." } else { "" });
    Ok(Answer::new(text, whole(all, all.setting(name)?, &g)))
}
