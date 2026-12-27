// Ustawienia asystentów: kto jest w panelu, w jakiej kolejności, oraz klucz, dostawca i model LunaAI.
import 'package:flutter/material.dart';

import '../ai.dart';
import '../ai_talk.dart';
import 'common.dart';
import 'luna_ai.dart';
import 'panel.dart' show BrandLogo;
import 'settings.dart' show SettingsCard;

const _sub = TextStyle(color: C.muted, fontSize: 12.5, height: 1.4);
const _hint = 'Luna wyśle jedno krótkie pytanie i sprawdzi odpowiedź.';

/// Logo asystenta na ciemnym kółku.
class AiAvatar extends StatelessWidget {
  final String name;
  const AiAvatar(this.name, {super.key});

  @override
  Widget build(BuildContext context) => name == lunaAi
      ? const LunaMark(size: 36)
      : Container(
          width: 36,
          height: 36,
          alignment: Alignment.center,
          decoration: const BoxDecoration(color: Color(0xFF232323), shape: BoxShape.circle),
          child: BrandLogo(name, size: 18, fallback: Text(name[0], style: const TextStyle(fontWeight: FontWeight.w600))));
}

class AiSettings extends StatefulWidget {
  /// Otwiera stronę w nowej karcie (skąd wziąć klucz).
  final ValueChanged<String> onOpen;
  const AiSettings({super.key, required this.onOpen});

  @override
  State<AiSettings> createState() => _AiSettingsState();
}

class _AiSettingsState extends State<AiSettings> {
  final _key = TextEditingController(), _url = TextEditingController(), _model = TextEditingController();
  final _models = <String, List<String>>{};   // listy modeli pobrane od dostawców
  bool _see = false, _wait = false;
  String _said = _hint;
  int _state = 0;   // 0 – zwykły opis, 1 – działa, 2 – błąd
  int _nr = 0;   // wynik testu liczy się tylko dla ustawień, które wtedy były wpisane
  Ai get ai => Ai.i;

  @override
  void initState() {
    super.initState();
    _fill();
    if (!ai.ready) ai.addListener(_late);
  }

  void _late() {
    if (!ai.ready) return;
    ai.removeListener(_late);
    if (mounted) setState(_fill);
  }

  @override
  void dispose() {
    ai.removeListener(_late);
    for (final c in [_key, _url, _model]) {
      c.dispose();
    }
    super.dispose();
  }

  void _fill() {
    _key.text = ai.raw('key');
    _url.text = ai.raw('url');
    _model.text = ai.raw('model');
  }

  void _say(String t, int k) => setState(() {
        _said = t;
        _state = k;
      });

  /// Każda zmiana unieważnia trwający test.
  void _edit(String field, String v) {
    ai.put(field, v);
    _nr++;
    _wait = false;
    _say(_hint, 0);
  }

  Future<void> _test() async {
    final n = ++_nr, c = ai.cfg;
    FocusScope.of(context).unfocus();
    _wait = true;
    _say('Łączę się…', 0);
    try {
      final r = await testLink(c);
      if (!mounted || n != _nr) return;
      if (r.models.isNotEmpty) _models[c.id + c.url] = r.models;
      if (c.model.isEmpty) {
        _model.text = r.model;
        await ai.put('model', r.model);
        if (!mounted) return;
      }
      _wait = false;
      _say('Działa. Model ${r.model} odpowiedział po ${(r.ms / 1000).toStringAsFixed(1).replaceAll('.', ',')} s.', 1);
    } on Fail catch (f) {
      if (!mounted || n != _nr) return;
      _wait = false;
      _say(f.all, 2);
    }
  }

