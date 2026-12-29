//! How one types the commands: words and options become the input of a tool, and its answer is printed. Nothing about a
//! single tool stands here, for its options come from its schema. The manner is in docs/design/command-line.md.
use crate::tools::{self, Answer, Group, Place, TEXT, TOOLS, Tool, Wrong, listed, takes};
use crate::words::{self, Run, WORDS, Word, unknown};
use crate::{doctor, history, notes, out, settings, window};
use serde_json::{Map, Value, json};
use std::io::{IsTerminal, Read};
use std::path::Path;
use strobe_game::hint;

/// Fields that hold a path in the project. In the shell it may also count from where one stands.
pub(crate) const PATHS: [&str; 2] = ["path", "in"];

/// What goes with every command.
#[derive(Default)]
pub(crate) struct Common { json: bool, project: Option<String> }

/// Does what was typed and gives the exit code: 0 done, 1 it did not work or something was found, 2 it was written wrong.
pub fn main(args: Vec<String>) -> i32 {
    // Also when the mistake comes before we got to it.
    let json = args.iter().any(|a| a == "--json");
    match run(args) {
        Ok(code) => code,
        Err(w) => { if json { say!("{}", w.data()); } else { complain!("{w}"); } w.exit() }
    }
}

fn run(args: Vec<String>) -> Result<i32, Wrong> {
    let (mut common, mut at) = (Common::default(), 0);
    while let Some(a) = args.get(at) { match common.take(a, args.get(at + 1))? { 0 => break, n => at += n } }
    let Some(name) = args.get(at) else { return Ok(show(&overview())) };
    let rest = &args[at + 1..];
    match name.as_str() {
        "--help" | "-h" => return Ok(show(&overview())),
        "--version" | "-V" => return Ok(show(concat!("strobe ", env!("CARGO_PKG_VERSION")))),
        "help" => return match rest.iter().find(|a| !a.starts_with('-')) { None if rest.iter().any(|a| a == "--help" || a == "-h") => page(name).map(|p| show(&p)), None => Ok(show(&overview())), Some(name) => page(name).map(|p| show(&p)) },
        a if a.starts_with('-') => return Err(Wrong::new("unknown-field", format!("strobe does not know {a}."), Some("It takes --help and --version, or a command: \"strobe help\" lists all.".into()))),
        _ => {}
    }
    if let Some(tool) = tools::find(name) {
        let Some(input) = typed(tool, rest, &mut common)? else { return page(name).map(|p| show(&p)) };
        let told = tool.name == "settings" && input["do"] == "set" && input["name"].as_str().is_some_and(settings::is_key) && !rest.iter().any(|a| a == "-" || a == "--value=-");
        // Here one wants to see how it is typed.
        return with(tool, input, &common).map_err(|w| if w.code == "missing-field" && w.hint.as_ref().is_some_and(|h| h.ends_with(tool.example)) { Wrong { hint: Some(format!("An example: {}", tool.shell[0])), ..w } } else { w }).inspect(|_| if told { complain!("The key stands in the history of your shell now. With - in its place, Strobe asks for it and does not show it."); })
    }
    let Some(word) = words::find(name) else { return Err(no_command(name)) };
    if rest.iter().any(|a| a == "--help" || a == "-h") { return page(name).map(|p| show(&p)) }
    let mut plain = vec![];
    let mut it = 0;
    while let Some(a) = rest.get(it) { match common.take(a, rest.get(it + 1))? { 0 => { plain.push(a.clone()); it += 1; } n => it += n } }
    if common.project.is_some() && !word.folder { return Err(unknown(name, "--project", word.options.iter().map(|o| o.0.to_owned()).chain(["--json".into()]).collect())) }
    match word.run {
        Run::Shell => done(&plain, &common),
        Run::Answers(run) => { plain.splice(0..0, common.project.clone()); Ok(answer(run(&plain)?, &common)) }
        Run::Itself(run) => { plain.splice(0..0, common.project); if common.json { plain.push("--json".into()); } Ok(run(&plain)) }
    }
}

impl Common {
    /// Takes an option that goes with every command. Gives how many words that were.
    fn take(&mut self, a: &str, next: Option<&String>) -> Result<usize, Wrong> {
        if let Some(p) = a.strip_prefix("--project=") { self.project = Some(p.into()); return Ok(1) }
        match a {
            "--json" => { self.json = true; Ok(1) }
            "--project" => { self.project = Some(next.ok_or_else(|| Wrong::new("missing-field", "--project needs a folder.", None))?.clone()); Ok(2) }
            _ => Ok(0),
        }
    }
}

fn no_command(name: &str) -> Wrong { Wrong::new("unknown-command", format!("There is no command \"{name}\".{}", hint(name, all().map(|c| c.0))), Some("\"strobe help\" lists all.".into())) }

