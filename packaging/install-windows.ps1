# Instalacja Luny na Windows jednym poleceniem w PowerShellu:
#   irm https://raw.githubusercontent.com/z4k0lzakol/Luna/main/packaging/install-windows.ps1 | iex
#
# Co robi: pobiera najnowszy instalator Luny z wydań na GitHubie, sprawdza jego sumę SHA-256 z pliku SHA256SUMS.txt
# tego samego wydania i instaluje Lunę dla bieżącego użytkownika (bez uprawnień administratora), a potem ją uruchamia.
# Plik pobrany przez PowerShell nie dostaje znacznika „pobrane z internetu”, więc SmartScreen nie pokazuje ostrzeżenia.
# Skrypt niczego poza instalacją Luny nie zmienia w systemie. Inteligentna kontrola aplikacji (Windows 11), jeśli jest
# włączona, nadal blokuje programy bez podpisu – wtedy zainstaluj Lunę ze Sklepu Microsoft.
#
# LUNA_INSTALL_DRYRUN=1 – tylko pobiera i sprawdza plik, bez instalacji (do testów).

& {
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue'   # pasek postępu w PowerShellu 5.1 wielokrotnie spowalnia pobieranie
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

    $base = 'https://github.com/z4k0lzakol/Luna/releases/latest/download'
    $name = 'Luna-Windows-Setup.exe'

    if (-not [Environment]::Is64BitOperatingSystem) {
        Write-Host 'Luna działa na 64-bitowym Windows 10 i 11. Ten system jest 32-bitowy.' -ForegroundColor Red
        return
    }

    $dir = Join-Path ([IO.Path]::GetTempPath()) ('luna-' + [Guid]::NewGuid().ToString('N').Substring(0, 8))
    New-Item -ItemType Directory -Path $dir | Out-Null
    try {
        Write-Host 'Sprawdzam najnowszą wersję Luny…'
        $sums = (Invoke-WebRequest -UseBasicParsing "$base/SHA256SUMS.txt").Content
        if ($sums -is [byte[]]) { $sums = [Text.Encoding]::ASCII.GetString($sums) }
        $line = ($sums -split "`n") | Where-Object { $_ -match "\s\*?$([regex]::Escape($name))\s*$" } | Select-Object -First 1
        if (-not $line) { throw "W SHA256SUMS.txt brak sumy dla $name." }
        $expected = ($line.Trim() -split '\s+')[0].ToLower()

        $setup = Join-Path $dir $name
        Write-Host 'Pobieram instalator (ok. 120 MB)…'
        Invoke-WebRequest -UseBasicParsing "$base/$name" -OutFile $setup

        $actual = (Get-FileHash $setup -Algorithm SHA256).Hash.ToLower()
        if ($actual -ne $expected) {
            throw "Suma SHA-256 pobranego pliku się nie zgadza (oczekiwana $expected, jest $actual). Instalacja przerwana."
        }
        Write-Host 'Suma SHA-256 zgodna z wydaniem.' -ForegroundColor Green

        if ($env:LUNA_INSTALL_DRYRUN -eq '1') { Write-Host 'Tryb próbny – bez instalacji.'; return }

        Write-Host 'Instaluję Lunę…'
        $p = Start-Process $setup -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/CURRENTUSER', '/SP-' -Wait -PassThru
        if ($p.ExitCode -ne 0) { throw "Instalator zakończył się kodem $($p.ExitCode)." }

        $exe = Join-Path $env:LOCALAPPDATA 'Programs\Luna\Luna.exe'
        if (-not (Test-Path $exe)) { throw "Nie znalazłem zainstalowanej Luny w $exe." }
        Write-Host 'Gotowe – Luna jest w menu Start. Uruchamiam…' -ForegroundColor Green
        Start-Process $exe
    }
    catch {
        Write-Host "Nie udało się zainstalować Luny: $($_.Exception.Message)" -ForegroundColor Red
        Write-Host 'Możesz też pobrać instalator ze strony: https://z4k0lzakol.github.io/Luna/#uruchom'
    }
    finally {
        Remove-Item $dir -Recurse -Force -ErrorAction SilentlyContinue
    }
}
