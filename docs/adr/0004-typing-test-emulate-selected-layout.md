# The typing test emulates the selected layout and scores produced characters

kbmodel's typing test (issue #12, feature 5 of 6 in the GUI-map destination) must choose what it measures. **Live remap** (#10, ADR 0003) makes system-delivered characters layout-dependent while the app is open, and research #11 found MonkeyType's answer unambiguous: score **produced characters** through the text-input pipeline, log physical keycodes alongside, and — when the app owns the mapping — derive the character itself via a layout emulator. Ticket #12 ratified the same identity contract and extended it: the test **emulates the selected candidate layout in-app, and that is the only scoring path — regardless of live-remap state.**

## Why emulate rather than read what the OS delivers

kbmodel's north star is evaluating candidate layouts. A test that scores OS-delivered characters measures a candidate only while live remap happens to be active, and silently changes what it measures when the remap toggle flips mid-run. Emulation — mapping raw physical keycodes through the selected grid's character table — makes the test a layout-evaluation tool under every remap state: the selection is locked for a running test, and toggling remap cannot change scores. With live remap active, system-delivered characters **equal** the emulation by construction (both derive from the same grid under #10's US-QWERTY reference-layout contract); residual divergence — compositor-layout mismatch, dead keys, modifier pass-through — surfaces through #15's overlay physical-key badge instead of corrupting scores.

## Why score produced characters, log physical separately

Correctness must live in the logical layer: measuring physical strikes under an active remap would test the old layout while the system emits the new one. But kbmodel's unique value is strain analytics per physical key, so the raw physical stream (keycodes + modifiers) is logged **alongside** produced characters in a dual-stream event log with monotonic-millisecond timestamps. Physical-derived stats (key overlap, hold durations) are logged but **never displayed** in v1 — their home is the deferred post-test ergonomics report, which needs #6's hand profile, #4's geometry/speed slice and #16's effort weights. Degrade rule: if a physical stream is ever unavailable, physical-derived data is marked unavailable, never faked. (On Linux the stream is always available: winit keycodes, plus the evdev raw stream while the remap grab is active.) The event-log types live in **`kbmodel-core`** (a new module beside `remap.rs`) — one shared vocabulary for the remap backend (#10), the overlay (#15) and the test (#12); the GUI crate collects, draws and persists via `Session`/`data_dir`.

## Considered Options

- **Score OS-delivered characters only** (test as a remap-practice tool) — rejected: meaningless with remap off and a candidate selected; mid-test remap toggling silently changes what is measured; reduces kbmodel's test to a MonkeyType clone instead of a layout-evaluation instrument.
- **Dual scoring** (emulation and OS-delivered results side by side) — rejected for v1: doubles the result surface and the PB key space for a comparison the overlay badge already provides live.
- **Physical-strike scoring** — rejected: tests the old layout under an active remap; contradicts #10's inherited identity contract and MonkeyType semantics.
- **Per-layout wordlists** — rejected as unnecessary: words are layout-independent (MonkeyType fact, #11 §3.3); the layout changes input mapping only. Tier selection is a content choice, not a per-layout one.

## Consequences

- The test never applies or restores live remap — remap state is user-toggled only (#10's single-toggle contract); the toggle stays clickable mid-test.
- Every completed result persists its full dual-stream event log in the flagged-validity store under `data_dir`; recorded typing is the future ergonomics report's input — real events are a genuinely new input for the analysis side, which consumes corpus n-grams today.
- The **emergency chord** is checked on the raw stream before any test logic consumes keys (restart is Esc/Tab — no collision with Ctrl+Space+Esc); modifier/dead-key combos follow #10's pass-through rule.
- A future "score what the OS delivers" mode (end-to-end system-pipeline practice) would contradict this ADR — an escalation to the owner, not a silent change.