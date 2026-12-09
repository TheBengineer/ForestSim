"""Minimal SVG charts with no dependencies: lines, target boxes and horizontal bars."""
import html

W, H = 760, 420
ML, MR, MT, MB = 70, 190, 40, 55  # margins; right margin holds the legend


def _nice_max(v):
    if v <= 0:
        return 1.0
    import math
    e = 10 ** math.floor(math.log10(v))
    for m in (1, 1.2, 1.5, 2, 2.5, 3, 4, 5, 6, 8, 10):
        if m * e >= v:
            return m * e
    return 10 * e


def line_chart(path, title, xlabel, ylabel, series, boxes=(), xmax=None, ymax=None):
    """series: (name, xs, ys, colour, dashed). boxes: (x0, x1, y0, y1, label)."""
    xs_all = [x for s in series for x in s[1]] + [b[0] for b in boxes] + [b[1] for b in boxes]
    ys_all = [y for s in series for y in s[2] if y is not None] + [b[2] for b in boxes] + [b[3] for b in boxes]
    x0 = 0.0
    x1 = xmax if xmax is not None else _nice_max(max(xs_all or [1]))
    y0 = 0.0
    y1 = ymax if ymax is not None else _nice_max(max(ys_all or [1]) * 1.05)
    pw, ph = W - ML - MR, H - MT - MB

    def sx(x):
        return ML + (x - x0) / (x1 - x0) * pw

    def sy(y):
        return MT + ph - (y - y0) / (y1 - y0) * ph

    out = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" font-family="sans-serif" font-size="12">',
           f'<rect width="{W}" height="{H}" fill="#fff"/>',
           f'<text x="{ML}" y="22" font-size="15" font-weight="bold">{html.escape(title)}</text>']
    for i in range(6):
        yv = y0 + (y1 - y0) * i / 5
        y = sy(yv)
        out.append(f'<line x1="{ML}" x2="{ML + pw}" y1="{y:.1f}" y2="{y:.1f}" stroke="#e5e5e5"/>')
        out.append(f'<text x="{ML - 6}" y="{y + 4:.1f}" text-anchor="end">{yv:g}</text>')
    for i in range(6):
        xv = x0 + (x1 - x0) * i / 5
        x = sx(xv)
        out.append(f'<line x1="{x:.1f}" x2="{x:.1f}" y1="{MT}" y2="{MT + ph}" stroke="#f0f0f0"/>')
        out.append(f'<text x="{x:.1f}" y="{MT + ph + 16}" text-anchor="middle">{xv:g}</text>')
    out.append(f'<rect x="{ML}" y="{MT}" width="{pw}" height="{ph}" fill="none" stroke="#666"/>')
    out.append(f'<text x="{ML + pw / 2}" y="{H - 12}" text-anchor="middle">{html.escape(xlabel)}</text>')
    out.append(f'<text transform="translate(16 {MT + ph / 2}) rotate(-90)" text-anchor="middle">{html.escape(ylabel)}</text>')
    for (bx0, bx1, by0, by1, label) in boxes:
        xa, xb = sx(max(bx0, x0)), sx(min(bx1, x1))
        ya, yb = sy(min(by1, y1)), sy(max(by0, y0))
        out.append(f'<rect x="{xa:.1f}" y="{ya:.1f}" width="{max(xb - xa, 3):.1f}" height="{max(yb - ya, 2):.1f}" '
                   f'fill="#f4a261" fill-opacity="0.35" stroke="#e76f51"><title>{html.escape(label)}</title></rect>')
    for (name, xs, ys, colour, dashed) in series:
        pts = [(sx(x), sy(y)) for x, y in zip(xs, ys) if y is not None]
        if len(pts) > 1:
            d = " ".join(f"{x:.1f},{y:.1f}" for x, y in pts)
            dash = ' stroke-dasharray="6 4"' if dashed else ""
            out.append(f'<polyline points="{d}" fill="none" stroke="{colour}" stroke-width="2"{dash}/>')
        for x, y in pts:
            out.append(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="2.5" fill="{colour}"/>')
    ly = MT + 10
    for (name, _, _, colour, dashed) in series:
        dash = ' stroke-dasharray="6 4"' if dashed else ""
        out.append(f'<line x1="{ML + pw + 14}" x2="{ML + pw + 38}" y1="{ly}" y2="{ly}" stroke="{colour}" stroke-width="2"{dash}/>')
        out.append(f'<text x="{ML + pw + 44}" y="{ly + 4}">{html.escape(name)}</text>')
        ly += 18
    if boxes:
        out.append(f'<rect x="{ML + pw + 14}" y="{ly}" width="24" height="10" fill="#f4a261" fill-opacity="0.35" stroke="#e76f51"/>')
        out.append(f'<text x="{ML + pw + 44}" y="{ly + 9}">target band</text>')
    out.append("</svg>")
    with open(path, "w") as f:
        f.write("\n".join(out))


def bar_chart(path, title, rows, xlabel):
    """rows: (label, value) sorted by the caller. Horizontal bars, value on a 0..max scale."""
    bh = 18
    height = MT + 20 + bh * len(rows) + 40
    vmax = _nice_max(max([abs(v) for _, v in rows] + [1e-9]))
    left = 220
    pw = W - left - 40
    out = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{height}" font-family="sans-serif" font-size="12">',
           f'<rect width="{W}" height="{height}" fill="#fff"/>',
           f'<text x="10" y="22" font-size="15" font-weight="bold">{html.escape(title)}</text>']
    for i, (label, v) in enumerate(rows):
        y = MT + 10 + i * bh
        w = abs(v) / vmax * pw
        out.append(f'<text x="{left - 8}" y="{y + 13}" text-anchor="end">{html.escape(label)}</text>')
        out.append(f'<rect x="{left}" y="{y + 2}" width="{w:.1f}" height="{bh - 6}" fill="{"#2a9d8f" if v >= 0 else "#e76f51"}"/>')
        out.append(f'<text x="{left + w + 4:.1f}" y="{y + 13}">{v:.2f}</text>')
    out.append(f'<text x="{left + pw / 2}" y="{height - 12}" text-anchor="middle">{html.escape(xlabel)}</text>')
    out.append("</svg>")
    with open(path, "w") as f:
        f.write("\n".join(out))
