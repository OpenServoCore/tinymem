use core::ffi::{c_int, c_void};

use crate::bytes;

#[no_mangle]
pub unsafe extern "C" fn memcpy(dst: *mut c_void, src: *const c_void, n: usize) -> *mut c_void {
    unsafe { bytes::copy_forward(dst.cast(), src.cast(), n) };
    dst
}

#[no_mangle]
pub unsafe extern "C" fn memmove(dst: *mut c_void, src: *const c_void, n: usize) -> *mut c_void {
    unsafe { bytes::copy_either(dst.cast(), src.cast(), n) };
    dst
}

#[no_mangle]
pub unsafe extern "C" fn memset(dst: *mut c_void, c: c_int, n: usize) -> *mut c_void {
    unsafe { bytes::set(dst.cast(), c as u8, n) };
    dst
}

#[no_mangle]
pub unsafe extern "C" fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int {
    unsafe { bytes::compare(a.cast(), b.cast(), n) as c_int }
}

#[no_mangle]
pub unsafe extern "C" fn bcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int {
    unsafe { bytes::compare(a.cast(), b.cast(), n) as c_int }
}

// On ARM EABI targets the compiler calls these instead of memcpy, memmove
// and memset. Without them the program would keep the versions in
// compiler_builtins.
#[cfg(target_arch = "arm")]
mod aeabi {
    use crate::bytes;

    macro_rules! copies {
        ($($name:ident: $body:path;)*) => {$(
            #[no_mangle]
            pub unsafe extern "C" fn $name(dst: *mut u8, src: *const u8, n: usize) {
                unsafe { $body(dst, src, n) }
            }
        )*};
    }

    copies! {
        __aeabi_memcpy: bytes::copy_forward;
        __aeabi_memcpy4: bytes::copy_forward;
        __aeabi_memcpy8: bytes::copy_forward;
        __aeabi_memmove: bytes::copy_either;
        __aeabi_memmove4: bytes::copy_either;
        __aeabi_memmove8: bytes::copy_either;
    }

    macro_rules! sets {
        ($($name:ident, $clr:ident;)*) => {$(
            #[no_mangle]
            pub unsafe extern "C" fn $name(dst: *mut u8, n: usize, c: i32) {
                unsafe { bytes::set(dst, c as u8, n) }
            }

            #[no_mangle]
            pub unsafe extern "C" fn $clr(dst: *mut u8, n: usize) {
                unsafe { bytes::set(dst, 0, n) }
            }
        )*};
    }

    sets! {
        __aeabi_memset, __aeabi_memclr;
        __aeabi_memset4, __aeabi_memclr4;
        __aeabi_memset8, __aeabi_memclr8;
    }
}
