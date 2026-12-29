# Plans

Each file here is one job for one agent: it starts with nothing but the repository and the plan.

020 to 060 are the player: clipping and blending, groups, pictures, clips, settings and pins. 062 to 076 are the settings and everything for the agents people bring themselves: Strobe has no chat of its own (`docs/design/agents.md`). After them comes **one chain that leads to a first game played in Strobe's window** as early as possible. Everything the first game does not need waits in `later/`.

## The chain

**Settings and commands,** after 061 and before the chain. 062 and then 056 to 058 are needed by the chain: scenes become YAML before more is built on them. 062 has the reader and writer for YAML that play scripts (563), maps (910), text styles (200) and sound settings (300) use. If one of 063 to 076 fails, the game goes on. **072 to 078 wait until 547 is there:** what a battle needs goes first.

| Plan | What | What can be seen or tried after it | Really needs |
|---|---|---|---|
| 062 | Settings in YAML files | `strobe settings` lists, sets, checks | nothing |
| 056 | Scenes and clips are read from YAML | `strobe render scenes/a.scene.yaml` | 062 |
| 057 | They are saved as YAML; old projects changed over | `strobe to-yaml`; comments stay when the window saves | 056 |
| 058 | The guides and the example | An agent writes YAML scenes | 057 |
| 063 | `strobe.yaml` in place of `strobe.json` | An old project is changed over when it opens | 062; order |
| 064 | Settings count in the window; layouts | Edit a file and the window follows; drag the panel, save a layout by name | 063 |
| 065 | The Preferences page | Ctrl+, : search, change, put back; other shortcuts | 064 |
| 066 | Models, keys | Write down a web address and try it: a picture comes | 065 |
| 067 | One list of commands | An agent in a terminal looks, changes, pictures, exports | 063 |
| 068 | The same over MCP | Claude Code, Codex, opencode, Hermes use Strobe | 067 |
| 069 | The open window; nothing missing | An agent opens a file and goes to a frame in your window; Connect an agent | 065, 068 |
| 071 | `strobe skill install` | Say "make a cartoon with Strobe" to any agent, in any folder | 069 |
| 072 | History | Delete a project's folder and get it back | 069 |
| 073 | Copy for AI, Open my agent | Select a shape, copy, paste into your own agent | 069 |
| 074 | Notes | Pin a wish to a frame; any agent answers it there | 072, 073 |
| 076 | `strobe doctor`, `strobe prime`, completions | See at once why something does not work; an agent starts with the state of the project | 071, 074 |
| 078 | Tables in documents | A Markdown table looks like one, and a cell is changed by pressing it | 074 |

Then the game. It runs in this order. The numbers are not in order, since the plans kept the names that others refer to; the line `<!-- dangle: depends=... -->` in each keeps it. Nothing in it is thrown away later: a plan that was cut has its other half in `later/`, which adds to it.

**These plans are split for a small agent.** Each row is one goal. The `depends` line chains the parts; a later plan depends on the last part it needs.

