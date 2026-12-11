# FOHCC — Fantech Octane HG23 Control Center

<img src="assets/logo.png" width="96" alt="FOHCC — Fantech Octane HG23 Control Center">

Controle de áudio **não-oficial** (rebuild independente) para o headset **Fantech
HG23 Octane** — USB, surround virtual 7.1, Windows 10/11.

Interface **vermelho/preto** (o vermelho da marca `#E03B3B` + branco quente
sobre base quase preta, modernizando o visual original do CAPTAIN Audio 7.1,
com a marca própria (disco vermelho + onda) na topbar e no ícone do app), escrita em **Rust**, sem
modificar o firmware do dispositivo.

> **Sobre o RGB:** os LEDs deste headset **não são controláveis por software**.
> A verificação empírica (2026-12-10) mostrou que o espaço de registradores do
> MCU está vazio — inclusive para a DLL oficial — e a família de comandos
> `PWM_SetRGB_*` é inativa. Por isso **não há página de iluminação** neste app.
> O liga/desliga (e o modo) do LED é controlado por **botão físico** do próprio
> headset (confirmado pelo usuário, 2026-12-11). Detalhes em [`docs/`](#notas-técnicas)
> e na verificação empírica.

---

## Comparação com o software anterior (CAPTAIN Audio 7.1)

O software oficial já cobria o núcleo do domínio — EQ de 5 bandas, 3D,
Virtual 7.1, efeitos ambientais e controle de mic — e o FOHCC **não** os
inventa: herda esse domínio. A tabela separa o que é herdado do que o FOHCC
acrescenta ou melhora. Comparação baseada na observação da versão instalada
(2026-12) e na decodificação do protocolo para interoperabilidade.

| Recurso | CAPTAIN Audio 7.1 (oficial) | FOHCC | O que muda |
| --- | --- | --- | --- |
| EQ 5 bandas (60 Hz–12 kHz) | sim | sim | curva de preview ao vivo, ganhos em dB legíveis, **ler do dispositivo** e desfazer |
| 3D ("3D on") | sim | sim | persiste por perfil; escrita A/B verificada com readback |
| Virtual 7.1 + efeitos ambientais | sim | sim | persistem por perfil; relatório na aplicação |
| Mic (volume/mute) | sim — mixer USB (Gain/Mute/Boost) | sim — endpoint MMDevice + winmm como complemento | detecção do mic do headset por VID/PID; caminho winmm probeado e documentado |
| Perfis nomeados / presets | sim (INI interno) | sim | JSON importar/exportar; presets verificados contra consenso online |
| Desfazer (reversão de hardware) | não observado | sim | lê o EQ anterior do dispositivo e reverte; re-aplica o perfil anterior |
| Associação perfil ↔ programa | não | sim | seleciona o perfil pelo processo em primeiro plano (browse do `.exe`) |
| Atalhos (in-app + globais) | não observado | sim | `Ctrl+1..5` e `Ctrl+Alt+1..5` com o app em segundo plano |
| Idiomas PT/EN | sim (Language.ini) | sim | seletor in-app persistido em config |
| Reconexão / reaplicação | não observado | sim | backoff de conexão + diálogo de reaplicação (EQ é volátil) |
| Aviso de disputa com o oficial | não | sim | detecta "CAPTAIN Audio 7.1.exe" (Toolhelp32) |
| Verificação empírica do protocolo | — (binário fechado) | sim | `docs/VERIFICACAO_EMPIRICA.md` (§1–§10) + testes A/B de escrita |
| Código aberto / auditável | não | sim (MIT, Rust/egui) | transporte HID fiel ao SDK oficial; nenhum firmware modificado |
| RGB por software | API na DLL (inativa neste firmware) | botão físico do headset | documentado; sem UI placebo |

> "Não observado" = ausente da versão instalada / da decodificação para
> interoperabilidade; não é garantia de ausência em outras versões.

## ✨ Recursos (v1.0)

Itens herdados do domínio do produto (EQ, 7.1, 3D, mic) estão listados aqui
pelo que o FOHCC entrega; o delta frente ao oficial está na tabela acima.

- **Perfis de áudio** pré-configurados e personalizáveis:
  - **FPS Competitivo**, **Cinema**, **Música**, **Voz / Chamadas**, **Streaming**
    (presets embutidos, editáveis).
- **Equalizador de 5 bandas** (60 Hz · 300 Hz · 1.2 kHz · 3.6 kHz · 12 kHz),
  ganhos em **dB** (faixa ±12), com **curva de preview** ao vivo.
- **Virtual 7.1** (liga/desliga) e **efeito ambiental** (Nenhum · Teatro ·
  Banheiro · Sala de Estar · Galeria de Pedra).
- **3D** — toggle "3D on" como no programa original (bit 4 de `0x129` + bit 7
  de `0x18a` no firmware; parâmetros em `0x18b`/`0x18c`), decodificado da DLL
  oficial.
- **Micrófone**: seleção do dispositivo de captura, volume (0–100%) e mute —
  via endpoint MMDevice do Windows (mesmo caminho de COM do oficial; 100%
  reversível, sem registradores no headset).
- **Menu** Salvar / Carregar / Sobre na topbar (como no original).
- **Idiomas PT-BR / EN** com seletor em Configurações (a escolha persiste em
  `config.json`); o app reabre na última página usada.
- **Interruptores liga/desliga clássicos** (trilho + knob) com ícone da
  função à esquerda do rótulo: EQ, 3D, Virtual 7.1 e mudo do mic.
- **Presets verificados online** (`docs/PERFIS_VERIFICACAO.md`): curvas de EQ
  e escolhas de 7.1/3D/efeito alinhadas ao consenso publicado (estéreo para
  competitivo; uma só espacialização por uso), dentro das specs do headset
  (5 bandas ±12 dB, drivers 50 mm, 20 Hz–20 kHz).
- **Hotkeys globais** `Ctrl+Alt+1..5`: trocam de página mesmo com o app em
  segundo plano (thread message-only + `RegisterHotKey`/`WM_HOTKEY`).
- **Associação automática de perfil a programa**: cada perfil pode indicar um
  processo alvo (exe); quando ele entra em primeiro plano o app seleciona o
  perfil (aplicar no dispositivo continua exigindo confirmação).
- **Operação robusta**: reconexão com backoff, reaplicação do perfil ativo ao
  reconectar (EQ é volátil no power-cycle) e aviso quando o CAPTAIN oficial
  está em execução (disputa de HID).
- **Importar/Exportar perfis em JSON** (perfil simples ou lote).
- **Aplicar com confirmação** + **Desfazer** (reverte o EQ no hardware e
  re-aplica o perfil anterior).
- **Restaurar padrão** (presets de fábrica).
- **Atalhos in-app**: `Ctrl+1..5` (páginas), `Ctrl+S` (salvar),
  `Ctrl+Enter` (aplicar), `Ctrl+Z` (desfazer).
- **Indicador on/off do dispositivo só no rodapé** (círculo verde
  conectado / vermelho desconectado + rótulo bilíngue); a barra superior
  mostra apenas a página atual.

## 📸 Capturas

Ordem da navegação lateral (percurso completo do app):

1. **Perfis** — seleção/edição, processo alvo, aplicar/desfazer

   ![Perfis](docs/screenshots/01_perfis.png)

2. **Equalizador** — toggles EQ/3D, 5 bandas, curva de preview

   ![Equalizador](docs/screenshots/02_eq.png)

3. **Espacial** — Virtual 7.1 e efeito ambiental

   ![Espacial](docs/screenshots/03_espacial.png)

4. **Microfone** — dispositivo de captura, volume/mute, leitura do sistema

   ![Microfone](docs/screenshots/04_mic.png)

5. **Configurações** — dispositivo, idioma, sobre, atalhos

   ![Configurações](docs/screenshots/05_config.png)

Em inglês (seletor de idioma):

![Configurações (EN)](docs/screenshots/config_en.png)

## 🚫 Fora do escopo (por decisão/verificação)

- **RGB / iluminação** — impossível por software neste firmware (ver acima).
- **Sidetone** — não é exposto pelo hardware.
- **Escrita no firmware / EEPROM / I2C** — nunca tocada (segurança).

---

## 💻 Requisitos

- **Windows 10 ou 11** (x64).
- **Rust** (edition 2024) — [rustup](https://rustup.rs). Toolchain mínima:
  estável atual (o workspace usa `resolver = "3"` / edition 2024).
- O **headset HG23 Octane** conectado via USB (para aplicar/ler no dispositivo).
  - O app **abre sem o headset** (mostra status "não encontrado"); reconecte e
    use **Configurações → Reconectar**.
- O **filtro de áudio UAExt** (`UAExt.sys`) deve estar presente — é o caminho
  do Virtual 7.1/efeitos instalado pelo driver oficial. Se ausente, o app
  ainda controla EQ (HID) e mic, e avisa que 7.1/efeito serão pulados.

## 🔨 Instalação e build

```powershell
# clone/entre na pasta do projeto
cd hg23-control

# build de release (binário em target\release\hg23-app.exe)
cargo build --release

# rodar
.\target\release\hg23-app.exe
```

Durante o desenvolvimento, também é útil o harness de verificação do protocolo
HID (leitura/escrita crua com `--confirm`):

```powershell
cargo run -p hg23-hid --release --bin hg23-test -- list      # interfaces HID
cargo run -p hg23-hid --release --bin hg23-test -- chipid    # oráculo do chip (read-only)
cargo run -p hg23-hid --release --bin hg23-test -- eqread    # estado do EQ (read-only)
```

> **Regra do projeto:** toda escrita no dispositivo exige `--confirm` (harness)
> ou passa por um diálogo de confirmação (app). Leituras são sempre seguras.

## 🖱️ Uso

A janela tem uma **navegação lateral** com 5 páginas:

| Página | O que faz |
|---|---|
| **Perfis** | Lista de perfis; selecionar, renomear, criar, duplicar, excluir; **Aplicar no dispositivo**; importar/exportar JSON; restaurar padrão; desfazer. |
| **Equalizador** | Liga/desliga o EQ; 5 sliders de ganho (dB); curva de preview; **Flat**; **Ler do dispositivo** (traz o EQ atual do hardware para o perfil). |
| **Espacial** | Virtual 7.1 (liga/desliga) e Efeito ambiental (dropdown). |
| **Micrófone** | Dispositivo de captura; volume e mute; **Ler do sistema**; **Aplicar agora no sistema**. |
| **Configurações** | Status do dispositivo/filtro; **Reconectar**; sobre; atalhos. |

### Aplicar e reverter

1. Escolha/edite um perfil.
2. Clique em **Aplicar no dispositivo** → aparece um **diálogo de
   confirmação** descrevendo o que será gravado.
3. **Confirmar** grava no headset. O app guarda o **EQ anterior** (lido do
   hardware) e o **perfil ativo anterior**.
4. **Desfazer** (`Ctrl+Z`) reverte o EQ no hardware e re-aplica o perfil
   anterior quando existir.

> O **EQ** é reversível de verdade (estado lido do dispositivo antes de
> escrever). **7.1/efeito** não podem ser lidos de volta do filtro, então o
> "desfazer" deles re-aplica o perfil anterior. O **mic** é puramente de
> software (endpoint do Windows) e nunca grava no headset.

### Perfis e JSON

- **Exportar JSON** grava todos os perfis num envelope
  `{"hg23_profiles": 1, "profiles": [ ... ]}`.
- **Importar JSON** aceita esse envelope **ou** um perfil simples.
- Os perfis são salvos automaticamente em
  `%APPDATA%\hg23-control\config.json` (junto com a seleção e o mic).

---

## 🏗️ Arquitetura

Workspace Cargo com 4 crates (espelhando a estrutura do `sgk60-rebuild`):

```
hg23-control/
├─ crates/
│  ├─ hg23-hid/       Transporte HID + EQ + filtro UAExt  (baixo nível)
│  ├─ hg23-profile/   Modelo de perfil JSON + presets      (dados)
│  ├─ hg23-audio/     Sessão de dispositivo + mic + orquestração (lógica)
│  └─ hg23-app/       UI egui/eframe (tema vermelho/preto) + binário
└─ docs/runtime/      Scripts de verificação (PowerShell) + logs
```

- **`hg23-hid`** — transporte fiel ao SDK oficial: `HidD_SetOutputReport` /
  `HidD_GetInputReport` via `CreateFileW`; dialeto **D5** (relatórios de
  5 bytes). Módulo `eq` (bandas em `0x120–0x129`, enable no bit 7 de
  `0x129`, escala geométrica `1024·10^(dB/20)`). Módulo `filter`
  (`DeviceIoControl` no filtro `UAExt`, blocos de 286 bytes). Inclui o
  harness CLI `hg23-test`.
- **`hg23-profile`** — `AudioProfile` (nome, EQ em dB, Virtual 7.1, efeito,
  mic), `presets()`, `factory_default()`, serialização/desserialização JSON.
- **`hg23-audio`** — `DeviceSession` (abre HID + filtro, `apply`, `revert_eq`)
  e `MicController` (endpoints de captura via MMDevice/`IAudioEndpointVolume`).
- **`hg23-app`** — `theme.rs` (tokens vermelho/preto), `icons.rs` (ícones
  vetoriais da nav), `widgets.rs` (cards, botões, sliders), `pages.rs`
  (5 páginas), `app.rs` (estado + lógica + persistência), `lib.rs` (chrome,
  dispatch, diálogos, atalhos). Assets em `assets/` (marca própria em `.rgba`/`.png` + `.ico`).

## 🔬 Notas técnicas

- **Protocolo D5:** escrever offset `O=V`: TX `00 60 O_lo O_hi 10` +
  `00 60 V 01 20`; ler: `00 60 O_lo O_hi 10`, resposta em `input[2]`;
  `read_len=5`. Poll ocioso: ler `0x0B` até `< 0x80`.
- **EQ:** bandas 1–5 em `0x120–0x129` (2 bytes LE). Centro `0x400 = 0 dB`;
  faixa `0x100–0xFFF`. Constante máx da SDK `12.039079 = 20·log10(4095/1024)`.
  Enable = bit 7 de `0x129` (invertido: `1 = off`). Banda 5 faz RMW
  preservando os bits 4–7 de `0x129`.
- **Virtual 7.1 / efeitos:** bloco de 286 bytes `{WORD cmd, DWORDs}` via
  `DeviceIoControl(\\.\Class#UsbAudioExtension&..., 0x8232800)`. Comandos:
  `0x0002` = 7.1 on/off, `0x0208` = effect mode.
- **Mic:** `CLSID_MMDeviceEnumerator` + `IAudioEndpointVolume` em endpoints de
  captura (mesma família de API do SDK oficial).
- Verificação empírica completa (leituras/escritas, oráculo do chip ID,
  conclusão do RGB) registrada em
  [`docs/VERIFICACAO_EMPIRICA.md`](docs/VERIFICACAO_EMPIRICA.md).

## 🗺️ Roadmap

Entregues na v1.1:

- **Mic via mixer USB do dispositivo** (caminho winmm do original) —
  verificado empiricamente e implementado como complemento na CLI
  (`hg23-cli micmix`): neste driver o mixer expõe apenas os controles padrão
  (mute/volume), sem Gain/Boost do fabricante; o caminho endpoint continua
  como padrão do app.
- **Hotkeys globais** (`Ctrl+Alt+1..5`) — thread dedicada com janela
  message-only, `RegisterHotKey` + `WM_HOTKEY` via `mpsc`.
- **Associação automática de perfil a programas/jogos** — poll do processo em
  primeiro plano (`GetForegroundWindow` + `QueryFullProcessImageName`) e
  seleção do perfil associado.

Pendentes:

- **Tray icon** (minimizar para a bandeja) — crate `tray-icon` (loop de
  mensagens próprio no Windows).

## 📄 Licença

MIT — rebuild independente, sem afiliação com a Fantech/Sharkoon. "HG23
Octane" e "CAPTAIN Audio" são marcas de seus respectivos donos; este projeto
não as utiliza comercialmente.
