use chip8_emulator::display::Display;

#[test]
fn test_display_initialization() {
    let display = Display::new();
    
    // Vérifier que tous les pixels sont éteints
    for y in 0..32 {
        for x in 0..64 {
            assert_eq!(display.get_pixel(x, y), false, "Pixel ({},{}) should be off", x, y);
        }
    }
    
    // Vérifier que le flag redraw est activé
    assert_eq!(display.needs_redraw, true, "Should need redraw after init");
}

#[test]
fn test_display_clear() {
    let mut display = Display::new();
    
    // Allumer quelques pixels (simulation)
    let sprite = vec![0xFF]; // Ligne complète
    display.draw_sprite(0, 0, &sprite);
    
    // Clear
    display.clear();
    
    // Vérifier que tous les pixels sont éteints
    for y in 0..32 {
        for x in 0..64 {
            assert_eq!(display.get_pixel(x, y), false);
        }
    }
    
    assert_eq!(display.needs_redraw, true);
}

#[test]
fn test_draw_sprite_simple() {
    let mut display = Display::new();
    
    // Sprite simple : une ligne de 8 pixels
    let sprite = vec![0xFF]; // 11111111
    
    let collision = display.draw_sprite(0, 0, &sprite);
    
    // Pas de collision (rien n'était allumé avant)
    assert_eq!(collision, false);
    
    // Vérifier que les pixels sont allumés
    for x in 0..8 {
        assert_eq!(display.get_pixel(x, 0), true, "Pixel {} should be on", x);
    }
    
    // Vérifier qu'il faut redessiner
    assert_eq!(display.needs_redraw, true);
}

#[test]
fn test_draw_sprite_collision() {
    let mut display = Display::new();
    
    // Sprite : ligne complète
    let sprite = vec![0xFF];
    
    // Dessiner une première fois
    display.draw_sprite(0, 0, &sprite);
    
    // Dessiner au même endroit (XOR)
    let collision = display.draw_sprite(0, 0, &sprite);
    
    // Doit détecter une collision
    assert_eq!(collision, true, "Should detect collision");
    
    // Les pixels doivent être éteints (XOR)
    for x in 0..8 {
        assert_eq!(display.get_pixel(x, 0), false, "Pixel {} should be off after XOR", x);
    }
}

#[test]
fn test_draw_sprite_wrapping() {
    let mut display = Display::new();
    
    // Dessiner à la limite droite de l'écran
    let sprite = vec![0xFF];
    display.draw_sprite(60, 0, &sprite); // X=60, donc déborde
    
    // Les 4 premiers pixels doivent être à droite
    for x in 60..64 {
        assert_eq!(display.get_pixel(x, 0), true);
    }
    
    // Les 4 derniers doivent wraparound à gauche
    for x in 0..4 {
        assert_eq!(display.get_pixel(x, 0), true);
    }
}

#[test]
fn test_draw_sprite_multi_row() {
    let mut display = Display::new();
    
    // Sprite de 3 lignes
    let sprite = vec![
        0xF0, // 11110000
        0x90, // 10010000
        0xF0, // 11110000
    ];
    
    display.draw_sprite(0, 0, &sprite);
    
    // Vérifier la première ligne
    assert_eq!(display.get_pixel(0, 0), true);
    assert_eq!(display.get_pixel(1, 0), true);
    assert_eq!(display.get_pixel(2, 0), true);
    assert_eq!(display.get_pixel(3, 0), true);
    assert_eq!(display.get_pixel(4, 0), false);
    
    // Vérifier la deuxième ligne
    assert_eq!(display.get_pixel(0, 1), true);
    assert_eq!(display.get_pixel(1, 1), false);
    assert_eq!(display.get_pixel(2, 1), false);
    assert_eq!(display.get_pixel(3, 1), true);
}

#[test]
fn test_redraw_flag() {
    let mut display = Display::new();
    
    // Flag initial
    assert_eq!(display.needs_redraw, true);
    
    // Clear le flag
    display.clear_redraw_flag();
    assert_eq!(display.needs_redraw, false);
    
    // Dessiner doit réactiver le flag
    let sprite = vec![0xFF];
    display.draw_sprite(0, 0, &sprite);
    assert_eq!(display.needs_redraw, true);
}