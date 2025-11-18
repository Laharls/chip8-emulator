use crate::{
    cpu::Cpu,
    memory::Memory,
    display::Display,
    keyboard::Keyboard,
    instruction::Instruction,
};

/// L'émulateur Chip-8 complet
/// Coordonne tous les composants (CPU, mémoire, affichage, clavier)
pub struct Chip8 {
    cpu: Cpu,          // Privé - accès via méthodes
    memory: Memory,    // Privé - accès via méthodes
    display: Display,  // Privé - accès via méthodes
    keyboard: Keyboard, // Privé - accès via méthodes
}

impl Chip8 {
    /// Crée un nouvel émulateur initialisé
    pub fn new() -> Self {
        Self {
            cpu: Cpu::new(),
            memory: Memory::new(),
            display: Display::new(),
            keyboard: Keyboard::new(),
        }
    }
    
    /// Réinitialise l'émulateur
    pub fn reset(&mut self) {
        self.cpu.reset();
        self.memory.reset();
        self.display.clear();
        self.keyboard.reset();
    }
    
    /// Charge une ROM en mémoire
    pub fn load_rom(&mut self, rom: &[u8]) {
        self.memory.load_rom(rom);
        self.cpu.pc = 0x200;
    }
    
    // ===== MÉTHODES HELPER POUR ACCÉDER AUX COMPOSANTS =====
    
    /// Lit un registre V
    fn get_register(&self, index: usize) -> u8 {
        self.cpu.v[index]
    }
    
    /// Écrit dans un registre V
    fn set_register(&mut self, index: usize, value: u8) {
        self.cpu.v[index] = value;
    }
    
    /// Obtient le registre I
    fn get_i(&self) -> u16 {
        self.cpu.i
    }
    
    /// Définit le registre I
    fn set_i(&mut self, value: u16) {
        self.cpu.i = value;
    }
    
    /// Obtient le Program Counter
    fn get_pc(&self) -> u16 {
        self.cpu.pc
    }
    
    /// Définit le Program Counter
    fn set_pc(&mut self, value: u16) {
        self.cpu.pc = value;
    }
    
    /// Incrémente le Program Counter
    fn increment_pc(&mut self, amount: u16) {
        self.cpu.pc += amount;
    }
    
    /// Push une adresse sur la pile
    fn push_stack(&mut self, address: u16) {
        self.cpu.push_stack(address);
    }
    
    /// Pop une adresse de la pile
    fn pop_stack(&mut self) -> u16 {
        self.cpu.pop_stack()
    }
    
    /// Obtient le delay timer
    fn get_delay_timer(&self) -> u8 {
        self.cpu.delay_timer
    }
    
    /// Définit le delay timer
    fn set_delay_timer(&mut self, value: u8) {
        self.cpu.delay_timer = value;
    }
    
    /// Définit le sound timer
    fn set_sound_timer(&mut self, value: u8) {
        self.cpu.sound_timer = value;
    }
    
    /// Lit un octet en mémoire
    fn read_memory(&self, address: u16) -> u8 {
        self.memory.read_byte(address)
    }
    
    /// Écrit un octet en mémoire
    fn write_memory(&mut self, address: u16, value: u8) {
        self.memory.write_byte(address, value);
    }
    
    /// Lit un mot (16 bits) en mémoire
    fn read_memory_word(&self, address: u16) -> u16 {
        self.memory.read_word(address)
    }
    
    /// Vérifie si une touche est pressée
    fn is_key_pressed(&self, key: u8) -> bool {
        self.keyboard.is_key_pressed(key)
    }
    
    /// Obtient la première touche pressée
    fn get_pressed_key(&self) -> Option<u8> {
        self.keyboard.get_pressed_key()
    }
    
    /// Efface l'écran
    fn clear_display(&mut self) {
        self.display.clear();
    }
    
    /// Dessine un sprite
    fn draw_sprite(&mut self, x: u8, y: u8, sprite: &[u8]) -> bool {
        self.display.draw_sprite(x, y, sprite)
    }
    
