// Widgety: zegar, pogoda (Open-Meteo, jak na komputerze), seria dni, zadania, kalendarz, notatki; kolejność i wybór należą do użytkownika.
import 'dart:async';
import 'dart:convert';
import 'dart:io';

import 'package:flutter/material.dart';

import '../region.dart';
import '../state.dart';
import '../system.dart';
import 'common.dart';
import 'lists.dart' show NotesScreen;

class WeatherData {
  final double temp, feels, wind;
  final int code, humidity;
  final List<(DateTime, int, double, double)> days;
  WeatherData(this.temp, this.feels, this.wind, this.code, this.humidity, this.days);
}

class Weather {
  Weather._();
  static final instance = Weather._();
  final data = ValueNotifier<WeatherData?>(null);
  DateTime? _at;
  String _key = '';

  Future<void> refresh(LunaState s, {bool force = false}) async {
    if (!s.weatherOn) return;
    final key = '${s.city['lat']},${s.city['lon']}';
    if (!force && key == _key && _at != null && DateTime.now().difference(_at!) < const Duration(minutes: 30)) return;
    final u = Uri.parse('https://api.open-meteo.com/v1/forecast?latitude=${s.city['lat']}&longitude=${s.city['lon']}'
        '&current=temperature_2m,apparent_temperature,relative_humidity_2m,wind_speed_10m,weather_code'
        '&daily=weather_code,temperature_2m_max,temperature_2m_min&timezone=auto&forecast_days=6');
    try {
      final m = await _getJson(u);
      final c = m['current'] as Map;
      final d = m['daily'] as Map;
      final days = <(DateTime, int, double, double)>[];
      for (var i = 1; i < (d['time'] as List).length; i++) {
        days.add((
          DateTime.parse(d['time'][i] as String),
          (d['weather_code'][i] as num).toInt(),
          (d['temperature_2m_min'][i] as num).toDouble(),
          (d['temperature_2m_max'][i] as num).toDouble()
        ));
      }
      data.value = WeatherData((c['temperature_2m'] as num).toDouble(), (c['apparent_temperature'] as num).toDouble(),
          (c['wind_speed_10m'] as num).toDouble(), (c['weather_code'] as num).toInt(), (c['relative_humidity_2m'] as num).toInt(), days);
      _at = DateTime.now();
      _key = key;
    } catch (_) {}
  }

  static Future<List<Map<String, dynamic>>> searchCity(String q, [String lang = 'pl']) async {
    final u = Uri.parse('https://geocoding-api.open-meteo.com/v1/search?count=8&language=$lang&format=json&name=${Uri.encodeQueryComponent(q)}');
    final m = await _getJson(u);
    return [
      for (final r in (m['results'] ?? []) as List)
        {'name': r['name'], 'admin': r['admin1'] ?? r['country'] ?? '', 'lat': r['latitude'], 'lon': r['longitude']}
    ];
  }

  static Future<Map<String, dynamic>> _getJson(Uri u) async {
    final client = HttpClient()..connectionTimeout = const Duration(seconds: 12);
    try {
      final res = await (await client.getUrl(u)).close().timeout(const Duration(seconds: 20));
      return jsonDecode(await res.transform(utf8.decoder).join()) as Map<String, dynamic>;
    } finally {
      client.close();
    }
  }
}

String weatherText(int c) {
  if (c == 0) return 'Bezchmurnie';
  if (c <= 2) return 'Częściowe zachmurzenie';
  if (c == 3) return 'Pochmurno';
  if (c == 45 || c == 48) return 'Mgła';
  if (c >= 51 && c <= 57) return 'Mżawka';
  if (c >= 61 && c <= 67) return 'Deszcz';
  if (c >= 71 && c <= 77) return 'Śnieg';
  if (c >= 80 && c <= 82) return 'Przelotny deszcz';
  if (c == 85 || c == 86) return 'Przelotny śnieg';
  if (c >= 95) return 'Burza';
  return '';
}

