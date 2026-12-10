---
title: Reading the Vermont bedrock sheets, procedure and findings
slug: docs-research-ne-map-reading-procedure-md
source_path: /home/ben/projects/ForestSim/docs/research/ne-map-reading-procedure.md
group: research-md
kind: notes
status: read
tags: [geology, vermont, map-reading, usgs-sim-3184, cambrian, scale, procedure]
data_refs: []
summary: Procedure and findings for reading USGS SIM 3184 Vermont bedrock sheets: rendering crops, the scale bar, inferred unit names, and open measurements.
---

# Reading the Vermont bedrock sheets, procedure and findings

## What it is

A working note written by the project author during a map-reading session. It is undated and has no formal citation. It records how the Vermont bedrock sheets were read so the work can be repeated: the source files, the pdftoppm crop coordinates, the scale bar, the unit names inferred from the correlation chart, and the open items. It covers the USGS SIM 3184 north sheet, its correlation sheet, and a raster poster that was not read.

## Key facts

- North sheet is one page, 5544 × 3888 pt (77 × 54 in). Source: Files section. (Page size in inches is derived: pt / 72.)
- North sheet has a text layer that holds only map labels, not the legend. Source: Files section.
- Correlation sheet is the USGS SIM3184_3_front_print.pdf, 3.5 MB, same page size as the north sheet. Source: Files section.
- Poster is 250K, raster only, with no text layer. It was not read because no OCR tool was installed. Source: Files section.
- Whole page at 30 dpi is 2310 × 1620 px. Source: Rendering section. (Pixel size is derived: inches × 30.)
- Full page at 100 dpi is 7700 × 5400 px, which exceeds PIL's default decompression limit. Source: Rendering section. (Derived: inches × 100.)
- Central Green Mountain crop at 100 dpi: x 2000, y 1000, 1400 × 1500 px. Source: Rendering section.
- Middle-west Vermont crop at 100 dpi: x 1300, y 3300, 1100 × 1000 px. Source: Rendering section.
- Correlation chart upper block at 100 dpi: x 150, y 200, 2000 × 1100 px. Source: Rendering section.
- Correlation chart Cambrian and Ordovician columns at 100 dpi: x 150, y 1050, 1900 × 1250 px. Source: Rendering section.
- North sheet scale: SCALE 1:100 000, with a 10 km bar that measures 433 px at 100 dpi. Source: Scale section.
- Scale in px per km is about 43.3. Source: Scale section. (Derived: 433 px / 10 km.)
- Miles bar is 8 miles on the same sheet. Source: Scale section.
- 800 ft (about 244 m) is about 10.6 px at 100 dpi. Source: Scale section. (Derived: 244 m at 43.3 px/km.)
- Contour interval printed on the sheet is 20 m. Source: Scale section.
- Cambrian carbonate strips (€m, €w, €d) measured about 20–40 px wide at 100 dpi, which the author converts to roughly 0.5–1 km. Source: Findings section. (Conversion is derived from the 43.3 px/km scale; the strips were not measured against the bar.)

## Use in this project

This note gives the rendering and scale parameters needed to read the Vermont bedrock geology, and it lists the Cambrian carbonate units that may be relevant to the marble-band question. It does not supply any stand, forest, or simulator data.

## Caveats

- The unit names (€c, €du, €m, €w, €d, €sp, €ti, €pt) are inferred from column position on the correlation chart and from the mrdata unit lists. They are not printed next to the symbols in the crops, so the mapping is unverified.
- €sp is not confirmed as a name, and the note does not say whether it is the marble-forming unit.
- Strip widths are estimates from pixel counts. They were not checked against the scale bar, and the marble band itself was not located on the sheet.
- The poster was not read, because no OCR tool was installed. Its contents are unknown.
- The source is a session note, not a published citation. Author and date are not recorded in the file.
- Source files live outside the repo (/home/ben/Documents/) and the correlation sheet is in the session scratchpad. Those paths may not persist.

## Related

No related notes were linked. The slugs of other notes in this knowledge base were not confirmed while writing this one.
