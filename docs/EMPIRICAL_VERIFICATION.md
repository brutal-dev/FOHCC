# Empirical Verification — HG23 Octane (Phase 1.5)

Date: 2026-12-10 · Device: VID_0C76&PID_1612 MI_03 · D5 dialect (len=5)

## 1. Validated protocol (RAW read + write)

- **RAW read works**: `TX 00 60 O_lo O_hi 10` → RX byte[2] = data.
  - Oracle: offsets 0x7FF2/0x7FF3 (chip ID) read `0x80 0x56` — exactly what
    the official DLL's support verification (`FUN_10005480` via
    `FUN_10015400`) expects (`0x80` at 0x7FF2). Read protocol 100% faithful.
- **RAW write works**: `TX1 00 60 O_lo O_hi 10` + `TX2 00 60 V 01 20`.
  - Decoded `FUN_10015110` from the DLL: byte-for-byte format identical to ours.
  - `DLL3S_GetReportType` = **0** → the DLL's table uses the D5 branch for this
    device (confirmed empirically and by the DLL itself).
- Writes persist in: **0x100** (start), **0x110** (zone), **0x120–0x129** (EQ).
- Writes do NOT persist (read-only / not implemented): **0x08, 0x09** (mailbox
  outside an armed transaction), **0x11C–0x11F**, **0x43A–0x44E** (LED PWM region).

## 2. EQ mapped and viable (PHASE 2 UNLOCKED)

- EQ base (decompilation of `FUN_10016f90`): offset = `0x11E + 2*band`, 2 bytes
  LE per band; band 5 does a read-modify-write via 0x129.
- **Bands 1–5 = 0x120–0x129: WRITE VERIFIED** (the 5 UI bands:
  60/300/1200/3600/12000 Hz). Band 0 (0x11E/0x11F) does not exist on this
  hardware (read-only, reads 0).
- **EQ enable = bit 7 of 0x129** (decompilation of `FUN_10016f20`):
  1 = off, 0 = on (read-modify-write). Current device state:
  0x129 = 0xE5 → bit7=1 → EQ off (matches EQEN=0 from LastProfile.ini).
- Current values read on the device: bands 1-5 = 0x0FED, 0x0FED, 0x0B46,
  0x07FB, 0x?5A6 (bytes 0x120-0x129) — preserved/restored byte by byte.
- Official INI: centers = 0x400; dB→index mapping via GetEQ_GainValueByDB
  (decode pending, non-blocking: we can work with the index directly).

## 3. RGB: empty MCU space — CONFIRMED AGAINST THE OFFICIAL DLL

- Register handshake (MCU 0x00–0xFF): our implementation was confronted with
  `FUN_10015ca0`/`FUN_10015e20`/`FUN_10015a60` — **byte-for-byte faithful**
  (incl. len=1/2, commit `reg|0xC0`, poll 0x0B).
- Still, ALL 256 MCU registers read 0x00 (zones 0,1,2,3,0xFF).
- **The official DLL reads 0 too**: `DLL3S_GetFirmwareVersion` (reg 0xE3 via
  official handshake, reportType from the table) → rc=0, ver=0x00. The MCU
  register space of this firmware is genuinely empty/not implemented.
- `PWM_SetRGB_*` family (alternative path, direct RAW writes):
  `DLL3S_PWM_SetRGB_Color_ById(led, R, G, B, sub)` → `FUN_10018f40` writes
  R/G/B at **0x43A + 3*(led-1)** (7 LEDs). Test: 0x43A does NOT persist
  writes; region reads 0. Also not implemented on this firmware.
- `SetRGB_Color(zone, mode, color, R, G, B, timeout_ms)` from the official
  DLL: mode1 color1 palette = regs 0x11/0x12/0x13 via handshake; all calls
  rc=0 (transport OK) — LED effect pending user observation.
- **FINAL conclusion (confirmed empirically, 2026-12-10)**: the user observed
  the full test (red→green→blue→white × zones 0 and 1 via the official DLL)
  and there was NO change in the LED. RGB is NOT software-controllable
  on this unit → **Phase 4 (RGB) OMITTED** per project rule.

