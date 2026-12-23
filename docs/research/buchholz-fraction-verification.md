# Verification: Buchholz 1992 hand-length fractions

Research ticket: [#17](https://github.com/AndrewSlawinski/kbmodel/issues/17) — verified 2026-12-24, same day (owner supplied the paywalled paper as a PDF, repo root, gitignored).
Feeds: [#6 — Decide hand-anatomy configurator scope](https://github.com/AndrewSlawinski/kbmodel/issues/6) (resolved 2026-12-24).
Builds on: [#5 survey](hand-anatomy-sources.md) (branch `research/hand-anatomy-sources`) and [#2 thetypingcat teardown](thetypincat-model.md) (branch `research/thetypincat-model`).

**Source**: Buchholz B, Armstrong T J, Goldstein S A. "Anthropometric data for describing the kinematics of the human hand." *Ergonomics* 35(3):261–273, 1992. doi:[10.1080/00140139208967812](https://doi.org/10.1080/00140139208967812). The owner-supplied copy carries a University of Cincinnati Libraries Taylor & Francis download stamp (2014-11-13) — a legitimate acquisition channel. The PDF is gitignored and never committed; only extracted numbers are cited here.

**Extraction method**: `pdftotext -layout` on the 1992 scan; Table 4 values cross-checked against the figures' regression equations — Figures 4 (thumb), 7 (ring) and 8 (little) match the table exactly. The digits II/III figure text is interleaved by the two-column layout under OCR, but Table 4's column headers and row structure are unambiguous and the typing-cat diff (§3) independently confirms the II/III columns.

## 1. Provenance of the numbers

- **Sample**: six fresh cadaver hands (4 male, 2 female), all subjects over 65 years at death, selected to span hand sizes. Hand lengths **165.58–200.20 mm** (Garrett percentile bands 5–65; Table 1 of the paper).
- **Measurement**: calipers, Garrett (1970a,b) protocol. **Hand length = distal wrist crease → tip of the long finger, hand extended.** Hand breadth = across the back of the hand at MCP II ↔ MCP V.
- **Models** (abstract, verified verbatim): segment lengths from external hand length explain **49–99%** of variability (Table 4); joint-centre position along the bone mid-line from bone length **>97%** (Table 3; Reuleaux-estimated PIP/DIP centres within 1.4 mm of the anatomical estimate); finger-MCP/thumb-CMC axial location from the distal wrist crease, from hand length **82–96%** (Table 5); radio-ulnar location from hand breadth **30–74%**.

## 2. Table 4 — segment length as a fraction of hand length (SL_ij = B_ij × HL)

Mean ± SE (R²):

| Segment | I (thumb) | II (index) | III (middle) | IV (ring) | V (little) |
|---|---|---|---|---|---|
| 1 | 0.118 ± 0.005 (0.53) — carpal | 0.463 ± 0.003 (0.96) — carpometacarpal | 0.446 ± 0.003 (0.92) | 0.421 ± 0.004 (0.88) | 0.414 ± 0.003 (0.93) |
| 2 | 0.251 ± 0.004 (0.66) — metacarpal | 0.245 ± 0.001 (0.99) — proximal | 0.266 ± 0.003 (0.85) | 0.244 ± 0.003 (0.77) | 0.204 ± 0.002 (0.91) |
| 3 | 0.196 ± 0.003 (0.79) — proximal | 0.143 ± 0.003 (0.83) — middle | 0.170 ± 0.003 (0.69) | 0.165 ± 0.002 (0.99) | 0.117 ± 0.002 (0.76) |
| 4 | 0.158 ± 0.002 (0.86) — distal | 0.097 ± 0.002 (0.73) — distal | 0.108 ± 0.003 (0.56) | 0.107 ± 0.004 (0.63) | 0.093 ± 0.003 (0.49) — distal |

Segment naming per the figure captions: thumb — 1 carpal, 2 metacarpal, 3 proximal phalangeal, 4 distal phalangeal; fingers — 1 carpometacarpal, 2 proximal phalangeal, 3 middle phalangeal, 4 distal phalangeal.

**Validity limits**: HL 165.6–200.2 mm, n = 6, R² as low as 0.49 (little-finger distal). Extrapolation outside the range is unsupported by the sample.

## 3. Diff against the typing cat's hardcoded fractions

The typing cat's constants (from its shipped JS, documented in #2's teardown), as fractions of hand length [seg 1, seg 2, seg 3, seg 4]:

| Finger | typing cat | Buchholz Table 4 | Verdict |
|---|---|---|---|
| thumb | 0.251, 0.196, —, 0.158 | 0.251, 0.196, —, 0.158 | **exact** (metacarpal/proximal/distal; no middle phalanx, carpal not modelled) |
| index | 0.374, 0.265, 0.143, 0.097 | 0.463, 0.245, 0.143, 0.097 | segs 3–4 **exact**; seg 2 +0.020; seg 1 −0.089 |
| middle | 0.373, 0.277, 0.170, 0.108 | 0.446, 0.266, 0.170, 0.108 | segs 3–4 **exact**; seg 2 +0.011; seg 1 −0.073 |
| ring | 0.336, 0.259, 0.165, 0.107 | 0.421, 0.244, 0.165, 0.107 | segs 3–4 **exact**; seg 2 +0.015; seg 1 −0.085 |
| little | 0.295, 0.206, 0.117, 0.093 | 0.414, 0.204, 0.117, 0.093 | segs 3–4 **exact**; seg 2 +0.002 (rounding-class); seg 1 −0.119 |

Findings:

1. **The attribution is real.** Every middle- and distal-phalanx fraction, and all three thumb fractions, match Table 4 exactly. The typing cat's "Buchholz et al., 1992" citation is confirmed for those values — #5's "[unverified against paper]" flag is lifted for them.
2. **Segment 1 diverges for all four fingers.** The typing cat's values (0.295–0.374) are far shorter than the paper's carpometacarpal coefficients (0.414–0.463). Most plausible reading: the typing cat substituted true metacarpal bone lengths for the paper's carpometacarpal kinematic segment — at HL 180 mm, 0.374 × 180 ≈ 67 mm (plausible index metacarpal) vs 0.463 × 180 ≈ 83 mm (carpus→MCP segment). The source of the substituted values is unresolved; Buchholz's 1989 U. Michigan Ph.D. dissertation is the deeper coefficient source the same authors' 1992 *Journal of Biomechanics* paper (25(2):149–162, doi:10.1016/0021-9290(92)90272-3) points to, and is the candidate to chase if it matters.
3. **Segment 2 (proximal phalanx) deviates slightly** for index/middle/ring (+0.011 … +0.020); little is within rounding. Unexplained — same dissertation hypothesis.
4. **Consequence for the build**: do not silently replicate the typing cat's numbers. Ship Table 4 wholesale (primary source, cited, internally consistent) — or, if planar reach modelling wants a shorter segment 1, make that substitution an explicit, documented modelling choice, never an inherited constant of unknown provenance.

## 4. Hand-length definition — conflict with ADR 0006

- **Paper**: distal wrist crease → tip of the long finger (Garrett 1970 protocol).
- **the typing cat**: wrist crease → middle-fingertip — **matches the paper**.
- **ANSUR II** (source of #6's presets): **wrist stylion → middle-fingertip** (per #5's extraction) — several millimetres apart.

ADR 0006 (written before verification) makes the ANSUR II stylion definition canonical and states that verification "must establish which definition the paper's fractions assume — any offset is absorbed into the fractions as a documented data fix, never into a silent unit switch." Verification establishes: **wrist crease**. No held source quantifies the stylion↔crease offset (direction or magnitude); worst-case effect on the longest segment ≈ 0.46 × offset (~2 mm at a 5 mm offset) — below key pitch (19.05 mm) but systematic. Per the ADR this is carried as a **documented uncertainty** on estimated values, not a fabricated numeric correction. Switching the canonical definition to wrist-crease→longest-fingertip would be an ADR 0006 amendment if the owner prefers alignment with the data source over a bony measurement landmark — owner decided 2026-12-24: **keep stylion** — ADR 0006 stands without amendment; verification outcome recorded in the ADR's new section.

## 5. Related material & correction

- The first PDF supplied on 2026-12-24 was a **different paper**: Buchholz & Armstrong, "A kinematic model of the human hand to evaluate its prehensile capabilities", *Journal of Biomechanics* 25(2):149–162, 1992, doi:10.1016/0021-9290(92)90272-3 (also gitignored). It is not the cited paper, but it documents the proportion-model form (segment = C_ij × HL) and defers its coefficients to the 1989 dissertation — context for finding §3.2.
- #5's survey claims re-confirmed against the paper: 49–99% variance ✓ (abstract, verbatim); MCP axial 82–96% and radio-ulnar 30–74% ✓; joint centres from bone length >97% along the mid-line ✓.

## 6. Recommendations (carry to the configurator build)

1. Ship **Table 4** (§2) as the estimator's fraction source — primary source, fully cited.
2. Validation tier: **proxy — verified against primary source** (regressions, n = 6 cadaver hands, HL 165.6–200.2 mm). Hand lengths outside the range (the typing cat allows 140–230 mm) get an explicit extrapolation flag in the UI.
3. Segment-1 definition (carpometacarpal kinematic segment vs true metacarpal) = a documented build-time modelling choice for the planar reach model; do not inherit the typing cat's substituted constants.
4. ADR 0006 definition question — **resolved**: owner chose **keep stylion** + uncertainty note (2026-12-24); no amendment.
5. #16 (effort-weight grounding) is unaffected by this verification.
