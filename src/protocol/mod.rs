//! Communication entre un client et l'exécuteur Palestre.
//!
//! Transport choisi : TCP séquentiel, messages binaires et charges JSON.
//! Référence : SPEC-PBC-v1.md, annexe K.
//!
//! Les sessions et rappels se raccordent au contrat du module execution.

pub mod frame;
pub mod messages;
pub mod server;
