// Twoja noc, Kurtyna, Ciasteczka bez pytania, Żywe kafelki i szukanie w treści stron.
import 'dart:convert';
import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:luna/plus.dart';
import 'package:luna/plus_js.dart';
import 'package:luna/rank.dart' as rank;
import 'package:luna/state.dart';
import 'package:luna/suggest.dart';
import 'package:luna/ui/address.dart';
import 'package:luna/ui/common.dart';
import 'package:luna/ui/home.dart';
import 'package:luna/ui/lists.dart';
import 'package:luna/ui/menu.dart';
import 'package:luna/ui/plus_ui.dart';
import 'package:luna/ui/settings.dart';
import 'package:luna/ui/tabs.dart';
import 'package:shared_preferences/shared_preferences.dart';

Future<LunaState> state() async {
  SharedPreferences.setMockInitialValues({});
  final s = LunaState();
  await s.load();
  return s;
}

const zupa = 'Zupa z dyni na jesień.\nZupę podajemy gorącą, z grzankami i pestkami dyni. Wersja bez cebuli jest łagodniejsza i smakuje też dzieciom. '
    'Wystarczy zamiast niej dodać por albo kawałek jabłka. Na koniec odrobina śmietanki i świeżo mielony pieprz.';
const rower = 'Jak wybrać rower na dojazdy. Najpierw zmierz przekrok, potem dobierz ramę. Do miasta wystarczy osiem biegów, a błotniki i bagażnik oszczędzą Ci wielu nerwów w deszczowe dni. Opony 40 mm dobrze wybierają kostkę.';

