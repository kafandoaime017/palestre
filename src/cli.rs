//! Commandes du terminal et point de raccordement explicite à la VM.

use std::{
    ffi::OsString,
    fmt,
    io::{self, Write},
    net::SocketAddr,
    path::PathBuf,
};

use crate::{
    execution::{Executor, SPEC_VERSION},
    pbc::{LoadError, Program},
    protocol::server,
};

const HELP: &str = "Palestre\n\nCommandes :\n  palestre inspect <fichier.pbc>\n  palestre exec --listen <IP:port>\n  palestre --version\n  palestre --help\n\ninspect fonctionne déjà. exec nécessite le raccordement de la VM de Joel.\n";

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Help,
    Version,
    Inspect(PathBuf),
    Exec(SocketAddr),
}

#[derive(Debug)]
pub enum CliError {
    Usage(String),
    Io(io::Error),
    Load(LoadError),
    MissingExecutor,
}

impl fmt::Display for CliError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage(message) => write!(formatter, "{message}. Voir palestre --help"),
            Self::Io(error) => fmt::Display::fmt(error, formatter),
            Self::Load(error) => fmt::Display::fmt(error, formatter),
            Self::MissingExecutor => formatter.write_str(
                "VM non raccordée : Joel doit implémenter Executor et le fournir à cli::run ; aucun serveur n'a été lancé"),
        }
    }
}

impl std::error::Error for CliError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Load(error) => Some(error),
            _ => None,
        }
    }
}

pub fn parse(args: &[OsString]) -> Result<Command, CliError> {
    match args {
        [] => Ok(Command::Help),
        [arg] if arg == "--help" || arg == "-h" => Ok(Command::Help),
        [arg] if arg == "--version" || arg == "-V" => Ok(Command::Version),
        [command, path] if command == "inspect" => Ok(Command::Inspect(PathBuf::from(path))),
        [command, flag, address] if command == "exec" && flag == "--listen" => {
            let address = address
                .to_str()
                .and_then(|value| value.parse::<SocketAddr>().ok())
                .ok_or_else(|| {
                    CliError::Usage("Adresse attendue : IP:port, par exemple 127.0.0.1:9000".into())
                })?;
            Ok(Command::Exec(address))
        }
        _ => Err(CliError::Usage(
            "Commande inconnue ou arguments incorrects".into(),
        )),
    }
}

/// Joel raccorde sa VM en passant Some(&mut sa_vm), au lieu de None dans main.
pub fn run(
    args: &[OsString],
    executor: Option<&mut dyn Executor>,
    output: &mut impl Write,
) -> Result<(), CliError> {
    match parse(args)? {
        Command::Help => output.write_all(HELP.as_bytes()).map_err(CliError::Io),
        Command::Version => writeln!(
            output,
            "palestre {} / spécification {SPEC_VERSION}",
            env!("CARGO_PKG_VERSION")
        )
        .map_err(CliError::Io),
        Command::Inspect(path) => {
            let program = Program::from_file(path).map_err(CliError::Load)?;
            writeln!(
                output,
                "PBC valide\nConstantes : {}\nCode : {} octets",
                program.constants().len(),
                program.code().len()
            )
            .map_err(CliError::Io)
        }
        Command::Exec(address) => {
            let executor = executor.ok_or(CliError::MissingExecutor)?;
            server::serve_tcp(&address.to_string(), executor).map_err(CliError::Io)
        }
    }
}