IconData weatherIcon(int c) {
  if (c == 0) return Icons.wb_sunny_outlined;
  if (c <= 2) return Icons.wb_cloudy_outlined;
  if (c == 3) return Icons.cloud_outlined;
  if (c == 45 || c == 48) return Icons.foggy;
  if (c >= 71 && c <= 77 || c == 85 || c == 86) return Icons.ac_unit;
  if (c >= 95) return Icons.thunderstorm_outlined;
  if (c >= 51) return Icons.grain;
  return Icons.cloud_outlined;
}

String deg(double v) => '${v.round()}°';

class _CardHead extends StatelessWidget {
  final String title;
  final VoidCallback? onMore;
  const _CardHead(this.title, {this.onMore});

  @override
  Widget build(BuildContext context) => Row(children: [
        Text(title, style: const TextStyle(fontSize: 10.5, letterSpacing: 1.3, color: C.label, fontWeight: FontWeight.w600)),
        const Spacer(),
        if (onMore != null)
          InkResponse(
              onTap: onMore,
              radius: 18,
              child: const Padding(padding: EdgeInsets.all(2), child: Icon(Icons.more_horiz, size: 18, color: Color(0xFF6F6F6F)))),
      ]);
}

/// Mała karta pogody (ekran główny).
class WeatherSmall extends StatelessWidget {
  final LunaState s;
  const WeatherSmall(this.s, {super.key});

  @override
  Widget build(BuildContext context) => ValueListenableBuilder<WeatherData?>(
        valueListenable: Weather.instance.data,
        builder: (ctx, w, _) => LunaCard(
          onTap: () => Navigator.push(context, MaterialPageRoute(builder: (_) => WidgetsScreen(s))),
          child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
            const _CardHead('POGODA'),
            const SizedBox(height: 6),
            Row(children: [
              Icon(w == null ? Icons.cloud_outlined : weatherIcon(w.code), size: 24, color: const Color(0xFFD8D8D8)),
              const SizedBox(width: 8),
              Text(w == null ? '–' : '${w.temp.round()}°C', style: const TextStyle(fontSize: 26, fontWeight: FontWeight.w300)),
            ]),
            const SizedBox(height: 4),
            Text('${s.city['name']}${w == null ? '' : ' · ${weatherText(w.code).toLowerCase()}'}',
                maxLines: 1, overflow: TextOverflow.ellipsis, style: const TextStyle(fontSize: 12, color: C.muted)),
          ]),
        ),
      );
}

class StreakSmall extends StatelessWidget {
  final LunaState s;
  /// Na ekranie widgetów dotknięcie nic nie otwiera.
  final bool tap;
  const StreakSmall(this.s, {super.key, this.tap = true});

  @override
  Widget build(BuildContext context) {
    final now = DateTime.now();
    final monday = now.subtract(Duration(days: now.weekday - 1));
    return LunaCard(
      onTap: tap ? () => Navigator.push(context, MaterialPageRoute(builder: (_) => WidgetsScreen(s))) : null,
      child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
        const _CardHead('SERIA'),
        const SizedBox(height: 6),
        Row(crossAxisAlignment: CrossAxisAlignment.baseline, textBaseline: TextBaseline.alphabetic, children: [
          Text('${s.streak}', style: const TextStyle(fontSize: 26, fontWeight: FontWeight.w300)),
          const SizedBox(width: 6),
          Text(s.streak == 1 ? 'dzień z rzędu' : 'dni z rzędu', style: const TextStyle(fontSize: 12, color: C.muted)),
        ]),
        const SizedBox(height: 6),
        Row(children: [
          for (var i = 0; i < 7; i++)
            Container(
              margin: const EdgeInsets.only(right: 4),
              width: 14,
              height: 14,
              decoration: BoxDecoration(
                shape: BoxShape.circle,
                color: s.dayActive(monday.add(Duration(days: i))) ? C.text : Colors.transparent,
                border: Border.all(color: const Color(0xFF3A3A3A)),
              ),
            ),
        ]),
      ]),
    );
  }
}

class TasksCard extends StatefulWidget {
  final LunaState s;
  final bool compact;
  const TasksCard(this.s, {super.key, this.compact = false});

  @override
  State<TasksCard> createState() => _TasksCardState();
}

class _TasksCardState extends State<TasksCard> {
  final _c = TextEditingController();

  @override
  void dispose() {
    _c.dispose();
    super.dispose();
  }

