//! Double de VM uniquement pour tester K ; ce fichier n'interprète pas PBC.
use std::io::Cursor;

use palestre::{
    execution::*,
    pbc::Program,
    protocol::{frame::*, server::*},
};
use serde_json::{json, Value};

const HALT_PBC: &[u8] = b"PBC1\x01\x00\x00\x00\x00\x00\x00\x01\x00";

enum Mode {
    Echo,
    WriteThenFault,
    Callbacks,
    SensorFault,
    IgnoreFailure,
}
struct TestExecutor(Mode);
impl Executor for TestExecutor {
    fn execute(
        &mut self,
        _: &Program,
        mut mem: [i64; 256],
        _: u16,
        env: &mut dyn Environment,
    ) -> Result<ExecutionResult, EnvironmentError> {
        let mut result = ExecutionResult {
            mem,
            gas_used: 0,
            fault: None,
            act: None,
            trace: vec![],
        };
        match self.0 {
            Mode::WriteThenFault => {
                result.mem[0] = 99;
                result.fault = Some(palestre::pbc::Fault::DivByZero);
            }
            Mode::Echo => {
                mem[0] += 1;
                result.mem = mem;
            }
            Mode::Callbacks => {
                result.trace.push(env.sense(6)?);
                let ok = env.act(ActionKind::Move, 1)?;
                result.act = Some(ActionAttempt {
                    kind: ActionKind::Move,
                    arg: 1,
                    ok,
                });
                result.trace.push(env.rand()?);
            }
            Mode::SensorFault => match env.sense(200) {
                Err(EnvironmentError::Fault(fault)) => result.fault = Some(fault),
                Err(error) => return Err(error),
                Ok(_) => panic!("une faute de capteur est attendue"),
            },
            Mode::IgnoreFailure => {
                let _ = env.rand();
            }
        }
        Ok(result)
    }
}

fn frame(kind: MessageType, payload: Value) -> Frame {
    Frame::json(kind, &payload).unwrap()
}
fn open() -> Frame {
    frame(MessageType::Open, json!({"proto":1}))
}
fn submit() -> Frame {
    Frame {
        kind: MessageType::Submit,
        payload: HALT_PBC.to_vec(),
    }
}
fn exec(session: &str, mem0: i64) -> Frame {
    let mut mem = vec![0; 256];
    mem[0] = mem0;
    frame(
        MessageType::Exec,
        json!({"session":session,"mem":mem,"budget":1000}),
    )
}
fn input(frames: Vec<Frame>) -> Vec<u8> {
    let mut bytes = vec![];
    for frame in frames {
        write_frame(&mut bytes, &frame, CLIENT_PAYLOAD_MAX).unwrap();
    }
    bytes
}
fn outputs(bytes: &[u8]) -> Vec<(MessageType, Value)> {
    let mut cursor = Cursor::new(bytes);
    let mut frames = vec![];
    while let Some(frame) = read_frame(&mut cursor, SERVER_PAYLOAD_MAX).unwrap() {
        frames.push((frame.kind, serde_json::from_slice(&frame.payload).unwrap()));
    }
    frames
}
fn run(frames: Vec<Frame>, mode: Mode) -> Vec<(MessageType, Value)> {
    let mut output = vec![];
    serve_connection(
        Cursor::new(input(frames)),
        &mut output,
        &mut TestExecutor(mode),
    )
    .unwrap();
    outputs(&output)
}

