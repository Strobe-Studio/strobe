//! strobe prime: what an agent should know at the start of a talk about this project. It is short, for the agent reads it
//! every time, and what was left out is said.
//! How agents run a command at the start was looked up in the documentation of each one on 29 December 2026.
use crate::tools::{Answer, Place, project_in, quoted};
use crate::{connect, notes, skill, window};
use serde_json::{Value, json};
use strobe_core::Project;
use strobe_core::pins::{self, State};
use strobe_core::summary::{many, thousands};

pub const MORE: &str = "First the skill, then the project in short, its open notes, what the window shows, and what waits for the person.
Some agents run a command at the start of each talk. --setup prints the lines for Claude Code and Codex. It writes into no file: you paste them.
An agent that has the skill already needs only strobe prime --no-skill. Both work with --setup too.";

const LINES: usize = 160;
/// Claude Code takes at most 10,000 letters from such a command, and Codex about 2,500 tokens.
const LETTERS: usize = 9_500;
/// Of documents, scenes and notes, each.
const MOST: usize = 10;

/// What waits for the person to decide. Each gives a line, or nothing.
const WAITS: &[fn(&Project) -> Option<String>] = &[answered];

fn answered(p: &Project) -> Option<String> {
    let n = pins::all(p).0.iter().filter(|n| n.state == State::Answered).count();
    (n > 0).then(|| format!("{} answered. The person looks at them and sets them to done. See: strobe notes --state answered", many(n, "note")))
}

pub fn run(place: &Place, input: &Value) -> Answer {
    let bare = input["no-skill"] == true;
    if input["setup"] == true { return setup(bare) }
    let mut out = if bare { String::new() } else { format!("{}\n\n", skill::TEXT.trim_end()) };
    let mut data = json!({ "skill": (!bare).then_some(skill::TEXT) });
    let Some(p) = &place.project else {
        data["project"] = Value::Null;
        return Answer::new(out + "No project here.", data)
    };
    let project = project_in(p, MOST);
    let notes = notes::open(p, MOST);
    let window = window::shown(p);
    let waits: Vec<String> = WAITS.iter().filter_map(|w| w(p)).collect();
    out += &format!("# This project now\n\n{}\n\n## Open notes\n\n{}\n", project.text.trim_end(), notes.text.trim_end());
    if let Some(w) = &window { out += &format!("\n## In the window\n\n{w}\n"); }
    if !waits.is_empty() { out += &format!("\n## Waits for the person\n\n{}\n", waits.join("\n")); }
    (data["project"], data["notes"], data["window"], data["waits"]) = (project.data.into(), notes.data.into(), window.into(), waits.into());
    Answer::new(fitting(&out), data)
}

/// At most so many lines and letters. What goes is said.
fn fitting(text: &str) -> String {
    const SAYS: usize = 100;
    if text.lines().count() <= LINES && text.chars().count() <= LETTERS { return text.into() }
    let (mut out, mut letters, mut kept) = (String::new(), 0, 0);
    for line in text.lines().take(LINES - 1) {
        letters += line.chars().count() + 1;
        if letters > LETTERS - SAYS { break }
        out += line;
        out.push('\n');
        kept += 1;
    }
    out + &format!("Left out: {} lines. See: strobe project, strobe notes and strobe window", thousands(text.lines().count() - kept))
}

// --- At the start of each talk -----------------------------------------------------------

/// The lines that make agents run it. The file is one of the project.
fn setup(bare: bool) -> Answer {
    let command = format!("{} prime{}", quoted(&connect::program()), if bare { " --no-skill" } else { "" });
    // Not after a resume: there the agent still has it.
    let hook = |own: Value| {
        let mut run = json!({ "type": "command", "command": command });
        if let (Some(run), Value::Object(own)) = (run.as_object_mut(), own) { run.extend(own); }
        serde_json::to_string_pretty(&json!({ "hooks": { "SessionStart": [{ "matcher": "startup|clear|compact", "hooks": [run] }] } })).unwrap_or_default()
    };
    let all = [
        ("claude", "Claude Code", ".claude/settings.json", hook(json!({})), None),
        // More than 2,500 tokens would be cut, and paths have many.
        ("codex", "Codex", ".codex/hooks.json", hook(json!({ "additionalContextLimit": 5000 })), Some("open /hooks in Codex and trust it, or it does not run")),
    ];
    let text = all.iter().map(|(_, title, file, lines, then)| format!("# {title}: put this into {file} in the project's folder\n{lines}\n{}", then.map_or(String::new(), |t| format!("# then {t}\n")))).collect::<Vec<_>>().join("\n");
    let rows: Vec<Value> = all.iter().map(|(name, title, file, lines, then)| json!({ "name": name, "title": title, "file": file, "lines": lines, "then": then })).collect();
    Answer::new(text, json!({ "agents": rows }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_too_long_is_cut_and_told() {
        assert_eq!(fitting("a\nb\n"), "a\nb\n");
        for (line, lines) in [("short", 500), (&*"é".repeat(300), 90)] {
            let cut = fitting(&format!("{line}\n").repeat(lines));
            let last = cut.lines().last().unwrap();
            assert!(cut.lines().count() <= LINES && cut.chars().count() <= LETTERS && last.starts_with("Left out: "), "{last}");
            assert_eq!(last, format!("Left out: {} lines. See: strobe project, strobe notes and strobe window", lines - (cut.lines().count() - 1)));
        }
    }
}
