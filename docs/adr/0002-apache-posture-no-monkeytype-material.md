# kbmodel stays Apache-2.0 and carries no MonkeyType-derived material

kbmodel is Apache-2.0 (`LICENCE.md`, inherited from the oxeylyzer lineage). MonkeyType (`monkeytypegame/monkeytype`) and its offline fork (`Morteza-NW/monkeytype-offline`) are GPL-3.0, and the planned typing-test feature (#12) wants MonkeyType-style mechanics and wordlists. Ticket #8 decided the posture. We stay **Apache-2.0** and carry **no MonkeyType expression**: no code, no bundled wordlists or assets, no copies or mechanically reformatted derivatives of them. *Behaviour and facts* — scoring formulas, event-log patterns, test flow — are free: the mechanics are reimplemented from the behavioural spec that research #11 produced, and wordlists are sourced independently (Project Gutenberg frequency ranking + dwyl/english-words, Unlicense; tier sizes and filtering are #12/#14 details).

The repo's history is ~350 commits by the original author (Luc Oerlemans, "Oxey") against 43 by the current owner, so any posture change would have wanted his blessing on top of everything else; staying put is the only option that leaves the existing licence situation untouched. Grey areas are re-derived from public sources: the physical-code→character mapping from public layout data, JSON schema shapes where functionally necessary, and the offline fork's persistence design used as a *spec* — reading GPL code to write a spec is research, not carrying.

## Clean-room process

Research #11 observed MonkeyType's behaviour and documented it (mechanics checklist, scoring semantics, wordlist licensing status — `docs/research/monkeytype-mechanics.md` on the `research/monkeytype-mechanics` branch); that document is the research input, not the implementation artefact. A standalone **mechanics spec** — requirements written from observed behaviour, never from MonkeyType's expression — is what #12 implements. Standing rule: implementers work from the mechanics spec with no MonkeyType source in view; no MonkeyType file is ever committed to the repo or the build environment (transient local use tolerated, never relied upon). A clean tree plus clean history is the audit proof.

## PD-core default

Corpus n-gram tables derive only from public-domain / CC0 sources. CC BY-SA material (Wikipedia/Wikisource extracts, if they enter the pipeline at all) stays in a quarantined lane that never feeds the tables — CC BY-SA's share-alike term is incompatible with Apache-2.0. This resolves the punt research #13 left to this ticket.

## The existing `static/language_data`

A provenance dig (2026-12-23) proved the five tier files (`1k/5k/10k/25k/450k.json`) are n-gram recomputations of MonkeyType's GPL wordlists: commit `c0bf1c1` ("add mt word lists", 2023-02-21) says so, and their character statistics match MonkeyType's 2023-02-20 snapshot at MAD 4–6e-6 (450k correlation 1.000000). A `450k.txt` that lived in the tree for exactly one day (June 2022) is 450,005 of MonkeyType's 450,006 words verbatim (+1,511 archaic extras), and a since-deleted `mt.json` is statistics of MonkeyType's quotes corpus. The four `english*` files are *not* MonkeyType-derived: they descend from an undocumented 2021 corpus ("iweb"; per the original author, "shai + some random books", and he said he wanted more transparent corpora — oxeylyzer#3).

Verdicts:

- **Tier files: replace** — recompute from the Gutenberg-frequency wordlists via the #14 pipeline. Interim: keep in the tree, deprecated (`Session` loads `language_data/<language>.json` at runtime; deleting them breaks the REPL and the analysis pipeline).
- **`english*` files: keep and document** — provenance caveat as above; re-source via #14's transparent-corpus pipeline.
- **History: covered by the promise** — a `git filter-repo` pass removes `450k.txt`, `mt.json` and the tier JSONs, timed as one pass after #14's replacement lands. The repo is unpublished, so the hash rewrite costs nothing now and everything later.

## Considered Options

- **(a) Carry MonkeyType material, ship the app GPL-3.0** — rejected: Apache-2.0 combines into GPL-3.0 one-way, so no consent is strictly needed, but it changes the licence promise for every user and contributor, inherits wordlists whose provenance MonkeyType never documented, and copyleft is a values choice the project has not made.
- **(c) Hybrid with process boundaries** — rejected: an integrated in-app typing test is a combined work; the aggregation defence covers genuinely separate programs at arm's length only. (c) collapses into (a) plus dual-licence maintenance.
- **Tree-only promise, history untouched** — rejected: a plain clone ships the verbatim GPL wordlist `450k.txt` in its object store; the promise's letter breaks.
- **Orphan-history reset** — rejected in favour of filter-repo: it discards the oxeylyzer lineage and the owner's commits for a cleanliness filter-repo achieves with the archaeology intact.

## Consequences

- #12 (typing-test scope) and #14 (corpus conformance) are unblocked; their inputs are settled: mechanics from the behavioural spec, wordlists from Gutenberg + dwyl, PD-core tables.
- Follow-up work (recorded here, not in this commit — execution happens in follow-up sessions per the map): the mechanics spec (#12 input), tier + `english*` re-sourcing (#14 pipeline), the filter-repo purge (after #14), and the CI licence audit (cargo-deny blocking GPL/AGPL dependencies, warning on other copyleft).
- `NOTICE` carries the provenance statements and the non-affiliation notice; the tier files are a deprecated interim until #14 replaces them.
- Any future dependency or contribution under GPL/AGPL is incompatible by construction; the audit enforces it.
