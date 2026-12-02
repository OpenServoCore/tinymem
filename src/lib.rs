#![doc = include_str!("../README.md")]
#![no_std]
#![no_builtins]
#![deny(unsafe_op_in_unsafe_fn)]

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
