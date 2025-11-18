use crate::constants::*;

/// Représente l'écran du Chip-8 (64x32 pixels monochromes)
pub struct Display {
    /// Buffer d'affichage : true = pixel allumé, false = pixel éteint
    pixels: [[bool; DISPLAY_WIDTH]; DISPLAY_HEIGHT],
    
    /// Flag indiquant si l'écran doit être rafraîchi
    pub needs_redraw: bool,
}

impl Display {
    /// Crée un nouvel écran avec tous les pixels éteints
    pub fn new() -> Self {
        Self {
            pixels: [[false; DISPLAY_WIDTH]; DISPLAY_HEIGHT],
            needs_redraw: true, // Afficher l'écran vide au démarrage
        }
    }
    
    /// Efface l'écran (tous les pixels à false)
    pub fn clear(&mut self) {
        self.pixels = [[false; DISPLAY_WIDTH]; DISPLAY_HEIGHT];
        self.needs_redraw = true;
    }
    
    /// Dessine un sprite à la position (x, y)
    /// Retourne true si un pixel a été éteint (collision)
    pub fn draw_sprite(&mut self, x: u8, y: u8, sprite: &[u8]) -> bool {
        let mut collision = false;
        
        for (row, &sprite_byte) in sprite.iter().enumerate() {
            let y_pos = (y as usize + row) % DISPLAY_HEIGHT;
            
            for col in 0..8 {
                let x_pos = (x as usize + col) % DISPLAY_WIDTH;
                let pixel = (sprite_byte >> (7 - col)) & 1;
                
                if pixel == 1 {
                    // XOR : si le pixel était allumé, il s'éteint (collision)
                    if self.pixels[y_pos][x_pos] {
                        collision = true;
                    }
                    self.pixels[y_pos][x_pos] ^= true;
                }
            }
        }
        
        self.needs_redraw = true;
        collision
    }
    
    /// Obtient l'état d'un pixel
    pub fn get_pixel(&self, x: usize, y: usize) -> bool {
        self.pixels[y][x]
    }
    
    /// Obtient le buffer complet (pour le rendu)
    pub fn get_pixels(&self) -> &[[bool; DISPLAY_WIDTH]; DISPLAY_HEIGHT] {
        &self.pixels
    }
    
    /// Réinitialise le flag de redraw (appelé après le rendu)
    pub fn clear_redraw_flag(&mut self) {
        self.needs_redraw = false;
    }
}