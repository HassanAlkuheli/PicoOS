use core::arch::asm;

#[repr(C, packed)]
#[derive(Copy, Clone)]
struct IdtEntry {
    offset_low: u16,
    selector: u16,
    ist: u8,
    flags: u8,
    offset_mid: u16,
    offset_high: u32,
    reserved: u32,
}

#[repr(C, packed)]
struct IdtPointer {
    limit: u16,
    base: u64,
}

static mut IDT: [IdtEntry; 256] = [IdtEntry {
    offset_low: 0,
    selector: 0,
    ist: 0,
    flags: 0,
    offset_mid: 0,
    offset_high: 0,
    reserved: 0,
}; 256];

pub fn init() {
    unsafe {
        // Set keyboard interrupt handler (IRQ1 = IDT entry 33)
        set_idt_entry(33, keyboard_handler as u64, 0x08, 0x8E);
        
        // Load IDT
        let idtr = IdtPointer {
            limit: (core::mem::size_of::<[IdtEntry; 256]>() - 1) as u16,
            base: &raw const IDT as *const _ as u64,
        };
        
        asm!("lidt [{}]", in(reg) &idtr, options(readonly, nostack));
    }
}

unsafe fn set_idt_entry(index: usize, handler: u64, selector: u16, flags: u8) {
    IDT[index] = IdtEntry {
        offset_low: (handler & 0xFFFF) as u16,
        selector,
        ist: 0,
        flags,
        offset_mid: ((handler >> 16) & 0xFFFF) as u16,
        offset_high: ((handler >> 32) & 0xFFFFFFFF) as u32,
        reserved: 0,
    };
}

// Keyboard scancode to ASCII mapping (US layout) - lowercase
static SCANCODE_TO_ASCII: [u8; 128] = [
    0, 27, b'1', b'2', b'3', b'4', b'5', b'6', b'7', b'8', b'9', b'0', b'-', b'=', 8, // 0-14: backspace
    b'\t', b'q', b'w', b'e', b'r', b't', b'y', b'u', b'i', b'o', b'p', b'[', b']', b'\n', // 15-28: enter
    0, b'a', b's', b'd', b'f', b'g', b'h', b'j', b'k', b'l', b';', b'\'', b'`', // 29-42
    0, b'\\', b'z', b'x', b'c', b'v', b'b', b'n', b'm', b',', b'.', b'/', 0, b'*', // 43-55
    0, b' ', // 56-57: space
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 58-67: F-keys
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 68-89
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0 // 90-127
];

// Shifted characters mapping
static SCANCODE_TO_ASCII_SHIFT: [u8; 128] = [
    0, 27, b'!', b'@', b'#', b'$', b'%', b'^', b'&', b'*', b'(', b')', b'_', b'+', 8, // 0-14: backspace
    b'\t', b'Q', b'W', b'E', b'R', b'T', b'Y', b'U', b'I', b'O', b'P', b'{', b'}', b'\n', // 15-28: enter
    0, b'A', b'S', b'D', b'F', b'G', b'H', b'J', b'K', b'L', b':', b'"', b'~', // 29-42
    0, b'|', b'Z', b'X', b'C', b'V', b'B', b'N', b'M', b'<', b'>', b'?', 0, b'*', // 43-55
    0, b' ', // 56-57: space
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 58-67: F-keys
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 68-89
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0 // 90-127
];

// Track shift key state
static mut SHIFT_PRESSED: bool = false;

extern "x86-interrupt" fn keyboard_handler(_stack_frame: &mut InterruptStackFrame) {
    unsafe {
        // Read scancode from keyboard port
        let scancode: u8;
        asm!("in al, 0x60", out("al") scancode, options(nomem, nostack));
        
        // Check for shift key press/release
        // Left Shift: 0x2A (press), 0xAA (release)
        // Right Shift: 0x36 (press), 0xB6 (release)
        if scancode == 0x2A || scancode == 0x36 {
            SHIFT_PRESSED = true;
        } else if scancode == 0xAA || scancode == 0xB6 {
            SHIFT_PRESSED = false;
        } else if scancode < 128 {
            // Regular key press
            let ascii = if SHIFT_PRESSED {
                SCANCODE_TO_ASCII_SHIFT[scancode as usize]
            } else {
                SCANCODE_TO_ASCII[scancode as usize]
            };
            
            if ascii != 0 {
                crate::print_char(ascii);
            }
        }
        
        // Send End of Interrupt to PIC
        asm!("out 0x20, al", in("al") 0x20u8, options(nomem, nostack));
    }
}

#[repr(C)]
struct InterruptStackFrame {
    instruction_pointer: u64,
    code_segment: u64,
    cpu_flags: u64,
    stack_pointer: u64,
    stack_segment: u64,
}