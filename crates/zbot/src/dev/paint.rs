//! ANSI styling for the console, hand-written (no dependency).

/// ANSI styling, or none (not a terminal, or `NO_COLOR`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Paint(pub bool);

impl Paint {
    fn wrap(self, code: &str, s: &str) -> String {
        if self.0 {
            format!("\x1b[{code}m{s}\x1b[0m")
        } else {
            s.to_owned()
        }
    }
    /// Log lines and minor events.
    pub fn dim(self, s: &str) -> String {
        self.wrap("2", s)
    }
    /// Titles and names.
    pub fn bold(self, s: &str) -> String {
        self.wrap("1", s)
    }
    /// Buttons and embeds.
    pub fn accent(self, s: &str) -> String {
        self.wrap("36", s)
    }
    /// Errors and crashes.
    pub fn red(self, s: &str) -> String {
        self.wrap("31", s)
    }
    /// Success.
    pub fn green(self, s: &str) -> String {
        self.wrap("32", s)
    }
}
