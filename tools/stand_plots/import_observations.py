#!/usr/bin/env python3
"""One-time import: builds docs/research/stand-observations.csv, the canonical stand data file.

After this runs, edit the CSV directly (or append rows) and do not re-run this script; it
would overwrite hand-added rows. See tools/stand_plots/README.md.

Sources imported here:
  - docs/research/published-stand-data.csv (NE-578 model BA, FIA class medians, NRS-132 QMD)
  - Keeton et al. 2011, Forest Science 57(6), Table 1 (transcribed from the PDF text layer, pp. 491-493)
  - Raymer et al. 2013, Ecosphere 4(5):63, Table 1 (undisturbed stand types only)
  - Spurr 1956 and Bartlett (NRS-132 p.8): values with no usable age, kept for reference
"""
import csv
import pathlib

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "docs" / "research" / "stand-observations.csv"
PUBLISHED = ROOT / "docs" / "research" / "published-stand-data.csv"

M2HA_TO_FT2AC = 4.35604
PER_HA_TO_PER_AC = 1 / 2.47105

COLUMNS = [
    "id", "source", "citation", "url", "region", "state", "forest_type", "land_use_history",
    "stand_age_yr", "age_min_yr", "age_max_yr", "age_kind", "data_kind",
    "ba_ft2_ac", "ba_min_dbh_in", "tpa", "tpa_min_dbh_in", "qmd_in", "status", "notes",
]

KEETON_URL = "https://www.uvm.edu/giee/pubpdfs/Keeton_2011_Forest_Science.pdf"
RAYMER_URL = "https://harvardforest1.fas.harvard.edu/publications/pdfs/Raymer_Ecosphere_2013.pdf"
KEETON_CITE = "Keeton, Whitman, McGee & Goodale 2011, Forest Science 57(6):489-505, Table 1"
RAYMER_CITE = "Raymer, Orwig & Finzi 2013, Ecosphere 4(5):63, Table 1"

