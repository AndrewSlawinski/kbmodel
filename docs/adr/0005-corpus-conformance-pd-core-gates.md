# Corpus conformance: a strict PD core, a gate stack, one canonical English table

kbmodel's `LanguageData` n-gram tables need a text source that survives shipping under Apache-2.0, and issue #14 decided what makes scraped text conformant, how its domain is categorised, and how accepted text regenerates the tables. Research #13 surveyed sources, licences and methods; ADR 0002 set the PD-core default and proved the five shipped tier files MonkeyType-derived. The grilling settled on **strict PD/CC0 sources only** — Project Gutenberg, Standard Ebooks, govinfo (US Code, Federal Register) — filtered through a **gate stack** (language ID, length, quality, dedup) applied to raw text, normalised to **one canonical convention** (the english.json contract) and emitted as **one combined `english.json`** with a **committed provenance manifest**. Domain is flat best-effort metadata, never a gate.

## Strict PD/CC0, not "no copyleft"

ADR 0002's rationale excluded copyleft (CC BY-SA's share-alike vs Apache-2.0), but the glossary's **PD-core** says "public-domain / CC0 sources *only*" — CC BY (arXiv CC-BY papers, PMC's CC-BY buckets) sits in that gap. #14 stays **strict**: v1 tables derive only from PD/CC0 text, so shipped data carries zero attribution obligations and the published glossary term stays true. The CC-BY lane is a documented future expansion, not a v1 option. Accepted consequence: **no medical or modern-technical sources** — medical vocabulary enters only as lexicon tags on the old medical/regulatory texts Gutenberg and govinfo happen to contain.

## Register bias accepted, not compensated

