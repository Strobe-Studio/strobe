# Notes that any agent answers
<!-- dangle: depends=072,073 -->

Read first: `AGENTS.md`, `docs/design/agents.md` ("Notes"), `docs/design/window.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md`, `crates/strobe-core/src/yaml.rs`, `crates/strobe-cli/src/tools.rs`, the page for documents, `src/stage.tsx`, `src/timeline.tsx`, `src/point.ts` and `src/hand-over.tsx` (073). Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

Mark words, frames or an area of the stage and write what should be different. Say to any agent "Do my open notes." The answer appears beside the place. Strobe sends nothing by itself.

Files: new `crates/strobe-core/src/pins.rs` and `tests/pins.rs` (`Notes` is already the name for a YAML file's comments, so the module is `pins`; people and commands say "note"); `crates/strobe-cli/src/tools.rs`, `skill.md`; `ext/strobe-native/src/lib.rs`; new `src/notes.ts`, `src/notes.tsx`; a small hook each in the page for documents, stage, timeline and Files; `src/commands.ts`; the template's `AGENTS.md`; new `Notes.test.tsx`.

## The file

`.strobe/notes/<id>.yaml`, read and changed only through `yaml.rs`. The format is in the design note. `on` is left out for the whole file, or exactly one of:

```yaml
on: { text: It hits the ground, before: "0.5s ", after: " and squashes", line: 14 }
on: { frame: 12, to: 15, layer: layer-2 }
on: { frame: 13, area: [420, 510, 180, 90] }
on: { shot: shot-2 }                              # boards, with their page (270)
on: { cells: [10, 4, 20, 12] }                    # maps, with their page (930)
```

Read and write all five; the window shows the first three now. `state` is `open`, `answered` or `done`. Ids are 4 letters, and the file's name is the id. A broken file is a finding of `strobe check` with its line and hides no other note.

**Finding the words again:** first the text with what stood before and after; then the text alone, nearest to `line`; then the best match of at least 60% of its words in one paragraph; else "gone", and the note stands at the top of the page and says so. `pub fn find(doc: &str, on: &On) -> Option<Range<usize>>`. When an edit in Strobe puts in or takes out frames, `frame` and `to` move along; outside edits leave them.

## For agents

```sh
strobe notes                                     # the open ones: id, place, words
strobe notes scenes/title.scene.yaml
strobe notes show 7k2q                           # all that was said, the marked text with its paragraph,
                                                 # or a picture of the frame with the area outlined
strobe notes answer 7k2q "Flatter, and held for 3 frames. See frames 12 to 15."
strobe notes add scenes/title.scene.yaml --frame 13 "The sun is too big."
strobe notes done 7k2q
```

A longer answer comes from a file or the pipe: `strobe notes answer 7k2q --text-file answer.md`, or `-` (067).

One entry `notes` in `TOOLS`, with `do`: `list`, `show`, `answer`, `add`, `done`. `front` if there is still room within the nine; else `strobe_commands` finds it. `list` shows for each its place in the words of `pointed` (073), without the project's path.

- `answer` adds what was said and sets `answered`. `who` is `agent`, or the name given with `--as`. An open window shows it within 2 seconds.
- `done` answers: "Set to done. Normally the person does this."
- The template's `AGENTS.md` and the skill of 071 get: "Open notes (`strobe notes`) are the person's wishes. Do them when you are asked to, and answer each with `strobe notes answer` in one or two sentences. Leave done to the person." The rule about tests stays within the first 15 lines of `AGENTS.md` (564).

## In the window

- **Words:** select, then **Note** in the right click menu or `mod+shift+m` (look that it is free). A box of 320 wide opens at the right of the words, with a field and **Save**.
- **Frames:** right click on the timeline, or on a selected stretch: Note.
- **Area:** hold C and drag on the stage. C alone chooses nothing; check it against the tools' keys.
- **A file:** its dots menu in Files.

What has a note shows a yellow mark: words with a yellow underline, frames with a small yellow triangle in the ruler, areas with a thin yellow outline seen only on their frames, on the stage and never in a render. A press opens the box: what was said, by whom, in order, and a field to go on, which sets the note to open again. Several at one place: "1 of 3" with arrows. **Done** takes the mark away; the file stays. Escape closes the box and keeps what was typed until the app closes.

**The list:** command `notes`, "Notes", in View: a tab for the whole project by file, with Open, Answered and Done to choose from. At its top, while some are open, the plate of 073 with: "In /home/me/my-film, do my open notes. `strobe notes` lists them." The footer shows "3 notes" while there are open or answered ones, and opens the list.

## Tests

1. `find`: a moved paragraph; a changed word inside; gone; the same words twice.
2. Each form of `on` there and back, with a comment in the file that stays; an unknown field is a mistake with its line.
3. The window: words in the example's document, a note, Save; `strobe notes` finds it; `answer` from the shell; the box shows it; Done; the underline is gone and **the document is the same, byte for byte**.
4. Hold C and drag; `show` gives a picture with the outline (read a pixel); the render of that frame has none.
5. Put 7 frames in before a note on frame 13: it is on frame 20.
6. Everything of "For agents" on a project without a window, and over MCP.
7. Pictures of a note on words, frames and an area, of the list and the footer, at both sizes. Look at them: the box never covers what it is about.

By hand, if an agent is here: two notes in a copy of the example, and only the sentence "Do my open notes." Say in the report how it went.

## Left out

Notes on boards and maps in the window (270 and 930 add the hook), drawings as notes, several people with names and faces, sending a note, showing what an agent changed for it (755 has before and after).

## When you are done

- Quick check while working: `cargo test -q -p strobe-core --test pins && bin/hidden nsh test --target linux Notes.test.tsx`.
- Every test above exists and passes. Look at the pictures you made, if there are any.
- Say plainly what you did not test. Do nothing from "Left out".
