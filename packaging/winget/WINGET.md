# Luna w winget

[winget](https://learn.microsoft.com/windows/package-manager/) to menedżer pakietów wbudowany w Windows 10 i 11.
Po dodaniu Luny do oficjalnego repozytorium [microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs) instaluje się ją poleceniem:

```powershell
winget install z4k0lzakol.Luna
```

a aktualizuje przez `winget upgrade z4k0lzakol.Luna` (albo `winget upgrade --all`). winget pobiera instalator sam, bez znacznika
„pobrane z internetu”, więc SmartScreen nie pokazuje ostrzeżenia. Inteligentna kontrola aplikacji (Windows 11) nadal blokuje
programy bez podpisu – na to pomoże dopiero wersja ze Sklepu Microsoft albo podpis cyfrowy.

## Pierwsze zgłoszenie (raz)

Manifest dla wersji 1.0.18 jest w [`manifests/z/z4k0lzakol/Luna/1.0.18/`](manifests/z/z4k0lzakol/Luna/1.0.18/) i przechodzi
`winget validate`. Trzeba go wysłać jako pull request do microsoft/winget-pkgs (z konta właściciela Luny):

1. Fork [microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs) na swoje konto.
2. Skopiuj folder `manifests/z/z4k0lzakol/Luna/1.0.18/` w to samo miejsce w forku i otwórz pull request do `microsoft/winget-pkgs`
   (tytuł: `New package: z4k0lzakol.Luna version 1.0.18`).
3. Przy pierwszym pull requeście bot poprosi o akceptację umowy CLA (komentarz `@microsoft-github-policy-service agree`).
4. Automat sprawdza manifest, pobiera instalator i skanuje go, potem pull request przegląda moderator – zwykle od kilku dni
   do dwóch tygodni. Jeśli instalator dostanie etykietę z ostrzeżeniem Defendera, zgłoś plik do Microsoftu
   (patrz [`../ZGLOSZENIE-MICROSOFT.md`](../ZGLOSZENIE-MICROSOFT.md)) i podaj numer zgłoszenia w pull requeście.

Jeśli w międzyczasie wyjdzie nowsza wersja Luny, zmień w manifeście wersję, `InstallerUrl`, `InstallerSha256` (z `SHA256SUMS.txt`
wydania) i `ReleaseDate`, a potem sprawdź: `winget validate --manifest <folder>`.

## Kolejne wersje (automatycznie)

Gdy Luna jest już w winget, każde wydanie może zgłaszać się samo – zadanie „Zgłoszenie do winget” w
[`.github/workflows/release.yml`](../../.github/workflows/release.yml) używa
[wingetcreate](https://github.com/microsoft/winget-create). Wystarczy dodać w ustawieniach repozytorium
(Settings → Secrets and variables → Actions) sekret **`WINGET_TOKEN`**: klasyczny token GitHuba
(Settings → Developer settings → Personal access tokens → Tokens (classic)) z uprawnieniem `public_repo`.
Bez tego sekretu zadanie tylko wypisuje informację i niczego nie wysyła.
