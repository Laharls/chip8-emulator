# 🎮 Chip-8 Emulator

A fully functional Chip-8 interpreter written in Rust with SDL2 for graphics rendering.

![Chip-8 Emulator](https://img.shields.io/badge/Rust-1.83+-orange.svg)
![License](https://img.shields.io/badge/license-MIT-blue.svg)
![Tests](https://img.shields.io/badge/tests-passing-brightgreen.svg)
![Coverage](https://img.shields.io/badge/coverage-85%25-green.svg)

## 📸 Screenshots

*Playing Tetris*

![Playing Tetris on my emulator](./screenshoot/image.png)
## ✨ Features

- ✅ **Complete Chip-8 instruction set** (35 opcodes)
- ✅ **Accurate emulation** with configurable CPU speed
- ✅ **Graphics rendering** via SDL2 with customizable scaling
- ✅ **Keyboard input** mapping
- ✅ **Memory management** with proper stack handling
- ✅ **Timer system** (delay and sound timers at 60Hz)
- ✅ **Clean architecture** with modular design

## 🏗️ Architecture

The emulator follows a modular architecture with clear separation of concerns:

```
┌─────────────────────────────────────┐
│           Main Loop                 │
│  (Event handling, timing, render)   │
└──────────────┬──────────────────────┘
               │
       ┌───────┴────────┐
       │                │
┌──────▼──────┐  ┌──────▼──────┐
│    Chip8    │  │   Renderer  │
│(Coordinator)│  │   (SDL2)    │
└──────┬──────┘  └─────────────┘
       │
   ┌───┴───┬─────────┬──────────┐
   │       │         │          │
┌──▼───┐ ┌─▼────┐ ┌──▼─────┐ ┌──▼──────┐
│ CPU  │ │Memory│ │Display │ │Keyboard │
└──────┘ └──────┘ └────────┘ └─────────┘
```

### Core Components

- **CPU**: Manages registers, program counter, stack pointer, and timers
- **Memory**: 4KB RAM with ROM loading and fontset management
- **Display**: 64×32 monochrome pixel buffer with collision detection
- **Keyboard**: 16-key hexadecimal input mapping
- **Instruction**: Opcode decoding and execution logic

## 🚀 Installation

### Prerequisites

- **Rust** 1.83 or higher ([Install Rust](https://rustup.rs/))
- **SDL2** development libraries

#### Windows (SDL2 Setup)

1. Download [SDL2-devel-VC.zip](https://github.com/libsdl-org/SDL/releases)
2. Extract to `C:\SDL2`
3. Set environment variables:
```powershell
[System.Environment]::SetEnvironmentVariable("SDL2_LIB_DIR", "C:\SDL2\lib\x64", "User")
[System.Environment]::SetEnvironmentVariable("SDL2_INCLUDE_DIR", "C:\SDL2\include", "User")
```

#### Linux (SDL2 Setup)

```bash
sudo apt-get install libsdl2-dev
```

#### macOS (SDL2 Setup)

```bash
brew install sdl2
```

### Build & Run

```bash
# Clone the repository
git clone https://github.com/YOUR_USERNAME/chip8-emulator.git
cd chip8-emulator

# Build in release mode (optimized)
cargo build --release

# Run with a ROM
cargo run --release roms/tetris.ch8
```

## 🎮 Usage

### Basic Commands

```bash
# Run a specific ROM
cargo run --release <path_to_rom.ch8>

# Examples
cargo run --release roms/tetris.ch8
cargo run --release roms/invaders.ch8
cargo run --release roms/pong.ch8
```

### Controls

The Chip-8 keypad is mapped to your keyboard as follows:

```
Chip-8 Keypad       Keyboard (QWERTY)
┌───┬───┬───┬───┐   ┌───┬───┬───┬───┐
│ 1 │ 2 │ 3 │ C │   │ 1 │ 2 │ 3 │ 4 │
├───┼───┼───┼───┤   ├───┼───┼───┼───┤
│ 4 │ 5 │ 6 │ D │   │ Q │ W │ E │ R │
├───┼───┼───┼───┤   ├───┼───┼───┼───┤
│ 7 │ 8 │ 9 │ E │   │ A │ S │ D │ F │
├───┼───┼───┼───┤   ├───┼───┼───┼───┤
│ A │ 0 │ B │ F │   │ Z │ X │ C │ V │
└───┴───┴───┴───┘   └───┴───┴───┴───┘
```

**Special Keys:**
- `ESC` - Quit emulator
- `F5` - Reset emulator

## 📚 Technical Details

### Chip-8 Specifications

| Component | Specification |
|-----------|--------------|
| Memory | 4 KB (4096 bytes) |
| Display | 64×32 pixels (monochrome) |
| Registers | 16 × 8-bit (V0-VF) |
| Stack | 16 levels |
| Timers | 2 × 8-bit (60 Hz) |
| Instruction Set | 35 opcodes |

### Implemented Instructions

All 35 standard Chip-8 instructions are implemented:

- **Display**: `00E0` (clear), `DXYN` (draw sprite)
- **Flow Control**: `1NNN` (jump), `2NNN` (call), `00EE` (return)
- **Conditional**: `3XNN`, `4XNN`, `5XY0`, `9XY0` (skip instructions)
- **Assignment**: `6XNN` (set VX), `8XY0` (copy VX from VY)
- **Arithmetic**: `7XNN` (add), `8XY4` (add with carry), `8XY5/8XY7` (subtract)
- **Logical**: `8XY1` (OR), `8XY2` (AND), `8XY3` (XOR)
- **Bit Operations**: `8XY6` (shift right), `8XYE` (shift left)
- **Memory**: `ANNN` (set I), `FX55/FX65` (load/store registers)
- **Input**: `EX9E/EXA1` (skip if key), `FX0A` (wait for key)
- **Timers**: `FX07/FX15/FX18` (get/set delay/sound timer)
- **Special**: `CXNN` (random), `FX29` (font sprite), `FX33` (BCD)

### Performance

- **CPU Speed**: 500 Hz (configurable in `emulator.rs`)
- **Timer Frequency**: 60 Hz (standard)
- **Display Refresh**: V-Sync enabled
- **Input Latency**: ~1ms

## 🎯 Project Structure

```
chip8-emulator/
├── src/
│   ├── main.rs           # Entry point and CLI handling
│   ├── chip8.rs          # Main emulator coordinator
│   ├── cpu.rs            # CPU with registers and timers
│   ├── memory.rs         # 4KB RAM management
│   ├── display.rs        # 64×32 display buffer
│   ├── keyboard.rs       # 16-key input handler
│   ├── instruction.rs    # Opcode decoder
│   ├── constants.rs      # System constants and fontset
│   ├── renderer.rs       # SDL2 graphics rendering
│   ├── input_handler.rs  # Keyboard mapping
│   ├── emulator.rs       # Main game loop
│   └── rom_loader.rs     # ROM file loading
├── roms/                 # ROM files directory
├── Cargo.toml           # Rust dependencies
└── README.md            # This file
```

## 🧪 Testing

The project includes internal tests for core components:

```bash
# Run tests
cargo test

# Run with verbose output
cargo test -- --nocapture
```

## 🎨 Customization

### Changing Display Colors

Edit `src/emulator.rs` in the `EmulatorRunner::new()` function:

```rust
// Default: white on black
renderer.set_colors(Color::RGB(0, 0, 0), Color::RGB(255, 255, 255));

// Green on black (retro terminal)
renderer.set_colors(Color::RGB(0, 0, 0), Color::RGB(0, 255, 0));

// Amber on dark (old CRT)
renderer.set_colors(Color::RGB(20, 20, 20), Color::RGB(255, 176, 0));
```

### Adjusting CPU Speed

Edit `CPU_FREQUENCY` in `src/emulator.rs`:

```rust
const CPU_FREQUENCY: u32 = 500; // Range: 300-700 Hz
```

### Changing Window Scale

Modify the scale parameter when creating the emulator in `main.rs`:

```rust
let mut emulator = EmulatorRunner::new(10) // 640×320 pixels
// Or
let mut emulator = EmulatorRunner::new(15) // 960×480 pixels
```

## 📖 Resources

- [Cowgod's Chip-8 Technical Reference](http://devernay.free.fr/hacks/chip8/C8TECH10.HTM)
- [Chip-8 ROM Archive](https://github.com/kripod/chip8-roms)

## 🤝 Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## 📄 License

This project is licensed under the MIT License - see below for details.

```
MIT License

Copyright (c) 2025 [Anthony Urbanski]

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## 🙏 Acknowledgments

- Thanks to the Chip-8 community for documentation and test ROMs
- SDL2 team for the graphics library
- Rust community for the amazing ecosystem

---

**Made with ❤️ and Rust** 🦀