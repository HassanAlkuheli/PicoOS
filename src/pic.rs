use core::arch::asm;

const PIC1_COMMAND: u16 = 0x20;
const PIC1_DATA: u16 = 0x21;
const PIC2_COMMAND: u16 = 0xA0;
const PIC2_DATA: u16 = 0xA1;

const ICW1_INIT: u8 = 0x11;
const ICW4_8086: u8 = 0x01;

pub fn init() {
    unsafe {
        // Start initialization
        asm!("out dx, al", in("dx") PIC1_COMMAND, in("al") ICW1_INIT, options(nomem, nostack));
        asm!("out dx, al", in("dx") PIC2_COMMAND, in("al") ICW1_INIT, options(nomem, nostack));
        
        // Set vector offsets
        asm!("out dx, al", in("dx") PIC1_DATA, in("al") 32u8, options(nomem, nostack)); // Master PIC offset
        asm!("out dx, al", in("dx") PIC2_DATA, in("al") 40u8, options(nomem, nostack)); // Slave PIC offset
        
        // Configure chaining
        asm!("out dx, al", in("dx") PIC1_DATA, in("al") 4u8, options(nomem, nostack));
        asm!("out dx, al", in("dx") PIC2_DATA, in("al") 2u8, options(nomem, nostack));
        
        // Set mode
        asm!("out dx, al", in("dx") PIC1_DATA, in("al") ICW4_8086, options(nomem, nostack));
        asm!("out dx, al", in("dx") PIC2_DATA, in("al") ICW4_8086, options(nomem, nostack));
        
        // Restore masks (enable keyboard only)
        asm!("out dx, al", in("dx") PIC1_DATA, in("al") 0xFDu8, options(nomem, nostack)); // Enable IRQ1 (keyboard)
        asm!("out dx, al", in("dx") PIC2_DATA, in("al") 0xFFu8, options(nomem, nostack)); // Disable all IRQs on slave
    }
}
