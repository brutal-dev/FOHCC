# HG23 (CAPTAIN Audio 7.1) — Notas técnicas da Etapa 1
Data: 2026-12-10. Alvo: C:\Program Files (x86)\CAPTAIN Audio 7.1\

## Identidade
- Software: "CAPTAIN Audio 7.1" — Publisher=FANTECH (AudioConfig.cfg), título interno "FANTECH 16xx Effect mode", strings "SSS 16xx Software".
- Chip: Solid State System (SSS/鑫創科技) série SSS16xx — controller USB de áudio headset
  (datasheets públicos: SSS1623/1629/1700 — "five-band hardware EQ", "3D EQ", GPIO/MCU bus via HID,
  EEPROM externa p/ VID/PID/strings/ganhos default).
- Dispositivo no barramento USB: VID_0C76 & PID_1612 (REV_0100), composite:
  - MI_00 = USB Audio Class 1.0 (render + capture), driver genérico Windows (usbaudio/wdma_usb).
  - MI_03 = HID, 2 coleções: "USB Input Device" (controle vendor) + "consumer control" (teclas volume/mute).
  - Padrão que o software usa: USB\VID_0C76&PID_16XX&REV_0100&MI_00  e  \\?\HID#VID_0C76&PID_16XX&MI_03
    (1612 casa com 16XX). Grupos registrados em HKLM\SOFTWARE\Wow6432Node\SSS HID/USB DeviceId Group
    (valores criptografados, CryptoAPI "Microsoft Enhanced Cryptographic Provider v1.0").
- Componentes instalados:
  - CAPTAIN Audio 7.1.exe (Delphi/VCL, 32-bit, ~11 MB) — UI + lógica.
  - DLL3S_UsbAudio16xx_x32.dll (SDK "DLL3S", ~280 exports, 321 KB) — comunicação com o dispositivo.
  - UAExt.sys — "SSS Audio Extension Filter Driver" v3.0.0.10 (2019), assinado Solid State System Co., Ltd.
    UpperFilter em MI_00. Cria interface \Device\Class#UsbAudioExtension&VID&PID.
    Lê de HKLM\SOFTWARE\Wow6432Node\SSS 16xx Software: Virtual7ch1Enable/Scalar, EncEnable/Gain/Level/Scalar,
    Anc*, EffectMode, VoiceMagicEnable/Level, EchoEnable/Level — e aplica ao dispositivo (ponte, NÃO é DSP).
  - Skin CAPTAIN-Blue: páginas definidas = 0-MainForm, 1-EQ, 2-Effect, 3-Mic, 4-Virtual7ch1 (+About). SEM assets de LED.
  - Idiomas (EN/PT/...): abas = EQ, Efeito, Mic, Virtual 7.1. SEM rótulos de LED/iluminação.

## Transporte HID (decompilação da DLL — Ghidra/REA)
- API: HidD_SetOutputReport / HidD_GetInputReport (HID.DLL) em MI_03; SetupDi para enumeração.
- Relatórios pequenos fixos: 4 ou 5 bytes ("m_16xxReportType"/"m_16xxReportLength" por dispositivo na tabela da DLL).
- Dialeto 5 bytes (visto também em debug string do EXE: "Raw Data = %.2X %.2X %.2X %.2X %.2X"):
  - Escrever offset O = V:  TX1: 00 60 O_lo O_hi 10   →   TX2: 00 60 V 01 20
  - Ler offset O:           TX:  00 60 O_lo O_hi 10   →   RX: byte[2] = dado
  - Poll ocupado: ler offset 0x0B repetidamente até resposta >= 0 (máx 10 tentativas/timeout).
- Transação de registro (1 byte) — FUN_10015ca0 (escrita) / FUN_10015e20 (leitura):
  1. poll 0x0B até ocioso
  2. ler 0x100 (status); escrever (status|1) em 0x100 (start)
  3. escrever seleção device/zona em 0x110
  4. escrever (reg>>6 | 4) no offset 8   [bits altos do endereço]
  5. escrever dados no offset 9
  6. escrever (reg | 0xC0) [escrita] ou (& 0x3F | 0x80) [leitura] no offset 0x0B
  7. (leitura) poll 0x0B; ler offset 9 → dado
