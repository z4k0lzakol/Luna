// Stan Luny na telefonie: karty, przestrzenie, historia, zakładki, notatki, zadania i ustawienia.
// Wszystko zostaje na telefonie (SharedPreferences) – bez kont i serwerów Luny.
import 'dart:async';
import 'dart:convert';
import 'dart:math';

import 'package:flutter/foundation.dart';
import 'package:shared_preferences/shared_preferences.dart';

import 'region.dart';
import 'thumbs.dart';

class TabData {
  final String id;
  String url;
  String title;
  final bool private;
  String space;
  bool dark = false;
  TabData({required this.id, this.url = '', this.title = 'Nowa karta', this.private = false, this.space = 'Główna'});

  bool get isHome => url.isEmpty;
  String get host => Uri.tryParse(url)?.host ?? '';

  Map<String, dynamic> toJson() => {'id': id, 'url': url, 'title': title, 'space': space};
  factory TabData.fromJson(Map m) =>
      TabData(id: m['id'] as String, url: (m['url'] ?? '') as String, title: (m['title'] ?? '') as String, space: (m['space'] ?? 'Główna') as String);
}

class Entry {
  final String url;
  final String title;
  final int time;

  /// Ile razy strona była otwarta – podpowiedzi stawiają wyżej te używane często.
  final int visits;
  Entry(this.url, this.title, [int? time, this.visits = 1]) : time = time ?? DateTime.now().millisecondsSinceEpoch;
  Map<String, dynamic> toJson() => {'u': url, 't': title, 'd': time, if (visits > 1) 'n': visits};
  factory Entry.fromJson(Map m) => Entry(m['u'] as String, (m['t'] ?? '') as String, (m['d'] ?? 0) as int, (m['n'] ?? 1) as int);
  String get host => Uri.tryParse(url)?.host ?? url;
}

class Task {
  String text;
  bool done;
  Task(this.text, [this.done = false]);
  Map<String, dynamic> toJson() => {'x': text, 'd': done};
  factory Task.fromJson(Map m) => Task(m['x'] as String, (m['d'] ?? false) as bool);
}

const engines = {
  'Brave': 'https://search.brave.com/search?q=',
  'DuckDuckGo': 'https://duckduckgo.com/?q=',
  'Google': 'https://www.google.com/search?q=',
  'Startpage': 'https://www.startpage.com/do/search?query=',
  'Ecosia': 'https://www.ecosia.org/search?q=',
  'Bing': 'https://www.bing.com/search?q=',
};

/// Słowa kluczowe aplikacji w pasku adresu, jak na komputerze: „yt kot” → wyszukiwanie w YouTube, samo „yt” → YouTube.
const appKeywords = {
  'yt': ['https://m.youtube.com/', 'https://m.youtube.com/results?search_query='],
  'youtube': ['https://m.youtube.com/', 'https://m.youtube.com/results?search_query='],
  'sp': ['https://open.spotify.com/', 'https://open.spotify.com/search/'],
  'tt': ['https://www.tiktok.com/', 'https://www.tiktok.com/search?q='],
  'ig': ['https://www.instagram.com/', 'https://www.instagram.com/explore/search/keyword/?q='],
  'fb': ['https://www.facebook.com/', 'https://www.facebook.com/search/top?q='],
  'wiki': ['https://pl.wikipedia.org/', 'https://pl.wikipedia.org/w/index.php?search='],
  'allegro': ['https://allegro.pl/', 'https://allegro.pl/listing?string='],
};

class LunaState extends ChangeNotifier {
  late SharedPreferences _p;
  final _rnd = Random();

  List<TabData> tabs = [];
  String currentId = '';
  String space = 'Główna';
  List<String> spaces = ['Główna'];
  String? splitId;
  double splitRatio = 0.5;

  List<Entry> history = [];
  List<Entry> bookmarks = [];
  List<Entry> later = [];
  List<String> notes = [];
  List<Task> tasks = [];
  Set<String> activeDays = {};
  List<Entry> tiles = [
    Entry('https://www.google.com/', 'Google'),
    Entry('https://m.youtube.com/', 'YouTube'),
    Entry('https://pl.wikipedia.org/', 'Wikipedia'),
  ];

