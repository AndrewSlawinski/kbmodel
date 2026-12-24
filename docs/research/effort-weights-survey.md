# Effort-weights survey (issue #16)

**Date:** 2026-12-24 · **Researcher:** research subagent (owner absent) · **Branch:** `research/effort-weights-survey`
**Update 2026-12-24 (owner supplied the Martin 1996 full text):** the paywalled per-finger tables (Tables 1, 4, 5) are now verified and the *ideal-method* weights are computed — see §Recommended, Evidence A, and Gaps item 1.
**Scope:** Resolve whether validated per-finger effort data exists to replace or calibrate the
placeholder effort weights (index 1.0 / middle 1.0 / ring 1.2 / pinky 1.5) that thetypincat uses
for effort-weighted travel and that kbmodel's hand-profile config carries as modelling parameters.
**Method note:** discovery via Europe PMC / Crossref / OpenAlex / OSF APIs and direct page fetches
(the `web-search` MCP was rate-limited for most of this session — see *Gaps and caveats*). Every
claim below carries its source; each is tagged **[measured]**, **[review]**, **[model]**,
**[preprint]**, **[site]** or **[heuristic]**. Builds on, and does not duplicate:
`.scratch-research/thetypincat-model.md` (issue #2) and `.scratch-research/ergonomics-metrics-survey.md`
(issue #3, hereafter "the #3 survey").

---

## Verdict

**No validated per-finger effort-weight data exists.** No study — typing-ergonomics, HCI, or
standards — measures or validates per-finger effort weights for a travel/effort metric against a
speed, error, or injury outcome. The placeholder weights are not an empirical scheme with a missing
citation; they are, by the site's own words, guesses:

> "Effort weight per finger — Index × 1.0 · Middle × 1.0 · Ring × 1.2 · Pinky × 1.5. Multiplies
> fingertip travel for that finger. **Starting values are guesses — tune them to your own data.**"
> — thetypincat.com/lab/hand-anatomy, fetched live 2026-12-24 **[site]**. The #3 survey had already
> concluded the same from the shipped JS ("site defaults with no primary source", §3.B/§4.3).

**However, the verdict is not "no data at all".** Three convergent, measured lines of indirect
evidence support the *ordering* of the placeholders (ring and pinky carry more effort per unit of
travel than index/middle) and put their *magnitudes* in the right range:

1. **Per-finger force during typing** (Martin et al. 1996, *Human Factors*): averaged peak
   reaction forces fall from 3.33 N (thumb) to 1.84 N (little finger); measured means are flat
   (0.82–0.90 N across digits, ns). In *relative* terms (peak force ÷ isometric MVC, Table 1:
   index 38.0 · middle 30.4 · ring 21.7 · little 19.4 N) the weak digits run at 7.8–9.5% MVC
   against the index's 5.9% **[measured]**. The ulnar fingers apply the least absolute force.
2. **Per-finger flexion strength** (Gao et al. 2025, *J Musculoskelet Neuronal Interact*): peak
   isometric distal finger-flexion strength ranks thumb > index > middle > ring > little in both
   sexes and both hands; ring ≈ 0.77× and little ≈ 0.64× of index (male, % of wrist palmar
   flexion: index 47, middle 45, ring 36, little 30) **[measured]**.
3. **Mechanism** (Xu, Mawase & Schieber 2024, *Physiological Reviews*; Paclet & Quaine 2012,
   *J Biomechanics*): ring/little fingers are mechanically coupled (juncturae tendinum, shared
   wrist/forearm balance) and least individuated, so equal movements/forces cost them more
   neural and tendon effort **[review]/[model]**.

Deriving effort weights as the **inverse of per-finger strength** (the principled first-order
method, §Recommended) yields **index 0.95 / middle 1.00 / ring 1.30 / little 1.53** — within
~10% of the placeholders on ring (1.3 vs 1.2) and within ~2% on little (1.5 vs 1.5). The
placeholders are empirically *plausible* but not *validated*. Martin 1996's full tables (now
verified, §Recommended) add a *measured* relative-effort derivation — weak fingers run at 7.8–9.5%
MVC vs the index's 5.9% — which confirms the ordering but compresses the magnitudes (mean-force
ratios ÷ middle: 0.78 / 1.00 / 1.31 / 1.43), so the measured spread is *narrower* than both the
strength-derived table and the placeholders.

**Recommendation (matches QUESTIONS.md Q5):** keep **1.0 / 1.0 / 1.2 / 1.5** as the shipped
defaults, labelled `heuristic` per ADR 0001's validation tiers; document the strength-derived
alternative (1.0 / 1.0 / 1.3 / 1.5) and the measured Martin-derived alternative
(0.8 / 1.0 / 1.3 / 1.4, rounded from the mean-force ratios, §Recommended) as the principled
upgrade paths.
Do **not** present any per-finger weight as validated. On a standard QWERTY sample the weight
scheme moves effort-weighted travel by only ≈ +5% over unweighted travel (thetypincat's own
example: 147.47 m → 154.81 m over 4674 keystrokes) **[site]**, so the ordering matters far more
than the exact magnitudes — another reason not to churn defaults on unvalidated numbers.

**Fatigue:** keep a **static** per-finger factor; do not modulate weights by fatigue. Typing is a
~10%-MVC task; 6 h of keyboard use produced FDS *potentiation*, not fatigue (Kim & Johnson 2014),
and 2 h of hard-key typing produced only mild fatigue (Gerard et al. 1996). Between-subject
variance dominates within-subject day/hour variance (Asundi et al. 2012). See *Fatigue question*.

---

## Recommended effort-weight scheme

### Defaults — keep as-is (heuristic tier)

| Finger | Default weight | Provenance label | Basis |
|---|---|---|---|
| Index | **1.0** | `heuristic` | thetypincat placeholder (site: "guesses"); ≈ strength-derived 0.95 |
| Middle | **1.0** | `heuristic` | thetypincat placeholder; ≈ strength-derived 1.00 |
| Ring | **1.2** | `heuristic` | thetypincat placeholder; strength-derived 1.30 (same direction, conservative) |
| Pinky | **1.5** | `heuristic` | thetypincat placeholder; strength-derived 1.53 (near-exact) |

