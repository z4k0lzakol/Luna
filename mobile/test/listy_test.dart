// Szukanie w historii, zakładkach i kartach: polskie znaki, literówki, brak wyników, długa lista.
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:luna/state.dart';
import 'package:luna/ui/lists.dart';
import 'package:luna/ui/tabs.dart';
import 'package:shared_preferences/shared_preferences.dart';

Future<LunaState> state() async {
  SharedPreferences.setMockInitialValues({});
  final s = LunaState(), t = DateTime.now().millisecondsSinceEpoch;
  await s.load();
  s.history = [
    Entry('https://zwierzeta.example/zolwie', 'Żółwie morskie', t, 1),
    Entry('https://kuchnia.example/zurek', 'Przepis na żurek', t, 1),
    for (var i = 0; i < 700; i++) Entry('https://strona$i.example/', 'Strona numer $i', t - i * 1000, 1),
  ];
  return s;
}

void main() {
  testWidgets('historia', (t) async {
    final s = await state();
    String? opened;
    await t.pumpWidget(MaterialApp(home: EntryList(s: s, title: 'Historia', items: () => s.history, onOpen: (u) => opened = u, empty: 'Pusto')));
    expect(find.byType(ListTile).evaluate().length, lessThan(40));   // powstają tylko widoczne wiersze
    Future<void> type(String q) async {
      await t.enterText(find.byType(TextField), q);
      await t.pump();
    }

    await type('morskie zolwie');
    expect(find.text('Żółwie morskie'), findsOneWidget);
    expect(find.byType(ListTile), findsOneWidget);
    await type('pzrepis');
    expect(find.text('Przepis na żurek'), findsOneWidget);
    await type('nic takiego tu nie ma');
    expect(find.text('Nic nie znaleziono. Spróbuj innego słowa.'), findsOneWidget);
    expect(find.text('Pusto'), findsNothing);
    await type('strona numer 699');
    expect(find.text('Strona numer 699'), findsOneWidget);   // także wpisy dalsze niż 300.
    await type('strona');
    await t.drag(find.byType(ListView), const Offset(0, -3000));
    await t.pumpAndSettle();
    await t.drag(find.byType(ListView), const Offset(0, 9000));
    await t.pumpAndSettle();
    expect(find.widgetWithText(TextField, 'strona'), findsOneWidget);   // po przewinięciu wpisany tekst zostaje w polu
    await type('zurek');
    await t.drag(find.byType(ListTile), const Offset(-900, 0));
    await t.pumpAndSettle();
    expect(s.history.length, 701);
    await type('');
    await t.tap(find.text('Żółwie morskie'));
    expect(opened, 'https://zwierzeta.example/zolwie');
    await t.pump(const Duration(seconds: 1));
  });

  testWidgets('karty', (t) async {
    final s = await state();
    for (final (u, n) in [('https://muzyka.example/', 'Żółta łódź podwodna'), ('https://mapa.example/', 'Mapa miasta')]) {
      s.newTab(url: u);
      s.current.title = n;
    }
    await t.pumpWidget(MaterialApp(home: TabsScreen(s: s, thumbs: const {}, onSplit: (_) {})));
    await t.pump(const Duration(seconds: 1));
    await t.tap(find.byTooltip('Szukaj kart'));
    await t.pump();
    await t.enterText(find.byType(TextField), 'lodz');
    await t.pump(const Duration(seconds: 1));
    expect(find.text('Żółta łódź podwodna'), findsOneWidget);
    expect(find.text('Mapa miasta'), findsNothing);
    await t.enterText(find.byType(TextField), 'xyz');
    await t.pump(const Duration(seconds: 1));
    expect(find.text('Nic nie znaleziono. Spróbuj innego słowa.'), findsOneWidget);
    await t.tap(find.byTooltip('Szukaj kart'));   // schowanie pola pokazuje znowu wszystkie karty
    await t.pump(const Duration(seconds: 1));
    expect(find.text('Mapa miasta'), findsOneWidget);
    await t.pump(const Duration(seconds: 1));
  });
}
