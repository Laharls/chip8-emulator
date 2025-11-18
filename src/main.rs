// Modules de l'émulateur
mod constants;
mod cpu;
mod memory;
mod display;
mod keyboard;
mod instruction;
mod chip8;

// Modules graphiques
mod renderer;
mod input_handler;
mod emulator;
mod rom_loader;

use emulator::EmulatorRunner;
use std::env;

fn main() {
    println!("=== Chip-8 Emulator ===\n");
    
    // Récupérer le chemin de la ROM depuis les arguments
    let args: Vec<String> = env::args().collect();
    
    if args.len() < 2 {
        println!("❌ Aucune ROM spécifiée !");
        println!("   Usage: cargo run --release <chemin_vers_rom.ch8>\n");
        
        rom_loader::print_available_roms();
        
        println!("💡 Exemples:");
        println!("   cargo run --release roms/tetris.ch8");
        println!("   cargo run --release roms/invaders.ch8");
        println!("   cargo run --release roms/pong.ch8\n");
        
        return;
    }
    
    let rom_path = &args[1];
    println!("📂 Chargement de: {}", rom_path);
    
    // Créer l'émulateur
    let mut emulator = EmulatorRunner::new(10)
        .expect("Erreur lors de l'initialisation de SDL2");
    
    // Charger la ROM
    if let Err(e) = emulator.load_rom_from_file(rom_path) {
        eprintln!("❌ {}", e);
        return;
    }
    
    // Lancer l'émulateur
    println!("🎮 Lancement de l'émulateur...\n");
    println!("💡 Touches: ESC=quitter, F5=reset\n");
    
    emulator.run().expect("Erreur lors de l'exécution");
}