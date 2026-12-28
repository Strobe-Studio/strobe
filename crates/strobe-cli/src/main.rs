//! strobe: the command line.
mod flash;
mod play;
mod render;
mod settings;
mod test;
mod to_yaml;

use std::path::Path;
use strobe_core::Project;

const HELP: &str = "strobe new <folder>                                    make a project, with guides for agents
strobe check [folder]                                  find broken scenes, missing files, dead links and misplaced files
strobe play [folder] --script <file> [--json]            play a game by a script, without a screen (- reads it from the pipe)
strobe play [folder] --all [--json]                      play every script in tests/
strobe play [folder] --scene <name> [--steps N] [--hold right,a] [--picture out.png]   play a scene without a script
    --seconds <N> goes with each: how long one may take, 60 when left out
    --seed <N> goes with each: where chance begins, or else what the script says, or 1
strobe test [folder] [words]                             check the project, run its rule tests (*.test.ts) and play its scripts; words choose by a part of the path or name
    --only check|rules|play, --json, and --seconds <N>: how long all of it may take, 300 when left out
strobe settings                                         your settings and the project's: what is not the default
strobe settings list [word] | get <name> | set <name> <value> | unset <name> | check | example <file> | files
    --here goes with set and unset, for this project; --json goes with each
strobe to-yaml [folder] [--try]                         make the scenes and clips of an older project YAML files; --try only says what would change
strobe import-swf <file.swf> <new folder> [--from N] [--to N]   make a project from a Flash animation
strobe import-swf <game.swf> <new folder> --game [--components]   every symbol as a clip, to remake a game from
strobe import-fla <old.fla> <new folder> [--swf game.swf] [--components]   the scripts and keys of a .fla from before Flash CS5, and the clips of its .swf
strobe import-swf --again <project>                     follow what you wrote into references/flash/names.csv and choices.csv
    --as <folder> goes with --game, import-fla and --again: old scripts in .as files that say which clips are a choice
strobe render <scene.yaml> <out.mp4> [--from N] [--to N] [--width N]
strobe render <scene.yaml> <out.png> --from N          one frame";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "play") { std::process::exit(play::run(&args[1..])) }
    if args.first().is_some_and(|a| a == "test") { std::process::exit(test::run(&args[1..])) }
    if args.first().is_some_and(|a| a == "settings") { std::process::exit(settings::run(&args[1..])) }
    if args.first().is_some_and(|a| a == "to-yaml") { if let Err(e) = to_yaml::run(&args[1..]) { eprintln!("{e}"); std::process::exit(1) } return }
    if let Err(e) = run(args) { eprintln!("{e}"); std::process::exit(1) }
}

fn run(args: Vec<String>) -> Result<(), String> {
    let (mut plain, mut from, mut to, mut width, mut game, mut components, mut swf, mut again, mut scripts) = (vec![], None, None, None, false, false, None, None, vec![]);
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        let slot = match a.as_str() { "--game" => { game = true; continue } "--components" => { components = true; continue } "--swf" => { swf = Some(it.next().ok_or("--swf needs a file.")?); continue } "--again" => { again = Some(it.next().ok_or("--again needs the folder of a project.")?); continue } "--as" => { scripts.push(it.next().ok_or("--as needs a folder with .as files.")?); continue } "--from" => &mut from, "--to" => &mut to, "--width" => &mut width, _ => { plain.push(a); continue } };
        *slot = Some(it.next().and_then(|n| n.parse::<u32>().ok()).ok_or(format!("{a} needs a number."))?);
    }
    match plain.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        // The files were read the first time. What is in the project now is what counts.
        ["import-fla" | "import-swf"] | ["import-fla" | "import-swf", _] if let Some(project) = &again => flash::again(project, &scripts),
        _ if again.is_some() => Err("--again needs only the project: strobe import-swf --again <project>".into()),
        ["import-fla", ..] if game || from.is_some() || to.is_some() || width.is_some() => Err("import-fla brings in the whole game. Leave out --game, --from, --to and --width.".into()),
        ["import-fla", ..] if components && swf.is_none() => Err("--components goes with --swf.".into()),
        ["import-fla", file, folder] => flash::import_fla(file, folder, swf.as_deref(), components, &scripts),
        _ if swf.is_some() => Err("--swf goes with import-fla.".into()),
        _ if components && !game => Err("--components goes with --game.".into()),
        ["import-swf", _, _] if game && (from.is_some() || to.is_some()) => Err("--game brings in the whole file. Leave out --from and --to.".into()),
        ["import-swf", file, folder] if game => flash::game(file, folder, components, None, &scripts),
        _ if !scripts.is_empty() => Err("--as goes with --game, import-fla and --again.".into()),
        ["import-swf", file, folder] => flash::import(file, folder, from, to),
        ["render", scene, out] => render::render(scene, out, from.unwrap_or(1), to, width),
        ["new", folder] => {
            std::fs::create_dir_all(folder).map_err(|e| format!("{folder} could not be made: {e}"))?;
            let p = told(Project::create(folder)?);
            println!("{} is ready. Start with docs/game-design.md; agents start with AGENTS.md.", p.root().display());
            Ok(())
        }
        ["check"] => check("."),
        ["check", folder] => check(folder),
        _ => Err(HELP.into()),
    }
}

/// Says what opening a project changed in it. Not among the answers, which programs read.
fn told(p: Project) -> Project { if let Some(news) = p.news() { eprintln!("{news}"); } p }

/// Opens the project that a file or folder is in, for every command.
fn around(path: &Path) -> Result<Project, String> { Project::around(path).map(told) }

/// Prints a line for each thing that is wrong. The exit code is 1 when there are any.
fn check(folder: &str) -> Result<(), String> {
    let found = strobe_core::check(&around(Path::new(folder))?);
    for f in &found { println!("{f}"); }
    if !found.is_empty() { std::process::exit(1) }
    Ok(())
}