  String engine = 'Brave';
  bool adblock = true;
  bool suggestNet = true, suggestInline = true;
  int sleepMinutes = 10;   // usypianie kart nieużywanych tyle minut (0 = wyłączone)
  bool favicons = true;   // ikony stron pobierane z odwiedzanej strony (tylko zwykłe karty), trzymane na telefonie
  bool bgPlay = true;   // YouTube gra dalej po wyjściu z Luny albo w okienku (obraz w obrazie)
  bool securePrivate = true;   // prywatne karty bez podglądu w ostatnich aplikacjach i bez zrzutów ekranu
  bool lockPrivate = false;   // prywatne karty odblokowywane odciskiem palca / blokadą ekranu po powrocie do Luny
  bool defaultAsked = false;   // jednorazowa propozycja: Luna jako domyślna przeglądarka
  List<Map<String, dynamic>> downloads = [];   // pobrane pliki (id menedżera pobierania Androida, nazwa, adres, czas)
  Set<String> allow = {};
  bool weatherOn = true;
  static const widgetIds = ['clock', 'weather', 'streak', 'tasks', 'calendar', 'notes', 'later', 'shield'];
  List<String> widgets = ['clock', 'weather', 'streak', 'tasks'];   // wybrane widgety po kolei; „weather” jest tu tylko przy włączonej pogodzie
  Map<String, dynamic> city = {'name': 'Warszawa', 'admin': 'mazowieckie', 'lat': 52.2298, 'lon': 21.0118};
  bool cityAuto = true;   // pogoda dla miejsca, w którym jest telefon (bez zgody na lokalizację – ostatnie miasto)
  String lang = '', country = '';   // język stron i region; puste – automatycznie
  bool geoOn = false, geoAsked = false;   // zgoda na lokalizację i to, czy Luna już o nią pytała
  Map<String, dynamic> place = {};   // ostatnie położenie telefonu: name, admin, country, lat, lon (zaokrąglone)
  Map<String, bool> geoSites = {};   // strony z decyzją o lokalizacji
  bool guideDone = false;
  bool focus = false;
  int blockedTotal = 0;
  final Map<String, int> blockedByTab = {};

  Timer? _saveTimer;

  Future<void> load() async {
    _p = await SharedPreferences.getInstance();
    final raw = _p.getString('luna');
    if (raw != null) {
      try {
        final m = jsonDecode(raw) as Map;
        // każde pole osobno: jedno uszkodzone nie może skasować kart, zakładek i notatek (zapis nadpisałby wszystko)
        var broken = false;
        void f(String k, void Function(dynamic v) set) {
          final v = m[k];
          if (v == null) return;
          try {
            set(v);
          } catch (_) {
            broken = true;
          }
        }

        List<T> l<T>(dynamic v, T Function(dynamic e) one) {
          final out = <T>[];
          for (final e in v as List) {
            try {
              out.add(one(e));
            } catch (_) {
              broken = true;
            }
          }
          return out;
        }

        f('tabs', (v) => tabs = l(v, (t) => TabData.fromJson(t as Map)));
        f('current', (v) => currentId = v as String);
        f('space', (v) => space = v as String);
        f('spaces', (v) => spaces = l(v, (x) => x as String));
        f('history', (v) => history = l(v, (e) => Entry.fromJson(e as Map)));
        f('bookmarks', (v) => bookmarks = l(v, (e) => Entry.fromJson(e as Map)));
        f('later', (v) => later = l(v, (e) => Entry.fromJson(e as Map)));
        f('tiles', (v) => tiles = l(v, (e) => Entry.fromJson(e as Map)));
        f('notes', (v) => notes = l(v, (n) => n as String));
        f('tasks', (v) => tasks = l(v, (t) => Task.fromJson(t as Map)));
        f('days', (v) => activeDays = l(v, (d) => d as String).toSet());
        f('engine', (v) => engine = engines.containsKey(v) ? v as String : 'Brave');
        f('adblock', (v) => adblock = v as bool);
        f('suggestNet', (v) => suggestNet = v as bool);
        f('suggestInline', (v) => suggestInline = v as bool);
        f('sleepMin', (v) => sleepMinutes = v as int);
        f('favicons', (v) => favicons = v as bool);
        f('bgPlay', (v) => bgPlay = v as bool);
        f('securePrivate', (v) => securePrivate = v as bool);
        f('lockPrivate', (v) => lockPrivate = v as bool);
        f('defaultAsked', (v) => defaultAsked = v as bool);
        f('downloads', (v) => downloads = l(v, (d) => Map<String, dynamic>.from(d as Map)));
        f('allow', (v) => allow = l(v, (d) => d as String).toSet());
        f('weather', (v) => weatherOn = v as bool);
        f('widgets', (v) => widgets = l(v, (x) => x as String).where(widgetIds.contains).toSet().toList());
        if (!weatherOn) {
          widgets.remove('weather');
        } else if (!widgets.contains('weather')) {
          weatherOn = false;
        }
        f('city', (v) => city = Map<String, dynamic>.from(v as Map));
        cityAuto = city['lat'] == 52.2298 && city['lon'] == 21.0118;   // miasto wybrane ręcznie w starszej Lunie zostaje
        f('cityAuto', (v) => cityAuto = v as bool);
        f('lang', (v) => lang = v as String);
        f('country', (v) => country = v as String);
        f('geo', (v) => geoOn = v as bool);
        f('geoAsked', (v) => geoAsked = v as bool);
        f('place', (v) => place = Map<String, dynamic>.from(v as Map));
        f('geoSites', (v) => geoSites = Map<String, bool>.from(v as Map));
        f('guide', (v) => guideDone = v as bool);
        f('blocked', (v) => blockedTotal = v as int);
        if (broken) await _p.setString('luna_kopia', raw);   // surowe dane zostają obok
      } catch (_) {
        await _p.setString('luna_kopia', raw);
      }
    }
    if (!spaces.contains(space)) spaces.add(space);
    if (tabs.where((t) => t.space == space).isEmpty) newTab(notify: false);
    if (tabs.every((t) => t.id != currentId)) currentId = tabs.firstWhere((t) => t.space == space).id;
    markActive();
  }

