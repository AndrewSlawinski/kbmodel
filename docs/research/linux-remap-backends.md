# Linux system-wide remap backends and safety

Research for [Research Linux system-wide remap backends and safety (#9)](https://github.com/AndrewSlawinski/kbmodel/issues/9),
under [Map: kbmodel GUI application (#1)](https://github.com/AndrewSlawinski/kbmodel/issues/1).
Findings feed [Decide live-remap product behaviour (#10)](https://github.com/AndrewSlawinski/kbmodel/issues/10).
Researched 2026-12-23 against primary sources only: Linux kernel source (torvalds/linux @ master),
kanata and keyd docs + source, xdg-desktop-portal interface XML, KWin source, wayland-protocols spec,
crates.io metadata. **Static research only** — nothing on this machine was opened against
`/dev/uinput` and no input device was grabbed.

The seam being filled: `kbmodel-core/src/remap.rs` — `RemapBackend::apply(&mut self, layout: &Layout)`
/ `restore()`, where `Layout` is a 3×10 matrix of 30 chars (`char_at(position)` / `position_of(char)`,
see `kbmodel-core/src/layout/`). Semantics per the module doc: *"while the app is open, the key at each
grid position produces the character the active layout puts there."*

## TL;DR

**Recommendation: the kanata/keyd architecture — grab the physical keyboard with `EVIOCGRAB`,
re-emit transformed events to a `uinput` virtual keyboard — implemented in-process on the
`evdev` crate (cmr/evdev 0.13.x, the exact stack kanata ships in production), with `signal_hook`
for signal handling.** It is the only mechanism that works system-wide under KDE Wayland without
compositor cooperation, and its failure mode is kernel-guaranteed safe on process death: closing
the fds releases the grab *and* destroys the virtual device (verified in kernel source below).

**The hard part is not the backend — it is the character semantics.** evdev deals in layout-independent
keycodes; characters come from the compositor's XKB keymap. *No kernel-level mechanism exists on
Wayland to emit an arbitrary character under an arbitrary system layout.* kanata ships `Ctrl+Shift+U`
(ibus/X11 unicode input — "varying success" per its own docs) plus clipboard actions as fallbacks;
keyd ships XCompose macros and simply *requires the default US layout*. kbmodel's
`Layout::char_at` is character-based, so a product decision on fallback behaviour is unavoidable —
that is ticket #10's grilling, not this ticket's.

**Top safety findings:** (1) process crash self-heals at the kernel level; (2) a *hang* is the real
failure mode — the grabbed keyboard goes dead for everyone, including VT-switch and Magic-SysRq
handlers, so an emergency passthrough chord + watchdog + documented out-of-band escape are required;
(3) while remapped, **the GUI app's own input is remapped too** — its typing test would see target-layout
characters, and its own shortcuts may be remapped away. Implications flagged for #10, not decided here.

## 1. Backend landscape

### 1.1 The uinput virtual-keyboard architecture (kanata / keyd / evremap / ydotool / input-remapper)

Every working Linux system-wide remapper converges on the same design:

1. Open the physical keyboard(s) via **evdev** (`/dev/input/event*`) and take an exclusive
   **grab** (`EVIOCGRAB` ioctl) so the rest of the system stops seeing raw events.
2. Create a **virtual keyboard** through the `uinput` kernel module (`/dev/uinput`) declaring
   keyboard capabilities.
3. Run an event loop: read physical events, transform them, re-emit to the virtual device.

The kernel docs describe uinput as: *"a kernel module that makes it possible to emulate input devices
from userspace. By writing to /dev/uinput … a process can create a virtual input device with specific
capabilities. Once this virtual device is created, the process can send events through it, that will be
delivered to userspace and in-kernel consumers."*
(source: `Documentation/input/uinput.rst`, torvalds/linux)

Because this lives *below* the display server, it is effective uniformly on Wayland, X11 and the
Linux console. evremap's README states it plainly: *"Because evremap targets the evdev layer of
libinput, its remapping is effective system-wide: in Wayland, X11 and the linux console."*
(source: github.com/wez/evremap README — note: evremap itself is stale, last push 2024-08)

Prior art, all alive or instructive:

| Project | Lang | Status | Architecture notes |
|---|---|---|---|
| [kanata](https://github.com/jtroo/kanata) | Rust | active (8.2k★, pushed 2026-12) | grab + uinput in-process; `evdev` 0.13 + `nix/ioctl` crates; systemd user service optional |
| [keyd](https://github.com/rvaiya/keyd) | C | active (6.2k★) | root daemon; "system wide daemon which remaps keys using kernel level input primitives (evdev, uinput)" (README) |
| [wez/evremap](https://github.com/wez/evremap) | Rust | stale (2024-08) | grab + virtual device; libevdev (C); runs as root |
| [ShadowBlip/InputPlumber](https://github.com/ShadowBlip/InputPlumber) | Rust | active (pushed 2026-12) | daemon that "translate[s] their input to a variety of virtual device formats" |
| [sezanzeb/input-remapper](https://github.com/sezanzeb/input-remapper) | Python | active (6.1k★) | evdev+uinput, GUI-configurable |
| [ydotool](https://github.com/ReimuNotMoe/ydotool) | Go | active | injection-only (no remap): `ydotoold` daemon holds a *persistent* virtual device because udev recognition is slow and clients are short-lived (README, "Why a background service is needed") |

### 1.2 evdev grabbing semantics (kernel-verified)

All claims below verified against torvalds/linux master sources on 2026-12-23 (line numbers approximate):

- `EVIOCGRAB` is `_IOW('E', 0x90, int)` — "Grab/Release device"
  (`include/uapi/linux/input.h:186`). `EVIOCGKEY` (`:173`) reads global key state — used by kanata
  to wait for all keys released before teardown.
- **One grabber only**: `evdev_grab` returns `-EBUSY` if the device is already grabbed
  (`drivers/input/evdev.c`, `evdev_grab`).
- **While grabbed, events go only to the grabbing client**: `input_pass_values` passes the event batch
  to `dev->grab`'s handle and skips every other handler; `evdev_events` likewise delivers to
  `evdev->grab` exclusively (`drivers/input/input.c`, `drivers/input/evdev.c`). The kernel comment on
  `input_grab_device`: *"When a device is grabbed by an input handle all events generated by [the
  device] … are ignored while device is grabbed"* (`drivers/input/input.c:513-518`).
  **Corollary that matters for kbmodel**: the grabbing process can still read its *own* device —
  the grab excludes everyone *else*.
- **Grab is released when the fd closes**: `evdev_release` (the file-op run on final `close()`,
  which the kernel performs on *any* process exit — crash, `kill -9`, panic) calls `evdev_ungrab`
  (`drivers/input/evdev.c`, `evdev_release`). Same on device disconnect (`evdev_revoke`).
- **The virtual device dies with its fd**: `uinput_release` calls `uinput_destroy_device`
  (`drivers/input/misc/uinput.c`). A uinput device has no existence beyond the process holding its fd.
- **Consequence for the grabber's hang**: while a process holds a grab but stops processing, its
  device's events reach *nobody* — the compositor sees no keys, the virtual device emits nothing.
  Other in-kernel consumers are input handlers behind the same gate: the VT console keyboard handler
  (`drivers/tty/vt/keyboard.c`, `kbd_handler.event = kbd_event`) and the SysRq handler
  (`drivers/tty/sysrq.c`, `sysrq_handler`) are both starved. **A hung grabber therefore blocks
  keyboard-driven VT switching and Magic SysRq too** — the keyboard-only escape hatches are gone;
  recovery needs SSH, a non-grabbed input device, or an out-of-band kill. (kanata and keyd ship no
  watchdog; kanata's in-process mitigations are analysed in §3.)

### 1.3 X11 (background — the target machine is KDE Wayland)

X11 offers three layers, none better than uinput for this job:

- **XKB** (`xmodmap`, `setxkbmap`, `XChangeKeyboardMapping`): rewrites the keycode→keysym map.
  Display-global (or per-X-server), fights the DE's own XKB management, and is per-display not
  per-process — exactly the "system-wide" behaviour wanted, but X11-only and fragile across DE settings.
  keyd's docs note the interaction hazard from the other side: higher-level tools like `setxkbmap`
  *"may be lost when the daemon is (re)started"* (keyd issue #183, cited in keyd docs).
- **XTest** (`XTestFakeKeyEvent`, `XGrabKey`/`XGrabKeyboard`): inject/intercept at the X server.
  Works, but X11-only, subject to X focus/security rules, and superseded by uinput for system-wide use.
- **uinput**: the kernel mechanism above — identical under X11 and Wayland. This is why every modern
  remapper uses it regardless of display server.

X11 remains relevant only as a fallback target if kbmodel ever runs under XWayland-less X11 sessions;
nothing in the design below is X11-specific.

### 1.4 Wayland realities (the target environment)

- **No global interception or injection for unprivileged clients.** The compositor owns all input;
  there is no X11-style global grab. The only protocol-level injection path is
  `zwp_virtual_keyboard_v1` (wayland-protocols, staging): a client sets its *own* XKB keymap
  (`keymap(format, fd, size)`) and then sends raw key events + modifier state — which would give
  truly layout-independent character output. But the spec itself gates it: *"If the compositor
  enables a keyboard to perform arbitrary actions, it should present an error when an untrusted
  client requests a new keyboard"* (`error.unauthorized`).
  (source: wayland.app/protocols/virtual-keyboard-unstable-v1)
- **KWin does not implement it.** KWin's source tree contains no `zwp_virtual_keyboard` references;
  its "Virtual Keyboard" KCM is an *on-screen keyboard selector* ("automatically enabled when there
  is no hardware keyboard detected" — `doc/kwinvirtualkeyboard/index.docbook`), and `src/inputmethod.cpp`
  is the IME/text-input *server* side (for on-screen keyboards), not client injection.
  (checked against KDE/kwin mirror, pushed 2026-12)
- The ecosystem works around this with **wl-uinput-proxy** (pgaskin, active 2026-06): a client-side
  proxy that implements `zwp_virtual_keyboard_v1` *on top of uinput* for remote-desktop tools
  (wayvnc, RealVNC) talking to compositors with "broken/incomplete virtual input implementations".
  Its README is the best single write-up of the keycode↔keysym problem — see §2.
- **Portals do not help.** The xdg-desktop-portal interface set contains no input-injection portal:
  `InputCapture` is *capture-only* ("events from physical or logical devices are sent directly to the
  application instead of being used to update the pointer position" — for screen readers/cloud gaming;
  consent dialog; "The compositor is always in control";
  source: `data/org.freedesktop.portal.InputCapture.xml`). `RemoteDesktop` does have
  `NotifyKeyboardKeycode`/`NotifyKeyboardKeysym`, but only inside an active, user-consented remote
  desktop session (`CreateSession` → `Start` consent dialog) — not a persistent remap channel.
  `GlobalShortcuts` registers hotkeys, it does not remap.
- **What KWin/libinput do with a new uinput keyboard**: they treat it as an ordinary second keyboard —
  which is precisely why kanata/keyd work on Wayland. Two documented papercuts:
  - libinput's *disable-while-typing* distinguishes internal vs external keyboards by hardware quirks;
    a virtual device subsuming both needs a quirk (`MatchName=keyd*keyboard` +
    `AttrKeyboardIntegration=internal` in `/etc/libinput/local-overrides.quirks`) — keyd README.
  - kanata makes the uinput device's *bus type* configurable (default `I8042`): `BUS_USB` breaks
    disable-touchpad-while-typing on some Wayland setups, `I8042` breaks others
    (kanata config.adoc `linux-output-bus-type`, PR #661 / issue #1131).
- **Device recognition is not instant**: udev/libinput take time to notice a fresh uinput device.
  ydotool's daemon exists mostly for this reason; kanata calls
  `enumerate_dev_nodes_blocking()` after `build()` to wait for the devnode before using the device.
  A backend that creates the virtual device per `apply()` races this; create it once and keep it
  (see §5).

### 1.5 Rust crates (crates.io metadata checked 2026-12-23)

| Crate | Version / updated | Downloads | Verdict |
|---|---|---|---|
| **`evdev`** (cmr/evdev) | 0.13.2 / 2025-09 (repo pushed 2026-05) | 3.1M | **Use this.** `Device::open`, `Device::grab/ungrab` (EVIOCGRAB), `get_key_state` (EVIOCGKEY), event reading, **plus** `uinput::VirtualDevice::builder()` (UI_DEV_SETUP/CREATE, key/axis/prop setup). This is kanata's production dependency (kanata Cargo.toml: `evdev = "0.13.0"`). One crate covers both halves of the architecture. |
| `evdev-rs` (ndesh26) | 0.6.3 / 2025-09 | 481k | libevdev FFI bindings (grab + uinput via the C libevdev). Viable alternative if the pure-Rust crate ever stalls; adds a C dependency. |
| `nix` | 0.32.0 / 2026-11 | 1.1B | General *nix bindings; kanata uses `nix` 0.26 with the `ioctl` feature for raw ioctls. Useful complement (e.g. `ENODEV` handling), not the primary path. |
| `signal-hook` | 0.4.6 / 2026-10 | 344M | Actively maintained; kanata uses it for its SIGINT/SIGTERM/SIGTSTP handler thread. Use for §3's signal design. |
| `uinput` (meh/rust-uinput) | 0.1.3 / **2018** | 204k | Abandoned. Avoid. |
| `uinput-sys` | 0.1.7 / **2018** | 296k | Old raw constants. Avoid (the `evdev` crate bundles what's needed). |
| `input-linux-kit` | — | — | **Does not exist** on crates.io or GitHub (searched 2026-12-23). The ticket's premise on this name is wrong; the real candidates are the ones above. |

## 2. Character-level mapping semantics — the hard truth

### 2.1 The keycode/keysym gap

evdev keycodes are **layout-independent physical-position codes** (`KEY_Q` is "the key where QWERTY
puts Q"). Characters are produced by the *compositor's XKB keymap* applied to those keycodes. As
wl-uinput-proxy's README puts it: *"Applications typically work with keysyms rather than raw keycodes,
which are translated according to the keymap"*, and critically: *"since we're emulating a physical
input device using uinput, we can't send a keymap since the kernel has no concept of that for evdev
devices"* — the compositor applies **its own** keymap to whatever keycodes the virtual device emits.

So a uinput-based backend can guarantee *"the key at position p sends keycode K"*, but
*"sends character C"* holds only insofar as the **current system layout** maps K (+ modifiers) to C.

### 2.2 What kanata and keyd actually do

**kanata** remaps *keys*, not characters, and composes with the user's layout. For arbitrary
characters it offers:

- `unicode` action → on Linux, *"pressing Ctrl+Shift+U, typing the unicode hex value, then pressing
  Enter"* (config.adoc, "Linux only: linux-unicode-u-code"). That is the X11/ibus unicode input
  mechanism. Its own platform-known-issues page: *"Unicode support has varying success due to many
  applications not supporting the `ibus` input mechanism. Using xkb to map keys to unicode or using
  clipboard actions are more consistent solutions."* Extra knobs exist (`linux-unicode-u-code` for
  when a userspace remap moves the "u" keycode; `linux-unicode-termination` — Enter "may not work in
  some applications", configurable to space/enter-space).
- **Clipboard actions** (`clipboard-set` + a simulated paste, with `clipboard-save`/`restore` to
  preserve clipboard content) — flagged in the docs as *"may output unicode characters more
  consistently"*, because pasting bypasses keyboard interpretation entirely. Cost: async, clobbers
  clipboard state, needs a paste chord that itself survives the remap.

**keyd** maps keys (its shipped *layouts* — the closest analogue to kbmodel's use case — are
keycode→keycode tables: `a = b`). For arbitrary UTF-8 it converts to **XCompose macros** via a
shipped compose file (`/usr/share/keyd/keyd.compose` → `~/.XCompose`), with two hard requirements
straight from its docs: *"you will need to be using the default US layout on your display server"*
(non-English users are told to set the layout *within keyd*), and compose sequences *"are affected by
modifiers in the normal way"*. (It also documents a GTK4 crash bug with large XCompose files.)

### 2.3 What a kbmodel backend must do for "position p emits `Layout::char_at(p)`"

`Layout` is a char matrix, so the backend needs two mappings:

1. **position → physical keycode**: a reference physical map (QWERTY-anchored: row 0 =
   `KEY_Q..KEY_P`, row 1 = `KEY_A..KEY_SEMICOLON`, row 2 = `KEY_Z..KEY_SLASH`, matching the
   3×10 grid in `static/layouts/<lang>/*.txt`). Keycodes are layout-independent, so this map is
   stable across system layouts.
2. **target character → emission strategy**, per `Layout::char_at(p)`. Options, in decreasing
   reliability:
   - **Keycode-space remap** (kanata/keyd semantics): emit the keycode that produces the character
     *under the current system layout*. True "any layout" support requires querying the live XKB
     map — and **there is no public Wayland API to read KWin's active layout at runtime** (xkbcommon
     can compile static config files, but runtime layout switches by the user are invisible to
     clients; wl-uinput-proxy calls its own keymap logic "racy if the compositor switches keymaps
     rapidly"). Practical version: assume/pin a reference system layout (keyd's US-layout
     requirement), or compute the mapping against the layout the app believes is active and
     re-apply on change detection.
   - **Unicode input** (Ctrl+Shift+U): layout-independent in principle, but app-dependent
     (kanata: "varying success"; ibus-dependent on Wayland).
   - **Clipboard paste**: bypasses key interpretation entirely — the most consistent character
     output — but async, clobbers the clipboard, and needs a paste mechanism.
   - **XCompose**: X11-centric; on Wayland only what the toolkit/compositor emulates; keyd shows the
     US-layout constraint it inherits.

### 2.4 What breaks (candidate list for #10's grilling)

- **Non-Latin / variant system layouts**: a character the active layout cannot produce at all is
  unproducible via keycodes (wl-uinput-proxy: *"You can't type characters which can't be typed using
  the current keymap"*). Cyrillic system layout + Latin target chars = broken unless the fallbacks
  kick in.
- **Dead keys & compose**: emitted keycode sequences pass through the compositor's full XKB state
  machine — a target character that is (or follows) a dead key may compose unexpectedly or eat the
  next keystroke. keyd: generated compose sequences "are affected by modifiers in the normal way".
- **Modifier layers**: AltGr/level-3 shifts, caps lock, latched modifiers all interact; kanata
  documents key-repeat and rapid-event misbehaviour as known issues (platform-known-issues:
  discussions #422, #733; issues #450, #740, with `rapid-event-delay` as a workaround).
- **Apps without ibus/unicode-input support**: the Ctrl+Shift+U fallback silently fails there.
- **The GUI app's own input** (§3.4) — a kbmodel-specific breakage.

## 3. Safety analysis — the critical failure modes

### 3.1 Process death: kernel-guaranteed self-heal (verified)

On **any** process termination — clean exit, panic that unwinds out of `main`, `kill -9`, segfault —
the kernel closes every fd, which triggers, in kernel code:

- `evdev_release` → `evdev_ungrab` → the physical keyboard's events flow to the compositor again
  (`drivers/input/evdev.c`).
- `uinput_release` → `uinput_destroy_device` → the virtual keyboard vanishes from the system
  (`drivers/input/misc/uinput.c`).

**A crash cannot leave the remap stuck or the keyboard dead.** This is the single most important
property for kbmodel: the trait's lifetime ("while the app is open") maps exactly onto fd lifetime,
and the OS enforces it. Consequence for design: **do not over-invest in restore-on-exit ceremony**;
the kernel does the heavy lifting. Explicit cleanup is for *politeness* (no stuck modifiers, no
orphaned virtual device while the process lingers), not for correctness on death.

### 3.2 Process hang: the real failure mode

A hung grabber holds `EVIOCGRAB` forever while processing nothing (§1.2): the physical keyboard is
dead system-wide, the virtual device emits nothing, and — because the VT console and SysRq handlers
are input handlers behind the same grab gate — **keyboard-driven VT switching and Magic SysRq are
also unavailable**. Neither kanata nor keyd ships a watchdog. kanata's in-process mitigations, all
worth copying:

- **Emergency chord**: Left-Ctrl + Space + Escape held together exits kanata, and it
  *"works on the key input **before** any remappings done by kanata"* (config.adoc, "Forcefully exit
  kanata"). Note the limit: this rescues *misconfiguration* (stuck layers/odd states), **not a hang**
  — a hung process cannot process the chord either.
- **SIGTSTP → exit, not stop**: kanata's signal thread logs *"got SIGTSTP, exiting instead of
  pausing so keyboards don't hang"* (`src/oskbd/linux.rs`, `handle_signals`) — a suspended grabber
  is a dead keyboard.
- **Signal cleanup thread**: SIGINT/SIGTERM → drop cleanup resources, then emulate the default
  handler (exit → fds close → kernel self-heal).

For kbmodel the hang envelope should be: (a) emergency passthrough chord reserved and checked on raw
input before any remap logic; (b) a heartbeat **watchdog thread** — if the event loop stops ticking,
the watchdog force-exits the process (fd close = kernel-guaranteed ungrab + device destroy; §3.1);
(c) documented out-of-band escape (SSH in and `pkill`, or a second non-grabbed input device) since
VT/SysRq are blocked while grabbed; (d) keep the remap path allocation-free/lock-free enough that
hangs are unlikely in the first place.

### 3.3 Restore-on-exit design (normal path, panic, signals)

- **Normal exit**: `restore()` → flush all currently-pressed keys before teardown, so no modifier is
  left logically down on the disappearing virtual device: keyd sends a release for every held keycode
  (`clear_vkbd` in `src/daemon.c`, run from `atexit(cleanup)`; `device_ungrab` likewise), kanata
  waits for all physical keys to be released via `EVIOCGKEY` (`wait_for_all_keys_unpressed`,
  `src/oskbd/linux.rs`). Then ungrab each physical device and drop the `VirtualDevice` fd.
- **Panic**: Rust's default unwinding terminates the process → fds close → §3.1 self-heal applies.
  A `panic::set_hook` is worth installing for *logging only*. The danger patterns to forbid in
  review: `catch_unwind`-and-continue while holding the grab, and any path that leaks the fds.
- **Signals**: `signal_hook` thread for SIGINT/SIGTERM (orderly `restore()` + exit) and SIGTSTP
  (exit, never stop — kanata's rule). SIGSTOP cannot be handled; document it as an escape-hatch
  caveat (a `kill -STOP`'d kbmodel = dead keyboard until killed).
- **apply() failure mid-way**: roll back completely (ungrab what was grabbed, drop the device) so a
  failed apply never leaves a half-remapped system; return `RemapError` with the folded-in reason
  (the trait's contract: "the backend folds its own errors — device open, ioctl, permissions — into
  a message").
- **Device removal / hotplug**: a grabbed keyboard that is unplugged yields `ENODEV` on read (kanata
  handles exactly this in its event loop, `src/oskbd/linux.rs`); the backend should re-scan and
  re-grab on reconnect (kanata has a `device_scanner` module for this) rather than dying or grabbing
  nothing.

### 3.4 The GUI app's own input (→ ticket #10, flagged not decided)

While the remap is active, the compositor sees **only the virtual device** (the physical one is
grabbed). The kbmodel GUI is a Wayland client, so:

- **The typing test receives remapped events** — it will see the characters the *active kbmodel
  layout* produces, not the physical keycodes the user presses. Whether that is the feature
  ("test-drive the new layout as the system sees it") or a bug ("the analyser must measure physical
  strikes") is a product decision.
- **The app's own shortcuts** (quit, pause, layout-switch hotkeys) are subject to the remap and may
  silently stop working — the emergency chord design (§3.2) must include app-control keys, checked
  pre-remap.
- **Possible mitigations** (for #10 to weigh, not decided here): the backend can expose the **raw
  physical stream** to the app — the grabbing process may read its own device (§1.2 corollary), so
  the typing test could consume physical keycodes from a channel while the system sees remapped
  output; or the typing test could run in "remap space" by design; or certain physical keys could be
  passed through unremapped for app control. Each has product consequences.

### 3.5 Stuck-modifier and teardown edges

Flush held keys before teardown (§3.3) and note that compositor-side per-device state is dropped
when the virtual device disappears — kanata/keyd flush anyway because the *physical* device's state
and the user's muscle memory matter more than kernel bookkeeping. kanata's grab dance
(`grab → ungrab → grab`, with the comment *"magically fixes an issue with a Lenovo Yoga"*,
`src/oskbd/linux.rs`) is a reminder that real-world input stacks have quirks; expect similar and
keep the event loop defensive (`ENODEV`-tolerant, resync-on-error).

## 4. Permissions and deployment

### 4.1 What access is needed

- **evdev read + grab**: access to `/dev/input/event*` — group `input` (or root).
- **uinput**: `/dev/uinput` — not group-owned by default; standard fix is a udev rule
  `KERNEL=="uinput", MODE="0660", GROUP="uinput"` (+ `modprobe uinput`, user in `uinput` group).
  This is exactly kanata's documented setup (docs/setup-linux.md, steps 1-4).

**The owner's target machine already satisfies this**: in `input` + `uinput` groups, `/dev/uinput`
present (per the map ticket). So an in-process backend runs as an ordinary user — no root, no
setuid helper, no daemon.

### 4.2 What a packaged app must ask for

Ship the udev rule (or document the two-group setup verbatim from kanata's page) and fail loudly at
startup with a copy-pasteable fix when `/dev/uinput` or the event devices are not accessible —
kanata's macOS path is the model for this ("exits early with a message pointing you to the right
setting"). Alternative privilege models, both heavier and unnecessary here: keyd-style root daemon,
ydotool-style "usually requires root" daemon. A systemd *user* service (kanata's optional step 6a,
with `Restart=on-failure`) only makes sense if kbmodel ever wants remap-without-app — it doesn't
(trait semantics: "while the app is open").

### 4.3 In-process vs child daemon

**In-process (recommended):**

- Remap lifetime == app lifetime, exactly the trait's contract; no IPC protocol, no second binary,
  no packaging split.
- Crash safety is kernel-guaranteed (§3.1) — the strongest argument: there is no orphan-daemon
  state to clean up, ever.
- The GUI can hand the typing test the raw physical stream directly (§3.4) with no IPC.
- Costs: a remap-thread panic/hang takes the GUI with it (mitigated: panic → self-heal §3.1;
  hang → watchdog §3.2; the GUI dying is *also* safe by §3.1).

**Child daemon (InputPlumber/ydotool style) — the alternatives' case:**

- Crash isolation: a remap bug kills the daemon, not the app; the daemon can be restarted.
- Graceful GUI-hang behaviour: if the *GUI* hangs but the daemon lives, the keyboard keeps working
  (remapped) instead of going dead — arguably kinder than in-process hang = dead keyboard.
- Persistent virtual device across app restarts (avoids the udev-recognition race per launch —
  ydotool's whole reason to exist).
- Costs: IPC + lifecycle protocol, parent-death monitoring (pidfd/poll) to restore when the GUI
  dies, double the processes to debug, and the daemon itself can hang (same watchdog problem,
  relocated). **Revisit only if #10's grilling demands hang-isolation or device persistence.**

## 5. Recommendation and `RemapBackend` sketch

**Architecture: in-process evdev-grab + uinput virtual keyboard on the `evdev` crate** (cmr/evdev
0.13.x — same stack kanata ships), `signal_hook` for signals, `nix`/`ioctl` only if a raw ioctl is
ever needed. New workspace crate (e.g. `kbmodel-remap-linux`), Linux-gated, implementing
`RemapBackend`.

Key design decisions carried from the research:

1. **Create the virtual device once** (first `apply()`, keep it for the app's lifetime or until
   `restore()` drops it) and wait for its devnode (`enumerate_dev_nodes_blocking`) — never race
   udev recognition per apply (§1.4). Set the bus type configurable, default I8042 (kanata's
   lesson, §1.4).
2. **Grab all keyboards** by default (capability-filtered enumeration), with a config exclude list
   (kanata auto-detects; keyd uses explicit `[ids]`) — and tolerate `ENODEV`/hotplug (§3.3).
3. **Passthrough everything except the 30 remapped positions**, including a reserved emergency
   chord checked *before* remap logic (kanata's Ctrl+Space+Esc pattern, §3.2).
4. **Character emission** per §2.3: keycode-space mapping against a pinned/reference system layout
   as the primary path; the fallback for unproducible characters (unicode input vs clipboard vs
   hard error) is **#10's decision** — the sketch below leaves it a policy hook.
5. **Teardown order**: flush held keys → stop loop → ungrab → drop uinput fd (§3.3).

```rust
// Sketch — names indicative, not final API.
use evdev::{Device, EventType, InputEvent, KeyCode, uinput::VirtualDevice};
use signal_hook::{consts::{SIGINT, SIGTERM, SIGTSTP}, iterator::Signals};
use kbmodel_core::layout::layout::Layout;
use kbmodel_core::remap::{RemapBackend, RemapError};

/// Reference physical map: grid position (row-major, 3×10) → evdev keycode,
/// QWERTY-anchored. Keycodes are layout-independent, so this is stable.
const PHYSICAL_KEYCODES: [KeyCode; 30] = [/* KEY_Q..KEY_P, KEY_A..KEY_SEMICOLON, KEY_Z..KEY_SLASH */];

/// #10's policy hook: how to emit a character the reference layout cannot.
enum UnproduciblePolicy { Error, UnicodeInput, Clipboard }

pub struct UinputBackend {
    grabbed: Vec<Device>,            // physical keyboards, EVIOCGRAB'd
    out: Option<VirtualDevice>,      // created once; None when restored
    emitted: Option<[KeyCode; 30]>,  // per-position emission plan derived from Layout
    heartbeat: Option<std::sync::Arc<std::sync::atomic::AtomicU64>>, // watchdog tick
}

impl RemapBackend for UinputBackend {
    fn apply(&mut self, layout: &Layout) -> Result<(), RemapError> {
        // 1. Lazily build the virtual device ONCE (kanata pattern):
        //    VirtualDevice::builder().name("kbmodel output")
        //        .input_id(InputId::new(BusType::I8042, 1, 1, 1))
        //        .with_keys(&all_keycodes)?.build(),
        //    then enumerate_dev_nodes_blocking() to survive udev lag.
        // 2. Derive the emission plan: for each position p, char_at(p) →
        //    (keycode, modifiers) under the reference layout; unproducible
        //    chars → UnproduciblePolicy (#10) or RemapError.
        // 3. Open + grab each physical keyboard (EVIOCGRAB; -EBUSY → RemapError).
        // 4. Spawn the event loop thread:
        //    - keycode ∈ PHYSICAL_KEYCODES → emit planned press/release
        //      (with shift etc. as the plan requires);
        //    - emergency chord (Ctrl+Space+Esc) → restore() + exit, checked
        //      BEFORE any remap logic (kanata pattern);
        //    - everything else → pass through untouched;
        //    - ENODEV → rescan/re-grab (hotplug tolerance).
        // 5. Spawn the signal thread (signal_hook): SIGINT/SIGTERM → restore +
        //    exit; SIGTSTP → exit, never stop ("so keyboards don't hang").
        // 6. Spawn the watchdog thread: if the loop's heartbeat goes stale,
        //    process::exit — fd close is the kernel-guaranteed restore (§3.1).
        // On ANY error: roll back (ungrab, drop device) — never half-applied.
        Ok(())
    }

    fn restore(&mut self) -> Result<(), RemapError> {
        // 1. Flush: release every currently-held key on the virtual device
        //    (keyd's clear_vkbd pattern) — no stuck modifiers.
        // 2. Stop the event loop; ungrab each grabbed device.
        // 3. Drop the VirtualDevice fd (uinput_release destroys the device).
        // Idempotent: restore() on an already-restored backend is a no-op.
        Ok(())
    }
}
// Panic path needs no code: unwind → process exit → fds close → kernel ungrabs
// and destroys the device (§3.1). Install a logging-only panic hook; never
// catch_unwind-and-continue while holding the grab.
```

### What would overturn this recommendation

- **#10 decides the typing test must run on physical keycodes while the system is remapped**, and
  in-process raw-stream plumbing proves awkward → a child daemon with a bidirectional channel
  becomes attractive (§4.3).
- **KWin (or a successor compositor) implements `zwp_virtual_keyboard_v1`** for trusted clients →
  the protocol path would give true layout-independent characters (client-supplied keymap) and
  should be revisited; today KWin does not (§1.4).
- **"Any character under any layout" becomes a hard product requirement** → no kernel-level backend
  can deliver it on KWin Wayland (§2); the product would have to pin the system layout (keyd's
  approach) or live with clipboard/IME fallbacks — an escalation to the owner, not a backend change.
- **The `evdev` crate stalls or breaks** → fall back to `evdev-rs` (libevdev FFI) or raw `nix`
  ioctls; kanata itself carries both escape hatches.
- **kbmodel grows a headless/service mode** (remap without the app) → systemd user service +
  optional daemon split (§4.2/§4.3).

## Sources

Kernel (torvalds/linux @ master, fetched 2026-12-23):
`Documentation/input/uinput.rst`; `include/uapi/linux/input.h` (EVIOCGRAB/EVIOCGKEY);
`drivers/input/evdev.c` (evdev_events, evdev_grab, evdev_release);
`drivers/input/misc/uinput.c` (uinput_release → uinput_destroy_device);
`drivers/input/input.c` (input_pass_values, input_grab_device);
`drivers/tty/vt/keyboard.c` (kbd_handler); `drivers/tty/sysrq.c` (sysrq_handler).

kanata (jtroo/kanata @ main): `docs/setup-linux.md` (permissions, udev rule, systemd user service);
`docs/config.adoc` (unicode action + linux-unicode-u-code/-termination, clipboard actions,
force-exit chord, linux-output-bus-type, process-unmapped-keys);
`docs/platform-known-issues.adoc` (ibus unicode "varying success", key-repeat issues);
`docs/design.md`; `src/oskbd/linux.rs` (grab sequence, handle_signals, wait_for_all_keys_unpressed,
VirtualDevice builder, ENODEV handling); `Cargo.toml` (evdev 0.13, nix/ioctl).

keyd (rvaiya/keyd @ master): `README.md` (impetus, libinput disable-while-typing quirk);
`docs/keyd.scdoc` (layouts, Unicode Support/XCompose requirements, setxkbmap interaction #183);
`src/keyd.c` (signal(SIGTERM/SIGINT, exit)); `src/daemon.c` (atexit(cleanup), clear_vkbd,
device_ungrab).

Wayland/portal/KWin: wayland.app/protocols/virtual-keyboard-unstable-v1 (keymap/key/modifiers,
unauthorized gating); pgaskin/wl-uinput-proxy README (keycode↔keysym translation, limitations);
flatpak/xdg-desktop-portal `data/org.freedesktop.portal.InputCapture.xml`,
`data/org.freedesktop.portal.RemoteDesktop.xml` (NotifyKeyboardKeycode/Keysym);
KDE/kwin mirror (no zwp_virtual_keyboard refs; `doc/kwinvirtualkeyboard/index.docbook` =
on-screen-keyboard selector; `src/inputmethod.cpp` = IME server side).

Crates (crates.io API, 2026-12-23): evdev 0.13.2 (cmr/evdev), evdev-rs 0.6.3 (ndesh26/evdev-rs),
nix 0.32.0, signal-hook 0.4.6, uinput 0.1.3 (2018), uinput-sys 0.1.7 (2018); input-linux-kit
not found. Prior art: wez/evremap (stale 2024-08), ShadowBlip/InputPlumber, sezanzeb/input-remapper,
ReimuNotMoe/ydotool.
