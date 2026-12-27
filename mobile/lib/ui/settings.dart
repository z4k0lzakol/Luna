// Ustawienia: działy na liście, wyszukiwarka u góry, rzadsze opcje pod „Więcej opcji”.
import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter_inappwebview/flutter_inappwebview.dart';

import '../link/manager.dart';
import '../rank.dart' show Query, fold;
import '../plus.dart';
import '../region.dart';
import '../state.dart';
import '../system.dart';
import '../update.dart';
import 'ai_settings.dart';
import 'common.dart';
import 'devices.dart';
import 'lists.dart' show ShieldSheet;
import 'tabs.dart' show askText;
import 'updates.dart';
import 'widgets.dart';

part 'plus_settings.dart';

/// Jedna opcja: nazwa i słowa do wyszukiwarki, grupa na stronie i sam wiersz.
class Opt {
  final String title, words, group;
  final bool rare;
  final Widget Function(BuildContext) build;
  const Opt(this.title, this.build, {this.words = '', this.group = '', this.rare = false});
}

class Section {
  final String id, name, hint;
  final IconData icon;
  final List<Opt> opts;
  /// Dział, który jest osobnym ekranem.
  final Widget Function()? page;
  const Section(this.id, this.icon, this.name, this.hint, {this.opts = const [], this.page});
}

const _sub = TextStyle(color: C.muted, fontSize: 12.5, height: 1.4);
const _pad = EdgeInsets.symmetric(horizontal: 16, vertical: 2);

/// Rdzeń bez końcówki, więc „hasło” znajduje „hasła”, a „karta” – „karty”.
String wordStem(String w) {
  if (w.length <= 4) return w;
  final s = w.replaceFirst(RegExp(r'[aeiouy]+$'), '');
  return s.length > 2 ? s : w;
}

/// Trafienia w wyszukiwarce ustawień: najpierw te, które mają słowo w nazwie.
List<(Section, Opt?)> findSettings(List<Section> all, String q) {
  final words = Query(q, wordStem);
  if (words.isEmpty) return const [];
  final r = _findSettings(all, (t) => words.hits(fold(t)));
  return r.isNotEmpty ? r : _findSettings(all, (t) => words.close(fold(t)));   // „wyszukiwrka” → „Wyszukiwarka”
}

List<(Section, Opt?)> _findSettings(List<Section> all, bool Function(String) has) {
  final a = <(Section, Opt?)>[], b = <(Section, Opt?)>[];
  for (final s in all) {
    if (has(s.name)) {
      a.add((s, null));
    } else if (has('${s.name} ${s.hint}')) {
      b.add((s, null));
    }
    for (final o in s.opts) {
      if (has(o.title)) {
        a.add((s, o));
      } else if (has('${o.title} ${o.words} ${o.group}')) {
        b.add((s, o));
      }
    }
  }
  return [...a, ...b];
}

Widget _toggle(String t, String sub, bool v, void Function(bool) set) =>
    SwitchListTile(contentPadding: _pad, title: Text(t), subtitle: sub.isEmpty ? null : Text(sub, style: _sub), value: v, onChanged: set);

Widget _row(String t, String sub, VoidCallback? tap, {IconData? icon = Icons.chevron_right}) =>
    ListTile(contentPadding: _pad, title: Text(t), subtitle: sub.isEmpty ? null : Text(sub, style: _sub), trailing: icon == null ? null : Icon(icon, size: 20, color: C.muted), onTap: tap);