  Future<void> _pick() async {
    final c = ai.cfg, k = c.id + c.url;
    var l = _models[k];
    if (l == null) {
      final need = c.withModel('?').missing;
      if (need != null) return _say(need, 2);
      final n = ++_nr;
      _wait = false;
      _say('Pobieram listę modeli…', 0);
      try {
        l = await Talk().models(c);
      } on Fail catch (f) {
        if (mounted && n == _nr) _say(f.all, 2);
        return;
      }
      if (!mounted || n != _nr) return;
      if (l.isEmpty) return _say('Dostawca nie podał listy modeli. Wpisz nazwę ręcznie.', 2);
      _models[k] = l;
      _say(_hint, 0);
    }
    final m = await showLunaSheet<String>(context, (_) => _ModelList(l!, c.model), heightFactor: l.length > 6 ? 0.8 : 0.5);
    if (m == null || !mounted) return;
    _model.text = m;
    _edit('model', m);
  }

  Widget _head(String t, [String sub = '']) => Padding(
      padding: const EdgeInsets.fromLTRB(6, 4, 6, 8),
      child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
        Text(t, style: const TextStyle(fontSize: 13.5, fontWeight: FontWeight.w600, color: C.text2)),
        if (sub.isNotEmpty) Padding(padding: const EdgeInsets.only(top: 4), child: Text(sub, style: _sub)),
      ]));

  Widget _list() {
    final l = ai.list;
    return SettingsCard([
      ReorderableListView.builder(
        shrinkWrap: true,
        physics: const NeverScrollableScrollPhysics(),
        buildDefaultDragHandles: false,
        proxyDecorator: (w, _, _) => Material(color: const Color(0xFF1E1E1E), borderRadius: BorderRadius.circular(16), elevation: 6, child: w),
        itemCount: l.length,
        onReorderItem: (a, b) => ai.move(l[a].$1, b),
        itemBuilder: (_, i) {
          final (n, on) = l[i];
          return Padding(
            key: ValueKey(n),
            padding: const EdgeInsets.fromLTRB(4, 8, 12, 8),
            child: Row(children: [
              ReorderableDragStartListener(
                  index: i,
                  child: Semantics(label: 'Przesuń: $n', child: const SizedBox(width: 44, height: 48, child: Icon(Icons.drag_indicator, size: 22, color: C.muted)))),
              AiAvatar(n),
              const SizedBox(width: 12),
              Expanded(
                child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
                  Wrap(spacing: 8, runSpacing: 4, crossAxisAlignment: WrapCrossAlignment.center, children: [Text(n, style: const TextStyle(fontSize: 16)), if (n == lunaAi) const AiBadge()]),
                  const SizedBox(height: 2),
                  Text(n == lunaAi ? 'Działa na Twoim kluczu API' : 'Strona czatu na Twoim koncie', style: _sub),
                ]),
              ),
              Semantics(label: '$n w panelu', child: Switch(value: on, onChanged: (v) => ai.show(n, v))),
            ]),
          );
        },
      )
    ]);
  }

  Widget _field(TextEditingController c, String field, String hint, {bool secret = false, Widget? end}) => TextField(
        controller: c,
        obscureText: secret && !_see,
        autocorrect: false,
        enableSuggestions: false,
        enableIMEPersonalizedLearning: false,
        smartDashesType: SmartDashesType.disabled,
        smartQuotesType: SmartQuotesType.disabled,
        keyboardType: field == 'url' ? TextInputType.url : TextInputType.visiblePassword,
        onChanged: (v) => _edit(field, v),
        style: const TextStyle(fontSize: 15.5),
        decoration: InputDecoration(
          isDense: true,
          hintText: hint,
          hintStyle: const TextStyle(color: C.label),
          suffixIcon: end,
          filled: true,
          fillColor: C.field,
          contentPadding: const EdgeInsets.symmetric(horizontal: 14, vertical: 14),
          border: OutlineInputBorder(borderRadius: BorderRadius.circular(13), borderSide: const BorderSide(color: C.border2)),
          enabledBorder: OutlineInputBorder(borderRadius: BorderRadius.circular(13), borderSide: const BorderSide(color: C.border2)),
        ),
      );

  Widget _block(String t, String sub, List<Widget> l) => Padding(
        padding: const EdgeInsets.fromLTRB(16, 14, 16, 14),
        child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
          Text(t, style: const TextStyle(fontSize: 16)),
          if (sub.isNotEmpty) ...[const SizedBox(height: 3), Text(sub, style: _sub)],
          for (final w in l) ...[const SizedBox(height: 10), w],
        ]),
      );

  Widget _luna(AiCfg c) {
    final v = c.vendor, badUrl = cleanUrl(_url.text).$2;
    return SettingsCard([
      ListTile(
        contentPadding: const EdgeInsets.symmetric(horizontal: 16, vertical: 2),
        title: const Text('Dostawca'),
        subtitle: Text(v.name, style: _sub),
        trailing: const Icon(Icons.unfold_more, size: 18, color: C.muted),
        onTap: () => showLunaSheet<void>(
            context,
            heightFactor: 0.7,
            (ctx) => ListView(children: [
                  const Padding(padding: EdgeInsets.fromLTRB(20, 0, 20, 8), child: Text('Dostawca', style: TextStyle(fontSize: 17, fontWeight: FontWeight.w500))),
                  for (final x in aiVendors)
                    ListTile(
                        contentPadding: const EdgeInsets.symmetric(horizontal: 20),
                        title: Text(x.name),
                        trailing: x.id == v.id ? const Icon(Icons.check, color: C.cream) : null,
                        onTap: () {
                          ai.vendor(x.id);
                          _nr++;
                          _wait = _see = false;
                          _fill();
                          _say(_hint, 0);
                          Navigator.pop(ctx);
                        }),
                ])),
      ),
      if (v.open)
        _block('Adres API', v.id == 'local' ? 'Adres komputera w tej samej sieci, z portem programu. Program musi przyjmować połączenia z sieci.' : 'Serwer zgodny z API OpenAI.', [
          _field(_url, 'url', v.id == 'local' ? 'http://192.168.1.10:11434/v1' : 'https://adres-serwera/v1'),
          if (_url.text.trim().isNotEmpty && badUrl != null) Text(badUrl, style: _sub.copyWith(color: Night.warn)),
        ]),
      _block(
          'Klucz API',
          !ai.sealed
              ? 'Telefon nie udostępnia bezpiecznego schowka, więc klucz zostanie tylko do zamknięcia Luny.'
              : v.open
                  ? 'Programy w domu zwykle go nie potrzebują. Zapisany klucz jest zaszyfrowany na tym telefonie.'
                  : 'Zaszyfrowany na tym telefonie. Nie trafia do kopii zapasowej ani na inne urządzenia.',
          [
            _field(_key, 'key', 'Wklej klucz',
                secret: true,
                end: IconButton(
                    tooltip: _see ? 'Ukryj klucz' : 'Pokaż klucz',
                    onPressed: () => setState(() => _see = !_see),
                    icon: Icon(_see ? Icons.visibility_off_outlined : Icons.visibility_outlined, size: 20, color: C.muted))),
            if (v.keys.isNotEmpty) Align(alignment: Alignment.centerLeft, child: _small('Skąd wziąć klucz', () => widget.onOpen(v.keys))),
          ]),
      _block('Model', 'Nazwa modelu u dostawcy. Listę podaje sam dostawca, po wklejeniu klucza.', [
        Row(children: [
          Expanded(child: _field(_model, 'model', v.model.isEmpty ? 'Wybierz model z listy' : v.model)),
          const SizedBox(width: 8),
          _small('Wybierz…', _pick),
        ]),
      ]),
      _block('Połączenie', '', [
        Text(_said, style: _sub.copyWith(fontSize: 13.5, color: const [C.muted, Color(0xFFB4BBFF), Night.warn][_state])),
        SizedBox(height: 46, child: inkButton('Testuj połączenie', _wait ? null : _test, main: true)),
      ]),
      SwitchListTile(
          contentPadding: const EdgeInsets.symmetric(horizontal: 16, vertical: 6),
          title: const Text('Pozwól LunaAI zarządzać przeglądarką'),
          subtitle: const Padding(
            padding: EdgeInsets.only(top: 3),
            child: Text(
                'Na Twoją prośbę: karty, strony, formularze, zakładki, historia i podstawowe ustawienia. Przed zamknięciem kilku kart i wypełnieniem formularza Luna zapyta. '
                'Hasła, karty płatnicze i karty prywatne są poza zasięgiem. Pozostali asystenci to zwykłe strony, więc nie dostają tej możliwości.',
                style: _sub),
          ),
          value: ai.mayAct,
          onChanged: ai.setMayAct),
    ]);
  }

  Widget _small(String t, VoidCallback f) => OutlinedButton(
      onPressed: f,
      style: OutlinedButton.styleFrom(
          foregroundColor: C.text,
          backgroundColor: const Color(0xFF1B1B1B),
          side: const BorderSide(color: C.border2),
          minimumSize: const Size(48, 46),
          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(13))),
      child: Text(t));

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
                const Expanded(child: Text('Asystent AI', style: TextStyle(fontSize: 20, fontWeight: FontWeight.w500))),
              ]),
            ),
            Expanded(
              child: ListenableBuilder(
                listenable: ai,
                builder: (_, _) => SingleChildScrollView(
                  padding: const EdgeInsets.fromLTRB(16, 8, 16, 40),
                  child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
                    _head('Asystenci', 'Włącz tych, których chcesz widzieć w panelu. Kolejność zmienisz, przeciągając za uchwyt.'),
                    _list(),
                    const SizedBox(height: 20),
                    AnimatedSize(
                      duration: const Duration(milliseconds: 260),
                      curve: Curves.easeOutCubic,
                      alignment: Alignment.topCenter,
                      child: ai.lunaOn
                          ? Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
                              _head('Ustawienia LunaAI', 'Rozmowy idą z tego telefonu prosto do wybranego dostawcy. To on pobiera za nie opłaty i obowiązują jego zasady prywatności.'),
                              _luna(ai.cfg),
                            ])
                          : const SizedBox(width: double.infinity),
                    ),
                  ]),
                ),
              ),
            ),
          ]),
        ),
      );
}

