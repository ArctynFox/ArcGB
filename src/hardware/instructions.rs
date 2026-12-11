use std::mem::discriminant;
use crate::datatypes::{U3, CC};
use super::cpu::{TargetRegister, CPU};

const R8: [TargetRegister; 7] = [TargetRegister::A, TargetRegister::B, TargetRegister::C, TargetRegister::D, TargetRegister::E, TargetRegister::H, TargetRegister::L];
const R16: [TargetRegister; 3] = [TargetRegister::BC, TargetRegister::DE, TargetRegister::HL];
impl CPU {
    //-------------------INSTRUCTION FUNCTIONALITY START-------------------
    /**
     * Add the target and the value of the carry bit to the `A` register and put the result in the `A` register.
     *
     * | Parameter | Explanation                                                                   |
     * | --------- | ----------------------------------------------------------------------------- |
     * | `target`  | The target data to add to the `A` register. Accepts `r8`, `HLAsPointer`, `n8` |
     */
    pub fn adc(&mut self, target: TargetRegister) -> Result<(), String> {
        if !target_is_r8hln8(&target) {
            return Err(format_invalid_target_error(target));
        }

        let value = self.get_register_value(&target) as u8;
        // add the accumulator
        let (mid_value, did_overflow_add) = self.registers.a.overflowing_add(value);
        // add the value of the carry flag
        let (new_value, did_overflow_adc) = mid_value.overflowing_add(self.registers.f.carry as u8);

        // handle flags
        self.registers.f.zero = new_value == 0;
        self.registers.f.subtract = false;
        // the value of carry is considered when determining half_carry
        self.registers.f.half_carry = (self.registers.a & 0xF) as u16 + (value & 0xF) as u16 + self.registers.f.carry as u16 > 0xF;
        self.registers.f.carry = did_overflow_add || did_overflow_adc;
        self.registers.a = new_value;
        Ok(())
    }

    /**
     * Add the target to the `A` register and put the new value into the `A` register.
     *
     * | Parameter | Explanation                                                                       |
     * | --------- | --------------------------------------------------------------------------------- |
     * | `target`  | The target data to add to the `A` register. Accepts `r8`, `HLAsPointer`, and `n8` |
     */
    pub fn add(&mut self, target: TargetRegister) -> Result<(), String> {
        if !target_is_r8hln8(&target) {
            return Err(format_invalid_target_error(target))
        }

        let value = self.get_register_value(&target) as u8;
        let (new_value, did_overflow) = self.registers.a.overflowing_add(value);

        self.registers.f.zero = new_value == 0;
        self.registers.f.subtract = false;
        self.registers.f.half_carry = Self::did_half_carry(self.registers.a as usize, value as usize, 3, true);
        self.registers.f.carry = did_overflow;
        self.registers.a = new_value;
        Ok(())
    }

    /**
     * Add the target to the `HL` register and put the new value into the `HL` register.
     *
     * | Parameter | Explanation                                                                    |
     * | --------- | ------------------------------------------------------------------------------ |
     * | `target`  | The target data to add to the `HL` register. Accepts `r16` and `SP` (TODO: SP) |
     */
    pub fn addhl(&mut self, target: TargetRegister) -> Result<(), String> {
        if !target.is_contained_in(Box::new(R16)) {
            return Err(format_invalid_target_error(target))
        }

        let value = self.get_register_value(&target);
        let (new_value, did_overflow) = self.registers.get_hl().overflowing_add(value);

        self.registers.f.zero = new_value == 0;
        self.registers.f.subtract = false;
        self.registers.f.half_carry = Self::did_half_carry(self.registers.get_hl() as usize, value as usize,11, true);
        self.registers.f.carry = did_overflow;
        self.registers.set_hl(new_value);
        Ok(())
    }

    // TODO: implement
    // supported targets: e8
    pub fn addsp(&mut self, target: TargetRegister) -> Result<(), String> {
        if !target.is_contained_in(Box::new([TargetRegister::E8(0)])) {
            return Err(format_invalid_target_error(target))
        }
        todo!("addsp not yet implemented")
    }

