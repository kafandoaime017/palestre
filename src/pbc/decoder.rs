//! Décodage local sans allocation, conforme à A.3 et B.2–B.3.

use super::{Fault, Instruction, Program};

impl Program {
    /// Reconnaît l'instruction commençant à pc, relatif aux octets du code.
    ///
    /// Vérifie dans l'ordre : position (PcOutOfRange), opcode (BadOpcode), puis
    /// disponibilité de l'argument (Truncated). Aucun effet sur le programme,
    /// aucun gaz prélevé, aucune validation des indices ou destinations de saut.
    /// Une position au milieu d'un argument précédent est autorisée par A.3.
    pub fn decode_at(&self, pc: usize) -> Result<Instruction, Fault> {
        // Travailler sur la fin du code évite toute addition pc + taille.
        let remaining = self.code().get(pc..).ok_or(Fault::PcOutOfRange)?;
        let opcode = remaining.first().copied().ok_or(Fault::PcOutOfRange)?;

        let instruction = match opcode {
            0x00 => Instruction::Halt,
            0x01 => Instruction::Const(u16::from_be_bytes(operand_16(remaining)?)),
            0x02 => Instruction::PushI16(i16::from_be_bytes(operand_16(remaining)?)),
            0x03 => Instruction::Drop,
            0x04 => Instruction::Dup,
            0x05 => Instruction::Swap,
            0x06 => Instruction::Over,
            0x07 => Instruction::Rot,
            0x08 => Instruction::ConstX,
            0x10 => Instruction::Add,
            0x11 => Instruction::Sub,
            0x12 => Instruction::Mul,
            0x13 => Instruction::Div,
            0x14 => Instruction::Mod,
            0x15 => Instruction::Neg,
            0x20 => Instruction::Eq,
            0x21 => Instruction::Lt,
            0x22 => Instruction::Gt,
            0x23 => Instruction::Not,
            0x24 => Instruction::And,
            0x25 => Instruction::Or,
            0x26 => Instruction::Xor,
            0x27 => Instruction::Shl,
            0x28 => Instruction::Shr,
            0x29 => Instruction::BNot,
            0x2d => Instruction::Sar,
            0x30 => Instruction::LoadX,
            0x31 => Instruction::StoreX,
            0x32 => Instruction::Load(operand_8(remaining)?),
            0x33 => Instruction::Store(operand_8(remaining)?),
            0x40 => Instruction::Jmp(i16::from_be_bytes(operand_16(remaining)?)),
            0x41 => Instruction::Jz(i16::from_be_bytes(operand_16(remaining)?)),
            0x42 => Instruction::Jnz(i16::from_be_bytes(operand_16(remaining)?)),
            0x43 => Instruction::JumpDest,
            0x44 => Instruction::JmpX,
            0x50 => Instruction::Call(i16::from_be_bytes(operand_16(remaining)?)),
            0x51 => Instruction::Return,
            0x52 => Instruction::CallX,
            0x60 => Instruction::Sense(operand_8(remaining)?),
            0x61 => Instruction::Act(operand_8(remaining)?),
            0x70 => Instruction::Rand,
            0x71 => Instruction::Gas,
            0xf0 => Instruction::Trace,
            _ => return Err(Fault::BadOpcode),
        };
        Ok(instruction)
    }
}

fn operand_8(code: &[u8]) -> Result<u8, Fault> {
    code.get(1).copied().ok_or(Fault::Truncated)
}

fn operand_16(code: &[u8]) -> Result<[u8; 2], Fault> {
    code.get(1..3)
        .ok_or(Fault::Truncated)?
        .try_into()
        .map_err(|_| Fault::Truncated)
}
