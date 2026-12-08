#!/usr/bin/env python3
"""Build the two single-page viewers from one template, tools/viewer/app.html.

  docs/viewer/index.html      the data viewer: the packed built-in run is inlined
                              (docs/viewer/data/run.fsr.gz, from pack_data.py)
  docs/viewer/sim/index.html  the simulation page: no data files; the stand is grown in the
                              browser and its 3D view shows each simulated year

Both inline three.js and the simulation engine (docs/viewer/vendor/ne_engine.wasm, as base64),
so each page works from GitHub Pages or a local file with no other files.

Run pack_data.py first (data viewer only), then:
    python3 tools/viewer/build_single.py [data_dir] [out_dir]
"""
import json
import re
import pathlib
import base64
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
VIEWER = ROOT / "docs" / "viewer"
TEMPLATE = ROOT / "tools" / "viewer" / "app.html"
THREE_TAG = '<script src="vendor/three.min.js"></script>'

args = sys.argv[1:]
DATA = pathlib.Path(args[0]).resolve() if len(args) > 0 else VIEWER / "data"
OUT_DIR = pathlib.Path(args[1]).resolve() if len(args) > 1 else VIEWER


SIM_TOP = """<div class="toolbar" role="radiogroup" aria-label="Start">
      <label><input type="radio" name="simStartKind" value="field"> start at a field (no trees; they establish)</label>
      <label><input type="radio" name="simStartKind" value="forest" checked> start with an existing forest, stand age <input id="simAge" type="number" min="1" max="250" step="1" value="100" style="width:5em"> years</label>
      <label>Years to simulate <input id="simYears" type="number" min="10" max="250" step="10" value="250" style="width:5em"></label>
      <button id="simReset" type="button">Reset</button>
      <progress id="simBar" max="100" value="0" style="width:160px"></progress>
      <span id="simStatus" class="muted">Not started. Press Play to grow the stand; at the end of the years, Play grows it further.</span>
    </div>"""


def data_url(path, mime):
    return "data:%s;base64,%s" % (mime, base64.b64encode(path.read_bytes()).decode("ascii"))


def page(html, head_script, title, h1, other_href, other_label, sim=False):
    """The template with its three.js tag replaced by the inlined script (data, engine, three.js)."""
    three = (VIEWER / "vendor" / "three.min.js").read_text(encoding="utf-8")
    assert "</script" not in three.lower(), "three.min.js would close the inline script early"
    inline = "<script>\n%s\n</script>\n<script>\n%s\n</script>" % (head_script, three)
    assert html.count(THREE_TAG) == 1, "template must contain the three.js script tag once"
    out = html.replace(THREE_TAG, inline)
    out = out.replace("<title>Forestry Sim stand viewer</title>", "<title>%s</title>" % title)
    out = out.replace("<h1>Forestry Sim stand viewer</h1>", "<h1>%s</h1>" % h1)
    if sim:
        # the simulation page: its start settings and timeline sit in the 3D card; no separate
        # simulation card, no run table
        out = re.sub(r'\s*<section class="card" aria-label="Simulation">.*?</section>', "", out, count=1, flags=re.S)
        out = out.replace("<!--SIM_TOP-->", SIM_TOP)
        out = out.replace("<h2>3D scene", "<h2>Simulation and 3D scene", 1)
    else:
        out = out.replace("<!--SIM_TOP-->", "")
    if other_href is None:
        # no link to another page: drop the navigation element from the template
        out = re.sub(r'\s*<nav class="pageNav">.*?</nav>', "", out, count=1, flags=re.S)
    else:
        out = out.replace("__OTHER_HREF__", other_href).replace("__OTHER_LABEL__", other_label)
    return out


def engine_js():
    wasm_b64 = base64.b64encode((VIEWER / "vendor" / "ne_engine.wasm").read_bytes()).decode("ascii")
    return 'window.FS_WASM = "%s";' % wasm_b64


def main():
    html = TEMPLATE.read_text(encoding="utf-8")
    # data viewer: the packed run is one file (run.fsr.gz, see pack_single.py); the page reads its manifest too
    builtin = {"run": data_url(DATA / "run.fsr.gz", "application/gzip")}
    # Escape "<" so the JSON can never end the script element.
    payload = json.dumps(builtin).replace("<", "\\u003c")
    data_html = page(html, "window.FS_BUILTIN = %s;\n%s" % (payload, engine_js()),
                     "Forestry Sim stand viewer", "Forestry Sim stand viewer",
                     None, None)
    out = OUT_DIR / "index.html"
    out.write_text(data_html, encoding="utf-8")
    print("wrote", out, "%d bytes" % len(data_html.encode("utf-8")))

    sim_html = page(html, "window.FS_MODE = 'sim';\n%s" % engine_js(),
                    "Forestry Sim stand simulation", "Forestry Sim stand simulation",
                    "../", "\u2190 Data viewer: the packed 250-year run", sim=True)
    (OUT_DIR / "sim").mkdir(parents=True, exist_ok=True)
    out = OUT_DIR / "sim" / "index.html"
    out.write_text(sim_html, encoding="utf-8")
    print("wrote", out, "%d bytes" % len(sim_html.encode("utf-8")))


if __name__ == "__main__":
    main()
