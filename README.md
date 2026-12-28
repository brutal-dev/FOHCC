<p align="center">
  <img src="assets/logo.png" width="96" alt="FOHCC — Fantech Octane HG23 Control Center">
</p>

<h1 align="center">FOHCC — Fantech Octane HG23 Control Center</h1>

<p align="center">
  <strong>Unofficial</strong> audio control (independent rebuild) for the
  <strong>Fantech HG23 Octane</strong> headset — USB, virtual 7.1 surround,
  Windows 10/11.
</p>

<p align="center">
  <strong>Red/black</strong> interface (brand red <code>#E03B3B</code> + warm
  white on a near-black base, modernizing the original CAPTAIN Audio 7.1
  look, with an own mark — red disc + wave — in the app icon and tray),
  written in <strong>Rust</strong>, without modifying the device firmware.
</p>

<p align="center">
  <a href="https://github.com/brutal-dev/FOHCC/releases/latest">Download</a> ·
  <a href="#-features-v122">Features</a> ·
  <a href="#-screenshots">Screenshots</a> ·
  <a href="#-installation-and-build">Installation</a> ·
  <a href="https://github.com/brutal-dev/FOHCC/tree/main/docs">Docs</a>
</p>

<p align="center">
  <a href="https://www.rust-lang.org"><img src="https://img.shields.io/badge/Built%20with-Rust-000000?logo=rust&logoColor=white" alt="Built with Rust"></a>
  <a href="#-requirements"><img src="https://img.shields.io/badge/Windows-10%20%C2%B7%2011-0078D4?logo=windows&logoColor=white" alt="Windows 10 · 11"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-green" alt="License: MIT"></a>
</p>

