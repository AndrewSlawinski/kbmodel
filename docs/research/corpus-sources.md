# Corpus sources, legality and domain categorisation

Research ticket: [Research corpus sources, legality and domain categorisation (#13)](https://github.com/AndrewSlawinski/kbmodel/issues/13)
Feeds: [Decide corpus conformance criteria (#14)](https://github.com/AndrewSlawinski/kbmodel/issues/14) and [Decide licence posture for MonkeyType-derived material (#8)](https://github.com/AndrewSlawinski/kbmodel/issues/8)
Parent: [Map: kbmodel GUI application (#1)](https://github.com/AndrewSlawinski/kbmodel/issues/1)

Surveyed 2026-12-23 against primary sources (licence texts, corpus docs, ToS pages — links in §8).
Where a page was bot-blocked at survey time this is stated and the claim is marked accordingly.

---

## 0. TL;DR

- **A clean core exists**: Project Gutenberg + Standard Ebooks (US public domain; SE additionally CC0-dedicates its own work) plus Wikipedia/Wikisource extracts (CC BY-SA 4.0, attribution + provenance manifest). A v1 pipeline off these sources is low-risk.
- **Hard excludes**: Reddit (Data API Terms explicitly forbid ML/AI training use without rightsholder permission), OpenSubtitles (ToS: all rights reserved, commercial use prohibited), TED talks (CC BY-NC-ND), Books3/The-Pile's book component (piracy source), MIMIC (credentialed DUA, no redistribution).
- **Murky, not clean**: CC BY-SA share-alike on *derived n-gram frequency tables* — reasoned in §3: most likely SA does **not** attach (statistics are facts, not expression requiring permission; CC BY-SA §1(a) "Adapted Material" turns on whether the derivative use requires copyright permission), but the EU sui generis database right (CC BY-SA §4) and attribution prudence keep this genuinely unsettled. Conservative default: PD/CC0 core for anything shipped; SA-derived tables behind a provenance manifest and #8's decision.
- **Domain categorisation**: offline fastText-style linear classifiers + curated lexicons give trustworthy precision for technical / legal / medical / academic / financial; news / fiction / conversational are feasible but noisier. LLM tagging is best used for label bootstrapping and gate spot-checks, not bulk processing.
- **Existing corpus data is a provenance problem**: `static/language_data/*.json` arrived via undocumented merges in the O-X-E-Y/oxeylyzer lineage ("add monkeyracer and rstnoxey", "update englsh_repeat data"); no generator, no licence note, and the files mix running-text statistics with word-list statistics (§1). This is #8's core question, and the new pipeline should not inherit it.

---

## 1. What the corpus is today (verified from code + data)

### 1.1 Shape and normalisation

`kbmodel-core/src/language_data.rs` defines:

```rust
pub struct LanguageData {
    pub language: String,
    pub characters: HashMap<String, f32>,
    pub bigrams:    HashMap<String, f32>,
    pub skipgrams:  HashMap<String, f32>,   // gap-1 skip pairs
    pub skipgrams2: HashMap<String, f32>,   // gap-2
    pub skipgrams3: HashMap<String, f32>,   // gap-3
    pub trigrams:   HashMap<String, f32>,
}
```

Measured from the shipped files (`static/language_data/*.json`):

- **Every map is a normalised probability distribution — each sums to 1.0** (checked for english, english2, english_th, english_repeat, 450k, 1k). Values are probabilities, not raw counts.
- **Loader does no processing**: `Session` loads the JSON with a plain `serde_json::from_str` (`kbmodel-core/src/session.rs`); values are consumed as-is by `StatMatrices::compute`. A new pipeline must therefore emit the exact shape *and* do its own normalisation.
- **Scoring quirk (owner-confirmed design)**: `statistics.rs` scores both S2 and S3 against `skip2_map`; `skip3_map` is computed from `skipgrams3` but never read by the current ranker (see the design note in `statistics.rs` and the test `s3_dataset_scores_against_skip2_map_by_design` in `kbmodel-core/tests/characterization.rs`). The pipeline should still emit `skipgrams3` for shape compatibility.
- `allow_punctuation` is a scoring-time flag; the corpus maps themselves carry punctuation keys (see alphabet below).

### 1.2 Alphabet / case / space conventions (measured)

| file | `language` | distinct chars | alphabet |
|---|---|---|---|
| english.json (~904 KB) | english | 37 | `a–z` + `' , - . / ; = [ \] ` ` (11 US-layout punctuation) |
| english2.json (~1.1 MB) | english2 | 37 | same 37 |
| english_th.json | english_th | 38 | same + `þ` (thorn — Old/Middle-English-looking data) |
| english_repeat.json | english_repeat | 38 | same 37 + `@` |
| 450k.json (391 KB) | 450k | 28 | `a–z` + `'` + `-` |
| 1k.json | 1k | 26 | `a–z` only |
| 5k/10k/25k.json | 5k/10k/25k | 26–28 | `a–z` (+`' -` in 5k) |

Consequences:

- **Lowercase only.** No uppercase keys anywhere.
- **No space keys in any file** — spaces were stripped (or never counted) at build time. Whether n-grams were counted across word boundaries (words concatenated) or per-word cannot be determined from the data alone; the generator is not in the repo.
- **No digits** in any file. Punctuation inclusion varies by file (english/english2 keep 11 US-layout punctuation chars; the smaller files keep almost none).
- The 11 punctuation chars of english/english2 are exactly the US-QWERTY punctuation keys (backquote, minus, equals, brackets, backslash, semicolon, apostrophe, comma, period, slash). Digits, uppercase, space and other punctuation (`?!:"()@#…`) are absent.

### 1.3 The existing files are not one kind of statistic

- `english`/`english2` look like **running-text** statistics: top trigram `the`, top bigrams `th he in an er …` — standard English running-text order.
- `450k`, `5k`, `10k`, `25k` look like **word-list** statistics: suffix-heavy top trigrams (`ing ess ati ion nes` for 450k; `ion tio ent` for 5k/10k/25k) and — decisively — **`th` is absent from 450k's top-10 bigrams** (`er in es ti on te at re is an`), which running English text never produces. These look like n-grams over vocabulary/frequency lists (possibly each word counted once), not over prose.
- So the shipped family mixes two different statistical natures under one schema, with no documentation of which is which.

### 1.4 Provenance (relevant to #8)

- Git history: the data arrived through merges in the O-X-E-Y/oxeylyzer lineage — commits `867316e` "add monkeyracer and rstn-oxey", `47282ec` "update englsh_repeat data", `f616061` "Removing other languages and keeping it simple for now." No generator script, no corpus documentation, no licence note accompanies the files.
- MonkeyType itself (`github.com/monkeytypegame/monkeytype`, **GPL-3.0**) ships *word lists* (`frontend/static/languages/*.json`, schema `{name, rightToLeft, joiningScript, orderedByFrequency, bcp47, preferredFont, words}` per its `docs/LANGUAGES.md`) — **not** these n-gram maps. So the kbmodel files are not direct copies of MonkeyType's language files, but the lineage merges are undocumented and the "english_1k/…/450k" naming mirrors MonkeyType's language names.
- `rstn-oxey` and `monkeyracer` as named in the commits could not be resolved to public repos during this survey.
- **For #8**: whether the existing files may be kept (facts/statistics are generally not copyrightable, but the curation/selection could be claimed, and GPL-3.0 pipeline code in the lineage raises questions), regenerated, or replaced is exactly the licence-posture decision #8 must make. The new pipeline should record its own provenance from day one (§5.4).

### 1.5 What a new pipeline must emit

1. The exact `LanguageData` JSON shape above.
2. One documented normalisation convention (recommendation: the english.json convention — lowercase, `a–z` + a fixed punctuation set, spaces stripped, per-map sum-to-1) — **decide in #14** whether to keep spaces/digits and which punctuation set.
3. Validation: regenerate from a known corpus and diff against `english.json` (top-ngram agreement, char-frequency agreement within a few percent) to prove the convention was reverse-engineered correctly. Exact reproduction is impossible (the source corpus is unknown); distributional agreement is the practical bar.

---

## 2. Source survey

Verdict key: **CLEAN** = usable with no material obligations beyond care; **USABLE** = usable with attribution/provenance obligations; **CONDITIONAL** = usable only after per-document/per-corpus filtering; **MURKY** = do not ship without #8; **AVOID** = recommended against.

| Source | What it is | English coverage | Licence / ToS (key clauses) | Share-alike on derived n-grams | Typing-practice fitness | Verdict |
|---|---|---|---|---|---|---|
| Project Gutenberg | PD ebook archive (~70k+ texts) | Large; literary/classical, pre-1925 bias | Texts PD in US; "Project Gutenberg" is a registered TM (royalties for commercial use *of the name*; verbatim-copy rule for charging; strip PG references → unrestricted); a few thousand items still copyrighted, flagged in headers | N/A (PD) | Literary/formal register; archaic vocabulary; excellent letter stats | **CLEAN** (TM care; non-US PD caveat) |
| Standard Ebooks | Curated PD ebooks, SE's own work CC0 | Few hundred titles | Base texts US-PD; "Standard Ebooks releases all of the work we put in to each ebook into the public domain too … CC0 1.0" | N/A (PD/CC0) | Same literary bias, better-edited | **CLEAN** (cleanest) |
| Wikipedia (en) | Encyclopedia | ~7M articles; modern vocabulary | CC BY-SA 4.0 (+ GFDL dual for pre-2009-06-15 text; no invariant sections) | Murky-but-lean-safe (§3); attribution + provenance advised | Encyclopedic/formal; proper nouns, citations, tables; not conversational | **USABLE** |
| Wiktionary | Dictionary | Huge vocabulary, fragmentary text | CC BY-SA 4.0 + GFDL dual; quoted definitions may carry third-party rights (check entry policy) | Same as Wikipedia | Poor running text (headwords/glosses); skewed char stats; better as vocabulary source | **USABLE**, low fitness |
| Wikisource | PD + community texts | Moderate | User contributions CC BY-SA 4.0 + GFDL dual; hosts PD works (per-page status) | Same as Wikipedia | Literary (overlaps Gutenberg); prefer its PD works | **USABLE** |
| arXiv | Preprint server | Millions of papers; scientific | Per-paper submitter-chosen licence; metadata CC0; the default "arXiv.org perpetual, non-exclusive license 1.0" grants rights *to arXiv* and "limits re-use of any type from other entities"; authors may state another licence on page 1; versions differ | Per paper | Technical/scientific; heavy LaTeX/symbol noise to strip | **CONDITIONAL** (only explicit CC BY/CC0 papers) |
| PubMed Central OA Subset | Millions of full-text OA articles | Medical/scientific | "Creative Commons or similar license terms or with publisher permission"; buckets: commercial-OK (CC0, CC BY, CC BY-SA, CC BY-ND), NC-only (CC BY-NC/-NC-SA/-NC-ND), other; "License terms vary… refer to the license statement in each article"; bulk retrieval only via Cloud Service / OAI-PMH / E-Utilities / BioC API ("Systematic retrieval… through any other automated process is prohibited"); legacy FTP removed Aug 2026 | Per article (CC BY-SA articles → §3) | Clean clinical/scientific prose after markup strip | **CONDITIONAL** (filter permissive licences; sanctioned APIs) |
| S2ORC / Semantic Scholar | Academic graph + corpus | Very large | S2ORC "released under the ODC-By 1.0" (curation); repo warns to "double-check whether their intended usage … and its underlying contents is permissible"; original release was non-commercial | ODC-By attribution; underlying papers vary | Metadata/abstracts good; full text varies | **CONDITIONAL-OK** |
| OAG (Open Academic Graph) | Academic graph (KDD 2019) | Large | Repo code MIT; data dump via file-hosting links with no stated data terms; effectively dormant | Unknown | Not assessable | **MURKY/AVOID** |
| Common Crawl | Web crawl since 2008 | Petabytes | Site ToU: limited licence to access/use the Service; content "AS IS", no warranties; CC may remove content at any time. Data: CDLA-Permissive-2.0 (use/modify/share per terms; AS-IS). **Content = mixture of every site's licence, mostly unknown** | Unknown per page | Web-page register; needs heavy filtering | **CONDITIONAL** (volume source, highest risk) |
| C4 (allenai/c4) | Cleaned English CC extract | ~750 GB cleaned (T5 paper); web register | "released … under the terms of ODC-BY. By using this, you are also bound by the Common Crawl terms of use in respect of the content"; English-only via langdetect ≥99%; NL heuristics + extensive dedup (rules in tensorflow_datasets `c4.py`; T5 paper §3.2: bad words, curly-brace/ellipsis artifacts, lorem ipsum, <3 sentences/<5 words, …) | ODC-By attribution; CC ToU follows content | Closest to everyday internet text after cleaning; dedup still needed | **CONDITIONAL-OK** (cleanest crawl derivative) |
| RefinedWeb (tiiuae/falcon-refinedweb) | Filtered CC extract | "massive English web dataset" (card) | "released under an ODC-By 1.0 license; users should also abide to the CommonCrawl ToU" | Same as C4 | Same as C4 | **CONDITIONAL-OK** |
| The Pile | 800 GB mixed corpus | Mixed | Per-subset licences; **Books3 = "copyrighted material compiled from Bibliotik, a piracy website"**; DMCA'd Jul 2023; removed before the 2024 author class action; OpenSubtitles component "created controversy over the use of copyrighted works" | Contested | — | **AVOID** |
| OpenSubtitles (site; 2018 corpus via OPUS) | User-subtitled movie/TV lines | Very large dialogue | ToS (2016 snapshot via Wayback; live page Cloudflare-gated at survey): "OpenSubtitles Copyrights 2006-2016 by OpenSubtitles Group Limited. **All Rights Reserved.**" + "**Commercial use prohibited.**" Subtitles are user translations of copyrighted audiovisual dialogue — double rights problem. OPUS distributes the corpus but does not clear underlying rights | Unknown/reserved | Conversational register would have been interesting — not worth it | **AVOID** |
| TED talks | Lecture transcripts | Large | "CC BY–NC–ND 4.0" sharing licence; personal/non-commercial use only per usage policy | NC excludes a potentially commercial app; ND excludes derivatives (transcripts derive from the talks) | Good register — excluded anyway | **AVOID** |
| EuroParl (via OPUS/StatMT) | EP proceedings 1996–2011 | ~2M sentences EN side | Host claim: "We are not aware of any copyright restrictions of the material" (a research-community statement, **not** an official EP licence); EU institutional documents are generally reusable under EP open-data policy with attribution — verify before commercial use | Unknown/verify | Parliamentary register: formal, formulaic; poor typing practice; decent legal/formal seeds | **OPTIONAL/VERIFY** |
| OPUS (aggregate) | ~hundreds of parallel/monolingual corpora | Varies | **Per-corpus licences vary; many research-only or NC** — check each corpus page; aggregation does not clear rights | Varies | — | **Per-corpus verdicts needed** |
| StackExchange data dump | All SE network Q&A (92.3 GB on archive.org) | Very large technical Q&A | "All user content contributed to the Stack Exchange network is cc-by-sa 4.0 licensed, intended to be shared and remixed. We even provide all our data as a convenient data dump." (links SE ToS) | CC BY-SA → §3 analysis; attribution | Technical Q&A; conversational + code blocks (filter); good technical-domain source | **USABLE** |
| Hacker News | Tech news + comments | Large | API repo is MIT — that covers the *API documentation*, not the data; **no explicit data licence found for bulk reuse**; user-generated content owned by posters; Firebase API is rate-limited and app-oriented | Unknown | Casual tech register would fit practice — no lawful bulk path found | **MURKY/AVOID** |
| Reddit | Social Q&A | Very large | **Data API Terms §2.2**: User Content "is owned by Users and not by Reddit"; licence granted "solely as necessary to develop, deploy, distribute, and run your App"; "**no other rights or licenses are granted or implied, including any right to use User Content for other purposes, such as for training a machine learning or AI model, without the express permission of rightsholders**"; §2.5: commercial/research beyond rate limits needs a separate agreement; §3.2 restrictions | Explicitly excluded for ML training | — | **PROHIBITED for corpus purposes** |
| SUBTLEX-US | Subtitle-derived word-frequency norms (Brysbaert & New 2009) | ~74k+ words | Hosted on OSF (osf.io/djpqz) with **no explicit licence stated**; underlying data derives from the OpenSubtitles movie-subtitle corpus (rights murky per above); npm mirror is ISC (packaging only). Psycholinguistics norm: free for research | Unknown; subtitle provenance inherits OpenSubtitles murk | Not corpus material; useful as a *validation reference* for word frequencies | **MURKY** (reference only, #8 blessing) |
| google-10000-english | Top-10k word list | 10k words | Sibling survey found **research-only**; provenance chain Google Web 1T 5-gram → Peter Norvig's count_1w.txt → first20hours cut; repo documents derivation but carries no commercial-reuse grant | Unknown | Vocabulary list, not running text | **AVOID** for shipped corpus |
| wordfreq (rspeer/wordfreq) | Multi-source frequency norms (~2021 snapshot) | 30+ languages incl. en | Code Apache-2.0; **data files CC BY-SA 4.0** (NOTICE.md), incl. Google Books Ngrams data under Google's terms ("may be freely used for any purpose, although acknowledgement … appreciated") + Leeds Internet Corpus + Wikipedia + ParaCrawl | Data is CC BY-SA → §3 | Not corpus material; excellent modern frequency reference for gates/wordlists | **USABLE** (attribution; data-SA applies) |
| COCA | 1B+ word American English corpus | Reference corpus | Registration; free for research/education; commercial licensing via BYU/Mark Davies; no bulk redistribution (site Cloudflare-gated at survey; terms per the corpus's published terms) | Research-only | Reference for register analysis, not corpus material | **AVOID** for bulk/shipping |
| MIMIC-IV (PhysioNet) | Clinical EHR text | Clinical only | "restricted-access resource … credentialed user … CITI training … sign the data use agreement"; PhysioNet Credentialed Health Data License 1.5.0; no redistribution | DUA-bound | Clinical text; not pipeline material | **NOT FEASIBLE** (medical domain via PMC OA instead) |
| govinfo / Federal Register / US Code | US federal government text | Large legal corpus | US Government works are not subject to US copyright (17 USC §105); FR/USCode/CFR/govinfo collections are predominantly government works. (Sites bot-gated at survey — **verify each collection's terms before reliance**; some collections contain third-party material) | N/A (PD) | Formal legal register — excellent legal-domain seeds | **CLEAN** (verify per collection) |

Also noted, no deep verification needed: **Simple English Wikipedia / Wikibooks / Wikinews / Wikivoyage** are the same CC BY-SA family as Wikipedia; **HathiTrust** offers US-PD bulk volumes (registration; TDM-friendly) as an optional Gutenberg neighbour; **Internet Archive scholar/academic collections** and **Open Library** have mixed/lending-restricted terms — skip; **LibriVox** is audio (N/A).

### 2.1 Typing-practice fitness summary (register mix)

- **Letter/bigram statistics are robust across registers** — the n-gram shape barely changes between literary, encyclopedic and web prose at corpus scale. What varies is *vocabulary and word-shape mix*.
- Gutenberg/SE/Wikisource: formal, archaic-leaning, pre-1925 bias. Good statistics, poor match to what people type day-to-day (modern names, tech vocabulary, casual constructions).
- Wikipedia/Wiktionary: modern vocabulary, encyclopedic syntax; better vocabulary match, still not conversational.
- PMC/arXiv/SE: technical register — valuable for a "technical" domain but must not dominate a practice corpus.
- C4/RefinedWeb (cleaned): the closest thing to "text people actually type" (web prose), at the cost of noise and licence mixture.
- Conversational sources (subtitles, Reddit, HN) are exactly the ones whose licences fail — a real tension #14 must weigh: **the best register matches are the excluded sources.** The pragmatic answer is to weight the clean core toward modern Wikipedia/SE/C4-filtered text rather than chase subtitles.

---

## 3. Share-alike analysis: does CC BY-SA attach to derived n-gram tables?

The ticket asks this to be reasoned carefully and marked murky where it is. Here is the reasoning, clause by clause.

**The operative definitions (CC BY-SA 4.0 legal code):**

- §1(a): "*Adapted Material* means material subject to Copyright and Similar Rights that is derived from or based upon the Licensed Material and in which the Licensed Material is translated, altered, arranged, transformed, or otherwise modified **in a manner requiring permission under the Copyright and Similar Rights held by the Licensor**."
- §6(b): if You Share Adapted Material, the Adapter's License must have the same License Elements (or be BY-SA compatible), and You may not impose additional terms or effective technological measures.
- §4 (Sui Generis Database Rights): §4(1) grants the right "to extract, reuse, reproduce, and Share all or a substantial portion of the contents of the database"; §4(2): if You include all or a substantial portion of the database contents in a database in which *You* have sui generis rights, "then the database in which You have Sui Generis Database Rights (but not its individual contents) is Adapted Material"; §4(3): compliance with §3(a) (attribution) is required when sharing all or a substantial portion.

**The argument that SA does not attach to a frequency table:**

1. A letter/bigram/trigram frequency table is a set of **statistics about** the text. Under the fact/expression dichotomy (US: *Feist Publications v. Rural Telephone*, 499 U.S. 340 (1991) — facts and data are not copyrightable, only original selection/arrangement/expression is), raw counts computed by automated aggregation arguably embody **no protectable expression** of the original author.
2. §1(a)'s trigger is modification "*in a manner requiring permission under the Copyright*…". If producing and sharing the table requires **no** copyright permission (because the table is facts, not expression), the table is **not Adapted Material**, and §6(b)'s ShareAlike condition never engages.
3. The same logic applies a fortiori to GFDL (the dual licence on pre-2009 Wikipedia/Wiktionary/Wikisource text): GFDL distinguishes "Modified" versions (must stay GFDL) from "Collections"/aggregations (may carry their own terms); a computed statistics table is an aggregation of facts, not a modification of the text's expression. (Wikipedia's GFDL has no invariant sections, so the usual GFDL traps don't apply anyway.)

**Why this is still genuinely murky:**

- **EU sui generis database right** (Directive 96/9/EC, reflected in CC BY-SA §4): Wikipedia's collection *is* a protected database in the EU. §4(1) permits extracting "all or a substantial portion of the contents"; §4(2) makes a *new database* containing a substantial portion of those contents Adapted Material. A frequency table is a transformation, not a reproduction of the contents — the values are not "the database contents" — but a sufficiently large table could be argued to capture a substantial portion of the *investment* in the collection. The safer reading (extraction-for-statistics ≠ extraction-of-contents-into-a-new-database) is defensible but **unsetted**.
- **Attribution (BY)** applies whenever Licensed Material or Adapted Material is shared (§3(a)). Even on the lean-safe reading, recording source + licence + retrieval date per document batch is cheap prudence, matches Wikipedia's own attribution culture, and costs nothing at n-gram scale.
- **Selection/arrangement risk**: a *small* hand-curated table could be argued to be a thin copy of the corpus's statistical fingerprint. At full-corpus scale (the english.json convention: thousands of keys from millions of words) this argument is weak; at small scale it is not zero.
- This analysis covers **only the derived table**. Redistributing the source *texts* (or long excerpts) would plainly be Adapted Material / require attribution — the pipeline must not ship source text alongside the tables.

**Practical verdict: lean safe, not clean.** Most likely CC BY-SA's share-alike does not attach to automatically computed n-gram frequency tables; but the database-right angle and attribution prudence keep this unsettled, and it should be **marked MURKY** rather than declared clean. Conservative default for #14/#8: build the shipped core from PD/CC0 sources (Gutenberg, Standard Ebooks, govinfo) so the shipped artefact has zero SA questions; include CC BY-SA-derived tables (Wikipedia, Wikisource, StackExchange, wordfreq data) only with a provenance manifest + in-app attribution, or behind #8's explicit decision. If the project ever commercialises, the EU database-right question deserves real legal review.

---

## 4. Cleaning, dedup, normalisation

### 4.1 Normalisation (must match §1 conventions)

- Lowercase; restrict to the chosen alphabet (recommend the english.json convention: `a–z` + a fixed punctuation set — decide the exact set and the space/digit policy in #14); strip everything else.
- Count: characters, bigrams, skipgrams at gaps 1/2/3, trigrams — over the normalised stream. (Whether n-grams cross word boundaries after space-stripping is part of the convention decision; the existing files can't tell us.)
- Normalise each map to sum to 1.0; emit the `LanguageData` JSON shape exactly (§1.5).
- Validate by regenerating from a known corpus and diffing against `english.json` distributionally (§1.5).

### 4.2 Language identification (offline)

Verified-available options:

- **fastText lid.176** (`facebookresearch/fastText`, ~26k stars): pre-trained 176-language identifier, CPU-fast, the standard bulk choice.
- **CLD2** (`CLD2Owners/cld2`): compact C++ library; **CLD3** is what mC4 used for 100+ language ID (per the C4 card).
- **langdetect** (PyPI, MIT — "ported from Google's language-detection"): what C4 itself used — "any page that was not given a probability of at least 99% of being English by langdetect was discarded" (C4 card). A proven precedent at web scale.
- **py3langid** (conda-forge feedstock; wrapper for langid.py, 97 languages).
- Belt-and-braces for an English-only pipeline: lid confidence threshold **plus** a function-word/frequency sanity check (top-N function words present at expected relative rates) — cheap, catches lid false positives on mixed-language text.

### 4.3 Quality gates (C4 precedent + typing-specific)

- **C4/T5 rules** (Raffel et al. 2019, arXiv:1910.10683; implementation in tensorflow_datasets `c4.py`, linked from the C4 card): drop lines/documents containing bad words, curly-brace or ellipsis artifacts, "lorem ipsum", pages with fewer than 3 sentences or 5 words, etc. These are published, reproducible, and tuned for web text.
- **Char/word validity**: fraction of characters in the target alphabet; fraction of tokens that are real words (against a dictionary or frequency list — wordfreq's data or a PD wordlist); reject code dumps, JSON/markup fragments, table fragments.
- **Perplexity gate**: train a small character n-gram LM (**KenLM**, `kpu/kenlm`, verified) on the trusted PD core; score candidate documents; drop the top/bottom perplexity tails. Offline, cheap, catches gibberish/SEO spam that word-validity misses.
- **Line-level garbage**: repeated-character runs, single-character lines, excessive punctuation, boilerplate navigational text.

### 4.4 Dedup at scale (offline, practical)

- **Exact**: hash normalised document shingles (e.g., 8-word shingles → blake3/xxhash); drop duplicate hashes. Trivially parallel; handles mirrors/boilerplate. Minutes-to-hours for a few-GB curated core on one machine.
- **Near**: **MinHash + LSH** (`ekzhu/datasketch`, verified, ~3k stars; or a Rust equivalent) at a Jaccard threshold (~0.8). Precedent: Lee et al. 2021, "Deduplicating Training Data Makes Language Models Better" (arXiv:2107.06499) — exact + near dedup improves downstream quality and reduces memorisation. **SimHash** (Charikar 2002, "Similarity estimation techniques from rounding algorithms") is the cheaper very-large-scale alternative.
- **Scale note**: the curated core (Gutenberg+SE+Wikipedia extracts) is a few GB → one machine suffices. Common-Crawl scale (10⁹ docs) needs a cluster — a further argument for the curated core in v1.

### 4.5 Typing-specific decisions

- Digit policy: existing files have **no digit keys**, but typing practice includes digits — a #14 convention decision.
- Punctuation: existing english/english2 keep 11 US-layout punctuation chars and the scorer has an `allow_punctuation` flag — keep punctuation in the maps; decide the exact set.
- Contractions/apostrophes: english/english2 include `'`; keep consistent.

---

## 5. Offline domain categorisation

### 5.1 Approaches and trade-offs

1. **Keyword/terminology heuristics + regex** — curated lexicons per domain (legal: *pursuant, statute, jurisdiction, hereinafter, plaintiff…*; medical: *diagnosis, treatment, patient, clinical…*; technical: *algorithm, compiler, API, repository, stack…*; academic: *we propose, results show, et al., prior work…*; financial: *revenue, equity, yield, fiscal…*).
   *Trade-offs*: high precision, low recall; zero training cost; fully transparent and tunable; no model to ship. Best as **v1** and as a gate on classifier output.
2. **Small supervised classifiers (fastText-style linear)** — bag-of-words/characters + logistic regression; trains in minutes on CPU, infers millions of docs/hour.
   *Training data per domain*: PD legal texts (govinfo/PG) for legal; PMC OA permissive subset for medical; arXiv CC-BY abstracts for technical/academic; StackExchange dumps (CC BY-SA) for technical Q&A; Gutenberg for fiction/literary; Wikipedia for general; C4's `realnewslike` variant for news.
   *Benchmark sets and their licences*: **20 Newsgroups** (qwone.com — "originally collected by Ken Lang"; **no explicit licence on the page**; the posts are (c) their individual authors → benchmark/research use only, do not ship); **AG News** (original corpus "provided by the academic community for research purposes … and any other non-commercial activity" per the di.unipi.it source; the Zhang/Zhao/LeCun 2015 subset is a benchmark) → fine for *training a tagger*, but if the tagger's weights ship in a commercial product, the non-commercial training data is a #8 question; **DBpedia ontology** (CC BY-SA) as a seed taxonomy.
   *Trade-offs*: cheap, offline, shippable; needs seed corpora per category; precision degrades on categories without distinctive vocabulary.
3. **LLM-assisted tagging** — local 7–8B models (Ollama/llama.cpp) give decent coarse-domain accuracy at modest hardware cost; API models are more accurate but cost scales with corpus size (millions of docs × per-token price) and raise data-handling policy questions (moot for public text, but a policy point).
   *Best use*: **bootstrap training labels for the fastText tagger (distillation), spot-check gates, adjudicate ambiguous documents** — not bulk tagging of the whole corpus.

### 5.2 Feasibility per category (offline, trustworthy precision)

| Category | Feasibility offline | Notes |
|---|---|---|
| Technical | **HIGH** | Distinctive vocabulary + structure; SE/arXiv/code-adjacent text is very separable |
| Legal | **HIGH** | Formulaic vocabulary/syntax; PD seeds available (govinfo/PG); beware legal-*news* false positives |
| Medical | **HIGH-MED** | Clinical vocabulary distinctive; health-journalism vs clinical text needs care; PMC seeds |
| Academic/scientific (general) | **MED-HIGH** | Citation/hedging patterns; arXiv seeds |
| Financial | **MED-HIGH** | Vocabulary-driven |
| News/journalism | **MEDIUM** | C4 `realnewslike` precedent; news-vs-general-web is harder |
| Fiction/literary | **MEDIUM** | Narrative markers (dialogue quotes, past tense); Gutenberg seeds; fiction-vs-general-prose harder |
| Conversational/casual | **MED-LOW** | Short texts, slang; the good sources (subtitles, Reddit, HN) are licence-excluded anyway |
| Instructional/how-to | **MEDIUM** | Imperative-heavy, structured |
| "Plain English"/general | baseline | The complement of the above; trivially defensible |

**Verdict**: a fastText-style tagger over curated seeds + heuristic v1 can credibly deliver **technical / legal / medical / academic / financial** with trustworthy precision; **news / fiction / conversational** are feasible but noisier. The exhaustive category set and per-category precision/recall targets are #14's decision; this section is the feasibility input.

### 5.3 LLM vs local vs API (cost/accuracy/privacy)

- Local 8B: fine for coarse domains; no per-token cost; hardware-bound; quality below frontier APIs on subtle categories.
- API: best accuracy/effort ratio for *label bootstrapping* (tag a few thousand documents per category, train fastText on the labels, ship the fastText model — not the LLM dependency).
- Privacy: corpus text is public-domain/web text, so exfiltration concerns are minimal; the policy point is reproducibility (a shipped pipeline shouldn't require an API key).

### 5.4 Provenance recording (feeds #14)

Per document batch, record: source, licence (and per-document licence where it varies, e.g. PMC/arXiv), retrieval date, gate pass rates, domain tag + confidence. Ship a manifest alongside the LanguageData JSONs (e.g. `CORPUS.md` / `manifest.json`). This makes the §3 SA analysis auditable and gives #8 the evidence base for the licence-posture decision.

---

## 6. Recommended pipeline shape (option set)

### Option A — "Clean core" (recommended v1)

**Sources**: Gutenberg + Standard Ebooks (PD/CC0) + Wikipedia extracts + Wikisource PD works (CC BY-SA, attribution manifest).
**Pipeline**: fetch → lang ID (fastText lid ≥ threshold + function-word sanity) → C4-style quality gates → char/word validity → perplexity gate (KenLM trained on the PD core) → exact-shingle dedup + MinHash near-dedup → normalise to the LanguageData convention (§4.1) → domain tagger v1 (heuristics; fastText v1.1) → emit JSONs + provenance manifest.
**Effort**: M (a few weekends; Python glue + a Rust emitter). **Risk**: LOW (PD core is clean; SA handled by manifest; no NC/ND anywhere).
**Caveat**: register bias — literary/encyclopedic, thin on modern conversational text. That is what B/C add.

### Option B — "A + technical/scientific"

Adds: PMC OA subset (permissive-licence filter, sanctioned APIs only) + arXiv (explicit CC-BY/CC0 papers only; LaTeX stripped) + StackExchange dumps (CC BY-SA).
**Effort**: M+ (per-document licence tracking). **Risk**: MEDIUM (licence variance; SA burden grows; markup stripping).

### Option C — "A + web volume"

Adds: C4 or RefinedWeb (ODC-By + CC ToU obligations) or raw Common Crawl (CDLA-Permissive; content rights unknown).
**Effort**: H (scale filtering, dedup). **Risk**: HIGH (noise, content-licence mixture, attribution, "AS IS"). Only if register diversity outweighs cleanliness — and note C4/RefinedWeb's own cleaning is already tuned for LLM training, not typing practice.

### Hard avoid list (any option)

Reddit (explicit ML-training prohibition), OpenSubtitles (rights reserved / NC), TED (BY-NC-ND), Books3 & The-Pile's book component (piracy), MIMIC (DUA, no redistribution), Hacker News (no data licence found), SUBTLEX / google-10000-english / COCA (research-only or murky for shipping).

### Regeneration cadence (open — #14)

Versioned LanguageData JSONs + manifest; cadence per-release or quarterly is a #14 decision.

---

## 7. Questions this forces onto #14 (and #8)

For **#14 (conformance criteria)**:

1. **Canonical normalisation**: which alphabet (english.json's 37-char set? keep spaces? digits?) — and regenerate existing languages or add new ones? (§1 shows the existing files mix running-text and word-list statistics with undocumented provenance.)
2. **Category set** + per-category precision/recall targets; which domains must tagger v1 cover? (§5.2 feasibility.)
3. **Conformance gate list + thresholds**: lid confidence, perplexity band, dedup threshold, alphabet/word-validity rates, document length bounds, register-mix caps.
4. **Provenance recording**: what ships (manifest? per-map source weights?), and how attribution is displayed in-app (CC BY requires it if SA-derived material is shared).
5. **Regeneration cadence + versioning** of the LanguageData JSONs.
6. **Digit/punctuation policy** for typing practice vs corpus convention (existing: no digit keys; 11 punctuation chars in english/english2).
7. **Whether to include web-crawl sources at all** (volume vs noise vs ODC-By/CDLA/CC-ToU obligations).
8. **Register targets**: typing practice arguably wants modern/conversational text; the clean core is literary/encyclopedic — decide weighting, and accept that the best-register sources (subtitles, Reddit, HN) are excluded (§2.1).

For **#8 (licence posture)**:

1. **Existing files**: keep (facts/statistics generally not copyrightable, but curation could be claimed and the GPL-3.0 MonkeyType lineage raises questions), regenerate, or replace? Provenance is undocumented (§1.4).
2. **SA stance on derived tables**: adopt the §3 "lean safe, murky" analysis with a PD-core default + attribution manifest, or require a legal review? This decides whether Wikipedia/SE/wordfreq-derived tables can ship.
3. **Commercial exposure**: if the GUI app is ever commercial — PG trademark rules (don't use the PG name; we don't redistribute PG files, so the verbatim-copy/royalty clause doesn't engage), ODC-By/CDLA attribution for crawl derivatives, CC BY attribution for Wikipedia/SE.
4. **Training-data licences for shipped model artefacts** (if a fastText tagger ships): AG News / 20NG are non-commercial/research — is training on them and shipping weights acceptable? (§5.1.)

---

## 8. Sources

Primary sources consulted (all fetched/indexed 2026-12-23; bot-blocked pages noted):

- Project Gutenberg permission policy: https://www.gutenberg.org/policy/permission.html
- Project Gutenberg licence ("Small Print"): https://www.gutenberg.org/policy/license
- Standard Ebooks (licence statement on homepage): https://standardebooks.org/
- Wikipedia:Copyrights (CC BY-SA 4.0 + GFDL history): https://en.wikipedia.org/wiki/Wikipedia:Copyrights
- Wiktionary:Copyrights: https://en.wiktionary.org/wiki/Wiktionary:Copyrights
- Wikisource:Copyrights: https://en.wikisource.org/wiki/Wikisource:Copyrights
- CC BY-SA 4.0 legal code (§1(a), §3, §4, §6(b)): https://creativecommons.org/licenses/by-sa/4.0/legalcode.en
- arXiv license information: https://info.arxiv.org/help/license/index.html
- Common Crawl Terms of Use: https://commoncrawl.org/terms-of-use/
- CDLA-Permissive-2.0: https://cdla.dev/permissive-2-0/
- C4 dataset card (ODC-BY, CC ToU, langdetect 99%, cleaning code): https://huggingface.co/datasets/allenai/c4
- RefinedWeb / falcon-refinedweb card (ODC-By 1.0 + CC ToU): https://huggingface.co/datasets/tiiuae/falcon-refinedweb (raw README)
- The Pile (dataset) — Wikipedia (Books3/Bibliotik, OpenSubtitles controversy): https://en.wikipedia.org/wiki/The_Pile_(dataset)
- OpenSubtitles ToS (2016 snapshot via Wayback; live page Cloudflare-gated): https://web.archive.org/web/20241213212909/https://www.opensubtitles.com/en/tos/
- TED talks usage policy (CC BY-NC-ND): https://www.ted.com/about/our-organization/our-policies-terms/ted-talks-usage-policy
- EuroParl (StatMT) terms of use: https://www.statmt.org/europarl/
- OPUS (aggregator; client-rendered, per-corpus pages): http://opus.nlpl.eu/
- StackExchange data dump (CC BY-SA 4.0): https://archive.org/details/stackexchange
- Hacker News API repo (MIT — docs only): https://github.com/HackerNews/API
- Reddit Data API Terms (§2.2 ML-training exclusion): https://www.redditinc.com/policies/data-api-terms
- PMC Article Datasets / text-mining page (OA subset licence buckets; sanctioned retrieval): https://pmc.ncbi.nlm.nih.gov/tools/textmining/
- S2ORC repo (ODC-By 1.0 + underlying-content caveat): https://github.com/allenai/s2orc
- OAG repo (THUDM/OAG — MIT code, dormant data dump): https://github.com/THUDM/OAG
- SUBTLEX-US (OSF, no explicit licence): https://osf.io/djpqz/
- wordfreq LICENSE.txt + NOTICE.md (Apache-2.0 code; CC BY-SA data; Google Books Ngrams terms): https://github.com/rspeer/wordfreq
- google-10000-english repo (derivation chain; research-only per sibling survey): https://github.com/first20hours/google-10000-english
- COCA (corpus.byu.edu — Cloudflare-gated at survey; terms per published terms): https://corpus.byu.edu/coca/
- MIMIC-IV (PhysioNet — credentialed access + DUA): https://physionet.org/content/mimiciv/3.1/
- MonkeyType repo (GPL-3.0; docs/LANGUAGES.md word-list schema): https://github.com/monkeytypegame/monkeytype
- 20 Newsgroups (qwone.com — no explicit licence): http://qwone.com/~jason/20Newsgroups/
- AG News (original corpus non-commercial/research; Zhang/Zhao/LeCun 2015 subset): https://huggingface.co/datasets/sh0416/ag_news (card, quoting di.unipi.it origin)
- Tooling: fastText (https://github.com/facebookresearch/fastText), CLD2 (https://github.com/CLD2Owners/cld2), langdetect (PyPI, MIT), py3langid (conda-forge), datasketch (https://github.com/ekzhu/datasketch), KenLM (https://github.com/kpu/kenlm)
- Papers: Raffel et al. 2019 (T5/C4, arXiv:1910.10683); Lee et al. 2021 (dedup, arXiv:2107.06499); Charikar 2002 (SimHash, STOC); Koehn 2005 (EuroParl, MT Summit); Brysbaert & New 2009 (SUBTLEX); Feist v. Rural, 499 U.S. 340 (1991); 17 USC §105; EU Database Directive 96/9/EC.

Repo-internal evidence: `kbmodel-core/src/language_data.rs`, `kbmodel-core/src/session.rs`, `kbmodel-core/src/stats/stat_matrices.rs`, `kbmodel-core/src/stats/statistics.rs` (S2/S3 design note), `kbmodel-core/tests/characterization.rs`, `static/language_data/*.json` (measured), git history (`867316e`, `47282ec`, `f616061`, O-X-E-Y/oxeylyzer merges).