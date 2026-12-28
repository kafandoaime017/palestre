use std::io::{self, Cursor, Read};

use palestre::pbc::Fault;
use palestre::protocol::{frame::*, messages::*};
use serde_json::json;

#[test]
fn binary_frame_uses_normative_header_and_raw_submit() {
    let frame = Frame {
        kind: MessageType::Submit,
        payload: vec![0, 0xff, 0x43],
    };
    let mut bytes = Vec::new();
    write_frame(&mut bytes, &frame, CLIENT_PAYLOAD_MAX).unwrap();
    assert_eq!(bytes, [0x13, 0, 0, 0, 3, 0, 0xff, 0x43]);
    let mut reader = Cursor::new(bytes);
    assert_eq!(
        read_frame(&mut reader, CLIENT_PAYLOAD_MAX).unwrap(),
        Some(frame)
    );
    assert!(read_frame(&mut reader, CLIENT_PAYLOAD_MAX)
        .unwrap()
        .is_none());
}

#[test]
fn every_incomplete_frame_is_truncated_not_a_clean_eof() {
    let bytes = [0x11, 0, 0, 0, 2, b'{', b'}'];
    assert!(read_frame(&mut &bytes[..0], CLIENT_PAYLOAD_MAX)
        .unwrap()
        .is_none());
    for end in 1..bytes.len() {
        assert!(matches!(
            read_frame(&mut &bytes[..end], CLIENT_PAYLOAD_MAX),
            Err(FrameError::Truncated)
        ));
    }
}

struct HeaderOnly(Cursor<Vec<u8>>);
impl Read for HeaderOnly {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        assert!(self.0.position() < 5, "ne pas lire la charge hors limite");
        self.0.read(buf)
    }
}

#[test]
fn rejects_oversized_length_before_reading_any_payload() {
    let mut bytes = vec![0x13];
    bytes.extend_from_slice(&98308_u32.to_be_bytes());
    assert!(matches!(
        read_frame(&mut HeaderOnly(Cursor::new(bytes)), CLIENT_PAYLOAD_MAX),
        Err(FrameError::BadFrame)
    ));
    assert!(matches!(
        read_frame(&mut &[0xff][..], CLIENT_PAYLOAD_MAX),
        Err(FrameError::BadFrame)
    ));
}

#[test]
fn accepts_exact_frame_limit_and_rejects_output_over_limit() {
    let frame = Frame {
        kind: MessageType::Submit,
        payload: vec![0; CLIENT_PAYLOAD_MAX],
    };
    let mut bytes = Vec::new();
    write_frame(&mut bytes, &frame, CLIENT_PAYLOAD_MAX).unwrap();
    assert_eq!(
        read_frame(&mut &bytes[..], CLIENT_PAYLOAD_MAX).unwrap(),
        Some(frame)
    );
    let oversized = Frame {
        kind: MessageType::Result,
        payload: vec![0; SERVER_PAYLOAD_MAX + 1],
    };
    assert!(write_frame(&mut Vec::new(), &oversized, SERVER_PAYLOAD_MAX).is_err());
}

#[test]
fn exec_validates_session_memory_and_budget() {
    let base = json!({"session":"opaque_ID-1","mem":vec![0;256],"budget":65535});
    let request: Exec = serde_json::from_value(base.clone()).unwrap();
    assert_eq!(request.validate().unwrap(), ([0; 256], 65535));
    for session in ["", "contains space", "é", &"x".repeat(65)] {
        let mut value = base.clone();
        value["session"] = json!(session);
        assert_eq!(
            serde_json::from_value::<Exec>(value).unwrap().validate(),
            Err(ErrorCode::BadFrame)
        );
    }
    for mem in [
        json!([]),
        json!(vec![0; 255]),
        json!(vec![0; 257]),
        json!("oops"),
    ] {
        let mut value = base.clone();
        value["mem"] = mem;
        assert_eq!(
            serde_json::from_value::<Exec>(value).unwrap().validate(),
            Err(ErrorCode::BadMemory)
        );
    }
    for budget in [json!(0), json!(-1), json!(65536), json!(1.5), json!("1000")] {
        let mut value = base.clone();
        value["budget"] = budget;
        assert_eq!(
            serde_json::from_value::<Exec>(value).unwrap().validate(),
            Err(ErrorCode::BadBudget)
        );
    }
}

#[test]
fn sensed_requires_exactly_one_value_or_runtime_fault() {
    assert_eq!(
        serde_json::from_value::<Sensed>(json!({"value":-7}))
            .unwrap()
            .validate(),
        Ok(Ok(-7))
    );
    assert_eq!(
        serde_json::from_value::<Sensed>(json!({"fault":"BadSensor"}))
            .unwrap()
            .validate(),
        Ok(Err(Fault::BadSensor))
    );
    assert_eq!(
        serde_json::from_value::<Sensed>(json!({"fault":"BadHeader"}))
            .unwrap()
            .validate(),
        Err(ErrorCode::BadFrame)
    );
    assert_eq!(
        serde_json::from_value::<Sensed>(json!({"fault":"InventedFault"}))
            .unwrap()
            .validate(),
        Err(ErrorCode::BadFrame)
    );
    for value in [
        json!({}),
        json!({"value":0,"fault":"BadSensor"}),
        json!({"value":0,"fault":null}),
        json!({"value":null}),
    ] {
        assert!(serde_json::from_value::<Sensed>(value).is_err());
    }
}

#[test]
fn only_session_capacity_and_unknown_session_errors_keep_connection_open() {
    assert!(!ErrorCode::NoSuchSession.closes_connection());
    assert!(!ErrorCode::TooManySessions.closes_connection());
    for code in [
        ErrorCode::BadFrame,
        ErrorCode::BadProto,
        ErrorCode::BadProgram,
        ErrorCode::BadMemory,
        ErrorCode::BadBudget,
        ErrorCode::UnexpectedMessage,
    ] {
        assert!(code.closes_connection());
    }
}