> **About RGB:** the LEDs of this headset **cannot be controlled by software**.
> Empirical verification (2026-12-10) showed the MCU register space is empty —
> including for the official DLL — and the `PWM_SetRGB_*` command family is
> inactive. There is therefore **no lighting page** in this app. LED on/off
> (and mode) is controlled by a **physical button** on the headset itself
> (confirmed by the user, 2026-12-11). Details in [`docs/`](#-technical-notes)
> and in the empirical verification log.

## Comparison with the previous software (CAPTAIN Audio 7.1)

The official software already covered the core of the domain — 5-band EQ, 3D,
Virtual 7.1, ambient effects and mic control — and FOHCC does **not** invent
them: it inherits that domain. The table separates what is inherited from
what FOHCC adds or improves. Comparison based on observing the installed
version (2026-12) and on decoding the protocol for interoperability.

| Feature | CAPTAIN Audio 7.1 (official) | FOHCC | What changes |
| --- | --- | --- | --- |
| 5-band EQ (60 Hz–12 kHz) | yes | yes | live preview curve, readable dB gains, **read from device** and undo |
| 3D ("3D on") | yes | yes | persists per profile; A/B write verified with readback |
| Virtual 7.1 + ambient effects | yes | yes | persist per profile; reported on apply |
| Mic (volume/mute) | yes — USB mixer (Gain/Mute/Boost) | yes — MMDevice endpoint + winmm as a complement | headset mic detected by VID/PID; winmm path probed and documented |
| Named profiles / presets | yes (internal INI) | yes | JSON import/export; presets verified against online consensus |
| Undo (hardware revert) | not observed | yes | reads the previous EQ from the device and reverts; re-applies the previous profile |
| Profile ↔ program association | no | yes | selects the profile by foreground process (browse the `.exe`) |
| Shortcuts (in-app + global) | not observed | yes | `Ctrl+1..5` and `Ctrl+Alt+1..5` with the app in the background |
| Languages (10) | yes (Language.ini) | yes | in-app selector with native names, persisted in config |
| Reconnect / re-apply | not observed | yes | connection backoff + re-apply dialog (EQ is volatile) |
| Official-software conflict warning | no | yes | detects "CAPTAIN Audio 7.1.exe" (Toolhelp32) |
| Empirical protocol verification | — (closed binary) | yes | `docs/EMPIRICAL_VERIFICATION.md` (§1–§12) + A/B write tests |
| Open / auditable code | no | yes (MIT, Rust/egui) | HID transport faithful to the official SDK; no firmware modified |

> "Not observed" = absent from the installed version / from the decoding done
> for interoperability; not a guarantee of absence in other versions.

## ✨ Features (v1.2.2)

Items inherited from the product domain (EQ, 7.1, 3D, mic) are listed here by
what FOHCC delivers; the delta versus the official software is in the table
above.

- **Pre-configured, customizable audio profiles**:
  - **FPS Competitivo**, **Cinema**, **Música**, **Voz / Chamadas**, **Streaming**
    (built-in presets, editable).
- **5-band equalizer** (60 Hz · 300 Hz · 1.2 kHz · 3.6 kHz · 12 kHz),
  gains in **dB** (±12 range), with a **live preview curve**.
- **Virtual 7.1** (on/off) and **ambient effect** (None · Theater ·
  Bathroom · Living Room · Stone Gallery).
- **3D** — "3D on" toggle like the original program (bit 4 of `0x129` + bit 7
  of `0x18a` in firmware; parameters at `0x18b`/`0x18c`), decoded from the
  official DLL.
- **Microphone**: capture device selection, volume (0–100%) and mute —
  via the Windows MMDevice endpoint (same COM path as the official software;
  100% reversible, no registers in the headset).
- **Minimal topbar** (user request, 2026-12-13): product name on the left
  and the theme toggle (monoline-icon pill) anchored top-right; the old
  Save / Load / About buttons are gone — saving lives in the tray menu,
  `Ctrl+S` and the Profiles page, JSON import/export in the Profiles page
  and the about content in Settings.
- **10 languages** — the same set as the original program (Português, English,
  Deutsch, Español, Français, Italiano, 日本語, 한국어, 简体中文, 繁體中文) —
  with a selector in Settings (the choice persists in `config.json`); the app
  reopens on the last page used.
- **EQ shape presets** — Flat · V-Shape · Vocal · Bass boost on the Equalizer
  page (values within the ±12 dB range; writing to firmware still requires
  confirmation); while a preset is active a one-line description of what the
  curve does appears under the sliders (translated across the 10 languages).
- **Dark / light theme** — the "Redesign v1" design tokens (Figma handoff:
  surfaces, 4/8pt spacing, 6/8/12/pill radii, WCAG AA contrast) with a toggle
  in Settings; the choice persists in `config.json`.
- **Design tokens & color semantics** — [`docs/DESIGN_TOKENS.md`](docs/DESIGN_TOKENS.md):
  every color maps to a functional role (`surface`, `text`, `border`, `accent`,
  `status_*`), never to a hue name; two "active" languages are fixed and
  documented (success green = functional ON state; accent red = selection /
  primary action), plus the spacing/proximity and horizontal-axis decisions
  (chip gaps 4/12, function clusters 24, content rails, floating scrollbar).
- **Classic on/off toggles** (track + knob) with a function icon left of the
  label: EQ, 3D, Virtual 7.1 and mic mute.
- **Presets verified online** (`docs/PRESET_VERIFICATION.md`): EQ curves and
  7.1/3D/effect choices aligned with published consensus (stereo for
  competitive play; a single spatialization per use), within the headset specs
  (5 bands ±12 dB, 50 mm drivers, 20 Hz–20 kHz).
- **Global hotkeys** `Ctrl+Alt+1..5`: switch pages even with the app in the
  background (message-only thread + `RegisterHotKey`/`WM_HOTKEY`).
- **Automatic profile ↔ program association**: each profile can name a target
  process (exe); when it enters the foreground the app selects the profile
  (applying to the device still requires confirmation).
- **Robust operation**: reconnection with backoff and re-apply of the active
  profile on reconnect (EQ is volatile on power-cycle).
- **UAExt filter diagnostics**: the status banner and the apply warning state
  exactly which case you're in (package not installed / installed but stopped
  / running but not attached) and what to do about it.
