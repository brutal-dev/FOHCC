# Verificação Empírica — HG23 Octane (Etapa 1.5)

Data: 2026-12-10 · Dispositivo: VID_0C76&PID_1612 MI_03 · Dialeto D5 (len=5)

## 1. Protocolo validado (leitura + escrita RAW)

- **Leitura RAW funciona**: `TX 00 60 O_lo O_hi 10` → RX byte[2] = dado.
  - Oráculo: offsets 0x7FF2/0x7FF3 (chip ID) lêem `0x80 0x56` — exatamente o
    que a verificação de suporte da DLL oficial (`FUN_10005480` via
    `FUN_10015400`) espera (`0x80` em 0x7FF2). Protocolo de leitura 100% fiel.
- **Escrita RAW funciona**: `TX1 00 60 O_lo O_hi 10` + `TX2 00 60 V 01 20`.
  - Decodificado `FUN_10015110` da DLL: formato byte-a-byte idêntico ao nosso.
  - `DLL3S_GetReportType` = **0** → a tabela da DLL usa o ramo D5 para este
    dispositivo (confirmado empiricamente e pela própria DLL).
- Writes persistem em: **0x100** (start), **0x110** (zone), **0x120–0x129** (EQ).
- Writes NÃO persistem (read-only / não implementados): **0x08, 0x09** (mailbox
  fora de transação armed), **0x11C–0x11F**, **0x43A–0x44E** (região PWM LED).

## 2. EQ mapeado e viável (ETAPA 2 DESBLOQUEADA)

- Base EQ (decompilação `FUN_10016f90`): offset = `0x11E + 2*banda`, 2 bytes
  LE por banda; banda 5 faz read-modify-write via 0x129.
- **Bandas 1–5 = 0x120–0x129: ESCRITA VERIFICADA** (os 5 bands da UI:
  60/300/1200/3600/12000 Hz). Banda 0 (0x11E/0x11F) não existe neste
  hardware (read-only, lê 0).
- **Enable do EQ = bit 7 de 0x129** (decompilação `FUN_10016f20`):
  1 = desligado, 0 = ligado (read-modify-write). Estado atual do dispositivo:
  0x129 = 0xE5 → bit7=1 → EQ desligado (casa com EQEN=0 do LastProfile.ini).
- Valores atuais lidos no dispositivo: bandas 1-5 = 0x0FED, 0x0FED, 0x0B46,
  0x07FB, 0x?5A6 (bytes 0x120-0x129) — preservados/restaurados byte a byte.
- INI oficial: centros = 0x400; mapeamento dB→índice via GetEQ_GainValueByDB
  (pendente de decode, não bloqueante: podemos trabalhar com o índice direto).

## 3. RGB: espaço MCU vazio — CONFIRMADO COM A DLL OFICIAL

- Handshake de registrador (MCU 0x00–0xFF): nossa implementação foi confrontada
  com `FUN_10015ca0`/`FUN_10015e20`/`FUN_10015a60` — **byte-a-byte fiel**
  (incl. len=1/2, commit `reg|0xC0`, poll 0x0B).
- Ainda assim, TODOS os 256 registradores MCU lêem 0x00 (zones 0,1,2,3,0xFF).
- **A DLL oficial lê 0 também**: `DLL3S_GetFirmwareVersion` (reg 0xE3 via
  handshake oficial, reportType da tabela) → rc=0, ver=0x00. O espaço de
  registradores MCU deste firmware está genuinamente vazio/não implementado.
- Família `PWM_SetRGB_*` (caminho alternativo, writes RAW diretos):
  `DLL3S_PWM_SetRGB_Color_ById(led, R, G, B, sub)` → `FUN_10018f40` escreve
  R/G/B em **0x43A + 3*(led-1)** (7 LEDs). Teste: 0x43A NÃO persiste escrita;
  região lê 0. Também não implementada neste firmware.
- `SetRGB_Color(zone, mode, color, R, G, B, timeout_ms)` da DLL oficial:
  paleta modo1 cor1 = regs 0x11/0x12/0x13 via handshake; todas as chamadas
  rc=0 (transporte OK) — efeito no LED pendente de observação do usuário.
- **Conclusão FINAL (confirmada empiricamente, 2026-12-10)**: usuário observou
  o teste completo (vermelho→verde→azul→branco × zonas 0 e 1 via DLL oficial)
  e NÃO houve nenhuma mudança no LED. RGB NÃO é controlável por software
  nesta unidade → **Etapa 4 (RGB) OMITIDA** conforme regra do projeto.

## 4. Topologia/transporte

