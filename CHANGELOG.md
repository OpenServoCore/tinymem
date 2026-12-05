# Changelog

## 0.1.0 - 2026-12-04

- `memcpy`, `memmove`, `memset`, `memcmp` and `bcmp` for bare-metal targets, one linker section each.
- Assembly for 32-bit RISC-V (RV32E and RV32I, with or without compressed instructions, with or without Zcb).
- Assembly for ARM Cortex-M in ARMv6-M instructions. The `__aeabi_memcpy`, `__aeabi_memmove`, `__aeabi_memset` and
  `__aeabi_memclr` families share the code of their routine. The entries for 4-byte aligned pointers copy and fill
  by words.
- Plain Rust byte loops on every other bare-metal target, with the `__aeabi` families on ARM EABI targets.
- Features `unrolled-memcpy`, `unrolled-memset`, `unrolled` and `compact`.
