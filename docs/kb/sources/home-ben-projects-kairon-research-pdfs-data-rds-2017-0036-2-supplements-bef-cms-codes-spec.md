---
title: BEF CMS Codes SpeciesList
slug: home-ben-projects-kairon-research-pdfs-data-rds-2017-0036-2-supplements-bef-cms-codes-spec
source_path: /home/ben/projects/Kairon/research/PDFs/data/RDS-2017-0036-2/Supplements/BEF_CMS_Codes_SpeciesList.pdf
group: dump-supplement
kind: reference-table (species code crosswalk)
status: read
tags: [bartlett, species-codes, fia, spcd, compartment-study, nomenclature, supplement, dump-supplement]
data_refs: []
summary: Two-page Bartlett Experimental Forest species code crosswalk (current FIA SPCD, legacy codes, common and Latin names). No stand metrics.
---
# BEF CMS Codes SpeciesList

## What it is
Two-page Bartlett Experimental Forest (BEF) "Species Naming Conventions" sheet for the Compartment Study (CMS). Page 1 gives column definitions and the FIA sources. Page 2 is a table mapping each species to its numeric FIA SPCD (column `Spp`), legacy codes (`Spp_Old`, `Spp_Old_Synonyms`), common name, and Latin genus and species. Per the sheet, all historical codes were retroactively converted to SPCD.

## Key facts
- Definitions (p. 1): `Spp` is the convention adopted in the 2015-16 inventory, borrowed from FIA Database Guide Appendix F, with the FIA Field Guide (Northeast) for gaps.
- `Spp_Old` is usually the first letter of each word in the common name, with exceptions such as AT = apple tree (p. 1).
- p. 2 table, rows with SPCD: 97 RS red spruce (Picea rubens); 261 EH eastern hemlock (Tsuga canadensis); 318 SM sugar maple (Acer saccharum); 319 MM mountain maple (Acer spicatum); 371 YB yellow birch (Betula alleghaniensis); 543 BA black ash (Fraxinus nigra); 746 TA quaking aspen (Populus tremuloides); 743 LA bigtooth aspen (Populus grandidentata).
- Catch-all rows: 370 "birch spp.", 356 "serviceberry spp.", 998 "unlisted species", 999 "unknown species" (UNK).
- Source citations (p. 1): USDA Forest Service 2005 (FIA National Core Field Guide Vol. 1, Northeast Edition, v3, 166 p.) and USDA Forest Service 2015 (FIA Database Description and User Guide for Phase 2, 758 p.).

## Use in this project
Use this sheet to resolve a legacy BEF species code (for example "SM", "TA", "YB") to an SPCD before joining compartment tree records to FIA-keyed species tables such as `docs/research/fia-species-dbh-northeast.csv`. It contains no basal area, trees per acre, stand age, treatment, plot, or equation values, so it does not feed `bartlett-compartment-stand-metrics.csv`, `stand-observations.csv`, or the Kane plot metrics.

## Caveats
- Legacy codes collide. `SM` is sugar maple (318) in `Spp_Old` but also a synonym for striped maple (315). `MM` is mountain maple (319) but also a synonym for striped maple (315). `BA` is black ash (543) but also a synonym for bigtooth aspen (743). Always map by numeric SPCD, not by letter code.
- Some rows have no SPCD (`n/a`) or no legacy code (yew, 232, has `yew` only), so they cannot be resolved from the legacy code.
- Formatting in the source is not standardized. Yew is `Canadensis` with a capital C, and speckled alder is `Incana ssp. rugosa` with a capital I. Treat these as typos of the Latin names, not as separate taxa.
- The sheet does not state which inventory year's Spp codes apply to pre-2015 data. The retroactive conversion is asserted, not documented.

## Related
- `docs/research/fia-species-dbh-northeast.csv` (FIA species and DBH reference, joins on SPCD)
- `docs/research/bartlett-compartment-stand-metrics.csv` (compartment metrics; no species field)
- `docs/research/stand-observations.csv` (literature stand observations; no SPCD field)
- Sibling supplements under `Kairon/research/PDFs/data/RDS-2017-0036-2/Supplements/` (graphics, CMS methodology)
