## Co nowego w 1.1.1

**Nowa Luna także na Linuksie.** Wersja napisana w języku Rust, dotąd tylko dla Windows, zastępuje tam wersję 1.0.20. Karty, hasła, zakładki i ustawienia zostają.

- **Nowszy silnik stron** – Qt WebEngine 6.11.3 z poprawkami bezpieczeństwa Chromium do wersji 155.
- **Zgłoś problem** w menu Pomoc – Luna przygotowuje zgłoszenie z opisem i końcówką dziennika błędów, bez adresów stron i danych osobowych. Najpierw je sprawdzasz, a wysyłasz dopiero sam na GitHubie.
- **Mniej pamięci na słabszych komputerach** – na Windows z 8 GB pamięci lub mniej Luna po uruchomieniu zajmuje ok. 85 MB mniej.

Na Linuksie nowa wersja przeszła testy automatyczne, ale nie była jeszcze używana na co dzień. Jeśli coś nie działa, użyj „Zgłoś problem”.

**macOS:** na razie zostaje [wersja 1.0.20](https://github.com/z4k0lzakol/Luna/releases/tag/v1.0.20) – działa dalej, ale nie dostaje aktualizacji, także poprawek bezpieczeństwa.

Opisy wcześniejszych wersji są w [starszych wydaniach](https://github.com/z4k0lzakol/Luna/releases).

## Pobierz Lunę

| System | Plik | Jak zainstalować |
|---|---|---|
| **Windows 10 / 11** (zalecane) | [Sklep Microsoft](https://apps.microsoft.com/detail/9N8CKGTBW088) | Wersja podpisana przez Microsoft, bez ostrzeżeń. Nowa wersja pojawia się w Sklepie po sprawdzeniu przez Microsoft. |
| Windows – instalator | `Luna-Windows-Setup.exe` | Uruchom i kliknij „Zainstaluj”. |
| Windows – archiwum | `Luna-Windows.zip` | Rozpakuj (prawy przycisk → Wyodrębnij wszystkie) i uruchom `Luna.exe`. |
| **Android** 7 i nowsze (wersja testowa) | `Luna-Android.apk` | Pobierz na telefonie i otwórz. Android zapyta o zgodę na instalację aplikacji spoza Sklepu Play. |
| **Linux** (x86_64) | `Luna-Linux-x86_64.AppImage` | Nadaj prawo uruchamiania (`chmod +x`) i uruchom dwuklikiem. |
| **macOS** (Apple M1 i nowsze) – wersja 1.0.20 | [`Luna-macOS-arm64.dmg`](https://github.com/z4k0lzakol/Luna/releases/download/v1.0.20/Luna-macOS-arm64.dmg) | Przeciągnij Lunę do Aplikacji. Za pierwszym razem: Ustawienia systemowe → Prywatność i ochrona → Otwórz mimo to. |

**Ostrzeżenia Windows.** Pliki z GitHuba nie mają podpisu cyfrowego, więc Windows może pokazać „System Windows ochronił ten komputer” (kliknij „Więcej informacji” → „Uruchom mimo to”), a Inteligentna kontrola aplikacji w Windows 11 może je zablokować. Zainstaluj wtedy wersję ze Sklepu Microsoft.

Luna to projekt jednoosobowy na licencji GNU GPL v3, bez gwarancji – [regulamin](https://z4k0lzakol.github.io/Luna/regulamin.html) · [prywatność](https://z4k0lzakol.github.io/Luna/privacy.html) · [strona Luny](https://z4k0lzakol.github.io/Luna/). Coś nie działa? [Zgłoś to](https://github.com/z4k0lzakol/Luna/issues/new/choose).
