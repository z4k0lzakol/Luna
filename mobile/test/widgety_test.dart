// Edycja widgetów: dodawanie, usuwanie, kolejność i zapis.
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:luna/state.dart';
import 'package:luna/ui/common.dart';
import 'package:luna/ui/widgets.dart';
import 'package:shared_preferences/shared_preferences.dart';

void main() {
  Future<LunaState> state([Map<String, Object> m = const {}]) async {
    SharedPreferences.setMockInitialValues(m);
    final s = LunaState();
    await s.load();
    return s;
  }

  test('lista widgetów jest zapisywana i wczytywana', () async {
    var s = await state();
    expect(s.widgets, ['clock', 'weather', 'streak', 'tasks']);
    expect(widgetKinds.keys.toList(), LunaState.widgetIds);
    s.moveWidget(3, 0);
    s.setWidget('weather', false);
    s.setWidget('calendar', true);
    s.flush();
    s = LunaState();
    await s.load();
    expect(s.widgets, ['tasks', 'clock', 'streak', 'calendar']);
    expect(s.weatherOn, false);
    s.setWidget('weather', true);
    expect(s.widgets.last, 'weather');
    expect(s.weatherOn, true);
  });
  test('stare dane z wyłączoną pogodą', () async {
    final s = await state({'luna': '{"weather":false}'});
    expect(s.widgets, ['clock', 'streak', 'tasks']);
  });
  test('uszkodzona lista widgetów', () async {
    final s = await state({'luna': '{"widgets":["tasks","tasks","nieznany",5]}'});
    expect(s.widgets, ['tasks']);
  });
  testWidgets('plus: dodaj, usuń, przesuń, gotowe', (t) async {
    t.view.physicalSize = const Size(800, 2400);
    t.view.devicePixelRatio = 2;
    addTearDown(t.view.reset);
    final s = await state({'luna': '{"weather":false}'});
    await t.pumpWidget(MaterialApp(theme: lunaTheme(), home: WidgetsScreen(s)));
    await t.pump(const Duration(seconds: 1));
    await t.pump(const Duration(seconds: 1));
    expect(find.byIcon(Icons.drag_handle), findsNothing);
    await t.tap(find.byTooltip('Edytuj widgety'));
    await t.pump(const Duration(milliseconds: 300));
    await t.tap(find.text('Kalendarz'));
    await t.pump(const Duration(milliseconds: 300));
    expect(s.widgets, ['clock', 'streak', 'tasks', 'calendar']);
    await t.tap(find.byTooltip('Usuń widget Seria'));
    await t.pump(const Duration(milliseconds: 300));
    expect(s.widgets, ['clock', 'tasks', 'calendar']);
    final g = await t.startGesture(t.getCenter(find.byIcon(Icons.drag_handle).first));
    await t.pump(const Duration(milliseconds: 100));
    for (var i = 0; i < 12; i++) {
      await g.moveBy(const Offset(0, 15));
      await t.pump(const Duration(milliseconds: 50));
    }
    await g.up();
    await t.pump(const Duration(milliseconds: 500));
    await t.pump(const Duration(milliseconds: 500));
    expect(s.widgets, ['tasks', 'clock', 'calendar']);
    await t.tap(find.text('Gotowe'));
    await t.pump(const Duration(milliseconds: 300));
    expect(find.byIcon(Icons.drag_handle), findsNothing);
    await t.pumpWidget(const SizedBox());
    await t.pump(const Duration(seconds: 2));
  });
}