    /**
     * Bitwise AND the target with the value in the A register and puts the result into the A register.
     *
     * | Parameter | Explanation                                                                                  |
     * | --------- | -------------------------------------------------------------------------------------------- |
     * | `target`  | The target data to AND with the value in the `A` register. Accepts `r8`, `HLAsPointer`, `n8` |
     */
    pub fn and(&mut self, target: TargetRegister) -> Result<(), String> {
        if !target_is_r8hln8(&target) {
            return Err(format_invalid_target_error(target))
        }
        let value = self.get_register_value(&target) as u8;
        self.registers.a = self.registers.a & value;

        // if target.is_contained_in(Box::new([TargetRegister::HLAsPointer, TargetRegister::N8(0)])) {
        //     todo!("clock not yet implemented")
        // }

        self.registers.f.zero = value == 0;
        self.registers.f.subtract = false;
        self.registers.f.half_carry = true;
        self.registers.f.carry = false;
        Ok(())
    }

    /**
     * Test if the given bit in the target is zero or not and put the result in the zero flag of the `F` register.
     *
     * | Parameter | Explanation                                                         |
     * | --------- | ------------------------------------------------------------------- |
     * | `target`  | The target data to perform the test on. Accepts `r8`, `HLAsPointer` |
     * | `bit`     | A `u3` representing the bit index in the target to test.            |
     */
    pub fn bit(&mut self, target: TargetRegister, bit: U3) -> Result<(), String> {
        if !target.is_contained_in(Box::new(R8)) && !target.is_contained_in(Box::new([TargetRegister::HLAsPointer])) {
            return Err(format_invalid_target_error(target))
        }
        let value = self.get_register_value(&target) as u8;

        self.registers.f.zero = value & bit.to_definition() == 0;
        self.registers.f.subtract = false;
        self.registers.f.half_carry = true;
        Ok(())
    }

    /**
     * Push the address of the next instruction to the stack, then execute an implicit JP n16.
     *
     * | Parameter | Explanation                                   |
     * | --------- | --------------------------------------------- |
     * | `target`  | The target address to jump to. Accepts `u16`. |
     */
    pub fn call(&mut self, target: TargetRegister) -> Result<(), String> {
        if !target.is_contained_in(Box::new([TargetRegister::N16(0)])) {
            return Err(format_invalid_target_error(target));
        }

        self.memory_bus.write_word_big_endian(self.stack_pointer, self.position_counter);
        self.stack_pointer -= 2;

        self.jp(target)
    }

    /**
     * If the given condition code is true, push the address of the next instruction to the stack, then executes an implicit JP n16.
     *
     * | Parameter | Explanation                                                  |
     * | --------- | ------------------------------------------------------------ |
     * | `target` | The target address to jump to. Accepts `u16`.                 |
     * | `condition_code` | The code of the condition to check in the f register. |
     */
    pub fn callcc(&mut self, target: TargetRegister, condition_code: CC) -> Result<(), String> {
        if !self.registers.f.check_condition_code(condition_code) {
            return Ok(());
        }
        self.call(target)
    }

    /**
     * Invert the carry flag.
     */
    pub fn ccf(&mut self) -> Result<(), String> {
        self.registers.f.carry = !self.registers.f.carry;
        Ok(())
    }

    /**
     * Jump instruction. Set the position counter to the target value.
     *
     * | Parameter | Explanation                                                  |
     * | --------- | ------------------------------------------------------------ |
     * | `target` | The target address to jump to. Accepts `u16`.                 |
     */
    pub fn jp(&mut self, target: TargetRegister) -> Result<(), String> {
        if !target.is_contained_in(Box::new([TargetRegister::N16(0), TargetRegister::HLAsPointer])) {
            return Err(format_invalid_target_error(target));
        }

        let value = self.get_register_value(&target);

        self.position_counter = value;
        Ok(())
    }

