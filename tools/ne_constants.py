"""Staging constants for the NE stand simulator (step 2).

Every value that the simulator uses is listed here with its status:

  sourced      read from a source note; check against the PDF where marked "text extract"
  choice       a design choice made for a first pass; confirm before relying on it
  placeholder  not sourced; a stand-in value, with a sensitivity range to test
  open         no value yet; the simulator must not run that part until this is set

When a value is locked in, move it to the project's regular constants file and set status
to "sourced" (or "choice", once the user confirms). Until then, this file is the single place
the simulator reads placeholders from, so each one can be changed and re-tested in one step.

Sources are named by the note they come from in docs/research/ or the ne-geology research
notes (side-session notes, step2 research). Units are stated where known; "inferred" means
the source text does not state it.
"""

from dataclasses import dataclass, field
from typing import Optional, Tuple


@dataclass(frozen=True)
class Const:
    value: object
    status: str                       # sourced | choice | placeholder | open
    source: str = ""
    unit: str = ""
    range: Optional[Tuple[float, float]] = None   # sensitivity range for placeholders
    note: str = ""


# ----------------------------------------------------------- stand and generator (step 1)
GENERATOR = {
    "block_acres": Const(10, "choice", "tools/ne_stand_generator.py", "acres",
                         note="whole-tree rounding is spread over the block"),
    "target_ba": Const(65.0, "choice", "USDA NRS-132 p.9 (residual 60-80)", "ft2/ac",
                       range=(60.0, 80.0)),
    "sawtimber_min_ba": Const(25.0, "sourced", "USDA NRS-132 p.9", "ft2/ac"),
    "sawtimber_min_dbh": Const(10.5, "sourced", "USDA NRS-132 Table 5 (sawtimber > 10.5 in)", "in"),
    "q_factor": Const(1.5, "choice", "Leak et al. 1987 via ne-geology second pass; confirm",
                      note="reverse-J per 2-in class; the guide's sigmoid shape is the alternative"),
    "class_width_in": Const(2, "choice", "generator", "in"),
    "min_dbh_in": Const(3.0, "choice", "generator", "in",
                        note="FVS-NE blend below 3 in not implemented"),
    "mix_default": Const({"SM": 0.35, "YB": 0.15, "AB": 0.15, "RM": 0.10, "EH": 0.10,
                          "WA": 0.05, "WP": 0.05, "RS": 0.05}, "choice", "generator default",
                         note="basal-area shares; one shared diameter distribution"),
    "hopkins_index": Const(0.0, "placeholder", "fixed first pass; island location not chosen",
                           range=(-5.0, 5.0),
                           note="crown width uses HI; set from island elevation and latitude later"),
}

# ----------------------------------------------------------- stocking lines (by eye, +/- 5-10 ft2)
STOCKING = {
    "b_line_0tpa": Const(65.0, "sourced", "silviculture note sec. 3.1, Figure 2 (by eye)", "ft2/ac",
                         range=(60.0, 70.0)),
    "b_line_600tpa": Const(55.0, "sourced", "silviculture note sec. 3.1 (by eye)", "ft2/ac",
                           range=(50.0, 60.0)),
    "c_line_0tpa": Const(50.0, "sourced", "silviculture note sec. 3.1 (by eye)", "ft2/ac"),
    "c_line_400tpa": Const(35.0, "sourced", "silviculture note sec. 3.1 (by eye)", "ft2/ac"),
    "a_line_0tpa": Const(125.0, "sourced", "silviculture note sec. 3.1 (by eye)", "ft2/ac"),
    "a_line_1000tpa": Const(90.0, "sourced", "silviculture note sec. 3.1 (by eye)", "ft2/ac"),
}

# ----------------------------------------------------------- growth (FVS-NE sec. 4.6-4.7)
# Diameter growth (Teck & Hilt form): POTBAG = B1*SI*(1-exp(-B2*DBH))*0.7; GMOD = exp(-B3*BAL), >0.5
# ABAG units: inferred ft2/yr (an 8-in sugar maple gives about 0.15 in/yr; plausible).
DIAM_GROWTH = {
    "RS": dict(B1=0.0008236, B2=0.0549439, B3=0.011942),
    "WP": dict(B1=0.0011303, B2=0.0934796, B3=0.015496),
    "EH": dict(B1=0.0008737, B2=0.0940538, B3=0.009149),
    "RM": dict(B1=0.0007906, B2=0.0651982, B3=0.016191),
    "SM": dict(B1=0.0007439, B2=0.0706905, B3=0.016240),
    "YB": dict(B1=0.0006668, B2=0.0768212, B3=0.019046),
    "AB": dict(B1=0.0006911, B2=0.0730441, B3=0.013029),
    "WA": dict(B1=0.0008992, B2=0.0925395, B3=0.015004),
}
DIAM_GROWTH_SOURCE = "FVS-NE Table 4.7.1.1, text extract; verify against PDF"
GMOD_FLOOR = Const(0.5, "sourced", "FVS-NE sec. 4.7.1 (bounded 0.5 < GMOD)")
POTBAG_FACTOR = Const(0.7, "sourced", "FVS-NE sec. 4.7.1")
BAL_CLASS_OFFSET_IN = Const(0, "placeholder", "source: 'basal area of trees two 1-inch classes larger'; "
                            "read as strictly larger DBH (offset 0); offset not confirmed",
                            "in", range=(0, 2))
