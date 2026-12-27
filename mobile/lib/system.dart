// Luna a system telefonu: pobieranie plików, udostępnianie, domyślna przeglądarka, obraz w obrazie,
// ochrona prywatnych kart, ikony stron i zapamiętany stan stron (wstecz, przewinięcie) po zamknięciu Luny.
import 'dart:async';
import 'dart:io';
import 'dart:typed_data';

import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';
import 'package:flutter_inappwebview/flutter_inappwebview.dart';
import 'package:path_provider/path_provider.dart';

/// Kanał „luna/system” (MainActivity.kt). Na iOS większość wywołań nic nie robi albo zwraca wartość zastępczą.
class LunaSystem {
  static const _ch = MethodChannel('luna/system');
  static final pip = ValueNotifier<bool>(false);   // Luna jest teraz okienkiem obrazu w obrazie
  static final captured = ValueNotifier<bool>(false);   // ekran jest nagrywany albo udostępniany
  static final privateLocked = ValueNotifier<bool>(false);   // prywatne karty czekają na odblokowanie
  static bool _handlers = false;

  static void init() {
    if (_handlers || !Platform.isAndroid && !Platform.isIOS) return;
    _handlers = true;
    _ch.setMethodCallHandler((call) async {
      if (call.method == 'pip') pip.value = call.arguments == true;
      if (call.method == 'captured') captured.value = call.arguments == true;
    });
    _call<bool>('captured').then((v) => captured.value = v == true);
  }

  @visibleForTesting
  static bool testing = false;   // test: kanał systemu działa też poza telefonem
  static Future<T?> _call<T>(String m, [Map<String, dynamic>? a]) async {
    if (!Platform.isAndroid && !testing) return null;
    try {
      return await _ch.invokeMethod<T>(m, a);
    } catch (e) {
      debugPrint('Luna: $m: $e');
      return null;
    }
  }

  /// Pobiera plik systemowym menedżerem pobierania (postęp w powiadomieniu, plik w Pobrane/Luna).
  static Future<Map?> download(String url, {String ua = '', String? disposition, String? mime, String? name, bool private = false}) =>
      _call<Map>('download', {'url': url, 'ua': ua, 'disposition': disposition, 'mime': mime, 'name': name, 'private': private});

  /// Ciasteczka i dane stron z kart prywatnych (osobny profil) – do usunięcia po zamknięciu ostatniej i przy starcie.
  static Future<void> clearPrivate() => _call('clearPrivate');

  /// Położenie telefonu: {lat, lon, name, admin, country} albo {error: denied | off | failed}. Pierwsze użycie pokazuje pytanie systemu.
  static Future<Map?> locate(String lang) => _call<Map>('locate', {'lang': lang});

  /// Zgoda systemu na lokalizację (dla stron); pyta, jeśli jeszcze nie było odpowiedzi.
  static Future<bool> allowLocation() async => (await _call<bool>('allowLocation')) ?? false;

  /// Ustawienia systemu dla Luny (zgody).
  static Future<void> openAppSettings() => _call('appSettings');

  /// Język stron (Accept-Language i navigator.languages); pusta lista – jak w telefonie.
  static Future<void> setLanguages(List<String> tags) => _call('languages', {'tags': tags});

  /// Link intent:// – otwiera aplikację; zwraca adres zastępczy, gdy aplikacji nie ma.
  static Future<String?> openIntent(String url) => _call<String>('openIntent', {'url': url});

  static Future<List<Map>> downloads(List<int> ids) async =>
      [for (final x in (await _call<List>('downloads', {'ids': ids})) ?? const []) x as Map];

  static Future<bool> openDownload(int id) async => (await _call<bool>('openDownload', {'id': id})) ?? false;
  static Future<void> removeDownload(int id) => _call('removeDownload', {'id': id});

  /// Systemowe „Udostępnij”. Na iOS (bez arkusza) – adres trafia do schowka.
  static Future<bool> share(String text, {String? title}) async {
    if (!Platform.isAndroid) {
      await Clipboard.setData(ClipboardData(text: text));
      return false;
    }
    await _call('share', {'text': text, 'title': title});
    return true;
  }

