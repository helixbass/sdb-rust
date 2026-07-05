use std::process::{Command, Child};

use predicates::prelude::*;
use squalid::regex;

#[test]
fn test_yes_runs() {
    let mut process = rexpect::spawn(
        &format!("{} {}", get_command_runner_binary_path(), "yes"),
        Some(5000),
    ).unwrap();
    process.exp_string("sdb> ").unwrap();
}

#[test]
fn test_nonexistent_binary_fails() {
    assert_cmd::Command::cargo_bin("sdb-rust")
        .unwrap()
        .arg("doesnt_exist")
        .assert()
        .failure()
        .stderr(predicate::str::contains("NotFound"));
}

fn get_command_runner_binary_path() -> &'static str {
    env!("CARGO_BIN_EXE_sdb-rust")
}

fn get_path_to_example(example: &str) -> String {
    regex!(r#"sdb-rust$"#)
        .replace(
            env!("CARGO_BIN_EXE_sdb-rust"),
            format!("examples/{example}")
        ).into_owned()
}

fn get_run_endlessly_binary_path() -> String {
    get_path_to_example("run_endlessly")
}

#[test]
fn test_attach_to_run_endlessly_succeeds() {
    let run_endlessly_process = kill_on_drop(Command::new(get_run_endlessly_binary_path())
        .spawn()
        .unwrap());
    let mut process = rexpect::spawn(
        &format!("{} -p {}", get_command_runner_binary_path(), run_endlessly_process.0.id()),
        Some(5000),
    ).unwrap();
    process.exp_string("sdb> ").unwrap();
}

#[test]
fn test_attach_to_pid_0_fails() {
    assert_cmd::Command::cargo_bin("sdb-rust")
        .unwrap()
        .arg("-p")
        .arg("0")
        .assert()
        .failure()
        .stderr(predicate::str::contains("ESRCH"));
}

fn kill_on_drop(child: Child) -> KillOnDrop {
    KillOnDrop(child)
}

struct KillOnDrop(pub Child);

impl Drop for KillOnDrop {
    fn drop(&mut self) {
        let _ = self.0.kill();
    }
}
