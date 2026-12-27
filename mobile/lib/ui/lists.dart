// Historia, zakładki, notatki, tarcza, ustawienia i tryb czytania.

import 'package:flutter/material.dart';

import '../adblock.dart';
import '../rank.dart' show Query, fold;
import '../state.dart';
import 'common.dart';
import 'plus_ui.dart' show ConsentRows;

class _Page extends StatelessWidget {
  final String title;
  final List<Widget> actions;
  final Widget child;
  const _Page({required this.title, required this.child, this.actions = const []});

  @override
  Widget build(BuildContext context) => Scaffold(
        backgroundColor: C.bg,
        body: SafeArea(
          child: Column(children: [
            Padding(
              padding: const EdgeInsets.fromLTRB(4, 6, 8, 0),
              child: Row(children: [
                IconButton(tooltip: 'Wróć', onPressed: () => Navigator.pop(context), icon: const Icon(Icons.chevron_left, color: C.text2)),
                Expanded(child: Text(title, style: const TextStyle(fontSize: 20, fontWeight: FontWeight.w500))),
                ...actions,
              ]),
            ),
            Expanded(child: child),
          ]),
        ),
      );
}

class EntryList extends StatefulWidget {
  final LunaState s;
  final String title;
  final List<Entry> Function() items;
  final ValueChanged<String> onOpen;
  final String empty;
  final VoidCallback? onClear;
  const EntryList({super.key, required this.s, required this.title, required this.items, required this.onOpen, required this.empty, this.onClear});

  @override
  State<EntryList> createState() => _EntryListState();
}

class _EntryListState extends State<EntryList> {
  String _q = '';

  /// Tytuł i adres gotowe do szukania – liczone raz dla każdego wpisu, dopóki lista jest otwarta.
  final _hay = Expando<String>();

  @override
  Widget build(BuildContext context) => _Page(
        title: widget.title,
        actions: [
          if (widget.onClear != null)
            TextButton(
                onPressed: () {
                  widget.onClear!();
                  setState(() {});
                },
                child: const Text('Wyczyść', style: TextStyle(color: C.muted))),
        ],
        child: AnimatedBuilder(
          animation: widget.s,
          builder: (ctx, _) {
            final list = Query(_q).pick(widget.items(), (e) => _hay[e] ??= fold('${e.title} ${e.url}'));
            final top = [
              TextFormField(
                initialValue: _q,
                onChanged: (v) => setState(() => _q = v),
                decoration: InputDecoration(
                  isDense: true,
                  hintText: 'Szukaj',
                  prefixIcon: const Icon(Icons.search, size: 18),
                  filled: true,
                  fillColor: C.field,
                  border: OutlineInputBorder(borderRadius: BorderRadius.circular(14), borderSide: const BorderSide(color: C.border2)),
                ),
              ),
              const SizedBox(height: 10),
              if (list.isEmpty)
                Padding(
                    padding: const EdgeInsets.all(24),
                    child: Text(_q.trim().isEmpty ? widget.empty : 'Nic nie znaleziono. Spróbuj innego słowa.', textAlign: TextAlign.center, style: const TextStyle(color: C.muted))),
            ];
            // wiersze powstają dopiero przy przewijaniu, więc długa historia otwiera się od razu
            return ListView.builder(
              padding: const EdgeInsets.fromLTRB(16, 8, 16, 24),
              itemCount: top.length + list.length,
              itemBuilder: (ctx, i) {
                if (i < top.length) return top[i];
                final e = list[i - top.length];
                return Dismissible(
                  key: ObjectKey(e),
                  onDismissed: (_) {
                    widget.items().remove(e);
                    widget.s.changed();
                  },
                  child: ListTile(
                    contentPadding: const EdgeInsets.symmetric(horizontal: 4),
                    leading: SiteLetter(hostOf(e.url), size: 28),
                    title: Text(e.title.isEmpty ? e.url : e.title, maxLines: 1, overflow: TextOverflow.ellipsis),
                    subtitle: Text(hostOf(e.url), style: const TextStyle(color: C.muted, fontSize: 12)),
                    onTap: () {
                      Navigator.pop(context);
                      widget.onOpen(e.url);
                    },
                  ),
                );
              },
            );
          },
        ),
      );
}

class NotesScreen extends StatelessWidget {
  final LunaState s;
  const NotesScreen(this.s, {super.key});

