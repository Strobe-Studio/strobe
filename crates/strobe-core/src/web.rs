//! Asks a service behind a web address to make something, and writes what comes back into a folder. How an address is
//! described is in docs/design/settings.md, "A web address". It knows nothing of what the files are for.
use crate::keys::{Secret, encoded, hide};
use base64::Engine;
use base64::alphabet;
use base64::engine::general_purpose::{GeneralPurpose, GeneralPurposeConfig, STANDARD};
use base64::engine::DecodePaddingMode;
use serde_json::{Map, Value};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use ureq::http::{Response, Uri};
use ureq::{Agent, Body};

/// A web address as it is written in models.yaml.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Web {
    pub url: String,
    pub model: Option<String>,
    /// The name of the key, and the key when there is one of that name.
    pub key: Option<(String, Option<Secret>)>,
    /// Lines sent along. None: the key as a Bearer, when there is a key.
    pub headers: Option<Map<String, Value>>,
    /// Fields and files in the place of JSON.
    pub form: bool,
    /// None: the model and the prompt.
    pub send: Option<Value>,
    /// Where the result lies in the answer, or "body".
    pub result: Option<String>,
    pub later: Option<Later>,
}

/// For a service that answers with a number first.
#[derive(Clone, Debug, PartialEq)]
pub struct Later {
    /// Where the number lies in the first answer.
    pub id: String,
    /// The address to ask, with {id}.
    pub ask: String,
    /// A place in the answer and its value: status = finished.
    pub done: (String, String),
    pub failed: Option<(String, String)>,
    /// Where the reason lies.
    pub why: Option<String>,
    /// Seconds between two questions.
    pub every: f64,
}

/// What is wanted. What is not known is not sent.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ask { pub prompt: String, pub size: Option<[u32; 2]>, pub count: Option<u32>, pub seed: Option<u64>, pub seconds: Option<f64>, pub text: Option<String>, pub language: Option<String>, pub images: Vec<PathBuf> }

/// What Strobe fills in, between { and }. An image may also be image:2 or image:url, and only `ask` of `later` has an id.
pub const WORDS: [&str; 11] = ["prompt", "model", "key", "width", "height", "count", "seed", "seconds", "text", "language", "image"];

/// To connect, to send, to get an answer, and for any pause within one.
const PATIENCE: Duration = Duration::from_secs(60);
/// For a service that answers later, all in all.
const LATER: Duration = Duration::from_secs(600);
const MOST: u64 = 200 * 1024 * 1024;
/// So much is shown of an answer that nobody understands.
const SHOWN: usize = 200;
const HOPS: usize = 5;
const STOPPED: &str = "Stopped.";

/// Asks, waits and writes the files. `tell` is given what happens now, and answers false to stop.
pub fn send(entry: &Web, ask: &Ask, into: &Path, tell: &dyn Fn(&str) -> bool) -> Result<Vec<PathBuf>, String> { try_out(entry, ask, into, tell).0 }

/// The same, and the last answer of the service in words, for finding out where the result lies. Long values are cut in it.
pub fn try_out(entry: &Web, ask: &Ask, into: &Path, tell: &dyn Fn(&str) -> bool) -> (Result<Vec<PathBuf>, String>, Option<String>) {
    let mut talk = Talk::new(entry, tell);
    let done = talk.all(ask).and_then(|files| write(into, &files)).map_err(|e| hide(&e));
    (done, talk.answer.as_deref().map(hide))
}

// ---- what is sent ----

/// A part of a text: words as they stand, or something to fill in.
enum Part<'a> { Words(&'a str), Fill(&'a str) }

/// {prompt} and {image:2} are to be filled in. Any other { is only a {.
fn parts(text: &str) -> Vec<Part<'_>> {
    let (mut out, mut from, mut at) = (vec![], 0, 0);
    while let Some(open) = text[at..].find('{').map(|i| at + i) {
        at = open + 1;
        let Some(close) = text[at..].find('}').map(|i| at + i) else { break };
        let name = &text[at..close];
        let (word, more) = name.split_once(':').unwrap_or((name, "x"));
        if word.is_empty() || more.is_empty() || !word.chars().all(|c| c.is_ascii_lowercase() || c == '_') || !more.chars().all(|c| c.is_ascii_alphanumeric()) { continue }
        if open > from { out.push(Part::Words(&text[from..open])); }
        out.push(Part::Fill(name));
        (from, at) = (close + 1, close + 1);
    }
    if from < text.len() { out.push(Part::Words(&text[from..])); }
    out
}

