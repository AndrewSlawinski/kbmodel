# MonkeyType test mechanics and the offline fork

Research for [Research MonkeyType test mechanics and the offline fork (#11)](https://github.com/AndrewSlawinski/kbmodel/issues/11),
under [Map: kbmodel GUI application (#1)](https://github.com/AndrewSlawinski/kbmodel/issues/1).
Findings feed [Decide typing-test scope and integration (#12)](https://github.com/AndrewSlawinski/kbmodel/issues/12)
and [Decide licence posture for MonkeyType-derived material (#8)](https://github.com/AndrewSlawinski/kbmodel/issues/8).
Researched 2026-12-23 against primary sources only: the upstream repo
`github.com/monkeytypegame/monkeytype` @ `master` (fetched via `gh api`, files cited by path below)
and the offline fork `github.com/Morteza-NW/monkeytype-offline` @ `main`.
Note: the ticket text said "github.com/monkeytype/monkeytype" — that name resolves to an unrelated
1-star repo from 2021. The real MonkeyType is **`monkeytypegame/monkeytype`** (~21k stars, GPL-3.0,
default branch `master`).

## TL;DR

- **MonkeyType measures produced characters, not physical strikes.** Input acceptance runs through the
  browser's text-input pipeline (a hidden `<textarea>` + `input`/`beforeinput` events); physical
  keycodes are logged alongside but never used for correctness. Its *layout emulator* proves the
  in-app physical→logical mapping pattern kbmodel needs when a system-wide remap is active
  (§4.2, §10).
- **The whole engine is event-log-driven.** Every keydown/keyup/input/timer/composition event is
  logged with a monotonic timestamp; scoring, charts, replay and the weak-spot tracker are all pure
  functions of that log. A native Rust port can adopt the same architecture with a ring buffer
  (§1, §5).
- **Everything worth copying is GPL-3.0** — code, wordlists, quotes, themes, sounds. The wordlists
  additionally have *undocumented provenance* (community-contributed over years; `english_450k` is
  plausibly derived from the Unlicense `dwyl/english-words` 479k list but this is not stated
  anywhere). Verdict for [Decide licence posture for MonkeyType-derived material (#8)](https://github.com/AndrewSlawinski/kbmodel/issues/8):
  **carry no MonkeyType material into kbmodel (Apache-2.0); reimplement the mechanics from behaviour
  (facts/ideas are not copyrightable) and source wordlists from permissive/public-domain corpora**
  (§11, §12).
- **The offline fork is a near-exact upstream snapshot + a ~1k-line local stub layer** (a single
  JSON data file, ~66 API routes, an Electron shell). Its value to kbmodel is as a *specification*:
  its `server/src/api.mjs` route list is exactly what a MonkeyType-style client needs persisted
  (§8). Its code is GPL-3.0 too — reference, not source.
- **Minimum faithful-feel checklist for a native (egui-class) test** is small: bundled frequency
  wordlist with anti-repeat rules, per-character error-state rendering, first-key start,
  drift-resistant 1 s ticks, the five core stats (wpm/raw/acc/consistency/char stats), a results
  screen, and local history (§9).

## 1. Upstream at a glance

| Fact | Value | Source |
|---|---|---|
| Repo | `monkeytypegame/monkeytype`, default branch `master` | `gh api repos/monkeytypegame/monkeytype` |
| Licence | GPL-3.0 | `LICENSE` |
| Shape | pnpm/turbo monorepo: `frontend` (SolidJS + Vite + Tailwind), `backend` (Node/TS, MongoDB, Redis, Firebase auth), `packages/{schemas,event-log,funbox,util,contracts,...}`, static assets in `frontend/static` | `pnpm-workspace.yaml`, `docs/CONTRIBUTING.md` |
| Frontend rewrite | Current `master` is the SolidJS rewrite (signals, frame-buffered rendering); test engine in `frontend/src/ts/test/` | `frontend/src/ts/test/test-logic.ts`, `frontend/src/ts/states/words-render.ts` |
| Backend stack | Node + MongoDB + Redis + BullMQ; Firebase auth | `docs/CONTRIBUTING.md` |

The load-bearing architectural idea for a reimplementation: **the saved event log is the single
source of truth**. `frontend/src/ts/test/engine/events/data.ts` logs every event;
`packages/event-log/src/stats.ts` derives *all* stats from it; the result screen, replay
(`components/pages/test/result/ResultReplay.tsx`) and weak-spot tracker read the same log. The
backend even stores compressed copies for "fast results"
(`docs/specs/saved-event-log/spec.md`: ~130 KB BSON per 80-wpm log uncompressed).

## 2. Test modes and parameters

Modes (`ModeSchema` = keys of `PersonalBestsSchema`, `packages/schemas/src/shared.ts`):
**time, words, quote, custom, zen**. `mode2` is the size string ("15", "50", "zen", "custom").

| Mode | Parameters | Notes |
|---|---|---|
| time | duration in seconds; quick options **15 / 30 / 60 / 120** + free "custom" modal (`TestDuration`); default 30 | `frontend/src/ts/components/pages/test/TestConfig.tsx` (`const times = [15, 30, 60, 120]`); `frontend/src/ts/constants/default-config.ts` (`time: 30`). The historical 25 s option is gone from the quick bar; any duration ≥ 1 s still validates (the `tooShort` gate rejects < 15 s) |
| words | word count; quick options **10 / 25 / 50 / 100** + free modal (`CustomWordAmount`); default 50 | `TestConfig.tsx` (`const wordCounts = [10, 25, 50, 100]`), `default-config.ts` (`words: 50`). Historical 33 is likewise gone |
| quote | quote picked from per-language static JSON, grouped by length (`quoteLength`: short/long/etc.) | `frontend/src/ts/constants/quotes.ts`, `frontend/static/quotes/*.json` |
| custom | pasted text; limit by words / time / section, pipe-delimiter option | `frontend/src/ts/test/engine/custom-text.ts` |
| zen | infinite stream, words separated by newlines, everything counts as correct, Shift+Enter finishes | `frontend/src/ts/test/engine/test-words.ts`, `input/handlers/keydown.ts` |

Cross-cutting settings that shape a test (all in `frontend/src/ts/constants/default-config.ts`
unless noted):

- `punctuation`, `numbers` (both default off) — toggle the generator's punctuation/number injection.
- `difficulty`: `normal` / `expert` (word must be *exactly* correct to commit) / `master` (every
  character must be correct) — `packages/schemas/src/shared.ts`, fail logic in
  `frontend/src/ts/input/helpers/fail-or-finish.ts`.
- `language` (default `english`), `britishEnglish` (colour/color conversion), `lazyMode`
  (accent-stripping for languages with diacritics; English lists set `noLazyMode: true`).
- Error-handling trio: `stopOnError` (`off|word|letter`), `deleteOnError`
  (`off|letter|letter_hard|word|word_hard`), `confidenceMode` (`off|on|max`) —
  `packages/schemas/src/configs.ts`.
- `strictSpace` (a leading space on an empty word must not commit), `quickEnd` (finish when the last
  word is complete even mid-typing), `freedomMode` (free backspace into previous words).
- Fail-guards: `minWpm`, `minAcc`, `minBurst` (`off|fixed|flex`, flex uses a word-length formula
  `whorf()`) — `fail-or-finish.ts`, `default-config.ts`.
- `quickRestart` (`off|esc|tab|enter`), repeated-test/pace-caret options (`repeatedPace`, `paceCaret`).
- Result-validity gates (what makes a result "not saved"): duration < 1 s, time < 15 s, words < 10,
  custom < 10 words or < 15 s, zen < 15 s (`tooShort`); no keypress in the last 5 s (`afk`);
  repeated test; wpm or raw > 350 (420 for 10-word mode); acc < 75 (< 50 if leaderboard-opted-out);
  duration mismatch ±0.1 s — `frontend/src/ts/test/engine/result-data.ts` (`checkResult`).

## 3. Wordlists: where they live, how they're generated

### 3.1 Location and format

Wordlists are **bundled in the repo as static JSON**, served as files (not from the database):
`frontend/static/languages/*.json` — **446 files** covering ~90 languages/variants.

Per-language schema (`docs/LANGUAGES.md`):

```json
{
  "name": "english_1k",
  "rightToLeft": false,
  "joiningScript": false,
  "orderedByFrequency": true,
  "bcp47": "en",
  "preferredFont": "...",
  "noLazyMode": true,
  "additionalAccents": [["áàâä...", "a"], ...],
  "words": ["the", "of", "to", ...]
}
```

English lists actually present (`frontend/static/languages/`), with measured sizes:

| File | Words | Notes |
|---|---|---|
| `english.json` | **200** | the *default* list — top-200 frequency |
| `english_1k.json` | 1,000 | |
| `english_5k.json` | 5,000 | |
| `english_10k.json` | 9,944 | |
| `english_25k.json` | 24,141 | |
| `english_450k.json` | 450,012 | provenance undocumented; size closely mirrors `dwyl/english-words` (479k, Unlicense) but no source is stated anywhere in the repo |
| `english_commonly_misspelled.json` | 1,729 | |
| `english_contractions.json` | 183 | |
| `english_doubleletter.json` | 202 | |
| `english_legal.json` | 1,102 | |
| `english_medical.json` | 580 | |
| `english_shakespearean.json` | 193 | |
| `english_old.json` | — | archaic |

All frequency lists carry `orderedByFrequency: true`; English sets `noLazyMode: true`. Contribution
flow and rules ("no expletives", file size must match filename, min 200 words) are in
`docs/LANGUAGES.md` and `docs/CONTRIBUTING.md` — **no source/licence is documented for the word
data itself**. This is a provenance gap that matters for [Decide licence posture for MonkeyType-derived material (#8)](https://github.com/AndrewSlawinski/kbmodel/issues/8).

### 3.2 Selection and generation pipeline

`frontend/src/ts/test/wordset.ts` — the wordset supports four orders: uniform random, **zipf-weighted
random** (funbox `zipf`), shuffled-without-replacement, and sequential (`nextWord`, for
`orderedByFrequency` lists via the funbox order option).

`frontend/src/ts/test/engine/words-generator.ts` (`getNextWord`, ~1090 lines) per word:

1. Draw from wordset; **reject** if it equals either of the previous two words' first tokens
   (≤100 redraws), or — when punctuation is off — the word `"I"` or any word containing
   `[-=_+[\]{};'\\:"|,./<>?]`; when numbers are off, any word containing digits.
2. Collapse spaces, apply funbox word transforms.
3. **Capitalisation**: first word of the test and every word after `?`, `!`, `.` (or `؟`) is
   capitalised (with per-language exceptions: Turkish İ, Spanish ¿/¡ openers, German keeps
   capitalised nouns).
4. **Punctuation** (when on, `punctuateWord`): ~10 % chance of a sentence-ender after a word
   (`. ? !` with per-language glyphs — `。` CJK, `؟` Arabic, `।` Devanagari…), 1 % quoted, 1.2 %
   parenthesised, 1.4 % a bare `-`, 1.5 % `;`, 20 % a trailing `,` (locale glyphs), and for English
   50 % chance of contracting a common word (`is → isn't`, `you → you're`, via
   `frontend/src/ts/test/english-punctuation.ts` pair table).
5. **British English** toggle converts via `frontend/src/ts/test/british-english.ts`.
6. **Numbers** (when on): 10 % of words are replaced by a random 4-digit number, locally digitised
   (Arabic/Nepali/Bangla/Hindi scripts).
7. **Lazy mode** strips accents per the language's `additionalAccents` rules
   (`frontend/src/ts/test/lazy-mode.ts` — a table like `["éèêë…", "e"]`, `ß → ss`, Arabic diacritic
   removal, Greek polytonic → monotonic, `þ → th`).
8. **Commit character**: every generated word gets a trailing separator appended — a space, or
   `\n` in zen/code contexts (`appendCommitCharacter`). *The target string includes the trailing
   space*; stats strip exactly that one separator (`packages/event-log/src/stats.ts`
   `getMissedWords`).

Words stream in during the test: `test-logic.ts` `addWord()` keeps ~100 words ahead of the cursor.

### 3.3 Quotes and code mode

- Quotes: `frontend/static/quotes/<language>.json` — `{quotes: [{text, source?, length, id?,
  britishText?}], groups: [[lowerBound, upperBound], …]}`; grouped by character length,
  community-contributed (`docs/QUOTES.md`, `docs/CONTRIBUTING.md`). Same licence posture as
  wordlists.
- Code mode: "languages" starting with `code_*` contain identifiers/symbols; words may carry leading
  `\t` (rendered as an arrow icon, auto-inserted on correct input) or `\n`; punctuation injection
  swaps in bracket/operator specials (`words-generator.ts` ~1.2–25 % branches).
- **There are no per-layout wordlists.** The `layout` setting changes *input mapping* (§4), not the
  words. Layout-awareness lives entirely in the input path and the keymap display.

## 4. Input handling and the test loop

### 4.1 The acceptance model: logical characters

`frontend/src/ts/input/input-element.ts`: the test page renders a **hidden `<textarea>`** with a
leading-space sentinel (`value = " " + input`; `inputValue = value.slice(1)`). Acceptance is driven
by the browser's text-input events — `insertText`, `insertCompositionText`, `deleteContentBackward`,
`deleteWordBackward` (`frontend/src/ts/input/handlers/insert-text.ts`, `delete.ts`,
`listeners/input.ts`; supported types whitelisted in `test/engine/input-type.ts`).

Physical `keydown`/`keyup` are handled separately (`handlers/keydown.ts`): logged to the event log
with the **layout-independent `event.code`** + modifier flags (for keyOverlap, key durations,
opposite-shift mode), used for special keys (Tab/Enter/Home/End/arrows — repeats ignored via
`event.repeat`), and — when `layout !== "default"` — fed to the **layout emulator**.

**Consequence: MonkeyType scores produced characters against the target text. Physical strikes are
metadata, never correctness.** Under a system-wide remap the test would simply receive the remapped
characters through this same path — see §10 for what that means for kbmodel.

### 4.2 The layout emulator (in-app physical→logical mapping)

`frontend/src/ts/test/layout-emulator.ts` + `frontend/static/layouts/*.json` (**239 layouts**,
format `{keymapShowTopRow, type: "ansi"|"iso", keys: {row1…row5: [[char, shifted], …]}}` — the same
family as kbmodel's own layout data, though kbmodel's are row-per-line `.txt` character matrices):
when a non-default layout is selected, keydown is intercepted; the physical `event.code` is mapped
through the layout's row table to a character variant (shift / AltGr / caps-lock aware —
caps-lock state from `@leonabcd123/modern-caps-lock`), then injected as synthetic `insertText`
with `preventDefault()`. This is exactly the pattern a native app needs when *it* owns the remap:
**physical code → char table → logical char**, fully under app control.

### 4.3 Per-character acceptance rules

`frontend/src/ts/input/helpers/validation.ts`, `util.ts`, `handlers/insert-text.ts`:

- **Normalisation before comparison**: visually-equal characters are replaced by the target char
  (`areCharactersVisuallyEqual`; e.g. IME ideographic space U+3000 → U+0020), plus fixed overrides
  (`… → ...`, Dutch `ĳ → ij`) when the target doesn't actually want that char.
- `isCharCorrect`: `data === targetWord[inputValue.length]` (after normalisation); zen mode returns
  true always; opposite-shift-mode violations count as incorrect.
- **Multi-char input is split and re-injected one character at a time** (paste/IME), so each char is
  scored and timed individually.
- **Commit**: a space/newline at the right place (`shouldGoToNextWord`) advances to the next word.
  Blocked by: `strictSpace` or non-normal difficulty on a *leading* separator over empty input;
  `stopOnError` word/letter when the word isn't correct; any `deleteOnError !== off` when the word
  isn't correct.
- **stopOnError = letter**: the wrong char is logged then visually blocked (caret stays before it;
  `visualInputOverride`), and the word can't commit until it's fixed.
- **deleteOnError**: `letter` deletes the wrong char *and the one before it* ("a mistake actually
  costs progress"); `letter_hard` additionally jumps back to the previous word when the mistake is
  on the word's first char; `word`/`word_hard` clear the whole word (hard variants jump back).
  Every auto-deletion is logged as a delete event so UI/replay stay in sync.
- **Backspace at word start** moves to the previous word — blocked when the previous word is
  correct and `confidenceMode = on`, always blocked at `max`, never blocked in `freedomMode`
  (`handlers/before-delete.ts`); first word and scrolled-off words are never revisited.
- **Opposite shift mode** (`off|on|keymap`): flags whether shift was pressed on the *correct* side
  for the key (`frontend/src/ts/test/shift-tracker.ts` + `utils/key-converter.ts`); 5 consecutive
  violations show a reminder.
- **IME/composition** is first-class: composition events update a "dead"/"deadCorrect" letter state,
  `compositionDisplay` decides whether composing chars render as typed or as the target
  (`test/engine/events/`, `components/pages/test/CompositionDisplay.tsx`).
- Tab in code mode inserts `\t`; Shift+Enter finishes zen; double-tap Shift+Enter bails out of long
  tests (`handlers/keydown.ts` `handleEnter`).

### 4.4 Test lifecycle and timing

`frontend/src/ts/test/test-logic.ts` + `test/engine/test-timer.ts`:

- **Start**: on the first *text input* (not first keydown) — `startTest(now)` inside
  `onInsertText`. Timer starts then.
- **Timer**: rAF-driven (`animejs` `createTimer`) 1-second ticks, **self-adjusting**: each tick is
  anchored to the ideal grid `start + n·1000 ms`; early fires are rescheduled to the remainder;
  missed ticks are caught up in a cheap loop and logged with `catchup: true`; a large drift flags a
  "slow timer" that disables animations. Duration is taken from wall-clock (`performance.now()`),
  not tick counts, so backgrounded tabs don't undercount.
- **Finish**: time limit reached (timer `onFinish`), or all words committed/typed
  (`checkIfFinished`, incl. `quickEnd`), or custom text exhausted, or Shift+Enter (zen), or
  double-tap bail (marks `bailedOut`; stats then trim trailing AFK < 7 s).
- **Fail**: difficulty violation (expert/master), min-burst violation, or min-wpm/min-acc guard at
  finish → `fail(reason)`, result not saved.
- **Restart**: `restartTest` with token-based supersede (async word generation can be invalidated);
  optional "same wordset" repeat → result flagged `repeated`, pace caret re-arms.
- **AFK**: seconds with zero keydown+input events count as `afkDuration` and are subtracted from
  engaged time; 5 s of silence at the end invalidates the result.

## 5. Scoring and statistics (all derived from the event log)

`packages/event-log/src/stats.ts` + `packages/event-log/src/chars.ts` + `packages/util/src/numbers.ts`:

- Per word, `countChars(input, target, creditPartial, committed)` yields
  `[allCorrect, correctWord, incorrect, extra, missed]`:
  - `correctWord` counts only characters of a word that is *fully correct* (or a correct prefix of
    the active word when partial credit applies — timed tests and bailouts always give the last word
    partial credit);
  - `extra` = typed past the target (or a space typed where the word had no space);
  - `missed` = target chars never typed;
  - a matching space on a wrong word is `incorrect` if it committed the word, else `extra`.
- **wpm** = `correctWord / 5 / (duration_s / 60)` — the classic 5-chars-per-word convention
  (`calculateWpm`).
- **raw wpm** = `(allCorrect + incorrect + extra) / 5 / (duration_s / 60)` — everything typed,
  minus nothing, plus nothing missed.
- **accuracy** = `correct insertText events / (correct + incorrect) events` — i.e. *of the
  characters you typed*, how many matched. **Extra and missed chars do not enter the accuracy
  denominator** (they show in char stats instead). Zen: everything correct.
- **consistency** = `kogasa(100 · (1 − tanh(c + c³/3 + c⁵/5)))` where `c = σ/μ` (population σ) of
  a per-second series. Three variants: burst history (insertText events per second → wpm),
  wpm history (correctWord chars per second → wpm), and key consistency (inter-keypress spacing).
- Other stats: `startToFirstKey`, `lastKeyToEnd`, `keyOverlap` (ms with ≥2 keys down
  simultaneously), per-key hold durations, missed-word map, corrected-words history (what the word
  looks like after backspaces), per-word burst, XP/streak/test-activity (backend; mirrored by the
  fork — §8).
- **Personal bests**: keyed by `(mode, mode2, language, difficulty, punctuation, numbers, lazyMode,
  funbox-eligibility)`; only strictly-higher wpm replaces; quote mode never PBs; funboxes with
  `canGetPb: false` never PB; `stopOnError: letter` PBs only at 100 % acc; local crown shows before
  server confirms (`frontend/src/ts/test/result-pb.ts`).
- **XP** (backend, mirrored in fork `server/src/scoring.mjs`): base `= (duration − afk) · 2`;
  +50 % at 100 % acc, +25 % if all errors were corrected, quote +50 %, punctuation +40 %, numbers,
  funbox bonus, daily bonus cap, streak multiplier; zen earns none.

## 6. Live feedback and the results screen

- **Per-letter rendering** (`frontend/src/ts/components/pages/test/letters.ts`, `WordLetter.tsx`):
  states `untyped | correct | incorrect | extra | dead | deadCorrect`; a typed space displays as
  `_`; an incorrect letter shows the *expected* char unless `indicateTypos` is `replace|both`
  (then the typed char shows, marked); `blindMode` hides typed input; `hideExtraLetters` hides
  overflow; tab/newline render as Font Awesome icons.
- **Caret** (`components/pages/test/caret.ts`): main caret with `smoothCaret off|slow|medium|fast`
  (anime.js easing between letter positions), several caret styles, a separate **pace caret**
  (target-speed marker, `test/engine/pace-caret.ts`), tape mode (`tapeMode letter|word` + margin),
  line jumps and smooth line scroll.
- **Rendering is frame-decoupled** (`frontend/src/ts/states/words-render.ts`): input writers touch a
  plain buffer; **one shared animation frame** applies the buffer to the reactive store in a batch.
  Words scroll/jump by layout state. (egui's immediate mode maps onto this naturally: record events
  into a ring buffer, render from it each frame.)
- **Keymap display** (`keymapMode off|static|react|live|next`): an on-screen keyboard highlights
  the next key, flashes keys green/red on input, or follows the user's live presses; layouts from
  `frontend/static/layouts`.
- **Sounds** (`frontend/src/ts/audio/`): click packs are sampled `.wav` files
  (`frontend/static/sounds/click1…click26`, provenance undocumented) plus fully **synthesised**
  options — WebAudio oscillators (sine/saw/square/triangle) and note scales (C-D-E-G-A pentatonic,
  etc.) needing no assets (`constants/sounds.ts`, `audio/synth.ts`). Click on key, error sound on
  wrong key (`playSoundOnClick`, `playSoundOnError`).
- **Live stats**: wpm / acc / burst / timer in `off|mini|text` styles during the test; time-warning
  sound near the end; out-of-focus warning (`OutOfFocusWarning.tsx`).
- **Results screen**: main stats (wpm, acc with correct/incorrect counts, char stats), secondary
  stats (consistency, key overlap, time, place, top missed words, corrected words), per-second
  charts (wpm / burst / errors, `startGraphsAtZero`), word-history panel with per-letter
  correct/corrected/incorrect states, **replay** of the whole test from the event log, PB crown +
  confetti, PB tables modal, quote rating.
- **Weak spot** (funbox + `frontend/src/ts/test/weak-spot.ts`): scores every word by error history,
  surfaces the worst ones in a practise modal (`test/engine/practise-words.ts`).
- **48 funboxes** (`packages/funbox/src/list.ts`) — e.g. `mirror`, `upside_down`, `nausea`,
  `arrows`, `rAnDoMcAsE`, `capitals`, `layoutfluid` (rotates between qwerty/dvorak/colemak mid-test
  via `customLayoutfluid`), `gibberish`, `ascii`, `specials`, `nospace`, `read_ahead_*`, `memory`,
  `weakspot`, `pseudolang`, `IPv4/6`, `binary`, `hexadecimal`, `zipf`, `morse`, `polyglot`,
  `no_quit`, `instant_messaging`, `underscore_spaces`, `ALL_CAPS`, `rot13`, `asl`, `tts`, …
  Each funbox hooks named engine functions (`start`, `punctuateWord`, `getWord`, `handleKeydown`,
  `getEmulatedChar`, …) — a clean plugin surface worth mimicking.

## 7. Themes, fonts, icons, sounds, layouts — and their licences

| Asset class | Where | How it works | Licence status |
|---|---|---|---|
| Theme palettes | `frontend/src/ts/constants/themes.ts` — **184 built-in themes** | 10 hex slots each: `bg, caret, main, sub, subAlt, text, error, errorExtra, colorfulError, colorfulErrorExtra` (+ optional `hasCss`); applied as CSS vars; light/dark pairs, auto-switch, random, custom 10-colour picker (default `#323437`/`#e2b714`); user custom themes stored per-account | Bundled in GPL-3.0 repo. Colour *values* are facts/short lists (weak copyright), but several named themes derive from third-party schemes (Dracula MIT, Catppuccin MIT, …). Safest: define kbmodel's own palette schema, populate from MIT/CC0 scheme sources with attribution |
| Theme CSS | `frontend/static/themes/*.css` (52 files) | Optional per-theme extra styling | GPL-3.0 (repo code) |
| Caret images | `frontend/static/images/caret/{banana,carrot,monkey}.png` | Decorative caret styles | GPL-3.0 repo, undocumented origin — don't copy; draw own |
| Fonts | `frontend/static/webfonts/*.woff2` — **42 files** | `constants/fonts.ts` maps names → file; system-font fallbacks (e.g. Comic_Sans_MS → Helvetica); per-language `preferredFont` | **No per-font licence files are shipped in the repo** — a due-diligence gap. The fonts themselves are individually licensed: most OFL-1.1 (Fira Code, JetBrains Mono, IBM Plex, Source Code Pro, Inconsolata, Ubuntu UFL, Nunito, Lato, Montserrat, Oxygen, Overpass, Mononoki, Kanit, Itim, Lalezar, Comfortaa, Sarabun, Noto variants, OpenDyslexic*, Atkinson Hyperlegible*, Cascadia*, …), Roboto Apache-2.0, Hack MIT, Geist Apache-2.0 (*OFL with reserved-font-name/trademark clauses; Cascadia carries a Microsoft disclaimer). **Fetch fonts from their official upstreams with their licence files; don't lift the woff2 binaries out of the GPL repo** |
| Icons | `@fortawesome/fontawesome-free` 5.15.4 (npm dep; `frontend/src/ts/types/font-awesome.d.ts`) | `<Fa icon="…">` components; tab/newline/arrow glyphs in word rendering | Font Awesome **Free**: icons **CC BY 4.0**, webfonts **OFL-1.1**, code **MIT** (verified in the Font-Awesome repo `LICENSE.txt`; "GPL friendly"). Usable with attribution; an egui app would more likely use egui's built-in glyphs or an MIT/ISC set (Tabler, Lucide) |
| Sounds | `frontend/static/sounds/click*/[0-9]*.wav` | Sampled click packs (1–7, 14–26) | **Undocumented provenance** — treat as GPL-repo material; don't copy. Synthesise instead (MonkeyType's own oscillator/scale sounds need no assets) or source CC0 |
| Layouts | `frontend/static/layouts/*.json` (239) | `{type: ansi\|iso, keys: {row1…row5: [[char, shifted], …]}}` — row tables consumed by the layout emulator and keymap display | GPL-3.0 repo data. kbmodel already carries its own layout data (`static/layouts/english/*.txt`, 258 files, row-per-line char matrices — Oxeylyzer lineage), so no need to copy |
| Wordlists / quotes | §3 | static JSON | GPL-3.0 repo, **undocumented data provenance** — see §13 |

## 8. What the offline fork keeps and drops

`github.com/Morteza-NW/monkeytype-offline` — GPL-3.0, described as "Offline desktop edition of
Monkeytype … No internet, no account, no ads or trackers". Two commits total ("Initial commit"
2026-12-16 + a docs fix), i.e. a **squashed snapshot of upstream `master` from ~2026-12-14** with
an offline layer added: its `frontend/src/ts/test/test-logic.ts` differs from current upstream by
6 diff lines (a pb-confetti call removed). Structure: `desktop/` (Electron), `server/` (local API),
`frontend/` (verbatim upstream), `packages/`.

**Electron shell** (`desktop/main.mjs`, ~70 lines): starts the local server on a random loopback
port, opens one sandboxed `BrowserWindow` (`contextIsolation: true`, `nodeIntegration: false`,
`sandbox: true`), routes external links to the system browser, data dir under
`app.getPath("userData")`. Shipped as a Windows installer + portable zip.

**Local API server** (`server/src/`, ~1k lines total, plain `node:http`):

- `store.mjs` — **one JSON file** (`monkeytype-offline-data.json`) holding
  `{user: {personalBests, tags, customThemes, resultFilterPresets, favoriteQuotes, quoteRatings,
  typingStats, streak, xp, testActivity, lbOptOut: true, …}, results: [], config, presets}`.
  Every mutation writes through atomically (temp file + rename). Auto-created local user
  (`uid: "local"`, no auth at all).
- `api.mjs` — **~66 routes** stubbing the MonkeyType REST surface the frontend expects:
  `GET/PATCH /configuration(+schema)`, `/psas`, `/public/typingStats|speedHistogram`,
  `/users` (+`/tags` CRUD, `/personalBests`, `/customThemes`, `/resultFilterPresets`,
  `/favoriteQuotes`, `/stats`, `/streak`, `/testActivity`, `/currentTestActivity`, profile/name/
  password/email/reset stubs, discord/oauth stubs), `/results` (POST save, GET list/last/id,
  PATCH tags), `/configs`, `/presets` CRUD, `/quotes` (GET/POST/rating/report),
  `/leaderboards` (empty), `/connections`, `/ape-keys`. **This route list is a ready-made
  specification of what a MonkeyType-style client needs persisted** — for kbmodel it collapses to
  roughly: results history, PBs, settings, custom themes.
- `scoring.mjs` / `pb.mjs` — server-side mirrors of upstream XP/streak/test-activity and PB
  eligibility rules (including the `NO_PB_FUNBOXES` set), so the unmodified frontend keeps working.
- `index.mjs` — serves the built frontend `dist/` (static wordlists/themes/sounds included) + the
  API on loopback.

**Dropped vs upstream** (README + tree diff): ads (eg/pw), analytics & Sentry (kept as no-op stubs),
Firebase, service worker, cookie modal; leaderboards, friends, public profiles, inbox, quote
submission/reporting, account sign-in (auto local user); network funboxes (Wikipedia/poetry) hidden.
**Kept intact**: all five modes, all 446 wordlists, all themes, sounds, funboxes (except network),
command line, results screen, replay, custom themes.

**What this means for a native reimplementation**: the fork proves the entire test experience runs
against (a) static bundled data files and (b) a tiny local persistence layer — no server business
logic is load-bearing for the test itself. It also *complicates* nothing for kbmodel: its code is
GPL-3.0 like upstream, so it is reference material only; but its `api.mjs` + `store.mjs` are an
excellent, licence-clean *behavioural* spec for local history (and its data-file schema is simple
enough to reimplement from the description above).

## 9. "In the style of" — minimum mechanics checklist for a native-Rust (egui-class) test

Behavioural facts and mechanics are not copyrightable expression; a from-scratch Rust implementation
that matches the *feel* is fine **provided no GPL code, data files or assets are transcribed**
(see §11 for the licence verdict). The checklist below is what a faithful-feel offline test needs,
ordered by value:

**Must-have (the MonkeyType feel):**

1. **Word source**: bundled frequency-ordered wordlist(s) (§12 for clean sourcing); anti-repeat
   rule (≠ previous two words); optional per-theme lists.
2. **Word generation**: capitalise first word (+ after sentence-enders when punctuation on);
   optional punctuation injection (sentence-enders ~10 %, commas ~20 %); optional numbers
   (10 % → random 4-digit); trailing-space commit character folded into the target string.
3. **Per-frame key/char capture**: winit/egui input → a text-input event queue; ignore key repeats;
   backspace within word + back into previous word; error handling per `deleteOnError`/`stopOnError`
   semantics (§4.3).
4. **Word rendering with per-character state**: `untyped/correct/incorrect/extra` spans; incorrect
   shows the expected char (or typed char under "replace typos"); typed space → `_`; error colour +
   optional underline (`indicateTypos below`).
5. **Caret** at the next untyped character; blink; optional smooth glide; optional pace caret.
6. **Timing**: start on first input; monotonic-clock 1 s ticks anchored to the ideal grid
   (drift-corrected — `Instant` + reschedule, not a naive `sleep`); modes time/words/custom/zen;
   finish conditions (§4.4); restart key (Tab/Esc) with animation-optional fade.
7. **Scoring** (§5): wpm, raw wpm, accuracy (typed-chars basis), consistency (kogasa CV of
   per-second wpm), char stats `[correct, incorrect, extra, missed]`; AFK-seconds handling.
8. **Results screen**: the five core stats + missed words + per-second wpm chart; **local history
   persistence** (one JSON/SQLite file — the fork's store schema is the model); PB per
   (mode, size, language, punctuation, numbers) keyed strictly on wpm.
9. **Live feedback during the test**: running wpm/acc/timer; optional synthesised click/error sounds
   (MonkeyType's oscillator approach — no assets needed).

**Should-have (differentiators, cheap once the above exists):** themes as a 10-colour palette data
file; zen mode; custom text; quotes; keymap preview with next-key highlight; weak-spot practice
list; per-key dwell/overlap analytics — *this last one is where kbmodel's ergonomics model plugs
in: log physical keycodes alongside produced chars, exactly like MonkeyType's event log does.*

**Cut for v1 (upstream features that need a server or a browser):** accounts/leaderboards/friends/
inbox/tags/XP/streak/social; IME composition; funboxes (except maybe `layoutfluid`-style ideas);
tape mode; replay UI; sound packs beyond synthesis; ad-free "PSAs".

**egui mapping notes**: the frame-buffered render model (§6) maps 1:1 onto egui's immediate mode —
input events accumulate into a ring buffer, the UI renders from it per frame; per-letter spans are
`ui.layout`-positioned glyphs or a `text_edit`-free custom widget; the hidden-textarea trick is
unnecessary (egui gives raw key + char events directly — and with a system remap active, the char
egui receives *is* the remapped char, §10); the event-log architecture ports directly to a
`Vec<TestEvent>` with `Instant`-based ms timestamps.

## 10. Physical vs logical key identity — touchpoints for the grilling

From [Research Linux system-wide remap backends and safety (#9)](https://github.com/AndrewSlawinski/kbmodel/issues/9)
(closed): while a system-wide remap is active, the GUI's own typing test receives **remapped
characters** through the normal input path, and the grabbing process can also expose the **raw
physical stream**. MonkeyType's answer to "which stream do you measure" is unambiguous — and
kbmodel must make the same choice explicitly:

| Touchpoint | MonkeyType's choice | Why it matters for kbmodel |
|---|---|---|
| Error detection / correctness | **Logical** (produced char vs target char) | Under an active remap the test measures target-layout output — arguably the *point* of a remap-practice test. Measuring physical strikes instead would test the old layout while remapped |
| Accuracy / wpm stats | **Logical** | Same; but see next row — kbmodel's strain analytics want the physical stream *as well* |
| keyOverlap, key hold durations, key consistency | **Physical** (`event.code` from keydown events) | These ergonomics stats are only meaningful on the physical stream; a remap makes produced-char stats lie about finger travel |
| oppositeShiftMode | **Physical** (which shift key was used) | Purely physical-side check |
| Keymap display / next-key highlight | **Physical** (`event.code` → layout position) | Highlights where the key *is*, not what it produces |
| Layout emulator (§4.2) | **Physical in → logical out**, app-controlled | The precedent: when the app owns the mapping, it can compute the logical char from the physical code itself — no dependence on the OS keymap |
| Per-layout wordlists | **None exist** — words are layout-independent; layout only changes input mapping | If kbmodel wants per-layout wordlists (e.g. language-specific lists), that's a new feature, not a MonkeyType match |
| Replay / anti-cheat | Event log stores **both** streams (keydown codes + input chars) | The two-stream log is exactly what lets kbmodel detect "produced ≠ expected-for-physical-code" divergence and analyse strain per physical key |

**Decision forced onto [Decide typing-test scope and integration (#12)](https://github.com/AndrewSlawinski/kbmodel/issues/12)**
(together with [Decide live-remap product behaviour (#10)](https://github.com/AndrewSlawinski/kbmodel/issues/10)):
does the test measure physical strikes or produced characters? Recommendation from this research:
**score produced characters (MonkeyType semantics, robust under remap, matches what the user
perceives) while logging the physical stream alongside for ergonomics analytics** — the event-log
dual-stream pattern gives kbmodel its unique value (strain per physical key) without corrupting
typing-test semantics. If the raw stream is available (remap backend research: the grabbing process
sees it), log both; if not, degrade to produced-only and mark physical-derived stats unavailable.

## 11. Licence verdict per asset class (input to [Decide licence posture for MonkeyType-derived material (#8)](https://github.com/AndrewSlawinski/kbmodel/issues/8))

| Material | Status | Verdict for kbmodel (Apache-2.0) |
|---|---|---|
| Test/engine code (frontend, backend, packages) | GPL-3.0 | **Do not copy.** Reimplement from behaviour; mechanics/facts/algorithms are not copyrightable expression, but no transcription of TS/SolidJS code, no copying of non-trivial structure verbatim |
| Wordlists (`static/languages/*.json`) | GPL-3.0 repo; **data provenance undocumented** (community contributions; `english_450k`'s 450,012 words closely mirror Unlicense `dwyl/english-words`' 479k list — unconfirmed) | **Do not copy into an Apache-2.0 tree.** A bare word list has weak copyright, but a curated, frequency-ordered compilation is plausibly a copyrightable compilation *and* the repo licenses it GPL — the risk isn't worth it when clean alternatives exist (§12) |
| Quotes (`static/quotes/*.json`) | GPL-3.0 repo; community-contributed text | Same — don't copy; source quotes from public-domain texts (e.g. Project Gutenberg) if quote mode is wanted |
| Themes (184 palettes + 52 CSS files) | GPL-3.0 repo; some palettes derive from third-party schemes (Dracula MIT, Catppuccin MIT, Nord MIT-ish) | Palette *schema* (10 named slots) is a fine idea to adopt; populate from MIT/CC0 scheme sources with attribution, or ship a small default set + user-custom (the custom-theme feature makes bundled themes optional) |
| Fonts (42 woff2) | Individually licensed (mostly OFL-1.1; Roboto/Geist Apache-2.0; Hack MIT; Ubuntu UFL); **repo ships no licence files** | OFL/Apache fonts are fine for kbmodel **if fetched from official upstreams with their licence texts** — not lifted from the GPL repo. egui can also use system fonts or bundle only what it needs |
| Icons (Font Awesome Free 5.15.4) | Icons CC BY 4.0, fonts OFL-1.1, code MIT | Usable **with attribution**; but egui-class apps usually bring their own (egui built-in glyphs, or MIT/ISC sets like Tabler/Lucide) — simplest is to not need FA at all |
| Sounds (wav click packs) | **Undocumented provenance** in GPL repo | Don't copy. Synthesise (MonkeyType's own oscillator/scale options prove asset-free is viable) or source CC0 |
| Layout JSONs | GPL-3.0 repo data | kbmodel already has its own layout data (Oxeylyzer-lineage `.txt` matrices, 258 English layouts) — no need |
| Offline fork (all of it) | GPL-3.0 | Reference only; its API-route list and single-file store schema are usable as *behavioural* specs (facts), not as code |

**Bottom line for #8**: a clean-room native-Rust reimplementation + independently sourced
permissive wordlists + synthesised sounds + own/default themes keeps kbmodel fully Apache-2.0 with
zero GPL material. The only genuinely fork-dependent feature would be verbatim MonkeyType data
(wordlists/quotes/themes/sounds) — and §12 shows every one of those has a clean substitute.

## 12. Clean-room / permissive wordlist alternatives (verified 2026-12-23)

| Source | Licence | Fit |
|---|---|---|
| `dwyl/english-words` (479k words, text file) | **Unlicense** (public-domain dedication) | Clean base *vocabulary* — but unranked and noisy (inflections, abbreviations). Pair with own frequency ranking |
| Project Gutenberg texts | **Public domain** (US; note PG's trademark licence terms for the *brand*, not the texts) | **Cleanest frequency source**: compute your own ranked lists (top-200/1k/5k/10k/25k) from a PG corpus sample — exactly how to rebuild `english.json`…`english_25k.json` equivalents without touching GPL data |
| Tatoeba sentence corpus | Data **CC BY 2.0 FR** (attribution; the `tatoeba2` *website* repo is AGPL — irrelevant to the data) | Clean with attribution; good for frequency + phrase/quote material |
| `hermitdave/FrequencyWords` | Code MIT, **content CC-BY-SA-4.0** (derived from OpenSubtitles 2016/2018) | Share-alike — **incompatible** with clean Apache-2.0 distribution; avoid |
| `first20hours/google-10000-english` | Derived from Google Web Trillion Word Corpus via **LDC** (LDC2006T13) + Norvig's MIT ngrams; README: "educational and personal/research use … do not recommend … commercial purposes without licensing … from the LDC" | **Not clean** — avoid for a product |
| `rspeer/wordfreq` | Code Apache-2.0, but **data CC-BY-SA-4.0** + Google Books n-grams (research-only terms) + SUBTLEX (custom terms) | Data not redistributable cleanly — avoid |
| NLTK corpora (`nltk/nltk_data`) | Code Apache-2.0; **per-corpus licences vary** (some research-only) | Use only corpus-by-corpus after checking; the `words` corpus origin is itself murky |
| SCOWL | Mirrors exist (MIT/"other"); official licence needs direct verification | Possible candidate pending verification |
| Wiktionary derivatives (kaikki.org etc.) | **CC BY-SA** | Share-alike — avoid |
| Cambridge/Oxford/Merriam-Webster lists | Proprietary | Excluded |

**Recommendation for #8/#12**: build kbmodel's wordlists from **Project Gutenberg (frequency
ranking) + `dwyl/english-words` (vocabulary validation)** — both unencumbered — and ship theme
palettes from MIT/CC0 colour-scheme sources. Quote mode, if kept, sources public-domain texts.
This removes the entire GPL-data question from the product.

## 13. Sources

All fetched 2026-12-23 via `gh api` (contents + trees) from `monkeytypegame/monkeytype@master`
unless noted. Key files cited above:

- Repo/meta: `LICENSE`, `README.md`, `docs/CONTRIBUTING.md`, `docs/{LANGUAGES,FONTS,THEMES,QUOTES,LAYOUTS}.md`, `pnpm-workspace.yaml`
- Engine: `frontend/src/ts/test/test-logic.ts`, `test/engine/{words-generator,test-words,test-settings,test-timer,state,result-data,custom-text,pace-caret,practise-words,input-type,commands}.ts`, `test/{wordset,lazy-mode,layout-emulator,shift-tracker,english-punctuation,british-english,words-history,result-pb,weak-spot}.ts`, `test/engine/events/{data,types}.ts`
- Input: `frontend/src/ts/input/handlers/{keydown,insert-text,delete,before-delete,before-insert-text}.ts`, `input/helpers/{validation,util,after-input,fail-or-finish,word-navigation}.ts`, `input/{input-element,state}.ts`, `constants/{ignored-keys,modifier-keys}.ts`
- Scoring: `packages/event-log/src/{stats,chars,ngrams,timing-stats}.ts`, `packages/util/src/numbers.ts`, `packages/schemas/src/{configs,shared,layouts,languages,fonts}.ts`, `docs/specs/saved-event-log/spec.md`
- UI/assets: `frontend/src/ts/components/pages/test/{Words,WordLetter,letters,caret,TestConfig,Word}.tsx`, `states/words-render.ts`, `constants/{themes,fonts,quotes,layouts,sounds,default-config}.ts`, `static/{languages,quotes,themes,webfonts,layouts,sounds,images}/…` (tree listings + sampled files), `packages/funbox/src/list.ts`
- Offline fork (`Morteza-NW/monkeytype-offline@main`): `README.md`, `LICENSE`, `desktop/main.mjs`, `desktop/package.json`, `server/src/{index,api,store,scoring,pb,configuration}.mjs`, tree listings, `frontend/package.json`
- Licence checks: `FortAwesome/Font-Awesome@…/LICENSE.txt` (CC BY 4.0 / OFL-1.1 / MIT), `dwyl/english-words`, `hermitdave/FrequencyWords` (README licence section), `first20hours/google-10000-english` (LICENSE.md), `rspeer/wordfreq` (README licence section), `nltk/nltk_data`, `Tatoeba/tatoeba2`
