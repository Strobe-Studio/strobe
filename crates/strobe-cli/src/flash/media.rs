//! The sounds of a .swf: each read out and written as a file of its own. MP3 stays as it is;
//! raw and ADPCM become WAV, since Strobe reads those.

use swf::{AudioCompression, SoundFormat};

/// A sound the file holds, as the .swf has it.
pub struct Sound {
    pub format: SoundFormat,
    /// How many samples it holds, as the tag says. An MP3 may leave this 0.
    pub num_samples: u32,
    /// Its bytes, after the tag's own head.
    pub data: Vec<u8>,
}

/// A sound as a file: its bytes, the ending of its name, and how long it is, in seconds.
pub struct File { pub bytes: Vec<u8>, pub end: &'static str, pub seconds: f64 }

/// Brings one sound in: MP3 as it is, raw and ADPCM as WAV. Err says why it cannot be.
pub fn file(sound: &Sound) -> Result<File, String> {
    let rate = sound.format.sample_rate.max(1) as f64;
    match sound.format.compression {
        AudioCompression::Mp3 => Ok(File { bytes: sound.data.clone(), end: "mp3", seconds: sound.num_samples as f64 / rate }),
        AudioCompression::Uncompressed | AudioCompression::UncompressedUnknownEndian => {
            let bytes = if sound.format.is_16_bit { 2 } else { 1 };
            let channels = if sound.format.is_stereo { 2 } else { 1 };
            let each = bytes * channels;
            Ok(File { bytes: wav(&sound.data, &sound.format), end: "wav", seconds: sound.data.len() as f64 / each as f64 / rate })
        }
        AudioCompression::Adpcm => {
            let (frames, channels) = adpcm(sound)?;
            let bytes: Vec<u8> = frames.iter().flat_map(|f| f.to_le_bytes()).collect();
            let format = SoundFormat { compression: AudioCompression::Uncompressed, sample_rate: sound.format.sample_rate, is_stereo: channels > 1, is_16_bit: true };
            Ok(File { bytes: wav(&bytes, &format), end: "wav", seconds: frames.len() as f64 / channels as f64 / rate })
        }
        other => Err(format!("{} sounds cannot be brought in", word(other))),
    }
}

/// The word for a kind of sound, for what to say when it cannot be brought in.
fn word(c: AudioCompression) -> &'static str {
    match c {
        AudioCompression::Nellymoser16Khz | AudioCompression::Nellymoser8Khz | AudioCompression::Nellymoser => "Nellymoser",
        AudioCompression::G711ALawPCM => "G.711 a-law",
        AudioCompression::G711MuLawPCM => "G.711 mu-law",
        AudioCompression::Aac => "AAC",
        AudioCompression::Speex => "Speex",
        _ => "Unknown",
    }
}

/// Wraps sound bytes in a WAV of their own format.
fn wav(data: &[u8], format: &SoundFormat) -> Vec<u8> {
    let (channels, bits) = (u16::from(format.is_stereo) + 1, u16::from(format.is_16_bit) * 8);
    let mut o: Vec<u8> = Vec::with_capacity(data.len() + 46);
    o.extend_from_slice(b"RIFF");
    o.extend_from_slice(&(data.len() as u32 + 36).to_le_bytes());
    o.extend_from_slice(b"WAVEfmt ");
    o.extend_from_slice(&16u32.to_le_bytes());
    o.extend_from_slice(&1u16.to_le_bytes()); // PCM
    o.extend_from_slice(&channels.to_le_bytes());
    o.extend_from_slice(&(format.sample_rate as u32).to_le_bytes());
    o.extend_from_slice(&(format.sample_rate as u32 * u32::from(channels) * u32::from(bits) / 8).to_le_bytes()); // byte rate
    o.extend_from_slice(&((u32::from(channels) * u32::from(bits) / 8) as u16).to_le_bytes()); // block align
    o.extend_from_slice(&bits.to_le_bytes());
    o.extend_from_slice(b"data");
    o.extend_from_slice(&(data.len() as u32).to_le_bytes());
    o.extend_from_slice(data);
    o
}

