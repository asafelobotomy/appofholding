//! Handing a download to Hauler, uQ's download manager, when it is installed.
//!
//! `hauler fetch <url> --to FILE --from appofholding --json` downloads the file in Hauler (it
//! shows in Hauler's list, with its segments, resume and speed limits) and moves it to FILE when
//! done. Hauler's own setting decides whether it takes app downloads at all; when it doesn't, or
//! Hauler isn't installed, appOFholding downloads the file itself as before.

use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};

/// What happened to a download offered to Hauler.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The file is at the path given.
    Done,
    /// Hauler isn't there, is too old, or doesn't take app downloads: download it yourself.
    NotTaken,
    /// Someone removed it in Hauler: treat it as cancelled.
    Cancelled,
    /// Hauler tried and failed; it keeps the download in its list for a retry.
    Failed(String),
}

/// The name appOFholding's downloads carry in Hauler's list.
const SOURCE: &str = "appofholding";

/// The `hauler` program: `APPOFHOLDING_HAULER` (empty turns hand-off off), else `hauler` on PATH.
fn program() -> Option<String> {
    match std::env::var("APPOFHOLDING_HAULER") {
        Ok(p) if p.is_empty() => None,
        Ok(p) => Some(p),
        Err(_) => Some("hauler".into()),
    }
}

/// Offer `url` to Hauler, to be saved at `to`. `sha256` (hex) is checked by Hauler too.
/// `progress(done, total)` follows Hauler's progress.
pub fn fetch(
    url: &str,
    to: &Path,
    sha256: Option<&str>,
    progress: &mut dyn FnMut(u64, Option<u64>),
) -> Outcome {
    fetch_with(program(), url, to, sha256, progress)
}

fn fetch_with(
    program: Option<String>,
    url: &str,
    to: &Path,
    sha256: Option<&str>,
    progress: &mut dyn FnMut(u64, Option<u64>),
) -> Outcome {
    let Some(program) = program else {
        return Outcome::NotTaken;
    };
    let mut cmd = Command::new(program);
    cmd.arg("fetch")
        .arg(url)
        .arg("--to")
        .arg(to)
        .args(["--from", SOURCE, "--json"]);
    if let Some(sum) = sha256 {
        cmd.arg("--checksum").arg(format!("sha256:{sum}"));
    }
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let Ok(mut child) = spawn(&mut cmd) else {
        return Outcome::NotTaken; // not installed
    };
    let mut error = None;
    if let Some(out) = child.stdout.take() {
        for line in BufReader::new(out).lines().map_while(|l| l.ok()) {
            let Ok(v) = serde_json::from_str::<serde_json::Value>(&line) else {
                continue;
            };
            match v["event"].as_str() {
                Some("progress") => {
                    progress(v["received"].as_u64().unwrap_or(0), v["size"].as_u64())
                }
                Some("failed") => error = v["error"].as_str().map(str::to_owned),
                _ => {}
            }
        }
    }
    match child.wait().ok().and_then(|s| s.code()) {
        Some(0) => Outcome::Done,
        Some(3) => Outcome::Cancelled,
        Some(1) => Outcome::Failed(error.unwrap_or_else(|| "Hauler couldn't download it".into())),
        // 2 is "not taken", and also what a Hauler without `fetch` (before 0.3) answers.
        _ => Outcome::NotTaken,
    }
}

#[cfg(test)]
mod tests;

/// Spawn `cmd`, retrying while the program is still open for writing
/// somewhere (ETXTBSY: a just-written script, while another thread forks).
fn spawn(cmd: &mut Command) -> std::io::Result<std::process::Child> {
    let mut tries = 0;
    loop {
        match cmd.spawn() {
            Err(e) if e.raw_os_error() == Some(26) && tries < 20 => {
                tries += 1;
                std::thread::sleep(std::time::Duration::from_millis(25));
            }
            other => return other,
        }
    }
}