  void _add(String t) {
    t = t.trim();
    if (t.isEmpty) return;
    widget.s.tasks.add(Task(t));
    widget.s.changed();
    _c.clear();
  }

  @override
  Widget build(BuildContext context) {
    final s = widget.s;
    final open = s.tasks.where((t) => !t.done).toList();
    if (widget.compact) {
      return LunaCard(
        onTap: () => Navigator.push(context, MaterialPageRoute(builder: (_) => WidgetsScreen(s))),
        child: Row(children: [
          const Text('ZADANIA', style: TextStyle(fontSize: 10.5, letterSpacing: 1.3, color: C.label, fontWeight: FontWeight.w600)),
          const SizedBox(width: 12),
          Expanded(
              child: Text(open.isEmpty ? 'Brak zadań. Świetnie!' : open.first.text,
                  maxLines: 1, overflow: TextOverflow.ellipsis, style: const TextStyle(fontSize: 13, color: C.text2))),
          if (open.length > 1) Text('+${open.length - 1}', style: const TextStyle(fontSize: 12, color: C.label)),
        ]),
      );
    }
    return LunaCard(
      child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
        const _CardHead('ZADANIA'),
        const SizedBox(height: 10),
        TextField(
          controller: _c,
          onSubmitted: _add,
          style: const TextStyle(fontSize: 14),
          decoration: InputDecoration(
            isDense: true,
            hintText: 'Dodaj zadanie i naciśnij Enter',
            hintStyle: const TextStyle(color: Color(0xFF6F6F6F)),
            filled: true,
            fillColor: const Color(0xFF0E0E0E),
            contentPadding: const EdgeInsets.symmetric(horizontal: 12, vertical: 12),
            border: OutlineInputBorder(borderRadius: BorderRadius.circular(10), borderSide: const BorderSide(color: C.border2)),
            enabledBorder: OutlineInputBorder(borderRadius: BorderRadius.circular(10), borderSide: const BorderSide(color: C.border2)),
          ),
        ),
        const SizedBox(height: 6),
        if (s.tasks.isEmpty) const Padding(padding: EdgeInsets.only(top: 4), child: Text('Brak zadań. Świetnie!', style: TextStyle(color: C.muted, fontSize: 13))),
        for (final t in List.of(s.tasks))
          Dismissible(
            key: ObjectKey(t),
            onDismissed: (_) {
              s.tasks.remove(t);
              s.changed();
            },
            child: InkWell(
              onTap: () {
                t.done = !t.done;
                s.changed();
                setState(() {});
              },
              child: Padding(
                padding: const EdgeInsets.symmetric(vertical: 8),
                child: Row(children: [
                  Icon(t.done ? Icons.check_circle : Icons.radio_button_unchecked, size: 20, color: t.done ? C.muted : C.text2),
                  const SizedBox(width: 10),
                  Expanded(
                      child: Text(t.text,
                          style: TextStyle(
                              fontSize: 14, color: t.done ? C.muted : C.text, decoration: t.done ? TextDecoration.lineThrough : null))),
                ]),
              ),
            ),
          ),
      ]),
    );
  }
}

/// Widgety do wyboru: identyfikator → ikona i nazwa.
const widgetKinds = <String, (IconData, String)>{
  'clock': (Icons.schedule, 'Zegar'),
  'weather': (Icons.wb_cloudy_outlined, 'Pogoda'),
  'streak': (Icons.local_fire_department_outlined, 'Seria'),
  'tasks': (Icons.checklist, 'Zadania'),
  'calendar': (Icons.calendar_month_outlined, 'Kalendarz'),
  'notes': (Icons.sticky_note_2_outlined, 'Notatki'),
  'later': (Icons.bookmark_added_outlined, 'Na później'),
  'shield': (Icons.shield_outlined, 'Tarcza'),
};

class _ClockCard extends StatefulWidget {
  const _ClockCard();

  @override
  State<_ClockCard> createState() => _ClockCardState();
}

class _ClockCardState extends State<_ClockCard> {
  late final Timer _t = Timer.periodic(const Duration(seconds: 1), (_) => setState(() => _now = DateTime.now()));
  DateTime _now = DateTime.now();

  @override
  void initState() {
    super.initState();
    _t;
  }

