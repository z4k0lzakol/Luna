// Pole adresu: zaznaczanie przy pierwszym dotknięciu, kursor przy drugim i pisanie bez odświeżania reszty Luny.
import 'dart:io';

import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:luna/state.dart';
import 'package:luna/system.dart';
import 'package:luna/ui/address.dart';
import 'package:luna/ui/browser.dart';
import 'package:luna/ui/common.dart';
import 'package:luna/ui/home.dart';
import 'package:luna/ui/private.dart';
import 'package:shared_preferences/shared_preferences.dart';

void main() {
  setUpAll(() async {
    final f = File('C:/Windows/Fonts/segoeui.ttf'), g = File('${Platform.environment['FLUTTER_ROOT']}/bin/cache/artifacts/material_fonts/Roboto-Regular.ttf');
    for (final n in ['Roboto', '.SF Pro Text', '.SF Pro Display', 'CupertinoSystemText', 'CupertinoSystemDisplay']) {
      for (final x in [g, f]) {
        if (x.existsSync()) {
          await (FontLoader(n)..addFont(x.readAsBytes().then((b) => ByteData.sublistView(b)))).load();
          break;
        }
      }
    }
  });
  Favicons.instance.enabled = false;
  final both = TargetPlatformVariant.mobile();
  late LunaState s;
  setUp(() async {
    SharedPreferences.setMockInitialValues({});
    s = LunaState();
    await s.load();
    s.suggestNet = false;
  });

  testWidgets('pierwsze dotknięcie zaznacza cały adres, drugie stawia kursor', (t) async {
    String? sent;
    await t.pumpWidget(MaterialApp(
        theme: lunaTheme(),
        home: Scaffold(
            body: AddressEditor(
                s: s, initial: 'https://onet.pl/wiadomosci', hint: 'Szukaj', private: false, top: true, onGo: (v) => sent = v, onOpen: (_) {}, onTab: (_) {}, onCancel: () {}))));
    await t.pumpAndSettle();
    final c = t.widget<TextField>(find.byType(TextField)).controller!;
    expect(c.selection, const TextSelection(baseOffset: 0, extentOffset: 26));
    expect(t.testTextInput.isVisible, true);
    expect((t.testTextInput.setClientArgs!['inputType'] as Map)['name'], 'TextInputType.webSearch');
    final box = t.getRect(find.byType(EditableText));
    await t.tapAt(Offset(box.left + 60, box.center.dy));
    await t.pumpAndSettle(const Duration(milliseconds: 400));
    expect(c.selection.isCollapsed, true, reason: 'drugie dotknięcie: ${c.selection}');
    await t.tapAt(Offset(box.right - 4, box.center.dy));
    await t.pumpAndSettle(const Duration(milliseconds: 400));
    expect((c.selection.isCollapsed, c.selection.start), (true, 26));
    t.testTextInput.updateEditingValue(const TextEditingValue(text: 'https://onet.pl/wiadomosci/sport', selection: TextSelection.collapsed(offset: 32)));
    await t.testTextInput.receiveAction(TextInputAction.go);
    expect(sent, 'https://onet.pl/wiadomosci/sport');
  }, variant: both);

  testWidgets('pisanie i klawiatura nie odświeżają ekranu głównego', (t) async {
    t.view.physicalSize = const Size(786, 1704);
    t.view.devicePixelRatio = 2;
    addTearDown(t.view.reset);
    for (final n in ['luna/system', 'luna/links', 'luna/link', 'luna/update', 'com.pichillilorenzo/flutter_inappwebview_manager']) {
      t.binding.defaultBinaryMessenger.setMockMethodCallHandler(MethodChannel(n), (_) async => null);
    }
    await t.pumpWidget(MaterialApp(theme: lunaTheme(), home: BrowserScreen(s: s, userAgent: '', onGuide: () {})));
    await t.pump(const Duration(seconds: 1));
    await t.tap(find.text('Szukaj lub wpisz adres').last);
    await t.pump();
    await t.pump(const Duration(milliseconds: 300));
    expect(find.byType(AddressEditor), findsOneWidget);
    final home = t.widget(find.byType(HomeView));
    for (final kb in [200.0, 400.0, 600.0]) {
      t.view.viewInsets = FakeViewPadding(bottom: kb);
      await t.pump(const Duration(milliseconds: 16));
    }
    expect(identical(home, t.widget(find.byType(HomeView))), true, reason: 'klawiatura');
    var v = '';
    for (final l in 'kot i pies'.split('')) {
      v += l;
      t.testTextInput.updateEditingValue(TextEditingValue(text: v, selection: TextSelection.collapsed(offset: v.length)));
      await t.pump(const Duration(milliseconds: 16));
    }
    expect(find.widgetWithText(TextField, 'kot i pies'), findsOneWidget);
    expect(identical(home, t.widget(find.byType(HomeView))), true, reason: 'pisanie');
    await t.pumpWidget(const SizedBox());
    await t.pump(const Duration(seconds: 15));
  }, variant: both);

  testWidgets('komunikat nie zasłania dolnego paska i sam znika', (t) async {
    t.view.physicalSize = const Size(786, 1704);
    t.view.devicePixelRatio = 2;
    t.view.padding = const FakeViewPadding(bottom: 68);
    t.view.viewPadding = const FakeViewPadding(bottom: 68);
    addTearDown(t.view.reset);
    for (final n in ['luna/system', 'luna/links', 'luna/link', 'luna/update', 'com.pichillilorenzo/flutter_inappwebview_manager']) {
      t.binding.defaultBinaryMessenger.setMockMethodCallHandler(MethodChannel(n), (_) async => null);
    }
    await t.pumpWidget(MaterialApp(theme: lunaTheme(), home: BrowserScreen(s: s, userAgent: '', onGuide: () {})));
    await t.pump(const Duration(seconds: 1));
    toast(t.element(find.byType(HomeView)), 'Pobieranie: plik', action: 'Pobrane', onAction: () {});
    await t.pump();
    await t.pump(const Duration(seconds: 1));
    final menu = t.getRect(find.byIcon(Icons.menu).last), box = t.getRect(find.descendant(of: find.byType(SnackBar), matching: find.byType(Material)).first);
    expect(box.bottom, lessThan(menu.top - 8));
    expect(box.bottom, greaterThan(menu.top - 40));
    expect(find.byIcon(Icons.menu).last.hitTestable(), findsOneWidget);
    await t.pump(const Duration(seconds: 5));
    await t.pump(const Duration(seconds: 1));
    expect(find.byType(SnackBar), findsNothing);
    await t.pumpWidget(const SizedBox());
    await t.pump(const Duration(seconds: 15));
  }, variant: both);

  testWidgets('karta prywatna: własny ekran, bez widgetów, zamknięcie wszystkich', (t) async {
    t.view.physicalSize = const Size(786, 1704);
    t.view.devicePixelRatio = 2;
    addTearDown(t.view.reset);
    for (final n in ['luna/system', 'luna/links', 'luna/link', 'luna/update']) {
      t.binding.defaultBinaryMessenger.setMockMethodCallHandler(MethodChannel(n), (_) async => null);
    }
    await t.pumpWidget(MaterialApp(theme: lunaTheme(), home: BrowserScreen(s: s, userAgent: '', onGuide: () {})));
    await t.pump(const Duration(seconds: 1));
    expect(find.byType(PrivateHome), findsNothing);
    s.newTab(private: true);
    s.newTab(private: true);
    await t.pump();
    await t.pump(const Duration(seconds: 1));
    expect(find.byType(PrivateHome), findsOneWidget);
    expect(find.byType(HomeView), findsNothing);
    await t.tap(find.text('Szukaj prywatnie lub wpisz adres'));
    await t.pump();
    await t.pump(const Duration(milliseconds: 300));
    expect(t.widget<AddressEditor>(find.byType(AddressEditor)).private, true);
    await t.tap(find.text('Anuluj'));
    await t.pump(const Duration(milliseconds: 300));
    await t.tap(find.text('Zamknij prywatne karty (2)'));
    await t.pump(const Duration(seconds: 1));
    expect(s.privateTabs, isEmpty);
    expect(find.byType(HomeView), findsOneWidget);
    await t.pumpWidget(const SizedBox());
    await t.pump(const Duration(seconds: 15));
  }, variant: both);
}
