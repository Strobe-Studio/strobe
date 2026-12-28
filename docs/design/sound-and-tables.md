# Sound, music and tables

What steps 300 to 390 build. The pictures are `ui-mockup.html#sound`, `#midi` and `#data`. Where they differ, this file wins.

## The original is never changed

What you set for a sound is kept beside it, in a file with the same name and `.yaml` at the end. No such file: the sound plays as it is.

```yaml
# audio/bounce.wav.yaml
strobe: 1
start: 0.02
end: 0.58
fadeIn: 0
fadeOut: 0.12
volume: 0.8
pitch: -2
vary: 0.05
```

- `start` and `end` in seconds of the file. `volume` 1 is as recorded, up to 4. `pitch` in half steps; like a tape, higher is also shorter. `vary` changes pitch and volume a little each time, by at most this part, so ten footsteps are not the same footstep.
- Whoever changes it writes only what differs, and the file goes when nothing does. A mistake in it is named with its line by `strobe check`.
- The Files list does not show these files. Moving or renaming a sound takes them along.
- It applies wherever the sound is used. One use can add its own.

## Sounds made of layers

A finished recording of a shot or a door can be made louder or shorter, but not "heavier". So a sound may be put together, as sound designers do it: `audio/rifle.sound.yaml` names its layers (crack, body, thump, bolt), each a recording or a simple wave, with when, how loud, how high and how bright, and for the whole its punch, its place and its distance. The recordings stay as they are. The whole format is in plan 302. Picture: `ui-mockup.html#layers`.

- **People and agents change the same numbers:** the page (305), `strobe sound` and MCP (303). A locked layer is left alone.
- **The place makes the echo,** not the recording. So layers are recorded or asked for dry, and one shot fits a street and a forest.
- **It is made once, in six versions when something varies,** and is then an ordinary sound for mixer, video and game. That takes a few milliseconds and needs no effects while playing.
- **Where layers come from:** a file, a microphone (330), a sound model (306), or waves. `source` says it.
- **How a game should sound** stands in `docs/sound-style.md` of the project, beside `art-style.md`; the guides send everyone there before a sound is made (303).

## In a scene

```json
"audio": [
  {"src":"audio/theme.ogg","at":1,"volume":0.5,"repeat":0},
  {"src":"audio/bounce.wav","at":13,"sync":"event"}]
```

| Field | Meaning |
|---|---|
| `sync` | Left out: it follows the timeline, as Flash's Stream did. Scrubbing and starting in the middle find the right place, and it stops with the scene. `event`: it starts when the playhead reaches the frame and then plays on its own, even past the end of the scene. |
| `repeat` | How many times. Left out: once. 0: until it is stopped. |
| `volume` | Multiplied with the sound's own. |
| `until` | A frame to stop on, for both kinds. |

Old scenes mean what they always did. The editor, a rendered video and a game as a program use the same mixing code; in a browser the browser plays the files, from the same worked out numbers. In videos `vary` is worked out from the frame, so two renders are equal.

## The sound view

Wave, playhead, play, loop, two handles to trim, and fades drawn over the wave. At the right the numbers, and **In this scene** when a scene is open beside it. **Record** makes a new file in `audio/`. **Replace** picks another file and keeps the settings. Everything can be undone while the tab is open.

## Music

`.mid` files in `music/` play everywhere a sound does. What the file cannot say is kept beside it:

```yaml
# music/theme.mid.yaml
strobe: 1
volume: 0.9
tracks:
  - {track: 1, plays: square}
  - {track: 2, plays: bass-finger, volume: 0.7}
  - {track: 3, plays: drums, mute: true}
```

`plays` is one of the **waves** `square`, `pulse`, `triangle`, `saw`, `sine`, `noise`, or a **real instrument** by name. Left out: what the MIDI file asks for.

| Part | Choice | Licence | Size |
|---|---|---|---|
| Waves | our own code in `strobe-sound` | Apache-2.0 | nothing |
| Reading and writing MIDI | `midly` 0.5 | Unlicense | small |
| Playing real instruments | `rustysynth` 1.3 | MIT | with kira about 56 KB compressed in WebAssembly |
| The instruments | FluidR3 Mono GM, the 128 of General MIDI and its drum kits, by Frank Wen and Michael Cowgill | MIT; its notice must go along | 14.5 MB (SF3) |

