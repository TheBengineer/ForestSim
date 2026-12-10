---
title: Drainage tolerance by species (draft)
slug: tools-tuning-drainage-draft-md
source_path: /home/ben/projects/ForestSim/tools/tuning/DRAINAGE_DRAFT.md
group: tuning-doc
kind: notes
status: partially-read
tags: [drainage, soil-moisture, silvics, eastern-white-pine, sugar-maple, northern-red-oak, black-oak, eastern-hemlock]
data_refs: []
summary: Draft table of soil drainage preferences for five Northeast species, built from Silvics search snippets; qualitative only, with no numeric multipliers.
---

# Drainage tolerance by species (draft)

## What it is

A short working draft (about 17 lines) in the tuning folder that tabulates soil drainage preferences for five tree species: eastern white pine, sugar maple, northern red oak, black oak, and eastern hemlock. Its text is paraphrased from search snippets of Burns and Honkala (1990), *Silvics of North America*, Agriculture Handbook 654, not from the full chapters. The document is explicitly marked "draft," and every row asks for a full chapter read and a page number before use. It also lists open items: birch, beech, red maple, ash, and aspen are not yet searched, and the multiplier values are not in any source found so far.

## Key facts

- Source cited: Burns and Honkala (1990), Silvics of North America, Agriculture Handbook 654 (header, line 3). No page or table numbers are given for any row.
- Eastern white pine: best on well-drained sandy soils of low to medium site quality; tolerates impeded drainage only if there is no hardwood competition at establishment; competes best on dry, sandy sites (table, line 7).
- Sugar maple: sands to silt loams, best on well-drained loams, not on dry shallow soils; not in swamps, poorly drained flats are short-lived; not xeric (line 8). Attributed to Godman (1990) in the Source column.
- Northern red oak: clay, loam, sandy or gravelly soils; does not grow well on wet sites, per a New Hampshire extension deck that the draft calls secondary (line 9).
- Black oak: well-drained silty clay to loam, often dry sandy or heavy clay; can persist in standing water, per the same NH deck; most tolerant of dry, sandy, coarse soil (line 10).
- Eastern hemlock: moist to very moist with good drainage, upland sandy loams to silt loams; can be wet at times; sometimes on sandy soils (line 11).
- Five species rows total; five species still to search (birch, beech, red maple, ash, aspen) per the Open section (lines 14).
- Number of quantitative values in the document: zero. All entries are descriptive text.
- Proposed scale, not yet implemented: 0 = not tolerated, 1 = tolerated, 2 = optimal, to be applied to the descriptive text (line 15).
- Each species row carries a "Source to verify" URL to research.fs.usda.gov/silvics/<species>, marked "(not read)" or "(chapter text not read)" (lines 7 to 11).

## Use in this project

This draft is the planned basis for a drainage or soil-moisture response term in the simulator tuning registry, so it would answer how species tolerance to wet and dry sites should modify growth. It does not yet supply any usable parameter value; the registry would need the class scale and its ranges, which the draft says still need a literature basis.

## Caveats

- Status is draft. Claims come from search snippets, not the full Silvics chapters, and no page numbers were recorded.
- The Source column lists chapter URLs marked as not read, so those links are unverified.
- The New Hampshire extension deck used for red oak and black oak is cited only as "NH extension deck" with no title, date, or link, so it cannot be traced from this file.
- No numeric multipliers exist in any source found so far (line 16). Anything that looks like a number in a downstream registry must come from elsewhere and be documented separately.
- Descriptions are qualitative and sometimes conflict in tone (for example, white pine "tolerates impeded drainage" versus "best on well-drained" soils). The class scale has not been assigned.
- Species coverage is incomplete: five of ten candidate species are present.
- Nothing in this file was checked against the stand observation data in docs/research, so no hard-data ids are linked (data_refs is empty).

## Related

No related notes are linked, because no other source note slugs were confirmed for this file.
