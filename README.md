# tinymem

[![CI](https://github.com/OpenServoCore/tinymem/actions/workflows/ci.yml/badge.svg)](https://github.com/OpenServoCore/tinymem/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/tinymem.svg)](https://crates.io/crates/tinymem)
[![docs.rs](https://img.shields.io/docsrs/tinymem)](https://docs.rs/tinymem)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](https://github.com/OpenServoCore/tinymem#license)
[![Rust 1.64+](https://img.shields.io/badge/rust-1.64%2B-orange.svg)](https://github.com/OpenServoCore/tinymem/blob/main/Cargo.toml)

Small `memcpy`, `memmove`, `memset`, `memcmp` and `bcmp` for bare-metal Rust on small microcontrollers.

On a bare-metal target, a Rust program gets these routines from `compiler_builtins`, which take more than a kilobyte of flash. tinymem is for microcontrollers that have a few kilobytes of flash, such as WCH's CH32V003 and CH32V006 and the Cortex-M0 class, and for bootloaders. The code that calls these routines stays as it is.

## Highlights

- Assembly for 32-bit RISC-V and Cortex-M, and Rust byte loops on every other bare-metal target.
- 118 bytes for all the routines on RV32IMC and 136 bytes on Cortex-M in the default build, less than a tenth of what `compiler_builtins` takes.
- An optional `unrolled` feature trades flash for speed. On a CH32V006 a 16-byte `memcpy` takes 81 cycles, against 195 in the default build.
- An optional `compact` feature leaves out the alignment padding in the RISC-V byte loops, for the smallest images, such as a bootloader in system flash.
- Every routine is tested on bare metal under qemu, on RISC-V and Cortex-M cores.
- tinymem is not meant for large bulk copies. Most routines move one byte at a time.

## Getting started

Add it to `Cargo.toml`:

```toml
[dependencies]
tinymem = "0.1"
```

Then name it once in the binary crate, for example in `main.rs`:

```rust
use tinymem as _;
```

The routines in `compiler_builtins` are weak symbols, so in a bare-metal build the linker takes `memcpy`, `memmove`, `memset`, `memcmp` and `bcmp` from tinymem instead. Without the `use` line the program keeps the routines from `compiler_builtins`.

## Feature flags

| Feature | What it turns on | Default |
|---|---|---|
| `unrolled-memcpy` | An unrolled `memcpy`, and the `memmove` that goes with it. | off |
| `unrolled-memset` | An unrolled `memset`. | off |
| `unrolled` | Both of the above. | off |
| `compact` | RISC-V byte loops without the padding that aligns their loops to 4 bytes. | off |

Without features every routine is a byte loop. The features change only the targets that have assembly. Every other target always gets the byte loop.

## Using it well

### The `use` line is required

tinymem has no items to call. Rust links a dependency only when a crate names it. Without `use tinymem as _;` the program builds without error and silently keeps the routines from `compiler_builtins`. One `use` in any crate of the program is enough. The usual place for it is the final program, because the features are chosen there too. To check that tinymem is linked, look at the size of `memcpy` in the built program, for example with `llvm-nm --print-size`.

### What each target gets

| Target | Routines |
|---|---|
| 32-bit RISC-V targets with no OS, including custom target files | RISC-V assembly. |
| `thumbv6m-`, `thumbv7m-`, `thumbv7em-` and `thumbv8m.` targets with no OS | Thumb assembly, plus the `__aeabi_memcpy`, `__aeabi_memmove`, `__aeabi_memset` and `__aeabi_memclr` families. |
| Any other target with no OS | Byte loops written in Rust, with the `__aeabi_*` families on ARM targets. |
| Targets with an OS | Nothing. The program keeps its C library's routines. |

The Thumb assembly is chosen by the name of the target, because stable Rust has no setting that tells a Cortex-M target from other ARM targets. A custom target whose name does not start with one of those prefixes gets the Rust byte loops.

### WCH chips and Xwchc

Xwchc is WCH's own compressed-instruction extension. Chips such as the CH32V003 and CH32V006 have it. It gives byte loads and stores 2-byte encodings, so the routines are smallest with it. All of them together take 104 bytes in the default build. No built-in Rust target turns it on. rustup ships no prebuilt `riscv32e*` target, so both ways of turning it on need nightly and `-Zbuild-std=core`:

- A target file (target spec JSON) based on `riscv32emc-unknown-none-elf` with `+xwchc` added to its `features`. This gives no warning.
- `-C target-feature=+xwchc` in `RUSTFLAGS`. rustc warns that the feature is unknown and that a later release will reject the flag.

Without Xwchc the routines build for `riscv32emc-unknown-none-elf` with the standard compressed encodings, and are larger.

### Byte loop or unrolled

Every routine loads and stores single bytes. Thus it works at any alignment and never makes a misaligned word access. A misaligned word access traps on a Cortex-M0. The cost is that long regions are slow. The only exceptions are the ARM EABI entries for 4-byte aligned pointers, such as `__aeabi_memcpy4`. These entries copy and fill by words.

The unrolled `memcpy` and `memset` are several times larger than the byte loops. On RV32IMC the unrolled `memcpy` takes 332 bytes instead of 26. On a CH32V006 it copies 16 bytes in less than half the cycles of the byte loop, ties with it at 2 bytes and is slightly slower at 1 byte. The linker keeps only the routines that a program calls, so only those routines take flash.

On RISC-V the byte loops align their loops to 4 bytes, for speed on a core that runs from flash without an instruction cache. The `compact` feature leaves out that padding. With compressed instructions this makes `memcpy`, `memmove` and `memset` 2 bytes smaller each. `memcmp` and the RV32I builds do not change.

### Minimum Rust version

The minimum supported Rust version is 1.64. A release that raises it also raises the minor version.

## Further reading

- [docs/sizes.md](https://github.com/OpenServoCore/tinymem/blob/main/docs/sizes.md): the size of every routine on every checked target, in both builds, which routines a program links, and the flash taken compared with `compiler_builtins`.
- [docs/speed.md](https://github.com/OpenServoCore/tinymem/blob/main/docs/speed.md): cycle counts of the byte loop and unrolled routines, measured on a CH32V006 and counted for a Cortex-M0.
- [docs/internals.md](https://github.com/OpenServoCore/tinymem/blob/main/docs/internals.md): how the assembly works, register use, the `memmove` dispatch, the ARM EABI entries, the Zcb extension and the tests.
- [CHANGELOG.md](https://github.com/OpenServoCore/tinymem/blob/main/CHANGELOG.md): the changes in each release.

## Contributing

CI runs the formatting check, clippy, the host tests, the tests on Rust 1.64, Miri, the qemu sweep on bare metal, the check of which routines a program links and the size checks on every pull request. The [workflow file](https://github.com/OpenServoCore/tinymem/blob/main/.github/workflows/ci.yml) has the details.

To run the sweep locally, install `qemu-system-riscv32` and `qemu-system-arm` and the target, then:

```sh
cd ci/bare-test
cargo run --release --target riscv32imc-unknown-none-elf --features unrolled
```

The runners are set in `ci/bare-test/.cargo/config.toml`. The Python scripts in `ci/` are run from the repository root. Each one says at the top what it needs. A change that alters the size of a routine updates the table in `ci/size_check.py` and in [docs/sizes.md](https://github.com/OpenServoCore/tinymem/blob/main/docs/sizes.md).

## License

Licensed under either of [MIT](https://github.com/OpenServoCore/tinymem/blob/main/LICENSE-MIT) or [Apache-2.0](https://github.com/OpenServoCore/tinymem/blob/main/LICENSE-APACHE), at your option.
