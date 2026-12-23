## Co nowego w 1.1.0

**Luna na Windows napisana od nowa w języku Rust.** Ten sam wygląd i te same funkcje, ale szybszy start i płynniejsze działanie. Aktualizacja zachowuje karty, hasła, zakładki, ustawienia i zalogowania.

**Komputer:**

- **Pęk kluczy** – Luna pyta, czy zapisać hasło, kartę płatniczą, adres albo formularz, a potem pomaga je wypełnić. Zapisane dane obejrzysz i usuniesz w jednym miejscu. Kodu CVC Luna nie zapisuje.
- **Równe, czytelne okna** – ustawienia z wyszukiwarką, historia, pobrane i pozostałe okna w jednym układzie. Łagodne animacje okien wyłączysz osobnym przełącznikiem.
- **Pobieranie w menu Luny** – postęp, prędkość i pozostały czas.
- **Płynniejsze przejścia** między kartami, ekranem głównym i panelami bocznymi.
- **Więcej prywatności** – tekst wpisywany w karcie prywatnej nie jest wysyłany do wyszukiwarki po podpowiedzi, a skopiowane hasło znika ze schowka po 5 minutach.
- **Logo Luny** na stronach, które nie mają własnej ikony.

**Telefon i tablet:**

- W karcie prywatnej wpisywany tekst nie jest wysyłany po podpowiedzi.
- Logo Luny na stronach bez własnej ikony.

**Linux i macOS:** nowa Luna działa na razie tylko na Windows. Na tych systemach zostaje [wersja 1.0.20](https://github.com/z4k0lzakol/Luna/releases/tag/v1.0.20) – działa dalej i można ją pobrać, ale nie dostaje już aktualizacji, także poprawek bezpieczeństwa.

Opisy wcześniejszych wersji są w [starszych wydaniach](https://github.com/z4k0lzakol/Luna/releases).

## Pobierz Lunę

| System | Plik | Jak zainstalować |
|---|---|---|
| **Windows 10 / 11** (zalecane) | [Sklep Microsoft](https://apps.microsoft.com/detail/9N8CKGTBW088) | Wersja podpisana przez Microsoft, bez ostrzeżeń. Nowa wersja pojawia się w Sklepie po sprawdzeniu przez Microsoft. |
| Windows – instalator | `Luna-Windows-Setup.exe` | Uruchom i kliknij „Zainstaluj”. |
| Windows – archiwum | `Luna-Windows.zip` | Rozpakuj (prawy przycisk → Wyodrębnij wszystkie) i uruchom `Luna.exe`. |
| **Android** 7 i nowsze (wersja testowa) | `Luna-Android.apk` | Pobierz na telefonie i otwórz. Android zapyta o zgodę na instalację aplikacji spoza Sklepu Play. |
| **Linux** (x86_64) – wersja 1.0.20 | [`Luna-Linux-x86_64.AppImage`](https://github.com/z4k0lzakol/Luna/releases/download/v1.0.20/Luna-Linux-x86_64.AppImage) | Nadaj prawo uruchamiania (`chmod +x`) i uruchom dwuklikiem. |
| **macOS** (Apple M1 i nowsze) – wersja 1.0.20 | [`Luna-macOS-arm64.dmg`](https://github.com/z4k0lzakol/Luna/releases/download/v1.0.20/Luna-macOS-arm64.dmg) | Przeciągnij Lunę do Aplikacji. Za pierwszym razem: Ustawienia systemowe → Prywatność i ochrona → Otwórz mimo to. |

**Ostrzeżenia Windows.** Pliki z GitHuba nie mają podpisu cyfrowego, więc Windows może pokazać „System Windows ochronił ten komputer” (kliknij „Więcej informacji” → „Uruchom mimo to”), a Inteligentna kontrola aplikacji w Windows 11 może je zablokować. Zainstaluj wtedy wersję ze Sklepu Microsoft.

Luna to projekt jednoosobowy na licencji GNU GPL v3, bez gwarancji – [regulamin](https://z4k0lzakol.github.io/Luna/regulamin.html) · [prywatność](https://z4k0lzakol.github.io/Luna/privacy.html) · [strona Luny](https://z4k0lzakol.github.io/Luna/). Coś nie działa? [Zgłoś to](https://github.com/z4k0lzakol/Luna/issues/new/choose).
