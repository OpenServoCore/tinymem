# Routine sizes

Sizes are in bytes. "Byte loop" is the build with no features. "Compact" is the build with the `compact` feature, and "Unrolled" the build with the `unrolled` feature.

`memcmp` and `bcmp` are one routine and are counted once. On Cortex-M a routine's size includes its `__aeabi_*` entries, which share its code.

A program that calls `memmove` can also keep `memcpy`. [What a program links](#what-a-program-links) says when.

## RV32IMC (`riscv32imc-unknown-none-elf`)

| Routine | Byte loop | Compact | Unrolled |
|---|---|---|---|
| `memcpy` | 26 | 24 | 332 |
| `memmove` | 38 | 36 | 70 |
| `memset` | 20 | 18 | 202 |
| `memcmp` / `bcmp` | 34 | 34 | 34 |

## RV32I (`riscv32i-unknown-none-elf`)

| Routine | Byte loop | Compact | Unrolled |
|---|---|---|---|
| `memcpy` | 36 | 36 | 364 |
| `memmove` | 44 | 44 | 84 |
| `memset` | 28 | 28 | 228 |
| `memcmp` / `bcmp` | 48 | 48 | 48 |

## RV32EC with WCH's Xwchc extension

The size check builds for a target file based on `riscv32emc-unknown-none-elf` with `+xwchc` added to its features. This needs nightly and the `rust-src` component. The README section [WCH chips and Xwchc](../README.md#wch-chips-and-xwchc) explains the extension.

| Routine | Byte loop | Compact | Unrolled |
|---|---|---|---|
| `memcpy` | 22 | 20 | 196 |
| `memmove` | 34 | 32 | 62 |
| `memset` | 18 | 16 | 130 |
| `memcmp` / `bcmp` | 30 | 30 | 30 |

## Cortex-M

The size check covers `thumbv6m-none-eabi`, `thumbv7m-none-eabi`, `thumbv7em-none-eabihf`, `thumbv8m.base-none-eabi` and `thumbv8m.main-none-eabi`. All of them assemble the same code to the same sizes. `compact` changes nothing on Cortex-M.

| Routine | Byte loop | Unrolled |
|---|---|---|
| `memcpy`, `__aeabi_memcpy`, `__aeabi_memcpy4`, `__aeabi_memcpy8` | 26 | 180 |
| `memmove`, `__aeabi_memmove`, `__aeabi_memmove4`, `__aeabi_memmove8` | 38 | 56 |
| `memset`, `__aeabi_memset*`, `__aeabi_memclr*` | 46 | 132 |
| `memcmp` / `bcmp` | 26 | 26 |

## What a program links

Each routine is in its own section, so the linker drops every routine the program does not call. On Cortex-M the `__aeabi_*` entries share the section of the routine they belong to. `memmove` passes regions that do not overlap to `memcpy`, so a program that calls `memmove` also keeps `memcpy`. That is true on RISC-V in both builds and on Cortex-M with `unrolled-memcpy`. The Cortex-M byte-loop `memmove` does not need `memcpy`.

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

`ci/size_check.py` holds the expected sizes and fails CI when a routine's size changes. `ci/size_check.py --xwchc` checks the Xwchc sizes. `ci/size_report.py` prints the same tables for any target. For a target without assembly it prints one table per opt-level.
