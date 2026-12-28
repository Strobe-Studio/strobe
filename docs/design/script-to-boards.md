# From a script to boards, screens and tables

What steps 292, 294, 296, 392 and 782 build. Boards are in `text-and-boards.md`, tables in `sound-and-tables.md`, takes and jobs in `agents.md`.

## The way

1. A person writes `docs/script.md`: scenes, dialogue, ideas, lists. It is an ordinary document with no special form.
2. An agent reads it and makes a **list**: the shots with their lengths, the screens, the tables with their columns. It draws nothing yet.
3. The person corrects the list.
4. The agent draws and fills in. The results are takes, or changes that the history can put back (072).
5. Each shot, screen and row knows its passage of the script. When that changes, it is marked out of date. **Nothing is drawn again by itself.**

Any agent can do all of it with the `strobe` command. The three buttons **Draw a storyboard**, **Draw the screens** and **Fill a table** are a short way to the same thing: they write the job down and show the sentence to give to your agent.

## Links back to the text

A frame of a board, and a row of a table, can hold where it came from:

```json
"script":{"doc":"docs/script.md","heading":"The hill","text":"A boy stands on a hill at sunrise."}
```

`text` is the passage itself, so the link needs no marks in the document and survives moving it about.

| State | When |
|---|---|
| up to date | the passage is still there; spaces, line ends and Markdown signs do not count |
| changed | it is not, but one much like it is: shows was and now |
| gone | nothing like it |

"Much like it" is measured by shared words and pairs of words, 0 to 1, and begins at 0.4. In a trial, ten passages rewritten by hand scored 0.47 to 0.83 with their old selves, and no other pair above 0.29.

Passages that nothing links to are listed as "not drawn yet".

## The list

`.strobe/drafts/<name>.json`, made and changed by agents and people until it is used:

```json
{"strobe":1,"script":"docs/script.md",
 "board":"boards/story.board.yaml",
 "shots":[{"name":"On the hill","seconds":3,"note":"Wind pulls at the scarf.","text":"A boy stands on a hill at sunrise."}],
 "screens":[{"name":"Title","note":"Play is the largest thing.","text":"Title: a big button Play, below it Quit."}],
 "tables":[{"file":"data/items.csv","columns":["name","kind","price"],"rows":12,"text":"The shop sells twelve things."}]}
```

## Drawn so that you can edit it

- Only shapes, lines, text and clips. No flat picture, no traced one with hundreds of points.
- Boards have the layers **Notes, Characters, Things, Background**, front to back. Each figure and thing is a named group, and its parts have names.
- What is used twice is a clip. A button is a clip with a setting for its words and pins for its parts. A character is a clip with one frame for each pose; a shot shows one of them.
- Colors and text styles are the project's, from `docs/art-style.md` and `fonts/styles.yaml`. A changed text style reaches every text by itself; a color is changed everywhere with one command, `strobe recolor`.
- Storyboards begin as rough lines and are marked Rough.

`strobe check` measures this for what agents drew. It does not judge what people draw; `--easy` measures everything.

## What you drew stays

A frame remembers, for each thing an agent drew, a short sum of how it was: `"made":{"boy":"5c1e…"}`. A thing whose sum no longer fits was changed by a person. A redraw takes away only unchanged things of the agent; the rest stays, on its layer, and the agent is told.

Tables have the same in `data/items.csv.json`, beside the table, with the numbers the agent guessed. A cell that a person typed is never written over; the agent's suggestion is only shown.

## Left out for now

Drawing again without being asked, reading a script from other programs, sound from a script.
