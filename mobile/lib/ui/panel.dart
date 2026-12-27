// Panel aplikacji: asystent AI i komunikatory. Czaty i komunikatory działają na swoich stronach,
// na koncie użytkownika – Luna przekazuje im tylko to, o co poprosisz.
import 'dart:collection';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_inappwebview/flutter_inappwebview.dart';
import 'package:flutter_svg/flutter_svg.dart';

import '../ai.dart';
import '../ai_chat.dart';
import '../brands.dart';
import '../state.dart';
import 'ai_settings.dart';
import 'common.dart';
import 'luna_ai.dart';

class AiProvider {
  final String name, url;
  final String? askUrl; // adres z gotowym pytaniem (gdy czat to obsługuje)
  const AiProvider(this.name, this.url, [this.askUrl]);
}

const aiProviders = [
  AiProvider('ChatGPT', 'https://chatgpt.com/', 'https://chatgpt.com/?q='),
  AiProvider('Claude', 'https://claude.ai/new', 'https://claude.ai/new?q='),
  AiProvider('Gemini', 'https://gemini.google.com/app'),
  AiProvider('DeepSeek', 'https://chat.deepseek.com/'),
];

const messengers = [
  ('WhatsApp', 'https://web.whatsapp.com/', Color(0xFF25B862)),
  ('Messenger', 'https://www.facebook.com/messages/', Color(0xFF2F6FED)),
  ('Telegram', 'https://web.telegram.org/k/', Color(0xFF2AA3D8)),
  ('Instagram', 'https://www.instagram.com/direct/inbox/', Color(0xFFD6336C)),
  ('Discord', 'https://discord.com/app', Color(0xFF5865F2)),
];

class PanelSheet extends StatefulWidget {
  final LunaState s;

  /// Rozmowa z LunaAI: trwa także po schowaniu panelu; prywatne karty mają swoją.
  final LunaChat chat;
  final String pageTitle, pageUrl, selection;
  final String userAgent;
  final ValueChanged<String> onOpenTab;
  const PanelSheet(
      {super.key, required this.s, required this.chat, required this.pageTitle, required this.pageUrl, required this.selection, required this.userAgent, required this.onOpenTab});

  @override
  State<PanelSheet> createState() => _PanelSheetState();
}

class _PanelSheetState extends State<PanelSheet> {
  int _tab = 0;
  final _q = TextEditingController();

  @override
  void dispose() {
    _q.dispose();
    super.dispose();
  }

  void _ask(String prompt) {
    final p = aiProviders.firstWhere((x) => x.name == Ai.i.pick, orElse: () => aiProviders.first);
    String url;
    if (p.askUrl != null && prompt.isNotEmpty) {
      url = p.askUrl! + Uri.encodeQueryComponent(prompt);
    } else {
      if (prompt.isNotEmpty) {
        Clipboard.setData(ClipboardData(text: prompt));
        toast(context, 'Pytanie skopiowane – wklej je w czacie.');
      }
      url = p.url;
    }
    _openApp(p.name, url);
  }

  void _openApp(String name, String url) {
    Navigator.push(context, MaterialPageRoute(builder: (_) => AppPage(name: name, url: url, userAgent: widget.userAgent, onOpenTab: widget.onOpenTab)));
  }

  void _settings() => Navigator.push(context, MaterialPageRoute<void>(builder: (_) => AiSettings(onOpen: widget.onOpenTab)));

