# Routine sizes

Sizes are in bytes. "Byte loop" is the build with no features. "Unrolled" is the build with the `unrolled` feature.

`memcmp` and `bcmp` are one routine and are counted once. On Cortex-M a routine's size includes its `__aeabi_*` entries, which share its code.

## RV32IMC (`riscv32imc-unknown-none-elf`)

| Routine | Byte loop | Unrolled |
|---|---|---|
| `memcpy` | 26 | 332 |
| `memmove` | 38 | 70 |
| `memset` | 20 | 202 |
| `memcmp` / `bcmp` | 34 | 34 |

## RV32I (`riscv32i-unknown-none-elf`)

| Routine | Byte loop | Unrolled |
|---|---|---|
| `memcpy` | 36 | 364 |
| `memmove` | 44 | 84 |
| `memset` | 28 | 228 |
| `memcmp` / `bcmp` | 48 | 48 |

## RV32EC with WCH's Xwchc extension

Xwchc is WCH's compressed-instruction extension, found on chips such as the CH32V003 and CH32V006. It gives byte loads and stores 2-byte encodings, which is why the routines are smallest here. No built-in Rust target has Xwchc. The size check builds for `riscv32emc-unknown-none-elf` with `+xwchc` added to its features, which needs nightly and the `rust-src` component.

| Routine | Byte loop | Unrolled |
|---|---|---|
| `memcpy` | 22 | 196 |
| `memmove` | 34 | 62 |
| `memset` | 18 | 130 |
| `memcmp` / `bcmp` | 30 | 30 |

## Cortex-M (`thumbv6m-none-eabi` and `thumbv7m-none-eabi`)

Both targets assemble the same code to the same sizes.

| Routine | Byte loop | Unrolled |
|---|---|---|
| `memcpy`, `__aeabi_memcpy`, `__aeabi_memcpy4`, `__aeabi_memcpy8` | 26 | 180 |
| `memmove`, `__aeabi_memmove`, `__aeabi_memmove4`, `__aeabi_memmove8` | 38 | 56 |
| `memset`, `__aeabi_memset*`, `__aeabi_memclr*` | 46 | 132 |
| `memcmp` / `bcmp` | 26 | 26 |

## What a program pays

A program keeps only the routines it calls, but `memmove` branches to `memcpy` for regions that do not overlap. On RISC-V, in both builds, and on Cortex-M in the unrolled build, a program that calls `memmove` pays for `memmove` and `memcpy` together. The Cortex-M byte-loop `memmove` does not need `memcpy`.

## Compared with `compiler_builtins`

One program was linked with each implementation. The program calls every routine, with a byte copy, a word copy, an overlapping move, a byte fill, a word zero fill, an ordered compare and an equality compare. The table gives the bytes of flash that the memory routines take in the linked program. It was measured with Rust 1.100.1 at opt-level `"s"` with fat LTO. The `compiler_builtins` numbers change between Rust releases.

| Target | `compiler_builtins` | tinymem byte loops | tinymem `unrolled` |
|---|---|---|---|
| `riscv32imc-unknown-none-elf` | 1350 | 118 | 638 |
| `riscv32i-unknown-none-elf` | 1684 | 156 | 724 |
| `thumbv6m-none-eabi` | 2338 | 136 | 394 |
| `thumbv7m-none-eabi` | 2834 | 136 | 394 |

## How the sizes are measured

A routine's size is the size of its section (`.text.memcpy`, `.text.memmove`, `.text.memset`, `.text.memcmp`) in the crate's object file, built in the `release` profile with `-C codegen-units=1`. An unrolled routine's size counts its run of stores as well as its entry. The routines are assembly, so the sizes do not change with the opt-level.

`ci/size_check.py` holds the expected sizes and fails CI when a routine's size changes. `ci/size_check.py --xwchc` checks the Xwchc sizes. `ci/size_report.py` prints the same tables for any target, and for targets without assembly prints one table per opt-level.
