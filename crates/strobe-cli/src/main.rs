//! strobe: the command line.
mod flash;
mod render;

use std::path::Path;
use strobe_core::Project;

const HELP: &str = "strobe new <folder>                                    make a project, with guides for agents
strobe check [folder]                                  find broken scenes, missing files, dead links and misplaced files
strobe import-swf <file.swf> <new folder> [--from N] [--to N]   make a project from a Flash animation
strobe import-swf <game.swf> <new folder> --game [--components]   every symbol as a clip, to remake a game from
strobe import-fla <old.fla> <new folder> [--swf game.swf] [--components]   the scripts and keys of a .fla from before Flash CS5, and the clips of its .swf
strobe render <scene.json> <out.mp4> [--from N] [--to N] [--width N]
strobe render <scene.json> <out.png> --from N          one frame";

fn main() {
    if let Err(e) = run(std::env::args().skip(1).collect()) { eprintln!("{e}"); std::process::exit(1) }
}

fn run(args: Vec<String>) -> Result<(), String> {
    let (mut plain, mut from, mut to, mut width, mut game, mut components, mut swf) = (vec![], None, None, None, false, false, None);
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        let slot = match a.as_str() { "--game" => { game = true; continue } "--components" => { components = true; continue } "--swf" => { swf = Some(it.next().ok_or("--swf needs a file.")?); continue } "--from" => &mut from, "--to" => &mut to, "--width" => &mut width, _ => { plain.push(a); continue } };
        *slot = Some(it.next().and_then(|n| n.parse::<u32>().ok()).ok_or(format!("{a} needs a number."))?);
    }
    match plain.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["import-fla", ..] if game || from.is_some() || to.is_some() || width.is_some() => Err("import-fla brings in the whole game. Leave out --game, --from, --to and --width.".into()),
        ["import-fla", ..] if components && swf.is_none() => Err("--components goes with --swf.".into()),
        ["import-fla", file, folder] => flash::import_fla(file, folder, swf.as_deref(), components),
        _ if swf.is_some() => Err("--swf goes with import-fla.".into()),
        _ if components && !game => Err("--components goes with --game.".into()),
        ["import-swf", _, _] if game && (from.is_some() || to.is_some()) => Err("--game brings in the whole file. Leave out --from and --to.".into()),
        ["import-swf", file, folder] if game => flash::game(file, folder, components, None),
        ["import-swf", file, folder] => flash::import(file, folder, from, to),
        ["render", scene, out] => render::render(scene, out, from.unwrap_or(1), to, width),
        ["new", folder] => {
            std::fs::create_dir_all(folder).map_err(|e| format!("{folder} could not be made: {e}"))?;
            let p = Project::create(folder)?;
            println!("{} is ready. Start with docs/game-design.md; agents start with AGENTS.md.", p.root().display());
            Ok(())
        }
        ["check"] => check("."),
        ["check", folder] => check(folder),
        _ => Err(HELP.into()),
    }
}

/// Prints a line for each thing that is wrong. The exit code is 1 when there are any.
fn check(folder: &str) -> Result<(), String> {
    let found = strobe_core::check(&Project::around(Path::new(folder))?);
    for f in &found { println!("{f}"); }
    if !found.is_empty() { std::process::exit(1) }
    Ok(())
}
