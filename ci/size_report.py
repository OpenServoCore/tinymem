#!/usr/bin/env python3
"""Prints the size in bytes of each tinymem routine, per target, build and
opt-level. A routine's size is the size of its section in the crate's object,
so an unrolled routine counts its run as well as its entry.

usage: size_report.py [target ...]   (from the repository root, needs the
targets installed and the llvm-tools component)
"""
import glob
import os
import re
import subprocess
import sys
import tempfile

TARGETS = ["riscv32imc-unknown-none-elf", "riscv32i-unknown-none-elf", "thumbv6m-none-eabi", "thumbv7m-none-eabi",
           "thumbv7em-none-eabihf", "thumbv8m.base-none-eabi", "thumbv8m.main-none-eabi"]
BUILDS = [("byte loop", ""), ("compact", "compact"), ("unrolled", "unrolled")]
PROFILES = ["release", "release-s"]


def tool(name):
    sysroot = subprocess.run(["rustc", "--print", "sysroot"], capture_output=True, text=True, check=True).stdout.strip()
    found = glob.glob(os.path.join(sysroot, "lib", "rustlib", "*", "bin", name))
    if not found:
        sys.exit(f"{name} not found. Install it with `rustup component add llvm-tools`.")
    return found[0]


def section_sizes(target, features, profile, obj):
    """Returns {section: (size, [global functions in it])} for the crate's object."""
    cmd = ["cargo", "rustc", "-q", "-p", "tinymem", "--lib", "--profile", profile, "--target", target]
    if target.endswith(".json"):
        cmd += ["-Zbuild-std=core", "-Zjson-target-spec"]
    if features:
        cmd += ["--features", features]
    cmd += ["--", "-C", "codegen-units=1", f"--emit=obj={obj}"]
    subprocess.run(cmd, check=True)
    out = subprocess.run([tool("llvm-objdump"), "-h", "-t", obj], capture_output=True, text=True, check=True).stdout
    size, names = {}, {}
    for line in out.splitlines():
        m = re.match(r"^\s*\d+\s+(\.text\.\S+)\s+([0-9a-f]+)\s", line)
        if m:
            size[m.group(1)] = int(m.group(2), 16)
        m = re.match(r"^[0-9a-f]+\s+g\s+F\s+(\.text\.\S+)\s+[0-9a-f]+\s+(\S+)$", line)
        if m:
            names.setdefault(m.group(1), []).append(m.group(2))
    return {sec: (n, sorted(names.get(sec, []))) for sec, n in size.items()}


def sections(target, features, profile, obj):
    # Symbols that share one section (an alias, or two routines the compiler
    # merged) are listed together.
    found = section_sizes(target, features, profile, obj)
    return {" = ".join(names or [sec[6:]]): n for sec, (n, names) in found.items()}


def main():
    targets = sys.argv[1:] or TARGETS
    with tempfile.TemporaryDirectory() as tmp:
        obj = os.path.join(tmp, "tinymem.o")
        for target in targets:
            # The assembly does not change with the opt-level.
            name = os.path.basename(target)
            assembly = name.startswith(("riscv32", "thumbv6m-", "thumbv7m-", "thumbv7em-", "thumbv8m."))
            profiles = PROFILES[:1] if assembly else PROFILES
            for profile in profiles:
                rows = {}
                for label, features in BUILDS:
                    rows[label] = sections(target, features, profile, obj)
                names = sorted(set().union(*rows.values()), key=lambda s: (s.startswith("__"), s))
                print(f"\n{os.path.basename(target)}, {profile}")
                print(f"| routine | {' | '.join(label for label, _ in BUILDS)} |")
                print("|---|" + "---|" * len(BUILDS))
                for name in names:
                    print(f"| {name} | " + " | ".join(str(rows[label].get(name, "-")) for label, _ in BUILDS) + " |")


if __name__ == "__main__":
    main()
