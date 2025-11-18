use std::fs;
use std::io;
use std::path::Path;

/// Charge une ROM depuis un fichier
pub fn load_rom_from_file<P: AsRef<Path>>(path: P) -> io::Result<Vec<u8>> {
    let rom = fs::read(path)?;
    
    // Vérifier que la ROM n'est pas trop grande
    const MAX_ROM_SIZE: usize = 4096 - 0x200; // 3584 octets max
    if rom.len() > MAX_ROM_SIZE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("ROM trop grande : {} octets (max: {})", rom.len(), MAX_ROM_SIZE)
        ));
    }
    
    if rom.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "ROM vide"
        ));
    }
    
    Ok(rom)
}

/// Liste les ROMs disponibles dans un dossier
pub fn list_roms<P: AsRef<Path>>(dir: P) -> io::Result<Vec<String>> {
    let mut roms = Vec::new();
    
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        
        if path.is_file() {
            if let Some(ext) = path.extension() {
                if ext == "ch8" || ext == "c8" {
                    if let Some(name) = path.file_name() {
                        roms.push(name.to_string_lossy().to_string());
                    }
                }
            }
        }
    }
    
    roms.sort();
    Ok(roms)
}

/// Affiche la liste des ROMs disponibles
pub fn print_available_roms() {
    println!("=== ROMs disponibles ===");
    
    match list_roms("roms") {
        Ok(roms) => {
            if roms.is_empty() {
                println!("❌ Aucune ROM trouvée dans le dossier 'roms/'");
                println!("   Télécharge des ROMs et place-les dans ce dossier.");
            } else {
                for (i, rom) in roms.iter().enumerate() {
                    println!("  {}. {}", i + 1, rom);
                }
            }
        }
        Err(e) => {
            println!("❌ Erreur lors de la lecture du dossier 'roms/' : {}", e);
            println!("   Crée le dossier 'roms/' et places-y des fichiers .ch8");
        }
    }
    
    println!("========================\n");
}