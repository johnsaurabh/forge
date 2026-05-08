//! Integration test: independent targets run in parallel, completing faster than serial.

use assert_cmd::Command;
use tempfile::TempDir;
use std::{fs, time::Instant};

#[test]
fn parallel_build_faster_than_serial_bound() {
    let dir = TempDir::new().unwrap();
    // Three independent targets each sleeping 100ms
    fs::write(dir.path().join("Forge.toml"), r#"
[targets.a]
commands = ["sleep 0.1"]

[targets.b]
commands = ["sleep 0.1"]

[targets.c]
commands = ["sleep 0.1"]
"#).unwrap();

    let start = Instant::now();
    Command::cargo_bin("forge")
        .unwrap()
        .arg("build")
        .current_dir(dir.path())
        .assert()
        .success();
    let elapsed = start.elapsed();

    // If truly parallel, 3×100ms tasks should finish well under 250ms
    assert!(
        elapsed.as_millis() < 250,
        "expected parallel build < 250ms, got {}ms",
        elapsed.as_millis()
    );
}
