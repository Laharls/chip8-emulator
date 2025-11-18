use crate::constants::*;

/// Représente le CPU du Chip-8
/// Contient les registres, compteurs, pile et timers
pub struct Cpu {
    /// Registres généraux V0 à VF (VF est utilisé comme flag)
    pub v: [u8; REGISTER_COUNT],
    
    /// Registre d'adresse I (16 bits, pour pointer en mémoire)
    pub i: u16,
    
    /// Program Counter - pointe vers l'instruction courante
    pub pc: u16,
    
    /// Stack Pointer - pointe vers le sommet de la pile
    sp: u8,
    
    /// Pile pour sauvegarder les adresses de retour (16 niveaux max)
    stack: [u16; STACK_SIZE],
    
    /// Delay timer (se décrémente à 60 Hz)
    pub delay_timer: u8,
    
    /// Sound timer (émet un son tant que > 0, se décrémente à 60 Hz)
    pub sound_timer: u8,
}

impl Cpu {
    /// Crée un nouveau CPU avec tous les registres initialisés à 0
    pub fn new() -> Self {
        Self {
            v: [0; REGISTER_COUNT],
            i: 0,
            pc: PROGRAM_START,
            sp: 0,
            stack: [0; STACK_SIZE],
            delay_timer: 0,
            sound_timer: 0,
        }
    }
    
    /// Réinitialise le CPU à son état initial
    pub fn reset(&mut self) {
        self.v = [0; REGISTER_COUNT];
        self.i = 0;
        self.pc = PROGRAM_START;
        self.sp = 0;
        self.stack = [0; STACK_SIZE];
        self.delay_timer = 0;
        self.sound_timer = 0;
    }
    
    /// Décrémente les timers (appelé à 60 Hz)
    pub fn update_timers(&mut self) {
        if self.delay_timer > 0 {
            self.delay_timer -= 1;
        }
        
        if self.sound_timer > 0 {
            self.sound_timer -= 1;
        }
    }
    
    // ===== MÉTHODES POUR LA PILE =====
    
    /// Push une adresse sur la pile
    pub fn push_stack(&mut self, address: u16) {
        if self.sp >= STACK_SIZE as u8 {
            panic!("Stack overflow! Maximum {} niveaux d'appels", STACK_SIZE);
        }
        self.stack[self.sp as usize] = address;
        self.sp += 1;
    }
    
    /// Pop une adresse de la pile
    pub fn pop_stack(&mut self) -> u16 {
        if self.sp == 0 {
            panic!("Stack underflow! Tentative de pop sur une pile vide");
        }
        self.sp -= 1;
        self.stack[self.sp as usize]
    }
    
    /// Obtient le stack pointer (pour debug)
    pub fn get_sp(&self) -> u8 {
        self.sp
    }
    
    /// Obtient une valeur de la pile à un index donné (pour debug)
    pub fn get_stack_value(&self, index: usize) -> u16 {
        if index >= STACK_SIZE {
            panic!("Index de pile invalide: {}", index);
        }
        self.stack[index]
    }
}