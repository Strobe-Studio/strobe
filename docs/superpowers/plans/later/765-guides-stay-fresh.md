# Older projects get the newer guides

<!-- dangle: depends=720,755 -->

Carries out "Guides in the project" of `docs/design/agents.md`.

**Goal:** the guides and skills in a project match the Strobe that opens it, without ever overwriting what a person changed, and every agent finds them.

Read first: `AGENTS.md`, `.agents/skills/verify/SKILL.md`, `docs/design/agents.md`, `crates/strobe-core/src/project.rs` (`GUIDES`, `STARTERS`), `crates/strobe-core/template/`, `crates/strobe-core/tests/examples.rs`.

## Files

New `crates/strobe-core/src/guides.rs` and `template/history.txt`; `project.rs`; `crates/strobe-cli/src/main.rs`; `bin/guides`; `src/files.tsx` or where notices show; `ext/strobe-native/src/lib.rs`; tests; the template itself.

`strobe guides` and `--add` are there since 564: they put in what is missing and the rule about tests into an `AGENTS.md` without it, and never write over anything. This plan adds making old ones new. The rule about tests stays within the first 15 lines of `AGENTS.md`, whatever else is moved.

## How one knows what was changed

`template/history.txt` holds one line for each version of each guide that was ever shipped: hash (blake3, 16 letters), a space, the path. `bin/guides` adds the present ones; a test fails when a guide's present hash is missing and says to run the script. Fill in the past once from the repository's history (`git log --format=%H -- crates/strobe-core/template` and `git show`; reading only).

For each guide in a project:

| In the project | Do |
|---|---|
| same as today's | nothing |
| its hash is in the history | write today's: nobody changed it |
| not there, and the project has the others | add it if the guide is new since then (its first line in the history is younger than any version in the project), else the person removed it: leave it |
| `AGENTS.md`, changed only by the paragraph that `--add` put in (take it out, then its hash is in the history) | write today's |
| anything else | the person changed it: leave it, and offer the difference. For an `AGENTS.md` that does not name `strobe test`, offer **Add the rule about tests** as well, which does what `--add` does |

Line ends do not count: hash with `\n`.

- **When:** on opening a project in the window, and with `strobe guides` (`--check` only says). Each time as one step of the history (072, `together`).
- `strobe check` has a note, not an error: "The scenes skill is older than this Strobe. Run: strobe guides."
- A project without any guide is left alone. `strobe guides --add` puts them in.

## In the window

When something was written: one quiet line at the bottom of Files, "Guides for agents were updated", with **See** and a cross. For changed ones: "The scenes skill has a newer version. You changed yours." with **Compare**, **Take the new one** and **Leave it** (kept in `.strobe/guides.json` as the hash that was declined, so it asks again only at the next version). Compare is the page from 755. **Put together** uses `merge` (720) with the old version if its text is known. Keep the texts of old versions out of the program: only when the old text cannot be had, the button is not there.

## The template itself

Go through all skills once, now that commands, MCP, history and notes exist. The skill `strobe` for the whole computer (071) is checked too: the two may not say the same thing twice:

- Each has a `description` in its first lines that says **when** to read it, in one sentence, since agents choose by that alone.
- None is longer than 150 lines. None names something that does not work yet. Every example in them is run by a test: collect the code blocks marked `json scene` and `sh strobe` and try them on a copy of the example project.
- `AGENTS.md` is at most 80 lines and has a table: when, which skill.
- Claude Code looks in `.claude/skills`, others in `.agents/skills`. The real files are in `.agents/skills`; see how the template does it today and keep that way. Check with today's documentation of Claude Code, Codex and opencode where they look, and write the result in the report.

## Tests

1. Each row of the table, with a project made from an old version (keep one old skill's text in the test).
2. A changed guide is never written, except for the paragraph about tests, and only when the person asks for it. Twice in a row changes nothing the second time.
3. The code blocks of all skills run.
4. The line in Files, once, with a picture (`bin/hidden`).

## Left out

Guides made for one project by an agent, skills from the internet, languages other than English.