/// The words between { and } that Strobe does not fill in.
pub fn unknown(text: &str, also: &[&str]) -> Vec<String> {
    parts(text).into_iter().filter_map(|p| match p { Part::Fill(n) => Some(n), Part::Words(_) => None }).filter(|n| {
        let image = n.strip_prefix("image:").is_some_and(|m| m == "url" || m.parse::<usize>().is_ok_and(|m| m > 0));
        !image && !WORDS.contains(n) && !also.contains(n)
    }).map(str::to_owned).collect()
}

/// Something that is filled in.
#[derive(Clone)]
enum Filled { Plain(Value), Picture(PathBuf) }

struct Words<'a> { entry: &'a Web, ask: &'a Ask, id: Option<String>, /// Whether the key may be there.
    trusted: bool }

impl Words<'_> {
    /// What stands for a word. None: it is not known in this request.
    fn get(&self, name: &str) -> Result<Option<Filled>, String> {
        let a = self.ask;
        let words = |t: &str| (!t.is_empty()).then(|| Value::from(t));
        let v = match name {
            "prompt" => words(&a.prompt),
            "model" => self.entry.model.as_deref().and_then(words),
            "key" => self.entry.key.as_ref().and_then(|k| k.1.as_ref()).filter(|_| self.trusted).map(|k| k.for_sending().into()),
            "width" => a.size.map(|s| s[0].into()),
            "height" => a.size.map(|s| s[1].into()),
            "count" => a.count.map(Value::from),
            "seed" => a.seed.map(Value::from),
            "seconds" => a.seconds.map(|s| if s.fract() == 0.0 { Value::from(s as i64) } else { s.into() }),
            "text" => a.text.as_deref().and_then(words),
            "language" => a.language.as_deref().and_then(words),
            "id" => self.id.clone().map(Value::from),
            "image" => return Ok(a.images.first().cloned().map(Filled::Picture)),
            "image:url" => match a.images.first() { Some(p) => Some(data_address(p)?.into()), None => None },
            n => return Ok(n.strip_prefix("image:").and_then(|n| a.images.get(n.parse::<usize>().ok()?.checked_sub(1)?)).cloned().map(Filled::Picture)),
        };
        Ok(v.map(Filled::Plain))
    }

    /// A text with everything filled in. None when something in it is not known.
    fn text(&self, text: &str, address: bool) -> Result<Option<String>, String> {
        let mut out = String::new();
        for p in parts(text) {
            match p {
                Part::Words(w) => out += w,
                Part::Fill(n) => {
                    let Some(f) = self.get(n)? else { return Ok(None) };
                    let words = match f { Filled::Plain(v) => plain(&v), Filled::Picture(p) => in_letters(&p)? };
                    // A number from a service is never more than one piece of an address.
                    out += &if address { encoded(&words, if n == "id" { "" } else { "/" }) } else { words };
                }
            }
        }
        Ok(Some(out))
    }

    /// A value of `send`. A text that is nothing but one word keeps the kind of what is filled in.
    fn value(&self, v: &Value) -> Result<Option<Filled>, String> {
        Ok(match v {
            Value::String(s) => match parts(s)[..] { [Part::Fill(n)] => self.get(n)?, _ => self.text(s, false)?.map(|t| Filled::Plain(t.into())) },
            Value::Array(a) => { let mut out = vec![]; for v in a { out.extend(self.json(v)?); } (a.is_empty() || !out.is_empty()).then(|| Filled::Plain(out.into())) }
            Value::Object(o) => { let mut out = Map::new(); for (n, v) in o { if let Some(v) = self.json(v)? { out.insert(n.clone(), v); } } (o.is_empty() || !out.is_empty()).then(|| Filled::Plain(out.into())) }
            v => Some(Filled::Plain(v.clone())),
        })
    }
    fn json(&self, v: &Value) -> Result<Option<Value>, String> {
        Ok(match self.value(v)? { Some(Filled::Picture(p)) => Some(in_letters(&p)?.into()), Some(Filled::Plain(v)) => Some(v), None => None })
    }

    fn headers(&self) -> Result<Vec<(String, String)>, String> {
        let usual = Map::from_iter([("Authorization".to_owned(), Value::from("Bearer {key}"))]);
        let mut out = vec![];
        for (n, v) in self.entry.headers.as_ref().unwrap_or(&usual) { if let Some(v) = self.text(&plain(v), false)? { out.push((n.clone(), v)); } }
        Ok(out)
    }
}