  @override
  void dispose() {
    _t.cancel();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => LunaCard(
        child: SizedBox(
          width: double.infinity,
          child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
            const _CardHead('ZEGAR'),
            const SizedBox(height: 6),
            Text.rich(
                TextSpan(children: [
                  TextSpan(text: '${two(_now.hour)}:${two(_now.minute)}'),
                  TextSpan(text: ':${two(_now.second)}', style: const TextStyle(color: Color(0xFF6F6F6F))),
                ]),
                style: const TextStyle(fontSize: 44, fontWeight: FontWeight.w300, height: 1.05)),
            const SizedBox(height: 4),
            Text('${weekdaysPl[_now.weekday - 1]}, ${_now.day} ${monthsPl[_now.month - 1]} ${_now.year}', style: const TextStyle(fontSize: 13, color: C.muted)),
          ]),
        ),
      );
}

class _WeatherCard extends StatelessWidget {
  final LunaState s;
  final VoidCallback onCity;
  const _WeatherCard(this.s, this.onCity);

  @override
  Widget build(BuildContext context) => ValueListenableBuilder<WeatherData?>(
        valueListenable: Weather.instance.data,
        builder: (ctx, w, _) => LunaCard(
          child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
            _CardHead('POGODA', onMore: onCity),
            const SizedBox(height: 8),
            Row(children: [
              Icon(w == null ? Icons.cloud_outlined : weatherIcon(w.code), size: 44, color: const Color(0xFFE0E0E0)),
              const SizedBox(width: 14),
              Expanded(
                child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
                  Text(w == null ? '–' : '${w.temp.round()}°C', style: const TextStyle(fontSize: 36, fontWeight: FontWeight.w300, height: 1)),
                  const SizedBox(height: 4),
                  Text('${s.city['name']}, ${s.city['admin']}${w == null ? '' : ' · ${weatherText(w.code).toLowerCase()}'}',
                      style: const TextStyle(fontSize: 13, color: C.muted)),
                ]),
              ),
            ]),
            if (w != null) ...[
              const SizedBox(height: 12),
              _row('Odczuwalna', deg(w.feels)),
              _row('Wiatr', '${w.wind.round()} km/h'),
              _row('Wilgotność', '${w.humidity}%'),
              const Divider(height: 20),
              Row(mainAxisAlignment: MainAxisAlignment.spaceBetween, children: [
                for (final d in w.days.take(5))
                  Column(children: [
                    Text(['pon.', 'wt.', 'śr.', 'czw.', 'pt.', 'sob.', 'niedz.'][d.$1.weekday - 1],
                        style: const TextStyle(fontSize: 12, color: C.muted)),
                    const SizedBox(height: 4),
                    Icon(weatherIcon(d.$2), size: 18, color: C.text2),
                    const SizedBox(height: 4),
                    Text('${deg(d.$3)}/${deg(d.$4)}', style: const TextStyle(fontSize: 12, color: C.text2)),
                  ]),
              ]),
            ],
            const SizedBox(height: 10),
            const Text('Dane pogodowe: Open-Meteo.com (CC BY 4.0)', style: TextStyle(fontSize: 11, color: Color(0xFF6F6F6F))),
          ]),
        ),
      );

  Widget _row(String k, String v) => Padding(
        padding: const EdgeInsets.symmetric(vertical: 3),
        child: Row(children: [Text(k, style: const TextStyle(color: C.muted, fontSize: 13.5)), const Spacer(), Text(v, style: const TextStyle(fontSize: 13.5))]),
      );
}

/// Miesiąc z zaznaczonym dniem dzisiejszym.
class CalendarCard extends StatefulWidget {
  final bool arrows;
  const CalendarCard({super.key, this.arrows = true});

  @override
  State<CalendarCard> createState() => _CalendarCardState();
}

class _CalendarCardState extends State<CalendarCard> {
  static const _names = ['styczeń', 'luty', 'marzec', 'kwiecień', 'maj', 'czerwiec', 'lipiec', 'sierpień', 'wrzesień', 'październik', 'listopad', 'grudzień'];
  int _shift = 0;

