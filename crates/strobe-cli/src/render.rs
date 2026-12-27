//! Draws scenes without a window: single frames, or whole videos through ffmpeg.
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use strobe_core::{Project, project::library};
use strobe_gpu::{Board, wgpu};
use strobe_player::{Library, Painter, Scene, format::color};

struct Camera { device: wgpu::Device, queue: wgpu::Queue, board: Board, painter: Painter, target: wgpu::Texture, out: wgpu::Buffer, size: (u32, u32) }

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

impl Camera {
    fn new(size: (u32, u32)) -> Result<Self, String> {
        let adapter = pollster::block_on(wgpu::Instance::default().request_adapter(&wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, ..Default::default() })).map_err(|e| format!("No graphics card to draw with: {e}"))?;
        let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).map_err(|e| e.to_string())?;
        let target = device.create_texture(&wgpu::TextureDescriptor { label: None, size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: FORMAT, usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC, view_formats: &[] });
        let out = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: (size.0 * 4).next_multiple_of(256) as u64 * size.1 as u64, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
        Ok(Camera { board: Board::new(&device, FORMAT), device, queue, painter: Painter::new(), target, out, size })
    }

    /// A frame's pixels, four bytes each.
    fn shoot(&mut self, scene: &Scene, art: &Library, frame: u32) -> Result<Vec<u8>, String> {
        let w = self.size.0;
        self.painter.begin([0.0, 0.0], w as f32 / scene.size[0]);
        self.painter.scene(scene, frame, art);
        let back = color(&scene.background).unwrap_or([1.0; 4]);
        let mut encoder = self.device.create_command_encoder(&Default::default());
        self.board.draw(&self.device, &self.queue, &mut encoder, &self.target.create_view(&Default::default()), self.size, [back[0], back[1], back[2]], &mut self.painter);
        let row = (w * 4).next_multiple_of(256);
        encoder.copy_texture_to_buffer(self.target.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &self.out, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None } }, self.target.size());
        self.queue.submit([encoder.finish()]);
        self.out.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        self.device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
        let pixels = {
            let data = self.out.slice(..).get_mapped_range().map_err(|e| e.to_string())?;
            data.chunks(row as usize).flat_map(|r| &r[..w as usize * 4]).copied().collect()
        };
        self.out.unmap();
        Ok(pixels)
    }
}

/// Opens a scene file and the art it uses, from the project around it.
fn load(path: &str) -> Result<(PathBuf, Scene, Library), String> {
    let full = Path::new(path).canonicalize().map_err(|e| format!("{path}: {e}"))?;
    let root = full.ancestors().find(|p| p.join("strobe.json").exists()).ok_or("The scene is not in a Strobe project.")?.to_owned();
    let project = Project::open(&root.to_string_lossy())?;
    let scene = Scene::parse(&std::fs::read_to_string(&full).map_err(|e| e.to_string())?)?;
    let (art, problems) = library(&project, &scene);
    for p in problems { eprintln!("{p}"); }
    Ok((root, scene, art))
}

/// The captions between two frames as an SRT file, timed from the first.
fn subtitles(scene: &Scene, first: u32, last: u32) -> String {
    let clock = |f: u32| { let ms = ((f - first) as f64 / scene.fps as f64 * 1000.0).round() as u64; format!("{:02}:{:02}:{:02},{:03}", ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000) };
    let ends = scene.captions.iter().skip(1).map(|c| c.at).chain([last + 1]);
    scene.captions.iter().zip(ends).map(|(c, end)| (c.at.max(first), end.min(last + 1), &c.text)).filter(|(a, b, t)| a < b && !t.is_empty())
        .enumerate().map(|(i, (a, b, t))| format!("{}\n{} --> {}\n{t}\n\n", i + 1, clock(a), clock(b))).collect()
}

