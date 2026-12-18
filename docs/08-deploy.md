# 08 — Deploy / Instalação (FOHCC)

## Tipo de deploy

Pacote de instalação Windows (`.msi`). O app é local (HID + filtro de áudio
oficial); não há servidor nem recursos na nuvem — **custo de infra: nenhum**.
Sem telemetria e sem segredos no pacote ou no repositório.

## Como publicar (build do pacote)

1. Requisitos na máquina de build: Rust (`cargo`) para o exe; WiX v7 é
   resolvido **sem elevação** por `packaging/build-msi.ps1`:
   - usa o `wix` do PATH se existir; senão baixa o nupkg pinado (`7.0.1`)
     da NuGet para o cache do usuário (`%LOCALAPPDATA%\fohcc-tools`) e roda
     `wix.dll` via host .NET (runtime 8.x já presente na máquina).
2. `packaging\build-msi.ps1` executa `cargo build --release -p hg23-app`
   e depois `wix build packaging/main.wxs -arch x64`.
3. Saída: `installer/FOHCC-<versão>-x64.msi` (versão parseada de
   `crates/hg23-app/Cargo.toml`).

`packaging/main.wxs` (schema WiX v4/v5) empacota:

| Conteúdo | Destino |
| --- | --- |
| `hg23-app.exe` | `%LOCALAPPDATA%\Programs\FOHCC` (por-usário) |
| `README.md`, `LICENSE` | mesmo diretório |
| Atalho Menu Iniciar ("FOHCC", ícone `assets/hg23.ico`) | `ProgramMenuFolder\FOHCC` |

Por que por-usário: em instalação all-users o Windows Installer pula
recursos per-user (o atalho do Menu Iniciar não seria criado), e o app é
single-user com config por usuário; per-user também dispensa UAC.
Escopo declarado com `Scope="perUser"` no `Package` (WiX v6; o nome em
v3/v5 é `InstallScope`) — sem isso, um shell elevado resolve
`ProgramMenuFolder` para o Start Menu all-users (`C:\ProgramData`) e o
atalho sai do perfil (descoberto em log de instalação, 2026-12-18). A
propriedade `ALLUSERS` não é declarada (o schema v4+ já a embute;
declarar gera WIX0091). O aviso `ICE91` no build é informacional
(diretório per-user não varia com ALLUSERS) e esperado neste escopo.

`UpgradeCode` e GUIDs de componentes são **fixos** em `main.wxs`: mudá-los
quebra a cadeia de upgrade/desinstalação.

## Instalação e upgrade

- Interativo: dar dois cliques no `.msi` (ou `msiexec /i <msi>`); pacote
  por-usário, **sem UAC** (destino no perfil do usuário).
- Silencioso: `msiexec /i <msi> /quiet`.
- Upgrade de versão: `MajorUpgrade` remove a versão anterior ao instalar a
  nova; **downgrade é bloqueado** com mensagem explícita (proteção contra
  reverter por engano).
- A config do usuário (perfis/mic/idioma) vive fora do diretório de
  instalação e sobrevive a upgrade/desinstalação.

## Rollback e desinstalação

- Desinstalar: `msiexec /x <msi>` ou "Adicionar ou remover programas".
- Rollback de versão antiga: desinstalar a atual e instalar o MSI antigo
  (downgrade automático é bloqueado por design; a desinstalação precede).
- O rollback de **estado de áudio** (EQ/3D gravados no headset) é do app,
  não do pacote: o botão Desfazer re-aplica o estado anterior lido do
  hardware.

## Verificação do pacote

- Build repetível a partir do repositório: `packaging\build-msi.ps1` (o
  script também roda `wix msi validate` no pacote gerado).
- **ICE64 suprimida no validate** (`-sice ICE64`): o validador do WiX v6
  sinaliza qualquer diretório de perfil de usuário que receba componentes —
  inclusive com a tabela `RemoveFile` corretamente preenchida (o atalho do
  Menu Iniciar exige `RemoveFile`, que o `main.wxs` já inclui; a condição da
  ICE64 oficial — diretório listado na tabela — é satisfeita). Matriz
  empírica de variantes com/sem `RemoveFile`/atalho em 2026-12-18 confirmou
  que a regra é heurística demais para este caso.
- Inspeção do conteúdo sem instalar: `wix msi decompile <msi> -o saida.wxs`
  (tabelas `File`/`Shortcut`/`RemoveFile`/`Directory`).
- Instalação/desinstalação testadas na máquina de dev (ver STATUS.md para a
  data do teste).

## Monitoramento

- Em runtime: a status bar do app reporta presença do dispositivo, erros e
  avisos do filtro UAExt; a detecção do CAPTAIN oficial avisa conflito.
- Diagnóstico de protocolo: `hg23-test` (binário do `hg23-hid`) grava tráfego
  em `docs/runtime/`.
- Sem telemetria externa; nenhum log sai da máquina do usuário.