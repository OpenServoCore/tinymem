# Internals

This page describes how the routines are built. A user of tinymem does not need it.

## Source layout

- `src/riscv32/*.s` is the RISC-V assembly, used on `riscv32` targets with no OS.
- `src/thumb/*.s` is the Thumb assembly, used on Cortex-M targets with no OS.
- `src/export.rs` exports the routines on every other target with no OS. They call the byte loops in `src/bytes.rs`.
- `build.rs` sets the `tinymem_thumb` cfg when the target name starts with `thumbv6m-`, `thumbv7m-`, `thumbv7em-` or `thumbv8m.` and the target has no OS.
- On targets with an OS the crate defines nothing.

The crate is `#![no_builtins]`, so the compiler does not turn the Rust byte loops back into calls to `memcpy` or `memset`.

Each assembly file has one routine, and one shape of it for each build. `src/riscv32.rs` and `src/thumb.rs` pick the file with the feature flags and include it with `global_asm!`.

## Calling convention

The routines follow the C prototypes.

- `memcpy(dst, src, n)` and `memmove(dst, src, n)` return `dst`.
- `memset(dst, c, n)` stores the low byte of `c` and returns `dst`.
- `memcmp(a, b, n)` and `bcmp(a, b, n)` return a negative value, zero or a positive value, as C requires. In the current code they are one routine.

On RISC-V the arguments are in `a0`, `a1`, `a2` and the result is in `a0`. The routines use `a0` to `a5` and `t1`. All of them are caller-saved. The unrolled `memcpy` and `memset` also overwrite `ra` when they copy or fill more than 16 bytes. They keep the return address in `t1` and call the run. The routines are assembled with `.option norelax`.

On Cortex-M the arguments are in `r0`, `r1`, `r2` and the result is in `r0`. The routines use `r0` to `r3` and `r12`. `memcmp` also saves and restores `r4`. The ARM EABI entries take their arguments in a different order:

- `__aeabi_memcpy*(dst, src, n)` and `__aeabi_memmove*(dst, src, n)`
- `__aeabi_memset*(dst, n, c)`
- `__aeabi_memclr*(dst, n)`

The `__aeabi_*` entries return nothing, so the ABI lets them change `r0`. The entries that end in `4` and `8` get 4-byte aligned pointers from the ABI. Those of `__aeabi_memcpy`, `__aeabi_memset` and `__aeabi_memclr` move whole words first and leave the last 0 to 3 bytes to the byte loop, or to the unrolled run in an unrolled build. Those of `__aeabi_memmove` move single bytes.

## Byte loop

The byte loop moves one byte per iteration. On Cortex-M the loop counts the index down from `n - 1` to 0, so one `subs` both steps the index and ends the loop, and `r0` keeps its value.

## Unrolled run

The unrolled `memcpy` has a run of 16 load and store pairs. `S` is the size of one pair. Pair `j` copies byte `15 - j`, so a jump to `end - n * S` copies bytes `n - 1` down to 0. A copy of 1 to 16 bytes takes one computed jump. A longer copy moves blocks of 16 and uses the run for the remainder.

- On RISC-V, `S` is 4 where `lbu` and `sb` both have 2-byte encodings and 8 otherwise. `S` is read off the last pair, which has offset 0. A `.org` fails the build if any pair is longer than the last one. A copy longer than 16 bytes copies its `n mod 16` head through the run as a call, then blocks of 16.
- On Cortex-M every pair is 4 bytes, and a `.org` checks it. A copy longer than 16 bytes moves blocks of 16 until 1 to 16 bytes are left, then takes the jump. The block loop advances `r0`, so `memcpy` called by name saves `r0` around a call to `__aeabi_memcpy`.

The unrolled `memset` has the same shape with one store per byte. On Cortex-M each store is 2 bytes. On RISC-V each store is 2 or 4 bytes.

## Zcb

The Zcb extension gives 2-byte encodings to loads and stores with offsets 0 to 3 only. In an unrolled run the pairs would then have different sizes, so `src/riscv32.rs` assembles the unrolled shapes with Zcb turned off. The byte loops are assembled with whatever the target has.

## memmove

The byte-loop `memcpy` on RISC-V copies upwards. That is safe whenever `dst - src`, taken unsigned, is at least `n`, so `memmove` jumps to `memcpy` in that case and copies downwards otherwise.

The unrolled `memcpy` does not copy in address order. `memmove` gives it only regions that do not overlap. Two regions do not overlap when `dst - src` and `src - dst`, taken unsigned, are both at least `n`. Overlapping regions take a byte loop in the direction that reads each byte before it is overwritten.

On Cortex-M the byte-loop `memmove` has both loops and does not need `memcpy`. The unrolled `memmove` jumps to `__aeabi_memcpy` through an address loaded from a literal, because a Thumb branch to another section reaches only 2 KiB. The literal holds an absolute address, so the unrolled `memmove` is not position independent.

## Sections

Each routine is in its own section. The sections are `.text.memcpy`, `.text.memmove`, `.text.memset` and `.text.memcmp`. On Cortex-M the `__aeabi_*` entries of a routine are in the same section as the routine. The linker drops the sections a program does not use.

## Tests

- `src/tests.rs` runs on the host and under Miri. It tests the Rust byte loops.
- `ci/bare-test` runs every routine and every `__aeabi_*` entry on bare metal under qemu. The targets are `riscv32imc-unknown-none-elf` with and without Zcb, `riscv32i-unknown-none-elf`, `thumbv6m-none-eabi` (a Cortex-M0) and `thumbv7m-none-eabi` (a Cortex-M3). It tests every length from 0 to 140 and every pair of pointer offsets from 0 to 3, with guard bytes on both sides. It also tests `memmove` over overlapping regions in both directions.
- `ci/fallback_check.py` runs the same sweep over the Rust byte loops. It builds `ci/bare-test` for Cortex-M target files whose names do not select the assembly. Building for a target file needs nightly.
- `ci/codegen_check.py` builds the programs in `ci/probe`. It checks that a program that calls nothing links no routine, that a program that needs only `memset` links only `memset`, and that the `memset` it links is tinymem's and not the one from `compiler_builtins`.
- `ci/size_check.py` checks the size of each routine on the RISC-V targets and on the `thumbv6m`, `thumbv7m`, `thumbv7em` and `thumbv8m` targets. See [sizes.md](sizes.md).
