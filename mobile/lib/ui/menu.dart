// Menu Luny w arkuszu od dołu: krótka lista najczęstszych poleceń, reszta w grupach otwieranych w tym samym arkuszu.
import 'dart:io';

import 'package:flutter/material.dart';

import '../plus.dart';
import '../rank.dart' show Query, fold;
import 'common.dart';
import 'settings.dart' show SettingsCard, wordStem;

class MenuItemDef {
  final String id;
  final IconData icon;
  final String label;
  final List<String> keywords;
  const MenuItemDef(this.id, this.icon, this.label, [this.keywords = const []]);
}

const _top = [
  MenuItemDef('new', Icons.add, 'Nowa karta'),
  MenuItemDef('private', Icons.visibility_off_outlined, 'Prywatna', ['incognito']),
  MenuItemDef('tabs', Icons.filter_none, 'Karty', ['szukaj kart', 'otwarte']),
];

const _settings = MenuItemDef('settings', Icons.settings_outlined, 'Ustawienia', ['wyszukiwarka', 'dane', 'opcje']);

/// Grupy: identyfikator, ikona, nazwa i pozycje.
const menuGroups = <(String, IconData, String, List<MenuItemDef>)>[
  ('moje', Icons.folder_open_outlined, 'Twoje rzeczy', [
    MenuItemDef('history', Icons.history, 'Historia'),
    MenuItemDef('bookmarks', Icons.bookmark_border, 'Zakładki'),
    MenuItemDef('downloads', Icons.download_outlined, 'Pobrane', ['pliki', 'pobieranie']),
    MenuItemDef('notes', Icons.sticky_note_2_outlined, 'Notatki'),
    MenuItemDef('widgets', Icons.grid_view_outlined, 'Widgety', ['pogoda', 'zadania']),
  ]),
  ('strona', Icons.article_outlined, 'Ta strona', [
    MenuItemDef('find', Icons.find_in_page_outlined, 'Znajdź na stronie', ['szukaj na stronie', 'tekst']),
    MenuItemDef('translate', Icons.translate, 'Przetłumacz stronę', ['tłumacz']),
    MenuItemDef('share', Icons.share_outlined, 'Udostępnij', ['wyślij', 'link']),
    MenuItemDef('addBookmark', Icons.bookmark_add_outlined, 'Dodaj do zakładek', ['dodaj zakładkę']),
    MenuItemDef('later', Icons.schedule, 'Odłóż na później', ['przeczytaj']),
    MenuItemDef('reader', Icons.chrome_reader_mode_outlined, 'Tryb czytania', ['czytanie']),
    MenuItemDef('clip', Icons.push_pin_outlined, 'Przypnij kawałek do ekranu głównego', ['żywy kafelek', 'widget', 'fragment']),
    MenuItemDef('dark', Icons.dark_mode_outlined, 'Ciemny tryb strony'),
    MenuItemDef('desktop', Icons.desktop_windows_outlined, 'Wersja na komputer', ['pełna wersja', 'desktop', 'pc']),
    MenuItemDef('copy', Icons.link, 'Kopiuj adres', ['udostępnij']),
    MenuItemDef('sendTab', Icons.send_to_mobile_outlined, 'Wyślij na urządzenie', ['komputer', 'udostępnij']),
  ]),
  ('karty', Icons.layers_outlined, 'Karty i przestrzenie', [
    MenuItemDef('split', Icons.horizontal_split_outlined, 'Dwie strony naraz', ['podział', 'ekran']),
    MenuItemDef('space', Icons.layers_outlined, 'Przestrzenie', ['przestrzeń']),
    MenuItemDef('focus', Icons.center_focus_strong_outlined, 'Tryb skupienia'),
    MenuItemDef('curtain', Icons.theater_comedy_outlined, 'Kurtyna', ['schowaj karty', 'udostępnianie ekranu', 'nagrywanie']),
  ]),
  ('luna', Icons.nightlight_outlined, 'Luna i dodatki', [
    MenuItemDef('panel', Icons.auto_awesome_outlined, 'Asystent AI i komunikatory', ['czat']),
    MenuItemDef('night', Icons.nights_stay_outlined, 'Twoja noc', ['księżyc', 'urodziny', 'plakat']),
    MenuItemDef('devices', Icons.devices_outlined, 'Połączone urządzenia', ['komputer', 'telefon', 'synchronizacja', 'parowanie']),
    MenuItemDef('sendFiles', Icons.upload_file, 'Wyślij pliki', ['localsend', 'zdjęcia', 'komputer']),
    MenuItemDef('remote', Icons.settings_remote_outlined, 'Pilot do komputera', ['film', 'sterowanie']),
    MenuItemDef('shield', Icons.shield_outlined, 'Tarcza', ['reklamy', 'blokada']),
    MenuItemDef('guide', Icons.help_outline, 'Przewodnik', ['pomoc']),
    MenuItemDef('updates', Icons.system_update_outlined, 'Aktualizacje', ['wersja', 'nowa wersja', 'zainstaluj']),
  ]),
];

