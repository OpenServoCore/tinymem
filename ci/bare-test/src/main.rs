//! Runs every routine of tinymem over every length 0..=140 and every pair of
//! pointer offsets 0..3 with guard bytes, plus memmove over overlapping
//! regions in both directions. Prints a summary and exits through the
//! emulator with status 0 on success.

#![no_std]
#![no_main]

use core::ffi::{c_int, c_void};
use core::fmt::Write;
use core::hint::black_box;

use tinymem as _;

#[cfg_attr(target_arch = "arm", path = "rt_arm.rs")]
#[cfg_attr(target_arch = "riscv32", path = "rt_riscv.rs")]
mod rt;

extern "C" {
    fn memcpy(dst: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    fn memmove(dst: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    fn memset(dst: *mut c_void, c: c_int, n: usize) -> *mut c_void;
    fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int;
    fn bcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int;
}

type Copy = unsafe extern "C" fn(*mut c_void, *const c_void, usize) -> *mut c_void;
type Compare = unsafe extern "C" fn(*const c_void, *const c_void, usize) -> c_int;

const MAX_N: usize = 140;
const GUARD: usize = 8; // a multiple of 8, so offset 0 is 8-byte aligned
const LEN: usize = GUARD + 3 + MAX_N + GUARD + 1;

#[repr(align(8))]
#[derive(Clone, Copy)]
struct Buf([u8; LEN]);

fn pattern(seed: u8) -> Buf {
    let mut b = Buf([0; LEN]);
    let mut i = 0;
    while i < LEN {
        b.0[i] = (i as u8).wrapping_mul(13).wrapping_add(seed);
        i += 1;
    }
    b
}

struct Out;

impl Write for Out {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for &b in s.as_bytes() {
            rt::put(b);
        }
        Ok(())
    }
}

fn fail(args: core::fmt::Arguments) -> ! {
    let _ = writeln!(Out, "FAIL {args}");
    rt::exit(false)
}

fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x == y)
}

fn sweep_copy(name: &str, f: Copy) -> usize {
    let f = black_box(f);
    sweep_copy_with(name, 1, &|d, s, n| unsafe { f(d, s, n) })
}

/// `step` is the pointer alignment the routine requires.
fn sweep_copy_with(
    name: &str,
    step: usize,
    f: &dyn Fn(*mut c_void, *const c_void, usize) -> *mut c_void,
) -> usize {
    let mut cases = 0;
    for n in 0..=MAX_N {
        for d in (0..4).step_by(step) {
            for s in (0..4).step_by(step) {
                let src = pattern(0x5A);
                let mut dst = pattern(0xC3);
                let before = dst;
                let at = GUARD + d;
                let p = unsafe { dst.0.as_mut_ptr().add(at) };
                let r = f(p.cast(), unsafe { src.0.as_ptr().add(GUARD + s) }.cast(), n);
                if r != p.cast() {
                    fail(format_args!(
                        "{name} n {n} d {d} s {s}: returned {r:?}, dst {p:?}"
                    ));
                }
                if !same(&dst.0[at..at + n], &src.0[GUARD + s..GUARD + s + n])
                    || !same(&dst.0[..at], &before.0[..at])
                    || !same(&dst.0[at + n..], &before.0[at + n..])
                {
                    fail(format_args!("{name} n {n} d {d} s {s}"));
                }
                cases += 1;
            }
        }
    }
    cases
}

fn sweep_overlap() -> usize {
    const BASE: usize = 40;
    const SPAN: usize = BASE + 3 + MAX_N + 40 + 3 + 4;
    let f: Copy = black_box(memmove);
    let mut cases = 0;
    for n in 0..=MAX_N {
        for shift in -20isize..=20 {
            for s in 0..4 {
                let mut buf = [0u8; SPAN];
                for (i, x) in buf.iter_mut().enumerate() {
                    *x = (i as u8).wrapping_mul(29).wrapping_add(7);
                }
                let from = BASE + s;
                let to = (from as isize + shift) as usize;
                let mut want = buf;
                let mut i = 0;
                while i < n {
                    want[to + i] = buf[from + i];
                    i += 1;
                }
                let p = buf.as_mut_ptr();
                let r = unsafe { f(p.add(to).cast(), p.add(from).cast(), n) };
                if r != unsafe { p.add(to).cast() } || !same(&buf, &want) {
                    fail(format_args!("memmove overlap n {n} shift {shift} s {s}"));
                }
                cases += 1;
            }
        }
    }
    cases
}

