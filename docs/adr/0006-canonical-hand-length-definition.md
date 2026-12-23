# The canonical hand length is the ANSUR II definition

The hand-anatomy configurator (issue #6) takes **hand length** as the single primary anthropometric input to the **hand profile**: every bone segment length derives from it via Buchholz-style fractions, the shipped presets anchor to it, and the future self-measurement protocol will instruct users to measure it. Two definitions are in circulation and differ by several millimetres: ANSUR II measures stylion→fingertip (a bony landmark), while the hand-anatomy reference site (thetypingcat.com/lab/hand-anatomy) uses wrist crease→fingertip (a soft-tissue landmark), and the Buchholz 1992 fractions the estimator ships against are attributed to neither with certainty (#5's survey flagged the gap; verification is the carry-forward ticket from #6). A standing standard chosen after profiles and protocols exist would be costly to change, so #6's grilling pinned it down first.

**Decision: the canonical hand length is the ANSUR II definition — stylion to fingertip** (per #5's verified extraction of the NATICK/TR-15/007 hand tables). Consequences: the six shipped presets (F/M × P5/P50/P95) anchor directly, with no conversion; the estimator consumes measurements taken per the canonical definition; the wrist-crease offset (several mm) is recorded as a caveat for any cross-site comparison against the reference model's published numbers; and the Buchholz verification must establish which definition the paper's fractions assume — any offset is absorbed into the fractions as a documented data fix, never into a silent unit switch.

## Considered Options

- **Wrist crease→fingertip (the reference site's definition)** — rejected: a soft-tissue landmark is ambiguous to reproduce, and every ANSUR-anchored preset and measurement would need a conversion step.
- **Both definitions with a conversion table** — rejected: two sources of truth; every imported number carries a silent-bias risk.
- **Defer until the Buchholz verification lands** — rejected: the presets and the measurement protocol are blocked on it; verification can establish Buchholz's definition, but it cannot choose ours.

## Consequences

- The GLOSSARY carries **hand length** as a defined term; this ADR is the citation the configurator build ticket points at.
- Saved profiles and future measurement protocols are definition-stable; switching later would be a `schema_version` event, not a quiet rebase.
- Cross-site comparisons (against the reference model's published figures) carry the definition-offset caveat wherever they appear.

## Verification outcome (2026-12-24)

Verification (#17, closed same day — the owner supplied the paywalled paper) established that the Buchholz 1992 fractions assume **distal wrist crease → tip of the long finger**: the reference site's definition, not the canonical one. No held source quantifies the stylion↔crease offset; worst-case effect on the longest segment ≈ 0.46 × offset (~2 mm at a 5 mm offset), below key pitch (19.05 mm). Per this ADR's absorption clause, the offset is carried as a **documented uncertainty on estimated values**, not a fabricated numeric correction. **Owner decision 2026-12-24: keep stylion as canonical — this ADR stands as committed, no amendment.** Findings: `docs/research/buchholz-fraction-verification.md`, branch `research/buchholz-fraction-verification`.
