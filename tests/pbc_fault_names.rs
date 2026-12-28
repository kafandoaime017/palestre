//! Les noms affichés sont observables dans les résultats normatifs (B.5).

use palestre::pbc::Fault;

#[test]
fn fault_names_match_specification_b5() {
    let cases = [
        (Fault::BadHeader, "BadHeader"),
        (Fault::BadConst, "BadConst"),
        (Fault::BadOpcode, "BadOpcode"),
        (Fault::Truncated, "Truncated"),
        (Fault::PcOutOfRange, "PcOutOfRange"),
        (Fault::BadJump, "BadJump"),
        (Fault::StackUnderflow, "StackUnderflow"),
        (Fault::StackOverflow, "StackOverflow"),
        (Fault::CallStackOverflow, "CallStackOverflow"),
        (Fault::CallStackUnderflow, "CallStackUnderflow"),
        (Fault::OutOfGas, "OutOfGas"),
        (Fault::DivByZero, "DivByZero"),
        (Fault::OutOfBounds, "OutOfBounds"),
        (Fault::BadSensor, "BadSensor"),
        (Fault::BadAction, "BadAction"),
        (Fault::AlreadyActed, "AlreadyActed"),
    ];

    for (fault, expected) in cases {
        assert_eq!(fault.to_string(), expected);
    }
}