/// One channel's decoder: where it stands, and how big a step it takes.
#[derive(Clone, Copy, Default)]
struct State { sample: i32, index: usize }

/// The size of a step, by the index of it.
const STEPS: [i32; 89] = [7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66, 73, 80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449, 494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878, 2066, 2272, 2499, 2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630, 9493, 10442, 11487, 12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767];

/// How the step index moves, for each code of each size, from 2 bits to 5.
const ADJUST: [&[i32]; 4] = [&[-1, 2], &[-1, -1, 2, 4], &[-1, -1, -1, -1, 2, 4, 6, 8], &[-1, -1, -1, -1, -1, -1, -1, -1, 1, 2, 4, 6, 8, 10, 13, 16]];

/// Moves one channel by one code, and says its new sample.
fn step(state: &mut State, code: u32, bits: u32, adjust: &[i32]) -> i16 {
    let step = STEPS[state.index];
    let mut difference = step >> (bits - 1);
    for i in 0..bits - 1 { if code & (1 << i) != 0 { difference += step >> (bits - 2 - i); } }
    if code & (1 << (bits - 1)) != 0 { difference = -difference; }
    state.sample = (state.sample + difference).clamp(-32768, 32767);
    // The code is sign and magnitude: the step index moves by the magnitude, not the whole code.
    let magnitude = code & !(1 << (bits - 1));
    state.index = (state.index as i32 + adjust[magnitude as usize]).clamp(0, 88) as usize;
    state.sample as i16
}

/// Bits of a stream, most significant first.
struct Bits<'a> { data: &'a [u8], at: usize }
impl<'a> Bits<'a> {
    fn new(data: &'a [u8]) -> Bits<'a> { Bits { data, at: 0 } }
    /// How many bits are left.
    fn left(&self) -> usize { self.data.len() * 8 - self.at }
    /// The next `count` bits. None when there are not enough.
    fn take(&mut self, count: u32) -> Option<u32> {
        if self.left() < count as usize { return None }
        let mut out = 0;
        for _ in 0..count {
            out = (out << 1) | u32::from((self.data[self.at / 8] >> (7 - self.at % 8)) & 1);
            self.at += 1;
        }
        Some(out)
    }
    /// The next `count` bits, as a number that may be below zero.
    fn signed(&mut self, count: u32) -> Option<i32> {
        let n = self.take(count)?;
        let half = 1i32 << (count - 1);
        Some(if n >= half as u32 { n as i32 - half * 2 } else { n as i32 })
    }
}

/// Unwraps ADPCM sound into 16-bit samples, one frame per pair of channels. Each block begins
/// with where each channel stands, and holds at most 4095 codes.
fn adpcm(sound: &Sound) -> Result<(Vec<i16>, usize), String> {
    let mut bits = Bits::new(&sound.data);
    let Some(size) = bits.take(2) else { return Err("an ADPCM sound with no head".into()) };
    let per = size + 2;
    let channels = usize::from(sound.format.is_stereo) + 1;
    let adjust = ADJUST[per as usize - 2];
    let mut out: Vec<i16> = vec![];
    let mut states = [State::default(); 2];
    while bits.left() > 0 {
        for channel in 0..channels {
            let Some((sample, index)) = bits.signed(16).zip(bits.take(6)) else { return Ok((out, channels)) };
            states[channel] = State { sample, index: index as usize };
        }
        for _ in 0..4095 {
            // A code of each channel is read together, so there must be bits for them all.
            if bits.left() < per as usize * channels { break }
            for channel in 0..channels { out.push(step(&mut states[channel], bits.take(per).unwrap_or(0), per, adjust)); }
        }
    }
    Ok((out, channels))
}