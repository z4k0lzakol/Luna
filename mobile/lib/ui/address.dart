// Pole adresu i podpowiedzi. Osobny widżet z własnym stanem: każda litera odświeża tylko to pole i listę,
// a nie całą przeglądarkę (stronę, ekran główny i widgety) – to zacinało pisanie.
import 'dart:async';

import 'package:flutter/material.dart';

import '../state.dart';
import '../region.dart';
import '../suggest.dart';
import 'common.dart';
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
      required this.onCancel});

  @override
  State<AddressEditor> createState() => _AddressEditorState();
}

class _AddressEditorState extends State<AddressEditor> {
  late final _addr = TextEditingController.fromValue(
      TextEditingValue(text: widget.initial, selection: TextSelection(baseOffset: 0, extentOffset: widget.initial.length)));
  final _focus = FocusNode();
  List<Entry> _sugg = [];
  List<String> _net = [];
  Timer? _netT;
  Offset? _down;
  bool _wasAll = false;

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (mounted) _focus.requestFocus();
    });
  }

  @override
  void dispose() {
    _netT?.cancel();
    _addr.dispose();
    _focus.dispose();
    super.dispose();
  }

  void _typed(String v) {
    final sugg = widget.s.suggest(v).take(3).toList();
    final net = !widget.s.suggestNet || widget.private || v.trim().length < 2 || v.contains('://');
    if (sugg.isNotEmpty || _sugg.isNotEmpty || (net && _net.isNotEmpty)) {
      setState(() {
        _sugg = sugg;
        if (net) _net = [];
      });
    }
    _netT?.cancel();
    if (net) return;
    _netT = Timer(const Duration(milliseconds: 180), () async {
      final r = await netSuggestions(widget.s.engine, v, params: searchParams(widget.s.engine, languageOf(widget.s), countryOf(widget.s)));
      if (mounted && _addr.text == v && (r.isNotEmpty || _net.isNotEmpty)) setState(() => _net = r);
    });
  }

  /// Dotknięcie w całości zaznaczonego adresu stawia kursor w tym miejscu (iPhone sam zostawiłby zaznaczenie).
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
    final list = (_sugg.isNotEmpty || _net.isNotEmpty)
        ? Container(
            key: const ValueKey('lista'),
            margin: const EdgeInsets.fromLTRB(12, 0, 12, 8),
            constraints: BoxConstraints(maxHeight: MediaQuery.sizeOf(context).height * (top ? 0.6 : 0.45)),
            decoration: BoxDecoration(color: C.card, borderRadius: BorderRadius.circular(16), border: Border.all(color: C.border)),
            child: ListView(shrinkWrap: true, padding: const EdgeInsets.symmetric(vertical: 4), reverse: !top, children: [
              for (final q in _net)
                ListTile(
                  dense: true,
                  leading: const Icon(Icons.search, size: 18, color: C.muted),
                  title: Text(q, maxLines: 1, overflow: TextOverflow.ellipsis, style: const TextStyle(fontSize: 14.5)),
                  trailing: IconButton(
                    tooltip: 'Wstaw do pola',
                    icon: Icon(top ? Icons.south_west : Icons.north_west, size: 16, color: C.muted),
                    onPressed: () {
                      _addr.value = TextEditingValue(text: '$q ', selection: TextSelection.collapsed(offset: q.length + 1));
                      _typed(_addr.text);
                    },
                  ),
                  onTap: () => widget.onGo(q),
                ),
              for (final e in _sugg)
                ListTile(
                  dense: true,
                  leading: SiteLetter(hostOf(e.url), size: 22),
                  title: Text(e.title.isEmpty ? e.url : e.title, maxLines: 1, overflow: TextOverflow.ellipsis),
                  subtitle: Text(hostOf(e.url), style: const TextStyle(color: C.muted)),
                  onTap: () => widget.onOpen(e.url),
                ),
            ]),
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
              // klawiatura do wyszukiwania: ma i spację, i kropkę (ta do samych adresów na iPhonie nie ma spacji)
              keyboardType: TextInputType.webSearch,
              textInputAction: TextInputAction.go,
              autocorrect: false,
              smartQuotesType: SmartQuotesType.disabled,
              smartDashesType: SmartDashesType.disabled,
              autofillHints: null,   // bez szukania haseł i kontaktów do wypełnienia przy każdej literze
              onChanged: _typed,
              onSubmitted: widget.onGo,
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
