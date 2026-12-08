#!/usr/bin/env python3
"""Build the single-page viewer: docs/viewer/index.html.

Inputs:
  tools/viewer/app.html          the page template (its script and layout)
  docs/viewer/vendor/three.min.js  Three.js, inlined into the page
  docs/viewer/data/              built by tools/viewer/pack_data.py

Output: one HTML file with Three.js and the built-in 200-year run inlined as
data: URLs, so it works from GitHub Pages or a local file with no other files.

Run pack_data.py first, then:
    python3 tools/viewer/build_single.py
"""
import json
import pathlib
import base64

ROOT = pathlib.Path(__file__).resolve().parents[2]
VIEWER = ROOT / "docs" / "viewer"
TEMPLATE = ROOT / "tools" / "viewer" / "app.html"
OUT = VIEWER / "index.html"
# build_single.py [data_dir] [out_html], for test runs
DATA = pathlib.Path(__import__("sys").argv[1]).resolve() if len(__import__("sys").argv) > 1 else VIEWER / "data"
if len(__import__("sys").argv) > 2:
    OUT = pathlib.Path(__import__("sys").argv[2]).resolve()

THREE_TAG = '<script src="vendor/three.min.js"></script>'


def data_url(path, mime):
    return "data:%s;base64,%s" % (mime, base64.b64encode(path.read_bytes()).decode("ascii"))


def main():
    html = TEMPLATE.read_text(encoding="utf-8")
    assert html.count(THREE_TAG) == 1, "template must contain the three.js script tag once"
    three = (VIEWER / "vendor" / "three.min.js").read_text(encoding="utf-8")
    assert "</script" not in three.lower(), "three.min.js would close the inline script early"

    data = DATA
    manifest = json.loads((data / "manifest.json").read_text(encoding="utf-8"))
    builtin = {
        "manifest": manifest,
        "stands": data_url(data / "stands.csv.gz", "application/gzip"),
        "trees": data_url(data / "trees.fst.gz", "application/gzip"),
        "species": (data / "species.csv").read_text(encoding="utf-8"),
    }
    # Escape "<" so the JSON can never end the script element.
    payload = json.dumps(builtin).replace("<", "\\u003c")
    inline = "<script>window.FS_BUILTIN = %s;</script>\n<script>\n%s\n</script>" % (payload, three)
    out = html.replace(THREE_TAG, inline)
    OUT.write_text(out, encoding="utf-8")
    print("wrote", OUT, "%d bytes" % len(out.encode("utf-8")))


if __name__ == "__main__":
    main()
