use palestre::execution::MEMORY_SIZE;
use palestre::pbc::{Fault, Program};
use palestre::vm::Vm;

fn program(code: &[u8], constants: &[i64]) -> Program {
    let mut bytes = vec![b'P', b'B', b'C', b'1', 1, 0];
    bytes.extend_from_slice(&(constants.len() as u16).to_be_bytes());
    for constant in constants {
        bytes.extend_from_slice(&constant.to_be_bytes());
    }
    bytes.extend_from_slice(&(code.len() as u32).to_be_bytes());
    bytes.extend_from_slice(code);
    Program::from_bytes(&bytes).expect("test program must be valid PBC")
}

fn constant(code: &mut Vec<u8>, index: u16) {
    code.push(0x01);
    code.extend_from_slice(&index.to_be_bytes());
}

fn run_success(code: &[u8], constants: &[i64]) -> Vec<i64> {
    let program = program(code, constants);
    let mut vm = Vm::new();
    let result = vm.run(&program, [0; MEMORY_SIZE], 1000).unwrap();
    assert_eq!(result.fault, None);
    result.trace
}

#[test]
fn stack_manipulation_instructions_follow_the_specification_order() {
    let values = [10, 20, 30];

    let mut code = Vec::new();
    constant(&mut code, 0);
    code.extend_from_slice(&[0x04, 0xf0, 0xf0, 0x00]);
    assert_eq!(run_success(&code, &values), vec![10, 10]);

    let mut code = Vec::new();
    constant(&mut code, 0);
    constant(&mut code, 1);
    code.extend_from_slice(&[0x05, 0xf0, 0xf0, 0x00]);
    assert_eq!(run_success(&code, &values), vec![10, 20]);

    let mut code = Vec::new();
    constant(&mut code, 0);
    constant(&mut code, 1);
    code.extend_from_slice(&[0x06, 0xf0, 0xf0, 0xf0, 0x00]);
    assert_eq!(run_success(&code, &values), vec![10, 20, 10]);

    let mut code = Vec::new();
    constant(&mut code, 0);
    constant(&mut code, 1);
    constant(&mut code, 2);
    code.extend_from_slice(&[0x07, 0xf0, 0xf0, 0xf0, 0x00]);
    assert_eq!(run_success(&code, &values), vec![10, 30, 20]);
}

#[test]
fn wrapping_arithmetic_signed_division_and_remainder_are_exact() {
    let values = [12, 5, i64::MAX, 1, i64::MIN, -1, -7, 3];
    let mut code = Vec::new();

    constant(&mut code, 0);
    constant(&mut code, 1);
    code.push(0x11);
    code.push(0xf0);

    constant(&mut code, 2);
    constant(&mut code, 3);
    code.push(0x10);
    code.push(0xf0);

    constant(&mut code, 4);
    constant(&mut code, 5);
    code.extend_from_slice(&[0x13, 0xf0]);

    constant(&mut code, 4);
    constant(&mut code, 5);
    code.extend_from_slice(&[0x14, 0xf0]);

    constant(&mut code, 6);
    constant(&mut code, 7);
    code.extend_from_slice(&[0x13, 0xf0]);

    constant(&mut code, 6);
    constant(&mut code, 7);
    code.extend_from_slice(&[0x14, 0xf0]);

    constant(&mut code, 4);
    code.extend_from_slice(&[0x15, 0xf0, 0x00]);

    assert_eq!(
        run_success(&code, &values),
        vec![7, i64::MIN, i64::MIN, 0, -2, -1, i64::MIN]
    );
}

#[test]
fn division_by_zero_faults_after_charging_its_cost() {
    let values = [123, 0];
    let mut code = Vec::new();
    constant(&mut code, 0);
    constant(&mut code, 1);
    code.extend_from_slice(&[0x13, 0x00]);
    let program = program(&code, &values);
    let mut vm = Vm::new();

    let result = vm.run(&program, [0; MEMORY_SIZE], 20).unwrap();

    assert_eq!(result.gas_used, 9);
    assert_eq!(result.fault, Some(Fault::DivByZero));
}

