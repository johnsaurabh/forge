//! Integration test: a cyclic dependency graph produces a clear error, not a panic.

use assert_cmd::Command;
use predicates::str::contains;
use tempfile::TempDir;
use std::fs;

#[test]
fn cycle_produces_error_not_panic() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("Forge.toml"), r#"
[targets.a]
commands     = ["echo a"]
dependencies = ["b"]

[targets.b]
commands     = ["echo b"]
dependencies = ["a"]
"#).unwrap();

    Command::cargo_bin("forge")
        .unwrap()
        .arg("build")
        .current_dir(dir.path())
        .assert()
        .failure()
        .stderr(contains("cycle"));
}