- Interface ativa: coleção consumer control (única com device interface
  registrada): `\\?\HID#VID_0C76&PID_1612&MI_03#8&1498043&0&0000#{4d1e55b2-...}`.
  A DLL oficial (`FUN_10011440`) enumera interfaces HID e abre a primeira com
  VID/PID casando — mesma interface que usamos.
- Read_len=5 correto para HidD_GetInputReport.
- Estrutura da DLL: tabela de devices stride 0x364 (base +8), VID/PID words
  em +0/+2, **report type em +0x13** (=0 para este device); init:
  `Search_Present_Device(buf[514])` → `SetActive_Device(0x0C76, 0x1612)`.
- Exports stdcall; wrappers de feature abrem handle por chamada
  (`FUN_10011440`) e passam reportType da tabela.

## 5. Estado do dispositivo após testes

- Região EQ 0x120–0x129: **restaurada byte a byte** (ED 0F ED 0F 46 0B FB 07
  A6 E5). 0x100=05, 0x111=40, 0x113-0x118 e 0x11A-0x11B intactos.
- 0x110 (zone, scratch reescrito a cada transação) ficou com 0x01 (último
  zone dos testes DLL); original era 0x7F. Sem efeito funcional (zone é
  sempre definido antes de cada transação); power-cycle restaura defaults.
- Nenhum byte de firmware/EEPROM/I2C foi tocado (fora de escopo).

## 6. Próximos passos

1. Confirmação do usuário sobre observação do LED (teste DLL RGB).
2. Se RGB inviável (provável): iniciar implementação na ordem
   hg23-proto (transporte validado) → hg23-audio (EQ/perfis JSON/mic Windows)
   → hg23-app (UI egui Material You). Etapa 4 (RGB) omitida.
3. Decode pendente (não bloqueante): mapeamento dB→índice de ganho EQ
   (GetEQ_GainValueByDB na DLL) e banda 5 vs 6 (INI tem 6 valores/perfil).

## 7. Camada de áudio verificada ao vivo (Etapa 2 — 2026-12-10, noite)

Novo CLI `hg23-cli` (crate `hg23-audio`, bin `src/bin/hg23_cli.rs`):
`miclist` / `micinfo` / `micset` / `session` / `apply`.

### 7.1 Mic (MMDevice) — VERIFICADO
- Enumeração de captura OK: endpoint [0] = mic do HG23 (default, 1 canal,
  volume 94%, mute não — leitura de volume/mute via IAudioEndpointVolume OK).
- **Mapa de propriedades do endpoint de áudio (descoberto empiricamente)**:
  - `{A45C254E-DF1C-4EFD-8020-67D146A850E0}, 2` (PKEY_AudioEndPoint_Interface /
    PKEY_Device_DeviceDescription) = nome amigável ("Microphone") — mesma
    família de property keys que o SDK oficial usa.
  - `{B3F8FA53-0004-438E-9003-51A46E139BFC}, 2` = caminho da interface de
    dispositivo ("{1}.USB\VID_0C76&PID_1612&MI_00\...") — base do match do
    headset (mesma ideia do `\\?\USB#VID_%04X&PID_%04X` da DLL). Implementado
    como `CaptureDevice::is_headset()` + `MicController::find_headset()`.
  - `PKEY_DeviceInterface_FriendlyName {026E516E-...}, 2` NÃO existe no store
    dos endpoints de áudio deste sistema (devolve VT_EMPTY) — mantido apenas
    como fallback.
  - **Quirk**: o store devolve strings REG_SZ como **VT_LPWSTR (31)**, não
    VT_BSTR (8) — `get_string_prop` trata os dois.
- Escrita de mic (`micset`) NÃO testada (usuário não autorizou nesta sessão);
  caminho é 100% lado Windows (reversível, sem registradores do headset).

### 7.2 Sessão (HID + filtro UAExt) — VERIFICADO
- `session`: HID MI_03 abre, filtro UAExt disponível
  (`\\.\Class#UsbAudioExtension&0C76&1612`), chip-id `80 56` OK,
  leitura EQ bate byte a byte com o registro da seção 2.

### 7.3 Teste de escrita A/B (apply) — APROVADO pelo usuário
- `apply "FPS Competitivo"` (EQ ligado [-5,-2,+3,+6,+3] dB + Virtual 7.1
  ligado) vs referência flat (EQ off + 7.1 off): **usuário confirmou que
  percebeu a diferença**. Relatório de apply: eq_ok/v71_ok/fx_ok todos OK.
- Restauração final verificada: EQ desligado, bandas flat, 7.1 desligado
  (banda 1: 0x43D vs 0x440 original = 0,04 dB, inaudível — quantização da
  escala dB→valor).

