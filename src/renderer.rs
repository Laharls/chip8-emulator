use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::video::Window;

use crate::constants::{DISPLAY_WIDTH, DISPLAY_HEIGHT};

/// Système de rendu pour l'émulateur Chip-8
pub struct Renderer {
    /// Canvas SDL2 pour dessiner
    pub canvas: Canvas<Window>,
    
    /// Facteur d'agrandissement (scale)
    scale: u32,
    
    /// Couleur de fond (pixels éteints)
    bg_color: Color,
    
    /// Couleur des pixels allumés
    fg_color: Color,
}

impl Renderer {
    /// Crée un nouveau renderer avec une fenêtre SDL2
    pub fn new(sdl_context: &sdl2::Sdl, scale: u32) -> Result<Self, String> {
        let video_subsystem = sdl_context.video()?;
        
        let window_width = (DISPLAY_WIDTH as u32) * scale;
        let window_height = (DISPLAY_HEIGHT as u32) * scale;
        
        let window = video_subsystem
            .window("Chip-8 Emulator", window_width, window_height)
            .position_centered()
            .build()
            .map_err(|e| e.to_string())?;
        
        let canvas = window
            .into_canvas()
            .accelerated()
            .present_vsync()
            .build()
            .map_err(|e| e.to_string())?;
        
        Ok(Self {
            canvas,
            scale,
            bg_color: Color::RGB(0, 0, 0),
            fg_color: Color::RGB(255, 255, 255),
        })
    }
    
    /// Change les couleurs du rendu
    pub fn set_colors(&mut self, bg: Color, fg: Color) {
        self.bg_color = bg;
        self.fg_color = fg;
    }
    
    /// Dessine le buffer d'affichage du Chip-8
    pub fn draw(&mut self, display: &[[bool; DISPLAY_WIDTH]; DISPLAY_HEIGHT]) {
        // Efface l'écran avec la couleur de fond
        self.canvas.set_draw_color(self.bg_color);
        self.canvas.clear();
        
        // Dessine chaque pixel allumé
        self.canvas.set_draw_color(self.fg_color);
        
        for (y, row) in display.iter().enumerate() {
            for (x, &pixel) in row.iter().enumerate() {
                if pixel {
                    let rect = Rect::new(
                        (x as u32 * self.scale) as i32,
                        (y as u32 * self.scale) as i32,
                        self.scale,
                        self.scale,
                    );
                    
                    self.canvas.fill_rect(rect).unwrap();
                }
            }
        }
        
        self.canvas.present();
    }
    
    /// Efface l'écran
    pub fn clear(&mut self) {
        self.canvas.set_draw_color(self.bg_color);
        self.canvas.clear();
        self.canvas.present();
    }
}