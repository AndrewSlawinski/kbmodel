# Native-Rust GUI toolkit comparison for the kbmodel app

Research for [Compare native-Rust GUI toolkits for the app (#7)](https://github.com/AndrewSlawinski/kbmodel/issues/7),
under [Map: kbmodel GUI application (#1)](https://github.com/AndrewSlawinski/kbmodel/issues/1).
Researched 2026-12-23 against primary sources only (repo metadata via `gh api`, crate manifests,
licence files, docs.rs, CHANGELOGs, issue trackers). No toolkit was compiled.

## TL;DR

**Recommendation: egui/eframe** (MIT OR Apache-2.0). It is the only candidate that combines
per-frame custom drawing (the app's core interaction model), real text shaping, working
accessibility, dense-table support, and a licence that keeps kbmodel Apache-2.0 — with the
fastest release cadence of any candidate.

**Runner-up: iced** (MIT) — technically excellent (cosmic-text shaping, wgpu renderer) but it
loses on accessibility (still an open issue), table maturity, and release cadence.

**Licence trap confirmed:** slint is *not* free for an Apache-2.0 app. Its current terms
(v1.19.1) are triple-licensed: royalty-free / GPLv3 / commercial. Free use in an open-source
app means the combined work ships under **GPL-3.0**; staying Apache-2.0 requires a paid
commercial licence. Details below.

**"flx" could not be identified** as a Rust GUI toolkit — see [flx](#flx-could-not-be-identified).
Possible intended projects: floem or fltk-rs (both assessed below).

## What the app needs (from the map and sibling tickets)

- Live key-event capture while focused: press overlay during typing tests, the typing test
  itself ([Decide typing-test scope and integration (#12)](https://github.com/AndrewSlawinski/kbmodel/issues/12)).
  Focus-scoped capture only; system-wide remapping is a separate uinput backend, not the
  toolkit's job — but the event loop must be Wayland-compatible.
- Custom 2D drawing: keyboard diagrams, hand-skeleton visualisation, strain heatmaps
  ([Decide visualisation semantics (#15)](https://github.com/AndrewSlawinski/kbmodel/issues/15)).
- Dense interactive tables with drill-down (character/n-gram distributions).
- Configurator/editor UIs: sliders, numeric inputs, profiles, 3×10 layout editing.
- Text rendering + theming (MonkeyType-style aesthetics are the reference point).
- kbmodel-core embedded as a workspace crate; rayon analysis jobs off the UI thread.
- Licence compatibility with Apache-2.0; active maintenance; recent Rust; Wayland-first.

## Comparison matrix

| Criterion | egui/eframe | iced | slint | gtk-rs (GTK4) | dioxus | floem | gpui | blitz | macroquad |
|---|---|---|---|---|---|---|---|---|---|
| Licence | MIT OR Apache-2.0 ✅ | MIT ✅ | **Royalty-free / GPLv3 / commercial** ⚠️ | MIT (bindings); GTK4 is LGPL ✅ | Apache-2.0 ✅ but webview shell ❌ | MIT ✅ | Apache-2.0 ✅ | Apache-2.0 ✅ | Apache-2.0 ✅ |
| Paradigm | Immediate mode | Retained MVU (Elm) | Declarative `.slint` + Rust callbacks | Retained, GObject/C-style | React-like, rendered in webview | Retained, fine-grained reactivity | Immediate + retained hybrid | DOM/CSS (Stylo) | Game loop |
| Key-event model | Raw + cooked events, `Event::Key/Char`, IME via egui-winit | `Event::Key` + keyboard module | Via winit backend | GtkEventControllerKey | Web input events | Keyboard focus model | Zed-style input handling | DOM events | Raw via winit |
| Wayland | winit; `wayland` feature default-on; winit has text-input/IME | winit; wayland default feature; wayland-dlopen | winit backend | Native Wayland (first-class) | WebKitGTK (webview) | winit-based | winit-based | n/a (engine) | winit-based |
| Text shaping | harfrust + skrifa + font-types (HarfBuzz-quality, pure Rust) | cosmic-text (HarfBuzz+Rustybuzz) | parley + fontique + skrifa + icu_normalizer | Pango (best-in-class) | Browser engine | Own layout | Own text stack | Browser engine (Stylo) | Bitmap/TTF atlas only |
| Tables | egui_extras `TableBuilder`: lazy row ranges, auto-shrink, striped, header, heterogeneous rows; no built-in pagination (trivial to add) | Basic `Table` widget; no built-in pagination | Built-in `TableView` (model/view, sorting) | GtkColumnView/GtkListView (excellent, model/view) | HTML tables | Pre-1.0 | Zed-internal table | HTML tables (rich) | None (DIY) |
| Custom 2D drawing | `Painter`/epaint tessellation, `ImageData`, per-frame — natural fit | `canvas.rs` + custom widget API | Custom elements; drawing via `.slint` callbacks | Cairo/DrawingArea/Snapshot | CSS/canvas in webview | Drawing API (pre-1.0) | GPU-first drawing | CSS/Canvas | Trivial (game loop) |
| Accessibility | **accesskit, default-on in eframe; actively improved; kittest enforces accessible names** | **Missing — open issue #552**; keyboard focus/navigation also open (#489) | accesskit-based tree (internal/core/accessibility) | AT-SPI (best-in-class) | Browser a11y | None yet | None documented | Best-in-class | None |
| Maintenance | 0.38.1 released 2026-12-15; pushed 2026-12-18; 33.0k★ | 0.14.0 released 2025-12-07; pushed 2026-12-16; 32.4k★; 0.15.0-dev | v1.19.1 released 2026-11-24; pushed 2026-12-22; 25.1k★ | 0.11.5 released 2026-09-20; pushed 2026-12-21; 2.4k★ | 0.7.12 released 2026-12-10; pushed 2026-12-22; 40.2k★ | Repo pushed 2026-12-22; **last release v0.2.0 (2024-11-15)**; 4.4k★ | 0.3.0 (2026-12-09); pushed 2026-12-22; 8.5k★ | 0.2.1 crate; pushed 2026-12-22; 4.7k★; 593 open issues | 0.4.16 (2026-07-30); pushed 2026-08-18; 4.8k★ |
| MSRV / toolchain | rust-version 1.95 (recent stable; nightly fine) | rust-version 1.93, edition 2024 | Recent stable | Recent stable | Recent stable | Recent stable | Recent stable | Recent stable | Recent stable |
| Fit for this app | **Best fit** | Good, with gaps | Good UI, licence problem | Heavy for the job | Excluded (webview) | Too immature | Dark horse | Too exotic/young | Fallback only |

Repo metadata as of 2026-12-23 via `gh api repos/...` (stars/open-issue counts) and
crates.io (versions/dates). Licence files and manifests verified directly (links below).

## Per-candidate findings

### egui / eframe — RECOMMENDED

- **Licence:** `license = "MIT OR Apache-2.0"` in the workspace manifest; both
  `LICENSE-APACHE` and `LICENSE-MIT` present at repo root. Zero friction with kbmodel's
  Apache-2.0. ([emilk/egui](https://github.com/emilk/egui))
- **Maintenance:** v0.38.1 released 2026-12-15, repo pushed 2026-12-18, 33.0k★. Fastest
  release cadence of any candidate. 1,316 open issues — large, but actively triaged.
- **Custom drawing:** immediate mode is the right model for this app. The typing-test press
  overlay, strain heatmaps, and hand-skeleton overlay are all "redraw every frame from state"
  jobs; `egui::Painter` + epaint tessellation + `ImageData` (for the skeleton/texture work)
  make that direct, with no retained-widget plumbing.
- **Text:** `epaint` depends on `harfrust` (pure-Rust HarfBuzz port), `skrifa` and
  `font-types` — real shaping and font metrics, not the toy shaper egui was once criticised
  for. MonkeyType-style monospace theming is straightforward (`Fonts`/`FontData`, visual themes).
- **Accessibility:** `accesskit` is a hard dependency and the `accesskit` feature is **default
  in eframe** (eframe `Cargo.toml` default features). CHANGELOG shows sustained investment:
  AccessKit `SetValue`/`ReplaceSelectedText` in `TextEdit` (#8701), accessible-name enforcement
  in kittest (#8589), panel/menu trees (#8581), and a new runtime inspection protocol. This is
  the only immediate-mode candidate with working a11y.
- **Tables:** `egui_extras::TableBuilder` provides header rows, lazy row ranges (virtualised
  large distributions), `auto_shrink`, `striped`, `heterogeneous_rows`, `scroll_to_row`,
  `stick_to_bottom`. No built-in pagination — but paging/drill-down state is trivial to hold in
  immediate mode (that is what drill-down *is* here).
- **Keyboard/Wayland:** egui-winit forwards raw and cooked input (`Event::Key`, `Event::Char`),
  supports focus scoping (`wants_keyboard_focus`), and has IME plumbing (`allow_ime`,
  `IMEPurpose`). eframe's default features include `wayland` ("Required for Linux support") and
  `accesskit`. Underlying winit now ships a Wayland text-input/IME implementation
  (`winit-wayland/src/seat/text_input/`, `window/state/ime.rs`; IME tracking issue
  [rust-windowing/winit#1497](https://github.com/rust-windowing/winit/issues/1497) closed as
  completed). Renderers: glow (OpenGL, default) and an opt-in `wgpu` feature.
- **Toolchain:** `rust-version = "1.95"` — recent stable required; the workspace's nightly
  toolchain satisfies it. rayon jobs behind a job seam poll a progress struct per frame — the
  standard egui background-task pattern.
- **Weaknesses:** code-heavy UI construction (no declarative language/designer); immediate mode
  redraws every frame (fine here — the app is inherently per-frame); 1.3k open issues; a11y,
  while real, is younger than GTK's.

### iced — RUNNER-UP

- **Licence:** MIT ([iced-rs/iced](https://github.com/iced-rs/iced), `workspace.package`).
- **Tech:** retained Elm-style architecture; default renderers wgpu + vello-cpu; default
  features include `wayland`, `x11`, `wayland-dlopen`, `linux-theme-detection`. Text via
  **cosmic-text** (HarfBuzz+Rustybuzz) — arguably the best pure-Rust text stack of the field.
  `widget/src/table.rs` (19.7 kB) exists but has **no built-in pagination**; `canvas.rs` covers
  custom drawing. `rust-version = "1.93"`, edition 2024.
- **Maintenance:** v0.14.0 released 2025-12-07 — a year-old stable; 0.15.0-dev on main; repo
  pushed 2026-12-16; 32.4k★; 564 open issues. Active, but a slower release cadence than egui.
- **Why it lost:**
  1. **Accessibility is missing.** Issue
     [iced-rs/iced#552 "Implement accessibility support"](https://github.com/iced-rs/iced/issues/552)
     is still open; [#489](https://github.com/iced-rs/iced/issues/489) (widgets not focusable /
     keyboard-controllable in native UI) is open; there is no accessibility module in
     `winit/src`. For a tool that visualises strain and may be used by people with RSI, this is
     a real gap.
  2. **Table/drill-down ergonomics:** basic table, no pagination, and drill-down means more
     retained-state plumbing than immediate mode.
  3. Per-frame overlays (press overlay, heatmap) work via canvas but are more indirect than
     egui's "draw it this frame" model.
- **Strengths:** cosmic-text shaping, wgpu-first rendering, clean architecture, MIT. If the
  owner prefers an Elm-like retained model and can live without a11y for now, iced is viable.

### slint — licence trap (assessed, not recommended for an Apache-2.0 app)

- **Current terms (verified in [slint-ui/slint LICENSE.md](https://github.com/slint-ui/slint/blob/main/LICENSE.md), v1.19.1):** the framework is
  **triple-licensed** — (1) a **Royalty-free License** for *proprietary* desktop/mobile/web
  apps at no cost (embedded excluded; requires disclosure via the `AboutSlint` widget or badge,
  else commercial), (2) **GNU GPLv3** for open source, (3) a **Commercial licence** for
  proprietary including embedded. Docs/examples are MIT.
- **Consequence for kbmodel:** using slint in an open-source app means the combined work ships
  under **GPL-3.0** (the free route — your own files may stay Apache-2.0, but the distributed
  app is GPL). Keeping the app Apache-2.0 requires buying a commercial licence. The
  royalty-free option does not solve an open-source app: it is written for proprietary
  distribution with attribution. **This is the known trap, and it is real.**
- **Tech (for completeness):** declarative `.slint` language with Rust callbacks; winit-based
  desktop backend (Wayland via winit); renderers: software, femtovg (GL), skia, anyrender;
  text via parley + fontique + skrifa + icu_normalizer (`shared-parley` feature); accesskit-based
  accessibility tree (`internal/core/accessibility/accesskit_tree.rs`); built-in `TableView`;
  live-preview and editor tooling are genuinely nice. v1.19.1 released 2026-11-24, pushed
  2026-12-22, 25.1k★.
- **Verdict:** good toolkit, wrong licence economics for this project unless the owner decides
  to GPL the app or pay.

### gtk-rs (GTK4) — strongest a11y/text, wrong ergonomics

- **Licence:** gtk4-rs bindings are MIT; GTK4 itself is LGPL-2.1+ — dynamic linking keeps the
  app Apache-2.0. ([gtk-rs/gtk4-rs](https://github.com/gtk-rs/gtk4-rs))
- **Tech:** GtkColumnView/GtkListView are the best dense-table widgets in the field (model/view,
  sorting, filtering); Pango gives best-in-class text shaping; AT-SPI accessibility is
  best-in-class; Wayland is first-class (GTK is a Wayland-native toolkit). v0.11.5 released
  2026-09-20, pushed 2026-12-21, 2.4k★, 85 open issues.
- **Why not:** retained GObject/C-style API means the most boilerplate for this app's
  per-frame overlays and immediate-mode-style interactions; custom 2D drawing (Cairo/Snapshot)
  is workable but heavier than egui's Painter; the dependency surface (GTK + Pango + GObject)
  is large; Rust ergonomics are second-class compared to the Rust-native options.

### dioxus — excluded by the owner's decision

- Apache-2.0, v0.7.12 (2026-12-10), 40.2k★, very active ([DioxusLabs/dioxus](https://github.com/DioxusLabs/dioxus)).
- **But `dioxus-desktop` depends on `wry` with the `os-webview` feature** (verified in
  `packages/desktop/Cargo.toml`) — it is a webview shell (WebKitGTK on Linux), which the owner
  has explicitly ruled out (native-Rust GUI, no Electron/webview shell). Not eligible.

### floem — active but pre-1.0 (possible intended "flx"?)

- [lapce/floem](https://github.com/lapce/floem): MIT, "native Rust UI library with
  fine-grained reactivity", 4.4k★, repo pushed 2026-12-22 (very active), but the last release
  is **v0.2.0 (2024-11-15)** — over a year without a release; used via git (Lapce itself).
  No accessibility story yet. Promising, not production-ready for this app.

### fltk-rs — viable but C++-backed (possible intended "flx"?)

- [fltk-rs/fltk-rs](https://github.com/fltk-rs/fltk-rs): MIT, 1.9k★, pushed 2026-11-22, 8 open
  issues. Bindings to FLTK (C++). Lightweight, immediate-ish retained widgets, fast; but adds a
  C++ dependency, has no modern a11y/text-shaping story comparable to the above, and the widget
  aesthetic is dated for MonkeyType-style theming.

### gpui — dark horse

- [zed-industries/gpui](https://github.com/zed-industries/gpui): **Apache-2.0** (verified:
  crates.io licence field + root `LICENSE-APACHE`; note the Zed *editor* is GPL, gpui is not),
  8.5k★, 388 open issues, pushed 2026-12-22, crate 0.3.0 (2026-12-09). GPU-accelerated
  "immediate and retained" hybrid — the framework behind Zed. Interesting, but: young as a
  standalone crate, documentation is thin, the API is shaped around Zed's app architecture, and
  there is no documented a11y story. Worth watching; not the safe choice today.

### blitz — surprising candidate (now DioxusLabs)

- [DioxusLabs/blitz](https://github.com/DioxusLabs/blitz): Apache-2.0, 4.7k★, 593 open issues,
  pushed 2026-12-22 — "a radically modular HTML/CSS rendering engine" (Stylo/Taffy-based, pure
  Rust + wgpu, **not** a webview; has an `accessibility` feature). Crate 0.2.1. If the owner
  ever wanted "web-grade tables and text without a webview", this is the route — but it is a
  DOM paradigm shift, 0.2.x maturity, and a large open-issue backlog. Not recommended now.

### macroquad / miniquad — low-level fallback only

- [not-fl3/macroquad](https://github.com/not-fl3/macroquad): Apache-2.0 (`LICENSE-APACHE`),
  4.8k★, pushed 2026-08-18, 363 open issues, crate 0.4.16 (2026-07-30). A game loop: trivial
  immediate drawing, raw winit input, but **no widget/table ecosystem, no a11y, only bitmap/TTF
  atlas text**. Usable as an escape hatch for the visualisation canvas if a toolkit ever fights
  us, but it would mean rebuilding tables, forms and text input from scratch. Not recommended as
  the primary.

### xilem / masonry (and druid)

- [linebender/xilem](https://github.com/linebender/xilem): Apache-2.0, 5.7k★, active
  (pushed 2026-12-22), crate 0.5.0 — self-described as "**an experimental** Rust architecture
  for reactive UI" (Masonry = retained widget tree foundation). The successor line to druid,
  whose development has stalled. Explicitly experimental: not a foundation for this app today.

### flx — could not be identified

No actively maintained Rust GUI toolkit named "flx" could be found:

- The `flx` crate on crates.io (0.2.2, last updated 2017) is an unrelated full-text search
  library.
- The only Rust project named "flx" found via GitHub and web search is
  [itome/flx](https://github.com/itome/flx) — a *terminal* UI ("Flutter DevTools for terminal
  lovers"), MIT, last push 2024-06-13 (abandoned ~2.5 years), 90★.
- GitHub topic/name searches (`flx` + gui/rust) return no GUI toolkit.

If the owner meant a specific project, please name it; the closest real candidates by name are
**floem** and **fltk-rs** (both assessed above). As evidence stands, "flx" is not viable.

## Licence verdicts (summary)

| Toolkit | Licence | Apache-2.0 app? |
|---|---|---|
| egui/eframe | MIT OR Apache-2.0 | ✅ yes, as-is |
| iced | MIT | ✅ yes |
| slint | Royalty-free / GPLv3 / commercial | ⚠️ only if app ships GPL-3.0 (free) or you pay; royalty-free is for proprietary apps with attribution |
| gtk-rs | MIT (bindings), GTK4 LGPL | ✅ yes (dynamic link) |
| dioxus | Apache-2.0 | ✅ licence-wise, ❌ webview shell excluded by decision |
| floem | MIT | ✅ yes |
| fltk-rs | MIT (FLTK C++ dep) | ✅ yes |
| gpui | Apache-2.0 | ✅ yes |
| blitz | Apache-2.0 | ✅ yes |
| macroquad | Apache-2.0 | ✅ yes |
| xilem | Apache-2.0 | ✅ yes |

## Recommendation

**Use egui/eframe**, embedded as a workspace crate next to kbmodel-core, with rayon analysis
jobs behind the existing job seam polled per frame.

Rationale (top facts):

1. **Licence:** MIT OR Apache-2.0 — the app stays Apache-2.0 with no action. (slint would force
   GPL-3.0 or a paid licence; that alone disqualifies it absent an owner decision.)
2. **Interaction model matches the app:** the typing-test press overlay, strain heatmaps and
   hand-skeleton overlay are per-frame redraws of live state — exactly what immediate mode is
   for, via `Painter`/`ImageData`, with raw + cooked key events, focus scoping, and IME
   plumbing in egui-winit over a Wayland-capable winit.
3. **Maturity where it counts:** HarfBuzz-quality shaping (harfrust/skrifa in epaint),
   default-on accesskit accessibility that the team actively improves, `egui_extras` lazy-row
   tables for the distribution drill-downs, and the fastest release cadence in the field
   (0.38.1 two weeks before this research).

**What would overturn it:**

- If the owner wants a declarative UI language with live-preview tooling enough to accept
  shipping the app under GPL-3.0 (or paying for slint) → slint becomes viable.
- If best-in-class accessibility and table widgets outweigh API weight → GTK4/gtk-rs.
- If the owner strongly prefers a retained Elm-style architecture and accepts the a11y gap →
  iced.
- If egui's per-frame redraw model proves problematic for a specific screen (unlikely for a
  typing app), macroquad remains the low-level escape hatch for the canvas.

## Verification notes

- Repo metadata (stars, open issues, pushed_at, licence, archived) from `gh api repos/<owner>/<repo>`,
  2026-12-23.
- Versions/dates from crates.io API and GitHub releases.
- Licence claims read from the actual licence files/manifests (egui workspace `Cargo.toml`,
  eframe/epaint/egui_extras manifests, iced `workspace.package` + `graphics/Cargo.toml`,
  slint `LICENSE.md` + `internal/` sources, gpui `LICENSE-APACHE` + crates.io field,
  dioxus `packages/desktop/Cargo.toml`, macroquad `LICENSE-APACHE`).
- Wayland IME: `rust-windowing/winit` `winit-wayland/src/seat/text_input/` and
  `window/state/ime.rs`; tracking issue winit#1497 closed completed.
- iced a11y gap: iced issues #552, #489 (open).
- egui a11y investment: egui CHANGELOG entries (#7701, #8581, #8589, #8701, inspection protocol).
