// Podpowiedzi w pasku adresu: te same przypadki sprawdza wersja na komputer (rust/home/src/rank.rs i answer.rs).
import 'package:flutter/material.dart' hide Page;
import 'package:flutter_test/flutter_test.dart';
import 'package:luna/answer.dart';
import 'package:luna/rank.dart';
import 'package:luna/state.dart';
import 'package:luna/suggest.dart';
import 'package:luna/ui/address.dart';
import 'package:shared_preferences/shared_preferences.dart';

const now = 1000000000000;
Page p(String url, String title, double visits, double days, [Kind kind = Kind.history]) => Page(url, title, visits, now - (days * 86400000).round(), kind);
Index index() => Index([
      p('https://allegro.pl/', 'Allegro', 0, 9999, Kind.bookmark),
      p('https://www.youtube.com/', 'YouTube', 40, 0.1), p('https://www.youtube.com/watch?v=1', 'Żółwie morskie – film', 1, 1),
      p('https://www.youtube.com/watch?v=2', 'Koncert', 1, 2), p('https://www.youtube.com/watch?v=3', 'Koncert drugi', 1, 2),
      p('https://young.example/', 'Raz otwarta', 1, 0), p('https://github.com/luna/luna/issues', 'Zgłoszenia', 9, 1), p('https://github.com/luna/luna', 'Luna', 3, 1),
      p('http://192.168.1.1/', 'Router', 3, 3), p('https://search.brave.com/search?q=pogoda+w+g%C3%B3rach', 'pogoda w górach - Brave', 2, 1),
      p('https://www.google.com/search?q=pogoda&hl=pl', 'pogoda', 1, 0), p('https://meteo.example/pogoda?utm_source=x', 'Pogoda długoterminowa', 5, 1), p('https://meteo.example/pogoda#mapa', '', 1, 0),
    ], now);

Future<LunaState> state() async {
  SharedPreferences.setMockInitialValues({});
  final s = LunaState(), t = DateTime.now().millisecondsSinceEpoch;
  await s.load();
  s.history = [
    Entry('https://www.youtube.com/', 'YouTube', t - 1000, 40),
    Entry('https://krakow.example/zwiedzanie', 'Co zobaczyć w Krakowie', t - 86400000, 3),
    Entry('https://search.brave.com/search?q=kraj%C3%B3wka', 'krajówka', t - 9000, 1),
  ];
  return s;
}