| Plan | What | What can be seen or tried after it | Really needs |
|---|---|---|---|
| 061 | Two script engines in one program: a trial | Nothing yet; a clear yes or no. **Everything with code rests on it** | 060 |
| 500 | The running game: clips that live | Tests only | 060 |
| 551 | Play the game in a tab | **First thing to see:** press Ctrl+Enter and clips move by themselves | 500 |
| 584 | A `.swf` as material | Import an old game: every symbol and part is a clip you can open and play | order |
| 585 | Scripts from an older `.fla` | Read the old scripts in `references/flash/scripts/` | 584 |
| 577 | The maker's own keys from an older `.fla` | A walk has its layers and few keys instead of a key in every frame | 585 |
| 578 | Names, and frames that are choices | Clips have names; a gun or clothes are a setting to pick | 577 |
| 583 | Proof with one character | Change one arm and see it in every movement, also mirrored | 578 |
| 505 | Buttons, presses, actions without code | By script: buttons change state, a press changes the scene | 500; order |
| 510 | TypeScript to JavaScript | Tests only: mistakes with file and line | order |
| 515 | Running code: the `Clip` class | Tests only: `start`, `update`, `onPress` run | 505, 510, 061 |
| 550 | Playing with code: input, errors, console | **First thing to play:** press a button or a clip in the Play tab and code answers | 515, 551 |
| 520 | Adding, removing, events, scenes | Clips that appear and go, sorted by depth | 515; order |
| 522 | Moves over time, and waiting | `await this.to(…)`, `wait`, `ended` | 520 |
| 535 | Keys and pointer in code | Steer something with the arrow keys or the mouse | 550 |
| 565 | `strobe play`: a game played by script | Agents play and check by themselves; the skill `game-code` | 550, 535 |
| 545 | Repeatable chance, tables of numbers | Change a number in `data/guns.csv` and the game follows | 565 |
| 566 | `strobe test`: one command, and tests for rules | Write `logic/rules.test.ts`, run `strobe test`, see file, line, expected and came | 545, 565 |
| 300 | Sound settings and one mixer | Trim or quieten a sound with a small file beside it | 060; order |
| 536 | Sounds from code | Hear a shot in the Play tab | 300, 565 |
| 563 | Play scripts in YAML | `tests/level-1.play.yaml`; old ones still play | 566, 062 |
| 564 | Hundreds of games, and agents who know the tests | 300 games by the computer with the seed that failed; the skill `game-testing`; the rule in `AGENTS.md` | 563 |
| 910 | The map file | `strobe check` reads a map | 545; order |
| 912 | What can be reached | Tests only | 910 |
| 920 | Drawing maps | See an isometric map with things in front and behind | 910 |
| 922 | A map opens as a map | **Open a mission and see it,** with soldiers where they start; show what can be walked on, seen through, reached | 920 |
| 570 | Maps in code: places, standing, walking | Press a tile and a character walks there | 920, 520, 522, 535 |
| 572 | A way, reach, sight, coloured tiles | Press a unit: where it can go turns blue | 570, 912 |
| 200 | Text | Words in a scene and in a clip | 060; order |
| 210 | Values in text | A number that flies up; a button with its own word | 200, 500 |
| 547 | Saved values | Stop the game, start it again: what was reached is still there | 515, 551; order |
| 576 | Sounds from a `.swf` | Old sounds come into `audio/`/`music/`; a frame `StartSound` becomes calls | 578, 210, 505, 536 |
| 593 | Texts from a `.swf` | Changing texts become real text with outlines and settings | 576 |
| 594 | Frame actions from a `.swf` | Simple frame stop/play/goto/calls imported; others noted | 593 |
| 591 | Small tactics: map, art and table | Our own small iso map, soldier clips, effects and `guns.csv` | 570 to 594 |
| 595 | Small tactics: rules, enemy and battles | Rule tests and 200 whole battles by the computer | 591 |
| 596 | Small tactics: screen, window test and report | **A whole battle to play** and the report | 595 |
| 915 | Changing a map: core edits and undo | Tests only: paint, line, box, fill, heights, layers, undo | 922, 596 |
| 916 | Changing a map: stamps, objects and limits | Tests only: copy/turn/stamp, object changes, limits, reach re-export | 915 |
| 930 | Map editor engine state and commands | Tests only: `MapFile` commands, pointer, save, conflict | 916, 074 |
| 931 | Map editor view and page state | Editor overlays and state in `strobe/map` | 930 |
| 932 | Map editor page | **Edit a map in the window:** tools, layers, tiles, properties, undo, save | 931 |
| 933 | Map editor extras | New map and tile set, add tile, stamps, Play, notes, conflicts | 932 |
| 940 | Map objects: format, areas, links and checks | Objects, areas, `@` links and game map access | 933 |
| 941 | Map objects: Object tool, Properties and list | Put down/edit objects, link lines, Objects list | 940 |
| 942 | Kinds: file, typed values and full objects | `levels/kinds.yaml`; `full_map` used everywhere | 941 |
| 943 | Kinds: checks and map commands | `strobe check` kinds; `strobe map kinds`/`objects` | 942 |
| 945 | Kinds in the map window | Typed fields, reset dots, Make a kind of this | 943 |
| 944 | Paths: format, geometry, game code and checks | Paths in map YAML; `m.path`/`follow`; checks | 943 |
| 947 | Paths in the map window | Draw and edit paths on the map | 944, 945 |
| 946 | Picture layers and groups: engine | Sky/fog pictures and hidden floor groups in format/drawing/game | 947 |
| 949 | Picture layers and groups in the window | Make groups and picture layers in the editor | 946 |
| 935 | Edges that fit themselves: engine | Edge rules, nearest pictures, checks, example tiles | 949 |
| 952 | Edges in the map window | Edges page to fill missing pictures | 935 |
| 948 | Brushes with chance and terrain: engine | Weighted scatter brushes and sand/snow mixing | 952 |
| 953 | Brushes with chance and terrain: window | Multi-tile hand, weights, Save as brush, Terrain brush | 948 |
| 950 | Maps by agents: commands and skill | `strobe map look/change/new/check/picture`; `maps` skill | 953 |
| 954 | Hand over a map area in the window | Copy for an agent and Note from a selected area | 950 |
| 955 | Tiled import: tile layers, tile sets, flips and animation | Read `.tmx`/`.tmj` tile data into maps | 954 |
| 956 | Tiled import: objects, kinds, properties, paths and layers | Tiled objects, classes, properties and layers come over | 955 |
| 957 | Tiled import: command, report and hostile files | `strobe map import`, report, File drop; safe on strange files | 956 |
| 958 | Tiled export and round trips | `strobe map export` and the map back again unchanged | 957 |
| 302 | Layered sounds: format, layers and filters | `audio/rifle.sound.yaml` mixes takes and waves | 958, 300 |
| 961 | Layered sounds: punch, distance, place and versions | Whole-sound effects and six varying versions | 302 |
| 962 | Layered sounds in projects, scenes and code | `strobe check` and scenes/code play layered sounds | 961 |
| 303 | `strobe sound`: look and make | `strobe sound look`/`make` with hints and picture | 962, 068 |
| 340 | MIDI files: read and tuning | Read `.mid` and `.mid.yaml`; check unknown tracks | 596, 962 |
| 963 | `strobe sound`: change, SoundEditor and MCP | `change`/`new` with locks, comments and undo | 303 |
| 964 | Sound style and sound skills | New projects get `docs/sound-style.md`; `sounds` skill | 963 |
| 965 | MIDI waves and playback | A `.mid` in a scene plays with simple waves | 340 |
| 341 | Song files: read, mistakes and `write_bar` | `.song.yaml` parsed with exact notes and line mistakes | 965, 062 |
| 350 | Recorded instruments: download, licence and names | `bin/instruments`, licence and 128 names | 965 |
| 966 | SoundFont bank: read and cut | Read/cut `.sf2`/`.sf3`; tiny bank tests | 350 |
| 967 | Recorded instruments in songs, exports and music command | Piano plays; `strobe music list`; export bank | 966 |
| 968 | Song files in projects, playback and the songs skill | `.song.yaml` plays in projects; `strobe check`; `songs` skill | 341 |
| 342 | `strobe music look` and musical hints | `strobe music look`, hints and `--picture` | 968, 967, 068 |
| 971 | `strobe music change`, locks and SongEditor | Change bars/parts/instruments with undo and locks | 342 |
| 972 | `strobe music`: MIDI in and out | MIDI to song file and back; song to `.mid`/`.wav` | 971 |
| 343 | Singer: music played piece by piece | Tests only: `go`/`level`/`place` without cuts | 972, 536 |
| 973 | Music follows the game | `music.go`/`only`/`level` in Play tab and `strobe play` | 343 |
| 360 | Song page engine: tuning, Studio.song and notes renderer | Engine for song page; `note_at`; 100k notes | 973, 069 |
| 974 | Song page: notes, parts and tracks | See/hear a song, parts, tracks, simple waves | 360 |
| 975 | Song page: Plays as and instrument download | Recorded instruments menu, audition, Get them | 974 |
| 305 | Layered sound page: rows, dragging and playback | **Put a sound together by hand** and hear it | 964, 975 |
| 362 | Changing a pattern on the song page | Edit notes, chords, drums and bars with undo | 975 |
| 976 | Arranging songs and making new songs on the page | **Make a loop by hand** and arrange parts; New song | 362 |
| 977 | Layered sound page: right panel, actions and wave layers | Edit fields/curve/waves, Used by, commands | 305 |

