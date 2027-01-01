use std::fmt;

use crate::execution::{ExecutionResult, MEMORY_SIZE};
use crate::pbc::{Fault, Instruction, Program};

use super::{CallStack, DataStack};

/// Exécution incrémentale des premières instructions de la VM.
///
/// Cette VM ne satisfait pas encore le contrat `Executor` : une instruction
/// valide mais non encore implémentée est signalée par `VmError`.
#[derive(Debug, Default)]
pub struct Vm;

impl Vm {
    pub const fn new() -> Self {
        Self
    }

    /// Exécute HALT, CONST, PUSHI16, DROP, GAS et TRACE.
    ///
    /// Les fautes normatives sont retournées dans `ExecutionResult::fault`.
    /// Le budget doit être positif. Une instruction connue mais non prise en
    /// charge retourne explicitement `VmError::UnsupportedInstruction`.
    pub fn run(
        &mut self,
        program: &Program,
        mem: [i64; MEMORY_SIZE],
        budget: u16,
    ) -> Result<ExecutionResult, VmError> {
        if budget == 0 {
            return Err(VmError::InvalidBudget);
        }

        let mut pc = 0;
        let mut data_stack = DataStack::new();
        let _call_stack = CallStack::new();
        let mut gas_remaining = budget;
        let mut result = ExecutionResult {
            mem,
            gas_used: 0,
            fault: None,
            act: None,
            trace: Vec::with_capacity(usize::from(budget)),
        };

        loop {
            let instruction = match program.decode_at(pc) {
                Ok(instruction) => instruction,
                Err(fault) => {
                    result.fault = Some(fault);
                    return Ok(result);
                }
            };

            let cost = match gas_cost(instruction) {
                Some(cost) => cost,
                None => return Err(VmError::UnsupportedInstruction { pc, instruction }),
            };

            if gas_remaining < cost {
                result.fault = Some(Fault::OutOfGas);
                return Ok(result);
            }

            gas_remaining -= cost;
            result.gas_used += cost;

            let execution = match instruction {
                Instruction::Halt => return Ok(result),
                Instruction::Const(index) => program
                    .constants()
                    .get(usize::from(index))
                    .copied()
                    .ok_or(Fault::BadConst)
                    .and_then(|value| data_stack.push(value)),
                Instruction::PushI16(value) => data_stack.push(i64::from(value)),
                Instruction::Drop => data_stack.pop().map(|_| ()),
                Instruction::Gas => data_stack.push(i64::from(gas_remaining)),
                Instruction::Trace => data_stack.pop().map(|value| result.trace.push(value)),
                _ => return Err(VmError::UnsupportedInstruction { pc, instruction }),
            };

            if let Err(fault) = execution {
                result.fault = Some(fault);
                return Ok(result);
            }

            pc += instruction.byte_len();
        }
    }
}

fn gas_cost(instruction: Instruction) -> Option<u16> {
    match instruction {
        Instruction::Halt => Some(0),
        Instruction::Const(_) | Instruction::PushI16(_) | Instruction::Drop => Some(1),
        Instruction::Gas => Some(2),
        Instruction::Trace => Some(1),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VmError {
    InvalidBudget,
    UnsupportedInstruction { pc: usize, instruction: Instruction },
}

impl fmt::Display for VmError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidBudget => formatter.write_str("gas budget must be positive"),
            Self::UnsupportedInstruction { pc, instruction } => {
                write!(
                    formatter,
                    "instruction {instruction:?} at pc {pc} is not implemented"
                )
            }
        }
    }
}

impl std::error::Error for VmError {}
