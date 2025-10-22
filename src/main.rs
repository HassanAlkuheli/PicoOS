#![no_std]
#![no_main]
#![feature(abi_x86_interrupt)]

use core::panic::PanicInfo;

mod interrupts;
mod pic;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

// Entry point called from assembly after 64-bit mode is enabled
#[no_mangle]
pub extern "C" fn kernel_main() -> ! {
    // Clear screen
    clear_screen();
    
    // Display simple welcome message
    print_line(0, "===============================================", 0x0f);
    print_line(1, "     Mini OS - Simple Kernel                 ", 0x0a);
    print_line(2, "===============================================", 0x0f);
    print_line(3, "", 0x07);
    print_line(4, "Status: Kernel booted successfully!", 0x0e);
    print_line(5, "", 0x07);
    print_line(6, "System Information:", 0x0b);
    print_line(7, "  - Architecture: x86_64", 0x07);
    print_line(8, "  - Boot Method: GRUB Multiboot2", 0x07);
    print_line(9, "  - Language: Rust", 0x07);
    print_line(10, "", 0x07);
    print_line(11, "Core Features:", 0x0c);
    print_line(12, "  [✓] VGA Text Mode Display", 0x07);
    print_line(13, "  [✓] 64-bit Long Mode", 0x07);
    print_line(14, "  [✓] Basic Interrupts", 0x07);
    print_line(15, "", 0x07);
    print_line(16, "Ready for development...", 0x0e);
    print_line(17, "", 0x07);
    
    // Initialize interrupts
    interrupts::init();
    pic::init();
    
    // Enable interrupts
    unsafe {
        core::arch::asm!("sti");
    }
    
    // Simple kernel main loop - just halt and wait for interrupts
    loop {
        unsafe {
            core::arch::asm!("hlt");
        }
    }
}

// VGA Text Mode Constants
const VGA_BUFFER: *mut u8 = 0xb8000 as *mut u8;
const VGA_WIDTH: usize = 80;
const VGA_HEIGHT: usize = 25;

static mut CURSOR_X: usize = 0;
static mut CURSOR_Y: usize = 0;

// Basic VGA text output functions
fn clear_screen() {
    unsafe {
        for i in 0..(VGA_WIDTH * VGA_HEIGHT) {
            core::ptr::write_volatile(VGA_BUFFER.add(i * 2), b' ');
            core::ptr::write_volatile(VGA_BUFFER.add(i * 2 + 1), 0x07);
        }
    }
}

fn print_line(row: usize, text: &str, color: u8) {
    if row >= VGA_HEIGHT {
        return;
    }
    
    let bytes = text.as_bytes();
    let offset = row * VGA_WIDTH;
    
    unsafe {
        for (i, &byte) in bytes.iter().enumerate() {
            if i >= VGA_WIDTH {
                break;
            }
            core::ptr::write_volatile(VGA_BUFFER.add((offset + i) * 2), byte);
            core::ptr::write_volatile(VGA_BUFFER.add((offset + i) * 2 + 1), color);
        }
    }
}

// Basic character output for future development
pub fn print_char(c: u8) {
    unsafe {
        if c == b'\n' {
            // Move to new line
            CURSOR_X = 0;
            CURSOR_Y += 1;
            if CURSOR_Y >= VGA_HEIGHT {
                scroll_up();
                CURSOR_Y = VGA_HEIGHT - 1;
            }
        } else if c == 8 { // Backspace
            if CURSOR_X > 0 {
                CURSOR_X -= 1;
                let offset = (CURSOR_Y * VGA_WIDTH + CURSOR_X) * 2;
                core::ptr::write_volatile(VGA_BUFFER.add(offset), b' ');
                core::ptr::write_volatile(VGA_BUFFER.add(offset + 1), 0x0f);
            }
        } else {
            // Print character at cursor position
            let offset = (CURSOR_Y * VGA_WIDTH + CURSOR_X) * 2;
            core::ptr::write_volatile(VGA_BUFFER.add(offset), c);
            core::ptr::write_volatile(VGA_BUFFER.add(offset + 1), 0x0f);
            CURSOR_X += 1;
            if CURSOR_X >= VGA_WIDTH {
                CURSOR_X = 0;
                CURSOR_Y += 1;
                if CURSOR_Y >= VGA_HEIGHT {
                    scroll_up();
                    CURSOR_Y = VGA_HEIGHT - 1;
                }
            }
        }
    }
}

fn scroll_up() {
    unsafe {
        // Move all lines up by one
        for row in 1..VGA_HEIGHT {
            for col in 0..VGA_WIDTH {
                let src_offset = (row * VGA_WIDTH + col) * 2;
                let dst_offset = ((row - 1) * VGA_WIDTH + col) * 2;
                
                let ch = core::ptr::read_volatile(VGA_BUFFER.add(src_offset));
                let color = core::ptr::read_volatile(VGA_BUFFER.add(src_offset + 1));
                
                core::ptr::write_volatile(VGA_BUFFER.add(dst_offset), ch);
                core::ptr::write_volatile(VGA_BUFFER.add(dst_offset + 1), color);
            }
        }
        
        // Clear the last line
        for col in 0..VGA_WIDTH {
            let offset = ((VGA_HEIGHT - 1) * VGA_WIDTH + col) * 2;
            core::ptr::write_volatile(VGA_BUFFER.add(offset), b' ');
            core::ptr::write_volatile(VGA_BUFFER.add(offset + 1), 0x07);
        }
    }
}
