---
title: KaneEF S76 Species Code Key
slug: docs-research-sources-rds-2016-0002-supplements-kaneef-s76-species-code-key-pdf
source_path: /home/ben/projects/ForestSim/docs/research/sources/RDS-2016-0002/Supplements/KaneEF_S76_Species_Code_Key.pdf
group: dump-supplement
kind: code-key
status: read
tags: [species-codes, fia, kane-experimental-forest, supplement, lookup, tree-species]
data_refs: [docs/kb/data/kane-species-codes.csv]
summary: One-page key mapping 19 numeric FIA SPP codes to common and ITIS Latin names for the Kane S76 block diameter and additional-info files.
---
# KaneEF S76 Species Code Key
## What it is
One-page PDF key titled "Kane Experimental Forest S76 (Thinning Study) - Key to FIA Tree Species Codes". It lists each FIA numeric code with a common name and an ITIS Latin species name. It names the Block 1, 2 and 3 Diameter_Data and Additional_Info files as the files that use these codes.

## Key facts
- 19 codes in total, all read from the PDF and checked against the source text: 315, 316, 318, 353, 355, 370, 371, 372, 391, 531, 541, 621, 651, 701, 95, 761, 762, 261, 999.
- Maple, red (316) and sugar (318) are present, along with striped maple (315), and the key covers both birches (370 genus-level, 371 yellow, 372 black/sweet).
- 999 is "UNKNOWN HARDWOOD" and has no Latin name.
- Extracted as records in `docs/kb/data/kane-species-codes.csv` (header `code,species`).
- Every code in the key appears at least once in the SPP column of the Block 1, 2 and 3 Diameter_Data files. Code counts were tallied for this note; the diameter files contain no SPP codes outside the key.

## Use in this project
Decode the numeric SPP column in the KaneEF_S76 Block diameter files before any species-level summary. Join on `code` against `docs/kb/data/kane-species-codes.csv`.

## Caveats
- Codes 95 and 261 are written without leading zeros, exactly as the key prints them. Any join should compare as text or as integers, not as zero-padded strings.
- "BEECH, BLUE" (391) maps to *Carpinus caroliniana* (blue beech, also called musclewood or hornbeam). It is not a true beech. The Latin name is kept as printed.
- "SERVICEBERRY" (355) and "BIRCH SPP" (370) are genus-level codes, so they cannot be treated as one species.
- The key gives no authority for the code system or a version date. It also does not say whether codes were assigned at the time of the 1972 to 2012 measurements.

## Related
- `docs/kb/data/kane-species-codes.csv`: the code map extracted from this key.
- `docs/research/sources/RDS-2016-0002/Data/KaneEF_S76_Block1_Diameter_Data.csv` and its Block 2 and Block 3 counterparts: the files whose SPP column uses these codes.
- `docs-research-sources-rds-2016-0002-data-kaneef-s76-block1-diameter-data-csv.md`: KB note for the Block 1 diameter file.
- Other KaneEF S76 supplement notes in `docs/kb/sources/` (study plans, decision memos, density equations, maps).
