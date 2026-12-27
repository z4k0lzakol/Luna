// Ekrany i widżety nowszych funkcji: Twoja noc, żywe kafelki, ciasteczka w Tarczy, przeczytane strony w podpowiedziach.
import 'dart:io';
import 'dart:math';
import 'dart:ui' as ui;

import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart';
import 'package:path_provider/path_provider.dart';

import '../plus.dart';
import '../system.dart';
import 'common.dart';
import 'moon_draw.dart';

const _cream = Color(0xFFEFE9D8), _white = Color(0xFFF4F1E6), _soft = Color(0xFFA9A49A);

// ---------------------------------------------------------------- Twoja noc
class NightScreen extends StatefulWidget {
  /// Dzień pokazany od razu; bez niego Luna najpierw o niego pyta.
  final Night? day;

  /// Ustawia Księżyc z tej nocy na ekranie głównym.
  final ValueChanged<Night> onHome;
  const NightScreen({super.key, this.day, required this.onHome});

  @override
  State<NightScreen> createState() => _NightScreenState();
}

class _NightScreenState extends State<NightScreen> {
  late Night? _day = widget.day;
  late final _edit = TextEditingController(text: _day?.text ?? '');
  bool _poster = false, _bad = false, _busy = false;
  final _paper = GlobalKey();

  @override
  void dispose() {
    _edit.dispose();
    super.dispose();
  }

  void _ask() {
    final d = Night.read(_edit.text);
    if (d != null) FocusScope.of(context).unfocus();
    setState(() {
      _bad = d == null;
      if (d != null) _day = d;
    });
  }

  void _back() => setState(() {
        if (_poster) {
          _poster = false;
        } else {
          _day = null;
        }
      });

  Future<void> _share() async {
    final b = _paper.currentContext?.findRenderObject();
    if (b is! RenderRepaintBoundary || _busy) return;
    setState(() => _busy = true);
    try {
      final im = await b.toImage(pixelRatio: 1080 / b.size.width), d = await im.toByteData(format: ui.ImageByteFormat.png);
      im.dispose();
      final f = File('${(await getTemporaryDirectory()).path}/plakaty/Luna-noc-${_day!.iso}.png');
      await f.parent.create(recursive: true);
      await f.writeAsBytes(d!.buffer.asUint8List());
      if (!await LunaSystem.shareFile(f.path, name: 'Twoja noc') && mounted) toast(context, 'Nie udało się otworzyć udostępniania');
    } catch (_) {
      if (mounted) toast(context, 'Nie udało się przygotować plakatu');
    }
    if (mounted) setState(() => _busy = false);
  }

  void _home() {
    Navigator.pop(context);
    widget.onHome(_day!);
  }

  Widget _button(String t, VoidCallback f, {bool main = false}) => Padding(
        padding: const EdgeInsets.only(top: 10),
        child: SizedBox(
          width: 300,
          height: 46,
          child: main
              ? FilledButton(onPressed: f, style: FilledButton.styleFrom(backgroundColor: C.cream, foregroundColor: const Color(0xFF111111)), child: Text(t))
              : OutlinedButton(onPressed: f, style: OutlinedButton.styleFrom(foregroundColor: C.text, side: const BorderSide(color: C.border2), backgroundColor: const Color(0x99141414)), child: Text(t)),
        ),
      );

