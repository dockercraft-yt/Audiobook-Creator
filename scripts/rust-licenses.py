#!/usr/bin/env python3
"""Collects the license texts of all Rust libraries built into a program.

Usage: scripts/rust-licenses.py <package> [<target-triple>] > THIRD-PARTY-RUST.txt
"""
import json
import pathlib
import subprocess
import sys


def main():
    package = sys.argv[1]
    cmd = ["cargo", "metadata", "--format-version", "1", "--locked"]
    if len(sys.argv) > 2:
        cmd += ["--filter-platform", sys.argv[2]]
    meta = json.loads(subprocess.check_output(cmd))
    packages = {p["id"]: p for p in meta["packages"]}
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}

    todo = [i for i, p in packages.items() if p["name"] == package and p["source"] is None]
    if not todo:
        sys.exit(f"Package {package} not found")
    seen = set()
    while todo:
        current = todo.pop()
        if current in seen:
            continue
        seen.add(current)
        for dep in nodes[current]["deps"]:
            # Normal dependencies only (kind = None), no test or build dependencies.
            if any(k["kind"] is None for k in dep["dep_kinds"]):
                todo.append(dep["pkg"])

    out = sys.stdout.buffer
    out.write(f"Rust libraries in {package}\n".encode())
    for p in sorted((packages[i] for i in seen), key=lambda p: (p["name"], p["version"])):
        if p["source"] is None:  # our own crates
            continue
        head = f"\n{'=' * 78}\n{p['name']} {p['version']} – {p['license'] or 'see license file'}\n"
        head += f"Source: https://crates.io/crates/{p['name']}/{p['version']}\n"
        if p["authors"]:
            head += f"Authors: {', '.join(p['authors'])}\n"
        out.write(head.encode())
        root = pathlib.Path(p["manifest_path"]).parent
        for f in sorted(root.iterdir()):
            if f.is_file() and f.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "NOTICE", "UNLICENSE")):
                out.write(f"\n--- {f.name}\n".encode())
                out.write(f.read_bytes())


if __name__ == "__main__":
    main()
