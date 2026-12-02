# tinymem

[![CI](https://github.com/OpenServoCore/tinymem/actions/workflows/ci.yml/badge.svg)](https://github.com/OpenServoCore/tinymem/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)
[![Rust 1.64+](https://img.shields.io/badge/rust-1.64%2B-orange.svg)](https://github.com/OpenServoCore/tinymem/blob/main/Cargo.toml)

Small `memcpy`, `memmove`, `memset`, `memcmp` and `bcmp` for bare-metal Rust on small microcontrollers.

On a bare-metal target, a Rust program gets these routines from `compiler_builtins`, which take more than a kilobyte of flash. tinymem is for microcontrollers that have a few kilobytes of flash and run code straight from flash with no instruction cache, such as WCH's CH32V003 and CH32V006 and the Cortex-M0 class. Its routines are small enough for a bootloader. They are fast for the short copies that such firmware makes, for example moving a struct or a small buffer. A program adds one line to link tinymem, and its code that copies, fills or compares memory does not change.

## Highlights

- Hand-written assembly for 32-bit RISC-V, including WCH's Xwchc extension, and for Cortex-M, including the ARM EABI `__aeabi_mem*` entries.
- 118 bytes for all the routines on RV32IMC and 136 bytes on Cortex-M, less than a tenth of what `compiler_builtins` takes.
- Optional unrolled routines trade flash for speed. On a CH32V006 a 16-byte `memcpy` takes 81 cycles instead of 195.
- Every routine runs under qemu in CI on RV32I, RV32IMC, RV32IMC with Zcb, Cortex-M0 and Cortex-M3.
- The routines are not meant for large bulk copies. Apart from the aligned ARM copy and fill entries, every routine moves one byte at a time.

## Getting started

Add it to `Cargo.toml`:

```toml
[dependencies]
tinymem = "0.1"
```

Then name it once in the binary crate, for example next to the other `use` lines in `main.rs`:

```rust
use tinymem as _;
```

Build for the bare-metal target as usual. The linker then takes `memcpy`, `memmove`, `memset`, `memcmp` and `bcmp` from tinymem.

## Feature flags

No feature is on by default. Without features every routine is a byte loop, which is the smallest shape.

| Feature | What it turns on |
|---|---|
| `unrolled-memcpy` | An unrolled `memcpy`, and the `memmove` that goes with it. |
| `unrolled-memset` | An unrolled `memset`. |
| `unrolled` | Both of the above. |

An unrolled routine copies or fills up to 16 bytes with one jump into a run of 16 single-byte stores, and longer regions in blocks of 16. The byte loop takes a branch for every byte, and on a core with no instruction cache every taken branch refetches from flash. The unrolled run avoids those branches.

The unrolled routines are several times larger. On RV32IMC `memcpy` grows from 26 to 332 bytes and `memset` from 20 to 202 bytes. On Cortex-M `memcpy` grows from 26 to 180 bytes and `memset` from 46 to 132 bytes.

Measured on a CH32V006, a 16-byte `memcpy` takes 81 cycles unrolled and 195 as a byte loop, and a 16-byte `memset` takes 50 cycles unrolled and 147 as a byte loop. At 2 bytes the two `memcpy` shapes tie, and at 1 byte the unrolled one is 6 cycles slower. Counted from the Cortex-M0 instruction timings, a 16-byte `__aeabi_memcpy` takes 72 cycles unrolled and 133 as a byte loop. [docs/speed.md](https://github.com/OpenServoCore/tinymem/blob/main/docs/speed.md) has the conditions and the rest of the numbers.

The features change only the targets that have assembly. Every other target always gets the byte loop.

## Using it well

### The `use` line is required

tinymem has no items to call. Rust links a dependency only when the crate names it, so without `use tinymem as _;` the program builds without error and silently keeps the routines from `compiler_builtins`. One `use` in any crate of the program is enough. The usual place for it is the final program, because the features are chosen there too. To check that tinymem is linked, look at the size of `memcpy` in the built program, for example with `llvm-nm --print-size`.

### What each target gets

The routines depend on the target.

| Target | Routines |
|---|---|
| 32-bit RISC-V targets with no OS, including custom target files | RISC-V assembly. |
| `thumbv6m-`, `thumbv7m-`, `thumbv7em-` and `thumbv8m.` targets with no OS | Thumb assembly, plus the `__aeabi_memcpy`, `__aeabi_memmove`, `__aeabi_memset` and `__aeabi_memclr` families. |
| Any other target with no OS | Byte loops written in Rust, with the `__aeabi_*` families on ARM targets. |
| Targets with an OS | Nothing. The program keeps its C library's routines. |

The Thumb assembly is chosen by the name of the target, since stable Rust has no setting that tells a Cortex-M target from other ARM targets. A custom target whose name does not start with one of those prefixes gets the Rust byte loops. CI builds the `thumbv6m`, `thumbv7m`, `thumbv7em` and `thumbv8m` targets and checks their sizes. It runs the `thumbv6m` and `thumbv7m` targets under qemu.

### WCH chips and Xwchc

Xwchc is WCH's own compressed-instruction extension, found on chips such as the CH32V003 and CH32V006. It gives byte loads and stores 2-byte encodings, so the routines are smallest with it. All of them together take 104 bytes in the default build. No built-in Rust target turns it on. rustup ships no prebuilt `riscv32e*` target, so both ways of turning it on need nightly and `-Zbuild-std=core`:

- A target file (target spec JSON) based on `riscv32emc-unknown-none-elf` with `+xwchc` added to its `features`. This gives no warning.
- `-C target-feature=+xwchc` in `RUSTFLAGS`. rustc warns that the feature is unknown and that a later release will reject the flag.

Without Xwchc the routines build for `riscv32emc-unknown-none-elf` with the standard compressed encodings, and are larger.

### One byte at a time

Every routine loads and stores single bytes. It works at any alignment and never makes a misaligned word access. A Cortex-M0 traps on a misaligned word access. The cost is that long regions are slow. The one exception is the `__aeabi_memcpy`, `__aeabi_memset` and `__aeabi_memclr` entries that end in `4` or `8`, such as `__aeabi_memcpy4`. The ARM EABI promises them 4-byte aligned pointers, so they move whole words first and finish the last 0 to 3 bytes one at a time. The `__aeabi_memmove` entries that end in `4` or `8` move single bytes.

### What a program pays for

Each routine is in its own section, so the linker drops every routine the program does not call. On Cortex-M the `__aeabi_*` entries share the section of the routine they belong to. `memmove` passes regions that do not overlap to `memcpy`, so a program that calls `memmove` also keeps `memcpy`. That is true on RISC-V in both builds and on Cortex-M with `unrolled-memcpy`. The Cortex-M byte-loop `memmove` does not need `memcpy`.

### Minimum Rust version

The minimum supported Rust version is 1.64. A release that raises it also raises the minor version.

## Further reading

- [docs/sizes.md](https://github.com/OpenServoCore/tinymem/blob/main/docs/sizes.md): the size of every routine on every checked target, in both builds, how the sizes are measured, and the flash taken compared with `compiler_builtins`.
- [docs/speed.md](https://github.com/OpenServoCore/tinymem/blob/main/docs/speed.md): cycle counts of the byte loop and unrolled routines, measured on a CH32V006 and counted for a Cortex-M0.
- [docs/internals.md](https://github.com/OpenServoCore/tinymem/blob/main/docs/internals.md): how the assembly works, register use, the `memmove` dispatch, the ARM EABI entries and the Zcb extension.
- [tinyslice](https://github.com/OpenServoCore/tinyslice): a sibling crate for libraries. It copies 1 to 3 elements at the call site, with no function call. tinymem is normally linked by the final program.

## Contributing

CI runs the formatting check, clippy, the host tests, Miri, the qemu sweep on bare metal and the size checks on every pull request. The [workflow file](https://github.com/OpenServoCore/tinymem/blob/main/.github/workflows/ci.yml) has the details.

To run the sweep locally, install `qemu-system-riscv32` and `qemu-system-arm` and the target, then:

```sh
cd ci/bare-test
cargo run --release --target riscv32imc-unknown-none-elf --features unrolled
```

The runners are set in `ci/bare-test/.cargo/config.toml`. The Python scripts in `ci/` are run from the repository root. Each one says at the top what it needs. A change that alters the size of a routine updates the table in `ci/size_check.py` and in [docs/sizes.md](https://github.com/OpenServoCore/tinymem/blob/main/docs/sizes.md).

## License

Licensed under either of [MIT](https://github.com/OpenServoCore/tinymem/blob/main/LICENSE-MIT) or [Apache-2.0](https://github.com/OpenServoCore/tinymem/blob/main/LICENSE-APACHE), at your option.