- Estrutura da DLL: tabela de até 32 dispositivos (stride 0x1b2) casando VID/PID ativo (offsets 0x1ac/0x1ae);
  cada registro tem handle HID (offset 0x13 = report type), mutex por dispositivo.
- Init típico do app: DLL3S_Search_Present_Device(buf[514]) → DLL3S_SetActive_Device(vid, pid) → chamadas Set*/Get*.

## Mapa de registradores (parcial, via decompilação)
- ÁUDIO:
  - EQ: base 0x11E, 2 bytes por banda, bandas 0..5 (UI tem 5: 60/300/1200/3600/12000 Hz);
    banda 5 faz read-modify-write via 0x129. 4 banks ("Perfil 1-4"; INI keys EQFromEEPROM/EQEN → persiste na EEPROM do chip).
    GetEQ_DB/SetEQ_DB/GetEQ_GainValueByDB/GetEQ_GainValueByGainIndex → valores em dB mapeados p/ índice de ganho.
  - Firmware version: reg 0xE3 (GetFirmwareVersion lê 0xE3).
  - Virtual 7.1: SetVirtual7ch1 / _OnOff / _Parameters / _Scalar (parâmetros = posições dos alto-falantes
    L/R/LS/LB/RS/RB/Sub/C — skin Virtual_*.bmp; UI: enable + CW/CCW + reset).
  - Effect mode (reverb ambiente): SetEffect_Mode (None/Theater/Bathroom/Livingroom/StoneGallery).
  - 3D: Config3D/Set3D/Get3D/Reset3D (Alpha/Beta por canal L/R — skin 3D_*).
  - ENC (cancelamento de ruído do mic): SetEncOnOff/Level/Scalar/Parameters; registry EncEnable/EncScalar(default 10).
  - MagicSound (voice changer baby/boy/girl/monster): SetMagicSoundOnOff/Level (registry VoiceMagicEnable=0 default).
  - DRC, Echo, NoiseClean, SoundField, SwEQ: funções existem (algumas podem não estar usadas neste produto).
  - MicBoost: ganho hardware do chip (+20 dB típico em SSS16xx).
- WINDOWS (não-firmware):
  - Mic volume/gain (SetMicVolume → FUN_10013980): dois caminhos —
    (a) flag==1: API mixer legado (mixerGetLineControlsW/mixerSetControlDetails, controls 0x50030001/0x20010002/0x70010001);
    (b) senão: MMDevice API — CoCreateInstance(CLSID_MMDeviceEnumerator {BCDE0395-E52F-467C-8E3D-C4579291692E},
    IMMDeviceEnumerator {A95664D2-9614-4F35-A746-DE8DB6361E6D}), enumera endpoints, casa com
    \\?\USB#VID_%04X&PID_%04X via property {A45C254E-DF1C-4EFD-8020-67D146A850E0}, e ajusta via vtable (provável
    IAudioEndpointVolume/IAudioMute no endpoint de captura). DirectSoundCaptureEnumerateW também usado.
  - Mic mute (SetMicMute → FUN_10007ac0 → FUN_10013740(vid,pid,mute)): mesmo padrão Windows-side.
- SIDETONE: SetListen2Device só seta/limpa flags+events internos da DLL (nenhuma comandos ao dispositivo).
  AudioConfig.cfg tem [Mic] Monitor=0. UI deste produto NÃO expõe monitor/sidetone.
- VOLUME: Set/GetSpeakerMasterVolume, ChannelVolume, Mute, SpeakerVolumeKey existem na DLL;
  UI não tem página de volume (botões físicos no headset; teclas consumer via HID).
- RAW (não usar — fora do escopo/segurança): SetDataToMCU/GetDataFromMCU, Write/Read_Register,
  Write/Read_I2C, Write/Read_EEPROM, ReadEfuse, PWM_*, GPIO_*, UART_*, FanOrMotor.

