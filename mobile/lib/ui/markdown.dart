// Odpowiedzi LunaAI: Markdown jako widgety – nagłówki, listy, tabele, cytaty, kod z kopiowaniem, linki.
// Tekst z sieci nigdy nie jest wykonywany ani pobierany: obrazy i HTML zostają zwykłym tekstem.
import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import 'common.dart' show toast;

const _ink = Color(0xFFE3E4EE), _soft = Color(0xFFA4A8CC), _link = Color(0xFFA9B1FF), _line = Color(0xFF2D3158), _codeBg = Color(0xFF14162A);
const _mono = TextStyle(fontFamily: 'Menlo', fontFamilyFallback: ['Roboto Mono', 'Consolas', 'monospace'], fontSize: 13, height: 1.45, color: Color(0xFFD6DAF8));

/// Fragment wiersza: tekst z wyróżnieniem albo link.
class MdSpan {
  final String text, url;
  final bool bold, italic, strike, code;
  const MdSpan(this.text, {this.bold = false, this.italic = false, this.strike = false, this.code = false, this.url = ''});
  @override
  String toString() => '${bold ? 'b' : ''}${italic ? 'i' : ''}${strike ? 's' : ''}${code ? 'c' : ''}${url.isEmpty ? '' : '<$url>'}[$text]';
}

final _inline = RegExp(r'(`+)([\s\S]+?)\1(?!`)'   // 1–2 kod
    r'|\\([\\`*_{}\[\]()#+\-.!~|>])'   // 3 znak po ukośniku
    r'|!?\[([^\]\n]*)\]\(\s*<?([^\s)>]+)>?(?:\s+"[^"]*")?\s*\)'   // 4–5 link
    r'|<(https?://[^\s>]+)>'   // 6
    r'|(\bhttps?://[^\s<>"„”]+)'   // 7
    r'|(\*\*\*|\*\*|__|~~|\*|_)'   // 8 wyróżnienia
    r'|<br\s*/?>', caseSensitive: false);

bool _web(String u) => u.startsWith('https://') || u.startsWith('http://');

/// Wiersz tekstu na fragmenty. Niezamknięte wyróżnienie zostaje gwiazdką.
List<MdSpan> mdInline(String s, {bool bold = false, bool italic = false, bool strike = false, bool links = true}) {
  final out = <MdSpan>[];
  final buf = StringBuffer();
  void flush() {
    if (buf.isEmpty) return;
    out.add(MdSpan('$buf', bold: bold, italic: italic, strike: strike));
    buf.clear();
  }

  bool word(int i) => i >= 0 && i < s.length && RegExp(r'[\p{L}\p{N}]', unicode: true).hasMatch(s[i]);
  var i = 0;
  while (i < s.length) {
    final m = _inline.matchAsPrefix(s, i);
    if (m == null) {
      buf.write(s[i++]);
      continue;
    }
    if (m[2] != null) {
      flush();
      out.add(MdSpan(m[2]!.trim(), code: true, bold: bold));
    } else if (m[3] != null) {
      buf.write(m[3]);
    } else if (m[5] != null) {
      flush();
      if (links && _web(m[5]!)) {
        final t = mdInline(m[4]!, links: false).map((x) => x.text).join();
        out.add(MdSpan(t.isEmpty ? m[5]! : t, url: m[5]!, bold: bold, italic: italic));
      } else {
        out.add(MdSpan(m[4]!, bold: bold, italic: italic));
      }
    } else if (m[6] != null || m[7] != null) {
      var u = m[6] ?? m[7]!, tail = '';
      while (m[6] == null && RegExp(r'[.,;:!?)\]*_]$').hasMatch(u) && !(u.endsWith(')') && u.contains('('))) {
        tail = u[u.length - 1] + tail;
        u = u.substring(0, u.length - 1);
      }
      if (!links) {
        buf.write(u);
      } else {
        flush();
        out.add(MdSpan(u, url: u, bold: bold, italic: italic));
      }
      i = m.end - tail.length;
      continue;
    } else if (m[8] != null) {
      final k = m[8]!, from = i + k.length;
      // zamknięcie: ten sam znak, niepusty środek, bez spacji przy znaku; „_” nie działa w środku słowa
      var end = -1;
      if (from < s.length && !RegExp(r'\s').hasMatch(s[from]) && !(k[0] == '_' && word(i - 1))) {
        for (var j = s.indexOf(k, from); j >= 0; j = s.indexOf(k, j + 1)) {
          if (j == from || RegExp(r'\s').hasMatch(s[j - 1]) || (k[0] == '_' && word(j + k.length))) continue;
          if (k.length == 1 && ((j + 1 < s.length && s[j + 1] == k) || s[j - 1] == k)) {
            j++;
            continue;
          }
          end = j;
          break;
        }
      }
      if (end < 0) {
        buf.write(k);
      } else {
        flush();
        out.addAll(mdInline(s.substring(from, end),
            bold: bold || (k[0] != '~' && k.length > 1), italic: italic || (k[0] != '~' && k.length != 2), strike: strike || k == '~~', links: links));
        i = end + k.length;
        continue;
      }
    } else {
      buf.write('\n');
    }
    i = m.end;
  }
  flush();
  return out;
}

