# Comments that an agent answers

<!-- dangle: depends=755 -->

Carries out "Comments" of `docs/design/agents.md`. Picture: the document and stage in `docs/design/ui-mockup.html`.

**Goal:** mark words, a frame, an area of the stage, a stretch of a map or a shot, write what should be different, and send it to an agent. The answer stays there.

Read first: `AGENTS.md`, `.agents/skills/verify/SKILL.md`, `docs/design/agents.md`, `.agents/skills/nsh-window/SKILL.md`, `docs/design/text-and-boards.md` (boards, ids of frames), the text page, `src/stage.tsx`, `src/timeline.tsx`, `src/agents.ts`.

## Files

New `crates/strobe-core/src/comments.rs` and `tests/comments.rs`; `crates/strobe-cli/src/tools.rs`; `crates/strobe-agents/src/run.rs`; `ext/strobe-native/src/lib.rs`; new `src/comments.ts`, `src/comments.tsx`; the text page, stage, timeline, board and map pages (one small hook each); `Comments.test.tsx`; the template's `AGENTS.md`.

## The file

`.strobe/comments/<id>.json`, as in the design note. `on` is exactly one of:

```json
{ "text": "It hits the ground", "before": "0.5s ", "after": " and squashes", "line": 14 }
{ "frame": 12, "to": 15, "layer": "layer-2" }
{ "frame": 13, "area": [420, 510, 180, 90] }
{ "shot": "shot-2" }        { "shot": "shot-2", "area": [40, 80, 200, 120] }
{ "cells": [10, 4, 20, 12] }
{ }
```

The last is the whole file. `state` is `open`, `sent`, `answered` or `done`. Ids are `c-` and 4 letters.

**Finding the words again:** first the text with what stood before and after; then the text alone, nearest to `line`; then the best match of at least 60% of its words in one paragraph; else "gone". `pub fn find(doc: &str, on: &On) -> Option<Range<usize>>`. For frames: when an edit in Strobe inserts or removes frames, move `frame` and `to` along; outside edits leave them.

## In the window

- **Words:** select, then the small **Comment** button that appears above the selection, or Ctrl+Shift+M (check that it is free). A box of 320 wide opens at the right of the words: a field, the agent's menu ("New agent" or one that is there; the last used first), **Save** and **Send**.
- **Frame:** right press on the timeline, or on a selected stretch: Comment.
- **Area:** hold C and drag on the stage, a board or a map. C alone chooses nothing; check it against the tools' keys.
- **Shot:** right press on a frame of a board.

What has a comment shows a yellow mark: words with a yellow underline, frames with a small yellow triangle in the timeline's ruler, areas with a thin yellow outline that is seen only on its frames (on the stage, not in renders), shots with a dot at their name. A press opens the talk: what was said, by whom, in order, and a field to go on. Several at one place: "1 of 3" with arrows. While the agent works: its dot. **Done** takes the mark away; the file stays. Escape closes the box and keeps what was typed until the app closes.

In Files' dots menu: **Comments**, a list for the whole project by file, with Open, Answered and Done to choose from.

## Sending

A new agent gets a task named after the first words. The message holds: the file; the place in words ("frames 12 to 15 of Ball in scenes/bounce.scene.json"); the marked text with the paragraph around it, or a picture of the frame with the area outlined in yellow (`About` from 740); the comment.

**The answer:** while an agent works on a comment, its last `Says` entry of that turn is added to `says`, cut at 600 letters with "More" leading to its tab. An agent can answer better itself with the tool below; then that counts instead. The state becomes `answered`. When its change waits to be kept, the box has the same Drop, Keep and Compare.

**Tools** (`strobe comments`, `strobe answer`, and over MCP): `comments {path?, state?}` lists open ones with id, place and words; `answer {id, text, done?}` adds one. They read and write in `home`, not in the copy, so the answer is there at once. So an outside agent can be told: "Go through the open comments."

Put into the template's `AGENTS.md`: open comments are requests; answer each with `strobe answer` in one or two sentences; do not set them to done, the person does.

## Tests

1. `find`: moved paragraph; changed word inside; gone; the same words twice in a document.
2. Each form of `on` round trips; an unknown field is an error, and a broken file does not hide the others.
3. The window: select words in the example's document, comment, send to the fake agent (`say Done`), see the answer in the box and the underline; Done; the underline is gone and the document is the same, byte for byte.
4. Hold C and drag on the stage; the picture that is sent has the outline (read a pixel).
5. `strobe comments` and `strobe answer` on a project without a window; an open window shows the answer within 2 seconds.
6. Pictures of a comment on words, a frame, an area and a shot, with `scripts/hidden.sh`. Look at them: the box never covers what it is about.

## Left out

Comments by several people with names and faces, drawings as comments, sending many at once by one button (an agent can take the list).

Done when: `scripts/test.sh`
