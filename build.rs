use std::process::Command;

fn main() {
    // Compile boot.asm with NASM
    let output = Command::new("nasm-2.16.03/nasm.exe")
        .args(&[
            "-f", "elf64",
            "src/arch/x86_64/boot.asm",
            "-o", "target/boot.o"
        ])
        .output()
        .expect("Failed to run NASM");
    
    if !output.status.success() {
        panic!("NASM failed: {}", String::from_utf8_lossy(&output.stderr));
    }
    
    // Link the boot object
    println!("cargo:rustc-link-arg=target/boot.o");
    println!("cargo:rerun-if-changed=src/arch/x86_64/boot.asm");
}
