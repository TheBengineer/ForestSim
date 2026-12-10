#!/usr/bin/env python3
"""Build docs/kb/manifest.json: every source file the knowledge base covers.

Each entry says how its note is made: 'agent' (a reader writes a summary from the file),
'script' (a deterministic note from headers and row counts), or 'catalog' (listed only).
"""
import json, pathlib, re

ROOT = pathlib.Path(__file__).resolve().parents[2]
DUMP = pathlib.Path('/home/ben/projects/Kairon/research/PDFs')
OUT = ROOT / 'docs' / 'kb' / 'manifest.json'

def slug(path_rel):
    s = re.sub(r'[^A-Za-z0-9]+', '-', path_rel).strip('-').lower()
    return s[:90]

entries = []
def add(path, group, method, title_hint=''):
    p = pathlib.Path(path)
    rel = str(p.relative_to(ROOT)) if str(p).startswith(str(ROOT)) else str(p)
    entries.append({
        'slug': slug(rel), 'path': str(p), 'group': group, 'method': method,
        'kind': p.suffix.lower().lstrip('.'), 'title_hint': title_hint,
    })

# A. Dump PDFs (read in full)
for f in sorted(DUMP.glob('*.pdf')):
    add(f, 'dump-pdf', 'agent')
# A2. Dump CSV data (script notes)
for f in sorted((DUMP / 'data').glob('*.csv')):
    add(f, 'dump-data', 'script')
bart = DUMP / 'data' / 'RDS-2017-0036-2' / 'Data'
for f in sorted(bart.glob('*.csv')):
    add(f, 'dump-data', 'script')
# A3. Bartlett and Kane supplements (catalogued, first page read by agent)
for f in sorted((DUMP / 'data' / 'RDS-2017-0036-2' / 'Supplements').glob('*.pdf')):
    add(f, 'dump-supplement', 'catalog')
kane_suppl = ROOT / 'docs' / 'research' / 'sources' / 'RDS-2016-0002' / 'Supplements'
for f in sorted(kane_suppl.glob('*.pdf')):
    add(f, 'dump-supplement', 'catalog')
for f in sorted((ROOT / 'docs' / 'research' / 'sources' / 'RDS-2016-0002' / 'Data').glob('*.csv')):
    add(f, 'dump-data', 'script')

# B. docs/research
for f in sorted((ROOT / 'docs' / 'research').glob('*')):
    if f.is_dir() or f.suffix.lower() not in ('.md', '.csv'):
        continue
    add(f, 'research-md' if f.suffix == '.md' else 'research-csv',
        'agent' if f.suffix == '.md' else 'script')

# C. plans, notes, scenes
for sub in ('docs/notes', 'docs/plans', 'docs/scenes'):
    for f in sorted((ROOT / sub).glob('*')):
        if f.is_dir():
            continue
        if f.suffix.lower() in ('.md', '.txt'):
            add(f, sub.split('/')[1], 'agent')
        elif f.suffix.lower() == '.csv':
            add(f, sub.split('/')[1], 'script')

# D. tools/tuning top-level design docs and registry
for f in sorted((ROOT / 'tools' / 'tuning').glob('*')):
    if f.is_dir():
        continue
    if f.suffix.lower() in ('.md', '.txt'):
        add(f, 'tuning-doc', 'agent')
    elif f.name in ('registry.csv',):
        add(f, 'tuning-data', 'script')

# E. stand plots tool
for f in sorted((ROOT / 'tools' / 'stand_plots').glob('*.md')):
    add(f, 'tools', 'agent')

# F. literature search results (verified in the journal; written up by the builder)
entries.append({'slug': 'literature-search-2026-12', 'path': 'workflow journals (wf_14808344-3c7, wf_19da292e-1b3)',
                'group': 'literature-search', 'method': 'builder', 'kind': 'workflow', 'title_hint': 'Literature and web search records, Dec 2026'})

OUT.parent.mkdir(parents=True, exist_ok=True)
OUT.write_text(json.dumps(entries, indent=1))
from collections import Counter
print(len(entries), 'entries', dict(Counter(e['method'] for e in entries)))
print(dict(Counter(e['group'] for e in entries)))
