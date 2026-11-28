//! Runs `learnyoutla dev check`: every reference solution must pass and every
//! starter must fail. Skipped when Java or the TLA+ jar aren't available, so
//! `cargo test` never touches the network.

use std::path::PathBuf;
use std::process::Command;

fn jar_available() -> bool {
    if let Some(p) = std::env::var_os("LEARNYOUTLA_JAR") {
        return PathBuf::from(p).exists();
    }
    let home = std::env::var_os("LEARNYOUTLA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".learnyoutla")));
    match home {
        Some(h) => std::fs::read_dir(h.join("tools"))
            .map(|d| d.flatten().any(|e| e.file_name().to_string_lossy().ends_with(".jar")))
            .unwrap_or(false),
        None => false,
    }
}

#[test]
fn every_solution_passes_and_every_starter_fails() {
    let java_ok = Command::new("java").arg("-version").output().map(|o| o.status.success()).unwrap_or(false);
    if !java_ok || !jar_available() {
        eprintln!("skipping: needs Java and the TLA+ tools (run `learnyoutla doctor` once)");
        return;
    }
    let out = Command::new(env!("CARGO_BIN_EXE_learnyoutla"))
        .args(["dev", "check"])
        .env("NO_COLOR", "1")
        .output()
        .expect("run learnyoutla");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "dev check failed:\n{}\n{}", text, String::from_utf8_lossy(&out.stderr));
}
