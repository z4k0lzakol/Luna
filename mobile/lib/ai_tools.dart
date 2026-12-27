// Narzędzia LunaAI: karty, strony, formularze, zakładki, historia i podstawowe ustawienia. Działają tylko po włączeniu
// „Pozwól LunaAI zarządzać przeglądarką” i nigdy w karcie prywatnej. Haseł, kart płatniczych i kodów nie da się tędy odczytać ani wpisać.
// Luna pyta przed zamknięciem kilku kart, wypełnieniem formularza, a po przeczytaniu cudzej treści także przed otwarciem nieznanego adresu,
// dodaniem go do zakładek i zmianą ustawień – strona mogłaby próbować wydać modelowi polecenie.
import 'dart:convert';

import 'package:flutter/material.dart';

import 'ai_talk.dart';
import 'rank.dart' show Query, fold;
import 'state.dart';

/// Skąd model wie, co robi: nic z zewnątrz, tytuły i adresy (karty, historia, zakładki), treść stron. Od tego zależy, o co Luna pyta.
enum Seen {
  nothing,
  titles,
  pages;

  bool operator >(Seen o) => index > o.index;
}

/// Wynik narzędzia: `out` dla modelu, `line` widoczna w rozmowie (pusta – nic).
class Done {
  final String out, line;
  final bool bad;
  final IconData icon;
  final Seen seen;
  const Done(this.out, {this.line = '', this.bad = false, this.icon = Icons.auto_awesome_outlined, this.seen = Seen.nothing});
}

/// Czego potrzebuje narzędzie poza argumentami: co model już widział, co napisał użytkownik (adres podany przez niego nie wymaga pytania)
/// i ile razy to samo narzędzie poszło już w tej odpowiedzi – żeby zamykanie kart po jednej też wymagało zgody.
class ToolCtx {
  final Seen seen;
  final String said;
  final int before;
  final Future<bool> Function(String question, String yes) ask;
  const ToolCtx({required this.ask, this.seen = Seen.nothing, this.said = '', this.before = 0});
}

/// Ustawienie, które LunaAI może zmienić.
class AiSetting {
  final String title;
  final bool Function() get;
  final void Function(bool) set;
  const AiSetting(this.title, this.get, this.set);
}

/// Przeglądarka widziana przez LunaAI (ui/browser.dart).
abstract class AiHost {
  LunaState get s;

  /// Wynik skryptu na stronie karty; budzi uśpioną kartę i czeka, aż strona się wczyta. null – nie ma tam strony.
  Future<String?> js(TabData t, String code);

  /// Adres w tej samej karcie.
  void go(TabData t, String url);

  /// Dodatkowe ustawienia tego telefonu.
  Map<String, AiSetting> get settings;
}

/// Numery kart dla modelu – krótkie i stałe do zamknięcia Luny.
final _nums = <String, int>{};
int tabNum(TabData t) => _nums.putIfAbsent(t.id, () => _nums.length + 1);

/// Wygląd i wygoda. Prywatność, blokady i aktualizacje zostają w rękach użytkownika.
Map<String, AiSetting> aiSettings(AiHost h) {
  final s = h.s;
  void Function(bool) set(void Function(bool) f) => (v) {
        f(v);
        s.changed();
      };
  return {
    'weather': AiSetting('Pogoda na ekranie głównym', () => s.weatherOn, (v) => s.setWidget('weather', v)),
    'suggest_inline': AiSetting('Dopełnianie adresów', () => s.suggestInline, set((v) => s.suggestInline = v)),
    'background_video': AiSetting('Filmy w tle i w okienku', () => s.bgPlay, set((v) => s.bgPlay = v)),
    ...h.settings,
  };
}

/// Tyle znaków strony naraz; dalszy ciąg przez „start”.
const pagePart = 14000;

