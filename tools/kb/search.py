#!/usr/bin/env python3
"""Search the ForestSim knowledge base.

    python3 tools/kb/search.py "thinning basal area"          # ranked source notes
    python3 tools/kb/search.py "sawtimber" --data              # also search hard-data CSVs
    python3 tools/kb/search.py --tag sugar-maple               # notes with a tag
    python3 tools/kb/search.py --data-set bartlett-compartment-stand-metrics --head 5

Ranking: title and tags count most, then summary, then the note body.
Prints the note path (docs/kb/sources/...), its summary and a matching snippet.
"""
import argparse, csv, json, pathlib, re

ROOT = pathlib.Path(__file__).resolve().parents[2]
KB = ROOT / 'docs' / 'kb'


def load():
    return json.loads((KB / 'index.json').read_text())


def score(note, terms):
    s = 0
    title = note['title'].lower()
    tags = ' '.join(note.get('tags', [])).lower()
    summ = note.get('summary', '').lower()
    body = note.get('text', '').lower()
    for t in terms:
        if t in title:
            s += 5
        if t in tags:
            s += 4
        if t in summ:
            s += 3
        s += min(body.count(t), 5)
    return s


def snippet(text, terms, width=140):
    low = text.lower()
    for t in terms:
        i = low.find(t)
        if i >= 0:
            a = max(0, i - width // 2)
            return text[a:a + width].replace('\n', ' ')
    return ''


def search_notes(idx, query, tag=None):
    terms = [t for t in re.split(r'\s+', query.lower()) if t]
    hits = []
    for n in idx['notes']:
        if tag and tag not in n.get('tags', []):
            continue
        s = score(n, terms) if terms else 1
        if s > 0:
            hits.append((s, n))
    return sorted(hits, key=lambda x: -x[0])


def search_data(idx, query, head):
    terms = [t for t in re.split(r'\s+', query.lower()) if t]
    out = []
    for d in idx['data_sets']:
        p = ROOT / d['path']
        if not p.exists():
            continue
        with p.open(newline='', encoding='utf-8', errors='replace') as f:
            rows = csv.reader(f)
            header = next(rows, [])
            for i, row in enumerate(rows, 1):
                text = ' | '.join(row).lower()
                if all(t in text for t in terms):
                    out.append((d['id'], i, dict(zip(header, row))))
                    if len(out) >= head:
                        return out
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('query', nargs='?', default='')
    ap.add_argument('--tag')
    ap.add_argument('--data', action='store_true', help='also search the data CSVs')
    ap.add_argument('--data-set', help='print the first rows of one data set')
    ap.add_argument('--head', type=int, default=10)
    a = ap.parse_args()
    idx = load()
    if a.data_set:
        d = next((x for x in idx['data_sets'] if x['id'] == a.data_set), None)
        if not d:
            print('no data set', a.data_set)
            return
        with (ROOT / d['path']).open(newline='', encoding='utf-8', errors='replace') as f:
            for i, row in enumerate(csv.reader(f)):
                print(','.join(row))
                if i >= a.head:
                    break
        return
    if a.query or a.tag:
        for s, n in search_notes(idx, a.query, a.tag)[:a.head]:
            print(f"{s:3d}  {n['title']}  [{n['status']}]")
            print(f"     docs/kb/{n['file']}")
            print(f"     {n['summary']}")
            sn = snippet(n.get('text', ''), a.query.lower().split()) if a.query else ''
            if sn:
                print(f"     ...{sn}...")
            print()
    if a.data and a.query:
        print('--- data rows ---')
        for did, i, row in search_data(idx, a.query, a.head):
            print(f"[{did} row {i}] " + '; '.join(f'{k}={v}' for k, v in list(row.items())[:12]))


if __name__ == '__main__':
    main()