    // ===== CYCLE D'EXÉCUTION =====
    
    /// Exécute un cycle d'instruction (Fetch-Decode-Execute)
    pub fn cycle(&mut self) {
        // 1. FETCH : Lire l'instruction à l'adresse PC
        let opcode = self.read_memory_word(self.get_pc());
        
        // 2. DECODE : Décoder l'instruction
        let instruction = Instruction::decode(opcode);
        
        // 3. EXECUTE : Exécuter l'instruction
        self.execute_instruction(instruction);
    }
    
    /// Exécute une instruction décodée
    fn execute_instruction(&mut self, inst: Instruction) {
        let first_nibble = (inst.opcode & 0xF000) >> 12;
        
        match first_nibble {
            0x0 => self.execute_0xxx(inst),
            0x1 => self.execute_1nnn(inst),
            0x2 => self.execute_2nnn(inst),
            0x3 => self.execute_3xnn(inst),
            0x4 => self.execute_4xnn(inst),
            0x5 => self.execute_5xy0(inst),
            0x6 => self.execute_6xnn(inst),
            0x7 => self.execute_7xnn(inst),
            0x8 => self.execute_8xyn(inst),
            0x9 => self.execute_9xy0(inst),
            0xA => self.execute_annn(inst),
            0xB => self.execute_bnnn(inst),
            0xC => self.execute_cxnn(inst),
            0xD => self.execute_dxyn(inst),
            0xE => self.execute_exnn(inst),
            0xF => self.execute_fxnn(inst),
            _ => panic!("Opcode inconnu: 0x{:04X}", inst.opcode),
        }
    }
    
    // ===== IMPLÉMENTATION DES INSTRUCTIONS =====
    
    /// Instructions 0x0XXX
    fn execute_0xxx(&mut self, inst: Instruction) {
        match inst.opcode {
            0x00E0 => {
                // CLS - Clear screen
                self.clear_display();
                self.increment_pc(2);
            }
            0x00EE => {
                // RET - Return from subroutine
                let return_addr = self.pop_stack();
                self.set_pc(return_addr);
                self.increment_pc(2);
            }
            _ => {
                // 0x0NNN - SYS addr (ignoré)
                self.increment_pc(2);
            }
        }
    }
    
    /// 1NNN - JP addr : Jump to address NNN
    fn execute_1nnn(&mut self, inst: Instruction) {
        self.set_pc(inst.nnn);
    }
    
    /// 2NNN - CALL addr : Call subroutine at NNN
    fn execute_2nnn(&mut self, inst: Instruction) {
        self.push_stack(self.get_pc());
        self.set_pc(inst.nnn);
    }
    
    /// 3XNN - SE VX, byte : Skip next instruction if VX == NN
    fn execute_3xnn(&mut self, inst: Instruction) {
        if self.get_register(inst.x) == inst.nn {
            self.increment_pc(4);
        } else {
            self.increment_pc(2);
        }
    }
    
    /// 4XNN - SNE VX, byte : Skip next instruction if VX != NN
    fn execute_4xnn(&mut self, inst: Instruction) {
        if self.get_register(inst.x) != inst.nn {
            self.increment_pc(4);
        } else {
            self.increment_pc(2);
        }
    }
    
    /// 5XY0 - SE VX, VY : Skip next instruction if VX == VY
    fn execute_5xy0(&mut self, inst: Instruction) {
        if self.get_register(inst.x) == self.get_register(inst.y) {
            self.increment_pc(4);
        } else {
            self.increment_pc(2);
        }
    }
    
    /// 6XNN - LD VX, byte : Set VX = NN
    fn execute_6xnn(&mut self, inst: Instruction) {
        self.set_register(inst.x, inst.nn);
        self.increment_pc(2);
    }
    
    /// 7XNN - ADD VX, byte : Set VX = VX + NN
    fn execute_7xnn(&mut self, inst: Instruction) {
        let result = self.get_register(inst.x).wrapping_add(inst.nn);
        self.set_register(inst.x, result);
        self.increment_pc(2);
    }
    
