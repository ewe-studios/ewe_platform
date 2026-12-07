"""Check the Executable and Linkable Format (ELF) guest before packaging."""

import struct
import sys

arch, path = sys.argv[1:]
with open(path, "rb") as guest:
    ident = guest.read(16)
    if ident[:7] != b"\x7fELF\x02\x01\x01":
        raise SystemExit("Expected a 64-bit, little-endian ELF guest.")
    (_, machine, _, _, ph_offset, _, _, _, ph_size, ph_count, *_) = struct.unpack(
        "<HHIQQQIHHHHHH", guest.read(48)
    )
    if machine != {"x86_64": 62, "aarch64": 183}[arch]:
        raise SystemExit(f"Expected an ELF guest for {arch}, found machine {machine}.")
    if ph_count == 0 or ph_size < 56:
        raise SystemExit("The Linux guest has no program headers.")
    for index in range(ph_count):
        guest.seek(ph_offset + index * ph_size)
        (kind,) = struct.unpack("<I", guest.read(4))
        if kind == 3:
            raise SystemExit("The Linux guest needs a dynamic loader.")
print(f"Verified static Linux {arch} guest at {path}.")
