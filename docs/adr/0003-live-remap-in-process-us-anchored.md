# Live remap runs in-process against a pinned US QWERTY reference

kbmodel's live remap (issue #10) makes physical keys produce the active candidate layout's characters everywhere on the system while the app is open. Research #9 established the only mechanism that works system-wide on KDE Wayland without compositor cooperation: the kanata/keyd architecture — `EVIOCGRAB` on the physical keyboard, re-emitted to a `uinput` virtual keyboard. Ticket #10 ratified an **in-process** backend on the `evdev` crate, strictly **while-app-open** (the `RemapBackend` seam's contract) — no child daemon, no systemd service, no root — with emission plans computed against a **pinned reference system layout: US QWERTY**.

## Why in-process, why while-app-open

The seam's contract ("while the app is open") maps exactly onto process lifetime, and crash safety is kernel-guaranteed: fd close releases the grab and destroys the virtual device on *any* exit — crash, `kill -9`, unwound panic. There is no orphan state to clean up, ever. The accepted cost: a hung remap thread takes the GUI down with it, recovered by the watchdog force-exiting the process (keyboard heals, app dies). A child daemon (InputPlumber/ydotool style) would isolate a hang from the GUI but adds IPC, parent-death monitoring, and a second process that can hang itself — kept as the documented escape hatch only if a future ticket demands hang-isolation or persistent devices.

## Why a pinned reference layout

evdev keycodes are layout-independent; the compositor applies its own keymap to whatever we emit. On Wayland there is no kernel-level way to emit an arbitrary character under an arbitrary layout, and no public API to read KWin's active layout at runtime — a mismatch is therefore undetectable and unenforceable. The product contract is documentation, not mechanism: a standing in-app notice while the remap is active, plus docs warning that changing the system layout drifts the output. Unproducible characters are a hard error at apply time — refuse, name the characters, never half-apply — a hook that cannot fire on the current English-only candidate set (all 41 distinct characters across the 258 english grids are producible by single US keycodes) but will matter if multi-language ever lands.

## Considered Options

- **Child daemon** — rejected: hang-isolation and persistent virtual devices are not requirements; the cost is IPC + orphan-state lifecycle + two processes to debug, and the daemon can hang itself (the watchdog problem relocates, it does not disappear).
- **Unicode-input (Ctrl+Shift+U) / clipboard-paste emission** — rejected for v1: kanata's own docs rate ibus unicode input "varying success" and app-dependent; clipboard is async, clobbers state, and needs a paste chord that survives the remap. Revisit only if multi-language candidates arrive.
- **keyd-style "require the US layout" refusal** — rejected as too blunt: kbmodel cannot verify the compositor's layout, so a refusal contract would be unenforceable; notice + docs is the honest envelope.
- **In-app-only remap** (the app's own capture following a layout, no system grab) — a distinct concept per the glossary ("in-app remap"); it does not serve the north star (trying a layout system-wide).

## Consequences

- The typing test **scores produced (logical) characters and logs the raw physical stream** — a dual-stream seam #12 inherits as its identity contract; the #15 overlay consumes the same streams (physical-key badges on divergence).
- The app's own shortcuts are subject to the remap: Ctrl/Alt/Meta/AltGr combinations pass through with physical keycodes; bare and shifted variants of the 30 grid positions are remapped case-aware (candidate uppercase via shift + target keycode); the **emergency chord** (Ctrl+Space+Esc, checked on raw input before remap logic) is the keyboard escape — restore + exit; temporary pause is the mouse-clickable GUI toggle (the grab is keyboard-only).
- Safety envelope: crash self-heal (kernel); hang → emergency chord, heartbeat watchdog (force-exit on loop stall), SIGTSTP → exit-never-stop; documented out-of-band escape (SSH + `pkill`, or a second keyboard) because VT-switch and Magic SysRq sit behind the same grab gate.
- All physical keyboards are grabbed (capability-filtered, hotplug-tolerant); no exclude list in v1. A permissions failure means the app starts and the toggle fails loudly with a copy-pasteable fix — never a silent degrade.
- Multi-language candidates would force the reference-layout stance to be revisited (per-character emission strategy or a pinned layout per candidate) — an escalation to the owner, not a backend change.
