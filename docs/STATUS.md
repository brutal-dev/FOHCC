# Status — FOHCC (Fantech Octane HG23 Control Center)

## Etapa atual
- Etapa: 8 — DevOps | Fatia: correção do "Iniciar com o sistema" + release 1.2.1

## Aprovado
- Etapa 8 (2026-12-18): pacote per-user `installer/FOHCC-*-x64.msi` via `packaging/build-msi.ps1` (WiX 6.0.2, escopo per-user); ciclo instalado → verificado → desinstalado.
- Ajuste da UI do instalador (2026-12-20): causa raiz do hang "fica em installing" confirmada por log verbose + docs FireGiant — linha `Show` sobre diálogo modal torna o ProgressDlg "ação" bloqueante e o cliente espera o fechamento (deadlock antes do `ExecuteAction`); correção pelo padrão documentado (ProgressDlg modeless + navegação `NewDialog` + diálogos de saída via `OnExit`). Teste interativo passou (Welcome → Progress → Finish, exit 0). Usuário confirmou o ícone na Área de Trabalho.
- Atalho da Área de Trabalho (pedido do usuário, 2026-12-20): componente `DesktopShortcut` sob `StandardDirectory DesktopFolder` (WiX v6 depreca `DirectoryRef` para diretórios padrão — WIX5436) com `RemoveFile`; criação e remoção verificadas no ciclo instalar/desinstalar.
- Upgrade 1.1.5 → 1.2.0 (2026-12-20): `MajorUpgrade` casou por `UpgradeCode` (ProductCodes diferentes entre builds) e removeu o produto antigo; máquina ficou com produto único 1.2.0.0, hash do exe = hash do build.
- Versão 1.2.0: `Cargo.toml` raiz (`[workspace.package]`) + README (changelog v1.2 + header de Features); app herda via `version.workspace = true` e exibe via `env!("CARGO_PKG_VERSION")`.
- Release v1.2.0 publicada no GitHub Releases (2026-12-20, a pedido do usuário): tag `v1.2.0` em `fbc8809` + asset `FOHCC-1.2.0-x64.msi`; notas no padrão das releases anteriores.
- Correção do "Iniciar com o sistema" (2026-12-28, bug reportado pelo usuário): a constante `HKEY_CURRENT_USER` em `autorun.rs` estava off-by-one — `-2147483648` (`0x80000000`, HKEY_CLASSES_ROOT) em vez de `-2147483647` (`0x80000001`) — `RegOpenKeyExW` sempre falhava (rc=2) e a entrada `Run` nunca era gravada; o switch permanecia ligado via `config.json`, mas o app não aparecia nas opções de inicialização do Windows nem iniciava com o sistema. Correção: constante certa + terminador NUL no `REG_SZ` + reaplicação da entrada no init (self-heal para configs afetadas). Verificação empírica: handle antigo rc=2 vs novo rc=0; ciclo escrita/leitura/apagamento com valor scratch passou; 9/9 testes. Commit `8028fb6`.
- Versão 1.2.1 (2026-12-28, a pedido do usuário): bump do `Cargo.toml` raiz + `Cargo.lock`; MSI `installer/FOHCC-1.2.1-x64.msi` rebuildado e validado; ciclo na máquina de dev: desinstalação do 1.2.0 (`msiexec /x`, exit 0 — registro, diretório e atalhos removidos) → instalação do 1.2.1 (`msiexec /i`, exit 0 — hash do exe = hash do build, atalhos recriados, produto único 1.2.1.0 com ProductCode novo `{040D8B13-…}`); entrada `Run` de HKCU preservada (o MSI não a gerencia) — app inicia com o sistema no boot.
- Release v1.2.1 publicada no GitHub Releases (2026-12-28, a pedido do usuário): tag `v1.2.1` em `203313f` + asset `FOHCC-1.2.1-x64.msi`; notas no padrão das releases anteriores (Highlights/Package/Note).

## Pendências
- Nenhuma bloqueante. Opcional / observações:
  - `ProductCode` automático do WiX muda a cada build (reafirmado no 1.2.1); reinstalar build diferente da mesma versão registra segundo produto (side-by-side). Upgrades de versão funcionam via `UpgradeCode`. Opcional: fixar `ProductCode` em `main.wxs` (decisão de design).
  - Caminho Cancel do assistente não testado interativamente (botão Cancel do Welcome usa `EndDialog "Exit"`, valor não verificado).
  - Portable zip v1.2.1 não gerado; README ainda referencia o zip v1.1.5 (release passada, ainda válida).
  - Docs do repositório são mais leves que o set SDLC padrão (não existem `03-arquitetura.md`/`06-testes.md`/`07-seguranca.md`); etapas anteriores foram aprovadas nesse formato — registrado, não reaberto.

## Próximo passo
- Nenhum: sessão encerrada com aprovação (release v1.2.1 publicada, push feito). Pedido futuro entra como ajuste da etapa afetada.
