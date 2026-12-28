//! The guides for agents in a project made before some of them were there. What is missing can be put in. What is there
//! is never written over, but for one paragraph in AGENTS.md about the tests.
use crate::project::{CHANGED, GUIDES};
use crate::Project;
use serde::Serialize;

const AGENTS: &str = "AGENTS.md";
/// An AGENTS.md with this in it tells of the tests.
const NAMED: &str = "strobe test";

/// How the guides of a project are, or what was done about them.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Guides {
    /// Those that are not there. After adding: those that were put in.
    pub missing: Vec<String>,
    /// Those that are not as they come with this Strobe. They are left as they are.
    pub other: Vec<String>,
    /// AGENTS.md is there and does not name the tests. After adding: where the paragraph went.
    pub rule: Option<Rule> }

/// The paragraph about the tests, and the line of AGENTS.md where it goes.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Rule { pub line: usize, pub text: String }

/// The paragraph about the tests, as it stands in the AGENTS.md of a new project.
pub fn rule() -> &'static str {
    GUIDES.iter().find(|g| g.0 == AGENTS).and_then(|g| g.1.lines().find(|l| l.starts_with("**There is a test suite.**"))).unwrap_or_default()
}

/// What a person calls a guide: a skill by its name, any other by its file.
pub fn called(path: &str) -> &str { path.strip_prefix(".agents/skills/").and_then(|p| p.strip_suffix("/SKILL.md")).unwrap_or(path) }

/// Whether agents have to be told of the tests: there is code, and an AGENTS.md that says nothing of them.
pub fn untold(p: &Project) -> bool { p.read(AGENTS).is_ok_and(|(t, _)| !t.contains(NAMED)) && p.list(usize::MAX).iter().any(|f| f.kind == "code") }

/// How the guides are. Nothing is written.
pub fn look(p: &Project) -> Guides { go_through(p).0 }

/// Puts in what is missing. Says what it did.
pub fn add(p: &Project) -> Result<Guides, String> {
    let (guides, agents) = go_through(p);
    // First the one that somebody may be writing just now.
    if let Some((new, stamp)) = agents { p.write(AGENTS, &new, Some(&stamp)).map_err(|e| if e == CHANGED { format!("{AGENTS} was changed by someone else just now. Nothing was put in. Try again.") } else { e })?; }
    for (path, text) in GUIDES.iter().filter(|g| guides.missing.iter().any(|m| m == g.0)) { p.write(path, text, Some(""))?; }
    Ok(guides)
}

/// How they are, and AGENTS.md as it should be with its stamp, when it has to be changed.
fn go_through(p: &Project) -> (Guides, Option<(String, String)>) {
    let (mut out, mut agents) = (Guides::default(), None);
    // A link counts as there, wherever it leads.
    let there = |path: &str| p.root().join(path).symlink_metadata().is_ok() || p.resolve(path).is_err();
    for (path, text) in GUIDES {
        if !there(path) {
            // Whoever has no AGENTS.md wants none, and CLAUDE.md only leads to it.
            if *path != AGENTS && (*path != "CLAUDE.md" || there(AGENTS)) { out.missing.push(path.to_string()); }
            continue
        }
        let now = p.read(path);
        if now.as_ref().is_ok_and(|(t, _)| t.replace("\r\n", "\n") == *text) { continue }
        match now {
            Ok((now, stamp)) if *path == AGENTS && !now.contains(NAMED) => {
                let (new, line) = with_rule(&now);
                out.rule = Some(Rule { line, text: rule().into() });
                agents = Some((new, stamp));
            }
            _ => out.other.push(path.to_string()),
        }
    }
    (out, agents)
}

