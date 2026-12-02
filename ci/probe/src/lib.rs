//! Shared start code for the probe programs. Nothing here runs, since the
//! probes are only linked and their symbols read.

#![no_std]

#[cfg(target_arch = "riscv32")]
core::arch::global_asm!(
    ".section .text.start, \"ax\"",
    ".globl _start",
    "_start:",
    "j _start",
);

#[cfg(target_arch = "arm")]
core::arch::global_asm!(
    ".section .text.start, \"ax\"",
    ".globl _start",
    ".thumb_func",
    "_start:",
    "b _start",
);

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

/// A function address held only so the linker keeps the function.
pub struct Keep(pub *const ());

// SAFETY: the address is never dereferenced.
unsafe impl Sync for Keep {}

/// Keeps the listed functions in the program without calling them.
#[macro_export]
macro_rules! keep {
    ($($f:ident),* $(,)?) => {
        #[link_section = ".probes"]
        #[used]
        static PROBES: [$crate::Keep; [$(stringify!($f)),*].len()] = [$($crate::Keep($f as *const ())),*];
    };
}
