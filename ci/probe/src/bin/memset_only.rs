//! Needs memset and nothing else.
// The probes are only linked and disassembled, never called.
#![allow(clippy::missing_safety_doc)]
#![no_std]
#![no_main]

use probe as _;
use tinymem as _;

#[no_mangle]
pub unsafe extern "C" fn probe_memset(p: *mut u8, n: usize) {
    unsafe { core::ptr::write_bytes(p, 0xA5, n) }
}

probe::keep!(probe_memset);
