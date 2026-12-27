// Panel asystentów i komunikatorów: kafelki mieszczą się na małych i dużych ekranach, a przełączanie działa.
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:luna/ai.dart';
import 'package:luna/ai_chat.dart';
import 'package:luna/state.dart';
import 'package:luna/system.dart';
import 'package:luna/ui/common.dart';
import 'package:luna/ui/panel.dart';
import 'package:shared_preferences/shared_preferences.dart';

import 'atrapa_ai.dart';

void main() {
  testWidgets('kafelki, komunikatory i ustawienia', (t) async {
    SharedPreferences.setMockInitialValues({});
    LunaSystem.testing = true;
    final s = LunaState();
    await s.load();
    final ai = Ai.i = FakeAi(const AiCfg('openai', 'https://api.openai.com/v1', '', 'gpt-6.2-sol'));
    ai.show(lunaAi, true);
    addTearDown(t.view.reset);
    addTearDown(t.platformDispatcher.clearTextScaleFactorTestValue);
    for (final (size, text) in [(const Size(320, 568), 1.0), (const Size(320, 568), 1.5), (const Size(393, 852), 1.0), (const Size(852, 393), 1.0), (const Size(1180, 820), 1.0)]) {
      t.view.physicalSize = size;
      t.view.devicePixelRatio = 1;
      t.platformDispatcher.textScaleFactorTestValue = text;
      ai.pick = lunaAi;
      await t.pumpWidget(MaterialApp(
          theme: lunaTheme(),
          home: Scaffold(body: PanelSheet(s: s, chat: LunaChat(FakeHost(s)), pageTitle: 'Fazy Księżyca', pageUrl: 'https://a.pl', selection: '', userAgent: 'UA', onOpenTab: (_) {}))));
      await t.pumpAndSettle();
      expect(find.byTooltip('Ustawienia asystentów'), findsOneWidget);
      await t.tap(find.bySemanticsLabel('Claude'));
      await t.pumpAndSettle();
      expect(ai.pick, 'Claude');
      expect(find.text('TA STRONA'), findsOneWidget);
      await t.tap(find.text('Komunikatory'));
      await t.pumpAndSettle();
      expect(find.text('WhatsApp'), findsOneWidget);
      expect(find.byTooltip('Ustawienia asystentów'), findsNothing);
      expect(t.takeException(), null, reason: '$size $text');
      await t.pumpWidget(const SizedBox());
    }
    expect(messengers.any((m) => m.$2.contains('messenger.com')), false); // Meta zamknęła messenger.com w kwietniu 2026
  });
}