#[test]
fn comparisons_and_logical_not_use_signed_and_boolean_results() {
    let values = [5, 5, -3, 4, 3, 2, 0, -9];
    let mut code = Vec::new();

    constant(&mut code, 0);
    constant(&mut code, 1);
    code.extend_from_slice(&[0x20, 0xf0]);

    constant(&mut code, 2);
    constant(&mut code, 3);
    code.extend_from_slice(&[0x21, 0xf0]);

    constant(&mut code, 2);
    constant(&mut code, 3);
    code.extend_from_slice(&[0x22, 0xf0]);

    constant(&mut code, 6);
    code.extend_from_slice(&[0x23, 0xf0]);

    constant(&mut code, 7);
    code.extend_from_slice(&[0x23, 0xf0, 0x00]);

    assert_eq!(run_success(&code, &values), vec![1, 1, 0, 1, 0]);

    let values = [i64::MIN, 0];
    let mut code = Vec::new();
    constant(&mut code, 0);
    constant(&mut code, 1);
    code.extend_from_slice(&[0x21, 0xf0, 0x00]);
    assert_eq!(run_success(&code, &values), vec![1]);
}

#[test]
fn bitwise_operations_and_shift_edge_cases_match_b6() {
    let values = [12, 10, 0, 1, -1, 3, -7, 64, 5, -1];
    let mut code = Vec::new();

    constant(&mut code, 0);
    constant(&mut code, 1);
    code.extend_from_slice(&[0x24, 0xf0]);

    constant(&mut code, 0);
    constant(&mut code, 1);
    code.extend_from_slice(&[0x25, 0xf0]);

    constant(&mut code, 0);
    constant(&mut code, 1);
    code.extend_from_slice(&[0x26, 0xf0]);

    constant(&mut code, 2);
    code.extend_from_slice(&[0x29, 0xf0]);

    constant(&mut code, 3);
    constant(&mut code, 5);
    code.extend_from_slice(&[0x27, 0xf0]);

    constant(&mut code, 4);
    constant(&mut code, 3);
    code.extend_from_slice(&[0x28, 0xf0]);

    constant(&mut code, 6);
    constant(&mut code, 3);
    code.extend_from_slice(&[0x2d, 0xf0]);

    constant(&mut code, 3);
    constant(&mut code, 9);
    code.extend_from_slice(&[0x27, 0xf0]);

    constant(&mut code, 4);
    constant(&mut code, 7);
    code.extend_from_slice(&[0x28, 0xf0]);

    constant(&mut code, 8);
    constant(&mut code, 7);
    code.extend_from_slice(&[0x2d, 0xf0]);

    constant(&mut code, 4);
    constant(&mut code, 7);
    code.extend_from_slice(&[0x2d, 0xf0, 0x00]);

    assert_eq!(
        run_success(&code, &values),
        vec![8, 14, 6, -1, 8, i64::MAX, -4, 0, 0, 0, -1]
    );
}

#[test]
fn growing_stack_operations_report_overflow_and_missing_operands_underflow() {
    let mut code = Vec::new();
    for _ in 0..64 {
        code.extend_from_slice(&[0x02, 0, 1]);
    }
    code.extend_from_slice(&[0x04, 0x00]);
    let full_stack_program = program(&code, &[]);
    let mut vm = Vm::new();

    let result = vm.run(&full_stack_program, [0; MEMORY_SIZE], 65).unwrap();
    assert_eq!(result.gas_used, 65);
    assert_eq!(result.fault, Some(Fault::StackOverflow));

    for (opcode, required_items) in [(0x04, 1), (0x05, 2), (0x06, 2), (0x07, 3)] {
        let code = vec![opcode, 0x00];
        let program = program(&code, &[]);
        let mut vm = Vm::new();
        let result = vm.run(&program, [0; MEMORY_SIZE], 10).unwrap();
        assert_eq!(
            result.fault,
            Some(Fault::StackUnderflow),
            "opcode {opcode:#x} requires {required_items} values"
        );
    }
}
