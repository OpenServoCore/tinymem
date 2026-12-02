extern crate std;

use std::vec::Vec;

use crate::bytes;

const MAX_N: usize = if cfg!(miri) { 20 } else { 140 };
const GUARD: usize = 8;
const LEN: usize = GUARD + 3 + 140 + GUARD + 1;

#[repr(align(4))]
struct Buf([u8; LEN]);

impl Buf {
    fn new(seed: u8) -> Buf {
        let mut b = Buf([0; LEN]);
        for (i, x) in b.0.iter_mut().enumerate() {
            *x = (i as u8).wrapping_mul(13).wrapping_add(seed);
        }
        b
    }
}

/// Models the unrolled memcpy as the assembly does it. A jump into the run
/// copies bytes `count - 1` down to 0. The block loop copies 16 bytes upwards.
unsafe fn unrolled_copy(dst: *mut u8, src: *const u8, n: usize) {
    unsafe fn run(dst: *mut u8, src: *const u8, count: usize) {
        for k in (0..count).rev() {
            unsafe { *dst.add(k) = *src.add(k) };
        }
    }
    if n.wrapping_sub(1) >> 4 == 0 {
        unsafe { run(dst, src, n) };
        return;
    }
    if n == 0 {
        return;
    }
    let head = n & 15;
    unsafe { run(dst, src, head) };
    let mut i = head;
    while i != n {
        for k in 0..16 {
            unsafe { *dst.add(i + k) = *src.add(i + k) };
        }
        i += 16;
    }
}

/// Models the unrolled memset as the assembly does it.
unsafe fn unrolled_set(dst: *mut u8, byte: u8, n: usize) {
    unsafe fn run(dst: *mut u8, byte: u8, count: usize) {
        for k in (0..count).rev() {
            unsafe { *dst.add(k) = byte };
        }
    }
    if n.wrapping_sub(1) >> 4 == 0 {
        unsafe { run(dst, byte, n) };
        return;
    }
    if n == 0 {
        return;
    }
    let head = n & 15;
    unsafe { run(dst, byte, head) };
    let mut i = head;
    while i != n {
        for k in 0..16 {
            unsafe { *dst.add(i + k) = byte };
        }
        i += 16;
    }
}

/// Checks that the jump target of the unrolled run, `end - n * stride`, is
/// at the pair that copies byte `n - 1` for a stride of 2, 4 and 8 bytes.
#[test]
fn computed_entry_hits_the_right_pair() {
    for stride in [2usize, 4, 8] {
        let end = 0x1000 + 16 * stride;
        for n in 1..=16usize {
            let target = end - (n << 1) * (stride / 2);
            let pair = (target - 0x1000) / stride;
            assert_eq!(15 - pair, n - 1, "stride {stride} n {n}");
            assert_eq!((target - 0x1000) % stride, 0);
        }
    }
}

fn sweep_copy(name: &str, f: unsafe fn(*mut u8, *const u8, usize)) {
    for n in 0..=MAX_N {
        for d in 0..4 {
            for s in 0..4 {
                let src = Buf::new(0x5A);
                let mut dst = Buf::new(0xC3);
                let before = dst.0;
                unsafe {
                    f(
                        dst.0.as_mut_ptr().add(GUARD + d),
                        src.0.as_ptr().add(GUARD + s),
                        n,
                    )
                };
                let at = GUARD + d;
                assert_eq!(
                    &dst.0[at..at + n],
                    &src.0[GUARD + s..GUARD + s + n],
                    "{name} n {n} d {d} s {s}"
                );
                assert_eq!(
                    &dst.0[..at],
                    &before[..at],
                    "{name} n {n} d {d} s {s}: below"
                );
                assert_eq!(
                    &dst.0[at + n..],
                    &before[at + n..],
                    "{name} n {n} d {d} s {s}: above"
                );
            }
        }
    }
}

fn sweep_set(name: &str, f: unsafe fn(*mut u8, u8, usize)) {
    for n in 0..=MAX_N {
        for d in 0..4 {
            for byte in [0x00, 0xA5, 0xFF] {
                let mut dst = Buf::new(0x11);
                let before = dst.0;
                unsafe { f(dst.0.as_mut_ptr().add(GUARD + d), byte, n) };
                let at = GUARD + d;
                assert!(
                    dst.0[at..at + n].iter().all(|&x| x == byte),
                    "{name} n {n} d {d}"
                );
                assert_eq!(&dst.0[..at], &before[..at], "{name} n {n} d {d}: below");
                assert_eq!(
                    &dst.0[at + n..],
                    &before[at + n..],
                    "{name} n {n} d {d}: above"
                );
            }
        }
    }
}

#[test]
fn copy_forward() {
    sweep_copy("copy_forward", bytes::copy_forward);
}

#[test]
fn copy_either_disjoint() {
    sweep_copy("copy_either", bytes::copy_either);
}

#[test]
fn memmove_models_disjoint() {
    sweep_copy("memmove + loop", move_loop);
    sweep_copy("memmove + unrolled", move_unrolled);
}