void main() {
  test('trafność', () {
    final i = index();
    List<String> urls(String q) => [for (final p in i.pages(q, 5)) p.url.replaceFirst('https://', '')];
    expect(urls('you').first, 'www.youtube.com/');
    expect(urls('koncert').length, 2);
    expect(urls('zolwie'), ['www.youtube.com/watch?v=1']);
    expect(urls('film żółwie'), ['www.youtube.com/watch?v=1']);
    expect(urls('you tube').first, 'www.youtube.com/');
    expect(urls('github issues'), ['github.com/luna/luna/issues']);
    expect(urls('https://github.com/luna/luna/i'), ['github.com/luna/luna/issues']);
    expect(urls('www.you').first, 'www.youtube.com/');
    expect(urls('pogoda'), ['meteo.example/pogoda?utm_source=x']);
    expect([...urls('x'), ...urls('nic takiego')], isEmpty);
  });

  test('literówki', () {
    final i = index();
    List<String> urls(String q) => [for (final p in i.pages(q, 5)) p.url.replaceFirst('https://', '')];
    expect(urls('youtbe').first, 'www.youtube.com/');
    expect(urls('alegro'), ['allegro.pl/']);
    expect(urls('zółwei'), ['www.youtube.com/watch?v=1']);
    expect(urls('youtube').length, 2);   // dokładne trafienia: bez zgadywania
    expect(i.past('pogdoa', 5), ['pogoda w górach', 'pogoda']);
    for (final (hay, w) in [('youtube.com', 'youtbe'), ('youtube.com', 'yotuube'), ('youtube.com', 'yuotube'), ('allegro.pl', 'lalegro'), ('facebook.com', 'fcebook'), ('zolta lodz', 'zolat'), ('wiadomosci sportowe', 'wiadmosic')]) {
      expect(near(hay, w), true, reason: '$w → $hay');
    }
    for (final (hay, w) in [('kot', 'kos'), ('mapa', 'mala'), ('rok 12346', '12345'), ('allegro.pl', 'kalegro'), ('pogoda', 'przepis'), ('', 'pogoda'), ('a b c', 'pogoda'), ('pogoda', '')]) {
      expect(near(hay, w), false, reason: '$w → $hay');
    }
  });

  test('szukanie w listach', () {
    final l = ['Żółta łódź podwodna', 'Przepis na żurek', 'Prognoza pogody'];
    List<String> f(String q) => Query(q).pick(l, fold);
    expect(f('Łódź żółta'), [l[0]]);
    expect(f('  '), l);
    expect(f('porgnoza'), [l[2]]);
    expect(f('nic takiego'), isEmpty);
    for (final q in ['%', r'\', '(', '[a-z', '"', '🙂', 'ẞ', 'długi tekst ' * 2000]) {
      f(q);   // znaki specjalne i bardzo długi tekst niczego nie psują
    }
  });

  test('brak sieci: przerwa zamiast kolejnych prób', () async {
    wakeNet();
    expect(await netSuggestions('Brave', 'kot'), null);   // testy Fluttera nie mają sieci: każda odpowiedź to błąd 400
    expect(netResting, true);
    final t = Stopwatch()..start();
    expect(await netSuggestions('Brave', 'kotlet'), null);
    expect(t.elapsedMilliseconds, lessThan(20));
    wakeNet();
    expect(netResting, false);
  });

  test('dopełnianie adresów', () {
    final i = index();
    expect(i.inline('yo'), ('youtube.com', 'https://www.youtube.com/'));
    expect(i.inline('Www.You')?.$1, 'Www.Youtube.com');
    expect(i.inline('al')?.$2, 'https://allegro.pl/');
    expect(i.inline('192')?.$2, 'http://192.168.1.1/');
    expect(i.inline('github.com/l'), ('github.com/luna/', 'https://github.com/luna/'));
    expect(i.inline('github.com/luna/luna/i')?.$1, 'github.com/luna/luna/issues');
    for (final x in ['', 'young', 'kot', 'you tube', 'żó', 'https://', 'youtube.com/w']) {
      expect(i.inline(x), null, reason: x);
    }
  });

  test('wcześniejsze wyszukiwania i najczęstsze strony', () {
    final i = index();
    expect(i.past('pog', 5), ['pogoda w górach', 'pogoda']);
    expect(i.past('gor', 5), ['pogoda w górach']);
    expect(i.past('', 5), ['pogoda', 'pogoda w górach']);
    expect(i.past('pogoda', 5), ['pogoda w górach']);
    expect(i.top(2), [('YouTube', 'https://www.youtube.com/'), ('github.com', 'https://github.com/')]);
    expect(queryOf('https://www.google.com/maps?q=x'), null);
  });

  test('odpowiedzi', () {
    const ok = {
      '12*7': '84', '2+2*2': '6', '(2+2)*2=': '8', '10/4': '2,5', '0,1+0,2': '0,3', '0.1+0.2': '0.3', '2^10': '1024', '3 x 4': '12', '200+10%': '220', '15% z 200': '30', '-5+3': '-2', '100-20-5*2': '70',
      '1000000*3': '3000000', '10 km na mile': '6,21371192 mili', '20 c na f': '68 °F', '1,5 h na min': '90 min', '2 GB w MB': '2048 MB', '5 stóp w cm': '152,4 cm',
    };
    ok.forEach((q, w) => expect(answer(q), w, reason: q));
    for (final q in ['2026', '2026-12-24', '600-700-800', '12:30', '1/0', 'kot 2', '2+', '(2+2', '10 km', '10 km na kg', '192.168.1.1', '3.14', '', '+', '5 m na m']) {
      expect(answer(q), null, reason: q);
    }
  });

  test('odpowiedź wyszukiwarki', () {
    final l = parseNet(['al', ['allegro', 'https://allegro.pl/', ' '], ['', 'Allegro'], [], {'google:suggesttype': ['QUERY', 'NAVIGATION', 'QUERY']}]);
    expect([for (final x in l) (x.text, x.url)], [('allegro', ''), ('Allegro', 'https://allegro.pl/')]);
    expect(parseNet({'błąd': 1}), isEmpty);
    expect(suggestParams('Brave', 'pl', 'PL'), '&country=pl&lang=pl-pl');
  });

  test('lista: kolejność, karty, bez powtórzeń', () async {
    final s = await state(), i = indexOf(s);
    s.tabs = [TabData(id: 'a', url: 'https://krakow.example/mapa', title: 'Mapa Krakowa'), TabData(id: 'b', url: 'https://krakow.example/tajne', title: 'Krakowska', private: true), TabData(id: 'c')];
    s.currentId = 'c';
    final l = hintsFor(s, i, 'kra', private: false, self: 'c', done: i.inline('kra'), net: const [Net('kraków'), Net('KRA'), Net('krajówka')]);
    expect([for (final h in l) (h.kind, h.text)], [
      (HintKind.url, 'krakow.example'), (HintKind.go, 'kra'), (HintKind.tab, 'Mapa Krakowa'), (HintKind.url, 'Co zobaczyć w Krakowie'), (HintKind.past, 'krajówka'), (HintKind.search, 'kraków'),
    ]);
    expect(hintsFor(s, i, 'kra', private: true).where((h) => h.kind == HintKind.tab).single.text, 'Krakowska');
    expect(hintsFor(s, i, '12*7', private: false)[1].text, '84');
    expect(startHints(i).first.text, 'krajówka');
    removeHint(s, startHints(i).first);
    expect(indexOf(s).past('', 5), isEmpty);
    expect(s.history.length, 2);
  });

  test('szybkość na pełnej historii', () {
    final l = [for (var i = 0; i < 1000; i++) p('https://strona${i % 300}.example/artykul/$i?a=1', 'Żółty artykuł numer $i o pogodzie', 1, i / 10)];
    final t = Stopwatch()..start(), i = Index(l, now), a = t.elapsedMicroseconds;
    for (final q in ['a', 'ar', 'art', 'artykul', 'zolty numer 7', 'strona1']) {
      i.pages(q, 8);
      i.past(q, 2);
      i.inline(q);
    }
    debugPrint('indeks ${a / 1000} ms, sześć wpisanych tekstów ${(t.elapsedMicroseconds - a) / 1000} ms');
  });

  Future<(LunaState, List<String>)> open(WidgetTester t, {bool private = false}) async {
    final s = (await state())..suggestNet = false, log = <String>[];
    await t.pumpWidget(MaterialApp(home: Scaffold(body: AddressEditor(s: s, initial: '', hint: '', private: private, top: true, onGo: (x) => log.add('szukaj $x'), onOpen: (x) => log.add('otwórz $x'), onTab: (x) => log.add('karta $x'), onCancel: () {}))));
    await t.pump();
    return (s, log);
  }

  void type(WidgetTester t, String text) => t.testTextInput.updateEditingValue(TextEditingValue(text: text, selection: TextSelection.collapsed(offset: text.length)));
  TextEditingValue value(WidgetTester t) => t.widget<TextField>(find.byType(TextField)).controller!.value;

  testWidgets('pisanie: dopełnia, następna litera i Backspace działają, „Idź” otwiera stronę', (t) async {
    final (_, log) = await open(t);
    expect(find.text('YouTube'), findsOneWidget);   // zanim coś wpiszesz: najczęstsze strony
    type(t, 'y');
    type(t, 'yo');
    await t.pump();
    expect(value(t).text, 'youtube.com');
    expect(value(t).selection, const TextSelection(baseOffset: 11, extentOffset: 2));
    type(t, 'you');   // litera zgodna z dopełnieniem: tekst w polu ten sam, lista już nowa
    await t.pump();
    expect(value(t).selection, const TextSelection(baseOffset: 11, extentOffset: 3));
    expect(find.text('you'), findsOneWidget);
    type(t, 'yo');   // Backspace usuwa dopisaną część i nic nie dopisuje od nowa
    await t.pump();
    expect(value(t).text, 'yo');
    type(t, 'https://krakow.example/x');   // wklejenie zostaje, jakie jest
    await t.pump();
    expect(value(t).text, 'https://krakow.example/x');
    type(t, '');
    type(t, 'y');
    type(t, 'yo');
    await t.testTextInput.receiveAction(TextInputAction.go);
    expect(log, ['otwórz https://www.youtube.com/']);
    await t.pump(const Duration(seconds: 1));
  });

  testWidgets('spacja, fraza i wybór z listy', (t) async {
    final (s, log) = await open(t);
    type(t, 'kra');
    type(t, 'kra ');
    await t.pump();
    expect(value(t).text, 'kra ');
    type(t, 'kraj');
    await t.pump();
    await t.tap(find.text('krajówka', findRichText: true));
    expect(log.single, startsWith('otwórz https://search.brave.com/search?q=kraj'));
    await t.longPress(find.text('krajówka', findRichText: true));
    await t.pump();
    await t.tap(find.text('Usuń'));
    await t.pump();
    expect(find.text('krajówka', findRichText: true), findsNothing);
    expect(s.history.length, 2);
    await t.pump(const Duration(seconds: 3));
  });

  testWidgets('karta prywatna: pusta na start', (t) async {
    await open(t, private: true);
    expect(find.byType(ListTile), findsNothing);
    await t.pump(const Duration(seconds: 1));
  });
}
