#![cfg(unix)]

use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::process::{self, Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

fn run(args: &[&str], exit_code: u8) -> (Output, String) {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("cargo-upgrade-{}-{id}", process::id()));
    fs::create_dir(&dir).unwrap();
    let cargo = dir.join("cargo");
    fs::write(
        &cargo,
        r#"#!/bin/sh
echo "$*" >> calls
case "$1 $2" in
    "install --list") printf 'old v1.0.0:\n    old\ncurrent v2.0.0:\n    current\n' ;;
    "search old"|"search current") echo "$2 = \"2.0.0\"" ;;
    "install old") echo installed >&2 ;;
    "binstall old") echo "plugin output"; exit "$PLUGIN_EXIT" ;;
    *) exit 42 ;;
esac
"#,
    )
    .unwrap();
    fs::set_permissions(cargo, Permissions::from_mode(0o755)).unwrap();

    let result = Command::new(env!("CARGO_BIN_EXE_cargo-upgrade"))
        .current_dir(&dir)
        .env("PATH", &dir)
        .env("PLUGIN_EXIT", exit_code.to_string())
        .arg("upgrade")
        .args(args)
        .output()
        .unwrap();
    let calls = fs::read_to_string(dir.join("calls")).unwrap_or_default();
    fs::remove_dir_all(dir).unwrap();
    (result, calls)
}

const SCAN: &str = "install --list\nsearch old --limit=1 --color=never -q\nsearch current --limit=1 --color=never -q\n";

#[test]
fn only_switches_the_installer_when_requested() {
    let (default, calls) = run(&[], 0);
    assert!(default.status.success());
    assert_eq!(calls, format!("{SCAN}install old --locked\n"));

    let (binary, calls) = run(&["--binstall"], 0);
    assert!(binary.status.success());
    assert_eq!(calls, format!("{SCAN}binstall old --locked\n"));
    assert!(String::from_utf8_lossy(&binary.stdout).contains("plugin output"));
}

#[test]
fn binstall_does_not_turn_read_only_commands_into_upgrades() {
    for args in [["--outdated", "--binstall"], ["--binstall", "-o"]] {
        let (output, calls) = run(&args, 0);
        assert!(output.status.success());
        assert_eq!(calls, SCAN);
        assert!(String::from_utf8_lossy(&output.stdout).contains("old"));
    }
    for arg in ["--help", "--version", "--unknown"] {
        let (output, calls) = run(&[arg, "--binstall"], 0);
        assert!(output.status.success());
        assert_eq!(calls, "");
    }
}

#[test]
fn binstall_errors_stop_the_upgrade_without_retrying_with_cargo_install() {
    let (output, calls) = run(&["--binstall", "-u"], 42);
    assert!(!output.status.success());
    assert_eq!(calls, format!("{SCAN}binstall old --locked\n"));
    assert!(String::from_utf8_lossy(&output.stderr).contains("old"));
}
