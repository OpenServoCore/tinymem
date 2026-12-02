# Speed

These numbers compare the byte loop build with the unrolled build. There is no speed comparison against `compiler_builtins`.

On a core that runs code straight from flash with no instruction cache, every taken branch refetches from flash. The byte loop takes a branch for every byte. The unrolled routines copy or fill up to 16 bytes after one computed jump, and longer regions in blocks of 16.

## Measured on a WCH CH32V006

The chip is RV32EC with Xwchc and runs at 48 MHz from flash with 2 wait states and no instruction cache. The numbers are the cost of the routine body in clock cycles, with the cost of an empty call subtracted.

| Call | Byte loop | Unrolled |
|---|---|---|
| `memcpy`, 16 bytes | 195 | 81 |
| `memset`, 16 bytes | 147 | 50 |

At 2 bytes the two `memcpy` shapes take the same time. At 1 byte the unrolled `memcpy` is 6 cycles slower than the byte loop.

## Counted for a Cortex-M0

These numbers are counted from the Cortex-M0 instruction timings with no flash wait states. They are not measured on a chip.

| Call | Byte loop | Unrolled |
|---|---|---|
| `__aeabi_memcpy`, 16 bytes | 133 | 72 |
| `__aeabi_memset`, 16 bytes | 101 | 40 |
| `__aeabi_memcpy4`, 16 bytes | 38 | 41 |

`__aeabi_memcpy4` gets 4-byte aligned pointers and moves whole words in both builds. The unrolled build costs 3 cycles more, since it ends with the computed jump even when no bytes are left.
