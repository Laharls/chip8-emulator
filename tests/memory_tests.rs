use chip8_emulator::memory::Memory;
use chip8_emulator::constants::{FONTSET, FONTSET_START, PROGRAM_START};

#[test]
fn test_memory_initialization() {
    let memory = Memory::new();
    
    // Vérifier que le fontset est chargé
    let first_byte = memory.read_byte(FONTSET_START as u16);
    assert_eq!(first_byte, FONTSET[0], "Fontset should be loaded");
    
    // Vérifier que la zone programme est vide
    let program_byte = memory.read_byte(PROGRAM_START);
    assert_eq!(program_byte, 0, "Program area should be empty initially");
}

#[test]
fn test_read_write_byte() {
    let mut memory = Memory::new();
    
    // Écrire et lire un octet
    memory.write_byte(PROGRAM_START, 0x42);
    let value = memory.read_byte(PROGRAM_START);
    assert_eq!(value, 0x42, "Should read back the written value");
    
    // Tester plusieurs adresses
    memory.write_byte(0x300, 0xAB);
    memory.write_byte(0x400, 0xCD);
    assert_eq!(memory.read_byte(0x300), 0xAB);
    assert_eq!(memory.read_byte(0x400), 0xCD);
}

#[test]
fn test_read_word() {
    let mut memory = Memory::new();
    
    // Écrire deux octets consécutifs
    memory.write_byte(PROGRAM_START, 0x12);
    memory.write_byte(PROGRAM_START + 1, 0x34);
    
    // Lire comme un mot (16 bits)
    let word = memory.read_word(PROGRAM_START);
    assert_eq!(word, 0x1234, "Should read word in big-endian format");
}

#[test]
fn test_load_rom() {
    let mut memory = Memory::new();
    
    // ROM de test
    let rom = vec![0x12, 0x34, 0x56, 0x78];
    memory.load_rom(&rom);
    
    // Vérifier que la ROM est chargée à partir de 0x200
    assert_eq!(memory.read_byte(PROGRAM_START), 0x12);
    assert_eq!(memory.read_byte(PROGRAM_START + 1), 0x34);
    assert_eq!(memory.read_byte(PROGRAM_START + 2), 0x56);
    assert_eq!(memory.read_byte(PROGRAM_START + 3), 0x78);
}

#[test]
fn test_fontset_integrity() {
    let memory = Memory::new();
    
    // Vérifier que tout le fontset est correct
    for (i, &expected_byte) in FONTSET.iter().enumerate() {
        let actual_byte = memory.read_byte((FONTSET_START + i) as u16);
        assert_eq!(
            actual_byte, expected_byte,
            "Fontset byte {} should match", i
        );
    }
}

#[test]
fn test_memory_reset() {
    let mut memory = Memory::new();
    
    // Modifier la mémoire
    memory.write_byte(PROGRAM_START, 0xFF);
    memory.write_byte(0x300, 0xAA);
    
    // Reset
    memory.reset();
    
    // Vérifier que la mémoire est effacée
    assert_eq!(memory.read_byte(PROGRAM_START), 0);
    assert_eq!(memory.read_byte(0x300), 0);
    
    // Mais le fontset doit être toujours là
    assert_eq!(memory.read_byte(FONTSET_START as u16), FONTSET[0]);
}

#[test]
fn test_large_rom_loading() {
    let mut memory = Memory::new();
    
    // Créer une ROM de 512 octets
    let rom: Vec<u8> = (0..512).map(|i| (i % 256) as u8).collect();
    memory.load_rom(&rom);
    
    // Vérifier quelques valeurs
    assert_eq!(memory.read_byte(PROGRAM_START), 0);
    assert_eq!(memory.read_byte(PROGRAM_START + 100), 100);
    assert_eq!(memory.read_byte(PROGRAM_START + 255), 255);
    assert_eq!(memory.read_byte(PROGRAM_START + 256), 0); // Wrap
}