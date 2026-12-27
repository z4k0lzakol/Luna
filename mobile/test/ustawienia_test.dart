// Ustawienia i menu: nic nie zginęło, a wyszukiwarka rozumie odmianę słów.
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:shared_preferences/shared_preferences.dart';
import 'package:luna/state.dart';
import 'package:luna/ui/common.dart';
import 'package:luna/ui/menu.dart';
import 'package:luna/ui/settings.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();
  SettingsScreen screen(LunaState s) => SettingsScreen(s: s, onOpen: (_) {}, onGuide: () {}, onBlockerChanged: () {});

  test('rdzeń słowa', () {
    expect(wordStem('hasło'), 'hasł');
    expect(wordStem('karty'), 'kart');
    expect(wordStem('tło'), 'tło');
  });
  test('menu ma wszystkie polecenia, każde raz', () {
    final ids = menuItems().map((m) => m.id).toList();
    expect(ids.toSet().length, ids.length);
    expect(ids.toSet(), {'new', 'private', 'tabs', 'settings', 'history', 'bookmarks', 'downloads', 'notes', 'widgets', 'find', 'translate', 'share', 'addBookmark', 'later', 'reader', 'dark', 'desktop', 'copy', 'sendTab', 'split', 'space', 'focus', 'panel', 'devices', 'sendFiles', 'remote', 'shield', 'guide', 'updates', 'clip', 'curtain', 'night'});
  });
  test('wyszukiwarka ustawień', () {
    final all = screen(LunaState()).sections();
    String first(String q) => findSettings(all, q).map((h) => h.$2?.title ?? h.$1.name).firstOrNull ?? '';
    expect(first('historie'), 'Wyczyść historię');
    expect(findSettings(all, 'ciasteczko').map((h) => h.$2?.title), ['Ciasteczka bez pytania', 'Usuń ciasteczka i dane stron']);
    expect(first('usuń ciasteczka'), 'Usuń ciasteczka i dane stron');
    expect(first('karta'), 'Karty');
    expect(first('reklamy'), 'Tarcza – blokada reklam');
    expect(findSettings(all, 'xyzxyz'), isEmpty);
    expect(findSettings(all, '  '), isEmpty);
  });
  testWidgets('dział otwiera się z wyszukiwarki, a przełącznik działa', (t) async {
    SharedPreferences.setMockInitialValues({});
    final s = LunaState();
    await s.load();
    await t.pumpWidget(MaterialApp(theme: lunaTheme(), home: screen(s)));
    await t.enterText(find.byType(TextField), 'podpowiedź sieć');
    await t.pumpAndSettle();
    await t.tap(find.text('Podpowiedzi z sieci'));
    await t.pumpAndSettle();
    final was = s.suggestNet;
    await t.tap(find.widgetWithText(SwitchListTile, 'Podpowiedzi z sieci'));
    await t.pumpAndSettle(const Duration(seconds: 1));
    expect(s.suggestNet, !was);
  });
  testWidgets('grupa w menu i powrót', (t) async {
    await t.pumpWidget(MaterialApp(theme: lunaTheme(), home: Scaffold(body: MenuSheet(onPage: true, dark: true, focus: false, zoom: 100, onZoom: (_) {}))));
    await t.pumpAndSettle();
    await t.ensureVisible(find.text('Więcej dla tej strony'));
    await t.pumpAndSettle();
    await t.tap(find.text('Więcej dla tej strony'));
    await t.pumpAndSettle();
    expect(find.text('Tryb czytania'), findsOneWidget);
    expect(t.widget<Switch>(find.byType(Switch).first).value, true);
    await t.tap(find.text('Ta strona'));
    await t.pumpAndSettle();
    expect(find.text('Powiększenie'), findsOneWidget);
    expect(find.text('Ustawienia').hitTestable(), findsOneWidget);
  });
}
