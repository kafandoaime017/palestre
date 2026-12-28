//! Instructions reconnues par le futur décodeur, conformément à B.3.

/// Instruction décodée et son éventuel argument immédiat.
///
/// Un argument immédiat est écrit dans le code après l'opcode. Les arguments
/// pris sur la pile (CONSTX, LOADX, JMPX...) ne sont pas stockés dans cette enum.
/// Les variantes n'exécutent rien et ne valident pas les indices ou les sauts.
/// Leur représentation Rust en mémoire n'est pas le format binaire PBC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instruction {
    Halt,
    /// Index immédiat dans la table des constantes.
    Const(u16),
    /// Entier signé immédiat ; la VM l'étendra ensuite en i64.
    PushI16(i16),
    Drop,
    Dup,
    Swap,
    Over,
    Rot,
    ConstX,
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Neg,
    Eq,
    Lt,
    Gt,
    Not,
    And,
    Or,
    Xor,
    Shl,
    Shr,
    BNot,
    Sar,
    LoadX,
    StoreX,
    /// Adresse immédiate d'une cellule mémoire.
    Load(u8),
    /// Adresse immédiate d'une cellule mémoire.
    Store(u8),
    /// Déplacement signé relatif à l'instruction suivante.
    Jmp(i16),
    /// Déplacement signé relatif à l'instruction suivante.
    Jz(i16),
    /// Déplacement signé relatif à l'instruction suivante.
    Jnz(i16),
    JumpDest,
    JmpX,
    /// Déplacement signé relatif à l'instruction suivante.
    Call(i16),
    Return,
    CallX,
    /// Identifiant du capteur, dont la validité sera vérifiée à l'exécution.
    Sense(u8),
    /// Identifiant de l'action ; son argument sera pris sur la pile par la VM.
    Act(u8),
    Rand,
    Gas,
    Trace,
}
