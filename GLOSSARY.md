# kbmodel

Keyboard-layout ergonomics: modelling layouts and form factors, scoring typing strain from corpus n-grams, and the native-Rust GUI lab planned on top of `kbmodel-core`.

## Language

**Live remap**:
System-wide remapping, active while the app runs: physical keys produce the active layout's characters everywhere, not only inside the app's own capture. Linux-only by decision; cross-platform remapping is out of scope.
_Avoid_: key remapping (too generic), in-app remap (a narrower, distinct concept — the app's own capture following a layout; do not conflate)

**Reference layout**:
The pinned US QWERTY system layout that **live remap**'s emission plans are computed against. The compositor's active layout cannot be read at runtime on Wayland, so remap correctness silently depends on the system actually matching the **reference layout** — the contract is a standing in-app notice, not enforcement.
_Avoid_: anchor layout, system layout (ambiguous — the user's actual layout may differ)

**Emergency chord**:
A reserved physical key combination checked against the raw input stream before any remap logic; firing it while **live remap** is active restores system typing immediately and exits the app (v1: Ctrl+Space+Esc — collision-free with every layout grid).
_Avoid_: panic key, kill switch (the documented out-of-band escape — SSH, a second keyboard — is a separate concept)

**First-class axis**:
An ergonomics dimension that gets its own named home in the model — its own metrics, its own input interface, and its own **validation tier** — rather than being folded into another axis. kbmodel's five first-class axes are **sequence strain**, **geometric travel**, **form factor**, **speed prediction**, and **wrist-posture exposure**. Being first-class is a scope statement, not a sequencing one: a first-class axis does not have to ship first.
_Avoid_: primary axis, main metric, core score

**Sequence strain**:
The **first-class axis** computed from corpus n-grams (single, bigram and trigram occurrence) — same-finger load, rolls, redirects and skipgrams. This is the existing scoring system.
_Avoid_: n-gram score, statistical strain

**Geometric travel**:
The **first-class axis** measuring fingertip movement and reachability from key positions plus the **hand profile** — travel distance, wrist turn, reach classification. A geometric proxy, not an outcome-validated strain measure.

**Form factor**:
The **first-class axis** capturing board shape — ANSI / ISO / ortho / column-stagger / split, and later tenting. It moves key positions and so feeds every geometric axis; parsed today (`KeyboardType`) but not yet wired into scoring.

**Speed prediction**:
The **first-class axis** predicting typing performance (keying time, WPM) from geometry via Fitts/KLM-class models. It predicts performance, not strain — a fast layout is not automatically a comfortable one.

**Wrist-posture exposure**:
The **first-class axis** quantifying wrist deviation/extension exposure (angle × time) as a risk proxy. Shipped with an explicit caveat: an exposure proxy, never a disease prediction.

**Travel mode**:
The assumption underneath **geometric travel**: return-home (every keystroke is a round trip from the finger's home key) or stay-on-key (distance between consecutive key positions). Both are model-level predictions; an individual typist's real travel needs real-time hand monitoring — future work, out of scope. The choice is an analysis/run setting of the geometry axis, never a **hand profile** field — it describes the prediction, not the hand (#6).
_Avoid_: travel type, movement mode

**Effort weight**:
Per-finger weighting applied to **geometric travel** (default index 1.0 / middle 1.0 / ring 1.2 / pinky 1.5). A **modelling** parameter, not an anthropometric one — configurable through the **hand profile**, and a placeholder heuristic until research grounds it in real-world data.
_Avoid_: finger strength, effort factor

**Hand profile**:
The input interface describing the hand: anthropometric parameters (bone lengths, joint ranges) plus **modelling parameters** (curl, comfort, **effort weight**). **Hand length** is the single primary anthropometric input — bone segment lengths derive from it via Buchholz-style fractions; defaults come from the ANSUR II presets. The ergonomics model consumes it, the configurator (#6) exposes it: versioned JSON, one profile for both hands, every parameter carrying a **provenance tag**.
_Avoid_: hand model, hand preset

**Hand length**:
The canonical anthropometric input to the **hand profile**: the ANSUR II definition — stylion to fingertip (ADR 0006) — not the wrist-crease→tip measure the reference hand-anatomy site uses. The two differ by several millimetres; the presets anchor to ANSUR II directly, and any cross-site comparison carries the offset as a caveat.
_Avoid_: hand size (ambiguous), wrist-crease length (the non-canonical measure)

**Provenance tag**:
Per-parameter label on the **hand profile** recording where its value came from — `ansur-preset`, `measured`, `estimated` (derived from **hand length** via the fractions), or `user` — feeding UI labels and future validation tiers. Provenance says where a number came from; a **validation tier** says how well it is backed.
_Avoid_: source tag (generic), validation tier (an evidence label, not an origin label)

**Modelling parameters**:
The **hand profile** parameters that describe how the model predicts rather than how the hand is: curl, comfort, **effort weight**. Schema fields with documented defaults from day one, grouped under the configurator's "Advanced — modelling" section, always carrying heuristic labels (ADR 0001). Comfort stays reserved — a field without editing UI — until the axis that consumes it lands.
_Avoid_: anthropometric parameters (the opposite set), physical parameters (generic)

**Validation tier**:
The honesty label carried by every **first-class axis**: validated (outcome-study-backed), proxy (geometric/mechanistic but not outcome-validated), heuristic (community weights, no primary source). Surfaced in the UI so no number is over-claimed.
_Avoid_: confidence level, accuracy rating

## Typing test

**Layout emulation**:
The typing test's in-app physical→logical mapping: raw physical keycodes are mapped through the *selected* layout's character grid to the characters that get scored (MonkeyType's layout-emulator pattern, per #11). The only scoring path regardless of **live remap** state — with live remap active, system-delivered characters coincide with the emulation by construction (reference-layout contract). Conceptually the test's in-app remap: it scores what the selected layout would produce without changing what any application receives.
_Avoid_: layout emulator (MonkeyType's name — fine as prior-art reference), character mapping (too generic)

**Dual-stream event log**:
The typing test's event log and the remap seam's shared vocabulary: two parallel streams — produced characters (what the selected layout emits, including through **layout emulation**) and the raw physical stream (keycodes + modifier keys) — with monotonic-millisecond timestamps. Scoring derives only from the produced stream; the physical stream feeds ergonomics analytics and the overlay's divergence badge, and is never used for correctness. Types live in `kbmodel-core`.
_Avoid_: key log (too generic), input capture (an implementation detail)

**Wordlist tier**:
A frequency-ordered English wordlist bundled for the typing test (v1: 200 / 1k / 5k / 25k, default 1k), built from a Project Gutenberg frequency ranking validated against dwyl membership — not **MonkeyType-derived material** (ADR 0002). Distinct from **validation tier** (an axis-honesty label, ADR 0001): tiers rank vocabulary; validation tiers rank evidence.
_Avoid_: frequency tier (collides with validation tier), word list (generic)

## Licence and provenance

**MonkeyType-derived material**:
Material carrying MonkeyType's or monkeytype-offline's *expression*: their code, their bundled wordlists and assets, and copies or mechanically reformatted derivatives of them. kbmodel carries none of it (ADR 0002); the typing-test mechanics are reimplemented from observed behaviour instead. *Behaviour and facts* — scoring formulas, event-log patterns, test flow — are not MonkeyType-derived material.
_Avoid_: GPL material (wrong axis — copyleft status is not provenance), MonkeyType code (too narrow)

**PD-core**:
The default that corpus n-gram tables derive only from public-domain / CC0 sources; CC BY-SA material stays in a quarantined lane that never feeds the tables (ADR 0002). #14 tightened the reading: strict PD/CC0, CC BY included in neither lane for v1 (ADR 0005).
_Avoid_: open-data core, permissive-only

## Corpus pipeline

**Corpus conformance**:
The gate stack — language ID, minimum length, quality heuristics, dedup — that scraped text must pass, on raw text, to be eligible for the n-gram tables. Only **PD-core** sources may feed the tables; conformance is per-build and recorded in a **provenance manifest** (ADR 0005).
_Avoid_: data cleaning (generic), quality gate (implies a single gate)

**Canonical normalisation**:
The single text convention every conformant text undergoes before n-gram counting — lowercase, the 37-key alphabet (a–z + 11 punctuation), no space or digit keys, normalised probability maps. The contract of `static/language_data/english.json`, canonical for all regenerated tables (ADR 0005).
_Avoid_: tokenisation (a different step), text format

**Provenance manifest**:
The committed per-build record — sources with licences, retrieval dates, content hashes, gate pass/reject counts, dedup survivors, pipeline version — that makes the **PD-core** claim verifiable rather than asserted (ADR 0005).
_Avoid_: data dictionary, changelog

**Domain tag**:
A flat best-effort category (general, literary, technical, legal, medical) assigned to conformant text for register-balance reporting. Metadata, never an intake gate; tags keep per-domain table slicing a future option that needs no convention change (ADR 0005).
_Avoid_: category (overloaded with keyboard categories), corpus label

**Register mix**:
The spread of text registers (literary, encyclopedic, governmental, …) a corpus draws from. The v1 **PD-core** sources yield a literary/encyclopedic/governmental mix; conversational and news registers are licence-excluded, so the bias is accepted and documented rather than compensated (ADR 0005).
_Avoid_: domain spread, text variety