  /// Udostępnia plik z folderu tymczasowego Luny (plakat).
  static Future<bool> shareFile(String path, {String name = ''}) async => (await _call<bool>('share', {'path': path, 'title': name})) ?? false;

  static Future<bool> isDefaultBrowser() async => (await _call<bool>('isDefaultBrowser')) ?? true;
  static Future<void> askDefaultBrowser() => _call('askDefaultBrowser');
  static Future<bool> online() async => (await _call<bool>('online')) ?? true;

  /// Bezpieczny schowek telefonu (pęk kluczy systemu): ustawienia LunaAI z kluczem API. Pusty tekst usuwa wpis.
  static Future<String?> secret() => _call<String>('secret');
  static Future<bool> setSecret(String v) async => (await _call<bool>('setSecret', {'value': v})) ?? false;

  static bool _secure = false;
  /// Okno bez podglądu w ostatnich aplikacjach i bez zrzutów ekranu (prywatne karty).
  static void secure(bool on) {
    _wantSecure = on;
    _applySecure();
  }

  static bool _wantSecure = false, _listSecure = false;
  /// Lista kart pokazuje prywatne karty.
  static void secureList(bool on) {
    _listSecure = on;
    _applySecure();
  }

  static void _applySecure() {
    final on = _wantSecure || _listSecure;
    if (on == _secure) return;
    _secure = on;
    _call('secure', {'on': on});
  }

  static bool _autoPip = false;
  /// Gra film: wyjście z Luny zmniejszy stronę do okienka.
  static void autoPip(bool on) {
    if (on == _autoPip) return;
    _autoPip = on;
    _call('autoPip', {'on': on});
  }

  static Future<bool> canUnlock() async => (await _call<bool>('canUnlock')) ?? false;

  /// Odcisk palca, twarz albo blokada ekranu telefonu. Bez zabezpieczenia telefonu – od razu odblokowane.
  static Future<bool> unlockPrivate() async {
    if (!privateLocked.value) return true;
    final ok = Platform.isAndroid ? (await _call<bool>('unlock', {'title': 'Odblokuj prywatne karty'})) ?? false : true;
    if (ok) privateLocked.value = false;
    return ok;
  }
}

/// Wersja strony na komputer: przeglądarka przedstawia się jak Chrome na Windows.
String desktopUserAgent(String mobile) {
  final chrome = RegExp(r'Chrome/[\d.]+').firstMatch(mobile)?.group(0) ?? 'Chrome/140.0.0.0';
  return 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) $chrome Safari/537.36';
}

/// Ikony stron: pobierane z odwiedzanej strony (ten sam serwer, z którym telefon już się łączy), trzymane na telefonie.
/// Prywatne karty niczego nie zapisują.
class Favicons {
  static final instance = Favicons._();
  Favicons._();

  final version = ValueNotifier<int>(0);
  bool enabled = true;   // Ustawienia → Ikony stron
  final _mem = <String, Uint8List?>{};
  final _loading = <String>{};
  Directory? _dir;

  static String key(String host) => host.startsWith('www.') ? host.substring(4) : host;

  /// Domena główna (pl.wikipedia.org → wikipedia.org, onet.com.pl zostaje) – ta sama ikona dla poddomen.
  static String base(String host) {
    final p = key(host).split('.');
    if (p.length <= 2) return p.join('.');
    final n = p[p.length - 2].length <= 3 && p.last.length == 2 ? 3 : 2;
    return p.sublist(p.length - n).join('.');
  }

  Future<Directory> _folder() async {
    if (_dir != null) return _dir!;
    final d = Directory('${(await getApplicationSupportDirectory()).path}/ikony');
    if (!d.existsSync()) d.createSync(recursive: true);
    return _dir = d;
  }

  File _file(Directory d, String k) => File('${d.path}/${k.replaceAll(RegExp(r'[^a-z0-9.\-~]'), '_')}');

  /// Ikona z pamięci; pierwsze zapytanie o stronę wczytuje plik w tle (potem przebudowa przez [version]).
  Uint8List? get(String host) {
    if (host.isEmpty || !enabled) return null;
    final own = _get1(key(host));
    final b = base(host);
    return own ?? (b == key(host) ? null : _get1('~$b'));
  }

