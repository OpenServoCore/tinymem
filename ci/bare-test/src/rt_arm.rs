//! qemu `microbit` and `mps2-an385`: output and exit through semihosting.

use core::arch::asm;

core::arch::global_asm!(
    ".section .vectors, \"a\"",
    ".word __stack_top",
    ".word {reset}",
    ".word {fault}",
    ".word {fault}",
    reset = sym reset,
    fault = sym fault,
);

#[no_mangle]
unsafe extern "C" fn reset() -> ! {
    crate::run()
}

unsafe extern "C" fn fault() -> ! {
    exit(false)
}

fn semihost(op: u32, arg: usize) {
    unsafe { asm!("bkpt #0xab", inout("r0") op => _, in("r1") arg, options(nostack)) };
}

pub fn put(b: u8) {
    semihost(0x03, &b as *const u8 as usize);
}

pub fn exit(pass: bool) -> ! {
    semihost(0x18, if pass { 0x20026 } else { 0x20024 });
    loop {
        core::hint::spin_loop();
    }
}
