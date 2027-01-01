#!/usr/bin/env python3
"""Adds the file that the trials read to a cartridge: `add_file.py CARTRIDGE`. `cart pack` only takes the pictures and the texts of a game in Rust."""
import sys
from pathlib import Path


def size(value):
    out = bytearray()
    while value > 127:
        out.append(value & 127 | 128)
        value >>= 7
    return bytes(out + bytes([value]))


NAME = b"res:data.bin"
body = size(len(NAME)) + NAME + bytes(i * 31 % 251 for i in range(1 << 20))
with Path(sys.argv[1]).open("ab") as cartridge:
    cartridge.write(b"\0" + size(len(body)) + body)
