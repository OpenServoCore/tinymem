use std::env;
use std::path::PathBuf;

fn main() {
    let dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let script = match env::var("CARGO_CFG_TARGET_ARCH").unwrap().as_str() {
        "riscv32" => "riscv.ld",
        "arm" => "arm.ld",
        other => panic!("bare-test has no linker script for {other}"),
    };
    println!("cargo:rustc-link-arg=-T{}", dir.join(script).display());
    println!("cargo:rerun-if-changed={script}");
}
