# Draw a storyboard, Draw the screens, Fill a table
<!-- dangle: depends=780 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md` and the design note named below. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

Three buttons on a document write down a job. The person's own agent makes a list first, and after a press the drawings, as takes. Strobe starts no agent. It carries out "The way" in `docs/design/script-to-boards.md`. What the agent does is already there as commands (292, 294, 296, 392); here come the buttons, the list in the window, and keeping or dropping.

Read also `docs/design/agents.md`, `crates/strobe-core/src/jobs.rs` and `takes.rs` (770 to 780), `draft.rs`.

Files: `crates/strobe-core/src/jobs.rs`, `takes.rs`, new `tests/script_job.rs`; new `src/draft.tsx`, the page for documents, `src/board.tsx`, `src/table.tsx`, the takes page of 775, `src/commands.ts`, `docs/design/window.md`; the template's `script` and `takes` skills; new `ScriptJob.test.tsx`.

## The buttons

At the top right of a document, behind one button **Make from this** with a menu: **Draw a storyboard**, **Draw the screens**, **Fill a table**. The same three in the right click menu of selected text; then only that part counts, and the menu says "from the selection". They are also in the finder (Ctrl+K). They are there for every document in `docs/`; for `docs/script.md` the menu is open as three buttons.

Pressing one opens a tab with the list. A field at the top, "Anything the agent should know?", and **Give this to your agent** (073): "In /home/me/my-game, run `strobe job draft-story next` and do what it says."

## The list (src/draft.tsx)

The agent runs the first step only: reads, writes the draft (292), stops. The page shows `.strobe/drafts/<name>.json` while it grows:

- **Shots:** number, name, seconds as a scrub, note, the first words of the passage. Drag to reorder, delete, add, join two, split one. The sum of seconds at the bottom.
- **Screens:** name, note, passage. **Tables:** file, columns as small tags to rename, add and remove, about how many rows.
- Pressing a passage shows it in the document beside.
- **What should change?** writes the words into the job, and `job next` gives them to the agent, which changes the list. The plate of 073 is there again. What the person changed by hand is marked and the agent leaves it: a draft entry gets `"by":"person"`.
- **Draw these 6 shots**, active when the agent has stopped. Nothing is drawn before this press.

## The job

`jobs.rs` (780) gets a second kind: `.strobe/jobs/draft-<name>.json` with `kind: "draft"` and the steps `list`, `draw`, `done`. `job next` gives one shot, screen or table at a time with a brief of under 60 lines: the entry, its passage and its neighbours', the art style's path, the clips and poses that are there, the picture of the shot before, what the person said, and the rules of `boards`. `approve` of the list is the button; for an agent it is as in 780.

- The agent works in the take that `next` began (770, 780) and draws with 294's commands.
- After each frame the program runs `strobe check` with 296 on it. Findings go back to the agent as the tool's answer, at most 3 times; then the take is stored with the findings shown on it.
- **A take for each shot and each screen** (770): `for: "boards/story.board.yaml#shot-2"`. It holds the frame's shapes, not the whole board, and clips the agent made new. A frame's hash for "out of date" (770) leaves out `script` and `made`.
- **Keep** puts the shapes into the board with 720, over `redraw` (294): what a person drew or changed in that frame stays. When the person drew in it while the agent was working, both are there, and the page says "You drew here too. Both are kept." A new clip whose name is taken by another drawing gets a number.
- **Drop** and **What should change?** as in 770. **Keep all** at the top.
- The storyboard of a kept take is marked rough.

**The table's take** is a list of `fill` (392). Its page shows the table with new rows green and changed cells with the old value struck through before the new one, guesses in italics. Each row and each changed cell has a tick, all on at first; **Keep the 14 chosen**. The person's cells show the suggestion in grey, off, and ticking one makes it a person's cell. Without ticks nothing is written.

## Out of date

On a yellow clock (292) the box gets **Draw it again**: a take for this shot with the new passage, and the brief says what changed. In the document's footer list: **Draw the 2 that are missing**, **Draw the 3 that changed**. Each needs a press; nothing starts by itself.

## 780 uses it

The brief of **Make scenes** gets the frame's passage of the script, when it has one. That is one line in `brief`.

## Tests

- The script of 780 goes the whole way for two shots, a screen and a table; the test changes the list in between; the agent is told of it and draws no shot before the press.
- A shape drawn by hand in a frame before, during and after the agent's work is there after Keep, and after a second take.
- Drop leaves board, library and table byte for byte as they were.
- Ticks: only the chosen cells; a person's cell only when ticked.
- A take with findings three times over is stored and says so.
- Close and open the project in each step.
- Window: list, corrected list, board with takes, table's take, as pictures, at 1000 by 640 too.
- By hand with a real agent, if one is there: the script of 392's test. Say honestly how good the board is, and how long it took.

## Left out

Several agents drawing one board, sound and music from the script, drawing by a picture model (790 and later).

## When you are done

- Quick check while working: `cargo test -q -p strobe-core job` and `bin/hidden nsh test --target linux ScriptJob.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/` or made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".
