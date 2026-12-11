pub struct MemoryBus {
    pub memory: [u8; 0xFFFF]
}

impl Default for MemoryBus {
    fn default() -> MemoryBus {
        MemoryBus { memory: [0; 0xFFFF] }
    }
}

impl MemoryBus {
    pub fn read_byte(&self, addr: u16) -> u8 {
        self.memory[addr as usize]
    }

    pub fn write_byte(&mut self, addr: u16, value: u8) {
        self.memory[addr as usize] = value;
    }

    pub fn read_word(&self, addr: u16) -> u16 {
        (self.read_byte(addr) as u16) << 8 | (self.read_byte(addr + 1) as u16)
    }

    pub fn write_word(&mut self, addr: u16, value: u16) {
        self.write_byte(addr, (value & 0xFF) as u8);
    }

    pub fn read_word_big_endian(&self, addr: u16) -> u16 {
        (self.read_byte(addr) as u16) << 8 | (self.read_byte(addr + 1) as u16)
    }

    pub fn write_word_big_endian(&mut self, addr: u16, value: u16) {
        self.write_byte(addr, ((value & 0xFF00) >> 8) as u8);
        self.write_byte(addr - 1, (value & 0xFF) as u8);
    }
}

#[cfg(test)]
mod tests {
    use super::MemoryBus;

    #[test]
    fn test_read_byte() {
        let mut bus = MemoryBus::default();
        bus.memory[0x0000] = 175;

        assert_eq!(bus.read_byte(0x0000), 175);
    }
}