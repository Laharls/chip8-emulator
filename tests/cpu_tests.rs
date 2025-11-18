use chip8_emulator::cpu::Cpu;
use chip8_emulator::constants::PROGRAM_START;

#[test]
fn test_cpu_initialization() {
    let cpu = Cpu::new();
    
    // Vérifier que tous les registres sont à 0
    for i in 0..16 {
        assert_eq!(cpu.v[i], 0, "Register V{} should be 0", i);
    }
    
    // Vérifier que PC commence à 0x200
    assert_eq!(cpu.pc, PROGRAM_START, "PC should start at 0x200");
    
    // Vérifier que I est à 0
    assert_eq!(cpu.i, 0, "Register I should be 0");
    
    // Vérifier que les timers sont à 0
    assert_eq!(cpu.delay_timer, 0, "Delay timer should be 0");
    assert_eq!(cpu.sound_timer, 0, "Sound timer should be 0");
}

#[test]
fn test_cpu_reset() {
    let mut cpu = Cpu::new();
    
    // Modifier l'état du CPU
    cpu.v[0] = 42;
    cpu.v[5] = 100;
    cpu.i = 0x500;
    cpu.pc = 0x400;
    cpu.delay_timer = 30;
    cpu.sound_timer = 15;
    
    // Reset
    cpu.reset();
    
    // Vérifier que tout est revenu à l'état initial
    assert_eq!(cpu.v[0], 0);
    assert_eq!(cpu.v[5], 0);
    assert_eq!(cpu.i, 0);
    assert_eq!(cpu.pc, PROGRAM_START);
    assert_eq!(cpu.delay_timer, 0);
    assert_eq!(cpu.sound_timer, 0);
}

#[test]
fn test_stack_operations() {
    let mut cpu = Cpu::new();
    
    // Test push
    cpu.push_stack(0x200);
    assert_eq!(cpu.get_sp(), 1, "SP should be 1 after push");
    assert_eq!(cpu.get_stack_value(0), 0x200, "Stack[0] should be 0x200");
    
    // Test push multiple
    cpu.push_stack(0x300);
    cpu.push_stack(0x400);
    assert_eq!(cpu.get_sp(), 3, "SP should be 3 after 3 pushes");
    
    // Test pop
    let addr = cpu.pop_stack();
    assert_eq!(addr, 0x400, "Should pop 0x400 (last pushed)");
    assert_eq!(cpu.get_sp(), 2, "SP should be 2 after pop");
    
    let addr = cpu.pop_stack();
    assert_eq!(addr, 0x300, "Should pop 0x300");
    
    let addr = cpu.pop_stack();
    assert_eq!(addr, 0x200, "Should pop 0x200 (first pushed)");
    assert_eq!(cpu.get_sp(), 0, "SP should be 0 after all pops");
}

#[test]
#[should_panic(expected = "Stack overflow")]
fn test_stack_overflow() {
    let mut cpu = Cpu::new();
    
    // Push 17 fois (max = 16)
    for i in 0..17 {
        cpu.push_stack(0x200 + i);
    }
}

#[test]
#[should_panic(expected = "Stack underflow")]
fn test_stack_underflow() {
    let mut cpu = Cpu::new();
    
    // Pop sur pile vide
    cpu.pop_stack();
}

#[test]
fn test_timer_decrement() {
    let mut cpu = Cpu::new();
    
    // Initialiser les timers
    cpu.delay_timer = 10;
    cpu.sound_timer = 5;
    
    // Décrémenter
    cpu.update_timers();
    assert_eq!(cpu.delay_timer, 9);
    assert_eq!(cpu.sound_timer, 4);
    
    // Décrémenter jusqu'à 0
    for _ in 0..9 {
        cpu.update_timers();
    }
    assert_eq!(cpu.delay_timer, 0);
    
    // Vérifier qu'ils ne deviennent pas négatifs
    cpu.update_timers();
    assert_eq!(cpu.delay_timer, 0);
    assert_eq!(cpu.sound_timer, 0);
}