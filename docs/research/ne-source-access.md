# Source access: which routes work for which hosts

Purpose: so the next session does not retry routes that already failed. Tested in this session.

## Automated fetch (web-fetch agent, WebFetch)

- **Fail with HTTP 403:** ngmdb.usgs.gov Geolex unit pages (Cheshire, Monkton, Portland, New Hampshire); pubs.usgs.gov report PDFs (of/1996/0032, imap/2552); mrdata.usgs.gov (sgmc-unit and fips-unit pages); dec.vermont.gov (Goldberg 1994 open-file report, Fowler 1950 bulletin); maine.gov geologic history page (first attempt).
- **Fail with size cap (10 MB):** anrweb.vt.gov Brace 1953 and Dennis 1964 bulletins.
- **Fail with HTTP 404:** en.wikipedia.org Vermont marble and Danby Formation.
- **Work:** en.wikipedia.org Monkton Quartzite (page text); pubs.usgs.gov SIM 3184 landing page and map sheet (via curl, not the fetch agent).

## Chrome (claude-in-chrome, user's Chrome session)

- **Work:** Geolex Monkton, Cheshire, Portland and New Hampshire pages; mrdata.usgs.gov Monkton unit page, Chittenden county list and Rutland county list (truncated before Danby and Clarendon Springs); maine.gov geologic history page; soilseries.sc.egov.usda.gov series pages (Benson, Stockbridge, Nellis, Shelburne, Hannawa); Google search results for site-restricted queries.
- **Do not work:** soilseries osdquery.asp (404); soilseries osdquery.aspx filters by state and taxonomy only, not by bedrock or parent rock.
- **Not tried yet:** NRCS Web Soil Survey map (interactive); Vermont Geological Survey current bedrock map pages.

## Curl (shell)

- **Works:** pubs.usgs.gov/publication/sim3184 landing page; pubs.usgs.gov/sim/3184/pdf/SIM3184_3_front_print.pdf (3.5 MB); SIM3184_1.pdf (58 MB, not downloaded; needs approval).

## Local files

- `/home/ben/Documents/gtr_nrs132.pdf`: USDA gtr_nrs132 (52 pages). Read with the Read tool, pages parameter, max 20 pages per call. Pages 1–9 read (printed 1–5).
- `/home/ben/Documents/BedMapNorth.pdf` and `/home/ben/Documents/NS Vermont12x8.pdf`: see [ne-map-reading-procedure.md](ne-map-reading-procedure.md).

## Notes

- The Chrome tab id is session-specific and not recorded here.
- Snippets from WebSearch are not sources in their own right; each claim in the notes is marked by the route that produced it.
