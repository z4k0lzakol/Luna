// Nowsze funkcje, te same co na komputerze: Twoja noc, Kurtyna, Ciasteczka bez pytania, Żywe kafelki i szukanie w treści
// przeczytanych stron. Wszystko leży w plikach aplikacji na tym telefonie; z kart prywatnych nic tu nie trafia.
import 'dart:async';
import 'dart:convert';
import 'dart:io';
import 'dart:math';

import 'package:flutter/foundation.dart';
import 'package:path_provider/path_provider.dart';

import 'rank.dart' show fold;
import 'state.dart' show hostOf;

/// Przełączniki funkcji: klucz → (nazwa, opis, domyślnie).
const plusFeatures = <String, (String, String, bool)>{
  'your_night': ('Twoja noc', 'Księżyc z wybranego dnia, na przykład urodzin: jego faza, oświetlona część tarczy i plakat. Otworzysz go z menu Luny.', true),
  'curtain': ('Kurtyna', 'Przed pokazaniem komuś ekranu chowa pozostałe karty, widgety i podpowiedzi z historii. Opuścisz ją z menu Luny, a gdy ekran jest nagrywany albo udostępniany, Luna sama ją zaproponuje.', true),
  'consent': ('Ciasteczka bez pytania', 'Luna sama odmawia zgody na reklamy i śledzenie w okienkach, które rozpoznaje. Nigdy nie klika zgody, a nierozpoznane okienko zostawia bez zmian.', true),
  'live_tiles': ('Żywe kafelki', 'Kawałek dowolnej strony przypięty do ekranu głównego. Odświeża się tylko wtedy, gdy widać ekran główny.', true),
  'recall': ('Szukanie w treści stron', 'Luna zapamiętuje tekst czytanych stron, żeby znaleźć je później po kilku słowach. Tekst zostaje na tym telefonie i znika razem z historią. Karty prywatne, banki, poczta i strony z logowaniem są pomijane.', false),
};

/// Forma liczby mnogiej: 1 karta, 3 karty, 5 kart.
String counted(int n, String one, String few, String many) =>
    '$n ${n == 1 ? one : n % 10 >= 2 && n % 10 <= 4 && (n % 100 < 12 || n % 100 > 14) ? few : many}';

int _sec() => DateTime.now().millisecondsSinceEpoch ~/ 1000;

// ---------------------------------------------------------------- Twoja noc
/// Kąt między Księżycem a Słońcem: 0 – nów, 90 – pierwsza kwadra, 180 – pełnia (ten sam wzór co na komputerze).
double phaseAngle(DateTime t) {
  final c = (t.millisecondsSinceEpoch / 86400000 + 2440587.5 - 2451545) / 36525;
  final d = 297.8501921 + 445267.1114034 * c, m = 357.5291092 + 35999.0502909 * c, a = 134.9633964 + 477198.8675055 * c;
  double s(double x) => sin(x * pi / 180);
  return (d + 6.289 * s(a) - 2.1 * s(m) + 1.274 * s(2 * d - a) + 0.658 * s(2 * d) + 0.214 * s(2 * a) + 0.11 * s(d)) % 360;
}

const _of = ['stycznia', 'lutego', 'marca', 'kwietnia', 'maja', 'czerwca', 'lipca', 'sierpnia', 'września', 'października', 'listopada', 'grudnia'];
const _roman = ['i', 'ii', 'iii', 'iv', 'v', 'vi', 'vii', 'viii', 'ix', 'x', 'xi', 'xii'];
const _short = ['sty', 'lut', 'mar', 'kwi', 'maj', 'cze', 'lip', 'sie', 'wrz', 'paz', 'lis', 'gru'];

/// Jeden dzień kalendarza i jego Księżyc o 21:00.
class Night {
  final int y, m, d;
  const Night(this.y, this.m, this.d);
  factory Night.of(DateTime t) => Night(t.year, t.month, t.day);
  static Night today() => Night.of(DateTime.now());