/// strobe do <command> <json>
fn done(plain: &[String], common: &Common) -> Result<i32, Wrong> {
    let (name, input) = match plain {
        [name] => (name, "{}".to_owned()),
        [name, json] => (name, if json == "-" { piped()? } else { json.clone() }),
        _ => return Err(Wrong::written("strobe do takes a command and its input as JSON.", "See: strobe help do")),
    };
    let tool = tools::find(name).ok_or_else(|| if words::find(name).is_some() { Wrong::new("unknown-command", format!("strobe do does not have {name}."), Some(format!("Use it by itself: strobe help {name}"))) } else { Wrong { hint: Some("\"strobe commands\" lists all.".into()), ..no_command(name) } })?;
    let input = serde_json::from_str(&input).map_err(|e| Wrong::written(format!("The input of {name} is not JSON: {e}."), format!("An example: {}", tool.example)))?;
    with(tool, input, common)
}

/// Runs a tool in the right project, and prints what it says.
fn with(tool: &Tool, mut input: Value, common: &Common) -> Result<i32, Wrong> {
    if tools::only_looks(tool) { doctor::leave_nothing(); }
    let place = place(tool, &mut input, common.project.as_deref())?;
    let reply = tools::call(&place, tool.name, input)?;
    // The guides in people's projects say that a check prints nothing when all is well.
    let quiet = !common.json && !reply.found && reply.text == "Nothing is wrong.";
    Ok(if quiet { 0 } else { answer(reply, common) })
}

fn answer(a: Answer, common: &Common) -> i32 {
    if common.json { say!("{}", a.data.unwrap_or_else(|| json!({ "text": a.text }))); }
    else if !a.text.is_empty() { out::print(&a.text); }
    i32::from(a.found)
}

fn show(text: &str) -> i32 { out::print(text); 0 }

fn piped() -> Result<String, Wrong> {
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text).map_err(|e| format!("What is piped in could not be read: {e}"))?;
    Ok(text)
}

/// The project that is meant, and the paths in the input as the project says them. A path that is there from where we
/// stand counts from there, and else from the project's folder.
fn place(tool: &Tool, input: &mut Value, said: Option<&str>) -> Result<Place, Wrong> {
    let given: Vec<(&str, std::path::PathBuf)> = PATHS.iter().filter_map(|f| Some((*f, std::fs::canonicalize(input[*f].as_str()?).ok()?))).collect();
    let project = match said {
        Some(folder) => Some(tools::around(tool, Path::new(folder)).map_err(|e| Wrong::new("no-project", e, Some("--project needs the folder of a project.".into())))?),
        None => given.first().and_then(|(_, full)| tools::around(tool, full).ok()).or_else(|| tools::around(tool, Path::new(".")).ok()),
    };
    if let Some(p) = &project { for (field, full) in given { if let Ok(rel) = full.strip_prefix(p.root()) {
        let rel = rel.to_string_lossy().replace('\\', "/");
        if rel.is_empty() { if let Some(o) = input.as_object_mut() { o.remove(field); } } else { input[field] = rel.into(); }
    } } }
    Ok(Place { project })
}

// --- Options from the schema --------------------------------------------------------------

/// Whether a field is long: text, or a list of JSON. Those can come from a file or the pipe.
fn long(field: &Value) -> bool { field["contentMediaType"] == TEXT || field["items"]["type"] == "object" }

pub(crate) fn options(tool: &Tool, schema: &Value) -> Vec<String> {
    let of = |(name, f): (&String, &Value)| [Some(format!("--{name}")), long(f).then(|| format!("--{name}-file"))];
    let mut all: Vec<String> = schema["properties"].as_object().into_iter().flatten().filter(|f| !tool.args.contains(&f.0.as_str()) || long(f.1)).flat_map(of).flatten().collect();
    all.extend(["--json", "--project"].map(String::from));
    all
}

