# Luna w Rust na osobnym, pustym profilu (nie rusza zainstalowanej Luny ani jej danych).
#   powershell -ExecutionPolicy Bypass -File rust\luna\uruchom.ps1 [-Dom KATALOG] [adres albo --luna-private …]
param([string]$Dom = "$env:LOCALAPPDATA\Luna-Rust-proba", [string]$Folder = "gotowe", [Parameter(ValueFromRemainingArguments = $true)][string[]]$Reszta)
$exe = Join-Path $PSScriptRoot "..\target\luna\$Folder\luna.exe"
if (-not (Test-Path $exe)) { throw "Brak $exe - zbuduj: cargo build -p luna --release (CARGO_TARGET_DIR=rust\target\luna), skopiuj luna.exe do target\luna\gotowe i uruchom na nim windeployqt" }
foreach ($d in "AppData\Local", "AppData\Roaming", "Downloads", "Pictures", "Documents") { New-Item -ItemType Directory -Force (Join-Path $Dom $d) | Out-Null }
$czcionki = Join-Path $env:USERPROFILE ".luna_fonty"   # tylko czcionki, zeby nie pobierac ich drugi raz
if ((Test-Path $czcionki) -and -not (Test-Path "$Dom\.luna_fonty")) { Copy-Item -Recurse $czcionki "$Dom\.luna_fonty" }
$env:USERPROFILE = $Dom; $env:HOME = $Dom; $env:LOCALAPPDATA = "$Dom\AppData\Local"; $env:APPDATA = "$Dom\AppData\Roaming"
if ($Reszta) { Start-Process $exe -ArgumentList $Reszta -PassThru } else { Start-Process $exe -PassThru }