  /// Dzień zapisany słowami albo liczbami: „14 lutego 1998”, „14.02.1998”, „14 II 98”, „1998-02-14”.
  static Night? read(String s) {
    final p = fold(s).split(RegExp(r'[^a-z0-9]+')).where((x) => !const {'', 'r', 'roku', 'dnia'}.contains(x)).toList();
    if (p.length != 3) return null;
    final (ys, ds) = p[0].length == 4 ? (p[0], p[2]) : (p[2], p[0]);
    var m = int.tryParse(p[1]) ?? _roman.indexOf(p[1]) + 1;
    if (m == 0) m = _short.indexWhere(p[1].startsWith) + 1;
    final d = int.tryParse(ds), n = int.tryParse(ys);
    if (m < 1 || m > 12 || d == null || n == null || (ys.length != 4 && ys.length != 2)) return null;
    final y = ys.length == 4 ? n : (2000 + n > DateTime.now().year ? 1900 + n : 2000 + n);
    final t = DateTime.utc(y, m, d);
    return y >= 1600 && y < 2400 && t.month == m && t.day == d ? Night(y, m, d) : null;
  }

  static Night? fromIso(String s) => s.isEmpty ? null : read(s);
  String get iso => '$y-${m.toString().padLeft(2, '0')}-${d.toString().padLeft(2, '0')}';
  String get text => '$d ${_of[m - 1]} $y';
  int get number => DateTime.utc(y, m, d).millisecondsSinceEpoch ~/ 86400000;
  double at(int hour) => phaseAngle(DateTime(y, m, d, hour));
  double get angle => at(21);

  /// Oświetlona część tarczy w procentach.
  int get lit => ((1 - cos(angle * pi / 180)) * 50).round();

  /// Nazwa jak w kalendarzu: pełnia, nów i kwadry w dniu, w którym wypadają, a poza nimi według wieczornej tarczy.
  String get phase {
    final a = at(0), b = at(24);
    for (final (q, n) in const [(0.0, 'Nów'), (90.0, 'Pierwsza kwadra'), (180.0, 'Pełnia'), (270.0, 'Ostatnia kwadra')]) {
      if ((q - a) % 360 < (b - a) % 360) return n;
    }
    return switch (angle) {
      < 8 || > 352 => 'Nów',
      < 82 => 'Przybywający sierp',
      < 98 => 'Pierwsza kwadra',
      < 172 => 'Przybywa do pełni',
      < 188 => 'Pełnia',
      < 262 => 'Ubywa po pełni',
      < 278 => 'Ostatnia kwadra',
      _ => 'Ubywający sierp',
    };
  }

  /// Najbliższy rok, w którym tego samego dnia świeci taki sam Księżyc (różnica do 8°, czyli niecały dzień).
  int? again(Night now) {
    final from = max(y, now.y);
    for (var n = from; n < from + 60; n++) {
      final x = Night(n, m, d), t = DateTime.utc(n, m, d);
      if (n == y || x.number <= now.number || t.month != m) continue;
      if (((x.angle - angle + 540) % 360 - 180).abs() < 8) return n;
    }
    return null;
  }

  String light(Night now) {
    if (lit < 3) return 'Tarczy prawie nie widać na niebie.';
    return '${number < now.number ? 'Świeciło' : number == now.number ? 'Świeci' : 'Będzie świecić'} $lit% tarczy.';
  }

  String poster(Night now) => number < now.number ? 'świecił tamtej nocy' : number == now.number ? 'świeci tej nocy' : 'zaświeci tamtej nocy';
}

// ---------------------------------------------------------------- Żywe kafelki
const maxClips = 6;
const clipEvery = {1: 'co minutę', 5: 'co 5 minut', 15: 'co 15 minut', 30: 'co 30 minut', 60: 'co godzinę'};

