# Luna w Rust

Luna na komputer (Windows, Linux i macOS), napisana w Rust. Używa silnika stron Qt WebEngine i tych samych plików danych co dawna wersja w Pythonie (`luna.py`), która została w repozytorium, ale nie jest rozwijana.

## Budowanie (Windows)

Potrzebne są: Rust (rustup), Visual Studio Build Tools z C++ oraz Qt 6.11.3 `msvc2022_64` z modułami WebEngine, Multimedia, WebChannel i Positioning. Ścieżkę Qt podaje zmienna `QT_DIR` (domyślnie `C:\Qt\6.11.3\msvc2022_64`), a jej podfolder `bin` musi być w `PATH`.

```
cargo build --release
```

Gotowy folder z Qt robi `packaging/zbuduj_rust.ps1`. Na Linuksie i macOS: `packaging/zbuduj_linux.sh` i `packaging/zbuduj_mac.sh`; Qt pobierze `packaging/pobierz_qt.py`.

## Układ

| Folder | Zawartość |
|---|---|
| `qt` | połączenie z Qt; `gen.py` tworzy je z listy klas używanych przez Lunę |
| `core` | wspólne dane, obiekty i sygnały |
| `base` | ścieżki, ustawienia, magazyn danych; `teksty.py` przepisuje stałe z `luna.py` |
| `ui` | ikony, style, animacje, okna bazowe |
| `secure` | hasła, szyfrowanie, połączone urządzenia |
| `adblock` | blokada reklam |
| `services` | aktualizacje, synchronizacja, połączone urządzenia |
| `page` | strony: profile silnika, pobieranie, uprawnienia, wypełnianie pól |
| `widgets` | widgety paneli bocznych |
| `home` | ekran główny, podpowiedzi, paleta poleceń |
| `tabs` | karty, podział ekranu, asystent |
| `dialogs` | ustawienia i pozostałe okna |
| `luna` | okno przeglądarki i start programu |
| `budowa` | wspólna konfiguracja budowania z Qt |

Autor: Kasper Stęclik. Licencja: GPL-3.0.
