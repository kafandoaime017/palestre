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

    /// Exécute les premières instructions de B.3, y compris les opérations
    /// de pile, calculs, mémoire, GAS et TRACE.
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
        let mut call_stack = CallStack::new();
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

            let mut jump_target = None;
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
                Instruction::Dup => (|| -> Result<(), Fault> {
                    let value = data_stack.peek_from_top(0)?;
                    data_stack.ensure_push_capacity(1)?;
                    data_stack.push(value)
                })(),
                Instruction::Swap => (|| -> Result<(), Fault> {
                    let b = data_stack.pop()?;
                    let a = data_stack.pop()?;
                    data_stack.push(b)?;
                    data_stack.push(a)
                })(),
                Instruction::Over => (|| -> Result<(), Fault> {
                    data_stack.ensure_push_capacity(1)?;
                    let a = data_stack.peek_from_top(1)?;
                    data_stack.push(a)
                })(),
                Instruction::Rot => (|| -> Result<(), Fault> {
                    let c = data_stack.pop()?;
                    let b = data_stack.pop()?;
                    let a = data_stack.pop()?;
                    data_stack.push(b)?;
                    data_stack.push(c)?;
                    data_stack.push(a)
                })(),
                Instruction::Add => binary_op(&mut data_stack, |a, b| Ok(a.wrapping_add(b))),
                Instruction::Sub => binary_op(&mut data_stack, |a, b| Ok(a.wrapping_sub(b))),
                Instruction::Mul => binary_op(&mut data_stack, |a, b| Ok(a.wrapping_mul(b))),
                Instruction::Div => binary_op(&mut data_stack, |a, b| {
                    if b == 0 {
                        Err(Fault::DivByZero)
                    } else {
                        Ok(a.wrapping_div(b))
                    }
                }),
                Instruction::Mod => binary_op(&mut data_stack, |a, b| {
                    if b == 0 {
                        Err(Fault::DivByZero)
                    } else {
                        Ok(a.wrapping_rem(b))
                    }
                }),
                Instruction::Neg => unary_op(&mut data_stack, |value| value.wrapping_neg()),
                Instruction::Eq => {
                    binary_op(&mut data_stack, |a, b| Ok(if a == b { 1 } else { 0 }))
                }
                Instruction::Lt => binary_op(&mut data_stack, |a, b| Ok(if a < b { 1 } else { 0 })),
                Instruction::Gt => binary_op(&mut data_stack, |a, b| Ok(if a > b { 1 } else { 0 })),
                Instruction::Not => {
                    unary_op(&mut data_stack, |value| if value == 0 { 1 } else { 0 })
                }
                Instruction::And => binary_op(&mut data_stack, |a, b| Ok(a & b)),
                Instruction::Or => binary_op(&mut data_stack, |a, b| Ok(a | b)),
                Instruction::Xor => binary_op(&mut data_stack, |a, b| Ok(a ^ b)),
                Instruction::Shl => binary_op(&mut data_stack, |a, n| {
                    Ok(if (0..64).contains(&n) {
                        ((a as u64) << (n as u32)) as i64
                    } else {
                        0
                    })
                }),
                Instruction::Shr => binary_op(&mut data_stack, |a, n| {
                    Ok(if (0..64).contains(&n) {
                        ((a as u64) >> (n as u32)) as i64
                    } else {
                        0
                    })
                }),
                Instruction::BNot => unary_op(&mut data_stack, |value| !value),
                Instruction::Sar => binary_op(&mut data_stack, |a, n| {
                    Ok(if (0..64).contains(&n) {
                        a >> (n as u32)
                    } else if a < 0 {
                        -1
                    } else {
                        0
                    })
                }),
                Instruction::Load(address) => result
                    .mem
                    .get(usize::from(address))
                    .copied()
                    .ok_or(Fault::OutOfBounds)
                    .and_then(|value| data_stack.push(value)),
                Instruction::Store(address) => (|| -> Result<(), Fault> {
                    let value = data_stack.pop()?;
                    let cell = result
                        .mem
                        .get_mut(usize::from(address))
                        .ok_or(Fault::OutOfBounds)?;
                    *cell = value;
                    Ok(())
                })(),
                Instruction::LoadX => (|| -> Result<(), Fault> {
                    let address = data_stack.peek_from_top(0)?;
                    let index = memory_index(address)?;
                    let value = result.mem[index];
                    data_stack.pop()?;
                    data_stack.push(value)
                })(),
                Instruction::StoreX => (|| -> Result<(), Fault> {
                    let address = data_stack.peek_from_top(0)?;
                    let value = data_stack.peek_from_top(1)?;
                    let index = memory_index(address)?;
                    data_stack.pop()?;
                    data_stack.pop()?;
                    result.mem[index] = value;
                    Ok(())
                })(),
                Instruction::Jmp(displacement) => {
                    relative_target(program, pc, instruction.byte_len(), displacement).map(
                        |target| {
                            jump_target = Some(target);
                        },
                    )
                }
                Instruction::Jz(displacement) => (|| -> Result<(), Fault> {
                    if data_stack.pop()? == 0 {
                        jump_target = Some(relative_target(
                            program,
                            pc,
                            instruction.byte_len(),
                            displacement,
                        )?);
                    }
                    Ok(())
                })(),
                Instruction::Jnz(displacement) => (|| -> Result<(), Fault> {
                    if data_stack.pop()? != 0 {
                        jump_target = Some(relative_target(
                            program,
                            pc,
                            instruction.byte_len(),
                            displacement,
                        )?);
                    }
                    Ok(())
                })(),
                Instruction::JumpDest => Ok(()),
                Instruction::JmpX => (|| -> Result<(), Fault> {
                    let address = data_stack.pop()?;
                    jump_target = Some(absolute_target(program, address)?);
                    Ok(())
                })(),
                Instruction::Call(displacement) => (|| -> Result<(), Fault> {
                    call_stack.push(pc + instruction.byte_len())?;
                    jump_target = Some(relative_target(
                        program,
                        pc,
                        instruction.byte_len(),
                        displacement,
                    )?);
                    Ok(())
                })(),
                Instruction::Return => call_stack.pop().map(|address| jump_target = Some(address)),
                Instruction::CallX => (|| -> Result<(), Fault> {
                    let address = data_stack.pop()?;
                    call_stack.push(pc + instruction.byte_len())?;
                    jump_target = Some(absolute_target(program, address)?);
                    Ok(())
                })(),
                Instruction::Gas => data_stack.push(i64::from(gas_remaining)),
                Instruction::Trace => data_stack.pop().map(|value| result.trace.push(value)),
                _ => return Err(VmError::UnsupportedInstruction { pc, instruction }),
            };

            if let Err(fault) = execution {
                result.fault = Some(fault);
                return Ok(result);
            }

            pc = jump_target.unwrap_or_else(|| pc + instruction.byte_len());
        }
    }
}

