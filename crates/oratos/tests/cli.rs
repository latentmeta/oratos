use std::path::PathBuf;

use assert_cmd::Command;
use predicates::prelude::*;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn oratos() -> Command {
    Command::cargo_bin("oratos").unwrap()
}

#[test]
fn audit_local_directory_console_output() {
    let site = workspace_root().join("examples/static_site");
    oratos()
        .args(["audit", site.to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("Oratos Audit Report"));
}

#[test]
fn audit_json_to_stdout() {
    let site = workspace_root().join("examples/static_site");
    oratos()
        .args(["audit", site.to_str().unwrap(), "--format", "json"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"findings\""));
}

#[test]
fn audit_output_flag_writes_file() {
    let site = workspace_root().join("examples/static_site");
    let out = tempfile::NamedTempFile::new().unwrap();
    let path = out.path().to_str().unwrap();

    oratos()
        .args([
            "audit",
            site.to_str().unwrap(),
            "--format",
            "json",
            "--output",
            path,
        ])
        .assert()
        .success();

    let body = std::fs::read_to_string(path).unwrap();
    assert!(body.contains("\"core_version\""));
}

#[test]
fn unknown_format_fails() {
    let site = workspace_root().join("examples/static_site");
    oratos()
        .args(["audit", site.to_str().unwrap(), "--format", "xml"])
        .assert()
        .failure();
}

#[test]
fn audit_badge_output_writes_svg_file() {
    let site = workspace_root().join("examples/static_site");
    let dir = tempfile::tempdir().unwrap();
    let badge = dir.path().join("oratos.svg");

    oratos()
        .args([
            "audit",
            site.to_str().unwrap(),
            "--badge-output",
            badge.to_str().unwrap(),
        ])
        .assert()
        .success()
        .stderr(predicate::str::contains("badge:"));

    let body = std::fs::read_to_string(&badge).unwrap();
    assert!(body.contains("<svg"));
    assert!(body.contains("oratos"));
    assert!(body.contains("/100"));
    assert!(body.contains("aria-label=\"oratos:"));
}

#[test]
fn audit_badge_output_directory_writes_all_artifacts() {
    let site = workspace_root().join("examples/static_site");
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("badges");

    oratos()
        .args([
            "audit",
            site.to_str().unwrap(),
            "--badge-output",
            out.to_str().unwrap(),
        ])
        .assert()
        .success();

    assert!(out.join("oratos.svg").is_file());
    assert!(out.join("oratos-seo.svg").is_file());
    assert!(out.join("oratos-accessibility.svg").is_file());
    assert!(out.join("oratos-structured.svg").is_file());
    assert!(out.join("oratos-llm.svg").is_file());
    assert!(out.join("oratos-shields.json").is_file());
    assert!(out.join("oratos-shields.md").is_file());

    let json: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(out.join("oratos-shields.json")).unwrap())
            .unwrap();
    assert_eq!(json["schemaVersion"], 1);
    assert_eq!(json["label"], "oratos");
    assert!(json["message"].as_str().unwrap().ends_with("/100"));
}
