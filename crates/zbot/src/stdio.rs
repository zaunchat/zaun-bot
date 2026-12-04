//! Printing that never panics. `println!` panics when the reader has gone, as in
//! `zbot inspect bot.zbot | head -1`; these return or ignore the error instead, so zbot stops
//! printing and exits with the code it already chose.

use std::io::{self, Write as _};

/// Prints a line to stdout. False when stdout is closed (or failed): print nothing more there.
pub fn out(line: &str) -> bool {
    writeln!(io::stdout().lock(), "{line}").is_ok()
}

/// Prints a line to stderr. A closed stderr is ignored: there is nowhere left to report it.
pub fn err(line: &str) {
    let _ = writeln!(io::stderr().lock(), "{line}");
}
