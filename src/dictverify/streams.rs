//! J105-LMF3 (spec 5.3 step 4): what a case writes to stdout and stderr is part of its answer.
//!
//! The drivers write `\0<key>\0` to both streams before each case (the plan's `"streams"`), so the text
//! between two marks is one case's.

use std::fs::File;
use std::path::Path;
use std::process::{Command, ExitStatus};

use super::Answers;

/// The two streams, as an answer's key and a recording's name them.
pub(super) const STREAMS: [&str; 2] = ["stdout", "stderr"];

/// The key of what the case `key` wrote to `stream`, beside its answer's.
pub(super) fn stream_key(key: &str, stream: &str) -> String {
    format!("{key}\t{stream}")
}

/// Bytes as text: what is no UTF-8 is written in hexadecimal.
fn shown(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_string(),
        Err(_) => {
            let hex = bytes.iter().map(|b| format!("{b:02x}"));
            format!("bytes {}", hex.collect::<String>())
        }
    }
}

/// Run a driver with each stream in a file of `work`: a write to a file is done when it returns, in Node
/// too. The error is what the driver wrote to stderr.
pub(super) fn run(cmd: &mut Command, work: &Path) -> Result<ExitStatus, String> {
    let file = |name: &str| File::create(work.join(name)).map_err(|e| e.to_string());
    cmd.stdout(file(STREAMS[0])?)
        .stderr(file(STREAMS[1])?)
        .status()
        .map_err(|e| e.to_string())
}

/// The start of what the driver wrote to stderr, for a failure's message.
pub(super) fn complaint(work: &Path) -> String {
    let bytes = std::fs::read(work.join(STREAMS[1])).unwrap_or_default();
    String::from_utf8_lossy(&bytes).chars().take(2000).collect()
}

/// Add to `answers` what each of the `count` cases wrote; a case that wrote nothing has no entry.
pub(super) fn read(work: &Path, count: usize, answers: &mut Answers) -> Result<(), String> {
    for stream in STREAMS {
        let bytes = std::fs::read(work.join(stream)).map_err(|e| e.to_string())?;
        let mut rest = bytes.as_slice();
        // From the last case to the first: a case's text ends where the next mark stands.
        for n in (0..count).rev() {
            let mark = format!("\0c{n}\0");
            let at = rest
                .windows(mark.len())
                .rposition(|w| w == mark.as_bytes())
                .ok_or(format!("the driver wrote no mark of case c{n} to {stream}"))?;
            let wrote = &rest[at + mark.len()..];
            if !wrote.is_empty() {
                answers.insert(stream_key(&format!("c{n}"), stream), shown(wrote));
            }
            rest = &rest[..at];
        }
    }
    Ok(())
}
