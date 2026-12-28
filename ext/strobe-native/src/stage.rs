//! The stage: draws the open scene, and keeps time while it plays.
//!
//! Props: playing, ratio, revision, and loop (true when left out).
//! Events: frame { frame, round } for each new frame, where round goes up each time the scene starts over,
//! which is when its sound has to start again. ended { frame } once, when loop is false and the last frame
//! has had its time; the stage stays on that frame until playing is false.
use crate::open;
use nsh_core::JsonValue;
use nsh_gpu::{GpuFrame, GpuRenderer};
use serde_json::json;
use std::sync::Mutex;
use std::time::Instant;
use strobe_gpu::Board;
use strobe_player::{Now, Painter, clock::Clock};

/// The window's own dark. It shows through when the color around a scene is not solid.
const DARK: [f32; 3] = [23.0 / 255.0, 24.0 / 255.0, 28.0 / 255.0];
/// The color around a scene: stage.around.
static AROUND: Mutex<[f32; 3]> = Mutex::new(DARK);
pub fn around() -> [f32; 3] { *AROUND.lock().unwrap_or_else(|e| e.into_inner()) }
pub fn surround(c: [f32; 4]) { *AROUND.lock().unwrap_or_else(|e| e.into_inner()) = [0, 1, 2].map(|i| c[i] * c[3] + DARK[i] * (1.0 - c[3])); }

/// Puts a painter's picture on a view. The stage and the game both draw through this.
#[derive(Default)]
pub struct Sheet(Option<Board>);

impl Sheet {
    /// "back" is the colour behind everything. Afterwards the painter's points are not in pixels any more.
    pub fn draw(&mut self, frame: &mut GpuFrame<'_>, back: [f32; 3], painter: &mut Painter) {
        let size = (frame.width().max(1), frame.height().max(1));
        let (device, queue, target, format) = (frame.device().clone(), frame.queue().clone(), frame.target().clone(), frame.format());
        if self.0.as_ref().is_none_or(|b| b.format != format) { self.0 = Some(Board::new(&device, format)); }
        if let Some(b) = &mut self.0 { b.draw(&device, &queue, frame.encoder(), &target, size, back, painter); }
    }
}

pub struct Stage { painter: Painter, sheet: Sheet, ratio: f32, playing: bool, looped: bool, start: Option<(Instant, Clock)>, told: (u32, u32), ended: bool }

impl Stage {
    pub fn new() -> Self { Stage { painter: Painter::new(), sheet: Sheet::default(), ratio: 1.0, playing: false, looped: true, start: None, told: (0, 0), ended: false } }
}

impl GpuRenderer for Stage {
    fn set_prop(&mut self, name: &str, value: Option<&JsonValue>) {
        match name {
            "ratio" => self.ratio = value.and_then(JsonValue::as_f64).unwrap_or(1.0) as f32,
            "playing" => { self.playing = value.and_then(JsonValue::as_bool).unwrap_or(false); self.start = None; self.told = (0, 0); self.ended = false; }
            "loop" => { self.looped = value.and_then(JsonValue::as_bool).unwrap_or(true); self.ended = false; }
            // "revision" only asks for a new picture.
            _ => {}
        }
    }

    fn animating(&self) -> bool { self.playing }

    fn render(&mut self, frame: &mut GpuFrame<'_>) {
        let size = (frame.width().max(1), frame.height().max(1));
        let (mut showing, mut playing) = (None, None);
        if let Some(e) = open().as_ref().and_then(|s| s.current()) {
            if self.playing {
                let (since, clock) = self.start.get_or_insert_with(|| (Instant::now(), Clock::new(e.frame(), 0.0)));
                let (now, ended) = clock.at(since.elapsed().as_secs_f64(), e.scene.fps, e.scene.length, self.looped);
                showing = Some((now, clock.round, ended));
                // Clips that are there all along do not start again with the scene.
                playing = Some(Now { frame: now, passed: clock.round.wrapping_mul(e.scene.length).wrapping_add(now - 1), fps: e.scene.fps });
            }
            e.paint(&mut self.painter, size.0 as f32, size.1 as f32, self.ratio, around(), playing);
        } else { self.painter.begin([0.0, 0.0], 1.0); }

        self.sheet.draw(frame, around(), &mut self.painter);
        let Some((now, round, ended)) = showing else { return };
        if (now, round) != self.told { self.told = (now, round); frame.emit("frame", json!({ "frame": now, "round": round })); }
        if ended && !self.ended { self.ended = true; frame.emit("ended", json!({ "frame": now })); }
    }
}
