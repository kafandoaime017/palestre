//! Lecture et validation du format binaire PBC.
//!
//! Les types communs et le chargement validant sont disponibles.
//! Le décodage des instructions reste à développer.
//! Référence : SPEC-PBC-v1.md, annexe A et règles de décodage de B.
//!
//! Contrat proposé pour la VM : [`Program`], [`Instruction`] et [`Fault`].
//! Voir journal/D-002-types-pbc.md pour les choix à relire ensemble.

mod fault;
mod instruction;
mod loader;
mod program;

pub use fault::Fault;
pub use instruction::Instruction;
pub use loader::LoadError;
pub use program::Program;
