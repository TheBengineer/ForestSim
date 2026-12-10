---
title: BEF CMS Methodology Compartment Acreage and Treatment List
slug: home-ben-projects-kairon-research-pdfs-data-rds-2017-0036-2-supplements-bef-cms-methodolog-compartmentacreage
source_path: /home/ben/projects/Kairon/research/PDFs/data/RDS-2017-0036-2/Supplements/BEF_CMS_Methodology_CompartmentAcreage_TreatmentList.pdf
group: dump-supplement
kind: table
status: read
tags: [bef, compartment, acreage, treatment-history, cut-history, bartlett, supplement, silviculture]
data_refs: [bartlett-compartment-stand-metrics]
summary: 7-page table of gross acres, treatment category (checkmarks), 2nd-growth status and cut-history notes for BEF compartments 1-48 and E1-E10.
---
# BEF CMS Methodology Compartment Acreage and Treatment List

## What it is
A 7-page PDF table ("BEF gross compartment acreage and treatment table") from the RDS-2017-0036-2 supplements. One row per compartment: gross acres, checkmarks for treatment category (uneven-aged: single-tree, groups; even-aged: shelterwood, clearcut, patch, D-limit, thin; unmanaged: reserve, uncommitted), 2nd-growth status, treatment-history notes, supporting literature and additional questions. Full row data is in `docs/kb/data/bartlett-compartment-treatments.csv` (58 rows, one per compartment).

## Key facts
- Rows: compartments 1-48 (original footprint) and E1-E10 (expansion), 58 in total.
- Gross acres: 1-48 sum to 2576 ac and E1-E10 sum to 909 ac. Both match the PDF's own totals in the "Acreage Notes" box.
- Acreage is NOT split by treatment. Each compartment has checkmarks only, so a compartment with two marks (for example 22, 35, 36, 37, 46) has no acreage split between them.
- Treatment counts (compartments with a mark): single-tree 9; groups 4; shelterwood 7; clearcut 6; patch 5; D-limit 1; thin 1; reserve 6; uncommitted 25.
- Compartments with explicit cut years in the notes include 5 and 6 (1937-41, 1951, 1960-61, 1992-94), 2/13/14 (1963-64, early 1990s), 7/8 (2005-07 white pine shelterwood), 15 (1954, 2006-07), 23/27 (1951-52, 1986-88, 2010-14), 31 (1953-2000 groups), 36/37/43/46 (1998-2000 cuts), 42 (1952, 1976, 1992, 2017-19 planned), 44/45 (1956-2017 patch series), and E2 and E8 (1970s Perkey clearcuts).
- 2nd growth: yes for most 1-48 compartments; "no" for the STS/group-selection and old-growth compartments (e.g. 5, 6, 21, 22, 23, 26-48). E-compartments are mostly "no", "?", or "partly yes".
- Several rows are marked "planned" (4, 5, 6, 12, 18, 42, 44, 45, E2), so the plan year is not a completed cut.

## Use in this project
- Joins to `docs/research/bartlett-compartment-stand-metrics.csv` on compartment ID. All 58 IDs in this table are present in the Bartlett inventory (1-48 and E1-E10). The inventory also has a compartment "0" (2 rows, 2001 and 2003) that is not in the table. The E IDs are text labels, not numbers, so join on strings.
- Bartlett inventory years run roughly 1931/1932 to 2016/2017 for compartments 1-48 (6-11 remeasurements each). E1-E10 each have a single 2017 row, so they cannot be used to see pre- or post-treatment change.
- Use the checkmark category and the cut years to tag which Bartlett plots are reserve, group, shelterwood, or uncommitted before comparing stand metrics across treatments.

## Caveats
- Acreage by treatment is not in the PDF. Only gross acres and category checkmarks are given. A split would need the GIS or compartment history file.
- Acreage check: the Acreage Notes say the expansion is "approximately 3200 acres" and the total is "approximately 5800 acres". The E1-E10 table rows sum to 909 ac. The table's total (1-48 plus E1-E10) is 3485 ac. The 3200 figure cannot be reconciled with this table.
- Cut years are free text in the notes and are not a structured field. Several are approximate ("1964?", "early 1990's", "mid-1960s", "19__?"). Those are recorded as written.
- Column positions were read from the rendered page images, not from a text layer, which lost some superscripts. The following cells were read by position and are flagged in the CSV `treatment_note`: 11, 12, 18, 20, 22 (Thin vs Reserve), 25, 35, 36, 44, 46, E7. Re-check them against the PDF before using the category in analysis.
- The table itself does not define "CTM", "Perkey", "STS", "NOGO" or "RBA". Only the STS (single-tree selection study) meaning is inferred from the notes.
- Compartment ID labels in this table use the BEF CMS numbering. The Kairon `BEF_Compartment_History.csv` file uses the same "new" compartment ID scheme. Confirm the Bartlett inventory uses this numbering before merging.

## Related
- `docs/kb/data/bartlett-compartment-treatments.csv` (this table as one row per compartment)
- `docs/research/bartlett-compartment-stand-metrics.csv` (Bartlett inventory by compartment and year)
- `home-ben-projects-kairon-research-pdfs-data-rds-2017-0036-2-data-bef-compartment-history-c` (BEF_Compartment_History.csv, catalogued)
- `home-ben-projects-kairon-research-pdfs-data-rds-2017-0036-2-supplements-bef-cms-methodolog` (the Monumentation supplement, a different PDF)