/// Draws frames first to last (from 1) into a video or picture. The name's ending decides which.
pub fn render(path: &str, out: &str, first: u32, last: u32, width: Option<u32>) -> Result<(), String> {
    let (root, scene, art) = load(path)?;
    let (first, last) = (first.max(1), last.min(scene.length));
    if first > last { return Err(format!("The scene has {} frames.", scene.length)) }
    let w = width.unwrap_or(scene.size[0] as u32).next_multiple_of(2);
    let size = (w, ((w as f32 * scene.size[1] / scene.size[0]).round() as u32).next_multiple_of(2));
    let mut camera = Camera::new(size)?;
    let video = !out.ends_with(".png");
    let mut c = Command::new("ffmpeg");
    c.args(["-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgba", "-s", &format!("{}x{}", size.0, size.1), "-r", &scene.fps.to_string(), "-i", "-"]);
    if video {
        let from = (first - 1) as f32 / scene.fps;
        // Each sound starts at its frame, seen from the first frame drawn.
        let sounds: Vec<_> = scene.audio.iter().map(|s| { let at = (s.at.max(1) - 1) as f32 / scene.fps - from; (root.join(&s.src), at.max(0.0), s.skip + (-at).max(0.0)) }).collect();
        for (src, _, skip) in &sounds { c.args(["-ss", &skip.to_string(), "-i"]).arg(src); }
        // Captions go beside the video, for sites that take a file, and into it, for players that can turn them on.
        let words = subtitles(&scene, first, last);
        if !words.is_empty() {
            let beside = Path::new(out).with_extension("srt");
            std::fs::write(&beside, words).map_err(|e| e.to_string())?;
            c.arg("-i").arg(beside).args(["-map", &format!("{}:s", sounds.len() + 1), "-c:s", "mov_text"]);
            if sounds.is_empty() { c.args(["-map", "0:v"]); }
        }
        if !sounds.is_empty() {
            let delays: String = sounds.iter().enumerate().map(|(i, (_, at, _))| format!("[{}:a]adelay={}:all=1[a{i}];", i + 1, (at * 1000.0) as u32)).collect();
            let names: String = (0..sounds.len()).map(|i| format!("[a{i}]")).collect();
            c.args(["-filter_complex", &format!("{delays}{names}amix=inputs={}:normalize=0[a]", sounds.len()), "-map", "0:v", "-map", "[a]", "-c:a", "aac", "-b:a", "192k"]);
        }
        c.args(["-t", &((last - first + 1) as f32 / scene.fps).to_string(), "-c:v", "libx264", "-crf", "16", "-preset", "medium", "-vf", "scale=out_color_matrix=bt709:out_range=tv", "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", "-pix_fmt", "yuv420p", "-movflags", "+faststart"]);
    } else { c.args(["-frames:v", "1"]); }
    let mut ffmpeg = c.arg(out).stdin(Stdio::piped()).spawn().map_err(|e| format!("ffmpeg could not start: {e}"))?;
    let mut pipe = ffmpeg.stdin.take().ok_or("ffmpeg takes no pictures")?;
    let started = std::time::Instant::now();
    for f in first..=if video { last } else { first } {
        // ffmpeg says itself what went wrong when it stops early.
        if pipe.write_all(&camera.shoot(&scene, &art, f)?).is_err() { break }
    }
    drop(pipe);
    if !ffmpeg.wait().map_err(|e| e.to_string())?.success() { return Err("ffmpeg failed.".into()) }
    if video { println!("{} frames in {:.1}s", last - first + 1, started.elapsed().as_secs_f32()); }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use strobe_player::format::Caption;

    #[test]
    fn captions_are_cut_to_the_part_that_is_drawn() {
        let mut s = Scene::new("Test");
        s.captions = [(1, "One"), (25, ""), (37, "Two")].map(|(at, t)| Caption { at, text: t.into() }).to_vec();
        assert_eq!(subtitles(&s, 13, 48), "1\n00:00:00,000 --> 00:00:00,500\nOne\n\n2\n00:00:01,000 --> 00:00:01,500\nTwo\n\n");
    }
}
