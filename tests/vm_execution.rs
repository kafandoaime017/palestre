use palestre::execution::MEMORY_SIZE;
use palestre::pbc::{Fault, Instruction, Program};
use palestre::vm::{Vm, VmError};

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

fn empty_memory() -> [i64; MEMORY_SIZE] {
    [0; MEMORY_SIZE]
}

#[test]
fn halt_stops_normally_and_zero_cost_halt_works_after_gas_is_exhausted() {
    let program = program(&[0x02, 0, 42, 0x00, 0xff], &[]);
    let mut vm = Vm::new();

    let result = vm.run(&program, empty_memory(), 1).unwrap();

    assert_eq!(result.gas_used, 1);
    assert_eq!(result.fault, None);
    assert!(result.trace.is_empty());
}

#[test]
fn gas_is_charged_before_gas_and_trace_execute() {
    let program = program(&[0x71, 0xf0, 0x00], &[]);
    let mut vm = Vm::new();

    let result = vm.run(&program, empty_memory(), 5).unwrap();

    assert_eq!(result.gas_used, 3);
    assert_eq!(result.fault, None);
    assert_eq!(result.trace, vec![3]);
}

#[test]
fn insufficient_gas_refuses_the_instruction_without_charging_it() {
    let mut code = Vec::new();
    for _ in 0..65 {
        code.extend_from_slice(&[0x02, 0, 7]);
    }
    code.push(0x00);
    let program = program(&code, &[]);
    let mut vm = Vm::new();

    let result = vm.run(&program, empty_memory(), 64).unwrap();

    assert_eq!(result.gas_used, 64);
    assert_eq!(result.fault, Some(Fault::OutOfGas));
}

#[test]
fn decode_and_execution_faults_follow_their_gas_order() {
    let truncated = program(&[0x02, 0], &[]);
    let mut vm = Vm::new();
    let result = vm.run(&truncated, empty_memory(), 1).unwrap();
    assert_eq!(result.gas_used, 0);
    assert_eq!(result.fault, Some(Fault::Truncated));

    let underflow = program(&[0x03], &[]);
    let result = vm.run(&underflow, empty_memory(), 1).unwrap();
    assert_eq!(result.gas_used, 1);
    assert_eq!(result.fault, Some(Fault::StackUnderflow));
}

#[test]
fn each_run_starts_with_an_empty_stack_and_pc_zero() {
    let mut vm = Vm::new();
    let first = program(&[0x02, 0, 5, 0x00], &[]);
    assert_eq!(vm.run(&first, empty_memory(), 2).unwrap().fault, None);

    let second = program(&[0x03], &[]);
    let result = vm.run(&second, empty_memory(), 1).unwrap();
    assert_eq!(result.gas_used, 1);
    assert_eq!(result.fault, Some(Fault::StackUnderflow));
}

#[test]
fn unsupported_instruction_is_not_misreported_as_a_pbc_fault() {
    let program = program(&[0x08], &[]);
    let mut vm = Vm::new();

    assert_eq!(
        vm.run(&program, empty_memory(), 10),
        Err(VmError::UnsupportedInstruction {
            pc: 0,
            instruction: Instruction::ConstX,
        })
    );
}

#[test]
fn zero_budget_is_rejected() {
    let program = program(&[0x00], &[]);
    let mut vm = Vm::new();

    assert_eq!(
        vm.run(&program, empty_memory(), 0),
        Err(VmError::InvalidBudget)
    );
}