    /// Instructions 8XYN (opérations arithmétiques et logiques)
    fn execute_8xyn(&mut self, inst: Instruction) {
        match inst.n {
            0x0 => {
                // LD VX, VY
                let value = self.get_register(inst.y);
                self.set_register(inst.x, value);
            }
            0x1 => {
                // OR VX, VY
                let result = self.get_register(inst.x) | self.get_register(inst.y);
                self.set_register(inst.x, result);
            }
            0x2 => {
                // AND VX, VY
                let result = self.get_register(inst.x) & self.get_register(inst.y);
                self.set_register(inst.x, result);
            }
            0x3 => {
                // XOR VX, VY
                let result = self.get_register(inst.x) ^ self.get_register(inst.y);
                self.set_register(inst.x, result);
            }
            0x4 => {
                // ADD VX, VY with carry
                let (result, overflow) = self.get_register(inst.x)
                    .overflowing_add(self.get_register(inst.y));
                self.set_register(inst.x, result);
                self.set_register(0xF, if overflow { 1 } else { 0 });
            }
            0x5 => {
                // SUB VX, VY with borrow
                let (result, borrow) = self.get_register(inst.x)
                    .overflowing_sub(self.get_register(inst.y));
                self.set_register(inst.x, result);
                self.set_register(0xF, if borrow { 0 } else { 1 });
            }
            0x6 => {
                // SHR VX
                let vx = self.get_register(inst.x);
                self.set_register(0xF, vx & 0x1);
                self.set_register(inst.x, vx >> 1);
            }
            0x7 => {
                // SUBN VX, VY
                let (result, borrow) = self.get_register(inst.y)
                    .overflowing_sub(self.get_register(inst.x));
                self.set_register(inst.x, result);
                self.set_register(0xF, if borrow { 0 } else { 1 });
            }
            0xE => {
                // SHL VX
                let vx = self.get_register(inst.x);
                self.set_register(0xF, (vx & 0x80) >> 7);
                self.set_register(inst.x, vx << 1);
            }
            _ => panic!("Opcode 8XY{:X} inconnu", inst.n),
        }
        self.increment_pc(2);
    }
    
    /// 9XY0 - SNE VX, VY : Skip next instruction if VX != VY
    fn execute_9xy0(&mut self, inst: Instruction) {
        if self.get_register(inst.x) != self.get_register(inst.y) {
            self.increment_pc(4);
        } else {
            self.increment_pc(2);
        }
    }
    
    /// ANNN - LD I, addr : Set I = NNN
    fn execute_annn(&mut self, inst: Instruction) {
        self.set_i(inst.nnn);
        self.increment_pc(2);
    }
    
    /// BNNN - JP V0, addr : Jump to address NNN + V0
    fn execute_bnnn(&mut self, inst: Instruction) {
        self.set_pc(inst.nnn + self.get_register(0) as u16);
    }
    
    /// CXNN - RND VX, byte : Set VX = random byte AND NN
    fn execute_cxnn(&mut self, inst: Instruction) {
        use std::time::{SystemTime, UNIX_EPOCH};
        let random = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos() as u8;
        
        self.set_register(inst.x, random & inst.nn);
        self.increment_pc(2);
    }
    
    /// DXYN - DRW VX, VY, nibble : Display sprite
    fn execute_dxyn(&mut self, inst: Instruction) {
        let x = self.get_register(inst.x);
        let y = self.get_register(inst.y);
        let height = inst.n;
        
        // Lire le sprite depuis la mémoire
        let mut sprite = Vec::new();
        for i in 0..height {
            sprite.push(self.read_memory(self.get_i() + i as u16));
        }
        
        // Dessiner et détecter collision
        let collision = self.draw_sprite(x, y, &sprite);
        self.set_register(0xF, if collision { 1 } else { 0 });
        
        self.increment_pc(2);
    }
    
