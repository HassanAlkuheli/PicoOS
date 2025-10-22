# PicoOS - Ultra-Minimal Operating System

A minimal operating system kernel written in Rust, designed for educational purposes and extreme simplicity.

## Features

- **Ultra-minimal**: Only 310 lines of code
- **VGA text mode display** (80x25 characters)
- **Keyboard interrupt handling**
- **x86_64 architecture support**
- **GRUB multiboot2 bootloader**
- **Fast build times** (~2 seconds)

## Quick Start

### Prerequisites

- Rust nightly toolchain
- NASM assembler (included in `nasm-2.16.03/`)
- QEMU for testing

### Building

```bash
cargo +nightly build --release
```

### Running

```bash
qemu-system-x86_64 -m 256 -cdrom mini_os.iso -drive file=harddisk.img,format=raw -boot d
```

## Project Structure

```
PicoOS/
├── src/
│   ├── main.rs          # Core kernel (155 lines)
│   ├── interrupts.rs    # Keyboard handling (123 lines)
│   ├── pic.rs          # Interrupt controller (33 lines)
│   └── arch/x86_64/
│       └── boot.asm    # Assembly bootloader
├── .cargo/config.toml  # Build configuration
├── Cargo.toml          # Project definition
├── build.rs            # Assembly build script
├── linker.ld           # Memory layout
├── rust-toolchain      # Rust version spec
├── isofiles/           # GRUB configuration
└── nasm-2.16.03/       # NASM assembler
```

## Development Journey

This OS started as a complex project with 2600+ lines of code and evolved into an ultra-minimal kernel through systematic simplification:

1. **Initial Implementation**: Full bash interpreter, complex file system
2. **Simplification Phase**: Stripped down to core functionality
3. **Minimization**: Reduced to essential 310 lines
4. **Cleanup**: Removed all non-essential files (78 files moved to backup)

## Technical Details

- **Language**: Rust (no_std)
- **Architecture**: x86_64
- **Boot Protocol**: Multiboot2
- **Display**: VGA text mode
- **Input**: PS/2 keyboard via interrupts
- **Memory Management**: Basic static allocation
- **Build Target**: `x86_64-unknown-none`

## Build Configuration

The OS uses a custom build configuration optimized for kernel development:

- Nightly Rust toolchain
- Custom linker script for kernel memory layout
- NASM for assembly bootloader compilation
- GRUB for multiboot compliance

## Educational Value

Perfect for learning:
- OS development fundamentals
- Rust systems programming
- x86_64 assembly integration
- Bootloader mechanics
- Interrupt handling
- Minimal system design

## License

Educational use - see individual component licenses.

---

**PicoOS**: Proof that an OS can be both functional and beautifully simple! 🚀