/// Checks that the unrolled memcpy copies bytes out of address order, so
/// overlapping regions break it. This is why memmove keeps it to disjoint
/// regions.
#[test]
fn unrolled_copy_is_not_a_forward_copy() {
    let mut buf = [1u8, 2, 3, 4, 5];
    let p = buf.as_mut_ptr();
    unsafe { unrolled_copy(p, p.add(1), 4) };
    assert_ne!(buf, [2, 3, 4, 5, 5]);
}

#[test]
fn unrolled_copy_model() {
    sweep_copy("unrolled_copy", unrolled_copy);
}

#[test]
fn set() {
    sweep_set("set", bytes::set);
}

#[test]
fn unrolled_set_model() {
    sweep_set("unrolled_set", unrolled_set);
}

/// Models memmove next to the byte-loop memcpy, as the assembly does it.
unsafe fn move_loop(dst: *mut u8, src: *const u8, n: usize) {
    if (dst as usize).wrapping_sub(src as usize) >= n {
        unsafe { bytes::copy_forward(dst, src, n) }
    } else {
        unsafe { bytes::copy_backward(dst, src, n) }
    }
}

/// Models memmove next to the unrolled memcpy, as the assembly does it. It
/// uses the unrolled copy only for regions that do not overlap.
unsafe fn move_unrolled(dst: *mut u8, src: *const u8, n: usize) {
    let ahead = (dst as usize).wrapping_sub(src as usize);
    if ahead < n {
        unsafe { bytes::copy_backward(dst, src, n) }
    } else if ahead.wrapping_neg() < n {
        unsafe { bytes::copy_forward(dst, src, n) }
    } else {
        unsafe { unrolled_copy(dst, src, n) }
    }
}

fn sweep_overlap(name: &str, f: &dyn Fn(*mut u8, *const u8, usize)) {
    const BASE: usize = 40;
    const SPAN: usize = BASE + 3 + 140 + 40 + 3 + 4;
    let max_shift: isize = if cfg!(miri) { 4 } else { 20 };
    for n in 0..=MAX_N {
        for shift in -max_shift..=max_shift {
            for s in 0..4 {
                let mut buf = [0u8; SPAN];
                for (i, x) in buf.iter_mut().enumerate() {
                    *x = (i as u8).wrapping_mul(29).wrapping_add(7);
                }
                let from = BASE + s;
                let to = (from as isize + shift) as usize;
                let mut want: Vec<u8> = buf.to_vec();
                let moved: Vec<u8> = buf[from..from + n].to_vec();
                want[to..to + n].copy_from_slice(&moved);
                let p = buf.as_mut_ptr();
                f(unsafe { p.add(to) }, unsafe { p.add(from) }, n);
                assert_eq!(&buf[..], &want[..], "{name} n {n} shift {shift} s {s}");
            }
        }
    }
}

#[test]
fn copy_either_overlap() {
    sweep_overlap("copy_either", &|d, s, n| unsafe {
        bytes::copy_either(d, s, n)
    });
}

#[test]
fn memmove_model_overlap_loop() {
    sweep_overlap("memmove + loop", &|d, s, n| unsafe { move_loop(d, s, n) });
}

#[test]
fn memmove_model_overlap_unrolled() {
    sweep_overlap("memmove + unrolled", &|d, s, n| unsafe {
        move_unrolled(d, s, n)
    });
}

fn reference_compare(a: &[u8], b: &[u8]) -> i32 {
    for (x, y) in a.iter().zip(b) {
        if x != y {
            return if x < y { -1 } else { 1 };
        }
    }
    0
}

#[test]
fn compare() {
    for n in 0..=MAX_N {
        let mut spots: Vec<Option<usize>> = std::vec![None];
        for p in [0, 1, n / 2, n.wrapping_sub(2), n.wrapping_sub(1)] {
            if p < n && !spots.contains(&Some(p)) {
                spots.push(Some(p));
            }
        }
        for da in 0..4 {
            for db in 0..4 {
                for &spot in &spots {
                    let pairs = [(0x00u8, 0xFFu8), (0x80, 0x7F), (0xFF, 0x00), (0x7F, 0x80)];
                    for &(x, y) in &pairs[..if cfg!(miri) { 2 } else { 4 }] {
                        let a_buf = Buf::new(0x33);
                        let mut a = a_buf.0;
                        let mut b = Buf::new(0x00).0;
                        b[GUARD + db..GUARD + db + n]
                            .copy_from_slice(&a[GUARD + da..GUARD + da + n]);
                        if let Some(p) = spot {
                            a[GUARD + da + p] = x;
                            b[GUARD + db + p] = y;
                        }
                        let sa = &a[GUARD + da..GUARD + da + n];
                        let sb = &b[GUARD + db..GUARD + db + n];
                        let got = unsafe { bytes::compare(sa.as_ptr(), sb.as_ptr(), n) };
                        assert_eq!(
                            got.signum(),
                            reference_compare(sa, sb),
                            "n {n} da {da} db {db} spot {spot:?}"
                        );
                        if spot.is_some() {
                            assert_eq!(got, i32::from(x) - i32::from(y));
                        } else {
                            assert_eq!(got, 0);
                        }
                    }
                }
            }
        }
    }
}
