//! Trying a model behind a web address from the Preferences page, and for tests a service to try it with.
use crate::memory;
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicU64, Ordering::SeqCst};
use strobe_core::models::{self, Model};
use strobe_core::web;

/// The number of the last try that began, and of the last that was stopped.
static LAST: AtomicU64 = AtomicU64::new(0);
static STOPPED: AtomicU64 = AtomicU64::new(0);

/// Asks for one small thing, beside the window. The answer is { files, error, answer }.
pub async fn tried(slot: String, name: String) -> String {
    let number = LAST.fetch_add(1, SeqCst) + 1;
    let (model, home) = memory::with(|s| (models::entry(s, &slot, &name), s.home().clone()));
    let error = |says: &str| json!({ "files": [], "error": says, "answer": null });
    let entry = match model { Ok(Model::Web(w)) => w, Ok(_) => return error("Only a model behind a web address can be tried yet.").to_string(), Err(says) => return error(&says).to_string() };
    let work = move || {
        let (made, answer) = web::try_out(&entry, &models::sample(&slot), &models::tries(&home), &|_| STOPPED.load(SeqCst) < number);
        let (files, error) = match made { Ok(f) => (f, None), Err(e) => (vec![], Some(e)) };
        json!({ "files": files, "error": error, "answer": answer })
    };
    crate::door::beside(work).await.unwrap_or_else(|| error("The try ended by itself.")).to_string()
}

/// Stops the tries that run now.
pub fn stop() { STOPPED.store(LAST.load(SeqCst), SeqCst); }

/// For tests: a service on this computer. Under /ball it gives a picture, and anywhere else it fails and says the key in
/// its reason. The answer is its address.
pub fn serve() -> Result<String, String> {
    if !memory::testing() { return Err("This is only for tests.".into()) }
    let l = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let at = l.local_addr().map_err(|e| e.to_string())?;
    std::thread::spawn(move || for mut s in l.incoming().flatten() {
        let (mut text, mut piece) = (String::new(), [0; 4096]);
        while !(text.contains("\r\n\r\n") && text.contains("ground\"}")) && let Ok(n @ 1..) = s.read(&mut piece) { text += &String::from_utf8_lossy(&piece[..n]); }
        let (status, body): (u16, Value) = if text.starts_with("POST /ball") { (200, json!({ "data": [{ "b64_json": BALL }] })) } else {
            (400, json!({ "error": { "message": format!("Nothing is made here for {}", text.lines().find_map(|l| l.to_ascii_lowercase().starts_with("authorization").then(|| l.to_owned())).unwrap_or_default()) } }))
        };
        let body = body.to_string();
        let _ = write!(s, "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
    });
    Ok(format!("http://{at}"))
}

/// A red ball on a white ground, 96 by 96.
const BALL: &str = "iVBORw0KGgoAAAANSUhEUgAAAGAAAABgCAIAAABt+uBvAAABL0lEQVR42u3c2RWDMAwEQJWU/qtJJ6SDHCDLSJl9FGDPH6BVHPI2gQAQIECAAAECBEgAARoH9Hw8Pj5/B/QNyn2wooXLRqloR1PMFE1pypiiNU0BUwygWcoUk3RWGMUwnXSjmKeTaxQjdRKNYqpOllEM1kkxitk6141ivM5Fo/gHnStGgBYAddQ5bQQoG6ivzjkjQKlA3XVOGAHKA5qh86sRIEA1QJN0fjICBAjQfqB5Ot8bAQIECBAgQIAAAQIECNAuIC+rgAAB2gzkoz0gQKuB/HoGZPzFfNB+ICN4gIwBA9oPpIqgzKIOVQN0KNT1NUq5mlJvFdChFt7FKPdGVlOUA+1iWnQR63G2Aq1mKji8FV23AUqRqj+tNYH3Brp/AAECBAgQIECAAAkgQAvyAiAbB0X8zHjtAAAAAElFTkSuQmCC";
