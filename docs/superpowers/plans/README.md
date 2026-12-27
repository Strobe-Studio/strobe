# Plans

Each file here is one job for one agent: it starts with nothing but the repository and the plan. These are step 4 of the build order in `docs/plan.md`: the library, movie clips and vector tools. The first ones settle the scene format, so read those before writing plans that use it.

| Plans | What |
|---|---|
| 020 to 060 | The player: clipping and blending, groups, pictures, clips, settings and pins |
| 070 to 080 | Groups, selecting, copy and paste, in the editor and the window |
| 090 to 120 | Making clips, the Library tab, opening a clip, editing settings |
| 130 to 136 | Zoom, grids and guides, snapping, isometric planes |
| 140 to 175 | Drawing: points, pen, gradients, combining, knife, brush, bucket |
| 180 to 185 | Layer folders and masks, the timeline, the mark Reference, Rough or Final |
| 190 | Old Flash files become real clips |

They run one after another. Nearly all of them change `editor.rs`, `format.rs` or `studio.ts`, so two at once would only make conflicts. The line `<!-- dangle: depends=... -->` in each plan says which one must land first.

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

Take the lowest number that is not in `done/`. Give an agent the sentence "Carry out docs/superpowers/plans/020-....md", or do it yourself. When `scripts/test.sh` passes, commit, and move the plan to `done/`. No windows on the screen: `scripts/hidden.sh` goes before anything that opens one.

If the code no longer fits a plan, the code is right: change the plan, and look whether later plans need the same change.

## The folder later/

Plans for the steps after this one. dangle does not run plans in subfolders. They were written before the code they build on, so when a step has landed, check the next step's plans against the code, correct them, and move them up here.
