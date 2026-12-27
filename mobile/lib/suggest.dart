// Podpowiedzi pod polem adresu – tak samo jak w Lunie na komputerze: karty, historia i zakładki od razu (kolejność z rank.dart),
// a propozycje z sieci po chwili pisania. Tekst trafia wtedy do wybranej wyszukiwarki, nigdy z karty prywatnej.
// Wyłączysz to w Ustawieniach → „Podpowiedzi z sieci”.
import 'dart:async';
import 'dart:convert';
import 'dart:io';

import 'answer.dart';
import 'plus.dart';
import 'rank.dart';
import 'region.dart';
import 'state.dart';

const _endpoints = {
  'Brave': 'https://search.brave.com/api/suggest?q=',
  'Google': 'https://suggestqueries.google.com/complete/search?client=chrome&q=',
  'DuckDuckGo': 'https://duckduckgo.com/ac/?type=list&q=',
  'Startpage': 'https://www.startpage.com/osuggestions?q=',
  'Ecosia': 'https://ac.ecosia.org/autocomplete?type=list&q=',
  'Bing': 'https://api.bing.com/osjson.aspx?query=',
};

/// Język i region w zapytaniu o podpowiedzi. Bez nich Brave odpowiada po angielsku („krak” → „kraken”).
String suggestParams(String engine, String lang, String country) => switch (engine) {
      'Brave' => '&country=${country.toLowerCase()}&lang=${lang.split('-').first}-${country.toLowerCase()}',
      'Google' => '&hl=$lang&gl=$country&ie=utf-8&oe=utf-8',
      _ => searchParams(engine, lang, country),
    };

final _client = HttpClient()..connectionTimeout = const Duration(seconds: 4);

/// Podpowiedź z sieci: tekst albo adres strony z tytułem.
class Net {
  final String text, url;
  const Net(this.text, [this.url = '']);
}

/// Ostatnie odpowiedzi – powrót do tego samego tekstu nie pyta drugi raz. Tylko w pamięci.
final _cache = <String, List<Net>>{};
List<Net>? cachedNet(String engine, String q) => _cache['$engine\n$q'];
void rememberNet(String engine, String q, List<Net> l) {
  if (_cache.length >= 80) _cache.remove(_cache.keys.first);
  if (l.isNotEmpty) _cache['$engine\n$q'] = l;
}

List<Net> parseNet(dynamic j) {
  if (j is! List || j.length < 2 || j[1] is! List) return [];   // OpenSearch: ["zapytanie", ["podpowiedź", …], ["opis", …]]
  final l = j[1] as List, titles = j.length > 2 && j[2] is List ? j[2] as List : const [];
  final kinds = j.length > 4 && j[4] is Map && j[4]['google:suggesttype'] is List ? j[4]['google:suggesttype'] as List : const [];
  final out = <Net>[];
  for (var i = 0; i < l.length && out.length < 10; i++) {
    final x = l[i];
    if (x is! String || x.trim().isEmpty) continue;
    if (i < kinds.length && kinds[i] == 'NAVIGATION') {
      final n = i < titles.length ? '${titles[i]}' : '';
      out.add(Net(n.isEmpty ? x : n, x));
    } else {
      out.add(Net(x));
    }
  }
  return out;
}

/// Dłuższy tekst (wklejony akapit) nie idzie do wyszukiwarki po podpowiedzi.
const longestNet = 200;

/// Po błędzie albo braku sieci Luna przez chwilę nie pyta: kolejno 2, 5 i 15 sekund.
final _clock = Stopwatch()..start();
int _fails = 0, _quiet = 0;
bool get netResting => _clock.elapsedMilliseconds < _quiet;
void wakeNet() => _fails = _quiet = 0;

/// Podpowiedzi z sieci; null – nie udało się ich pobrać (albo trwa przerwa po błędzie), więc zostają te, które już są.
Future<List<Net>?> netSuggestions(String engine, String q, {String params = ''}) async {
  final at = _endpoints[engine];
  if (at == null) return [];
  if (netResting) return null;
  HttpClientRequest? req;
  Future<List<Net>> ask() async {
    final r = req = await _client.getUrl(Uri.parse(at + Uri.encodeQueryComponent(q) + params)), res = await r.close();
    if (res.statusCode != 200) throw HttpException('${res.statusCode}');
    return parseNet(jsonDecode(await res.transform(const Utf8Decoder(allowMalformed: true)).join()));
  }

  try {
    final l = await ask().timeout(const Duration(seconds: 4));
    wakeNet();
    rememberNet(engine, q, l);
    return l;
  } catch (_) {
    req?.abort();
    if (!netResting) {
      _quiet = _clock.elapsedMilliseconds + const [2000, 5000, 15000][_fails];
      if (_fails < 2) _fails++;
    }
    return null;
  }
}

enum HintKind { go, url, search, past, tab, answer, read }

/// Jeden wiersz podpowiedzi.
class Hint {
  final HintKind kind;
  final String text, sub, url;

  /// Ile początkowych znaków już wpisano – reszta jest pogrubiona.
  final int head;

  /// Pochodzi z historii, więc można go z niej usunąć.
  final bool del;

  /// Miejsce znalezione w treści przeczytanej strony.
  final ReadHit? read;
  const Hint(this.kind, this.text, {this.sub = '', this.url = '', this.head = 0, this.del = false, this.read});
}

