// Gotowe odpowiedzi w pasku: „12*7”, „15% z 200”, „10 km na mile”. Liczone tutaj, bez sieci.
// Na komputerze to samo robi rust/home/src/answer.rs.
import 'dart:math';

/// Wynik do pokazania, zapisany tak jak pytanie (z przecinkiem albo kropką); null – to nie jest działanie.
String? answer(String q) {
  q = q.trim().replaceFirst(RegExp(r'=+$'), '').trimRight();
  if (q.length > 80 || !q.contains(RegExp('[0-9]'))) return null;
  final u = _convert(q), v = u?.$1 ?? _percentOf(q) ?? _calc(q);
  if (v == null || !v.isFinite) return null;
  final s = q.contains('.') ? _show(v) : _show(v).replaceAll('.', ',');
  return u == null ? s : '$s ${u.$2}';
}

String _show(double v) {
  final a = v.abs();
  if (a != 0 && (a < 1e-6 || a >= 1e15)) return v.toStringAsExponential(6);
  var s = v.toStringAsFixed(a >= 1000 ? 4 : a >= 1 ? 8 : 10);
  if (s.contains('.')) s = s.replaceFirst(RegExp(r'\.?0+$'), '');
  return s == '-0' ? '0' : s;
}

double? _num(String s) {
  s = s.trim().replaceAll(',', '.');
  return RegExp(r'^-?[0-9.]+$').hasMatch(s) ? double.tryParse(s) : null;
}

double? _percentOf(String q) {
  final m = RegExp(r'^([^%]+)%\s*(?:z|od|of)\s+(.+)$').firstMatch(q), a = m == null ? null : _num(m[1]!), b = m == null ? null : _num(m[2]!);
  return a == null || b == null ? null : a * b / 100;
}

/// Działanie; data, telefon i sama liczba to nie działania.
double? _calc(String q) {
  if (!RegExp(r'^[0-9 .,+\-*/x×÷:^()%]+$').hasMatch(q)) return null;
  final t = q.replaceAll(' ', '').replaceAll(RegExp('[x×]'), '*').replaceAll(RegExp('[÷:]'), '/').replaceAll(',', '.');
  if (t.length < 2 || !t.substring(1).contains(RegExp(r'[+\-*/^]'))) return null;
  if (!t.contains(RegExp(r'[+*^().%]')) && ('-'.allMatches(t).length > 1 || q.contains(':'))) return null;   // 2026-12-24, 600-700-800, 12:30
  final p = _Parser(t), v = p.sum();
  return p.i == t.length ? v : null;
}

class _Parser {
  final String t;
  int i = 0;
  _Parser(this.t);
  bool eat(String c) {
    final y = i < t.length && t[i] == c;
    if (y) i++;
    return y;
  }

  double? sum() {
    var a = mul()?.$1;
    while (a != null) {
      final s = eat('+') ? 1 : eat('-') ? -1 : 0;
      if (s == 0) break;
      final b = mul();
      a = b == null ? null : a + s * (b.$2 ? a * b.$1 : b.$1);   // 200+10% = 220
    }
    return a;
  }

  (double, bool)? mul() {
    var a = power();
    while (a != null) {
      final m = eat('*');
      if (!m && !eat('/')) break;
      final b = power();
      a = b == null ? null : (m ? a.$1 * b.$1 : a.$1 / b.$1, false);
    }
    return a;
  }

  (double, bool)? power() {
    if (eat('-')) {
      final x = power();
      return x == null ? null : (-x.$1, false);
    }
    var a = atom();
    if (a == null) return null;
    if (eat('^')) {
      final b = power();
      if (b == null) return null;
      a = pow(a, b.$1).toDouble();
    }
    return eat('%') ? (a / 100, true) : (a, false);
  }

  double? atom() {
    if (eat('(')) {
      final v = sum();
      return eat(')') ? v : null;
    }
    final m = RegExp(r'[0-9.]+').matchAsPrefix(t, i);
    if (m == null) return null;
    i = m.end;
    return double.tryParse(m[0]!);
  }
}

/// Miary: rodzaj, ile to jednostek podstawowych, zapis wyniku, nazwy.
const _units = <(int, double, String, String)>[
  (1, 0.001, 'mm', 'mm milimetry milimetrów'), (1, 0.01, 'cm', 'cm centymetry centymetrów'), (1, 1, 'm', 'm metr metry metrów'),
  (1, 1000, 'km', 'km kilometr kilometry kilometrów'), (1, 0.0254, 'cala', 'cal cale cali in inch'), (1, 0.3048, 'stopy', 'stopa stopy stóp ft'), (1, 1609.344, 'mili', 'mila mile mil mi'),
  (2, 1, 'g', 'g gram gramy gramów'), (2, 10, 'dag', 'dag deko dekagramów'), (2, 1000, 'kg', 'kg kilo kilogram kilogramy kilogramów'), (2, 1000000, 't', 't tona tony ton'),
  (2, 453.59237, 'funta', 'funt funty funtów lb lbs'), (2, 28.349523125, 'uncji', 'uncja uncje uncji oz'),
  (3, 0.001, 'ml', 'ml mililitry mililitrów'), (3, 1, 'l', 'l litr litry litrów'), (3, 3.785411784, 'galona', 'galon galony galonów gal'), (3, 0.25, 'szklanki', 'szklanka szklanki szklanek'),
  (4, 1, 'km/h', 'km/h kmh'), (4, 3.6, 'm/s', 'm/s'), (4, 1.609344, 'mph', 'mph'), (5, 1, '°C', 'c °c'), (5, 1, '°F', 'f °f'),
  (6, 1, 'MB', 'mb'), (6, 1024, 'GB', 'gb'), (6, 1048576, 'TB', 'tb'), (7, 1, 'min', 'min minuty minut'), (7, 60, 'h', 'h godziny godzin'), (7, 1440, 'dnia', 'dni dzień doby'), (7, 1 / 60, 's', 's sekundy sekund'),
];

(double, String)? _convert(String q) {
  final m = RegExp(r'^([0-9 .,\-]+)(\S+)\s+(?:na|w|to|in|ile)\s+(\S+)$').firstMatch(q.toLowerCase());
  final v = m == null ? null : _num(m[1]!.replaceAll(' ', ''));
  if (m == null || v == null) return null;
  (int, double, String, String)? find(String s) => _units.where((u) => u.$4.split(' ').contains(s)).firstOrNull;
  final a = find(m[2]!), b = find(m[3]!);
  if (a == null || b == null || a.$1 != b.$1 || a.$3 == b.$3) return null;
  return (a.$1 == 5 ? (a.$3 == '°C' ? v * 9 / 5 + 32 : (v - 32) * 5 / 9) : v * a.$2 / b.$2, b.$3);
}
