#!/usr/bin/env python3
"""Pack one viewer run into a single file, run.fsr.gz.

The file is gzip of this container (before gzip, all lengths are unsigned LEB128 varints):
  "FSRUN1"
  varint nsections, then per section: varint name length, name (utf-8), varint data length, data
Sections (all four are required):
  stands.csv    the stand table, plain CSV
  species.csv   species names and forms, plain CSV
  trees.fst     the tree table in FST2 (see pack_data.py), not gzipped inside the container
  manifest.json file sizes, checksums and the source commit

Usage: python3 tools/viewer/pack_single.py [data_dir]
Reads stands.csv(.gz), species.csv, trees.fst(.gz) and manifest.json from data_dir, writes
data_dir/run.fsr.gz, and removes those parts so the run is one file.
"""
import gzip
import pathlib
import sys

MAGIC = b"FSRUN1"
PARTS = ["stands.csv", "species.csv", "trees.fst", "manifest.json"]


def put_uvar(buf, n):
    while True:
        b = n & 127
        n >>= 7
        if n:
            buf.append(b | 128)
        else:
            buf.append(b)
            return


def container(sections):
    out = bytearray(MAGIC)
    put_uvar(out, len(sections))
    for name, data in sections:
        nb = name.encode("utf-8")
        put_uvar(out, len(nb))
        out += nb
        put_uvar(out, len(data))
        out += data
    return bytes(out)


def read_part(d, name):
    p = d / name
    if p.exists():
        return p.read_bytes()
    return gzip.decompress((d / (name + ".gz")).read_bytes())


def pack(data_dir):
    d = pathlib.Path(data_dir)
    sections = [(name, read_part(d, name)) for name in PARTS]
    out = d / "run.fsr.gz"
    out.write_bytes(gzip.compress(container(sections), compresslevel=9, mtime=0))
    for name in PARTS + [name + ".gz" for name in PARTS]:
        p = d / name
        if p.exists():
            p.unlink()
    return out


if __name__ == "__main__":
    target = sys.argv[1] if len(sys.argv) > 1 else str(pathlib.Path(__file__).resolve().parents[2] / "docs" / "viewer" / "data")
    out = pack(target)
    print("wrote", out, out.stat().st_size, "bytes")
