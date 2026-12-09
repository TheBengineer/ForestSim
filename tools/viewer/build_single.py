#!/usr/bin/env python3
"""Build the one viewer page, docs/viewer/index.html, from the template tools/viewer/app.html.

The page grows one stand in the browser with the simulation engine (docs/viewer/vendor/ne_engine.wasm)
and shows each simulated year in the 3D view and the charts. Three.js and the engine are inlined as
base64, so the page works from GitHub Pages or a local file with no other files.

    python3 tools/viewer/build_single.py [out_dir]
"""
import base64
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
VIEWER = ROOT / "docs" / "viewer"
TEMPLATE = ROOT / "tools" / "viewer" / "app.html"
THREE_TAG = '<script src="vendor/three.min.js"></script>'
TITLE = "Forestry Sim stand simulation"

OUT_DIR = pathlib.Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else VIEWER

SIM_TOP = """<div class="toolbar" role="radiogroup" aria-label="Start">
      <label><input type="radio" name="simStartKind" value="field"> start at a field (no trees; they establish)</label>
      <label><input type="radio" name="simStartKind" value="forest" checked> start with an existing forest, stand age <input id="simAge" type="number" min="1" max="250" step="1" value="100" style="width:5em"> years</label>
      <label>Years to simulate <input id="simYears" type="number" min="10" max="250" step="10" value="250" style="width:5em"></label>
      <button id="simReset" type="button">Reset</button>
      <progress id="simBar" max="100" value="0" style="width:160px"></progress>
      <span id="simStatus" class="muted">Not started. Press Play to grow the stand; at the end of the years, Play grows it further.</span>
    </div>"""


def main():
    html = TEMPLATE.read_text(encoding="utf-8")
    assert html.count(THREE_TAG) == 1, "template must contain the three.js script tag once"
    three = (VIEWER / "vendor" / "three.min.js").read_text(encoding="utf-8")
    assert "</script" not in three.lower(), "three.min.js would close the inline script early"
    wasm_b64 = base64.b64encode((VIEWER / "vendor" / "ne_engine.wasm").read_bytes()).decode("ascii")
    head = "window.FS_MODE = 'sim';\nwindow.FS_WASM = \"%s\";" % wasm_b64
    out = html.replace(THREE_TAG, "<script>\n%s\n</script>\n<script>\n%s\n</script>" % (head, three))
    out = out.replace("<title>Forestry Sim stand viewer</title>", "<title>%s</title>" % TITLE)
    out = out.replace("<h1>Forestry Sim stand viewer</h1>", "<h1>%s</h1>" % TITLE)
    # the simulation's start settings sit in the 3D card; no separate simulation card
    out = re.sub(r'\s*<section class="card" aria-label="Simulation">.*?</section>', "", out, count=1, flags=re.S)
    out = out.replace("<!--SIM_TOP-->", SIM_TOP)
    out = out.replace("<h2>3D scene", "<h2>Simulation and 3D scene", 1)
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    target = OUT_DIR / "index.html"
    target.write_text(out, encoding="utf-8")
    print("wrote", target, "%d bytes" % len(out.encode("utf-8")))


if __name__ == "__main__":
    main()
