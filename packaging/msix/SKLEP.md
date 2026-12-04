# Luna w Sklepie Microsoft – podpis od Microsoftu za darmo

Wersja Luny ze Sklepu Microsoft jest **podpisana przez Microsoft**. Inteligentna kontrola aplikacji (Smart App
Control) i SmartScreen jej nie blokują. Konto twórcy dla osoby prywatnej jest bezpłatne. Pakiet buduje GitHub Actions
(`.github/workflows/release.yml`, krok „Pakiet MSIX”) – ten sam kod co w wydaniu na GitHubie, bez podpisu: podpis
nakłada Sklep po przyjęciu pakietu.

Co Luna robi inaczej, gdy działa jako aplikacja ze Sklepu (rozpoznaje to sama – `msix_family()` w `luna.py`):

- aktualizacje przychodzą ze Sklepu; Luna nie pobiera wydań z GitHuba i nie proponuje samoinstalacji,
- skojarzenia `http`, `https`, `.html`, `.htm` i `.pdf` deklaruje pakiet – „Ustaw jako domyślną” otwiera
  Ustawienia Windows od razu na Lunie,
- polecenie `luna` działa w oknie Uruchom i w terminalu,
- dane zostają tam gdzie zawsze (`.luna*` w folderze użytkownika) – wersja z GitHuba i ze Sklepu widzą te same dane.

## Twoje kroki (jednorazowo)

1. **Konto twórcy:** https://storedeveloper.microsoft.com → konto indywidualne (bezpłatne). Weryfikacja: dowód
   osobisty i zdjęcie twarzy telefonem. Konto indywidualne jest dla osób, które nie publikują w ramach działalności
   gospodarczej – Luna jest projektem prywatnym, więc pasuje.
2. **Nazwa:** Partner Center → Aplikacje i gry → Nowy produkt → Aplikacja MSIX lub PWA → zarezerwuj nazwę.
   „Luna” może być zajęta – wtedy np. „Luna – prywatna przeglądarka” albo „Luna Browser”.
3. **Tożsamość pakietu:** w produkcie → Zarządzanie produktem → Tożsamość produktu. Trzy wartości:
   `Package/Identity/Name`, `Package/Identity/Publisher` (zaczyna się od `CN=`) i
   `Package/Properties/PublisherDisplayName`. To nie są hasła – możesz je wkleić mi w czacie, a ustawię je w GitHubie,
   albo sam dodaj je w repozytorium: Settings → Secrets and variables → Actions → **Variables**:
   `MSIX_IDENTITY_NAME`, `MSIX_PUBLISHER`, `MSIX_PUBLISHER_NAME`, a także `MSIX_DISPLAY_NAME` – nazwę zarezerwowaną
   w kroku 2 (pakiet musi nosić dokładnie tę nazwę). **Stan (04.12.2026):** zarezerwowano „Luna Web Browser” (Store ID 9N8CKGTBW088), zmienne są ustawione,
   pierwsze zgłoszenie (wersja 1.0.17) wysłane do certyfikacji.
4. **Pakiet:** Actions → „Wydanie Luny” → Run workflow (albo nowy tag `v…`). Po przebiegu w plikach przebiegu jest
   `Sklep-Microsoft-MSIX` z plikiem `Luna-<wersja>-Windows-Store.msix`. CI sprawdza go przed udostępnieniem:
   instaluje kopię podpisaną certyfikatem testowym, uruchamia Lunę jako aplikację z pakietu i odinstalowuje.
5. **Zgłoszenie** (Partner Center → Rozpocznij zgłoszenie):
   - *Ceny i dostępność:* bezpłatna, wszystkie rynki (albo wybrane).
   - *Właściwości:* kategoria „Produktywność” albo „Narzędzia i programy użytkowe”; adres polityki prywatności:
     https://z4k0lzakol.github.io/Luna/privacy.html; strona: https://z4k0lzakol.github.io/Luna/.
   - *Klasyfikacja wiekowa:* kwestionariusz IARC – przeglądarka daje dostęp do nieograniczonych treści internetu.
   - *Pakiety:* wgraj plik `.msix` z kroku 4.
   - *Opcje zgłoszenia → ograniczone funkcje:* pakiet deklaruje `runFullTrust`. Uzasadnienie (po angielsku):
     „Luna is a desktop web browser built with Qt WebEngine (Chromium). It is a classic Win32 desktop application
     packaged as MSIX; runFullTrust is required to run the browser executable and its Chromium helper processes.”
   - *Opis w sklepie:* teksty z `mobile/fastlane/metadata/android/pl-PL` i `en-US` (pełny opis pasuje także do
     komputera), zrzuty ekranu komputera – gotowe w `packaging/msix/zrzuty/` (1920 × 1080: ekran startowy, strona,
     dwie strony obok siebie, tryb czytania; zrobione na czystym profilu, bez niczyich danych).
6. **Certyfikacja** trwa zwykle od kilku godzin do kilku dni. Po przyjęciu Luna jest w Sklepie, podpisana przez
   Microsoft.

## Rzecz, która może opóźnić przyjęcie

Zasada 10.2.1 Sklepu: przeglądarki muszą używać silnika Chromium albo Gecko „nie starszego niż dwie główne wersje”.
Luna używa Qt WebEngine 6.11.2: podstawa Chromium **140**, poprawki bezpieczeństwa do Chromium **151**. Jeśli
certyfikacja zakwestionuje wersję, w uwagach dla testerów warto napisać o poprawkach bezpieczeństwa (Qt WebEngine
przenosi je z bieżącego Chromium), a w razie odmowy – podnieść PyQt6 do nowszego wydania (patrz uwaga o Smart App
Control w `packaging/requirements-build.txt`).

## Każda nowa wersja

Podnieś `VERSION` w `luna.py`, zbuduj (tag `v…`), a w Partner Center utwórz nowe zgłoszenie z nowym plikiem `.msix`.
Sklep sam rozsyła aktualizację użytkownikom wersji ze Sklepu.

## A plik do pobrania z GitHuba?

Pliki z GitHuba dalej nie mają podpisu. Darmowo podpisać je może SignPath Foundation (`packaging/signpath/ZGLOSZENIE.md`
– wszystko w CI jest gotowe, brakuje zgłoszenia i akceptacji). Sklep i SignPath się nie wykluczają.