# Keeton et al. 2011 Table 1 rows as printed: site, data set, state, ecoregion, age class,
# percent conifer, AGB Mg/ha, basal area m2/ha, stem density trees/ha (live trees > 5 cm dbh).
KEETON_ROWS = [
    ("Mountain Pond", "Whitman", "ME", "M212A", "Old-growth", 35.10, 467),
    ("Deadriver4", "Whitman", "ME", "M212A", "Mature", 51.70, 683),
    ("Deadriver5", "Whitman", "ME", "M212A", "Mature", 32.00, 600),
    ("Little Bigelow", "Whitman", "ME", "M212A", "Old-growth", 31.83, 600),
    ("Borestone Mtn. 1", "Whitman", "ME", "M212A", "Old-growth", 29.98, 517),
    ("Borestone Mtn. 2", "Whitman", "ME", "M212A", "Old-growth", 26.99, 417),
    ("Greatpond9", "Whitman", "ME", "M212A", "Mature", 29.74, 583),
    ("Kibby1244", "Whitman", "ME", "212B", "Mature", 24.86, 333),
    ("Kibby1508", "Whitman", "ME", "212B", "Mature", 26.42, 333),
    ("Merrill1", "Whitman", "ME", "M212A", "Mature", 15.77, 267),
    ("PiercePond1", "Whitman", "ME", "M212A", "Mature", 36.84, 717),
    ("Skinner153", "Whitman", "ME", "M212A", "Mature", 25.90, 550),
    ("Skinner267", "Whitman", "ME", "212A", "Mature", 26.17, 633),
    ("T11R15 WELS0", "Whitman", "ME", "M212A", "Mature", 44.85, 933),
    ("T11R15 WELS1", "Whitman", "ME", "M212A", "Old-growth", 37.65, 383),
    ("T11R15 WELS4", "Whitman", "ME", "M212A", "Old-growth", 37.70, 633),
    ("Yankeetuladi (1)", "Whitman", "ME", "M212A", "Old-growth", 32.33, 617),
    ("Yankeetuladi (2)", "Whitman", "ME", "M212A", "Old-growth", 22.34, 433),
    ("T28MD27", "Whitman", "ME", "M212A", "Mature", 15.57, 300),
    ("T29MD30", "Whitman", "ME", "M212A", "Mature", 33.26, 917),
    ("T2R4BKPWKR", "Whitman", "ME", "M212A", "Mature", 29.84, 500),
    ("T3R8 WELS", "Whitman", "ME", "212C", "Old-growth", 31.20, 617),
    ("Boody Brook", "Whitman", "ME", "212C", "Old-growth", 64.17, 733),
    ("Big Reed 1", "Whitman", "ME", "M212A", "Old-growth", 43.48, 583),
    ("Big Reed 2", "Whitman", "ME", "M212A", "Old-growth", 41.20, 667),
    ("Big Reed 3", "Whitman", "ME", "M212A", "Old-growth", 54.57, 717),
    ("Big Reed 4", "Whitman", "ME", "M212A", "Old-growth", 16.45, 367),
    ("Big Reed 5", "Whitman", "ME", "M212A", "Old-growth", 27.26, 533),
    ("Big Reed 6", "Whitman", "ME", "M212A", "Old-growth", 38.93, 383),
    ("T8R16 WELS9", "Whitman", "ME", "M212A", "Mature", 39.30, 583),
    ("T9R10 WELS13", "Whitman", "ME", "M212A", "Old-growth", 40.30, 633),
    ("T9R8 WELS10", "Whitman", "ME", "M212A", "Mature", 34.11, 700),
    ("T9R8 WELS14", "Whitman", "ME", "M212A", "Mature", 20.08, 400),
    ("WELD5", "Whitman", "ME", "M212A", "Mature", 22.90, 383),
    ("Mt. Chocorua", "Goodale", "NH", "M212D", "Mature", 23.48, 613),
    ("Cascade Brook", "Goodale", "NH", "M212D", "Mature", 29.77, 400),
    ("Mt. Tom", "Goodale", "NH", "M212D", "Mature", 21.20, 425),
    ("Lost Pond", "Goodale", "NH", "M212D", "Mature", 29.12, 613),
    ("Carter Dome Tr.", "Goodale", "NH", "M212D", "Mature", 35.07, 488),
    ("Mt. Paugus", "Goodale", "NH", "M212D", "Mature", 32.59, 875),
    ("Ampersand Mt.", "McGee", "NY", "M212D", "Old-growth", 39.55, 380),
    ("Gill Brook", "McGee", "NY", "M212D", "Old-growth", 31.20, 405),
    ("Whalestail Mt.", "McGee", "NY", "M212D", "Old-growth", 38.25, 345),
    ("Huntington 1", "McGee", "NY", "M212D", "Old-growth", 28.30, 405),
    ("Sucker Brook", "McGee", "NY", "M212D", "Old-growth", 31.90, 470),
    ("Mason Lake", "McGee", "NY", "M212D", "Old-growth", 36.70, 370),
    ("Moose Mountain", "McGee", "NY", "M212D", "Old-growth", 38.95, 405),
    ("Bigsby Pond", "McGee", "NY", "M212D", "Mature", 29.90, 500),
    ("Van Hoevenberg", "McGee", "NY", "M212D", "Mature", 24.55, 390),
    ("Hennessy Mt.", "McGee", "NY", "M212D", "Mature", 34.10, 650),
    ("Gooseberry Mt.", "McGee", "NY", "M212D", "Mature", 27.85, 490),
    ("Constable Inlet", "Keeton", "NY", "M212D", "Mature", 23.30, 714),
    ("Darby Brook", "Keeton", "NY", "M212D", "Mature", 22.60, 555),
    ("Pigeon Lake", "Keeton", "NY", "M212D", "Mature", 26.40, 1380),
    ("Witchopple 1", "Keeton", "NY", "M212D", "Old-growth", 26.80, 827),
    ("Witchopple 2", "Keeton", "NY", "M212D", "Mature", 27.20, 1041),
]


def fmt(v, nd=1):
    return "" if v is None else (f"{v:.{nd}f}" if isinstance(v, float) else str(v))


def row(**kw):
    base = {c: "" for c in COLUMNS}
    base.update({k: fmt(v) if not isinstance(v, str) else v for k, v in kw.items()})
    return base