  Uint8List? _get1(String k) {
    if (_mem.containsKey(k)) return _mem[k];
    if (_loading.add(k)) {
      _folder().then((d) async {
        final f = _file(d, k);
        final b = await f.exists() ? await f.readAsBytes() : null;
        _mem[k] = b;
        _loading.remove(k);
        if (b != null) version.value++;
      });
    }
    return null;
  }

  /// Po wczytaniu strony: najlepsza ikona z listy strony (raz na tydzień dla danej strony).
  Future<void> fetch(InAppWebViewController c, String host, String ua) async {
    if (host.isEmpty || !enabled) return;
    final k = key(host);
    try {
      final d = await _folder();
      final f = _file(d, k);
      final bk = '~${base(host)}';   // ta sama ikona dla innych poddomen strony
      if (await f.exists() && DateTime.now().difference(await f.lastModified()).inDays < 7) {
        if (_mem[k] == null) {
          _mem[k] = await f.readAsBytes();
          version.value++;
        }
        if (_mem[bk] == null && bk != '~$k') {
          await _file(d, bk).writeAsBytes(_mem[k]!, flush: false);
          _mem[bk] = _mem[k];
          version.value++;
        }
        return;
      }
      final list = await c.getFavicons();
      if (list.isEmpty) return;
      int score(Favicon i) {
        final w = i.width ?? 0;
        final rel = (i.rel ?? '').toLowerCase();
        var s = w == 0 ? 32 : (w > 256 ? 256 - (w - 256) ~/ 4 : w);
        if (rel.contains('apple-touch')) s += 40;   // zwykle pełne tło – czytelne na ciemnym
        if (i.url.path.endsWith('.svg')) s = -1;   // SVG – Flutter nie wyświetli bez dodatkowego dekodera
        return s;
      }
      list.sort((a, b) => score(b) - score(a));
      for (final i in list.take(3)) {
        if (score(i) < 0) continue;
        final b = await _get(i.url, ua);
        if (b == null) continue;
        await f.writeAsBytes(b, flush: false);
        _mem[k] = b;
        await _file(d, bk).writeAsBytes(b, flush: false);
        _mem[bk] = b;
        version.value++;
        return;
      }
    } catch (_) {}
  }

  static Future<Uint8List?> _get(Uri u, String ua) async {
    if (u.scheme != 'https' && u.scheme != 'http') return null;
    final http = HttpClient()..connectionTimeout = const Duration(seconds: 6);
    try {
      final req = await http.getUrl(u).timeout(const Duration(seconds: 6));
      if (ua.isNotEmpty) req.headers.set(HttpHeaders.userAgentHeader, ua);
      final res = await req.close().timeout(const Duration(seconds: 8));
      if (res.statusCode != 200) return null;
      final out = BytesBuilder(copy: false);
      await for (final part in res.timeout(const Duration(seconds: 8))) {
        out.add(part);
        if (out.length > 200 * 1024) return null;   // to nie jest ikona
      }
      final b = out.takeBytes();
      return _isImage(b) ? b : null;
    } catch (_) {
      return null;
    } finally {
      http.close(force: true);
    }
  }

  static bool _isImage(Uint8List b) {
    if (b.length < 8) return false;
    bool starts(List<int> m) => [for (var i = 0; i < m.length; i++) b[i] == m[i]].every((x) => x);
    return starts([0x89, 0x50, 0x4E, 0x47]) ||   // PNG
        starts([0x00, 0x00, 0x01, 0x00]) ||   // ICO
        starts([0xFF, 0xD8, 0xFF]) ||   // JPEG
        starts([0x47, 0x49, 0x46]) ||   // GIF
        (starts([0x52, 0x49, 0x46, 0x46]) && b.length > 12 && b[8] == 0x57 && b[9] == 0x45);   // WebP
  }

  /// Usuwa wszystkie zapisane ikony (Ustawienia → wyłączenie ikon albo „Wyczyść dane”).
  Future<void> clear() async {
    _mem.clear();
    try {
      final d = await _folder();
      if (await d.exists()) await d.delete(recursive: true);
      _dir = null;
    } catch (_) {}
    version.value++;
  }
}

