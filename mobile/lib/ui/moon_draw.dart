// Rysowanie Księżyca: światło liczone z rzeźby powierzchni (assets/ksiezyc.jpg), tak samo jak na komputerze.
import 'dart:math';
import 'dart:ui' as ui;

import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

/// Część obrazu zajęta przez tarczę – reszta to poświata.
const _disc = 0.86;
const moonTints = {'silver': ('Srebrny', [1.0, 1.0, 1.0]), 'warm': ('Ciepły', [1.0, 0.84, 0.62]), 'blue': ('Chłodny', [0.74, 0.86, 1.0])};

double _step(double a, double b, double x) {
  final t = ((x - a) / (b - a)).clamp(0.0, 1.0);
  return t * t * (3 - 2 * t);
}

/// (rzeźba RGBA, jej bok, bok wyniku, kąt, barwa, poświata) → RGBA z przemnożoną przezroczystością.
Uint8List renderMoon((Uint8List, int, int, double, List<double>, bool) q) {
  final (map, s, n, angle, tint, glow) = q;
  final a = angle * pi / 180, norm = sqrt(sin(a) * sin(a) + 0.01 + cos(a) * cos(a));
  final lx = sin(a) / norm, ly = 0.1 / norm, lz = -cos(a) / norm;
  final full = max(lz, 0.0), lxy = max(sqrt(lx * lx + ly * ly), 1e-6), relief = 0.62 - 0.32 * full, hk = glow ? 0.25 + 0.375 * (1 - cos(a)) : 0.0;
  final soft = max(1.5 / (n * _disc / 2), 0.005);
  final out = Uint8List(n * n * 4);
  const kr = [1.0, 0.985, 0.955], ke = [0.5, 0.62, 0.9], kh = [0.86, 0.9, 1.0];
  for (var y = 0; y < n; y++) {
    final uy = (1 - (y + 0.5) / n * 2) / _disc;
    for (var x = 0; x < n; x++) {
      final ux = ((x + 0.5) / n * 2 - 1) / _disc, r = sqrt(ux * ux + uy * uy);
      if (r > 1.16) continue;
      final edge = 1 - _step(1 - soft, 1, r);
      var c0 = 0.0, c1 = 0.0, c2 = 0.0;
      if (edge > 0) {
        final mx = ((ux * 0.5 + 0.5) * s - 0.5).clamp(0.0, s - 1.001), my = ((-uy * 0.5 + 0.5) * s - 0.5).clamp(0.0, s - 1.001);
        final ix = mx.toInt(), iy = my.toInt();
        final fx = mx - ix, fy = my - iy;
        final o = (iy * s + ix) * 4, p = o + s * 4;
        double at(int i) => ((map[o + i] * (1 - fx) + map[o + 4 + i] * fx) * (1 - fy) + (map[p + i] * (1 - fx) + map[p + 4 + i] * fx) * fy) / 255;
        double slope(double v) {
          final t = (v * 2 - 1).clamp(-0.985, 0.985);
          return t / (1 - t.abs());
        }

        final z = sqrt(max(1 - r * r, 0.0)), e = relief * (1 - _step(0.93, 1, r));
        final nx = ux - slope(at(0)) * e, ny = uy - slope(at(1)) * e, nl = max(sqrt(nx * nx + ny * ny + z * z), 1e-6);
        final g = ux * lx + uy * ly + z * lz, d = max((nx * lx + ny * ly + z * lz) / nl, 0.0), nv = max(z, 0.06);
        final li = (d + (1.35 * d / (d + nv) - d) * 0.62) * _step(-0.05, 0.16, g), al = at(2) / 0.72, base = pow(al, 1.25) * li * 1.12;
        double c(int i) => pow(1 - exp(-(base * kr[i] + ke[i] * al * 0.016 * (1 - full)) * 1.45), 0.86) * edge;
        c0 = c(0);
        c1 = c(1);
        c2 = c(2);
      }
      if (hk > 0 && edge < 1) {
        final side = 0.5 + 0.5 * (ux * lx + uy * ly) / (max(r, 1e-6) * lxy) * (1 - full);
        final h = hk * (exp(-(r - 1) * 15) * 0.2 + exp(-(r - 1) * 5) * 0.07) * side * (1 - _step(1.04, 1.16, r)) * (1 - edge);
        c0 += kh[0] * h;
        c1 += kh[1] * h;
        c2 += kh[2] * h;
      }
      final i = (y * n + x) * 4;
      int b(double v) => (v * 255 + 0.5).clamp(0, 255).toInt();
      final r8 = b(c0 * tint[0]), g8 = b(c1 * tint[1]), b8 = b(c2 * tint[2]);
      out[i] = r8;
      out[i + 1] = g8;
      out[i + 2] = b8;
      out[i + 3] = max(r8, max(g8, b8));
    }
  }
  return out;
}

