//! strobe: the command line. What it can do stands in tools.rs and words.rs.
fn main() { std::process::exit(strobe_cli::shell::main(std::env::args().skip(1).collect())) }