const _formRead = r'''(function(){var BAD=/passw|has[lł]|card|kart[ayę]|cc-|ccnum|cvc|cvv|csc|iban|nr.?(konta|rachunku)|numer.?(konta|rachunku|dowodu)|account.?n|routing|otp|one-time|jednoraz|kod.?(sms|weryf|autor)|verif|captcha|pesel|\bpin\b|pass?port|paszport|\bssn\b/;
function lab(i){var t='';var w=function(l){l=l.cloneNode(true);l.querySelectorAll('select,textarea,option,script,style').forEach(function(x){x.remove()});return l.textContent};if(i.labels&&i.labels.length)t=w(i.labels[0]);if(!t)t=i.getAttribute('aria-label')||i.placeholder||'';return (t||i.name||i.id||'').trim().replace(/\s+/g,' ').slice(0,90)}
var A=[],o=[];document.querySelectorAll('input,textarea,select').forEach(function(i){var ty=(i.tagName==='INPUT'?(i.type||'text'):i.tagName.toLowerCase()).toLowerCase(),r=i.getBoundingClientRect();
if(/^(hidden|password|file|submit|button|reset|image|range|color)$/.test(ty)||i.disabled||i.readOnly||r.width<2||r.height<2||o.length>=80)return;
if(BAD.test(((i.getAttribute('autocomplete')||'')+' '+(i.name||'')+' '+(i.id||'')+' '+(i.placeholder||'')+' '+lab(i)).toLowerCase()))return;
var x={field:A.length,label:lab(i),type:ty};if(i.required)x.required=true;if(ty==='select')x.options=[].slice.call(i.options,0,40).map(function(p){return p.text.trim()});else if(ty==='checkbox'||ty==='radio')x.checked=i.checked;else x.empty=!i.value;A.push(i);o.push(x)});
window.__lunaAiForm=A;return JSON.stringify({url:location.href,fields:o})})()''';

String _formWrite(List<Map> f, String url) => '''(function(F,U){var A=window.__lunaAiForm||[],n=0,bad=[];if(location.href!==U)return JSON.stringify({n:0,bad:['strona się zmieniła']});
F.forEach(function(f){var i=A[f.field],v=String(f.value);if(!i||!i.isConnected||i.type==='password'||i.disabled||i.readOnly){bad.push(f.field);return}
if(i.type==='checkbox'||i.type==='radio'){var w=/^(1|true|tak|yes|on)\$/i.test(v);if(i.checked!==w)i.click();n++;return}
if(i.tagName==='SELECT'){var o=[].slice.call(i.options),l=v.trim().toLowerCase(),h=o.filter(function(p){return p.text.trim().toLowerCase()===l||p.value.toLowerCase()===l})[0]||o.filter(function(p){return l&&p.text.toLowerCase().indexOf(l)>=0})[0];if(!h){bad.push(f.field);return}i.value=h.value}
else Object.getOwnPropertyDescriptor((i.tagName==='TEXTAREA'?HTMLTextAreaElement:HTMLInputElement).prototype,'value').set.call(i,v);
i.dispatchEvent(new Event('input',{bubbles:true}));i.dispatchEvent(new Event('change',{bubbles:true}));if(i.type!=='select-one'&&i.value!==v){bad.push(f.field);return}n++});return JSON.stringify({n:n,bad:bad})})(${jsonEncode(f)},${jsonEncode(url)})''';

String _find(String q) => '''(function(q){var t=document.body?document.body.innerText:'',l=t.toLowerCase(),k=q.toLowerCase(),o=[],n=0,i=-1;while(k&&(i=l.indexOf(k,i+1))>=0){n++;if(o.length<12)o.push(t.slice(Math.max(0,i-100),i+k.length+160).replace(/\\s+/g,' ').trim())}return JSON.stringify({count:n,fragments:o})})(${jsonEncode(q)})''';

/// Tekst strony od znaku `from`: tytuł, adres, długość i treść.
String pageTextJs([int from = 0]) => '''(function(a,n){var m=document.querySelector('article')||document.querySelector('main,[role=main]')||document.body,t=(m&&m.innerText||'').replace(/\\n{3,}/g,'\\n\\n').trim();if(t.length<400&&document.body)t=document.body.innerText.replace(/\\n{3,}/g,'\\n\\n').trim();
return JSON.stringify({title:document.title,url:location.href,length:t.length,text:t.slice(a,a+n)})})($from,$pagePart)''';

