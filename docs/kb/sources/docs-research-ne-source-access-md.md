---
title: Northeast source access routes log
slug: docs-research-ne-source-access-md
source_path: /home/ben/projects/ForestSim/docs/research/ne-source-access.md
group: research-md
kind: notes
status: read
tags: [source-access, geology, soils, usgs, nrcs, northeast, web-fetch, research-routes]
data_refs: []
summary: Log of which fetch routes (web-fetch agent, Chrome, curl, local files) worked or failed for Northeast geology and soil sources, so later sessions skip dead routes.
---

# Northeast source access routes log

## What it is

An internal working log, not a publication, kept in `docs/research/` to record which retrieval routes succeeded or failed for Northeast geology and soil sources during one session. It is organized by route: automated fetch (WebFetch agent), Chrome (the user's browser session), curl from the shell, and local files. It contains no stand or forest measurements. It exists so the next session does not retry routes that already failed.

## Key facts

- Automated fetch returned HTTP 403 for ngmdb.usgs.gov Geolex unit pages (Cheshire, Monkton, Portland, New Hampshire), pubs.usgs.gov report PDFs (of/1996/0032, imap/2552), mrdata.usgs.gov sgmc-unit and fips-unit pages, dec.vermont.gov (Goldberg 1994, Fowler 1950), and maine.gov geologic history page on the first attempt. (Section "Automated fetch")
- Automated fetch hit the 10 MB size cap on anrweb.vt.gov Brace 1953 and Dennis 1964 bulletins. (Section "Automated fetch")
- Automated fetch returned HTTP 404 for en.wikipedia.org Vermont marble and Danby Formation pages. (Section "Automated fetch")
- Automated fetch succeeded on en.wikipedia.org Monkton Quartzite (page text) and on the pubs.usgs.gov SIM 3184 landing page and map sheet when fetched with curl instead of the fetch agent. (Section "Automated fetch")
- Chrome worked for Geolex Monkton, Cheshire, Portland and New Hampshire pages. (Section "Chrome")
- Chrome worked for mrdata.usgs.gov Monkton unit page and the Chittenden and Rutland county lists; the Rutland list was truncated before Danby and Clarendon Springs. (Section "Chrome")
- Chrome worked for five USDA soil series pages: Benson, Stockbridge, Nellis, Shelburne, Hannawa (soilseries.sc.egov.usda.gov). (Section "Chrome")
- soilseries osdquery.asp returned 404; osdquery.aspx filters only by state and taxonomy, not by bedrock or parent rock. (Section "Chrome")
- curl retrieved SIM3184_3_front_print.pdf (3.5 MB). (Section "Curl")
- SIM3184_1.pdf is 58 MB, was not downloaded, and needs user approval. (Section "Curl")
- Local file gtr_nrs132.pdf is 52 pages (USDA GTR NRS-132). Pages 1 to 9 were read, which cover printed pages 1 to 5 (offset of 4 pages). (Section "Local files"; derived offset)
- Read tool limit for that PDF is 20 pages per call. (Section "Local files")
- Not yet tried: NRCS Web Soil Survey interactive map; Vermont Geological Survey current bedrock map pages. (Section "Chrome")

## Use in this project

Answers the process question "which retrieval route will work for this bedrock or soil source?" before any fetch is attempted. It does not supply parameter values, so it is not linked to a stand-data row.

## Caveats

- Not a data source. Nothing here is a measured or modeled value; no numbers in the Key facts are stand data.
- Status codes and size-cap failures are from a single session. Sites may have changed access rules since then.
- The Chrome tab id is session-specific and was not recorded.
- WebSearch snippets are not treated as sources. Claims in the parent notes are marked by the route that produced them.
- The offset of 4 pages between PDF page and printed page (pages 1 to 9 = printed 1 to 5) is derived from the note's own wording, not checked against the PDF.
- The gtr_nrs132 read is partial (pages 1 to 9 of 52). Anything from that PDF beyond those pages is not covered by this log. Related data: `docs/research/nrs132-appendix-tables.csv`, which this log does not verify.
- The source links a file named ne-map-reading-procedure.md; that note's slug was not confirmed, so it is not linked below.

## Related

- None confirmed. The source refers to `ne-map-reading-procedure.md` (map reading procedure for `BedMapNorth.pdf` and `NS Vermont12x8.pdf`) but that note's KB slug was not verified.