## 4. Topology/transport

- Active interface: consumer control collection (the only one with a
  registered device interface): `\\?\HID#VID_0C76&PID_1612&MI_03#8&1498043&0&0000#{4d1e55b2-...}`.
  The official DLL (`FUN_10011440`) enumerates HID interfaces and opens the
  first one whose VID/PID match — the same interface we use.
- Read_len=5 correct for HidD_GetInputReport.
- DLL structure: device table stride 0x364 (base +8), VID/PID words at
  +0/+2, **report type at +0x13** (=0 for this device); init:
  `Search_Present_Device(buf[514])` → `SetActive_Device(0x0C76, 0x1612)`.
- Stdcall exports; feature wrappers open a handle per call (`FUN_10011440`)
  and pass the table's reportType.

## 5. Device state after tests

- EQ region 0x120–0x129: **restored byte by byte** (ED 0F ED 0F 46 0B FB 07
  A6 E5). 0x100=05, 0x111=40, 0x113-0x118 and 0x11A-0x11B intact.
- 0x110 (zone, scratch rewritten on every transaction) ended at 0x01 (last
  zone of the DLL tests); original was 0x7F. No functional effect (zone is
  always defined before each transaction); power-cycle restores defaults.
- No firmware/EEPROM/I2C byte was touched (out of scope).

## 6. Next steps

1. User confirmation on LED observation (RGB DLL test).
2. If RGB is infeasible (likely): start implementation in the order
   hg23-proto (validated transport) → hg23-audio (EQ/JSON profiles/Windows mic)
   → hg23-app (Material You egui UI). Phase 4 (RGB) omitted.
3. Pending decode (non-blocking): dB→EQ gain index mapping
   (GetEQ_GainValueByDB in the DLL) and band 5 vs 6 (INI has 6 values/profile).

## 7. Audio layer verified live (Phase 2 — 2026-12-10, night)

New CLI `hg23-cli` (crate `hg23-audio`, bin `src/bin/hg23_cli.rs`):
`miclist` / `micinfo` / `micset` / `session` / `apply`.

### 7.1 Mic (MMDevice) — VERIFIED
- Capture enumeration OK: endpoint [0] = HG23 mic (default, 1 channel,
  volume 94%, mute off — volume/mute read via IAudioEndpointVolume OK).
