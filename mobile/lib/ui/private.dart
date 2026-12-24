// Ekran główny karty prywatnej: zaćmienie zamiast zegara, bez kafelków, widgetów i przestrzeni.
// Od razu widać, że to karta prywatna, a na ekranie nie ma nic z codziennego używania Luny.
import 'package:flutter/material.dart';

import '../state.dart';
import 'common.dart';

/// Barwy karty prywatnej – fiolet znaczka „Prywatne” z Luny na komputerze.
class P {
  static const bg = Color(0xFF0C0911);
  static const field = Color(0xFF17111F);
  static const border = Color(0xFF3B2D54);
  static const accent = Color(0xFFD9C7FF);
  static const muted = Color(0xFFA99DBD);
}

class PrivateHome extends StatelessWidget {
  final LunaState s;
  final VoidCallback onSearch;
  const PrivateHome({super.key, required this.s, required this.onSearch});

  @override
  Widget build(BuildContext context) => ColoredBox(
        color: P.bg,
        child: SafeArea(
          bottom: false,
          child: LayoutBuilder(builder: (ctx, box) {
            final low = box.maxHeight < 560; // poziomo i w podziale ekranu: mniejsza tarcza
            final n = s.privateTabs.length;
            return SingleChildScrollView(
              child: ConstrainedBox(
                constraints: BoxConstraints(minHeight: box.maxHeight),
                child: Center(
                  child: ConstrainedBox(
                    constraints: const BoxConstraints(maxWidth: 520),
                    child: Padding(
                      padding: const EdgeInsets.fromLTRB(20, 12, 20, 24),
                      child: Column(mainAxisSize: MainAxisSize.min, children: [
                        Reveal(0, child: RepaintBoundary(child: CustomPaint(painter: const EclipsePainter(), size: Size.square(low ? 130 : 210)))),
                        SizedBox(height: low ? 4 : 12),
                        const Reveal(1, child: Text('Karta prywatna', style: TextStyle(fontSize: 26, fontWeight: FontWeight.w300, color: C.text))),
                        const SizedBox(height: 8),
                        const Reveal(1,
                            child: Text('Gdy zamkniesz ostatnią prywatną kartę, Luna zapomni, co tu było.',
                                textAlign: TextAlign.center, style: TextStyle(fontSize: 14, height: 1.45, color: P.muted))),
                        const SizedBox(height: 24),
                        Reveal(2, child: _search()),
                        const SizedBox(height: 22),
                        const Reveal(3,
                            child: Column(children: [
                              _Line(Icons.visibility_off_outlined, 'Znika', 'historia, wpisane frazy, ciasteczka i logowania'),
                              SizedBox(height: 12),
                              _Line(Icons.save_alt, 'Zostaje', 'pobrane pliki i dodane zakładki'),
                              SizedBox(height: 12),
                              _Line(Icons.public, 'Nadal widoczne', 'strony i dostawca internetu widzą Twoje połączenie'),
                            ])),
                        const SizedBox(height: 22),
                        Reveal(4,
                            child: TextButton.icon(
                              onPressed: () => s.closeAll(private: true),
                              icon: const Icon(Icons.close, size: 17),
                              label: Text(n > 1 ? 'Zamknij prywatne karty ($n)' : 'Zamknij prywatną kartę'),
                              style: TextButton.styleFrom(foregroundColor: P.accent, padding: const EdgeInsets.symmetric(horizontal: 18, vertical: 12)),
                            )),
                      ]),
                    ),
                  ),
                ),
              ),
            );
          }),
        ),
      );

  Widget _search() => Semantics(
        button: true,
        label: 'Szukaj prywatnie lub wpisz adres',
        child: Material(
          color: P.field,
          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(26), side: const BorderSide(color: P.border)),
          clipBehavior: Clip.antiAlias,
          child: InkWell(
            onTap: onSearch,
            child: const SizedBox(
              height: 52,
              child: Row(children: [
                SizedBox(width: 16),
                Icon(Icons.search, size: 20, color: P.muted),
                SizedBox(width: 12),
                Expanded(child: Text('Szukaj prywatnie lub wpisz adres', maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(fontSize: 16, color: P.muted))),
                SizedBox(width: 16),
              ]),
            ),
          ),
        ),
      );
}

class _Line extends StatelessWidget {
  final IconData icon;
  final String name, text;
  const _Line(this.icon, this.name, this.text);

  @override
  Widget build(BuildContext context) => Row(crossAxisAlignment: CrossAxisAlignment.start, children: [
        Padding(padding: const EdgeInsets.only(top: 1), child: Icon(icon, size: 18, color: P.accent)),
        const SizedBox(width: 12),
        Expanded(
          child: Text.rich(
            TextSpan(children: [
              TextSpan(text: '$name: ', style: const TextStyle(color: C.text, fontWeight: FontWeight.w500)),
              TextSpan(text: text),
            ]),
            style: const TextStyle(fontSize: 13.5, height: 1.4, color: P.muted),
          ),
        ),
      ]);
}

/// Całkowite zaćmienie: ciemna tarcza, fioletowa korona i jasny punkt na brzegu. Rysowane raz, bez animacji.
class EclipsePainter extends CustomPainter {
  const EclipsePainter();

  @override
  void paint(Canvas canvas, Size size) {
    final c = size.center(Offset.zero), r = size.shortestSide * 0.29, big = size.shortestSide / 2;
    final all = Rect.fromCircle(center: c, radius: big);
    canvas.drawCircle(
        c,
        big,
        Paint()
          ..shader = RadialGradient(
            colors: const [Color(0x00B79BFF), Color(0x8CB79BFF), Color(0x386F4FB8), Color(0x006F4FB8)],
            stops: [r / big * 0.94, r / big, r / big * 1.28, 1],
          ).createShader(all));
    canvas.drawCircle(c, r, Paint()..color = const Color(0xFF08060C));
    // cienki brzeg jaśnieje ku prawej górze
    final edge = Rect.fromCircle(center: c, radius: r);
    canvas.drawCircle(
        c,
        r,
        Paint()
          ..style = PaintingStyle.stroke
          ..strokeWidth = size.shortestSide * 0.009
          ..shader = const LinearGradient(begin: Alignment.topRight, end: Alignment.bottomLeft, colors: [Color(0xFFF6F0FF), Color(0xFFB79BFF), Color(0x40B79BFF)])
              .createShader(edge));
    final d = c + Offset(r * 0.7071, -r * 0.7071), g = r * 0.42;
    canvas.drawCircle(
        d,
        g,
        Paint()
          ..shader = const RadialGradient(colors: [Color(0xFFFFFFFF), Color(0xCCEDE3FF), Color(0x38D9C7FF), Color(0x00D9C7FF)], stops: [0, 0.1, 0.38, 1])
              .createShader(Rect.fromCircle(center: d, radius: g)));
  }

  @override
  bool shouldRepaint(covariant CustomPainter oldDelegate) => false;
}
