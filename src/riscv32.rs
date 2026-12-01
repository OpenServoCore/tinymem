use core::arch::global_asm;

#[cfg(not(any(feature = "unrolled-memcpy")))]
global_asm!(include_str!("riscv32/memcpy_loop.s"), options(raw));
#[cfg(feature = "unrolled-memcpy")]
global_asm!(include_str!("riscv32/memcpy_unrolled.s"), options(raw));

#[cfg(not(any(feature = "unrolled-memset")))]
global_asm!(include_str!("riscv32/memset_loop.s"), options(raw));
#[cfg(feature = "unrolled-memset")]
global_asm!(include_str!("riscv32/memset_unrolled.s"), options(raw));

#[cfg(not(any(feature = "unrolled-memcpy")))]
global_asm!(include_str!("riscv32/memmove.s"), options(raw));
#[cfg(feature = "unrolled-memcpy")]
global_asm!(include_str!("riscv32/memmove_unrolled.s"), options(raw));
global_asm!(include_str!("riscv32/memcmp.s"), options(raw));