/// Blok odpowiedzi: p, h1–h3, li, quote, code, table, hr.
class MdBlock {
  final String kind, text, mark;
  final int depth;
  final List<List<String>> rows;
  const MdBlock(this.kind, this.text, {this.depth = 0, this.mark = '', this.rows = const []});
}

final _fence = RegExp(r'^\s{0,3}(`{3,}|~{3,})\s*([^\s`]*)'), _head = RegExp(r'^\s{0,3}(#{1,6})\s+(.*?)\s*#*$'), _hr = RegExp(r'^\s{0,3}([-*_])(\s*\1){2,}\s*$');
final _item = RegExp(r'^(\s*)([-*+•]|\d{1,3}[.)])\s+(.*)$'), _sep = RegExp(r'^\s*\|?\s*:?-+:?\s*(\|\s*:?-+:?\s*)*\|?\s*$');

List<String> _cells(String l) {
  l = l.trim();
  if (l.startsWith('|')) l = l.substring(1);
  if (l.endsWith('|') && !l.endsWith(r'\|')) l = l.substring(0, l.length - 1);
  return l.split(RegExp(r'(?<!\\)\|')).map((c) => c.trim().replaceAll(r'\|', '|')).toList();
}

List<MdBlock> mdBlocks(String src) {
  final l = src.replaceAll('\r\n', '\n').split('\n'), out = <MdBlock>[], p = <String>[];
  void flush() {
    if (p.isNotEmpty) out.add(MdBlock('p', p.join('\n')));
    p.clear();
  }

  for (var i = 0; i < l.length; i++) {
    final s = l[i], f = _fence.firstMatch(s);
    if (f != null) {
      flush();
      final code = <String>[], close = RegExp('^\\s{0,3}${RegExp.escape(f[1]![0])}{${f[1]!.length},}\\s*\$');
      while (++i < l.length && !close.hasMatch(l[i])) {
        code.add(l[i]);
      }
      out.add(MdBlock('code', code.join('\n'), mark: f[2]!));
      continue;
    }
    if (s.trim().isEmpty) {
      flush();
      continue;
    }
    final h = _head.firstMatch(s);
    if (h != null) {
      flush();
      out.add(MdBlock('h${h[1]!.length.clamp(1, 3)}', h[2]!));
      continue;
    }
    if (_hr.hasMatch(s)) {
      flush();
      out.add(const MdBlock('hr', ''));
      continue;
    }
    if (s.trimLeft().startsWith('>')) {
      flush();
      final q = <String>[];
      while (i < l.length && l[i].trimLeft().startsWith('>')) {
        q.add(l[i++].trimLeft().substring(1).trimLeft());
      }
      i--;
      out.add(MdBlock('quote', q.join('\n')));
      continue;
    }
    if (s.contains('|') && i + 1 < l.length && l[i + 1].contains('-') && _sep.hasMatch(l[i + 1]) && _cells(l[i + 1]).length == _cells(s).length) {
      flush();
      final rows = [_cells(s)], n = rows.first.length;
      i++;
      while (i + 1 < l.length && l[i + 1].contains('|') && l[i + 1].trim().isNotEmpty) {
        final c = _cells(l[++i]);
        rows.add([for (var k = 0; k < n; k++) k < c.length ? c[k] : '']);
      }
      out.add(MdBlock('table', '', rows: rows));
      continue;
    }
    final m = _item.firstMatch(s);
    if (m != null) {
      flush();
      final ind = m[1]!.replaceAll('\t', '    ').length;
      var t = m[3]!, mark = RegExp(r'\d').hasMatch(m[2]!) ? '${m[2]!.substring(0, m[2]!.length - 1)}.' : '•';
      final box = RegExp(r'^\[([ xX])\]\s+').firstMatch(t);
      if (box != null) {
        mark = box[1] == ' ' ? '☐' : '☑';
        t = t.substring(box.end);
      }
      // dalszy ciąg punktu w następnych, wciętych wierszach
      while (i + 1 < l.length && l[i + 1].trim().isNotEmpty && RegExp(r'^\s{2,}').hasMatch(l[i + 1]) && !_item.hasMatch(l[i + 1]) && !_fence.hasMatch(l[i + 1])) {
        t += '\n${l[++i].trim()}';
      }
      out.add(MdBlock('li', t, depth: (ind ~/ 2).clamp(0, 4), mark: mark));
      continue;
    }
    p.add(s.trimRight());
  }
  flush();
  return out;
}

class MarkdownView extends StatefulWidget {
  final String text;
  final ValueChanged<String> onLink;
  const MarkdownView(this.text, {super.key, required this.onLink});

  @override
  State<MarkdownView> createState() => _MarkdownViewState();
}

