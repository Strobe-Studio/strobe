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
| 576 | Sounds, texts and frame actions from a `.swf` | The old sounds and changing texts are there too | 578, 210, 505, 536 |
| 591 | A small tactics game of our own | **A whole battle to play,** our own drawings | 570 to 576 |
| 915 | Changing maps, without a window | Tests only | 910 |
| 930 | The map editor | **Paint a map:** layers, fill, stamps, hills, undo | 922, 915, 074 |
| 940 | Objects on a map | Put down a start, a door, a trap; link a lever to a gate | 930 |
| 942 | Kinds of objects | Say once what a guard is, then fill in fields | 940 |
| 944 | Paths on maps | Draw a guard's round, and the guard walks it | 942, 522 |
| 946 | Picture layers, groups of layers | A sky behind the map; a roof that goes away | 930 |
| 935 | Edges that fit themselves | Paint water, and the shore appears | 930 |
| 948 | Brushes with chance, terrain | A forest in one stroke; sand meets snow | 935 |
| 950 | Maps by agents | Select an area, copy, paste into your own agent | 942 |
| 955 | From and to Tiled | Bring a `.tmx` along | 942 to 948 |
| 302 | Sounds made of layers | A shot from crack, body, thump and bolt, with the echo of a street | 300 |
| 340 | MIDI files play, with simple waves | Put a `.mid` into a scene and hear it | 300; order |
| 350 | Recorded instruments | The same with a piano; `strobe music list` | 340 |
| 341 | Songs written as text | Write `music/theme.song.yaml` and hear it; mistakes are named by bar | 340, 062 |
| 342 | `strobe music` | An agent looks at a song, changes one bar, locks the rest; MIDI in and out | 341, 350, 068 |
| 303 | `strobe sound`, and a sound style | An agent makes a sound "heavier"; new projects have `docs/sound-style.md` | 302, 068 |
| 343 | Music follows the game | `music.go("fight")` on the next bar | 341, 536 |
| 360 | The song page | See and hear a song and its parts | 350, 342, 069 |
| 305 | The page for layered sounds | **Put a sound together by hand** and hear it | 303, 360 |
| 362 | Make songs on the page | **Make a loop by hand,** and an agent goes on from it | 360 |

"order" means that the line in the plan also holds a plan back only to keep this order. They run one after another, because many change the same files.

- **If 061 says no:** stop, and decide before 515. 500 and 551 are not touched by it, nor is the import.
- **If 583 gets stuck,** the game can still go on: change `depends=500,583` in 505 to `depends=500`. Then 576 has to wait, too: it needs 578.
- **The game comes before the map editor.** 922 to 547 are what a battle needs: a map to look at, maps in code, text, saving. 915 to 942, the editor, come after 591. Until then maps are written as text. 942 also fills in what `kinds.yaml` says for the running game. 944 to 955 come last of the maps.
- **302 to 362, layered sounds and music, come last** (`docs/design/sound-and-tables.md`, `docs/design/music.md`). A game with realistic guns wants 302 and 303 first, so they come before the music. The game does not need them.
- **After 591** comes `later/592`, the first piece of a real game. It needs a person and their own files, so it is done by hand, with an agent in conversation, not by dangle.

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
