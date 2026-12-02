#!/usr/bin/env python3
"""Runs the sweep in ci/bare-test over tinymem's Rust byte loops under qemu.

build.rs picks the Thumb assembly by the target name, so a Cortex-M target
file with another name gets the Rust byte loops and their `__aeabi_*` entries
instead. The check writes such a file for a Cortex-M0 (qemu `microbit`) and a
Cortex-M3 (qemu `mps2-an385`), each a copy of the built-in target under a new
name, and builds ci/bare-test for it in each profile with a linker map. It
fails if, by the map:

- a routine in the program does not come from tinymem's library, so the
  program links the weak one from compiler_builtins
- the program holds the Thumb assembly. In the assembly each `__aeabi_*` entry
  is in the section of its routine (memcpy, memmove or memset). The byte loops
  never put one there, since an entry and its routine take different arguments
  and the compiler cannot merge them.

or if the sweep fails, or does not finish within TIMEOUT. A byte loop that the
compiler turned into a call to the routine itself never returns.

The Cortex-M0 is not run in the dev profile. That sweep takes more than ten
minutes under qemu, and the Cortex-M3 covers the unoptimized byte loops.

usage: fallback_check.py [profile ...]   (from the repository root, needs
nightly with rust-src, and qemu-system-arm)

The profiles default to dev, release and release-s.
"""
import json
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BARE = os.path.join(ROOT, "ci", "bare-test")
TARGET_DIR = os.environ.get("CARGO_TARGET_DIR", os.path.join(BARE, "target"))
PROFILES = ["dev", "release", "release-s"]
# Seconds per run.
TIMEOUT = 300
# (name of the copy, profile) pairs that are not run.
SKIPPED = {("thumbv6-fallback-none-eabi", "dev")}
# (built-in target, name of the copy, qemu machine). compiler_builtins decides
# on Thumb-1 by the part of the name before the first dash and gives the weak
# mem routines to names with `-none`, so the Cortex-M0 copy is a `thumbv6-`.
TARGETS = [
    ("thumbv6m-none-eabi", "thumbv6-fallback-none-eabi", ["-machine", "microbit"]),
    ("thumbv7m-none-eabi", "thumbv7-fallback-none-eabi", ["-machine", "mps2-an385", "-cpu", "cortex-m3"]),
]
ROUTINES = ["memcpy", "memmove", "memset", "memcmp", "bcmp"]
AEABI = [f"__aeabi_{name}{suffix}" for name in ("memcpy", "memmove", "memset", "memclr") for suffix in ("", "4", "8")]

failures = []


def fail(msg):
    failures.append(msg)
    print("FAIL", msg)


def target_file(builtin, name):
    spec = subprocess.run(["rustc", "-Z", "unstable-options", "--print", "target-spec-json", "--target", builtin],
                          capture_output=True, text=True, check=True).stdout
    spec = json.loads(spec)
    spec.pop("is-builtin", None)
    folder = os.path.join(TARGET_DIR, "target-files")
    os.makedirs(folder, exist_ok=True)
    path = os.path.join(folder, f"{name}.json")
    with open(path, "w") as f:
        json.dump(spec, f)
    return path


def origins(path):
    """Returns {symbol: (input file, input section)} from an lld map file."""
    found, current = {}, None
    with open(path) as f:
        for line in f:
            m = re.match(r"^\s*[0-9a-f]+\s+[0-9a-f]+\s+[0-9a-f]+\s+\d+\s+(.*?)\s*$", line)
            if not m:
                continue
            rest = m.group(1)
            m = re.match(r"^(.*):\((\S+)\)$", rest)
            if m:
                current = (m.group(1), m.group(2))
            elif current and " " not in rest:
                found.setdefault(rest, current)
    return found


def check(builtin, name, machine, profile):
    where = f"{name} {profile}"
    target = target_file(builtin, name)
    out = os.path.join(TARGET_DIR, name, "debug" if profile == "dev" else profile)
    elf, map_file = os.path.join(out, "bare-test"), os.path.join(out, "bare-test.map")
    subprocess.run(["cargo", "rustc", "-q", "--bin", "bare-test", "--profile", profile, "--target", target,
                    "-Zbuild-std=core", "-Zjson-target-spec", "--", "-C", f"link-arg=-Map={map_file}"],
                   check=True, cwd=BARE, env=dict(os.environ, CARGO_TARGET_DIR=TARGET_DIR))

    found = origins(map_file)
    names = ROUTINES + AEABI
    missing = [n for n in names if n not in found]
    if missing:
        fail(f"{where}: the program does not link {missing}")
        return
    foreign = [n for n in names if "libtinymem-" not in os.path.basename(found[n][0])]
    if foreign:
        fail(f"{where}: {foreign} do not come from tinymem, but from {sorted({found[n][0] for n in foreign})}")
        return
    routines = {found[n][1] for n in ("memcpy", "memmove", "memset")}
    shared = [n for n in AEABI if found[n][1] in routines]
    if shared:
        fail(f"{where}: the program holds the assembly. {shared} share a routine's section")
        return

    cmd = ["qemu-system-arm"] + machine + ["-nographic", "-semihosting-config", "enable=on,target=native",
                                           "-kernel", elf]
    try:
        # Semihosting writes to stderr.
        run = subprocess.run(cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
                             timeout=TIMEOUT)
    except subprocess.TimeoutExpired as e:
        text = e.output.decode(errors="replace") if isinstance(e.output, bytes) else (e.output or "")
        tail = text.strip().splitlines()[-1:] or ["no output"]
        fail(f"{where}: the sweep did not finish within {TIMEOUT} s, last line: {tail[0]}")
        return
    lines = run.stdout.strip().splitlines()
    oks = sum(" ok, " in line for line in lines)
    if run.returncode != 0 or lines[-1:] != ["PASS"]:
        fail(f"{where}: exit {run.returncode}, last line: {(lines or ['no output'])[-1]}")
        return
    # memcpy, memmove twice, memset, memcmp and bcmp, then the __aeabi entries.
    if oks != 6 + len(AEABI):
        fail(f"{where}: {oks} routines ok, want {6 + len(AEABI)}")
        return
    print(f"{where}: {oks} routines ok, PASS")


def main():
    profiles = sys.argv[1:] or PROFILES
    if any(p not in PROFILES for p in profiles):
        sys.exit(__doc__)
    for builtin, name, machine in TARGETS:
        for profile in profiles:
            if (name, profile) not in SKIPPED:
                check(builtin, name, machine, profile)
    if failures:
        print(f"{len(failures)} failures")
        sys.exit(1)
    print("fallback check passed")


if __name__ == "__main__":
    main()
