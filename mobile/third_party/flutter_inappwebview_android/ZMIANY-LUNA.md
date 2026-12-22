# Zmiany Luny we wtyczce flutter_inappwebview_android 1.2.0-beta.3 (licencja Apache 2.0, plik LICENSE)

- `InAppWebView.java`: karta prywatna (`incognito`) dostaje osobny profil WebView („luna-prywatne”, androidx.webkit
  `MULTI_PROFILE`). Oryginał przy każdej karcie prywatnej kasował ciasteczka wszystkich kart (wylogowanie ze stron).
  Na starym WebView bez profili działa jak dotąd.
- Pominięte: `example/`, `test/`.