STATE_CODE = {
    "New Hampshire": "NH", "Maine": "ME", "Vermont": "VT", "Massachusetts": "MA",
    "Connecticut": "CT", "Rhode Island": "RI", "New York": "NY", "Pennsylvania": "PA",
}


def published_rows():
    out = []
    seen = set()
    with PUBLISHED.open() as f:
        for i, r in enumerate(csv.DictReader(f)):
            region = r["region"]
            source = r["source"]
            if source.startswith("USDA Forest Service FIA"):
                cls = r["stand_age_yr"].split("(")[0].replace("age ", "").strip()
                key = (region, cls)
                if key in seen:  # the file repeats the New Hampshire rows
                    continue
                seen.add(key)
                lo, hi = (int(x) for x in cls.split("-"))
                out.append(row(
                    id=f"fia_{i:03d}", source="USDA FIA DataMart, state median by age class",
                    citation="USDA Forest Service FIA DataMart (state files)", url="",
                    region=region, state=STATE_CODE.get(region, ""),
                    forest_type="All forest types (conditions)", land_use_history="",
                    age_min_yr=lo, age_max_yr=hi, age_kind="class", data_kind="measured_median",
                    ba_ft2_ac=r["basal_area_ft2_ac"], ba_min_dbh_in=5, tpa=r["trees_per_acre"],
                    tpa_min_dbh_in=5, qmd_in=r["qmd_in"], status="project_extract",
                    notes="State median of FIA conditions in the age class; live trees 5 in and up.",
                ))
            elif "NE-578" in source or "Solomon & Leak" in source:
                if not r["basal_area_ft2_ac"]:
                    continue
                age = int(r["stand_age_yr"])
                out.append(row(
                    id=f"ne578_{age:03d}", source="Solomon & Leak 1986, NE-578 Table 7 (SIMTIM)",
                    citation="Solomon & Leak 1986, Res. Pap. NE-578 Table 7; cited in Leak, Yamasaki & Holleran 2014",
                    url="", region="New England (SI 60 ft, unthinned, simulated)",
                    forest_type="Northern hardwood, unthinned, even-aged", land_use_history="",
                    stand_age_yr=age, age_kind="exact", data_kind="model",
                    ba_ft2_ac=r["basal_area_ft2_ac"], ba_min_dbh_in=5, status="project_extract",
                    notes="Simulated yield, not measured.",
                ))
    return out


def keeton_rows():
    out = []
    for i, (site, dset, state, eco, cls, ba_m2, dens_ha) in enumerate(KEETON_ROWS):
        # Age classes are definitions from the paper's Methods text, not per-site ages.
        if cls == "Mature":
            lo, hi, age_kind = 80, 150, "class"
        else:
            lo, hi, age_kind = 150, "", "class_open"  # old-growth: dominant trees > 150 yr
        out.append(row(
            id=f"keeton_{i:03d}", source="Keeton et al. 2011 Table 1 (plot)", citation=KEETON_CITE,
            url=KEETON_URL, region=f"New England/NY {eco} ({dset} data set)", state=state,
            forest_type=f"Northern hardwood-conifer, {cls.lower()}: {site}",
            land_use_history="", age_min_yr=lo, age_max_yr=hi, age_kind=age_kind,
            data_kind="measured_plot",
            ba_ft2_ac=round(ba_m2 * M2HA_TO_FT2AC, 1), ba_min_dbh_in=round(5 / 2.54, 1),
            tpa=round(dens_ha * PER_HA_TO_PER_AC), tpa_min_dbh_in=round(5 / 2.54, 1),
            status="verified",
            notes=f"Age class only in the source ({cls}; {'80-150' if cls == 'Mature' else '>150'} yr). "
                  "Density counts live trees over 5 cm dbh.",
        ))
    return out


