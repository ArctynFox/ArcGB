use std::mem::discriminant;
use crate::datatypes::{CC, U3};
use super::memory::MemoryBus;
use super::Registers;

/**
 * Enum which allows type validation for target data used by instructions
 */
#[derive(Debug, Copy, Clone)]
pub enum TargetRegister {
    A,B,C,D,E,H,L,N8(i16),N16(i32),E8(i8),U3(u8),BC,DE,HL,HLAsPointer
}

impl TargetRegister {
    /**
     * Test if this `TargetRegister` is contained within a given set.
     *
     * | Parameter | Explanation                                                     |
     * | --------- | --------------------------------------------------------------- |
     * | `tr_set`  | The set of `TargetRegister` variants to check against as a box. |
     */
    pub fn is_contained_in(&self, tr_set: Box<[TargetRegister]>) -> bool {
        tr_set.iter().any(|tr| {
            discriminant(tr) == discriminant(self)
        })
    }
}

/**
 * Implementation of the GameBoy's CPU.
 */
pub struct CPU {
    pub registers: Registers,
    pub position_counter: u16,
    pub stack_pointer: u16,
    pub memory_bus: MemoryBus,
}

impl Default for CPU {
    fn default() -> Self {
        CPU {
            registers: Default::default(),
            position_counter: Default::default(),
            stack_pointer: Default::default(),
            memory_bus: MemoryBus::default(),
        }
    }
}

/**
 * Jumptable of instructions supported by the GameBoy as an enum.
 */
#[derive(Debug)]
pub enum Instruction {
    ADC(TargetRegister),
    ADD(TargetRegister),
    ADDHL(TargetRegister),
    AND(TargetRegister),
    BIT(TargetRegister, U3),
    CALL(TargetRegister),
    CALLCC(TargetRegister, CC),
    CCF(),
    JP(TargetRegister),
    SUB(TargetRegister),
}

impl CPU {
    /**
     * Execute the given instruction on the emulated CPU.
     *
     * | Parameter | Explanation                                                         |
     * | --------- | ------------------------------------------------------------------- |
     * | `instruction` | The instruction to execute along with its necessary parameters. |
     */
    pub fn execute(&mut self, instruction: Instruction) {
        let result: Result<(), String> = match &instruction {
            // accepts any target r8 register or n8 or HL address
            Instruction::ADC(target) => self.adc(*target),
            // accepts any target r8 register or n8 or HL address
            Instruction::ADD(target) => self.add(*target),
            // accepts any target r16 register or SP (TODO: SP functionality)
            Instruction::ADDHL(target) => self.addhl(*target),
            // accepts any target r8 register or HL address or n8
            Instruction::AND(target) => self.and(*target),
            // accepts any target r8 register or HL address and u3
            Instruction::BIT(target, bit)  => self.bit(*target, *bit),
            // accepts any target r16 register
            Instruction::CALL(target) => self.call(*target),
            // accepts any target r16 register and condition code
            Instruction::CALLCC(target, cc) => self.callcc(*target, *cc),
            Instruction::CCF() => self.ccf(),
            // accepts any n16
            Instruction::JP(target) => self.jp(*target),
            // accepts any target r8 register or n8 or HL address
            Instruction::SUB(target) => self.sub(*target),
        };
        result.expect(&*format!("Failed to execute instruction: {instruction:?}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_contained_in() {
        assert!(!TargetRegister::A.is_contained_in(Box::new([])));
        assert!(TargetRegister::A.is_contained_in(Box::new([TargetRegister::A])));
    }
}