  @override
  Widget build(BuildContext context) {
    final now = DateTime.now();
    final m = DateTime(now.year, now.month + _shift);
    final days = DateTime(m.year, m.month + 1, 0).day, skip = m.weekday - 1;
    Widget cell(Widget? c) => Expanded(child: SizedBox(height: 34, child: Center(child: c)));
    Widget arrow(IconData i, String t, int d) => IconButton(tooltip: t, onPressed: () => setState(() => _shift += d), icon: Icon(i, size: 20, color: C.muted), visualDensity: VisualDensity.compact);
    return LunaCard(
      child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
        Row(children: [
          Expanded(
              child: GestureDetector(
                  onTap: () => setState(() => _shift = 0),
                  child: Text('${_names[m.month - 1]} ${m.year}'.toUpperCase(), style: const TextStyle(fontSize: 10.5, letterSpacing: 1.3, color: C.label, fontWeight: FontWeight.w600)))),
          Visibility(
              visible: widget.arrows,
              maintainSize: true,
              maintainAnimation: true,
              maintainState: true,
              child: Row(children: [arrow(Icons.chevron_left, 'Poprzedni miesiąc', -1), arrow(Icons.chevron_right, 'Następny miesiąc', 1)])),
        ]),
        Row(children: [for (final d in const ['pn', 'wt', 'śr', 'cz', 'pt', 'so', 'nd']) cell(Text(d, style: const TextStyle(fontSize: 11.5, color: C.label)))]),
        for (var w = 0; w * 7 < skip + days; w++)
          Row(children: [
            for (var i = w * 7 - skip + 1; i <= w * 7 - skip + 7; i++)
              cell(i < 1 || i > days
                  ? null
                  : Container(
                      width: 30,
                      height: 30,
                      alignment: Alignment.center,
                      decoration: BoxDecoration(shape: BoxShape.circle, color: _shift == 0 && i == now.day ? C.cream : null),
                      child: Text('$i', style: TextStyle(fontSize: 13.5, color: _shift == 0 && i == now.day ? const Color(0xFF111111) : C.text2)))),
          ]),
      ]),
    );
  }
}

/// Pełna lista widgetów; „+” włącza edycję: zmianę kolejności, dodawanie i usuwanie.
class WidgetsScreen extends StatefulWidget {
  final LunaState s;
  const WidgetsScreen(this.s, {super.key});

  @override
  State<WidgetsScreen> createState() => _WidgetsScreenState();
}

class _WidgetsScreenState extends State<WidgetsScreen> {
  bool _edit = false, _intro = true;

  @override
  void initState() {
    super.initState();
    Weather.instance.refresh(widget.s);
  }

  Future<void> _pickCity() async {
    final s = widget.s;
    final picked = await showLunaSheet<Map<String, dynamic>>(context, (ctx) => _CityPicker(s), heightFactor: 0.8);
    if (picked != null) {
      s.cityAuto = picked['auto'] == true;
      s.city = {...picked}..remove('auto');
      s.changed();
      await Weather.instance.refresh(s, force: true);
    }
  }