  Widget _question() => Container(
        constraints: const BoxConstraints(maxWidth: 440),
        margin: const EdgeInsets.all(20),
        padding: const EdgeInsets.fromLTRB(22, 22, 22, 22),
        decoration: BoxDecoration(color: C.card, borderRadius: BorderRadius.circular(20), border: Border.all(color: C.border2)),
        child: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.stretch, children: [
          const Text('Twoja noc', style: TextStyle(fontSize: 22, fontWeight: FontWeight.w500)),
          const SizedBox(height: 8),
          const Text('Jaki Księżyc świecił tamtej nocy? Wpisz urodziny, ślub albo inny ważny dzień.', style: TextStyle(color: C.muted, height: 1.45, fontSize: 14.5)),
          const SizedBox(height: 18),
          TextField(
            controller: _edit,
            autofocus: true,
            textInputAction: TextInputAction.go,
            autocorrect: false,
            onSubmitted: (_) => _ask(),
            onChanged: (_) {
              if (_bad) setState(() => _bad = false);
            },
            decoration: InputDecoration(
              hintText: 'Na przykład 14 lutego 1998',
              hintStyle: const TextStyle(color: Color(0xFF8F8F8F)),
              errorText: _bad ? 'Wpisz dzień, miesiąc i rok, na przykład 14 lutego 1998 albo 14.02.1998.' : null,
              errorMaxLines: 3,
              filled: true,
              fillColor: C.field,
              border: OutlineInputBorder(borderRadius: BorderRadius.circular(14), borderSide: const BorderSide(color: C.border2)),
              enabledBorder: OutlineInputBorder(borderRadius: BorderRadius.circular(14), borderSide: const BorderSide(color: C.border2)),
            ),
          ),
          const SizedBox(height: 16),
          SizedBox(height: 46, child: FilledButton(onPressed: _ask, style: FilledButton.styleFrom(backgroundColor: C.cream, foregroundColor: const Color(0xFF111111)), child: const Text('Pokaż Księżyc'))),
        ]),
      );

  Widget _sky(BoxConstraints box) {
    final n = _day!, now = Night.today(), again = n.again(now), wide = box.maxWidth > box.maxHeight;
    final d = wide ? min(box.maxHeight * 0.72, box.maxWidth * 0.38) : min(box.maxWidth * 0.78, box.maxHeight * 0.42);
    final moon = MoonDisc(key: ValueKey(n.iso), size: d, angle: n.angle);
    final text = Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: wide ? CrossAxisAlignment.start : CrossAxisAlignment.center, children: [
      Text('${n.text}, godzina 21', style: const TextStyle(fontSize: 15.5, color: _soft)),
      const SizedBox(height: 6),
      FittedBox(fit: BoxFit.scaleDown, child: Text(n.phase, style: const TextStyle(fontSize: 40, height: 1.15, fontWeight: FontWeight.w300, letterSpacing: -1, color: _white))),
      const SizedBox(height: 12),
      Text(n.light(now), style: const TextStyle(fontSize: 16.5, fontWeight: FontWeight.w500)),
      if (again != null) Padding(padding: const EdgeInsets.only(top: 6), child: Text('Taki sam Księżyc tego dnia: $again.', style: const TextStyle(fontSize: 15.5, color: _soft))),
      const SizedBox(height: 14),
      _button('Zrób plakat', () => setState(() => _poster = true), main: true),
      _button('Ustaw na ekranie głównym', _home),
      _button('Inny dzień', _back),
    ]);
    return wide
        ? Row(mainAxisAlignment: MainAxisAlignment.center, children: [moon, SizedBox(width: box.maxWidth * 0.06), Flexible(child: SingleChildScrollView(child: text))])
        : SingleChildScrollView(child: ConstrainedBox(constraints: BoxConstraints(minHeight: box.maxHeight), child: Column(mainAxisAlignment: MainAxisAlignment.center, children: [const SizedBox(height: 24), moon, const SizedBox(height: 30), text, const SizedBox(height: 24)])));
  }

  Widget _sheet(BoxConstraints box) {
    final wide = box.maxWidth > box.maxHeight, h = wide ? box.maxHeight - 40 : min(box.maxHeight - 240, (box.maxWidth - 48) * 1.25);
    final paper = Container(
        height: h,
        width: h * 0.8,
        foregroundDecoration: BoxDecoration(borderRadius: BorderRadius.circular(14), border: Border.all(color: const Color(0x1AFFFFFF))),
        child: ClipRRect(borderRadius: BorderRadius.circular(14), child: FittedBox(child: RepaintBoundary(key: _paper, child: NightPoster(_day!)))));
    final buttons = Column(mainAxisSize: MainAxisSize.min, children: [_button('Udostępnij plakat', _share, main: true), _button('Ustaw na ekranie głównym', _home), _button('Wróć', _back)]);
    return Center(child: SingleChildScrollView(child: wide ? Row(mainAxisSize: MainAxisSize.min, children: [paper, const SizedBox(width: 36), buttons]) : Column(mainAxisSize: MainAxisSize.min, children: [paper, const SizedBox(height: 12), buttons])));
  }

  @override
  Widget build(BuildContext context) => PopScope(
        canPop: _day == null || (!_poster && widget.day != null),
        onPopInvokedWithResult: (did, _) {
          if (!did) _back();
        },
        child: Scaffold(
          backgroundColor: const Color(0xFF060607),
          body: Stack(children: [
            const Positioned.fill(child: CustomPaint(painter: NightStars(150))),
            SafeArea(
              child: LayoutBuilder(
                builder: (_, box) => AnimatedSwitcher(
                  duration: const Duration(milliseconds: 420),
                  child: SizedBox.expand(
                      key: ValueKey('${_day?.iso} $_poster'), child: _day == null ? Center(child: SingleChildScrollView(child: _question())) : _poster ? _sheet(box) : _sky(box)),
                ),
              ),
            ),
            SafeArea(
                child: Align(
                    alignment: Alignment.topRight,
                    child: Padding(padding: const EdgeInsets.all(6), child: IconButton(tooltip: 'Zamknij', onPressed: () => Navigator.of(context).pop(), icon: const Icon(Icons.close, color: C.text2))))),
          ]),
        ),
      );
}

