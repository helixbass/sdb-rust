use std::process::Command;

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
    let output =
        Command::new(get_command_runner_binary_path())
            .arg("doesnt_exist")
            .output()
            .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8(output.stderr).unwrap().contains("NotFound"));
}

fn get_command_runner_binary_path() -> &'static str {
    env!("CARGO_BIN_EXE_sdb-rust")
}