    /**
     * Subtract the given target's value from the `A` register and put the result into the `A` register.
     *
     * | Parameter | Explanation                                                                          |
     * | --------- | ------------------------------------------------------------------------------------ |
     * | `target`  | The target data to subtract from the `A` register. Accepts `r8`, `HLAsPointer`, `n8` |
     */
    pub fn sub(&mut self, target: TargetRegister) -> Result<(), String> {
        if !target_is_r8hln8(&target) {
            return Err(format_invalid_target_error(target))
        }

        let value = self.get_register_value(&target) as u8;
        let (new_value, did_underflow) = self.registers.a.overflowing_sub(value);

        self.registers.f.zero = new_value == 0;
        self.registers.f.subtract = true;
        self.registers.f.half_carry = Self::did_half_carry(self.registers.a as usize, value as usize, 3, false);
        self.registers.f.carry = did_underflow;
        self.registers.a = new_value;
        Ok(())
    }
    //-------------------INSTRUCTION FUNCTIONALITY END-------------------

    //----------------------HELPER FUNCTIONS START-----------------------
    /**
     * Retrieve the value from the target data.
     *
     * | Parameter | Explanation                                              |
     * | --------- | -------------------------------------------------------- |
     * | `target`  | A reference to the target data to retrieve a value from. |
     *
     * Returns `u16`: The value stored in the target. Numerical typecasting in rust does not modify the byte value so they can all be handled as a u16 here and then cast to the type necessary in the relevant functions.
     */
    fn get_register_value(&self, target: &TargetRegister) -> u16 {
        match target {
            TargetRegister::A => self.registers.a as u16,
            TargetRegister::B => self.registers.b as u16,
            TargetRegister::C => self.registers.c as u16,
            TargetRegister::D => self.registers.d as u16,
            TargetRegister::E => self.registers.e as u16,
            TargetRegister::H => self.registers.h as u16,
            TargetRegister::L => self.registers.l as u16,
            TargetRegister::N8(value) => *value as u16,
            TargetRegister::N16(value) => *value as u16,
            TargetRegister::E8(value) => *value as u16,
            TargetRegister::U3(value) => *value as u16,
            TargetRegister::BC => self.registers.get_bc(),
            TargetRegister::DE => self.registers.get_de(),
            TargetRegister::HL => self.registers.get_hl(),
            TargetRegister::HLAsPointer => self.memory_bus.memory[self.registers.get_hl() as usize] as u16,
        }
    }

    fn did_half_carry(a: usize, b: usize, carry_position: u8, is_addition: bool) -> bool {
        let mask = (1usize << carry_position) - 1;

        if is_addition {
            (a & mask) + (b & mask) > mask
        } else {
            (a & mask) < (b & mask)
        }
    }
}

fn target_is_r8hln8(target: &TargetRegister) -> bool {
    target.is_contained_in(Box::new([TargetRegister::A, TargetRegister::B, TargetRegister::C, TargetRegister::D, TargetRegister::E, TargetRegister::H, TargetRegister::L, TargetRegister::HLAsPointer, TargetRegister::N8(0)]))
}

fn format_invalid_target_error(target: TargetRegister) -> String {
    format!("Invalid target register: {target:?}")
}
//---------------------HELPER FUNCTIONS END-------------------------

#[cfg(test)]
mod tests {
    use crate::datatypes::U3;
    use crate::hardware::cpu::*;

    //---------------ADC START---------------
    #[test]
    fn test_adc() {
        let mut cpu = CPU::default();
        cpu.registers.f.carry = true;
        cpu.registers.a = 254;
        cpu.registers.d = 21;

        cpu.execute(Instruction::ADC(TargetRegister::D));

        assert_eq!(cpu.registers.a, 20);
        assert_eq!(cpu.registers.f.zero, false);
        assert_eq!(cpu.registers.f.subtract, false);
        assert_eq!(cpu.registers.f.carry, true);
        assert_eq!(cpu.registers.f.half_carry, true);
    }

