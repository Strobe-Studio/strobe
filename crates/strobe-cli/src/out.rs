//! What the command says. All of it goes through here, so that it ends quietly when nobody reads on: `strobe files | head -1`.
use std::io::{ErrorKind, Write};

/// Prints an answer. It ends with a line end, whether the text has one or not.
pub fn print(text: &str) {
    let mut out = std::io::stdout().lock();
    let done = out.write_all(text.as_bytes()).and_then(|()| if text.ends_with('\n') { Ok(()) } else { out.write_all(b"\n") }).and_then(|()| out.flush());
    match done {
        Ok(()) => {}
        // The reader has what it wanted.
        Err(e) if e.kind() == ErrorKind::BrokenPipe => std::process::exit(0),
        Err(e) => { complain(&format!("The answer could not be written: {e}")); std::process::exit(1) }
    }
}

/// Says what is wrong, beside the answers.
pub fn complain(text: &str) { let _ = writeln!(std::io::stderr(), "{text}"); }

macro_rules! say { ($($t:tt)*) => { $crate::out::print(&format!($($t)*)) } }
macro_rules! complain { ($($t:tt)*) => { $crate::out::complain(&format!($($t)*)) } }