GROWTH_CYCLE_YEARS = Const(10, "choice", "FVS-NE 10-year diameter growth step", "yr")
SITE_INDEX_BASE = Const(60.0, "placeholder", "not sourced; site index per species/site class",
                        "ft (base age 50)", range=(40.0, 80.0),
                        note="site classes do not yet map to site index; needed before growth runs")

# Height growth (Carmean et al. 1989): HT = b6 + b1*SI^b2*(1-exp(b3*A))^(b4*SI^b5)
HEIGHT_GROWTH = {
    "RS": dict(b1=1.3307, b2=1.0442, b3=-0.0496, b4=3.5829, b5=0.0945, b6=0.0),
    "WP": dict(b1=3.2425, b2=0.7980, b3=-0.0435, b4=52.0549, b5=-0.7064, b6=0.0),
    "EH": dict(b1=2.1493, b2=0.9979, b3=-0.0175, b4=1.4086, b5=-0.0008, b6=0.0),
    "RM": dict(b1=2.9435, b2=0.9132, b3=-0.0141, b4=1.6580, b5=-0.1095, b6=0.0),
    "SM": dict(b1=3.3721, b2=0.8407, b3=-0.0150, b4=2.6208, b5=-0.2661, b6=0.0),
    "YB": dict(b1=2.2835, b2=0.9794, b3=-0.0054, b4=0.5819, b5=-0.0281, b6=0.0),
    "AB": dict(b1=29.7300, b2=0.3631, b3=-0.0127, b4=16.7616, b5=-0.6804, b6=0.0),
    "WA": dict(b1=1.5768, b2=0.9978, b3=-0.0156, b4=0.6705, b5=0.0182, b6=0.0),
}
HEIGHT_GROWTH_SOURCE = "FVS-NE Table 4.7.2.1, text extract; verify against PDF"
PHMOD_FACTOR = Const(0.8, "sourced", "FVS-NE sec. 4.7.2 (large trees; small trees omit it)")

# ----------------------------------------------------------- crown (FVS-NE sec. 4.3, 4.4)
CROWN_RATIO_UNITS = Const("inferred ft2/ac (BA) and in (DBH)", "inferred", "Holdaway eq. 4.3.1.1",
                          note="text does not state the units; confirm")
CROWN_WIDTH_SUSPECT = Const(["YB"], "open", "crown-width row 37101 check against PDF",
                            note="YB gives 53 ft at 16 in; likely a column misalignment")

# ----------------------------------------------------------- mortality (FVS-NE sec. 5.0)
MORT_MR = Const("0.84525 - 0.01074*RELHT + 0.0000002*RELHT^3", "sourced", "FVS-NE sec. 5.0")
MORT_MWT_SHADE = Const({}, "open", "per-species shade-tolerance modifier MWT not extracted",
                       note="needed for the mortality formula; also the light-layer replacement question")
MAX_SDI = Const(305.9, "sourced", "Solomon & Zhang 2000 (GTR NC-212) eq. [4]: ln(QMD) = 6.08 - 0.66 ln(TPA), at QMD 10 in",
                unit="TPA at 10 in",
                note="upper boundary, mixed hardwoods in New England; exponent 1/0.66 = 1.515 for SDI")
SDI_EXPONENT = Const(1.515, "sourced", "same equation: slope 0.66 gives exponent 1/0.66",
                     note="Reineke SDI = TPA * (QMD/10)^1.515")
DD_ONSET_RD = Const(0.55, "placeholder", "usual self-thinning onset; not sourced here",
                    range=(0.5, 0.6), note="density-dependent mortality starts above this RD")
DD_RATE_PER_YEAR = Const(0.10, "placeholder", "extra annual mortality at RD = 1; not sourced",
                         range=(0.02, 0.15))
BACKGROUND_MORT_PER_YEAR = Const(0.002, "placeholder", "background annual mortality; not sourced",
                                 range=(0.0, 0.01))

# ----------------------------------------------------------- establishment (seedlings, placeholders)
SEED_RAIN_PER_ACRE_YR = Const(200.0, "placeholder", "seed supply per acre per year; not sourced",
                              range=(50.0, 1000.0), note="sets how fast a pasture fills")
SEED_LOCAL_WEIGHT = Const(0.5, "placeholder", "share of seed from the stand's own trees (basal area); not sourced",
                          range=(0.2, 0.8), note="remainder from the surroundings within about 200 yd")
SEED_NEIGHBOUR_SHARE = Const(1 / 8, "choice", "even share per species of the surrounding pool",
                             note="user observation: seed from every tree type nearby reaches the stand")
