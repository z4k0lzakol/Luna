// Synchronizacja telefonu z Luną na komputerze w sieci domowej – ten sam ładunek co plik .lunasync na komputerze.
// Kolekcja w całości: nowsza (czas zmiany) wygrywa. Pola, których telefon nie zna (np. ikona kafelka, folder zakładki),
// zostają zachowane z wersji komputera.
import 'dart:convert';

import 'package:crypto/crypto.dart' as crypto;

import '../state.dart';

/// Kolekcje telefonu ↔ nazwy z komputera: kafelki, zakładki, „Na później” ↔ „Do przeczytania”.
const syncCols = {'tiles': 'name', 'bookmarks': 'title', 'readlater': 'title'};
const _defaultTiles = {'https://www.google.com/', 'https://m.youtube.com/', 'https://pl.wikipedia.org/'};   // jak w LunaState.tiles

List<Entry> _listOf(LunaState s, String col) => switch (col) {
      'tiles' => s.tiles,
      'bookmarks' => s.bookmarks,
      _ => s.later,
    };

void _setList(LunaState s, String col, List<Entry> v) {
  switch (col) {
    case 'tiles':
      s.tiles = v;
    case 'bookmarks':
      s.bookmarks = v;
    default:
      s.later = v;
  }
}

String _hash(Object v) => crypto.sha1.convert(utf8.encode(jsonEncode(v))).toString();

class PhoneSync {
  /// Stan synchronizacji (zapisywany przez menedżera): {"state": {kol: {hash, mtime}}, "raw": {kol: [...]}}
  final Map<String, dynamic> st;
  PhoneSync(this.st);

  Map<String, dynamic> get _state => (st['state'] ??= <String, dynamic>{}) as Map<String, dynamic>;
  Map<String, dynamic> get _raw => (st['raw'] ??= <String, dynamic>{}) as Map<String, dynamic>;

  /// Lista w formacie komputera – z zachowaniem pól, których telefon nie ma.
  List<Map<String, dynamic>> _export(LunaState s, String col) {
    final key = syncCols[col]!;
    final old = {for (final m in (_raw[col] as List? ?? const [])) '${(m as Map)['url']}': Map<String, dynamic>.from(m)};
    return [
      for (final e in _listOf(s, col)) {...(old[e.url] ?? {}), 'url': e.url, key: e.title}
    ];
  }

  int _stamp(String col, List v) {
    final h = _hash(v);
    if (_state.isEmpty) st['met'] ??= <dynamic>[];
    final cur = (_state[col] as Map?) ?? {};
    if (cur['hash'] != h) {
      // pierwszy raz widziana pusta (albo domyślna) kolekcja nie jest „nowsza” – świeżo zainstalowany telefon
      // nie może przy pierwszej synchronizacji nadpisać zakładek i kafelków na komputerze
      final urls = {for (final m in v) '${(m as Map)['url']}'};
      final fresh = cur.isEmpty && (v.isEmpty || (col == 'tiles' && urls.length == _defaultTiles.length && urls.containsAll(_defaultTiles)));
      _state[col] = {'hash': h, 'mtime': fresh ? 0 : DateTime.now().millisecondsSinceEpoch ~/ 1000};
    }
    return (_state[col] as Map)['mtime'] as int;
  }

  Map<String, dynamic> payload(LunaState s, String device, String name, {bool tabs = true}) {
    final cols = <String, dynamic>{}, mtime = <String, int>{};
    for (final col in syncCols.keys) {
      final v = _export(s, col);
      cols[col] = v;
      mtime[col] = _stamp(col, v);
    }
    return {
      'v': 1,
      'device': device,
      'name': name,
      't': DateTime.now().millisecondsSinceEpoch ~/ 1000,
      'cols': cols,
      'mtime': mtime,
      'logins': const [],
      'deleted': const {},
      'tabs': tabs
          ? [
              for (final t in s.openTabs)
                if (!t.isHome) {'url': t.url, 'title': t.title}
            ]
          : const [],
    };
  }

  /// True tylko przy pierwszej wymianie z danym urządzeniem (instalacje sprzed tej wersji uznają pierwsze zgłoszone za znane).
  bool _firstMeeting(String who) {
    final met = st['met'] ??= <dynamic>[if (_state.isNotEmpty) who];
    if (who.isEmpty || (met as List).contains(who)) return false;
    met.add(who);
    return true;
  }

  static String _key(Map m) => '${m['url']}'.replaceFirst(RegExp(r'/+$'), '');

  /// Scala ładunek z komputera. Zwraca true, gdy coś się zmieniło na telefonie.
  bool merge(LunaState s, Map<String, dynamic> r) {
    final cols = (r['cols'] as Map?) ?? {}, mts = (r['mtime'] as Map?) ?? {};
    var changed = false;
    final first = _firstMeeting('${r['device'] ?? ''}');
    for (final col in syncCols.keys) {
      var v = cols[col];
      if (v is! List) continue;
      final mine = _export(s, col);
      _stamp(col, mine);   // najpierw zarejestruj lokalne zmiany
      var remoteT = (mts[col] ?? 0) as int;
      final localT = ((_state[col] as Map?)?['mtime'] ?? 0) as int;
      if (first && localT > 0 && remoteT > 0 && mine.isNotEmpty && v.isNotEmpty) {
        // pierwsze spotkanie dwóch urządzeń z własnymi danymi: suma list zamiast „nowsza wygrywa”
        final have = {for (final m in mine) _key(m)};
        v = [...mine, for (final m in v) if (m is Map && !have.contains(_key(m))) m];
        final now = DateTime.now().millisecondsSinceEpoch ~/ 1000;
        remoteT = [localT, remoteT, now].reduce((a, b) => a > b ? a : b) + 1;
      } else if (remoteT <= localT) {
        continue;
      }
      final key = syncCols[col]!;
      final list = [
        for (final m in v)
          if (m is Map && m['url'] is String) Map<String, dynamic>.from(m)
      ];
      _setList(s, col, [for (final m in list) Entry(m['url'] as String, '${m[key] ?? m['title'] ?? m['name'] ?? ''}')]);
      _raw[col] = list;
      _state[col] = {'hash': _hash(_export(s, col)), 'mtime': remoteT};
      changed = true;
    }
    return changed;
  }
}
