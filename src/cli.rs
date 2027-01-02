//! Commandes du terminal et point de raccordement explicite à la VM.

use std::{
    ffi::OsString,
    fmt,
    io::{self, Write},
    net::SocketAddr,
    path::PathBuf,
};

use crate::{
    arena::{Agent, ArenaError, World},
    execution::{Executor, SPEC_VERSION},
    pbc::{LoadError, Program},
    protocol::server,
};

const HELP: &str = "Palestre\n\nCommandes :\n  palestre inspect <fichier.pbc>\n  palestre exec --listen <IP:port>\n  palestre match\n  palestre --version\n  palestre --help\n\nexec lance le serveur TCP d'exécution PBC ; match joue la démonstration locale.\n";
const MATCH_TURNS: u32 = 5;
const MATCH_GAS: u16 = 64;

const DEMO_COLLECTOR: &[u8] = include_bytes!("../agents/demo-collector.pbc");
const DEMO_IDLER: &[u8] = include_bytes!("../agents/demo-idler.pbc");

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Help,
    Version,
    Inspect(PathBuf),
    Exec(SocketAddr),
    Match,
}

#[derive(Debug)]
pub enum CliError {
    Usage(String),
    Io(io::Error),
    Load(LoadError),
    Arena(ArenaError),
    MissingExecutor,
}

impl fmt::Display for CliError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage(message) => write!(formatter, "{message}. Voir palestre --help"),
            Self::Io(error) => fmt::Display::fmt(error, formatter),
            Self::Load(error) => fmt::Display::fmt(error, formatter),
            Self::Arena(error) => fmt::Display::fmt(error, formatter),
            Self::MissingExecutor => formatter
                .write_str("Aucun Executor fourni à cli::run ; aucun serveur n'a été lancé"),
        }
    }
}

impl std::error::Error for CliError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Load(error) => Some(error),
            Self::Arena(error) => Some(error),
            _ => None,
        }
    }
}

pub fn parse(args: &[OsString]) -> Result<Command, CliError> {
    match args {
        [] => Ok(Command::Help),
        [arg] if arg == "--help" || arg == "-h" => Ok(Command::Help),
        [arg] if arg == "--version" || arg == "-V" => Ok(Command::Version),
        [command] if command == "match" => Ok(Command::Match),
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

/// L'exécuteur fourni traite les requêtes du serveur TCP.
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
        Command::Match => run_demo_match(executor, output),
    }
}

fn run_demo_match(
    executor: Option<&mut dyn Executor>,
    output: &mut impl Write,
) -> Result<(), CliError> {
    let executor = executor.ok_or(CliError::MissingExecutor)?;
    let collector =
        Program::from_bytes(DEMO_COLLECTOR).map_err(|_| CliError::Load(LoadError::BadHeader))?;
    let idler =
        Program::from_bytes(DEMO_IDLER).map_err(|_| CliError::Load(LoadError::BadHeader))?;
    let mut world = World::new(
        5,
        1,
        [Agent::new(20, 4, 0, 1), Agent::new(10, 0, 0, 10)],
        MATCH_TURNS,
        1,
    )
    .map_err(CliError::Arena)?;
    world.set_resource(0, 0, 5).map_err(CliError::Arena)?;
    let programs = [(10, collector), (20, idler)];
    let mut draws = std::iter::repeat(0_i64);

    for turn in 1..=MATCH_TURNS {
        let mut agent_ids = world
            .agents()
            .iter()
            .filter(|agent| agent.alive)
            .map(|agent| agent.id)
            .collect::<Vec<_>>();
        agent_ids.sort_unstable();

        for id in agent_ids {
            if !world.agent(id).is_some_and(|agent| agent.alive) {
                continue;
            }
            let program = programs
                .iter()
                .find(|(agent_id, _)| *agent_id == id)
                .map(|(_, program)| program)
                .ok_or(CliError::Arena(ArenaError::UnknownAgent))?;
            let report = world
                .run_turn(id, turn, program, MATCH_GAS, executor, &mut draws)
                .map_err(CliError::Arena)?;
            writeln!(
                output,
                "Tour {turn}, agent {id} : gaz={}, faute={:?}, action={:?}, trace={:?}",
                report.gas_used, report.fault, report.act, report.trace
            )
            .map_err(CliError::Io)?;
        }

        if world.finished(turn) {
            writeln!(output, "Fin du match au tour {turn}.").map_err(CliError::Io)?;
            break;
        }
    }

    for agent in world.agents() {
        writeln!(
            output,
            "Agent {} : vivant={}, énergie={}, récolte={}",
            agent.id, agent.alive, agent.energy, agent.carried
        )
        .map_err(CliError::Io)?;
    }
    match world.winner() {
        Some(id) => writeln!(output, "Vainqueur : agent {id}."),
        None => writeln!(output, "Match nul."),
    }
    .map_err(CliError::Io)
}
