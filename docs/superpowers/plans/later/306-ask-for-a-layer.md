# Ask for a layer, or for a change in words
<!-- dangle: depends=305,790,775 -->

Read first: `AGENTS.md`, `docs/design/agents.md` ("Takes"), `docs/design/sound-and-tables.md` ("Sounds made of layers"), `crates/strobe-core/src/takes.rs` (770), `slots.rs` (790), `layered.rs` (302, 303), `src/layers.tsx` (305), `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

> **Find out first:** with one real sound model, ask for ten layers ("the dull body of a rifle shot, dry, no echo") and for ten whole shots. Give both to the person to hear. If single layers come out badly, let the page ask for a whole sound and cut it into layers by hand.

## Goal

"Heavier, and a little further away" changes the numbers of a sound. "Another crack" brings new recordings for one layer. Both come as takes: Old, New, Keep.

Files: new `crates/strobe-core/src/layered/ask.rs`, `takes.rs`; `crates/strobe-cli/src/tools.rs`; `src/layers.tsx`; the template's skills `sounds` and `making-with-models`; new `tests/sound_takes.rs`, `SoundTakes.test.tsx`.

## Two ways of asking

- **Change it in words,** the field at the bottom of the page: for the chosen layer, or the whole sound when none is chosen. It writes the wish into `.strobe/jobs/` (as 780 does) and shows **Give this to your agent** (073): "In /home/me/my-game, run `strobe sound ask next` and do what it says." That gives the path, `strobe sound look`, `docs/sound-style.md` and the skill; the agent works by commands (303) in a take (770). What was not asked about, and every locked layer, must be the same afterwards; a difference is put back and said.
- **Ask AI** under Add a layer, and "Another take" on a row: the slot `sound` (790) with words, length, and the present recording as `like` if wanted. Three takes. "dry, no echo, no music" is added to the words, because the place makes the echo. Results go to `audio/<sound>/` with a free number when they are kept, with `source` naming the model. Silence at the ends is set aside by `start` and `end`, never cut.

In the shell and over MCP: `strobe sound ask rifle "heavier" --layer body`, `strobe sound layer rifle crack "a sharp dry crack" --count 3`.

## Comparing

**Old** and **New** change over while it plays, at the same place. Changed layers have a bright edge; changed numbers show the old value in grey. **Keep** or throw away. Both are played equally loud, because the louder one always seems better; a small switch turns that off.

## Tests

With pretended programs: a good change; one that touches a locked layer; one that never answers; three takes of which one is kept; a hand edit in between. Old and New at the same place and equally loud. Pictures.

## Left out

Checking a sound against the style by itself, whole sound packs, voices.

## When you are done

- Quick check while working: `cargo test -q -p strobe-core --test sound_takes`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".