/// Plakat 1080×1350 punktów, taki sam jak na komputerze.
class NightPoster extends StatelessWidget {
  final Night day;
  const NightPoster(this.day, {super.key});

  @override
  Widget build(BuildContext context) {
    TextStyle t(double size, FontWeight w, Color c, [double space = 0]) => TextStyle(fontSize: size, height: 1.18, fontWeight: w, color: c, letterSpacing: space, decoration: TextDecoration.none);
    return SizedBox(
      width: 1080,
      height: 1350,
      child: DecoratedBox(
        decoration: const BoxDecoration(color: Color(0xFF060607), gradient: RadialGradient(center: Alignment(0, -0.35), radius: 0.84, colors: [Color(0xFF222126), Color(0xFF060607)])),
        child: CustomPaint(
          painter: const NightStars(110, 1.3),
          child: MediaQuery.withNoTextScaling(
            child: Stack(alignment: Alignment.topCenter, children: [
              Positioned(top: 120, child: MoonDisc(size: 640, angle: day.angle)),
              Positioned(top: 836, child: Text('Taki Księżyc\n${day.poster(Night.today())}', textAlign: TextAlign.center, style: t(88, FontWeight.w300, _white, -2.6))),
              Positioned(top: 1084, child: Text(day.text, style: t(44, FontWeight.w400, _cream, -1.2))),
              Positioned(top: 1256, child: Text('Luna Web Browser', style: t(27, FontWeight.w500, const Color(0xFF77777D)))),
            ]),
          ),
        ),
      ),
    );
  }
}

class NightStars extends CustomPainter {
  final int n;
  final double k;
  const NightStars(this.n, [this.k = 1]);
  @override
  void paint(Canvas c, Size s) {
    final r = Random(4217), p = Paint();
    for (var i = 0; i < n; i++) {
      final o = Offset(r.nextDouble() * s.width, r.nextDouble() * s.height), z = r.nextDouble(), q = r.nextDouble();
      p.color = const Color(0xFFECE8DE).withValues(alpha: (22 + 100 * q * q) / 255);
      c.drawCircle(o, (0.6 + z) * k * 0.8, p);
    }
  }

