// Luna na telefonie (Android, iOS) – prywatna przeglądarka w wyglądzie Luny z komputera.
import 'dart:io';
import 'dart:ui' show FrameTiming, PlatformDispatcher;

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_inappwebview/flutter_inappwebview.dart';

import 'adblock.dart';
import 'ai.dart';
import 'plus.dart';
import 'plus_js.dart';
import 'region.dart';
import 'state.dart';
import 'system.dart';
import 'ui/browser.dart';
import 'ui/common.dart';
import 'link/manager.dart';
import 'ui/guide.dart';
import 'update.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  // błąd w tle (sieć, połączone urządzenia) zostaje w dzienniku – nie zamyka Luny
  PlatformDispatcher.instance.onError = (e, st) {
    debugPrint('Luna: nieobsłużony błąd: $e\n$st');
    return true;
  };
  if (const bool.fromEnvironment('LUNA_PERF')) _perf();
  final s = LunaState();
  await Future.wait([s.load(), Plus.i.load(), loadPlusScripts()]);
  Ai.i.load();   // bez czekania: lista asystentów i klucz LunaAI ze schowka telefonu
  await applyLanguage(s);   // przed pierwszą stroną
  // stan stron z poprzedniego uruchomienia (wstecz, przewinięcie) – przed pierwszym widokiem strony
  await PageStates.instance.load({for (final t in s.tabs) if (!t.private) t.id});
  var ua = '';
  if (Platform.isAndroid) {
    // Google nie pozwala logować się w „osadzonych” przeglądarkach (znacznik „wv”) – Luna przedstawia się jak Chrome
    try {
      ua = (await InAppWebViewController.getDefaultUserAgent()).replaceAll('; wv', '').replaceAll(RegExp(r'Version/\d+(\.\d+)* '), '');
    } catch (_) {}
  }
  SystemChrome.setSystemUIOverlayStyle(const SystemUiOverlayStyle(
    statusBarColor: Colors.transparent,
    statusBarIconBrightness: Brightness.light,
    statusBarBrightness: Brightness.dark,
    systemNavigationBarColor: C.bg,
    systemNavigationBarIconBrightness: Brightness.light,
  ));
  await LunaSystem.clearPrivate();   // pozostałości kart prywatnych, gdy system zamknął Lunę – przed pierwszą stroną
  runApp(LunaApp(s: s, userAgent: ua));
  _links(s);
  AdBlock.instance.init().then((_) => blockerVersion.value++);
  Updater.instance.checkLater();
  LinkManager(s).init();   // połączone urządzenia – startują tylko gdy włączone
}

class LunaApp extends StatefulWidget {
  final LunaState s;
  final String userAgent;
  const LunaApp({super.key, required this.s, required this.userAgent});

  @override
  State<LunaApp> createState() => _LunaAppState();
}

class _LunaAppState extends State<LunaApp> with WidgetsBindingObserver {
  // LUNA_SKIP_GUIDE: pomiar płynności w CI (.github/workflows/smoothness.yml) zaczyna od razu od przeglądarki
  late bool _guide = !widget.s.guideDone && !const bool.fromEnvironment('LUNA_SKIP_GUIDE');

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addObserver(this);
    if (!_guide) _place();
  }

  @override
  void dispose() {
    WidgetsBinding.instance.removeObserver(this);
    super.dispose();
  }

  /// Lokalizacja: raz pytanie systemu, potem ciche odświeżanie. Chwilę po starcie, żeby nie opóźniać pierwszego ekranu.
  void _place() => Future.delayed(const Duration(seconds: 2), () {
        if (mounted && !const bool.fromEnvironment('LUNA_SKIP_GUIDE')) Place.askOnce(widget.s);
      });

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    if (state == AppLifecycleState.resumed) {
      widget.s.markActive();
      if (!_guide) Place.refresh(widget.s);
      Updater.instance.resumed();   // nowa wersja: ponowne sprawdzenie albo propozycja instalacji
    } else if (state == AppLifecycleState.paused) {
      Plus.i.save();
      widget.s.flush();   // system może zamknąć Lunę w tle bez ostrzeżenia
      Updater.instance.paused();    // pobrana nowa wersja instaluje się sama, gdy wyjdziesz z Luny (Android 12+)
    }
  }

  @override
  Widget build(BuildContext context) => MaterialApp(
        title: 'Luna',
        debugShowCheckedModeBanner: false,
        scaffoldMessengerKey: messengerKey,
        navigatorKey: navigatorKey,
        theme: lunaTheme(),
        home: _guide
            ? GuideScreen(onDone: () {
                widget.s.guideDone = true;
                widget.s.changed();
                setState(() => _guide = false);
                _place();
              })
            : BrowserScreen(s: widget.s, userAgent: widget.userAgent, onGuide: () => setState(() => _guide = true)),
      );
}

/// Linki z innych aplikacji (Android): otwierane w nowej karcie.
Future<void> _links(LunaState s) async {
  if (!Platform.isAndroid) return;
  const ch = MethodChannel('luna/links');
  ch.setMethodCallHandler((call) async {
    if (call.method != 'openLink' || call.arguments is! String) return;
    navigatorKey.currentState?.popUntil((r) => r.isFirst);   // otwarte Ustawienia albo lista kart zasłaniałyby stronę
    s.newTab(url: call.arguments as String);
  });
  try {
    final first = await ch.invokeMethod<String>('initialLink');
    if (first != null && first.isNotEmpty) s.newTab(url: first);
  } catch (_) {}
}

/// Pomiar płynności (tylko w buildzie z --dart-define=LUNA_PERF=true): co 2 s liczba klatek i klatek spóźnionych.
void _perf() {
  // bezpieczny schowek telefonu: zapis, odczyt i usunięcie na prawdziwym systemie (tylko w pomiarze)
  Future<void>.delayed(const Duration(seconds: 8), () async {
    const x = 'próba – klucz ŁÓŻ 123';
    final ok = await LunaSystem.secret() == null && await LunaSystem.setSecret(x) && await LunaSystem.secret() == x && await LunaSystem.setSecret('') && await LunaSystem.secret() == null;
    debugPrint('LUNASCHOWEK ${ok ? 'działa' : 'BŁĄD'}');
  });
  final frames = <FrameTiming>[];
  WidgetsBinding.instance.addTimingsCallback(frames.addAll);
  Stream.periodic(const Duration(seconds: 2)).listen((_) {
    if (frames.isEmpty) return;
    List<double> ms(Duration Function(FrameTiming f) d) => frames.map((f) => d(f).inMicroseconds / 1000).toList()..sort();
    final total = ms((f) => f.totalSpan), build = ms((f) => f.buildDuration), raster = ms((f) => f.rasterDuration);
    String p90(List<double> l) => l[(l.length * 0.9).floor()].toStringAsFixed(1);
    final jank = total.where((t) => t > 16.7).length;
    // ignore: avoid_print
    print('LUNAPERF n=${total.length} jank=$jank p50=${total[total.length ~/ 2].toStringAsFixed(1)} '
        'p90=${p90(total)} maxBuild=${build.last.toStringAsFixed(1)} maxRaster=${raster.last.toStringAsFixed(1)} p90Build=${p90(build)} p90Raster=${p90(raster)}');
    frames.clear();
  });
}