  Future<void> _edit(BuildContext context, [int? i]) async {
    final c = TextEditingController(text: i == null ? '' : s.notes[i]);
    final v = await showDialog<String>(
      context: context,
      builder: (ctx) => AlertDialog(
        backgroundColor: C.sheet,
        title: Text(i == null ? 'Nowa notatka' : 'Notatka'),
        content: TextField(controller: c, autofocus: true, minLines: 4, maxLines: 10),
        actions: [
          TextButton(onPressed: () => Navigator.pop(ctx), child: const Text('Anuluj')),
          TextButton(onPressed: () => Navigator.pop(ctx, c.text), child: const Text('Zapisz')),
        ],
      ),
    );
    if (v == null) return;
    if (i == null) {
      if (v.trim().isNotEmpty) s.notes.insert(0, v.trim());
    } else if (v.trim().isEmpty) {
      s.notes.removeAt(i);
    } else {
      s.notes[i] = v.trim();
    }
    s.changed();
  }

  @override
  Widget build(BuildContext context) => _Page(
        title: 'Notatki',
        actions: [IconButton(tooltip: 'Nowa notatka', onPressed: () => _edit(context), icon: const Icon(Icons.add, color: C.text2))],
        child: AnimatedBuilder(
          animation: s,
          builder: (ctx, _) => ListView(padding: const EdgeInsets.fromLTRB(16, 8, 16, 24), children: [
            if (s.notes.isEmpty) const Padding(padding: EdgeInsets.all(24), child: Text('Brak notatek. Dodaj pierwszą przyciskiem +.', textAlign: TextAlign.center, style: TextStyle(color: C.muted))),
            for (var i = 0; i < s.notes.length; i++)
              Padding(
                padding: const EdgeInsets.only(bottom: 10),
                child: LunaCard(onTap: () => _edit(context, i), child: Text(s.notes[i], maxLines: 6, overflow: TextOverflow.ellipsis, style: const TextStyle(height: 1.45))),
              ),
          ]),
        ),
      );
}

/// Tarcza: blokada reklam i śledzenia, wyjątek dla strony, listy filtrów.
class ShieldSheet extends StatefulWidget {
  final LunaState s;
  final String host;
  final int blockedHere;
  final VoidCallback onChanged;

  /// Luna odmówiła na tej stronie zgody na ciasteczka; `onAsk` – strona ma zapytać sama.
  final bool refused;
  final VoidCallback? onAsk;
  const ShieldSheet({super.key, required this.s, required this.host, required this.blockedHere, required this.onChanged, this.refused = false, this.onAsk});

  @override
  State<ShieldSheet> createState() => _ShieldSheetState();
}

