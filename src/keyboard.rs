use crate::constants::*;

/// Représente le clavier hexadécimal du Chip-8 (16 touches : 0-F)
pub struct Keyboard {
    /// État des touches : true = enfoncée, false = relâchée
    keys: [bool; KEY_COUNT],
}

impl Keyboard {
    /// Crée un nouveau clavier avec toutes les touches relâchées
    pub fn new() -> Self {
        Self {
            keys: [false; KEY_COUNT],
        }
    }
    
    /// Vérifie si une touche est enfoncée
    pub fn is_key_pressed(&self, key: u8) -> bool {
        if (key as usize) < KEY_COUNT {
            self.keys[key as usize]
        } else {
            false
        }
    }
    
    /// Définit l'état d'une touche
    pub fn set_key(&mut self, key: u8, pressed: bool) {
        if (key as usize) < KEY_COUNT {
            self.keys[key as usize] = pressed;
        }
    }
    
    /// Attend qu'une touche soit enfoncée et retourne son numéro
    /// Retourne None si aucune touche n'est enfoncée
    pub fn get_pressed_key(&self) -> Option<u8> {
        for (i, &pressed) in self.keys.iter().enumerate() {
            if pressed {
                return Some(i as u8);
            }
        }
        None
    }
    
    /// Réinitialise toutes les touches
    pub fn reset(&mut self) {
        self.keys = [false; KEY_COUNT];
    }
}