/// A single value as text, without quotes.
fn plain(v: &Value) -> String { match v { Value::String(s) => s.clone(), v => v.to_string() } }

fn load(p: &Path) -> Result<Vec<u8>, String> { std::fs::read(p).map_err(|e| format!("{} could not be read: {e}.", p.display())) }
fn in_letters(p: &Path) -> Result<String, String> { Ok(STANDARD.encode(load(p)?)) }
fn data_address(p: &Path) -> Result<String, String> { let b = load(p)?; Ok(format!("data:{};base64,{}", kind(&b).map_or("application/octet-stream", |k| k.1), STANDARD.encode(b))) }

/// Fields and files as a form, and what it is called.
fn form(fields: &[(String, Filled)]) -> Result<(String, Vec<u8>), String> {
    let mut parts = vec![];
    for (name, v) in fields {
        let name = name.replace(['"', '\r', '\n'], "_");
        match v {
            Filled::Picture(p) => {
                let bytes = load(p)?;
                let file = p.file_name().unwrap_or_default().to_string_lossy().replace(['"', '\r', '\n'], "_");
                parts.push((format!("Content-Disposition: form-data; name=\"{name}\"; filename=\"{file}\"\r\nContent-Type: {}", kind(&bytes).map_or("application/octet-stream", |k| k.1)), bytes));
            }
            Filled::Plain(v) => for v in match v { Value::Array(a) => a.as_slice(), v => std::slice::from_ref(v) } { parts.push((format!("Content-Disposition: form-data; name=\"{name}\""), plain(v).into_bytes())); },
        }
    }
    // It may be in none of them.
    let mut line = "strobe-form".to_owned();
    while parts.iter().any(|(_, b)| b.windows(line.len()).any(|w| w == line.as_bytes())) { line += &format!("-{}", std::time::UNIX_EPOCH.elapsed().map_or(0, |t| t.subsec_nanos())); }
    let mut out = vec![];
    for (head, bytes) in parts { out.extend(format!("--{line}\r\n{head}\r\n\r\n").bytes()); out.extend(bytes); out.extend(b"\r\n"); }
    out.extend(format!("--{line}--\r\n").bytes());
    Ok((format!("multipart/form-data; boundary={line}"), out))
}

// ---- the talk ----

/// Who an address belongs to: scheme, host and port.
fn home(address: &str) -> Option<(String, String, u16)> {
    let u: Uri = address.parse().ok()?;
    let scheme = u.scheme_str()?.to_ascii_lowercase();
    let usual = match scheme.as_str() { "http" => 80, "https" => 443, _ => return None };
    Some((scheme, u.host()?.to_ascii_lowercase(), u.port_u16().unwrap_or(usual)))
}
fn host(address: &str) -> String { home(address).map_or_else(|| "The service".into(), |h| h.1) }

/// What came back: whether it says that it is JSON, and its bytes.
struct Got { json: bool, bytes: Vec<u8> }

struct Talk<'a> { entry: &'a Web, tell: &'a dyn Fn(&str) -> bool, agent: Agent, /// Bytes that may still come.
    left: u64, answer: Option<String> }

