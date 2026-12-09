//! Printing that never panics. `println!` panics when the reader has gone, as in
//! `zbot inspect bot.zbot | head -1`; here a closed pipe ends the output quietly and zbot exits
//! with the code it already chose. Any other failure (a full disk behind `> file`) is a file
//! error: zbot says so on stderr and exits 2.

use std::io::{self, ErrorKind, Write as _};

/// Prints a line to stdout. False when the reader has gone: print nothing more there.
pub fn out(line: &str) -> bool {
    match writeln!(io::stdout().lock(), "{line}") {
        Ok(()) => true,
        Err(e) if e.kind() == ErrorKind::BrokenPipe => false,
        Err(e) => {
            err(&format!("zbot: cannot write to stdout: {e}"));
            std::process::exit(2)
        }
    }
}

/// Prints a line to stderr. A failing stderr is ignored: there is nowhere left to report it.
pub fn err(line: &str) {
    let _ = writeln!(io::stderr().lock(), "{line}");
}
