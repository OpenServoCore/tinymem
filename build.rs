use std::env;

// Stable Rust has no cfg that tells a Cortex-M target from any other ARM
// target, so the target name decides whether the Thumb assembly is used.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rustc-check-cfg=cfg(tinymem_thumb)");
    let target = env::var("TARGET").unwrap_or_default();
    let os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let cortex_m = ["thumbv6m-", "thumbv7m-", "thumbv7em-", "thumbv8m."]
        .iter()
        .any(|prefix| target.starts_with(prefix));
    if cortex_m && os == "none" {
        println!("cargo:rustc-cfg=tinymem_thumb");
    }
}