/// Wszystkie polecenia menu, każde raz.
List<MenuItemDef> menuItems() => [..._top, for (final g in menuGroups) ...g.$4, _settings];

class MenuSheet extends StatefulWidget {
  final bool onPage;
  final bool dark;
  final bool focus;
  final bool desktop;
  final int zoom;
  /// Pozycje wyłączone w ustawieniach.
  final Set<String> hide;
  final ValueChanged<int> onZoom;
  const MenuSheet({super.key, required this.onPage, required this.dark, required this.focus, this.desktop = false, this.hide = const {}, required this.zoom, required this.onZoom});

  @override
  State<MenuSheet> createState() => _MenuSheetState();
}

class _MenuSheetState extends State<MenuSheet> {
  String _q = '', _group = '';
  late int _zoom = widget.zoom;

  bool? _active(String id) => switch (id) { 'dark' => widget.dark, 'focus' => widget.focus, 'desktop' => widget.desktop, 'curtain' => Plus.i.curtain, _ => null };
  MenuItemDef _item(String id) => menuItems().firstWhere((m) => m.id == id);

  Widget _line(IconData icon, String label, VoidCallback tap, {Widget? end}) => InkWell(
        onTap: tap,
        child: ConstrainedBox(
          constraints: const BoxConstraints(minHeight: 50),
          child: Padding(
            padding: const EdgeInsets.fromLTRB(16, 4, 12, 4),
            child: Row(children: [
              Icon(icon, size: 21, color: const Color(0xFFE6E6E6)),
              const SizedBox(width: 15),
              Expanded(child: Text(label, style: const TextStyle(fontSize: 15.5))),
              ?end,
            ]),
          ),
        ),
      );

  Widget _cmd(MenuItemDef m) {
    final on = _active(m.id);
    return _line(m.icon, m.label, () => Navigator.pop(context, m.id),
        end: on == null ? null : ExcludeFocus(child: IgnorePointer(child: SizedBox(height: 34, child: FittedBox(child: Switch(value: on, onChanged: (_) {}))))));
  }

  Widget _open(String id, IconData icon, String label) => _line(icon, label, () {
        FocusScope.of(context).unfocus();
        setState(() => _group = id);
      }, end: const Icon(Icons.chevron_right, size: 20, color: C.muted));

  void _zoomBy(int d) => setState(() {
        _zoom = (_zoom + d).clamp(50, 250);
        widget.onZoom(_zoom);
      });

  Widget get _zoomRow => Padding(
        padding: const EdgeInsets.only(left: 16, right: 2),
        child: SizedBox(
          height: 50,
          child: Row(children: [
            const Icon(Icons.zoom_in, size: 21, color: Color(0xFFE6E6E6)),
            const SizedBox(width: 15),
            const Expanded(child: Text('Powiększenie', style: TextStyle(fontSize: 15.5))),
            IconButton(tooltip: 'Pomniejsz', onPressed: () => _zoomBy(-10), icon: const Icon(Icons.remove, size: 20)),
            SizedBox(width: 48, child: Text('$_zoom%', textAlign: TextAlign.center, style: const TextStyle(fontSize: 13, color: C.text2))),
            IconButton(tooltip: 'Powiększ', onPressed: () => _zoomBy(10), icon: const Icon(Icons.add, size: 20)),
          ]),
        ),
      );