/// Przypięty kawałek strony; `w`, `h` – jego rozmiar na stronie, `page` – szerokość strony przy przypinaniu.
class LiveClip {
  final int id;
  final String url, name, sel, alt;
  final int idx, page;
  int w, h, every, at, tried, fails;
  LiveClip({required this.id, required this.url, required this.name, required this.sel, this.alt = '', this.idx = 0, this.page = 390, this.w = 0, this.h = 0, this.every = 15, this.at = 0, this.tried = 0, this.fails = 0});
  bool due(int now) => now - tried >= 60 * max(every, fails > 0 ? min(fails * 5, 60) : 0);
  Map<String, dynamic> toJson() => {'id': id, 'u': url, 'n': name, 's': sel, 'a': alt, 'i': idx, 'p': page, 'w': w, 'h': h, 'e': every, 't': at, 'd': tried, 'f': fails};
  static LiveClip? from(dynamic m) {
    try {
      final c = LiveClip(id: m['id'] as int, url: m['u'] as String, name: m['n'] as String, sel: m['s'] as String, alt: m['a'] as String, idx: m['i'] as int, page: m['p'] as int, w: m['w'] as int, h: m['h'] as int,
          every: clipEvery.containsKey(m['e']) ? m['e'] as int : 15, at: m['t'] as int, tried: m['d'] as int, fails: m['f'] as int);
      return c.url.startsWith('http') ? c : null;
    } catch (_) {
      return null;
    }
  }
}

/// Kiedy kafelek ostatnio się odświeżył.
String clipAge(int at, int now) {
  final s = max(0, now - at);
  if (at == 0) return 'czeka na stronę';
  if (s < 60) return 'przed chwilą';
  if (s < 3600) return '${s ~/ 60} min temu';
  if (s < 86400) return '${s ~/ 3600} godz. temu';
  return s < 172800 ? 'wczoraj' : '${s ~/ 86400} dni temu';
}

// ---------------------------------------------------------------- Szukanie w treści stron
const _pageMax = 24000, _total = 4 << 20, _keepDays = 365;
String pageOf(String url) => url.split('#').first;

const _never = [
  'ipko.pl', 'pkobp.pl', 'ing.pl', 'pekao24.pl', 'pekao.com.pl', 'santander.pl', 'revolut.com', 'wise.com', 'blik.com', 'paypal.com', 'payu.pl', 'przelewy24.pl', 'tpay.com', 'stripe.com', 'xtb.com', 'binance.com', 'coinbase.com',
  'gmail.com', 'outlook.com', 'live.com', 'office.com', 'icloud.com', 'proton.me', 'messenger.com', 'facebook.com', 'instagram.com', 'whatsapp.com', 'telegram.org', 'discord.com', 'slack.com', 'linkedin.com', 'chatgpt.com', 'claude.ai',
  'gov.pl', 'zus.pl', 'mojeid.pl', 'medicover.pl', 'luxmed.pl', 'znanylekarz.pl',
];
const _neverPart = {'mail', 'poczta', 'webmail', 'login', 'logowanie', 'konto', 'account', 'accounts', 'auth', 'sso', 'secure', 'moj', 'my', 'docs', 'drive', 'calendar', 'meet', 'teams', 'chat', 'gemini', 'pay', 'checkout', 'intranet'};
const _neverPath = {'login', 'logowanie', 'signin', 'sign-in', 'konto', 'account', 'accounts', 'checkout', 'koszyk', 'cart', 'zamowienie', 'platnosc', 'payment', 'inbox', 'messages', 'wiadomosci-prywatne', 'admin', 'wp-admin'};

/// Strony, których treści Luna nie zapamiętuje: pieniądze, poczta, rozmowy, zdrowie, urzędy, dokumenty i logowanie.
bool readable(String url) {
  if (!url.startsWith('http://') && !url.startsWith('https://')) return false;
  final h = hostOf(url).toLowerCase();
  if (!h.contains('.') || RegExp(r'^[\d.]+$').hasMatch(h) || h.contains('bank')) return false;
  if (_never.any((d) => h == d || h.endsWith('.$d')) || h.split('.').any(_neverPart.contains)) return false;
  return !(Uri.tryParse(url)?.path ?? '').toLowerCase().split('/').any(_neverPath.contains);
}