/// The fill values for memset. Only the low byte of each is stored, so 0x100
/// fills with zero and 0x15A with 0x5A.
const FILLS: [c_int; 5] = [0x00, 0xA5, 0x100, 0x15A, -1];

fn sweep_set() -> usize {
    let f = black_box(memset as unsafe extern "C" fn(*mut c_void, c_int, usize) -> *mut c_void);
    sweep_set_with("memset", 1, &FILLS, &|d, c, n| unsafe { f(d, c, n) })
}

fn sweep_set_with(
    name: &str,
    step: usize,
    fills: &[c_int],
    f: &dyn Fn(*mut c_void, c_int, usize) -> *mut c_void,
) -> usize {
    let mut cases = 0;
    for n in 0..=MAX_N {
        for d in (0..4).step_by(step) {
            for &c in fills {
                let mut dst = pattern(0x11);
                let before = dst;
                let at = GUARD + d;
                let p = unsafe { dst.0.as_mut_ptr().add(at) };
                let r = f(p.cast(), c, n);
                if r != p.cast()
                    || !dst.0[at..at + n].iter().all(|&x| x == c as u8)
                    || !same(&dst.0[..at], &before.0[..at])
                    || !same(&dst.0[at + n..], &before.0[at + n..])
                {
                    fail(format_args!("{name} n {n} d {d} c {c}"));
                }
                cases += 1;
            }
        }
    }
    cases
}

/// When the regions differ, the result has to be nonzero. With `ordered` it
/// also has to have the sign of `x - y` for the first unequal pair of bytes,
/// as for memcmp. Without it, nonzero is enough, as for bcmp.
fn sweep_compare(name: &str, f: Compare, ordered: bool) -> usize {
    let f = black_box(f);
    let mut cases = 0;
    for n in 0..=MAX_N {
        let spots = [
            None,
            Some(0),
            Some(1),
            Some(n / 2),
            Some(n.wrapping_sub(2)),
            Some(n.wrapping_sub(1)),
        ];
        for da in 0..4 {
            for db in 0..4 {
                for spot in spots {
                    if matches!(spot, Some(p) if p >= n) {
                        continue;
                    }
                    for (x, y) in [(0x00u8, 0xFFu8), (0xFF, 0x00), (0x7F, 0x80), (0x80, 0x7F)] {
                        let mut a = pattern(0x33);
                        let mut b = pattern(0x00);
                        let (ia, ib) = (GUARD + da, GUARD + db);
                        let mut i = 0;
                        while i < n {
                            b.0[ib + i] = a.0[ia + i];
                            i += 1;
                        }
                        if let Some(p) = spot {
                            a.0[ia + p] = x;
                            b.0[ib + p] = y;
                        }
                        let r = unsafe {
                            f(a.0.as_ptr().add(ia).cast(), b.0.as_ptr().add(ib).cast(), n)
                        };
                        let ok = match spot {
                            None => r == 0,
                            Some(_) if ordered => {
                                r.signum() == (i32::from(x) - i32::from(y)).signum()
                            }
                            Some(_) => r != 0,
                        };
                        if !ok {
                            fail(format_args!(
                                "{name} n {n} da {da} db {db} spot {spot:?} {x:#x}/{y:#x}: {r}"
                            ));
                        }
                        cases += 1;
                    }
                }
            }
        }
    }
    cases
}

