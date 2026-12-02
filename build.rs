use std::env;
use std::process::Command;

// Stable Rust has no cfg that tells a Cortex-M target from any other ARM
// target, so the target name decides whether the Thumb assembly is used.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    // Cargo before 1.80 warns about this line.
    if rustc_minor().map_or(false, |minor| minor >= 80) {
        println!("cargo:rustc-check-cfg=cfg(tinymem_thumb)");
    }
    let target = env::var("TARGET").unwrap_or_default();
    let os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let cortex_m = ["thumbv6m-", "thumbv7m-", "thumbv7em-", "thumbv8m."]
        .iter()
        .any(|prefix| target.starts_with(prefix));
    if cortex_m && os == "none" {
        println!("cargo:rustc-cfg=tinymem_thumb");
    }
}

// Reads the 64 out of "rustc 1.64.0 (a55dd71d5 2022-09-19)".
fn rustc_minor() -> Option<u32> {
    let rustc = env::var_os("RUSTC")?;
    let out = Command::new(rustc).arg("--version").output().ok()?;
    let text = String::from_utf8(out.stdout).ok()?;
    text.split(' ').nth(1)?.split('.').nth(1)?.parse().ok()
}
