use std::{path::Path, process::Command};

fn binary() -> Command {
    Command::new(env!("CARGO_BIN_EXE_palestre"))
}

#[test]
fn help_and_version_are_available_without_a_vm() {
    for args in [vec![], vec!["--help"], vec!["--version"]] {
        let output = binary().args(args).output().unwrap();
        assert!(output.status.success());
        assert!(!output.stdout.is_empty());
    }
}

#[test]
fn inspect_reports_a_valid_file_and_rejects_bad_header() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let output = binary()
        .arg("inspect")
        .arg(root.join("corpus/nominal/202-arith-the-four-operations/program.pbc"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("PBC valide"));
    let output = binary()
        .arg("inspect")
        .arg(root.join("corpus/edge/001-header-bad-magic/program.pbc"))
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("BadHeader"));
}

#[test]
fn exec_without_real_engine_fails_explicitly() {
    let output = binary()
        .args(["exec", "--listen", "127.0.0.1:9000"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("VM non raccordée"));
}

#[test]
fn malformed_commands_fail_without_panic() {
    for args in [
        vec!["unknown"],
        vec!["inspect"],
        vec!["exec"],
        vec!["exec", "--listen", "bad-address"],
        vec!["exec", "--listen", "127.0.0.1:0", "extra"],
    ] {
        let output = binary().args(args).output().unwrap();
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("--help"));
    }
}
