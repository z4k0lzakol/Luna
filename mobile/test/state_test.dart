// Testy bez telefonu: pasek adresu, blokada reklam, seria dni i odporność zapisanych danych na uszkodzenia.
import 'dart:convert';

import 'package:flutter_test/flutter_test.dart';
import 'package:luna/adblock.dart';
import 'package:luna/state.dart';
import 'package:shared_preferences/shared_preferences.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  test('pasek adresu: adres albo szukanie', () {
    final s = LunaState();
    String r(String x) => s.resolve(x);
    expect(r('onet.pl'), 'https://onet.pl');
    expect(r('Onet.PL/a?b=1#c'), 'https://onet.pl/a?b=1#c');
    expect(r('onet.pl?q=1'), 'https://onet.pl?q=1');
    expect(r('localhost:3000/x'), 'http://localhost:3000/x');
    expect(r('192.168.1.1'), 'http://192.168.1.1');
    expect(r('[::1]:8080'), 'http://[::1]:8080');
    expect(r('https://a.pl/B'), 'https://a.pl/B');
    expect(r('żółw.pl/ł'), 'https://xn--w-uga1v8h.pl/ł');
    expect(r('kąpiel-łódź.com.pl'), 'https://xn--kpiel-d-q0a0npzkt.com.pl');
    expect(r('пример.com'), 'https://xn--e1afmkfd.com');
    for (final q in ['3.14', '1.5mb', 'kot', 'kot i pies.pl', 'jan@poczta.pl', '16:9']) {
      expect(r(q), startsWith('https://search.brave.com/search?q='), reason: q);
    }
  });

  test('blokada reklam: wyjątki', () {
    final a = AdBlock.instance;
    a.any = {};
    a.third = {};
    a.allowed = {};
    a.allowedOn = {};
    AdBlock.parse(r'''
||reklamy.com^
||sledzi.com^$third-party
@@||cdn.reklamy.com^
@@||gra.reklamy.com^$script,domain=gry.pl|inne.pl
@@||wideo.reklamy.com^$generichide
@@||tylko.reklamy.com^$domain=~gry.pl
''', a.any, a.third, a.allowed, a.allowedOn);
    expect(a.blocks('x.reklamy.com', 'a.pl'), true);
    expect(a.blocks('cdn.reklamy.com', 'a.pl'), false);
    expect(a.blocks('b.cdn.reklamy.com', 'a.pl'), false);
    expect(a.blocks('gra.reklamy.com', 'a.pl'), true);
    expect(a.blocks('gra.reklamy.com', 'www.gry.pl'), false);
    expect(a.blocks('wideo.reklamy.com', 'a.pl'), true);
    expect(a.blocks('tylko.reklamy.com', 'a.pl'), true);
    expect(a.blocks('sledzi.com', 'a.pl'), true);
    expect(a.blocks('sledzi.com', 'www.sledzi.com'), false);
  });

  test('uszkodzone pole nie kasuje reszty danych', () async {
    final raw = jsonEncode({
      'tabs': [
        {'id': '1', 'url': 'https://a.pl', 'title': 'A'},
        {'url': 5}
      ],
      'current': '1',
      'history': 'zepsute',
      'bookmarks': [
        {'u': 'https://z.pl', 't': 'Z', 'd': 1}
      ],
      'notes': ['ważne'],
    });
    SharedPreferences.setMockInitialValues({'luna': raw});
    final s = LunaState();
    await s.load();
    expect(s.tabs.length, 1);
    expect(s.bookmarks.single.title, 'Z');
    expect(s.notes, ['ważne']);
    s.flush();
    final p = await SharedPreferences.getInstance();
    expect(p.getString('luna_kopia'), raw);
    expect(p.getString('luna'), contains('ważne'));
    s.dispose();
  });

  test('seria dni przechodzi przez zmianę czasu', () {
    final s = LunaState();
    final n = DateTime.now();
    for (var i = 0; i < 400; i++) {
      final d = DateTime(n.year, n.month, n.day - i);
      s.activeDays.add('${d.year}-${d.month}-${d.day}');
    }
    expect(s.streak, 400);
  });
}