GERM_MAX = Const(0.30, "placeholder", "germination at full forest-floor light; not sourced",
                 range=(0.1, 0.5), note="one value for all species; species differ in practice")
GERM_HALF_LIGHT = Const(0.20, "placeholder", "forest-floor light at half-maximum germination",
                        range=(0.05, 0.5),
                        note="forest-floor light is a crown-cover proxy; heat is not modelled apart from it")
SEEDLING_SURVIVAL = Const(0.10, "placeholder", "fraction of germinated seedlings alive per cycle",
                          range=(0.01, 0.5))
SEEDLING_DBH_IN = Const(0.5, "placeholder", "seedling entry DBH; not sourced", "in")
SEEDLING_HT_FT = Const(1.5, "placeholder", "seedling entry height; not sourced", "ft")

# ----------------------------------------------------------- light layer (Beaudet 2002, Vose 1995)
LIGHT = {
    "k_leaf_on_deciduous": Const(0.55, "sourced", "Vose et al. 1995 (Treesearch 4724), 0.53-0.67",
                                 range=(0.53, 0.67)),
    "k_evergreen": Const(0.75, "placeholder", "no published k for hemlock, spruce, pine",
                         range=(0.5, 1.0),
                         note="test sensitivity over the range; do not treat as sourced"),
    "crown_depth_coef": Const(0.45, "sourced", "Beaudet et al. 2002 (crown depth = 0.45 x height)"),
    "crown_radius_coef": Const(0.1, "sourced", "Beaudet et al. 2002 (radius = 0.1 x DBH)", "cm"),
    "openness": Const(0.20, "sourced", "Beaudet et al. 2002 base", range=(0.10, 0.20),
                      note="species-specific openness not extracted"),
    "height_dbh_exponent": Const(1.2, "sourced", "Beaudet et al. 2002 base"),
    "beam_fraction": Const(0.5, "sourced", "Beaudet et al. 2002"),
    "clear_sky_transmission": Const(0.65, "sourced", "Beaudet et al. 2002"),
    "gli_season": Const(("01 May", "15 Sep"), "sourced", "Beaudet et al. 2002"),
    "shade_response_curve": Const(None, "open", "no numeric growth-vs-light curve found",
                                  note="use FVS-NE MWT/GMOD or a rank placeholder; see research notes sec. 3"),
    "leaf_on_dates": Const(None, "open", "per-species leaf-on window",
                           note="phenology table in ne-forest-response-model.md, not yet transcribed"),
}

# ----------------------------------------------------------- simulator controls (design choices)
SIM = {
    "years": Const(50, "choice", "first run length", "yr"),
    "light_layer_on": Const(False, "choice", "off until shade response is sourced"),
    "mwt_replaces_light": Const(None, "open", "decision: replace FVS-NE MWT or keep both"),
    "species_set": Const("12 guide species", "choice", "guide Table 1; plan proposes 6-7 later"),
}


def placeholders_and_open():
    """List every constant that is not sourced or confirmed (for review before the run)."""
    out = []
    groups = dict(GENERATOR=GENERATOR, STOCKING=STOCKING, LIGHT=LIGHT, SIM=SIM,
                  GROWTH=dict(BAL_CLASS_OFFSET_IN=BAL_CLASS_OFFSET_IN, GMOD_FLOOR=GMOD_FLOOR, POTBAG_FACTOR=POTBAG_FACTOR,
                              GROWTH_CYCLE_YEARS=GROWTH_CYCLE_YEARS,
                              SITE_INDEX_BASE=SITE_INDEX_BASE, PHMOD_FACTOR=PHMOD_FACTOR),
                  CROWN=dict(CROWN_RATIO_UNITS=CROWN_RATIO_UNITS,
                             CROWN_WIDTH_SUSPECT=CROWN_WIDTH_SUSPECT),
                  MORTALITY=dict(MORT_MR=MORT_MR, MORT_MWT_SHADE=MORT_MWT_SHADE, MAX_SDI=MAX_SDI,
                                 DD_ONSET_RD=DD_ONSET_RD, DD_RATE_PER_YEAR=DD_RATE_PER_YEAR,
                                 BACKGROUND_MORT_PER_YEAR=BACKGROUND_MORT_PER_YEAR),
                  ESTABLISHMENT=dict(SEED_RAIN_PER_ACRE_YR=SEED_RAIN_PER_ACRE_YR, GERM_MAX=GERM_MAX,
                                     GERM_HALF_LIGHT=GERM_HALF_LIGHT, SEEDLING_SURVIVAL=SEEDLING_SURVIVAL,
                                     SEEDLING_DBH_IN=SEEDLING_DBH_IN, SEEDLING_HT_FT=SEEDLING_HT_FT))
    for g, d in groups.items():
        for name, c in d.items():
            if isinstance(c, Const) and c.status in ("placeholder", "choice", "open", "inferred"):
                out.append((g, name, c.status, c.value, c.note))
    return out


if __name__ == "__main__":
    for g, name, status, value, note in placeholders_and_open():
        print(f"{g:10s} {name:24s} {status:12s} {value!r}  {note}")
