# Tables from text, and the first whole try
<!-- dangle: depends=390 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md` and the design note named below. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

An agent fills a table from the script, marks numbers it guessed, and shows each cell it would change before it does. What a person typed is never written over. It carries out the parts about tables in `docs/design/script-to-boards.md`. At the end the whole way is tried once, from a script to a board, a screen and a table.

It works with an outside agent through the `strobe` command.

Files: new `crates/strobe-core/src/fill.rs`, new `tests/fill.rs`, `tables.rs`, `script.rs`, `draft.rs`, `check.rs`, `project.rs`; `crates/strobe-cli/src/tools.rs`, `main.rs`; `src/table.tsx`, `src/studio.ts`; the template's `script` and `project-layout` skills; new `Fill.test.tsx`.

## Beside the table

`data/items.csv` stays a plain CSV. `data/items.csv.json` beside it, as sounds have one (300; `Project::beside` learns `.csv`):

```json
{"strobe":1,
 "script":{"doc":"docs/script.md","heading":"The shop","text":"The shop sells twelve things."},
 "rows":{
  "Rope":{"script":{"doc":"docs/script.md","heading":"The shop","text":"Rope is cheap and long."},
          "made":{"kind":"tool","price":"5","length":"20"},"guess":["price","length"]}}}
```

- A row is known by the text of its **first column**. An agent's table must have different, filled names there; two alike: "Two rows are called Rope. Give one another name."
- `made`: what the agent wrote into each cell, as text in the CSV, formulas as formulas. A cell belongs to the agent only while its text is still that. Everything else is the person's: other text, no entry, a renamed row, a renamed column. So a mistake in keeping book is always for the person.
- `guess`: columns whose number does not come from the script. It counts only while `made` fits. When a person types into the cell, also the same number, the window takes the guess away.
- The file is dropped when empty. Games and publishing do not know it. Sorting, moving and removing rows need nothing; a rename of a row or column in Strobe's own table page carries the entry over.

## `strobe fill`

```sh
strobe fill data/items.csv --from rows.json            # shows what would change
strobe fill data/items.csv --from rows.json --write    # does it
```

```json
{"columns":["name","kind","price"],
 "rows":[{"cells":{"name":"Rope","kind":"tool","price":5},"guess":["price"],"text":"Rope is cheap and long."}]}
```

```
data/items.csv: 2 new rows, 3 cells changed, 1 kept

+ Ladder   kind tool, price 40?, weight 12?
+ Lamp     kind tool, price 15?
~ Rope     price 5? -> 6?, length 20? -> 25
= Rope     kind stays "climbing": a person wrote it. Suggested: tool
"?" is a guess.
Show this to the person before you use --write.
```

- New rows go to the end, new columns to the right. A missing file is made when `columns` is given. A row that the list does not have is left alone; agents cannot remove rows here: "Say which rows are no longer in the script" is one line of the answer.
- **A person's cell is never changed,** with `--write` neither, and there is no switch for it. When the person agrees with a suggestion, they type it.
- A formula is allowed as text with `=`. It is worked out in a copy first; a mistake in it (370) refuses the whole list with the cell's name.
- `text` must be in the document of the draft or of `--doc`; without it the row has no link. Writing uses 370's writer, so untouched rows stay byte for byte, and the stamps of both files.
- Tool `fill {table, rows, columns?, write?}` in `TOOLS`, so also over MCP. `draft --make` (292) makes tables with this.
- `strobe table` (370) shows guesses with "?" and states of links. `strobe script` (292) lists rows as `data/items.csv#Rope`. `--right` works on them.

## In the window

- A guessed number is shown in italics with a small "?" and the hint "A guess by an agent". Right click: **This is right** takes the guess away for the chosen cells and makes them the person's.
- A changed row has the yellow clock at its number, with the same box as frames (292).
- The footer: "12 rows, 9 guesses".

## The first whole try

Do this last, as the agent, only with the command and the skills in the template, and write down where they did not say enough.

1. In a new project in your scratch folder, write a script of one page of your own: a small story with two characters, a title menu with three buttons, a list of ten things that are sold. Not from any known game or film.
2. `draft`, then correct the list as a person would: one shot longer, one gone, one column more.
3. Draw **six shots, one menu screen, one table**. `strobe check` must be clean.
4. Now be the person, in the window's test, with the pointer: change a **pose** in one shot, the **line style** of one figure in one shot, and the words and color of one **button**. Count presses. Each should take under 10, and nothing else on the board may change (compare pictures).
5. Change two sentences of the script: exactly those shots and rows are marked. Redraw one shot that has a change by hand in it: the change stays.
6. Look at all pictures. Whatever was hard: change the skills or the drawing commands' starting values, and do 3 to 5 again.

Keep the script and the commands under `crates/strobe-cli/tests/script-to-board/` as a test that runs 3 and 5 without an agent. Report the presses, and say plainly how good the drawings are. Whether it is easy for a real person only a person can say: put that in the report as open.

## Tests

- `fill`: new file, new rows, a person's cell, the same number typed by hand, a formula with a mistake, two equal names, a file changed in the meantime, quotes and line breaks in cells. The printed text above exactly.
- Rows sorted and renamed in the window: entries go along; renamed outside: they become the person's.
- Links: change the sentence, see the row; `--right`.
- Window: guesses, This is right, undo, picture.
- The kept test of the whole way.

## Left out

Pictures of things in a table, taking rows out, agents that start by themselves (782), reading PDFs or Word files.

## When you are done

- Quick check while working: `cargo test -q fill` and `scripts/hidden.sh nsh test --target linux Fill.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/` or made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
