# Strobe

### Flash for the AI era

An AI-native creative environment where anyone can create animations, cartoons, interactive websites, games, and experiences through a combination of natural language and traditional visual editing.

Write what should happen, draw the start and the end, and let the app or an AI agent make the middle. It keeps what made Flash 8 good: vector shapes, a timeline, tweens. It is a free, open-source desktop app, and everything is 2D.

![Strobe: playing the example, then drawing a ball, changing it on a later frame and letting the app make the middle](docs/media/app.webp)

**This is an early version, and not ready for real work yet.** Today you can:

- open a project, which is a plain folder, and edit its Markdown documents;
- draw rectangles, ellipses, lines and pencil shapes on layers;
- draw a start frame and an end frame, and choose how one turns into the other;
- play the scene, with its sound files and captions. Everything saves itself;
- turn an old Flash film (`.swf`) into a project, or a Flash game into a library of clips, and a scene into an MP4 video, from the command line.

Notes for AI agents, interactive websites, adding sound inside the app, levels, and web and native exports are planned and not built yet: see [the plan](docs/plan.md). Games with code can be tried in the window, but not given to others yet.

## An old Flash film, opened in Strobe

![The same seven seconds twice: the original Flash film on the left, Strobe on the right](docs/media/showdown.webp)

The Ultimate Showdown of Ultimate Destiny, imported from its `.swf`. Every drawing is still a vector shape you can edit, and Strobe fills in the frames between the originals: 24 a second instead of 12.

The film is by Altf4 (animation) and Lemon Demon (music). It is shown here as a demonstration, belongs to its makers, and is not covered by this project's licences.

## An example game

