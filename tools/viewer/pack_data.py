#!/usr/bin/env python3
"""Pack the viewer's built-in data from the 200-year run in docs/viewer/sample/.

Writes into docs/viewer/data/:
  stands.csv.gz  the stand table, gzip of the CSV (small, kept as CSV)
  trees.fst.gz   the tree table in the FST1 format below, then gzip
  manifest.json  file sizes, checksums and the source commit

FST2 is a column-wise binary of tree "segments". A segment is one tree's run of
logged years with the same stand, tree id, position and species, with no gap in
years. A tree id reused by a new seedling starts a new segment. Per-year values
are stored as deltas between logged years, as zigzag varints, one stream per
field, so gzip sees similar bytes together. Values are stored at the CSV's own
precision (x, y, height, crown ratio, crown width in 0.01; DBH in 0.001), so
decoding reproduces the CSV text exactly.

Container layout, before gzip (all varints are unsigned LEB128):
  "FST2"
  varint nseg, varint nyears, varint year[nyears]
  varint nspecies, then per species: varint len, ascii name
  then 14 streams, each: varint byte length, bytes
    st      u8 stand id per segment
    tid     varint tree id per segment
    xd, yd  zigzag varint delta of round(x*100), round(y*100) vs the previous segment
    sp      u8 species index per segment
    start   u8 index into year[] of the segment's first logged year
    len     u8 number of logged years in the segment
    dbhd    zigzag varint delta of round(dbh*1000) per row, reset per segment
    htd     zigzag varint delta of round(height*100) per row, reset per segment
    crd     zigzag varint delta of round(crown_ratio*100) per row, reset per segment
    cwd     zigzag varint delta of round(crown_width*100) per row with a width, reset per segment
    cwmiss  u8 per row: 1 if the row has no crown width (red spruce in this run), else 0
    snag    u8 per segment: 1 if the segment is a standing dead tree (no crown), else 0
    born    varint per segment: the first year the tree stood (seedlings from establishment)

Usage: python3 tools/viewer/pack_data.py
"""
import csv
import gzip
import hashlib
import io
import json
import pathlib
import subprocess
import sys
import collections

ROOT = pathlib.Path(__file__).resolve().parents[2]
SRC = ROOT / "docs" / "viewer" / "sample"
OUT = ROOT / "docs" / "viewer" / "data"
if len(sys.argv) > 1:  # pack_data.py [src_dir] [out_dir], for test runs
    SRC = pathlib.Path(sys.argv[1]).resolve()
if len(sys.argv) > 2:
    OUT = pathlib.Path(sys.argv[2]).resolve()
REPO = "TheBengineer/ForestSim"


# ---- varint helpers --------------------------------------------------------

def put_uvar(buf, n):
    assert n >= 0
    while True:
        b = n & 127
        n >>= 7
        if n:
            buf.append(b | 128)
        else:
            buf.append(b)
            return


def put_svar(buf, n):
    put_uvar(buf, (n << 1) if n >= 0 else ((-n << 1) - 1))


class Reader:
    def __init__(self, data):
        self.d = data
        self.i = 0

    def uvar(self):
        n = shift = 0
        while True:
            b = self.d[self.i]
            self.i += 1
            n |= (b & 127) << shift
            if not b & 128:
                return n
            shift += 7

    def svar(self):
        n = self.uvar()
        return (n >> 1) if not n & 1 else -((n + 1) >> 1)

    def bytes(self, k):
        out = self.d[self.i:self.i + k]
        self.i += k
        return out


# ---- encode / decode -------------------------------------------------------