## RGB (o que foi encontrado)
- Exports SDK: SetRGB_Mode, SetRGB_Color, SetRGB_SingleColor, SetRGB_Brightness, SetRGB_Step,
  StoreOrClearRGB_Color (+ getters, + _ById, + UsbHidSlave_*_Ex). EXE importa todos (código LED existe).
- EXE tem: TLEDForm, TLEDColorForm, CLEDCommandThread, LEDEffectThread; chaves INI de perfil:
  LEDON, LEDPageMode, LEDOff, LEDSingleColor, LEDEffectMode, LEDBreatheSpeed, LEDRainbowSpeed,
  LEDMultiBreatheSpeed, LED*Breathe/Rainbow/MultiBreatheSliderPos, LEDSingleColorRGB, LEDBreatheColorRGB,
  LEDColor1RGB..LEDColor7RGB, LEDFastRightSide. Rótulos de skin referenciados: ColorBreatheLabel,
  ColorRainbowLabel, ColorPulsatingLabel, ColorSelectLabel, ColorEffectLabel, ColorLEDOffLabel,
  ColorSingleLabel, ColorSlowLabel, ColorFastLabel, LabelPageLED.
- MAS: SkinSetting.ini instalado e Language.ini (todos os idiomas) NÃO têm nenhum asset/rótulo de LED.
  → A página LED NÃO é exibida para este produto. O programa oficial não dá controle de RGB ao HG23.
- Semântica dos registradores RGB (da decompilação):
  - SetRGB_Brightness(zone 0..4, valor, timeout): reg 0xF1+zone  → 5 unidades de brilho.
  - SetRGB_Step(...): reg 0xF6 (constante 0xF6 passada explicitamente).
  - SetRGB_Color(mode 1..4, cor 1..7, R, G, B, timeout): 3 regs consecutivos por cor:
    mode1: 0x11-0x26 | mode2: 0x31-0x46 | mode3: 0x51-0x66 | mode4: 0x71-0x86 (escrita em 3 etapas com Sleep).
  - SetRGB_Mode(mode 0..4, ...): reg = valor - {0, 0x60, 0x50, 0x40, 0x30}[mode] (semântia exata a confirmar empiricamente).
  - GetRGB_Mode: escrever reg 0xE1 (trigger?) e ler 0xE1.
- Hardware: specs públicas do HG23 Octane: "LED: RGB + Mic (RED LED)", "RUNNING RGB ILLUMINATION"
  → tem LEDs RGB (probável: each earcup) + LED vermelho separado do mic.
- NÃO CONFIRMADO: se o firmware desta unidade aceita os registros RGB (Fantech pode ter desligado no firmware;
  LEDs podem rodar animação fixa de fábrica). Teste empírico necessário (ver plano).

## Estado do sistema no momento da análise
- Headset conectado (VID_0C76&PID_1612), OK.
- CAPTAIN Audio 7.1.exe RODANDO (PID 1496) — fechar antes de testes para evitar disputa de comandos HID.
- UAExt.sys carregado como UpperFilter de MI_00 (Start=3, demand).
- Sem APO/effect DLL de áudio instalado (nenhum registro de APO; só usbaudio2 genérico) → sem DSP software no Windows.
- Toolchain: dotnet runtimes 8/9/10 (WindowsDesktop) mas SEM SDK; rustc 1.100 + cargo (projeto sgk60-rebuild usa hidapi);
  Python 3.14.

## Lacunas / próximos passos
1. Teste empírico read-only: ler 0xE3 (firmware version) e registradores RGB → valida protocolo.
2. Teste de escrita (com usuário observando o headset): cor única → observar; brilho → observar; reverter.
3. Confirmar semântica SetRGB_Mode/Step e nº real de zonas físicas.
4. Confirmar caminho efetivo do mic gain (mixer vs endpoint) e faixa da UI.
5. EQ: validar mapeamento dB→índice e bandas (5 vs 6) lendo/escrevendo registradores.
