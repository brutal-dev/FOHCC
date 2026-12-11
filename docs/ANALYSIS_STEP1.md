# HG23 (CAPTAIN Audio 7.1) — Phase 1 technical notes
Date: 2026-12-10. Target: C:\Program Files (x86)\CAPTAIN Audio 7.1\

## Identity
- Software: "CAPTAIN Audio 7.1" — Publisher=FANTECH (AudioConfig.cfg), internal title "FANTECH 16xx Effect mode", strings "SSS 16xx Software".
- Chip: Solid State System (SSS/鑫創科技) SSS16xx series — USB audio controller for headsets
  (public datasheets: SSS1623/1629/1700 — "five-band hardware EQ", "3D EQ", GPIO/MCU bus via HID,
  external EEPROM for VID/PID/strings/default gains).
- Device on the USB bus: VID_0C76 & PID_1612 (REV_0100), composite:
  - MI_00 = USB Audio Class 1.0 (render + capture), generic Windows driver (usbaudio/wdma_usb).
  - MI_03 = HID, 2 collections: "USB Input Device" (vendor control) + "consumer control" (volume/mute keys).
  - Pattern the software uses: USB\VID_0C76&PID_16XX&REV_0100&MI_00  and  \\?\HID#VID_0C76&PID_16XX&MI_03
    (1612 matches 16XX). Registered groups at HKLM\SOFTWARE\Wow6432Node\SSS HID/USB DeviceId Group
    (encrypted values, CryptoAPI "Microsoft Enhanced Cryptographic Provider v1.0").
- Installed components:
  - CAPTAIN Audio 7.1.exe (Delphi/VCL, 32-bit, ~11 MB) — UI + logic.
  - DLL3S_UsbAudio16xx_x32.dll (SDK "DLL3S", ~280 exports, 321 KB) — device communication.
  - UAExt.sys — "SSS Audio Extension Filter Driver" v3.0.0.10 (2019), signed Solid State System Co., Ltd.
    UpperFilter on MI_00. Creates interface \Device\Class#UsbAudioExtension&VID&PID.
    Reads from HKLM\SOFTWARE\Wow6432Node\SSS 16xx Software: Virtual7ch1Enable/Scalar, EncEnable/Gain/Level/Scalar,
    Anc*, EffectMode, VoiceMagicEnable/Level, EchoEnable/Level — and applies them to the device (bridge, NOT a DSP).
  - CAPTAIN-Blue skin: defined pages = 0-MainForm, 1-EQ, 2-Effect, 3-Mic, 4-Virtual7ch1 (+About). NO LED assets.
  - Languages (EN/PT/...): tabs = EQ, Effect, Mic, Virtual 7.1. NO LED/lighting labels.

## HID transport (DLL decompilation — Ghidra/REA)
- API: HidD_SetOutputReport / HidD_GetInputReport (HID.DLL) on MI_03; SetupDi for enumeration.
- Fixed small reports: 4 or 5 bytes ("m_16xxReportType"/"m_16xxReportLength" per device in the DLL table).
- 5-byte dialect (also seen in an EXE debug string: "Raw Data = %.2X %.2X %.2X %.2X %.2X"):
  - Write offset O = V:  TX1: 00 60 O_lo O_hi 10   →   TX2: 00 60 V 01 20
  - Read offset O:        TX:  00 60 O_lo O_hi 10   →   RX: byte[2] = data
  - Busy poll: read offset 0x0B repeatedly until response >= 0 (max 10 tries/timeout).
- Register transaction (1 byte) — FUN_10015ca0 (write) / FUN_10015e20 (read):
  1. poll 0x0B until idle
  2. read 0x100 (status); write (status|1) to 0x100 (start)
  3. write device/zone selection to 0x110
  4. write (reg>>6 | 4) at offset 8   [high address bits]
  5. write data at offset 9
  6. write (reg | 0xC0) [write] or (& 0x3F | 0x80) [read] at offset 0x0B
  7. (read) poll 0x0B; read offset 9 → data
- DLL structure: table of up to 32 devices (stride 0x1b2) matching the active VID/PID (offsets 0x1ac/0x1ae);
  each record has the HID handle (offset 0x13 = report type), per-device mutex.
- Typical app init: DLL3S_Search_Present_Device(buf[514]) → DLL3S_SetActive_Device(vid, pid) → Set*/Get* calls.

## Register map (partial, via decompilation)
- AUDIO:
  - EQ: base 0x11E, 2 bytes per band, bands 0..5 (UI has 5: 60/300/1200/3600/12000 Hz);
    band 5 does read-modify-write via 0x129. 4 banks ("Profile 1-4"; INI keys EQFromEEPROM/EQEN → persists in chip EEPROM).
    GetEQ_DB/SetEQ_DB/GetEQ_GainValueByDB/GetEQ_GainValueByGainIndex → dB values mapped to gain index.
  - Firmware version: reg 0xE3 (GetFirmwareVersion reads 0xE3).
  - Virtual 7.1: SetVirtual7ch1 / _OnOff / _Parameters / _Scalar (parameters = speaker positions
    L/R/LS/LB/RS/RB/Sub/C — skin Virtual_*.bmp; UI: enable + CW/CCW + reset).
  - Effect mode (ambient reverb): SetEffect_Mode (None/Theater/Bathroom/Livingroom/StoneGallery).
  - 3D: Config3D/Set3D/Get3D/Reset3D (Alpha/Beta per channel L/R — skin 3D_*).
  - ENC (mic noise cancellation): SetEncOnOff/Level/Scalar/Parameters; registry EncEnable/EncScalar(default 10).
  - MagicSound (voice changer baby/boy/girl/monster): SetMagicSoundOnOff/Level (registry VoiceMagicEnable=0 default).
  - DRC, Echo, NoiseClean, SoundField, SwEQ: functions exist (some may be unused on this product).
  - MicBoost: chip hardware gain (+20 dB typical on SSS16xx) — **corrected**:
    `SetMicBoost` in this DLL is Windows-side (mixer/COM), not a chip register
    (see `EMPIRICAL_VERIFICATION.md` §11).
