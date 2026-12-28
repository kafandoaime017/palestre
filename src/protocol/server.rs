//! Sessions synchrones de K.4 et rappels de K.6, sans interpréteur intégré.

use std::{
    collections::BTreeMap,
    io::{self, Read, Write},
    net::TcpListener,
};

use serde::{de::DeserializeOwned, Serialize};
use sha2::{Digest, Sha256};

use super::{frame::*, messages::*};
use crate::{
    execution::*,
    pbc::{Fault, Program},
};

pub const SESSIONS_MAX: usize = 16;

struct Peer<R, W> {
    reader: R,
    writer: W,
}

impl<R: Read, W: Write> Peer<R, W> {
    fn send(&mut self, kind: MessageType, payload: &impl Serialize) -> io::Result<()> {
        write_frame(
            &mut self.writer,
            &Frame::json(kind, payload)?,
            SERVER_PAYLOAD_MAX,
        )
    }

    fn error(&mut self, code: ErrorCode) -> io::Result<()> {
        self.send(
            MessageType::Error,
            &ErrorPayload {
                code,
                message: format!("Requête refusée : {code:?}"),
            },
        )
    }

    fn receive(&mut self) -> io::Result<Option<Frame>> {
        match read_frame(&mut self.reader, CLIENT_PAYLOAD_MAX) {
            Ok(frame) => Ok(frame),
            Err(FrameError::Truncated) => Ok(None),
            Err(FrameError::BadFrame) => {
                self.error(ErrorCode::BadFrame)?;
                Ok(None)
            }
            Err(FrameError::Io(error)) => Err(error),
        }
    }
}

fn decode<T: DeserializeOwned>(frame: &Frame) -> Result<T, ErrorCode> {
    serde_json::from_slice(&frame.payload).map_err(|_| ErrorCode::BadFrame)
}

/// Sert une seule connexion jusqu'à EOF ou erreur fermante.
///
/// Le résultat brut de la VM n'est pas restauré sur faute : E.2 appartient au
/// moteur de match et non au service de l'annexe K.
pub fn serve_connection(
    reader: impl Read,
    writer: impl Write,
    executor: &mut dyn Executor,
) -> io::Result<()> {
    let mut peer = Peer { reader, writer };
    let Some(open) = peer.receive()? else {
        return Ok(());
    };
    if open.kind != MessageType::Open {
        return peer.error(ErrorCode::UnexpectedMessage);
    }
    let open: Open = match decode(&open) {
        Ok(open) => open,
        Err(code) => return peer.error(code),
    };
    if open.proto != 1 {
        return peer.error(ErrorCode::BadProto);
    }
    peer.send(
        MessageType::Ready,
        &Ready {
            proto: 1,
            spec: "PBC1",
            spec_version: SPEC_VERSION,
            sessions_max: SESSIONS_MAX,
        },
    )?;

    let mut sessions = BTreeMap::new();
    while let Some(frame) = peer.receive()? {
        match frame.kind {
            MessageType::Submit => {
                if sessions.len() >= SESSIONS_MAX {
                    peer.error(ErrorCode::TooManySessions)?;
                    continue;
                }
                let program = match Program::from_bytes(&frame.payload) {
                    Ok(program) => program,
                    Err(_) => return peer.error(ErrorCode::BadProgram),
                };
                let session = (sessions.len() + 1).to_string();
                let response = Session {
                    session: session.clone(),
                    pbc_sha256: format!("{:x}", Sha256::digest(&frame.payload)),
                    code_len: program.code().len(),
                };
                sessions.insert(session, program);
                peer.send(MessageType::Session, &response)?;
            }
            MessageType::Exec => {
                let request: Exec = match decode(&frame) {
                    Ok(request) => request,
                    Err(code) => return peer.error(code),
                };
                let (mem, budget) = match request.validate() {
                    Ok(values) => values,
                    Err(code) => return peer.error(code),
                };
                let Some(program) = sessions.get(&request.session) else {
                    peer.error(ErrorCode::NoSuchSession)?;
                    continue;
                };
                let mut environment = RemoteEnvironment {
                    peer: &mut peer,
                    failed: false,
                };
                let result = executor.execute(program, mem, budget, &mut environment);
                if environment.failed {
                    return Ok(());
                }
                let result = match result {
                    Ok(result) => result,
                    Err(EnvironmentError::Disconnected) => return Ok(()),
                    Err(EnvironmentError::Fault(_)) => {
                        return Err(io::Error::other(
                            "La VM doit consigner la faute dans ExecutionResult",
                        ))
                    }
                };
                if result.gas_used > budget
                    || result.trace.len() > usize::from(budget)
                    || result.fault == Some(Fault::BadHeader)
                {
                    return Err(io::Error::other("Résultat VM hors contrat"));
                }
                peer.send(MessageType::Result, &ResultPayload::from(result))?;
            }
            _ => return peer.error(ErrorCode::UnexpectedMessage),
        }
    }
    Ok(())
}

struct RemoteEnvironment<'a, R, W> {
    peer: &'a mut Peer<R, W>,
    failed: bool,
}

impl<R: Read, W: Write> RemoteEnvironment<'_, R, W> {
    fn abort(&mut self, code: ErrorCode) -> EnvironmentError {
        self.failed = true;
        let _ = self.peer.error(code);
        EnvironmentError::Disconnected
    }

    fn exchange<T: DeserializeOwned>(
        &mut self,
        kind: MessageType,
        request: &impl Serialize,
        expected: MessageType,
    ) -> Result<T, EnvironmentError> {
        if self.failed {
            return Err(EnvironmentError::Disconnected);
        }
        if self.peer.send(kind, request).is_err() {
            self.failed = true;
            return Err(EnvironmentError::Disconnected);
        }
        let response = match self.peer.receive() {
            Ok(Some(frame)) => frame,
            _ => {
                self.failed = true;
                return Err(EnvironmentError::Disconnected);
            }
        };
        if response.kind != expected {
            return Err(self.abort(ErrorCode::UnexpectedMessage));
        }
        decode(&response).map_err(|code| self.abort(code))
    }
}

impl<R: Read, W: Write> Environment for RemoteEnvironment<'_, R, W> {
    fn sense(&mut self, k: u8) -> Result<i64, EnvironmentError> {
        let response: Sensed =
            self.exchange(MessageType::Sense, &Sense { k }, MessageType::Sensed)?;
        match response.validate() {
            Ok(Ok(value)) => Ok(value),
            Ok(Err(fault)) => Err(EnvironmentError::Fault(fault)),
            Err(code) => Err(self.abort(code)),
        }
    }

    fn act(&mut self, kind: ActionKind, arg: i64) -> Result<bool, EnvironmentError> {
        let response: Acted =
            self.exchange(MessageType::Act, &Act { kind, arg }, MessageType::Acted)?;
        Ok(response.ok)
    }

    fn rand(&mut self) -> Result<i64, EnvironmentError> {
        let response: Drew =
            self.exchange(MessageType::Rand, &serde_json::json!({}), MessageType::Drew)?;
        Ok(response.value)
    }
}

/// Serveur séquentiel ; l'appelant doit fournir la véritable VM.
pub fn serve_tcp(address: &str, executor: &mut dyn Executor) -> io::Result<()> {
    let listener = TcpListener::bind(address)?;
    eprintln!("Palestre écoute sur {}", listener.local_addr()?);
    for connection in listener.incoming() {
        let stream = connection?;
        let reader = stream.try_clone()?;
        if let Err(error) = serve_connection(reader, stream, executor) {
            eprintln!("Connexion terminée : {error}");
        }
    }
    Ok(())
}
