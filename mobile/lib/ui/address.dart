// Pole adresu i podpowiedzi. Osobny widżet z własnym stanem: każda litera odświeża tylko to pole i listę,
// a nie całą przeglądarkę (stronę, ekran główny i widgety) – to zacinało pisanie.
import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import '../plus.dart';
import '../rank.dart' hide Page;
import '../region.dart';
import '../state.dart';
import '../suggest.dart';
import 'common.dart';
import 'plus_ui.dart' show ReadRow;
import 'private.dart';

class AddressEditor extends StatefulWidget {
  final LunaState s;

  /// Tekst na start (adres strony) – od razu cały zaznaczony.
  final String initial;
  final String hint;

  /// Karta prywatna: wpisywany tekst nie wychodzi do wyszukiwarki, dopóki nie zostanie zatwierdzony.
  final bool private;

  /// Pasek u góry (telefon poziomo) – lista pod polem zamiast nad nim.
  final bool top;
  final void Function(String text) onGo;
  final void Function(String url) onOpen;

  /// Otwarcie strony na zdaniu znalezionym w jej treści.
  final void Function(ReadHit hit)? onRead;

  /// Przejście do otwartej karty z listy podpowiedzi; `tab` to karta, której adres jest edytowany.
  final void Function(String id) onTab;
  final String tab;
  final VoidCallback onCancel;
  const AddressEditor(
      {super.key,
      required this.s,
      required this.initial,
      required this.hint,
      required this.private,
      required this.top,
      required this.onGo,
      required this.onOpen,
      this.onRead,
      required this.onTab,
      this.tab = '',
      required this.onCancel});

  @override
  State<AddressEditor> createState() => _AddressEditorState();
}

/// Dopełnia adres znanej strony w trakcie pisania: „yo” → „youtube.com” z zaznaczoną dopisaną częścią, więc następna
/// litera ją zastępuje, a Backspace usuwa. Przy kasowaniu i wklejaniu nic nie dopisuje.
class _Complete extends TextInputFormatter {
  final (String, String)? Function(String typed) find;
  _Complete(this.find);

  /// To, co naprawdę wpisano, i dopełnienie stojące teraz w polu (tekst, adres strony).
  String typed = '';
  (String, String)? hit;

  void set(String text) {
    typed = text;
    hit = null;
  }

  @override
  TextEditingValue formatEditUpdate(TextEditingValue old, TextEditingValue v) {
    if (v.text == old.text) return v;
    final s = old.selection, was = s.isValid && !s.isCollapsed ? old.text.replaceRange(s.start, s.end, '') : old.text, n = v.text.length;
    set(v.text);
    if (n <= was.length || n - was.length > 2 || !v.text.startsWith(was) || !v.selection.isCollapsed || v.selection.end != n) return v;
    hit = find(v.text);
    final full = hit?.$1;
    return full == null || full.length == n ? v : TextEditingValue(text: full, selection: TextSelection(baseOffset: full.length, extentOffset: n));
  }
}

class _AddressEditorState extends State<AddressEditor> {
  late final _addr = TextEditingController.fromValue(
      TextEditingValue(text: widget.initial, selection: TextSelection(baseOffset: 0, extentOffset: widget.initial.length)));
  final _focus = FocusNode();
  /// W karcie prywatnej i za kurtyną historia i zakładki się nie pokazują.
  bool get _quiet => widget.private || Plus.i.curtain;
  Index _known() => Plus.i.curtain ? Index(const [], 0) : indexOf(widget.s);
  late Index _index = _known();
  late final _done = _Complete((t) => widget.s.suggestInline && !appKeywords.containsKey(t.toLowerCase()) ? _index.inline(t) : null);
  late List<Hint> _hints = _quiet ? [] : startHints(_index);
  List<Net> _net = [];
  List<ReadHit> _reads = const [];
  String _readFor = '';
  Timer? _readT;
  String _netFor = '', _seen = '';
  Timer? _netT;
  DateTime _since = DateTime.now();
  Offset? _down;
  bool _wasAll = false;

  /// Przytrzymana podpowiedź z historii – pokazuje „Usuń”.
  Hint? _held;

