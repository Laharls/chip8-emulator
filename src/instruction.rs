/// Représente une instruction Chip-8 décodée
#[derive(Debug, Clone, Copy)]
pub struct Instruction {
    /// L'opcode complet (16 bits)
    pub opcode: u16,
    
    /// Adresse sur 12 bits (nnn)
    pub nnn: u16,
    
    /// Valeur sur 8 bits (nn ou kk)
    pub nn: u8,
    
    /// Valeur sur 4 bits (n)
    pub n: u8,
    
    /// Index du registre X (4 bits)
    pub x: usize,
    
    /// Index du registre Y (4 bits)
    pub y: usize,
}

impl Instruction {
    /// Décode un opcode en une instruction structurée
    pub fn decode(opcode: u16) -> Self {
        Self {
            opcode,
            nnn: opcode & 0x0FFF,              // 12 bits inférieurs
            nn: (opcode & 0x00FF) as u8,       // 8 bits inférieurs
            n: (opcode & 0x000F) as u8,        // 4 bits inférieurs
            x: ((opcode & 0x0F00) >> 8) as usize, // 2ème nibble
            y: ((opcode & 0x00F0) >> 4) as usize, // 3ème nibble
        }
    }
}