    #[test]
    fn test_adc_no_flags() {
        let mut cpu = CPU::default();
        cpu.registers.a = 0b0000_0001;
        cpu.registers.d = 0b0000_0001;
        cpu.registers.f.carry = false;

        cpu.execute(Instruction::ADC(TargetRegister::D));

        assert_eq!(cpu.registers.a, 0b0000_0010);
        assert_eq!(cpu.registers.f.zero, false);
        assert_eq!(cpu.registers.f.subtract, false);
        assert_eq!(cpu.registers.f.carry, false);
        assert_eq!(cpu.registers.f.half_carry, false);
    }

    #[test]
    fn test_adc_carry_in_causes_half_carry() {
        let mut cpu = CPU::default();
        cpu.registers.a = 0b0000_1111;
        cpu.registers.d = 0b0000_0000;
        cpu.registers.f.carry = true;

        cpu.execute(Instruction::ADC(TargetRegister::D));

        assert_eq!(cpu.registers.a, 0b0001_0000);
        assert_eq!(cpu.registers.f.zero, false);
        assert_eq!(cpu.registers.f.subtract, false);
        assert_eq!(cpu.registers.f.carry, false);
        assert_eq!(cpu.registers.f.half_carry, true);
    }

    #[test]
    fn test_adc_carry_no_half_carry() {
        let mut cpu = CPU::default();
        cpu.registers.a = 0b1111_0000;
        cpu.registers.d = 0b0001_0000;
        cpu.registers.f.carry = false;

        cpu.execute(Instruction::ADC(TargetRegister::D));

        assert_eq!(cpu.registers.a, 0b0000_0000);
        assert_eq!(cpu.registers.f.zero, true);
        assert_eq!(cpu.registers.f.subtract, false);
        assert_eq!(cpu.registers.f.carry, true);
        assert_eq!(cpu.registers.f.half_carry, false);
    }
    //---------------ADC END----------------

    //--------------------ADD START-----------------------
    #[test]
    fn test_add() {
        let mut cpu = CPU::default();
        cpu.registers.a = 0b0000_1011;
        cpu.registers.b = 0b0111_1111;

        cpu.execute(Instruction::ADD(TargetRegister::B));

        assert_eq!(cpu.registers.a, 0b1000_1010);
        assert_eq!(cpu.registers.f.zero, false);
        assert_eq!(cpu.registers.f.subtract, false);
        assert_eq!(cpu.registers.f.carry, false);
        assert_eq!(cpu.registers.f.half_carry, true);
    }

    #[test]
    fn test_add_no_flags() {
        let mut cpu = CPU::default();
        cpu.registers.a = 0b0000_0001;

        cpu.execute(Instruction::ADD(TargetRegister::N8(0b0000_0010)));

        assert_eq!(cpu.registers.a, 0b0000_0011);
        assert_eq!(cpu.registers.f.zero, false);
        assert_eq!(cpu.registers.f.subtract, false);
        assert_eq!(cpu.registers.f.carry, false);
        assert_eq!(cpu.registers.f.half_carry, false);
    }

    #[test]
    fn test_add_carry_no_half_carry() {
        let mut cpu = CPU::default();
        cpu.registers.a = 0b1111_0000;
        cpu.registers.set_hl(724);
        cpu.memory_bus.memory[724] = 0b0010_0000;

        cpu.execute(Instruction::ADD(TargetRegister::HLAsPointer));

        assert_eq!(cpu.registers.a, 0b0001_0000);
        assert_eq!(cpu.registers.f.zero, false);
        assert_eq!(cpu.registers.f.subtract, false);
        assert_eq!(cpu.registers.f.carry, true);
        assert_eq!(cpu.registers.f.half_carry, false);
    }

    #[test]
    fn test_add_zero() {
        let mut cpu = CPU::default();
        cpu.registers.a = 0b1111_1111;
        cpu.registers.b = 0b0000_0001;

        cpu.execute(Instruction::ADD(TargetRegister::B));

        assert_eq!(cpu.registers.a, 0b0000_0000);
        assert_eq!(cpu.registers.f.zero, true);
        assert_eq!(cpu.registers.f.subtract, false);
        assert_eq!(cpu.registers.f.carry, true);
        assert_eq!(cpu.registers.f.half_carry, true);
    }
    //----------------ADD END-----------------

