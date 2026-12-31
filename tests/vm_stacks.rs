use palestre::pbc::Fault;
use palestre::vm::{CallStack, DataStack, CALL_STACK_CAPACITY, DATA_STACK_CAPACITY};

#[test]
fn data_stack_is_lifo_and_reports_underflow_and_overflow() {
    let mut stack = DataStack::new();
    assert_eq!(stack.pop(), Err(Fault::StackUnderflow));

    for value in 0..DATA_STACK_CAPACITY as i64 {
        assert_eq!(stack.push(value), Ok(()));
    }
    assert_eq!(stack.len(), DATA_STACK_CAPACITY);
    assert_eq!(stack.push(64), Err(Fault::StackOverflow));

    for value in (0..DATA_STACK_CAPACITY as i64).rev() {
        assert_eq!(stack.pop(), Ok(value));
    }
    assert!(stack.is_empty());
    assert_eq!(stack.pop(), Err(Fault::StackUnderflow));
}

#[test]
fn call_stack_is_lifo_and_reports_underflow_and_overflow() {
    let mut stack = CallStack::new();
    assert_eq!(stack.pop(), Err(Fault::CallStackUnderflow));

    for address in 0..CALL_STACK_CAPACITY {
        assert_eq!(stack.push(address), Ok(()));
    }
    assert_eq!(stack.len(), CALL_STACK_CAPACITY);
    assert_eq!(
        stack.push(CALL_STACK_CAPACITY),
        Err(Fault::CallStackOverflow)
    );

    for address in (0..CALL_STACK_CAPACITY).rev() {
        assert_eq!(stack.pop(), Ok(address));
    }
    assert!(stack.is_empty());
    assert_eq!(stack.pop(), Err(Fault::CallStackUnderflow));
}
