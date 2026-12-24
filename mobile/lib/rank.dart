// Ocena podpowiedzi: co z historii i zakładek pasuje do wpisywanego tekstu i jak wysoko ma stać. Liczy tylko
// na danych z telefonu. Ta sama ocena działa na komputerze (rust/home/src/rank.rs) – zmieniaj obie naraz.
import 'dart:math';

const _plain = {
  'a': 'àáâãäåāăą', 'c': 'çćĉċč', 'd': 'ďđ', 'e': 'èéêëēĕėęě', 'g': 'ĝğġģ', 'h': 'ĥħ', 'i': 'ìíîïĩīĭįı', 'j': 'ĵ', 'k': 'ķ', 'l': 'ĺļľł',
  'n': 'ñńņň', 'o': 'òóôõöøōŏő', 'r': 'ŕŗř', 's': 'śŝşšș', 't': 'ţťț', 'u': 'ùúûüũūŭůűų', 'w': 'ŵ', 'y': 'ýÿŷ', 'z': 'źżž',
};
final _toPlain = {for (final e in _plain.entries) for (final c in e.value.runes) c: e.key.codeUnitAt(0)};

/// Małe litery bez polskich znaków i akcentów: „Łódź” → „lodz”. Długość tekstu się nie zmienia.
String fold(String s) {
  s = s.toLowerCase();
  for (var i = 0; i < s.length; i++) {
    if (s.codeUnitAt(i) > 127) return String.fromCharCodes([for (final c in s.codeUnits) _toPlain[c] ?? c]);
  }
  return s;
}

enum Kind { history, bookmark }

/// Strona znana Lunie; `visits` – ile razy otwarta, `t` – kiedy ostatnio (milisekundy).
class Page {
  final String url;
  String title;
  double visits;
  int t;
  Kind kind;
  Page(this.url, this.title, this.visits, this.t, [this.kind = Kind.history]);
}

class _Row {
  final Page p;
  final String host, full;
  String title;
  double usage = 0;
  _Row(this.p, this.host, this.full, this.title);
  String get path => full.substring(host.length);
}

class _Host {
  final String name;
  String url = '', title = '';
  double visits = 0, usage = 0, best = -1;
  int t = 0;
  bool sure = false;
  _Host(this.name);
}

class _Past {
  String text;
  final String key;
  double visits = 0, usage = 0;
  int t = 0;
  _Past(this.text, this.key);
}

/// Adres http(s) → (schemat, host jak w adresie, host bez „www.”, reszta od „/”).
({String scheme, String raw, String host, String rest})? _parts(String url) {
  final i = url.indexOf('://');
  if (i < 0) return null;
  final sch = url.substring(0, i);
  if (sch != 'http' && sch != 'https') return null;
  final r = url.substring(i + 3), e = r.indexOf(RegExp('[/?#]'));
  final raw = r.substring(0, e < 0 ? r.length : e).split('@').last;
  if (raw.isEmpty) return null;
  return (scheme: sch, raw: raw, host: raw.startsWith('www.') ? raw.substring(4) : raw, rest: e < 0 ? '' : r.substring(e));
}

String _unquote(String s) {
  try {
    return Uri.decodeQueryComponent(s);
  } catch (_) {
    return s;
  }
}

/// Szukany tekst z adresu wyników wyszukiwarki; null – to zwykła strona.
String? queryOf(String url) {
  final p = _parts(url);
  if (p == null) return null;
  final i = p.rest.indexOf('?');
  if (i < 0) return null;
  final path = p.rest.substring(0, i), h = p.host;
  final key = switch (h) {
    'search.brave.com' || 'duckduckgo.com' || 'qwant.com' || 'perplexity.ai' => 'q',
    'bing.com' || 'ecosia.org' when path == '/search' => 'q',
    _ when h.startsWith('google.') && path == '/search' => 'q',
    'startpage.com' => 'query',
    'search.yahoo.com' => 'p',
    'yandex.com' || 'yandex.ru' => 'text',
    _ => null,
  };
  if (key == null) return null;
  for (final x in p.rest.substring(i + 1).split('#').first.split('&')) {
    if (!x.startsWith('$key=')) continue;
    final v = _unquote(x.substring(key.length + 1)).trim().replaceAll(RegExp(r'\s+'), ' ');
    return v.isEmpty || v.length > 120 ? null : v;
  }
  return null;
}