Widget _choose<T>(BuildContext context, String t, T v, Map<T, String> all, void Function(T) set, {String sub = ''}) => ListTile(
      contentPadding: _pad,
      title: Text(t),
      subtitle: sub.isEmpty ? null : Text(sub, style: _sub),
      trailing: Row(mainAxisSize: MainAxisSize.min, children: [
        ConstrainedBox(constraints: const BoxConstraints(maxWidth: 130), child: Text(all[v] ?? '', maxLines: 1, overflow: TextOverflow.ellipsis, style: const TextStyle(fontSize: 13.5, color: C.text2))),
        const SizedBox(width: 6),
        const Icon(Icons.unfold_more, size: 18, color: C.muted),
      ]),
      onTap: () => showLunaSheet<void>(context, heightFactor: all.length > 5 ? 0.7 : 0.45, (ctx) => ListView(children: [
            Padding(padding: const EdgeInsets.fromLTRB(20, 0, 20, 8), child: Text(t, style: const TextStyle(fontSize: 17, fontWeight: FontWeight.w500))),
            for (final e in all.entries)
              ListTile(
                  contentPadding: const EdgeInsets.symmetric(horizontal: 20),
                  title: Text(e.value),
                  trailing: e.key == v ? const Icon(Icons.check, color: C.cream) : null,
                  onTap: () {
                    set(e.key);
                    Navigator.pop(ctx);
                  }),
          ])),
    );

/// Przełącznik lokalizacji: włączenie pyta system i od razu ustala miejsce.
class _GeoRow extends StatefulWidget {
  final LunaState s;
  const _GeoRow(this.s);

  @override
  State<_GeoRow> createState() => _GeoRowState();
}

class _GeoRowState extends State<_GeoRow> {
  String _last = '';

  @override
  Widget build(BuildContext context) => ValueListenableBuilder<bool>(
      valueListenable: Place.busy,
      builder: (_, busy, _) {
        final s = widget.s, name = '${s.place['name'] ?? ''}';
        if (_last == 'denied' && !s.geoOn) {
          return _row('Lokalizacja telefonu', 'Luna nie ma zgody na lokalizację. Dotknij, aby zmienić to w ustawieniach telefonu.', () {
            setState(() => _last = '');
            LunaSystem.openAppSettings();
          });
        }
        return _toggle(
            'Lokalizacja telefonu',
            busy
                ? 'Ustalam lokalizację…'
                : s.geoOn && name.isNotEmpty
                    ? 'Teraz: $name. Pogoda i region zmieniają się razem z miejscem.'
                    : _last == 'off'
                        ? 'Lokalizacja jest wyłączona w telefonie.'
                        : _last == 'failed'
                            ? 'Nie udało się teraz ustalić miejsca. Luna spróbuje później.'
                            : 'Pogoda i region dopasują się do miejsca, w którym jesteś.',
            s.geoOn, (v) async {
          if (!v) return setState(() => Place.turnOff(s));
          final r = await Place.turnOn(s);
          if (mounted) setState(() => _last = r);
          if (r == 'ok') Weather.instance.refresh(s, force: true);
        });
      });
}

class SettingsScreen extends StatefulWidget {
  final LunaState s;
  final ValueChanged<String> onOpen;
  final VoidCallback onGuide;
  final VoidCallback onBlockerChanged;
  /// Dział otwierany od razu (skrót z menu).
  final String open;
  const SettingsScreen({super.key, required this.s, required this.onOpen, required this.onGuide, required this.onBlockerChanged, this.open = ''});