/// What was typed as the input of a tool. None: its help is wanted.
pub(crate) fn typed(tool: &Tool, list: &[String], common: &mut Common) -> Result<Option<Value>, Wrong> {
    let schema = (tool.input)();
    let empty = Map::new();
    let fields = schema["properties"].as_object().unwrap_or(&empty);
    let (mut input, mut plain, mut at) = (Map::new(), vec![], 0);
    let mut pipe = false;
    while let Some(a) = list.get(at) {
        at += 1;
        if a == "--help" || a == "-h" { return Ok(None) }
        let n = common.take(a, list.get(at))?;
        if n > 0 { at += n - 1; continue }
        let Some(option) = a.strip_prefix("--").filter(|o| !o.is_empty()) else { plain.push(a.clone()); continue };
        let (name, mut given) = option.split_once('=').map_or((option, None), |(n, v)| (n, Some(v.to_owned())));
        let file = name.strip_suffix("-file").filter(|n| !fields.contains_key(name) && fields.get(*n).is_some_and(long));
        let name = file.unwrap_or(name);
        let Some(field) = fields.get(name) else { return Err(unknown(tool.name, &format!("--{name}"), options(tool, &schema))) };
        let kind = field["type"].as_str().unwrap_or_default();
        if kind == "boolean" && file.is_none() {
            // Yes or no needs no value, but may have one.
            if given.is_none() && list.get(at).is_some_and(|v| v == "true" || v == "false") { given = Some(list[at].clone()); at += 1; }
            input.insert(name.into(), given.unwrap_or("true".into()).into());
            continue
        }
        let mut next = || -> Option<String> { list.get(at).filter(|v| !v.starts_with("--")).inspect(|_| at += 1).cloned() };
        let missing = || Wrong::new("missing-field", format!("{} needs {}.", a, if file.is_some() { "the path of a file".into() } else { takes(field) }), Some(format!("See: strobe help {}", tool.name)));
        let first = given.or_else(&mut next).ok_or_else(missing)?;
        let value = if file.is_some() {
            let text = std::fs::read_to_string(&first).map_err(|e| Wrong::new("no-file", format!("{first} could not be read as text: {e}"), None))?;
            read_long(field, text)
        } else if kind == "array" {
            let mut all = vec![first];
            while let Some(v) = next() { all.push(v); }
            words_of(field, all, &mut pipe)?
        } else { word(field, first, &mut pipe)? };
        // Of several words, each may have the option again.
        if !long(field) && let (Some(Value::Array(all)), Value::Array(more)) = (input.get_mut(name), &value) { all.extend(more.iter().cloned()); continue }
        if input.insert(name.into(), value).is_some() { return Err(twice(name, long(field))) }
    }
    for (name, value) in places(tool, fields, plain, &mut pipe)? {
        if input.insert(name.clone(), value).is_some() { return Err(twice(&name, long(&fields[&name]))) }
    }
    Ok(Some(input.into()))
}

fn twice(name: &str, long: bool) -> Wrong { Wrong::written(format!("{name} is there twice."), if long { format!("Give it by itself, with --{name}-file, or with - from the pipe: one of them.") } else { "Give it once.".into() }) }

/// The words without an option, each for the field that it stands for.
fn places(tool: &Tool, fields: &Map<String, Value>, plain: Vec<String>, pipe: &mut bool) -> Result<Vec<(String, Value)>, Wrong> {
    if tool.name == "settings" {
        let mut plain = plain;
        // A key with - is asked for, or read from the pipe, so that it stands in no history.
        if let [way, name, value] = &mut plain[..] && way == "set" && settings::is_key(name) && value == "-" { *value = asked_for(name, pipe)?; }
        return Ok(settings::words(&plain)?.into_iter().map(|(n, v)| (n.into(), v.into())).collect())
    }
    let (mut out, mut it) = (vec![], plain.into_iter());
    let first = it.as_slice().first().map(String::as_str);
    let args = match tool.name { "window" => window::args(first), "history" => history::args(first), "notes" => notes::args(first), _ => tool.args };
    for name in args {
        let field = &fields[*name];
        if field["type"] == "array" {
            let all: Vec<String> = it.by_ref().collect();
            if !all.is_empty() { out.push((name.to_string(), words_of(field, all, pipe)?)); }
        } else if let Some(v) = it.next() { out.push((name.to_string(), word(field, v, pipe)?)); }
    }
    if let Some(more) = it.next() { return Err(Wrong::written(format!("strobe {} takes {}, and \"{more}\" is one too many.", tool.name, if args.is_empty() { "only options".into() } else { listed(args) }), format!("Words with spaces need quotes. See: strobe help {}", tool.name))) }
    Ok(out)
}

/// What a long field is, read from a file or the pipe: the text, or a list with one in each line.
fn read_long(field: &Value, text: String) -> Value { if field["type"] == "array" { text.lines().filter(|l| !l.trim().is_empty()).collect::<Vec<_>>().into() } else { text.into() } }

fn from_pipe(pipe: &mut bool) -> Result<String, Wrong> { if std::mem::replace(pipe, true) { Err(Wrong::written("- stands there twice, but there is only one pipe.", "Give the other one with a file.")) } else { piped() } }

/// A key: from the pipe, or typed without being shown.
fn asked_for(name: &str, pipe: &mut bool) -> Result<String, Wrong> {
    if !std::io::stdin().is_terminal() { return Ok(from_pipe(pipe)?.trim().to_owned()) }
    rpassword::prompt_password(format!("{name} (it does not show while you type): ")).map(|k| k.trim().to_owned()).map_err(|e| Wrong::from(format!("The key could not be read: {e}.")))
}

