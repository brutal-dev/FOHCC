<#
  Gera o pacote .msi do FOHCC a partir do repositorio (etapa 8 - DevOps).

  Resolve o WiX v7 sem exigir elevacao: usa o `wix` do PATH se existir;
  senao mantem um cache em %LOCALAPPDATA%\fohcc-tools baixando o nupkg
  pinado (6.0.2) da NuGet e executando `wix.dll` via host .NET presente
  (runtime 8.x ja presente na maquina). Depois compila o exe release e
  roda `wix build`.

  Uso:  packaging\build-msi.ps1 [-SkipBuild]
  Saida: installer\FOHCC-<versao>-x64.msi
#>
param([switch]$SkipBuild)
$ErrorActionPreference = 'Stop'

$repo = Split-Path -Parent $PSScriptRoot

# ---- WiX (PATH ou cache local, sem elevacao) --------------------------------
# Pin 6.0.2: a linha do PATH pode existir em outras maquinas; o cache local
# serve quando nao ha instalacao. A v7 do WiX exige aceite da EULA OSMF
# (decisao legal do usuario) — nao foi escolhida nesta maquina.
$WixVersion = '6.0.2'
$WixUpgradeCode = '583F87ED-8946-4888-AABB-CBB5C04B63F4'

function Resolve-WixDll {
    param([string]$Cache)
    Get-ChildItem (Join-Path $Cache 'tools') -Recurse -Filter 'wix.dll' -ErrorAction SilentlyContinue |
        Select-Object -First 1 -ExpandProperty FullName
}

$wixCmd = Get-Command wix -ErrorAction SilentlyContinue
$wixCache = Join-Path $env:LOCALAPPDATA "fohcc-tools\wix-$WixVersion"
$wixDll = Resolve-WixDll $wixCache
if (-not $wixCmd -and -not $wixDll) {
    Write-Host "[wix] baixando nupkg $WixVersion para o cache do usuario..."
    $zip = Join-Path $env:TEMP "wix.$WixVersion.zip"
    Invoke-WebRequest -Uri "https://api.nuget.org/v3-flatcontainer/wix/$WixVersion/wix.$WixVersion.nupkg" -OutFile $zip -UseBasicParsing -TimeoutSec 300
    if (Test-Path $wixCache) { Remove-Item $wixCache -Recurse -Force }
    New-Item -ItemType Directory -Force -Path $wixCache | Out-Null
    Expand-Archive -Path $zip -DestinationPath $wixCache -Force
    Remove-Item $zip -Force
    $wixDll = Resolve-WixDll $wixCache
}
if (-not $wixCmd -and -not $wixDll) { throw 'wix nao disponivel (PATH nem cache)' }

function Invoke-Wix {
    param([string[]]$WixArgs)
    if ($wixCmd) { & wix @WixArgs } else { & dotnet $wixDll @WixArgs }
    if ($LASTEXITCODE -ne 0) { throw "wix falhou (exit $LASTEXITCODE)" }
}

# ---- Versao a partir do manifest do workspace (root Cargo.toml) -------------
$rootManifest = Get-Content (Join-Path $repo 'Cargo.toml') -Raw
$version = [regex]::Match($rootManifest, 'version\s*=\s*"([^"]+)"').Groups[1].Value
if (-not $version) { throw 'versao nao encontrada no Cargo.toml raiz' }
$msiVersion = "$version.0"

# ---- Build release do app ---------------------------------------------------
if (-not $SkipBuild) {
    Write-Host '[cargo] build --release (hg23-app)...'
    cargo build --release -p hg23-app --manifest-path (Join-Path $repo 'Cargo.toml')
    if ($LASTEXITCODE -ne 0) { throw 'cargo build --release falhou' }
}

# ---- wix build --------------------------------------------------------------
$exe = Join-Path $repo 'target\release\hg23-app.exe'
if (-not (Test-Path $exe)) { throw "exe nao encontrado: $exe" }
$outDir = Join-Path $repo 'installer'
New-Item -ItemType Directory -Force -Path $outDir | Out-Null
$msi = Join-Path $outDir "FOHCC-$version-x64.msi"

Invoke-Wix @(
    'build',
    (Join-Path $PSScriptRoot 'main.wxs'),
    '-arch', 'x64',
    '-o', $msi,
    '-d', "ProductVersion=$msiVersion",
    '-d', "UpgradeCode=$WixUpgradeCode",
    '-d', "AppExePath=$exe",
    '-d', "RepoRoot=$repo"
)

# ---- Validacao do pacote ----------------------------------------------------
# ICE64 suprimido: o validador do WiX v6 sinaliza qualquer diretório de
# perfil de usuário com componente, mesmo quando o diretório está listado na
# tabela RemoveFile (condição da ICE64 oficial é satisfeita; verificado por
# matriz empírica em 2026-12-18).
# ICE20 suprimido (só o item do Error dialog): o schema v6 do Dialog não
# expõe a coluna Attributes, logo o style bit msidbDialogAttributesError não
# pode ser escrito; o FatalError cumpre todo o resto da ICE20 (ErrorText
# primeiro + 7 botões A/C/I/N/O/R/Y). Em erro fatal o MSI loga sem dialog
# dedicado — limitação documentada em docs/08-deploy.md.
Invoke-Wix @('msi', 'validate', '-sice', 'ICE64', '-sice', 'ICE20', $msi)

Write-Host "[ok] pacote gerado e validado: $msi ($([math]::Round((Get-Item $msi).Length / 1KB)) KB)"