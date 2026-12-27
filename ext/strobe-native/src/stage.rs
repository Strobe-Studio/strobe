//! The stage: draws the open scene, and keeps time while it plays.
use crate::open;
use nsh_core::JsonValue;
use nsh_gpu::{GpuFrame, GpuRenderer};
use serde_json::json;
use std::time::Instant;
use strobe_gpu::Board;
use strobe_player::Painter;

pub struct Stage { painter: Painter, board: Option<Board>, ratio: f32, playing: bool, start: Option<(Instant, u32)>, told: u32 }

impl Stage {
    pub fn new() -> Self { Stage { painter: Painter::new(), board: None, ratio: 1.0, playing: false, start: None, told: 0 } }
}

impl GpuRenderer for Stage {
    fn set_prop(&mut self, name: &str, value: Option<&JsonValue>) {
        match name {
            "ratio" => self.ratio = value.and_then(JsonValue::as_f64).unwrap_or(1.0) as f32,
            "playing" => { self.playing = value.and_then(JsonValue::as_bool).unwrap_or(false); self.start = None; self.told = 0; }
            // "revision" only asks for a new picture.
            _ => {}
        }
    }

    fn animating(&self) -> bool { self.playing }

    fn render(&mut self, frame: &mut GpuFrame<'_>) {
        let size = (frame.width().max(1), frame.height().max(1));
        let mut showing = None;
        if let Some(e) = &open().editor {
            if self.playing {
                let (since, from) = *self.start.get_or_insert_with(|| (Instant::now(), e.frame()));
                // Counted from the clock, so a slow picture skips frames instead of slowing time down.
                let passed = (since.elapsed().as_secs_f64() * e.scene.fps as f64) as u64;
                showing = Some(((from as u64 - 1 + passed) % e.scene.length as u64) as u32 + 1);
            }
            e.paint(&mut self.painter, size.0 as f32, size.1 as f32, self.ratio, showing);
        } else { self.painter.begin([0.0, 0.0], 1.0); }

        let (device, queue, target, format) = (frame.device().clone(), frame.queue().clone(), frame.target().clone(), frame.format());
        if self.board.as_ref().is_none_or(|b| b.format != format) { self.board = Some(Board::new(&device, format)); }
        if let Some(b) = &mut self.board { b.draw(&device, &queue, frame.encoder(), &target, size, [23.0, 24.0, 28.0].map(|c| c / 255.0), &mut self.painter); }
        if let Some(f) = showing && f != self.told { self.told = f; frame.emit("frame", json!({ "frame": f })); }
    }
}