  @override
  bool shouldRepaint(NightStars old) => old.n != n;
}

// ---------------------------------------------------------------- Żywe kafelki
/// Przypięte kawałki stron na ekranie głównym.
class ClipCards extends StatelessWidget {
  final ValueChanged<String> onOpen;
  final Future<void> Function(LiveClip c)? onRefresh;
  const ClipCards({super.key, required this.onOpen, this.onRefresh});

  void _menu(BuildContext context, LiveClip c) {
    final x = Plus.i, at = x.clips.indexOf(c);
    showLunaSheet<void>(context, heightFactor: 0.62, (ctx) {
      Widget item(IconData i, String t, VoidCallback f, {Widget? end}) => ListTile(
          leading: Icon(i, size: 21, color: C.text2),
          title: Text(t),
          trailing: end,
          onTap: () {
            Navigator.pop(ctx);
            f();
          });
      return ListView(children: [
        ListTile(title: Text(c.name, maxLines: 1, overflow: TextOverflow.ellipsis), subtitle: Text(clipAge(c.at, DateTime.now().millisecondsSinceEpoch ~/ 1000), style: const TextStyle(color: C.muted))),
        item(Icons.open_in_new, 'Otwórz stronę', () => onOpen(c.url)),
        item(Icons.refresh, 'Odśwież teraz', () => onRefresh?.call(c)),
        item(Icons.schedule, 'Odświeżaj ${clipEvery[c.every]}', () => _every(context, c), end: const Icon(Icons.chevron_right, size: 20, color: C.muted)),
        if (at > 0) item(Icons.arrow_upward, 'Przesuń wyżej', () => x.moveClip(c, -1)),
        if (at < x.clips.length - 1) item(Icons.arrow_downward, 'Przesuń niżej', () => x.moveClip(c, 1)),
        item(Icons.delete_outline, 'Odepnij kafelek', () => x.removeClip(c)),
      ]);
    });
  }

  void _every(BuildContext context, LiveClip c) => showLunaSheet<void>(
      context,
      heightFactor: 0.45,
      (ctx) => ListView(children: [
            for (final e in clipEvery.entries)
              ListTile(
                  title: Text('Odświeżaj ${e.value}'),
                  trailing: e.key == c.every ? const Icon(Icons.check, color: C.cream) : null,
                  onTap: () {
                    c.every = e.key;
                    Plus.i.changed();
                    Navigator.pop(ctx);
                  }),
          ]));

  @override
  Widget build(BuildContext context) => ListenableBuilder(
        listenable: Plus.i,
        builder: (context, _) {
          final x = Plus.i;
          if (!x.on('live_tiles') || x.curtain || x.clips.isEmpty) return const SizedBox.shrink();
          final now = DateTime.now().millisecondsSinceEpoch ~/ 1000;
          return Padding(
            padding: const EdgeInsets.fromLTRB(16, 28, 16, 0),
            child: Column(children: [
              for (final c in x.clips)
                Padding(
                  padding: const EdgeInsets.only(bottom: 12),
                  child: LunaCard(
                    padding: EdgeInsets.zero,
                    onTap: () => onOpen(c.url),
                    onLongPress: () => _menu(context, c),
                    child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
                      ConstrainedBox(
                        constraints: const BoxConstraints(maxHeight: 260, minHeight: 64),
                        child: x.pics[c.id] == null
                            ? const Center(child: Padding(padding: EdgeInsets.all(18), child: Text('Wczytuję stronę…', style: TextStyle(color: C.muted, fontSize: 13.5))))
                            : ExcludeSemantics(child: Image.memory(x.pics[c.id]!, fit: BoxFit.fitWidth, alignment: Alignment.topCenter, gaplessPlayback: true, filterQuality: FilterQuality.medium, errorBuilder: (_, _, _) => const SizedBox(height: 64))),
                      ),
                      Padding(
                        padding: const EdgeInsets.fromLTRB(12, 9, 12, 9),
                        child: Row(children: [
                          SiteLetter(c.name, size: 16),
                          const SizedBox(width: 8),
                          Expanded(child: Text(c.name, maxLines: 1, overflow: TextOverflow.ellipsis, style: const TextStyle(fontSize: 12.5, color: C.text2))),
                          Text(c.fails > 2 ? 'strona nie odpowiada' : clipAge(c.at, now), style: const TextStyle(fontSize: 12, color: C.muted)),
                        ]),
                      ),
                    ]),
                  ),
                ),
            ]),
          );
        },
      );
}

