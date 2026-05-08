//! Integration test: end-to-end build of a 3-target project.

use assert_cmd::Command;
use tempfile::TempDir;
use std::fs;

fn setup_simple_project(dir: &TempDir) {
    fs::write(dir.path().join("Forge.toml"), r#"
[targets.compile]
commands = ["echo compiled"]
inputs   = []

[targets.test]
commands     = ["echo tested"]
inputs       = []
dependencies = ["compile"]

[targets.package]
commands     = ["echo packaged"]
inputs       = []
dependencies = ["test"]
"#).unwrap();
}

#[test]
fn basic_build_succeeds() {
    let dir = TempDir::new().unwrap();
    setup_simple_project(&dir);
    Command::cargo_bin("forge")
        .unwrap()
        .arg("build")
        .current_dir(dir.path())
        .assert()
        .success();
}