def encode_trees(rows):
    """rows: list of dicts with the trees.csv columns (strings). Returns FST2 bytes (not gzipped)."""
    years = sorted({int(r["year"]) for r in rows})
    yi = {y: i for i, y in enumerate(years)}
    species = sorted({r["species"] for r in rows})
    si = {s: i for i, s in enumerate(species)}
    assert len(years) <= 255 and len(species) <= 255

    by = collections.defaultdict(list)
    for r in rows:
        by[(int(r["stand_id"]), int(r["tree_id"]))].append(r)
    segs = []
    for (stand, tid), v in by.items():
        v.sort(key=lambda r: int(r["year"]))
        cur = None
        for r in v:
            snag = 1 if r.get("status", "") == "snag" else 0
            born = int(r.get("born", "0") or 0)
            key = (r["x_ft"], r["y_ft"], r["species"], snag, born)
            y = yi[int(r["year"])]
            if cur and cur["key"] == key and y == cur["end"] + 1:
                cur["rows"].append(r)
                cur["end"] = y
            else:
                if cur:
                    segs.append(cur)
                cur = {"stand": stand, "tid": tid, "key": key, "start": y, "end": y, "rows": [r]}
        segs.append(cur)
    segs.sort(key=lambda s: (s["stand"], s["start"], s["tid"]))
    assert all(len(s["rows"]) <= 255 for s in segs)

    st, tids, xd, yd, sp, start, ln = (bytearray() for _ in range(7))
    dbhd, htd, crd, cwd, cwmiss, snag_s, born_s = (bytearray() for _ in range(7))
    px = py = 0
    for s in segs:
        st.append(s["stand"])
        put_uvar(tids, s["tid"])
        x = round(float(s["key"][0]) * 100)
        y = round(float(s["key"][1]) * 100)
        put_svar(xd, x - px)
        put_svar(yd, y - py)
        px, py = x, y
        sp.append(si[s["key"][2]])
        snag_s.append(s["key"][3])
        put_uvar(born_s, s["key"][4])
        start.append(s["start"])
        ln.append(len(s["rows"]))
        pd = ph = pc = pw = 0
        for r in s["rows"]:
            d = round(float(r["dbh_in"]) * 1000)
            put_svar(dbhd, d - pd); pd = d
            h = round(float(r["height_ft"]) * 100)
            put_svar(htd, h - ph); ph = h
            # snags have no crown ratio: stored as 0 and written back empty
            c = round(float(r["crown_ratio_pct"] or 0) * 100)
            put_svar(crd, c - pc); pc = c
            if r["crown_width_ft"] == "":
                cwmiss.append(1)
            else:
                cwmiss.append(0)
                w = round(float(r["crown_width_ft"]) * 100)
                put_svar(cwd, w - pw); pw = w

    streams = [st, tids, xd, yd, sp, start, ln, dbhd, htd, crd, cwd, cwmiss, snag_s, born_s]
    out = bytearray(b"FST2")
    put_uvar(out, len(segs))
    put_uvar(out, len(years))
    for y in years:
        put_uvar(out, y)
    put_uvar(out, len(species))
    for s in species:
        b = s.encode("ascii")
        put_uvar(out, len(b))
        out += b
    for stream in streams:
        put_uvar(out, len(stream))
        out += stream
    return bytes(out)


def decode_trees(data):
    """Inverse of encode_trees. Returns rows as dicts of strings, formatted like trees.csv."""
    r = Reader(data)
    assert r.bytes(4) == b"FST2", "not an FST2 file"
    nseg = r.uvar()
    years = [r.uvar() for _ in range(r.uvar())]
    species = []
    for _ in range(r.uvar()):
        species.append(r.bytes(r.uvar()).decode("ascii"))
    streams = []
    for _ in range(14):
        streams.append(Reader(r.bytes(r.uvar())))
    st, tids, xd, yd, sp, start, ln, dbhd, htd, crd, cwd, cwmiss, snag_s, born_s = streams

    rows = []
    px = py = 0
    for _ in range(nseg):
        stand = st.bytes(1)[0]
        tid = tids.uvar()
        px += xd.svar(); py += yd.svar()
        spc = species[sp.bytes(1)[0]]
        is_snag = snag_s.bytes(1)[0]
        born = born_s.uvar()
        s0 = start.bytes(1)[0]
        n = ln.bytes(1)[0]
        pd = ph = pc = pw = 0
        for k in range(n):
            pd += dbhd.svar(); ph += htd.svar(); pc += crd.svar()
            missing = cwmiss.bytes(1)[0]
            if missing:
                cw = ""
            else:
                pw += cwd.svar()
                cw = "%.2f" % (pw / 100)
            rows.append({
                "stand_id": str(stand),
                "year": str(years[s0 + k]),
                "tree_id": str(tid),
                "species": spc,
                "x_ft": "%.2f" % (px / 100),
                "y_ft": "%.2f" % (py / 100),
                "dbh_in": "%.3f" % (pd / 1000),
                "height_ft": "%.2f" % (ph / 100),
                "crown_ratio_pct": "" if is_snag else "%.2f" % (pc / 100),
                "crown_width_ft": cw,
                "rel_light": "",
                "status": "snag" if is_snag else "live",
                "born": str(born),
            })
    return rows