/// Lista modeli dostawcy; przy długiej – z wyszukiwarką.
class _ModelList extends StatefulWidget {
  final List<String> all;
  final String now;
  const _ModelList(this.all, this.now);

  @override
  State<_ModelList> createState() => _ModelListState();
}

class _ModelListState extends State<_ModelList> {
  String _q = '';

  @override
  Widget build(BuildContext context) {
    final l = widget.all.where((m) => m.toLowerCase().contains(_q.trim().toLowerCase())).toList();
    return Column(children: [
      if (widget.all.length > 12)
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 0, 16, 8),
          child: TextField(
              autocorrect: false,
              onChanged: (v) => setState(() => _q = v),
              decoration: InputDecoration(
                  isDense: true,
                  hintText: 'Szukaj modelu',
                  prefixIcon: const Icon(Icons.search, size: 19),
                  filled: true,
                  fillColor: C.field,
                  border: OutlineInputBorder(borderRadius: BorderRadius.circular(13), borderSide: const BorderSide(color: C.border2)))),
        ),
      Expanded(
        child: ListView.builder(
            itemCount: l.length,
            itemBuilder: (_, i) => ListTile(
                contentPadding: const EdgeInsets.symmetric(horizontal: 20),
                title: Text(l[i], style: const TextStyle(fontSize: 15)),
                trailing: l[i] == widget.now ? const Icon(Icons.check, color: C.cream) : null,
                onTap: () => Navigator.pop(context, l[i]))),
      ),
    ]);
  }
}
