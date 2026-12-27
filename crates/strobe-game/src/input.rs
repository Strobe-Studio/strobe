//! What came in from the mouse, fingers, keys and gamepads.
use crate::words::hint;

/// Everything that came in since the last step.
#[derive(Clone, Debug, Default)]
pub struct Input {
    /// In the order it happened: one finger may be here several times. One that did nothing may be left out.
    pub fingers: Vec<Finger>,
    /// A key that is in both went down first.
    pub keys_down: Vec<Key>, pub keys_up: Vec<Key>, pub typed: String,
    /// How far the wheel was turned, in notches: down is above 0.
    pub wheel: f32,
    pub pads: Vec<Pad> }

/// The mouse is finger 0. Places are in the scene's coordinates.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Finger { pub id: u32, pub x: f32, pub y: f32, pub down: bool,
    /// A finger on glass, which is nowhere once it is lifted.
    pub touch: bool,
    /// The mouse is over the game.
    pub here: bool }

/// A gamepad as it is now.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pad {
    /// One bit for each of BUTTONS, the first one lowest.
    pub buttons: u32,
    /// The sticks, from -1 to 1: right and down are above 0.
    pub left: [f32; 2], pub right: [f32; 2] }

impl Pad {
    pub const BUTTONS: [&'static str; 14] = ["a", "b", "x", "y", "l", "r", "l2", "r2", "select", "start", "up", "down", "left", "right"];
}

macro_rules! keys { ($($key:ident $word:literal),* $(,)?) => {
    /// A place on the keyboard, the same on every layout.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    pub enum Key { $($key),* }
    impl Key {
        pub const ALL: &'static [Key] = &[$(Key::$key),*];
        /// As people write it.
        pub fn word(self) -> &'static str { match self { $(Key::$key => $word),* } }
        pub fn parse(word: &str) -> Option<Key> { match word { $($word => Some(Key::$key),)* _ => None } }
    }
} }
keys! {
    A "a", B "b", C "c", D "d", E "e", F "f", G "g", H "h", I "i", J "j", K "k", L "l", M "m",
    N "n", O "o", P "p", Q "q", R "r", S "s", T "t", U "u", V "v", W "w", X "x", Y "y", Z "z",
    N0 "0", N1 "1", N2 "2", N3 "3", N4 "4", N5 "5", N6 "6", N7 "7", N8 "8", N9 "9",
    Left "left", Right "right", Up "up", Down "down", Space "space", Enter "enter", Escape "escape",
    Shift "shift", Ctrl "ctrl", Alt "alt", Tab "tab", Backspace "backspace",
}

impl Key {
    /// What to say of a key that is not there. Names from browsers, such as ArrowLeft, lead to ours.
    pub(crate) fn missing(name: &str) -> String {
        let low = name.to_lowercase();
        let bare = ["arrow", "key", "digit"].iter().find_map(|p| low.strip_prefix(p)).unwrap_or(&low);
        let bare = match bare { " " => "space", "control" => "ctrl", "esc" => "escape", "return" => "enter", b => b };
        let side = ["left", "right"].iter().find_map(|s| bare.strip_suffix(s)).map(|b| if b == "control" { "ctrl" } else { b });
        let meant = Key::parse(bare).or(side.and_then(Key::parse)).map(|k| format!(" Did you mean {}?", k.word()));
        format!("There is no key {name}.{}", meant.unwrap_or_else(|| hint(name, Key::ALL.iter().map(|k| k.word()))))
    }
}
