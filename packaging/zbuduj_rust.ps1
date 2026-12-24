# Gotowy folder Luny (Rust) dla Windows: program, Qt i biblioteki Visual C++.
#   powershell -ExecutionPolicy Bypass -File packaging\zbuduj_rust.ps1 [-Cel dist\Luna]
# Z tego folderu powstaja: instalator (luna.iss), archiwum .zip i pakiet dla Sklepu (msix\build_msix.py).
param([string]$Cel = "", [string]$Qt = $(if ($env:QT_DIR) { $env:QT_DIR } else { "C:\Qt\6.11.3\msvc2022_64" }), [string]$Budowa = "")
$ErrorActionPreference = "Stop"
$repo = Split-Path $PSScriptRoot -Parent
if (-not $Cel) { $Cel = Join-Path $repo "dist\Luna" }
if (-not $Budowa) { $Budowa = Join-Path $repo "rust\target\wydanie" }
if (Test-Path $Cel) { throw "Folder $Cel juz istnieje - usun go albo podaj inny (-Cel)" }   # nic nie kasujemy sami
$cargo = Get-Command cargo -ErrorAction SilentlyContinue; $cargo = if ($cargo) { $cargo.Source } else { "$env:USERPROFILE\.cargo\bin\cargo.exe" }

# LUNA_WYDANIE wylacza tryb probny: ta Luna aktualizuje sie, instaluje i moze byc domyslna przegladarka
$env:LUNA_WYDANIE = "1"; $env:QT_DIR = $Qt; $env:CARGO_TARGET_DIR = $Budowa; $env:PATH = "$Qt\bin;$env:PATH"
$stary = $ErrorActionPreference; $ErrorActionPreference = "Continue"   # cargo pisze postep na stderr
& $cargo build --release --locked --manifest-path (Join-Path $repo "rust\Cargo.toml") -p luna --bin luna
$kod = $LASTEXITCODE; $ErrorActionPreference = $stary; if ($kod -ne 0) { throw "Kompilacja nie powiodla sie ($kod)" }

New-Item -ItemType Directory $Cel | Out-Null
Copy-Item "$Budowa\release\luna.exe" "$Cel\Luna.exe"
& "$Qt\bin\windeployqt.exe" --release --no-compiler-runtime --no-system-d3d-compiler --no-opengl-sw --skip-plugin-types qmltooling,generic --translations pl,en "$Cel\Luna.exe" | Out-Null
if ($LASTEXITCODE -ne 0) { throw "windeployqt nie powiodl sie ($LASTEXITCODE)" }

# Visual C++ obok programu: bez tego Luna nie ruszy na Windows bez pakietu redystrybucyjnego
$vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
$vs = & $vswhere -latest -products * -property installationPath
$crt = Get-ChildItem "$vs\VC\Redist\MSVC\*\x64\Microsoft.VC*.CRT" -Directory | Sort-Object FullName | Select-Object -Last 1
if (-not $crt) { throw "Brak bibliotek Visual C++ do dolaczenia" }
Copy-Item "$($crt.FullName)\*.dll" $Cel
Copy-Item (Join-Path $repo "LICENSE") "$Cel\LICENSE.txt"

# Licencje bibliotek Rust: MIT, BSD i podobne wymagaja dolaczenia ich tresci do programu
$stary = $ErrorActionPreference; $ErrorActionPreference = "Continue"; [Console]::OutputEncoding = [Text.Encoding]::UTF8
$meta = (& $cargo metadata --format-version 1 --locked --filter-platform x86_64-pc-windows-msvc --manifest-path (Join-Path $repo "rust\Cargo.toml") 2>$null) -join "" | ConvertFrom-Json
$ErrorActionPreference = $stary
$t = New-Object Text.StringBuilder; $ile = 0
foreach ($p in ($meta.packages | Where-Object { $_.source } | Sort-Object name, version)) {
    $ile++; [void]$t.AppendLine("=" * 78).AppendLine("$($p.name) $($p.version) - $($p.license)").AppendLine("$($p.repository)").AppendLine()
    Get-ChildItem (Split-Path $p.manifest_path) -File | Where-Object { $_.Name -match '^(LICEN[CS]E|COPYING|COPYRIGHT|NOTICE)' } | ForEach-Object { [void]$t.AppendLine([IO.File]::ReadAllText($_.FullName)).AppendLine() }
}
if ($ile -lt 20) { throw "Nie udalo sie zebrac licencji bibliotek ($ile)" }
[IO.File]::WriteAllText("$Cel\LICENCJE-SKLADNIKOW.txt", $t.ToString())

foreach ($p in "Qt6WebEngineCore.dll", "QtWebEngineProcess.exe", "platforms\qwindows.dll", "resources\icudtl.dat", "tls\qschannelbackend.dll", "position\qtposition_winrt.dll", "vcruntime140.dll", "msvcp140.dll") { if (-not (Test-Path "$Cel\$p")) { throw "W gotowym folderze brakuje $p" } }
$mb = [math]::Round((Get-ChildItem $Cel -Recurse -File | Measure-Object Length -Sum).Sum / 1MB)
Write-Host "Gotowe: $Cel ($mb MB), wersja $((Get-Item "$Cel\Luna.exe").VersionInfo.FileVersion)"
