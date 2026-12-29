# Agents

What plans 067 to 076 and 720 to 790 build. **Strobe has no chat and starts no talk of its own.** People bring the agent they already use: Claude Code, Codex, opencode, Hermes or any other. The agent tabs and the agents' row in `ui-mockup.html` are put aside (`agents-inside.md`); for takes and boards the pictures still count. Where they differ, this file wins.

## The rule

**An agent from outside can do everything the window can.** There is no better way in that only some agents have. Nothing in Strobe names one agent as the usual one.

## How they work together

| | What | Plan |
|---|---|---|
| Commands | One list, behind the shell (`strobe`), MCP (`strobe mcp`) and the window. A test holds that nothing is missing | 067 to 069 |
| Skill | `strobe skill install` tells the agents on this computer what Strobe is and how to begin | 071 |
| History | Whatever changes from outside, the version before is kept and can be put back | 072, 755 |
| Pointing | The agent asks what is open and selected (`strobe window`), or the person presses **Copy for AI** and pastes | 069, 073 |
| Open my agent | One button starts the person's own command in their own terminal, in the project's folder. Nothing more | 073 |
| How things stand | `strobe prime` at the start of a talk; `strobe doctor` when something does not work | 076 |
| Notes | The person pins a wish to a place; any agent reads and answers them | 074 |
| Takes | Results that wait until the person keeps one | 770, 775 |

Agents may also just edit the files. The commands are for what files are bad at: checking, drawing a picture of a frame, changing one shape in a scene of 5,000 frames, short summaries, takes and answers to notes. Over MCP an agent gets about ten tools and looks up the rest, so its memory is not filled with hundreds.

**MCP.** Strobe is the *server*, over stdio. The version of 2026-07-28 has no opening handshake; most agents still speak 2025-11-25. The official Rust crate `rmcp` (3.x) answers both. A server may keep nothing between calls, so every tool names the file it works on.

## Buttons that need an agent

**Make scenes**, **Draw a storyboard**, **Do it again** and the like start nothing by themselves. Each writes what is wanted into a file of the project and shows **Give this to your agent**: one or two sentences naming the project and the command to run, with **Copy** and **Open my agent** (the part `src/hand-over.tsx`, 073).

> In /home/me/my-film, run `strobe job boards/story.board.yaml next` and do what it says. Go on until it says that it waits or is done.

The state lies in the project's files, never in the talk. So another agent can go on from there, and the window shows how far it is by looking at the files.

What is the person's to decide (approve, keep) is a command too, for a person may say it to their agent. Its answer and the skills say: only when the person asked for it.

## History

Outside agents change the project's own files at once. So Strobe keeps the version before.

- It lies in the user's data folder, **not in the project**: it is there even when the whole folder was deleted.
- One **step** is what changed in one go, with every file before and after. Putting back is a step too, so it can be taken back.
- It works without Git and never touches Git.
- Changes from outside less than 10 seconds apart are one step. What the window saves is kept too, as at most one step in 10 minutes for each file.
- `strobe history` lists the steps, shows one, and puts it back, or a whole folder that is gone. When many files are gone while the window is open, it asks whether to put them back.
- All files but `.git`, `published`, `node_modules`, `target`, `.strobe/cache` and links. One over 50 MB is listed and not kept.
- A folder with another name or place keeps its history when at least half of its own files are still in it.
- The window looks every second while it is open, and every `strobe` command looks before it does anything. What an agent changes while neither runs is one step at the next look.

**Before and after** (755): a page with the steps, and any file then and now, side by side with one timeline for both. Texts show their changed lines.

## Notes

Select words in a document, a frame on the timeline or an area of the stage (hold C and drag), and write what should be different. Boards and maps get the same with their pages. Then tell any agent: "Do my open notes." Its answer appears under the note, and the place keeps a yellow mark until you press Done. A note is never sent by Strobe.

One file for each, `.strobe/notes/<id>.yaml`:

```yaml
strobe: 1
path: docs/game-design.md
on:
  text: It hits the ground and squashes flat.
  before: "0.5s "
state: open
says:
  - who: you
    at: 2026-12-27T10:00:00Z
    text: Flatter, and hold it one frame longer.
  - who: agent
    at: 2026-12-27T10:02:10Z
    text: Done. See frames 12 to 15.
```

`on` is one of: `text` with what stood before and after it; `frame` with an optional `layer` and `to`; `frame` and `area` [x, y, w, h]; `shot`; `cells`; or left out for the whole file. `state` is `open`, `answered` or `done`. When the words are gone, the note moves to the top of the page and says so. The document itself is never touched.