  /// Wszystkie działy; na telefonie są tylko te, które mają tu swoje funkcje.
  List<Section> sections() {
    void set(VoidCallback f) {
      f();
      s.changed();
    }

    void leave(BuildContext c, VoidCallback f) {
      Navigator.popUntil(c, (r) => r.isFirst);
      f();
    }

    final link = LinkManager.instance;
    return [
      Section('general', Icons.home_outlined, 'Ogólne', Platform.isAndroid ? 'Język, region, domyślna przeglądarka' : 'Język, region, filmy w tle', opts: [
        if (Platform.isAndroid)
          Opt('Domyślna przeglądarka', words: 'linki aplikacje', (_) => FutureBuilder<bool>(
              future: LunaSystem.isDefaultBrowser(),
              builder: (_, snap) => _row('Domyślna przeglądarka', snap.data == true ? 'Luna otwiera linki z innych aplikacji' : 'Stuknij, aby linki z innych aplikacji otwierały się w Lunie', LunaSystem.askDefaultBrowser,
                  icon: snap.data == true ? Icons.check : Icons.chevron_right))),
        Opt('Filmy w tle i w okienku', words: 'youtube odtwarzanie muzyka pip',
            (_) => _toggle('Filmy w tle i w okienku', 'YouTube gra dalej po wyjściu z Luny, a grający film zmniejsza się do okienka. Działa na nowo otwartych stronach.', s.bgPlay, (v) {
                  if (!v) LunaSystem.autoPip(false);
                  set(() => s.bgPlay = v);
                })),
        Opt('Język stron', words: 'jezyk angielski polski niemiecki tłumaczenie strony', group: 'Język i region',
            (c) => _choose<String>(c, 'Język stron', languages.containsKey(s.lang) ? s.lang : '', {'': 'Automatycznie', ...languages}, (v) {
                  set(() => s.lang = v);
                  applyLanguage(s);
                }, sub: 'Strony i wyniki wyszukiwania w tym języku, jeśli go mają. Zmiana działa po ponownym otwarciu Luny.')),
        Opt('Region', words: 'kraj państwo wyszukiwanie', group: 'Język i region',
            (c) => _choose<String>(c, 'Region', countries.containsKey(s.country) ? s.country : '', {'': 'Automatycznie', ...countries}, (v) {
                  set(() => s.country = v);
                  applyLanguage(s);
                }, sub: s.country.isEmpty ? 'Teraz: ${countryName(countryOf(s))}. Zmienia się razem z lokalizacją.' : 'Wyniki wyszukiwania dla tego kraju')),
        Opt('Lokalizacja telefonu', words: 'gdzie jestem miejsce położenie gps pogoda', group: 'Język i region', (_) => _GeoRow(s)),
        if (s.geoSites.isNotEmpty)
          Opt('Strony z lokalizacją', words: 'uprawnienia zgoda', group: 'Język i region',
              (_) => _row('Strony z lokalizacją', 'Zapamiętane decyzje: ${s.geoSites.length}. Dotknij, aby je usunąć – strony zapytają ponownie.', () => set(s.geoSites.clear), icon: Icons.close)),
        Opt('Przewodnik po Lunie', words: 'pomoc jak zacząć', (c) => _row('Przewodnik po Lunie', 'Krótko o tym, co gdzie jest', () => leave(c, onGuide))),
      ]),
      Section('look', Icons.nightlight_outlined, 'Wygląd', 'Pogoda i ikony stron', opts: [
        Opt('Pogoda na ekranie głównym', words: 'miasto open-meteo temperatura', group: 'Ekran główny i strony', (_) => _toggle('Pogoda na ekranie głównym', 'Open-Meteo · ${s.city['name']}', s.weatherOn, (v) {
              s.setWidget('weather', v);
              if (v) Weather.instance.refresh(s, force: true);
            })),
        Opt('Ikony stron', words: 'favicon obrazki', group: 'Ekran główny i strony',
            (_) => _toggle('Ikony stron', 'Ikona pobierana z odwiedzanej strony i zapisywana na tym telefonie. Prywatne karty niczego nie zapisują.', s.favicons, (v) {
                  Favicons.instance.enabled = v;
                  if (!v) Favicons.instance.clear();
                  set(() => s.favicons = v);
                })),
        ...plusLook(),
      ]),
      Section('tabs', Icons.filter_none, 'Karty', 'Usypianie i przestrzenie', opts: [
        Opt('Usypiaj nieużywane karty', words: 'pamięć bateria czas', group: 'Pamięć',
            (c) => _choose<int>(c, 'Usypiaj nieużywane karty', const [0, 5, 10, 30, 60].contains(s.sleepMinutes) ? s.sleepMinutes : 10,
                const {5: 'po 5 min', 10: 'po 10 min', 30: 'po 30 min', 60: 'po godzinie', 0: 'nigdy'}, (v) => set(() => s.sleepMinutes = v),
                sub: 'Strona znika z pamięci (podgląd zostaje) i wczyta się po powrocie. Przy braku pamięci Luna usypia karty w tle od razu.')),
        for (final sp in s.spaces)
          Opt('Przestrzeń $sp', group: 'Przestrzenie', (_) => ListTile(
              contentPadding: _pad,
              title: Text(sp),
              trailing: sp == 'Główna'
                  ? null
                  : IconButton(
                      tooltip: 'Usuń przestrzeń',
                      icon: const Icon(Icons.delete_outline, size: 20),
                      onPressed: () => set(() {
                            for (final t in s.tabs.where((t) => t.space == sp)) {
                              t.space = 'Główna';
                            }
                            s.spaces.remove(sp);
                            if (s.space == sp) s.switchSpace('Główna');
                          })))),
        Opt('Nowa przestrzeń', words: 'dodaj praca szkoła', group: 'Przestrzenie', (c) => _row('Nowa przestrzeń', '', () async {
              final n = await askText(c, 'Nazwa przestrzeni', 'np. Szkoła, Praca');
              if (n != null) s.addSpace(n);
            }, icon: Icons.add)),
      ]),
      Section('search', Icons.search, 'Wyszukiwanie', '${s.engine}, podpowiedzi', opts: [
        Opt('Wyszukiwarka', words: engines.keys.join(' '), (c) => _choose<String>(c, 'Wyszukiwarka', s.engine, {for (final e in engines.keys) e: e}, (v) => set(() => s.engine = v))),
        Opt('Dopełnianie adresów', words: 'podpowiedzi uzupełnianie pasek adresu pisanie',
            (_) => _toggle('Dopełnianie adresów', 'Po pierwszych literach dopisuje adres strony, którą często otwierasz.', s.suggestInline, (v) => set(() => s.suggestInline = v))),
        Opt('Podpowiedzi z sieci', words: 'propozycje pasek adresu prywatność',
            (_) => _toggle('Podpowiedzi z sieci', 'Wpisywany tekst trafia do wyszukiwarki po propozycje (nigdy z karty prywatnej). Wyłącz dla pełnej prywatności.', s.suggestNet, (v) => set(() => s.suggestNet = v))),
        ...plusSearch(),
      ]),
      Section('privacy', Icons.shield_outlined, 'Prywatność', s.adblock ? 'Tarcza włączona, historia i dane' : 'Tarcza wyłączona, historia i dane', opts: [
        Opt('Tarcza – blokada reklam', words: 'śledzenie adblock', group: 'Ochrona',
            (c) => _row('Tarcza – blokada reklam', s.adblock ? 'Włączona' : 'Wyłączona', () => showLunaSheet(c, (_) => ShieldSheet(s: s, host: '', blockedHere: 0, onChanged: onBlockerChanged)))),
        if (Platform.isAndroid) ...[
          Opt('Ukryj w ostatnich aplikacjach', words: 'prywatne zrzuty ekranu', group: 'Prywatne karty',
              (_) => _toggle('Ukryj w ostatnich aplikacjach', 'Prywatna karta bez podglądu w przełączniku aplikacji i bez zrzutów ekranu.', s.securePrivate, (v) => set(() => s.securePrivate = v))),
          Opt('Blokuj odciskiem palca', words: 'prywatne karty blokada odcisk palca twarz kod', group: 'Prywatne karty',
              (c) => _toggle('Blokuj odciskiem palca', 'Po powrocie do Luny prywatne karty odblokujesz odciskiem palca, twarzą albo blokadą ekranu telefonu.', s.lockPrivate, (v) async {
                    if (v && !await LunaSystem.canUnlock()) {
                      if (c.mounted) toast(c, 'Najpierw ustaw blokadę ekranu w telefonie');
                      return;
                    }
                    if (!v) LunaSystem.privateLocked.value = false;
                    set(() => s.lockPrivate = v);
                  })),
        ],
        ...plusPrivacy('Ochrona'),
        Opt('Wyczyść historię', words: 'usuń dane', group: 'Dane na tym telefonie', (c) => _row('Wyczyść historię', '', icon: Icons.delete_outline, () {
              set(s.history.clear);
              Plus.i.reads.clear();
              Favicons.instance.clear(); // ikony też zdradzają odwiedzane strony
              PageStates.instance.clear();
              toast(c, 'Historia wyczyszczona');
            })),
        Opt('Usuń ciasteczka i dane stron', words: 'cookies wyloguj', group: 'Dane na tym telefonie', (c) => _row('Usuń ciasteczka i dane stron', 'Wylogujesz się ze stron', icon: Icons.delete_outline, () async {
              await CookieManager.instance().deleteAllCookies();
              try {
                await WebStorageManager.instance().deleteAllData();
              } catch (_) {
                try {
                  await WebStorageManager.instance().removeDataModifiedSince(dataTypes: WebsiteDataType.ALL, date: DateTime.fromMillisecondsSinceEpoch(0));
                } catch (_) {}
              }
              if (c.mounted) toast(c, 'Usunięto ciasteczka i dane stron');
            })),
      ]),
      Section('ai', Icons.auto_awesome_outlined, 'Asystent AI', 'LunaAI, kolejność, klucz API', page: () => AiSettings(onOpen: onOpen), opts: [
        // osobny ekran; te wpisy służą wyszukiwarce ustawień
        for (final (t, w) in const [
          ('Asystenci w panelu', 'kolejność ukryj włącz chatgpt claude gemini deepseek'),
          ('Ustawienia LunaAI', 'klucz api dostawca model własne openai testuj połączenie'),
          ('Pozwól LunaAI zarządzać przeglądarką', 'uprawnienia zgoda narzędzia karty formularze'),
        ])
          Opt(t, words: w, (_) => const SizedBox.shrink()),
      ]),
      if (link != null) Section('devices', Icons.devices_outlined, 'Urządzenia', 'Komputer, wysyłanie i pilot', page: () => DevicesScreen(m: link, onOpen: onOpen)),
      Section('about', Icons.info_outline, 'O Lunie', kVersion.isEmpty ? 'Licencja i odnośniki' : 'Wersja $kVersion', opts: [
        Opt('O Lunie', words: 'licencja autor wersja gpl', (_) => const Padding(
            padding: EdgeInsets.fromLTRB(16, 14, 16, 14),
            child: Text(
                'Luna – prywatna przeglądarka. Bez kont, bez telemetrii i bez serwerów Luny: zakładki, historia i ustawienia zostają na tym telefonie. '
                'Wolne oprogramowanie na licencji GNU GPL v3, bez gwarancji. Projekt jednoosobowy.',
                style: TextStyle(color: C.muted, height: 1.5, fontSize: 13)))),
        if (Updater.instance.supported)
          Opt('Aktualizacje', words: 'nowa wersja zainstaluj', (c) => _row('Aktualizacje', 'Wersja $kVersion – sprawdzanie, pobieranie i instalacja', () => Navigator.push(c, MaterialPageRoute(builder: (_) => const UpdatesScreen())))),
        for (final l in const [
          ('Strona Luny', 'https://z4k0lzakol.github.io/Luna/'),
          ('Polityka prywatności', 'https://z4k0lzakol.github.io/Luna/privacy.html'),
          ('Kod źródłowy', 'https://github.com/z4k0lzakol/Luna'),
        ])
          Opt(l.$1, (c) => _row(l.$1, '', () => leave(c, () => onOpen(l.$2)), icon: Icons.open_in_new)),
      ]),
    ];
  }