class _ShieldSheetState extends State<ShieldSheet> {
  @override
  Widget build(BuildContext context) {
    final s = widget.s, ab = AdBlock.instance;
    final base = hostOf('https://${widget.host}');
    final allowed = widget.host.isNotEmpty && s.allowedHere(widget.host);
    return ListView(padding: const EdgeInsets.fromLTRB(16, 0, 16, 24), children: [
      Row(children: [
        Icon(s.adblock && !allowed ? Icons.shield : Icons.shield_outlined, size: 30, color: C.text),
        const SizedBox(width: 12),
        Expanded(
          child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
            Text(s.adblock ? (allowed ? 'Blokada wyłączona na tej stronie' : 'Blokada reklam i śledzenia działa') : 'Blokada wyłączona',
                style: const TextStyle(fontSize: 16, fontWeight: FontWeight.w500)),
            if (widget.host.isNotEmpty) Text(widget.host, style: const TextStyle(color: C.muted, fontSize: 12.5)),
          ]),
        ),
      ]),
      const SizedBox(height: 14),
      if (widget.blockedHere > 0 || s.blockedTotal > 0)
        LunaCard(
          child: Row(children: [
            Expanded(child: _stat('${widget.blockedHere}', 'na tej stronie')),
            Expanded(child: _stat('${s.blockedTotal}', 'łącznie')),
          ]),
        ),
      const SizedBox(height: 10),
      SwitchListTile(
        contentPadding: EdgeInsets.zero,
        title: const Text('Blokuj reklamy i śledzenie'),
        value: s.adblock,
        onChanged: (v) {
          s.adblock = v;
          s.changed();
          widget.onChanged();
          setState(() {});
        },
      ),
      if (widget.host.isNotEmpty)
        SwitchListTile(
          contentPadding: EdgeInsets.zero,
          title: Text('Blokuj na $base'),
          subtitle: const Text('Wyłącz, jeśli strona przez blokadę nie działa', style: TextStyle(color: C.muted, fontSize: 12.5)),
          value: !allowed,
          onChanged: s.adblock
              ? (v) {
                  if (v) {
                    s.allow.removeWhere((d) => widget.host == d || widget.host.endsWith('.$d'));
                  } else {
                    s.allow.add(base);
                  }
                  s.changed();
                  widget.onChanged();
                  setState(() {});
                }
              : null,
        ),
      ConsentRows(host: base, refused: widget.refused, onAsk: () => widget.onAsk?.call()),
      const SizedBox(height: 8),
      const SectionLabel('Listy filtrów'),
      for (final l in filterLists) ListTile(contentPadding: EdgeInsets.zero, dense: true, title: Text(l.name), subtitle: Text(Uri.parse(l.url).host, style: const TextStyle(color: C.muted))),
      Text(
        ab.ready
            ? '${ab.domains} zablokowanych domen · aktualizacja ${ab.updated!.day}.${two(ab.updated!.month)}.${ab.updated!.year}'
            : (ab.busy ? 'Pobieranie list…' : (ab.error ?? 'Listy nie zostały jeszcze pobrane.')),
        style: const TextStyle(color: C.muted, fontSize: 12.5),
      ),
      const SizedBox(height: 10),
      Align(
        alignment: Alignment.centerLeft,
        child: OutlinedButton.icon(
          onPressed: ab.busy
              ? null
              : () async {
                  setState(() {});
                  final ok = await ab.update();
                  widget.onChanged();
                  if (mounted) {
                    setState(() {});
                    toast(context, ok ? 'Listy zaktualizowane' : (ab.error ?? 'Nie udało się'));
                  }
                },
          icon: const Icon(Icons.refresh, size: 18),
          label: const Text('Aktualizuj listy'),
          style: OutlinedButton.styleFrom(foregroundColor: C.text, side: const BorderSide(color: C.border2)),
        ),
      ),
      const SizedBox(height: 14),
      const Text('Reklamy na YouTube usuwa osobny skrypt Luny. Na iPhonie blokadą zarządza system (reguły WebKit), więc licznik pokazuje tylko Android.',
          style: TextStyle(color: Color(0xFF7A7A7A), fontSize: 12, height: 1.5)),
    ]);
  }

  Widget _stat(String n, String l) => Column(children: [
        Text(n, style: const TextStyle(fontSize: 26, fontWeight: FontWeight.w300)),
        Text(l, style: const TextStyle(color: C.muted, fontSize: 12)),
      ]);
}

class ReaderItem {
  final bool heading;
  final String text;
  ReaderItem(this.heading, this.text);
}

class ReaderScreen extends StatefulWidget {
  final String title, site;
  final List<ReaderItem> items;
  const ReaderScreen({super.key, required this.title, required this.site, required this.items});

  @override
  State<ReaderScreen> createState() => _ReaderScreenState();
}

class _ReaderScreenState extends State<ReaderScreen> {
  double _size = 18;

  @override
  Widget build(BuildContext context) => Scaffold(
        backgroundColor: const Color(0xFF101010),
        body: SafeArea(
          child: Column(children: [
            Row(children: [
              IconButton(tooltip: 'Zamknij', onPressed: () => Navigator.pop(context), icon: const Icon(Icons.close, color: C.text2)),
              Expanded(child: Text(widget.site, style: const TextStyle(color: C.muted, fontSize: 13))),
              IconButton(tooltip: 'Mniejsza czcionka', onPressed: () => setState(() => _size = (_size - 1).clamp(14, 28)), icon: const Icon(Icons.text_decrease, color: C.text2)),
              IconButton(tooltip: 'Większa czcionka', onPressed: () => setState(() => _size = (_size + 1).clamp(14, 28)), icon: const Icon(Icons.text_increase, color: C.text2)),
            ]),
            Expanded(
              child: ListView(padding: const EdgeInsets.fromLTRB(24, 12, 24, 48), children: [
                Text(widget.title, style: TextStyle(fontSize: _size + 10, fontWeight: FontWeight.w600, height: 1.25)),
                const SizedBox(height: 20),
                for (final it in widget.items)
                  Padding(
                    padding: EdgeInsets.only(bottom: it.heading ? 8 : 16, top: it.heading ? 12 : 0),
                    child: Text(it.text,
                        style: TextStyle(
                            fontSize: it.heading ? _size + 3 : _size,
                            fontWeight: it.heading ? FontWeight.w600 : FontWeight.w400,
                            height: 1.6,
                            color: const Color(0xFFDDDDDD))),
                  ),
              ]),
            ),
          ]),
        ),
      );
}