- `at` is in UTC. Strobe writes it with thousandths of a second, so that the oldest of several notes is first; by hand whole seconds are enough.
- The id is the name of the file, four letters and digits. `strobe check` names a file that cannot be read, with its line; the others still show. Everything about the files is in `crates/strobe-core/src/pins.rs`.
- **Words are found again** where they stand with the same words around them, else the same words nearest to `line`, else the place in one paragraph that has the most of them, and at least 60 of 100. Otherwise they are gone.
- `strobe notes` lists the open ones, `show` gives one with its paragraph or a picture of its frames, with the area outlined, `answer` says what was done, `add` makes one, and `done` is for the person. Over MCP it is `strobe_notes`.

## Takes

A take is a result that waits. It lives in `.strobe/takes/<id>/`: `take.json`, and under `files/` the files exactly as they would be in the project.

```json
{ "strobe": 1, "id": "story-shot-2-b", "for": "boards/story.board.yaml#shot-2", "stage": "final",
  "title": "Flat squash, 3 frames", "note": "Flatter", "agent": "Scenes from story", "model": "…",
  "made": "2026-12-27T10:02:10Z", "state": "waiting",
  "files": { "scenes/shot-2.scene.yaml": null },
  "sources": { "boards/story.board.yaml#shot-2": "9f2c…", "docs/art-style.md": "41aa…" },
  "references": ["references/real-ball.mp4"], "from": "story-shot-2-a" }
```

- `files` holds what each file in the project was when the take was made: a hash, or null when there was none.
- `state`: `waiting`, `kept`, `dropped`. **Nothing in the project changes until a take is kept.** A dropped take can be picked up again.
- A kept take goes to its normal place and is edited like anything else. The take stays, as the memory of what the result was made from and what the agent delivered.
- **Hand edits:** what is in the project, compared with what the kept take delivered. **Doing it again** gives an agent both, and puts the hand edits back on the new take. The switch **Keep my changes** is on.
- **Out of date:** the hash of a source no longer matches. The scene's tab, its row in Files and its shot on the board get a small yellow clock: "Shot 2 changed since this was made." It never starts anything by itself.
- `.strobe` is worth keeping under version control. Only copies of projects live outside it.

## Scenes from a board

**Make scenes** on a board writes one job, and any agent does it. The steps are fixed; the agent only does the current one.

1. **Rough timing** for all shots: grey shapes, right lengths, right camera, sound in place. It plays as one film. You approve, or say what to change.
2. **One shot in final art.** The first, or the one you pick. This is where the style is settled.
3. **The rest,** one after another, with that shot as the example. Each arrives as a take; the next does not wait for you.

The job is `.strobe/jobs/<board>.json`, so it goes on after a restart and any agent can take it over. Only frames that are shots become scenes. Drawings marked Final are used as they are.

The board itself can come from a script. That job shows a list first and is described in `script-to-boards.md`.

## References and video guides

- `references/` holds the files, and `references/references.yaml` says for each what to take from it and what it is for: the project, or some files. Links to websites are allowed.
- An agent gets only the references that apply to what it works on.
- A **guide** is a layer that shows a picture or a video from `references/` under the drawing, in step with the timeline. It has a blue name, can be moved, sized and faded, and starts at any second of the video. It is drawn only on the stage: never in a rendered video, a published game or the preview an agent gets by default.

## Models

An agent is one thing; what makes pictures, video, sound, music and voices is another. Each is a **slot**: `image`, `cutout`, `between`, `video`, `sound`, `music`, `voice`, `lipsync`. A slot is empty until filled, and then runs one of three things (the format is in `settings.md`):

- **a web address,** with how to send the request and where the result lies;
- **a program** on this computer, which gets a JSON request and writes files into a folder.
- **ComfyUI**, by address and a saved workflow.

No company is named in the app, and no key is ever written into a project. Settings are per computer: `models.yaml` and `keys.yaml` in the config folder; a project only names what it prefers. Agents use slots through `strobe make`; an agent that can make pictures by itself may do that instead. Everything made this way arrives as takes.

## Guides

Two kinds, and they do not repeat each other:

- **In the project:** `AGENTS.md` and the skills in `.agents/skills`, from the template. They name only what works. Every plan that adds something agents can use also adds it to the skill it belongs to. Older projects get the newer guides when opened, but only files nobody has changed; for the others Strobe offers the difference (765).
- **On the computer:** one short skill named `strobe`, put in by `strobe skill install` (071). It says when to use Strobe, how to begin, and to read the project's `AGENTS.md` for everything else.

## Left out

A chat in Strobe, agents in a tab, an agent's own copy of the project (`agents-inside.md`); a terminal inside Strobe; pushing words into another program's talk; several people on one project; a list of prices.
