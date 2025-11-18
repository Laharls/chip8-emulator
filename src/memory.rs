use crate::constants::*;

/// Représente chip8 memory RAM (4ko)
pub struct Memory {
    ram: [u8; MEMORY_SIZE],
}

impl Memory {
    /// Créer la mémoire avec fontset
    pub fn new() -> Self {
        let mut memory = Self {
            ram: [0; MEMORY_SIZE],
        };

        memory.ram[FONTSET_START..FONTSET_START + FONTSET.len()].copy_from_slice(&FONTSET);

        memory
    }

    pub fn read_byte(&self, address: u16) -> u8 {
        self.ram[address as usize]
    }

    pub fn write_byte(&mut self, address: u16, value: u8) {
        self.ram[address as usize] = value;
    }

    pub fn read_word(&self, address: u16) -> u16 {
        let high_byte  = self.ram[address as usize] as u16;
        let low_byte = self.ram[(address + 1) as usize] as u16;
        (high_byte << 8) | low_byte
    }

    /// Charge une ROM en mémoire à l'adresse 0x200
    pub fn load_rom(&mut self, rom: &[u8]) {
        let start = PROGRAM_START as usize;
        let end = start + rom.len();
        self.ram[start..end].copy_from_slice(rom);
    }

    pub fn reset(&mut self) {
        self.ram = [0; MEMORY_SIZE];
        self.ram[FONTSET_START..FONTSET_START + FONTSET.len()].copy_from_slice(&FONTSET);
    }
}