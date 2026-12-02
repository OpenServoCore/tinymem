use core::arch::global_asm;

// The unrolled run needs every load and store pair to be the same size. Zcb
// gives a 2-byte encoding only to offsets 0 to 3, so the unrolled shapes are
// assembled with Zcb turned off.
#[cfg(any(feature = "unrolled-memcpy", feature = "unrolled-memset"))]
macro_rules! unrolled_asm {
    ($file:literal) => {
        #[cfg(not(target_feature = "zcb"))]
        global_asm!(include_str!($file), options(raw));
        #[cfg(target_feature = "zcb")]
        global_asm!(
            concat!(
                ".option push\n.option arch, -zcb\n",
                include_str!($file),
                ".option pop\n"
            ),
            options(raw)
        );
    };
}

#[cfg(not(feature = "unrolled-memcpy"))]
global_asm!(include_str!("riscv32/memcpy_loop.s"), options(raw));
#[cfg(feature = "unrolled-memcpy")]
unrolled_asm!("riscv32/memcpy_unrolled.s");

#[cfg(not(feature = "unrolled-memset"))]
global_asm!(include_str!("riscv32/memset_loop.s"), options(raw));
#[cfg(feature = "unrolled-memset")]
unrolled_asm!("riscv32/memset_unrolled.s");

#[cfg(not(feature = "unrolled-memcpy"))]
global_asm!(include_str!("riscv32/memmove.s"), options(raw));
#[cfg(feature = "unrolled-memcpy")]
global_asm!(include_str!("riscv32/memmove_unrolled.s"), options(raw));
global_asm!(include_str!("riscv32/memcmp.s"), options(raw));