/// Zwija odstępy; koniec wiersza zostaje jako granica zdania.
String tidy(String s, int max) {
  final t = s.replaceAll('\u200b', ' ').replaceAll(RegExp(r'\s*\n\s*'), '\n').replaceAll(RegExp(r'[^\S\n]+'), ' ').trim();
  return t.length > max ? t.substring(0, max) : t;
}

String _key(String s) => fold(s.replaceAll('\n', ' '));

class Read {
  final String url, title, text, key;
  final int t;
  Read(this.url, this.title, this.text, this.t, [String? key]) : key = key ?? _key(text);
}

/// Znalezione miejsce: skrót z zakresami do podświetlenia i całe zdanie, do którego strona ma się przewinąć.
class ReadHit {
  final String url, title, snip, sentence, words;
  final int t;
  final List<(int, int)> marks;
  const ReadHit(this.url, this.title, this.t, this.snip, this.marks, this.sentence, this.words);
  String get day => dayName(t);
}

String dayName(int t, [DateTime? now]) {
  final d = DateTime.fromMillisecondsSinceEpoch(t * 1000), n = now ?? DateTime.now();
  final days = DateTime.utc(n.year, n.month, n.day).difference(DateTime.utc(d.year, d.month, d.day)).inDays;
  if (days <= 0) return 'dziś';
  if (days == 1) return 'wczoraj';
  if (days < 7) return const ['poniedziałek', 'wtorek', 'środa', 'czwartek', 'piątek', 'sobota', 'niedziela'][d.weekday - 1];
  return '${d.day} ${_of[d.month - 1]}${d.year == n.year ? '' : ' ${d.year}'}';
}

List<(String, String, String, int, String)> _loadReads((String, int) q) {
  final out = <(String, String, String, int, String)>[];
  for (final f in Directory(q.$1).listSync().whereType<File>().where((f) => f.path.endsWith('.json'))) {
    final day = int.tryParse(f.uri.pathSegments.last.replaceAll('.json', ''));
    if (day == null) continue;
    if (day < q.$2 - _keepDays) {
      f.deleteSync();
      continue;
    }
    try {
      for (final x in jsonDecode(f.readAsStringSync()) as List) {
        final text = x['x'] as String;
        out.add((x['u'] as String, x['n'] as String, text, x['t'] as int, _key(text)));
      }
    } catch (_) {}
  }
  return out..sort((a, b) => b.$4.compareTo(a.$4));
}

class Reads {
  final List<Read> list = [];
  final _dirty = <int>{};
  Directory? dir;
  Future<void>? _loading;
  static int _day(int t) => t ~/ 86400;
  int get bytes => list.fold(0, (n, r) => n + r.text.length + r.title.length + r.url.length);

  /// Wczytuje zapisane strony poza głównym wątkiem.
  Future<void> open(Directory d) => _loading ??= () async {
        dir = d;
        try {
          await d.create(recursive: true);
          final l = await compute(_loadReads, (d.path, _day(_sec()))), have = {for (final r in list) r.url};
          for (final (u, n, x, t, k) in l) {
            have.contains(u) ? _dirty.add(_day(t)) : list.add(Read(u, n, x, t, k));
          }
        } catch (e) {
          debugPrint('Luna: przeczytane strony: $e');
        }
      }();

  bool add(String url, String title, String text, int t) {
    final x = tidy(text, _pageMax), u = pageOf(url);
    if (x.length < 160) return false;
    list.removeWhere((r) {
      if (r.url == u) _dirty.add(_day(r.t));
      return r.url == u;
    });
    list.insert(0, Read(u, tidy(title, 200).replaceAll('\n', ' '), x, t));
    _dirty.add(_day(t));
    var sum = list.fold(0, (n, r) => n + r.text.length);
    while (sum > _total && list.length > 1) {
      final r = list.removeLast();
      sum -= r.text.length;
      _dirty.add(_day(r.t));
    }
    return true;
  }

