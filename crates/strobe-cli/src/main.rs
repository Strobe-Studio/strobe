//! strobe: the command line.
mod flash;
mod render;

const HELP: &str = "strobe import-swf <file.swf> <new folder> [--from N] [--to N]   make a project from a Flash animation
strobe render <scene.json> <out.mp4> [--from N] [--to N] [--width N]
strobe render <scene.json> <out.png> --from N          one frame";

fn main() {
    if let Err(e) = run(std::env::args().skip(1).collect()) { eprintln!("{e}"); std::process::exit(1) }
}

fn run(args: Vec<String>) -> Result<(), String> {
    let (mut plain, mut from, mut to, mut width) = (vec![], None, None, None);
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        let slot = match a.as_str() { "--from" => &mut from, "--to" => &mut to, "--width" => &mut width, _ => { plain.push(a); continue } };
        *slot = Some(it.next().and_then(|n| n.parse::<u32>().ok()).ok_or(format!("{a} needs a number."))?);
    }
    match plain.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["import-swf", file, folder] => flash::import(file, folder, from, to),
        ["render", scene, out] => render::render(scene, out, from.unwrap_or(1), to.unwrap_or(u32::MAX), width),
        _ => Err(HELP.into()),
    }
}
