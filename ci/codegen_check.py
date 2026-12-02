#!/usr/bin/env python3
"""Checks which tinymem routines a program links.

Builds tinymem for the host and for bare-metal targets, and the programs in
ci/probe for riscv32imc-unknown-none-elf and thumbv6m-none-eabi with fat LTO
at opt-level 3 (`release`) and "s" (`release-s`). Fails if:

- tinymem defines a mem routine on the host, or misses one on a bare-metal
  target
- tinymem does not build for 32-bit RISC-V with Zcb turned on
- a program that calls no mem routine links one
- a program that only needs memset links another routine, or a memset whose
  size differs from that of the memset in tinymem's object for the same target
  and features. Such a memset is not tinymem's. The memset in compiler_builtins
  is weak and would otherwise pass for tinymem's. On ARM the same holds for
  the `__aeabi_memset` and `__aeabi_memclr` entries.

usage: codegen_check.py   (from the repository root, needs cargo and the
llvm-tools component)
"""
import glob
import os
import re
import subprocess
import sys
import tempfile

RISCV = "riscv32imc-unknown-none-elf"
THUMB = "thumbv6m-none-eabi"
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PROBE = os.path.join(ROOT, "ci", "probe")
TARGET_DIR = os.environ.get("CARGO_TARGET_DIR", os.path.join(PROBE, "target"))
MEM = {"memcpy", "memmove", "memset", "memcmp", "bcmp"}
# The entries an ARM EABI compiler calls, by the routine they belong to.
AEABI = {
    "memcpy": {"__aeabi_memcpy", "__aeabi_memcpy4", "__aeabi_memcpy8"},
    "memmove": {"__aeabi_memmove", "__aeabi_memmove4", "__aeabi_memmove8"},
    "memset": {"__aeabi_memset", "__aeabi_memset4", "__aeabi_memset8",
               "__aeabi_memclr", "__aeabi_memclr4", "__aeabi_memclr8"},
}

failures = []


def tool(name):
    sysroot = subprocess.run(["rustc", "--print", "sysroot"], capture_output=True, text=True, check=True).stdout.strip()
    found = glob.glob(os.path.join(sysroot, "lib", "rustlib", "*", "bin", name))
    if not found:
        sys.exit(f"{name} not found. Install it with `rustup component add llvm-tools`.")
    return found[0]


NM = tool("llvm-nm")


def build(target, profile, binary, features):
    cmd = ["cargo", "build", "--manifest-path", os.path.join(PROBE, "Cargo.toml"), "--target", target,
           "--profile", profile, "--bin", binary]
    if features:
        cmd += ["--features", features]
    subprocess.run(cmd, check=True, env=dict(os.environ, CARGO_TARGET_DIR=TARGET_DIR))
    return os.path.join(TARGET_DIR, target, profile, binary)


def symbols(elf):
    out = subprocess.run([NM, "--defined-only", elf], capture_output=True, text=True, check=True).stdout
    return {line.split()[-1] for line in out.splitlines() if line.split()}


def sized(path, extern_only=False):
    """Returns {name: size in bytes} of the defined symbols, None where a symbol has no size."""
    cmd = [NM, "--defined-only", "--print-size"] + (["--extern-only"] if extern_only else []) + [path]
    out = subprocess.run(cmd, capture_output=True, text=True, check=True).stdout
    rows = [f for f in map(str.split, out.splitlines()) if len(f) >= 3]
    return {f[-1]: int(f[1], 16) if len(f) == 4 else None for f in rows}


def fail(msg):
    failures.append(msg)
    print("FAIL", msg)


def check_sections(target, profile, features):
    where = f"{target} {profile} features [{features or 'default'}]"
    # On ARM the entries of one routine share its section, so a program that
    # needs memset holds the memset entries and no others.
    arm = target == THUMB
    every = MEM | set().union(*AEABI.values())
    wanted = {"memset"} | (AEABI["memset"] if arm else set())
    syms = symbols(build(target, profile, "none", features))
    linked = sorted(every & syms)
    if linked:
        fail(f"{where}: a program that calls nothing links {linked}")
    elf = build(target, profile, "memset_only", features)
    syms = symbols(elf)
    missing = sorted(wanted - syms)
    if missing:
        fail(f"{where}: memset_only does not link {missing}")
    others = sorted((every - wanted) & syms)
    if others:
        fail(f"{where}: memset_only links {others}")
    own = defined(target, features=features)
    linked = sized(elf)
    for name in sorted(wanted & set(linked)):
        if linked[name] is None or linked[name] != own.get(name):
            fail(f"{where}: memset_only links a {name} of {linked[name]} bytes, tinymem's has {own.get(name)}")
    print(f"{where}: memset_only links {sorted(every & syms)}, memset {linked.get('memset')} bytes")


def defined(target, rustflags=None, features="unrolled"):
    """Returns {name: size} of the global symbols of tinymem's object, built for `target`."""
    env = dict(os.environ, CARGO_TARGET_DIR=TARGET_DIR)
    if rustflags:
        env["RUSTFLAGS"] = rustflags
    cmd = ["cargo", "rustc", "-q", "-p", "tinymem", "--lib", "--release", "--target", target]
    if features:
        cmd += ["--features", features]
    with tempfile.TemporaryDirectory() as tmp:
        obj = os.path.join(tmp, "tinymem.o")
        subprocess.run(cmd + ["--", "-C", "codegen-units=1", f"--emit=obj={obj}"], check=True, cwd=ROOT, env=env)
        return sized(obj, extern_only=True)


def check_symbols():
    host = subprocess.run(["rustc", "-vV"], capture_output=True, text=True, check=True).stdout
    host = re.search(r"^host: (\S+)", host, re.M).group(1)
    aeabi = set().union(*AEABI.values())
    for target in (host, RISCV, "riscv32i-unknown-none-elf", THUMB, "thumbv7m-none-eabi"):
        syms = set(defined(target))
        if target == host:
            # Some hosts put an underscore in front of every C symbol.
            syms, want = {name.lstrip("_") for name in syms}, set()
        else:
            want = MEM | aeabi if target.startswith("thumb") else MEM
        have = (MEM | aeabi) & syms
        if have != want:
            fail(f"tinymem on {target} defines {sorted(have)}, want {sorted(want)}")
        print(f"tinymem on {target}: defines {sorted(have) or 'nothing'}")
    # Zcb gives a 2-byte encoding to only some of the loads and stores of the
    # unrolled run, which then has to be assembled without it.
    have = MEM & set(defined(RISCV, "-C target-feature=+zcb"))
    if have != MEM:
        fail(f"tinymem on {RISCV} with Zcb defines {sorted(have)}, want {sorted(MEM)}")
    print(f"tinymem on {RISCV} with Zcb: defines {sorted(have)}")


def main():
    check_symbols()
    for target in (RISCV, THUMB):
        for profile in ("release", "release-s"):
            for features in ("", "unrolled"):
                check_sections(target, profile, features)
    if failures:
        print(f"{len(failures)} failures")
        sys.exit(1)
    print("codegen check passed")


if __name__ == "__main__":
    main()