    //--------------ADDHL START---------------
    #[test]
    fn test_addhl() {
        let mut cpu = CPU::default();
        cpu.registers.set_hl(65535);
        cpu.registers.set_bc(255);

        cpu.execute(Instruction::ADDHL(TargetRegister::BC));

        assert_eq!(cpu.registers.get_hl(), 254);
        assert_eq!(cpu.registers.f.zero, false);
        assert_eq!(cpu.registers.f.subtract, false);
        assert_eq!(cpu.registers.f.carry, true);
        assert_eq!(cpu.registers.f.half_carry, true);
    }

    #[test]
    fn test_addhl_no_flags() {
        let mut cpu = CPU::default();
        cpu.registers.set_hl(0b0001_0000_0000_0000);
        cpu.registers.set_bc(0b0000_0000_0000_0001);
        cpu.registers.f.zero = false;

        cpu.execute(Instruction::ADDHL(TargetRegister::BC));

        assert_eq!(cpu.registers.get_hl(), 0b0001_0000_0000_0001);
        assert_eq!(cpu.registers.f.zero, false);
        assert_eq!(cpu.registers.f.subtract, false);
        assert_eq!(cpu.registers.f.carry, false);
        assert_eq!(cpu.registers.f.half_carry, false);
    }

    #[test]
    fn test_addhl_half_carry_no_carry() {
        let mut cpu = CPU::default();
        cpu.registers.set_hl(0b0000_1111_1111_1111);
        cpu.registers.set_bc(0b0000_0000_0000_0001);

        cpu.execute(Instruction::ADDHL(TargetRegister::BC));

        assert_eq!(cpu.registers.get_hl(), 0b0001_0000_0000_0000);
        assert_eq!(cpu.registers.f.subtract, false);
        assert_eq!(cpu.registers.f.carry, false);
        assert_eq!(cpu.registers.f.half_carry, true);
    }

    #[test]
    fn test_addhl_carry_no_half_carry() {
        let mut cpu = CPU::default();
        cpu.registers.set_hl(0b1111_0000_0000_0000);
        cpu.registers.set_bc(0b0001_0000_0000_0000);
        cpu.registers.f.zero = true;

        cpu.execute(Instruction::ADDHL(TargetRegister::BC));

        assert_eq!(cpu.registers.get_hl(), 0b0000_0000_0000_0000);
        assert_eq!(cpu.registers.f.zero, true);
        assert_eq!(cpu.registers.f.subtract, false);
        assert_eq!(cpu.registers.f.carry, true);
        assert_eq!(cpu.registers.f.half_carry, false);
    }
    //--------------ADDHL END---------------

    //--------------AND START---------------
    #[test]
    fn test_and() {
        let mut cpu = CPU::default();
        cpu.registers.a = 0b0110_0101;
        let num = 0b0010_0011;

        cpu.execute(Instruction::AND(TargetRegister::N8(num)));

        assert_eq!(cpu.registers.a, 0b0010_0001);
    }
    //---------------AND END----------------

    //--------------BIT START---------------
    #[test]
    fn test_bit_all_bits() {
        let mut cpu = CPU::default();
        cpu.registers.a = 0b1010_0101;

        for n in 0..7u8 {
            let bit = U3::from(n);

            let corresponding_bit = (cpu.registers.a >> n) & 0b0000_0001;
            let expected = corresponding_bit == 0;

            cpu.execute(Instruction::BIT(TargetRegister::A, bit));

            assert_eq!(cpu.registers.f.zero, expected);
            assert_eq!(cpu.registers.f.subtract, false);
            assert_eq!(cpu.registers.f.half_carry, true);
        }
    }
    //---------------BIT END----------------