/// Klucz strony do porównań: bez „www.”, końcowego „/”, kotwicy i znaczników reklam.
String pageKey(String url) {
  final p = _parts(url);
  if (p == null) return url;
  var rest = p.rest;
  final h = rest.indexOf('#');
  if (h >= 0 && !rest.startsWith('#/', h) && !rest.startsWith('#!', h)) rest = rest.substring(0, h);
  final i = rest.indexOf('?');
  var path = i < 0 ? rest : rest.substring(0, i);
  while (path.endsWith('/')) {
    path = path.substring(0, path.length - 1);
  }
  final q = i < 0 ? '' : rest.substring(i + 1).split('&').where((x) => x.isNotEmpty && !x.startsWith('utm_') && !x.startsWith('fbclid=') && !x.startsWith('gclid=')).join('&');
  return '${p.host.toLowerCase()}$path${q.isEmpty ? '' : '?$q'}';
}

/// Częstość i świeżość razem: strona otwierana codziennie wygrywa z otwartą raz, a po dwóch tygodniach przerwy traci połowę.
double _usage(double visits, int t, int now) => log(1 + visits) * (0.25 + 0.75 * pow(0.5, max(0, now - t) / 86400000 / 14));

bool _alnum(int c) => (c >= 48 && c <= 57) || (c >= 97 && c <= 122) || c > 127;

/// 2 – od początku słowa, 1 – w środku, 0 – brak.
int _atWord(String hay, String w) {
  var best = 0;
  for (var i = hay.indexOf(w); i >= 0; i = hay.indexOf(w, i + 1)) {
    if (i == 0 || !_alnum(hay.codeUnitAt(i - 1))) return 2;
    best = 1;
  }
  return best;
}

final _spaces = RegExp(r'\s+');
List<String> _words(String q) => q.split(_spaces).where((w) => w.isNotEmpty).toList();
String _bare(String w) => w.replaceFirst(RegExp(r'^(https?://)?(www\.)?'), '');

/// Czy każde wpisane słowo zaczyna jakieś słowo tytułu albo adresu (otwarte karty).
bool fits(String q, String title, String url) {
  final t = fold(title), p = _parts(url), u = p == null ? fold(url) : fold(p.host + _unquote(p.rest)), l = _words(fold(q));
  return l.isNotEmpty && l.every((w) => switch (max(_atWord(t, w), _atWord(u, w))) { 2 => true, 1 => w.length >= 3, _ => false });
}

class Index {
  final _rows = <_Row>[];
  final _hosts = <_Host>[];
  final _past = <_Past>[];

  Index(Iterable<Page> pages, int now) {
    final seen = <String, _Row>{}, hosts = <String, _Host>{}, past = <String, _Past>{};
    for (final p in pages) {
      final q = queryOf(p.url);
      if (q != null) {
        final x = past.putIfAbsent(fold(q), () => _Past(q, fold(q)));
        x.visits += p.visits;
        if (p.t > x.t) {
          x.t = p.t;
          x.text = q;
        }
        continue;
      }
      final a = _parts(p.url);
      if (a == null) continue;
      final r = seen[pageKey(p.url)];
      if (r == null) {
        final host = fold(a.host);
        seen[pageKey(p.url)] = _Row(p, host, host + fold(_unquote(a.rest)), fold(p.title));
        continue;
      }
      r.p.visits += p.visits;
      r.p.t = max(r.p.t, p.t);
      if (r.p.kind == Kind.history) r.p.kind = p.kind;
      if (r.title.isEmpty) {
        r.p.title = p.title;
        r.title = fold(p.title);
      }
    }
    _rows.addAll(seen.values);
    for (final r in _rows) {
      r.usage = _usage(r.p.visits, r.p.t, now);
      final a = _parts(r.p.url)!, root = a.rest.isEmpty || a.rest == '/';
      final h = hosts.putIfAbsent(r.host, () => _Host(r.host));
      h.visits += r.p.visits;
      h.t = max(h.t, r.p.t);
      h.sure |= root && r.p.kind == Kind.bookmark;
      if (root) h.title = r.p.title;
      final b = r.usage + (root ? 100 : 0);
      if (b > h.best) {
        h.best = b;
        h.url = '${a.scheme}://${a.raw}/';
      }
    }
    _hosts.addAll(hosts.values);
    _past.addAll(past.values);
    for (final h in _hosts) {
      h.usage = _usage(h.visits, h.t, now) + (h.sure ? 0.7 : 0);
    }
    for (final x in _past) {
      x.usage = _usage(x.visits, x.t, now);
    }
  }