  Widget _lines(String head, String empty, List<String> rows, VoidCallback? tap) => LunaCard(
        onTap: tap,
        child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
          _CardHead(head),
          const SizedBox(height: 8),
          if (rows.isEmpty) Text(empty, style: const TextStyle(color: C.muted, fontSize: 13)),
          for (final r in rows.take(3)) Padding(padding: const EdgeInsets.symmetric(vertical: 4), child: Text(r, maxLines: 1, overflow: TextOverflow.ellipsis, style: const TextStyle(fontSize: 14, color: C.text2))),
          if (rows.length > 3) Padding(padding: const EdgeInsets.only(top: 4), child: Text('+${rows.length - 3}', style: const TextStyle(fontSize: 12, color: C.label))),
        ]),
      );

  Widget _card(String id) {
    final s = widget.s;
    return switch (id) {
      'clock' => const _ClockCard(),
      'weather' => _WeatherCard(s, _pickCity),
      'streak' => SizedBox(width: double.infinity, child: StreakSmall(s, tap: false)),
      'tasks' => TasksCard(s),
      'calendar' => CalendarCard(arrows: !_edit),
      'notes' => _lines('NOTATKI', 'Brak notatek. Dotknij, aby dodać pierwszą.', s.notes, () => Navigator.push(context, MaterialPageRoute(builder: (_) => NotesScreen(s)))),
      'later' => _lines(
          'NA PÓŹNIEJ',
          'Nic nie czeka. Kartę odłożysz w menu: Więcej dla tej strony.',
          [for (final e in s.later) e.title.isEmpty ? e.url : e.title],
          s.later.isEmpty
              ? null
              : () => showLunaSheet<void>(context, (ctx) => ListView(children: [
                    for (final e in s.later)
                      ListTile(
                          title: Text(e.title.isEmpty ? e.url : e.title, maxLines: 1, overflow: TextOverflow.ellipsis),
                          subtitle: Text(e.url, maxLines: 1, overflow: TextOverflow.ellipsis, style: const TextStyle(color: C.muted, fontSize: 12.5)),
                          onTap: () {
                            Navigator.popUntil(ctx, (r) => r.isFirst);
                            s.newTab(url: e.url);
                          }),
                  ]))),
      _ => LunaCard(
          child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
            const _CardHead('TARCZA'),
            const SizedBox(height: 6),
            Text('${s.blockedTotal}', style: const TextStyle(fontSize: 26, fontWeight: FontWeight.w300)),
            const SizedBox(height: 4),
            Text(s.adblock ? 'zablokowanych reklam i elementów śledzących' : 'Tarcza jest wyłączona', style: const TextStyle(fontSize: 12, color: C.muted)),
          ]),
        ),
    };
  }

  Widget _editable(String id, int i) {
    final name = widgetKinds[id]!.$2;
    return Stack(children: [
      // w edycji karta tylko się przesuwa: dotknięcia nie trafiają do jej treści
      ReorderableDelayedDragStartListener(
        index: i,
        child: Padding(padding: const EdgeInsets.only(top: 14, left: 14), child: AbsorbPointer(child: ExcludeFocus(child: _card(id)))),
      ),
      Positioned(
        left: -6,
        top: -6,
        child: IconButton(
          tooltip: 'Usuń widget $name',
          onPressed: () => widget.s.setWidget(id, false),
          icon: Container(
              width: 26,
              height: 26,
              decoration: BoxDecoration(color: const Color(0xFF3A3A3A), shape: BoxShape.circle, border: Border.all(color: C.bg, width: 2)),
              child: const Icon(Icons.remove, size: 16, color: C.text)),
        ),
      ),
      Positioned(
        right: 0,
        top: 10,
        child: ReorderableDragStartListener(
          index: i,
          child: Semantics(
              label: 'Przesuń widget $name',
              // pole dotyku większe niż sam uchwyt
              child: Container(
                  color: Colors.transparent,
                  padding: const EdgeInsets.fromLTRB(12, 8, 8, 12),
                  child: Container(
                      width: 40,
                      height: 28,
                      decoration: BoxDecoration(color: const Color(0xFF222222), borderRadius: BorderRadius.circular(10)),
                      child: const Icon(Icons.drag_handle, size: 20, color: C.text2)))),
        ),
      ),
    ]);
  }

  Widget _add(LunaState s) {
    final free = widgetKinds.keys.where((k) => !s.widgets.contains(k)).toList();
    return Padding(
      padding: const EdgeInsets.only(bottom: 16),
      child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
        const SectionLabel('Dodaj widget'),
        const SizedBox(height: 8),
        if (free.isEmpty) const Padding(padding: EdgeInsets.symmetric(horizontal: 4), child: Text('Wszystkie widgety są już dodane.', style: TextStyle(color: C.muted, fontSize: 13))),
        Wrap(spacing: 8, runSpacing: 8, children: [
          for (final k in free)
            Material(
              color: C.card2,
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(14), side: const BorderSide(color: C.border2)),
              clipBehavior: Clip.antiAlias,
              child: InkWell(
                onTap: () {
                  s.setWidget(k, true);
                  if (k == 'weather') Weather.instance.refresh(s, force: true);
                },
                child: Padding(
                  padding: const EdgeInsets.fromLTRB(12, 12, 14, 12),
                  child: Row(mainAxisSize: MainAxisSize.min, children: [
                    Icon(widgetKinds[k]!.$1, size: 18, color: C.text2),
                    const SizedBox(width: 8),
                    Text(widgetKinds[k]!.$2, style: const TextStyle(fontSize: 14)),
                    const SizedBox(width: 8),
                    const Icon(Icons.add, size: 17, color: C.muted),
                  ]),
                ),
              ),
            ),
        ]),
        const SizedBox(height: 16),
        const SectionLabel('Twoje widgety'),
        const Padding(padding: EdgeInsets.fromLTRB(4, 2, 4, 0), child: Text('Złap za uchwyt albo przytrzymaj kartę, żeby ją przesunąć.', style: TextStyle(color: C.muted, fontSize: 12.5))),
      ]),
    );
  }

  @override
  Widget build(BuildContext context) {
    final s = widget.s;
    return PopScope(
      // „wstecz” telefonu najpierw kończy edycję
      canPop: !_edit || !Platform.isAndroid,
      onPopInvokedWithResult: (did, _) {
        if (!did) setState(() => _edit = false);
      },
      child: Scaffold(
        backgroundColor: C.bg,
        body: SafeArea(
          child: Column(children: [
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 8, 8, 4),
              child: Row(children: [
                IconButton(onPressed: () => Navigator.pop(context), icon: const Icon(Icons.chevron_left, color: C.text2), tooltip: 'Wróć'),
                const Expanded(child: Text('Widgety', style: TextStyle(fontSize: 20, fontWeight: FontWeight.w500))),
                if (_edit)
                  TextButton(onPressed: () => setState(() => _edit = false), child: const Text('Gotowe', style: TextStyle(color: C.cream, fontSize: 15, fontWeight: FontWeight.w600)))
                else
                  IconButton(
                      tooltip: 'Edytuj widgety',
                      onPressed: () {
                        FocusScope.of(context).unfocus();
                        setState(() {
                          _edit = true;
                          _intro = false;
                        });
                      },
                      icon: const Icon(Icons.add, color: C.text)),
              ]),
            ),
            Expanded(
              child: AnimatedBuilder(
                animation: s,
                builder: (ctx, _) => ReorderableListView.builder(
                  padding: const EdgeInsets.fromLTRB(16, 4, 16, 24),
                  buildDefaultDragHandles: false,
                  header: _edit
                      ? _add(s)
                      : s.widgets.isEmpty
                          ? const Padding(padding: EdgeInsets.all(24), child: Text('Nie masz tu widgetów. Dodasz je plusem u góry.', textAlign: TextAlign.center, style: TextStyle(color: C.muted)))
                          : null,
                  proxyDecorator: (child, _, a) => AnimatedBuilder(animation: a, builder: (_, c) => Transform.scale(scale: 1 + 0.02 * a.value, child: Material(color: Colors.transparent, child: c)), child: child),
                  itemCount: s.widgets.length,
                  onReorderItem: s.moveWidget,
                  itemBuilder: (_, i) {
                    final id = s.widgets[i];
                    return Padding(
                        key: ValueKey(id),
                        padding: const EdgeInsets.only(bottom: 12),
                        child: _edit ? _editable(id, i) : (_intro ? Reveal(i, child: _card(id)) : _card(id)));
                  },
                ),
              ),
            ),
          ]),
        ),
      ),
    );
  }
}

