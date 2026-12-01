"""Rebuild the Rust lookup table using the Unidecode release pinned in this crate."""
from importlib.metadata import version
from pathlib import Path
import struct

from unidecode import unidecode


def main():
    if version("Unidecode") != "1.4.0":
        raise RuntimeError("Install Unidecode==1.4.0")
    offsets = bytearray()
    data = bytearray()
    for point in range(128, 0x110000):
        if 0xD800 <= point <= 0xDFFF:
            continue
        value = unidecode(chr(point))
        if value:
            offsets.extend(struct.pack("<II", point, len(data)))
            data.extend(value.encode("ascii"))
    offsets.extend(struct.pack("<II", 0x110000, len(data)))
    directory = Path(__file__).resolve().parent / "src"
    table = struct.pack("<I", len(offsets)) + offsets + data
    (directory / "mapping.bin").write_bytes(table)


if __name__ == "__main__":
    main()
