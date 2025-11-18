use chip8_emulator::instruction::Instruction;

#[test]
fn test_instruction_decode_6xnn() {
    // 6A42 = Set VA = 0x42
    let inst = Instruction::decode(0x6A42);
    
    assert_eq!(inst.opcode, 0x6A42);
    assert_eq!(inst.x, 0xA, "X should be A (register 10)");
    assert_eq!(inst.nn, 0x42, "NN should be 0x42");
}

#[test]
fn test_instruction_decode_1nnn() {
    // 1234 = Jump to 0x234
    let inst = Instruction::decode(0x1234);
    
    assert_eq!(inst.opcode, 0x1234);
    assert_eq!(inst.nnn, 0x234, "NNN should be 0x234");
}

#[test]
fn test_instruction_decode_8xy4() {
    // 8AB4 = Add VB to VA
    let inst = Instruction::decode(0x8AB4);
    
    assert_eq!(inst.opcode, 0x8AB4);
    assert_eq!(inst.x, 0xA, "X should be A");
    assert_eq!(inst.y, 0xB, "Y should be B");
    assert_eq!(inst.n, 0x4, "N should be 4");
}

#[test]
fn test_instruction_decode_dxyn() {
    // D125 = Draw sprite at (V1, V2) with height 5
    let inst = Instruction::decode(0xD125);
    
    assert_eq!(inst.opcode, 0xD125);
    assert_eq!(inst.x, 0x1, "X should be 1");
    assert_eq!(inst.y, 0x2, "Y should be 2");
    assert_eq!(inst.n, 0x5, "N should be 5 (height)");
}

#[test]
fn test_instruction_decode_annn() {
    // ABCD = Set I = 0xBCD
    let inst = Instruction::decode(0xABCD);
    
    assert_eq!(inst.opcode, 0xABCD);
    assert_eq!(inst.nnn, 0xBCD, "NNN should be 0xBCD");
}

#[test]
fn test_instruction_decode_fx33() {
    // F533 = Store BCD of V5
    let inst = Instruction::decode(0xF533);
    
    assert_eq!(inst.opcode, 0xF533);
    assert_eq!(inst.x, 0x5, "X should be 5");
    assert_eq!(inst.nn, 0x33, "NN should be 0x33");
}

#[test]
fn test_instruction_all_fields() {
    // Test avec une instruction complète
    let inst = Instruction::decode(0xABCD);
    
    assert_eq!(inst.opcode, 0xABCD);
    assert_eq!(inst.nnn, 0xBCD, "12-bit address");
    assert_eq!(inst.nn, 0xCD, "8-bit constant");
    assert_eq!(inst.n, 0xD, "4-bit constant");
    assert_eq!(inst.x, 0xB, "Second nibble");
    assert_eq!(inst.y, 0xC, "Third nibble");
}

#[test]
fn test_instruction_edge_cases() {
    // Test avec 0x0000
    let inst = Instruction::decode(0x0000);
    assert_eq!(inst.nnn, 0x000);
    assert_eq!(inst.nn, 0x00);
    assert_eq!(inst.n, 0x0);
    assert_eq!(inst.x, 0x0);
    assert_eq!(inst.y, 0x0);
    
    // Test avec 0xFFFF
    let inst = Instruction::decode(0xFFFF);
    assert_eq!(inst.nnn, 0xFFF);
    assert_eq!(inst.nn, 0xFF);
    assert_eq!(inst.n, 0xF);
    assert_eq!(inst.x, 0xF);
    assert_eq!(inst.y, 0xF);
}