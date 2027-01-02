use palestre::execution::{
    ActionAttempt, ActionKind, Environment, EnvironmentError, ExecutionResult, Executor,
    MEMORY_SIZE,
};
use palestre::pbc::{Fault, Program};
use palestre::vm::Vm;

#[derive(Debug, PartialEq, Eq)]
enum Call {
    Sense(u8),
    Act(ActionKind, i64),
    Rand,
}

struct TestEnvironment {
    calls: Vec<Call>,
    sense_response: Result<i64, EnvironmentError>,
    act_response: Result<bool, EnvironmentError>,
    rand_response: Result<i64, EnvironmentError>,
}

impl TestEnvironment {
    fn new() -> Self {
        Self {
            calls: Vec::new(),
            sense_response: Ok(0),
            act_response: Ok(true),
            rand_response: Ok(0),
        }
    }
}

impl Environment for TestEnvironment {
    fn sense(&mut self, k: u8) -> Result<i64, EnvironmentError> {
        self.calls.push(Call::Sense(k));
        self.sense_response
    }

    fn act(&mut self, kind: ActionKind, arg: i64) -> Result<bool, EnvironmentError> {
        self.calls.push(Call::Act(kind, arg));
        self.act_response
    }

    fn rand(&mut self) -> Result<i64, EnvironmentError> {
        self.calls.push(Call::Rand);
        self.rand_response
    }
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

fn execute(
    vm: &mut Vm,
    environment: &mut dyn Environment,
    code: &[u8],
    constants: &[i64],
) -> Result<ExecutionResult, EnvironmentError> {
    Executor::execute(
        vm,
        &program(code, constants),
        [0; MEMORY_SIZE],
        1000,
        environment,
    )
}

#[test]
fn sense_and_rand_calls_reach_environment_in_order() {
    let mut vm = Vm::new();
    let mut environment = TestEnvironment::new();
    environment.sense_response = Ok(-12);
    environment.rand_response = Ok(73);

    let result = execute(
        &mut vm,
        &mut environment,
        &[0x60, 9, 0xf0, 0x70, 0xf0, 0x00],
        &[],
    )
    .unwrap();

    assert_eq!(environment.calls, vec![Call::Sense(9), Call::Rand]);
    assert_eq!(result.gas_used, 15);
    assert_eq!(result.fault, None);
    assert_eq!(result.trace, vec![-12, 73]);
}

#[test]
fn act_pushes_zero_or_one_and_records_the_attempt() {
    for (response, expected) in [(Ok(true), 1), (Ok(false), 0)] {
        let mut vm = Vm::new();
        let mut environment = TestEnvironment::new();
        environment.act_response = response;

        let result = execute(
            &mut vm,
            &mut environment,
            &[0x02, 0, 17, 0x61, 2, 0xf0, 0x00],
            &[],
        )
        .unwrap();

        assert_eq!(result.gas_used, 14);
        assert_eq!(result.fault, None);
        assert_eq!(result.trace, vec![expected]);
        assert_eq!(
            result.act,
            Some(ActionAttempt {
                kind: ActionKind::Drop,
                arg: 17,
                ok: response.unwrap(),
            })
        );
        assert_eq!(environment.calls, vec![Call::Act(ActionKind::Drop, 17)]);
    }
}

#[test]
fn a_failed_first_action_still_blocks_a_second_action() {
    let mut vm = Vm::new();
    let mut environment = TestEnvironment::new();
    environment.act_response = Ok(false);

    let result = execute(
        &mut vm,
        &mut environment,
        &[0x02, 0, 9, 0x61, 0, 0xf0, 0x02, 0, 3, 0x61, 1, 0x00],
        &[],
    )
    .unwrap();

    assert_eq!(result.gas_used, 27);
    assert_eq!(result.fault, Some(Fault::AlreadyActed));
    assert_eq!(result.trace, vec![0]);
    assert_eq!(
        result.act,
        Some(ActionAttempt {
            kind: ActionKind::Move,
            arg: 9,
            ok: false,
        })
    );
    assert_eq!(environment.calls, vec![Call::Act(ActionKind::Move, 9)]);
}

#[test]
fn invalid_action_id_faults_without_calling_environment() {
    let mut vm = Vm::new();
    let mut environment = TestEnvironment::new();

    let result = execute(&mut vm, &mut environment, &[0x02, 0, 8, 0x61, 4, 0x00], &[]).unwrap();

    assert_eq!(result.gas_used, 13);
    assert_eq!(result.fault, Some(Fault::BadAction));
    assert_eq!(result.act, None);
    assert!(environment.calls.is_empty());
}

#[test]
fn callback_fault_is_recorded_but_disconnection_is_propagated() {
    let mut vm = Vm::new();
    let mut faulting = TestEnvironment::new();
    faulting.sense_response = Err(EnvironmentError::Fault(Fault::BadSensor));

    let result = execute(&mut vm, &mut faulting, &[0x60, 0], &[]).unwrap();
    assert_eq!(result.gas_used, 8);
    assert_eq!(result.fault, Some(Fault::BadSensor));
    assert_eq!(faulting.calls, vec![Call::Sense(0)]);

    let mut disconnected = TestEnvironment::new();
    disconnected.rand_response = Err(EnvironmentError::Disconnected);
    assert_eq!(
        execute(&mut vm, &mut disconnected, &[0x70], &[]),
        Err(EnvironmentError::Disconnected)
    );
    assert_eq!(disconnected.calls, vec![Call::Rand]);
}

#[test]
fn executor_returns_raw_memory_gas_trace_and_fault_together() {
    let mut vm = Vm::new();
    let mut environment = TestEnvironment::new();
    let mut memory = [0; MEMORY_SIZE];
    memory[17] = -4;
    let program = program(&[0x02, 0, 5, 0xf0, 0x02, 0, 9, 0x33, 8, 0x03], &[]);

    let result = Executor::execute(&mut vm, &program, memory, 20, &mut environment).unwrap();

    let mut expected_memory = memory;
    expected_memory[8] = 9;
    assert_eq!(result.mem, expected_memory);
    assert_eq!(result.gas_used, 8);
    assert_eq!(result.fault, Some(Fault::StackUnderflow));
    assert_eq!(result.act, None);
    assert_eq!(result.trace, vec![5]);
}

#[test]
fn executor_restarts_pc_and_stacks_and_reuses_only_caller_memory() {
    let mut vm = Vm::new();
    let mut environment = TestEnvironment::new();
    let mut memory = [0; MEMORY_SIZE];
    memory[4] = 23;
    let sample_program = program(&[0x02, 0, 99, 0x33, 8, 0x32, 4, 0xf0, 0x00], &[]);

    let first = Executor::execute(&mut vm, &sample_program, memory, 20, &mut environment).unwrap();
    let second = Executor::execute(&mut vm, &sample_program, memory, 20, &mut environment).unwrap();

    let mut expected_memory = memory;
    expected_memory[8] = 99;
    assert_eq!(first, second);
    assert_eq!(first.mem, expected_memory);
    assert_eq!(first.gas_used, 9);
    assert_eq!(first.fault, None);
    assert_eq!(first.act, None);
    assert_eq!(first.trace, vec![23]);

    let drop_program = program(&[0x03], &[]);
    let next = Executor::execute(&mut vm, &drop_program, memory, 1, &mut environment).unwrap();
    assert_eq!(next.gas_used, 1);
    assert_eq!(next.fault, Some(Fault::StackUnderflow));
    assert_eq!(next.mem, memory);
}

#[test]
fn invalid_sensor_is_rejected_without_a_callback() {
    let mut vm = Vm::new();
    let mut environment = TestEnvironment::new();

    let result = execute(&mut vm, &mut environment, &[0x60, 14], &[]).unwrap();

    assert_eq!(result.gas_used, 8);
    assert_eq!(result.fault, Some(Fault::BadSensor));
    assert!(environment.calls.is_empty());
}

#[test]
fn action_callback_fault_is_not_converted_to_a_failed_action() {
    let mut vm = Vm::new();
    let mut environment = TestEnvironment::new();
    environment.act_response = Err(EnvironmentError::Fault(Fault::AlreadyActed));

    let result = execute(&mut vm, &mut environment, &[0x02, 0, 3, 0x61, 0], &[]).unwrap();

    assert_eq!(result.gas_used, 13);
    assert_eq!(result.fault, Some(Fault::AlreadyActed));
    assert_eq!(result.act, None);
    assert_eq!(environment.calls, vec![Call::Act(ActionKind::Move, 3)]);
}

#[test]
fn constx_pops_and_validates_its_index() {
    let mut vm = Vm::new();
    let mut environment = TestEnvironment::new();
    let valid = execute(
        &mut vm,
        &mut environment,
        &[0x02, 0, 0, 0x08, 0xf0, 0x00],
        &[i64::MIN],
    )
    .unwrap();
    assert_eq!(valid.gas_used, 4);
    assert_eq!(valid.fault, None);
    assert_eq!(valid.trace, vec![i64::MIN]);

    for index in [-1, 1] {
        let code = [0x02, (index >> 8) as u8, index as u8, 0x08, 0x00];
        let result = execute(&mut vm, &mut environment, &code, &[7]).unwrap();
        assert_eq!(result.gas_used, 3);
        assert_eq!(result.fault, Some(Fault::BadConst));
    }
}
