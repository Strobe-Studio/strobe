# How the strobe command speaks

For every command, today's and later ones. Built by 067 (the manners), 068 (the same over MCP), 071 (the skill), 076 (`doctor`, `prime`, completions). Several ideas here come from a review of aven, a task manager that agents and people use through one command.

**Who reads it:** a person at a terminal, an agent that pays for every line, and a program. The same words serve the first two; `--json` serves the third.

## Help

- `strobe` and `strobe --help` fit on one screen: one line for each command, in groups (Look, Change, Make, Play and test, Agents, Set up). No options there.
- `strobe help change`, `strobe change --help` and `strobe change -h` are the same page: one sentence, how it is written, each option with a sentence and what it takes, **two or three examples that run**, and at the end what one would otherwise find out by a mistake: what goes together and what does not, what is used when something is left out, which command shows the ids it wants.
- An option names what it takes in full: "one of scene, doc", not "the kind".
- Help is an answer, not a mistake: on stdout, exit code 0. So is `strobe --version`.

## Mistakes

One sentence on what is wrong, and one on what to do. The second names a command where there is one.

```
There is no command "chek". Did you mean check? "strobe help" lists all.
strobe check does not know --foo. It takes --json and --project.
There is no shape "bal" on frame 13. There are ball and shadow. See: strobe look scenes/a.scene.yaml --frame 13
```

- Never the whole help for a small mistake.
- With `--json` and over MCP: `{"error":"unknown-shape","message":"…","hint":"…"}`. The short name does not change once it is out; the sentences may.
- **Exit codes:** 0 done; 1 it was understood and did not work, or `check` and `test` found something; 2 it was written wrong.

## Answers

- **Short first, and say what was left out:** "20 of 214. All: strobe files --all". As data, `"truncated": true` and how many there are. An agent that is not told believes it has seen everything.
- Every id that is printed can be put into the next command as it stands.
- Nothing is a success with a sentence, not silence: "No open notes."
- Color only at a terminal, never in a pipe, and not when `NO_COLOR` is set.
- **When the reader stops early (`| head`), the program ends quietly.** No panic.

## Giving text

Anything longer than a line is a trial in a shell: quotes, `$` and line ends. So each option for text `--text` has `--text-file <path>`, and `-` in its place reads what is piped in. One of them, not two.

## Before something large

`--try` goes with every command that changes many things or takes something away: it says what would happen and changes nothing. A file that was read before is written with its stamp, so that nobody's newer text is lost (067, `write`).

## How things stand

- **`strobe doctor` only looks.** It changes no file, not even the history or an old `strobe.json`, and each part has 5 seconds on a thread of its own. What it says may be given to others: a mistake in the settings that repeats a value is told by its line only, and the home folder is `~`. A new part is one function in `PARTS` of `doctor.rs`.
- **The command starts without any library of the system.** So on Linux `doctor` asks the sound server by itself, and not through `strobe-sound`, which needs ALSA's. The window uses its own speaker.
- **`strobe prime`** has at most 160 lines and 9,500 letters: agents cut what is longer. What waits for the person is one function in `WAITS` of `prime.rs`.
- **`strobe completions`** makes its scripts from the list of commands. A new command or option is in them by itself.

## Not taken over

Names of mistakes in place of sentences (`error unknown-ref input=ZZZZ`): short for a program and unkind to people; we give both. A question "Are you sure?" or `--yes`: the history (072) puts back instead.
