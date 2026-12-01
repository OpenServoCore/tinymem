# tinymem

`memcpy`, `memmove`, `memset`, `memcmp` and `bcmp` for bare-metal targets, small enough for a bootloader.

A Rust program for a bare-metal target calls these routines even when its source never names them. The compiler
emits the calls for struct moves, array fills, slice copies and compares. By default they come from
`compiler_builtins`, which ships one general version per architecture. On a chip with a few kilobytes of flash, no
cache and a fetch cost for every word of code, that version is large and slow for the short copies such firmware
makes. On 32-bit RISC-V the routines of this crate are written in assembly and tuned for cores that run from flash
with no instruction cache.

The crate defines these symbols only when the target has no operating system (`target_os = "none"`). On any
other target it defines nothing, so a host build or a host test that depends on it keeps the system's routines.
It is `no_std`, has no dependencies and builds on stable Rust 1.64 and later.

Copies of 1 to 3 elements are cheaper without any call. The [`tinyslice`](https://github.com/OpenServoCore/tinyslice)
crate does those at the call site, for libraries.

## Getting started

The crate is not on crates.io yet, so the firmware adds it as a git dependency:

```toml
[dependencies]
tinymem = { git = "https://github.com/OpenServoCore/tinymem" }
```

The firmware then names the crate once in its source, so that the linker sees it:

```rust
use tinymem as _;
```

The routines replace the general versions in `compiler_builtins`, which the compiler calls for struct moves, array
fills, slice copies and compares. Each routine sits in its own linker section, so a program links only the routines
it calls. A library does not depend on `tinymem`, since the choice of routines belongs to the final program.

With no feature every routine is the smallest form. A [feature](#features) selects a faster shape:

```toml
tinymem = { git = "https://github.com/OpenServoCore/tinymem", features = ["unrolled"] }
```

## Features

With no feature, every routine is a byte loop, the smallest form. A feature selects another shape for one routine.

| Feature | Routine | Shape |
| --- | --- | --- |
| (none) | all | Byte loop. |
| `unrolled-memcpy` | `memcpy` | 16 byte copies in a row, entered by one computed jump at the first byte needed. Longer copies repeat a block of 16. `memmove` uses it for regions that do not overlap. |
| `unrolled-memset` | `memset` | The same shape with one store per byte. |
| `unrolled` | both | Turns on both features above. |

Size in bytes of each routine:

| Routine | Shape | RV32EC with Xwchc | RV32IC | RV32I |
| --- | --- | --- | --- | --- |
| `memcpy` | byte loop | 22 | 26 | 36 |
| `memcpy` | unrolled | 196 | 332 | 364 |
| `memmove` | next to the byte loop | 34 | 38 | 44 |
| `memmove` | next to the unrolled `memcpy` | 62 | 70 | 84 |
| `memset` | byte loop | 18 | 20 | 28 |
| `memset` | unrolled | 130 | 202 | 228 |
| `memcmp` and `bcmp` | byte loop, one body | 30 | 34 | 48 |

The unrolled shapes pay off on cores that run code from flash with no instruction cache, where every taken branch
refetches. On a CH32V006 the unrolled `memcpy` ties the loop at 2 bytes, is faster from 3 bytes up (81 against
195 cycles at 16 bytes) and is 6 cycles slower at 1 byte. The byte loop is the smallest form and the fastest at
1 byte. On a core with an instruction cache the loop may well be as fast.

Cargo merges the features of all packages built in one invocation. A bootloader and an application in one
workspace that want different routines are built with separate `cargo build -p ...` commands.

Selecting two shapes of one routine stops the build with an error. Today each routine has only one shape besides
the loop, so this cannot happen yet.

## Targets

- 32-bit RISC-V: the routines are written in assembly, use only `x0` to `x15`, and run on RV32E and RV32I, with or
  without the compressed instructions. Every loop head and fixed jump target is 4-byte aligned. The computed entry
  into the run of the unrolled `memset` lands on a 2-byte boundary where a byte store has a 2-byte encoding. No
  routine uses a word or halfword access, since some cores trap on a misaligned one.
- Any other bare-metal target: the routines are plain Rust byte loops. They are correct but not tuned, and the
  compiler may unroll them at `opt-level = 3`. On ARM EABI targets the crate also defines the `__aeabi_memcpy`,
  `__aeabi_memmove`, `__aeabi_memset` and `__aeabi_memclr` families, which the compiler calls there instead of
  `memcpy`, `memmove` and `memset`.

The crate is `#![no_builtins]`, so the compiler does not turn its loops back into calls to the routines they
implement. This holds with fat LTO at `opt-level = 3` and `"s"`.

## How the unrolled shape picks its stride

The unrolled run is 16 load and store pairs, and the computed jump lands `n` pairs before its end. The size of a
pair depends on the target: 4 bytes where `lbu` and `sb` have 2-byte encodings, as with WCH's `Xwchc` extension,
and 8 bytes otherwise. The assembly measures the pair it was given and scales the jump by that size. A build where
the pairs come out of different sizes fails with an assembler error.

## Measured on a CH32V006

The numbers below come from one chip, a WCH CH32V006 (RV32EC with WCH's `Xwchc` extension, 48 MHz, flash with 2
wait states, no instruction cache). Each cell is the cost of the routine's body in clock cycles, the cost of an
empty call subtracted. `memcpy` and `memset` cost the same at every pointer alignment tried. A call adds 12 cycles.

| Bytes | `memcpy`, loop | `memcpy`, unrolled | `memset`, loop | `memset`, unrolled | `memcmp`, equal |
| --- | --- | --- | --- | --- | --- |
| 1 | 15 | 21 | 12 | 21 | 15 |
| 2 | 27 | 27 | 21 | 21 | 30 |
| 3 | 39 | 30 | 30 | 24 | 45 |
| 4 | 51 | 33 | 39 | 27 | 60 |
| 8 | 99 | 50 | 75 | 33 | 120 |
| 16 | 195 | 81 | 147 | 50 | 240 |
| 32 | 387 | 183 | 291 | 118 | 480 |
| 128 | 1539 | 615 | 1155 | 364 | 1920 |

`memmove` on regions that do not overlap costs 12 cycles more than the byte loop `memcpy` and 18 more than the
unrolled one. On regions that overlap it runs a byte loop in both builds: from 2 bytes up, 12 cycles a byte plus 12
when the destination is above the source and plus 15 when it is below.

Every cell had the same cost on each of 1000 calls.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at the
user's option.
