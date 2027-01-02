use std::path::PathBuf;

use palestre::execution::MEMORY_SIZE;
use palestre::pbc::{Fault, Program};
use palestre::vm::Vm;
use serde::Deserialize;

#[derive(Deserialize)]
struct ExpectedFile {
    executions: Vec<ExpectedExecution>,
}

#[derive(Deserialize)]
struct ExpectedExecution {
    result: ExpectedResult,
}

#[derive(Deserialize)]
struct ExpectedResult {
    mem: Vec<i64>,
    gas_used: u16,
    fault: Option<String>,
    trace: Vec<i64>,
}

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

fn run(code: &[u8], constants: &[i64], budget: u16) -> palestre::execution::ExecutionResult {
    let program = program(code, constants);
    let mut vm = Vm::new();
    vm.run(&program, [0; MEMORY_SIZE], budget).unwrap()
}

#[test]
fn relative_jump_uses_next_instruction_and_accepts_jumpdest_inside_operand() {
    let result = run(&[0x40, 0, 1, 0x02, 0x43, 0x00], &[], 10);
    assert_eq!(result.gas_used, 3);
    assert_eq!(result.fault, None);

    let not_a_destination = run(&[0x40, 0, 0, 0x00], &[], 10);
    assert_eq!(not_a_destination.gas_used, 2);
    assert_eq!(not_a_destination.fault, Some(Fault::BadJump));
}

#[test]
fn relative_jumps_reject_targets_outside_code() {
    for displacement in [-4_i16, 1_i16] {
        let [high, low] = displacement.to_be_bytes();
        let result = run(&[0x40, high, low, 0x43], &[], 10);
        assert_eq!(result.gas_used, 2);
        assert_eq!(result.fault, Some(Fault::BadJump));
    }
}

#[test]
fn conditional_jumps_pop_condition_and_validate_only_taken_destinations() {
    let jz_taken = run(&[0x02, 0, 0, 0x41, 0, 2, 0x00, 0xff, 0x43, 0x00], &[], 10);
    assert_eq!(jz_taken.gas_used, 4);
    assert_eq!(jz_taken.fault, None);

    let jz_not_taken = run(&[0x02, 0, 1, 0x41, 0, 100, 0x00], &[], 10);
    assert_eq!(jz_not_taken.gas_used, 3);
    assert_eq!(jz_not_taken.fault, None);

    let jnz_taken = run(&[0x02, 0, 1, 0x42, 0, 2, 0x00, 0xff, 0x43, 0x00], &[], 10);
    assert_eq!(jnz_taken.gas_used, 4);
    assert_eq!(jnz_taken.fault, None);

    let jz_bad_target = run(&[0x02, 0, 0, 0x41, 0, 100, 0x00], &[], 10);
    assert_eq!(jz_bad_target.gas_used, 3);
    assert_eq!(jz_bad_target.fault, Some(Fault::BadJump));
}

#[test]
fn absolute_jump_checks_bounds_and_jumpdest_marker() {
    let valid = run(&[0x01, 0, 0, 0x44, 0x00, 0x43, 0x00], &[5], 10);
    assert_eq!(valid.gas_used, 5);
    assert_eq!(valid.fault, None);

    for address in [-1, 7, 4] {
        let result = run(&[0x01, 0, 0, 0x44, 0x00, 0x43], &[address], 10);
        assert_eq!(result.gas_used, 4);
        assert_eq!(result.fault, Some(Fault::BadJump));
    }
}

#[test]
fn relative_call_and_return_resume_after_call_without_marker_requirement() {
    let code = [
        0x50, 0, 6, // CALL subroutine at offset 9
        0x02, 0, 1, // continuation starts immediately after CALL
        0x10, 0xf0, 0x00, // add, trace, halt
        0x43, 0x02, 0, 41, 0x51, // function: JUMPDEST, push 41, RETURN
    ];

    let result = run(&code, &[], 30);
    assert_eq!(result.gas_used, 16);
    assert_eq!(result.fault, None);
    assert_eq!(result.trace, vec![42]);
}

#[test]
fn absolute_call_uses_stack_target_and_returns_to_next_byte() {
    let code = [
        0x01, 0, 0,    // target constant
        0x52, // CALLX
        0x02, 0, 1, // continuation
        0x10, 0xf0, 0x00, // add, trace, halt
        0x43, 0x02, 0, 41, 0x51, // subroutine
    ];

    let result = run(&code, &[10], 30);
    assert_eq!(result.gas_used, 18);
    assert_eq!(result.fault, None);
    assert_eq!(result.trace, vec![42]);

    let invalid = run(&[0x01, 0, 0, 0x52, 0x00], &[99], 20);
    assert_eq!(invalid.gas_used, 8);
    assert_eq!(invalid.fault, Some(Fault::BadJump));
}

#[test]
fn returns_and_calls_report_stack_faults_after_gas_is_charged() {
    let returned = run(&[0x51], &[], 10);
    assert_eq!(returned.gas_used, 4);
    assert_eq!(returned.fault, Some(Fault::CallStackUnderflow));

    let bad_call = run(&[0x50, 0, 0, 0x00], &[], 10);
    assert_eq!(bad_call.gas_used, 6);
    assert_eq!(bad_call.fault, Some(Fault::BadJump));

    let recursive_call = run(&[0x43, 0x50, 0xff, 0xfc], &[], 200);
    assert_eq!(recursive_call.gas_used, 119);
    assert_eq!(recursive_call.fault, Some(Fault::CallStackOverflow));
}

#[test]
fn a_tight_jump_loop_terminates_only_when_gas_runs_out() {
    let result = run(&[0x43, 0x40, 0xff, 0xfc], &[], 10);
    assert_eq!(result.gas_used, 10);
    assert_eq!(result.fault, Some(Fault::OutOfGas));
}

#[test]
fn supplied_jump_and_call_corpus_cases_match_expected_results() {
    let cases = [
        "019-jump-base-is-the-next-instruction",
        "020-jump-out-of-bounds",
        "021-jump-onto-the-last-byte",
        "022-jump-tight-loop",
        "023-call-stack-overflow",
        "024-call-return-without-a-frame",
    ];

    for case in cases {
        let case_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("corpus")
            .join("edge")
            .join(case);
        let program = Program::from_file(case_dir.join("program.pbc")).unwrap();
        let expected: ExpectedFile =
            serde_json::from_slice(&std::fs::read(case_dir.join("expected.json")).unwrap())
                .unwrap();
        let expected = &expected.executions[0].result;
        let mut vm = Vm::new();
        let result = vm.run(&program, [0; MEMORY_SIZE], 1000).unwrap();

        assert_eq!(result.mem.as_slice(), expected.mem, "{case}");
        assert_eq!(result.gas_used, expected.gas_used, "{case}");
        assert_eq!(
            result.fault.map(|fault| fault.to_string()),
            expected.fault,
            "{case}"
        );
        assert_eq!(result.trace, expected.trace, "{case}");
    }
}
