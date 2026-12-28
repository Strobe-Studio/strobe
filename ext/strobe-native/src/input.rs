//! What the window hears from the mouse, fingers and keys, until the game's next step takes it.
use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};
use strobe_game::{Finger, Input, Key};

/// One thing that happened, as the window tells it.
#[derive(Clone, Debug, serde::Deserialize)]
#[serde(tag = "do", rename_all = "lowercase", deny_unknown_fields)]
pub enum What {
    Pointer(Point),
    /// "code" is the place on the keyboard as browsers name it, "key" what the layout has there, and "typed" the letter
    /// that this types, if any.
    Key { code: String, key: String, #[serde(default)] typed: String, down: bool },
    /// Turned by so many notches: down is above 0.
    Wheel { by: f32 },
    /// The game does not hear the keys any more.
    Leave,
}

/// The mouse, which is number 0, or a finger. Places are parts of the view: 0 is its left or upper edge, 1 the other.
#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Point { id: u32, x: f32, y: f32, down: bool, here: bool, #[serde(default)] touch: bool,
    /// It only moved, so a later move may take its place.
    #[serde(skip)] moved: bool }

#[derive(Debug)]
enum Event { Point(Point), Key(Key, bool), Typed(String) }

/// Some systems tell a held key that repeats itself as let go and pressed again in the same moment (Linux with an input
/// method such as fcitx). No finger is that quick, so a press within BLINK takes the letting go back. Nothing repeats
/// before it was held for a while, so a key that was only tapped is let go at once.
const BLINK: Duration = Duration::from_millis(10);
const TAP: Duration = Duration::from_millis(100);

struct Held { key: Key, since: Instant, /** Let go then, if no press follows at once. */ loose: Option<Instant> }

#[derive(Default)]
pub struct Waiting { list: VecDeque<Event>, held: Vec<Held>, down: HashMap<u32, bool>, wheel: f32 }

impl Waiting {
    /// Takes in what happened. While the game stands still for a mistake, "still", nothing new is pressed.
    pub fn add(&mut self, what: What, still: bool) { self.add_at(what, still, Instant::now()) }

    fn add_at(&mut self, what: What, still: bool, now: Instant) {
        self.settle(now);
        match what {
            What::Pointer(mut p) => {
                let was = self.down.get(&p.id).copied().unwrap_or(false);
                p.down &= was || !still;
                p.moved = p.down == was;
                if p.touch && !p.down { self.down.remove(&p.id); } else { self.down.insert(p.id, p.down); }
                if let Some(Event::Point(last)) = self.list.back_mut() && last.id == p.id && last.moved && p.moved { *last = p; } else { self.list.push_back(Event::Point(p)); }
            }
            What::Key { code, key, typed, down } => {
                if let Some(k) = place(&code, &key) {
                    match self.held.iter_mut().find(|h| h.key == k) {
                        Some(h) if down => h.loose = None,
                        Some(h) => {
                            h.loose.get_or_insert(now);
                            if now - h.since < TAP { self.let_go(|h| h.key == k); }
                        }
                        None if down && !still => { self.held.push(Held { key: k, since: now, loose: None }); self.list.push_back(Event::Key(k, true)); }
                        None => {}
                    }
                }
                if down && !still && !typed.is_empty() { self.list.push_back(Event::Typed(typed)); }
            }
            What::Wheel { by } => if !still { self.wheel += by; }
            What::Leave => self.let_go(|_| true),
        }
    }

    fn let_go(&mut self, which: impl Fn(&Held) -> bool) {
        self.list.extend(self.held.extract_if(.., |h| which(h)).map(|h| Event::Key(h.key, false)));
    }
    /// No press followed: these keys are really let go.
    fn settle(&mut self, now: Instant) { self.let_go(|h| h.loose.is_some_and(|at| now - at >= BLINK)) }

    /// Everything for one step, with places in the scene, which lies in the middle of the view as large as it fits.
    /// A key that is pressed again after it was let go waits for the step after, so the order stays clear.
    pub fn take(&mut self, view: (u32, u32), scene: [f32; 2]) -> Input { self.take_at(view, scene, Instant::now()) }

