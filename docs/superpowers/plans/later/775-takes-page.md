# Takes in the window

<!-- dangle: depends=770,755 -->

Carries out "Takes" of `docs/design/agents.md` in the window. Picture: `docs/design/ui-mockup.html#takes`.

**Goal:** compare takes beside the sketch they came from, keep one, ask for another, and see at a glance what is out of date.

Read first: `AGENTS.md`, `.agents/skills/verify/SKILL.md`, `docs/design/agents.md`, `.agents/skills/nsh-window/SKILL.md`, `crates/strobe-core/src/takes.rs`, `src/compare.tsx`, `src/hand-over.tsx` (073), the board page.

## Files

`ext/strobe-native/src/takes.rs`, `lib.rs`; new `src/takes.ts`, `src/takes.tsx`; `src/tabs.ts`, `src/files.tsx`, `src/panes.tsx`, the board page; `Takes.test.tsx`.

## The page

A tab `takes:<for>` named "Shot 2, takes". It opens from the footer ("2 takes wait", which lists them), from the shot on the board (a small button with their number under it), from the yellow clock, and from the scene's dots menu.

- **Left, or on top when narrow:** the sketch: the shot of the board, the drawing or the document it is for. Then the takes in a row, the newest first, each on a plate: moving picture, title, dim below it the agent and when, "Kept" in green on the kept one. All play together, from the same beginning, with one play button and one bar for the time below. Sound comes from the one under the pointer or the chosen one.
- At most three fit side by side in 1200; the others can be scrolled to. Dropped ones are behind "2 dropped".
- **A press chooses.** The chosen one has the accent outline. Space plays, the arrows go to the next, Enter keeps.
- **At the right, in Properties:** title; the note it was made with; what it was made from, each a link; references as small pictures; the model; `hand edits`: "You changed 2 things since", with a list. Buttons **Keep**, **Drop**, **Compare** (755, with the project's file or another take), **Open** (looks at the scene without editing).
- **At the bottom,** a field: "What should be different?" with the switch **Keep my changes** (on, only shown if there are hand edits) and **Do it again**. It writes `.strobe/takes/<new id>/again.md` with what `again` gives and shows **Give this to your agent** (073): "In /home/me/my-film, run `strobe take again story-shot-2-c` and do what it says." The plate for the new take is there at once, with "Waits for your agent", and fills by itself. Nothing is started.

Keep closes nothing: the plate says Kept, and one line has **Undo** and **Open the scene**. With clashes, one row each: the place in words, **Yours**, **Theirs**, and for a whole file **Theirs as a new file**.

Pictures that move: draw them with the stage's own view at the size of the plate, at most 4 playing; others show their middle frame. Sizes are worked out once for the row, so nothing jumps.

## Out of date

A small yellow clock at the scene's tab, at its row in Files and at its shot on the board. On hover, and in Properties of the scene: "Shot 2 changed since this was made." with **See what changed**, **Do it again** and **It is fine** (which takes today's hashes into `sources`). Ask `stale` when a project opens, when a source is saved and when the window comes to the front; on a thread, never while drawing. It starts nothing by itself.

## For other kinds

- A single picture or clip: the same, with pictures standing still or playing.
- Sound and music: plates with their wave and a play button; one plays at a time.
- A document: Compare is the better view, so the plate shows its first lines.

## Tests

1. `Takes.test.tsx`: put two takes into the copy of the example (a small function writes them); open the page from the board; choose the second; Keep; the scene in the project is that one; Undo.
2. Change the shot; the clock appears on the three places; "It is fine" takes it away.
3. Do it again: the plate waits; the test runs the commands of 770 as an agent would; the take appears by itself in the open page.
4. Four playing at once at 1500 by 920: the picture stays above 50 a second on this machine; write the number down.
5. Pictures at both sizes and with one, two and five takes, with `bin/hidden`. Look at them against the mockup.

## Left out

Voting, notes on a take by pointing at it (a note on its opened scene does that in the project, later), taking the first half of one and the second of another.
