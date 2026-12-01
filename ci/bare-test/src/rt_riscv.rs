//! qemu `virt`: a 16550 UART at 0x1000_0000, the test finisher at 0x10_0000.

core::arch::global_asm!(
    ".option push",
    ".option norelax",
    ".section .text.start, \"ax\"",
    ".globl _start",
    "_start:",
    "la sp, __stack_top",
    "la t0, 2f",
    "csrw mtvec, t0",
    "call {entry}",
    "1: j 1b",
    ".p2align 2",
    "2: j {trap}",
    ".option pop",
    entry = sym entry,
    trap = sym trap,
);

extern "C" fn entry() -> ! {
    crate::run()
}

extern "C" fn trap() -> ! {
    use core::fmt::Write;
    let (cause, pc): (usize, usize);
    unsafe { core::arch::asm!("csrr {0}, mcause", "csrr {1}, mepc", out(reg) cause, out(reg) pc) };
    let _ = writeln!(crate::Out, "TRAP mcause {cause} mepc {pc:#x}");
    exit(false)
}

pub fn put(b: u8) {
    unsafe { core::ptr::write_volatile(0x1000_0000 as *mut u8, b) };
}

pub fn exit(pass: bool) -> ! {
    let code: u32 = if pass { 0x5555 } else { (1 << 16) | 0x3333 };
    unsafe { core::ptr::write_volatile(0x0010_0000 as *mut u32, code) };
    loop {
        core::hint::spin_loop();
    }
}