impl<'a> Talk<'a> {
    fn new(entry: &'a Web, tell: &'a dyn Fn(&str) -> bool) -> Talk<'a> {
        let some = Some(PATIENCE);
        // Where one is sent on to is looked at here first: the key must not go along.
        let agent = Agent::config_builder().http_status_as_error(false).max_redirects(0).user_agent("strobe")
            .timeout_resolve(some).timeout_connect(some).timeout_send_request(some).timeout_send_body(some).timeout_recv_response(some).timeout_per_read(some).build().new_agent();
        Talk { entry, tell, agent, left: MOST, answer: None }
    }

    fn say(&self, words: &str) -> Result<(), String> { if (self.tell)(words) { Ok(()) } else { Err(STOPPED.into()) } }

    /// Everything, until the bytes of the files are there.
    fn all(&mut self, ask: &Ask) -> Result<Vec<Vec<u8>>, String> {
        let e = self.entry;
        if let Some((name, None)) = &e.key { return Err(format!("There is no key \"{name}\" yet. Put it in with: strobe settings set keys.{name} -")) }
        let mut words = Words { entry: e, ask, id: None, trusted: true };
        let url = address(&words, &e.url)?;
        let usual = serde_json::json!({ "model": "{model}", "prompt": "{prompt}" });
        let what = e.send.as_ref().unwrap_or(&usual);
        let (called, body) = match what {
            Value::Object(o) if e.form => { let mut fields = vec![]; for (n, v) in o { if let Some(v) = words.value(v)? { fields.push((n.clone(), v)); } } form(&fields)? }
            v => ("application/json".into(), words.json(v)?.unwrap_or_else(|| Map::new().into()).to_string().into_bytes()),
        };
        self.say(&format!("Asking {}.", host(&url)))?;
        let mut r = self.agent.post(&url).header("Content-Type", called);
        for (n, v) in words.headers()? { r = r.header(n, v); }
        let got = self.taken(r.send(&body[..]), &url)?;
        if let Some(to) = got.1 { return Err(format!("{} sends to another address: {to}. Put the right one into url.", host(&url))) }
        let mut got = got.0;
        if let Some(l) = &e.later { got = self.later(l, got, &mut words, &url)?; }
        self.results(&got, &url, &words)
    }

    /// Asks again and again until it is done.
    fn later(&mut self, l: &Later, first: Got, words: &mut Words, url: &str) -> Result<Got, String> {
        let first = json(&first).ok_or_else(|| strange("This is no JSON with a number to ask for later", &first.bytes))?;
        let id = one(&first, &l.id).filter(|v| !v.is_object() && !v.is_array()).ok_or_else(|| format!("The answer has nothing at {}, where the number should be. {}", l.id, holds(&first, false)))?;
        words.id = Some(plain(id));
        let mut ask = address(words, &l.ask)?;
        if home(&ask) != home(url) { words.trusted = false; ask = address(words, &l.ask)?; }
        let until = Instant::now() + LATER;
        loop {
            let next = Instant::now() + Duration::from_secs_f64(l.every.clamp(0.0, 600.0));
            loop {
                self.say(&format!("Waiting for {}.", host(url)))?;
                let now = Instant::now();
                if now >= until { return Err(format!("{} was not done after {} minutes.", host(url), LATER.as_secs() / 60)) }
                if now >= next { break }
                std::thread::sleep((next - now).min(Duration::from_millis(100)));
            }
            let got = self.fetch(&ask, url, words, "Waiting for")?;
            let Some(v) = json(&got) else { return Err(strange("This is no JSON that says how far it is", &got.bytes)) };
            let is = |(place, value): &(String, String)| one(&v, place).is_some_and(|v| plain(v) == *value);
            if l.failed.as_ref().is_some_and(is) {
                let why = l.why.as_ref().and_then(|w| one(&v, w)).filter(|w| !w.is_null()).map(plain);
                return Err(match why { Some(w) => format!("The service could not do it: {}", cut(&w)), None => "The service could not do it, and gave no reason.".into() })
            }
            if is(&l.done) { return Ok(got) }
        }
    }

    /// Gets something from an address. The key and the headers go along only to where `url` is, at every step of the way.
    fn fetch(&mut self, address: &str, url: &str, words: &Words, doing: &str) -> Result<Got, String> {
        let mut at = address.to_owned();
        for _ in 0..HOPS {
            let there = home(&at).ok_or_else(|| format!("{} is no web address.", cut(&at)))?;
            self.say(&format!("{doing} {}.", there.1))?;
            let mut r = self.agent.get(&at);
            if Some(there) == home(url) { for (n, v) in (Words { trusted: true, id: words.id.clone(), ..*words }).headers()? { r = r.header(n, v); } }
            match self.taken(r.call(), &at)? { (got, None) => return Ok(got), (_, Some(to)) => at = to }
        }
        Err(format!("{} sends from one address to the next without an end.", host(address)))
    }

    /// Reads an answer. The second is where it sends one on to.
    fn taken(&mut self, r: Result<Response<Body>, ureq::Error>, url: &str) -> Result<(Got, Option<String>), String> {
        let mut r = r.map_err(|e| failed(&e, url))?;
        let status = r.status().as_u16();
        let head = |n: &str| r.headers().get(n).and_then(|v| v.to_str().ok()).map(str::to_owned);
        if (300..400).contains(&status) && let Some(to) = head("location") { return Ok((Got { json: false, bytes: vec![] }, Some(further(url, &to)))) }
        let json = head("content-type").is_some_and(|t| t.to_ascii_lowercase().contains("json"));
        let mut bytes = vec![];
        let mut body = r.body_mut().as_reader();
        let mut piece = vec![0; 256 * 1024];
        loop {
            let n = body.read(&mut piece).map_err(|e| match e.get_ref().and_then(|e| e.downcast_ref::<ureq::Error>()) { Some(e) => failed(e, url), None => format!("The answer of {} broke off: {e}.", host(url)) })?;
            if n == 0 { break }
            self.left = self.left.checked_sub(n as u64).ok_or_else(|| format!("The answer is larger than {} MB.", MOST / 1024 / 1024))?;
            bytes.extend(&piece[..n]);
            self.say(&format!("Getting it from {}.", host(url)))?;
        }
        let got = Got { json, bytes };
        // A file that is fetched says nothing about where the result lies.
        if kind(&got.bytes).is_none() { self.answer = Some(shown(&got)); }
        if (200..300).contains(&status) { return Ok((got, None)) }
        Err(match (&self.entry.key, status) {
            (Some((name, _)), 401 | 403) => format!("The service refused the key \"{name}\"."),
            (None, 401 | 403) => format!("The service wants a key ({status}): {}", own_words(&got)),
            _ => format!("The service answered {status}: {}", own_words(&got)),
        })
    }

    /// The files in the last answer.
    fn results(&mut self, got: &Got, url: &str, words: &Words) -> Result<Vec<Vec<u8>>, String> {
        let file = |b: &[u8]| kind(b).is_some();
        let place = match self.entry.result.as_deref() {
            Some("body") => return if file(&got.bytes) { Ok(vec![got.bytes.clone()]) } else { Err(strange(NO_FILE, &got.bytes)) },
            None if file(&got.bytes) => return Ok(vec![got.bytes.clone()]),
            p => p,
        };
        let v = json(got).ok_or_else(|| strange(NO_FILE, &got.bytes))?;
        let Some(place) = place else { return Err(holds(&v, true)) };
        let found = all(&v, place);
        if found.is_empty() { return Err(format!("The answer has nothing at {place}. {}", holds(&v, true))) }
        let mut out = vec![];
        for f in found {
            let Value::String(text) = f else { return Err(format!("What stands at {place} is no text. {}", holds(&v, true))) };
            let text = text.trim();
            let bytes = if text.get(..5).is_some_and(|t| t.eq_ignore_ascii_case("data:")) { from_data(text) }
                else if home(text).is_some() { Some(self.fetch(text, url, words, "Getting it from")?.bytes) }
                else { from_letters(text) };
            out.push(bytes.filter(|b| file(b)).ok_or_else(|| strange(NO_FILE, text.as_bytes()))?);
        }
        Ok(out)
    }
}