fn gas_cost(instruction: Instruction) -> Option<u16> {
    match instruction {
        Instruction::Halt => Some(0),
        Instruction::Const(_)
        | Instruction::PushI16(_)
        | Instruction::Drop
        | Instruction::Dup
        | Instruction::Swap
        | Instruction::Over
        | Instruction::Rot => Some(1),
        Instruction::Store(_) => Some(4),
        Instruction::LoadX => Some(4),
        Instruction::StoreX => Some(5),
        Instruction::Load(_) => Some(3),
        Instruction::Jmp(_) | Instruction::Jz(_) | Instruction::Jnz(_) => Some(2),
        Instruction::JumpDest => Some(1),
        Instruction::JmpX => Some(3),
        Instruction::Call(_) => Some(6),
        Instruction::Return => Some(4),
        Instruction::CallX => Some(7),
        Instruction::Add
        | Instruction::Sub
        | Instruction::Mul
        | Instruction::Neg
        | Instruction::Eq
        | Instruction::Lt
        | Instruction::Gt
        | Instruction::Not
        | Instruction::And
        | Instruction::Or
        | Instruction::BNot => Some(2),
        Instruction::Div | Instruction::Mod => Some(7),
        Instruction::Xor => Some(4),
        Instruction::Shl => Some(3),
        Instruction::Shr | Instruction::Sar => Some(6),
        Instruction::Gas => Some(2),
        Instruction::Trace => Some(1),
        _ => None,
    }
}

fn unary_op(stack: &mut DataStack, operation: impl FnOnce(i64) -> i64) -> Result<(), Fault> {
    let value = stack.pop()?;
    stack.push(operation(value))
}

fn binary_op(
    stack: &mut DataStack,
    operation: impl FnOnce(i64, i64) -> Result<i64, Fault>,
) -> Result<(), Fault> {
    let b = stack.pop()?;
    let a = stack.pop()?;
    stack.push(operation(a, b)?)
}

fn memory_index(address: i64) -> Result<usize, Fault> {
    if (0..MEMORY_SIZE as i64).contains(&address) {
        Ok(address as usize)
    } else {
        Err(Fault::OutOfBounds)
    }
}

fn relative_target(
    program: &Program,
    pc: usize,
    instruction_len: usize,
    displacement: i16,
) -> Result<usize, Fault> {
    let target = pc as i64 + instruction_len as i64 + i64::from(displacement);
    if target < 0 || target >= program.code().len() as i64 {
        return Err(Fault::BadJump);
    }

    validate_jumpdest(program, target as usize)
}

fn absolute_target(program: &Program, address: i64) -> Result<usize, Fault> {
    if address < 0 || address >= program.code().len() as i64 {
        return Err(Fault::BadJump);
    }

    validate_jumpdest(program, address as usize)
}

fn validate_jumpdest(program: &Program, target: usize) -> Result<usize, Fault> {
    if program.code().get(target) == Some(&0x43) {
        Ok(target)
    } else {
        Err(Fault::BadJump)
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
