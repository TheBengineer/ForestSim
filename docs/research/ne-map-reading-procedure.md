# Reading the Vermont bedrock sheets: procedure and findings

Purpose: so the map-reading work can be repeated without re-deriving it. Everything here was done in this session.

## Files

- **North sheet:** `/home/ben/Documents/BedMapNorth.pdf`. USGS SIM 3184, sheet 2 (north Vermont). One page, 5544 × 3888 pt (77 × 54 in). Has a text layer, but only map labels (for example `Ocbrp`, `Zpcg`, `Y3Amb`); the legend text is an image, so text extraction does not identify units.
- **Correlation sheet:** a copy of USGS `SIM3184_3_front_print.pdf` in the session scratchpad (downloaded from https://pubs.usgs.gov/sim/3184/pdf/SIM3184_3_front_print.pdf, 3.5 MB). Same page size. Holds the correlation chart, the stratigraphic columns and the bedrock map. The text layer is not useful here.
- **Poster:** `/home/ben/Documents/NS Vermont12x8.pdf`, a 250K poster. Raster only (Photoshop); no text layer. Not read: no OCR tool is installed (no tesseract, easyocr, pytesseract, PyMuPDF or pdfplumber).

## Rendering

- Whole page at 30 dpi (2310 × 1620 px) is readable as an overview. It shows the belts as NNE-trending strips.
- Crops at 100 dpi are readable for labels. Use `pdftoppm -r 100 -x X -y Y -W W -H H`. Full page at 100 dpi is 7700 × 5400 px, which exceeds PIL's default decompression limit; crop with pdftoppm rather than opening the whole image in PIL.
- Crop coordinates used (100 dpi, North sheet):
  - Central Green Mountain belts: x 2000, y 1000, 1400 × 1500. Labels visible (`€Zhn`, `€Zf`, `€Zu`, `€Zj`, `€Zs`, `Co`, `Owb`). Unit legend not on this crop.
  - Middle-west Vermont (Champlain, Taconic): x 1300, y 3300, 1100 × 1000. Shows `€du`, `€cc`, `€m` (orange strip top left), `€Zpu`, `€Zpv`, `€Zung`.
- Correlation chart (correlation sheet, 100 dpi):
  - Upper block (Devonian to Tertiary intrusives): x 150, y 200, 2000 × 1100.
  - Cambrian and Ordovician columns: x 150, y 1050, 1900 × 1250. The Vermont Valley sequence and Middlebury synclinorium column is the one with `€c`, `€du`, `€m`, `€w`, `€d`, `€sp`.

## Scale

- North sheet scale bar: SCALE 1:100 000, 10 km bar, 433 px at 100 dpi (about 43.3 px per km).
- Miles bar: 8 miles, same sheet.
- 800 ft (about 244 m) is about 10.6 px at 100 dpi.
- The sheet also carries a contour interval of 20 m.

## Units read from the correlation chart (names not printed next to symbols in the crops)

- Vermont Valley sequence and Middlebury synclinorium, bottom to top: `€c` (Cheshire, Lower Cambrian), `€du` (Dunham, Lower Cambrian), `€m` (Monkton, Middle Cambrian), `€w` (Winooski, Middle Cambrian), `€d` (Danby, Upper Cambrian), `€sp` (Upper Cambrian; name not confirmed from the chart), `€ti` and `€pt` (Lower Cambrian to basal); Ordovician above.
- The names come from the mrdata unit lists (see the marble-band note), not from the chart labels. The chart symbol to name mapping is an inference from column position and the mrdata lists.

## Findings from the map

- The Cambrian carbonate strips (`€m`, `€w`, `€d`) are narrow on the sheet. At 100 dpi the strips I checked were about 20–40 px wide, which is roughly 0.5–1 km. I did not measure any of them against the scale bar, and I did not identify the marble band itself on the sheet. The width measurement is still open.

## Still to do

- Measure the marble band on the sheet against the scale bar, using the Rutland-area crop.
- Map the `€sp` unit and check whether it is the marble-forming unit.