  /// Przełącznik obu części panelu, a obok ustawienia asystentów.
  Widget _tabs() => Row(children: [
        Expanded(child: Segmented(labels: const ['Asystent AI', 'Komunikatory'], index: _tab, light: true, onChanged: (i) => setState(() => _tab = i))),
        if (_tab == 0) ...[
          const SizedBox(width: 8),
          Tooltip(
            message: 'Ustawienia asystentów',
            child: Semantics(
              button: true,
              label: 'Ustawienia asystentów',
              child: Material(
                color: C.card2,
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(14), side: const BorderSide(color: C.border2)),
                clipBehavior: Clip.antiAlias,
                child: InkWell(onTap: _settings, child: const SizedBox(width: 46, height: 46, child: Icon(Icons.tune, size: 19, color: C.text2))),
              ),
            ),
          ),
        ],
      ]);

  /// Asystenci w kolejności z ustawień (ukrytych tu nie ma): równe kafelki z logo i nazwą.
  Widget _picks(String now, {bool low = false}) => Row(children: [
        for (final (i, n) in Ai.i.active.indexed) ...[if (i > 0) const SizedBox(width: 6), Expanded(child: _pick(n, now, low))],
      ]);

  Widget _pick(String n, String now, bool low) {
    final on = n == now;
    return Semantics(
      button: true,
      selected: on,
      label: n,
      excludeSemantics: true,
      child: Material(
        color: on ? const Color(0xFF232323) : C.card2,
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(14), side: BorderSide(color: on ? const Color(0xFF5A5A5A) : C.border2)),
        clipBehavior: Clip.antiAlias,
        child: InkWell(
          onTap: () => Ai.i.pick = n,
          child: SizedBox(
            height: low ? 46 : 64,
            child: Column(mainAxisAlignment: MainAxisAlignment.center, children: [
              n == lunaAi
                  ? LunaMark(size: low ? 24 : 28)
                  : Container(
                      width: low ? 24 : 28,
                      height: low ? 24 : 28,
                      alignment: Alignment.center,
                      decoration: const BoxDecoration(shape: BoxShape.circle, color: Color(0xFF262626)),
                      child: BrandLogo(n, size: low ? 13 : 15, fallback: Text(n[0], style: const TextStyle(fontSize: 13, fontWeight: FontWeight.w700, color: C.text)))),
              if (!low) ...[
                const SizedBox(height: 5),
                Padding(
                  padding: const EdgeInsets.symmetric(horizontal: 3),
                  child: FittedBox(fit: BoxFit.scaleDown, child: Text(n, maxLines: 1, style: TextStyle(fontSize: 11.5, fontWeight: FontWeight.w500, color: on ? Colors.white : C.text2))),
                ),
              ],
            ]),
          ),
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) => ListenableBuilder(listenable: Ai.i, builder: (context, _) => _sheet(context, Ai.i.pick));

  /// LunaAI: rozmowa od razu w panelu. Przy otwartej klawiaturze zostaje samo pole i odpowiedzi.
  Widget _luna(BuildContext context) {
    return Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
        AnimatedSize(
          duration: const Duration(milliseconds: 180),
          curve: Curves.easeOutCubic,
          alignment: Alignment.topCenter,
          child: MediaQuery.viewInsetsOf(context).bottom > 120
              ? const SizedBox(width: double.infinity)
              : Padding(
                  padding: const EdgeInsets.fromLTRB(16, 0, 16, 10),
                  child: MediaQuery.sizeOf(context).height < 520   // telefon poziomo
                      ? Row(children: [SizedBox(width: 330, child: _tabs()), const SizedBox(width: 12), Expanded(child: _picks(lunaAi, low: true))])
                      : Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
                          _tabs(),
                          const SizedBox(height: 10),
                          _picks(lunaAi),
                        ]),
                ),
        ),
        Expanded(
          child: LunaChatView(
              key: ObjectKey(widget.chat),
              chat: widget.chat,
              selection: widget.selection,
              onSettings: _settings,
              onOpenTab: (u) {
                Navigator.popUntil(context, (r) => r.isFirst);
                widget.onOpenTab(u);
              }),
        ),
      ]);
  }

  Widget _sheet(BuildContext context, String now) {
    if (_tab == 0 && now == lunaAi) return _luna(context);
    final hasPage = widget.pageUrl.isNotEmpty;
    return Padding(
      padding: const EdgeInsets.fromLTRB(16, 0, 16, 16),
      child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
        _tabs(),
        const SizedBox(height: 10),
        if (_tab == 0 && now.isEmpty)
          Expanded(
            child: Center(
              child: Column(mainAxisSize: MainAxisSize.min, children: [
                const Icon(Icons.auto_awesome_outlined, size: 30, color: C.muted),
                const SizedBox(height: 14),
                const Text('Wszyscy asystenci są ukryci', style: TextStyle(fontSize: 16, fontWeight: FontWeight.w500)),
                const SizedBox(height: 6),
                const Text('Włącz ich w ustawieniach, żeby pojawili się w panelu.', textAlign: TextAlign.center, style: TextStyle(fontSize: 13, color: Color(0xFF8F8F8F))),
                const SizedBox(height: 16),
                _action('Ustawienia asystentów', _settings),
              ]),
            ),
          )
        else if (_tab == 0)
          Expanded(
            child: ListView(children: [
              _picks(now),
              const SizedBox(height: 10),
              if (hasPage)
                LunaCard(
                  child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
                    const Text('TA STRONA', style: TextStyle(fontSize: 10.5, letterSpacing: 1.3, color: C.label, fontWeight: FontWeight.w600)),
                    const SizedBox(height: 6),
                    Text(widget.pageTitle, maxLines: 2, overflow: TextOverflow.ellipsis, style: const TextStyle(fontSize: 14)),
                    const SizedBox(height: 10),
                    Wrap(spacing: 8, runSpacing: 8, children: [
                      _action('Streść stronę', () => _ask('Streść po polsku tę stronę: ${widget.pageUrl}')),
                      if (widget.selection.isNotEmpty)
                        _action('Wyjaśnij zaznaczenie', () => _ask('Wyjaśnij po polsku: "${widget.selection}" (ze strony ${widget.pageUrl})')),
                      _action('Przetłumacz', () => _ask('Przetłumacz na polski najważniejsze treści tej strony: ${widget.pageUrl}')),
                    ]),
                  ]),
                ),
              const SizedBox(height: 12),
              const Text('Rozmowa toczy się na stronie wybranego czatu, na Twoim koncie. Luna przekazuje mu tylko to, o co poprosisz.',
                  style: TextStyle(fontSize: 12.5, color: Color(0xFF8F8F8F), height: 1.5)),
              const SizedBox(height: 14),
              TextField(
                controller: _q,
                minLines: 1,
                maxLines: 4,
                textInputAction: TextInputAction.send,
                onSubmitted: (v) => _ask(v.trim()),
                decoration: InputDecoration(
                  hintText: hasPage ? 'Zapytaj o tę stronę' : 'Zapytaj asystenta',
                  filled: true,
                  fillColor: C.card,
                  suffixIcon: IconButton(
                    tooltip: 'Wyślij',
                    onPressed: () => _ask(_q.text.trim()),
                    icon: Container(
                        padding: const EdgeInsets.all(8),
                        decoration: BoxDecoration(color: C.cream, borderRadius: BorderRadius.circular(12)),
                        child: const Icon(Icons.arrow_upward, size: 16, color: Color(0xFF111111))),
                  ),
                  border: OutlineInputBorder(borderRadius: BorderRadius.circular(16), borderSide: const BorderSide(color: C.border2)),
                  enabledBorder: OutlineInputBorder(borderRadius: BorderRadius.circular(16), borderSide: const BorderSide(color: C.border2)),
                ),
              ),
            ]),
          )
        else
          Expanded(
            child: ListView(children: [
              for (final m in messengers)
                _row(
                    CircleAvatar(
                        radius: 21,
                        backgroundColor: m.$3,
                        child: BrandLogo(m.$1, size: 22, color: Colors.white, fallback: Text(m.$1[0], style: const TextStyle(color: Colors.white, fontWeight: FontWeight.w600)))),
                    m.$1,
                    'Dotknij, aby otworzyć',
                    () => _openApp(m.$1, m.$2)),
              _row(const CircleAvatar(radius: 21, backgroundColor: Color(0xFF202020), child: Icon(Icons.add, size: 20, color: C.text2)), 'Otwórz inną stronę w panelu', 'Wpisz adres komunikatora lub strony', () async {
                final c = TextEditingController();
                final u = await showDialog<String>(
                  context: context,
                  builder: (ctx) => AlertDialog(
                    backgroundColor: C.sheet,
                    title: const Text('Adres strony'),
                    content: TextField(controller: c, autofocus: true, keyboardType: TextInputType.url),
                    actions: [
                      TextButton(onPressed: () => Navigator.pop(ctx), child: const Text('Anuluj')),
                      TextButton(onPressed: () => Navigator.pop(ctx, c.text), child: const Text('Otwórz')),
                    ],
                  ),
                );
                if (u != null && u.trim().isNotEmpty) _openApp(hostOf(widget.s.resolve(u)), widget.s.resolve(u));
              }),
              const Padding(
                padding: EdgeInsets.fromLTRB(4, 12, 4, 0),
                child: Text('WhatsApp i część komunikatorów działa w przeglądarce tylko na komputerze – na telefonie użyj ich aplikacji.',
                    style: TextStyle(fontSize: 12, color: Color(0xFF8F8F8F), height: 1.5)),
              ),
            ]),
          ),
      ]),
    );
  }

  /// Komunikator jako karta: logo, nazwa i strzałka.
  Widget _row(Widget icon, String title, String sub, VoidCallback onTap) => Padding(
        padding: const EdgeInsets.only(bottom: 8),
        child: LunaCard(
          onTap: onTap,
          padding: const EdgeInsets.fromLTRB(12, 11, 10, 11),
          child: Row(children: [
            icon,
            const SizedBox(width: 12),
            Expanded(
              child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
                Text(title, maxLines: 1, overflow: TextOverflow.ellipsis, style: const TextStyle(fontSize: 15, fontWeight: FontWeight.w500)),
                const SizedBox(height: 2),
                Text(sub, maxLines: 1, overflow: TextOverflow.ellipsis, style: const TextStyle(color: Color(0xFF8F8F8F), fontSize: 12.5)),
              ]),
            ),
            const Icon(Icons.chevron_right, size: 20, color: Color(0xFF6A6A6A)),
          ]),
        ),
      );

  Widget _action(String t, VoidCallback onTap) => OutlinedButton(
        onPressed: onTap,
        style: OutlinedButton.styleFrom(
          foregroundColor: C.text,
          backgroundColor: const Color(0xFF1B1B1B),
          side: const BorderSide(color: C.border2),
          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
        ),
        child: Text(t),
      );
}

