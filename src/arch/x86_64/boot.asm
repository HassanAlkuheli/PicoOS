; Multiboot2 header
section .multiboot_header
align 8
multiboot_header_start:
    dd 0xe85250d6                                ; magic number
    dd 0                                         ; architecture: i386 protected mode
    dd multiboot_header_end - multiboot_header_start  ; header length
    ; checksum = -(magic + architecture + header_length)
    dd -(0xe85250d6 + 0 + (multiboot_header_end - multiboot_header_start))
    
    ; end tag - required
    align 8
    dw 0    ; type
    dw 0    ; flags  
    dd 8    ; size
multiboot_header_end:

; Stack
section .bss
align 16
stack_bottom:
    resb 16384  ; 16 KB stack
stack_top:

; Page tables for long mode
align 4096
p4_table:
    resb 4096
p3_table:
    resb 4096
p2_table:
    resb 4096

section .text
bits 32
global _start
_start:
    ; Disable interrupts
    cli
    
    ; Set up stack (32-bit)
    mov esp, stack_top
    
    ; Set up paging for 64-bit mode
    ; Point P4[0] to P3
    mov eax, p3_table
    or eax, 0b11  ; present + writable
    mov [p4_table], eax
    
    ; Point P3[0] to P2
    mov eax, p2_table
    or eax, 0b11
    mov [p3_table], eax
    
    ; Identity map first 2MB using huge pages
    mov eax, 0b10000011  ; present + writable + huge
    mov [p2_table], eax
    
    ; Load P4 to cr3
    mov eax, p4_table
    mov cr3, eax
    
    ; Enable PAE
    mov eax, cr4
    or eax, 1 << 5
    mov cr4, eax
    
    ; Set long mode bit in EFER MSR
    mov ecx, 0xC0000080
    rdmsr
    or eax, 1 << 8
    wrmsr
    
    ; Enable paging
    mov eax, cr0
    or eax, 1 << 31
    mov cr0, eax
    
    ; Load GDT
    lgdt [gdt64.pointer]
    
    ; Far jump to 64-bit code
    jmp gdt64.code:long_mode_start

bits 64
long_mode_start:
    ; Now in 64-bit mode!
    ; Load data segment
    mov ax, gdt64.data
    mov ss, ax
    mov ds, ax
    mov es, ax
    mov fs, ax
    mov gs, ax
    
    ; Call Rust kernel
    extern kernel_main
    call kernel_main
    
    ; If kernel returns, hang
    cli
.hang:
    hlt
    jmp .hang

section .rodata
gdt64:
    dq 0  ; null descriptor
.code: equ $ - gdt64
    dq (1<<44) | (1<<47) | (1<<41) | (1<<43) | (1<<53)  ; code segment
.data: equ $ - gdt64
    dq (1<<44) | (1<<47) | (1<<41)  ; data segment
.pointer:
    dw $ - gdt64 - 1
    dq gdt64