const NO_FILE: &str = "This is no picture, video or sound that Strobe knows";

/// An address with everything filled in.
fn address(words: &Words, text: &str) -> Result<String, String> {
    let full = words.text(text, true)?.ok_or_else(|| {
        let missing: Vec<String> = parts(text).iter().filter_map(|p| match p { Part::Fill(n) if !matches!(words.get(n), Ok(Some(_))) => Some(format!("{{{n}}}")), _ => None }).collect();
        format!("The address needs {}, which is not known here.", missing.join(" and "))
    })?;
    if home(&full).is_none() { return Err(format!("{text} is no web address. One begins with https:// or http://.")) }
    Ok(full)
}

/// Where a `location` leads, seen from the address that said it.
fn further(from: &str, to: &str) -> String {
    if to.contains("://") { return to.into() }
    let (scheme, rest) = from.split_once("://").unwrap_or(("https", from));
    if let Some(other) = to.strip_prefix("//") { return format!("{scheme}://{other}") }
    let rest = rest.split(['?', '#']).next().unwrap_or(rest);
    let (authority, path) = rest.split_once('/').unwrap_or((rest, ""));
    if to.starts_with('/') { format!("{scheme}://{authority}{to}") } else { format!("{scheme}://{authority}/{}{to}", path.rsplit_once('/').map_or(String::new(), |(dir, _)| format!("{dir}/"))) }
}

