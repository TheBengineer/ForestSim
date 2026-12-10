#!/usr/bin/env python3
"""Build the ForestSim knowledge base index.

Stages (run all with no argument):
  scripted  write notes for CSV data files and for catalogue-only PDFs (docs/kb/sources/*.md)
  index     read every note's frontmatter and write docs/kb/INDEX.md and docs/kb/index.json

Reader-written notes are never overwritten by the scripted stage.
Run after tools/kb/make_manifest.py. Search with tools/kb/search.py.
"""
import csv, json, pathlib, re, sys
from collections import defaultdict

ROOT = pathlib.Path(__file__).resolve().parents[2]
KB = ROOT / 'docs' / 'kb'
SRC = KB / 'sources'
MANIFEST = KB / 'manifest.json'

FM_RE = re.compile(r'^---\n(.*?)\n---\n', re.S)


def parse_fm(text):
    m = FM_RE.match(text)
    if not m:
        return {}, text
    fm = {}
    for line in m.group(1).splitlines():
        if ':' not in line:
            continue
        k, v = line.split(':', 1)
        v = v.strip()
        if v.startswith('[') and v.endswith(']'):
            v = [x.strip().strip('"\'') for x in v[1:-1].split(',') if x.strip()]
        fm[k.strip()] = v
    return fm, text[m.end():]


def scripted_csv_note(entry):
    p = pathlib.Path(entry['path'])
    with p.open(newline='', encoding='utf-8', errors='replace') as f:
        r = csv.reader(f)
        header = next(r, [])
        n = sum(1 for _ in r)
    rel = p
    try:
        rel = p.relative_to(ROOT)
    except ValueError:
        pass
    desc = ''
    vd = p.parent / '_variable_descriptions.csv'
    if vd.exists() and p.parent.name == 'Data':
        with vd.open(encoding='utf-8-sig', errors='replace') as f:
            names = {row.get('Variable'): row.get('Description', '') for row in csv.DictReader(f)}
        desc = '; '.join(f"{c}: {names[c][:90]}" for c in header if names.get(c))[:900]
    title = p.stem.replace('_', ' ')
    fm = {
        'title': f'{title} (data file)', 'slug': entry['slug'], 'source_path': str(p), 'group': entry['group'],
        'kind': 'dataset', 'status': 'catalogued', 'tags': ['data', entry['group']],
        'data_refs': [], 'summary': f'{n} rows, {len(header)} columns: {", ".join(header[:10])}'[:200],
    }
    body = [
        f"# {title}",
        "## What it is",
        f"Data file `{rel}` with {n} data rows and {len(header)} columns.",
        "## Key facts",
        f"- Columns: {', '.join(header)}",
    ]
    if desc:
        body.append(f"- Column descriptions (from `_variable_descriptions.csv`): {desc}")
    body += ["## Use in this project", "Raw inventory or metadata. Not summarised beyond its header; open the file for values.",
             "## Caveats", "Generated from the header and row count only. Values were not checked by this note."]
    return fm, '\n'.join(body) + '\n'


def catalog_pdf_note(entry):
    p = pathlib.Path(entry['path'])
    name = p.stem.replace('_', ' ')
    rel = p
    try:
        rel = p.relative_to(ROOT)
    except ValueError:
        pass
    fm = {
        'title': name, 'slug': entry['slug'], 'source_path': str(p), 'group': entry['group'],
        'kind': 'catalog', 'status': 'catalogued', 'tags': ['catalog', 'supplement', entry['group']],
        'data_refs': [], 'summary': f'Supplement listed by file name only: {name}.',
    }
    body = (f"# {name}\n## What it is\nSupplement file `{rel}`. Listed from its file name only; the content was not read.\n"
            "## Key facts\n- Not read. Open the PDF for its contents.\n"
            "## Use in this project\nUse when a question needs the study plan, map or method behind a Bartlett or Kane data file.\n"
            "## Caveats\nNo values were extracted or verified from this file.\n")
    return fm, body


def fm_to_text(fm, body):
    lines = ['---']
    for k in ['title', 'slug', 'source_path', 'group', 'kind', 'status', 'tags', 'data_refs', 'summary']:
        v = fm.get(k, '')
        if isinstance(v, list):
            v = '[' + ', '.join(v) + ']'
        lines.append(f"{k}: {v}")
    lines.append('---')
    return '\n'.join(lines) + '\n' + body


def stage_scripted():
    entries = json.loads(MANIFEST.read_text())
    made = skipped = 0
    for e in entries:
        if e['method'] == 'script' and e['kind'] == 'csv':
            fm, body = scripted_csv_note(e)
        elif e['method'] == 'catalog':
            fm, body = catalog_pdf_note(e)
        else:
            continue
        out = SRC / f"{e['slug']}.md"
        if out.exists():
            fm_old, _ = parse_fm(out.read_text())
            if fm_old.get('status') not in (None, 'catalogued'):
                skipped += 1  # a reader-written note; keep it
                continue
        out.write_text(fm_to_text(fm, body))
        made += 1
    print(f'scripted notes written {made}, kept {skipped}')