  /// Jak dobrze strona pasuje do jednego słowa; 0 – wcale.
  static double _word(_Row r, String w) {
    if (r.full.startsWith(w)) return 10;
    final long = w.length >= 3, h = _atWord(r.host, w), t = _atWord(r.title, w);
    if (r.title.startsWith(w) || h == 2) return 7;
    if (t == 2) return 6;
    final p = _atWord(r.path, w);
    if (p == 2 && long) return 3;
    if (long && (h == 1 || t == 1)) return 2;
    return long && p == 1 ? 1 : 0;
  }

  static double _score(_Row r, List<String> words, String joined) {
    var m = 0.0;
    for (final w in words) {
      final s = _word(r, w);
      if (s == 0) {
        m = 0;
        break;
      }
      m += s / words.length;
    }
    if (m == 0 && words.length > 1 && r.host.startsWith(joined)) m = 8;
    final root = r.path.isEmpty || r.path == '/';
    return m * (0.5 + r.usage) * (r.p.kind == Kind.bookmark ? 1.15 : 1) * (root ? 1.2 : r.full.length > 100 ? 0.8 : 1);
  }

  static List<T> _best<T>(Iterable<(double, T)> l) => (l.toList()..sort((a, b) => b.$1.compareTo(a.$1))).map((x) => x.$2).toList();

  /// Strony pasujące do tekstu, od najtrafniejszej; najwyżej dwie z jednej witryny.
  List<Page> pages(String q, int max) {
    final words = _words(fold(q)).map(_bare).where((w) => w.isNotEmpty).toList(), joined = words.join();
    if (words.isEmpty) return [];
    final n = <String, int>{};
    return _best([for (final r in _rows) (_score(r, words, joined), r)].where((x) => x.$1 > 0))
        .where((r) => (n[r.host] = (n[r.host] ?? 0) + 1) <= 2)
        .take(max)
        .map((r) => r.p)
        .toList();
  }

  /// Wcześniejsze wyszukiwania pasujące do tekstu (pusty – ostatnie).
  List<String> past(String q, int max) {
    q = fold(q.trim());
    double score(_Past x) => x.key == q
        ? 0
        : x.key.startsWith(q)
            ? 2 * x.usage
            : q.length >= 3 && _words(q).every((w) => _atWord(x.key, w) == 2)
                ? x.usage
                : 0;
    return _best([for (final x in _past) (q.isEmpty ? x.t.toDouble() : score(x), x)].where((x) => q.isEmpty || x.$1 > 0)).take(max).map((x) => x.text).toList();
  }

  /// Najczęściej otwierane witryny: (nazwa, adres).
  List<(String, String)> top(int max) =>
      _best([for (final h in _hosts) if (h.sure || h.visits >= 2) (h.usage, h)]).take(max).map((h) => (h.title.isEmpty ? h.name : h.title, h.url)).toList();

  /// Dopełnienie adresu: „you” → („youtube.com”, adres strony). Tylko witryny, które naprawdę są w użyciu.
  (String, String)? inline(String typed) {
    if (typed.isEmpty || typed.codeUnits.any((c) => c <= 32 || c > 126)) return null;
    final rest = _bare(typed.toLowerCase());
    if (rest.isEmpty) return null;
    if (!rest.contains('/')) {
      _Host? h;
      for (final x in _hosts) {
        if (x.name.startsWith(rest) && (x.sure || x.visits >= (rest.length == 1 ? 5 : 2)) && (h == null || x.usage > h.usage)) h = x;
      }
      // to samo słowo częściej jest szukane niż otwierane – wtedy bez dopełniania
      if (h == null || _past.any((x) => x.key == rest && x.usage >= h!.usage)) return null;
      return (typed + h.name.substring(rest.length), h.url);
    }
    (double, String, String)? best;
    for (final r in _rows) {
      if (best != null && best.$1 >= r.usage) continue;
      final a = _parts(r.p.url)!, full = a.host + a.rest;
      if (!full.toLowerCase().startsWith(rest) || full.codeUnits.any((c) => c > 126) || (full.contains(RegExp('[?#]')) && !rest.contains(RegExp('[?#]')))) continue;
      final i = full.indexOf('/', rest.length), end = i < 0 ? full.length : i + 1;
      best = (r.usage, typed + full.substring(rest.length, end), '${a.scheme}://${a.raw}${full.substring(a.host.length, end)}');
    }
    return best == null ? null : (best.$2, best.$3);
  }
}