/// The text with the rule as a paragraph of its own after the first one under the title, or at the end, and its line.
fn with_rule(text: &str) -> (String, usize) {
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let at = behind_first_paragraph(text).unwrap_or(text.len());
    let (before, after) = text.split_at(at);
    let blank = |line: Option<&str>| line.is_none_or(|l| l.trim().is_empty());
    let mut new = before.to_owned();
    if !before.is_empty() && !before.ends_with('\n') { new += nl; }
    if !blank(before.lines().last()) { new += nl; }
    let line = new.lines().count() + 1;
    new += rule();
    new += nl;
    if !blank(after.lines().next()) { new += nl; }
    (new + after, line)
}

/// Where the first paragraph under the title ends. None when a heading or the end comes before one.
fn behind_first_paragraph(text: &str) -> Option<usize> {
    let heading = |l: &str| { let rest = l.trim_start_matches('#'); rest.len() < l.len() && (rest.is_empty() || rest.starts_with([' ', '\t'])) };
    let fence = |l: &str| ["```", "~~~"].into_iter().find(|f| l.trim_start().starts_with(f));
    // Lists, tables, quotes, comments and code are no paragraphs.
    let other = |l: &str| l.starts_with(['|', '>', '<', '\t']) || l.starts_with("    ") || ["- ", "* ", "+ "].iter().any(|m| l.trim_start().starts_with(m)) || matches!(l.trim(), "---" | "***" | "___")
        || l.trim_start().split_once(['.', ')']).is_some_and(|(n, rest)| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()) && rest.starts_with(' '));
    #[derive(PartialEq)]
    enum In { Before, Between, Paragraph, Other }
    let (mut now, mut code, mut at) = (In::Before, None, 0);
    for line in text.split_inclusive('\n') {
        let l = line.trim_end_matches(['\n', '\r']).trim_start_matches('\u{feff}');
        let start = at;
        at += line.len();
        if let Some(open) = code { if fence(l) == Some(open) { code = None; } continue }
        if now == In::Paragraph { if l.trim().is_empty() || heading(l) || fence(l).is_some() { return Some(start) } continue }
        if let Some(f) = fence(l) { code = Some(f); continue }
        now = match now {
            In::Before => if heading(l) { In::Between } else { In::Before },
            _ if heading(l) => return None,
            _ if l.trim().is_empty() => In::Between,
            In::Between if !other(l) => In::Paragraph,
            _ => In::Other,
        };
    }
    (now == In::Paragraph).then_some(at)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rule_goes_behind_the_first_paragraph() {
        let r = rule();
        assert!(r.contains(NAMED));
        for (was, new, line) in [
            ("# A\n\nOne\ntwo.\n\nThree.\n", format!("# A\n\nOne\ntwo.\n\n{r}\n\nThree.\n"), 6),
            ("# A\r\n\r\nOne.\r\n\r\n## B\r\n", format!("# A\r\n\r\nOne.\r\n\r\n{r}\r\n\r\n## B\r\n"), 5),
            ("# A\nOne.", format!("# A\nOne.\n\n{r}\n"), 4),
            ("# A\n\nOne.\n## B\n", format!("# A\n\nOne.\n\n{r}\n\n## B\n"), 5),
            ("---\nx: 1\n---\n# A\n\n```sh\n# no title\n\nls\n```\n\n- a\n- b\n\n**Read** this.\n\n- c\n", format!("---\nx: 1\n---\n# A\n\n```sh\n# no title\n\nls\n```\n\n- a\n- b\n\n**Read** this.\n\n{r}\n\n- c\n"), 17),
            // Without such a paragraph: at the end.
            ("# A\n\n## B\n\nOne.\n", format!("# A\n\n## B\n\nOne.\n\n{r}\n"), 7),
            ("Only words.", format!("Only words.\n\n{r}\n"), 3),
            ("a\n\n\n", format!("a\n\n\n{r}\n"), 4),
            ("", format!("{r}\n"), 1),
        ] {
            assert_eq!(with_rule(was), (new.clone(), line), "{was:?}");
            assert_eq!(new.lines().nth(line - 1), Some(r), "{was:?}");
        }
    }
}