/// Strona aplikacji (czat, komunikator) na pełnym ekranie: odświeżanie, „otwórz jako kartę” i pasek wczytywania.
class AppPage extends StatefulWidget {
  final String name, url, userAgent;
  final ValueChanged<String> onOpenTab;
  const AppPage({super.key, required this.name, required this.url, required this.userAgent, required this.onOpenTab});

  @override
  State<AppPage> createState() => _AppPageState();
}

class _AppPageState extends State<AppPage> {
  InAppWebViewController? _web;
  final _progress = ValueNotifier<double>(0);

  @override
  void dispose() {
    _progress.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => Scaffold(
        backgroundColor: C.bg,
        body: SafeArea(
          child: Column(children: [
            Row(children: [
              IconButton(tooltip: 'Zamknij', onPressed: () => Navigator.pop(context), icon: const Icon(Icons.close, color: C.text2)),
              Expanded(child: Text(widget.name, maxLines: 1, overflow: TextOverflow.ellipsis, style: const TextStyle(fontSize: 16, fontWeight: FontWeight.w500))),
              IconButton(tooltip: 'Odśwież', onPressed: () => _web?.reload(), icon: const Icon(Icons.refresh, size: 21, color: C.text2)),
              IconButton(
                tooltip: 'Otwórz jako kartę',
                onPressed: () {
                  Navigator.popUntil(context, (r) => r.isFirst);
                  widget.onOpenTab(widget.url);
                },
                icon: const Icon(Icons.open_in_new, size: 20, color: C.text2),
              ),
            ]),
            SizedBox(
              height: 2,
              child: ValueListenableBuilder(
                  valueListenable: _progress, builder: (_, p, _) => p >= 1 ? const SizedBox() : LinearProgressIndicator(value: p, minHeight: 2, color: C.cream, backgroundColor: Colors.transparent)),
            ),
            Expanded(
              child: Padding(
                padding: const EdgeInsets.fromLTRB(8, 4, 8, 8),
                child: ClipRRect(
                  borderRadius: BorderRadius.circular(20),
                  child: InAppWebView(
                    initialUrlRequest: URLRequest(url: WebUri(widget.url)),
                    initialSettings: InAppWebViewSettings(
                      userAgent: widget.userAgent,
                      safeBrowsingEnabled: false,
                      isFraudulentWebsiteWarningEnabled: false,
                      allowsBackForwardNavigationGestures: true,
                    ),
                    initialUserScripts: UnmodifiableListView<UserScript>([]),
                    onWebViewCreated: (c) => _web = c,
                    onProgressChanged: (_, p) {
                      if (mounted) _progress.value = p / 100;
                    },
                  ),
                ),
              ),
            ),
          ]),
        ),
      );
}

/// Logo usługi (Simple Icons, CC0) – w kolorze marki albo podanym; gdy Luna nie ma logo: [fallback].
class BrandLogo extends StatelessWidget {
  final String name;
  final double size;
  final Color? color;
  final Widget? fallback;
  const BrandLogo(this.name, {super.key, this.size = 18, this.color, this.fallback});

  @override
  Widget build(BuildContext context) {
    final b = brands[name];
    if (b == null) return fallback ?? SizedBox(width: size, height: size);
    final c = color ?? Color(b.$1);
    final hex = (c.toARGB32() & 0xFFFFFF).toRadixString(16).padLeft(6, '0');
    return SvgPicture.string(
      '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="#$hex" d="${b.$2}"/></svg>',
      width: size,
      height: size,
    );
  }
}
