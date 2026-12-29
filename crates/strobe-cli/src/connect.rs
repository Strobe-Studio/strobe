//! strobe mcp --setup: the lines that make an agent use Strobe. They are only shown; nobody's files are written.
//! Looked up in each one's own documentation on 28 December 2026.
use crate::tools::{Wrong, listed};
use serde::Serialize;
use serde_json::json;
use std::path::{Path, PathBuf};

/// How one agent is connected: with a command, or with some lines in a file of its own.
#[derive(Clone, Debug, Serialize)]
pub struct Agent {
    pub name: &'static str,
    pub title: &'static str,
    /// To type in a terminal.
    pub command: String,
    /// The file in which the lines can stand instead.
    pub file: &'static str,
    pub lines: String,
    /// What to do afterwards, if anything.
    pub then: Option<&'static str>,
}

/// Every agent we know the lines for.
pub fn agents() -> Vec<Agent> { with(&program()) }

/// The one that is meant, by its name.
pub fn agent(name: &str) -> Result<Agent, Wrong> {
    let all = agents();
    let names: Vec<&str> = all.iter().map(|a| a.name).collect();
    let near = strobe_game::hint(name, names.iter().copied());
    let hint = format!("There are {}. Any other agent that speaks MCP starts the command strobe with the word mcp.", listed(&names));
    all.into_iter().find(|a| a.name == name.to_lowercase()).ok_or_else(|| Wrong::written(format!("There are no lines for \"{name}\".{near}"), hint))
}

/// The lines as they are pasted. What explains them is a comment in all of these places.
pub fn text(all: &[Agent]) -> String {
    all.iter().map(|a| format!("# {}: type this\n{}\n{}\n# or put this into {}\n{}\n", a.title, a.command, a.then.map_or(String::new(), |t| format!("# then {t}\n")), a.file, a.lines.trim_end())).collect::<Vec<_>>().join("\n")
}

/// For the window, which is another program: what starts strobe, and where that was found: on the "path", "beside" the
/// window's program, or "no", nowhere.
pub fn from_window() -> (String, &'static str) {
    if on_path().is_some() { return ("strobe".into(), "path") }
    let beside = std::env::current_exe().and_then(std::fs::canonicalize).map(|p| p.with_file_name(name())).ok().filter(|p| p.is_file());
    beside.map_or(("strobe".into(), "no"), |p| (shown(&p), "beside"))
}

fn name() -> String { format!("strobe{}", std::env::consts::EXE_SUFFIX) }
pub(crate) fn on_path() -> Option<PathBuf> { std::env::var_os("PATH").and_then(|p| std::env::split_paths(&p).map(|d| d.join(name())).find(|f| f.is_file())) }

/// "strobe" when that starts the program that runs now, and else its whole path.
pub(crate) fn program() -> String {
    let me = std::env::current_exe().and_then(std::fs::canonicalize).unwrap_or_else(|_| PathBuf::from("strobe"));
    if on_path().and_then(|f| std::fs::canonicalize(f).ok()).is_some_and(|f| f == me) { "strobe".into() } else { shown(&me) }
}

/// Windows puts \\?\ before a whole path, which other programs do not understand.
fn shown(path: &Path) -> String { let p = path.to_string_lossy(); p.strip_prefix(r"\\?\").unwrap_or(&p).to_owned() }

/// The lines for a program of this name, or at this path.
pub fn with(program: &str) -> Vec<Agent> {
    let typed = crate::tools::quoted(program);
    // JSON's way to write text is also right in YAML and TOML.
    let text = json!(program).to_string();
    let pretty = |v| serde_json::to_string_pretty(&v).unwrap_or_default();
    vec![
        Agent { name: "claude", title: "Claude Code", command: format!("claude mcp add --scope user strobe -- {typed} mcp"), file: "a project's .mcp.json (new projects have it)", then: None,
            lines: pretty(json!({ "mcpServers": { "strobe": { "command": program, "args": ["mcp"] } } })) },
        Agent { name: "codex", title: "Codex", command: format!("codex mcp add strobe -- {typed} mcp"), file: "~/.codex/config.toml", then: None,
            lines: format!("[mcp_servers.strobe]\ncommand = {text}\nargs = [\"mcp\"]") },
        Agent { name: "opencode", title: "opencode 2", command: format!("opencode mcp add strobe --global -- {typed} mcp"), file: "a project's opencode.json (new projects have it)", then: None,
            lines: pretty(json!({ "$schema": "https://opencode.ai/config.json", "mcp": { "servers": { "strobe": { "type": "local", "command": [program, "mcp"] } } } })) },
        Agent { name: "hermes", title: "Hermes", command: format!("hermes mcp add strobe --command {typed} --args mcp"), file: "~/.hermes/config.yaml", then: Some("try it with: hermes mcp test strobe. In a running session: /reload mcp"),
            lines: format!("mcp_servers:\n  strobe:\n    command: {text}\n    args: [\"mcp\"]") },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_with_spaces_is_right_everywhere() {
        let odd = "/home/me/my \"apps\"/strobe";
        for a in with(odd) {
            assert!(a.command.contains("'/home/me/my \"apps\"/strobe' mcp") || a.command.contains("'/home/me/my \"apps\"/strobe' --args mcp"), "{}", a.command);
            // TOML writes such a text as JSON does.
            let line = a.lines.strip_prefix("[mcp_servers.strobe]\ncommand = ").and_then(|l| l.lines().next());
            let v = strobe_core::yaml::read(line.unwrap_or(&a.lines)).unwrap();
            assert!(v.to_string().contains(&json!(odd).to_string()), "{v}");
        }
    }
}