  @override
  State<SettingsScreen> createState() => _SettingsScreenState();
}

class _SettingsScreenState extends State<SettingsScreen> {
  String _q = '';

  @override
  void initState() {
    super.initState();
    if (widget.open.isNotEmpty) WidgetsBinding.instance.addPostFrameCallback((_) => _go(widget.open));
  }

  void _go(String id, [Opt? o]) {
    if (!mounted) return;
    final p = widget.sections().where((x) => x.id == id).firstOrNull;
    if (p == null) return;
    FocusScope.of(context).unfocus();
    Navigator.push(context, MaterialPageRoute<void>(builder: (_) => p.page?.call() ?? SettingsPage(widget, id, show: o?.title)));
  }

  Widget _tile(IconData icon, String t, String sub, VoidCallback tap) => ListTile(
        contentPadding: const EdgeInsets.fromLTRB(14, 3, 12, 3),
        minLeadingWidth: 38,
        leading: Container(
            width: 38,
            height: 38,
            decoration: BoxDecoration(color: const Color(0xFF1E1E1E), borderRadius: BorderRadius.circular(11), border: Border.all(color: C.border2)),
            child: Icon(icon, size: 20, color: C.text)),
        title: Text(t, style: const TextStyle(fontSize: 16)),
        subtitle: Text(sub, maxLines: 1, overflow: TextOverflow.ellipsis, style: _sub),
        trailing: const Icon(Icons.chevron_right, size: 20, color: C.muted),
        onTap: tap,
      );

