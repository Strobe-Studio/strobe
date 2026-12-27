# The script, its list, and links back to the text
<!-- dangle: depends=290 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md` and the design note named below. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

An agent turns `docs/script.md` into a list of shots, screens and tables that a person corrects before anything is drawn. Every shot remembers its passage of the script, and is marked when that passage changes. It carries out "The way", "Links back to the text" and "The list" in `docs/design/script-to-boards.md`.

All of it works with an outside agent through the `strobe` command. No agent is started by Strobe here.

Files: new `crates/strobe-core/src/script.rs`, `src/draft.rs`, `tests/script.rs`; `crates/strobe-player/src/format.rs` (`Frame.script`); `crates/strobe-core/src/boards.rs`, `check.rs`, `project.rs` (`GUIDES`); `crates/strobe-cli/src/tools.rs`, `main.rs`; `src/board.tsx`, `src/properties.tsx`; new `template/.agents/skills/script/SKILL.md`; new `Script.test.tsx`.

## The link

`Frame` (260) gets `script: Option<Source>`:

```json
{"id":"shot-1","kind":"shot","name":"On the hill","x":0,"y":0,"w":1280,"h":720,"seconds":3,
 "script":{"doc":"docs/script.md","heading":"The hill","text":"A boy stands on a hill at sunrise."}}
```

`doc` is any `.md` in the project. `text` is the passage as written, 1 to 1,000 letters; a longer one is cut at a sentence and only that part counts. `heading` is the nearest heading above, only for people. `Source` lives in `strobe-player` because it is part of the file; the player does nothing with it. `set_board_frame` takes `script`, `null` removes it. `copy_frame` keeps it. A frame may have one passage; several frames may share one.

## Out of date: script.rs

```rust
pub enum Fresh { Same, Changed { now: String, line: usize }, Gone, NoDoc }
pub fn fresh(doc: &str, source: &Source) -> Fresh
pub fn passages(doc: &str) -> Vec<Passage>          // { heading, text, line }: paragraphs and list entries
```

- **Compare** without Markdown signs, with every run of spaces and line ends as one space. Found anywhere in the document: `Same`, also under another heading.
- **Else** compare with every passage, and with 2 or 3 neighbours together when `text` had several. Words in lower case, letters and digits; count the shared words and shared pairs of neighbouring words: `2 * shared / (all in a + all in b)`. The best, from 0.4 on, is what it became: `Changed`. Below: `Gone`.
- **Why 0.4:** ten passages of a small script were rewritten by hand. They scored 0.47 to 0.83 with their old selves, each found its own partner, and no other pair was above 0.29. Put those kinds of changes into the tests.
- Two frames that point at the same changed passage both become `Changed`.
- **Not drawn yet:** passages no frame and no table row (392) links to. Headings, and passages between `<!--` and `-->`, do not count.

Nothing is stored about being out of date; it is worked out from the text. Nothing is redrawn. Two ways to end it: a redraw writes the new passage, or a person says "Still right", which only puts the present passage into the link.

## The command

`strobe script docs/script.md`, and as an entry `script` in `TOOLS` (067), so also over MCP (068):

```
docs/script.md: 11 passages

The hill
  line 5   same      boards/story.board.json#shot-1     "A boy stands on a hill at…"
  line 7   CHANGED   boards/story.board.json#shot-2
           was: He sees a small robot stuck in a tree and laughs.
           now: He sees a tiny robot stuck in a tall tree and starts to laugh.
  line 9   not drawn "BOY: How did you get up there?"
Gone from the script
  boards/story.board.json#shot-9   "They fly away."
```

`--json` gives data, `--changed` only what needs work. `strobe script --right boards/story.board.json#shot-2` says it is still right. `strobe board` (280) shows the passage and its state below each frame. `strobe check` tells each changed or gone link once, as a hint, not as a fault: exit code 0 when there is nothing else.

## The list: draft.rs

`.strobe/drafts/<name>.json` as in the design note. Names and files may be left out; `strobe draft` fills them in.

| Command | Does |
|---|---|
| `strobe draft story --from list.json` | Checks the list and keeps it; `-` reads standard input |
| `strobe draft story` | Prints it, short enough to show a person |
| `strobe draft story --make` | Makes what is missing: the board with one empty frame for each shot in rows of four, screens below, each with name, seconds, note, link and `guess` off; tables with their column names (nothing else until 392) |

- Mistakes are told with the entry: "Shot 3: this text is not in docs/script.md." Seconds 0.1 to 600. A passage must be found in the document.
- `--make` a second time adds only new entries, in their place in the order, and changes nothing that is there. A frame that a person deleted stays away: the draft remembers the ids it made.
- Tool `draft {name, list?, make?}`. The last line of every answer without `make` is: "Show this list to the person and ask what to change, before you draw."
- `strobe project` lists open drafts. `.strobe/drafts/` may be committed; keep it out of the generated `.gitignore`.

## The skill: script/SKILL.md

About 50 lines: when to use it (someone wrote a script and wants a storyboard, screens or a table); read the whole script and `docs/art-style.md` first; **make the list, show it, wait**; how to choose shots (a new shot when the place, the size of the picture or who is looked at changes; a line of dialogue takes about its words divided by 2.5 in seconds, plus one); a menu is a screen, a list of things with numbers is a table; quote the passage exactly; put doubts into the note as a question; `strobe script --changed` when asked to bring things up to date; never change the script unless asked. Then point to `boards` for drawing. Add it to `GUIDES` and the template's table.

## In the window

- A changed frame shows a small yellow clock before its title, a gone one a grey one. Pressing it opens a small box: "The script changed", **Was** and **Now** with the changed words marked, **Still right**, **Go to the script** (opens the document and marks the passage).
- Properties of a frame: a row **From the script** with the first words and the same buttons; empty: **Link to selected text**, active when an open document has text selected.
- In the document nothing is drawn; the footer says "Script: 8 drawn, 1 changed, 2 not drawn yet", and a press lists them.

## Tests

- `fresh`: moved, wrapped anew, made bold, one word changed, half changed, split in two, removed, document gone. The ten pairs of a script of your own, with the scores printed.
- Round trip of `script`; old boards unchanged.
- `draft`: a wrong passage, `make`, then two more shots, one deleted by hand; the order; ids stay.
- The printed text above, exactly, in `crates/strobe-cli/tests/`.
- Window: change a sentence outside, the clock shows; Still right; undo; picture.

## Left out

Drawing (294), tables' rows (392), buttons that start an agent (782), links from words to frames shown inside the document.

## When you are done

- Quick check while working: `cargo test -q script draft` and `scripts/hidden.sh nsh test --target linux Script.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/` or made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
