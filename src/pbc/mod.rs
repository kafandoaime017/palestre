//! Lecture et validation du format binaire PBC.
//!
//! Les types communs sont disponibles ; le chargement, la validation et le
//! décodage des octets restent à développer.
//! Référence : SPEC-PBC-v1.md, annexe A et règles de décodage de B.
//!
//! Contrat proposé pour la VM : [`Program`], [`Instruction`] et [`Fault`].
//! Voir journal/D-002-types-pbc.md pour les choix à relire ensemble.

mod fault;
mod instruction;
mod program;

pub use fault::Fault;
pub use instruction::Instruction;
pub use program::Program;