fn word(field: &Value, v: String, pipe: &mut bool) -> Result<Value, Wrong> { if v == "-" && long(field) { Ok(read_long(field, from_pipe(pipe)?)) } else { Ok(v.into()) } }

fn words_of(field: &Value, all: Vec<String>, pipe: &mut bool) -> Result<Value, Wrong> {
    if !long(field) || !all.iter().any(|v| v == "-") { return Ok(all.into()) }
    if all.len() > 1 { return Err(Wrong::written("- reads all of them from the pipe, so nothing else can stand beside it.", "Give them as words, or from the pipe: one of them.")) }
    Ok(read_long(field, from_pipe(pipe)?))
}

// --- Help ---------------------------------------------------------------------------------

/// Every command: its name, its sentence and its group.
pub fn all() -> impl Iterator<Item = (&'static str, &'static str, Group)> { TOOLS.iter().map(|t| (t.name, t.about, t.group)).chain(WORDS.iter().map(|w| (w.name, w.about, w.group))) }

/// All commands on one screen.
pub fn overview() -> String {
    let wide = all().map(|c| c.0.len()).max().unwrap_or(0);
    let mut out = String::from("strobe <command>, in a project's folder or with --project <folder>. --json goes with each.\n");
    for g in Group::ALL {
        out += &format!("{}\n", g.title());
        for (name, about, _) in all().filter(|c| c.2 == g) { out += &format!("  {name:wide$}  {about}\n"); }
    }
    out + "All about one: strobe help <command>. Editing commands and settings: strobe commands <words>\n"
}

/// The whole help of one command.
pub fn page(name: &str) -> Result<String, Wrong> {
    let (about, usage, rows, shell, more) = match (tools::find(name), words::find(name)) {
        (Some(t), _) => { let (usage, rows) = tool_rows(t); (t.about, usage, rows, t.shell, t.more) }
        (_, Some(w)) => (w.about, w.usage.to_owned(), word_rows(w), w.shell, w.more),
        _ => return Err(no_command(name)),
    };
    let wide = rows.iter().map(|r| r.0.chars().count()).max().unwrap_or(0);
    let rows: String = rows.iter().map(|(what, says)| format!("  {what:wide$}  {says}\n")).collect();
    let shell: String = shell.iter().map(|s| format!("  {s}\n")).collect();
    Ok(format!("{about}\n\n  strobe {name} {usage}\n\n{rows}\nExamples:\n{shell}\n{more}\n").replace(" \n", "\n"))
}

fn tool_rows(t: &Tool) -> (String, Vec<(String, String)>) {
    let schema = (t.input)();
    let needs: Vec<&str> = schema["required"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let (mut usage, mut rows, mut long_ones) = (vec![], vec![], vec![]);
    let empty = Map::new();
    let fields = schema["properties"].as_object().unwrap_or(&empty);
    // Those without a name first, in their order.
    let mut names: Vec<&str> = t.args.to_vec();
    names.extend(fields.keys().map(String::as_str).filter(|n| !t.args.contains(n)));
    for name in names {
        let f = &fields[name];
        let what = match f["type"].as_str() { Some("integer" | "number") => " <number>".into(), Some("boolean") => String::new(), Some("array") => format!(" <{name} ...>"), _ => format!(" <{name}>") };
        let shown = if t.args.contains(&name) { what.trim().to_owned() } else { format!("--{name}{what}") };
        usage.push(if needs.contains(&name) { shown.clone() } else { format!("[{shown}]") });
        let more = match (f["enum"].is_array(), f["type"].as_str()) { (true, _) | (_, Some("integer")) => format!(" It takes {}.", takes(f)), _ => String::new() };
        rows.push((shown, format!("{}{more}", f["description"].as_str().unwrap_or_default())));
        if long(f) { long_ones.push((format!("--{name}-file <file>"), format!("Reads {name} from a file{}. - in the place of {name} reads the pipe.", if f["type"] == "array" { ", one in each line" } else { "" }))); }
    }
    rows.extend(long_ones);
    rows.push(("--project <folder>".into(), "The project, when you are not in its folder.".into()));
    rows.push(("--json".into(), "The answer as JSON, for a program.".into()));
    (usage.join(" "), rows)
}

fn word_rows(w: &Word) -> Vec<(String, String)> {
    let mut rows: Vec<(String, String)> = w.options.iter().map(|o| (if o.1.is_empty() { o.0.to_owned() } else { format!("{} <{}>", o.0, o.1) }, o.2.to_owned())).collect();
    if w.folder { rows.push(("--project <folder>".into(), "The project, when you are not in its folder.".into())); }
    if w.name != "help" && !w.options.iter().any(|o| o.0 == "--json") { rows.push(("--json".into(), "The answer as JSON, for a program.".into())); }
    rows
}