fn failed(e: &ureq::Error, url: &str) -> String {
    let host = host(url);
    match e {
        ureq::Error::Timeout(_) => format!("{host} did not answer within {} seconds.", PATIENCE.as_secs()),
        ureq::Error::HostNotFound => format!("There is no {host} on the network. Look at the address, and whether this computer is online."),
        ureq::Error::ConnectionFailed => format!("{host} cannot be reached."),
        e => format!("{host} cannot be reached: {e}."),
    }
}

// ---- reading an answer ----

fn json(got: &Got) -> Option<Value> {
    if kind(&got.bytes).is_some() { return None }
    serde_json::from_slice(&got.bytes).ok().filter(|v: &Value| got.json || v.is_object() || v.is_array())
}

/// What lies at a place such as data.*.b64_json, in order.
fn all<'v>(v: &'v Value, place: &str) -> Vec<&'v Value> {
    place.split('.').fold(vec![v], |now, step| now.into_iter().flat_map(|v| match (v, step) {
        (Value::Array(a), "*") => a.iter().collect(),
        (Value::Object(o), "*") => o.values().collect(),
        (Value::Array(a), n) => n.parse::<usize>().ok().and_then(|n| a.get(n)).into_iter().collect(),
        (v, n) => v.get(n).into_iter().collect::<Vec<_>>(),
    }).collect())
}
fn one<'v>(v: &'v Value, place: &str) -> Option<&'v Value> { all(v, place).into_iter().next() }

/// What an answer holds, so that the line for `result` can be written.
fn holds(v: &Value, advise: bool) -> String {
    let is = |v: &Value| match v { Value::String(_) => "text".into(), Value::Number(_) => "a number".into(), Value::Bool(_) => "yes or no".into(), Value::Null => "nothing".into(), Value::Array(a) => format!("a list of {}", a.len()), Value::Object(_) => "a section".into() };
    if advise && let Some(path) = likely(v) {
        // data, a list of 1, with b64_json (text)
        let (mut now, mut says) = (v, vec![]);
        for step in &path {
            if step == "*" { now = &now[0]; continue }
            now = &now[step.as_str()];
            says.push(match now { Value::Array(a) => format!("{step}, a list of {}", a.len()), Value::Object(_) => step.clone(), v => format!("{step} ({})", is(v)) });
        }
        let says = if says.is_empty() { "text".into() } else { says.join(", with ") };
        let says = match v { Value::Array(a) => format!("is a list of {}, with {says}", a.len()), _ => format!("has {says}") };
        return format!("The answer {says}. Add result: {}", path.join("."))
    }
    match v {
        Value::Object(o) if !o.is_empty() => format!("It has {}.{}", o.iter().take(12).map(|(n, v)| format!("{n} ({})", is(v))).collect::<Vec<_>>().join(", "), if advise { " None of it looks like a file. If the service answers with a number first, it needs later." } else { "" }),
        Value::Array(a) => format!("It is a list of {}.", a.len()),
        v => format!("It is only {}: {}", is(v), cut(&plain(v))),
    }
}

/// The place of the first text that is a file, or leads to one.
fn likely(v: &Value) -> Option<Vec<String>> {
    fn walk(v: &Value, path: &mut Vec<String>, sure: bool) -> bool {
        let mut inside = |step: String, v: &Value| { path.push(step); if walk(v, path, sure) { true } else { path.pop(); false } };
        match v {
            Value::Object(o) => o.iter().any(|(n, v)| inside(n.clone(), v)),
            Value::Array(a) => a.first().is_some_and(|v| inside("*".into(), v)),
            Value::String(s) if sure => s.starts_with("data:") || from_letters(s.trim()).is_some_and(|b| kind(&b).is_some()),
            Value::String(s) => home(s).is_some(),
            _ => false,
        }
    }
    [true, false].into_iter().find_map(|sure| { let mut path = vec![]; walk(v, &mut path, sure).then_some(path) })
}

/// The service's own words about what is wrong.
fn own_words(got: &Got) -> String {
    let v = json(got);
    let says = v.as_ref().and_then(|v| ["error.message", "message", "detail", "error", "errors.0.message", "title"].iter().find_map(|p| one(v, p).and_then(Value::as_str)));
    match says { Some(s) => cut(s), None if got.bytes.is_empty() => "nothing more.".into(), None => beginning(&got.bytes) }
}

