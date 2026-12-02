use core::arch::global_asm;

#[cfg(not(feature = "unrolled-memcpy"))]
global_asm!(include_str!("thumb/memcpy_loop.s"), options(raw));
#[cfg(feature = "unrolled-memcpy")]
global_asm!(include_str!("thumb/memcpy_unrolled.s"), options(raw));

#[cfg(not(feature = "unrolled-memset"))]
global_asm!(include_str!("thumb/memset_loop.s"), options(raw));
#[cfg(feature = "unrolled-memset")]
global_asm!(include_str!("thumb/memset_unrolled.s"), options(raw));

#[cfg(not(feature = "unrolled-memcpy"))]
global_asm!(include_str!("thumb/memmove.s"), options(raw));
#[cfg(feature = "unrolled-memcpy")]
global_asm!(include_str!("thumb/memmove_unrolled.s"), options(raw));
global_asm!(include_str!("thumb/memcmp.s"), options(raw));