def raymer_rows():
    stands = [
        ("raymer_primary_hemlock", 230, "Woodlot", "Primary eastern hemlock", "Petersham, MA",
         59.4, 848 + 718),
        ("raymer_secondary_hemlock", 132, "Pasture", "Secondary hemlock (undisturbed, before HWA)",
         "Petersham, MA", 52.1, 115 + 606),
        ("raymer_secondary_black_birch", 135, "Pasture", "Secondary black birch", "Harvard, MA",
         38.9, 624 + 549),
    ]
    out = []
    for key, age, land, ftype, region, ba_m2, dens_ha in stands:
        out.append(row(
            id=key, source="Raymer et al. 2013 Table 1 (stand type)", citation=RAYMER_CITE,
            url=RAYMER_URL, region=region, state="MA" if "MA" in region else "",
            forest_type=ftype, land_use_history=land, stand_age_yr=age, age_kind="exact",
            data_kind="measured_plot", ba_ft2_ac=round(ba_m2 * M2HA_TO_FT2AC, 1), ba_min_dbh_in="",
            tpa=round(dens_ha * PER_HA_TO_PER_AC), tpa_min_dbh_in="", status="verified",
            notes="Density is the sum of the printed <10 cm and >=10 cm dbh rows (the table gives "
                  "no minimum dbh for the total). Basal area minimum dbh is not stated in the table.",
        ))
    return out


def reference_rows():
    return [
        row(id="spurr1956_transitional", source="Spurr 1956, Ecol. Monogr. 26(3), Table 7",
            citation="Spurr 1956, Forest Associations in the Harvard Forest, Ecol. Monogr. 26:245-262",
            url="https://harvardforest1.fas.harvard.edu/publications/pdfs/Spurr_EcoMonographs_1956.pdf",
            region="Harvard Forest, MA (Prospect Hill)", forest_type="Transitional hardwood (17 permanent plots)",
            age_kind="unknown", data_kind="measured_plot", ba_ft2_ac=74.4, ba_min_dbh_in="",
            status="verified", notes="Stand age not printed. Source describes transitional stands as middle-aged."),
        row(id="spurr1956_old_field_white_pine", source="Spurr 1956, Ecol. Monogr. 26(3), p. 256",
            citation="Spurr 1956, Ecol. Monogr. 26:245-262",
            url="https://harvardforest1.fas.harvard.edu/publications/pdfs/Spurr_EcoMonographs_1956.pdf",
            region="Harvard Forest, MA", forest_type="Old-field white pine (one quarter-acre plot, remeasured 1949)",
            age_kind="unknown", data_kind="measured_plot", ba_ft2_ac=189, ba_min_dbh_in=6,
            tpa=160, tpa_min_dbh_in=6, status="verified",
            notes="Stand age not printed. Stems are trees over 6 in dbh (140 white pine + 20 hemlock)."),
        row(id="bartlett_nrs132_p8", source="Leak, Yamasaki & Holleran 2014, NRS-132 p. 8",
            citation="Leak, Yamasaki & Holleran 2014, GTR NRS-132 p. 8 (Bartlett, Leak unpublished data)",
            url="", region="Bartlett Experimental Forest, NH", forest_type="Beech-red maple, residual after 1952, 1975, 1992 harvests",
            age_kind="unknown", data_kind="measured_plot", ba_ft2_ac=65, ba_min_dbh_in=5,
            status="verified", notes="Stand age and TPA not reported. Residual stocking after harvest, not an undisturbed stand."),
        row(id="nash2024_chronosequence", source="Nash et al. 2024, Can. J. For. Res. 54:431-446",
            citation="Nash, Vadeboncoeur, McGee, Woodall & Yanai 2024, Can. J. For. Res. 54:431-446",
            url="https://doi.org/10.1139/cjfr-2023-0060", region="White Mountain NF, NH",
            forest_type="Northern hardwood chronosequence, former pasture clearcut c.1875 (H2, H3)",
            land_use_history="Pasture", stand_age_yr=145, age_kind="exact", data_kind="measured_plot",
            status="unverified",
            notes="TODO: the chronosequence (4 to 118 years since clearcut) is the best candidate for young-stand "
                  "basal area and density. Only trees over 50 cm are reported in the text; basal area by stand is in "
                  "figures not yet read. Add rows once the supplementary data or figure values are checked."),
    ]


def main():
    rows = published_rows() + keeton_rows() + raymer_rows() + reference_rows()
    OUT.parent.mkdir(parents=True, exist_ok=True)
    with OUT.open("w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=COLUMNS)
        w.writeheader()
        for r in rows:
            w.writerow(r)
    print(f"wrote {len(rows)} rows to {OUT}")


if __name__ == "__main__":
    main()
