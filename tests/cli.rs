use assert_cmd::Command;
use predicates::str::contains;
use std::fs;
use tempfile::tempdir;

#[test]
fn help_prints_cli_description() {
    let mut cmd = Command::cargo_bin("boustro").unwrap();
    cmd.arg("--help")
        .assert()
        .success()
        .stdout(contains("coverage-path"));
}

#[test]
fn sample_subcommand_prints_valid_json() {
    let output = Command::cargo_bin("boustro")
        .unwrap()
        .arg("sample")
        .output()
        .unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    let room = boustro::parse_room(&text).unwrap();
    assert_eq!(room.name, "Sample kitchen");
}

#[test]
fn analyze_prints_route_card() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("room.json");
    fs::write(&path, boustro::sample_room_json()).unwrap();

    let mut cmd = Command::cargo_bin("boustro").unwrap();
    cmd.arg("analyze")
        .arg(&path)
        .assert()
        .success()
        .stdout(contains("Boustro route card"))
        .stdout(contains("Dead-zone checklist"))
        .stdout(contains("ASCII map"));
}

#[test]
fn analyze_json_prints_summary() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("room.json");
    fs::write(&path, boustro::sample_room_json()).unwrap();

    let mut cmd = Command::cargo_bin("boustro").unwrap();
    cmd.arg("analyze")
        .arg(&path)
        .arg("--json")
        .assert()
        .success()
        .stdout(contains("JSON summary"))
        .stdout(contains("\"coverage_percent\""));
}
