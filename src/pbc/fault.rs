//! Liste fermée des fautes PBC, commune au format et à la machine (B.5).

use std::fmt;

/// Les seize fautes normatives de PBC v1.
///
/// BadHeader concerne uniquement le chargement. Les autres fautes concernent
/// le décodage pendant l'exécution ou l'exécution elle-même. Les erreurs d'accès
/// au système de fichiers et les codes d'erreur du protocole ne font pas partie
/// de cette liste.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    BadHeader,
    BadConst,
    BadOpcode,
    Truncated,
    PcOutOfRange,
    BadJump,
    StackUnderflow,
    StackOverflow,
    CallStackOverflow,
    CallStackUnderflow,
    OutOfGas,
    DivByZero,
    OutOfBounds,
    BadSensor,
    BadAction,
    AlreadyActed,
}

impl fmt::Display for Fault {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::BadHeader => "BadHeader",
            Self::BadConst => "BadConst",
            Self::BadOpcode => "BadOpcode",
            Self::Truncated => "Truncated",
            Self::PcOutOfRange => "PcOutOfRange",
            Self::BadJump => "BadJump",
            Self::StackUnderflow => "StackUnderflow",
            Self::StackOverflow => "StackOverflow",
            Self::CallStackOverflow => "CallStackOverflow",
            Self::CallStackUnderflow => "CallStackUnderflow",
            Self::OutOfGas => "OutOfGas",
            Self::DivByZero => "DivByZero",
            Self::OutOfBounds => "OutOfBounds",
            Self::BadSensor => "BadSensor",
            Self::BadAction => "BadAction",
            Self::AlreadyActed => "AlreadyActed",
        };
        formatter.write_str(name)
    }
}

impl std::error::Error for Fault {}
