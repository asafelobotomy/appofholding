use super::*;
use std::os::unix::fs::PermissionsExt;

/// A stand-in `hauler` that prints `lines` (JSON) and exits with `code`, after saving its
/// arguments next to itself.
fn fake(dir: &Path, lines: &str, code: i32) -> String {
    let script = dir.join("hauler");
    let args = dir.join("args");
    std::fs::write(
        &script,
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$@\" > '{}'\ncat <<'END'\n{lines}\nEND\nexit {code}\n",
            args.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    script.to_string_lossy().into_owned()
}

#[test]
fn done_reports_progress_and_passes_the_checksum() {
    let dir = tempfile::tempdir().unwrap();
    let prog = fake(
        dir.path(),
        r#"{"event":"added","id":4}
{"event":"progress","received":50,"size":100,"speed":10}
{"event":"done","id":4,"path":"/x"}"#,
        0,
    );
    let mut seen = vec![];
    let out = fetch_with(
        Some(prog),
        "https://h/a.AppImage",
        Path::new("/tmp/a"),
        Some("ab12"),
        &mut |d, t| seen.push((d, t)),
    );
    assert_eq!(out, Outcome::Done);
    assert_eq!(seen, [(50, Some(100))]);
    let args = std::fs::read_to_string(dir.path().join("args")).unwrap();
    let args: Vec<&str> = args.lines().collect();
    assert_eq!(
        args,
        [
            "fetch",
            "https://h/a.AppImage",
            "--to",
            "/tmp/a",
            "--from",
            "appofholding",
            "--json",
            "--checksum",
            "sha256:ab12"
        ]
    );
}

#[test]
fn exit_codes_map_to_outcomes() {
    let dir = tempfile::tempdir().unwrap();
    let run = |lines: &str, code| {
        let prog = fake(dir.path(), lines, code);
        fetch_with(
            Some(prog),
            "https://h/a",
            Path::new("/tmp/a"),
            None,
            &mut |_, _| {},
        )
    };
    assert_eq!(
        run(r#"{"event":"not_taken","reason":"off"}"#, 2),
        Outcome::NotTaken
    );
    assert_eq!(run(r#"{"event":"cancelled"}"#, 3), Outcome::Cancelled);
    assert_eq!(
        run(r#"{"event":"failed","id":1,"error":"HTTP 404"}"#, 1),
        Outcome::Failed("HTTP 404".into())
    );
    assert_eq!(run("", 130), Outcome::NotTaken);
}

#[test]
fn missing_or_turned_off_is_not_taken() {
    let to = Path::new("/tmp/a");
    assert_eq!(
        fetch_with(
            Some("/definitely/not/hauler".into()),
            "https://h/a",
            to,
            None,
            &mut |_, _| {}
        ),
        Outcome::NotTaken
    );
    assert_eq!(
        fetch_with(None, "https://h/a", to, None, &mut |_, _| {}),
        Outcome::NotTaken
    );
}