    /// Instructions EX__
    fn execute_exnn(&mut self, inst: Instruction) {
        match inst.nn {
            0x9E => {
                // SKP VX
                if self.is_key_pressed(self.get_register(inst.x)) {
                    self.increment_pc(4);
                } else {
                    self.increment_pc(2);
                }
            }
            0xA1 => {
                // SKNP VX
                if !self.is_key_pressed(self.get_register(inst.x)) {
                    self.increment_pc(4);
                } else {
                    self.increment_pc(2);
                }
            }
            _ => panic!("Opcode EX{:02X} inconnu", inst.nn),
        }
    }
    
    /// Instructions FX__
    fn execute_fxnn(&mut self, inst: Instruction) {
        match inst.nn {
            0x07 => {
                // LD VX, DT
                self.set_register(inst.x, self.get_delay_timer());
            }
            0x0A => {
                // LD VX, K : Wait for key press
                if let Some(key) = self.get_pressed_key() {
                    self.set_register(inst.x, key);
                } else {
                    return; // Ne pas incrémenter PC
                }
            }
            0x15 => {
                // LD DT, VX
                self.set_delay_timer(self.get_register(inst.x));
            }
            0x18 => {
                // LD ST, VX
                self.set_sound_timer(self.get_register(inst.x));
            }
            0x1E => {
                // ADD I, VX
                let new_i = self.get_i() + self.get_register(inst.x) as u16;
                self.set_i(new_i);
            }
            0x29 => {
                // LD F, VX : Point I to sprite for digit VX
                self.set_i(0x050 + (self.get_register(inst.x) as u16 * 5));
            }
            0x33 => {
                // LD B, VX : Store BCD
                let value = self.get_register(inst.x);
                let i = self.get_i();
                self.write_memory(i, value / 100);
                self.write_memory(i + 1, (value / 10) % 10);
                self.write_memory(i + 2, value % 10);
            }
            0x55 => {
                // LD [I], VX : Store V0-VX in memory
                let i = self.get_i();
                for idx in 0..=inst.x {
                    self.write_memory(i + idx as u16, self.get_register(idx));
                }
            }
            0x65 => {
                // LD VX, [I] : Read V0-VX from memory
                let i = self.get_i();
                for idx in 0..=inst.x {
                    let value = self.read_memory(i + idx as u16);
                    self.set_register(idx, value);
                }
            }
            _ => panic!("Opcode FX{:02X} inconnu", inst.nn),
        }
        self.increment_pc(2);
    }
    
    // ===== API PUBLIQUE =====
    
    /// Met à jour les timers (appelé à 60 Hz)
    pub fn update_timers(&mut self) {
        self.cpu.update_timers();
    }
    
    /// Vérifie si l'écran doit être rafraîchi
    pub fn needs_redraw(&self) -> bool {
        self.display.needs_redraw
    }
    
    /// Obtient le buffer d'affichage pour le rendu
    pub fn get_display(&self) -> &[[bool; 64]; 32] {
        self.display.get_pixels()
    }
    
    /// Réinitialise le flag de redraw après avoir affiché
    pub fn clear_redraw_flag(&mut self) {
        self.display.clear_redraw_flag();
    }
    
    /// Définit l'état d'une touche
    pub fn set_key(&mut self, key: u8, pressed: bool) {
        self.keyboard.set_key(key, pressed);
    }
    
    /// Obtient l'état d'un registre (pour debug/tests)
    pub fn debug_get_register(&self, index: usize) -> u8 {
        self.get_register(index)
    }
    
    /// Obtient le PC (pour debug/tests)
    pub fn debug_get_pc(&self) -> u16 {
        self.get_pc()
    }
    
    /// Obtient le SP (pour debug/tests)
    pub fn debug_get_sp(&self) -> u8 {
        self.cpu.get_sp()
    }
    
    /// Obtient la pile (pour debug/tests)
    pub fn debug_get_stack(&self, index: usize) -> u16 {
        self.cpu.get_stack_value(index)
    }
}