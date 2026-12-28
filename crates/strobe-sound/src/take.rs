//! A sound file, decoded once and shared by everything that plays it. Only here are files read.
use kira::sound::static_sound::StaticSoundData;
use std::io::{Cursor, Result as Io, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// A decoded file: 16 bits, 2 channels, its own rate.
#[derive(Clone, Debug, PartialEq)]
pub struct Take { pub rate: u32, pub frames: Vec<[i16; 2]> }

impl Take {
    pub fn seconds(&self) -> f64 { self.frames.len() as f64 / self.rate.max(1) as f64 }
    fn bytes(&self) -> usize { self.frames.len() * size_of::<[i16; 2]>() }
}

/// Reads the bytes of an MP3, OGG, FLAC or WAV file.
pub fn read(bytes: Vec<u8>) -> Result<Take, String> {
    let d = StaticSoundData::from_cursor(Cursor::new(bytes)).map_err(|e| format!("this sound could not be read: {e}"))?;
    if d.sample_rate == 0 { return Err("this sound could not be read: it does not say how fast it plays".into()) }
    Ok(Take { rate: d.sample_rate, frames: d.frames.iter().map(|f| [short(f.left), short(f.right)]).collect() })
}

/// How long such a file is, in seconds. It is only looked through, which is much quicker than reading it.
pub fn seconds(path: &Path) -> Result<f64, String> {
    use symphonia::core::{codecs::CodecParameters, formats::TrackType, io::MediaSourceStream};
    let why = |e: &dyn std::fmt::Display| format!("this sound could not be read: {e}");
    let file = std::fs::File::open(path).map_err(|e| why(&e))?;
    let stream = MediaSourceStream::new(Box::new(file), Default::default());
    let mut parts = symphonia::default::get_probe().probe(&Default::default(), stream, Default::default(), Default::default()).map_err(|e| why(&e))?;
    let track = parts.default_track(TrackType::Audio).ok_or_else(|| why(&"there is none in it"))?;
    let (id, base) = (track.id, track.time_base);
    let Some(CodecParameters::Audio(a)) = &track.codec_params else { return Err(why(&"there is none in it")) };
    let rate = a.sample_rate.filter(|r| *r > 0).ok_or_else(|| why(&"it does not say how fast it plays"))?;
    // An MP3 only guesses at its length, and an OGG may not know it.
    let mut long = 0u64;
    while let Some(p) = parts.next_packet().map_err(|e| why(&e))? { if p.track_id == id { long += p.dur.get(); } }
    Ok(base.map_or(long as f64 / rate as f64, |b| long as f64 * b.numer.get() as f64 / b.denom.get() as f64))
}

fn short(x: f32) -> i16 { (x * 32768.0).round().clamp(-32768.0, 32767.0) as i16 }

/// The files that were read last, by path and stamp. What was used longest ago goes first when they get too many.
pub struct Takes { most: usize, list: Vec<(PathBuf, String, Arc<Take>)> }

impl Default for Takes { fn default() -> Self { Takes { most: 400_000_000, list: vec![] } } }

impl Takes {
    /// The file as it is with this stamp, if it was read.
    pub fn get(&mut self, path: &Path, stamp: &str) -> Option<Arc<Take>> {
        let i = self.list.iter().position(|(p, s, _)| p == path && s == stamp)?;
        let found = self.list.remove(i);
        let take = found.2.clone();
        self.list.push(found);
        Some(take)
    }

    /// Keeps a file in place of what was known of it. The newest stays, however large it is.
    pub fn put(&mut self, path: PathBuf, stamp: String, take: Arc<Take>) {
        self.list.retain(|(p, ..)| *p != path);
        self.list.push((path, stamp, take));
        let mut all: usize = self.list.iter().map(|t| t.2.bytes()).sum();
        while all > self.most && self.list.len() > 1 { all -= self.list.remove(0).2.bytes(); }
    }
}

/// Writes a WAV file of 16 bits and 2 channels, piece by piece.
pub struct Wav<W: Write + Seek> { out: W, bytes: u32 }

impl<W: Write + Seek> Wav<W> {
    pub fn new(mut out: W, rate: u32) -> Io<Self> {
        out.write_all(b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0\x01\0\x02\0")?;
        for n in [rate, rate * 4] { out.write_all(&n.to_le_bytes())?; }
        out.write_all(b"\x04\0\x10\0data\0\0\0\0")?;
        Ok(Wav { out, bytes: 0 })
    }

    pub fn add(&mut self, frames: &[[f32; 2]]) -> Io<()> {
        let bytes: Vec<u8> = frames.iter().flatten().flat_map(|x| short(*x).to_le_bytes()).collect();
        self.bytes = self.bytes.saturating_add(bytes.len() as u32);
        self.out.write_all(&bytes)
    }

    /// Writes how long it became, and gives back what it was written to.
    pub fn finish(mut self) -> Io<W> {
        for (at, n) in [(4, self.bytes.saturating_add(36)), (40, self.bytes)] {
            self.out.seek(SeekFrom::Start(at))?;
            self.out.write_all(&n.to_le_bytes())?;
        }
        self.out.flush()?;
        Ok(self.out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::{Command, Stdio};
    use std::time::Instant;

    #[test]
    fn a_wav_comes_back_as_it_was() {
        let frames: Vec<[i16; 2]> = (0..5000).map(|i| [(i * 13 - 32768) as i16, (32767 - i * 7) as i16]).collect();
        let mut w = Wav::new(Cursor::new(vec![]), 22050).unwrap();
        for part in frames.chunks(777) { w.add(&part.iter().map(|f| f.map(|x| x as f32 / 32768.0)).collect::<Vec<_>>()).unwrap(); }
        assert_eq!(read(w.finish().unwrap().into_inner()).unwrap(), Take { rate: 22050, frames });
        assert!(read(b"no sound".to_vec()).unwrap_err().contains("could not be read"));
    }

    #[test]
    fn the_oldest_files_go_first() {
        let take = |n: usize| Arc::new(Take { rate: 1, frames: vec![[0; 2]; n] });
        let mut t = Takes { most: 40, list: vec![] };
        let there = |t: &Takes| t.list.iter().map(|(p, s, _)| format!("{}{s}", p.display())).collect::<Vec<_>>();
        for p in ["a", "b"] { t.put(p.into(), "1".into(), take(4)); }
        assert!(t.get(Path::new("a"), "1").is_some() && t.get(Path::new("a"), "2").is_none());
        t.put("c".into(), "1".into(), take(4));
        assert_eq!(there(&t), ["a1", "c1"]);
        // Another stamp takes the place of the one before.
        t.put("a".into(), "2".into(), take(4));
        assert_eq!(there(&t), ["c1", "a2"]);
        t.put("large".into(), "1".into(), take(99));
        assert_eq!(there(&t), ["large1"]);
    }

    /// Prints how long a song of 4 minutes takes: cargo test --release -p strobe-sound song -- --nocapture
    #[test]
    fn a_song_is_read_whole() {
        let file = std::env::temp_dir().join(format!("strobe-song-{}.mp3", std::process::id()));
        // Without the terminal: FFmpeg would change its settings, and in the background the system stops the whole test for that.
        let made = Command::new("ffmpeg").stdin(Stdio::null()).args(["-nostdin", "-v", "error", "-y", "-f", "lavfi", "-i", "anoisesrc=d=10:a=0.3:c=pink:r=44100", "-ac", "2", "-b:a", "192k", "-write_xing", "0"]).arg(&file).status();
        if !made.is_ok_and(|s| s.success()) { eprintln!("skipped: no FFmpeg that makes MP3"); return }
        // The same 10 seconds over and over, since writing MP3 takes longer than reading it.
        let bytes = std::fs::read(&file).unwrap().repeat(24);
        std::fs::write(&file, &bytes).unwrap();
        let t = Instant::now();
        let long = seconds(&file).unwrap();
        println!("looked through in {:?}", t.elapsed());
        std::fs::remove_file(file).unwrap();
        let t = Instant::now();
        let take = read(bytes).unwrap();
        println!("4 minutes of MP3 read in {:?}, {} MB", t.elapsed(), take.bytes() / 1_000_000);
        assert!((take.seconds() - 240.0).abs() < 3.0, "{}", take.seconds());
        assert!((take.seconds() - long).abs() < 0.1, "{} {long}", take.seconds());
    }

    #[test]
    fn the_length_is_that_of_what_is_read() {
        let dir = std::env::temp_dir().join(format!("strobe-long-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut w = Wav::new(Cursor::new(vec![]), 22050).unwrap();
        w.add(&vec![[0.1; 2]; 30_000]).unwrap();
        let wav = dir.join("a.wav");
        std::fs::write(&wav, w.finish().unwrap().into_inner()).unwrap();
        for end in ["wav", "flac", "ogg", "mp3"] {
            let file = dir.join(format!("a.{end}"));
            if end != "wav" {
                let made = Command::new("ffmpeg").stdin(Stdio::null()).args(["-nostdin", "-v", "error", "-y", "-i"]).arg(&wav).arg(&file).status();
                if !made.is_ok_and(|s| s.success()) { eprintln!("skipped: no FFmpeg that makes {end}"); continue }
            }
            let (is, said) = (read(std::fs::read(&file).unwrap()).unwrap().seconds(), seconds(&file).unwrap());
            assert!((is - said).abs() < 0.06, "{end} {is} {said}");
        }
        std::fs::write(&wav, "no sound").unwrap();
        assert!(seconds(&wav).unwrap_err().contains("could not be read") && seconds(&dir.join("gone.wav")).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