J _obj(J props, [List<String> need = const []]) => {'type': 'object', 'properties': props, 'required': need, 'additionalProperties': false};
const _int = {'type': 'integer'}, _text = {'type': 'string'};
const _tabId = {'type': 'integer', 'description': 'Numer karty z list_tabs'};
const _ids = {'type': 'array', 'items': _int};

/// Opis narzędzi dla modelu.
List<Tool> aiTools(AiHost h) {
  final set = aiSettings(h);
  return [
    Tool('list_tabs', 'Lista otwartych kart: numer, tytuł, adres, przestrzeń, która jest aktywna.', _obj({})),
    Tool('open_tab', 'Otwiera adres w nowej karcie.', _obj({'url': _text, 'background': {'type': 'boolean', 'description': 'true – karta w tle, bez przełączania'}}, ['url'])),
    Tool('go_to', 'Otwiera adres w bieżącej karcie.', _obj({'url': _text}, ['url'])),
    Tool('search_web', 'Otwiera w nowej karcie wyniki wyszukiwarki użytkownika. Wyniki przeczytasz przez read_page.', _obj({'query': _text}, ['query'])),
    Tool('switch_tab', 'Przełącza na wskazaną kartę.', _obj({'tab_id': _tabId}, ['tab_id'])),
    Tool('close_tabs', 'Zamyka wskazane karty. Ich strony zostają w historii.', _obj({'tab_ids': _ids}, ['tab_ids'])),
    Tool('group_tabs', 'Grupuje karty: przenosi je do przestrzeni o podanej nazwie (nowej albo istniejącej); pusta nazwa – z powrotem do przestrzeni „Główna”.', _obj({'tab_ids': _ids, 'group': _text}, ['tab_ids', 'group'])),
    Tool('read_page', 'Czyta tekst strony z bieżącej albo wskazanej karty. Długą stronę czytaj częściami: start to numer znaku.', _obj({'tab_id': _tabId, 'start': _int})),
    Tool('find_on_page', 'Szuka słów na otwartej stronie i zwraca fragmenty z trafieniami.', _obj({'text': _text, 'tab_id': _tabId}, ['text'])),
    Tool('read_form', 'Pola formularza na bieżącej stronie. Haseł, kart i kodów tu nie ma i nie wolno o nie prosić.', _obj({})),
    Tool('fill_form', 'Wpisuje wartości w pola z read_form. Luna najpierw pokazuje je użytkownikowi. Formularza nie wysyła – robi to użytkownik.',
        _obj({'fields': {'type': 'array', 'items': {'type': 'object', 'properties': {'field': _int, 'value': _text}, 'required': ['field', 'value']}}}, ['fields'])),
    Tool('add_bookmark', 'Dodaje do zakładek bieżącą stronę albo podany adres.', _obj({'url': _text, 'title': _text})),
    Tool('search_bookmarks', 'Szuka w zakładkach po tytule i adresie.', _obj({'query': _text}, ['query'])),
    Tool('search_history', 'Szuka w historii po tytule i adresie; najnowsze pierwsze.', _obj({'query': _text, 'days': {'type': 'integer', 'description': 'Tylko tyle ostatnich dni'}}, ['query'])),
    Tool('get_settings', 'Obecny stan ustawień, które można zmienić.', _obj({})),
    Tool(
        'change_setting',
        'Zmienia ustawienie Luny, o które prosi użytkownik. Wartość: on albo off; dla search_engine nazwa wyszukiwarki (${engines.keys.join(', ')}). '
            'Ustawienia: ${set.entries.map((e) => '${e.key} – ${e.value.title}').join('; ')}.',
        _obj({'name': {'type': 'string', 'enum': [...set.keys, 'search_engine']}, 'value': _text}, ['name', 'value'])),
  ];
}