  Future<void> save() async {
    if (_dirty.isEmpty || dir == null) return;
    await _loading;
    final days = _dirty.toList();
    _dirty.clear();
    for (final day in days) {
      final f = File('${dir!.path}/$day.json'), mine = [for (final r in list) if (_day(r.t) == day) {'u': r.url, 'n': r.title, 'x': r.text, 't': r.t}];
      try {
        if (mine.isEmpty) {
          if (f.existsSync()) await f.delete();
        } else {
          final tmp = File('${f.path}.tmp');
          await tmp.writeAsString(jsonEncode(mine), flush: true);
          await tmp.rename(f.path);
        }
      } catch (_) {
        _dirty.add(day);
      }
    }
  }

  /// Zapomina strony usunięte z historii.
  Future<void> forget(bool Function(String url) gone) async {
    await _loading;
    final n = list.length;
    list.removeWhere((r) {
      final g = gone(r.url);
      if (g) _dirty.add(_day(r.t));
      return g;
    });
    if (list.length != n) await save();
  }

  /// Usuwa cały zapamiętany tekst, także gdy funkcja jest wyłączona i nic nie jest wczytane.
  Future<void> clear() async {
    await forget((_) => true);
    try {
      for (final f in (dir?.existsSync() ?? false) ? dir!.listSync().whereType<File>() : const <File>[]) {
        await f.delete();
      }
    } catch (_) {}
  }

  /// Strony, w których treści są wpisane słowa: najpierw dokładnie ten ciąg, potem słowa stojące blisko siebie.
  List<ReadHit> search(String query, int n) {
    final s = _Search(query);
    if (s.ready) list.forEach(s.look);
    return s.best(n);
  }

  /// To samo po kawałku, żeby pisanie zostało płynne; null – w trakcie zmienił się tekst (`stop`).
  Future<List<ReadHit>?> find(String query, int n, bool Function() stop) async {
    final s = _Search(query), all = s.ready ? [...list] : const <Read>[], w = Stopwatch()..start();
    for (final r in all) {
      s.look(r);
      if (w.elapsedMilliseconds < 5) continue;
      await Future<void>.delayed(Duration.zero);
      if (stop()) return null;
      w.reset();
    }
    return s.best(n);
  }
}

class _Search {
  final String q;
  final List<String> words;
  final int _now = _sec();
  final _out = <(double, Read, List<(int, int)>)>[];
  _Search(String query) : this._(_key(tidy(query, 80)));
  _Search._(this.q) : words = q.split(' ').where((w) => w.isNotEmpty).toList();

  /// Pojedyncze krótkie słowo to jeszcze nie pytanie o treść.
  bool get ready => q.length >= 5 && words.any((w) => w.length >= (words.length == 1 ? 5 : 3));

  void look(Read r) {
    final age = ((_now - r.t) / 86400).clamp(0, 365) * 0.12, p = _starts(r.key, q, 0);
    final (double, List<(int, int)>)? f = p >= 0 ? (100, [(p, _wordEnd(r.key, p + q.length))]) : words.length > 1 ? _near(r.key, words) : null;
    if (f != null) _out.add((f.$1 - age, r, f.$2));
  }

  List<ReadHit> best(int n) {
    _out.sort((a, b) => b.$1.compareTo(a.$1));
    return [for (final x in _out.take(n)) _hit(x.$2, x.$3)];
  }
}

bool _letter(String s, int i) {
  final c = s.codeUnitAt(i);
  return c > 127 || c >= 97 && c <= 122 || c >= 48 && c <= 57;
}

/// Pierwsze miejsce od `from`, w którym `w` zaczyna słowo; -1 – nie ma.
int _starts(String k, String w, int from) {
  for (var p = k.indexOf(w, from); p >= 0; p = k.indexOf(w, p + 1)) {
    if (p == 0 || !_letter(k, p - 1)) return p;
  }
  return -1;
}