- **CAPTAIN detection**: the app warns when the official software is running
  (it can re-apply its own saved profile over FOHCC's writes). Verified
  2026-12-13: device writes only take effect while CAPTAIN runs — the
  dependency section explains.
- **System tray icon**: menu with Open / Save profile / Exit — rebuilt in the
  current UI language on every click; double-click restores the window. Raw
  Win32 (`Shell_NotifyIconW` + message-only thread).
- **Behavior switches** (Settings): minimize to tray on close — a Win32
  `WM_CLOSE` subclass hook hides the window instead of exiting, and tray
  "Open" restores it — and start with system (HKCU `Run` key). Both persist
  in `config.json`.
- **Import/Export profiles as JSON** (single profile or batch).
- **Apply with confirmation** + **Undo** (reverts the EQ on hardware and
  re-applies the previous profile). The Equalizer page scopes the apply to
  the profile's **EQ + 3D** only (7.1/effect/mic untouched) with a
  page-aware dialog.
- **Restore defaults** (factory presets).
- **In-app shortcuts**: `Ctrl+1..5` (pages), `Ctrl+S` (save),
  `Ctrl+Enter` (apply), `Ctrl+Z` (undo).
- **Device on/off indicator only in the footer** (green connected / red
  disconnected circle + translated label, vertically centered in the bar);
  the topbar carries the product name and the theme toggle only.
- **Practical-use description per profile**: the Profiles page explains what
  the selected profile is for under the selector; created/imported profiles
  are described as "custom profile" (name-matched presets across 10 languages).

## 📸 Screenshots

Side-navigation order (full app tour):

1. **Profiles** — selection/editing, target process, apply/undo

   ![Profiles](docs/screenshots/01_perfis.png)

2. **Equalizer** — EQ/3D toggles, 5 bands, preview curve

   ![Equalizer](docs/screenshots/02_eq.png)

3. **Spatial** — Virtual 7.1 and ambient effect

   ![Spatial](docs/screenshots/03_espacial.png)

4. **Microphone** — capture device, volume/mute, system readback

   ![Microphone](docs/screenshots/04_mic.png)

5. **Settings** — device, behavior, language, about

   ![Settings](docs/screenshots/05_config.png)

In English (language selector):

![Settings (EN)](docs/screenshots/config_en.png)

## 🚫 Out of scope (by decision/verification)

- **RGB / lighting** — impossible by software on this firmware (see above).
- **Mic boost** — verified unavailable on this unit (§11 of the empirical
  verification): the official `Set/GetMicBoost` never reaches a working
  control here (the mixer exposes no vendor IDs); no placebo UI.
- **Sidetone** — not exposed by the hardware.
- **Firmware / EEPROM / I2C writing** — never touched (safety).

---

## 💻 Requirements

- **Windows 10 or 11** (x64).
- **Rust** (edition 2024) — [rustup](https://rustup.rs). Minimum toolchain:
  current stable (the workspace uses `resolver = "3"` / edition 2024).
- The **HG23 Octane headset** connected via USB (to apply/read on the device).
  - The app **opens without the headset** (shows "not found" status); reconnect
    and use **Settings → Reconnect**.
- The **UAExt audio filter** (`UAExt.sys`) for Virtual 7.1/effects — see
  [the dependency section](#-virtual-71--effects-the-uaext-filter-dependency).
  Everything else works without it.
- The official **CAPTAIN Audio 7.1 app** running (in the background) for
  device writes to take effect — the headset discards HID writes while it is
  closed (verified 2026-12-13; same dependency section).

## 🔌 Virtual 7.1 & effects: the UAExt filter dependency

Virtual 7.1 and the ambient effects ride the headset's **official driver
stack**: a third-party class-extension filter driver (SSS Audio Extension
Filter, shipped inside the official Fantech/CAPTAIN driver package) exposes
the control channel the device firmware expects. FOHCC uses the same
channel — it does **not** ship, replace or redistribute that driver
(third-party license + kernel-signing chain; a re-packed kernel driver would
be rejected by Secure Boot/SmartScreen and is not the vendor's code to give).

- **Recommended setup**: keep the official driver package **installed** so
  the filter is present. No desktop shortcut needed.
- **The official CAPTAIN app must be running for writes to land** (verified
  2026-12-13): with CAPTAIN closed, the headset silently discards every HID
  write — reads still work; with the app open (idle is enough), writes
  persist. The mechanism is still under investigation. Keep CAPTAIN running
  in the background while using FOHCC.
- **State contention**: while running, CAPTAIN may re-apply its own saved
  profile spontaneously and overwrite FOHCC writes — this app warns when it
  detects CAPTAIN running.
- **Without the filter**: EQ, 3D, mic, profiles, hotkeys, import/export and
  the tray all work; 7.1/effects are skipped with a warning and the profile
  still becomes active. The banner and the apply warning state exactly which
  case you're in and what to do: package not installed (install it),
  installed but stopped (restart the PC / reinstall the package), or
  installed and running but not attached (reconnect the headset).
- **Surround without the filter**: Windows Sonic for Headphones (built into
  Windows 10/11, system-wide) or the game's own HRTF — FOHCC's 7.1 remains a
  vendor-stack feature.
- **Uninstalling the official package can drop the filter binding** (this
  machine reproduced it): 7.1/effects degrade with the warning above until
  the package is reinstalled or the PC restarts.
- Driver updates through the official package benefit FOHCC automatically —
  it consumes whatever filter the package installs.

## 🔨 Installation and build

```powershell
# clone/enter the project folder
cd hg23-control

# release build (binary at target\release\FOHCC.exe)
cargo build --release

# run
.\target\release\FOHCC.exe
```

During development, the HID protocol verification harness (raw read/write with
`--confirm`) is also useful:

```powershell
cargo run -p hg23-hid --release --bin hg23-test -- list      # HID interfaces
cargo run -p hg23-hid --release --bin hg23-test -- chipid    # chip oracle (read-only)
cargo run -p hg23-hid --release --bin hg23-test -- eqread    # EQ state (read-only)
```

> **Project rule:** every write to the device requires `--confirm` (harness)
> or goes through a confirmation dialog (app). Reads are always safe.

## 📦 Portable package

Prebuilt portable zips are published in **GitHub Releases** (tag `v1.1.5`):
`FOHCC-1.1.5-windows-x64.zip` contains the release executable, the LICENSE and
this README — no installer needed, just unzip and run.

A per-user Windows Installer package (`.msi`, WiX, wizard UI, no UAC) can also
be built from the repo with `packaging\build-msi.ps1`; publishing, rollback and
verification details live in `docs/08-deploy.md`.

## 🖱️ Usage

The window has a **side navigation** with 5 pages:

| Page | What it does |
|---|---|
| **Profiles** | Profile list; select, rename, create, duplicate, delete; **Apply to device**; import/export JSON; restore defaults; undo. |
| **Equalizer** | EQ on/off; 5 gain sliders (dB); preview curve; **Flat**; **Read from device** (brings the current hardware EQ into the profile). |
| **Spatial** | Virtual 7.1 (on/off) and ambient effect (dropdown). |
| **Microphone** | Capture device; volume and mute; **Read from system**; **Apply now to system**. |
| **Settings** | Device/filter status; **Reconnect**; about; shortcuts. |

### Apply and revert

1. Choose/edit a profile.
2. Click **Apply to device** → a **confirmation dialog** appears describing
   what will be written.
3. **Confirm** writes to the headset. The app stores the **previous EQ** (read
   from hardware) and the **previous active profile**.
4. **Undo** (`Ctrl+Z`) reverts the EQ on hardware and re-applies the previous
   profile when there is one.

> The **EQ** is truly reversible (state read from the device before writing).
> **7.1/effect** cannot be read back from the filter, so their "undo"
> re-applies the previous profile. The **mic** is purely software (Windows
> endpoint) and never writes to the headset.

### Profiles and JSON

- **Export JSON** writes all profiles in an envelope
  `{"hg23_profiles": 1, "profiles": [ ... ]}`.
- **Import JSON** accepts that envelope **or** a single profile.
- Profiles are saved automatically to
  `%APPDATA%\hg23-control\config.json` (together with the selection and mic).

---

## 🏗️ Architecture

Cargo workspace with 4 crates:

```
hg23-control/
├─ crates/
│  ├─ hg23-hid/       HID transport + EQ + UAExt filter    (low level)
│  ├─ hg23-profile/   JSON profile model + presets         (data)
│  ├─ hg23-audio/     Device session + mic + orchestration (logic)
│  └─ hg23-app/       egui/eframe UI (red/black theme) + binary
└─ docs/runtime/      Verification scripts (PowerShell; logs not versioned)
```

- **`hg23-hid`** — transport faithful to the official SDK: `HidD_SetOutputReport` /
  `HidD_GetInputReport` via `CreateFileW`; **D5** dialect (5-byte reports).
  `eq` module (bands at `0x120–0x129`, enable at bit 7 of `0x129`, geometric
  scale `1024·10^(dB/20)`). `filter` module (`DeviceIoControl` on the `UAExt`
  filter, 286-byte blocks). Includes the `hg23-test` CLI harness.
- **`hg23-profile`** — `AudioProfile` (name, EQ in dB, Virtual 7.1, effect,
  mic), `presets()`, `factory_default()`, JSON serialization/deserialization.
- **`hg23-audio`** — `DeviceSession` (opens HID + filter, `apply`, `revert_eq`)
  and `MicController` (capture endpoints via MMDevice/`IAudioEndpointVolume`).
- **`hg23-app`** — `theme.rs` (red/black tokens), `icons.rs` (vector nav
  icons), `widgets.rs` (cards, buttons, sliders, form fields), `pages.rs`
  (5 pages), `app.rs` (state + logic + persistence), `lib.rs` (chrome,
  dispatch, dialogs, shortcuts), `hotkeys.rs` (global hotkeys), `tray.rs`
  (system tray), `win_close.rs` (minimize-on-close `WM_CLOSE` hook) and
   `autorun.rs` (start-with-system `Run` key). Assets in `assets/` (own mark
   in `.rgba`/`.png` + `.ico`).

## 🔬 Technical notes

- **D5 protocol:** write offset `O=V`: TX `00 60 O_lo O_hi 10` +
  `00 60 V 01 20`; read: `00 60 O_lo O_hi 10`, response in `input[2]`;
  `read_len=5`. Idle poll: read `0x0B` until `< 0x80`.
- **Write gate (2026-12-13):** the headset discards HID write reports unless
  the official CAPTAIN app is running (status register `0x08`: `0x47` open vs
  `0x40` closed); reads are unaffected — §12 of the verification log.
- **EQ:** bands 1–5 at `0x120–0x129` (2 bytes LE). Center `0x400 = 0 dB`;
  range `0x100–0xFFF`. SDK max constant `12.039079 = 20·log10(4095/1024)`.
  Enable = bit 7 of `0x129` (inverted: `1 = off`). Band 5 does an RMW
  preserving bits 4–7 of `0x129`.
- **Virtual 7.1 / effects:** 286-byte block `{WORD cmd, DWORDs}` via
  `DeviceIoControl(\\.\Class#UsbAudioExtension&..., 0x8232800)`. Commands:
  `0x0002` = 7.1 on/off, `0x0208` = effect mode.
- **Mic:** `CLSID_MMDeviceEnumerator` + `IAudioEndpointVolume` on capture
  endpoints (same API family as the official SDK).
- Full empirical verification (reads/writes, chip ID oracle, RGB conclusion)
  logged in [`docs/EMPIRICAL_VERIFICATION.md`](docs/EMPIRICAL_VERIFICATION.md).

## 🗺️ Roadmap

Delivered:

- **v1.0** — system tray icon (raw Win32, `Shell_NotifyIconW` + message-only
  thread, `TrackPopupMenuEx` with `TPM_RETURNCMD`; Open / Save / Exit);
  mic via the device USB mixer empirically verified and implemented as a CLI
  complement (`hg23-cli micmix`); global hotkeys `Ctrl+Alt+1..5`; automatic
  profile ↔ program/game association (foreground process poll).
- **v1.1** — design update from the Figma handoff ("Redesign v1"): dark/light
  tokens, chrome (topbar / sidebar / status bar / sticky action bar),
  monoline state icons, contained-green switches, 5×2 language grid, theme
  pill in the topbar and the v1.0.0 logo restored; chrome lines audited by
  pixel scan against the design; inputs/selects share the button metric;
  action-bar padding per design.
- **v1.1.1** — behavior switches in Settings: minimize to tray on close
  (Win32 `WM_CLOSE` subclass hook; tray Open restores while hidden) and start
  with system (HKCU `Run` key), both persisted in `config.json` and
  translated across the 10 languages.
- **v1.1.2** — robustness and responsiveness: applying without the UAExt
  filter is a warning (profile stays active; EQ/mic still apply) instead of
  an error; the Settings language grid adapts to narrow windows instead of
  overflowing its card; EQ shape presets show a one-line description of the
  curve under the sliders.
- **v1.1.3** — diagnostics, fixes and the CAPTAIN write gate: actionable
  UAExt filter banner/warnings (package not installed / installed but
  stopped / running but not attached); profile/effect/device selects open on
  the current option (first item selectable); tray menu rebuilt in the
  current UI language on every click; Equalizer-page apply scoped to EQ + 3D
  with a page-aware dialog; CAPTAIN warning reframed — device writes only
  take effect while the official app runs (verified 2026-12-13).
- **v1.1.4** — UI/UX iteration on the user's own testing: multi-resolution
  executable icon (16–256 px, smooth at every size); topbar reduced to the
  product name + theme toggle anchored top-right (the app mark now lives only
  in the window/tray icon and the window title is "FOHCC"); topbar and status
  bar content vertically centered; select metric parity — 36 px trigger on
  the button rail and 39 px dropdown options (Figma spec); status summary
  chips share one pill radius with the active state in the green card
  pattern; the active-profile indicator is now a green status dot + label;
  Profiles-page save button translated (i18n parity fix).
- **v1.1.5** — UI/UX iteration from live user testing: status chips with
  stable widths (no reflow when toggling states) and a dedicated "Mic mudo"
  label; JSON utilities moved to the secondary button family sharing row
  extents; nav box aligned to the page-title line (top edge on the ascender
  top, calibrated margin-top); practical-use description under the selected
  profile (presets matched by name; created/imported profiles described as
  "custom profile"); action rows with equal-width, evenly distributed buttons
  in right-anchored clusters and a symmetric divider; content column with
  calibrated axis margins (floating scrollbar reserves no space); Gestalt
  pass: chip proximity (icon↔chip 4 / group↔group 12), EQ function clusters
  24, bipolar EQ slider fill from the track center (deviation from 0), status
  floats justified on the card content rails; `docs/DESIGN_TOKENS.md`
  documents color roles, the two fixed "active" languages (success green =
  functional ON state, accent red = selection / primary action) and the
  spacing/axis decisions.
- **v1.2** — installer and distribution: the MSI setup wizard now completes
  end-to-end — modeless progress dialog with a real progress bar (the
  previous custom UI deadlocked before `ExecuteAction`: a modal dialog
  scheduled with `Show` blocked the sequence waiting for a close path that
  did not exist) and exit dialogs scheduled via `OnExit` (success/cancel/
  error); desktop shortcut added alongside the Start Menu one (with
  uninstall cleanup); deploy guide refreshed (WiX 6.0.2 pin, UI pattern and
  hang root cause, per-build auto `ProductCode` note). App behavior
  unchanged from v1.1.5.
- **v1.2.1** — fix: "Start with system" never registered the Windows Run
  entry — the HKCU handle constant was off by one (`0x80000000` instead
  of `0x80000001`), so `RegOpenKeyExW` always failed and the registry
  write was silently dropped while the switch stayed on in the saved
  config; the `REG_SZ` value is now NUL-terminated (Explorer reads it
  correctly at logon) and the entry is re-applied on startup
  (self-heal for configs affected by the bug).
- **v1.2.2** — identity: the app now presents itself as **FOHCC** in
  Windows (Task Manager / file properties) — the binary was renamed from
  `hg23-app` to `FOHCC.exe` and the version info (FileDescription,
  ProductName, CompanyName, file/product version) is embedded via winres;
  "HG23 Control" is the official software's name (Fantech), while this
  improved version ships under its own name. Also: development credits
  in the About section ("Desenvolvido por @brutal-dev.", 9 languages).

Future (optional):

- CI on GitHub Actions (Windows build/test per push).

## 📝 Commit convention

Commits follow **Conventional Commits** (`feat:`, `fix:`, `docs:`, `chore:`,
…) with concise, imperative subjects — e.g. `feat: system tray icon with
open/save/exit menu`.

## 📄 License

MIT — independent rebuild, no affiliation with Fantech/Sharkoon. "HG23
Octane" and "CAPTAIN Audio" are trademarks of their respective owners; this
project does not use them commercially.