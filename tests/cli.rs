use std::io::Write;
use std::process::{Command, Stdio};

#[test]
fn six_example_files() {
    for (name, counts) in [
        ("legato", &[(4, 22)][..]),
        ("quartetto", &[(2, 8), (2, 6), (2, 6), (2, 3)]),
        ("ritornello", &[(4, 9)]),
        ("scala", &[(2, 16)]),
        ("stile", &[(2, 9)]),
        ("tecniche", &[(2, 5)]),
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_stafftype"))
            .arg(format!("examples/{name}.stf"))
            .output().unwrap();
        assert!(out.status.success(), "{name}: {}", String::from_utf8_lossy(&out.stderr));
        let stdout = String::from_utf8(out.stdout).unwrap();
        assert_eq!(stdout.lines().count(), counts.len());
        for (line, (bars, events)) in stdout.lines().zip(counts) {
            assert!(line.ends_with(&format!("battute: {bars} · eventi: {events}")), "{line}");
        }
    }
}

#[test]
fn invalid_stdin_fails_with_location() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_stafftype"))
        .arg("-").stdin(Stdio::piped()).stderr(Stdio::piped())
        .stdout(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(b"CDEF GAB |").unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(!out.status.success());
    assert!(out.stdout.is_empty());
    let msg = String::from_utf8(out.stderr).unwrap();
    assert!(msg.contains("E201") && msg.contains("riga 1, colonna 10") && msg.contains("1/8"));
}