class MoonArt {
  static final _ready = <String, ui.Image>{};
  static final _maps = <int, Future<Uint8List>>{};
  @visibleForTesting
  static void reset() {
    _maps.clear();
    _ready.clear();
  }

  static Future<Uint8List> _map(int side) => _maps[side] ??= () async {
        final d = await rootBundle.load('assets/ksiezyc.jpg');
        final c = await ui.instantiateImageCodec(d.buffer.asUint8List(d.offsetInBytes, d.lengthInBytes), targetWidth: side, targetHeight: side);
        final im = (await c.getNextFrame()).image;
        final b = (await im.toByteData(format: ui.ImageByteFormat.rawRgba))!.buffer.asUint8List();
        im.dispose();
        return b;
      }();

  /// Obraz Księżyca o tarczy `px` pikseli (najwyżej 900 – większy tylko się powiększa).
  static Future<ui.Image> get(double px, double angle, {String tint = 'silver', bool glow = true}) async {
    final n = ((px.clamp(24, 900) / 40).ceil() * 40 / _disc).ceil(), a = angle.round() % 360, key = '$n/$a/$tint/$glow';
    final r = _ready[key];
    if (r != null) return r;
    final side = n > 600 ? 1024 : (n > 260 ? 512 : 256);
    final px8 = await compute(renderMoon, (await _map(side), side, n, a.toDouble(), moonTints[tint]?.$2 ?? const [1.0, 1.0, 1.0], glow));
    final buf = await ui.ImmutableBuffer.fromUint8List(px8);
    final im = (await (await ui.ImageDescriptor.raw(buf, width: n, height: n, pixelFormat: ui.PixelFormat.rgba8888).instantiateCodec()).getNextFrame()).image;
    if (_ready.length > 24) _ready.remove(_ready.keys.first);   // obraz może być jeszcze na ekranie – pamięć zwolni silnik
    return _ready[key] = im;
  }
}

/// Sama tarcza o średnicy `size`.
class MoonDisc extends StatefulWidget {
  final double size, angle, opacity;
  final String tint;
  final bool glow;
  const MoonDisc({super.key, required this.size, required this.angle, this.opacity = 1, this.tint = 'silver', this.glow = true});

  @override
  State<MoonDisc> createState() => _MoonDiscState();
}

class _MoonDiscState extends State<MoonDisc> {
  ui.Image? _im;
  int _ask = 0;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    _load();
  }

  @override
  void didUpdateWidget(MoonDisc old) {
    super.didUpdateWidget(old);
    if (old.size != widget.size || old.angle.round() != widget.angle.round() || old.tint != widget.tint || old.glow != widget.glow) _load();
  }

  Future<void> _load() async {
    final n = ++_ask;
    try {
      final im = await MoonArt.get(widget.size * MediaQuery.devicePixelRatioOf(context), widget.angle, tint: widget.tint, glow: widget.glow);
      if (mounted && n == _ask) setState(() => _im = im);
    } catch (e) {
      debugPrint('Luna: Księżyc: $e');
    }
  }

  @override
  Widget build(BuildContext context) => SizedBox(
        width: widget.size,
        height: widget.size,
        child: OverflowBox(
          maxWidth: widget.size / _disc,
          maxHeight: widget.size / _disc,
          child: AnimatedOpacity(
            opacity: _im == null ? 0 : widget.opacity.clamp(0.0, 1.0),
            duration: const Duration(milliseconds: 350),
            child: RawImage(image: _im, width: widget.size / _disc, height: widget.size / _disc, fit: BoxFit.fill, filterQuality: FilterQuality.medium),
          ),
        ),
      );
}