void main() {
  tearDown(() {
    Plus.i.lift();
    Plus.i.reads.list.clear();
    Plus.i.clips.clear();
    Plus.i.consentOff.clear();
    Plus.i.homeNight = '';
    for (final e in plusFeatures.entries) {
      if (Plus.i.on(e.key) != e.value.$3) Plus.i.setOn(e.key, e.value.$3);
    }
  });

  test('dzień wpisany różnie', () {
    for (final t in ['14 lutego 1998', '14.02.1998', '14 luty 1998 r.', '14 II 98', '1998-02-14', ' 14/2/1998 ', '14 lut 1998']) {
      expect(Night.read(t)?.iso, '1998-02-14', reason: t);
    }
    expect(Night.read('1 października 1939')?.iso, '1939-10-01');
    expect(Night.read('29.02.2024')?.iso, '2024-02-29');
    for (final t in ['', '14 lutego', '30.02.1998', '1.13.2000', '14.02.123', 'jutro rano 2020', '14 02 0998', '29.02.2023']) {
      expect(Night.read(t), null, reason: t);
    }
    for (var m = 1; m <= 12; m++) {
      expect(Night.read(Night(2026, m, 9).text)?.m, m);   // nazwa pokazana na ekranie daje się wpisać z powrotem
    }
  });

  test('fazy jak w tablicach i na komputerze', () {
    for (final (y, m, d, n) in [(1969, 7, 29, 'Pełnia'), (1945, 9, 21, 'Pełnia'), (1999, 8, 11, 'Nów'), (2026, 12, 24, 'Pełnia'), (1998, 2, 14, 'Ubywa po pełni')]) {
      expect(Night(y, m, d).phase, n, reason: '$y-$m-$d');
    }
    const day = Night(1998, 2, 14), now = Night(2026, 12, 27);
    expect((day.lit, day.again(now)), (90, 2036));
    expect(day.light(now), 'Świeciło 90% tarczy.');
    expect(day.poster(now), 'świecił tamtej nocy');
    expect(const Night(2030, 1, 9).poster(now), 'zaświeci tamtej nocy');
  });

  test('ten sam skrypt ciasteczek co na komputerze', () {
    final pc = File('../rust/page/src/zgoda.js');
    if (pc.existsSync()) expect(File('assets/zgoda.js').readAsStringSync(), pc.readAsStringSync());
    expect(File('assets/zgoda.js').readAsStringSync(), startsWith('/* Ciasteczka bez pytania'));
  });

  test('wyjątki i przełącznik ciasteczek', () {
    final x = Plus.test();
    expect(x.consentHosts, <String>[]);
    x.consentOff.add('sklep.example');
    x.askAgain('gazeta.example');
    expect(x.consentHosts, ['sklep.example', 'gazeta.example']);
    x.setOn('consent', false);
    expect(x.consentHosts, null);
  });

  test('strony, których Luna nie zapamiętuje', () {
    for (final u in ['https://kuchnia.example/zupa', 'https://pl.wikipedia.org/wiki/Mykonos', 'http://blog.example/2026/rower']) {
      expect(readable(u), true, reason: u);
    }
    for (final u in [
      'https://www.mbank.pl/', 'https://login.ingbank.pl/', 'https://mail.google.com/mail/u/0', 'https://poczta.onet.pl/', 'https://chatgpt.com/c/1', 'https://www.gov.pl/web', 'https://pacjent.gov.pl/', 'https://sklep.example/koszyk',
      'https://sklep.example/pl/checkout/1', 'https://sklep.example/konto/zamowienia', 'http://192.168.1.10/', 'http://localhost:8080/', 'file:///a.html', 'about:blank'
    ]) {
      expect(readable(u), false, reason: u);
    }
  });

  test('szukanie w treści: skrót, podświetlenie, zdanie', () {
    final r = Reads(), t = DateTime.now().millisecondsSinceEpoch ~/ 1000;
    expect(r.add('https://kuchnia.example/zupa#komentarze', 'Zupa z dyni', zupa, t), true);
    expect(r.add('https://rowery.example/dojazdy', 'Rower na dojazdy', rower, t - 86400 * 40), true);
    expect(r.add('https://krotka.example/', 'Krótka', 'Za mało tekstu', t), false);
    var h = r.search('bez cebuli', 2).single;
    expect(h.url, 'https://kuchnia.example/zupa');
    expect([for (final (a, b) in h.marks) h.snip.substring(a, b)], ['bez cebuli']);
    expect(h.sentence, 'Wersja bez cebuli jest łagodniejsza i smakuje też dzieciom');
    h = r.search('dzieciom cebul', 2).single;   // słowa w innej kolejności, bez końcówki
    expect([for (final (a, b) in h.marks) h.snip.substring(a, b)], ['cebuli', 'dzieciom']);
    h = r.search('blotniki bagaznik', 2).single;   // bez polskich znaków
    expect(h.title, 'Rower na dojazdy');
    expect([for (final (a, b) in h.marks) h.snip.substring(a, b)], ['błotniki', 'bagażnik']);
    expect(r.search('zupa', 2), isEmpty);   // jedno krótkie słowo to jeszcze nie pytanie o treść
    expect(r.search('cebuli zlota', 2), isEmpty);
    r.add('https://kuchnia.example/zupa', 'Zupa z dyni', rower, t);   // ponowne wczytanie zastępuje dawną treść
    expect(r.search('bez cebuli', 2), isEmpty);
    expect(r.list.length, 2);
    expect([dayName(t), dayName(t - 86400)], ['dziś', 'wczoraj']);
    expect(dayName(DateTime(2025, 3, 4, 12).millisecondsSinceEpoch ~/ 1000, DateTime(2026, 12, 27)), '4 marca 2025');
  });

  test('przeczytane strony: zapis, wczytanie, usunięcie razem z historią', () async {
    final d = await Directory.systemTemp.createTemp('luna-czytane'), t = DateTime.now().millisecondsSinceEpoch ~/ 1000;
    addTearDown(() => d.delete(recursive: true));
    var r = Reads();
    await r.open(d);
    r.add('https://kuchnia.example/zupa', 'Zupa z dyni', zupa, t);
    r.add('https://rowery.example/dojazdy', 'Rower', rower, t - 86400 * 3);
    await r.save();
    expect(d.listSync().length, 2);
    File('${d.path}/${t ~/ 86400 - 400}.json').writeAsStringSync('[]');   // dzień sprzed ponad roku
    r = Reads();
    await r.open(d);
    expect([for (final x in r.list) x.title], ['Zupa z dyni', 'Rower']);
    expect(r.search('bez cebuli', 2).length, 1);
    expect(d.listSync().length, 2);
    await r.forget((u) => u.contains('zupa'));
    r = Reads();
    await r.open(d);
    expect([for (final x in r.list) x.title], ['Rower']);
    await r.clear();
    expect(d.listSync(), isEmpty);
  });

  test('szukanie w pełnym magazynie jest szybkie i nie zatrzymuje pisania', () async {
    final r = Reads(), t = DateTime.now().millisecondsSinceEpoch ~/ 1000;
    for (var i = 0; i < 300; i++) {
      r.add('https://strona$i.example/a', 'Strona $i', '$rower Numer $i. ' * 90, t - i);
    }
    expect(r.bytes, lessThan(4 << 20 | 1 << 17));
    r.search('rozgrzewka zapas', 2);
    final w = Stopwatch()..start();
    for (final q in ['nie ma takich slow', 'osiem biegow', 'kostke opony', 'do na i w z miasta']) {
      r.search(q, 2);
    }
    debugPrint('szukanie: ${w.elapsedMilliseconds / 4} ms');
    expect(w.elapsedMilliseconds / 4, lessThan(200));
    expect((await r.find('osiem biegow', 2, () => false))?.length, 2);
    expect(await r.find('nie ma takich slow', 2, () => true), null);
  });

  test('ustawienia nowszych funkcji są zapisywane', () async {
    final d = await Directory.systemTemp.createTemp('luna-nowe');
    addTearDown(() => d.delete(recursive: true));
    var x = Plus.test();
    await x.load(d);
    expect([for (final k in plusFeatures.keys) x.on(k)], [true, true, true, true, false]);
    x.setOn('curtain', false);
    x.setOn('recall', true);
    x.consentOff.add('sklep.example');
    x.homeNight = '1998-02-14';
    x.clips.add(LiveClip(id: 3, url: 'https://kursy.example/', name: 'kursy.example', sel: 'div.kurs', alt: 'body > div:nth-of-type(2)', idx: 1, w: 320, h: 120, every: 5, at: 100));
    await x.save();
    x = Plus.test();
    await x.load(d);
    expect([for (final k in plusFeatures.keys) x.on(k)], [true, false, true, true, true]);
    expect(x.consentOff, {'sklep.example'});
    expect(x.night?.text, '14 lutego 1998');
    expect((x.clips.single.sel, x.clips.single.idx, x.clips.single.every, x.newId()), ('div.kurs', 1, 5, 4));
    x.setOn('your_night', false);
    expect(x.night, null);
    File('${d.path}/nowe.json').writeAsStringSync('{"on": 5, "kafelki": [{"id": "x"}]}');   // uszkodzony plik nie zatrzymuje startu
    x = Plus.test();
    await x.load(d);
    expect(x.clips, isEmpty);
  });

  test('kiedy kafelek się odświeża', () {
    final c = LiveClip(id: 1, url: 'https://a.example', name: 'a', sel: 'p', every: 15, tried: 1000);
    expect([c.due(1000 + 899), c.due(1000 + 900)], [false, true]);
    c
      ..every = 1
      ..fails = 2;   // strona nie odpowiada – Luna pyta coraz rzadziej
    expect([c.due(1000 + 599), c.due(1000 + 600)], [false, true]);
    expect([clipAge(0, 5000), clipAge(4990, 5000), clipAge(5000 - 300, 5000), clipAge(1, 7300), clipAge(1, 90000)], ['czeka na stronę', 'przed chwilą', '5 min temu', '2 godz. temu', 'wczoraj']);
    final js = clipFindScript('div.a"b', "it's", 2);
    expect(js, contains(r's="div.a\"b"'));
    expect(js, contains('i=2,'));
    expect(js, isNot(contains('%')));
    expect(showReadScript('Zdanie „raz”', 'raz'), endsWith('(${jsonEncode('Zdanie „raz”')},"raz")'));
  });

  test('podpowiedzi: treść stron i zasłonięte karty', () async {
    final s = await state(), t = DateTime.now().millisecondsSinceEpoch ~/ 1000;
    s.newTab(url: 'https://cebula.example/');
    s.current.title = 'Hodowla cebuli';
    s.newTab();
    Plus.i.reads.add('https://kuchnia.example/zupa', 'Zupa z dyni', zupa, t);
    final hits = Plus.i.reads.search('bez cebuli', 2), idx = indexOf(s);
    final l = hintsFor(s, idx, 'bez cebuli', private: false, reads: hits, net: const [Net('bez cebuli zupa')]);
    expect([for (final h in l) h.kind], [HintKind.go, HintKind.read, HintKind.search]);
    expect(hintsFor(s, idx, 'cebuli', private: false).any((h) => h.kind == HintKind.tab), true);
    Plus.i.drop([s.tabs[1].id, s.tabs.firstWhere((t) => t.url.contains('cebula')).id]);
    expect(hintsFor(s, idx, 'cebuli', private: false).any((h) => h.kind == HintKind.tab), false);
    s.history = [Entry('https://kuchnia.example/zupa', 'Zupa z dyni', t * 1000, 1)];
    removeHint(s, const Hint(HintKind.url, 'Zupa z dyni', url: 'https://kuchnia.example/zupa', del: true));
    await Future<void>.delayed(Duration.zero);
    expect(Plus.i.reads.list, isEmpty);   // tekst znika razem z historią
  });

  testWidgets('pole adresu pokazuje zdanie ze strony', (t) async {
    final s = await state();
    s.suggestNet = false;
    Plus.i.setOn('recall', true);
    Plus.i.reads.add('https://kuchnia.example/zupa', 'Zupa z dyni', zupa, DateTime.now().millisecondsSinceEpoch ~/ 1000);
    ReadHit? hit;
    Widget field({bool private = false}) => MaterialApp(
        home: Scaffold(
            body: AddressEditor(key: UniqueKey(), s: s, initial: '', hint: 'Szukaj', private: private, top: false, onGo: (_) {}, onOpen: (_) {}, onRead: (h) => hit = h, onTab: (_) {}, onCancel: () {})));
    await t.pumpWidget(field());
    await t.pump();
    await t.enterText(find.byType(TextField), 'bez cebuli');
    await t.pump(const Duration(milliseconds: 200));
    expect(find.text('Z treści stron w Twojej historii'), findsOneWidget);
    expect(find.text('dziś'), findsOneWidget);
    await t.tap(find.byType(ReadRow));
    expect(hit?.sentence, startsWith('Wersja bez cebuli'));
    for (final hidden in [true, false]) {   // karta prywatna, a potem kurtyna
      if (!hidden) Plus.i.drop(const []);
      await t.pumpWidget(field(private: hidden));
      await t.pump();
      await t.enterText(find.byType(TextField), 'bez cebuli');
      await t.pump(const Duration(milliseconds: 200));
      expect(find.byType(ReadRow), findsNothing);
    }
    await t.pumpWidget(const SizedBox());
    await t.pump(const Duration(seconds: 1));
  });

  testWidgets('lista kart za kurtyną', (t) async {
    final s = await state();
    for (final (u, n) in [('https://bank.example/', 'Moje konto'), ('https://lekarz.example/', 'Wizyta'), ('https://projekt.example/', 'Prezentacja')]) {
      s.newTab(url: u);
      s.current.title = n;
    }
    final home = s.tabs.first.id, show = s.currentId;
    Plus.i.drop([for (final x in s.tabs) if (x.id != show) x.id]);
    await t.pumpWidget(MaterialApp(home: Builder(builder: (c) => TextButton(onPressed: () => Navigator.push(c, MaterialPageRoute<void>(builder: (_) => TabsScreen(s: s, thumbs: const {}, onSplit: (_) {}))), child: const Text('karty')))));
    await t.tap(find.text('karty'));
    await t.pumpAndSettle();
    expect(find.text('Prezentacja'), findsWidgets);
    expect(find.text('Moje konto'), findsNothing);
    expect(find.text('Otwarte · 1'), findsOneWidget);
    expect(find.textContaining('ukryte karty'), findsOneWidget);
    await t.tap(find.text('Zamknij wszystkie'));   // schowane karty zostają
    await t.pumpAndSettle();
    expect(s.byId(show), null);
    expect([for (final x in s.tabs) x.id], contains(home));
    expect([for (final x in s.tabs) x.title], containsAll(['Moje konto', 'Wizyta']));
    await t.tap(find.text('karty'));
    await t.pumpAndSettle();
    await t.tap(find.text('Podnieś'));
    await t.pumpAndSettle();
    expect(find.text('Moje konto'), findsWidgets);
    expect(Plus.i.curtain, false);
    await t.pumpWidget(const SizedBox());
    await t.pump(const Duration(seconds: 1));
  });

  test('przesuwanie paska omija zasłonięte karty', () async {
    final s = await state();
    final ids = [for (var i = 0; i < 4; i++) (s..newTab(url: 'https://k$i.example/')).currentId];
    s.activate(ids[3]);
    s.step(-1, {ids[2], ids[1]});
    expect(s.currentId, ids[0]);
    s.activate(ids[3]);
    s.step(-1);
    expect(s.currentId, ids[2]);
  });

  testWidgets('Twoja noc krok po kroku', (t) async {
    Night? home;
    await t.pumpWidget(MaterialApp(home: Builder(builder: (c) => TextButton(onPressed: () => Navigator.push(c, MaterialPageRoute<void>(builder: (_) => NightScreen(onHome: (n) => home = n))), child: const Text('noc')))));
    await t.tap(find.text('noc'));
    await t.pumpAndSettle();
    await t.enterText(find.byType(TextField), 'kiedyś');
    await t.tap(find.text('Pokaż Księżyc'));
    await t.pumpAndSettle();
    expect(find.textContaining('Wpisz dzień, miesiąc i rok'), findsOneWidget);
    await t.enterText(find.byType(TextField), '14.02.1998');
    await t.testTextInput.receiveAction(TextInputAction.go);
    await t.pumpAndSettle();
    expect(find.text('14 lutego 1998, godzina 21'), findsOneWidget);
    expect(find.text('Ubywa po pełni'), findsOneWidget);
    expect(find.text('Taki sam Księżyc tego dnia: 2036.'), findsOneWidget);
    await t.ensureVisible(find.text('Zrób plakat'));
    await t.tap(find.text('Zrób plakat'));
    await t.pumpAndSettle();
    expect(find.text('Taki Księżyc\nświecił tamtej nocy'), findsOneWidget);
    await t.ensureVisible(find.text('Wróć'));
    await t.tap(find.text('Wróć'));
    await t.pumpAndSettle();
    await t.ensureVisible(find.text('Ustaw na ekranie głównym'));
    await t.tap(find.text('Ustaw na ekranie głównym'));
    await t.pumpAndSettle();
    expect(home?.iso, '1998-02-14');
    expect(find.text('noc'), findsOneWidget);
  });

  testWidgets('kafelki na ekranie głównym', (t) async {
    final s = await state();
    final opened = <String>[], asked = <int>[], now = DateTime.now().millisecondsSinceEpoch ~/ 1000;
    Plus.i.clips.addAll([
      LiveClip(id: 1, url: 'https://kursy.example/', name: 'kursy.example', sel: 'p', at: now - 300),
      LiveClip(id: 2, url: 'https://pogoda.example/', name: 'pogoda.example', sel: 'p', at: now - 20, fails: 3),
    ]);
    t.view.physicalSize = const Size(640, 1900) * 2;
    t.view.devicePixelRatio = 2;
    addTearDown(t.view.reset);
    Widget w() => MaterialApp(theme: lunaTheme(), home: Scaffold(body: HomeView(key: UniqueKey(), s: s, onOpen: opened.add, onSpaces: () {}, onLater: () {}, onSearch: () {}, onRefreshClip: (c) async => asked.add(c.id))));
    await t.pumpWidget(w());
    await t.pump(const Duration(seconds: 2));
    expect(find.text('5 min temu'), findsOneWidget);
    expect(find.text('strona nie odpowiada'), findsOneWidget);
    await t.tap(find.text('kursy.example'));
    expect(opened, ['https://kursy.example/']);
    Future<void> menu(String clip, String item) async {
      await t.longPress(find.text(clip));
      await t.pumpAndSettle();
      await t.tap(find.text(item));
      await t.pumpAndSettle();
    }

    await menu('kursy.example', 'Odśwież teraz');
    expect(asked, [1]);
    await menu('kursy.example', 'Odświeżaj co 15 minut');
    await t.tap(find.text('Odświeżaj co 5 minut'));
    await t.pumpAndSettle();
    expect(Plus.i.clips.first.every, 5);
    await menu('kursy.example', 'Przesuń niżej');
    expect([for (final c in Plus.i.clips) c.id], [2, 1]);
    await menu('pogoda.example', 'Odepnij kafelek');
    expect([for (final c in Plus.i.clips) c.id], [1]);
    Plus.i.drop(const []);   // za kurtyną ekran główny jest pusty
    await t.pumpWidget(w());
    await t.pump(const Duration(seconds: 2));
    expect(find.text('kursy.example'), findsNothing);
    expect(find.text('Widgety'), findsNothing);
    await t.pumpWidget(const SizedBox());
    await t.pump(const Duration(seconds: 1));
  });

  testWidgets('ciasteczka w Tarczy', (t) async {
    final s = await state();
    var asked = 0;
    Widget w(bool refused) => MaterialApp(home: Scaffold(body: ShieldSheet(key: UniqueKey(), s: s, host: 'www.sklep.example', blockedHere: 2, onChanged: () {}, refused: refused, onAsk: () => asked++)));
    t.view.physicalSize = const Size(393, 1400) * 2;
    t.view.devicePixelRatio = 2;
    addTearDown(t.view.reset);
    await t.pumpWidget(w(false));
    expect(find.text('Pokaż pytanie strony'), findsNothing);
    await t.tap(find.text('Odmawiaj ciasteczek na sklep.example'));
    expect(Plus.i.consentOff, {'sklep.example'});
    await t.pump();
    await t.tap(find.text('Odmawiaj ciasteczek na sklep.example'));
    expect(Plus.i.consentOff, isEmpty);
    await t.pumpWidget(w(true));
    expect(find.textContaining('Luna odmówiła zgody'), findsOneWidget);
    await t.tap(find.text('Pokaż pytanie strony'));
    expect(asked, 1);
    Plus.i.setOn('consent', false);
    await t.pumpWidget(w(true));
    expect(find.textContaining('Odmawiaj ciasteczek'), findsNothing);
    await t.pumpWidget(const SizedBox());
    await t.pump(const Duration(seconds: 1));
  });

  testWidgets('menu i ustawienia', (t) async {
    final s = await state();
    t.view.physicalSize = const Size(393, 1900) * 2;
    t.view.devicePixelRatio = 2;
    addTearDown(t.view.reset);
    String? id;
    Widget menu(Set<String> hide) => MaterialApp(home: Scaffold(body: Builder(builder: (c) => TextButton(onPressed: () async => id = await showLunaSheet<String>(c, heightFactor: 0.9, (_) => MenuSheet(onPage: true, dark: false, focus: false, zoom: 100, hide: hide, onZoom: (_) {})), child: const Text('menu')))));
    for (final (q, n, want) in [('kurt', 'Kurtyna', 'curtain'), ('urodziny', 'Twoja noc', 'night'), ('kafelek', 'Przypnij kawałek do ekranu głównego', 'clip')]) {
      await t.pumpWidget(menu(const {}));
      await t.tap(find.text('menu'));
      await t.pumpAndSettle();
      await t.enterText(find.byType(TextField).first, q);
      await t.pumpAndSettle();
      await t.tap(find.text(n));
      await t.pumpAndSettle();
      expect(id, want);
    }
    Plus.i.homeNight = '1998-02-14';
    Plus.i.consentOff.add('sklep.example');
    final u = SettingsScreen(s: s, onOpen: (_) {}, onGuide: () {}, onBlockerChanged: () {});
    for (final (page, title) in [('look', 'Twoja noc'), ('look', 'Żywe kafelki'), ('privacy', 'Ciasteczka bez pytania'), ('privacy', 'Kurtyna'), ('search', 'Szukanie w treści stron')]) {
      final k = plusFeatures.entries.firstWhere((e) => e.value.$1 == title).key, was = Plus.i.on(k);
      await t.pumpWidget(MaterialApp(key: UniqueKey(), home: SettingsPage(u, page)));
      await t.pumpAndSettle();
      await t.ensureVisible(find.text(title));
      await t.tap(find.text(title));
      await t.pumpAndSettle();
      expect(Plus.i.on(k), !was, reason: title);
      await t.tap(find.text(title));
      await t.pumpAndSettle();
    }
    await t.pumpWidget(MaterialApp(key: UniqueKey(), home: SettingsPage(u, 'look')));
    await t.ensureVisible(find.text('Księżyc z wybranej nocy'));
    await t.tap(find.text('Księżyc z wybranej nocy'));
    await t.pumpAndSettle();
    expect(Plus.i.homeNight, '');
    Plus.i.reads.add('https://kuchnia.example/zupa', 'Zupa z dyni', zupa, 1000);
    await t.pumpWidget(MaterialApp(key: UniqueKey(), home: SettingsPage(u, 'search')));
    await t.ensureVisible(find.text('Zapamiętany tekst'));
    await t.tap(find.text('Zapamiętany tekst'));
    await t.pumpAndSettle();
    await t.runAsync(() async {
      await t.tap(find.text('Usuń'));
      await Future<void>.delayed(const Duration(milliseconds: 200));
    });
    await t.pumpAndSettle();
    expect(Plus.i.reads.list, isEmpty);
    expect(rank.fold('Kurtyna'), 'kurtyna');
    await t.pumpWidget(const SizedBox());
    await t.pump(const Duration(seconds: 1));
  });
}