    //--------------SUB START---------------
    #[test]
    fn test_sub() {
        let mut cpu = CPU::default();
        cpu.registers.a = 0b11010000;
        cpu.registers.d = 0b00100100;

        cpu.execute(Instruction::SUB(TargetRegister::D));

        assert_eq!(cpu.registers.a, 0b10101100);
        assert_eq!(cpu.registers.f.zero, false);
        assert_eq!(cpu.registers.f.subtract, true);
        assert_eq!(cpu.registers.f.carry, false);
        assert_eq!(cpu.registers.f.half_carry, true);
    }

    #[test]
    fn test_sub_no_borrow() {
        let mut cpu = CPU::default();
        cpu.registers.a = 0b0010_0000;
        cpu.registers.d = 0b0000_0001;

        cpu.execute(Instruction::SUB(TargetRegister::D));

        assert_eq!(cpu.registers.a, 0b0001_1111);
        assert_eq!(cpu.registers.f.zero, false);
        assert_eq!(cpu.registers.f.subtract, true);
        assert_eq!(cpu.registers.f.carry, false);
        assert_eq!(cpu.registers.f.half_carry, true);
    }

    #[test]
    fn test_sub_full_borrow() {
        let mut cpu = CPU::default();
        cpu.registers.a = 0b0000_0000;
        cpu.registers.d = 0b0000_0001;

        cpu.execute(Instruction::SUB(TargetRegister::D));

        assert_eq!(cpu.registers.a, 0b1111_1111);
        assert_eq!(cpu.registers.f.zero, false);
        assert_eq!(cpu.registers.f.subtract, true);
        assert_eq!(cpu.registers.f.carry, true);
        assert_eq!(cpu.registers.f.half_carry, true);
    }

    #[test]
    fn test_sub_zero() {
        let mut cpu = CPU::default();
        cpu.registers.a = 0b0101_0101;
        cpu.registers.d = 0b0101_0101;

        cpu.execute(Instruction::SUB(TargetRegister::D));

        assert_eq!(cpu.registers.a, 0b0000_0000);
        assert_eq!(cpu.registers.f.zero, true);
        assert_eq!(cpu.registers.f.subtract, true);
        assert_eq!(cpu.registers.f.carry, false);
        assert_eq!(cpu.registers.f.half_carry, false);
    }
    //--------------SUB END----------------

    #[test]
    fn test_did_half_carry() {
        // u8 half-carry: bit 3 -> bit 4
        assert!(CPU::did_half_carry(0b0000_1111, 0b0000_0001, 4, true));
        assert!(CPU::did_half_carry(0b0000_1000, 0b0000_1000, 4, true));
        assert!(!CPU::did_half_carry(0b0000_0111, 0b0000_0001, 4, true));
        assert!(!CPU::did_half_carry(0b0000_0010, 0b0000_0011, 4, true));

        // u8 half-borrow: bit 4 -> bit 3
        assert!(CPU::did_half_carry(0b0001_0000, 0b0000_0001, 4, false));
        assert!(CPU::did_half_carry(0b0010_0000, 0b0000_0001, 4, false));
        assert!(!CPU::did_half_carry(0b0001_0101, 0b0000_0011, 4, false));
        assert!(!CPU::did_half_carry(0b0000_0011, 0b0000_0010, 4, false));

        // ADD HL, rr half-carry: bit 11 -> bit 12
        assert!(CPU::did_half_carry(0b0000_1111_1111_1111, 0b0000_0000_0000_0001, 12, true));
        assert!(CPU::did_half_carry(0b0000_1000_0000_0000, 0b0000_1000_0000_0000, 12, true));
        assert!(!CPU::did_half_carry(0b0000_0111_1111_1111, 0b0000_0000_0000_0001, 12, true));

        // 16-bit subtraction half-borrow at bit 12
        assert!(CPU::did_half_carry(0b0001_0000_0000_0000, 0b0000_0000_0000_0001, 12, false));
        assert!(!CPU::did_half_carry(0b0001_0000_0000_0101, 0b0000_0000_0000_0011, 12, false));
        assert!(!CPU::did_half_carry(0b0000_0000_0000_0011, 0b0000_0000_0000_0010, 12, false));
    }
}