/// Historia i zakładki gotowe do oceny.
Index indexOf(LunaState s) => Index([
      for (final e in s.bookmarks) Page(e.url, e.title, 0, 0, Kind.bookmark),
      for (final e in s.history) Page(e.url, e.title, e.visits.toDouble(), e.time),
    ], DateTime.now().millisecondsSinceEpoch);

/// Tekst dla wyszukiwarki; po słowie kluczowym aplikacji tylko to, co po nim. Pusty – nie ma o co pytać.
String netText(String typed) {
  final q = typed.trim(), i = q.indexOf(' ');
  return !appKeywords.containsKey(q.split(' ').first.toLowerCase()) ? q : i < 0 ? '' : q.substring(i + 1).trim();
}

int _head(String text, String q) => q.isNotEmpty && text.length > q.length && fold(text.substring(0, q.length)) == fold(q) ? q.length : 0;

/// Podpowiedzi dla tekstu. Pierwsza to działanie klawisza „Idź”; `done` – dopełniony adres z pola.
List<Hint> hintsFor(LunaState s, Index idx, String typed, {required bool private, String self = '', (String, String)? done, List<Net> net = const [], List<ReadHit> reads = const []}) {
  final q = typed.trim();
  if (q.isEmpty) return [];
  final kw = q.split(' ').first.toLowerCase();
  if (appKeywords.containsKey(kw)) {   // słowo kluczowe aplikacji: najpierw wyszukiwanie w niej, podpowiedzi też do niej
    final t = netText(q), url = s.resolve(q), name = hostOf(url);
    return [
      Hint(HintKind.url, t.isEmpty ? name : t, sub: t.isEmpty ? 'Otwórz stronę' : 'Szukaj w $name', url: url),
      for (final x in net.where((x) => x.url.isEmpty && fold(x.text) != fold(t)).take(7)) Hint(HintKind.search, x.text, sub: name, url: s.resolve('$kw ${x.text}'), head: _head(x.text, t)),
    ];
  }
  final out = <Hint>[], urls = <String>{}, said = {fold(q)}, find = 'Szukaj w ${s.engine}', go = s.resolve(q), web = queryOf(go) == null;
  if (done != null) {
    out.add(Hint(HintKind.url, done.$1, sub: 'Otwórz stronę', url: done.$2, head: q.length));
    urls.add(pageKey(done.$2));
    if (!q.contains('.')) out.add(Hint(HintKind.go, q, sub: find));
  } else {
    out.add(Hint(HintKind.go, q, sub: web ? 'Otwórz adres' : find, url: web ? go : ''));
    if (web) urls.add(pageKey(go));
  }
  final a = answer(q);
  if (a != null) out.add(Hint(HintKind.answer, a, sub: 'Kopiuj wynik'));
  for (final t in s.tabs.where((t) => t.id != self && t.private == private && !t.isHome && !Plus.i.behind.contains(t.id) && fits(q, t.title, t.url)).take(2)) {
    out.add(Hint(HintKind.tab, t.title.isEmpty ? t.url : t.title, sub: 'Przejdź do karty', url: t.id));
    urls.add(pageKey(t.url));
  }
  var n = q.length < 2 || net.isNotEmpty ? 3 : 5;
  for (final p in idx.pages(q, 8)) {
    if (n == 0) break;
    if (!urls.add(pageKey(p.url))) continue;
    n--;
    out.add(Hint(HintKind.url, p.title.isEmpty ? p.url : p.title, sub: hostOf(p.url), url: p.url, del: p.kind == Kind.history));
  }
  for (final x in idx.past(q, net.isEmpty ? 4 : 2)) {
    said.add(fold(x));
    out.add(Hint(HintKind.past, x, head: _head(x, q), del: true));
  }
  for (final h in reads) {
    out.add(Hint(HintKind.read, h.title, url: h.url, read: h));
  }
  for (final x in net) {
    if (out.length >= 10) break;
    if (x.url.isEmpty ? !said.add(fold(x.text)) : !urls.add(pageKey(x.url))) continue;
    out.add(x.url.isEmpty ? Hint(HintKind.search, x.text, head: _head(x.text, q)) : Hint(HintKind.url, x.text, sub: hostOf(x.url), url: x.url));
  }
  return out;
}

/// Zanim coś wpiszesz: ostatnie wyszukiwania i najczęstsze strony. W karcie prywatnej nic.
List<Hint> startHints(Index idx) => [
      for (final x in idx.past('', 4)) Hint(HintKind.past, x, del: true),
      for (final (name, url) in idx.top(5)) Hint(HintKind.url, name, sub: name == hostOf(url) ? '' : hostOf(url), url: url),
    ];

/// Usuwa podpowiedź z historii: stronę albo wcześniejsze wyszukiwanie.
void removeHint(LunaState s, Hint h) {
  if (h.kind == HintKind.past) {
    s.history.removeWhere((e) => fold(queryOf(e.url) ?? '') == fold(h.text));
  } else {
    s.history.removeWhere((e) => pageKey(e.url) == pageKey(h.url));
    Plus.i.reads.forget((u) => pageKey(u) == pageKey(h.url));
  }
  s.changed();
}