The clean core is literary/encyclopedic/governmental; the registers people actually type — conversational, news, subtitles — are exactly the licence-excluded ones (Reddit, OpenSubtitles, TED per #13). #14 **accepts and documents** that bias (manifest + this ADR) instead of compensating: no dialogue-weighted sampling, no licence-bending. Corollary: **no artificial volume cap** — a curated subset would reintroduce the rejected register sampling, so everything that passes the gates enters, sources pinned by hash for reproducibility.

## One canonical normalisation convention

The legacy files drifted across alphabets (26/28/37 keys). Every regenerated table uses **english.json's contract**: lowercase only; a–z plus the 11 punctuation keys ` ' , - . / ; = [ \ ] `; no space or digit keys; normalised f32 probability maps; 2-char skipgram endpoint keys. Exact generation semantics are **recovered from the oxeylyzer lineage in git history** (`text_ngrams.rs` @ `fa7b47c`, a char sliding-window counter with chunk carry; `corpus_transposition.rs`/`text_data.rs` preprocessing); where history is genuinely ambiguous, out-of-alphabet characters are **dropped without splitting** (consistent with the no-space-keys contract).

## The gate stack

Applied in order to **raw text before normalisation**; thresholds are starting points, tuned empirically during validation runs:

1. **Language ID** — fastText lid.176 per document, discard below C4-style English confidence (their 99% precedent) plus a function-word sanity check. Gutenberg is multilingual; this drops foreign volumes.
2. **Length** — minimum ≈200 words; below that LID/quality signals are weak and n-gram contribution negligible.
3. **Quality** — C4/T5-style heuristics (line-length distribution, ellipsis overuse, lorem-ipsum-class strings, repeated-line ratio) + **per-source boilerplate stripping** (PG header/footer and licence block, SE colophon, Gutenberg index pages) + an out-of-alphabet character-ratio cap.
4. **Dedup** — exact shingle hashing + MinHash LSH (datasketch; Lee et al. 2021), **cross-source aware**: Standard Ebooks re-editions overlap heavily with Gutenberg, and the **SE copy wins** (human-proofed over machine-generated); within a source, deterministic first-occurrence by content hash. The old `english*`/tier files are **not** a dedup baseline (undocumented provenance, being replaced); a one-off distribution-shift sanity check (old-vs-new top n-grams) covers regression instead.

**KenLM perplexity banding is deferred past v1**: it guards web-crawl junk — C4's world — while PD/SE/govinfo text is already clean; a trained LM in the v1 toolchain is cost without proportional benefit. It is the documented first gate to add if sources ever expand to crawl-derived text.

## Domain tags are metadata, not a gate

Every conformant document gets a best-effort **domain tag** from a flat five-category set — `general` (default/fallback), `literary`, `technical`, `legal`, `medical` — produced by an offline lexicon/keyword heuristic tagger (#13 found heuristics trustworthy for exactly these categories; academic/financial fold into general/technical; news/conversational/social are excluded — no clean source and noisy classification). Tags are **never an intake gate** — rejecting untaggable text shrinks the corpus for no benefit — they feed register-balance reporting and keep per-domain table slicing a future option needing no convention re-decision. **No LLM in the pipeline**; LLM assistance is limited to offline label bootstrapping and spot-checks. Precision is measured, not promised: validation runs spot-check per-category precision (reported in the manifest), and a category that cannot show ≳0.8 is **demoted into `general`** rather than ship a misleading tag. The `general` fallback guarantees totality; the set is closed for v1 but extensible metadata-only later.

## One combined table, validated three ways

The pipeline emits **one canonical `english.json`** — all gated text pooled before counting — keeping the existing schema and `language: "english"` value so `Session` and config work unchanged. Per-domain tables were rejected for v1: the app scores one file at a time, slices are thin (medical especially → sparse, unstable trigrams), and per-domain strain ranking is a product decision for the GUI ticket. **No domain-specific strain scores in v1.** Correctness is proved in three layers: (a) **convention diff** — regenerate from a known small PD corpus and diff schema/key-formats/probability sums against english.json's contract; (b) **semantic recovery** — regenerated statistics match the oxeylyzer-lineage generator on identical input text; (c) **sanity** — top bigrams land in the th/he/in class and char distributions track published English stats. The characterization-test golden stays english.json until the new tables ship; the golden swap is a separate commit in the build ticket.

## Replacement, purge order, and v1 exclusions

Per ADR 0002's promise: the MonkeyType-derived tier files (1k/5k/10k/25k/450k) stay **keep-and-deprecate until the replacements commit**, then are deleted; the `english2.json` slot is **retired** (one canonical table replaces both; verified safe — the config default language is `"english"`); the **filter-repo history purge is a separate follow-up after replacement** (one history rewrite, done last — purging earlier would erase the very files the provenance dig cites). Typing-test **wordlists** (200/1k/5k/25k per #12) are separate committed assets with their own build script, not LanguageData tables. **Quote mode is excluded from v1** — #12's "quote graduates with #14" path closes for v1; a future revisit can source from the same PD-core corpus. Cadence is **on-demand reproducible rebuild** (committed scripts, pinned sources), not periodic CI. This ticket decides **criteria only**: pipeline implementation (language, repo layout, tooling) is a follow-up build ticket, per the map's "execution happens in follow-up sessions".

## Considered Options

- **PD + CC BY with attribution manifest** (arXiv CC-BY, PMC buckets) — rejected for v1: attribution obligations on shipped data, and the glossary's PD-core wording is stricter than ADR 0002's copyleft rationale; reopening it would make the published term false. Documented as a future expansion lane (would need a new ADR, not a silent pipeline change).
- **Wikipedia/Wikisource extracts** (#13's Option A) — rejected: CC BY-SA is quarantined by ADR 0002, which resolved the punt #13 left.
- **C4 / RefinedWeb** (#13's Option C) — rejected: ODC-By + Common Crawl ToU binding, HIGH risk, and crawl junk would force the perplexity gate this ADR defers.
- **Per-domain LanguageData tables in v1** — rejected: thin slices, sparse trigrams, one-file-at-a-time scoring; the GUI ticket owns the product question.
- **Perplexity banding in v1** — rejected: toolchain cost without proportional benefit on clean sources.
- **A curated Gutenberg subset** — rejected: register-sampling compensation in disguise; gates + dedup handle quality and volume is not a constraint.
- **Deciding quote-mode sourcing now** — rejected by the owner: quote mode is out of v1.

## Consequences

- The **provenance manifest** is committed per build (sources + licences + retrieval dates + content hashes + doc counts, gate pass/reject counts, dedup survivors, pipeline version, convention id) plus a human-readable summary — the audit trail that makes "PD-core" verifiable rather than asserted. In-app credit is a short trademark-safe note ("texts from Project Gutenberg and Standard Ebooks"); its display mechanics belong to the UI ticket.
- The build ticket inherits a decision-complete criteria set: gates, thresholds-as-starting-points, the canonical convention, the three validation layers and the manifest schema. Its remaining freedom is implementation (language, layout, tooling) and empirical threshold tuning.
- Git history still carries the MonkeyType-derived tier files until the purge runs — the keep-and-deprecate interim is ADR 0002's accepted state; the purge is sequenced after replacement rather than "after #14".
- Domain-specific strain scoring, if ever wanted, starts from persisted tags and a slicing pass — no convention or gate re-decision.