/// Adres strony (http albo https, bez nazwy użytkownika w środku) albo null.
Uri? webUrl(String s) {
  s = s.trim();
  if (s.isEmpty || s.contains(RegExp(r'[\s\\]'))) return null;
  final u = Uri.tryParse(s.contains('://') ? s : 'https://$s');
  return u == null || (u.scheme != 'http' && u.scheme != 'https') || u.host.isEmpty || u.userInfo.isNotEmpty ? null : u;
}

String _cut(String s, int n) => s.length <= n ? s : '${s.substring(0, n).trimRight()}…';
String _plain(String u) => u.replaceFirst(RegExp(r'/+$'), '');
String _host(String u) => (Uri.tryParse(u)?.host ?? '').replaceFirst('www.', '');

/// Kartę, karty, kart – przy liczbie.
String tabsWord(int n) => n == 1
    ? 'kartę'
    : n % 10 >= 2 && n % 10 <= 4 && (n % 100 < 12 || n % 100 > 14)
        ? 'karty'
        : 'kart';

/// Adres, którego nie mogła podsunąć strona: podany przez użytkownika, z kart, zakładek, kafelków albo historii.
bool knownUrl(LunaState s, Uri u, String said) {
  final full = '$u', low = said.toLowerCase(), bare = _plain(full.toLowerCase().split('://').skip(1).join('://').replaceFirst(RegExp(r'^www\.'), ''));
  if (low.contains(bare)) return true;
  final all = [for (final t in s.tabs) if (!t.private) t.url, for (final l in [s.history, s.bookmarks, s.tiles, s.later]) for (final e in l) e.url];
  if (all.any((x) => _plain(x) == _plain(full))) return true;
  final root = !u.hasQuery && !u.hasFragment && u.path.replaceAll('/', '').isEmpty;   // sama strona główna znanej witryny
  return root && (low.contains(_host(full)) || all.any((x) => _host(x) == _host(full)));
}

Done _bad(String t) => Done(t, bad: true);
Done _refused(String what) => Done('Użytkownik nie wyraził zgody. Nie próbuj tego inną drogą.', bad: true, line: 'Bez zgody: $what', icon: Icons.close);

