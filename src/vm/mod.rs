//! Exécution des instructions PBC.
//!
//! À développer : pile, mémoire, gaz, instructions et fautes typées.
//! Référence : SPEC-PBC-v1.md, annexes B et D.
//!
//! Ce module exécutera les programmes sans gérer directement les connexions
//! réseau ni dessiner le terrain. Implémenter crate::execution::Executor.
//! Program::decode_at et Instruction::byte_len préparent les instructions.
//! Les demandes à l'extérieur passent par crate::execution::Environment.
//! Voir docs/REPRISE-JOEL.md pour le contrat et le raccordement dans main.