# ---- main ------------------------------------------------------------------

def git(*args):
    return subprocess.run(["git", "-C", str(ROOT), *args], check=True,
                          capture_output=True, text=True).stdout.strip()


def source_commit(rel):
    return git("log", "-1", "--format=%H", "--", rel)


def gz(data):
    return gzip.compress(data, compresslevel=9, mtime=0)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    manifest = {"repo": REPO, "files": {}, "source_commit": None}
    commits = set()

    def load(name):
        raw_path = SRC / name
        try:
            rel = raw_path.relative_to(ROOT).as_posix()
            c = source_commit(rel) or "uncommitted"  # new or test files have no commit yet
        except ValueError:
            c = "uncommitted"  # outside the repo (a test run)
        if c != "uncommitted":
            commits.add(c)
        return raw_path.read_bytes(), c

    # stands: gzip of the CSV, as before
    raw, c = load("stands.csv")
    out = gz(raw)
    (OUT / "stands.csv.gz").write_bytes(out)
    manifest["files"]["stands.csv"] = {"file": "stands.csv.gz", "raw_bytes": len(raw), "bytes": len(out),
                                      "sha256_raw": hashlib.sha256(raw).hexdigest(), "source_commit": c}

    # species: names and forms, from the engine (plain CSV, small)
    raw, c = load("species.csv")
    (OUT / "species.csv").write_bytes(raw)
    manifest["files"]["species.csv"] = {"file": "species.csv", "raw_bytes": len(raw), "bytes": len(raw),
                                       "sha256_raw": hashlib.sha256(raw).hexdigest(), "source_commit": c}

    # trees: FST2, then gzip
    raw, c = load("trees.csv")
    rows = list(csv.DictReader(io.StringIO(raw.decode("utf-8"))))
    fst = encode_trees(rows)
    out = gz(fst)
    (OUT / "trees.fst.gz").write_bytes(out)
    manifest["files"]["trees.csv"] = {"file": "trees.fst.gz", "format": "FST2 (see tools/viewer/pack_data.py)",
                                     "raw_bytes": len(raw), "fst_bytes": len(fst), "bytes": len(out),
                                     "sha256_raw": hashlib.sha256(raw).hexdigest(), "source_commit": c}

    # verify the trees round trip against the CSV, as a set of rows
    back = decode_trees(gzip.decompress(out))
    cols = [k for k in rows[0] if k not in ("rel_light", "vigor", "born", "status")]
    want = collections.Counter(tuple(r[k] for k in cols) for r in rows)
    got = collections.Counter(tuple(d[k] for k in cols) for d in back)
    if want != got:
        sys.exit("round trip mismatch: %d rows vs %d" % (sum(want.values()), sum(got.values())))
    print("trees round trip ok: %d rows" % len(back))

    if len(commits) > 1:
        sys.exit("source CSVs come from different commits: %s" % sorted(commits))
    manifest["source_commit"] = commits.pop() if commits else git("rev-parse", "HEAD")
    (OUT / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    for name, f in manifest["files"].items():
        print(name, "->", f["file"], f["bytes"], "bytes")
    print("wrote", OUT / "manifest.json")


if __name__ == "__main__":
    main()
