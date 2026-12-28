//! Représentation du contenu d'un fichier PBC après chargement.

/// Constantes et code brut d'un programme PBC.
///
/// Les constructeurs from_bytes, from_reader et from_file vérifient l'annexe A
/// avant de construire cette valeur. Les instructions ne sont pas encore validées.
/// Le code reste en octets pour permettre le décodage à toute position (A.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    pub(super) constants: Vec<i64>,
    pub(super) code: Vec<u8>,
}

impl Program {
    /// Nombres de la table des constantes, accessibles sans modification.
    pub fn constants(&self) -> &[i64] {
        &self.constants
    }

    /// Octets originaux du code ; les positions de la VM sont relatives à ce code.
    pub fn code(&self) -> &[u8] {
        &self.code
    }
}