[![Slimebreak: the slime hops over crumbling stone, rides chains, sinks through a flooded crypt, pushes a crate and crosses a vault of acid](https://raw.githubusercontent.com/Strobe-Studio/slimebreak/main/docs/media/slimebreak.webp)](https://github.com/Strobe-Studio/slimebreak)

[Slimebreak](https://github.com/Strobe-Studio/slimebreak) is a whole small platformer made with Strobe: six levels, music and sounds, a title and an end. Its levels are text files, its rules are short TypeScript, and its tests play every level to the end. To play it, set Strobe up as below, then:

```sh
git clone https://github.com/Strobe-Studio/slimebreak ../slimebreak
bin/dev ../slimebreak      # open scenes/title.scene.yaml, then press Ctrl+Enter
```

The repository also holds `examples/small-tactics`, a small turn-based tactics example: one isometric battle map, soldier clips and a table of guns.

## Run it

Strobe needs [Rust](https://rustup.rs) and [nsh](https://nsh.dev) 0.11. It has only been tried on Linux so far. The first build takes about 15 minutes; later ones take seconds.

```sh
bin/setup              # says what is missing, and does the first build
bin/dev                # starts Strobe with hot reload, on a copy of the example
bin/dev my-project     # on a project of your own
```

| Command | Does |
|---|---|
| `bin/test` | All tests. `bin/test engine` is the quick part, `bin/test Play` one window test |
| `bin/check` | Only sees that everything compiles |
| `bin/strobe` | The command line below, from the code as it is now |
| `bin/shot` | A picture of the window, without a window on the screen |
| `bin/clean` | Shows how much room the builds take, and clears what you name |
| `bin/ship 0.2.0` | Tests, builds and, after you say yes, publishes a version |

Each file in `bin/` says at its top what else it can do.

## Command line

```sh
cargo build --release -p strobe-cli
target/release/strobe import-swf film.swf my-film          # a new project folder
target/release/strobe import-swf game.swf my-game --game   # every symbol as a clip
target/release/strobe import-fla old.fla my-game --swf game.swf   # the same, with the scripts and keys of an older .fla
target/release/strobe import-swf --again my-game                  # follow the names and choices you wrote into its lists
target/release/strobe look my-film/scenes/main.scene.yaml --frame 13                # what is on a frame, in words
target/release/strobe picture my-film/scenes/main.scene.yaml --frames 11-16         # these frames in one picture
target/release/strobe render my-film/scenes/main.scene.yaml film.mp4 --width 1920
target/release/strobe to-yaml my-old-film                         # scenes, clips and play scripts of an older project as YAML files
target/release/strobe test my-game                                    # check it, run its rule tests and play its scripts
target/release/strobe play my-game --script tests/level-1.play.yaml   # play a game by a script, without a screen
target/release/strobe play my-game --all                              # every script in tests/
```

`strobe help` lists all commands and `strobe help change` tells all about one. The commands are one list for people and agents, in `crates/strobe-cli/src/tools.rs`: `strobe commands tween` finds one, `--json` gives its answer as data, and `strobe do look '{"path": …}'` takes its input as JSON. The exit code is 0 when it was done, 1 when it did not work or something was found, and 2 when it was written wrong.

### Your own agent

`strobe mcp` offers the same commands over [MCP](https://modelcontextprotocol.io), so Claude Code, Codex, opencode, Hermes and others can use them and see pictures of frames. `strobe mcp --setup` prints the lines that connect each of them, and `strobe mcp --setup hermes` those for one. It writes into nobody's files. New projects have `.mcp.json` and `opencode.json`, so Claude Code and opencode find Strobe there by themselves; both need `strobe` on the `PATH`. An agent gets seven tools: `strobe_commands` finds everything else and `strobe_do` runs it. The server works in the project around the folder it is started in, in the one that `--project` names, in the one that a call names, or else in the one that the window has open.

`strobe window` shows and steers the window while Strobe is open: which files and frame are in front, `strobe window open`, `frame`, `select`, `play`, `run` for any entry of the menus, and `picture --of window` for a picture of all of it (on Linux so far). **Copy for AI** (Ctrl+Shift+C) copies what is selected in one line to paste into any agent, and **Open my agent** under File starts yours in your own terminal: say which in Preferences, Agents. Only programs on the same computer that can read your home folder get in, and `outside.window` in Preferences, General, turns it off. The lines that connect an agent are there too, under Connect an agent.

`strobe skill install` tells the agents on this computer about Strobe, with one short skill in each one's own folder. From then on "make me a short cartoon" works in Claude Code, Codex, opencode, pi and Hermes, in any folder. `--agent codex` names one, `strobe skill` prints the skill, `strobe skill list` says which ones have it, and `strobe skill remove` takes it away. Run it again after an update of Strobe. It never writes over a skill that you changed, unless you add `--force`. The same is in Preferences, under Connect an agent.

`strobe prime` prints the same skill and how the project stands now: its files, the open notes, what the window shows and what waits for you. Some agents can run a command at the start of each talk. `strobe prime --setup` prints the lines for Claude Code and Codex; you paste them, for Strobe writes into nobody's settings.

| | The agent knows | Good when |
|---|---|---|
| `strobe skill install` | how to use Strobe, once a task calls for it | always |
| `strobe prime` at the start | that, and how this project stands now | you work on one project for weeks |

### When something does not work

`strobe doctor` says what is there and what is not: the graphics card, sound, your settings, the project and your agents. A line with `!!` has one below it that says what to do. It changes nothing and sends nothing. You can give the answer to others, for no key and nothing out of your project is in it. In the window, Preferences, General has **Copy** for it. The exit code is 0 unless you add `--fail`.

`source <(strobe completions bash)` in your `~/.bashrc` completes commands, options and scenes with Tab. `strobe help completions` has the line for zsh, fish and PowerShell.

### Tests and games

`strobe test` answers in one line when all is well, and else says what failed, in which file and line, what was expected and what came. Rule tests are files called `name.test.ts` in `tests/` or `logic/`, written as for Node with `node:test` and `node:assert/strict`, but they need no Node. `strobe test my-game shooting` runs only those with that word in their path or name, `--only rules` leaves out the rest, and `--json` gives everything as data.

`many` from `strobe/test` plays a game with hundreds of seeds on all processors and names the smallest one that failed; `--seed 17` plays only that one again.

The guides in each project tell agents about the tests. `strobe guides` says which guides an older project lacks, and `strobe guides --add` puts them in without writing over any.

A play script holds keys, presses things by name and checks what happened, as fast as the computer can. It gives the same result every time. `strobe play` says which line failed and what the value was, shows the console and errors in the code, and can take pictures. The guide in each project, `.agents/skills/game-code/SKILL.md`, has all of it.

Videos need [FFmpeg](https://ffmpeg.org). A scene with captions also gets an `.srt` file beside the video. The import keeps drawings, movement, colours and the soundtrack, and turns subtitles into captions. Scripts and buttons do nothing yet.

With `--game`, an old game comes in as material for a new version, not as a copy that runs. Every symbol is a clip in `library/` under its exported name, also those that only code used, and a part that several movements share is one file: change it once and it is new everywhere. Sizes, places and frames are those of the old game. `references/flash/library.csv` lists the symbols, and `references/flash/README.md` says what was left out: sounds, changing texts, pictures, masks and scripts for now. Flash's own components stay out unless you add `--components`.

`import-fla` adds the scripts that stood on frames and buttons, from a `.fla` made with Flash 8 to CS4. They are in `references/flash/scripts/`, one file for each symbol, whole and with their comments. They are there to be read and are never run. `library.csv` names the script of a clip where the `.fla` says which clip it is. What an earlier save left in the file is in `left-over/`, and texts that only may be scripts are in `unsure.txt`. Without `--swf` you get the scripts alone.

With both files the movements come in as their maker made them: layers with their names, keys, tweens, eases and turning points. The drawings come from the `.swf`, and it also decides: each frame worked out from the keys is held against it, and a layer that differs gets keys worked out from the frames, as without a `.fla`. The column `keys` in `library.csv` says which it was: `maker`, `some` or `baked`. Clips are called after their symbols where the placing shows which symbol they are. The notes in `references/flash/README.md` say why a movement is not the maker's own. The motion of Flash CS4 cannot be read and always comes from the frames.

Clips without a sure name are called after their number. `references/flash/names.csv` lists every clip with where its name comes from, and `references/flash/pictures/names.png` shows the unnamed ones with their numbers. Write a name into the column `name`, folders with `/` too, and run `import-swf --again my-game`: the file moves and everything that shows it follows, also what you changed since. A name you gave stays.

Old games often keep dozens of things in the frames of one clip, such as what a hand holds, and let code pick one. Where the scripts show this, the clip gets one frame and a setting with named choices, and so do the movements it is in: set `gun` on the walking soldier and you see it in the hand. `references/flash/choices.csv` lists these clips and the ones that only may be such. Change `choice` to `yes` or `no`, name the `options`, or give several parts the same word under `setting` so that they change together, then run `--again`. Scripts in `.as` files beside the game help to find them: add `--as <folder>`.

## Keys

| Key | Does |
| --- | --- |
| V R O L P | Select, rectangle, ellipse, line, pencil |
| Space | Play or stop |
| Left, right | One frame back or on |
| F6, F7 | Add a drawing, add an empty drawing |
| Delete | Remove the selected shapes |
| Ctrl+Z, Ctrl+Shift+Z | Undo, redo |

## Where things are

- `crates/strobe-player`: the file format, tweening and drawing. This is what will ship inside finished games.
- `crates/strobe-gpu`, `crates/strobe-sound`: show that drawing with the graphics card, and play the sound. The sound file readers are built in.
- `crates/strobe-game`: a running game, whose clips play, stop and move on their own.
- `crates/strobe-code`: turns a game's TypeScript into JavaScript modules, without Node, and plays a game by a script.
- `crates/strobe-cli`: the command line.
- `crates/strobe-core`: projects on disk and every editing command.
- `ext/strobe-native`: connects them to the window.
- `App.tsx`, `src/`: the window itself.

## Licence

The editor is [AGPL-3.0](LICENSE). The player (`crates/strobe-player`, `crates/strobe-gpu`, `crates/strobe-sound`, `crates/strobe-table` and `crates/strobe-game`) is [Apache-2.0](crates/strobe-player/LICENSE), so games made with Strobe can use any licence. What you make is yours.
