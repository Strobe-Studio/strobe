# Ask for a song, and have only the marked places changed
<!-- dangle: depends=362,790,775 -->

Read first: `AGENTS.md`, `docs/design/music.md`, `docs/design/agents.md` ("Takes"), `crates/strobe-core/src/takes.rs` (770), `slots.rs` (790), `crates/strobe-core/src/songs/` (341, 342), `src/music.tsx` and `src/patterns.tsx` (360, 362), the template's skill `songs`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

> **Find out first:** ask three agents, one of them small, for ten songs and ten changes each, with the skill as it is then. Make sound files and give them to the person to judge. What sounds bad again and again goes into the skill as a rule before anything here is built.

## Goal

"A calm song for the menu, 16 bars" gives a song that can be opened and changed. "Bars 3 and 4: sadder" changes bars 3 and 4 and nothing else. Both arrive as takes: heard beside the old one, and kept or not.

Files: new `crates/strobe-core/src/songs/ask.rs`, `takes.rs`; `crates/strobe-cli/src/tools.rs`; `src/music.tsx`, new `src/song-takes.tsx`; the template's skills `songs` and `takes`; new `tests/song_takes.rs`, new `SongTakes.test.tsx`.

## Asking

- **On the page:** the field of Mark… gets the button Ask, which writes the wish into `.strobe/jobs/` (as 780 does) and shows **Give this to your agent** (073): "In /home/me/my-game, run `strobe music ask next` and do what it says." With nothing marked it is about the whole song. "Another one like this" in the menu of a song, a part and a pattern.
- What the agent gets: the path of the song, the marks with their words, what is locked, `strobe music look`, and the skill. It works in a take (770).
- `strobe music ask theme "less busy" --at "fight"`, and the same over MCP, for agents that ask others.

## What comes back is looked over

1. `strobe check` finds no mistake; else `take finish` refuses it and says why.
2. **Outside the marks everything is the same, note for note** (`SongFile::same`, 342). If marks were given, everything else counts as locked. A difference is put back from the old file where that can be done bar by bar, and said: "Bar 7 was changed as well. It was put back."
3. Marks that were answered are gone in the take, and stay in the song until it is kept.

## Comparing

The page shows the take in place of the song, with a bar on top: **Old**, **New**, Keep, Throw away, Ask again. Old and New change over while it plays, at the same place, within a tenth of a second. New notes are bright, taken away ones hollow. With several changed patterns each has a tick, so some can be kept. Hand edits since the ask stay: the take is joined with them through 770's way for three versions, pattern by pattern and bar by bar.

## Songs from a music model

The slot `music` (790) may deliver a recording or a `.mid`. A `.mid` is offered as a song (342). A recording is used as a sound; beside the choice stands "A recording. Its notes cannot be changed." An agent that writes text is the usual way.

## Tests

With a pretended agent, a small program: a good answer; one with a wrong bar, right at the second try; one that changes a locked bar and another part; one that never answers. Keep some patterns; keep after a hand edit at another bar and at the same bar. Old and New at the same place. Pictures of the page with a take.

## Left out

Sounds made as numbers (their own plan), singing, notes out of a recording.

## When you are done

- Quick check while working: `cargo test -q -p strobe-core --test song_takes`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".