/// Stan stron (historia wstecz/dalej, przewinięcie) – zapisywany przy wyjściu z Luny, przywracany po ponownym otwarciu.
class PageStates {
  static final instance = PageStates._();
  PageStates._();

  final _mem = <String, Uint8List>{};
  Directory? _dir;
  bool loaded = false;

  Future<Directory> _folder() async {
    if (_dir != null) return _dir!;
    final d = Directory('${(await getApplicationSupportDirectory()).path}/strony');
    if (!d.existsSync()) d.createSync(recursive: true);
    return _dir = d;
  }

  Future<void> load(Set<String> ids) async {
    try {
      final d = await _folder();
      await for (final f in d.list()) {
        if (f is! File) continue;
        final id = f.uri.pathSegments.last;
        if (ids.contains(id)) {
          _mem[id] = await f.readAsBytes();
        } else {
          await f.delete();
        }
      }
    } catch (_) {}
    loaded = true;
  }

  /// Zapisany stan karty – zużywany przy tworzeniu jej strony.
  Uint8List? take(String id) => _mem.remove(id);
  bool has(String id) => _mem.containsKey(id);
  void keep(String id, Uint8List b) => _mem[id] = b;

  /// Zapis na dysk: stany żywych stron i uśpionych kart (te z pamięci).
  Future<void> persist(Map<String, Uint8List> alive, Set<String> tabs) async {
    try {
      final d = await _folder();
      final all = {..._mem, ...alive};
      for (final e in all.entries) {
        if (tabs.contains(e.key)) await File('${d.path}/${e.key}').writeAsBytes(e.value, flush: true);
      }
      await for (final f in d.list()) {
        if (f is File && !tabs.contains(f.uri.pathSegments.last)) await f.delete();
      }
    } catch (_) {}
  }

  Future<void> clear() async {
    _mem.clear();
    try {
      final d = await _folder();
      if (await d.exists()) await d.delete(recursive: true);
      _dir = null;
    } catch (_) {}
  }
}

/// Skrypt strony: zgłasza Lunie, czy gra film z dźwiękiem (wtedy wyjście z Luny włącza obraz w obrazie).
const mediaScript = r'''
(function(){
  if (window.__lunaMedia) return; window.__lunaMedia = 1;
  var last = null;
  function upd(){
    var p = false;
    document.querySelectorAll('video').forEach(function(v){
      if (!v.paused && !v.ended && !v.muted && v.readyState > 2 && v.offsetWidth > 80) p = true;
    });
    if (p === last) return; last = p;
    try { window.flutter_inappwebview.callHandler('lunaMedia', p); } catch (e) {}
  }
  ['play','playing','pause','ended','emptied','volumechange'].forEach(function(e){ document.addEventListener(e, upd, true); });
})();
''';

/// Gdzie na stronie jest grający film (tylko odczyt – strona nie jest zmieniana).
const videoRectScript = r'''
(function(){
  var best = null, area = 0;
  document.querySelectorAll('video').forEach(function(v){
    if (v.paused) return;
    var r = v.getBoundingClientRect(), a = r.width * r.height;
    if (a > area) { area = a; best = r; }
  });
  if (!best) return null;
  return JSON.stringify({x: best.left, y: best.top, w: best.width, h: best.height, vw: window.innerWidth});
})()
''';

/// YouTube gra dalej po wyjściu z Luny: strona zawsze „widzi”, że jest na ekranie.
const backgroundPlayScript = r'''
(function(){
  var h = location.hostname;
  if (!/(^|\.)youtube\.com$/.test(h) && !/(^|\.)youtube-nocookie\.com$/.test(h)) return;
  try {
    Object.defineProperty(document, 'hidden', { get: function(){ return false; } });
    Object.defineProperty(document, 'visibilityState', { get: function(){ return 'visible'; } });
    Object.defineProperty(document, 'webkitVisibilityState', { get: function(){ return 'visible'; } });
    Object.defineProperty(document, 'webkitHidden', { get: function(){ return false; } });
  } catch (e) {}
  var stop = function(e){ e.stopImmediatePropagation(); };
  document.addEventListener('visibilitychange', stop, true);
  document.addEventListener('webkitvisibilitychange', stop, true);
  window.addEventListener('pagehide', stop, true);
  window.addEventListener('blur', stop, true);
})();
''';
