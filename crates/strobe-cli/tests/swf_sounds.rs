//! The sounds of a .swf come into the project: each DefineSound as a file of its own, each StartSound a call.
use std::path::PathBuf;
use std::process::{Command, Output};
use strobe_player::{Action, Scene};
use swf::{AudioCompression, Fixed8, Rectangle, SwfStr, Tag, Twips};

// --- Making a movie -----------------------------------------------------------------

fn tw(n: f64) -> Twips { Twips::from_pixels(n) }
fn bounds(b: [f64; 4]) -> Rectangle<Twips> { Rectangle { x_min: tw(b[0]), y_min: tw(b[1]), x_max: tw(b[0] + b[2]), y_max: tw(b[1] + b[3]) } }
const SHOW: Tag<'static> = Tag::ShowFrame;
fn exports(all: &[(u16, &'static str)]) -> Tag<'static> { Tag::ExportAssets(all.iter().map(|(id, n)| swf::ExportedAsset { id: *id, name: SwfStr::from_utf8_str(n) }).collect()) }
fn classes(all: &[(u16, &'static str)]) -> Tag<'static> { Tag::SymbolClass(all.iter().map(|(id, n)| swf::SymbolClassLink { id: *id, class_name: SwfStr::from_utf8_str(n) }).collect()) }
fn sprite(id: u16, tags: Vec<Tag<'static>>) -> Tag<'static> { Tag::DefineSprite(swf::Sprite { id, num_frames: tags.iter().filter(|t| matches!(t, Tag::ShowFrame)).count() as u16, tags }) }

fn movie(tags: &[Tag]) -> Vec<u8> {
    let head = swf::Header { compression: swf::Compression::None, version: 8, stage_size: bounds([0.0, 0.0, 550.0, 400.0]), frame_rate: Fixed8::from_f32(24.0), num_frames: tags.iter().filter(|t| matches!(t, Tag::ShowFrame)).count() as u16 };
    let mut out = vec![];
    swf::write_swf(&head, tags, &mut out).unwrap();
    out
}

// --- Sounds -----------------------------------------------------------------

/// One DefineSound, as the file would hold it. The bytes are leaked so the tag is 'static.
fn sound(id: u16, compression: AudioCompression, rate: u16, stereo: bool, num_samples: u32, data: Vec<u8>) -> Tag<'static> {
    Tag::DefineSound(swf::Sound { id, format: swf::SoundFormat { compression, sample_rate: rate, is_stereo: stereo, is_16_bit: true }, num_samples, data: data.leak() })
}
/// One StartSound on a frame, by the number of the sound in the file.
fn start(id: u16, info: swf::SoundInfo) -> Tag<'static> { Tag::StartSound(swf::StartSound { id, sound_info: Box::new(info) }) }
/// One StartSound2, which names the sound by the name of its class.
fn start_class(class: &'static str, info: swf::SoundInfo) -> Tag<'static> { Tag::StartSound2 { class_name: SwfStr::from_utf8_str(class), sound_info: Box::new(info) } }
fn info(event: swf::SoundEvent, loops: u16, envelope: Option<Vec<swf::SoundEnvelopePoint>>) -> swf::SoundInfo {
    swf::SoundInfo { event, in_sample: None, out_sample: None, num_loops: loops, envelope }
}
fn quiet() -> swf::SoundInfo { info(swf::SoundEvent::Event, 1, None) }
fn fading() -> swf::SoundInfo { info(swf::SoundEvent::Event, 1, Some(vec![swf::SoundEnvelopePoint { sample: 0, left_volume: 0.5, right_volume: 0.5 }])) }
fn looping(n: u16) -> swf::SoundInfo { info(swf::SoundEvent::Event, n, None) }

// --- Sound bytes -----------------------------------------------------------------

/// 16-bit little-endian samples, as a raw sound holds them.
fn pcm(samples: &[i16]) -> Vec<u8> { samples.iter().flat_map(|s| s.to_le_bytes()).collect() }
fn samples(bytes: &[u8]) -> Vec<i16> { bytes.chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect() }

/// A small ADPCM sound: code size 0 (two bits a code), one channel standing at 0 with step index 0,
/// then the codes 1, 2, 3 and 0. They decode to 10, 6, -6 and -1.
fn adpcm() -> Vec<u8> { vec![0x00, 0x00, 0x00, 0x6C] }
/// A few bytes that stand for an MP3. The importer passes them through as they are.
fn mp3() -> Vec<u8> { vec![0xFF, 0xFB, 0x90, 0x44] }

/// Reads a WAV the importer wrote: how many channels, at what rate, and the samples.
fn wav(bytes: &[u8]) -> (u16, u32, Vec<i16>) {
    assert_eq!(&bytes[0..4], b"RIFF", "not a WAV");
    assert_eq!(&bytes[8..12], b"WAVE", "not a WAV");
    let mut at = 12;
    let (mut channels, mut rate, mut data) = (0, 0, vec![]);
    while at + 8 <= bytes.len() {
        let id = &bytes[at..at + 4];
        let size = u32::from_le_bytes(bytes[at + 4..at + 8].try_into().unwrap()) as usize;
        at += 8;
        match id {
            b"fmt " => { channels = u16::from_le_bytes(bytes[at + 2..at + 4].try_into().unwrap()); rate = u32::from_le_bytes(bytes[at + 4..at + 8].try_into().unwrap()); }
            b"data" => data = bytes[at..at + size].to_vec(),
            _ => {}
        }
        at += size + (size % 2);
    }
    (channels, rate, samples(&data))
}

// --- Bringing it in -----------------------------------------------------------------

struct Got { dir: PathBuf }
impl Drop for Got { fn drop(&mut self) { if !std::thread::panicking() { let _ = std::fs::remove_dir_all(&self.dir); } } }

fn strobe(args: &[&str]) -> Output { Command::new(env!("CARGO_BIN_EXE_strobe")).args(args).output().unwrap() }
fn text(b: &[u8]) -> String { String::from_utf8_lossy(b).into_owned() }

/// Imports a movie made of these tags as a game, and says the check found nothing.
fn import(name: &str, tags: &[Tag]) -> Got {
    let dir = std::env::temp_dir().join(format!("strobe-swf-sound-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("game.swf"), movie(tags)).unwrap();
    let (file, to) = (dir.join("game.swf"), dir.join("made"));
    let r = strobe(&["import-swf", file.to_str().unwrap(), to.to_str().unwrap(), "--game"]);
    assert!(r.status.success(), "{}", text(&r.stderr));
    let got = Got { dir };
    let check = strobe(&["check", to.to_str().unwrap()]);
    assert_eq!((check.status.code(), text(&check.stdout)), (Some(0), String::new()), "the check found something: {}", text(&check.stdout));
    got
}

impl Got {
    fn read(&self, path: &str) -> String { std::fs::read_to_string(self.dir.join("made").join(path)).unwrap_or_else(|e| panic!("{path}: {e}")) }
    fn bytes(&self, path: &str) -> Vec<u8> { std::fs::read(self.dir.join("made").join(path)).unwrap_or_else(|e| panic!("{path}: {e}")) }
    fn has(&self, path: &str) -> bool { self.dir.join("made").join(path).exists() }
    fn main(&self) -> Scene { strobe_core::scene_text::read("a.scene.yaml", &self.read("scenes/main.scene.yaml")).unwrap() }
    fn clip(&self, name: &str) -> Scene { strobe_core::scene_text::read("a.scene.yaml", &self.read(&format!("library/{name}.clip.yaml"))).unwrap() }
    fn notes(&self) -> String { self.read("references/flash/README.md") }
    /// The line of library.csv for a sound of this number, or "" when there is none.
    fn sound_row(&self, id: u16) -> String {
        self.read("references/flash/library.csv").lines()
            .find(|l| l.starts_with(&format!("{id},")) && l.split(',').nth(3).is_some_and(|k| k == "sound"))
            .unwrap_or("").to_owned()
    }
}

// --- The tests -----------------------------------------------------------------

/// A raw sound comes back as a WAV holding the very samples it had.
#[test]
fn a_raw_sound_comes_back_as_wav() {
    let wanted = [0i16, 1000, -1000, 20000, -20000];
    let got = import("raw", &[sound(12, AudioCompression::Uncompressed, 11025, false, wanted.len() as u32, pcm(&wanted)), SHOW]);
    let (channels, rate, heard) = wav(&got.bytes("audio/sound-12.wav"));
    assert_eq!((channels, rate), (1, 11025));
    assert_eq!(heard, wanted);
}

/// An ADPCM sound is decoded to the samples its codes stand for.
#[test]
fn an_adpcm_sound_decodes_to_its_samples() {
    let got = import("adpcm", &[sound(12, AudioCompression::Adpcm, 11025, false, 4, adpcm()), SHOW]);
    let (channels, rate, heard) = wav(&got.bytes("audio/sound-12.wav"));
    assert_eq!((channels, rate), (1, 11025));
    assert_eq!(heard, [10i16, 6, -6, -1]);
}

/// An MP3 sound is brought in as it is, byte for byte.
#[test]
fn an_mp3_sound_stays_as_it_is() {
    let got = import("mp3", &[sound(12, AudioCompression::Mp3, 22050, false, 22050, mp3()), SHOW]);
    assert_eq!(got.bytes("audio/sound-12.mp3"), mp3());
}

/// A sound over 20 seconds is a song and goes to music/; a shorter one goes to audio/.
#[test]
fn a_long_sound_goes_to_music_and_a_short_one_to_audio() {
    let long = sound(1, AudioCompression::Mp3, 22050, false, 25 * 22050, mp3()); // 25 seconds
    let short = sound(2, AudioCompression::Uncompressed, 11025, false, 5, pcm(&[0, 1000, -1000, 20000, -20000]));
    let got = import("folders", &[long, short, SHOW]);
    assert!(got.has("music/sound-1.mp3"), "the long sound should be in music/");
    assert!(got.has("audio/sound-2.wav"), "the short sound should be in audio/");
    assert!(!got.has("audio/sound-1.mp3") && !got.has("music/sound-2.wav"));
}

/// A sound with a name keeps it; one without is called after its number. library.csv lists each with kind sound.
#[test]
fn a_named_sound_keeps_its_name_and_an_unnamed_one_is_called_after_its_number() {
    let named = sound(7, AudioCompression::Uncompressed, 11025, false, 3, pcm(&[1, 2, 3]));
    let faceless = sound(12, AudioCompression::Uncompressed, 11025, false, 3, pcm(&[4, 5, 6]));
    let got = import("names", &[exports(&[(7, "boom")]), named, faceless, SHOW]);
    assert!(got.has("audio/boom.wav"), "the named sound should keep its name");
    assert!(got.has("audio/sound-12.wav"), "the nameless sound is called after its number");
    assert_eq!(got.sound_row(7), "7,boom,export,sound,audio/boom.wav,,,0");
    assert_eq!(got.sound_row(12), "12,sound-12,number,sound,audio/sound-12.wav,,,0");
}

/// A StartSound on a frame becomes a sound call in that clip.
#[test]
fn a_start_sound_becomes_a_call_on_its_clip() {
    let s = sound(12, AudioCompression::Uncompressed, 11025, false, 3, pcm(&[1, 2, 3]));
    let begin = start(12, quiet());
    let got = import("call", &[s, begin, SHOW]);
    let calls = got.main().calls;
    assert_eq!(calls.len(), 1, "one call on the main scene");
    assert_eq!(calls[0].action, Action::Sound("sound-12".into()));
    assert_eq!(calls[0].at, 1);
}

/// A sound told to loop, or to fade, gets a note: here it plays once, as loud as it is.
#[test]
fn a_looping_sound_and_a_quiet_sound_get_notes() {
    let s12 = sound(12, AudioCompression::Uncompressed, 11025, false, 3, pcm(&[1, 2, 3]));
    let s13 = sound(13, AudioCompression::Uncompressed, 11025, false, 3, pcm(&[4, 5, 6]));
    let again = start(12, looping(3));
    let fade = start(13, fading());
    let got = import("notes", &[s12, s13, again, fade, SHOW]);
    let notes = got.notes();
    assert!(notes.contains("It is told to loop 3 times. Here it plays once."), "the loop note is missing:\n{notes}");
    assert!(notes.contains("Its volume is not the same all the way. Here it plays as loud as it is."), "the volume note is missing:\n{notes}");
}

/// A frame that begins a sound which was not brought in gets a note, and no call.
#[test]
fn a_sound_that_was_not_brought_in_gets_a_note() {
    let s = sound(12, AudioCompression::Uncompressed, 11025, false, 3, pcm(&[1, 2, 3]));
    let begin = start(99, quiet()); // 99 was never defined
    let got = import("missing", &[s, begin, SHOW]);
    assert!(got.main().calls.is_empty(), "no call for a sound that is not there");
    assert!(got.notes().contains("A sound begins here, but the sound it names (99) was not brought in."), "the note is missing");
}

/// A StartSound inside a clip becomes a call in that clip, not in the main scene.
#[test]
fn a_start_sound_in_a_clip_becomes_a_call_in_that_clip() {
    let s = sound(12, AudioCompression::Uncompressed, 11025, false, 3, pcm(&[1, 2, 3]));
    let clip = sprite(20, vec![start(12, quiet()), SHOW]);
    let got = import("clip-call", &[s, exports(&[(20, "myclip")]), clip, SHOW]);
    assert!(got.main().calls.is_empty(), "the call belongs to the clip, not the main scene");
    let calls = got.clip("myclip").calls;
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].action, Action::Sound("sound-12".into()));
}

/// A StartSound2 names its sound by the name of its class, which SymbolClass ties to a number.
#[test]
fn a_class_named_sound_finds_its_sound() {
    let s = sound(12, AudioCompression::Uncompressed, 11025, false, 3, pcm(&[1, 2, 3]));
    let tie = classes(&[(12, "MySound")]);
    let begin = start_class("MySound", quiet());
    let got = import("class", &[s, tie, begin, SHOW]);
    let calls = got.main().calls;
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].action, Action::Sound("sound-12".into()));
}