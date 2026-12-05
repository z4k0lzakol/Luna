# Zgłoszenie plików Luny do Microsoftu (Defender i SmartScreen)

Microsoft przyjmuje od twórców oprogramowania pliki do analizy. Analityk sprawdza plik i – jeśli jest czysty – usuwa
ewentualne błędne wykrycie w Defenderze i zapisuje plik jako bezpieczny. To nie jest podpis cyfrowy i nie gwarantuje, że ostrzeżenie
SmartScreen zniknie od razu, ale zapobiega temu, by Defender omyłkowo uznał Lunę za złośliwy program, i pomaga przy przeglądzie
w winget. Zgłoszenie jest bezpłatne; trzeba je zrobić osobno dla każdej wersji, którą chcesz sprawdzić (najlepiej dla każdego wydania).

## Krok po kroku

1. Pobierz pliki z [najnowszego wydania](https://github.com/z4k0lzakol/Luna/releases/latest):
   `Luna-Windows-Setup.exe` i `Luna-Windows.zip`.
2. Wejdź na **https://www.microsoft.com/wdsi/filesubmission** i wybierz **Software developer**
   (zaloguj się kontem Microsoft – tym samym, którego używasz w Partner Center, jeśli to możliwe).
3. Wypełnij formularz:
   - **Produkt Microsoftu (pole w stylu „Select the Microsoft security product”; nazwy pól mogą się nieco różnić):** `Microsoft Defender SmartScreen`
     (osobne zgłoszenie możesz zrobić dla `Microsoft Defender Antivirus (Windows 10/11)`, jeśli Defender coś wykrył).
   - **Company name:** `Luna (open-source project by Kasper Stęclik)`
   - **File:** `Luna-Windows-Setup.exe` (drugie zgłoszenie: `Luna-Windows.zip`).
   - **Should this file be removed from our database at a certain date?** `No`
   - **What do you believe this file is?** `Incorrectly detected as malware/malicious` (gdy jest wykrycie albo blokada SmartScreen)
     lub `Clean` / `I believe this file is clean`, jeśli taka opcja się pojawi.
   - **Detection name:** zostaw puste, chyba że Defender pokazał nazwę zagrożenia – wtedy wpisz ją dokładnie.
   - **Additional information:** wklej tekst poniżej (podmień numer wersji).
4. Wyślij. Na stronie zgłoszenia (i e-mailem) dostaniesz **numer zgłoszenia** – zapisz go. Wynik zwykle przychodzi w ciągu
   kilku dni; status sprawdzisz na tej samej stronie w „Submission history”.
5. Jeśli winget albo ktoś z użytkowników zgłosi wykrycie Defendera, podaj ten numer zgłoszenia.

## Tekst do pola „Additional information”

```text
Luna is a free, open-source web browser (GPL-3.0) built with Python, PyQt6 and Qt WebEngine (Chromium).
Source code: https://github.com/z4k0lzakol/Luna
Website and privacy policy: https://z4k0lzakol.github.io/Luna/ , https://z4k0lzakol.github.io/Luna/privacy.html

This file is the official Windows release of Luna, version 1.0.18, built automatically from the public source code by
GitHub Actions (.github/workflows/release.yml) and published at:
https://github.com/z4k0lzakol/Luna/releases/tag/v1.0.18
SHA-256 checksums of all release files are published with the release (SHA256SUMS.txt).

The installer is made with Inno Setup and installs per user without administrator rights. The executable is packaged with
PyInstaller and is not digitally signed yet (signing is planned; the Microsoft Store version is in certification).
Users see a SmartScreen warning when downloading it. Please analyse the file and, if it is clean, mark it as safe.
Thank you.
```

## Sumy SHA-256 wersji 1.0.18 (do sprawdzenia, że wysyłasz właściwy plik)

```text
83f58646b1a8a51565bdc76908838725292f67dfc1d869cec02c755a6bfe8db6  Luna-Windows-Setup.exe
3f0fd807b97a922ad6bf887e847236e8e0452999e08030e849f3af2570f4808a  Luna-Windows.zip
```

W PowerShellu: `Get-FileHash .\Luna-Windows-Setup.exe` – wynik musi być taki sam (wielkość liter nie ma znaczenia).
Sumy kolejnych wersji są w pliku `SHA256SUMS.txt` każdego wydania.
