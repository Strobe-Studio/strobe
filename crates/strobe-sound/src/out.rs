//! The way to the speaker on Linux. kira's own leaves the length of the buffer to the sound server, which takes two
//! seconds, and connects anew twice a second to see whether the usual speaker is still the same one.
use kira::backend::cpal::{Error, cpal};
use kira::backend::{Backend, Renderer};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{BufferSize, Device, ErrorKind, Host, HostId, Stream, SupportedBufferSize};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// How many samples are asked for at once. Two of these wait at the server: 43 ms at 48000 a second.
const PIECE: u32 = 1024;
/// How often it is looked whether another speaker is the usual one now.
const LOOK: Duration = Duration::from_millis(500);

/// Goes to the usual speaker, also when that becomes another one. It ends when this is dropped.
pub struct Out { first: Option<(Host, Device)>, _alive: Option<Sender<()>> }

impl Backend for Out {
    /// Which system of sound. None is the usual one.
    type Settings = Option<HostId>;
    type Error = Error;

    fn setup(id: Self::Settings, _: usize) -> Result<(Out, u32), Error> {
        let host = match id { Some(id) => cpal::host_from_id(id)?, None => cpal::default_host() };
        let device = host.default_output_device().ok_or(Error::NoDefaultOutputDevice)?;
        let rate = device.default_output_config()?.sample_rate();
        Ok((Out { first: Some((host, device)), _alive: None }, rate))
    }

    fn start(&mut self, renderer: Renderer) -> Result<(), Error> {
        let (mut host, device) = self.first.take().ok_or(Error::NoDefaultOutputDevice)?;
        let (alive, ends) = channel::<()>();
        let (tell, told) = channel();
        self._alive = Some(alive);
        std::thread::Builder::new().name("strobe-speaker".into()).spawn(move || {
            let mut line = Line { renderer: Arc::new(Mutex::new(renderer)), broken: Arc::default(), playing: None };
            let first = line.begin(&device);
            let works = first.is_ok();
            let _ = tell.send(first);
            if !works { return }
            while let Err(RecvTimeoutError::Timeout) = ends.recv_timeout(LOOK) {
                let usual = host.default_output_device().or_else(|| {
                    // The server is gone, or began again.
                    host = cpal::default_host();
                    host.default_output_device()
                });
                if line.broken.swap(false, Relaxed) { line.playing = None; }
                if let Some(d) = usual && line.playing.as_ref().is_none_or(|p| p.0 != name(&d)) { let _ = line.begin(&d); }
            }
        }).map_err(|e| cpal::Error::with_message(ErrorKind::Other, e.to_string()))?;
        told.recv().unwrap_or(Err(Error::NoDefaultOutputDevice))
    }
}

/// What tells a speaker from another, with its rate.
fn name(d: &Device) -> (String, u32) { (d.id().map_or(String::new(), |id| id.to_string()), d.default_output_config().map_or(0, |c| c.sample_rate())) }

struct Line { renderer: Arc<Mutex<Renderer>>, broken: Arc<AtomicBool>, playing: Option<((String, u32), Stream)> }

impl Line {
    fn begin(&mut self, device: &Device) -> Result<(), Error> {
        // The one before ends first, so there are never two that ask.
        self.playing = None;
        let usual = device.default_output_config()?;
        let mut config = usual.config();
        if let SupportedBufferSize::Range { min, max } = *usual.buffer_size() { config.buffer_size = BufferSize::Fixed(PIECE.clamp(min, max.max(min))); }
        self.renderer.lock().unwrap_or_else(|e| e.into_inner()).on_change_sample_rate(config.sample_rate);
        let stream = self.open(device, config).or_else(|_| self.open(device, usual.config()))?;
        stream.play()?;
        self.playing = Some((name(device), stream));
        Ok(())
    }

    fn open(&self, device: &Device, config: cpal::StreamConfig) -> Result<Stream, cpal::Error> {
        let (renderer, broken, channels) = (self.renderer.clone(), self.broken.clone(), config.channels);
        device.build_output_stream(config, move |out: &mut [f32], _| {
            let mut r = renderer.lock().unwrap_or_else(|e| e.into_inner());
            r.on_start_processing();
            r.process(out, channels);
        }, move |e| if matches!(e.kind(), ErrorKind::DeviceNotAvailable | ErrorKind::StreamInvalidated) { broken.store(true, Relaxed); }, None)
    }
}
