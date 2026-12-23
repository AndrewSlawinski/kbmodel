# Ergonomics axes are independent and labelled; there is no composite score

kbmodel scores typing ergonomics across several dimensions. The existing `rank_metric` folds corpus n-gram statistics into one "higher = more strain" number, and the ergonomics-model scope decision (ticket #4) adds four more axes (geometric travel, form factor, speed prediction, wrist-posture exposure). We decided the axes stay **independent** — each a named dimension with its own metrics and a **validation tier** (validated / proxy / heuristic) surfaced in the UI — and that we will **not** build a cross-axis composite "ergonomics score".

The n-gram weights are already unsourced heuristics, and the validated→heuristic gradient across axes is steep. Folding geometric and proxy axes into a single blended number would launder unsourced weights into an apparently authoritative score and hide which numbers can claim what. The visualisation drill-downs (#15) want per-axis numbers anyway, so independent axes serve both honesty and the UI.

## Considered Options

- **One composite ergonomics score** — rejected: obscures the validation tiers, repeats the unsourced-weight problem, and invites over-claiming.
- **Independent axes without validation labels** — rejected: presents proxy/heuristic numbers with the same authority as validated ones.

## Consequences

- Every axis carries a validation tier, and the UI surfaces it.
- Adding an axis is additive — no re-weighting of a composite.
- #15's drill-downs consume per-axis data, not a single score.