"order" means that the line in the plan also holds a plan back only to keep this order. They run one after another, because many change the same files.

- **If 061 says no:** stop, and decide before 515. 500 and 551 are not touched by it, nor is the import.
- **If 583 gets stuck,** the game can still go on: change `depends=500,583` in 505 to `depends=500`. Then 576 has to wait, too: it needs 578.
- **The game comes before the map editor.** 922 to 547 are what a battle needs: a map to look at, maps in code, text, saving. 591 to 596 make the small tactics game and use the whole chain. 915 to 958 are the map editor, kinds, paths, picture layers, edges, brushes, agent map tools and Tiled import; they come after 596. Until then maps are written as text. 942–943 fill in what `kinds.yaml` says for the running game. 944 to 958 come last of the maps.
- **302 to 977, layered sounds and music, come last** (`docs/design/sound-and-tables.md`, `docs/design/music.md`). A game with realistic guns wants 302 to 303 and 340 to 967 first; the music page and song writing come after. The game does not need them.
- **After 596** comes `later/592`, the first piece of a real game. It needs a person and their own files, so it is done by hand, with an agent in conversation, not by dangle.
- When moving a plan up from `later/`, its `depends` may name an old combined plan number; change it to the last part of the split plan from the tables above.

## With dangle

[dangle](https://github.com/bendangelo/dangle) gives each plan its own copy of the repository, has an agent do it, runs the tests, and lands it. The settings are in `.dangle/`: plans land on the branch `next`, one commit each, and nothing is pushed.

```sh
dangle lint          # are the plans in order
dangle 020           # one plan, to see how it goes
dangle               # all that are left, one after another
dangle status        # what has landed, what failed
```

dangle reads the plans as they are committed on `next`, so commit a changed plan first. A plan that fails keeps its copy in `.worktrees/`; `dangle 030` goes on from there. Landed plans move to `done/`. The agents run without asking for permission.

## By hand

Take the next one in the table that is not in `done/`. Give an agent the sentence "Carry out docs/superpowers/plans/061-....md", or do it yourself. When `bin/test` passes (dangle's gate runs it for every plan, so plans do not say it), commit, and move the plan to `done/`. No windows on the screen: `bin/hidden` goes before anything that opens one.

If the code no longer fits a plan, the code is right: change the plan, and look whether later plans need the same change.

## The folder later/

Plans for afterwards. dangle does not run plans in subfolders. Their own `depends` lines say their order. They were written before the code they build on, so check the next ones against the code, correct them, and move them up here.

| Plans | What |
|---|---|
| 592 | The first piece of a real game, by hand |
| 070 to 190 | Groups, clips, Library, settings, grids, drawing tools, layers in the window; old films become clips |
| of these, 156, 157, 166, 167, 170, 172, 174 | Lines: styles and changing width; Properties; outlines and the Ink bottle; the Width tool and graph; brush strokes; the eraser; own brushes (`docs/design/lines.md`) |
| 720, 755 to 790 | The rest of working with agents: before and after, takes, jobs from a board or a script, references, models |
| not-planned/730, 740, 750 | Agents inside Strobe, put aside (`docs/design/agents-inside.md`) |
| 220 to 392 | Text, boards, sound and tables in the window; formulas |
| of these, 387 | A CSV shown inside a document |
| of these, 292, 294, 296, 392 | From a script to boards, screens and tables, with any agent; 782 adds the buttons once 780 is there (`docs/design/script-to-boards.md`) |
| 400 to 490 | Games for browsers and programs |
| 507 to 569 | Code: choosing buttons by key, browsers, programs, types, gamepads, collisions, saving, changing code while it plays, the code page, kept pictures and tests in the window |
| 574 | More maps in code |
| 579 to 590 | The rest of old Flash games: fewer keys, levels, lists of numbers, newer `.fla` files |
| 306 | Asking AI for a layer, or for a change of a sound in words |
| 355, 364 | Songs in web games; asking an agent for a song and changing only marked places |
| 600 to 690, 820 to 990 | Pixels, and everything else |

**What was cut, and where the rest is**

| In the chain | Left for later |
|---|---|
| 505 | 507: Tab, arrow keys, screen readers, checks |
| 535, 536 | 537: gamepads, browsers, programs, `.mid` |
| 545 | 548: named values; 370: formulas |
| 547 | 548: saving in browsers and programs |
| 565 | 567: gamepads, saved values, the tool over MCP |
| 566, 564 | 568: kept pictures; 569: tests in the window |
| 570, 572 | 574: other maps, changed tiles, the camera, types |
| 576, 584 | 579: pictures, buttons' words and areas, masks, data |

**Before 070 to 190 move up,** look at what the chain has made already: `clip_path` and `rename_clip` in `project.rs` (for 090 and 100); text styles, fonts, sound settings (`Project::beside`), maps and tile sets, which use files and must count in the Library's "Used in" and follow a rename (100); clips from a `.swf` in `flash/clips.rs` (190 has only films, folders and masks left); the Play tab beside Space (`docs/design/window.md`).