  List<Widget> _found() {
    final f = Query(_q, wordStem).pick([for (final m in menuItems()) if (!widget.hide.contains(m.id)) m], (m) => fold([m.label, ...m.keywords].join(' ')));
    return [
      if (f.isEmpty) const Padding(padding: EdgeInsets.all(16), child: Text('Nic nie znaleziono', style: TextStyle(color: C.muted))) else SettingsCard([for (final m in f) _cmd(m)]),
    ];
  }

  List<Widget> _root() => [
        Reveal(0,
            stepMs: 35,
            child: Row(children: [
              for (final (i, m) in _top.indexed) ...[if (i > 0) const SizedBox(width: 8), Expanded(child: MenuTile(m.icon, m.label, () => Navigator.pop(context, m.id)))],
            ])),
        const SizedBox(height: 12),
        Reveal(1,
            stepMs: 35,
            child: SettingsCard([
              for (final id in const ['history', 'bookmarks', 'downloads']) _cmd(_item(id)),
              _open('moje', Icons.more_horiz, 'Więcej Twoich rzeczy'),
            ])),
        const SizedBox(height: 12),
        if (widget.onPage) ...[
          Reveal(2,
              stepMs: 35,
              child: SettingsCard([
                _zoomRow,
                for (final id in const ['find', 'translate', 'share']) _cmd(_item(id)),
                _open('strona', Icons.more_horiz, 'Więcej dla tej strony'),
              ])),
          const SizedBox(height: 12),
        ],
        Reveal(3, stepMs: 35, child: SettingsCard([for (final g in menuGroups.skip(2)) _open(g.$1, g.$2, g.$3)])),
      ];

  @override
  Widget build(BuildContext context) {
    final g = menuGroups.where((g) => g.$1 == _group).firstOrNull;
    return PopScope(
      // „wstecz” telefonu wraca najpierw do krótkiej listy
      canPop: g == null || !Platform.isAndroid,
      onPopInvokedWithResult: (did, _) {
        if (!did) setState(() => _group = '');
      },
      child: AnimatedSwitcher(
        duration: const Duration(milliseconds: 160),
        child: g != null
            ? ListView(key: ValueKey(_group), padding: const EdgeInsets.fromLTRB(14, 0, 14, 24), children: [
                Semantics(
                  button: true,
                  label: 'Wróć',
                  child: InkWell(
                    borderRadius: BorderRadius.circular(14),
                    onTap: () => setState(() => _group = ''),
                    child: SizedBox(
                        height: 46,
                        child: Row(children: [const Icon(Icons.chevron_left, color: C.text2), const SizedBox(width: 6), Text(g.$3, style: const TextStyle(fontSize: 17, fontWeight: FontWeight.w600))])),
                  ),
                ),
                const SizedBox(height: 6),
                SettingsCard([for (final m in g.$4) if (!widget.hide.contains(m.id)) _cmd(m)]),
              ])
            : Column(key: const ValueKey(''), children: [
                Expanded(
                    child: ListView(padding: const EdgeInsets.fromLTRB(14, 0, 14, 14), children: [
                TextFormField(
                  initialValue: _q,
                  onChanged: (v) => setState(() => _q = v),
                  decoration: InputDecoration(
                    isDense: true,
                    hintText: 'Szukaj poleceń',
                    hintStyle: const TextStyle(color: Color(0xFF8F8F8F)),
                    prefixIcon: const Icon(Icons.search, size: 18, color: Color(0xFF8F8F8F)),
                    filled: true,
                    fillColor: const Color(0xFF0C0C0C),
                    contentPadding: const EdgeInsets.symmetric(vertical: 13),
                    border: OutlineInputBorder(borderRadius: BorderRadius.circular(14), borderSide: const BorderSide(color: C.border2)),
                    enabledBorder: OutlineInputBorder(borderRadius: BorderRadius.circular(14), borderSide: const BorderSide(color: C.border2)),
                  ),
                ),
                const SizedBox(height: 12),
                ...(_q.trim().isEmpty ? _root() : _found()),
                ])),
                // ustawienia zawsze pod ręką, bez przewijania
                SafeArea(top: false, child: Padding(padding: const EdgeInsets.fromLTRB(14, 8, 14, 10), child: SettingsCard([_cmd(_settings)]))),
              ]),
      ),
    );
  }
}
