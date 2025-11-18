use sdl2::keyboard::Keycode;

/// Convertit une touche SDL en touche Chip-8 (0x0 à 0xF)
/// 
/// Mapping du clavier :
/// ```
/// Clavier Chip-8:     Clavier PC (QWERTY):
/// 1 2 3 C             1 2 3 4
/// 4 5 6 D             Q W E R
/// 7 8 9 E             A S D F
/// A 0 B F             Z X C V
/// ```
pub fn keycode_to_chip8(key: Keycode) -> Option<u8> {
    match key {
        // Rangée 1
        Keycode::Num1 => Some(0x1),
        Keycode::Num2 => Some(0x2),
        Keycode::Num3 => Some(0x3),
        Keycode::Num4 => Some(0xC),
        
        // Rangée 2 (QWER)
        Keycode::Q => Some(0x4),
        Keycode::W => Some(0x5),
        Keycode::E => Some(0x6),
        Keycode::R => Some(0xD),
        
        // Rangée 3 (ASDF)
        Keycode::A => Some(0x7),
        Keycode::S => Some(0x8),
        Keycode::D => Some(0x9),
        Keycode::F => Some(0xE),
        
        // Rangée 4 (ZXCV)
        Keycode::Z => Some(0xA),
        Keycode::X => Some(0x0),
        Keycode::C => Some(0xB),
        Keycode::V => Some(0xF),
        
        _ => None,
    }
}

/// Affiche le mapping du clavier dans la console
pub fn print_keymap() {
    println!("=== Mapping du clavier ===");
    println!("Chip-8 → PC (QWERTY)");
    println!("  1 2 3 C  →  1 2 3 4");
    println!("  4 5 6 D  →  Q W E R");
    println!("  7 8 9 E  →  A S D F");
    println!("  A 0 B F  →  Z X C V");
    println!("\nESC pour quitter");
    println!("==========================\n");
}