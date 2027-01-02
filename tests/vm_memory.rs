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

#[test]
fn immediate_load_and_store_cover_all_256_cells() {
    let mut vm = Vm::new();

    for address in 0..=u8::MAX {
        let value = i16::from(address);
        let [high, low] = value.to_be_bytes();
        let code = vec![0x02, high, low, 0x33, address, 0x32, address, 0xf0, 0x00];
        let program = program(&code, &[]);
        let mut memory = [0; MEMORY_SIZE];
        memory[usize::from(address)] = -123;
        memory[(usize::from(address) + 1) % MEMORY_SIZE] = 456;

        let result = vm.run(&program, memory, 9).unwrap();

        assert_eq!(result.gas_used, 9, "address {address}");
        assert_eq!(result.fault, None, "address {address}");
        assert_eq!(result.mem[usize::from(address)], i64::from(address));
        assert_eq!(
            result.mem[(usize::from(address) + 1) % MEMORY_SIZE],
            456,
            "adjacent cell changed at address {address}"
        );
        assert_eq!(result.trace, vec![i64::from(address)]);
    }
}

#[test]
fn dynamic_load_and_store_use_stack_order_and_caller_memory() {
    let initial_memory = {
        let mut memory = [0; MEMORY_SIZE];
        memory[255] = -77;
        memory
    };
    let load_program = program(&[0x01, 0, 0, 0x30, 0xf0, 0x00], &[255]);
    let mut vm = Vm::new();
    let loaded = vm.run(&load_program, initial_memory, 6).unwrap();
    assert_eq!(loaded.gas_used, 6);
    assert_eq!(loaded.fault, None);
    assert_eq!(loaded.trace, vec![-77]);

    let store_program = program(
        &[0x01, 0, 0, 0x01, 0, 1, 0x31, 0x32, 255, 0xf0, 0x00],
        &[912, 255],
    );
    let stored = vm.run(&store_program, initial_memory, 11).unwrap();
    assert_eq!(stored.gas_used, 11);
    assert_eq!(stored.fault, None);
    assert_eq!(stored.mem[255], 912);
    assert_eq!(stored.trace, vec![912]);
}

#[test]
fn dynamic_memory_indices_outside_the_array_fault_without_writes() {
    for address in [-1, 256] {
        let load_program = program(&[0x01, 0, 0, 0x30, 0x00], &[address]);
        let mut vm = Vm::new();
        let loaded = vm.run(&load_program, [0; MEMORY_SIZE], 20).unwrap();
        assert_eq!(loaded.gas_used, 5);
        assert_eq!(loaded.fault, Some(Fault::OutOfBounds));

        let store_program = program(&[0x01, 0, 0, 0x01, 0, 1, 0x31, 0x00], &[777, address]);
        let stored = vm.run(&store_program, [0; MEMORY_SIZE], 20).unwrap();
        assert_eq!(stored.gas_used, 7);
        assert_eq!(stored.fault, Some(Fault::OutOfBounds));
        assert_eq!(stored.mem, [0; MEMORY_SIZE]);
    }
}

#[test]
fn dynamic_memory_instructions_require_their_stack_operands() {
    let mut vm = Vm::new();

    let load_program = program(&[0x30], &[]);
    let loaded = vm.run(&load_program, [0; MEMORY_SIZE], 4).unwrap();
    assert_eq!(loaded.gas_used, 4);
    assert_eq!(loaded.fault, Some(Fault::StackUnderflow));

    let store_program = program(&[0x31], &[]);
    let stored = vm.run(&store_program, [0; MEMORY_SIZE], 5).unwrap();
    assert_eq!(stored.gas_used, 5);
    assert_eq!(stored.fault, Some(Fault::StackUnderflow));
}

#[test]
fn each_execution_starts_from_the_memory_array_supplied_by_its_caller() {
    let program = program(&[0x32, 7, 0xf0, 0x00], &[]);
    let mut vm = Vm::new();

    let mut first_memory = [0; MEMORY_SIZE];
    first_memory[7] = 17;
    let first = vm.run(&program, first_memory, 4).unwrap();
    assert_eq!(first.trace, vec![17]);

    let mut second_memory = [0; MEMORY_SIZE];
    second_memory[7] = 29;
    let second = vm.run(&program, second_memory, 4).unwrap();
    assert_eq!(second.trace, vec![29]);
}