  @override
  void initState() {
    super.initState();
    _addr.addListener(_changed);
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (mounted) _focus.requestFocus();
    });
  }

  @override
  void dispose() {
    _netT?.cancel();
    _readT?.cancel();
    _addr.dispose();
    _focus.dispose();
    super.dispose();
  }

  void _show() {
    _held = null;
    _hints = _done.typed.trim().isEmpty
        ? (_quiet ? [] : startHints(_index))
        : hintsFor(widget.s, _index, _done.typed, private: widget.private, self: widget.tab, done: _done.hit, net: _net, reads: _reads);
  }

  /// Nie wystarczy samo „tekst się zmienił”: litera zgodna z dopełnieniem zostawia w polu ten sam tekst.
  void _changed() {
    if (_done.typed == _seen) return;
    _seen = _done.typed;
    _typed();
  }

  /// Szukanie w treści stron zaczyna się po krótkiej przerwie w pisaniu, więc nie spowalnia klawiatury.
  void _lookUp() {
    final q = _done.typed.trim();
    if (_quiet || !Plus.i.on('recall') || Plus.i.reads.list.isEmpty) return;
    if (_readFor.isEmpty || !q.startsWith(_readFor)) _reads = const [];
    _readT?.cancel();
    _readT = Timer(const Duration(milliseconds: 130), () async {
      final r = await Plus.i.reads.find(q, 2, () => !mounted || _done.typed.trim() != q);
      if (r == null || !mounted || _done.typed.trim() != q || (r.isEmpty && _reads.isEmpty)) return;
      setState(() {
        _reads = r;
        _readFor = q;
        _show();
      });
    });
  }

  void _typed() {
    _lookUp();
    final s = widget.s, q = netText(_done.typed);
    final ask = s.suggestNet && !widget.private && q.length >= 2 && q.length <= longestNet && !q.contains('://') && (q.contains(' ') || !q.contains('.'));
    final known = ask ? cachedNet(s.engine, q) : null;
    if (known != null) {
      _net = known;
      _netFor = q;
    } else if (ask && _netFor.isNotEmpty && q.startsWith(_netFor)) {
      // zanim przyjdzie nowa odpowiedź, zostają poprzednie, pasujące na początku – lista nie miga
      final k = fold(q);
      _net = [..._net.where((x) => fold(x.text).startsWith(k)), ..._net.where((x) => !fold(x.text).startsWith(k))];
    } else {
      _net = [];
      _netFor = '';
    }
    setState(_show);
    final waiting = _netT?.isActive ?? false;
    _netT?.cancel();
    if (!ask || known != null) return;
    // pauza 90 ms w pisaniu, ale przy szybkim pisaniu bez przerw najwyżej 300 ms od ostatniego pytania
    if (!waiting) _since = DateTime.now();
    if (DateTime.now().difference(_since).inMilliseconds > 300) {
      _fetch(q);
    } else {
      _netT = Timer(const Duration(milliseconds: 90), () => _fetch(q));
    }
  }

  Future<void> _fetch(String q) async {
    final s = widget.s, r = await netSuggestions(s.engine, q, params: suggestParams(s.engine, languageOf(s), countryOf(s)));
    if (!mounted) return;
    final now = netText(_done.typed);
    if (!now.startsWith(q) || (now != q && _netFor.length > q.length)) return;   // tekst jest już inny albo jest nowsza odpowiedź
    setState(() {
      if (r == null) {   // brak odpowiedzi: zostają podpowiedzi, które wciąż pasują
        final k = fold(now);
        _net = [for (final x in _net) if (fold(x.text).startsWith(k)) x];
      } else {
        _net = r;
        _netFor = q;
      }
      _show();
    });
  }

  void _submit(String v) {
    final d = _done.hit;
    d != null && v == d.$1 ? widget.onOpen(d.$2) : widget.onGo(v);
  }

  void _choose(Hint h) {
    switch (h.kind) {
      case HintKind.tab:
        widget.onTab(h.url);
      case HintKind.answer:
        Clipboard.setData(ClipboardData(text: h.text));
        toast(context, 'Skopiowano wynik: ${h.text}');
      case HintKind.go:
        widget.onGo(_done.typed);
      case HintKind.read:
        widget.onRead == null ? widget.onOpen(h.url) : widget.onRead!(h.read!);
      default:
        widget.onOpen(h.url.isEmpty ? widget.s.searchFor(h.text) : h.url);
    }
  }

  void _insert(String text) {
    _done.set('$text ');
    _addr.value = TextEditingValue(text: '$text ', selection: TextSelection.collapsed(offset: text.length + 1));
  }

  void _remove(Hint h) {
    removeHint(widget.s, h);
    _index = _known();
    setState(_show);
  }

  Widget _row(Hint h, bool top) {
    if (h.read != null) {   // nagłówek stoi nad pierwszą z tych podpowiedzi, a nad klawiaturą lista rośnie w górę
      final l = _hints.where((x) => x.read != null);
      return ReadRow(h.read!, head: identical(h, top ? l.first : l.last), onTap: () => _choose(h));
    }
    const style = TextStyle(fontSize: 14.5), muted = TextStyle(color: C.muted, fontSize: 12.5);
    final page = h.kind == HintKind.url || h.kind == HintKind.tab, query = h.kind == HintKind.search || h.kind == HintKind.past;
    final icon = switch (h.kind) {
      HintKind.past => Icons.history,
      HintKind.answer => Icons.content_copy,
      HintKind.go when h.url.isNotEmpty => Icons.public,
      _ => Icons.search,
    };
    final text = h.kind == HintKind.answer ? '= ${h.text}' : h.text;
    return ListTile(
      dense: true,
      leading: page ? SiteLetter(h.kind == HintKind.tab ? hostOf(widget.s.byId(h.url)?.url ?? '') : hostOf(h.url), size: 22) : Icon(icon, size: 18, color: C.muted),
      title: h.head == 0
          ? Text(text, maxLines: 1, overflow: TextOverflow.ellipsis, style: page ? null : style)
          : Text.rich(TextSpan(text: text.substring(0, h.head), children: [TextSpan(text: text.substring(h.head), style: const TextStyle(fontWeight: FontWeight.w600))]),
              maxLines: 1, overflow: TextOverflow.ellipsis, style: page ? null : style),
      subtitle: page && h.sub.isNotEmpty ? Text(h.sub, maxLines: 1, overflow: TextOverflow.ellipsis, style: const TextStyle(color: C.muted)) : null,
      trailing: identical(h, _held)
          ? TextButton(onPressed: () => _remove(h), child: const Text('Usuń', style: TextStyle(color: C.text)))
          : query && h.url.isEmpty
              ? IconButton(tooltip: 'Wstaw do pola', icon: Icon(top ? Icons.south_west : Icons.north_west, size: 16, color: C.muted), onPressed: () => _insert(h.text))
              : page || h.sub.isEmpty
                  ? null
                  : Text(h.sub, style: muted),
      onTap: () => _choose(h),
      onLongPress: h.del ? () => setState(() => _held = h) : null,
    );
  }

  /// Dotknięcie w całości zaznaczonego adresu stawia kursor w tym miejscu (sam system może zostawić zaznaczenie).
  void _tapped() {
    final at = _down;
    final ed = _focus.context?.findAncestorStateOfType<EditableTextState>();
    if (!_wasAll || at == null || ed == null) return;
    ed.hideToolbar();
    _addr.selection = TextSelection.fromPosition(ed.renderEditable.getPositionForPoint(at));
  }

  @override
  Widget build(BuildContext context) {
    final top = widget.top, line = widget.private ? P.border : C.border2;
    final list = _hints.isNotEmpty
        ? Container(
            key: const ValueKey('lista'),
            margin: const EdgeInsets.fromLTRB(12, 0, 12, 8),
            constraints: BoxConstraints(maxHeight: MediaQuery.sizeOf(context).height * (top ? 0.6 : 0.45)),
            child: Material(
              color: C.card,
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16), side: const BorderSide(color: C.border)),
              clipBehavior: Clip.antiAlias,
              child: ListView(shrinkWrap: true, padding: const EdgeInsets.symmetric(vertical: 4), reverse: !top, children: [for (final h in _hints) _row(h, top)]),
            ),
          )
        : const SizedBox.shrink(key: ValueKey('lista'));
    final field = Padding(
      key: const ValueKey('pole'),
      padding: EdgeInsets.fromLTRB(12, 8, 12, top ? 8 : 10),
      child: Row(children: [
        Expanded(
          child: Listener(
            onPointerDown: (e) {
              final v = _addr.selection;
              _down = e.position;
              _wasAll = _focus.hasFocus && _addr.text.isNotEmpty && v.start == 0 && v.end == _addr.text.length;
            },
            child: TextField(
              controller: _addr,
              focusNode: _focus,
              selectAllOnFocus: true,
              onTap: _tapped,
              // klawiatura do wyszukiwania: ma i spację, i kropkę (ta do samych adresów bywa bez spacji)
              keyboardType: TextInputType.webSearch,
              textInputAction: TextInputAction.go,
              autocorrect: false,
              smartQuotesType: SmartQuotesType.disabled,
              smartDashesType: SmartDashesType.disabled,
              autofillHints: null,   // bez szukania haseł i kontaktów do wypełnienia przy każdej literze
              inputFormatters: [_done],
              onSubmitted: _submit,
              style: const TextStyle(fontSize: 15),
              decoration: InputDecoration(
                hintText: widget.hint,
                isDense: true,
                filled: true,
                fillColor: widget.private ? P.field : C.field,
                prefixIcon: Icon(widget.private ? Icons.visibility_off_outlined : Icons.search, size: 18, color: widget.private ? P.accent : const Color(0xFF8F8F8F)),
                contentPadding: const EdgeInsets.symmetric(horizontal: 14, vertical: 14),
                border: OutlineInputBorder(borderRadius: BorderRadius.circular(15), borderSide: BorderSide(color: line)),
                enabledBorder: OutlineInputBorder(borderRadius: BorderRadius.circular(15), borderSide: BorderSide(color: line)),
                focusedBorder: OutlineInputBorder(borderRadius: BorderRadius.circular(15), borderSide: BorderSide(color: widget.private ? const Color(0xFF7A62A8) : const Color(0xFF555555))),
              ),
            ),
          ),
        ),
        TextButton(onPressed: widget.onCancel, child: const Text('Anuluj', style: TextStyle(color: C.text2))),
      ]),
    );
    return Column(mainAxisSize: MainAxisSize.min, children: top ? [field, list] : [list, field]);
  }
}