  @override
  Widget build(BuildContext context) => ListenableBuilder(
        listenable: Listenable.merge([widget.s, Plus.i]),
        builder: (context, _) {
          final all = widget.sections();
          final hits = findSettings(all, _q);
          final (a, b) = (all.indexWhere((x) => x.id == 'privacy'), all.indexWhere((x) => x.id == 'about'));
          return _Frame(
            title: 'Ustawienia',
            child: ListView(padding: const EdgeInsets.fromLTRB(16, 8, 16, 40), children: [
              TextFormField(
                initialValue: _q,
                onChanged: (v) => setState(() => _q = v),
                textInputAction: TextInputAction.search,
                decoration: InputDecoration(
                  isDense: true,
                  hintText: 'Szukaj ustawień',
                  hintStyle: const TextStyle(color: Color(0xFF8F8F8F)),
                  prefixIcon: const Icon(Icons.search, size: 19, color: Color(0xFF8F8F8F)),
                  filled: true,
                  fillColor: C.field,
                  contentPadding: const EdgeInsets.symmetric(vertical: 14),
                  border: OutlineInputBorder(borderRadius: BorderRadius.circular(14), borderSide: const BorderSide(color: C.border2)),
                  enabledBorder: OutlineInputBorder(borderRadius: BorderRadius.circular(14), borderSide: const BorderSide(color: C.border2)),
                ),
              ),
              const SizedBox(height: 16),
              if (_q.trim().isEmpty)
                for (final g in [all.sublist(0, a), all.sublist(a, b), all.sublist(b)]) ...[
                  SettingsCard([for (final x in g) _tile(x.icon, x.name, x.hint, () => _go(x.id))]),
                  const SizedBox(height: 14),
                ]
              else if (hits.isEmpty)
                const Padding(padding: EdgeInsets.all(16), child: Text('Nic nie znaleziono. Spróbuj innego słowa.', style: TextStyle(color: C.muted)))
              else
                SettingsCard([for (final h in hits) _tile(h.$1.icon, h.$2?.title ?? h.$1.name, h.$2 == null ? h.$1.hint : h.$1.name, () => _go(h.$1.id, h.$2))]),
            ]),
          );
        },
      );
}

