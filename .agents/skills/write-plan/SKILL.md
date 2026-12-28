---
name: write-plan
description: Use when writing an implementation plan for Strobe that another agent will carry out, with dangle or by hand.
---

# Writing a plan

Plans live in `docs/superpowers/plans/NNN-short-name.md` and can be run by dangle (https://github.com/bendangelo/dangle), which gives each its own worktree and lands only what passes the gate. The number is the order. Leave gaps of 10.

- **One goal,** 3 to 8 files, 100 to 300 lines. Two goals make two plans.
- Under the title: `<!-- dangle: depends=020,030 -->` when it needs others first.
- **The reader starts cold.** Name the files, functions, commands and tests. Say which part of `docs/design/` it carries out. Show the YAML for any change to the format.
- **A feature brings its own settings and commands:** one entry in `SETTINGS` and one in `TOOLS`, `EXAMPLES` or `COMMANDS` (`docs/design/settings.md`, "Adding a setting or a command"). Name them in the plan. A setting is never listed before it does something. A command follows `docs/design/command-line.md`: its help with examples that run, mistakes with a next step, `--try` when it changes much.
- Say what is left out, so the agent does not wander into the next plan.
- Two plans that run at the same time should not edit the same file. `src/studio.ts`, `editor.rs` and `format.rs` are the usual clashes: chain those plans with `depends`.
- **No `Done when:` line for `bin/test`.** dangle's gate runs all of `bin/test` before anything lands, and would run it a second time for that line. Write ``Done when: `<command>` `` only for a check that `bin/test` does not make, such as a build for the web.
- Never tell the agent to merge, push, switch branches or move the plan.
- Decisions that belong to the user go to the user before the plan is written, not into it as a question.
