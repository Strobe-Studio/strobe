//! Asking a service behind a web address, with a small server of its own on this computer.
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};
use std::collections::VecDeque;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use strobe_core::keys::Secret;
use strobe_core::web::{Ask, Later, Web, kind, send, try_out};

const KEY: &str = "sk-very/secret-key";
const PNG: &[u8] = b"\x89PNG\r\n\x1a\n and then a picture";
const WAV: &[u8] = b"RIFF\x10\0\0\0WAVEfmt ";

/// What was asked: the first line, the lines after it, and the body.
#[derive(Clone, Debug)]
struct Asked { first: String, head: String, body: Vec<u8> }
impl Asked {
    fn json(&self) -> Value { serde_json::from_slice(&self.body).unwrap() }
    fn text(&self) -> String { String::from_utf8_lossy(&self.body).into() }
    fn all(&self) -> String { format!("{}\n{}\n{}", self.first, self.head, self.text()) }
}

/// Gives its answers one after the other, and keeps what was asked. The last answer is given again and again.
struct Server { at: String, asked: Arc<Mutex<Vec<Asked>>> }
type Reply = (u16, &'static str, Vec<u8>);

impl Server {
    /// The answers are made when the address is known.
    fn new(answers: impl FnOnce(&str) -> Vec<Reply>) -> Server {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let at = format!("http://{}", l.local_addr().unwrap());
        let asked: Arc<Mutex<Vec<Asked>>> = Arc::default();
        let (mut left, keep) = (VecDeque::from(answers(&at)), asked.clone());
        std::thread::spawn(move || for s in l.incoming() {
            let mut s = s.unwrap();
            let Some(a) = read(&mut s) else { continue };
            keep.lock().unwrap().push(a);
            let (status, head, body) = if left.len() > 1 { left.pop_front().unwrap() } else { left[0].clone() };
            let _ = write!(s, "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n{head}\r\n", body.len());
            let _ = s.write_all(&body);
        });
        Server { at, asked }
    }
    fn json(v: Value) -> Server { Server::new(|_| vec![ok(v)]) }
    fn asked(&self) -> Vec<Asked> { self.asked.lock().unwrap().clone() }
    fn web(&self) -> Web { Web { url: format!("{}/v1/images", self.at), model: Some("some-model".into()), key: Some(("example".into(), Some(Secret::new(KEY)))), ..Web::default() } }
}

fn ok(v: Value) -> Reply { (200, "Content-Type: application/json\r\n", v.to_string().into_bytes()) }

fn read(s: &mut TcpStream) -> Option<Asked> {
    let (mut all, mut piece) = (vec![], [0; 4096]);
    let split = loop {
        let n = s.read(&mut piece).ok().filter(|n| *n > 0)?;
        all.extend(&piece[..n]);
        if let Some(i) = all.windows(4).position(|w| w == b"\r\n\r\n") { break i }
    };
    let head = String::from_utf8(all[..split].to_vec()).unwrap();
    let long = head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length: ")?.trim().parse::<usize>().ok()).unwrap_or(0);
    while all.len() < split + 4 + long { let n = s.read(&mut piece).ok().filter(|n| *n > 0)?; all.extend(&piece[..n]); }
    let (first, head) = head.split_once("\r\n").unwrap_or((&head, ""));
    Some(Asked { first: first.into(), head: head.into(), body: all[split + 4..].to_vec() })
}

/// A folder of its own.
struct Room(PathBuf);
impl Drop for Room { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }
fn room() -> Room {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let dir = std::env::temp_dir().join(format!("strobe-web-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    std::fs::create_dir_all(&dir).unwrap();
    Room(dir)
}

fn ball() -> Ask { Ask { prompt: "a red ball".into(), size: Some([640, 360]), count: Some(4), ..Ask::default() } }
/// The bytes of what came, or what went wrong.
fn made(w: &Web, a: &Ask) -> Result<Vec<Vec<u8>>, String> {
    let r = room();
    send(w, a, &r.0, &|_| true).map(|files| files.iter().map(|f| std::fs::read(f).unwrap()).collect())
}
fn letters(b: &[u8]) -> String { STANDARD.encode(b) }

#[test]
fn what_is_sent() {
    let s = Server::new(|_| vec![(200, "", PNG.to_vec())]);
    // Without send, the model and the prompt. The answer itself is the file.
    assert_eq!(made(&s.web(), &ball()).unwrap(), [PNG]);
    let a = &s.asked()[0];
    assert_eq!((a.first.as_str(), a.json()), ("POST /v1/images HTTP/1.1", json!({ "model": "some-model", "prompt": "a red ball" })));
    assert!(a.head.to_lowercase().contains(&format!("authorization: bearer {KEY}")) && a.head.to_lowercase().contains("content-type: application/json"), "{}", a.head);
    // A word alone keeps its kind, one within a text does not, and what is not known is left out at any depth.
    let w = Web { send: Some(json!({ "n": "{count}", "size": "{width}x{height}", "seed": "{seed}", "about": "seed {seed}", "in": { "steps": 30, "of": ["{prompt}", "{language}"], "no": { "x": "{seconds}" } }, "a": "{ b }" })), headers: serde_json::from_value(json!({ "X-Key": "{key}", "X-Seed": "{seed}" })).unwrap(), url: format!("{}/{{model}}/a?q={{prompt}}", s.at), model: Some("black/one 2".into()), ..s.web() };
    made(&w, &ball()).unwrap();
    let a = &s.asked()[1];
    assert_eq!((a.first.as_str(), a.json()), ("POST /black/one%202/a?q=a%20red%20ball HTTP/1.1", json!({ "n": 4, "size": "640x360", "in": { "steps": 30, "of": ["a red ball"] }, "a": "{ b }" })));
    let head = a.head.to_lowercase();
    assert!(head.contains(&format!("x-key: {KEY}")) && !head.contains("x-seed") && !head.contains("authorization"), "{head}");
    assert_eq!(made(&Web { url: format!("{}/{{seed}}", s.at), ..s.web() }, &ball()).unwrap_err(), "The address needs {seed}, which is not known here.");
    // Without its key, nothing is asked.
    assert!(made(&Web { key: Some(("gone".into(), None)), ..s.web() }, &ball()).unwrap_err().contains("There is no key \"gone\" yet."));
    assert_eq!(s.asked().len(), 2);
}

#[test]
fn a_picture_goes_along() {
    let s = Server::new(|_| vec![(200, "", PNG.to_vec())]);
    let r = room();
    let (one, two) = (r.0.join("one.txt"), r.0.join("two.png"));
    std::fs::write(&one, PNG).unwrap();
    std::fs::write(&two, WAV).unwrap();
    let ask = Ask { images: vec![one, two], ..ball() };
    let what = Some(json!({ "image": "{image}", "second": "{image:2}", "third": "{image:3}", "address": "{image:url}", "n": "{count}", "tags": ["a", "b"] }));
    made(&Web { send: what.clone(), ..s.web() }, &ask).unwrap();
    assert_eq!(s.asked()[0].json(), json!({ "image": letters(PNG), "second": letters(WAV), "address": format!("data:image/png;base64,{}", letters(PNG)), "n": 4, "tags": ["a", "b"] }));
    made(&Web { send: what, form: true, ..s.web() }, &ask).unwrap();
    let a = &s.asked()[1];
    assert!(a.head.to_lowercase().contains("content-type: multipart/form-data; boundary="), "{}", a.head);
    assert!(a.body.windows(PNG.len()).any(|w| w == PNG));
    let text = a.text();
    for part in ["name=\"image\"; filename=\"one.txt\"\r\nContent-Type: image/png\r\n\r\n", "name=\"second\"; filename=\"two.png\"\r\nContent-Type: audio/wav", "name=\"n\"\r\n\r\n4\r\n", "name=\"tags\"\r\n\r\na\r\n", "name=\"tags\"\r\n\r\nb\r\n"] { assert!(text.contains(part), "{part} {text}"); }
    assert!(!text.contains("third"));
}

#[test]
fn where_the_result_lies() {
    let of = |v: Value, place: &str| { let s = Server::json(v); made(&Web { result: Some(place.into()), ..s.web() }, &ball()) };
    assert_eq!(of(json!({ "data": [{ "b": letters(PNG) }, { "b": letters(WAV) }, { "b": letters(PNG).trim_end_matches('=') }] }), "data.*.b").unwrap(), [PNG, WAV, PNG]);
    assert_eq!(of(json!([{ "x": format!("data:image/png;base64,{}", letters(PNG)) }]), "0.x").unwrap(), [PNG]);
    // Not what it is called, but what it is: each file has the right ending, and none is written over.
    let s = Server::json(json!({ "a": [letters(PNG), letters(WAV)] }));
    let r = room();
    let w = Web { result: Some("a.*".into()), ..s.web() };
    let names = |f: Vec<PathBuf>| f.iter().map(|f| f.file_name().unwrap().to_string_lossy().into_owned()).collect::<Vec<_>>();
    assert_eq!(names(send(&w, &ball(), &r.0, &|_| true).unwrap()), ["1.png", "2.wav"]);
    assert_eq!(names(send(&w, &ball(), &r.0, &|_| true).unwrap()), ["2.png", "3.wav"]);
    assert_eq!(of(json!({ "id": 5 }), "data.0").unwrap_err(), "The answer has nothing at data.0. It has id (a number). None of it looks like a file. If the service answers with a number first, it needs later.");
    let e = of(json!({ "x": "bm8gcGljdHVyZQ==" }), "x").unwrap_err();
    assert_eq!(e, "This is no picture, video or sound that Strobe knows. It begins: bm8gcGljdHVyZQ==");
    let s = Server::new(|_| vec![(200, "Content-Type: image/png\r\n", format!("<html>{}", "word ".repeat(99)).into_bytes())]);
    let e = made(&s.web(), &ball()).unwrap_err();
    assert!(e.starts_with("This is no picture, video or sound that Strobe knows. It begins: <html>word word") && e.ends_with('…') && e.chars().count() < 280, "{e}");
}

#[test]
fn the_key_goes_only_to_its_own_place() {
    let other = Server::new(|_| vec![(200, "", PNG.to_vec())]);
    let to = |url: String| Server::json(json!({ "url": url }));
    let of = |s: &Server| Web { result: Some("url".into()), headers: serde_json::from_value(json!({ "X-Key": "{key}", "X-Mine": "private" })).unwrap(), ..s.web() };
    let s = to(format!("{}/file.png", other.at));
    assert_eq!(made(&of(&s), &ball()).unwrap(), [PNG]);
    // Not by a name before an @ either, and not when the first place sends one on.
    let s = to(format!("{}/file.png", other.at.replace("http://", &format!("http://{}@", s.at.trim_start_matches("http://").replace(':', "%3A")))));
    let _ = made(&of(&s), &ball());
    let there = format!("Location: {}/moved.png\r\n", other.at).leak();
    let s = Server::new(|at| vec![ok(json!({ "url": format!("{at}/here.png") })), (302, there, vec![])]);
    assert_eq!(made(&of(&s), &ball()).unwrap(), [PNG]);
    // It went to the same place twice, with the key each time.
    assert_eq!(s.asked().iter().filter(|a| a.all().contains(KEY)).count(), 2);
    assert!(other.asked().len() >= 2);
    for a in other.asked() { assert!(!a.all().contains(KEY) && !a.all().contains("private"), "{}", a.all()); }
    // What was asked is not sent on to somebody else.
    let s = Server::new(|_| vec![(307, there, vec![])]);
    let before = other.asked().len();
    let e = made(&of(&s), &ball()).unwrap_err();
    assert!(e.contains("sends to another address") && e.contains("Put the right one into url."), "{e}");
    assert_eq!(other.asked().len(), before);
    // The address that is asked later may be somewhere else. Then it goes without the key, too.
    let o = Server::json(json!({ "status": "finished", "out": letters(PNG) }));
    let s = Server::json(json!({ "id": 7 }));
    let w = Web { later: Some(Later { ask: format!("{}/{{id}}", o.at), ..later(&o) }), result: Some("out".into()), ..of(&s) };
    assert_eq!(made(&w, &ball()).unwrap(), [PNG]);
    assert!(!o.asked()[0].all().contains(KEY));
    let w = Web { later: Some(Later { ask: format!("{}/{{id}}?k={{key}}", o.at), ..later(&o) }), ..w };
    assert_eq!(made(&w, &ball()).unwrap_err(), "The address needs {key}, which is not known here.");
    assert_eq!(o.asked().len(), 1);
}

fn later(s: &Server) -> Later { Later { id: "id".into(), ask: format!("{}/v1/videos/{{id}}", s.at), done: ("status".into(), "finished".into()), failed: Some(("status".into(), "failed".into())), why: Some("error.message".into()), every: 0.1 } }

#[test]
fn a_service_that_answers_later() {
    let of = |s: &Server| Web { later: Some(later(s)), result: Some("out".into()), ..s.web() };
    let first = || ok(json!({ "id": "a/../b" }));
    let s = Server::new(|_| vec![first(), ok(json!({ "status": "working" })), ok(json!({ "status": "finished", "out": letters(PNG) }))]);
    assert_eq!(made(&of(&s), &ball()).unwrap(), [PNG]);
    let asked = s.asked();
    // The number stays one piece of the address.
    assert_eq!(asked.iter().map(|a| a.first.as_str()).collect::<Vec<_>>(), ["POST /v1/images HTTP/1.1", "GET /v1/videos/a%2F..%2Fb HTTP/1.1", "GET /v1/videos/a%2F..%2Fb HTTP/1.1"]);
    assert!(asked.iter().all(|a| a.head.contains(KEY)));
    let s = Server::new(|_| vec![first(), ok(json!({ "status": "failed", "error": { "message": "No balls today." } }))]);
    assert_eq!(made(&of(&s), &ball()).unwrap_err(), "The service could not do it: No balls today.");
    let s = Server::json(json!({ "job": 1 }));
    assert_eq!(made(&of(&s), &ball()).unwrap_err(), "The answer has nothing at id, where the number should be. It has job (a number).");
    // Stopped while it waits: at once, and nothing is written.
    let s = Server::new(|_| vec![first(), ok(json!({ "status": "working" }))]);
    let (r, start) = (room(), Instant::now());
    let w = Web { later: Some(Later { every: 60.0, ..later(&s) }), ..of(&s) };
    let e = send(&w, &ball(), &r.0, &|says| !(says.starts_with("Waiting") && start.elapsed() > Duration::from_millis(300))).unwrap_err();
    assert!(e == "Stopped." && start.elapsed() < Duration::from_secs(5) && std::fs::read_dir(&r.0).unwrap().count() == 0, "{e}");
}

#[test]
fn an_answer_says_what_line_is_missing() {
    let of = |v: Value| made(&Server::json(v).web(), &ball()).unwrap_err();
    assert_eq!(of(json!({ "data": [{ "b64_json": letters(PNG) }] })), "The answer has data, a list of 1, with b64_json (text). Add result: data.*.b64_json");
    assert_eq!(of(json!({ "made": 1, "docs": "https://example.com/help", "output": { "files": [letters(PNG)] } })), "The answer has output, with files, a list of 1. Add result: output.files.*");
    assert_eq!(of(json!([{ "url": "https://example.com/a.png" }, {}])), "The answer is a list of 2, with url (text). Add result: *.url");
    // The whole answer is there to be copied, without what fills pages.
    let s = Server::json(json!({ "key": KEY, "data": [{ "b64_json": letters(&[PNG, &[0; 900]].concat()) }] }));
    let answer = try_out(&s.web(), &ball(), &room().0, &|_| true).1.unwrap();
    assert!(answer.contains("\"key\": \"•••\"") && answer.contains("letters)") && answer.len() < 250, "{answer}");
}

#[test]
fn what_goes_wrong_is_told_without_the_key() {
    let of = |status, body: String| { let s = Server::new(|_| vec![(status, "Content-Type: application/json\r\n", body.into_bytes())]); try_out(&s.web(), &ball(), &room().0, &|_| true) };
    for status in [401, 403] { assert_eq!(of(status, "{}".into()).0.unwrap_err(), "The service refused the key \"example\"."); }
    let says = json!({ "error": { "message": format!("The key {KEY} has no money.") } }).to_string();
    for body in [says.clone(), says.replace('/', "\\/")] {
        let (e, answer) = of(402, body);
        assert_eq!(e.unwrap_err(), "The service answered 402: The key ••• has no money.");
        assert!(answer.unwrap().contains("The key ••• has no money."));
    }
    // It would be cut in the middle of the key.
    let e = of(500, format!("{}{KEY}", "x".repeat(190))).0.unwrap_err();
    assert!(e.contains("•••") && !e.contains("sk-"), "{e}");
    assert_eq!(of(500, String::new()).0.unwrap_err(), "The service answered 500: nothing more.");
    let nobody = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
    let e = made(&Web { url: format!("http://{nobody}/{{key}}"), ..Server::json(json!(1)).web() }, &ball()).unwrap_err();
    assert!(e.starts_with("127.0.0.1 cannot be reached") && !e.contains("sk-"), "{e}");
    assert!(!format!("{:?}", Server::json(json!(1)).web()).contains("sk-"));
}

#[test]
fn the_kind_comes_from_the_first_bytes() {
    let of = |b: &[u8]| kind(b).map(|k| k.0);
    for (b, ends) in [(PNG, "png"), (b"\xff\xd8\xff\xe0", "jpg"), (b"RIFF\0\0\0\0WEBP", "webp"), (b"GIF89a", "gif"), (b"\0\0\0\x18ftypmp42", "mp4"), (b"\x1a\x45\xdf\xa3", "webm"), (WAV, "wav"), (b"ID3\x04", "mp3"), (b"\xff\xfb\x90\0", "mp3"), (b"OggS", "ogg"), (b"fLaC", "flac")] { assert_eq!(of(b), Some(ends)); }
    for b in [&b""[..], b"<svg>", b"%PDF-1.7", b"MZ\x90", b"\xff\xfeh\0", b"{}"] { assert_eq!(of(b), None); }
}
