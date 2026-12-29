---
name: nsh-window
description: "Use when changing Strobe's window: App.tsx, anything in src/, or ext/strobe-native."
---

# Working on the window

The window is written in TSX for nsh, which is not React: components run once, and signals update the views that read them. The types are the reference: `.nsh/types/nsh/*.d.ts` (run `nsh check` once if they are missing). nsh's own guide is `skills/nsh/SKILL.md` in its repository, https://github.com/longbridge/nsh.

## Shape of the code

- `src/studio.ts` holds the state as signals and calls `strobe-native`; so do `src/game.ts` for the running game and `src/settings.ts` for the settings, and no other file. Views read signals and call their functions.
- `setting<number>("look.text")` in a view draws it again when that setting changes. How the panel and the sides stand is in `src/tabs.ts`, and call `remember()` after changing it.
- The scene lives in Rust. The window sends one JSON command (`run({ do: "..." })`) and gets the new state back.
- Whatever is new here must work without the window too: a new entry of `COMMANDS` needs `outside`, and a new call of `strobe-native` a line in `CALLS` in `src/door.ts`.
- Look at `docs/design/window.md` and the mockup before adding a panel, a button or a shortcut.

## Traps we have already fallen into

- A condition on a whole state signal (`scene() ? … : …`) rebuilds everything inside it on every change, and loses focus and scroll. Put the question in a `computed` first: `const hasScene = computed(() => !!scene())`.
- `pointerEvents` goes in `style`, not in a prop.
- On Linux with nsh 0.11, `Editor` with `softWrap` hides the last word of a row that is exactly full. Take a screenshot of long paragraphs at several widths.
- Long lists and timelines must be virtualised. A real project has 5,000 frames.
- Text inputs need `{ when: "notEditing" }` on plain-letter shortcuts, or typing triggers tools.
- Never use function keys for shortcuts.

## Names

Give every control a `role` and an `accessibilityLabel`. Tests find controls by them, and so do people who use a screen reader.
