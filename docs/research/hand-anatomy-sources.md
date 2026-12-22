# Survey: hand-anatomy parameterization sources for the reach configurator

Research ticket: [Survey hand-anatomy parameterization sources for the configurator](https://github.com/AndrewSlawinski/kbmodel/issues/5) — researched 2026-12-23.
Feeds: [Decide hand-anatomy configurator scope](https://github.com/AndrewSlawinski/kbmodel/issues/6).
Builds on: [What thetypincat's layout & hand models actually compute](thetypincat-model.md) ([Map: kbmodel GUI application #2](https://github.com/AndrewSlawinski/kbmodel/issues/2), branch `research/thetypincat-model`) and [Survey validated typing-ergonomics metrics beyond n-grams](ergonomics-metrics-survey.md) ([#3](https://github.com/AndrewSlawinski/kbmodel/issues/3), branch `research/ergonomics-metrics-survey`).

**Method & provenance.** Every citation below was resolved against a primary record (Crossref, OpenAlex, Europe PMC, publisher, or the issuing body) on 2026-12-23; DOIs are given so each can be re-checked. Numbers quoted from primary sources were read from the source itself where accessible — the ANSUR II technical report PDF was downloaded and its hand tables extracted directly; abstracts were read via Europe PMC/Crossref/OpenAlex. Items that could **not** be verified from this host are flagged **[unverified]**. thetypincat parameter values are quoted from the ticket-#2 doc (live site + shipped JS, 2026-12-22).

---

## 1. Parameter taxonomy — what a configurator could expose

The thetypincat hand-anatomy page (ticket #2) is the working reference for *which* parameters matter. Mapped to primary sources and verified values:

| # | Parameter group | Parameters (units) | Best primary sources | Verified anchors | Notes |
|---|---|---|---|---|---|
| 1 | Global hand size | hand length, hand breadth, hand circumference (mm) | ANSUR II (Gordon et al. 2014) | §2.1 tables | Right hand, adult US Army 2012; no finger segments in ANSUR |
| 2 | Bone segment lengths | per finger: metacarpal, proximal, middle, distal phalanx; thumb: MC, proximal, distal (mm) | Buchholz et al. 1992 **[paywalled]**; thetypincat hardcoded ratios **[unverified against paper]** | thetypincat: fractions of hand length, §2.2 | The one true gap — see §7.1 |
| 3 | Joint-position offsets | MCP axial position from distal wrist crease; radio-ulnar position vs 3rd-MC axis (mm) | Buchholz et al. 1992 **[paywalled]** | regressions explain 82–96% (axial, from hand length) and 30–74% (radio-ulnar, from hand breadth) | Needed to place knuckles relative to the wrist pivot |
| 4 | Finger joint ranges | MCP flexion/extension, MCP abduction (spread), PIP flexion, DIP (coupled), fingertip angle limit (°) | Bain et al. 2015 (functional); AAOS/Youm/Günal (maximal, clinical) | functional: MCP 19–71°, PIP 23–87°, DIP 10–64° (§2.5) | Functional ≠ maximal — expose both roles |
| 5 | Wrist ranges | flexion/extension, radial/ulnar deviation, resting angle, pitch allowance (°) | Ryu et al. 1991 (functional); Youm et al. 1978 (kinematics); Ünver et al. 2004 (deviation) | functional ADL: ext 60°, flex 54°, uln 40°, rad 17° (§2.5) | thetypincat defaults (rad 20°/uln 30°) sit inside functional range |
| 6 | Pose/comfort parameters | home curl (%), comfort factor, knuckle height (mm) | — thetypincat-specific modeling choices | thetypincat: curl 50%, comfort 0.90, knuckle 30 mm | **No anthropometric source exists**; heuristic, label as such |
| 7 | Per-finger effort weights | index/middle/ring/pinky weights | — | thetypincat: 1.0/1.0/1.2/1.5 | Unsourced (flagged in ticket #3); do not present as validated |

Rows 1–5 are *anthropometric* (measurable, literature-backed). Rows 6–7 are *modeling* parameters — the configurator can expose them, but they must be labeled heuristics.

---

## 2. Anthropometric data sources

### 2.1 ANSUR II — the best public, permissively-licensed hand-size dataset

**Gordon CC, Blackwell CL, Bradtmiller B, Parham JL, Barrientos P, Paquette SP, Corner BD, Carson JM, Venezia JC, Rockwell BM, Mucher M, Kristensen S.** *2012 Anthropometric Survey of U.S. Army Personnel: Methods and Summary Statistics.* Technical Report NATICK/TR-15/007, US Army Natick Soldier Research, Development and Engineering Center, December 2014 (field work Oct 2010–Apr 2012). Approved for public release; distribution unlimited. DTIC ADA611869. PDF: https://tools.openlab.psu.edu/publicData/ANSURII-TR15-007.pdf (also mirrored at https://www.openlab.psu.edu/datasets/ansur2/ and archive.org/details/DTIC_ADA611869).

Hand items relevant to a reach configurator (right hand; palm on table, fingers together, thumb abducted, middle finger parallel to forearm axis, distal phalanges on a surface 8 mm above the table; sliding caliper / tape):

- **(44) HAND LENGTH** — wrist stylion to tip of middle finger. n = 1,986 F / 4,082 M.
- **(42) HAND BREADTH** — between metacarpale II and metacarpale V.
- **(43) HAND CIRCUMFERENCE** — tape over metacarpale II and V.

Percentiles extracted directly from the report (cm; P5/P50/P95 unless noted):

| Measure | Sex | Mean (SD) | P5 | P50 | P95 | P99 |
|---|---|---|---|---|---|---|
| Hand length | F | 18.11 (1.01) | 16.5 | 18.0 | 19.9 | 20.7 |
| Hand length | M | 19.33 (0.99) | 17.7 | 19.3 | 21.0 | 21.8 |
| Hand breadth | F | — | 7.2 | 7.8 | 8.5 | 8.7 |
| Hand breadth | M | — | 8.1 | 8.8 | 9.6 | 9.9 |
| Hand circumference | F | 18.66 (0.88) | 17.3 | 18.7 | 20.2 | 20.7 |
| Hand circumference | M | 21.23 (1.02) | 19.5 | 21.2 | 23.0 | 23.7 |

Full P1–P99 tables are in the report (pp. 129–137 of the PDF). ANSUR II also carries reach-adjacent derived items (wrist–index-finger length, wrist–thumbtip length, forearm–hand length) used for cockpit-reach math — useful precedent for expressing reach as a function of hand size.

**Caveats.** Military population (enlisted/officers, ~17–45 y), 2012, right hand only, US-based. No per-phalanx lengths. Still: public, permissively licensed, large-n, and the only survey found that gives gender-separated hand-length percentiles at scale. **Comparison with thetypincat:** its default "Medium" profile is 180 mm hand length — that is the ANSUR II *female* P50 and roughly the *male* P10; its 140–230 mm slider spans well beyond ANSUR P1 (F 155 / M 165) to P99 (F 207 / M 218).

### 2.2 Buchholz et al. 1992 + Buchholz & Armstrong 1991 — the thetypincat lineage

- **Buchholz B, Armstrong TJ, Goldstein SA.** *Anthropometric data for describing the kinematics of the human hand.* Ergonomics 35(3):261–273, 1992. doi:[10.1080/00140139208967812](https://doi.org/10.1080/00140139208967812) (verified via Crossref + Europe PMC PMID 1572336).
  - Goal: statistically-based hand kinematic anthropometry, modeled as a function of *external* hand measurements so it can be predicted non-invasively.
  - Joint centres anatomically estimated; Reuleaux-centre method for PIP/DIP within 1.4 mm of the anatomical estimate.
  - **Segment lengths predicted from external hand length: 49–99% of variance explained.** MCP/CMC axial position from distal wrist crease: 82–96%. Radio-ulnar MCP/CMC position from hand breadth (vs 3rd-MC axis): 30–74%.
  - This is the methodological validation for "estimate the whole skeleton from one or two external measurements" — exactly what a home configurator needs.
  - **[unverified]** The paper is paywalled (Taylor & Francis); the sample size and the actual segment-length tables could not be read from this host. thetypincat attributes its hardcoded bone fractions to this paper; that attribution is plausible (the regression approach matches) but the numbers themselves were not independently confirmed. **Recommendation: obtain the paper before shipping "Buchholz proportions" as a named feature.**
- **Buchholz B, Armstrong TJ.** *An ellipsoidal representation of human hand anthropometry.* Human Factors 33(4):429–441, 1991. doi:[10.1177/001872089103300405](https://doi.org/10.1177/001872089103300405) (verified). The ellipsoidal reach-envelope idea thetypincat's reach ellipse descends from.

thetypincat's hardcoded bone fractions (ticket #2, from shipped JS; **[unverified against the 1992 paper]**), as fractions of hand length:

| Finger | MC | Proximal | Middle | Distal |
|---|---|---|---|---|
| index | 0.374 | 0.265 | 0.143 | 0.097 |
| middle | 0.373 | 0.277 | 0.170 | 0.108 |
| ring | 0.336 | 0.259 | 0.165 | 0.107 |
| pinky | 0.295 | 0.206 | 0.117 | 0.093 |
| thumb | 0.251 | 0.196 | — | 0.158 |

At the 180 mm default: index MC 67.3, proximal 47.7, middle 25.7, distal 17.5 mm. Sanity checks against verified sources: middle-finger phalange sum (0.555·HL) > ring (0.531) > index (0.505) > pinky (0.416) — anatomically sensible ordering; DIP:PIP coupling 0.67 is consistent with Bain's functional DIP/PIP ratio (~0.64–0.74, §2.5).

### 2.3 Population surveys (gender / ethnic / age variation)

- **Jee S, Yun MH.** *An anthropometric survey of Korean hand and hand shape types.* International Journal of Industrial Ergonomics 53:10–18, 2016. doi:[10.1016/j.ergon.2015.10.004](https://doi.org/10.1016/j.ergon.2015.10.004) (verified). Korean hand dimensions + hand-shape typology. (Full text paywalled; numbers not extracted.)
- **Zare A, Jahangiri M, Seif M, Choobineh A, Tahernejad S.** *Hand anthropometric survey of Iranian healthcare workers.* Human Factors and Ergonomics in Manufacturing 33(4):338–354, 2023. doi:[10.1002/hfm.20994](https://doi.org/10.1002/hfm.20994) (verified). 540 workers (270 M / 270 F), **33 hand dimensions**, six ethnic groups, 2D imaging + traditional methods; data classified by gender and ethnicity. Direct evidence that hand dimensions vary measurably across ethnic groups — relevant if presets are ever gender/region-keyed.
- **Zare A, Jahangiri M, Seif M, Choobineh A.** *Anthropometric survey of dynamic hand dimensions: A pilot study.* Measurement 240:115554, 2024. doi:[10.1016/j.measurement.2024.115554](https://doi.org/10.1016/j.measurement.2024.115554) (verified). Hand dimensions *during activity* — the closest thing to "typing-pose anthropometry" in the survey literature.
- **Hsiao H, Whitestone JJ, Kau T-Y, Hildreth B.** *Firefighter hand anthropometry and structural glove sizing: A new perspective.* Human Factors 57(8):1359–1377, 2015. doi:[10.1177/0018720815594933](https://doi.org/10.1177/0018720815594933) (verified). Applied hand anthropometry → sizing system; good precedent for percentile-based preset design.
- **Pheasant S.** *Bodyspace: Anthropometry, Ergonomics and the Design of Work*, 3rd ed., ch. 7 "Hands and handles". doi:[10.1201/9781482272420-7](https://doi.org/10.1201/9781482272420-7) (chapter verified). The standard UK anthropometry reference; hand-dimension tables for design.
- **NIOSH:** CDC/NIOSH publishes anthropometric data, but its public datasets are head/face (respirator digital headforms — e.g. https://stacks.cdc.gov/view/cdc/223510); no public NIOSH *hand* survey was found. The ticket's "NIOSH-type surveys" expectation is best met by ANSUR II + the Hsiao/Zare papers above.
- **Human Solutions (GM/automotive), CAESAR:** commercial/proprietary. CAESAR is 3D full-body scans (purchase); hands are not in its published measurement set. Not options for a free configurator.

### 2.4 Bone-length literature (radiographic)

- **Singh S, Wong K, Zafiropoulos G.** *A retrospective radiographic study of metacarpal and phalangeal length proportions: Testing the golden ratio, Fibonacci, and Lucas models.* Cureus 18(10):e118834, 2026. doi:[10.7759/cureus.118834](https://doi.org/10.7759/cureus.118834) (verified). 413 hands / 315 patients (353 adult 19–95 y, 60 paediatric), PA radiographs measured to 0.1 mm. **Finds no consistent universal bone-length ratios** (golden/Fibonacci/Lucas all rejected). Implication for the configurator: fixed proportional models (thetypincat's hardcoded fractions included) are approximations; real segment lengths vary per individual even at fixed hand length. Cites Hamilton & Dunsmuir's observed ≈1:1.3:2.3 distal:middle:proximal phalanx pattern as prior literature.

### 2.5 Joint range-of-motion sources — functional vs maximal

Two distinct kinds of ROM exist in the literature, and a configurator should use each for a different purpose: **functional ROM** (angles actually used in daily tasks → good *comfort defaults*) and **maximal ROM** (physiological limit → good *hard clamp*).

**Wrist:**
- **Ryu JY, Cooney WP 3rd, Askew LJ, An KN, Chao EY.** *Functional ranges of motion of the wrist joint.* Journal of Hand Surgery (American Volume) 16:409–419, 1991. doi:[10.1016/0363-5023(91)90006-W](https://doi.org/10.1016/0363-5023(91)90006-W) (verified via Europe PMC). n = 40 (20 M / 20 F), biaxial electrogoniometer. **ADLs are achievable with 60° extension, 54° flexion, 40° ulnar deviation, 17° radial deviation**; most hand-placement tasks need only ~70% of maximal ROM (≈40° flexion, 40° extension, 40° combined radial+ulnar).
- **Youm Y, McMurthy RY, Flatt AE, Gillespie TE.** *Kinematics of the wrist. I. An experimental study of radial-ulnar deviation and flexion-extension.* Journal of Bone and Joint Surgery (American Volume) 60:423–431, 1978. doi:[10.2106/00004623-197860040-00001](https://doi.org/10.2106/00004623-197860040-00001) (verified via Crossref). Six fresh cadaver wrists + six normal volunteers, roentgenographic — the classic wrist-kinematics reference (axes, trajectories). Maximal-ROM table values live here and in clinical references **[not re-read from this host]**.
- **Ünver B, Gocen Z, Sen AK, Günal İ, Karatosun V.** *Normal ranges of ulnar and radial deviation with reference to ulnar variance.* Journal of International Medical Research 32(3):337–340, 2004. doi:[10.1177/147323000403200315](https://doi.org/10.1177/147323000403200315) (verified). 102 healthy subjects (204 wrists), goniometer; ulnar deviation is greater in ulna-minus wrists, radial deviation greater in ulna-minus/plus — i.e. **individual wrist deviation range varies with ulnar variance**, a caveat for any single "wrist ROM" default.

**Fingers:**
- **Bain GI, Polites N, Higgs B, Heptinstall RJ, McGrath AM.** *The functional range of motion of the finger joints.* Journal of Hand Surgery (European Volume) 40(4):406–411, 2015. doi:[10.1177/1753193414533754](https://doi.org/10.1177/1753193414533754) (verified). n = 10, Sollerman hand-function test, 20 ADL activities, electric goniometer. **Functional ROM (90% of activities): MCP 19°–71°, PIP 23°–87°, DIP 10°–64°** — i.e. only 48% / 59% / 60% of active motion is used in daily tasks. Ulnar digits have greater active and functional ROM. Directly relevant: thetypincat's defaults (MCP flex 90°, PIP 100°) are near *maximal*, not functional; a comfort-oriented configurator could default closer to the functional band.
- **Günal İ, Köse N, Erdoğan O, Göktürk E, Seber S.** *Normal range of motion of the joints of the upper extremity in male subjects, with special reference to side.* Journal of Bone and Joint Surgery (American Volume) 78:1401–1404, 1996. doi:[10.2106/00004623-199609000-00017](https://doi.org/10.2106/00004623-199609000-00017) (verified via Crossref reference list; values not re-read). Maximal upper-extremity ROM incl. side differences — a standard maximal-ROM citation.
- **AAOS.** *Joint Motion: Method of Measuring and Recording* (American Academy of Orthopaedic Surgeons) — the clinical-standard ROM reference (book; not independently verified here). Cited as the conventional source for maximal joint-angle norms.

**Takeaway:** verified functional numbers exist for wrist (Ryu) and fingers (Bain); maximal norms sit in paywalled/clinical references (Youm, Günal, AAOS). A configurator can ship functional defaults from verified sources and maximal clamps from AAOS/Youm with a "clinical norms" label.

---

## 3. Open hand models and skeletal datasets

| Model | Type | DOF / content | License | Where |
|---|---|---|---|---|
| **McFarland hand+wrist model** (McFarland DC, Binder-Markey BI, Nichols JA, Wohlman SJ, de Bruin M, Murray WM. *A musculoskeletal model of the hand and wrist capable of simulating functional tasks.* IEEE Trans Biomed Eng 70(5):1424–1435, 2023. doi:[10.1109/TBME.2022.3217722](https://doi.org/10.1109/TBME.2022.3217722); preprint bioRxiv 2021 doi:[10.1101/2021.12.28.474357](https://doi.org/10.1101/2021.12.28.474357)) | OpenSim dynamics | 22 rigid bodies, **23 DOF** (IP flex/ext ×5 digits; MCP flex/ext + ab/add ×4 fingers; thumb MCP + CMC; coupled ring/little CMC; wrist flex/ext + radial/ulnar), 43 Hill-type muscles; grip/pinch simulation | "ARMS model and tutorial" license per SimTK project page (custom; **check before reuse**) | SimTK: https://simtk.org/projects/arms_hand_model (1,570 downloads) |
| **AAH / NCams upper-limb model** | OpenSim kinematics | 32 body segments, 29 moving DOF, **per-bone geometry for all five digits** (MC/prox/mid/dist phalanx ×5×L/R, carpal bones); inverse-kinematics use; based on the ULB project; naming per Sobinov et al. 2020 (PLoS Comput Biol doi:[10.1371/journal.pcbi.1008350](https://doi.org/10.1371/journal.pcbi.1008350)) | **MIT** | https://github.com/nishbo/ms_arm_and_hand |
| **MANO** (Romero J, Tzionas D, Black MJ. *Embodied hands: modeling and capturing hands and bodies together.* ACM Trans Graphics 36(6):1–17, 2017. doi:[10.1145/3130800.3130883](https://doi.org/10.1145/3130800.3130883)) | Parametric surface hand mesh | Learned from ~1,000 high-res 3D scans of 31 subjects; pose+shape blendshapes; SMPL+H family | **Research-only** (registration + license agreement) — *not* compatible with Apache-2.0 bundling | https://mano.is.tue.mpg.de/ |
| **Rajagopal et al. 2016 full-body model** (IEEE TBME, doi:[10.1109/tbme.2016.2586891](https://doi.org/10.1109/tbme.2016.2586891)) | OpenSim full-body | Full-body bony geometry but lower-limb-focused musculature (37 DOF, 80 MTUs); **no articulated hand** | BSD-style (OpenSim) | opensim.org |
| **ULB project / MoBL-ARMS / wrist model** | OpenSim | Upper-limb lineage models referenced by AAH | varies (SimTK) | simtk.org/projects/ulb_project, /upexdyn, /wrist-model |

**Datasets:** CAESAR 3D body scans (commercial, hands not in the published measurement set); radiographic bone-length studies (e.g. Cureus 2026, §2.4); computer-vision hand-pose datasets (Obman, DexYCB, FP-HAB) are image/pose captures, not skeletal anthropometry. **No open, permissively-licensed dataset was found that provides both segment lengths and joint-centre positions for a parameterizable hand skeleton.** The closest reusable asset for kbmodel (Apache-2.0) is the **MIT-licensed AAH model** for per-bone topology, with Buchholz-1992-style regression *numbers* still needing the paywalled paper (§7.1).

---

## 4. Reach geometry: finger-only vs wrist rotation vs wrist slide

**The thetypincat hierarchy (ticket #2)** — for a key at offset (dx, dy) from the finger's home key:
1. **Finger-only**: inside the reach ellipse `(dy'/p)² + (dx'/u)² ≤ 1` (p = forward reach, u = sideways reach, R = MC + home reach).
2. **Wrist rotates**: outside the ellipse but inside the rotation-extended envelope `side' = side + R·sin(c·deviation)`; required rotation `θ = asin(need/R)`, radial or ulnar depending on side.
3. **Wrist slides**: beyond even that — hand translates by `d·(1 − 1/√e')`; slide counted as wrist travel. With the wrist "Anchored", such keys are unreachable.
Plus a board-induced pre-deviation (~14° pinky-ward on one-piece boards) that consumes ulnar range.

**What the literature says:**

- **Hand translation during real typing is real and measurable.** Baker NA, Cham R, Cidboy EH, Cook J, Redfern MS. *Kinematics of the fingers and hands during computer keyboard use.* Clinical Biomechanics 22(1):34–43, 2007. doi:[10.1016/j.clinbiomech.2006.08.008](https://doi.org/10.1016/j.clinbiomech.2006.08.008) (verified via Crossref + Europe PMC). n = 20 typists, 3D motion capture, normative MCP/PIP angles + velocities + accelerations during word processing. The paper **defines "hand/wrist displacement" as the translational movement of the entire hand to reposition for key strikes** and reports it as a first-class kinematic variable (significantly different L vs R side-to-side). This is direct empirical grounding for thetypincat's slide tier: typists do translate their hands, it is not a modeling fiction.
- **Reach envelopes are ellipsoidal/zoned.** Buchholz & Armstrong 1991 (§2.2) — ellipsoidal hand anthropometry; Yang M, Abdel-Malek K. *Human reach envelope and zone differentiation for ergonomic design.* Human Factors and Ergonomics in Manufacturing 18(6), 2008. doi:[10.1002/hfm.20135](https://doi.org/10.1002/hfm.20135) (verified in ticket #3) — reach-zone zoning methodology.
- **Wrist contribution is bounded by functional ROM.** Ryu 1991: only ~17° radial / 40° ulnar deviation is functionally needed for ADLs, and most tasks need ~70% of maximal ROM. A rotation-then-slide hierarchy respects this: rotation is cheap within ±20–30°, slide picks up the excess. thetypincat's ~14° board-induced pre-bend sits inside Ryu's functional ulnar band.
- **Workspace mapping is an active method area.** Scano A, Brambilla C, Müller H, Atzori M. *Mapping of the upper limb work-space: Benchmarking four wrist smoothness metrics.* Applied Sciences 12(24):12643, 2022. doi:[10.3390/app122412643](https://doi.org/10.3390/app122412643) (verified). If kbmodel later wants a continuous workspace/reachability field instead of thetypincat's discrete ellipse tiers, this is the methods reference.

**Assessment:** the rotation-first → slide-fallback hierarchy is a reasonable, ROM-consistent model, and Baker 2007 shows hand translation genuinely occurs during typing. **But no published study validates the specific three-tier classification (or the ~14° bend constant) against typing outcomes.** It is a well-grounded heuristic, not a validated model — label it as such (consistent with ticket #3's honesty constraint).

---

## 5. User-input modes for the configurator

| Mode | What the user does | Friction | Personalization | Source backing |
|---|---|---|---|---|
| **A. Presets** | Pick sex/size (or percentile) → hand length + breadth from ANSUR II anchors | None | Low (population-level) | ANSUR II percentiles (§2.1); Hsiao 2015 precedent |
| **B. Self-measurement** | Measure hand length (+ breadth) with a ruler/phone photo using an in-app protocol | Low–medium | Medium | ANSUR II measurement definitions (§2.1); glove-sizing reliability literature (§2.3); ISO 7250-1 measurement principles |
| **C. Single-dimension estimation** | Enter (or measure) hand length only → all segment lengths via Buchholz-style fractions | Very low | Medium | Buchholz et al. 1992 regressions (49–99% variance, §2.2); Rincón Becerra & García-Acosta 2020 ratio-scaling estimation (DYNA 87(215):146–155, doi:[10.15446/dyna.v87n215.87984](https://doi.org/10.15446/dyna.v87n215.87984), verified); thetypincat already works this way |
| **D. Expert/manual** | Edit every joint range / bone / wrist limit with range validation | High | Full | thetypincat parameter ranges (ticket #2); ROM sources (§2.5) for sane defaults/clamps |

**Recommended combination** (feeds the scope grilling):
1. **Default engine = C**: hand length (+ sex preset for hand breadth) → segment lengths via documented fractions; joint defaults from functional-ROM sources (Bain/Ryu) with maximal clamps (AAOS/Youm/Günal). This is thetypincat's UX but with *sourced* numbers.
2. **Presets = A**: ship 6 ANSUR-anchored presets (F/M × P5/P50/P95 hand length+breadth) as one-click starting points; a percentile slider interpolates the ANSUR curves.
3. **Optional refinement = B**: a two-measurement self-measurement flow (hand length wrist-crease→middle-tip; breadth over the MCP knuckles) with an in-app diagram; document the landmark definition precisely (see §7.7).
4. **Expert mode = D** behind an "advanced" toggle, with the thetypincat-style ranges as validation bounds.

Self-measurement reliability is supported by the glove-sizing literature (hand length/breadth are among the most repeatably measured hand dimensions; Hsiao 2015, Griffin et al. 2018 "Dimensions of the dynamic hand" Springer AISC doi:[10.1007/978-3-319-94601-6_6](https://doi.org/10.1007/978-3-319-94601-6_6), MDPI Technologies 13(12):560 2025 glove-construction review doi:[10.3390/technologies13120560](https://doi.org/10.3390/technologies13120560) **[last two verified via OpenAlex search hits, full texts not read]**).

---

## 6. Typing-specific anthropometry

- **Key pitch.** 1u = 19.05 mm (0.75 in) centre-to-centre is a *de facto* standard (MX-switch spacing, inherited from typewriter practice), not an ISO-specified dimension: the ISO 9995 series (*Information technology — Keyboard layouts for text and office systems*; Parts 1–4: general principles, alphanumeric section, Latin International layout, numeric section — verified via the standard's part structure) governs **layout and legends, not key pitch in mm**.
- **Empirical key-spacing study.** **Pereira A, Lee DL, Sadeeshkumar H, Laroche C, Odell D, Rempel DM.** *The effect of keyboard key spacing on typing speed, error, usability, and biomechanics: Part 1.* Human Factors 55(3):557–566, 2013. doi:[10.1177/0018720812465005](https://doi.org/10.1177/0018720812465005) (verified). 37 experienced typists **selected for large fingers** (middle-finger length ≥ 8.7 cm or finger breadth ≥ 2.3 cm) typed on five keyboards differing only in spacing (19×19, 18×19, 17×19, 16×19, 17×17 mm). **16×19 mm was significantly worse** for productivity and usability; the other four were statistically indistinguishable → supports the current 17–19 mm band (i.e. the 19.05 mm status quo) and shows going below ~17 mm hurts, *especially for users with large fingers*. A rare direct hand-anthropometry × keyboard-design result.
- **Typing kinematics.** Baker et al. 2007 (§4) gives normative MCP/PIP joint angles, velocities and hand/wrist displacement during real typing — the best published empirical anchor for "what a typing hand actually does".
- **Large-scale finger usage.** Dhakal V, Feit AM, Kristensson PO. *Observations on typing from 136 million keystrokes.* CHI 2018. doi:[10.1145/3173574.3174220](https://doi.org/10.1145/3173574.3174220) (verified in ticket #3) — finger/hand movement statistics at corpus scale.
- **Gap:** no published study was found that *scores keyboard reach against hand anthropometry* (i.e. predicts travel/strain from measured hand dimensions). thetypincat's reach model fills this space heuristically. That is an opportunity (kbmodel could publish a validation study) and a risk (its numbers have no external anchor yet).

---

## 7. Gaps and recommendations for the scope grilling ([#6](https://github.com/AndrewSlawinski/kbmodel/issues/6))

1. **Buchholz 1992 tables are the single most important gap.** The segment-length fractions thetypincat ships are attributed to it but could not be verified from this host (paywalled; sample size also unknown). Either obtain the paper (Taylor & Francis, Ergonomics 35(3)) or derive fractions from open radiographic data + soft-tissue corrections, before marketing "Buchholz proportions" as a feature.
2. **No open, permissively-licensed full hand-skeleton dataset** (segment lengths + joint centres) exists. AAH (MIT) gives per-bone topology; MANO is research-only; McFarland's SimTK license needs checking. kbmodel should plan to ship its *own* parameter tables with citations, not a vendored model.
3. **ANSUR II is a 2012 US-military sample** — fine as a documented preset anchor, but label it; civilian/age/ethnic variation is real (Zare 2023: six ethnic groups differ; Cureus 2026: ages 19–95). No verified source quantifies age-related hand-size change — flag if the configurator ever exposes an age input.
4. **Functional vs maximal ROM must be separated in the UI.** Verified functional defaults exist (Bain MCP 19–71°/PIP 23–87°/DIP 10–64°; Ryu ext 60°/flex 54°/uln 40°/rad 17°); maximal clamps come from clinical references (AAOS/Youm/Günal). thetypincat's defaults are near-maximal; a "comfort" preset should default closer to functional.
5. **Effort weights (1.0/1.0/1.2/1.5) remain unsourced** (ticket #3). Keep them adjustable, label heuristic.
6. **Typing-specific anthropometry is thin** — only Pereira 2013 and Baker 2007 directly connect hand dimensions/kinematics to keyboards. A configurator that claims "validated for typing" would overclaim; "grounded in hand anthropometry + typing kinematics literature" is defensible.
7. **Hand-length definition mismatch.** thetypincat measures "wrist crease → middle-fingertip"; ANSUR II uses "wrist stylion → middle-fingertip". These differ by several mm. Pick one definition, document it in-app, and calibrate presets against the same landmark (or apply a fixed offset).
8. **Percentile anchors ready to ship** (ANSUR II, right hand, cm → mm): F P5/P50/P95 hand length 165/180/199, breadth 72/78/85; M P5/P50/P95 hand length 177/193/210, breadth 81/88/96. These six–eight numbers are enough for a credible preset system today.

---

## 8. Sources

All resolved against Crossref / OpenAlex / Europe PMC / publisher / issuing body on 2026-12-23.

**Anthropometric surveys & hand dimensions:**
- Gordon et al. 2014, ANSUR II TR NATICK/TR-15/007 (PDF read directly; DTIC ADA611869) · Buchholz, Armstrong & Goldstein 1992, *Ergonomics* 35(3):261–273, doi:10.1080/00140139208967812 (abstract via Europe PMC PMID 1572336; full text paywalled) · Buchholz & Armstrong 1991, *Hum Factors* 33(4):429–441, doi:10.1177/001872089103300405 · Jee & Yun 2016, *Int J Ind Ergon* 53:10–18, doi:10.1016/j.ergon.2015.10.004 · Zare et al. 2023, *HFESM* 33(4):338–354, doi:10.1002/hfm.20994 · Zare et al. 2024, *Measurement* 240:115554, doi:10.1016/j.measurement.2024.115554 · Hsiao et al. 2015, *Hum Factors* 57(8):1359–1377, doi:10.1177/0018720815594933 · Pheasant, *Bodyspace* 3rd ed., ch. 7, doi:10.1201/9781482272420-7 · Singh, Wong & Zafiropoulos 2026, *Cureus* 18(10):e118834, doi:10.7759/cureus.118834 · Rincón Becerra & García-Acosta 2020, *DYNA* 87(215):146–155, doi:10.15446/dyna.v87n215.87984.

**Joint ROM:**
- Ryu, Cooney, Askew, An & Chao 1991, *J Hand Surg Am* 16:409–419, doi:10.1016/0363-5023(91)90006-W · Youm, McMurthy, Flatt & Gillespie 1978, *J Bone Joint Surg Am* 60:423–431, doi:10.2106/00004623-197860040-00001 · Bain, Polites, Higgs, Heptinstall & McGrath 2015, *J Hand Surg Eur Vol* 40(4):406–411, doi:10.1177/1753193414533754 · Günal et al. 1996, *J Bone Joint Surg Am* 78:1401–1404, doi:10.2106/00004623-199609000-00017 · Ünver, Gocen, Sen, Günal & Karatosun 2004, *J Int Med Res* 32(3):337–340, doi:10.1177/147323000403200315 · AAOS, *Joint Motion: Method of Measuring and Recording* (clinical reference; book).

**Open models & datasets:**
- McFarland et al. 2023, *IEEE Trans Biomed Eng* 70(5):1424–1435, doi:10.1109/TBME.2022.3217722 (preprint doi:10.1101/2021.12.28.474357; SimTK arms_hand_model) · AAH/NCams model, github.com/nishbo/ms_arm_and_hand (MIT) · Romero, Tzionas & Black 2017, *ACM TOG* 36(6):1–17, doi:10.1145/3130800.3130883 (MANO; research-only license) · Rajagopal et al. 2016, *IEEE Trans Biomed Eng*, doi:10.1109/tbme.2016.2586891 (no articulated hand) · Sobinov et al. 2020, *PLoS Comput Biol*, doi:10.1371/journal.pcbi.1008350 (AAH naming basis) · ULB project / MoBL-ARMS / wrist model (SimTK).

**Reach geometry & typing:**
- Baker, Cham, Cidboy, Cook & Redfern 2007, *Clin Biomech* 22(1):34–43, doi:10.1016/j.clinbiomech.2006.08.008 · Yang & Abdel-Malek 2008, *HFEM*, doi:10.1002/hfm.20135 · Scano, Brambilla, Müller & Atzori 2022, *Applied Sciences* 12(24):12643, doi:10.3390/app122412643 · Pereira, Lee, Sadeeshkumar, Laroche, Odell & Rempel 2013, *Hum Factors* 55(3):557–566, doi:10.1177/0018720812465005 · Dhakal, Feit & Kristensson 2018, *CHI*, doi:10.1145/3173574.3174220 · ISO 9995 series (layout standard; part structure verified; does not specify mm key pitch).

**Glove-sizing / measurement-method (secondary):**
- Griffin, Kim, Carufel, Sokolowski & Lee 2018, "Dimensions of the dynamic hand", Springer AISC, doi:10.1007/978-3-319-94601-6_6 · MDPI *Technologies* 13(12):560, 2025, doi:10.3390/technologies13120560 (glove-construction review).

**Prior kbmodel research (this repo):** thetypincat-model.md (ticket #2, branch `research/thetypincat-model`) · ergonomics-metrics-survey.md (ticket #3, branch `research/ergonomics-metrics-survey`).
