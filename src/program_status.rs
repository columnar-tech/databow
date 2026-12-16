// Copyright 2026 Columnar Technologies Inc.
// SPDX-License-Identifier: Apache-2.0

//! Reports what databow is doing to the terminal with the Program Status
//! Protocol (OSC 7501). See
//! <https://www.superlogical.com/rex/docs/build/program-status>.
//!
//! Terminals that do not support the protocol ignore the sequence. Reports
//! are only written when a terminal is attached, and can be turned off by
//! setting `DATABOW_NO_PROGRAM_STATUS`.

use std::io::{IsTerminal, Write};
use std::sync::OnceLock;

/// Stable identifier for databow, sent as the `app` key of every report.
const APP: &str = "databow";

/// Longest message, in characters, before it is shortened with an ellipsis.
/// Well under the protocol's 2048-byte decoded limit for `msg`.
const MAX_MSG_CHARS: usize = 120;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// Waiting at the prompt for the next instruction.
    Idle,
    /// Connecting or running a query.
    Working,
    /// A query finished and its result is ready to look at.
    Done,
    /// A query or connection failed.
    Error,
}

impl State {
    fn as_str(self) -> &'static str {
        match self {
            State::Idle => "idle",
            State::Working => "working",
            State::Done => "done",
            State::Error => "error",
        }
    }
}

#[derive(Clone, Copy)]
enum Sink {
    Stdout,
    Stderr,
}

/// Pick the stream to write reports to: the first of stdout and stderr that
/// is a terminal, so redirected query output is never polluted.
fn sink() -> Option<Sink> {
    static SINK: OnceLock<Option<Sink>> = OnceLock::new();
    *SINK.get_or_init(|| {
        let disabled = std::env::var_os("DATABOW_NO_PROGRAM_STATUS").is_some_and(|v| !v.is_empty());
        let dumb = std::env::var("TERM").is_ok_and(|term| term == "dumb");
        if disabled || dumb {
            None
        } else if std::io::stdout().is_terminal() {
            Some(Sink::Stdout)
        } else if std::io::stderr().is_terminal() {
            Some(Sink::Stderr)
        } else {
            None
        }
    })
}

fn emit(sequence: &str) {
    // Status reports are best effort; a failed write must never stop a query.
    let _ = match sink() {
        Some(Sink::Stdout) => {
            let mut out = std::io::stdout().lock();
            out.write_all(sequence.as_bytes()).and_then(|_| out.flush())
        }
        Some(Sink::Stderr) => {
            let mut err = std::io::stderr().lock();
            err.write_all(sequence.as_bytes()).and_then(|_| err.flush())
        }
        None => Ok(()),
    };
}

/// Report the current state of databow, with an optional one-line message.
pub fn report(state: State, msg: Option<&str>) {
    if sink().is_some() {
        emit(&format_report(state, msg));
    }
}

/// Remove databow's status records from the terminal.
pub fn clear() {
    if sink().is_some() {
        emit(&format_clear());
    }
}

fn format_report(state: State, msg: Option<&str>) -> String {
    let mut body = format!("state={}:app={APP}", state.as_str());
    if let Some(msg) = msg.map(sanitize).filter(|msg| !msg.is_empty()) {
        body.push_str(":msg=");
        body.push_str(&base64(msg.as_bytes()));
    }
    format!("\x1b]7501;{body}\x1b\\")
}

fn format_clear() -> String {
    "\x1b]7501;state=clear\x1b\\".to_string()
}

/// Turn arbitrary text (SQL, error messages) into a single line the protocol
/// accepts: control characters and runs of whitespace become one space, and
/// long text is shortened with an ellipsis.
fn sanitize(text: &str) -> String {
    let mut line = String::with_capacity(text.len().min(MAX_MSG_CHARS * 4));
    let mut chars = 0;
    let mut pending_space = false;
    for c in text.chars() {
        if c.is_whitespace() || c.is_control() {
            pending_space = chars > 0;
            continue;
        }
        let needed = if pending_space { 2 } else { 1 };
        if chars + needed > MAX_MSG_CHARS {
            line.push('…');
            return line;
        }
        if pending_space {
            line.push(' ');
            pending_space = false;
        }
        line.push(c);
        chars += needed;
    }
    line
}

/// Standard base64 with padding.
fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            chunk.get(1).copied().unwrap_or(0),
            chunk.get(2).copied().unwrap_or(0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        out.push(ALPHABET[(n >> 18) as usize & 63] as char);
        out.push(ALPHABET[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 {
            ALPHABET[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            ALPHABET[n as usize & 63] as char
        } else {
            '='
        });
    }
    out
}

/// Message for a query that returned `rows` rows.
pub fn rows_message(rows: usize) -> String {
    if rows == 1 {
        "Returned 1 row".to_string()
    } else {
        format!("Returned {rows} rows")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_base64() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"Installing updates"), "SW5zdGFsbGluZyB1cGRhdGVz");
        assert_eq!(base64("…".as_bytes()), "4oCm");
    }

    #[test]
    fn test_format_report_without_message() {
        assert_eq!(
            format_report(State::Idle, None),
            "\x1b]7501;state=idle:app=databow\x1b\\"
        );
    }

    #[test]
    fn test_format_report_with_message() {
        assert_eq!(
            format_report(State::Done, Some("Returned 3 rows")),
            "\x1b]7501;state=done:app=databow:msg=UmV0dXJuZWQgMyByb3dz\x1b\\"
        );
    }

    #[test]
    fn test_format_report_omits_blank_message() {
        assert_eq!(
            format_report(State::Working, Some(" \n\t ")),
            "\x1b]7501;state=working:app=databow\x1b\\"
        );
    }

    #[test]
    fn test_format_clear() {
        assert_eq!(format_clear(), "\x1b]7501;state=clear\x1b\\");
    }

    #[test]
    fn test_sanitize_collapses_whitespace_and_controls() {
        assert_eq!(
            sanitize("  SELECT *\n  FROM t\r\n\tWHERE x\x1b[31m = 1  "),
            "SELECT * FROM t WHERE x [31m = 1"
        );
        assert_eq!(sanitize("a\u{85}b\u{7f}c"), "a b c");
    }

    #[test]
    fn test_sanitize_truncates_long_text() {
        let long = "x".repeat(MAX_MSG_CHARS + 10);
        let line = sanitize(&long);
        assert_eq!(line.chars().count(), MAX_MSG_CHARS + 1);
        assert!(line.ends_with('…'));

        let exact = "y".repeat(MAX_MSG_CHARS);
        assert_eq!(sanitize(&exact), exact);
    }

    #[test]
    fn test_report_fits_protocol_limits() {
        let msg = sanitize(&"é".repeat(10_000));
        let encoded = base64(msg.as_bytes());
        assert!(msg.len() <= 2048);
        assert!(encoded.len() <= 2732);
        assert!(format_report(State::Error, Some(&msg)).len() <= 4096);
    }

    #[test]
    fn test_rows_message() {
        assert_eq!(rows_message(0), "Returned 0 rows");
        assert_eq!(rows_message(1), "Returned 1 row");
        assert_eq!(rows_message(42), "Returned 42 rows");
    }
}
