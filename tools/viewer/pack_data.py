#!/usr/bin/env python3
"""Pack the viewer's sample CSVs into gzip files the viewer loads by default.

Reads docs/viewer/sample/stands.csv and trees.csv (the 200-year run) and writes
docs/viewer/data/stands.csv.gz, trees.csv.gz and manifest.json. The gzip output
is deterministic (mtime 0), so re-running on the same CSVs gives the same bytes.

The manifest records the git commit that last changed the source CSVs, so the
viewer can link to the commit that holds the data. Run from anywhere:
    python3 tools/viewer/pack_data.py
"""
import gzip
import hashlib
import json
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
SRC = ROOT / "docs" / "viewer" / "sample"
OUT = ROOT / "docs" / "viewer" / "data"
FILES = ["stands.csv", "trees.csv"]


def git(*args):
    return subprocess.run(["git", "-C", str(ROOT), *args], check=True,
                          capture_output=True, text=True).stdout.strip()


def source_commit(rel):
    # The last commit that changed this file: the run that produced it.
    return git("log", "-1", "--format=%H", "--", rel)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    manifest = {"files": {}, "source_commit": None, "repo": "TheBengineer/ForestSim"}
    commits = set()
    for name in FILES:
        raw_path = SRC / name
        raw = raw_path.read_bytes()
        gz = gzip.compress(raw, compresslevel=9, mtime=0)
        (OUT / (name + ".gz")).write_bytes(gz)
        rel = raw_path.relative_to(ROOT).as_posix()
        commit = source_commit(rel)
        commits.add(commit)
        manifest["files"][name] = {
            "gz": name + ".gz",
            "raw_bytes": len(raw),
            "gz_bytes": len(gz),
            "sha256_raw": hashlib.sha256(raw).hexdigest(),
            "source_commit": commit,
        }
        print(f"{name}: {len(raw):,} B -> {len(gz):,} B gzip (commit {commit[:7]})")
    if len(commits) != 1:
        sys.exit(f"source CSVs come from different commits: {sorted(commits)}")
    manifest["source_commit"] = commits.pop()
    (OUT / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    print("wrote", (OUT / "manifest.json").relative_to(ROOT))


if __name__ == "__main__":
    main()
