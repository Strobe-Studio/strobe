# Agents inside Strobe: put aside

Decided on 27 December 2026: Strobe has no chat of its own. People bring the agent they already use (`agents.md`). This page keeps what was worked out for agents inside Strobe, in case it is wanted one day. Its plans are 730, 740 and 750 in `docs/superpowers/plans/later/not-planned/`. Nothing may wait for them.

**When to take it up again:** many people who have never used an agent get stuck at the start, or outside agents cannot do something that matters and no command can mend it.

**What must stay true then:** the built-in agent uses the same commands as every other. It gets nothing that an outside agent cannot have.

**What is there to build on:** the list of commands (067), MCP (068), the open window (069), history and writing several files as one step (072), notes (074), takes (770). The plans were written before those; correct them first. They need `Place.home`, `Place.agent` and `strobe mcp --home --agent`, which 067 and 068 no longer make.

## The protocols, as they are in December 2026

**ACP.** JSON-RPC over stdin and stdout, one message per line. Strobe starts the agent as a program and is the *client*. Version 1 is stable and what we use; version 2 is a preview that the same Rust crate will switch to later. We rely only on what both have:

- `initialize`, `session/new` (with `cwd` and `mcpServers`), `session/prompt`, `session/cancel`, `session/update`, `session/request_permission`, and `session/load` where the agent says it can.
- **Not** the client's file and terminal methods. Version 2 drops them, and an agent with its own copy does not need them.
- Models and modes come from the agent as config options. Strobe shows what it is given and has no list of its own.

Speaks ACP by itself: opencode (`opencode acp`), Gemini CLI (`gemini --acp`), Copilot CLI (`copilot --acp --stdio`), Cursor, Goose, Kimi, Qwen Code, Mistral Vibe and others. Through an adapter: Claude (`npx -y @agentclientprotocol/claude-agent-acp`), Codex (`npx -y @agentclientprotocol/codex-acp`). There is a public registry with the rest. Any other command can be typed in.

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

## Its settings

One file, `agents.yaml`, in the config folder:

```yaml
use: claude                   # the one a new talk starts with
claude:
  run: npx -y @agentclientprotocol/claude-agent-acp
  model: opus                 # left out: the agent's own choice
  keep: ask                   # ask, or itself: its changes are kept without asking
```