  void _save() {
    _saveTimer?.cancel();
    _saveTimer = Timer(const Duration(milliseconds: 400), _write);
  }

  /// Zapis od razu, gdy coś na niego czeka (wyjście z Luny).
  void flush() {
    if (_saveTimer?.isActive ?? false) _write();
  }

  void _write() {
      _saveTimer?.cancel();
      _p.setString(
          'luna',
          jsonEncode({
            'tabs': [for (final t in tabs.where((t) => !t.private)) t.toJson()],
            'current': currentId,
            'space': space,
            'spaces': spaces,
            'history': [for (final e in history.take(800)) e.toJson()],
            'bookmarks': [for (final e in bookmarks) e.toJson()],
            'later': [for (final e in later) e.toJson()],
            'tiles': [for (final e in tiles) e.toJson()],
            'notes': notes,
            'tasks': [for (final t in tasks) t.toJson()],
            'days': activeDays.toList(),
            'engine': engine,
            'adblock': adblock,
            'suggestNet': suggestNet,
            'suggestInline': suggestInline,
            'sleepMin': sleepMinutes,
            'favicons': favicons,
            'bgPlay': bgPlay,
            'securePrivate': securePrivate,
            'lockPrivate': lockPrivate,
            'defaultAsked': defaultAsked,
            'downloads': downloads.take(100).toList(),
            'allow': allow.toList(),
            'weather': weatherOn,
            'widgets': widgets,
            'city': city,
            'cityAuto': cityAuto,
            'lang': lang,
            'country': country,
            'geo': geoOn,
            'geoAsked': geoAsked,
            'place': place,
            'geoSites': geoSites,
            'guide': guideDone,
            'blocked': blockedTotal,
          }));
  }

  /// Nowe położenie telefonu; pogoda idzie za nim, gdy miasto nie jest wybrane ręcznie.
  void setPlace(Map<String, dynamic> p) {
    if (!geoOn) return;
    place = p;
    if (cityAuto) city = {'name': p['name'], 'admin': p['admin'], 'lat': p['lat'], 'lon': p['lon']};
    changed();
  }

  /// Dodaje widget na koniec albo go usuwa; dane (zadania, notatki, miasto) zostają.
  void setWidget(String id, bool on) {
    if (!on) {
      widgets.remove(id);
    } else if (!widgets.contains(id)) {
      widgets.add(id);
    }
    if (id == 'weather') weatherOn = on;
    changed();
  }

  /// Przesuwa widget na miejsce `to` (liczone po wyjęciu go z listy).
  void moveWidget(int from, int to) {
    widgets.insert(to, widgets.removeAt(from));
    changed();
  }

  void changed() {
    _save();
    notifyListeners();
  }

  // ---------------------------------------------------------------- karty
  TabData get current => tabs.firstWhere((t) => t.id == currentId, orElse: () => tabs.first);
  TabData? byId(String? id) {
    for (final t in tabs) {
      if (t.id == id) return t;
    }
    return null;
  }

  List<TabData> get openTabs => tabs.where((t) => t.space == space && !t.private).toList();
  List<TabData> get privateTabs => tabs.where((t) => t.private).toList();

  String _id() => '${DateTime.now().microsecondsSinceEpoch}${_rnd.nextInt(999)}';

