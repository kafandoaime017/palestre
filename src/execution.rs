//! Contrat de raccordement de la VM de Joel au protocole et à l'arène.
//!
//! Ce module ne contient aucun interpréteur. La VM doit appliquer B.1–B.7.

use serde::{Deserialize, Serialize};

use crate::pbc::{Fault, Program};

pub const SPEC_VERSION: &str = "1.9.0";
pub const MEMORY_SIZE: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum ActionKind {
    Move,
    Take,
    Drop,
    Eat,
}

impl TryFrom<u8> for ActionKind {
    type Error = Fault;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Move),
            1 => Ok(Self::Take),
            2 => Ok(Self::Drop),
            3 => Ok(Self::Eat),
            _ => Err(Fault::BadAction),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionAttempt {
    pub kind: ActionKind,
    pub arg: i64,
    pub ok: bool,
}

/// Une faute de capteur est une faute VM ; une coupure empêche tout RESULT.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnvironmentError {
    Fault(Fault),
    Disconnected,
}

pub trait Environment {
    fn sense(&mut self, k: u8) -> Result<i64, EnvironmentError>;
    fn act(&mut self, kind: ActionKind, arg: i64) -> Result<bool, EnvironmentError>;
    fn rand(&mut self) -> Result<i64, EnvironmentError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecutionResult {
    /// Écritures conservées même après faute ; la restauration appartient à E.2.
    pub mem: [i64; MEMORY_SIZE],
    pub gas_used: u16,
    pub fault: Option<Fault>,
    pub act: Option<ActionAttempt>,
    pub trace: Vec<i64>,
}

/// Exécute un programme sans conserver d'état VM entre deux appels.
///
/// Les fautes VM et EnvironmentError::Fault doivent être consignées dans le
/// résultat avec le gaz et les effets déjà produits. Disconnected doit interrompre
/// sans résultat. Chaque appel repart avec pc=0, des piles vides et la mémoire
/// fournie par l'appelant. À environnement fournissant les mêmes réponses, les
/// mêmes entrées produisent le même résultat.
pub trait Executor {
    fn execute(
        &mut self,
        program: &Program,
        mem: [i64; MEMORY_SIZE],
        budget: u16,
        environment: &mut dyn Environment,
    ) -> Result<ExecutionResult, EnvironmentError>;
}
