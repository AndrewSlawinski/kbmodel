# What thetypincat's layout & hand models actually compute

Research ticket: [Compare what thetypincat's layout and hand models actually compute](https://github.com/AndrewSlawinski/kbmodel/issues/2) — researched 2026-12-22/23, resolved 2026-12-23.

**Note on the domain:** the ticket says `thetypincat.com`, but that domain does not exist (NXDOMAIN on 1.1.1.1 and 8.8.8.8). The real site is **https://thetypingcat.com** ("The Typing Cat"), a commercial typing-tutor site whose Lab section contains the two pages in question. All findings below are from the live site (deployed commit `ef9a7e4`, 2026-12-22) and its shipped JavaScript.

---

## 1. Metric set — what "travel" is

The [Compare layouts](https://thetypingcat.com/lab/compare-layouts) page types the same text on many layout × keyboard pairs and measures, per pair:

| Metric | Definition | Units |
|---|---|---|
| **Finger travel** | Total fingertip path. In the default **"Return home"** mode: `2 × straight-line distance` from the finger's home key to the key, per keystroke (there and back). In **"Stay on key"** mode: straight-line distance between each finger's *consecutive* key positions. It is a **fingertip path length, not wrist rotation and not an arc** — every segment is a straight line in the keyboard plane. | mm internally (1u = 19.05 mm key pitch); shown in m when ≥ 1000 mm |
| **Effort-weighted travel** | The same path weighted per finger by a static effort weight (defaults: index 1.0, middle 1.0, ring 1.2, pinky 1.5; adjustable 0.5–3.0 per finger). | m |
| **Wrist turn** | Sum of required wrist deviation angle θ per hand — see §2 for how θ is solved. | degrees |
| **Wrist travel (slide)** | When wrist rotation cannot cover a key, the *hand slides* (translates) to it; slide magnitude is tracked as a 2D vector per hand and summed as path change. Slide counts as **wrist** travel, never finger travel. | mm |
| **Keystrokes using the wrist** | Share of keystrokes whose key is outside the finger-only reach ellipse (classes `w`/`t`/`x`). | % |
| **Same finger** | Share of consecutive keystroke pairs typed by the same finger on different keys ("these slow you down most"). | % |
| **Alternation** | Share of consecutive pairs that switch hands. | % |
| **Home row** | Share of keystrokes on the home row (row index 2). | % |
| **Travel by finger** | Per-finger travel breakdown, 8 bars (L/R pinky → index). | m |
| **vs baseline** | Finger-travel delta against a chosen baseline pair (default QWERTY/ANSI). | % |

The per-key [reach map](https://thetypingcat.com/lab/hand-anatomy) (Hand anatomy page) additionally shows, for any key: sideways/forward mm needed from the finger's home key, the wrist angle required (e.g. "Needs: wrist 1.0° radial"), and the there-and-back cost ("fingertip 47.6 mm · wrist 2.1° · 0.0 mm").

**The "old rule" baseline.** The site compares its anatomy model against a naive rule ("wrist moves for any key more than one key step (19.05 mm) from home; Shift and Space aren't counted"). Example from the page, QWERTY 1-minute test (4674 keystrokes): fingertip travel 147.47 m under both rules; effort-weighted 154.81 m; wrist rotation 3350°; **wrist travel 1.44 m (anatomy) vs 15.23 m (old rule)**; keystrokes using the wrist **13% vs 65%**. The point of the anatomy model is that the wrist *rotates first* and only *slides* when rotation is insufficient — the old rule over-counts wrist work by ~10×.

## 2. The geometric / biomechanical model

Source: the [Hand anatomy](https://thetypingcat.com/lab/hand-anatomy) page (published formulas + parameters) and the site's shipped JS chunk `/_next/static/chunks/97028762a04854c0.js` (minified; constants verified there).

### Skeleton dimensionality

- **Per finger: 4 bones** — metacarpal, proximal, middle, distal phalanx (a thumb entry exists for completeness). Bone lengths **auto-scale from hand length** (wrist crease to tip of middle finger) using "standard proportions (Buchholz et al., 1992)" until overridden by hand. Proportions hardcoded in the JS, as fractions of hand length:
  - index `[0.374, 0.265, 0.143, 0.097]`, middle `[0.373, 0.277, 0.170, 0.108]`, ring `[0.336, 0.259, 0.165, 0.107]`, pinky `[0.295, 0.206, 0.117, 0.093]`, thumb `[0.251, 0.196, 0, 0.158]`.
  - At the default "Medium" profile (180 mm hand): metacarpal 67.3, proximal 47.7, middle 25.7, distal 17.5 mm.
- The reach computation is **2D planar (top view)** per finger. 3D only enters through the knuckle-height constraint below; the separate [3D hands](https://thetypingcat.com/lab/hands-3d) page is a *visualization* driven by the same parameters (hand sits higher/lower with knuckle height, further back/forward with curl and bones, turns at the wrist by the resting angle).

### Joint ranges & hand parameters (defaults at Medium profile)

MCP flexion 90° / extension 20°; MCP side spread (abduction) 20° index (defaults 20/15/15/25 by finger); PIP flexion 100°; **DIP follows PIP at 0.67×** (the fingertip joint can't move on its own); fingertip angle limit 125° (past 90° you strike with the nail side); wrist radial deviation 20° / ulnar 30°; resting wrist angle (straight on a neutral setup); wrist pitch allowance ±15° ("lets knuckles rise or drop ±15.7 mm while reaching"); knuckle height 30 mm above key tops; home-row curl 50% (0% = long and flat, 100% = fully curled); comfort factor 0.90. Parameter ranges (JS): handLength 140–230 mm, bones per-joint ranges, flex 40–110, ext 0–45, abd 5–40, pip 40–120, dip 0.3–1, tipLimit 90–140, radial 5–35, rest −15–25, ulnar 10–45, pitch 0–30, knuckleHeight 15–60, curl 0–100, comfort 40–100, weight 0.5–3.

### How the home pose is solved

Published verbatim on the Hand anatomy page ("How it's calculated"), confirmed in the JS:

```
Pose (MCP a, PIP b, DIP = k·b, comfort c):
 x = L1·cos a + L2·cos(a+b) + L3·cos(a+b+k·b)
 z = L1·sin a + L2·sin(a+b) + L3·sin(a+b+k·b)
 keep if |z − H| ≤ MC·sin(c·pitch)
   and 15° ≤ a+b+k·b ≤ tip limit

Reach:
 home = xmax − curl·(xmax − xmin)
 fwd = xmax − home   back = home − xmin
 side = home·sin(c·spread)   R = MC + home
```

Implementation details from the JS: a **brute-force grid search** over MCP angle (−ext·c … +flex·c, 2° steps) × PIP (0 … pip·c, 2° steps), DIP coupled as `k·b`; the three phalanx chain gives the fingertip (x, z) relative to the knuckle; poses are kept when the fingertip stays within the knuckle-height band (`|z − H| ≤ MC·sin(c·pitch)`, plus 1.5 mm slack in code) and the total finger angle is within [15°, tipLimit]. `home` is the x-position a `curl`% of the way from the fully-extended end toward the curled end; the chosen pose minimizes `|x − home| + 0.3·|z − H|`. Results are memoized on the full parameter tuple (cache capped at 400 entries).

### "Finger-only" vs "with wrist rotation" vs "with wrist move"

For a key at offset (dx, dy) from the finger's home key (rotated into the hand frame by the board's angle for that side), with forward reach `p` (fwd or back) and sideways reach `u` (side):

1. **Finger only (`f`)** — inside the reach **ellipse**: `(dy'/p)² + (dx'/u)² ≤ 1`, where `dy'`/`dx'` are the rotated forward/lateral components. No wrist involvement.
2. **Wrist rotates (`w`)** — outside the ellipse but inside the *rotation-extended* envelope: `side' = side + R·sin(c·deviation range)` (R = wrist-pivot-to-fingertip distance = metacarpal + home reach). Required rotation `θ = asin(need / R)`, where `need` is the lateral excess (clamped to what rotation can supply). If `(dy'/side')² + (dx'/p)² ≤ 1`, the key is reachable by rotating the wrist by θ (radial or ulnar, depending on side).
3. **Wrist moves / slides (`t`)** — beyond even that: the hand **slides** by `d·(1 − 1/√e')` where `e'` is the normalized ellipse equation of the extended envelope and `d` the straight-line distance. The slide is counted as wrist travel. With the wrist set to "Anchored", such keys are flagged unreachable (`x`) instead.

**Board-induced wrist bend.** On one-piece boards the wrist sits pre-deviated toward the pinky before pressing — "about 14° on a standard one" — which *uses up ulnar range* (page example: 34.1° radial and 15.9° ulnar left at defaults). The JS computes this bend per side from the geometry's hand angle and home spread (`S()`), then available ranges become `radial + rest + bend` / `ulnar − rest − bend`. **Split boards** (flagged `apart` in the geometry data) get **zero** bend — separate halves "sit straight"; angled halves like Alice take some of the bend back.

### Finger → key map

Default standard touch-typing map over 12 grid columns: `[Lpinky, Lring, Lmiddle, Lindex, Lindex, Rindex, Rindex, Rmiddle, Rring, Rpinky, Rpinky, Rpinky]`; every key can be reassigned to any of the 8 fingers in the UI, and the map is saved with the profile.

## 3. How layout geometry feeds in

The [Keyboard geometry](https://thetypingcat.com/lab/keyboard-geometry) reference page supplies **real key positions (x, y in mm at 1u = 19.05 mm)** for **15 keyboard shapes**, which is the *only* way geometry enters the travel math:

1. ANSI / ISO row-staggered (rows offset 0.5u / 0.25u / 0.5u; in the JS, ANSI row offsets are `[0, 0.5, 0.75, 1.25]·pitch`),
2. Alice (halves angled ≈10° each), Arisu (65% Alice),
3. **Ortholinear** (no stagger, 2u space, MIT),
4. **Column-staggered split** (each column offset by finger length), split row-staggered, split ortholinear,
5. Concave keywell, Dactyl Manuform, radial/fan-shaped, butterfly/palm-shaped, angled column-staggered unibody, shallow contoured keywell, splayed column-staggered.

- **Stagger / column-stagger / ortholinear** are all just different key-position datasets; the reach math is geometry-agnostic. Non-ANSI geometries scale their key data by `pitch/19.05` so key pitch is a user parameter.
- **Split** additionally sets an `apart` flag → no board-induced wrist bend, halves move freely (each half gets its own slide vector and wrist state in the simulation).
- **Tenting is NOT modeled.** The geometry notes say boards are "shown flat and parallel. Users usually splay (rotate) and tent the halves; the key grid inside each half stays standard", and for the Dactyl Manuform: "The real board is sculpted and tented, so plan distances are shorter than travel." This is an acknowledged limitation — the model is a top-view plane.
- **Accuracy disclaimer (site's own):** key sizes, row stagger and grid counts follow standard layouts, but "angles, column offsets and thumb-cluster positions on ergonomic boards are approximations from public photos and layouts (marked ≈)".
- **Missing-key/layer rules:** digits are typed from the top row (1 from Q … 0 from P), `- = [ ] \ '` from Y/J/K/U/I/O/H; a layer key (Lower/Raise/Fn, or a spare thumb key) is held by the other hand's thumb and *that thumb's trip counts as travel*; on thumb-cluster boards Space and Shift move to the thumbs; angle-mod layouts are typed straight on boards without row stagger.
- Layouts compared: QWERTY, Dvorak, Colemak, Colemak-DH, Workman, Workman Programmer, plus user **custom layouts** (server API `/api/custom-layouts`); any layout × any keyboard, ranked by finger travel. Example ranking (Medium hand, sample text): Workman/Ortholinear 76.14 m (−50% vs QWERTY/ANSI 150.88 m) down to Dvorak/ANSI etc. — 18 pairs shown.

## 4. Reusability for kbmodel's Rust core

**Directly reusable as a model design** (the formulas are published; see §5 on licensing):

1. **The metric set is exactly what a strain-scoring core wants** and every metric is a pure fold over the keystroke stream with tiny state (previous position per finger, previous wrist turn/slide per hand): fingertip travel, effort-weighted travel, wrist turn, wrist slide, wrist-using share, same-finger, alternation, home-row share, per-finger split. kbmodel already owns corpus n-grams and text pipelines (Oxeylyzer fork), so the input side exists.
2. **The home-pose solver is a small brute-force grid search** (MCP × PIP at 2° steps, DIP coupled at 0.67×, ~35×50 ≈ 1750 candidate poses per finger) with cheap closed-form constraints — trivially portable to Rust, vectorizable, and memoizable per hand-profile (the site memoizes on the parameter tuple, cache ≤ 400).
3. **The reach classification is closed-form** given the envelope (ellipse test → asin rotation → slide fallback), so per-keystroke cost is negligible; the whole simulation is O(keystrokes).
4. **The hand-profile schema is a clean config**: hand length → bone proportions, joint ranges, curl, comfort, per-finger weights, wrist modes (Floating/Anchored), after-key mode (Return home / Stay on key), finger→key map, with documented ranges and a versioned JSON export (`version: 1`, per-side `L:`/`R:` overrides). Maps straight onto Rust config structs + serde.
5. **The "old rule" is a useful cheap baseline** (wrist work beyond one key pitch) for regression tests and as a floor metric.

**Gaps / caveats for kbmodel:**

- **No tenting, no 3D reach** — top-view plane only; the site itself flags plan distances as under-estimates for sculpted boards.
- **No force/dynamics model** — "effort" is a static per-finger weight, not pressure, velocity or fatigue; no learning/practice effect (the site says "layout matters less than practice").
- **The 15-shape key-position dataset is proprietary** and not downloadable. Standard geometries (ANSI/ISO/ortho/column-stagger) are reproducible from pitch + stagger rules; ergonomic-board angles are the site's own ≈-marked approximations anyway, so kbmodel would want its own geometry data (or accept the same approximation caveat).
- The anthropometric proportions come from a paywalled paper (§6), though the exact numbers used are visible in the site's JS; ticket [Survey hand-anatomy parameterization sources for the configurator](https://github.com/AndrewSlawinski/kbmodel/issues/5) should pick up the primary-source question.

## 5. Open / closed source status

**Closed source.** The Typing Cat is a commercial product (Pro/Family plans, discount banners, "© {year} … All rights reserved" footer, Next.js app deployed via Vercel-style pipeline). Evidence:

- No public repository: `gh search repos thetypincat` / `thetypingcat` returns only third-party speed-test bots/automations (none affiliated); GitHub user `TheTypingCat`'s single repo is an unrelated Dota 2 hero viewer.
- No license text for the lab tools; the model's *implementation* ships only as minified JS bundles.
- **However**, the model is fully specified in prose on the Hand anatomy page ("How it's calculated" formulas, parameter defaults, and the worked example), and all constants are visible in the shipped bundles. The formulas and parameter values are facts; kbmodel can **reimplement from the documented spec** without copying the site's code. Copying the JS verbatim would be a copyright problem (all rights reserved), so treat the page + this document as the spec and write fresh Rust.

## 6. Sources

- [Compare layouts](https://thetypingcat.com/lab/compare-layouts) — metric UI, legend definitions ("Finger travel… When the hand slides to a far key, that part counts as wrist travel, not finger"), ranking table, baseline comparison.
- [Hand anatomy](https://thetypingcat.com/lab/hand-anatomy) — all hand parameters, reach map, per-finger reach table (Back/Forward/Side/Wrist R), "Effect on the 1-minute test" old-rule vs anatomy table, **"How it's calculated"** formula block, Buchholz citation, profile/JSON-export notes.
- [Keyboard geometry](https://thetypingcat.com/lab/keyboard-geometry) — the 15 shapes, 1u = 19.05 mm, accuracy disclaimer, layer/thumb rules, "shown flat and parallel" (no tenting) notes.
- Site JS bundle `/_next/static/chunks/97028762a04854c0.js` (deploy `dpl_BHhVWomFBK2jKtYoEvTGXF7HJyX9`, site commit `ef9a7e4`, 2026-12-22) — verified: bone proportions, parameter ranges/defaults, effort weights `{index:1, middle:1, ring:1.2, pinky:1.5}`, envelope solver, key classification (f/w/t/x), the per-text accumulator (Return-home vs Stay-on-key), old-rule computation, ANSI row offsets `[0, .5, .75, 1.25]`, default finger map, memoization.
- GitHub checks: `gh search repos thetypincat|thetypingcat`, `gh api users/TheTypingCat/repos` — no official repo (2026-12-22/23).
- **Buchholz B, Armstrong TJ, Goldstein SA. "Anthropometric data for describing the kinematics of the human hand." *Ergonomics* 35(3):261–273, 1992.** doi:[10.1080/00140139208967812](https://doi.org/10.1080/00140139208967812) — the "Buchholz et al., 1992" cited by the page for bone proportions (page gives no link; identified via Crossref; not independently verified against the paper text from this host — search engines were unreachable, Crossref worked).
- Related conceptual ancestor: Buchholz B, Armstrong TJ. "An Ellipsoidal Representation of Human Hand Anthropometry." *Human Factors* 33(4):429–441, 1991. doi:[10.1177/001872089103300405](https://doi.org/10.1177/001872089103300405) — matches the elliptical reach-envelope idea.