// ---------------------------------------------------------------- Ciasteczka
/// Wiersze w arkuszu Tarczy: co Luna zrobiła na tej stronie, wyjątek i powrót do pytania strony.
class ConsentRows extends StatefulWidget {
  final String host;
  final bool refused;
  final VoidCallback onAsk;
  const ConsentRows({super.key, required this.host, required this.refused, required this.onAsk});

  @override
  State<ConsentRows> createState() => _ConsentRowsState();
}

class _ConsentRowsState extends State<ConsentRows> {
  @override
  Widget build(BuildContext context) {
    final x = Plus.i, h = widget.host;
    if (!x.on('consent') || h.isEmpty) return const SizedBox.shrink();
    return Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
      const SizedBox(height: 8),
      const SectionLabel('Ciasteczka'),
      if (widget.refused)
        const Padding(
            padding: EdgeInsets.only(top: 8, bottom: 6),
            child: Row(crossAxisAlignment: CrossAxisAlignment.start, children: [
              Icon(Icons.check, size: 18, color: C.cream),
              SizedBox(width: 10),
              Expanded(child: Text('Luna odmówiła zgody na reklamy i śledzenie. Koszyk i logowanie działają normalnie.', style: TextStyle(fontSize: 14, height: 1.4))),
            ])),
      SwitchListTile(
          contentPadding: EdgeInsets.zero,
          title: Text('Odmawiaj ciasteczek na $h'),
          value: !x.consentOff.contains(h),
          onChanged: (v) => setState(() {
                v ? x.consentOff.remove(h) : x.consentOff.add(h);
                x.changed();
              })),
      if (widget.refused)
        ListTile(
            contentPadding: EdgeInsets.zero,
            title: const Text('Pokaż pytanie strony'),
            subtitle: const Text('Strona wczyta się ponownie i zapyta sama', style: TextStyle(color: C.muted, fontSize: 12.5)),
            trailing: const Icon(Icons.chevron_right, size: 20, color: C.muted),
            onTap: () {
              Navigator.pop(context);
              widget.onAsk();
            }),
    ]);
  }
}

// ---------------------------------------------------------------- Kurtyna
/// Pasek na liście kart: ile jest zasłoniętych i podniesienie kurtyny.
class CurtainBanner extends StatelessWidget {
  final int hidden;
  const CurtainBanner(this.hidden, {super.key});

  @override
  Widget build(BuildContext context) => Container(
        margin: const EdgeInsets.fromLTRB(16, 12, 16, 0),
        padding: const EdgeInsets.fromLTRB(16, 8, 8, 8),
        decoration: BoxDecoration(color: C.card, borderRadius: BorderRadius.circular(16), border: Border.all(color: C.border2)),
        child: Row(children: [
          const Icon(Icons.theater_comedy_outlined, size: 20, color: C.cream),
          const SizedBox(width: 12),
          Expanded(child: Text(hidden == 0 ? 'Kurtyna opuszczona' : 'Kurtyna: ${hiddenText(hidden)}', style: const TextStyle(fontSize: 14.5))),
          TextButton(onPressed: Plus.i.lift, child: const Text('Podnieś', style: TextStyle(color: C.cream, fontWeight: FontWeight.w600))),
        ]),
      );
}

