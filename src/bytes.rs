//! The byte loops that the exported routines use on targets without assembly.

pub(crate) unsafe fn copy_forward(dst: *mut u8, src: *const u8, n: usize) {
    let mut i = 0;
    while i < n {
        unsafe { *dst.add(i) = *src.add(i) };
        i += 1;
    }
}

pub(crate) unsafe fn copy_backward(dst: *mut u8, src: *const u8, n: usize) {
    let mut i = n;
    while i != 0 {
        i -= 1;
        unsafe { *dst.add(i) = *src.add(i) };
    }
}

pub(crate) unsafe fn copy_either(dst: *mut u8, src: *const u8, n: usize) {
    if (dst as usize).wrapping_sub(src as usize) >= n {
        unsafe { copy_forward(dst, src, n) }
    } else {
        unsafe { copy_backward(dst, src, n) }
    }
}

pub(crate) unsafe fn set(dst: *mut u8, byte: u8, n: usize) {
    let mut i = 0;
    while i < n {
        unsafe { *dst.add(i) = byte };
        i += 1;
    }
}

pub(crate) unsafe fn compare(a: *const u8, b: *const u8, n: usize) -> i32 {
    let mut i = 0;
    while i < n {
        let (x, y) = unsafe { (*a.add(i), *b.add(i)) };
        if x != y {
            return i32::from(x) - i32::from(y);
        }
        i += 1;
    }
    0
}