def stage_index():
    notes = []
    for md in sorted(SRC.glob('*.md')):
        fm, body = parse_fm(md.read_text())
        if not fm:
            continue
        fm['_file'] = md.name
        fm['_text'] = body
        notes.append(fm)
    # data registry: hard data sets referenced by ids
    data_sets = [
        {'id': 'stand-observations', 'path': 'docs/research/stand-observations.csv',
         'what': 'Measured and modelled stand observations (basal area, trees per acre, age) with source and status'},
        {'id': 'bartlett-compartment-stand-metrics', 'path': 'docs/research/bartlett-compartment-stand-metrics.csv',
         'what': 'Bartlett: basal area and trees per acre by compartment and survey year, 1931-2017 (derived from RDS-2017-0036)'},
        {'id': 'kane-plot-metrics-derived', 'path': 'docs/research/sources/kane_plot_metrics_derived.csv',
         'what': 'Kane: basal area and trees per acre by plot and year (derived; assumes 0.6 ac measured per plot)'},
        {'id': 'extracted-records', 'path': 'docs/kb/data/extracted-records.csv',
         'what': '337 records extracted from ten readable PDFs in the dump, with verifier verdicts'},
        {'id': 'published-stand-data', 'path': 'docs/research/published-stand-data.csv',
         'what': 'Published values: NE-578 model basal area, FIA class medians, NRS-132 QMD by age'},
        {'id': 'registry', 'path': 'tools/tuning/registry.csv', 'what': 'Simulator parameters with their sources'},
    ]
    # observation rows for the index: count and the verified set
    obs_rows = list(csv.DictReader(open(ROOT / 'docs/research/stand-observations.csv', encoding='utf-8')))
    status_counts = defaultdict(int)
    for r in obs_rows:
        status_counts[r.get('status', '') or 'blank'] += 1
    status_text = ', '.join(f'{k} {v}' for k, v in sorted(status_counts.items()))

    tag_map = defaultdict(list)
    for n in notes:
        for t in n.get('tags', []) or []:
            tag_map[t].append(n)

    # JSON index for search
    index = {
        'built': 'generated by tools/kb/build_kb.py',
        'data_sets': data_sets,
        'notes': [
            {'slug': n.get('slug', ''), 'title': n.get('title', ''), 'kind': n.get('kind', ''),
             'status': n.get('status', ''), 'group': n.get('group', ''), 'tags': n.get('tags', []),
             'data_refs': n.get('data_refs', []), 'summary': n.get('summary', ''),
             'source_path': n.get('source_path', ''), 'file': f"sources/{n['_file']}",
             'text': re.sub(r'\s+', ' ', n['_text'])[:6000]}
            for n in notes
        ],
    }
    (KB / 'index.json').write_text(json.dumps(index, indent=1))

    lines = ['# ForestSim knowledge base: index', '',
             'Start with [README](README.md). This page lists every data set and every source note.',
             '', f'Notes: {len(notes)}. Observation rows: {len(obs_rows)} ({status_text}).', '',
             '## Hard data', '', '| id | file | what it holds |', '|---|---|---|']
    for d in data_sets:
        lines.append(f"| `{d['id']}` | [{d['path']}](../../{d['path']}) | {d['what']} |")
    lines += ['', '## Sources by group', '']
    groups = defaultdict(list)
    for n in notes:
        groups[n.get('group', '')].append(n)
    for g in sorted(groups):
        lines += [f'### {g}', '', '| source | status | summary |', '|---|---|---|']
        for n in sorted(groups[g], key=lambda x: x.get('title', '')):
            lines.append(f"| [{n.get('title','')}](sources/{n['_file']}) | {n.get('status','')} | {n.get('summary','')} |")
        lines.append('')
    lines += ['## Tags (used by two or more notes; search with --tag for the rest)', '']
    for t in sorted(t for t in tag_map if len(tag_map[t]) >= 2):
        links = ', '.join(f"[{n.get('slug')}](sources/{n['_file']})" for n in tag_map[t])
        lines.append(f"- **{t}** ({len(tag_map[t])}): {links}")
    (KB / 'INDEX.md').write_text('\n'.join(lines) + '\n')
    print(f'index: {len(notes)} notes, {len(data_sets)} data sets, {len(tag_map)} tags')


if __name__ == '__main__':
    stages = sys.argv[1:] or ['scripted', 'index']
    if 'scripted' in stages:
        stage_scripted()
    if 'index' in stages:
        stage_index()
