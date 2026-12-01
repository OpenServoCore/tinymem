# tinymem

`memcpy`, `memmove`, `memset`, `memcmp` and `bcmp` for small microcontrollers, written in Rust.

A Rust program for a bare-metal target calls these routines even when its source never names them: the compiler
emits the calls for struct moves, array fills and slice compares. By default they come from `compiler_builtins`,
which ships one general version per architecture. `tinymem` is meant for chips where that version is too large or
too slow: a few kilobytes of flash, no cache, and a fetch cost for every word of code.

## Status

Not released. The repository holds no code yet.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at the
user's option.