/// Strona działu; `show` – opcja z wyszukiwarki, do której strona się przewinie.
class SettingsPage extends StatefulWidget {
  final SettingsScreen from;
  final String id;
  final String? show;
  const SettingsPage(this.from, this.id, {super.key, this.show});

  @override
  State<SettingsPage> createState() => _SettingsPageState();
}

class _SettingsPageState extends State<SettingsPage> {
  final _at = GlobalKey();
  bool _more = false, _mark = false;

  @override
  void initState() {
    super.initState();
    final t = widget.show;
    if (t == null) return;
    _more = widget.from.sections().any((x) => x.id == widget.id && x.opts.any((o) => o.title == t && o.rare));
    _mark = true;
    WidgetsBinding.instance.addPostFrameCallback((_) async {
      final c = _at.currentContext;
      if (c != null) await Scrollable.ensureVisible(c, alignment: 0.3, duration: const Duration(milliseconds: 260), curve: Curves.easeOutCubic);
      await Future<void>.delayed(const Duration(milliseconds: 900));
      if (mounted) setState(() => _mark = false);
    });
  }

  Widget _opt(BuildContext c, Opt o) => o.title != widget.show
      ? o.build(c)
      : TweenAnimationBuilder<Color?>(
          key: _at,
          tween: ColorTween(end: _mark ? const Color(0xFF2A2A2A) : C.card),
          duration: const Duration(milliseconds: 400),
          builder: (_, k, child) => Material(color: k, child: child),
          child: o.build(c));

