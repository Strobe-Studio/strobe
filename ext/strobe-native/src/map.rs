//! Maps to look at: strobe-core's Look for each one that is open, and the view that draws it.
//!
//! Props: path, ratio, and revision, which only asks for a new picture.
use crate::stage::{Sheet, around};
use nsh_core::JsonValue;
use nsh_gpu::{GpuFrame, GpuRenderer};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};
use strobe_core::{Project, look::Look};
use strobe_player::Painter;

static MAPS: Mutex<Option<HashMap<String, Look>>> = Mutex::new(None);
fn maps() -> MutexGuard<'static, Option<HashMap<String, Look>>> { MAPS.lock().unwrap_or_else(|e| e.into_inner()) }

/// Another project: how the maps of the one before were looked at is forgotten.
pub fn enter() { *maps() = None; }
pub fn close(path: &str) { if let Some(m) = maps().as_mut() { m.remove(path); } }

/// What to show of a map, read again when its files have changed. With `only_new` nothing when they have not.
pub fn state(p: &Project, path: &str, only_new: bool) -> Option<Value> {
    let mut all = maps();
    let all = all.get_or_insert_default();
    let new = match all.get_mut(path) { Some(l) => l.refresh(), None => { all.insert(path.into(), Look::open(p, path)); true } };
    if only_new && !new { None } else { all.get(path).map(Look::state) }
}

const CLOSED: &str = "This map is not open.";
pub fn act(path: &str, ask: &str) -> Result<Value, String> {
    let ask = serde_json::from_str(ask).map_err(|e| e.to_string())?;
    let mut all = maps();
    let l = all.as_mut().and_then(|m| m.get_mut(path)).ok_or(CLOSED)?;
    l.run(ask);
    Ok(l.state())
}
pub fn at(path: &str, x: f32, y: f32) -> Value { maps().as_ref().and_then(|m| Some(m.get(path)?.at([x, y]))).unwrap_or(Value::Null) }

pub struct Canvas { painter: Painter, sheet: Sheet, path: String, ratio: f32 }
impl Canvas { pub fn new() -> Self { Canvas { painter: Painter::new(), sheet: Sheet::default(), path: String::new(), ratio: 1.0 } } }

impl GpuRenderer for Canvas {
    fn set_prop(&mut self, name: &str, value: Option<&JsonValue>) {
        match name {
            "path" => self.path = value.and_then(JsonValue::as_str).unwrap_or_default().into(),
            "ratio" => self.ratio = value.and_then(JsonValue::as_f64).unwrap_or(1.0) as f32,
            _ => {}
        }
    }

    fn render(&mut self, frame: &mut GpuFrame<'_>) {
        let (w, h) = (frame.width().max(1) as f32, frame.height().max(1) as f32);
        match maps().as_ref().and_then(|m| m.get(&self.path)) {
            Some(l) => l.paint(&mut self.painter, w, h, self.ratio),
            None => self.painter.begin([0.0, 0.0], 1.0),
        }
        self.sheet.draw(frame, around(), &mut self.painter);
    }
}
