//! strobe render: a frame or a video from the command line.
use std::path::Path;
use std::time::Instant;
use strobe_core::{Project, project::library};
use strobe_export::{Job, export};
use strobe_player::Scene;

/// Draws frames first to last (from 1) into a video or picture. The name's ending decides which.
pub fn render(path: &str, out: &str, from: u32, to: Option<u32>, width: Option<u32>) -> Result<(), String> {
    let project = Project::around(Path::new(path))?;
    let scene = Scene::parse(&std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?)?;
    let (art, problems) = library(&project, &scene);
    for p in problems { eprintln!("{p}"); }
    let started = Instant::now();
    let frames = export(&Job { project, scene, art: Some(art), out: out.into(), from, to, width, gentle: false })?;
    if !out.ends_with(".png") { println!("{frames} frames in {:.1}s", started.elapsed().as_secs_f32()); }
    Ok(())
}