int _wordEnd(String k, int p) {
  while (p < k.length && _letter(k, p)) {
    p++;
  }
  return p;
}

(double, List<(int, int)>)? _near(String k, List<String> words) {
  if (words.any((w) => !k.contains(w))) return null;
  final lead = words.reduce((a, b) => b.length > a.length ? b : a);
  (double, List<(int, int)>)? best;
  var n = 0;
  for (var p = _starts(k, lead, 0); p >= 0 && n < 60; p = _starts(k, lead, p + 1), n++) {
    final m = <(int, int)>{};
    for (final w in words) {
      var at = -1;
      for (var x = _starts(k, w, max(0, p - 160)); x >= 0 && x < p + 160; x = _starts(k, w, x + 1)) {
        if (at < 0 || (x - p).abs() < (at - p).abs()) at = x;
      }
      if (at < 0) break;
      m.add((at, _wordEnd(k, at + w.length)));
    }
    if (m.length < words.toSet().length) continue;
    final l = m.toList()..sort((a, b) => a.$1.compareTo(b.$1)), s = 78 - (l.last.$2 - l.first.$1) * 0.2;
    if (best == null || s > best.$1) best = (s, l);
  }
  return best;
}

ReadHit _hit(Read r, List<(int, int)> m) {
  final c = r.text, a = m.first.$1, b = m.last.$2;
  var s = max(0, a - 26);
  if (s > 0) {
    while (s < a && c[s] != ' ' && c[s] != '\n') {
      s++;
    }
    while (s < a && (c[s] == ' ' || c[s] == '\n')) {
      s++;
    }
  }
  final line = c.substring(s, a).lastIndexOf('\n');
  if (line >= 0) s += line + 1;
  final e = min(max(s + 130, b), c.length), lead = s > 0 ? 1 : 0;
  final snip = '${s > 0 ? '…' : ''}${c.substring(s, e).replaceAll('\n', ' ')}${e < c.length ? '…' : ''}';
  bool stop(int i) => c[i] == '\n' || ('.!?'.contains(c[i]) && (i + 1 >= c.length || c[i + 1] == ' ' || c[i + 1] == '\n'));
  var f = a, g = max(b, 1) - 1;
  while (f > 0 && a - f < 220 && !stop(f - 1)) {
    f--;
  }
  while (g < c.length && g - a < 320 && !stop(g)) {
    g++;
  }
  return ReadHit(r.url, r.title, r.t, snip, [for (final x in m) (x.$1 - s + lead, x.$2 - s + lead)], c.substring(f, min(g, c.length)).trim(), c.substring(a, b).replaceAll('\n', ' '));
}

// ---------------------------------------------------------------- stan
class Plus extends ChangeNotifier {
  Plus._();
  static final i = Plus._();
  @visibleForTesting
  Plus.test();

  Directory? dir;
  final _on = <String, bool>{};
  bool on(String k) => _on[k] ?? plusFeatures[k]?.$3 ?? false;
  void setOn(String k, bool v) {
    _on[k] = v;
    if (k == 'curtain' && !v) lift();
    if (k == 'recall' && v) _openReads();
    changed();
  }

  /// Strony (bez „www.”), które mają same pytać o ciasteczka.
  final consentOff = <String>{};
  final _asking = <String, int>{};   // strona pokazuje swoje pytanie – przez trzy minuty Luna go nie dotyka
  void askAgain(String host) => _asking[host] = _sec() + 180;

  /// Strony, na których Luna nie odpowiada; null – funkcja wyłączona.
  List<String>? get consentHosts {
    if (!on('consent')) return null;
    final now = _sec();
    _asking.removeWhere((_, t) => t < now);
    return [...consentOff, ..._asking.keys];
  }

