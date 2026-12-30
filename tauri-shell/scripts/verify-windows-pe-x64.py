#!/usr/bin/env python3
"""Verify a Windows x64 PE32+ executable without attempting to run it."""
from __future__ import annotations

import struct
import sys
from pathlib import Path


def fail(message: str) -> int:
    print(f"[FAIL] {message}", file=sys.stderr)
    return 1


def main() -> int:
    if len(sys.argv) != 2:
        print("usage: verify-windows-pe-x64.py <file>", file=sys.stderr)
        return 2
    path = Path(sys.argv[1])
    try:
        data = path.read_bytes()
    except OSError as error:
        return fail(f"could not read {path}: {error}")

    if len(data) < 0x40 or data[:2] != b"MZ":
        return fail(f"{path} does not have a valid DOS/PE header")

    pe_offset = struct.unpack_from("<I", data, 0x3C)[0]
    if pe_offset + 24 > len(data) or data[pe_offset:pe_offset + 4] != b"PE\0\0":
        return fail(f"{path} has an invalid PE signature")

    machine = struct.unpack_from("<H", data, pe_offset + 4)[0]
    optional_header_size = struct.unpack_from("<H", data, pe_offset + 20)[0]
    optional_header = pe_offset + 24
    if optional_header + optional_header_size > len(data) or optional_header_size < 2:
        return fail(f"{path} has a truncated PE optional header")

    magic = struct.unpack_from("<H", data, optional_header)[0]
    if machine != 0x8664 or magic != 0x20B:
        return fail(f"{path} is not x86_64 PE32+ (machine=0x{machine:04x}, optional-header=0x{magic:04x})")

    print(f"[PASS] Windows x64 PE32+ executable: {path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