/// Małe widgety na ekranie głównym, w tej samej kolejności co na liście: pogoda i seria obok siebie, zadania na całą szerokość.
List<Widget> homeWidgets(LunaState s) {
  final ids = s.widgets.where(const {'weather', 'streak', 'tasks'}.contains).toList();
  final out = <Widget>[];
  Widget small(String id, int n) => Reveal(n, child: id == 'weather' ? WeatherSmall(s) : StreakSmall(s));
  for (var i = 0; i < ids.length; i++) {
    if (out.isNotEmpty) out.add(const SizedBox(height: 10));
    if (ids[i] == 'tasks') {
      out.add(Reveal(6 + i, child: TasksCard(s, compact: true)));
    } else if (i + 1 < ids.length && ids[i + 1] != 'tasks') {
      out.add(IntrinsicHeight(
          child: Row(crossAxisAlignment: CrossAxisAlignment.stretch, children: [Expanded(child: small(ids[i], 6 + i)), const SizedBox(width: 10), Expanded(child: small(ids[i + 1], 7 + i))])));
      i++;
    } else {
      out.add(SizedBox(width: double.infinity, child: small(ids[i], 6 + i)));
    }
  }
  return out;
}

class _CityPicker extends StatefulWidget {
  final LunaState s;
  const _CityPicker(this.s);