Sources for the placeholder itself: thetypincat hand-anatomy page + shipped JS (verified
2026-12-22/24; `.scratch-research/thetypincat-model.md` §6). Adjustable range 0.5–3.0 per finger
(thetypincat JS, per the #2 analysis). No empirical source exists for these exact values — that
is the finding, not an oversight of this survey.

### Data-derived alternatives (documented options, still not "validated")

Derived by the methods below, normalised to middle = 1.0. Two independent derivations exist:
**strength-derived** (inverse of per-finger MVC, from Gao et al. 2025) and **measured-typing-
derived** (measured force ÷ per-finger MVC, from Martin et al. 1996, now that its per-finger
tables are verified — full text owner-supplied 2026-12-24):

| Finger | Strength-derived weight | Measured-typing-derived (mean-force ratios) | Strength ratio (÷ middle) |
|---|---|---|---|
| Index | **0.95** | **0.78** | 1.04 |
| Middle | **1.00** | **1.00** | 1.00 |
| Ring | **1.30** | **1.31** | 0.77 |
| Pinky | **1.53** | **1.43** | 0.65 |

(Measured-typing column = mean-force ÷ MVC ratios from Martin 1996 Tables 1/4: index 0.88/38.0 =
2.3%, middle 0.90/30.4 = 3.0%, ring 0.84/21.7 = 3.9%, little 0.82/19.4 = 4.2% — normalised to
middle, so index 0.78, ring 1.31, little 1.43. Per-finger *peak*-force ratios give index 0.77 /
middle 1.00 / ring 1.20 / little 1.22 (÷ middle) or 0.64 / 0.83 / 1.00 / 1.02 (÷ ring median), a
flatter spread still. Full tables and per-sex breakdown in §Recommended and Evidence A. Rounded
for config use: strength-derived **1.0 / 1.0 / 1.3 / 1.5**; measured-typing **0.8 / 1.0 / 1.3 /
1.4**.)

### Derivation method (principled, reproducible)

**First-order method (usable today) — inverse strength:**

    w_f = (1 / S_f) / (1 / S_middle)   i.e.   w_f = S_middle / S_f

where `S_f` is peak isometric distal finger-flexion MVC for finger *f*. Assumption: each key
requires roughly the same actuation force regardless of finger, so a weaker finger operates at a
higher fraction of its capacity and its travel should cost more. Inputs available from Gao et al.
2025 (MicroFET2 dynamometer, distal flexion, kgf, young adults + elderly replication); any
dynamometry source with per-finger MVC can be substituted — the method, not the table, is the
deliverable.

**Ideal method (now computable — full text owner-supplied 2026-12-24) — measured relative
effort during typing:**

    w_f = (F_f / MVC_f) / median_g (F_g / MVC_g)

where `F_f` is the mean (or peak) reaction force applied by finger *f* during typing and `MVC_f`
its isometric capacity. Martin et al. 1996 supplies **both** inputs per finger: Table 4 (measured
typing peak/mean forces) and Table 1 (isometric MVC in a normal typing posture):

| Finger | MVC (N, Table 1) | Peak force (N, Table 4) | Mean force (N, Table 4) | Peak ÷ MVC | Mean ÷ MVC |
|---|---|---|---|---|---|
| Thumb (D1) | 28.0 | 3.33 | 0.85 | 11.9% | 3.0% |
| Index (D2) | 38.0 | 2.26 | 0.88 | 5.9% | 2.3% |
| Middle (D3) | 30.4 | 2.36 | 0.90 | 7.8% | 3.0% |
| Ring (D4) | 21.7 | 2.02 | 0.84 | 9.3% | 3.9% |
| Little (D5) | 19.4 | 1.84 | 0.82 | 9.5% | 4.2% |

Mean-force ÷ MVC, normalised to middle: **index 0.78 / middle 1.00 / ring 1.31 / little 1.43**
(÷ ring median: 0.76 / 0.98 / 1.28 / 1.39) — same ordering as the strength-derived table, with
the weak fingers carrying a *smaller* relative-effort premium than the inverse-strength weights
predict (1.31/1.43 vs 1.30/1.53). Peak-force ÷ MVC compresses further
(**index 0.77 / middle 1.00 / ring 1.20 / little 1.22** ÷ middle; ÷ ring median: 0.64 / 0.83 /
1.00 / 1.02), because the weak fingers apply less absolute force and the thumb dominates the peak
column (3.33 N, space bar). This is the direct
empirical confirmation of the note's §3 caveat: **inverse-strength weights are an upper bound;
the placeholders (1.2/1.5) sit between 1.0 and that bound** — and the measured spread is even
below the strength-derived one, so the *ordering* is robust while the *magnitudes* are not
calibrated. (Men-only mean-÷-MVC ratios give the same ordering; women's MVCs are ≈ 55–74% of
men's — Table 1 — and their peak force is a larger % of MVC, 14% vs 7%.)

**Movement-cost component (unquantified gap):** ring/little fingers are also less individuated and
mechanically coupled (Xu 2024; Paclet & Quaine 2012), which raises the *movement* cost of their
travel beyond force cost. No study quantifies finger-specific typing movement time, so this
component cannot be given a number; it reinforces weights > 1 for ring/little qualitatively.

### Config notes (for the hand-profile implementation)

- Weights live under "Advanced — modelling" with `heuristic` provenance tags (spec-draft.md;
  ADR 0001: every axis carries a validation tier surfaced in the UI).
- All three tables above can ship as named presets (`thetypincat-default`, `strength-derived`,
  `measured-typing`); the profile JSON should record which preset and the source DOI, so a user
  who edits weights sees they left a heuristic tier.
- Keep the 0.5–3.0 editable range (thetypincat-compatible) so users can "tune to their own data"
  — the site's own advice, and the honest answer to the absence of validation.

---

## Evidence

### A. Per-finger force during key actuation (typing)

- **Martin BJ, Armstrong TJ, Foulke JA, Natarajan S, Klinenberg E, Serina E, Rempel D. 1996.
  "Keyboard reaction force and finger flexor electromyograms during computer keyboard work."
  *Human Factors* 38(4):654–664. doi:10.1518/001872096778827288, PMID 8976628.** **[measured]**
  The single closest study to the research question: n = 10 typists, comfortable-speed typing.
  - **Measured typing peak forces (Table 4, N):** thumb 3.33 ± 1.55 · index 2.26 ± 1.00 ·
    middle 2.36 ± 1.22 · ring 2.02 ± 0.99 · little 1.84 ± 0.66 (pooled 2.59 ≈ 9–10% MVC ≈ 5.4×
    make force). Tukey-Kramer: D2/D3 > D4/D5; no difference D2↔D3 or D4↔D5. Mean forces are
    **flat across fingers** (0.82–0.90 N, ns) — the ulnar-down trend lives in the peaks, not the
    means.
  - **Per-finger isometric MVC (Table 1, N, typing posture):** thumb 28.0 ± 9.5 · index
    38.0 ± 15.5 · middle 30.4 ± 8.8 · ring 21.7 ± 7.7 · little 19.4 ± 7.4 (men ≈ 1.7× women's
    on index; significant MVC differences F2↔F1, F4↔F5, F3↔F5). → The strength ordering of
    §Thread B (index > middle > ring > little) is reproduced *in the same study* as the typing
    forces, removing the cross-study caveat.
  - **Relative effort (Table 4 ÷ Table 1):** peak ÷ MVC runs 5.9% (index) → 9.5% (little);
    mean ÷ MVC 2.3% → 4.2%. The ideal-method weights derived from these are in §Recommended.
  - Per-person, per-finger static fingertip-loading EMG–force regression: mean r² = 0.71 for
    forces < 50% MVC — i.e. finger-flexor EMG is a usable per-finger effort proxy.
  - EMG-derived peak/mean finger forces were **1.2–3.2× the measured reaction forces** (r² of
    EMG force 0.10–0.46): muscle load exceeds applied force (co-contraction, stabilisation) —
    relevant caveat: "effort" ≠ "applied force".
- **Rempel DA, Serina E, Klinenberg E, Martin BJ, Armstrong TJ, Foulke JA, Natarajan S. 1997.
  "The effect of keyboard keyswitch make force on applied force and finger flexor muscle
  activity." *Ergonomics* 40(8):800–808. doi:10.1080/001401397187793, PMID 9336104.** **[measured]**
  n = 10 experienced typists; make forces 0.34 / 0.47 / 1.02 N; **no differences** in applied
  fingertip force or finger-flexor EMG across the three keyboards. Typists regulate applied force
  to task demand within this range (contrast Gerard below, where very soft keys elicited
  over-exertion).
- **Gerard MJ, Armstrong TJ, Foulke JA, Martin BJ. 1996. "Effects of key stiffness on force and
  the development of fatigue while typing." *Am Ind Hyg Assoc J* 57(9):849–854.
  doi:10.1080/15428119691014549, PMID 8865594.** **[measured]** n = 6, 2 h continuous typing per
  keyboard (0.28 vs 0.83 N). Stiffer keys: +54% peak force, +34% peak flexor EMG, +2% extensor
  EMG. Subjects typed **4.1–7.0× (0.28 N) / 2.2–3.5× (0.83 N) harder than necessary**. Fatigue
  over 2 h was mild; the force/EMG ratio was *not* a sensitive fatigue indicator for low-force
  high-repetition work.
- **Gerard MJ, Armstrong TJ, Franzblau A, Martin BJ, Rempel DM. 1999. "The effects of keyswitch
  stiffness on typing force, finger electromyography, and subjective discomfort." *AIHAJ*
  60(6):762–769. doi:10.1080/00028899908984499, PMID 10635542.** **[measured]** n = 24 female
  transcriptionists, 0.28–0.83 N make forces. Typing force and finger flexor/extensor EMG highest
  on 0.83 N; baseline (10th pct) **extensor EMG > flexor EMG**, peak (90th pct) comparable;
  discomfort +36% at fingers on the stiff keyboard.
- **Gerard MJ, Armstrong TJ, Rempel DA, Woolley C. 2002. "Short term and long term effects of
  enhanced auditory feedback on typing force, EMG, and comfort while typing." *Appl Ergon*
  33(2):129–138. doi:10.1016/S0003-6870(01)00062-X, PMID 12009119.** **[measured]** Enhanced
  auditory feedback cut 90th-pct typing force and flexor/extensor EMG by 10–20% (adaptation < 3
  min; no carry-over after 1–2 weeks). Force is volitionally controllable — a caveat on treating
  measured force as a fixed per-finger trait.
- **Asundi K, Johnson PW, Dennerlein JT. 2012. "Variance in direct exposure measures of typing
  force and wrist kinematics across hours and days among office computer workers." *Ergonomics*
  55(8):874–884. doi:10.1080/00140139.2012.681807, PMID 22676481.** **[measured, field]**
  n = 22 office workers, own work, 3 days × 6 h. **Between-subject variance ≫ within-subject
  day/hour variance**; one hour suffices to identify between-subject differences. → Typing-force
  exposure is a *stable individual trait*, which favours static per-finger/per-person weights over
  time-varying modulation (see *Fatigue question*).
- **Coppola SM, Dixon PC, Hu B, Lin MYC, Dennerlein JT. 2019. "Going Short: The effects of
  short-travel key switches on typing performance, typing force, forearm muscle activity, and
  user experience." *J Appl Biomech* 35(2):149–156. doi:10.1123/jab.2018-0167, PMID 30676185,
  PMC7606033.** **[measured]** n = 20, four micro-travel keyboards (0.55–1.6 mm). Short-travel +
  dome switch: +12% typing force, +6–8% muscle activity, −8% speed, 2× discomfort vs scissor
  switches. Hardware-level, not per-finger.
- **Kia K, Sisley J, Johnson PW, Kim JH. 2019. "Differences in typing forces, muscle activity,
  wrist posture, typing performance, and self-reported comfort among conventional and ultra-low
  travel keyboards." *Appl Ergon* 74:10–16. doi:10.1016/j.apergo.2018.07.014, PMID 30487088.**
  **[measured]** n = 20, travel 0.5–2.0 mm. Muscle-activity differences < 2% MVC, force
  differences < 0.5 N — small despite statistical significance.
- **Kia K, Johnson PW, Kim JH. 2014. "Differences in typing forces, muscle activity, comfort, and
  typing performance among virtual, notebook, and desktop keyboards." *Appl Ergon* 45(6):1406–
  1413. doi:10.1016/j.apergo.2014.04.001, PMID 24856862.** **[measured]** Virtual (0 mm travel)
  keyboard: less force and lower finger flexor/extensor EMG, but −60% productivity.
- **Kim JH, Johnson PW. 2012. "Viability of using digital signals from the keyboard to capture
  typing force exposures." *Ergonomics* 55(11):1395–1403. doi:10.1080/00140139.2012.709542,
  PMID 22897644.** **[measured]** Software keystroke durations mirror force-derived durations
  across keyswitch designs — a non-invasive fatigue/exposure surrogate (future measurement hook).
- **Levanon Y, Gefen A, Lerman Y, Portnoy S, Ratzon NZ. 2016. "Key strike forces and their
  relation to high level of musculoskeletal symptoms." *Saf Health Work* 7(4):347–353.
  doi:10.1016/j.shaw.2016.04.008, PMID 27924239, PMC5128007.** **[measured]** n = 24 workers,
  instrumented keys in a workplace. High musculoskeletal symptoms (back/neck, last year) ↔
  significantly higher key strike forces. Cites Feuerstein et al.: high-symptom vs low-symptom
  groups at **3.5 N vs 2.75 N**. (Full text checked: per-key sensors, but no per-finger force
  table.)
- **Feuerstein M, Armstrong T, Hickey P, Lincoln A. 1997. "Computer keyboard force and upper
  extremity symptoms." *J Occup Environ Med* 39(12):1144–1153.
  doi:10.1097/00043764-199712000-00008, PMID 9429167.** **[measured]** Keying force ↔ upper-
  extremity symptoms (already cited by the #3 survey §3.C; the 3.5/2.75 N figures above come via
  Levanon 2016's citation of it). Establishes that *force matters for health*, but says nothing
  about per-finger distribution.

**Thread A summary:** typing force is low (~10% MVC), volitionally regulated, stable across
subjects/days, and *falls toward the ulnar fingers* in peaks (Martin 1996: little 1.84 N vs
pooled 2.59 N; means flat 0.82–0.90 N). The same study's Table 1 gives the per-finger MVCs
(index 38.0 → little 19.4 N), so force ÷ capacity — the ideal-method weights — is now computable
within one dataset (§Recommended). No study publishes a per-finger effort-weight *scheme*; Martin
1996 remains the only per-finger typing-force dataset found.

### B. Per-finger strength and mechanical advantage

- **Gao D, Yang Z, Tian D, Xia Q, Li X, Xia W. 2025. "Relationships and patterns of variation in
  the strength of finger and wrist flexor muscle groups and the identification of simulated
  paralysis." *J Musculoskelet Neuronal Interact* 25(2):219–231. doi:10.22540/JMNI-25-219,
  PMID 40452198, PMC12131081.** **[measured]** The strongest quantitative anchor for per-finger
  strength ratios found. n = 60 healthy young adults (30 M mean age 25, 30 F) + 17 elderly (≥ 65)
  + 25 simulated-paralysis controls; MicroFET2 digital dynamometer; **peak isometric distal
  finger-flexion force (kgf)** at three wrist positions; forearm pronated, MCP extended.
  - **Ranking (both sexes, both hands, replicated in elderly): thumb > index > middle > ring >
    little.**
  - Relative strengths (% of wrist palmar flexion = 100%), male L / male R / female L / female R:
    thumb 65/66/51/52 · **index 47/48/44/45 · middle 45/45/41/43 · ring 36/36/30/32 · little
    30/29/27/28**.
  - Absolute values (young males, wrist neutral, kgf): index 3.11±0.67 / 3.19±0.83 (L/R), ring
    2.30±0.60 / 2.27±0.69, little 1.85±0.57 / 1.84±0.57; females ≈ 53–58% of male values.
  - → Ring ≈ 0.77×, little ≈ 0.64× of index (male); the inverse-strength derivation (§Recommended)
    uses exactly these ratios.
- **Xu J, Mawase F, Schieber MH. 2024. "Evolution, biomechanics, and neurobiology converge to
  explain selective finger motor control." *Physiological Reviews* 104(3):983–1020.
  doi:10.1152/physrev.00030.2023, PMID 38385888, PMC11380997.** **[review]** Mechanism for why
  ring/little cost more:
  - Enslaving (unintended force/motion in adjacent fingers) is higher for **adjacent** digits and
    higher for extension than flexion.
  - **Thumb and index show higher individuation than middle, ring and little.**
  - **Juncturae tendinum** link adjacent EDC tendons just distal to the metacarpal heads, putting
    adjacent tendons under tension when one compartment contracts or a neighbour flexes — a
    mechanical penalty concentrated on the ring–little pair.
  - Presynaptic inhibition proportions: larger in flexor (58%) than extensor (29%) forearm
    muscles.
- **Paclet F, Quaine F. 2012. "Motor control theories improve biomechanical model of the hand for
  finger pressing tasks." *J Biomech* 45(7):1246–1251. doi:10.1016/j.jbiomech.2012.01.038,
  PMID 22356843.** **[model]** Biomechanical hand model validated for finger-pressing tasks;
  adding the wrist (fingers mechanically linked, minimisation-of-secondary-moments principle)
  changed predicted tendon tensions **especially for the ring and little fingers** and for wrist-
  balancing extensors. Direct model-side evidence that ring/little force production is
  mechanically disadvantaged. (Also a template for the "ideal method" derivation: simulate
  per-finger tendon/muscle effort for a key-press task.)
- **Ohtsuki T. 1981. "Inhibition of individual fingers during grip strength exertion."
  *Ergonomics* 24(1):21–36. doi:10.1080/00140138108924827, PMID 7227358.** **[measured, cited
  via Carson 2024 reference list; abstract not available]** Individual-finger inhibition during
  grip — early evidence that finger force capacities are not independent/additive. Peripheral to
  typing; listed for completeness.
- **Piano context (high-force analogue, magnitudes NOT transferable):** Jurinić et al. 2025
  (*Front Psychol* 16:1690422, doi:10.3389/fpsyg.2025.1690422, PMID 41561601, PMC12812707)
  **[review]** — piano key forces ~20–30 N (≈ 10–60× typing); experts show lower peak force and
  greater consistency, notably thumb and fifth finger. Goubault et al. 2021 (below) — fatiguing
  piano tasks degrade key velocity. These confirm per-finger force differences exist in other
  key-pressing domains but involve loads two orders of magnitude above typing.

**Thread B summary:** per-finger strength ratios are measured and consistent (ring ≈ 0.75–0.8×,
little ≈ 0.6–0.65× of index/middle), with a clear biomechanical mechanism. This is the only
quantitative basis available for calibrating weights, and it supports the placeholders' ordering
and rough magnitudes.

### C. EMG / muscle activation during typing

- **Martin et al. 1996** (Thread A) is the only study found that records **finger-flexor EMG per
  finger during typing** and normalises it to per-finger MVC (regression r² = 0.71 < 50% MVC).
  Its finding that EMG-derived forces exceed applied reaction forces 1.2–3.2× means muscle
  *effort* is systematically larger than key force — relevant to interpreting any EMG-based weight
  derivation.
- **Gerard et al. 1999** (Thread A): during typing, baseline extensor EMG > flexor EMG; peak
  (90th pct) flexor ≈ extensor. Extensors matter for key release/posture, not just flexors.
- **Choi, Park & Choi. 2026. "An sEMG-based ergonomic assessment of mechanical keyboard
  switches: user experience, typing performance and bilateral forearm muscle activation."
  *Applied Sciences* 16(21):10546. doi:10.3390/app162110546.** **[measured]** sEMG of FDS and
  EDC (bilateral forearms, MVC-normalised) across switch types; lower actuation force → lower
  finger flexor/extensor EMG; higher actuation force → highest subjective discomfort; symmetry
  index did not differ across switches. (Already cited by the #3 survey §3.D/Tier 5.) Forearm-
  level, **not per-finger** — typical of typing EMG studies: electrodes go on FDS/EDC bellies,
  not individual digits.
- **Kim & Johnson 2014** (Thread D) used FDS twitch properties (2 Hz neuromuscular stimulation)
  as the effort/fatigue readout — again middle-finger FDS only, not per-finger.

**Thread C summary:** typing EMG is measured at the forearm-muscle level (FDS/EDC); per-finger
effort from EMG exists only in Martin 1996 (its per-finger calibration tables are now verified:
per-finger r² 0.70–0.74 pooled, individual regressions .11–.94). No study publishes per-finger
EMG amplitude ratios during typing that could serve as ready-made effort weights.

### D. Fatigue & endurance

- **Kim JH, Johnson PW. 2014. "Fatigue development in the finger flexor muscle differs between
  keyboard and mouse use." *Eur J Appl Physiol* 114(12):2469–2482. doi:10.1007/s00421-014-2974-y,
  PMID 25107647, PMC9798874.** **[measured]** n = 18; 6 h computer use (keyboard / mouse /
  combined) + 2 h recovery; right **middle-finger FDS** probed with 2 Hz neuromuscular stimulation
  (twitch force, contraction time, ½-relaxation time). **Keyboard use → muscle potentiation
  (~30% twitch-force increase), not fatigue**; mouse use → potentiation *and* fatigue. → Six hours
  of typing does not acutely fatigue the finger flexor; if anything it primes it.
- **Gerard et al. 1996** (Thread A): 2 h continuous typing on 0.83 N keys → **mild** fatigue;
  force/EMG ratio not a sensitive fatigue indicator at low forces.
- **Vidal L, Gruet M, Bergevin M, Mangin T, Pageaux B. 2026. "Unravelling the fatigue induced by
  a prolonged typing task." PsyArXiv preprint. doi:10.31234/osf.io/mch3k_v2.** **[preprint]**
  n = 30, 90 min typing vs documentary watching (crossover). Typing induced greater subjective
  fatigue (p = .003, ηp² = .172) **without impairing physical or cognitive performance**;
  psychomotor performance declined (p = .018, d = 0.457). Maximal voluntary force measured
  pre/post. → Prolonged typing produces a fatigue *state* (subjective + psychomotor), not
  measurable finger-flexor strength loss; per-finger differential fatigue is not measured.
  Preprint status: treat as emerging, not evidence.
- **Goubault E, Verdugo F, Pelletier J, Traube C, Begon M, Dal Maso F. 2021. "Exhausting
  repetitive piano tasks lead to local forearm manifestation of muscle fatigue and negatively
  affect musical parameters." *Sci Rep* 11, art. 87403. doi:10.1038/s41598-021-87403-8,
  PMID 33854088, PMC8047012.** **[measured]** n = 50 pianists; fatiguing repetitive sequences →
  myoelectric fatigue (instantaneous median-frequency decrease) in forearm finger/wrist flexors
  and extensors, **extensors fatiguing more than flexors**; key velocity (loudness) degrades.
  High-force analogue: under loads ~10–60× typing, endurance limits appear within minutes —
  confirms typing's ~10% MVC regime is far below fatigue-inducing levels for single sessions.
- **Asundi et al. 2012** (Thread A): within-subject day/hour effects exist but are small vs
  between-subject variance → exposure is a stable trait over days.
- **de Waal A, Killian A, Gagela A, Baartzes J, de Klerk S. 2025. "Therapeutic approaches for the
  prevention of upper limb repetitive strain injuries in work-related computer use: a scoping
  review." *J Occup Rehabil* 35:234–267. doi:10.1007/s10926-024-10204-z, PMID 38844712,
  PMC12089234.** **[review]** Confirms excessive typing force contributes to UL pain/RSI;
  interventions (breaks, force/EMG feedback, hand rest) show benefit. No per-finger load data.

**Thread D summary:** no evidence that sustained typing differentially fatigues ring/little
relative to index/middle within a session; typing force is too low (~10% MVC) for acute peripheral
fatigue (Kim & Johnson 2014; Gerard 1996). Fatigue is real but subjective/central (Vidal 2026
preprint) and not per-finger-resolved.

### E. Effort weighting in the layout-evaluation literature

- **thetypincat (live-verified 2026-12-24):** weights 1.0/1.0/1.2/1.5, self-described as
  "guesses — tune them to your own data" **[site]**. No citation on the page; the #2 analysis
  found the same constants in the shipped JS bundle with no source attribution.
- **#3 survey cross-reference:** effort-weighted travel is Tier 1, validation "H (weights
  unsourced)" (§5 Tier 1); "the effort weights (1.0/1.0/1.2/1.5) are site defaults with no
  primary source" (§3.B, §4.3); force/hardware placed in Tier 5 as "out of scope for
  layout+corpus… needs hardware data, not corpus" (§5, §7.8). This survey is the follow-through
  on that flag.
- **Layout optimisers found do not use empirical per-finger effort weights:**
  - Zhai, Hunter & Smith. 2004. "The metropolis keyboard." UIST. doi:10.1145/354401.354424 —
    information-theoretic + physics-based cost (finger movement, key transitions); no per-finger
    effort weighting (per #3 survey §3.A).
  - Klein. 2026. "Optimizing comfortable keyboard layouts… the Engram study." *Int J HCI*.
    doi:10.1080/10447318.2026.2665409 — comfort objectives from language-dependent n-grams +
    crowdsourced preference; no per-finger force weights (#3 survey §3.A).
  - Dizon et al. 2026. "Key to Key." ACM ICCAI. doi:10.1145/3821244.3821370 — empirical
    finger/hand transition frequencies and error-proneness on non-conventional layouts; measures
    load *balance*, not per-finger effort weights (#3 survey §3.A).
  - Targeted searches (Europe PMC + Crossref, 2026-12-24) for layout/keyboard-optimisation work
    using per-finger force or effort weights returned **nothing**: the optimisation literature
    targets travel distance, speed, comfort, and error — not effort-weighted travel. The closest
    hits were single-finger/one-handed keyboard designs (e.g. doi:10.1016/s0003-6870(96)90026-5;
    doi:10.1109/ictai.2016.0034 "Modifying keyboard layout to reduce finger-travel distance"),
    which weight by distance, not by finger physiology.
- **Magnitude sanity check:** thetypincat's own worked example (QWERTY 1-minute test, 4674
  keystrokes): fingertip travel 147.47 m → effort-weighted 154.81 m, i.e. the whole weight scheme
  adds **≈ +5.0%** over unweighted travel **[site]**; the gap between the placeholders
  (1.2/1.5) and the strength-derived values (1.3/1.5) would move the metric by well under 1% on a
  standard sample. The ordering (ring/little > index/middle) is what carries any semantic content.

**Thread E summary:** thetypincat's 1.0/1.0/1.2/1.5 is the only published candidate scheme, is
self-declared as guesses, and no layout-evaluation work supplies an empirically grounded
alternative. The research question's "is there any data-grounded scheme?" answer is **no** — but
the *derivation method* in §Recommended is data-grounded even though its output is not validated.

### F. Standards

- **ISO 9995 series** (*Keyboard layouts for text and office systems*): governs layout/legend;
  the cached ISO notes (`.scratch-research/web/f_iso9995.md`) contain **no force/effort content**
  (0 keyword hits). **[verified against cache]**
- **ISO 9241-9** (keyboard layout requirements for office VDT work): Europe PMC / Crossref
  searches for key-force or per-finger-effort provisions returned nothing relevant. **[searched,
  negative]**
- No standard surveyed prescribes per-finger effort weights or per-finger actuation-force limits.

---

## Fatigue question

**Recommendation: keep effort weights as a static per-finger factor. Do not add fatigue
modulation in the first implementation.** Reasons, in order of strength:

1. **Typing is a low-force task.** Peak typing forces ≈ 2.5 N ≈ 10% MVC ≈ 5.4× make force
   (Martin 1996). Fatigue-inducing load regimes in the literature are far above this: fatiguing
   piano sequences (key forces ~20–30 N) produce measurable myoelectric fatigue within minutes
   (Goubault 2021); 6 h of *typing* produced FDS potentiation, not fatigue (Kim & Johnson 2014);
   2 h of hard-key typing produced only mild fatigue, and the force/EMG ratio was not even a
   sensitive fatigue indicator (Gerard 1996).
2. **No per-finger fatigue differential during typing has been measured.** Kim & Johnson 2014
   probed one muscle (middle-finger FDS); Vidal 2026 (preprint) measured global fatigue and
   psychomotor decline, not per-finger endurance. There is no dataset saying "ring fatigues 1.4×
   faster than index while typing" to calibrate a modulation against.
3. **Exposure is a stable trait.** Between-subject variance dominates within-subject day/hour
   variance in typing force and wrist kinematics (Asundi 2012) — a static per-finger (and
   per-person) factor captures the stable signal; a fatigue multiplier would chase noise.
4. **Where fatigue does appear, it is central/subjective, not per-finger peripheral.** 90 min of
   typing raises subjective fatigue and degrades psychomotor performance without strength loss
   (Vidal 2026, preprint). A travel-effort weight cannot represent that; a session-level
   *exposure* axis (duration/duty cycle) is the right home for it — that is Tier 3
   (wrist-posture/RSI exposure) in the #3 survey taxonomy, not a per-finger weight modifier.

**Future hook (not v1):** software keystroke durations are a validated non-invasive surrogate for
force-derived exposures (Kim & Johnson 2012) and could later drive a session-duration or
fatigue-state *modifier* on exposure metrics — again, not on the static per-finger travel weights.
If per-finger endurance data ever appears (e.g. from a finger-specific fatigue study), the
weights could become `w_f(t) = w_f · g(fatigue_f(t))`; nothing today supports calibrating `g`.

---

## Gaps and caveats

1. **Martin 1996 per-finger tables verified (update 2026-12-24: full text owner-supplied).**
   The paywalled middle values are now extracted and checked: Table 1 (MVC), Table 4 (measured
   typing forces), Table 5 (per-participant estimates). The ideal-method weights are computed in
   §Recommended — index 0.78 / middle 1.00 / ring 1.31 / little 1.43 (mean-force ratios ÷
   middle), or 0.77 / 1.00 / 1.20 / 1.22 (peak-force ratios ÷ middle) — same ordering as the
   strength-derived table
   but a *smaller* weak-finger premium, which is the empirical upper-bound argument confirmed.
   Remaining limits: n = 10, one keyboard (0.47 N make force), no speed/force control per finger,
   EMG-based per-finger effort estimates are noisy (r² .11–.94 across participants) — the
   measured weights are *one dataset*, not a replication.
2. **Gao 2025 sample and method limits.** Single centre (Shanghai), young adults (mean age 25) +
   elderly replication; isometric *distal* finger flexion (FDP-dominant, MCP extended) — not
   typing's dynamic, multi-joint, low-force configuration; one dynamometer (MicroFET2); kgf units.
   Ratios are internally consistent and sex/hand-invariant, but absolute values should not be
   transplanted onto typing forces.
3. **Inverse-strength is an assumption-laden proxy — and the measured data confirm the bound.**
   It assumes equal required force per key per finger. Martin 1996's full tables now show typists
   apply *less* absolute force with the weak finger (peak 1.84 N little vs 3.33 N thumb; means flat
   0.82–0.90 N), which compresses true relative-effort spread toward 1.0 — i.e. the derived
   strength-weights (ring 1.30, little 1.53) are plausibly an **upper bound**; the measured
   mean-force ratios give ring 1.28 / little 1.39 and peak ratios an even flatter 1.00/1.02.
   Neither bound is validated, and the measured spread suggests the placeholders (1.2/1.5) are
   *conservative* rather than under-called.
4. **No outcome validation exists for any weight scheme.** Nothing links per-finger effort weights
   to speed, errors, discomfort, or injury. Under ADR 0001's tiers these can never be more than
   `proxy`/`heuristic` today; "validated" is unreachable without a calibration study (e.g. fit
   weights against measured discomfort or performance across layouts).
5. **No finger-specific typing movement-time/endurance data found.** Searches for finger-specific
   Fitts/movement-time or per-finger typing endurance returned nothing keyboard-specific; the
   movement-cost component of "effort" stays qualitative (Xu 2024; Paclet & Quaine 2012).
6. **EMG granularity.** Typing EMG studies measure forearm bellies (FDS/EDC), not individual
   digits; per-finger effort from EMG exists only in Martin 1996 (tables now verified). A
   per-finger sEMG typing study with independent per-digit electrodes would still be the single
   highest-value missing dataset.
7. **Piano analogues are directional only.** Key forces ~20–30 N (Jurinić 2025) are 10–60× typing;
   magnitudes do not transfer.
8. **Tooling degradation this session.** The `web-search` MCP returned empty results for most
   queries after the first batch (all three providers throttled/blocked); the survey therefore ran
   on Europe PMC / Crossref / OpenAlex / OSF APIs plus direct fetches. SAGE, Taylor & Francis and
   Wiley full texts were paywalled or 403'd; no effort was made to circumvent paywalls. Two
   guessed DOIs initially mismatched (Kia 2019, Xu 2024) and were re-resolved via Crossref title
   search — all citations above were re-verified against Crossref/Europe PMC before inclusion.
9. **Preprint status.** Vidal 2026 (PsyArXiv) is cited only as emerging evidence for the fatigue
   state; it is not peer-reviewed and carries no weight in the recommendation.
10. **thetypincat weights may have changed.** Verified live 2026-12-24 ("guesses" disclaimer +
    1.0/1.0/1.2/1.5 constants); the #2 analysis verified the same from the JS bundle on
    2026-12-22. A future site update could alter defaults; re-verify before shipping.

---

## Assumptions made

Owner absent; every judgement call recorded:

1. **"Effort" interpreted as thetypincat's travel-effort multiplier** (a static per-finger weight
   on fingertip travel for the geometric-travel axis), not as actuation force per se or as a
   physiological strain index. The research question and spec-draft.md both frame it this way.
2. **Inverse-MVC is an acceptable first-order proxy** for relative effort under the equal-required-
   force assumption, offered as a *method* with its caveat stated, not as a validated scheme.
3. **Normalisation to middle = 1.0** for the derived table (Gao's ratios are cleanest against
   middle; kbmodel defaults index = middle = 1.0, so index rounds to 1.0 from 0.95).
4. **Keep the placeholders as shipped defaults** rather than swapping in the derived values: no
   validated data exists (the issue explicitly allows this verdict), QUESTIONS.md Q5 pre-committed
   to keeping them absent validation, and the metric impact of the difference is < 1% on a standard
   sample (§E). The derived table ships as a documented alternative, not the default.
5. **Gao 2025's relative table (% of wrist palmar flexion) treated as the primary ratio source**
   over its absolute kgf values (cleaner, sex/hand-resolved); both reported.
6. **Preprints (Vidal 2026) cited as emerging only**; they do not inform the recommendation.
7. **Piano-literature analogues treated as directional context**, never as quantitative inputs
   (load regimes differ by 10–60×).
8. **Martin 1996's per-finger tables verified via owner-supplied full text (update 2026-12-24)** —
   no paywall circumvention; the owner supplied the PDF, and the extracted figures are cited in
   §Recommended and Evidence A. The verdict is unchanged: the ordering holds, the magnitudes are
   still uncalibrated (no outcome-validated scheme exists), and the measured relative-effort
   spread is *narrower* than the placeholders' — confirming the upper-bound reading of
   assumption 3.
9. **Rounding**: derived weights rounded to two decimals in the table, one decimal for config use
   (1.0/1.0/1.3/1.5); placeholders left at their exact site values.
10. **No file other than this one was modified**; no git operations, no issue comments, no
    subagents spawned (per task constraints). `.scratch-research/` is git-ignored, so per
    QUESTIONS.md Q2 this content is expected to be re-committed as `docs/research/effort-weights-
    survey.md` by the owner/watcher flow — not done here.
11. **Search degradation handled by API fallback** (Europe PMC/Crossref/OpenAlex/OSF + direct
    fetches) rather than the throttled `web-search` MCP; escalation to Moli was not needed because
    the APIs returned primary-source data directly.

---

## Sources

**Per-finger typing force / keying force**
- Martin et al. 1996, *Hum Factors* 38(4):654–664 · doi:10.1518/001872096778827288 · PMID 8976628
- Rempel et al. 1997, *Ergonomics* 40(8):800–808 · doi:10.1080/001401397187793 · PMID 9336104
- Gerard et al. 1996, *Am Ind Hyg Assoc J* 57(9):849–854 · doi:10.1080/15428119691014549 · PMID 8865594
- Gerard et al. 1999, *AIHAJ* 60(6):762–769 · doi:10.1080/00028899908984499 · PMID 10635542
- Gerard et al. 2002, *Appl Ergon* 33(2):129–138 · doi:10.1016/S0003-6870(01)00062-X · PMID 12009119
- Asundi et al. 2012, *Ergonomics* 55(8):874–884 · doi:10.1080/00140139.2012.681807 · PMID 22676481
- Coppola et al. 2019, *J Appl Biomech* 35(2):149–156 · doi:10.1123/jab.2018-0167 · PMID 30676185 · PMC7606033
- Kia et al. 2019, *Appl Ergon* 74:10–16 · doi:10.1016/j.apergo.2018.07.014 · PMID 30487088
- Kia et al. 2014, *Appl Ergon* 45(6):1406–1413 · doi:10.1016/j.apergo.2014.04.001 · PMID 24856862
- Kim & Johnson 2012, *Ergonomics* 55(11):1395–1403 · doi:10.1080/00140139.2012.709542 · PMID 22897644
- Levanon et al. 2016, *Saf Health Work* 7(4):347–353 · doi:10.1016/j.shaw.2016.04.008 · PMID 27924239 · PMC5128007
- Feuerstein et al. 1997, *J Occup Environ Med* 39(12):1144–1153 · doi:10.1097/00043764-199712000-00008 · PMID 9429167

**Finger strength / biomechanism**
- Gao et al. 2025, *J Musculoskelet Neuronal Interact* 25(2):219–231 · doi:10.22540/JMNI-25-219 · PMID 40452198 · PMC12131081
- Xu, Mawase & Schieber 2024, *Physiol Rev* 104(3):983–1020 · doi:10.1152/physrev.00030.2023 · PMID 38385888 · PMC11380997
- Paclet & Quaine 2012, *J Biomech* 45(7):1246–1251 · doi:10.1016/j.jbiomech.2012.01.038 · PMID 22356843
- Ohtsuki 1981, *Ergonomics* 24(1):21–36 · doi:10.1080/00140138108924827 · PMID 7227358

**Fatigue / endurance**
- Kim & Johnson 2014, *Eur J Appl Physiol* 114(12):2469–2482 · doi:10.1007/s00421-014-2974-y · PMID 25107647 · PMC9798874
- Vidal et al. 2026 (preprint), PsyArXiv · doi:10.31234/osf.io/mch3k_v2
- Goubault et al. 2021, *Sci Rep* 11 · doi:10.1038/s41598-021-87403-8 · PMID 33854088 · PMC8047012
- de Waal et al. 2025, *J Occup Rehabil* 35:234–267 · doi:10.1007/s10926-024-10204-z · PMID 38844712 · PMC12089234

**EMG / switches / piano context**
- Choi et al. 2026, *Appl Sci* 16(21):10546 · doi:10.3390/app162110546
- Jurinić et al. 2025/2026, *Front Psychol* 16:1690422 · doi:10.3389/fpsyg.2025.1690422 · PMID 41561601 · PMC12812707

**Layout evaluation / thetypincat / prior work**
- thetypincat hand-anatomy page · https://thetypingcat.com/lab/hand-anatomy (fetched 2026-12-24)
- `.scratch-research/thetypincat-model.md` (issue #2 analysis; JS bundle constants verified 2026-12-22)
- `.scratch-research/ergonomics-metrics-survey.md` (issue #3 survey; §3.A/B/C, §4.3, §5 Tiers 1/5)
- Zhai et al. 2004 (metropolis), UIST · doi:10.1145/354401.354424
- Klein 2026 (Engram), *Int J HCI* · doi:10.1080/10447318.2026.2665409
- Dizon et al. 2026 (Key to Key), ACM ICCAI · doi:10.1145/3821244.3821370

**Standards**
- ISO 9995 series (no force content; cached `web/f_iso9995.md`); ISO 9241-9 (searched, negative).
