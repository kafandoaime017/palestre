//! Exécution des instructions PBC.
//!
//! Les piles sont définies dans `stack`; `Vm` implémente `Executor` et exécute
//! le cycle B.2 pour le jeu d'instructions pris en charge.
//! Référence : SPEC-PBC-v1.md, annexes B et D.
//!
//! Ce module exécute les programmes sans gérer directement les connexions
//! réseau ni dessiner le terrain.
//! Program::decode_at et Instruction::byte_len préparent les instructions.
//! Les demandes à l'extérieur passent par crate::execution::Environment.
//! Le binaire raccorde l'Executor au serveur TCP dans main.

mod engine;
mod stack;

pub use engine::{Vm, VmError};
pub use stack::{CallStack, DataStack, CALL_STACK_CAPACITY, DATA_STACK_CAPACITY};