  /// Noc wybrana na ekran główny (RRRR-MM-DD); pusta – żadna.
  String homeNight = '';
  Night? get night => on('your_night') ? Night.fromIso(homeNight) : null;

  List<LiveClip> clips = [];
  final pics = <int, Uint8List>{};
  int newId() => clips.fold(0, (n, c) => max(n, c.id)) + 1;
  File? _pic(int id) => dir == null ? null : File('${dir!.path}/kafelki/$id.png');
  void setPic(LiveClip c, Uint8List b) {
    pics[c.id] = b;
    _pic(c.id)?.writeAsBytes(b).then((_) {}, onError: (_) {});
  }

  void removeClip(LiveClip c) {
    clips.remove(c);
    pics.remove(c.id);
    _pic(c.id)?.delete().then((_) {}, onError: (_) {});
    changed();
  }

  void moveClip(LiveClip c, int by) {
    final i = clips.indexOf(c), j = i + by;
    if (i < 0 || j < 0 || j >= clips.length) return;
    clips.insert(j, clips.removeAt(i));
    changed();
  }

  final reads = Reads();
  void _openReads() {
    if (dir != null) reads.open(Directory('${dir!.path}/przeczytane')).then((_) => notifyListeners());
  }

  /// Po wyłączeniu szukania zapamiętany tekst zostaje do usunięcia w ustawieniach, więc też jest wczytywany.
  bool get _kept => dir != null && Directory('${dir!.path}/przeczytane').existsSync();

  // Kurtyna żyje tylko do podniesienia; zamknięcie Luny też ją podnosi.
  bool curtain = false, byShare = false;
  final behind = <String>{};
  int held = 0;
  void drop(Iterable<String> tabs, {bool share = false}) {
    curtain = true;
    byShare = share;
    held = 0;
    behind
      ..clear()
      ..addAll(tabs);
    notifyListeners();
  }

  /// Powiadomienie Luny za kurtyną czeka po cichu; true – nie pokazuj.
  bool hold() {
    if (curtain) held++;
    return curtain;
  }

  void lift() {
    if (!curtain) return;
    curtain = false;
    behind.clear();
    notifyListeners();
  }

  Timer? _t;
  void changed() {
    notifyListeners();
    later();
  }

  /// Zapis za chwilę, bez odświeżania ekranu.
  void later() => _t ??= Timer(const Duration(milliseconds: 700), save);

  Future<void> load([Directory? at]) async {
    try {
      dir = at ?? Directory('${(await getApplicationSupportDirectory()).path}/nowe');
      await Directory('${dir!.path}/kafelki').create(recursive: true);
      final f = File('${dir!.path}/nowe.json');
      if (f.existsSync()) {
        final m = jsonDecode(await f.readAsString()) as Map;
        (m['on'] as Map? ?? {}).forEach((k, v) => _on['$k'] = v == true);
        consentOff.addAll([for (final x in m['pyta'] as List? ?? const []) '$x']);
        homeNight = '${m['noc'] ?? ''}';
        clips = [for (final x in m['kafelki'] as List? ?? const []) ?LiveClip.from(x)].take(maxClips).toList();
        for (final c in clips) {
          final p = _pic(c.id)!;
          if (p.existsSync()) pics[c.id] = await p.readAsBytes();
        }
      }
    } catch (e) {
      debugPrint('Luna: nowe funkcje: $e');
    }
    if (on('recall') || _kept) _openReads();
  }

  Future<void> save() async {
    _t?.cancel();
    _t = null;
    if (dir == null) return;
    try {
      final f = File('${dir!.path}/nowe.json'), tmp = File('${f.path}.tmp');
      await tmp.writeAsString(jsonEncode({'on': _on, 'pyta': consentOff.toList(), 'noc': homeNight, 'kafelki': [for (final c in clips) c.toJson()]}), flush: true);
      await tmp.rename(f.path);
    } catch (e) {
      debugPrint('Luna: nowe funkcje: $e');
    }
    await reads.save();
  }
}