String hiddenText(int n) => counted(n, 'ukryta karta', 'ukryte karty', 'ukrytych kart');

// ---------------------------------------------------------------- Przeczytane strony
/// Podpowiedź z treści strony: tytuł, dzień i kawałek zdania z podświetlonymi słowami; `head` – pierwsza z nich ma nagłówek.
class ReadRow extends StatelessWidget {
  final ReadHit hit;
  final bool head;
  final VoidCallback onTap;
  const ReadRow(this.hit, {super.key, required this.head, required this.onTap});

  @override
  Widget build(BuildContext context) {
    final host = Uri.tryParse(hit.url)?.host.replaceFirst('www.', '') ?? '';
    final spans = <TextSpan>[];
    var at = 0;
    for (final (a, b) in hit.marks) {
      if (a < at || b > hit.snip.length) continue;
      spans.add(TextSpan(text: hit.snip.substring(at, a)));
      spans.add(TextSpan(text: hit.snip.substring(a, b), style: const TextStyle(color: Color(0xFF1A1814), backgroundColor: Color(0xFFEFE6C8))));
      at = b;
    }
    spans.add(TextSpan(text: hit.snip.substring(at)));
    return Column(crossAxisAlignment: CrossAxisAlignment.stretch, mainAxisSize: MainAxisSize.min, children: [
      if (head) const Padding(padding: EdgeInsets.fromLTRB(16, 10, 16, 0), child: Text('Z treści stron w Twojej historii', style: TextStyle(fontSize: 12.5, color: C.label))),
      InkWell(
        onTap: onTap,
        child: Padding(
          padding: const EdgeInsets.fromLTRB(16, 9, 16, 9),
          child: Row(crossAxisAlignment: CrossAxisAlignment.start, children: [
            Padding(padding: const EdgeInsets.only(top: 1), child: SiteLetter(host, size: 22)),
            const SizedBox(width: 16),
            Expanded(
              child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
                Row(children: [
                  Expanded(child: Text(hit.title.isEmpty ? host : hit.title, maxLines: 1, overflow: TextOverflow.ellipsis, style: const TextStyle(fontSize: 14.5, fontWeight: FontWeight.w600))),
                  const SizedBox(width: 10),
                  Text(hit.day, style: const TextStyle(fontSize: 12.5, color: C.muted)),
                ]),
                const SizedBox(height: 3),
                Text.rich(TextSpan(children: spans), maxLines: 2, overflow: TextOverflow.ellipsis, style: const TextStyle(fontSize: 13, height: 1.4, color: C.muted)),
              ]),
            ),
          ]),
        ),
      ),
    ]);
  }
}

/// Księżyc z wybranej nocy za zegarem; `clockTop` – góra zegara.
class NightBehind extends StatelessWidget {
  final Night day;
  final double clockTop, clockHeight;
  const NightBehind(this.day, {super.key, required this.clockTop, required this.clockHeight});

  @override
  Widget build(BuildContext context) => IgnorePointer(
        child: ExcludeSemantics(
          child: LayoutBuilder(builder: (_, box) {
            final d = (min(box.maxWidth, box.maxHeight) * 0.62).clamp(200.0, 520.0), x = box.maxWidth / 2, y = clockTop + clockHeight / 2;
            return ClipRect(
              child: Stack(children: [
                Positioned(left: x - d / 2, top: y - d / 2, child: MoonDisc(size: d, angle: day.angle, opacity: 0.34)),
                Positioned(   // miękki cień pod godziną
                  left: x - d * 0.42,
                  top: y - d * 0.42,
                  child: Container(
                      width: d * 0.84,
                      height: d * 0.84,
                      decoration: const BoxDecoration(shape: BoxShape.circle, gradient: RadialGradient(colors: [Color(0x780C0C0C), Color(0x460C0C0C), Color(0x000C0C0C)], stops: [0, 0.55, 1]))),
                ),
              ]),
            );
          }),
        ),
      );
}