fn run() -> ! {
    let _ = writeln!(Out, "tinymem bare-metal sweep");
    let c = sweep_copy("memcpy", memcpy);
    let _ = writeln!(Out, "memcpy ok, {c} cases");
    let c = sweep_copy("memmove", memmove);
    let _ = writeln!(Out, "memmove disjoint ok, {c} cases");
    let c = sweep_overlap();
    let _ = writeln!(Out, "memmove overlap ok, {c} cases");
    let c = sweep_set();
    let _ = writeln!(Out, "memset ok, {c} cases");
    let c = sweep_compare("memcmp", memcmp, true);
    let _ = writeln!(Out, "memcmp ok, {c} cases");
    let c = sweep_compare("bcmp", bcmp, false);
    let _ = writeln!(Out, "bcmp ok, {c} cases");
    #[cfg(target_arch = "arm")]
    aeabi::run();
    let _ = writeln!(Out, "PASS");
    rt::exit(true)
}

#[cfg(target_arch = "arm")]
mod aeabi {
    use core::ffi::c_void;
    use core::fmt::Write;
    use core::hint::black_box;

    use crate::{sweep_copy_with, sweep_set_with, Out, FILLS};

    type Copy = unsafe extern "C" fn(*mut c_void, *const c_void, usize);
    type Set = unsafe extern "C" fn(*mut c_void, usize, i32);
    type Clear = unsafe extern "C" fn(*mut c_void, usize);

    extern "C" {
        fn __aeabi_memcpy(dst: *mut c_void, src: *const c_void, n: usize);
        fn __aeabi_memcpy4(dst: *mut c_void, src: *const c_void, n: usize);
        fn __aeabi_memcpy8(dst: *mut c_void, src: *const c_void, n: usize);
        fn __aeabi_memmove(dst: *mut c_void, src: *const c_void, n: usize);
        fn __aeabi_memmove4(dst: *mut c_void, src: *const c_void, n: usize);
        fn __aeabi_memmove8(dst: *mut c_void, src: *const c_void, n: usize);
        fn __aeabi_memset(dst: *mut c_void, n: usize, c: i32);
        fn __aeabi_memset4(dst: *mut c_void, n: usize, c: i32);
        fn __aeabi_memset8(dst: *mut c_void, n: usize, c: i32);
        fn __aeabi_memclr(dst: *mut c_void, n: usize);
        fn __aeabi_memclr4(dst: *mut c_void, n: usize);
        fn __aeabi_memclr8(dst: *mut c_void, n: usize);
    }

    pub fn run() {
        let copies: [(&str, usize, Copy); 6] = [
            ("__aeabi_memcpy", 1, __aeabi_memcpy),
            ("__aeabi_memcpy4", 4, __aeabi_memcpy4),
            ("__aeabi_memcpy8", 8, __aeabi_memcpy8),
            ("__aeabi_memmove", 1, __aeabi_memmove),
            ("__aeabi_memmove4", 4, __aeabi_memmove4),
            ("__aeabi_memmove8", 8, __aeabi_memmove8),
        ];
        for (name, step, f) in copies {
            let f = black_box(f);
            let c = sweep_copy_with(name, step, &|d, s, n| {
                unsafe { f(d, s, n) };
                d
            });
            let _ = writeln!(Out, "{name} ok, {c} cases");
        }
        let sets: [(&str, usize, Set); 3] = [
            ("__aeabi_memset", 1, __aeabi_memset),
            ("__aeabi_memset4", 4, __aeabi_memset4),
            ("__aeabi_memset8", 8, __aeabi_memset8),
        ];
        for (name, step, f) in sets {
            let f = black_box(f);
            let c = sweep_set_with(name, step, &FILLS, &|d, c, n| {
                unsafe { f(d, n, c) };
                d
            });
            let _ = writeln!(Out, "{name} ok, {c} cases");
        }
        let clears: [(&str, usize, Clear); 3] = [
            ("__aeabi_memclr", 1, __aeabi_memclr),
            ("__aeabi_memclr4", 4, __aeabi_memclr4),
            ("__aeabi_memclr8", 8, __aeabi_memclr8),
        ];
        for (name, step, f) in clears {
            let f = black_box(f);
            let c = sweep_set_with(name, step, &[0], &|d, _, n| {
                unsafe { f(d, n) };
                d
            });
            let _ = writeln!(Out, "{name} ok, {c} cases");
        }
    }
}

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    let _ = writeln!(Out, "PANIC {info}");
    rt::exit(false)
}
