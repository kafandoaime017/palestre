use std::{
    io::{BufRead, BufReader},
    net::TcpStream,
    path::Path,
    process::{Child, Command, Stdio},
};

use palestre::protocol::frame::{
    read_frame, write_frame, Frame, MessageType, CLIENT_PAYLOAD_MAX, SERVER_PAYLOAD_MAX,
};

struct ServerChild(Child);

impl Drop for ServerChild {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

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
fn exec_starts_the_tcp_server_with_a_real_executor() {
    let child = binary()
        .args(["exec", "--listen", "127.0.0.1:0"])
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut child = ServerChild(child);

    let mut startup = String::new();
    BufReader::new(child.0.stderr.as_mut().unwrap())
        .read_line(&mut startup)
        .unwrap();
    let address = startup
        .split_whitespace()
        .last()
        .expect("server should report its bound address");

    let mut stream = TcpStream::connect(address).unwrap();
    let open = Frame::json(
        MessageType::Open,
        &serde_json::json!({"proto": 1, "client": "cli-test"}),
    )
    .unwrap();
    write_frame(&mut stream, &open, CLIENT_PAYLOAD_MAX).unwrap();
    let ready = read_frame(&mut stream, SERVER_PAYLOAD_MAX)
        .unwrap()
        .expect("server should send READY");

    assert_eq!(ready.kind, MessageType::Ready);
    let payload: serde_json::Value = serde_json::from_slice(&ready.payload).unwrap();
    assert_eq!(payload["proto"], 1);
    assert_eq!(payload["spec"], "PBC1");

    let code = [0x02, 0, 42, 0xf0, 0x00];
    let mut pbc = vec![b'P', b'B', b'C', b'1', 1, 0];
    pbc.extend_from_slice(&0_u16.to_be_bytes());
    pbc.extend_from_slice(&(code.len() as u32).to_be_bytes());
    pbc.extend_from_slice(&code);
    write_frame(
        &mut stream,
        &Frame {
            kind: MessageType::Submit,
            payload: pbc,
        },
        CLIENT_PAYLOAD_MAX,
    )
    .unwrap();
    let session = read_frame(&mut stream, SERVER_PAYLOAD_MAX)
        .unwrap()
        .expect("server should accept the PBC program");
    assert_eq!(session.kind, MessageType::Session);
    let session: serde_json::Value = serde_json::from_slice(&session.payload).unwrap();

    let exec = Frame::json(
        MessageType::Exec,
        &serde_json::json!({
            "session": session["session"],
            "mem": vec![0; 256],
            "budget": 10
        }),
    )
    .unwrap();
    write_frame(&mut stream, &exec, CLIENT_PAYLOAD_MAX).unwrap();
    let result = read_frame(&mut stream, SERVER_PAYLOAD_MAX)
        .unwrap()
        .expect("server should return an execution result");

    assert_eq!(result.kind, MessageType::Result);
    let result: serde_json::Value = serde_json::from_slice(&result.payload).unwrap();
    assert_eq!(result["gas_used"], 2);
    assert_eq!(result["fault"], serde_json::Value::Null);
    assert_eq!(result["trace"], serde_json::json!([42]));
    assert_eq!(result["mem"].as_array().unwrap().len(), 256);
}

#[test]
fn match_runs_a_complete_turn_in_id_order_and_announces_the_winner() {
    let output = binary().arg("match").output().unwrap();
    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    let first_agent = stdout.find("Tour 1, agent 10").unwrap();
    let second_agent = stdout.find("Tour 1, agent 20").unwrap();
    assert!(first_agent < second_agent);
    assert!(!stdout.contains("Tour 2"));
    assert!(stdout.contains("Fin du match au tour 1."));
    assert!(stdout.contains("Vainqueur : agent 10."));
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