- **Audio endpoint property map (discovered empirically)**:
  - `{A45C254E-DF1C-4EFD-8020-67D146A850E0}, 2` (PKEY_AudioEndPoint_Interface /
    PKEY_Device_DeviceDescription) = friendly name ("Microphone") — same
    property-key family the official SDK uses.
  - `{B3F8FA53-0004-438E-9003-51A46E139BFC}, 2` = device interface path
    ("{1}.USB\VID_0C76&PID_1612&MI_00\...") — basis of the headset match
    (same idea as the DLL's `\\?\USB#VID_%04X&PID_%04X`). Implemented
    as `CaptureDevice::is_headset()` + `MicController::find_headset()`.
  - `PKEY_DeviceInterface_FriendlyName {026E516E-...}, 2` does NOT exist in the
    store of audio endpoints on this system (returns VT_EMPTY) — kept only
    as a fallback.
  - **Quirk**: the store returns REG_SZ strings as **VT_LPWSTR (31)**, not
    VT_BSTR (8) — `get_string_prop` handles both.
- Mic write (`micset`) NOT tested (user did not authorize in this session);
  the path is 100% Windows-side (reversible, no headset registers).

### 7.2 Session (HID + UAExt filter) — VERIFIED
- `session`: HID MI_03 opens, UAExt filter available
  (`\\.\Class#UsbAudioExtension&0C76&1612`), chip-id `80 56` OK,
  EQ read matches the section-2 record byte by byte.

### 7.3 A/B write test (apply) — APPROVED by the user
- `apply "FPS Competitivo"` (EQ on [-5,-2,+3,+6,+3] dB + Virtual 7.1
  on) vs flat reference (EQ off + 7.1 off): **user confirmed the difference
  was perceptible**. Apply report: eq_ok/v71_ok/fx_ok all OK.
- Final restoration verified: EQ off, bands flat, 7.1 off
  (band 1: 0x43D vs 0x440 original = 0.04 dB, inaudible — quantization of the
  dB→value scale).

### 7.4 Incidents / operational warnings
- **EQ state is volatile**: a headset power-cycle resets to defaults
  (flat, EQ off). Also, **CAPTAIN Audio 7.1.exe applies the saved profile on
  startup** — it was running in this session and overwrote state between
  operations (terminated with user authorization). Actions for the final
  app: (a) re-apply the active profile when the device appears;
  (b) detect/warn about the official app running (HID command conflict).
- Runtime logs of the verifications: generated on demand and kept local
  (outside version control).

## 8. 3D + mic path decoded from the official DLL (2026-12-10, night)

REA/Ghidra analysis of `DLL3S_UsbAudio16xx_x32.dll` (exports → thunk → core):

- **3D (EQ page, "3D on" in the original):**
  - `DLL3S_Set3D_OnOff` → `FUN_10016c50`: RMW of **bit 4 of `0x129`** and of
    **bit 7 of `0x18a`** (both 1 = ON; opposite conventions per offset).
  - `DLL3S_Is3D_Enable` → `FUN_10016bd0`: on = bit4(0x129) OR bit7(0x18a).
  - `DLL3S_Set3D`/`Get3D` → `FUN_10016d20`/`FUN_10016d90`: parameters =
    nibbles of `0x18b` (`a<<4|b&0xF`) and `0x18c` (`c<<4|d&0xF`).
  - Implemented in `hg23-hid::spatial3d`; live read: **3D off,
    params [10, 3, 10, 3]** (`hg23-cli 3d`). A/B write pending user
    authorization.
  - `AudioConfig.cfg`: `3DV7ch1MutuallyExclusive=0` (no 3D×7ch exclusivity).
- **Mic (original exposes Gain/Mute/Boost):** two paths in the SDK:
  - **A)** legacy Windows mixer (winmm: `mixerGetLineControlsW`/
    `mixerSetControlDetails`) over the USB capture device (match
    `\\?\USB#VID_%04X&PID_%04X`): cmd 0/1/3/5 = get/set volume (percent→
    0..0xFFFF), mute, boost; control IDs 0x50030001/0x20010002/
    0x70010001.
  - **B)** MMDevice/endpoint (COM) — the same path the rebuild uses
    (`hg23-audio::mic`), with volume on a 0..1 scale and `SetMute`.
  - Which path the official uses on this device depends on a context flag
    (`*in_ECX == 1` → A); pending empirical confirmation before implementing
    A in the rebuild (roadmap).
- **Physical button (2026-12-11)**: the user confirmed that LED on/off (and
  mode) is controlled by a **physical button** on the headset — consistent
  with the total absence of software LED registers on this unit.

## 9. 3D A/B write — VERIFIED (2026-12-10)

- `hg23-cli 3d on --confirm`: OK, readback **ON**; `hg23-cli 3d off --confirm`:
  OK, readback **off** (original state restored).
- Params `[10, 3, 10, 3]` unchanged in both states.
- Conclusion: 3D write via bit4(0x129) + bit7(0x18a) is consistent and
  reversible.

## 10. winmm/mixer path (official path A) — empirical probe (2026-12-10)

- `hg23-cli micmix` (READ-ONLY; winmm via the `Win32_Media_Audio` bindings of
  the `windows` crate — the bindings EXIST, the feature was missing):
  - 6 mixer devices; the HG23 appears twice: `[0] Headset Fantech
    Octane HG23 (US…)` (playback) and `[4] Microphone (USB PnP Audio Devic…)`
    (capture).
  - Each exposes ONLY standard controls: 0x3 mute (0..1) and 0x4 volume
    (0..65535); capture volume read = 58981 (= 90%).
  - The official vendor control IDs (0x50030001 / 0x20010002 /
    0x70010001) **do not exist** on this driver: the official path A, on this
    machine, corresponds to the standard controls (same family as the
    MMDevice endpoint).
  - A/B write on capture: set 52428 (readback OK) → restored 58981
    (readback OK).
