## Co nowego w 1.1.5

**Szybszy start, szybsze wyszukiwanie i strony, których nie zatrzymują reklamy.** Wygląd, funkcje i ustawienia zostają bez zmian.

- **Szybszy start na Windowsie** – okno Luny pokazuje się o około jedną trzecią szybciej.
- **Szybsze wyszukiwanie** – gdy zaczynasz pisać, Luna z góry łączy się z Twoją wyszukiwarką, więc wyniki otwierają się prędzej. W kartach prywatnych i przy wyłączonych „Podpowiedziach z sieci” tego nie robi.
- **Płynniejsze strony** – reklamy i odtwarzacze z innych witryn działają w osobnych procesach. Zawieszona reklama nie zatrzymuje już strony, na której jest.
- **Bezpieczniej** – ten sam podział oddziela dane strony od wstawionych w nią obcych ramek. Strony nie widzą też wewnętrznego klucza, którym Luna oznacza własne wiadomości.
- **Lżejszy kod** – usunięte nieużywane fragmenty i biblioteki.

Oddzielone ramki potrzebują trochę więcej pamięci: w pomiarze z pięcioma dużymi stronami było to około 90 MB.

**Android:** działa tak samo jak 1.1.4, zmienia się tylko numer wersji.

Na Linuksie i macOS nowa wersja przeszła testy automatyczne, ale nie była jeszcze używana na co dzień. Jeśli coś nie działa, użyj „Zgłoś problem” w menu Pomoc i skróty.

Opisy wcześniejszych wersji są w [starszych wydaniach](https://github.com/z4k0lzakol/Luna/releases).

## Pobierz Lunę

| System | Plik | Jak zainstalować |
|---|---|---|
| **Windows 10 / 11** (zalecane) | [Sklep Microsoft](https://apps.microsoft.com/detail/9N8CKGTBW088) | Wersja podpisana przez Microsoft, bez ostrzeżeń. Nowa wersja pojawia się w Sklepie po sprawdzeniu przez Microsoft. |
| Windows – instalator | `Luna-Windows-Setup.exe` | Uruchom i kliknij „Zainstaluj”. |
| Windows – archiwum | `Luna-Windows.zip` | Rozpakuj (prawy przycisk → Wyodrębnij wszystkie) i uruchom `Luna.exe`. |
| **Android** 7 i nowsze (wersja testowa) | `Luna-Android.apk` | Pobierz na telefonie i otwórz. Android zapyta o zgodę na instalację aplikacji spoza Sklepu Play. |
| **Linux** (x86_64) | `Luna-Linux-x86_64.AppImage` | Nadaj prawo uruchamiania (`chmod +x`) i uruchom dwuklikiem. |
| **macOS** 13 i nowsze (Apple M1 i nowsze) | `Luna-macOS-arm64.dmg` | Przeciągnij Lunę do Aplikacji. Za pierwszym razem: Ustawienia systemowe → Prywatność i ochrona → Otwórz mimo to. |

**Ostrzeżenia Windows.** Pliki z GitHuba nie mają podpisu cyfrowego, więc Windows może pokazać „System Windows ochronił ten komputer” (kliknij „Więcej informacji” → „Uruchom mimo to”), a Inteligentna kontrola aplikacji w Windows 11 może je zablokować. Zainstaluj wtedy wersję ze Sklepu Microsoft.

Luna to projekt jednoosobowy na licencji GNU GPL v3, bez gwarancji – [regulamin](https://z4k0lzakol.github.io/Luna/regulamin.html) · [prywatność](https://z4k0lzakol.github.io/Luna/privacy.html) · [strona Luny](https://z4k0lzakol.github.io/Luna/). Coś nie działa? [Zgłoś to](https://github.com/z4k0lzakol/Luna/issues/new/choose).