  @override
  State<_CityPicker> createState() => _CityPickerState();
}

class _CityPickerState extends State<_CityPicker> {
  List<Map<String, dynamic>> _res = [];
  bool _busy = false, _denied = false;
  String _error = '';
  Timer? _deb;

  /// Numer ostatniego pytania – spóźniona odpowiedź na wcześniejszy tekst nie podmienia nowszej.
  int _ask = 0;

  /// Dlaczego lista jest pusta: nie ma takiej miejscowości albo nie ma sieci.
  String _none = '';

  void _search(String q) {
    _deb?.cancel();
    q = q.trim();
    final n = ++_ask;
    if (q.length < 2) {
      return setState(() {
        _res = [];
        _none = '';
        _busy = false;
      });
    }
    _deb = Timer(const Duration(milliseconds: 350), () async {
      setState(() => _busy = true);
      List<Map<String, dynamic>>? r;
      try {
        r = await Weather.searchCity(q, languageOf(widget.s));
      } catch (_) {}
      if (!mounted || n != _ask) return;
      setState(() {
        _busy = false;
        _res = r ?? [];
        _none = r == null ? 'Brak połączenia. Sprawdź internet i spróbuj jeszcze raz.' : r.isEmpty ? 'Nic nie znaleziono. Sprawdź nazwę miejscowości.' : '';
      });
    });
  }

  Future<void> _mine() async {
    setState(() {
      _busy = true;
      _error = '';
    });
    final s = widget.s;
    final r = await Place.turnOn(s);
    if (!mounted) return;
    if (r == 'ok') return Navigator.pop(context, {...s.place, 'auto': true});
    setState(() {
      _busy = false;
      _error = r == 'denied' ? 'Luna nie ma zgody na lokalizację. Dotknij, aby otworzyć ustawienia telefonu.' : r == 'off' ? 'Lokalizacja jest wyłączona w telefonie.' : 'Nie udało się ustalić lokalizacji. Spróbuj ponownie.';
    });
    _denied = r == 'denied';
  }

  @override
  void dispose() {
    _deb?.cancel();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => Padding(
        padding: const EdgeInsets.symmetric(horizontal: 16),
        child: Column(children: [
          TextField(
            autofocus: true,
            onChanged: _search,
            decoration: InputDecoration(
              hintText: 'Wpisz miejscowość',
              prefixIcon: const Icon(Icons.search, color: C.muted),
              filled: true,
              fillColor: C.field,
              border: OutlineInputBorder(borderRadius: BorderRadius.circular(14), borderSide: const BorderSide(color: C.border2)),
            ),
          ),
          if (_busy) const LinearProgressIndicator(minHeight: 2),
          ListTile(
              contentPadding: const EdgeInsets.symmetric(horizontal: 12),
              leading: const Icon(Icons.my_location, size: 20, color: C.text2),
              title: const Text('Moja lokalizacja'),
              subtitle: Text(_error.isEmpty ? 'Pogoda zmienia się razem z miejscem' : _error, style: const TextStyle(color: C.muted, fontSize: 12.5)),
              trailing: widget.s.geoOn && widget.s.cityAuto ? const Icon(Icons.check, size: 20, color: C.cream) : null,
              onTap: _busy ? null : (_denied ? LunaSystem.openAppSettings : _mine)),
          Expanded(
            child: ListView(children: [
              if (_none.isNotEmpty) Padding(padding: const EdgeInsets.all(24), child: Text(_none, textAlign: TextAlign.center, style: const TextStyle(color: C.muted))),
              for (final r in _res)
                ListTile(
                  title: Text(r['name'] as String),
                  subtitle: Text(r['admin'] as String, style: const TextStyle(color: C.muted)),
                  onTap: () => Navigator.pop(context, r),
                ),
            ]),
          ),
        ]),
      );
}
