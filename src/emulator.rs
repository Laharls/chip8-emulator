use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use std::time::{Duration, Instant};

use crate::chip8::Chip8;
use crate::renderer::Renderer;
use crate::input_handler;
use crate::rom_loader;

/// Fréquence d'exécution des instructions (Hz)
const CPU_FREQUENCY: u32 = 500;

/// Fréquence de mise à jour des timers (Hz)
const TIMER_FREQUENCY: u32 = 60;

/// Coordonne l'exécution de l'émulateur avec SDL2
pub struct EmulatorRunner {
    chip8: Chip8,
    renderer: Renderer,
    sdl_context: sdl2::Sdl,
}

impl EmulatorRunner {
    /// Crée un nouveau runner d'émulateur
    pub fn new(scale: u32) -> Result<Self, String> {
        let sdl_context = sdl2::init()?;
        let renderer = Renderer::new(&sdl_context, scale)?;
        let chip8 = Chip8::new();
        
        Ok(Self {
            chip8,
            renderer,
            sdl_context,
        })
    }
    
    /// Charge une ROM depuis un vecteur de bytes
    pub fn load_rom(&mut self, rom: Vec<u8>) {
        self.chip8.load_rom(&rom);
        println!("✓ ROM chargée ({} octets)", rom.len());
    }
    
    /// Charge une ROM depuis un fichier
    pub fn load_rom_from_file(&mut self, path: &str) -> Result<(), String> {
        let rom = rom_loader::load_rom_from_file(path)
            .map_err(|e| format!("Erreur chargement ROM: {}", e))?;
        self.load_rom(rom);
        Ok(())
    }
    
    /// Lance la boucle principale de l'émulateur
    pub fn run(&mut self) -> Result<(), String> {
        input_handler::print_keymap();
        
        let mut event_pump = self.sdl_context.event_pump()?;
        
        let cpu_interval = Duration::from_micros(1_000_000 / CPU_FREQUENCY as u64);
        let timer_interval = Duration::from_micros(1_000_000 / TIMER_FREQUENCY as u64);
        
        let mut last_cpu_time = Instant::now();
        let mut last_timer_time = Instant::now();
        
        'running: loop {
            // === GESTION DES ÉVÉNEMENTS ===
            for event in event_pump.poll_iter() {
                match event {
                    Event::Quit { .. } => break 'running,
                    
                    Event::KeyDown { keycode: Some(Keycode::Escape), .. } => {
                        break 'running
                    }
                    
                    Event::KeyDown { keycode: Some(Keycode::F5), .. } => {
                        self.chip8.reset();
                        println!("🔄 Reset de l'émulateur");
                    }
                    
                    Event::KeyDown { keycode: Some(key), .. } => {
                        if let Some(chip8_key) = input_handler::keycode_to_chip8(key) {
                            self.chip8.set_key(chip8_key, true);
                        }
                    }
                    
                    Event::KeyUp { keycode: Some(key), .. } => {
                        if let Some(chip8_key) = input_handler::keycode_to_chip8(key) {
                            self.chip8.set_key(chip8_key, false);
                        }
                    }
                    
                    _ => {}
                }
            }
            
            // === EXÉCUTION DU CPU ===
            let now = Instant::now();
            if now.duration_since(last_cpu_time) >= cpu_interval {
                self.chip8.cycle();
                last_cpu_time = now;
            }
            
            // === MISE À JOUR DES TIMERS ===
            if now.duration_since(last_timer_time) >= timer_interval {
                self.chip8.update_timers();
                last_timer_time = now;
            }
            
            // === RENDU ===
            if self.chip8.needs_redraw() {
                self.renderer.draw(self.chip8.get_display());
                self.chip8.clear_redraw_flag();
            }
            
            std::thread::sleep(Duration::from_micros(100));
        }
        
        println!("\n✓ Émulateur arrêté");
        Ok(())
    }
}