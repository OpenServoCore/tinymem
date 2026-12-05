#!/usr/bin/env python3
"""Checks the size of each tinymem routine against the table in this script.

A routine's size is the size of its section in the crate's object. The sizes
are those of the assembly, so they do not change with the opt-level.

usage: size_check.py           (from the repository root, needs the targets
                               installed and the llvm-tools component)
       size_check.py --xwchc   (needs a nightly toolchain with rust-src)

--xwchc checks RV32EC with WCH's Xwchc extension. No built-in target has that
extension, so the check writes a target file. That file is the built-in
riscv32emc-unknown-none-elf with `+xwchc` added to its features.
"""
import json
import os
import subprocess
import sys
import tempfile

from size_report import section_sizes

BUILDS = [("byte loop", ""), ("compact", "compact"), ("unrolled", "unrolled")]

# {target: {build: {section: bytes}}}
RISCV_IC = {
    "byte loop": {"memcpy": 26, "memmove": 38, "memset": 20, "memcmp": 34},
    "compact": {"memcpy": 24, "memmove": 36, "memset": 18, "memcmp": 34},
    "unrolled": {"memcpy": 332, "memmove": 70, "memset": 202, "memcmp": 34},
}
RISCV_I = {
    "byte loop": {"memcpy": 36, "memmove": 44, "memset": 28, "memcmp": 48},
    "compact": {"memcpy": 36, "memmove": 44, "memset": 28, "memcmp": 48},
    "unrolled": {"memcpy": 364, "memmove": 84, "memset": 228, "memcmp": 48},
}
XWCHC = {
    "byte loop": {"memcpy": 22, "memmove": 34, "memset": 18, "memcmp": 30},
    "compact": {"memcpy": 20, "memmove": 32, "memset": 16, "memcmp": 30},
    "unrolled": {"memcpy": 196, "memmove": 62, "memset": 130, "memcmp": 30},
}
THUMB = {
    "byte loop": {"memcpy": 26, "memmove": 38, "memset": 46, "memcmp": 26},
    "compact": {"memcpy": 26, "memmove": 38, "memset": 46, "memcmp": 26},
    "unrolled": {"memcpy": 180, "memmove": 56, "memset": 132, "memcmp": 26},
}
EXPECTED = {
    "riscv32imc-unknown-none-elf": RISCV_IC,
    "riscv32i-unknown-none-elf": RISCV_I,
    "thumbv6m-none-eabi": THUMB,
    "thumbv7m-none-eabi": THUMB,
    "thumbv7em-none-eabihf": THUMB,
    "thumbv8m.base-none-eabi": THUMB,
    "thumbv8m.main-none-eabi": THUMB,
}


def check(target, expected, obj):
    failures = 0
    for label, features in BUILDS:
        found = {sec[len(".text."):]: n for sec, (n, _) in section_sizes(target, features, "release", obj).items()}
        ok = found == expected[label]
        failures += not ok
        print(f"{'ok  ' if ok else 'FAIL'} {os.path.basename(target)}, {label}: {found}")
        if not ok:
            print(f"     want {expected[label]}")
    return failures


def xwchc_target(tmp):
    spec = subprocess.run(["rustc", "-Z", "unstable-options", "--print", "target-spec-json", "--target",
                           "riscv32emc-unknown-none-elf"], capture_output=True, text=True, check=True).stdout
    spec = json.loads(spec)
    spec.pop("is-builtin", None)
    spec["features"] = ",".join(filter(None, [spec.get("features"), "+xwchc"]))
    path = os.path.join(tmp, "riscv32emc-xwchc-none-elf.json")
    with open(path, "w") as f:
        json.dump(spec, f)
    return path


def main():
    failures = 0
    with tempfile.TemporaryDirectory() as tmp:
        obj = os.path.join(tmp, "tinymem.o")
        if sys.argv[1:] == ["--xwchc"]:
            failures += check(xwchc_target(tmp), XWCHC, obj)
        elif not sys.argv[1:]:
            for target, expected in EXPECTED.items():
                failures += check(target, expected, obj)
        else:
            sys.exit(__doc__)
    if failures:
        print(f"{failures} failures")
        sys.exit(1)
    print("size check passed")


if __name__ == "__main__":
    main()
