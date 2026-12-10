---
title: BEF CMS QAQC Treetap guide data reconciliation 2003
slug: home-ben-projects-kairon-research-pdfs-data-rds-2017-0036-2-supplements-bef-cms-qaqc-treetap-guide-2003
source_path: /home/ben/projects/Kairon/research/PDFs/data/RDS-2017-0036-2/Supplements/BEF_CMS_QAQC_Treetap_guide_data_reconciliation_2003.pdf
group: dump-supplement
kind: method-guide
status: partially-read
tags: [treetap, tree-tally, basal-area, dbh, reconciliation, qaqc, bartlett, biomass]
data_refs: [bartlett-compartment-stand-metrics]
summary: TreeTAP guide (UNH CSRC, rev 1.2): tree-tally reconciliation rules, 1-inch dbh classes, basal area formula and a worked 30I plot. Relevant to BA and TPA rules.
---
# BEF CMS QAQC Treetap guide data reconciliation 2003

## What it is
A 81-page PDF (UNH Complex Systems Research Center, "Tree Tally Accounting Program (TreeTAP)", revision 1.2, prepared by M.E. Martin, pdfTeX 2004) documenting the Perl tooling used to reconcile two Bartlett Experimental Forest tree-tally periods (about 1991-92 and 2001-03, roughly 10-year interval). It covers requirements, data prep, the accounting algorithm, basal area and biomass calculation, and appendices with the reconciliation script, a sample log, and the biomass script.

Source file: `/home/ben/projects/Kairon/research/PDFs/data/RDS-2017-0036-2/Supplements/BEF_CMS_QAQC_Treetap_guide_data_reconciliation_2003.pdf`. Page numbers below are PDF pages (printed page = PDF page minus 2).

Read: sections 1-8 and appendices A-B, plus the basal area lines of appendix C. Biomass equation details and the arc-coverage scripts were skimmed only.

## Key facts
- Data prep: keep only plots sampled in both tally periods; uppercase plot and species names; one file per plot per year (PDF p.5).
- Tally file formats: yr0 `plot,species,dbh,tally`; yr1 `plot,species,dbh,tally,num_dead` (PDF pp.24-25). A tally row is a count of trees for one species and one integer-inch dbh class.
- Ingrowth test (yr1 tree needs a yr0 source): same class, then class -1, then classes -1 and -2. Otherwise FAIL (PDF p.6).
- Outgrowth test (yr0 tree needs a yr1 match): same class, then class +1, then classes +1 and +2. Otherwise FAIL (PDF pp.6-7).
- Consumed trees are removed from the working counts so one tree is not used twice (PDF pp.6-7).
- Basal area per class: (dbh/2)^2 x pi x count x sqin2sqm, with sqin2sqm = 0.00064516 m^2 per in^2. dbh is the integer class value, used without a midpoint (PDF p.7; code PDF p.41).
- Per-area values divide plot totals by the `plotsize` input in ha (PDF p.54 option; sample PDF p.73).
- Worked plot 30I (1991 vs 2002): Bareatotal 3.24 and 3.50 m^2/plot; 32.01 and 34.59 m^2/ha (PDF p.73). Implied plotsize is about 0.1012 ha.
- Plot 30I reconciliation: 148 tests, 3 FAILED (all BE: dbh 18 ingrowth; dbh 10 and 23 outgrowth). "Number of trees not reconciled = 3" (PDF pp.27-32).
- Dead trees are tallied separately in yr1 (e.g. BE dbh 22: 1 tree, 1 dead) (PDF p.27).
- Unit conversions: inches to cm and lb to kg for biomass equations, output in kg (PDF p.7).
- Reliability: a per-plot fraction of failed tests is reported as a relative reliability index. No threshold is given (PDF p.6).

## Use in this project
- Basal area from tally data: sum over classes of (dbh/2)^2 pi n, converted in^2 to m^2 or ft^2. Divide by plot area for per-ha or per-acre values.
- The bartlett-compartment-stand-metrics CSV uses ft^2/ac and trees per acre. This guide uses m^2/ha. Conversion: 1 m^2/ha = 4.356 ft^2/ac (derived).
- Reconciliation is the rule for matching trees across two censuses. Use it to check tree counts across periods, not to add expansion factors.
- No expansion factor for sub-plot or variable-radius sampling appears in the guide. Do not infer one from it.

## Caveats
- The reconciliation loop appears to subtract from the original arrays instead of the working copies on the sizeclass-2 and +2 branches (`$DBH0d{$i-2} = $DBH0{$i-2} - ...` at PDF p.16; `$DBH1e{$i+2} = $DBH1{$i+2} - ...` at PDF p.18). This was read from the code, not run. Treat the 3-tree result as a sample output, not a verified check.
- The plotsize value for the 30I sample is not stated. The 0.1012 ha figure is implied from the printed totals.
- The 2.0% failure rate (3 of 148) is one plot, and it is derived here, not reported by the source.
- Single-period products were not generated (PDF p.5), so the guide does not cover one-period counts.
- Biomass equations were not checked. Dbh is in integer inches with no measurement error stated.
- Revision 1.2 is a working document; section 6.2 (biomass-neutral adjustment) was marked "will be done" and not completed.

## Related
- `docs-research-bartlett-compartment-stand-metrics-csv` (Bartlett compartment metrics, ft^2/ac units)
- `home-ben-projects-kairon-research-pdfs-data-rds-2017-0036-2-supplements-bef-cms-plans-size`
- `home-ben-projects-kairon-research-pdfs-data-rds-2017-0036-2-supplements-bef-cms-methodolog-monumentation`
- `home-ben-projects-kairon-research-pdfs-data-rds-2017-0036-2-supplements-bef-cms-codes-spec`
