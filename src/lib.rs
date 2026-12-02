#![doc = include_str!("../README.md")]
#![no_std]
#![no_builtins]
#![deny(unsafe_op_in_unsafe_fn)]

// Each list holds the features that select a shape of one routine. Any two
// of them enabled together stop the build. A new shape is added to its list.
macro_rules! one_shape {
    ($routine:literal: $($feature:literal),+) => {
        one_shape!(@pairs $routine; $($feature),+);
    };
    (@pairs $routine:literal; $first:literal $(, $rest:literal)*) => {
        $(
            #[cfg(all(feature = $first, feature = $rest))]
            compile_error!(concat!(
                "The features `", $first, "` and `", $rest, "` each select a shape of ",
                $routine, ". Enable at most one of them."
            ));
        )*
        one_shape!(@pairs $routine; $($rest),*);
    };
    (@pairs $routine:literal;) => {};
}

one_shape!("memcpy": "unrolled-memcpy");
one_shape!("memset": "unrolled-memset");

#[cfg(all(target_arch = "riscv32", target_os = "none"))]
mod riscv32;

// build.rs sets `tinymem_thumb` on the Cortex-M targets.
#[cfg(tinymem_thumb)]
mod thumb;

#[cfg(any(
    test,
    all(target_os = "none", not(target_arch = "riscv32"), not(tinymem_thumb))
))]
mod bytes;

#[cfg(all(target_os = "none", not(target_arch = "riscv32"), not(tinymem_thumb)))]
mod export;

#[cfg(test)]
mod tests;