- Conclusion: the mixer adds nothing beyond MMDevice on this unit
  (same controls; no vendor Gain/Boost). `hg23-audio::mixer` remains
  as a CLI complement (`micmix`); the endpoint stays the app's path.

## 11. MicBoost decoded + probed (2026-12-11) — NOT available on this unit

- Decode (REA/Ghidra, `DLL3S_UsbAudio16xx_x32.dll`): `DLL3S_SetMicBoost(v)` →
  `FUN_10007c20` → `FUN_10013860(vid,pid,v)`; `DLL3S_GetMicBoost(*out)` →
  `FUN_10007cd0` → `FUN_100138e0`. Both are **Windows-side only** — no D5
  register transaction to the chip (the earlier "chip hardware gain" note in
  `ANALYSIS_STEP1.md` was a datasheet inference, corrected here):
  - Path A (context flag == 1): winmm mixer command 5 (set) / 4 (get) with
    the vendor control-ID family `0x70010001` (same family as volume
    `0x50030001`/`0x20010002`).
  - Path B: MMDevice COM enumeration + interface call with the value.
- Probe (`docs/runtime/micboost_probe.ps1`, 32-bit PowerShell P/Invoke;
  `Search_Present_Device` + `SetActive_Device(0x0C76,0x1612)` first):
  - Read-only: `GetMicBoost rc=0 value=-1` (sentinel = no control).
  - A/B write: `SetMicBoost(5/10/15)` rc=0 but readback stays -1 (no control
    accepts the value).
- Consistent with §10: this driver's capture mixer exposes only mute (0x3) /
  volume (0x4); vendor IDs absent.
- **Conclusion**: mic boost is not available on this unit through any
  supported/official path. A 5/10/15% UI scale would be placebo → out of
  scope (README). Re-probe if a driver update ever exposes the control.

## 12. Write gate: the official CAPTAIN app must be running (2026-12-13)

After the official CAPTAIN Audio 7.1 package was reinstalled (the user
reinstalled the vendor installer to test profiles/effects with the codec
present), A/B EQ testing through FOHCC showed that **the headset discards
every HID write unless the official CAPTAIN app is running**:

- **CAPTAIN closed** — `hg23-test eqwrite` "succeeds" at the transport level
  (`HidD_SetOutputReport` returns OK) but the readback diverges from what was
  written: the device drops the data phase. Reproduced 3×, including with
  FOHCC fully closed and after a headset power-cycle (FOHCC ruled out as a
  contributor). Status fingerprint: register **0x08 reads 0x40**.
- **CAPTAIN open (idle)** — writes land and persist (readback matches).
  Fingerprint **0x08 = 0x47** — the same value as the 2026-12-10 session
  where writes worked (CAPTAIN was running then too — §7.3/§7.4).
- **Audibility confirmed by the user** (A/B with CAPTAIN open): EQ on with
  `[+12, +12, 0, 0, 0]` vs EQ off — the user heard the change. Full chain
  verified: write → registers → DSP → audio.
- **CAPTAIN can re-apply its saved profile spontaneously** (device state was
  observed reverting between operations) — while it runs, it can overwrite
  FOHCC writes at any time.

Consequences:

- FOHCC device writes require the official app running (idle is enough; it
  does not need the foreground); **reads always work** regardless.
- The in-app "CAPTAIN running" warning stays valid, but its meaning sharpens:
  the conflict is real (state overwrite), and running CAPTAIN is currently
  the price for writes to land at all.
- **Open question**: the exact mechanism (why the app gates the writes —
  firmware state, a bridge it keeps alive, a handshake?) and whether FOHCC
  can replicate it standalone. Controlled experiments pending.

Device state after the session: EQ **on**, bands `[+12, +12, 0, 0, 0]` (test
curve; restoring the baseline is pending the user's decision).