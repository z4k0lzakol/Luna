# Luna w Rust

Druga wersja Luny na komputer, pisana w Rust. Używa tego samego silnika stron (Qt WebEngine), tego samego wyglądu i tych samych plików danych co wersja w Pythonie (`luna.py`), która zostaje bez zmian.

**Stan: w budowie.** Do codziennego używania jest nadal wersja z wydań.

## Budowanie (Windows)

Potrzebne są: Rust (rustup), Visual Studio Build Tools z C++ oraz Qt 6.11.3 `msvc2022_64` z modułami WebEngine, Multimedia, WebChannel i Positioning. Ścieżkę Qt podaje zmienna `QT_DIR` (domyślnie `C:\Qt\6.11.3\msvc2022_64`), a jej podfolder `bin` musi być w `PATH`.

```
cargo build --release
```

## Układ

| Folder | Zawartość |
|---|---|
| `qt` | połączenie z Qt; `gen.py` tworzy je z listy klas używanych przez Lunę |
| `core` | wspólne dane, obiekty i sygnały |
| `base` | ścieżki, ustawienia, magazyn danych; `teksty.py` przepisuje stałe z `luna.py` |
| `ui` | ikony, style, animacje, okna bazowe |
| `secure` | hasła, szyfrowanie, połączone urządzenia |
| `adblock` | blokada reklam |
| `luna` | program |

Autor: Kasper Stęclik. Licencja: GPL-3.0.