- The instruments come with the editor, not with the project and not in the repository. `bin/instruments` fetches them once and checks their hash. Without them, music plays with waves and the view says so.
- **A finished game gets only the instruments its songs use,** unpacked and cut out: a flute is 0.6 MB, a piano 3.8 MB, a drum kit 6.3 MB. A game with only waves gets none. Packing them smaller belongs to publishing.
- **In a browser** our own code plays the song, since no browser plays MIDI. It is worked out half a second at a time, a few seconds ahead, by the same code as in the editor, so music starts at once and stays small in memory (355). The cut instruments and their notice are packed with the game.
- `plays` may also name a SoundFont of the project, `"plays":"music/my-piano.sf2"`, with `"program":0` for the instrument in it.
- Looked at and not chosen: GeneralUser GS (32 MB; its author says the source of some samples is not certain), MuseScore General (MIT, but 206 MB unpacked), `oxisynth` (LGPL), the `rustysynth-ext` fork (few users).

**Songs made in Strobe are text files,** `music/theme.song.yaml`: patterns, put together into parts, that people change on a page and agents as text (`music.md`, plans 341 to 364). They play through the same `Song`, waves and instruments as described here. A `.mid` is played and looked at but not changed; it can be made into a song file.

## Tables

A table is a plain CSV in `data/` or `levels/`. **A formula is written in its cell,** as spreadsheets do, and nothing else is stored:

```csv
name,kind,weight,bounce,price,damage
Rubber ball,ball,10,1.0,5,=C2*D2+LEVEL*2
Beach ball,ball,4,1.6,15,=[@weight]*[@bounce]+LEVEL*2
```

- The first row holds the names of the columns. A cell that starts with `=` is a formula; `'=` at the start is plain text.
- `C2`, `C2:C6`, `$C$2`, `SUM`, `IF` and the other common functions work as in Excel, with commas between arguments and a point in numbers.
- `[@weight]` is this row's weight and `[weight]` the whole column. They survive a row put in by someone who does not know about formulas, so agents are told to use them.
- `enemies!B2` and `enemies!health` reach into `data/enemies.csv`.
- **Named values** are a table too, `data/names.csv`, with the columns `name,value,min,max,step,note`. `LEVEL,1,1,50,1,The player's level` gives every table `LEVEL`, the panel a slider from 1 to 50, and text `{LEVEL}`.
- Rows nobody touched are written back exactly as they were, quotes and line ends included.

**Why in the cell and not beside it:** one place to read and change, a formula moves with its row, and an agent that opens the file sees what decides the number. A second file with cell addresses would point at the wrong cells after the first outside edit. The price is that the file shows formulas and not results. So `strobe table data/items.csv` prints the results as plain CSV, `--set LEVEL=10` with another value.

**What other programs show**

| | Formulas with cells | `LEVEL`, `enemies!…` | `[@weight]` |
|---|---|---|---|
| Excel (from its documentation, not tried) | worked out | an error such as `#NAME?` | an error, or text |
| LibreOffice 26.8 (tried) | worked out, if "Evaluate formulas" is ticked in its import window; else the formula as text | `#NAME?` | `Err:507` |
| Any other reader | the formula as text | the same | the same |

**Saving a CSV from Excel or LibreOffice replaces formulas by their results.** Strobe notices when an outside change turned formulas into values, says how many, and offers to put them back. For handing a table to someone, **Save results as** writes a copy with values only.

**In the window:** the grid, with a formula line above. At the right **Try the numbers**: a slider for each named value the table uses. Sliding changes what you see, not the file, until **Keep**. Under it a chart of the selected cells over one named value; a chart worth keeping goes into `data/charts.yaml`. **Used by** lists every table, document, scene and script that names this table.

**The engine** is a crate of its own, `strobe-table`, Apache-2.0, with no dependencies, because games work out damage while they run. Existing engines were looked at: `ironcalc_base` and `formualizer` are good and free enough, but bring a whole workbook along and know nothing of `[@weight]` in a CSV.

## Left out for now

Effects while playing, a place chosen by the map, sounds inside clips (they come with game logic), pitch without changing the length, cell colours and formats, sorting and filters, Excel files.