/// Wykonuje narzędzie. Karty prywatnej nie widzi żadne z nich.
Future<Done> runTool(AiHost h, Call call, ToolCtx c) async {
  final s = h.s, a = call.args;
  String str(String k) => a[k] is String ? (a[k] as String).trim() : '';
  int? num0(Object? v) => v is int ? v : v is double ? v.toInt() : v is String ? int.tryParse(v) : null;
  final tabs = [for (final t in s.tabs) if (!t.private) t];
  TabData? cur() => s.current.private ? null : s.current;
  String title(TabData t) => t.isHome ? 'Ekran główny' : _cut(t.title.isEmpty ? _host(t.url) : t.title, 60);
  (TabData?, Done?) tab() {
    if (a['tab_id'] == null) return (cur(), cur() == null ? _bad('Brak otwartej karty.') : null);
    final n = num0(a['tab_id']), t = tabs.where((t) => tabNum(t) == n).firstOrNull;
    return (t, t == null ? _bad('Nie ma karty ${a['tab_id']}. Użyj list_tabs.') : null);
  }

  List<TabData> many() {
    final l = a['tab_ids'] is List ? {for (final x in a['tab_ids'] as List) num0(x)} : <int?>{};
    return [for (final t in tabs) if (l.contains(tabNum(t))) t];
  }

  Future<Map?> js(TabData t, String code) async {
    try {
      final r = await h.js(t, code);
      return r == null ? null : jsonDecode(r) as Map;
    } catch (_) {
      return null;
    }
  }

  switch (call.name) {
    case 'list_tabs':
      final l = [
        for (final t in tabs)
          {'tab_id': tabNum(t), 'title': t.isHome ? 'Ekran główny Luny' : _cut(t.title, 120), 'url': _cut(t.url, 300), if (t.id == s.currentId) 'active': true, 'group': t.space}
      ];
      return Done(jsonEncode(l), line: 'Przejrzano karty (${l.length})', icon: Icons.filter_none, seen: Seen.titles);

    case 'open_tab' || 'go_to':
      final u = webUrl(str('url'));
      if (u == null) return _bad('To nie jest adres strony (http albo https).');
      final site = _host('$u'), here = call.name == 'go_to', back = a['background'] == true;
      if (c.seen > Seen.nothing && !knownUrl(s, u, c.said) && !await c.ask('LunaAI chce otworzyć adres, którego nie ma w Twojej historii:\n${_cut('$u', 400)}', 'Otwórz')) return _refused('otwarcie $site');
      final t = cur();
      if (here && t != null) {
        h.go(t, '$u');
      } else {
        s.newTab(url: '$u', activate: !back || here).title = site;
      }
      return Done('Otwarto. Treść przeczytasz przez read_page.', line: '${here ? 'Otwarto' : back ? 'Otwarto w tle' : 'Otwarto kartę'}: $site', icon: Icons.open_in_new);

    case 'search_web':
      final q = str('query');
      if (q.isEmpty) return _bad('Puste zapytanie.');
      if (c.seen == Seen.pages && !await c.ask('LunaAI chce wyszukać w ${s.engine}:\n„${_cut(q, 300)}”', 'Szukaj')) return _refused('wyszukanie „${_cut(q, 80)}”');
      s.newTab(url: s.searchFor(q));
      return Done('Otwarto wyniki w nowej karcie. Przeczytasz je przez read_page.', line: 'Wyszukano „${_cut(q, 80)}”', icon: Icons.search);

    case 'switch_tab':
      final (t, bad) = tab();
      if (t == null) return bad!;
      s.activate(t.id);
      return Done('Przełączono.', line: 'Przełączono na „${title(t)}”', icon: Icons.filter_none);

    case 'close_tabs':
      final v = many(), n = v.length;
      if (n == 0) return _bad('Nie ma takich kart. Użyj list_tabs.');
      if ((n > 1 || c.before > 0) &&
          !await c.ask('Zamknąć $n ${tabsWord(n)}?\n${v.take(12).map((t) => '•  ${title(t)}').join('\n')}${n > 12 ? '\n…i jeszcze ${n - 12}' : ''}', 'Zamknij')) {
        return _refused(n == 1 ? 'zamknięcie „${title(v.first)}”' : 'zamknięcie $n kart');
      }
      final one = title(v.first);
      var k = 0;
      for (final t in v) {
        if (s.byId(t.id) == null) continue;
        s.close(t.id);
        k++;
      }
      return Done('Zamknięto kart: $k.', line: k == 1 ? 'Zamknięto „$one”' : 'Zamknięto $k ${tabsWord(k)}', icon: Icons.close);

    case 'group_tabs':
      final v = many();
      if (v.isEmpty) return _bad('Nie ma takich kart. Użyj list_tabs.');
      final g = _cut(str('group'), 40), sp = g.isEmpty ? 'Główna' : s.spaces.firstWhere((x) => x.toLowerCase() == g.toLowerCase(), orElse: () => g);
      if (!s.spaces.contains(sp)) s.spaces.add(sp);
      for (final t in v) {
        s.moveToSpace(t, sp);
      }
      return Done('Gotowe.', line: 'Przestrzeń „$sp”: ${v.length} ${tabsWord(v.length)}', icon: Icons.folder_outlined);

    case 'read_page':
      final (t, bad) = tab();
      if (t == null) return bad!;
      final from = (num0(a['start']) ?? 0).clamp(0, 1 << 30), j = await js(t, pageTextJs(from));
      if (j == null) return _bad('W tej karcie nie ma strony do przeczytania.');
      final len = num0(j['length']) ?? 0;
      return Done(jsonEncode({...j, if (from + pagePart < len) 'next_start': from + pagePart}), line: 'Przeczytano stronę ${_host('${j['url']}')}', icon: Icons.menu_book_outlined, seen: Seen.pages);

    case 'find_on_page':
      final (t, bad) = tab();
      if (t == null) return bad!;
      final q = _cut(str('text'), 200);
      if (q.isEmpty) return _bad('Podaj szukany tekst.');
      final j = await js(t, _find(q));
      if (j == null) return _bad('W tej karcie nie ma strony do przeszukania.');
      return Done(jsonEncode(j), line: 'Szukano „${_cut(q, 40)}”: ${j['count'] == 0 ? 'brak wyników' : 'trafień ${j['count']}'}', icon: Icons.search, seen: Seen.pages);

    case 'read_form':
      final t = cur();
      if (t == null) return _bad('Brak otwartej karty.');
      final j = await js(t, _formRead), f = j?['fields'];
      if (f is! List) return _bad('W tej karcie nie ma strony.');
      return Done(f.isEmpty ? 'Na stronie nie ma pól, które można wypełnić.' : jsonEncode(f), line: 'Sprawdzono formularz (pól: ${f.length})', icon: Icons.edit_outlined, seen: Seen.pages);

    case 'fill_form':
      final t = cur();
      if (t == null) return _bad('Brak otwartej karty.');
      final want = [
        for (final x in (a['fields'] is List ? a['fields'] as List : const []).take(80))
          if (x is Map && num0(x['field']) != null) (num0(x['field'])!, x['value'] is String ? x['value'] as String : '${x['value']}')
      ];
      if (want.isEmpty) return _bad('Brak pól do wypełnienia.');
      // pola czytane jeszcze raz: użytkownik widzi prawdziwe nazwy, a zgoda dotyczy dokładnie tej strony
      final j = await js(t, _formRead), f = j?['fields'];
      if (f is! List) return _bad('W tej karcie nie ma strony.');
      final good = [
        for (final (n, v) in want)
          if (f.whereType<Map>().where((x) => x['field'] == n).firstOrNull case final x?) (n, '${x['label'] ?? ''}', v)
      ];
      if (good.isEmpty) return _bad('Tych pól nie ma na stronie. Użyj read_form.');
      final url = '${j!['url']}', list = good.map((x) => '•  ${x.$2.isEmpty ? 'pole bez nazwy' : x.$2}: ${_cut(x.$3, 120)}').join('\n');
      if (!await c.ask('Wypełnić formularz na ${_host(url)}?\n$list\n\nLuna go nie wyśle – zrobisz to samodzielnie.', 'Wypełnij')) return _refused('wypełnienie formularza');
      if (s.byId(t.id) == null) return _bad('Karta została zamknięta.');
      final r = await js(t, _formWrite([for (final x in good) {'field': x.$1, 'value': x.$3}], url));
      if (r == null) return _bad('Strona nie odpowiada.');
      final n = num0(r['n']) ?? 0;
      return Done('Wypełnione pola: $n. Nie udało się: ${jsonEncode(r['bad'])}. Formularz nie został wysłany.', bad: n == 0, line: 'Wypełniono pola: $n', icon: Icons.edit_outlined, seen: Seen.pages);

    case 'add_bookmark':
      final t = cur(), own = str('url').isEmpty;
      if (own && (t == null || t.isHome)) return _bad('W bieżącej karcie nie ma strony.');
      final u = webUrl(own ? t!.url : str('url'));
      if (u == null) return _bad('Tego adresu nie da się zapisać.');
      final given = str('title'), name = _cut(given.isNotEmpty ? given : own && t!.title.isNotEmpty ? t.title : _host('$u'), 120);
      if (s.bookmarks.any((e) => _plain(e.url) == _plain('$u'))) return Done('Ta strona już jest w zakładkach.', line: '„$name” jest już w zakładkach', icon: Icons.bookmark_border);
      // zapisany adres staje się znany i otwiera się potem bez pytania, więc obcy wymaga tej samej zgody co otwarcie
      if (!own && c.seen > Seen.nothing && !knownUrl(s, u, c.said) && !await c.ask('LunaAI chce dodać do zakładek adres, którego nie ma w Twojej historii:\n${_cut('$u', 400)}', 'Dodaj')) return _refused('zakładka ${_host('$u')}');
      s.bookmarks.insert(0, Entry(own ? t!.url : '$u', name));
      s.changed();
      return Done('Dodano do zakładek.', line: 'Dodano zakładkę „$name”', icon: Icons.bookmark_border);

    case 'search_bookmarks' || 'search_history':
      final hist = call.name == 'search_history', q = Query(str('query')), days = num0(a['days']) ?? 0;
      final after = days > 0 && days < 4000 ? DateTime.now().millisecondsSinceEpoch - days * 86400000 : 0;
      final hits = [
        for (final e in hist ? s.history : s.bookmarks)
          if ((!hist || e.time >= after) && q.hits(fold('${e.title} ${e.url}'))) e
      ];
      final n = hits.length;
      return Done(
          jsonEncode({
            'count': n,
            'results': [
              for (final e in hits.take(40))
                {'title': _cut(e.title, 120), 'url': _cut(e.url, 300), if (hist && e.time > 0) 'visited': DateTime.fromMillisecondsSinceEpoch(e.time).toString().substring(0, 16)}
            ]
          }),
          line: 'Przeszukano ${hist ? 'historię' : 'zakładki'}: ${n == 0 ? 'brak wyników' : 'wyników $n'}',
          icon: hist ? Icons.history : Icons.bookmark_border,
          seen: Seen.titles);

    case 'get_settings':
      return Done(
          jsonEncode([
            for (final e in aiSettings(h).entries) {'name': e.key, 'title': e.value.title, 'value': e.value.get() ? 'on' : 'off'},
            {'name': 'search_engine', 'title': 'Wyszukiwarka', 'value': s.engine}
          ]),
          line: 'Sprawdzono ustawienia',
          icon: Icons.tune);

    case 'change_setting':
      final k = str('name'), v = '${a['value'] ?? ''}'.trim(), need = c.seen == Seen.pages;
      if (k == 'search_engine') {
        final e = engines.keys.where((n) => n.toLowerCase() == v.toLowerCase()).firstOrNull, old = s.engine;
        if (e == null) return _bad('Nie ma takiej wyszukiwarki. Do wyboru: ${engines.keys.join(', ')}.');
        if (e == old) return Done('Bez zmian.', line: 'Wyszukiwarka to już $e', icon: Icons.tune);
        if (need && !await c.ask('Zmienić wyszukiwarkę z $old na $e?', 'Zmień')) return _refused('zmiana wyszukiwarki');
        s.engine = e;
        s.changed();
        return Done('Zmieniono.', line: 'Wyszukiwarka: $e (wcześniej $old)', icon: Icons.tune);
      }
      final x = aiSettings(h)[k];
      if (x == null) return _bad('Tego ustawienia LunaAI nie może zmienić. Użytkownik zrobi to w ustawieniach Luny.');
      final on = switch (v.toLowerCase()) { 'on' || 'true' || '1' || 'tak' || 'włącz' => true, 'off' || 'false' || '0' || 'nie' || 'wyłącz' => false, _ => null };
      if (on == null) return _bad('Wartość to on albo off.');
      final state = on ? 'włączone' : 'wyłączone';
      if (x.get() == on) return Done('Bez zmian.', line: '„${x.title}” – już $state', icon: Icons.tune);
      if (need && !await c.ask('${on ? 'Włączyć' : 'Wyłączyć'} „${x.title}”?', on ? 'Włącz' : 'Wyłącz')) return _refused('zmiana „${x.title}”');
      x.set(on);
      return Done('Zmieniono: $k = ${on ? 'on' : 'off'}.', line: '„${x.title}” – $state', icon: Icons.tune);
  }
  return _bad('Nie ma takiego narzędzia.');
}