- WINDOWS (non-firmware):
  - Mic volume/gain (SetMicVolume → FUN_10013980): two paths —
    (a) flag==1: legacy mixer API (mixerGetLineControlsW/mixerSetControlDetails, controls 0x50030001/0x20010002/0x70010001);
    (b) otherwise: MMDevice API — CoCreateInstance(CLSID_MMDeviceEnumerator {BCDE0395-E52F-467C-8E3D-C4579291692E},
    IMMDeviceEnumerator {A95664D2-9614-4F35-A746-DE8DB6361E6D}), enumerates endpoints, matches with
    \\?\USB#VID_%04X&PID_%04X via property {A45C254E-DF1C-4EFD-8020-67D146A850E0}, and adjusts via vtable (likely
    IAudioEndpointVolume/IAudioMute on the capture endpoint). DirectSoundCaptureEnumerateW also used.
  - Mic mute (SetMicMute → FUN_10007ac0 → FUN_10013740(vid,pid,mute)): same Windows-side pattern.
- SIDETONE: SetListen2Device only sets/clears internal DLL flags+events (no device commands).
  AudioConfig.cfg has [Mic] Monitor=0. This product's UI does NOT expose monitor/sidetone.
- VOLUME: Set/GetSpeakerMasterVolume, ChannelVolume, Mute, SpeakerVolumeKey exist in the DLL;
  the UI has no volume page (physical buttons on the headset; consumer keys via HID).
- RAW (do not use — out of scope/safety): SetDataToMCU/GetDataFromMCU, Write/Read_Register,
  Write/Read_I2C, Write/Read_EEPROM, ReadEfuse, PWM_*, GPIO_*, UART_*, FanOrMotor.

## RGB (what was found)
- SDK exports: SetRGB_Mode, SetRGB_Color, SetRGB_SingleColor, SetRGB_Brightness, SetRGB_Step,
  StoreOrClearRGB_Color (+ getters, + _ById, + UsbHidSlave_*_Ex). The EXE imports all of them (LED code exists).
- EXE has: TLEDForm, TLEDColorForm, CLEDCommandThread, LEDEffectThread; profile INI keys:
  LEDON, LEDPageMode, LEDOff, LEDSingleColor, LEDEffectMode, LEDBreatheSpeed, LEDRainbowSpeed,
  LEDMultiBreatheSpeed, LED*Breathe/Rainbow/MultiBreatheSliderPos, LEDSingleColorRGB, LEDBreatheColorRGB,
  LEDColor1RGB..LEDColor7RGB, LEDFastRightSide. Referenced skin labels: ColorBreatheLabel,
  ColorRainbowLabel, ColorPulsatingLabel, ColorSelectLabel, ColorEffectLabel, ColorLEDOffLabel,
  ColorSingleLabel, ColorSlowLabel, ColorFastLabel, LabelPageLED.
- BUT: the installed SkinSetting.ini and Language.ini (all languages) have NO LED asset/label.
  → The LED page is NOT shown for this product. The official software gives the HG23 no RGB control.
- RGB register semantics (from the decompilation):
  - SetRGB_Brightness(zone 0..4, value, timeout): reg 0xF1+zone  → 5 brightness units.
  - SetRGB_Step(...): reg 0xF6 (constant 0xF6 passed explicitly).
  - SetRGB_Color(mode 1..4, color 1..7, R, G, B, timeout): 3 consecutive regs per color:
    mode1: 0x11-0x26 | mode2: 0x31-0x46 | mode3: 0x51-0x66 | mode4: 0x71-0x86 (write in 3 steps with Sleep).
  - SetRGB_Mode(mode 0..4, ...): reg = value - {0, 0x60, 0x50, 0x40, 0x30}[mode] (exact semantics to confirm empirically).
  - GetRGB_Mode: write reg 0xE1 (trigger?) and read 0xE1.
- Hardware: public HG23 Octane specs: "LED: RGB + Mic (RED LED)", "RUNNING RGB ILLUMINATION"
  → it has RGB LEDs (likely: each earcup) + a separate red mic LED.
- NOT CONFIRMED: whether this unit's firmware accepts the RGB registers (Fantech may have disabled them in firmware;
  LEDs may run a fixed factory animation). Empirical test needed (see plan).

## System state at analysis time
- Headset connected (VID_0C76&PID_1612), OK.
- CAPTAIN Audio 7.1.exe RUNNING (PID 1496) — close before tests to avoid HID command conflict.
- UAExt.sys loaded as UpperFilter of MI_00 (Start=3, demand).
- No audio APO/effect DLL installed (no APO record; only generic usbaudio2) → no software DSP on Windows.
- Toolchain: dotnet runtimes 8/9/10 (WindowsDesktop) but NO SDK; rustc 1.100 + cargo;
  Python 3.14.

## Gaps / next steps
1. Read-only empirical test: read 0xE3 (firmware version) and RGB registers → validates the protocol.
2. Write test (with the user watching the headset): single color → observe; brightness → observe; revert.
3. Confirm SetRGB_Mode/Step semantics and the real number of physical zones.
4. Confirm the effective mic gain path (mixer vs endpoint) and the UI range.
5. EQ: validate the dB→index mapping and the bands (5 vs 6) by reading/writing registers.