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
fn set() {
    sweep_set("set", bytes::set);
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
            // Under Miri only `a` moves, which still gives every relative offset.
            for db in 0..if cfg!(miri) { 1 } else { 4 } {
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
