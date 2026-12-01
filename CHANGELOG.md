# Changelog

## Unreleased

- `memcpy`, `memmove`, `memset`, `memcmp` and `bcmp` for bare-metal targets, one linker section each.
- Assembly for 32-bit RISC-V (RV32E and RV32I, with or without compressed instructions), plain Rust byte loops
  elsewhere.
- The `__aeabi_memcpy`, `__aeabi_memmove`, `__aeabi_memset` and `__aeabi_memclr` families on ARM EABI targets.
- Features `unrolled-memcpy`, `unrolled-memset` and `unrolled`.
