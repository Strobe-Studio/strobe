# Directed animation and larger games

What steps 800 to 890 and 970 to 990 build. Maps, 910 to 950, are in `maps.md` and come much earlier. Several of these need an experiment first; each plan says which one at its top. If the experiment fails, the part made by hand still stands.

## Music: the note editor

A `.mid` opens as a grid of notes: time across, pitch up, one color for the track in front and a dim one for the others. Picture: `ui-mockup.html#midi`.

- Click to add, drag to move, drag the end to make longer, Delete to remove. The strength of each note is a line at the bottom that can be dragged. Notes land on a grid from 1/4 to 1/32, or freely with Alt.
- Tempo, bar length, and for each track a name, a volume and what it plays as. How music sounds and where that is kept is settled in `sound-and-tables.md` (`music/<name>.mid.json`); the editor only adds changing the notes.
- The file stays an ordinary MIDI file. What Strobe does not show, it keeps.

It is meant for sketches: "a melody like this". Mixing, effects and recording belong to a music program.

## Lip sync

1. Put a voice recording on the timeline and choose the mouth: a clip whose frames are labelled with mouth shapes.
2. **Lip sync** fills a mouth track: which shape from which frame. Any shape can be changed on the timeline by hand, and changed ones are kept when it is run again.

Nine shapes, by letter, as in classic cartoons: `A` closed (M, B, P), `B` teeth together (most consonants), `C` open (eh), `D` wide open (ah), `E` rounded (oh), `F` puckered (oo), `G` teeth on lip (F, V), `H` tongue up (L), `X` at rest. A to F are needed; without G, H or X the nearest is used (B, C, A).

The mouth is a clip instance set to hold one frame, so this needs no new kind of thing in the format: lip sync writes keys. The recognising is done by the `lipsync` slot. Rhubarb Lip Sync (free, runs offline, MIT licence) is the one we test with; it knows English best and has a mode for other languages.

## In-between frames drawn by AI

A tween moves shapes; it cannot turn a head. For that, two drawn frames and a note go to the `between` slot, and new frames come back **as a take**: pictures on their own layer, compared with the plain tween. Good ones are kept as they are, or traced by hand. The two key drawings are never changed.

Open question: whether today's models keep flat colors and clean outlines well enough. The plan measures that before anything is built around it.

## AI video

A video from the `video` slot, or any video file, is used in one of three ways:

- **Background or cutscene:** a layer that plays the video in step with the scene. It *is* exported, unlike a guide.
- **Sprite frames:** choose a stretch, choose how many frames, cut the figure out with the `cutout` slot, and get a sheet of frames that becomes a clip.
- **Guide:** see `agents.md`.

## Characters from a sheet

One approved drawing becomes a figure that can move: separate parts, drawn whole where another part covered them, each with a joint.

- The result is a clip with one group for each part (`head`, `arm-left`, `hand-left` …), a joint point for each and a parent. Turning the upper arm takes the hand along.
- Parts come from a person, from an agent that redraws them as vector shapes, or from the `cutout` slot. Approving a figure means looking at three test poses made from it.

Open question: whether hidden areas can be filled in well enough by a model. Redrawing as vector parts by an agent is the fallback and needs no model.

## Maps

See `maps.md`. Plans 910 to 950 build them, before the first game. This file covers what comes on top: rules, saves and the automatic player, plans 970 to 990.

## Rule cards

A rule is a card: **When** something happens, **If** something is so, **Then** do this. Cards live in `logic/<name>.rules.json`; a clip, a scene or the whole game has its own.

```json
{ "strobe": 1, "for": "library/Hero.clip.json", "rules": [
  { "id": "rule-1", "name": "Coins", "when": { "touches": "Coin" },
    "if": [{ "value": "alive", "is": true }],
    "then": [{ "add": 1, "to": "coins" }, { "remove": "other" }, { "sound": "audio/coin.wav" }] } ] }
```

- Strobe writes TypeScript from them, `logic/<name>.rules.ts`, marked as generated. The game runs only that. So cards can do nothing that code cannot, and anyone can read what a card means.
- The words are a short, fixed list. What does not fit is a method in the clip's own code, and a card can call it: `{ "call": "bounce" }`.
- Numbers on a card can be given a slider and changed while the game runs. **Try it** plays one rule alone in an empty room.

## Saves

Game code already has `save.set` and `save.get` (`game-code.md`). Larger games get slots on top: a list of saved games with a picture, a name and a time; a version number with a function that brings old saves up to date; saving by itself at checkpoints; and a page in the editor to look into a save, change it and start from it. Nothing leaves the player's computer.

## The automatic player

Runs a level (a scene with a map, or any other) with no window, much faster than in real time, with the same fixed step as the game. It explores: hold right, jump, wait, and so on, remembers where it has been, and goes on from the most promising place. It answers with **Finished in 41 seconds** and the keys pressed, or **Stuck** with a picture and a map of everywhere it got to.

- It needs to know what finishing means: a method `finished()` on the level's scene, or reaching the object named `finish` on the map.
- The keys it pressed are a recording that can be played in the editor, and kept as a test.
- "Stuck" means that it found no way in the given time, not that there is none. The words on screen say so.

Open question: how large a level it can explore within a minute.
