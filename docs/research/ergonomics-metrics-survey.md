# Survey: validated typing-ergonomics metrics and models beyond n-grams

Research ticket: [Survey validated typing-ergonomics metrics and models beyond n-grams](https://github.com/AndrewSlawinski/kbmodel/issues/3) — researched 2026-12-23.
Feeds: [Decide kbmodel's ergonomics model scope](https://github.com/AndrewSlawinski/kbmodel/issues/4).
Builds on: [What thetypincat's layout & hand models actually compute](thetypincat-model.md) (ticket #2).

**Method & provenance.** Every citation below was resolved against a primary record (Crossref, OpenAlex, DOI, or the publisher/standards body) on 2026-12-23; DOIs are given so each can be re-checked. "Validated" is used strictly: *strong* = meta-analysis / systematic review / Cochrane or a replicated lab result; *moderate* = single lab study or observational risk-index validation; *heuristic* = community/engineering practice without a primary outcome study. kbmodel's own metric set was read from `kbmodel-core/src/stats/predicates.rs` and the upstream Oxeylyzer README.

---

## 1. What kbmodel already computes (the n-gram layer)

kbmodel is a fork of [Oxeylyzer](https://github.com/o-x-e-y/oxeylyzer) (Rust core + Tauri GUI). Its statistics are pure folds over the keystroke stream using **layout + corpus only** — no geometry, no timing, no physiology. From `predicates.rs` and the Oxeylyzer docs:

| Metric family | Examples in code | What it captures |
|---|---|---|
| Same-finger | `SF`, `SF_JUMP` (bad SFB), `SF_SLIDE` | consecutive keys on one finger |
| Skipgrams | dSFB + variants up to 3 chars between | same/distant-finger jumps across gaps |
| Rolls | `IN`, `OUT`, `UP`, `DOWN`, `LEFT/RIGHT roll` | same-hand sequential flow ("fastest pattern") |
| Redirects | `REDIRECT` (+ bad variant) | same-hand direction change |
| Scissor | `SCISSOR` | adjacent keys jumping two rows |
| Alternation | `ALTERNATE`, alternation-sfs | hand switches; same-finger skipgram case |
| Misc | `REPEAT`, `ROW_SKIP`, `LS` (lateral stretch), per-finger counts, row counts, **max-finger-use** soft cap, **fspeed** (SFB/dSFB weighted sum "accounting for distance and finger strength"), heatmap | load balancing, lateral reach |

Two of these are worth flagging for the scope decision: **fspeed** already tries to fold *distance and finger strength* into a score, and **max-finger-use** is a load-balancing cap. Both are *heuristics* (Oxeylyzer community weights, `Dsfb ratio` 0.11 etc.) with no primary outcome study behind them. The n-gram layer's scientific footing is real but indirect (see §3.A).

---

## 2. The question, restated

Ticket #2 established the thetypincat metric set: **fingertip travel** (straight-line mm), **effort-weighted travel** (index 1.0 / middle 1.0 / ring 1.2 / pinky 1.5), **wrist turn** (degrees), **wrist slide** (mm), **wrist-using share**, **same-finger**, **alternation**, **home-row share**, **travel by finger** — all from a 2D planar per-finger skeleton (Buchholz et al. 1992 bone proportions), an elliptical reach envelope, wrist-rotates-then-slides classification, and per-key mm positions for 15 board shapes (no tenting).

This survey asks: **what does the peer-reviewed literature validate *beyond* that set, and what does thetypincat lack?** The answer organises into six axes (§3), then collapses into a candidate taxonomy with implementation flags (§4).

---

## 3. What the literature validates, by axis

### A. Sequence / n-gram strain — the layer kbmodel owns

The n-gram approach has genuine scientific grounding, not just community lore:

- **Bigram frequency data has a canonical source.** Jones & Mewhort, *Behavior Research Methods, Instruments & Computers* 2004, "Case-sensitive letter and bigram frequency counts from large-scale English corpora", doi:[10.3758/bf03195586](https://doi.org/10.3758/bf03195586) — the large-scale English letter/bigram counts that layout optimizers consume.
- **Linguistic processing drives finger selection.** Scaltritti, Arfé & Torrance, *Cognition* 2016, "Typing pictures: Linguistic processing cascades into finger movements", doi:[10.1016/j.cognition.2016.07.006](https://doi.org/10.1016/j.cognition.2016.07.006) — word-level language effects cascade down to which finger moves, justifying corpus-driven (not just letter-frequency-driven) scoring.
- **Transition/alternation costs are modelled and fitted.** Zhai, Hunter & Smith, UIST 2004, "The metropolis keyboard", doi:[10.1145/354401.354424](https://doi.org/10.1145/354401.354424) — an information-theoretic + physics-based cost (finger movement, key transition) optimised against typing data. This is the closest validated ancestor of "same-finger / alternation hurts".
- **Non-conventional layouts are being measured empirically.** Dizon et al., ACM ICCAI 2026, "Key to Key: Empirical Analysis of Finger and Hand Transitions in Non-Conventional Keyboard Layouts", doi:[10.1145/3821244.3821370](https://doi.org/10.1145/3821244.3821370) — keypress logs with hand/finger annotations; analyses **hand–finger transition frequencies, distribution balance, and error-proneness**. Direct evidence that transition-balance metrics predict errors on alternative layouts.
- **n-grams optimise *comfort*, not just speed.** Klein, *International Journal of Human-Computer Interaction* 2026, "Optimizing Comfortable Keyboard Layouts Using Human Typing Preferences and Language-Dependent n-Grams: The Engram Study", doi:[10.1080/10447318.2026.2665409](https://doi.org/10.1080/10447318.2026.2665409) (tool: [binarybottle/engram-2021](https://github.com/binarybottle/engram-2021), ★304) — crowdsourced preference data showed **typing speed is a poor proxy for comfort**, and derived comfort objectives scored from language-dependent n-grams. Validates kbmodel's n-gram substrate for a *comfort* axis, and warns that speed alone is not the target.

**Validation status:** moderate-to-strong for the *substrate* (bigram data, linguistic→finger coupling, transition-cost fitting); the *specific* Oxeylyzer weights (fspeed, dsfb ratio, scissor exclusions) remain **heuristic**.

### B. Geometric reach / travel — the thetypincat layer

- **Distance→time is law-like.** Fitts, *Journal of Experimental Psychology* 1954, "The information capacity of the human motor system in controlling the amplitude of movement", doi:[10.1037/h0055392](https://doi.org/10.1037/h0055392); applied to pointing by Gillan, Holden, Adam & Rudisill, CHI 1990, doi:[10.1145/97243.97278](https://doi.org/10.1145/97243.97278) and *Interacting with Computers* 1992, doi:[10.1016/0953-5438(92)90018-b](https://doi.org/10.1016/0953-5438(92)90018-b); extended to 2D tasks by MacKenzie & Buxton, CHI 1992, doi:[10.1145/142750.142794](https://doi.org/10.1145/142750.142794). Key *size* also matters: Sears, Revis & Swatski, *Behaviour & Information Technology* 1993, doi:[10.1080/01449299308924362](https://doi.org/10.1080/01449299308924362).
- **Anthropometry is standardised.** Buchholz & Armstrong, *Human Factors* 1991, "An ellipsoidal representation of human hand anthropometry", doi:[10.1177/001872089103300405](https://doi.org/10.1177/001872089103300405) (the reach-ellipse idea); Buchholz, Armstrong & Goldstein, *Ergonomics* 1992, doi:[10.1080/00140139208967812](https://doi.org/10.1080/00140139208967812) (bone proportions). Reach-envelope zoning: Yang & Abdel-Malek, *Human Factors and Ergonomics in Manufacturing* 2008, doi:[10.1002/hfm.20135](https://doi.org/10.1002/hfm.20135).
- **Finger/hand movement is measurable at scale.** Dhakal, Feit & Kristensson, CHI 2018, "Observations on Typing from 136 Million Keystrokes", doi:[10.1145/3173574.3174220](https://doi.org/10.1145/3173574.3174220); Jiang, Li & Jokinen, CHI 2020, "How We Type: Eye and Finger Movement Strategies in Mobile Typing", doi:[10.1145/3313831.3376711](https://doi.org/10.1145/3313831.3376711); finger identification on keyboards: Masson et al., UIST 2018, "WhichFingers", doi:[10.1145/3126594.3126619](https://doi.org/10.1145/3126594.3126619).

**Validation status:** the *geometric primitives* (distance, reach envelope, anthropometry) are well-founded; thetypincat's *specific travel metrics* are **proxies** — no primary study validates "fingertip travel in mm" or the effort weights (1.0/1.0/1.2/1.5) against a speed, error, or injury outcome. The effort weights are site defaults.

### C. Wrist posture & physiological risk — what thetypincat lacks most

This is the axis where the literature adds the most and thetypincat has least:

- **Wrist angle is a dose-responsive exposure to a CTS mechanism.** Rempel, Keir & Bach, *Journal of Orthopaedic Research* 2008, "Effect of wrist posture on carpal tunnel pressure while typing", doi:[10.1002/jor.20599](https://doi.org/10.1002/jor.20599) — during real typing, wrist flexion/extension (p=0.01) and radial/ulnar deviation (p=0.03) **independently** alter intracarpal pressure; extension/radial deviation raise it, and typing activity itself elevates pressure (p=0.001). Lowest-pressure wrist position: Weiss, Gordon, Bloom & So, *JBJS* 1995, doi:[10.2106/00004623-199511000-00008](https://doi.org/10.2106/00004623-199511000-00008); finger posture modulates it: Keir, Bach & Rempel, *Journal of Hand Surgery* 1998, doi:[10.1016/s0363-5023(98)80007-5](https://doi.org/10.1016/s0363-5023(98)80007-5).
- **Occupational typing changes nerve tissue.** Shafer-Crane et al., *American Journal of Physical Medicine & Rehabilitation* 2005, "Effect of Occupational Keyboard Typing on MRI of the Median Nerve", doi:[10.1097/01.phm.0000156897.44954.e2](https://doi.org/10.1097/01.phm.0000156897.44954.e2).
- **Keying force ↔ symptoms.** Feuerstein, Armstrong, Hickey & Lincoln, *Journal of Occupational & Environmental Medicine* 1997, "Computer Keyboard Force and Upper Extremity Symptoms", doi:[10.1097/00043764-199712000-00008](https://doi.org/10.1097/00043764-199712000-00008) — workers with more severe UES symptoms show **higher keyforce**; humane-keyboard design: Hargreaves, Rempel, Halpern et al., CHI 1992, "Toward a more humane keyboard", doi:[10.1145/142750.142832](https://doi.org/10.1145/142750.142832).
- **Validated risk indices exist (for industrial tasks).** *Strain Index*: Moore & Garg, *AIHAJ* 1995, doi:[10.1080/15428119591016863](https://doi.org/10.1080/15428119591016863); revised: Garg, Moore & Kapellusch, *Ergonomics* 2017, doi:[10.1080/00140139.2016.1237678](https://doi.org/10.1080/00140139.2016.1237678); predictive validity: Moore, Rucker & Knox, *AIHAJ* 2001, doi:[10.1080/15298660108984626](https://doi.org/10.1080/15298660108984626). *ACGIH Hand Activity Level TLV*: cross-sectional assessment Franzblau, Armstrong & Werner, *Journal of Occupational Rehabilitation* 2005, doi:[10.1007/s10926-005-0874-z](https://doi.org/10.1007/s10926-005-0874-z); exposure–response Kapellusch, Gerr & Mallo, *Scandinavian Journal of Work, Environment & Health* 2015, doi:[10.5271/sjweh.3456](https://doi.org/10.5271/sjweh.3456); reliability Spielholz, Bao & Howard, *JOEM* 2008, doi:[10.1080/15459620801922211](https://doi.org/10.1080/15459620801922211).
- **Honest caveat on the disease link.** Thomsen, Gerr & Atroshi, *BMC Musculoskeletal Disorders* 2008, "Carpal tunnel syndrome and the use of computer mouse and keyboard: A systematic review", doi:[10.1186/1471-2474-9-134](https://doi.org/10.1186/1471-2474-9-134) — all eight epidemiological studies had imprecise exposure/outcome assessment, low power or bias; the computer-work→CTS association is **not firmly established**. So risk metrics should ship as *exposure proxies*, never as disease predictions. Cochrane on ergonomic treatment of CTS: O'Connor, Page & Marshall 2012, doi:[10.1002/14651858.cd009600](https://doi.org/10.1002/14651858.cd009600). NIOSH practitioner report on alternative keyboards: [1997](https://doi.org/10.26616/nioshpub97148).

**Validation status:** strong for "wrist posture ↔ intracarpal pressure" and for the risk *indices*; the index→keyboard-layout mapping is an **extrapolation** (they were built for industrial hand tasks, with force and duration inputs typing rarely supplies).

### D. Form factor — split, tenting, tilt, ortho, thumb clusters

- **Tenting/split/slope change posture — meta-analytic evidence.** Baker & Hale, *American Journal of Occupational Therapy* 2006, "The Effect of Three Alternative Keyboard Designs on Forearm Pronation, Wrist Extension, and Ulnar Deviation: A Meta-Analysis", doi:[10.5014/ajot.60.1.40](https://doi.org/10.5014/ajot.60.1.40) — pooled six studies; **adjustable open-tented (AT) had a large effect on pronation**, with effects for adjustable slope and split fixed-angle. This is the strongest single justification for a form-factor axis (and for tenting, which thetypincat does not model).
- **Design comparisons move wrist/forearm posture.** Rempel, Barr & Brafman, *Applied Ergonomics* 2006, "The effect of six keyboard designs on wrist and forearm postures", doi:[10.1016/j.apergo.2006.05.001](https://doi.org/10.1016/j.apergo.2006.05.001); Marklin, Simoneau & Monro, *Human Factors* 1999, split + vertically inclined keyboard, doi:[10.1518/001872099779656770](https://doi.org/10.1518/001872099779656770); Simoneau, Marklin & Monro, *Human Factors* 1999, conventional keyboards, doi:[10.1518/001872099779610978](https://doi.org/10.1518/001872099779610978); Honan, Serina & Tal, HFES 1995, standard vs split, doi:[10.1177/154193129503900515](https://doi.org/10.1177/154193129503900515); Szeto & Ng, *Journal of Occupational Rehabilitation* 2000, alternative keyboard posture/muscle activity, doi:[10.1023/a:1026662302131](https://doi.org/10.1023/a:1026662302131); Tittiranonda, Rempel, Armstrong & Burastero, *AIHAJ* 1999, adjustable keyboard, doi:[10.1202/0002-8894(1999)060<0340:wuoaak>2.0.co;2](https://doi.org/10.1202/0002-8894(1999)060<0340:wuoaak>2.0.co;2); McLoone & Jacobson, *Work* 2010, fixed-split ergonomic keyboard, doi:[10.3233/wor-2010-1109](https://doi.org/10.3233/wor-2010-1109); keyboard setup × anthropometry: Marklin, Simoneau & Hoffman, HFES 1998, doi:[10.1177/154193129804201208](https://doi.org/10.1177/154193129804201208); arm support: Cook, Burgess-Limerick & Papalia, *Applied Ergonomics* 2004, doi:[10.1016/j.apergo.2003.12.005](https://doi.org/10.1016/j.apergo.2003.12.005); initial wrist posture × height/slope: Woldstad & Jedriewski 1993, doi:[10.1201/9781482272413-36](https://doi.org/10.1201/9781482272413-36).
- **Thumb clusters / one-handed input.** Trudeau, Catalano, Jindrich & Dennerlein, *PLoS ONE* 2013, tablet keyboard configuration → thumb performance/discomfort, doi:[10.1371/journal.pone.0067525](https://doi.org/10.1371/journal.pone.0067525); Trudeau, Asakawa, Jindrich & Dennerlein, *Applied Ergonomics* 2016, two-handed grip → thumb motor performance, doi:[10.1016/j.apergo.2015.06.025](https://doi.org/10.1016/j.apergo.2015.06.025); Lee, Kim & Oakley, CHI 2021, "FingerText" (wearable/one-handed), doi:[10.1145/3411764.3445106](https://doi.org/10.1145/3411764.3445106); Brams, Getschmann & Hornecker 2023, "TouchBoard: Reimagining the Ergonomic Keyboard", doi:[10.31219/osf.io/e58mj](https://doi.org/10.31219/osf.io/e58mj) (preprint).
- **Hardware/switch level.** Choi, Park & Choi, *Applied Sciences* 2026, sEMG-based ergonomic assessment of mechanical keyboard switches, doi:[10.3390/app162110546](https://doi.org/10.3390/app162110546).
- **Standards.** ISO 9995 series, *Information technology — Keyboard layouts for text and office systems* (e.g. [BSI mirror](https://standards.iteh.ai/catalog/standards/iso/)) governs key layout/legend; relevant as the provenance for "standard" key positions.

**Validation status:** moderate-strong for "form factor changes wrist/forearm posture" (meta-analysis + replicated lab studies). Linking a specific board shape to a *scored* outcome is still inferential.

### E. Temporal / performance prediction — the most validated layer

- **Keystroke-time baselines.** Card, Moran & Newell, *The Psychology of Human-Computer Interaction*, 1983 (keystroke-level model). KLM's keystroke operator **K** is calibrated from one-minute typing tests: ~0.08 s (135 wpm) to ~1.20 s (unfamiliar), with H=0.4 s, M=1.35 s. Layout changes shift K — the hook for a speed axis.
- **Text-entry metrics are standardised.** Soukoreff & MacKenzie, CHI 2003, "Metrics for text entry research", doi:[10.1145/642611.642632](https://doi.org/10.1145/642611.642632); *IJHCS* 2004, "Towards a standard for pointing device evaluation…", doi:[10.1016/j.ijhcs.2004.09.001](https://doi.org/10.1016/j.ijhcs.2004.09.001); theoretical speed bounds: Soukoreff & MacKenzie, *Behaviour & IT* 1995, doi:[10.1080/01449299508914656](https://doi.org/10.1080/01449299508914656).
- **Learning is modelled and predicted.** Jokinen, Sarcar & Oulasvirta, CHI 2017, "Modelling Learning of New Keyboard Layouts", doi:[10.1145/3025453.3025580](https://doi.org/10.1145/3025453.3025580) (visual-search learning model, complements motor models); Simou & Komninos, ACM EICS 2026, "Predictive Models of Typing Performance in Novel Keyboards", doi:[10.1145/3807968.3816000](https://doi.org/10.1145/3807968.3816000) (logistic beats power learning curves); RCT: Jiang, Jokinen & Oulasvirta, *Computers in Human Behavior* 2021, doi:[10.1016/j.chb.2021.106992](https://doi.org/10.1016/j.chb.2021.106992); skill acquisition/maintenance: Maguire 2000, PhD thesis, Univ. of Surrey; typing-skill measurement in writing research: Van Waes, Leijten & Roeser, *Journal of Writing Research* 2021, doi:[10.17239/jowr-2021.13.01.04](https://doi.org/10.17239/jowr-2021.13.01.04).
- **Skilled typing is keyboard-specific.** Crump & Logan, *Psychonomic Bulletin & Review* 2010, "Warning: This keyboard will deconstruct — the role of the keyboard in skilled typewriting", doi:[10.3758/pbr.17.3.394](https://doi.org/10.3758/pbr.17.3.394) (instance theory: motor chunks are layout-bound — why layout transfer costs time).
- **Rhythm/temporal structure.** Welford, *Fundamentals of Skill*, 1968 (typing as a skilled task; inter-key timing); keyboard typing entrains neural oscillations: Duprez et al., *Journal of Cognitive Neuroscience* 2021, doi:[10.1162/jocn_a_01692](https://doi.org/10.1162/jocn_a_01692).

**Validation status:** strong. This is the axis with real predictive models and standardised outcome measures — and the one thetypincat entirely omits.

### F. Comfort / preference — emerging, and a warning

Klein 2026 (§3.A) is the anchor: **speed is a poor proxy for comfort**, and comfort is separately optimisable from n-grams + crowdsourced preference. Comfort/discomfort also appears as an outcome in Thom-Santelli & Hedge, HFES 2005 (multitouch keyboard: posture, performance, comfort), doi:[10.1177/154193120504900503](https://doi.org/10.1177/154193120504900503), and Trudeau 2013 (thumb discomfort). thetypincat has a "comfort factor" parameter but no validated comfort model.

---

## 4. What thetypincat has, and what it lacks

**Has (and kbmodel could reuse as a spec):** fingertip travel, effort-weighted travel, wrist turn, wrist slide, wrist-using share, same-finger, alternation, home-row share, per-finger travel — all from a documented 2D planar hand model (see ticket #2 doc).

**Lacks — the gaps the literature fills:**

1. **No temporal/speed model.** Travel is a *work* metric with no prediction of typing *time*. The Fitts/KLM/text-entry-metrics layer (§3.E) predicts time and is the most validated thing in the literature.
2. **No learning/practice model.** Jokinen 2017 / Simou & Komninos 2026 / Maguire 2000 show performance evolves with practice; thetypincat is static ("layout matters less than practice" is an admission, not a model).
3. **No force/actuation model.** Effort is a static per-finger weight; Feuerstein 1997 and Hargreaves 1992 tie *keying force* to symptoms, and Choi 2026 measures switch-level ergonomics. The effort weights (1.0/1.0/1.2/1.5) are site defaults with no primary source.
4. **No tenting / no 3D.** Top-view plane only (the site concedes plan distances under-estimate sculpted boards). Baker & Hale 2006 is meta-analytic evidence that tenting specifically reduces pronation — a form-factor effect thetypincat cannot represent.
5. **No empirical validation.** None of thetypincat's metrics are tied to a measured speed, error, or physiological outcome. They are geometric proxies. The literature's validated anchors are CTP-vs-wrist-angle (Rempel 2008), force-vs-symptoms (Feuerstein 1997), posture-vs-design (Baker & Hale 2006), and speed-prediction models (§3.E).
6. **No risk/exposure framing.** Wrist turn is reported in degrees but not connected to the exposure→risk indices (Strain Index, ACGIH HAL) or the CTP dose-response.
7. **No comfort/preference axis.** Klein 2026 shows comfort is distinct from speed and optimisable; thetypincat optimises travel only.
8. **No error prediction.** Key to Key 2026 shows transition balance predicts error-proneness; thetypincat has no error model.
9. **No rhythm/temporal structure.** Welford / Crump & Logan / Duprez point to inter-key timing and chunking as part of skilled typing; thetypincat is position-only.

---

## 5. Candidate metric taxonomy for kbmodel

Flags: **(a)** validated in the literature · **(b)** computable from layout + corpus alone · **(c)** needs geometry/anthropometry · **(d)** Rust-friendly to implement. Validation key: **S**trong / **M**oderate / **H**euristic / **E**merging.

### Tier 0 — Sequence strain (ship today; kbmodel has it)

| Metric | Measures | a | b | c | d | Validation |
|---|---|---|---|---|---|---|
| Same-finger bigram/skipgram freq | one-finger load | ✓ | ✓ | — | ✓ (done) | M (transition-cost fitting; Key to Key 2026) |
| Roll / redirect / scissor / alternation | hand-flow topology | ✓ | ✓ | — | ✓ (done) | M/H (metropolis cost; Oxeylyzer weights H) |
| Max-finger-use cap | load balance | ✓ | ✓ | — | ✓ (done) | H |
| fspeed (distance+strength weighted) | composite strain | ✓ | ✓ | — | ✓ (done) | H (weights unsourced) |
| Home-row share | row distribution | ✓ | ✓ | — | ✓ (done) | H |

### Tier 1 — Geometric reach/travel (the thetypincat layer; needs key positions + hand model)

| Metric | Measures | a | b | c | d | Validation |
|---|---|---|---|---|---|---|
| Fingertip travel (mm) | path length | ✓ (as Fitts proxy) | — | ✓ | ✓ | M (Fitts underpins distance→time; metric itself unvalidated) |
| Effort-weighted travel | per-finger load | — | — | ✓ | ✓ | H (weights unsourced) |
| Wrist turn (degrees) | deviation exposure | ✓ (CTP dose-response) | — | ✓ | ✓ | S (Rempel 2008) |
| Wrist slide (mm) | hand translation | — | — | ✓ | ✓ | H |
| Reach classification (f/w/t/x) | reachability | ✓ (ellipse) | — | ✓ | ✓ | M (Buchholz envelope) |
| Per-finger travel | distribution | — | — | ✓ | ✓ | H |

### Tier 2 — Temporal / performance prediction (most validated; needs geometry + calibration)

| Metric | Measures | a | b | c | d | Validation |
|---|---|---|---|---|---|---|
| Predicted keying time (Fitts/KLM) | speed | ✓ | — | ✓ | ✓ | S (Fitts 1954; CMN 1983; Soukoreff & MacKenzie) |
| Learning curve / time-to-proficiency | adaptation | ✓ | — | ✓ | ✓ | S (Jokinen 2017; Simou & Komninos 2026) |
| Text-entry rate (WPM/TPM), error rate | outcome | ✓ | — | — | ✓ | S (Soukoreff & MacKenzie 2003/2004) |
| Visual-search time (novice) | search cost | ✓ | — | ✓ | ✓ | M (Jokinen 2017) |

### Tier 3 — Wrist-posture / RSI exposure (needs geometry ± duration; exposure proxies only)

| Metric | Measures | a | b | c | d | Validation |
|---|---|---|---|---|---|---|
| Wrist deviation/extension exposure (angle·time) | risk exposure | ✓ | — | ✓ | ✓ | S (Rempel 2008; Weiss 1995; Keir 1998) |
| Strain-Index-style composite | risk | ✓ | — | ✓ | ✓ | M (Moore & Garg 1995/2017; industrial-validated, layout mapping extrapolated) |
| ACGIH HAL (frequency × duty) | risk | ✓ | — | ✓ | ✓ | M (Franzblau 2005; Kapellusch 2015) |

*Caveat (Thomsen 2008):* ship these as **exposure proxies**, never disease predictions.

### Tier 4 — Comfort / preference (emerging)

| Metric | Measures | a | b | c | d | Validation |
|---|---|---|---|---|---|---|
| Comfort score (n-gram + preference) | comfort | ✓ | ✓ | — | ✓ | E (Klein 2026) |
| Discomfort report | comfort | ✓ | — | — | ✓ | M (Thom-Santelli 2005; Trudeau 2013) |

### Tier 5 — Hardware / force / form-factor (beyond layout+corpus; for the scope decision)

| Metric | Measures | a | b | c | d | Validation |
|---|---|---|---|---|---|---|
| Keying force | force exposure | ✓ | — | — | ✓ (hw data) | M (Feuerstein 1997; Hargreaves 1992) |
| Switch ergonomics (sEMG) | hardware | ✓ | — | — | ✓ (hw data) | M (Choi 2026) |
| Form factor (split/tenting/tilt/ortho/thumb) | posture | ✓ | — | ✓ | ✓ | S/M (Baker & Hale 2006 meta-analysis; Rempel 2006) |

**Rust-friendliness overall:** every tier is a pure fold or a small closed-form solver over the keystroke stream — O(keystrokes), tiny state, no GPU. Tiers 0–1 are essentially the thetypincat spec + kbmodel's existing predicates; Tier 2 adds a calibration table; Tier 3 adds duration/force inputs; Tier 5 needs hardware/form-factor data, not corpus.

---

## 6. Open-source implementations

| Project | Language | Notes |
|---|---|---|
| [o-x-e-y/oxeylyzer](https://github.com/o-x-e-y/oxeylyzer) | **Rust** core + Tauri GUI | kbmodel's upstream; n-gram analyzer/generator, ★172 |
| [AndrewSlawinski/kbmodel](https://github.com/AndrewSlawinski/kbmodel) | **Rust** | this fork; GUI-ready seams (`Analysis`, `Session`, `Job`, `RemapBackend`) |
| [o-x-e-y/oxeylyzer-2](https://github.com/o-x-e-y/oxeylyzer-2) | Rust | successor experiment, ★18 |
| [binarybottle/engram-2021](https://github.com/binarybottle/engram-2021) | Python/Jupyter | Engram comfort-optimised layouts, ★304 (Klein 2026) |
| [sysraccoon/keyboard-research-kit](https://github.com/sysraccoon/keyboard-research-kit) | **Rust** | layout-analysis tool collection, ★4 |
| [JeppeKlitgaard/Corpora](https://github.com/JeppeKlitgaard/Corpora) | — | corpus ingestion for layout analysis |
| KeyboardGenesis | (Zenodo [10.5281/zenodo.25417777](https://doi.org/10.5281/zenodo.25417777)) | "Physical Access Changes Simulated Keyboard Rankings" (2026) — reach/access simulation |

**Rust-friendly conclusion:** kbmodel/oxeylyzer are the only *Rust* ergonomics scorers found; the layout-optimisation literature (Engram, metropolis, GECCO 2023) is Python/Jupyter. Nothing in the validated-metrics literature needs to be pulled in as a dependency — the reusable assets are *formulas* (Fitts, KLM, reach ellipse, SI/HAL structure), all trivially reimplementable.

---

## 7. Implications for "Decide kbmodel's ergonomics model scope" (issue #4)

1. **The n-gram layer is defensible but incomplete.** It has real grounding (bigram data, linguistic→finger coupling, transition-cost fitting) but its weights are heuristic. Keep it as Tier 0; do not present its numbers as validated strain.
2. **Geometry (Tier 1) is the highest-value addition** and is exactly the thetypincat spec — reusable as a spec, Rust-portable, O(keystrokes). But label travel/effort metrics as *proxies*: no primary study validates them against an outcome.
3. **Wrist angle is the one geometric metric with strong physiological validation** (Rempel 2008 CTP dose-response). It deserves first-class status over raw travel — it is the metric with a mechanism.
4. **A temporal/speed axis (Tier 2) is the most validated layer and is missing** from both kbmodel and thetypincat. Fitts/KLM + a learning model would let kbmodel *predict* performance, not just describe it. This is the biggest scope expansion the literature supports.
5. **Form factor is meta-analytically justified** (Baker & Hale 2006: tenting reduces pronation) — supports making `KeyboardType`/tenting a first-class scoring input rather than a parse-only field. Tenting specifically needs 3D (thetypincat's top-view plane cannot represent it).
6. **Comfort is a distinct, emerging axis** (Klein 2026: speed ≠ comfort). Worth a forward-looking hook, but it needs user-preference data kbmodel does not have yet.
7. **Risk indices (Tier 3) should ship as exposure proxies with an explicit caveat** (Thomsen 2008: computer-work→CTS link not firmly established). Do not claim disease prediction.
8. **Force/hardware (Tier 5) is out of scope for layout+corpus** but is a clean future axis (Feuerstein 1997, Choi 2026); it needs hardware data, not corpus.
9. **Honesty constraint:** the validated→heuristic gradient is steep. The scope decision should separate *validated* (Fitts/KLM speed, CTP-vs-angle, form-factor posture) from *proxy* (travel, effort weights) from *heuristic* (Oxeylyzer weights) and say so in the UI.

---

## 8. Sources

Resolved against Crossref / OpenAlex / DOI / publisher on 2026-12-23.

**Sequence / n-grams:** Jones & Mewhort 2004 doi:10.3758/bf03195586 · Scaltritti et al. 2016 doi:10.1016/j.cognition.2016.07.006 · Zhai et al. 2004 doi:10.1145/354401.354424 · Dizon et al. 2026 doi:10.1145/3821244.3821370 · Klein 2026 doi:10.1080/10447318.2026.2665409 · Dell'Amico et al. 2009 doi:10.1016/j.cor.2009.01.018.

**Geometry / reach:** Fitts 1954 doi:10.1037/h0055392 · Gillan et al. 1990 doi:10.1145/97243.97278 · Gillan et al. 1992 doi:10.1016/0953-5438(92)90018-b · MacKenzie & Buxton 1992 doi:10.1145/142750.142794 · Sears et al. 1993 doi:10.1080/01449299308924362 · Buchholz & Armstrong 1991 doi:10.1177/001872089103300405 · Buchholz et al. 1992 doi:10.1080/00140139208967812 · Yang & Abdel-Malek 2008 doi:10.1002/hfm.20135 · Dhakal et al. 2018 doi:10.1145/3173574.3174220 · Jiang et al. 2020 doi:10.1145/3313831.3376711 · Masson et al. 2018 doi:10.1145/3126594.3126619.

**Wrist / RSI:** Rempel et al. 2008 doi:10.1002/jor.20599 · Weiss et al. 1995 doi:10.2106/00004623-199511000-00008 · Keir et al. 1998 doi:10.1016/s0363-5023(98)80007-5 · Shafer-Crane et al. 2005 doi:10.1097/01.phm.0000156897.44954.e2 · Feuerstein et al. 1997 doi:10.1097/00043764-199712000-00008 · Hargreaves et al. 1992 doi:10.1145/142750.142832 · Moore & Garg 1995 doi:10.1080/15428119591016863 · Garg et al. 2017 doi:10.1080/00140139.2016.1237678 · Moore et al. 2001 doi:10.1080/15298660108984626 · Franzblau et al. 2005 doi:10.1007/s10926-005-0874-z · Kapellusch et al. 2015 doi:10.5271/sjweh.3456 · Spielholz et al. 2008 doi:10.1080/15459620801922211 · Thomsen et al. 2008 doi:10.1186/1471-2474-9-134 · O'Connor et al. 2012 doi:10.1002/14651858.cd009600 · NIOSH 1997 doi:10.26616/nioshpub97148 · Hagberg et al. 1992 doi:10.5271/sjweh.1564.

**Form factor:** Baker & Hale 2006 doi:10.5014/ajot.60.1.40 · Rempel et al. 2006 doi:10.1016/j.apergo.2006.05.001 · Marklin et al. 1999 doi:10.1518/001872099779656770 · Simoneau et al. 1999 doi:10.1518/001872099779610978 · Honan et al. 1995 doi:10.1177/154193129503900515 · Szeto & Ng 2000 doi:10.1023/a:1026662302131 · Tittiranonda et al. 1999 doi:10.1202/0002-8894(1999)060<0340:wuoaak>2.0.co;2 · McLoone & Jacobson 2010 doi:10.3233/wor-2010-1109 · Marklin et al. 1998 doi:10.1177/154193129804201208 · Cook et al. 2004 doi:10.1016/j.apergo.2003.12.005 · Woldstad & Jedriewski 1993 doi:10.1201/9781482272413-36 · Thom-Santelli & Hedge 2005 doi:10.1177/154193120504900503.

**Thumb / one-handed:** Trudeau et al. 2013 doi:10.1371/journal.pone.0067525 · Trudeau et al. 2016 doi:10.1016/j.apergo.2015.06.025 · Lee et al. 2021 doi:10.1145/3411764.3445106 · Brams et al. 2023 doi:10.31219/osf.io/e58mj.

**Hardware:** Choi et al. 2026 doi:10.3390/app162110546.

**Temporal / prediction:** Card, Moran & Newell 1983 (book) · Soukoreff & MacKenzie 2003 doi:10.1145/642611.642632 · Soukoreff & MacKenzie 2004 doi:10.1016/j.ijhcs.2004.09.001 · Soukoreff & MacKenzie 1995 doi:10.1080/01449299508914656 · Jokinen et al. 2017 doi:10.1145/3025453.3025580 · Simou & Komninos 2026 doi:10.1145/3807968.3816000 · Jiang et al. 2021 doi:10.1016/j.chb.2021.106992 · Maguire 2000 (thesis, Surrey) · Van Waes et al. 2021 doi:10.17239/jowr-2021.13.01.04 · Crump & Logan 2010 doi:10.3758/pbr.17.3.394 · Welford 1968 (book) · Duprez et al. 2021 doi:10.1162/jocn_a_01692.

**Optimisation (context):** Dunlop & Levine 2012 doi:10.1145/2207676.2208659 · Khan & Deb 2023 doi:10.1145/3583133.3590580 · Smith et al. 2015 doi:10.1145/2702123.2702357 · Matias et al. 1996 doi:10.1207/s15327051hci1101_1 · Matias et al. 1993 doi:10.1145/169059.169097 · Puka et al. 2021 doi:10.3390/electronics10060663 · Schoenleben & Oulasvirta 2013 doi:10.1145/2493190.2493233 · Galbraith & Kay 2025 doi:10.1080/00076791.2025.2458052.

**Standards:** ISO 9995 series, *Keyboard layouts for text and office systems*.
