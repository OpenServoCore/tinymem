#!/usr/bin/env python3
"""Checks which tinymem routines a program links.

Builds tinymem for the host and for bare-metal targets, and the programs in
ci/probe for riscv32imc-unknown-none-elf with fat LTO at opt-level 3
(`release`) and "s" (`release-s`). Fails if:

- tinymem defines a mem routine on the host, or misses one on a bare-metal
  target;
- a program that calls no mem routine links one;
- a program that only needs memset links memcpy or its unrolled run.

usage: codegen_check.py   (from the repository root; needs cargo and the
llvm-tools component)
"""
import glob
import os
import re
import subprocess
import sys
import tempfile

TARGET = "riscv32imc-unknown-none-elf"
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PROBE = os.path.join(ROOT, "ci", "probe")
TARGET_DIR = os.environ.get("CARGO_TARGET_DIR", os.path.join(PROBE, "target"))
MEM = {"memcpy", "memmove", "memset", "memcmp", "bcmp"}

failures = []


def tool(name):
    sysroot = subprocess.run(["rustc", "--print", "sysroot"], capture_output=True, text=True, check=True).stdout.strip()
    found = glob.glob(os.path.join(sysroot, "lib", "rustlib", "*", "bin", name))
    if not found:
        sys.exit(f"{name} not found. Install it with `rustup component add llvm-tools`.")
    return found[0]


OBJDUMP, NM = tool("llvm-objdump"), tool("llvm-nm")


def build(profile, binary, features):
    cmd = ["cargo", "build", "--manifest-path", os.path.join(PROBE, "Cargo.toml"), "--target", TARGET,
           "--profile", profile, "--bin", binary]
    if features:
        cmd += ["--features", features]
    subprocess.run(cmd, check=True, env=dict(os.environ, CARGO_TARGET_DIR=TARGET_DIR))
    return os.path.join(TARGET_DIR, TARGET, profile, binary)


def symbols(elf):
    out = subprocess.run([NM, "--defined-only", elf], capture_output=True, text=True, check=True).stdout
    return {line.split()[-1] for line in out.splitlines() if line.split()}


def functions(elf):
    """Returns {name: [(mnemonic, operands)]} from the disassembly."""
    out = subprocess.run([OBJDUMP, "-d", "--no-show-raw-insn", "--no-print-imm-hex", elf],
                         capture_output=True, text=True, check=True).stdout
    funcs, cur = {}, None
    for line in out.splitlines():
        m = re.match(r"^[0-9a-f]+ <(.+)>:$", line)
        if m:
            cur = funcs.setdefault(m.group(1), [])
            continue
        m = re.match(r"^\s*[0-9a-f]+:\s+(\S+)\s*(.*)$", line)
        if m and cur is not None:
            cur.append((m.group(1), m.group(2)))
    return funcs


def fail(msg):
    failures.append(msg)
    print("FAIL", msg)


def check_sections(profile, features):
    where = f"{profile} features [{features or 'default'}]"
    syms = symbols(build(profile, "none", features))
    linked = sorted(MEM & syms)
    if linked:
        fail(f"{where}: a program that calls nothing links {linked}")
    elf = build(profile, "memset_only", features)
    syms = symbols(elf)
    if "memset" not in syms:
        fail(f"{where}: memset_only does not link memset")
    others = sorted((MEM - {"memset"}) & syms)
    if others:
        fail(f"{where}: memset_only links {others}")
    run = [ops for body in functions(elf).values() for mn, ops in body if mn == "lbu" and ops == "a4, 15(a1)"]
    if run:
        fail(f"{where}: memset_only holds memcpy's unrolled run")
    print(f"{where}: memset_only links {sorted(MEM & syms)}")


def check_symbols():
    host = subprocess.run(["rustc", "-vV"], capture_output=True, text=True, check=True).stdout
    host = re.search(r"^host: (\S+)", host, re.M).group(1)
    for target in (host, TARGET, "riscv32i-unknown-none-elf", "thumbv6m-none-eabi"):
        with tempfile.TemporaryDirectory() as tmp:
            obj = os.path.join(tmp, "tinymem.o")
            subprocess.run(["cargo", "rustc", "-q", "-p", "tinymem", "--lib", "--release", "--target", target,
                            "--", "-C", "codegen-units=1", f"--emit=obj={obj}"], check=True, cwd=ROOT,
                           env=dict(os.environ, CARGO_TARGET_DIR=TARGET_DIR))
            out = subprocess.run([NM, "--defined-only", "--extern-only", obj], capture_output=True, text=True,
                                 check=True).stdout
        defined = {line.split()[-1].lstrip("_") for line in out.splitlines() if line.split()}
        have = sorted(MEM & defined)
        want = [] if target == host else sorted(MEM)
        if have != want:
            fail(f"tinymem on {target} defines {have}, want {want}")
        print(f"tinymem on {target}: defines {have or 'nothing'}")


def main():
    check_symbols()
    for profile in ("release", "release-s"):
        for features in ("", "unrolled"):
            check_sections(profile, features)
    if failures:
        print(f"{len(failures)} failures")
        sys.exit(1)
    print("codegen check passed")


if __name__ == "__main__":
    main()
