# Luna w sklepach z aplikacjami – instrukcja

Opisy, ikona, grafika i zrzuty ekranu są gotowe w `mobile/fastlane/metadata/android/` (polski `pl-PL` i angielski `en-US`)
w układzie fastlane, który czytają F-Droid i narzędzia Google Play. Samo zgłoszenie wymaga Twoich kont – Luna niczego nie
wysyła sama.

Co jest w katalogu:

| Plik | Do czego | Limit |
|---|---|---|
| `title.txt` | nazwa w sklepie | 30 znaków |
| `short_description.txt` | krótki opis | 80 znaków |
| `full_description.txt` | pełny opis | 4000 znaków |
| `changelogs/default.txt` | „Co nowego” (F-Droid: `changelogs/<versionCode>.txt`, np. `1000018.txt` dla 1.0.18) | 500 znaków |
| `images/icon.png` | ikona 512 × 512 | – |
| `images/featureGraphic.png` | baner 1024 × 500 (Google Play) | – |
| `images/phoneScreenshots/` | zrzuty ekranu telefonu | 2–8 |

Numer kompilacji Androida liczy CI z wersji w `luna.py`: 1.0.18 → `1000018`.

## F-Droid (bezpłatnie)

1. **Przeszkoda do usunięcia przed zgłoszeniem:** skanowanie kodu QR przy parowaniu urządzeń używa `mobile_scanner`,
   a ten na Androidzie dołącza Google ML Kit (niewolna biblioteka). F-Droid takiej aplikacji nie przyjmie.
   Do wyboru: wersja bez skanera dla F-Droid (parowanie przez wpisanie kodu) albo skaner na wolnej bibliotece (ZXing).
   To osobna zmiana w kodzie – do decyzji.
2. Konto na gitlab.com, fork repozytorium `fdroid/fdroiddata`.
3. Plik `metadata/io.github.z4k0lzakol.luna.yml` – przepis kompilacji z tego repozytorium (podkatalog `mobile`,
   Flutter z `srclibs`, wersja z tagu `v*`). F-Droid podpisuje APK własnym kluczem, więc wersja z F-Droid nie
   zaktualizuje się z APK z GitHuba (i odwrotnie) – warto to napisać w opisie.
4. Merge request do `fdroiddata`; opis, ikona i zrzuty F-Droid weźmie stąd automatycznie.
5. Wbudowane aktualizacje Luny (pobieranie APK z GitHuba) F-Droid uzna za „NonFreeNet”/samoaktualizację – w wersji dla
   F-Droid warto je wyłączyć (aktualizuje sam F-Droid).

## Google Play (jednorazowo 25 USD)

1. Konto dewelopera w Play Console (opłata 25 USD, weryfikacja tożsamości; konta prywatne muszą przejść test
   zamknięty: co najmniej 12 testerów przez 14 dni przed publikacją).
2. **Zmiany przed wysłaniem:**
   - Google Play nie pozwala aplikacjom instalować własnych aktualizacji: w wersji dla Play trzeba wyłączyć
     wbudowane aktualizacje i usunąć uprawnienie `REQUEST_INSTALL_PACKAGES` (aktualizuje Sklep Play).
   - Play przyjmuje pakiet AAB: `flutter build appbundle --release` (w CI – osobny krok obok APK).
   - Klucz podpisu: istniejący klucz wydań (sekret `ANDROID_KEYSTORE_BASE64`) może być kluczem przesyłania;
     Play App Signing trzyma własny klucz aplikacji.
3. Wpis w sklepie: tekst i grafiki z `fastlane/metadata/android/` (ręcznie albo `fastlane supply`).
4. Formularz „Bezpieczeństwo danych”: Luna nie zbiera danych i nie ma serwerów. Połączenia sieciowe, które wykonuje
   sama aplikacja (szczegóły w `docs/privacy.html`): podpowiedzi wyszukiwania (wyłączalne), pogoda Open-Meteo
   (wyłączalna), listy filtrów Tarczy, ikony odwiedzanych stron (wyłączalne), połączone urządzenia w sieci lokalnej.
   Wbudowane sprawdzanie aktualizacji w GitHubie w wersji dla Play znika.
5. Uprawnienia do uzasadnienia: aparat (skanowanie kodu parowania), multicast Wi-Fi (wykrywanie komputera
   z Luną w sieci), odcisk palca (blokada prywatnych kart).
6. Kategoria: Komunikacja → Przeglądarki; ocena treści: kwestionariusz IARC (przeglądarka – dostęp do
   nieograniczonych treści sieci).

## iPhone (App Store, 99 USD rocznie)

Kompilacja iOS powstaje w CI bez podpisu. Do App Store potrzebne są konto Apple Developer i komputer Mac
(albo podpisywanie w CI z certyfikatem z konta). Opisy można wziąć z tych samych plików.
