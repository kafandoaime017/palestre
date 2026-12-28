use palestre::pbc::{Fault, Instruction, Program};

// Oracle tiré de B.3 : opcode, instruction avec argument nul, taille en octets.
const SPEC_B3: &[(u8, Instruction, usize)] = &[
    (0x00, Instruction::Halt, 1),
    (0x01, Instruction::Const(0), 3),
    (0x02, Instruction::PushI16(0), 3),
    (0x03, Instruction::Drop, 1),
    (0x04, Instruction::Dup, 1),
    (0x05, Instruction::Swap, 1),
    (0x06, Instruction::Over, 1),
    (0x07, Instruction::Rot, 1),
    (0x08, Instruction::ConstX, 1),
    (0x10, Instruction::Add, 1),
    (0x11, Instruction::Sub, 1),
    (0x12, Instruction::Mul, 1),
    (0x13, Instruction::Div, 1),
    (0x14, Instruction::Mod, 1),
    (0x15, Instruction::Neg, 1),
    (0x20, Instruction::Eq, 1),
    (0x21, Instruction::Lt, 1),
    (0x22, Instruction::Gt, 1),
    (0x23, Instruction::Not, 1),
    (0x24, Instruction::And, 1),
    (0x25, Instruction::Or, 1),
    (0x26, Instruction::Xor, 1),
    (0x27, Instruction::Shl, 1),
    (0x28, Instruction::Shr, 1),
    (0x29, Instruction::BNot, 1),
    (0x2d, Instruction::Sar, 1),
    (0x30, Instruction::LoadX, 1),
    (0x31, Instruction::StoreX, 1),
    (0x32, Instruction::Load(0), 2),
    (0x33, Instruction::Store(0), 2),
    (0x40, Instruction::Jmp(0), 3),
    (0x41, Instruction::Jz(0), 3),
    (0x42, Instruction::Jnz(0), 3),
    (0x43, Instruction::JumpDest, 1),
    (0x44, Instruction::JmpX, 1),
    (0x50, Instruction::Call(0), 3),
    (0x51, Instruction::Return, 1),
    (0x52, Instruction::CallX, 1),
    (0x60, Instruction::Sense(0), 2),
    (0x61, Instruction::Act(0), 2),
    (0x70, Instruction::Rand, 1),
    (0x71, Instruction::Gas, 1),
    (0xf0, Instruction::Trace, 1),
];

fn program(code: &[u8]) -> Program {
    let mut bytes = b"PBC1\x01\x00\x00\x00".to_vec();
    bytes.extend_from_slice(&u32::try_from(code.len()).unwrap().to_be_bytes());
    bytes.extend_from_slice(code);
    Program::from_bytes(&bytes).unwrap()
}

#[test]
fn decodes_all_43_instructions_and_sizes_from_specification() {
    assert_eq!(SPEC_B3.len(), 43);
    for &(opcode, expected, size) in SPEC_B3 {
        // Octets inconnus avant et après : le décodage doit rester local.
        let mut code = vec![0xff, opcode];
        code.resize(1 + size, 0);
        code.push(0xff);
        let program = program(&code);
        let instruction = program.decode_at(1).unwrap();
        assert_eq!(instruction, expected, "opcode {opcode:#04x}");
        assert_eq!(instruction.byte_len(), size, "opcode {opcode:#04x}");
        assert_eq!(program.code(), code);
    }
}

#[test]
fn classifies_every_possible_opcode_and_prioritizes_errors() {
    for opcode in u8::MIN..=u8::MAX {
        let program = program(&[opcode]);
        match SPEC_B3.iter().find(|&&(known, _, _)| known == opcode) {
            Some(&(_, expected, 1)) => assert_eq!(program.decode_at(0), Ok(expected)),
            Some(_) => assert_eq!(program.decode_at(0), Err(Fault::Truncated)),
            None => assert_eq!(program.decode_at(0), Err(Fault::BadOpcode)),
        }
        // Même si le code contient un opcode inconnu ou tronqué, pc est vérifié d'abord.
        for pc in [1, 2, usize::MAX] {
            assert_eq!(program.decode_at(pc), Err(Fault::PcOutOfRange));
        }
    }
}

