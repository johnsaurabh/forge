//! Integration test: second run with no changes skips all targets.

use assert_cmd::Command;
use predicates::str::contains;
use tempfile::TempDir;
use std::fs;

#[test]
fn second_run_skips_all_cached_targets() {
    let dir = TempDir::new().unwrap();
    let input = dir.path().join("input.txt");
    fs::write(&input, "hello").unwrap();

    fs::write(dir.path().join("Forge.toml"), format!(r#"
[targets.build]
commands = ["echo done"]
inputs   = ["{input}"]
"#, input = input.to_string_lossy().replace('\\', "/"))).unwrap();

    // First run — executes
    Command::cargo_bin("forge").unwrap()
        .arg("build")
        .current_dir(dir.path())
        .assert()
        .success();

    // Second run — everything cached
    Command::cargo_bin("forge").unwrap()
        .arg("build")
        .current_dir(dir.path())
        .assert()
        .success()
        .stdout(contains("cached"));
}