class _MarkdownViewState extends State<MarkdownView> {
  final _taps = <TapGestureRecognizer>[];
  void _free() {
    for (final t in _taps) {
      t.dispose();
    }
    _taps.clear();
  }

  @override
  void dispose() {
    _free();
    super.dispose();
  }

  TextSpan _span(String s, TextStyle st) => TextSpan(
          style: st,
          children: [
            for (final x in mdInline(s))
              if (x.url.isNotEmpty)
                TextSpan(
                    text: x.text,
                    style: TextStyle(color: _link, decoration: TextDecoration.underline, decorationColor: const Color(0x66A9B1FF), fontWeight: x.bold ? FontWeight.w600 : null),
                    recognizer: (_taps..add(TapGestureRecognizer()..onTap = () => widget.onLink(x.url))).last)
              else if (x.code)
                TextSpan(text: x.text, style: _mono.copyWith(fontSize: (st.fontSize ?? 15) - 1.5, backgroundColor: const Color(0xFF20233F)))
              else
                TextSpan(
                    text: x.text,
                    style: TextStyle(
                        fontWeight: x.bold ? FontWeight.w700 : null, fontStyle: x.italic ? FontStyle.italic : null, decoration: x.strike ? TextDecoration.lineThrough : null))
          ]);

  Widget _code(MdBlock b) => Container(
        decoration: BoxDecoration(color: _codeBg, borderRadius: BorderRadius.circular(12), border: Border.all(color: _line)),
        child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
          Padding(
            padding: const EdgeInsets.fromLTRB(12, 2, 2, 0),
            child: Row(children: [
              Expanded(child: Text(b.mark, style: const TextStyle(fontSize: 11.5, color: Color(0xFF8F93B8)))),
              IconButton(
                  tooltip: 'Kopiuj kod',
                  visualDensity: VisualDensity.compact,
                  icon: const Icon(Icons.copy, size: 16, color: Color(0xFF8F93B8)),
                  onPressed: () {
                    Clipboard.setData(ClipboardData(text: b.text));
                    toast(context, 'Skopiowano kod');
                  }),
            ]),
          ),
          SingleChildScrollView(scrollDirection: Axis.horizontal, padding: const EdgeInsets.fromLTRB(12, 0, 12, 12), child: Text(b.text, style: _mono)),
        ]),
      );

  Widget _table(MdBlock b) => SingleChildScrollView(
        scrollDirection: Axis.horizontal,
        child: ClipRRect(
          borderRadius: BorderRadius.circular(10),
          child: Table(
            defaultColumnWidth: const IntrinsicColumnWidth(),
            border: TableBorder.all(color: _line, borderRadius: BorderRadius.circular(10)),
            children: [
              for (final (i, r) in b.rows.indexed)
                TableRow(decoration: BoxDecoration(color: i == 0 ? const Color(0xFF1C1F3A) : null), children: [
                  for (final c in r)
                    ConstrainedBox(
                        constraints: const BoxConstraints(maxWidth: 230),
                        child: Padding(
                            padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 7),
                            child: Text.rich(_span(c, TextStyle(fontSize: 13.5, height: 1.4, color: _ink, fontWeight: i == 0 ? FontWeight.w600 : null)))))
                ]),
            ],
          ),
        ),
      );

  @override
  Widget build(BuildContext context) {
    _free();
    const base = TextStyle(fontSize: 15.5, height: 1.5, color: _ink);
    final all = mdBlocks(widget.text);
    return Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
      for (final (i, b) in all.indexed)
        Padding(
          padding: EdgeInsets.only(
              top: i == 0
                  ? 0
                  : b.kind == 'li' && all[i - 1].kind == 'li'
                      ? 4
                      : b.kind.startsWith('h')
                          ? 16
                          : 10),
          child: switch (b.kind) {
            'h1' || 'h2' || 'h3' => Text.rich(_span(b.text, base.copyWith(fontSize: const {'h1': 20.0, 'h2': 18.0, 'h3': 16.0}[b.kind], fontWeight: FontWeight.w700, height: 1.3))),
            'li' => Padding(
                padding: EdgeInsets.only(left: 2.0 + b.depth * 16),
                child: Row(crossAxisAlignment: CrossAxisAlignment.start, children: [
                  SizedBox(width: b.mark.length > 2 ? 30 : 20, child: Text(b.mark, style: base.copyWith(color: _soft))),
                  Expanded(child: Text.rich(_span(b.text, base))),
                ])),
            'quote' => Container(
                padding: const EdgeInsets.fromLTRB(12, 2, 0, 2),
                decoration: const BoxDecoration(border: Border(left: BorderSide(color: Color(0xFF4A4FB0), width: 3))),
                child: Text.rich(_span(b.text, base.copyWith(color: const Color(0xFFBFC3E0))))),
            'code' => _code(b),
            'table' => _table(b),
            'hr' => const Divider(height: 8, thickness: 1, color: _line),
            _ => Text.rich(_span(b.text, base)),
          },
        ),
    ]);
  }
}
