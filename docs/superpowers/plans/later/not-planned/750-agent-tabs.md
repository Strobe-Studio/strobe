# Agents in the window: the bottom row and the tab

<!-- dangle: depends=740 -->

> **Put aside on 27 December 2026.** Strobe has no chat; people bring their own agent. Why, and when to take this up again: `docs/design/agents-inside.md`. No other plan may wait for this one. Written before 071 to 074 and the new 770: correct it against the code first.

Carries out "In the window" of `docs/design/agents.md`, without Compare. Picture: `docs/design/ui-mockup.html#agent` and its bottom row.

**Goal:** start an agent, see it work, answer it, keep or drop its change, in an ordinary tab that can stand beside any file.

Read first: `AGENTS.md`, `.agents/skills/verify/SKILL.md`, `docs/design/agents.md`, `.agents/skills/nsh-window/SKILL.md`, `src/tabs.ts`, `src/panes.tsx`, `src/commands.ts`, `crates/strobe-agents/src/lib.rs`.

## Files

`ext/strobe-native/src/agents.rs` and `lib.rs`; new `src/agents.ts` (state) and `src/agents.tsx` (row and page); `src/tabs.ts`, `src/panes.tsx`, `src/pages.tsx`, `src/commands.ts`, `src/icons.tsx`, `src/markdown.tsx` if the text page's Markdown is not yet shared; `Agents.test.tsx`; `docs/design/window.md`; `bin/test` (build the fake agent, set `STROBE_AGENT` and `STROBE_WORK`).

## Joining the engine

Functions on `Studio` with JSON in and out, one for each function of `Agents`. The engine cannot call the window, so the window asks: `agents(since)` every 120 ms while any agent works, every second otherwise, and never two at once. Put new text into signals per entry, so that a growing answer redraws one entry and not the page.

Before a message is sent, and before Keep, save everything that is open and unsaved. After Keep, call what `lookOutside()` does at once.

## Tabs that are not files

A tab's key is now a path. 065 made room for others (`isFile`). Let it be `agent:<id>` too: `kindOf` gives `agent`, `nameOf` the task, `isUnsaved` is false, and `look()`, which closes tabs whose files are gone, leaves them alone. `take:<id>` comes later the same way, so use `isFile(key)`. New menu entries need `outside` (069): `tool:agent`. A tab with a working agent has its dot before the name. Closing the tab does not stop the agent.

## The bottom row

24 high, across the window, only while there are agents. A button for each: a dot of 7, the task, and dim after it what it waits for ("wants an answer", "2 files to look at"). Green and slowly pulsing: working; yellow: asks, or has a change to look at; grey: done; red: failed. No pulsing when the system asks for less motion. A press opens or brings up the tab, a right press has Open beside, Stop, Rename, Remove. `+` at the end starts a new one. When there are too many: the names get shorter, down to 90, then the row can be scrolled.

## The page

A column of at most 720, in the middle, the newest at the bottom. It stays at the bottom while text comes in, unless the person has scrolled up; then a small round button leads back.

| Entry | Looks |
|---|---|
| You | a yellow line of 2 at its left, the text, dim below it where it was said, which can be pressed |
| Says | Markdown: headings, lists, code, links; file names in the project open them |
| Did | one dim line: a small sign for its kind, and the title. Three or more in a row fold to **12 steps** when the turn is over |
| Plan | a list with ticks, replaced in place |
| Asks | the question in a plate with its options as buttons; `1` to `9` press them while the page has the focus |
| Change | a plate: **2 files changed**, at its right Drop and Keep. One row for each file: its kind's icon, name, and dim `says` ("frames 12 to 15", "+4 −1"). A press opens the file as the agent has it (755). Below the rows one quiet line about the tests, if there are any (740): "Running the tests", "41 tests passed", or "2 of 41 tests failed" with **Send back**. A press on the words folds out which. Send back gives them to the agent as the next message. Keep looks and works the same in every case |
| Note | dim and small |

After Keep the plate shows **Kept** and **Undo** (`take_back`); after Drop, **Dropped** and **Bring back** as long as the copy has it. Clashes: under the file's row, "You both changed frame 13, ball, height" with Yours, Theirs, and, for whole files, Theirs as a new file. Keep is off until each is decided.

**The box at the bottom:** a field that grows from 1 to 8 lines. Enter sends, Shift+Enter makes a new line. Things dropped on it, and the frame or file in front in the other pane when `@` is typed and picked, show as small plates above the text. Below it: agent and model as menus from the agent's own options, and **Keep by itself** in the dots menu; at the right Send, or Stop while it works. A message sent while it works waits, and shows as "Next".

**New agent** (`+`, menu Agents, Ctrl+Shift+A; check that it is free): the same page, empty, with the field in the middle and the agent's menu under it. The tab is named after the first words of the message, at most 32 letters. With no agent on this computer: one sentence, the known names with a link each, and **Another command…**, which adds an entry to `agents.yaml` (066). The model and **Keep by itself** chosen here count for this talk; "As usual" in the same menu writes them there. What is set up lies on the Preferences page, not in a second place.

## Tests

`Agents.test.tsx` with the fake agent:

1. New agent, `write docs/hello.md Hi`, see the change, Keep, the file is in Files. Undo, it is gone.
2. `ask`: the row turns yellow; press an answer; it goes on.
3. A scene is open and has unsaved work while a change to it is kept: both are there.
4. `crash`: red, with a sentence and **Try again**.
5. A change that breaks a test: the line says so, Send back shows as what you said, the agent mends it, "passed". Another with Keep pressed at once: it is kept, and nothing asks.
6. The page beside a scene, at 1500 by 920 and 1000 by 640. Look at the pictures: nothing is cut off, and the column stays readable at 380 wide.

Run it with `bin/hidden nsh test --target linux Agents.test.tsx`. Also type in a document while a fake agent talks for 30 seconds: no key may be late or lost.

## Left out

Compare (755), comments (760), takes (770), sound or system messages when an agent is done.