#[test]
fn handshake_submit_and_repeated_exec_use_client_memory_each_time() {
    let output = run(
        vec![open(), submit(), exec("1", 10), exec("1", 20)],
        Mode::Echo,
    );
    assert_eq!(
        output.iter().map(|(kind, _)| *kind).collect::<Vec<_>>(),
        [
            MessageType::Ready,
            MessageType::Session,
            MessageType::Result,
            MessageType::Result
        ]
    );
    assert_eq!(output[0].1["spec_version"], SPEC_VERSION);
    assert_eq!(output[1].1["code_len"], 1);
    let hash = output[1].1["pbc_sha256"].as_str().unwrap();
    assert_eq!(hash.len(), 64);
    assert!(hash
        .bytes()
        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
    assert_eq!(output[2].1["mem"][0], 11);
    assert_eq!(output[3].1["mem"][0], 21);
    assert_eq!(output[2].1["mem"].as_array().unwrap().len(), 256);
}

#[test]
fn protocol_returns_raw_memory_even_after_vm_fault() {
    let output = run(vec![open(), submit(), exec("1", 0)], Mode::WriteThenFault);
    let (kind, result) = output.last().unwrap();
    assert_eq!(*kind, MessageType::Result);
    assert_eq!(result["mem"][0], 99);
    assert_eq!(result["fault"], "DivByZero");
}

#[test]
fn callbacks_have_the_exact_order_and_result_shape() {
    let output = run(
        vec![
            open(),
            submit(),
            exec("1", 0),
            frame(MessageType::Sensed, json!({"value":7})),
            frame(MessageType::Acted, json!({"ok":false})),
            frame(MessageType::Drew, json!({"value":42})),
        ],
        Mode::Callbacks,
    );
    assert_eq!(
        output.iter().map(|(kind, _)| *kind).collect::<Vec<_>>(),
        [
            MessageType::Ready,
            MessageType::Session,
            MessageType::Sense,
            MessageType::Act,
            MessageType::Rand,
            MessageType::Result
        ]
    );
    assert_eq!(output[2].1, json!({"k":6}));
    assert_eq!(output[3].1, json!({"kind":"MOVE","arg":1}));
    assert_eq!(output[4].1, json!({}));
    assert_eq!(output[5].1["trace"], json!([7, 42]));
    assert_eq!(
        output[5].1["act"],
        json!({"kind":"MOVE","arg":1,"ok":false})
    );
}

#[test]
fn sensed_runtime_fault_can_be_reported_but_bad_header_is_refused() {
    let output = run(
        vec![
            open(),
            submit(),
            exec("1", 0),
            frame(MessageType::Sensed, json!({"fault":"BadSensor"})),
        ],
        Mode::SensorFault,
    );
    assert_eq!(output.last().unwrap().1["fault"], "BadSensor");
    let output = run(
        vec![
            open(),
            submit(),
            exec("1", 0),
            frame(MessageType::Sensed, json!({"fault":"BadHeader"})),
        ],
        Mode::SensorFault,
    );
    assert_eq!(output.last().unwrap().1["code"], "bad_frame");
    assert!(!output.iter().any(|(kind, _)| *kind == MessageType::Result));
}

#[test]
fn missing_or_wrong_callback_never_produces_result_even_if_engine_ignores_error() {
    let output = run(vec![open(), submit(), exec("1", 0)], Mode::IgnoreFailure);
    assert_eq!(output.last().unwrap().0, MessageType::Rand);
    let output = run(
        vec![
            open(),
            submit(),
            exec("1", 0),
            frame(MessageType::Acted, json!({"ok":true})),
        ],
        Mode::IgnoreFailure,
    );
    assert_eq!(output.last().unwrap().1["code"], "unexpected_message");
    assert!(!output.iter().any(|(kind, _)| *kind == MessageType::Result));
}

#[test]
fn recoverable_errors_leave_loaded_sessions_usable() {
    let mut frames = vec![open(), submit(), exec("missing", 0)];
    for _ in 1..SESSIONS_MAX {
        frames.push(submit());
    }
    frames.extend([submit(), exec("1", 5)]);
    let output = run(frames, Mode::Echo);
    assert!(output.iter().any(|(_, v)| v["code"] == "no_such_session"));
    assert!(output.iter().any(|(_, v)| v["code"] == "too_many_sessions"));
    assert_eq!(output.last().unwrap().1["mem"][0], 6);
}

#[test]
fn invalid_requests_send_error_and_close() {
    for (frames, code) in [
        (vec![submit()], "unexpected_message"),
        (
            vec![frame(MessageType::Open, json!({"proto":2}))],
            "bad_proto",
        ),
        (
            vec![Frame {
                kind: MessageType::Open,
                payload: b"{".to_vec(),
            }],
            "bad_frame",
        ),
        (
            vec![
                open(),
                Frame {
                    kind: MessageType::Submit,
                    payload: vec![],
                },
            ],
            "bad_program",
        ),
        (vec![open(), open()], "unexpected_message"),
        (
            vec![
                open(),
                submit(),
                frame(
                    MessageType::Exec,
                    json!({"session":"1","mem":[],"budget":1000}),
                ),
            ],
            "bad_memory",
        ),
        (
            vec![
                open(),
                submit(),
                frame(
                    MessageType::Exec,
                    json!({"session":"1","mem":vec![0;256],"budget":0}),
                ),
            ],
            "bad_budget",
        ),
    ] {
        let mut frames = frames;
        frames.push(open());
        let output = run(frames, Mode::Echo);
        assert_eq!(output.last().unwrap().1["code"], code);
        assert_eq!(
            output
                .iter()
                .filter(|(kind, _)| *kind == MessageType::Error)
                .count(),
            1
        );
    }
}

#[test]
fn truncated_frame_closes_silently_and_oversized_frame_sends_bad_frame() {
    let mut bytes = input(vec![open()]);
    bytes.extend([0x13, 0, 0]);
    let mut output = vec![];
    serve_connection(
        Cursor::new(bytes),
        &mut output,
        &mut TestExecutor(Mode::Echo),
    )
    .unwrap();
    assert_eq!(outputs(&output).len(), 1);
    let mut bytes = input(vec![open()]);
    bytes.push(0x13);
    bytes.extend(98308_u32.to_be_bytes());
    let mut output = vec![];
    serve_connection(
        Cursor::new(bytes),
        &mut output,
        &mut TestExecutor(Mode::Echo),
    )
    .unwrap();
    assert_eq!(outputs(&output).last().unwrap().1["code"], "bad_frame");
}

#[test]
fn real_tcp_connection_can_handshake_and_submit() {
    use std::{
        net::{Shutdown, TcpListener, TcpStream},
        thread,
        time::Duration,
    };
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        serve_connection(
            stream.try_clone().unwrap(),
            stream,
            &mut TestExecutor(Mode::Echo),
        )
        .unwrap();
    });
    let mut client = TcpStream::connect(address).unwrap();
    client
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    for frame in [open(), submit()] {
        write_frame(&mut client, &frame, CLIENT_PAYLOAD_MAX).unwrap();
    }
    client.shutdown(Shutdown::Write).unwrap();
    assert_eq!(
        read_frame(&mut client, SERVER_PAYLOAD_MAX)
            .unwrap()
            .unwrap()
            .kind,
        MessageType::Ready
    );
    assert_eq!(
        read_frame(&mut client, SERVER_PAYLOAD_MAX)
            .unwrap()
            .unwrap()
            .kind,
        MessageType::Session
    );
    assert!(read_frame(&mut client, SERVER_PAYLOAD_MAX)
        .unwrap()
        .is_none());
    server.join().unwrap();
}