  TabData newTab({String url = '', bool private = false, bool notify = true, bool activate = true}) {
    final t = TabData(id: _id(), url: url, title: url.isEmpty ? 'Nowa karta' : url, private: private, space: space);
    tabs.add(t);
    if (activate) currentId = t.id;
    if (notify) changed();
    return t;
  }

  void activate(String id) {
    currentId = id;
    final t = byId(id);
    if (t != null && !t.private && t.space != space) space = t.space;
    changed();
  }

  void close(String id) {
    final idx = tabs.indexWhere((t) => t.id == id);
    if (idx < 0) return;
    final wasCurrent = id == currentId;
    final t = tabs.removeAt(idx);
    blockedByTab.remove(id);
    ThumbStore.instance.remove(id);
    if (splitId == id) splitId = null;
    if (wasCurrent) {
      final same = tabs.where((x) => x.private == t.private && (t.private || x.space == space)).toList();
      if (same.isNotEmpty) {
        currentId = same.last.id;
      } else if (openTabs.isNotEmpty) {
        currentId = openTabs.last.id;
      } else {
        newTab(notify: false);
      }
    }
    if (openTabs.isEmpty && privateTabs.isEmpty) newTab(notify: false);
    changed();
  }

  void closeAll({bool private = false}) {
    for (final t in (private ? privateTabs : openTabs)) {
      tabs.remove(t);
      blockedByTab.remove(t.id);
      ThumbStore.instance.remove(t.id);
      if (splitId == t.id) splitId = null;
    }
    if (tabs.every((t) => t.id != currentId)) {
      if (openTabs.isNotEmpty) {
        currentId = openTabs.last.id;
      } else {
        newTab(notify: false);
      }
    }
    changed();
  }

  /// Kolejna / poprzednia karta (przesunięcie paska w bok).
  void step(int d, [Set<String> skip = const {}]) {
    final list = [for (final t in current.private ? privateTabs : openTabs) if (!skip.contains(t.id)) t];
    final i = list.indexWhere((t) => t.id == currentId);
    if (i < 0 || list.length < 2) return;
    currentId = list[(i + d) % list.length].id;
    changed();
  }

  void pageLoaded(TabData t, String url, String title) {
    t.url = url;
    if (title.isNotEmpty) t.title = title;
    if (!t.private && url.startsWith('http')) {
      final was = history.where((e) => e.url == url).firstOrNull, now = DateTime.now().millisecondsSinceEpoch;
      history.removeWhere((e) => e.url == url);
      history.insert(0, Entry(url, t.title, now, was == null ? 1 : was.visits + (now - was.time > 60000 ? 1 : 0)));   // odświeżenie w tej samej minucie się nie liczy
      if (history.length > 1000) history.removeRange(1000, history.length);
    }
    changed();
  }

  void saveForLater(TabData t) {
    if (t.isHome || t.private) return;   // prywatne karty niczego nie zapisują
    later.removeWhere((e) => e.url == t.url);
    later.insert(0, Entry(t.url, t.title));
    close(t.id);
  }

  void moveToSpace(TabData t, String s) {
    t.space = s;
    if (t.id == currentId) space = s;
    changed();
  }

  void addSpace(String name) {
    name = name.trim();
    if (name.isEmpty || spaces.contains(name)) return;
    spaces.add(name);
    switchSpace(name);
  }

  void switchSpace(String s) {
    space = s;
    final list = openTabs;
    if (list.isEmpty) {
      newTab(notify: false);
    } else {
      currentId = list.last.id;
    }
    splitId = null;
    changed();
  }

  // ---------------------------------------------------------------- reszta
  void markActive() {
    final n = DateTime.now();
    activeDays.add('${n.year}-${n.month}-${n.day}');
    _save();
  }

  bool dayActive(DateTime d) => activeDays.contains('${d.year}-${d.month}-${d.day}');

  int get streak {
    var d = DateTime.now();
    var n = 0;
    while (dayActive(d)) {
      n++;
      d = DateTime(d.year, d.month, d.day - 1);   // nie „24 godziny”: przy zmianie czasu dzień ma 23 albo 25
    }
    return n;
  }

  Timer? _blockTimer;
  /// Zmienia się, gdy rośnie licznik tarczy – odświeża tylko plakietkę, nie cały ekran.
  final blocks = ValueNotifier<int>(0);

  /// Licznik tarczy – odświeżenie paska najwyżej co pół sekundy (strona potrafi mieć dziesiątki blokad naraz).
  void countBlocked(String tabId) {
    blockedTotal++;
    blockedByTab[tabId] = (blockedByTab[tabId] ?? 0) + 1;
    _blockTimer ??= Timer(const Duration(milliseconds: 500), () {
      _blockTimer = null;
      _save();
      blocks.value++;
    });
  }