  @override
  Widget build(BuildContext context) => ListenableBuilder(
        listenable: Listenable.merge([widget.from.s, Plus.i]),
        builder: (context, _) {
          final p = widget.from.sections().firstWhere((x) => x.id == widget.id);
          final groups = <String, List<Opt>>{};
          for (final o in p.opts.where((o) => !o.rare)) {
            (groups[o.group] ??= []).add(o);
          }
          final rare = p.opts.where((o) => o.rare).toList();
          return _Frame(
            title: p.name,
            // zwykła kolumna, nie leniwa lista: wyszukiwarka przewija do dowolnej opcji
            child: SingleChildScrollView(
              padding: const EdgeInsets.fromLTRB(16, 8, 16, 40),
              child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
                for (final g in groups.entries) ...[
                  if (g.key.isNotEmpty) Padding(padding: const EdgeInsets.fromLTRB(6, 4, 6, 8), child: Text(g.key, style: const TextStyle(fontSize: 13.5, fontWeight: FontWeight.w600, color: C.text2))),
                  SettingsCard([for (final o in g.value) _opt(context, o)]),
                  const SizedBox(height: 16),
                ],
                if (rare.isNotEmpty) ...[
                  InkWell(
                    borderRadius: BorderRadius.circular(14),
                    onTap: () => setState(() => _more = !_more),
                    child: Padding(
                      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 13),
                      child: Row(children: [
                        AnimatedRotation(turns: _more ? 0.25 : 0, duration: const Duration(milliseconds: 180), child: const Icon(Icons.chevron_right, size: 20, color: C.muted)),
                        const SizedBox(width: 8),
                        Text('Więcej opcji (${rare.length})', style: const TextStyle(color: C.text2)),
                      ]),
                    ),
                  ),
                  if (_more) ...[const SizedBox(height: 4), SettingsCard([for (final o in rare) _opt(context, o)])],
                ],
              ]),
            ),
          );
        },
      );
}

/// Wiersze w jednej zaokrąglonej karcie, rozdzielone cienką linią.
class SettingsCard extends StatelessWidget {
  final List<Widget> rows;
  const SettingsCard(this.rows, {super.key});

  @override
  Widget build(BuildContext context) => Material(
        color: C.card,
        clipBehavior: Clip.antiAlias,
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(18), side: const BorderSide(color: C.border)),
        child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
          for (final (i, r) in rows.indexed) ...[if (i > 0) const Divider(height: 1, thickness: 1, indent: 16, endIndent: 16, color: C.border), r],
        ]),
      );
}

class _Frame extends StatelessWidget {
  final String title;
  final Widget child;
  const _Frame({required this.title, required this.child});

  @override
  Widget build(BuildContext context) => Scaffold(
        backgroundColor: C.bg,
        body: SafeArea(
          bottom: false,
          child: Column(children: [
            Padding(
              padding: const EdgeInsets.fromLTRB(4, 6, 8, 4),
              child: Row(children: [
                IconButton(tooltip: 'Wróć', onPressed: () => Navigator.pop(context), icon: const Icon(Icons.chevron_left, color: C.text2)),
                Expanded(child: Text(title, maxLines: 1, overflow: TextOverflow.ellipsis, style: const TextStyle(fontSize: 20, fontWeight: FontWeight.w500))),
              ]),
            ),
            Expanded(child: child),
          ]),
        ),
      );
}