### 7.4 Incidentes / avisos operacionais
- **Estado do EQ é volátil**: power-cycle do headset reseta para defaults
  (flat, EQ off). Além disso, o **CAPTAIN Audio 7.1.exe aplica o perfil
  salvo ao iniciar** — estava rodando nesta sessão e sobrescreveu o estado
  entre operações (encerrado com autorização do usuário). Ações para o
  app final: (a) re-aplicar o perfil ativo quando o dispositivo aparece;
  (b) detectar/avisar sobre o app oficial rodando (disputa de comandos HID).
- Logs de runtime em `C:\Users\caiqu\hg23-control\docs\runtime\`.

## 8. 3D + caminho de mic decodificados da DLL oficial (2026-12-10, noite)

Análise REA/Ghidra de `DLL3S_UsbAudio16xx_x32.dll` (exports → thunk → núcleo):

- **3D (página EQ, "3D on" no original):**
  - `DLL3S_Set3D_OnOff` → `FUN_10016c50`: RMW do **bit 4 de `0x129`** e do
    **bit 7 de `0x18a`** (ambos 1 = LIGADO; convenções opostas por offset).
  - `DLL3S_Is3D_Enable` → `FUN_10016bd0`: ligado = bit4(0x129) OR bit7(0x18a).
  - `DLL3S_Set3D`/`Get3D` → `FUN_10016d20`/`FUN_10016d90`: parâmetros =
    nibbles de `0x18b` (`a<<4|b&0xF`) e `0x18c` (`c<<4|d&0xF`).
  - Implementado em `hg23-hid::spatial3d`; leitura viva: **3D desligado,
    params [10, 3, 10, 3]** (`hg23-cli 3d`). Escrita A/B pendente de
    autorização do usuário.
  - `AudioConfig.cfg`: `3DV7ch1MutuallyExclusive=0` (sem exclusividade 3D×7ch).
- **Mic (original expõe Gain/Mute/Boost):** dois caminhos no SDK:
  - **A)** mixer legado do Windows (winmm: `mixerGetLineControlsW`/
    `mixerSetControlDetails`) sobre o dispositivo de captura USB (match
    `\\?\USB#VID_%04X&PID_%04X`): cmd 0/1/3/5 = get/set volume (percent→
    0..0xFFFF), mute, boost; IDs de controle 0x50030001/0x20010002/
    0x70010001.
  - **B)** MMDevice/endpoint (COM) — mesmo caminho que o rebuild usa
    (`hg23-audio::mic`), com volume em escala 0..1 e `SetMute`.
  - Qual caminho o oficial usa neste dispositivo depende de um flag do
    contexto (`*in_ECX == 1` → A); pendente de confirmação empírica antes de
    implementar A no rebuild (roadmap).
- **Botão físico (2026-12-11)**: usuário confirmou que o liga/desliga (e o
  modo) do LED é controlado por **botão físico** do headset — consistente com
  a ausência total de registradores de LED por software nesta unidade.

## 9. Escrita A/B do 3D — VERIFICADA (2026-12-10)

- `hg23-cli 3d on --confirm`: OK, readback **LIGADO**; `hg23-cli 3d off --confirm`:
  OK, readback **desligado** (estado original restaurado).
- Params `[10, 3, 10, 3]` inalterados nos dois estados.
- Conclusão: escrita 3D via bit4(0x129) + bit7(0x18a) é consistente e reversível.

## 10. Caminho winmm/mixer (path A do oficial) — probe empírico (2026-12-10)

- `hg23-cli micmix` (READ-ONLY; winmm via bindings `Win32_Media_Audio` da crate
  `windows` — as bindings EXISTEM, bastava a feature):
  - 6 dispositivos de mixer; o HG23 aparece duas vezes: `[0] Headset Fantech
    Octane HG23 (US…)` (playback) e `[4] Microphone (USB PnP Audio Devic…)`
    (captura).
  - Cada um expõe SOMENTE controles padrão: 0x3 mute (0..1) e 0x4 volume
    (0..65535); volume de captura lido = 58981 (= 90%).
  - Os IDs de controle vendor do oficial (0x50030001 / 0x20010002 /
    0x70010001) **não existem** neste driver: o path A oficial, nesta máquina,
    corresponde aos controles padrão (mesma família do endpoint MMDevice).
  - Escrita A/B na captura: set 52428 (readback OK) → restaurado 58981
    (readback OK).
- Conclusão: o mixer não acrescenta nada além do MMDevice nesta unidade
  (mesmos controles; sem Gain/Boost vendor). `hg23-audio::mixer` permanece
  como complemento de CLI (`micmix`); o endpoint continua o caminho do app.