  bool allowedHere(String host) {
    for (final d in allow) {
      if (host == d || host.endsWith('.$d')) return true;
    }
    return false;
  }

  /// Tekst z paska adresu → adres strony.
  String resolve(String input) {
    final s = input.trim();
    if (s.isEmpty) return '';
    final low = s.toLowerCase();
    final parts = low.split(RegExp(r'\s+'));
    final kw = appKeywords[parts.first];
    if (kw != null) {
      if (parts.length == 1) return kw[0];
      return kw[1] + Uri.encodeComponent(s.substring(s.indexOf(' ') + 1).trim());
    }
    if (RegExp(r'^(https?|about|data|file):', caseSensitive: false).hasMatch(s)) return s;
    final adr = _address(s);
    if (adr != null) return adr;
    return searchFor(s);
  }

  /// Adres wyników wybranej wyszukiwarki.
  String searchFor(String s) => engines[engine]! + Uri.encodeQueryComponent(s) + searchParams(engine, languageOf(this), countryOf(this));

  @override
  void dispose() {
    _saveTimer?.cancel();
    super.dispose();
  }
}

/// Tekst wyglądający na adres (bez https://) → adres; null = szukanie.
String? _address(String s) {
  if (s.contains(RegExp(r'\s'))) return null;
  final m = RegExp(r'^(\[[0-9a-fA-F:.]+\]|[\p{L}\p{N}_-]+(?:\.[\p{L}\p{N}_-]+)*)\.?(:\d{1,5})?([/?#].*)?$', unicode: true).firstMatch(s);
  if (m == null) return null;
  final host = m[1]!.toLowerCase(), rest = '${m[2] ?? ''}${m[3] ?? ''}';
  // komputer w domu, router, serwer testowy – zwykle bez certyfikatu, więc http
  if (host.startsWith('[')) return host.contains('::') || ':'.allMatches(host).length == 7 ? 'http://$host$rest' : null;
  final labels = host.split('.');
  if (host == 'localhost' || host.endsWith('.localhost')) return 'http://$host$rest';
  if (labels.every((l) => RegExp(r'^\d+$').hasMatch(l))) {
    return labels.length == 4 && labels.every((l) => l.length <= 3 && int.parse(l) <= 255) ? 'http://$host$rest' : null;   // 3.14 to liczba
  }
  final tld = labels.last;
  if (labels.length < 2 || tld.runes.length < 2 || (!tld.startsWith('xn--') && tld.contains(RegExp(r'[\d_-]')))) return null;
  return 'https://${labels.map(_puny).join('.')}$rest';
}

/// Człon nazwy z polskimi (i innymi) literami → zapis xn--… (Punycode, RFC 3492), jakiego wymagają serwery DNS.
String _puny(String label) {
  final cp = label.runes.toList();
  if (cp.every((c) => c < 128)) return label;
  final out = StringBuffer('xn--')..writeAll([for (final c in cp) if (c < 128) String.fromCharCode(c)]);
  final basic = cp.where((c) => c < 128).length;
  if (basic > 0) out.write('-');
  var n = 128, delta = 0, bias = 72, h = basic;
  String digit(int d) => String.fromCharCode(d < 26 ? 97 + d : 22 + d);
  while (h < cp.length) {
    final next = cp.where((c) => c >= n).reduce(min);
    delta += (next - n) * (h + 1);
    n = next;
    for (final c in cp) {
      if (c < n) delta++;
      if (c != n) continue;
      var q = delta;
      for (var k = 36;; k += 36) {
        final t = k <= bias ? 1 : (k >= bias + 26 ? 26 : k - bias);
        if (q < t) break;
        out.write(digit(t + (q - t) % (36 - t)));
        q = (q - t) ~/ (36 - t);
      }
      out.write(digit(q));
      var d = h == basic ? delta ~/ 700 : delta ~/ 2;
      d += d ~/ (h + 1);
      var k = 0;
      while (d > 455) {
        d ~/= 35;
        k += 36;
      }
      bias = k + 36 * d ~/ (d + 38);
      delta = 0;
      h++;
    }
    delta++;
    n++;
  }
  return out.toString();
}

String hostOf(String url) {
  final h = Uri.tryParse(url)?.host ?? '';
  return h.startsWith('www.') ? h.substring(4) : h;
}

void debugLog(String s) {
  if (kDebugMode) debugPrint('[luna] $s');
}
