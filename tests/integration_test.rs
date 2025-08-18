use assert_cmd::prelude::*;
use std::process::Command;

#[test]
fn run_with_defaults() {
    Command::cargo_bin("zero2prod")
        .expect("binary exists")
        .assert()
        .success()
        .stdout(predicates::str::contains("Hello"));
}
