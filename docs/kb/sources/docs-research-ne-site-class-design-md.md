---
title: Site class design proposal for the island generator
slug: docs-research-ne-site-class-design-md
source_path: /home/ben/projects/ForestSim/docs/research/ne-site-class-design.md
group: research-md
kind: design
status: read
tags: [site-class, drainage, bedrock, soils, northern-hardwoods, vermont, island-generator]
data_refs: []
summary: Design proposal that builds forest site class from bedrock, surficial material, drainage, slope and aspect, with partial support from NRCS and USDA sources and unsupported Vermont drainage numbers.
---

# Site class design proposal for the island generator

## What it is

An internal design proposal (status line: "a design proposal") for how the island generator should assign a forest site class to each cell. It is not a citable publication and has no author, year or publisher. It proposes combining bedrock, surficial material, drainage class, slope and aspect, and a tree growth class supplied by a separate silviculture session. The "Support so far" and "Not supported" sections point to other notes in the research folder for the evidence.

## Key facts

- The document prints no measured numbers. It has no tables, plot counts, stand ages or units.
- Five inputs are listed: bedrock (hardness, calcareousness), surficial material, drainage class (well, moderately well, somewhat poorly, poorly), slope and aspect, and tree growth class (an output of inputs 1 to 4, from the USDA guide).
- Surficial material categories listed: till, outwash, lake clay, marine clay, thin ledge.
- Drainage is "set by the material and slope position" and modifies the bedrock effect (Proposal, item 3).
- Stockbridge series (calcareous, well-drained till) is cited as rich, per NRCS (Support so far, bullet 1).
- Benson series (shallow limestone soil) is cited as poor despite lime, per NRCS (Support so far, bullet 2).
- Richness ordering cited to USDA guide Table 2 and p.3 text: calcareous till, then enriched granite or schist, then northern hardwood till, then sandy or hardpan till, then shallow or wet soils (Support so far, bullet 3).
- Drainage-class numbers and tree-size tables come from New Hampshire granitic till, not Vermont marble (Not supported, bullet 1).
- The marble-on-poorly-drained-ground case is background knowledge and untested (Not supported, bullet 2).

## Use in this project

This note sets the rule for how the island generator derives site class, which then selects species and growth. It answers the site-setting question: which inputs combine to define a cell's site class, and which parts of that rule have source support. Quantitative site parameters are not in this document and should be taken from the data notes and the parameter registry instead.

## Caveats

- Design proposal, not measured data. The rule is only partly supported by sources.
- The drainage-class numbers and tree-size tables are from New Hampshire granitic till and do not transfer to Vermont marble valleys without checking.
- The marble-on-poorly-drained case is untested background knowledge.
- The proposal leaves tree growth class to another session and does not define the lookup from site class to species and growth.
- Unverified: the cited notes (ne-soils-calcareous-and-drainage.md, ne-usda-guide-site-and-soil-notes.md) were not opened for this note, so the support claims are only as good as the citations.

## Related

- Related notes are named in the source text as ne-soils-calcareous-and-drainage.md and ne-usda-guide-site-and-soil-notes.md. Their KB slugs were not verified, so no links are given.
