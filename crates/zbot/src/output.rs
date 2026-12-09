//! How commands report: findings with a stable code and a hint, exit codes, and
//! `--format json`.
//!
//! Exit codes: 0 when nothing blocks, 1 when a check refused (one or more error findings),
//! 2 for a usage or file error. Findings print to stderr as
//! `error[E-CODE] <file>: <message>` and an indented `hint:` line, coloured only on a
//! terminal and when `NO_COLOR` is unset.

use std::io::IsTerminal as _;
use std::process::ExitCode;

use serde_json::{Map, Value, json};

pub use crate::cli::{Format, OutputArgs};
use crate::stdio;
use zaun_registry::{Diagnostic, Severity};

/// What a command did: lines for people, fields for `--format json`, and findings.
#[derive(Default)]
pub struct Report {
    lines: Vec<String>,
    data: Map<String, Value>,
    diagnostics: Vec<Diagnostic>,
}

impl Report {
    /// Adds a line of plain-words output.
    pub fn line(&mut self, text: impl Into<String>) {
        self.lines.push(text.into());
    }

    /// Sets a field of the JSON report.
    pub fn set(&mut self, key: &str, value: impl Into<Value>) {
        self.data.insert(key.to_owned(), value.into());
    }

    /// Adds findings.
    pub fn extend(&mut self, diagnostics: impl IntoIterator<Item = Diagnostic>) {
        self.diagnostics.extend(diagnostics);
    }

    /// Whether any finding blocks.
    pub fn refused(&self) -> bool {
        self.diagnostics
            .iter()
            .any(|d| d.severity == Severity::Error)
    }
}

/// Why a command stopped.
pub enum Failure {
    /// A usage or file error (exit 2).
    Usage(String),
    /// A check refused (exit 1).
    Refused(Vec<Diagnostic>),
}

impl std::fmt::Display for Failure {
    /// One line per problem, for callers that show a plain message (`zbot dev`).
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Usage(text) => f.write_str(text),
            Self::Refused(diagnostics) => {
                for (i, d) in diagnostics.iter().enumerate() {
                    if i > 0 {
                        f.write_str("\n")?;
                    }
                    f.write_str(&d.message)?;
                    if !d.hint.is_empty() {
                        write!(f, " ({})", d.hint)?;
                    }
                }
                Ok(())
            }
        }
    }
}

impl From<Diagnostic> for Failure {
    fn from(d: Diagnostic) -> Self {
        Self::Refused(vec![d])
    }
}

/// What every command returns.
pub type Outcome = Result<Report, Failure>;

fn paint(text: &str, code: &str) -> String {
    let colour = std::io::stderr().is_terminal()
        && std::env::var_os("NO_COLOR").is_none_or(|v| v.is_empty());
    if colour {
        format!("\x1b[{code}m{text}\x1b[0m")
    } else {
        text.to_owned()
    }
}

/// One finding in the text format.
pub fn render(d: &Diagnostic) -> String {
    let (word, colour) = match d.severity {
        Severity::Error => ("error", "1;31"),
        Severity::Warning => ("warning", "1;33"),
    };
    let at = d
        .file
        .as_deref()
        .map(|f| format!(" {f}"))
        .unwrap_or_default();
    format!(
        "{}{at}: {}\n  hint: {}",
        paint(&format!("{word}[{}]", d.code), colour),
        d.message,
        d.hint
    )
}

fn to_json(d: &Diagnostic) -> Value {
    json!({
        "code": d.code.as_str(),
        "severity": match d.severity { Severity::Error => "error", Severity::Warning => "warning" },
        "message": d.message,
        "hint": d.hint,
        "file": d.file,
    })
}

/// Prints the outcome in `format` and returns the exit code.
pub fn finish(outcome: Outcome, format: Format) -> ExitCode {
    let (report, usage) = match outcome {
        Ok(report) => (report, None),
        Err(Failure::Usage(message)) => (Report::default(), Some(message)),
        Err(Failure::Refused(diagnostics)) => (
            Report {
                diagnostics,
                ..Report::default()
            },
            None,
        ),
    };
    let code = if usage.is_some() {
        2
    } else {
        u8::from(report.refused())
    };
    if format == Format::Json {
        let mut out = report.data;
        out.insert("ok".to_owned(), Value::Bool(code == 0));
        if let Some(message) = usage {
            out.insert("error".to_owned(), Value::String(message));
        }
        let list = report.diagnostics.iter().map(to_json).collect();
        out.insert("diagnostics".to_owned(), Value::Array(list));
        stdio::out(&Value::Object(out).to_string());
    } else {
        for line in &report.lines {
            if !stdio::out(line) {
                break;
            }
        }
        for d in &report.diagnostics {
            stdio::err(&render(d));
        }
        if let Some(message) = usage {
            stdio::err(&format!("zbot: {message}"));
        }
    }
    ExitCode::from(code)
}