#[test]
fn rejects_every_incomplete_immediate_argument() {
    for &(opcode, _, size) in SPEC_B3 {
        let mut code = vec![opcode];
        code.resize(size, 0);
        for end in 1..size {
            let program = program(&code[..end]);
            assert_eq!(program.decode_at(0), Err(Fault::Truncated));
        }
    }
}

#[test]
fn decodes_unsigned_16_bit_constants_in_big_endian() {
    for (bytes, expected) in [
        ([0, 0], 0),
        ([0, 1], 1),
        ([1, 0], 256),
        ([0x80, 0], 32768),
        ([0xff, 0xff], 65535),
    ] {
        let program = program(&[0x01, bytes[0], bytes[1]]);
        assert_eq!(program.decode_at(0), Ok(Instruction::Const(expected)));
        // Même 65535 reste décodable sans constantes : BadConst appartient à la VM.
        assert!(program.constants().is_empty());
    }
}

#[test]
fn decodes_signed_16_bit_arguments_in_big_endian_for_all_five_opcodes() {
    for (bytes, value) in [
        ([0, 0], 0),
        ([0, 1], 1),
        ([1, 0], 256),
        ([0x7f, 0xff], i16::MAX),
        ([0x80, 0], i16::MIN),
        ([0xff, 0xff], -1),
        ([0xff, 0xfe], -2),
    ] {
        for (opcode, expected) in [
            (0x02, Instruction::PushI16(value)),
            (0x40, Instruction::Jmp(value)),
            (0x41, Instruction::Jz(value)),
            (0x42, Instruction::Jnz(value)),
            (0x50, Instruction::Call(value)),
        ] {
            assert_eq!(
                program(&[opcode, bytes[0], bytes[1]]).decode_at(0),
                Ok(expected)
            );
        }
    }
}

#[test]
fn decodes_all_u8_arguments_without_validating_sensors_or_actions() {
    for value in u8::MIN..=u8::MAX {
        for (opcode, expected) in [
            (0x32, Instruction::Load(value)),
            (0x33, Instruction::Store(value)),
            (0x60, Instruction::Sense(value)),
            (0x61, Instruction::Act(value)),
        ] {
            assert_eq!(program(&[opcode, value]).decode_at(0), Ok(expected));
        }
    }
}

#[test]
fn can_decode_jumpdest_inside_a_previous_operand() {
    let program = program(&[0x02, 0, 0x43]);
    assert_eq!(program.decode_at(0), Ok(Instruction::PushI16(67)));
    assert_eq!(program.decode_at(2), Ok(Instruction::JumpDest));
}

#[test]
fn decoding_does_not_execute_halt_or_resolve_jumps() {
    let program = program(&[0x00, 0x40, 0x7f, 0xff, 0x10]);
    assert_eq!(program.decode_at(0), Ok(Instruction::Halt));
    // On peut demander un décodage après HALT ; seul l'exécuteur doit s'arrêter.
    assert_eq!(program.decode_at(1), Ok(Instruction::Jmp(i16::MAX)));
    assert_eq!(program.decode_at(4), Ok(Instruction::Add));
}

#[test]
fn can_follow_instruction_sizes_without_interpreting_operand_bytes_as_opcodes() {
    let program = program(&[0x02, 0xff, 0xff, 0x32, 255, 0x10, 0x00]);
    let mut pc = 0;
    for expected in [
        Instruction::PushI16(-1),
        Instruction::Load(255),
        Instruction::Add,
        Instruction::Halt,
    ] {
        let decoded = program.decode_at(pc).unwrap();
        assert_eq!(decoded, expected);
        pc += decoded.byte_len();
    }
    assert_eq!(pc, program.code().len());
    assert_eq!(program.decode_at(pc), Err(Fault::PcOutOfRange));
}