fn strange(says: &str, bytes: &[u8]) -> String { if bytes.is_empty() { format!("{says}. It is empty.") } else { format!("{says}. It begins: {}", beginning(bytes)) } }
fn beginning(bytes: &[u8]) -> String { cut(&String::from_utf8_lossy(&bytes[..bytes.len().min(SHOWN * 64)])) }
/// The first letters, in one line. Keys go before anything is cut, or half of one would stay.
fn cut(text: &str) -> String {
    let text = hide(text).split_whitespace().collect::<Vec<_>>().join(" ");
    let clean = |c: char| if c.is_control() { '\u{fffd}' } else { c };
    if text.chars().count() > SHOWN { text.chars().take(SHOWN).map(clean).chain(['…']).collect() } else { text.chars().map(clean).collect() }
}

/// A whole answer for people to read: long texts in it are cut.
fn shown(got: &Got) -> String {
    fn short(v: &mut Value) {
        match v {
            Value::String(s) => { let n = s.chars().count(); if n > SHOWN { *s = format!("{}… ({n} letters)", hide(s).chars().take(60).collect::<String>()); } }
            Value::Array(a) => a.iter_mut().for_each(short),
            Value::Object(o) => o.values_mut().for_each(short),
            _ => {}
        }
    }
    match json(got) { Some(mut v) => { short(&mut v); serde_json::to_string_pretty(&v).unwrap_or_default() } None => beginning(&got.bytes) }
}

// ---- files ----

/// The ending and the kind of a file, by its first bytes. What a service says about it does not count.
pub fn kind(b: &[u8]) -> Option<(&'static str, &'static str)> {
    let at = |i: usize, w: &[u8]| b.get(i..i + w.len()) == Some(w);
    Some(if at(0, b"\x89PNG\r\n\x1a\n") { ("png", "image/png") }
        else if at(0, b"\xff\xd8\xff") { ("jpg", "image/jpeg") }
        else if at(0, b"RIFF") && at(8, b"WEBP") { ("webp", "image/webp") }
        else if at(0, b"GIF87a") || at(0, b"GIF89a") { ("gif", "image/gif") }
        else if at(4, b"ftyp") { ("mp4", "video/mp4") }
        else if at(0, b"\x1a\x45\xdf\xa3") { ("webm", "video/webm") }
        else if at(0, b"RIFF") && at(8, b"WAVE") { ("wav", "audio/wav") }
        else if at(0, b"OggS") { ("ogg", "audio/ogg") }
        else if at(0, b"fLaC") { ("flac", "audio/flac") }
        // Without a tag before it, a frame: its mark, then a layer, a rate and a speed that there are.
        else if at(0, b"ID3") || (b.len() > 3 && b[0] == 0xff && b[1] & 0xe0 == 0xe0 && b[1] & 0x18 != 0x08 && b[1] & 0x06 == 0x02 && b[2] & 0xf0 != 0xf0 && b[2] & 0x0c != 0x0c) { ("mp3", "audio/mpeg") }
        else { return None })
}

/// Bytes written as letters, in either alphabet, with or without an end.
fn from_letters(text: &str) -> Option<Vec<u8>> {
    let how = GeneralPurposeConfig::new().with_decode_padding_mode(DecodePaddingMode::Indifferent);
    let text: String = text.chars().filter(|c| !c.is_ascii_whitespace()).collect();
    let alphabet = if text.contains(['-', '_']) { alphabet::URL_SAFE } else { alphabet::STANDARD };
    GeneralPurpose::new(&alphabet, how).decode(text).ok()
}
fn from_data(address: &str) -> Option<Vec<u8>> { let (head, data) = address.split_once(',')?; if head.to_ascii_lowercase().ends_with(";base64") { from_letters(data) } else { None } }

/// Writes them all, each with a name that is free.
fn write(into: &Path, files: &[Vec<u8>]) -> Result<Vec<PathBuf>, String> {
    let why = |e: std::io::Error| format!("The result could not be written into {}: {e}.", into.display());
    std::fs::create_dir_all(into).map_err(why)?;
    let (mut out, mut n) = (vec![], 0);
    for b in files {
        let ending = kind(b).map_or("bin", |k| k.0);
        loop {
            n += 1;
            let path = into.join(format!("{n}.{ending}"));
            match std::fs::OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(mut f) => { f.write_all(b).map_err(why)?; out.push(path); break }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(why(e)),
            }
        }
    }
    Ok(out)
}