    fn take_at(&mut self, view: (u32, u32), scene: [f32; 2], now: Instant) -> Input {
        self.settle(now);
        let (w, h) = (view.0 as f32, view.1 as f32);
        let scale = (w / scene[0]).min(h / scene[1]).max(f32::MIN_POSITIVE);
        let mut out = Input { wheel: std::mem::take(&mut self.wheel), ..Input::default() };
        while let Some(event) = self.list.pop_front() {
            match event {
                Event::Point(p) => out.fingers.push(Finger { id: p.id, down: p.down, touch: p.touch, here: p.here,
                    x: (p.x * w - (w - scene[0] * scale) / 2.0) / scale, y: (p.y * h - (h - scene[1] * scale) / 2.0) / scale }),
                Event::Key(k, true) if out.keys_up.contains(&k) => { self.list.push_front(Event::Key(k, true)); break }
                Event::Key(k, true) => out.keys_down.push(k),
                Event::Key(k, false) => out.keys_up.push(k),
                Event::Typed(t) => out.typed.push_str(&t),
            }
        }
        out
    }
}

/// The key at a place on the keyboard. Where the system does not say the place, the layout's letter has to do.
fn place(code: &str, key: &str) -> Option<Key> {
    let name = if code.is_empty() { key } else { code };
    let word = match name {
        " " => "space",
        "NumpadEnter" => "enter",
        "Control" => "ctrl",
        _ => name.strip_prefix("Key").or(name.strip_prefix("Digit")).or(name.strip_prefix("Arrow")).unwrap_or(name),
    };
    let word = word.strip_suffix("Left").or(word.strip_suffix("Right")).filter(|w| !w.is_empty()).unwrap_or(word).to_lowercase();
    Key::parse(if word == "control" { "ctrl" } else { &word })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tell(w: &mut Waiting, text: &str) { w.add(serde_json::from_str(text).unwrap(), false) }
    fn key(w: &mut Waiting, code: &str, down: bool) { w.add(What::Key { code: code.into(), key: String::new(), typed: String::new(), down }, false) }
    fn take(w: &mut Waiting) -> Input { w.take((800, 600), [400.0, 200.0]) }

    #[test]
    fn places_on_the_keyboard_have_their_words() {
        for (code, word) in [("KeyA", "a"), ("Digit7", "7"), ("ArrowLeft", "left"), ("ArrowRight", "right"), ("ShiftLeft", "shift"), ("ControlRight", "ctrl"), ("AltLeft", "alt"), ("Space", "space"), ("Escape", "escape"), ("Enter", "enter"), ("NumpadEnter", "enter"), ("Tab", "tab"), ("Backspace", "backspace")] {
            assert_eq!(place(code, "?").map(Key::word), Some(word), "{code}");
        }
        for (key, word) in [("a", "a"), ("Q", "q"), (" ", "space"), ("ArrowUp", "up"), ("Control", "ctrl"), ("Shift", "shift"), ("5", "5")] { assert_eq!(place("", key).map(Key::word), Some(word), "{key}"); }
        assert_eq!((place("F5", "F5"), place("BracketLeft", "["), place("", "é")), (None, None, None));
    }

    #[test]
    fn quick_keys_are_not_lost_and_leaving_lets_go() {
        let mut w = Waiting::default();
        tell(&mut w, r#"{"do":"key","code":"KeyQ","key":"a","typed":"a","down":true}"#);
        // A key that repeats itself is held, and types on.
        tell(&mut w, r#"{"do":"key","code":"KeyQ","key":"a","typed":"a","down":true}"#);
        for down in [false, true] { key(&mut w, "KeyQ", down); }
        key(&mut w, "Space", true);
        let i = take(&mut w);
        assert_eq!((i.keys_down, i.keys_up, i.typed.as_str()), (vec![Key::Q], vec![Key::Q], "aa"));
        let i = take(&mut w);
        assert_eq!((i.keys_down, i.keys_up), (vec![Key::Q, Key::Space], vec![]));
        tell(&mut w, r#"{"do":"leave"}"#);
        key(&mut w, "Space", false);
        assert_eq!(take(&mut w).keys_up, [Key::Q, Key::Space]);
        // While the game stands for a mistake nothing is pressed, but what is held can be let go.
        key(&mut w, "KeyA", true);
        w.add(What::Key { code: "KeyB".into(), key: "b".into(), typed: "b".into(), down: true }, true);
        w.add(What::Key { code: "KeyA".into(), key: "a".into(), typed: String::new(), down: false }, true);
        let i = take(&mut w);
        assert_eq!((i.keys_down, i.keys_up, i.typed.as_str()), (vec![Key::A], vec![Key::A], ""));
    }

    #[test]
    fn a_held_key_that_is_told_as_let_go_and_pressed_stays_down() {
        let (mut w, start) = (Waiting::default(), Instant::now());
        let at = |ms: u64| start + Duration::from_millis(ms);
        let key = |w: &mut Waiting, down: bool, ms: u64| w.add_at(What::Key { code: "ArrowRight".into(), key: String::new(), typed: String::new(), down }, false, at(ms));
        let take = |w: &mut Waiting, ms: u64| { let i = w.take_at((800, 600), [400.0, 200.0], at(ms)); (i.keys_down, i.keys_up) };
        key(&mut w, true, 0);
        assert_eq!(take(&mut w, 1), (vec![Key::Right], vec![]));
        for ms in (250..1000).step_by(25) {
            key(&mut w, false, ms);
            // Even when a step comes in between.
            assert_eq!(take(&mut w, ms), (vec![], vec![]), "{ms}");
            key(&mut w, true, ms + 1);
            assert_eq!(take(&mut w, ms + 16), (vec![], vec![]), "{ms}");
        }
        // Really let go, it is told with the next step, and a new press counts.
        key(&mut w, false, 1000);
        assert_eq!(take(&mut w, 1004), (vec![], vec![]));
        assert_eq!(take(&mut w, 1020), (vec![], vec![Key::Right]));
        key(&mut w, true, 1100);
        // A tap ends at once.
        key(&mut w, false, 1150);
        assert_eq!(take(&mut w, 1151), (vec![Key::Right], vec![Key::Right]));
        // Pressed again after a real pause, with no step in between, both are told.
        key(&mut w, true, 2000);
        assert_eq!(take(&mut w, 2001), (vec![Key::Right], vec![]));
        key(&mut w, false, 2200);
        key(&mut w, true, 2230);
        assert_eq!(take(&mut w, 2231), (vec![], vec![Key::Right]));
        assert_eq!(take(&mut w, 2247), (vec![Key::Right], vec![]));
        // Leaving lets go at once.
        key(&mut w, false, 2500);
        tell(&mut w, r#"{"do":"leave"}"#);
        assert_eq!(take(&mut w, 2501), (vec![], vec![Key::Right]));
    }

    #[test]
    fn places_leave_out_the_bars_and_presses_stay_in_order() {
        let mut w = Waiting::default();
        // The scene is 800 by 400 in a view of 800 by 600, with 100 above it.
        for (x, y, down) in [(0.1, 0.5, false), (0.5, 0.5, false), (0.5, 0.5, true), (0.75, 0.5, true), (1.0, 1.0, true), (1.0, 1.0, false)] {
            tell(&mut w, &format!(r#"{{"do":"pointer","id":0,"x":{x},"y":{y},"down":{down},"here":true}}"#));
        }
        let at: Vec<_> = take(&mut w).fingers.iter().map(|f| (f.x, f.y, f.down)).collect();
        // Moves that follow each other are one.
        assert_eq!(at, [(200.0, 100.0, false), (200.0, 100.0, true), (400.0, 250.0, true), (400.0, 250.0, false)]);
        w.add(serde_json::from_str(r#"{"do":"pointer","id":0,"x":0,"y":0,"down":true,"here":true}"#).unwrap(), true);
        assert!(!take(&mut w).fingers[0].down);
    }

    #[test]
    fn the_wheel_adds_up_until_a_step_takes_it() {
        let mut w = Waiting::default();
        for by in [1.0, 0.5, -0.25] { tell(&mut w, &format!(r#"{{"do":"wheel","by":{by}}}"#)); }
        w.add(What::Wheel { by: 5.0 }, true);
        assert_eq!((take(&mut w).wheel, take(&mut w).wheel), (1.25, 0.0));
    }
}
