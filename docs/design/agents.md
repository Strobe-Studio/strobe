# Agents

What plans 066 to 069 and 720 to 790 build. The pictures are `ui-mockup.html#agent`, `#takes` and `#board`. Where they differ, this file wins.

## Two ways in, one set of commands

| | Outside agent | Agent in Strobe |
|---|---|---|
| What | Claude Code, Codex, opencode or any other, in its own terminal | The same agents, opened as a tab |
| Connects by | `strobe` in the shell, or `strobe mcp` | Agent Client Protocol (ACP), and is handed `strobe mcp` by itself |
| Works on | The project folder itself | Its own copy |
| Changes arrive | At once. Strobe shows them, and never overwrites them | As one step, when you press Keep |

The commands live in one list. The shell command, the MCP server and the window are three thin doors to them, so nothing can be done in one that is missing in the others, and a test holds it (069). That covers all settings too, and the window that is open: open a file, go to a frame, select, play, change the layout, take a picture. Over MCP an agent gets about ten tools and looks up the rest, so its memory is not filled with hundreds.

Agents may also just edit the files. The commands are for what files are bad at: checking, drawing a picture of a frame, changing one shape in a scene of 5,000 frames, short summaries, takes and answers to comments.

## The protocols, as they are in December 2026

**ACP.** JSON-RPC over stdin and stdout, one message per line. Strobe starts the agent as a program and is the *client*. Version 1 is stable and what we use; version 2 is a preview that the same Rust crate will switch to later. We rely only on what both have:

- `initialize`, `session/new` (with `cwd` and `mcpServers`), `session/prompt`, `session/cancel`, `session/update`, `session/request_permission`, and `session/load` where the agent says it can.
- **Not** the client's file and terminal methods. Version 2 drops them, and an agent with its own copy does not need them.
- Models and modes come from the agent as config options. Strobe shows what it is given and has no list of its own.

Speaks ACP by itself: opencode (`opencode acp`), Gemini CLI (`gemini --acp`), Copilot CLI (`copilot --acp --stdio`), Cursor, Goose, Kimi, Qwen Code, Mistral Vibe and others. Through an adapter: Claude (`npx -y @agentclientprotocol/claude-agent-acp`), Codex (`npx -y @agentclientprotocol/codex-acp`). There is a public registry with the rest. Any other command can be typed in.

**MCP.** Strobe is the *server*, over stdio. The version of 2026-07-28 has no opening handshake; most agents still speak 2025-11-25. The official Rust crate `rmcp` (3.x) answers both. A server may keep nothing between calls, so every tool names the file it works on.

## An agent's own copy

Two agents and a person can work on the same scene, without Git and without a remote.

1. A new agent gets a copy of the project in the user's data folder, not inside the project. An agent inside a Git repository would otherwise find that repository and work on the wrong files. Copies share disk space where the file system can.
2. Before each message, the copy is brought up to date with what the person changed since.
3. When the agent stops, Strobe compares the copy with how it was. The difference is a **change**: a list of files, each with its text before and after.
4. **Keep** puts the change into the project as one step that Undo takes back. **Drop** forgets it. The agent hears which, with your next message.

If the person changed the same file meanwhile, both changes are put together: in a scene shape by shape and key by key, in text line by line. Only when both changed the same thing does Strobe ask: **Yours**, **Theirs**, or **Theirs as a new file**. Nothing is ever overwritten without a word.

An agent can be set to **Keep by itself**; then its change goes in at once, and Undo is there.

## In the window

**Bottom row.** One thin row, one button for each agent: a dot, its task, and what it waits for if it waits for you. Green and pulsing: working. Yellow: wants you. Grey: done. Red: stopped with an error. `+` starts a new one. The row is hidden while there are no agents.

**The tab.** An ordinary tab named after the task, which can stand beside any file. From top to bottom:

- What you said, with a yellow line at its left and where it was said.
- What the agent answers, as Markdown, as it comes in.
- What it did, one dim line for each step, folded to **12 steps** once it is done.
- The change: **2 files changed**, Drop, Keep. One row per file: a scene with its frames and **Compare**, a text with its lines added and removed. After a change of code, levels or tables one quiet line says how the project's tests went in the agent's copy, with **Send back** when some failed. It never stands in the way of Keep.
- A question from the agent, with the agent's own answers as buttons.
- At the bottom a box to reply in. Files, clips, frames and pictures can be dropped in. Under it the agent and model at the left, Send or Stop at the right.

Strobe asks no permission questions of its own. When an agent asks, its question is shown with its own choices.

**Compare.** Before and after, side by side, with one timeline for both. Frames that differ are marked. Texts show their changed lines.

## Comments

Select words in a document, a frame on the timeline, an area of the stage (hold C and drag) or a shot on a board, and write. **Send** gives it to an agent; **Save** only keeps it. The answer appears under the comment, and the place keeps a yellow mark until you press Done.

One file for each, `.strobe/comments/<id>.json`:

```json
{ "strobe": 1, "id": "c-7k2", "path": "docs/game-design.md",
  "on": { "text": "It hits the ground and squashes flat.", "before": "0.5s ", "after": "\n1.0s" },
  "state": "open", "agent": "bounce-timing",
  "says": [
    { "who": "you", "at": "2026-12-27T10:00:00Z", "text": "Flatter, and hold it one frame longer." },
    { "who": "Bounce timing", "at": "2026-12-27T10:02:10Z", "text": "Done. See frames 12 to 15." }
  ] }
```

`on` is one of: `text` with what stood before and after it; `frame` with an optional `layer` and `to`; `frame` and `area` [x, y, w, h]; `shot`. When the words are gone, the comment moves to the top of the page and says so. The document itself is never touched.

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
- **Hand edits:** what is in the project, compared with what the kept take delivered. **Doing it again** gives the agent both, and puts the hand edits back on the new take. The switch **Keep my changes** is on.
- **Out of date:** the hash of a source no longer matches. The scene's tab, its row in Files and its shot on the board get a small yellow clock: "Shot 2 changed since this was made." It never starts anything by itself.
- `.strobe` is worth keeping under version control. Only copies of projects live outside it.

## Scenes from a board

**Make scenes** on a board starts one agent with one job. The steps are fixed; the agent only does the current one.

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

No company is named in the app, and no key is ever written into a project. Settings are per computer: `agents.yaml`, `models.yaml` and `keys.yaml` in the config folder; a project only names what it prefers. Agents use slots through `strobe make`; an agent that can make pictures by itself may do that instead. Everything made this way arrives as takes.

## Guides in the project

The template's `AGENTS.md` and skills name only what works. Every plan that adds something agents can use also adds it to the skill it belongs to. Older projects get the newer guides when opened, but only files nobody has changed; for the others Strobe offers the difference.

## Left out

Agents on another computer, agents that start by themselves, several people on one project, a list of prices.
