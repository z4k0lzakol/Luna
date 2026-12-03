// Strona w Lunie: strona błędu, szukanie na stronie, menu linku i obrazu, pobrane pliki, blokada prywatnych kart.
import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import '../state.dart';
import '../system.dart';
import 'common.dart';

/// Rodzaj błędu strony: brak internetu, nie ma takiej strony, strona nie odpowiada, strona przestała działać.
enum PageProblem { offline, notFound, unreachable, crashed, secure }

class PageError {
  final PageProblem kind;
  final String host;
  final String url; // adres, który się nie wczytał („Spróbuj ponownie”)
  const PageError(this.kind, this.host, [this.url = '']);
}

/// Strona błędu w wyglądzie Luny – zamiast technicznego komunikatu systemowej przeglądarki.
class ErrorPane extends StatelessWidget {
  final PageError e;
  final VoidCallback onRetry;
  final VoidCallback? onBack;
  const ErrorPane({super.key, required this.e, required this.onRetry, this.onBack});

  @override
  Widget build(BuildContext context) {
    final (icon, title, text) = switch (e.kind) {
      PageProblem.offline => (Icons.wifi_off_rounded, 'Brak połączenia z internetem', 'Sprawdź Wi-Fi albo dane komórkowe i spróbuj ponownie.'),
      PageProblem.notFound => (Icons.travel_explore, 'Nie znaleziono strony', 'Adres ${e.host} nie istnieje albo jest wpisany z błędem.'),
      PageProblem.unreachable => (Icons.cloud_off_outlined, 'Strona nie odpowiada', '${e.host} jest teraz niedostępna. Spróbuj za chwilę.'),
      PageProblem.crashed => (Icons.refresh_rounded, 'Strona przestała działać', 'Luna działa dalej – wczytaj stronę ponownie.'),
      PageProblem.secure => (
        Icons.gpp_maybe_outlined,
        'Nie udało się bezpiecznie połączyć',
        'Połączenie z ${e.host} nie jest bezpieczne albo certyfikat strony jest nieprawidłowy.',
      ),
    };
    return ColoredBox(
      color: C.bg,
      child: Center(
        child: SingleChildScrollView(
          padding: const EdgeInsets.all(32),
          child: EnterAnim(
            from: const Offset(0, 0.03),
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                Container(
                  width: 64,
                  height: 64,
                  decoration: BoxDecoration(
                    color: C.card,
                    shape: BoxShape.circle,
                    border: Border.all(color: C.border2),
                  ),
                  child: Icon(icon, size: 28, color: C.text2),
                ),
                const SizedBox(height: 20),
                Text(
                  title,
                  textAlign: TextAlign.center,
                  style: const TextStyle(fontSize: 19, fontWeight: FontWeight.w500),
                ),
                const SizedBox(height: 8),
                Text(
                  text,
                  textAlign: TextAlign.center,
                  style: const TextStyle(color: C.muted, height: 1.45),
                ),
                const SizedBox(height: 24),
                Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    if (onBack != null) ...[
                      OutlinedButton(
                        onPressed: onBack,
                        style: OutlinedButton.styleFrom(
                          foregroundColor: C.text2,
                          backgroundColor: C.field,
                          side: const BorderSide(color: C.border2),
                          padding: const EdgeInsets.symmetric(horizontal: 18, vertical: 14),
                          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(15)),
                        ),
                        child: const Text('Wróć'),
                      ),
                      const SizedBox(width: 10),
                    ],
                    CreamButton('Spróbuj ponownie', icon: Icons.refresh, onTap: onRetry),
                  ],
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

/// Pasek szukania na stronie (w miejscu paska adresu).
class FindBar extends StatelessWidget {
  final TextEditingController controller;
  final ValueListenable<(int, int)> result; // (bieżące trafienie od 1, liczba trafień)
  final ValueChanged<String> onChanged;
  final void Function(bool forward) onStep;
  final VoidCallback onClose;
  const FindBar({super.key, required this.controller, required this.result, required this.onChanged, required this.onStep, required this.onClose});

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.fromLTRB(12, 8, 6, 10),
    child: Row(
      children: [
        Expanded(
          child: TextField(
            controller: controller,
            autofocus: true,
            textInputAction: TextInputAction.search,
            onChanged: onChanged,
            onSubmitted: (_) => onStep(true),
            style: const TextStyle(fontSize: 15),
            decoration: InputDecoration(
              hintText: 'Szukaj na stronie',
              isDense: true,
              filled: true,
              fillColor: C.field,
              prefixIcon: const Icon(Icons.search, size: 18, color: Color(0xFF8F8F8F)),
              suffixIcon: ValueListenableBuilder<(int, int)>(
                valueListenable: result,
                builder: (_, r, __) => Padding(
                  padding: const EdgeInsets.only(right: 12),
                  child: Text(controller.text.isEmpty ? '' : '${r.$2 == 0 ? 0 : r.$1}/${r.$2}', style: const TextStyle(color: C.muted, fontSize: 13)),
                ),
              ),
              suffixIconConstraints: const BoxConstraints(minWidth: 0, minHeight: 0),
              contentPadding: const EdgeInsets.symmetric(horizontal: 14, vertical: 14),
              border: OutlineInputBorder(
                borderRadius: BorderRadius.circular(15),
                borderSide: const BorderSide(color: C.border2),
              ),
              enabledBorder: OutlineInputBorder(
                borderRadius: BorderRadius.circular(15),
                borderSide: const BorderSide(color: C.border2),
              ),
              focusedBorder: OutlineInputBorder(
                borderRadius: BorderRadius.circular(15),
                borderSide: const BorderSide(color: Color(0xFF555555)),
              ),
            ),
          ),
        ),
        IconButton(
          tooltip: 'Poprzednie',
          onPressed: () => onStep(false),
          icon: const Icon(Icons.keyboard_arrow_up, color: C.text2),
        ),
        IconButton(
          tooltip: 'Następne',
          onPressed: () => onStep(true),
          icon: const Icon(Icons.keyboard_arrow_down, color: C.text2),
        ),
        IconButton(
          tooltip: 'Zamknij szukanie',
          onPressed: onClose,
          icon: const Icon(Icons.close, color: C.text2),
        ),
      ],
    ),
  );
}

/// Co zrobić z przytrzymanym linkiem albo obrazem.
enum LinkAction { open, background, private, copy, share, openImage, saveImage, copyImage }

Future<LinkAction?> showLinkMenu(BuildContext context, {String? link, String? image, bool privateTab = false}) {
  HapticFeedback.mediumImpact();
  final head = link ?? image ?? '';
  Widget item(IconData i, String t, LinkAction a, BuildContext ctx) => ListTile(
    leading: Icon(i, color: C.text2),
    title: Text(t),
    onTap: () => Navigator.pop(ctx, a),
  );
  return showLunaSheet<LinkAction>(
    context,
    heightFactor: link != null && image != null ? 0.75 : 0.5,
    (ctx) => ListView(
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(20, 0, 20, 8),
          child: Row(
            children: [
              SiteLetter(hostOf(head), size: 22),
              const SizedBox(width: 12),
              Expanded(
                child: Text(
                  head,
                  maxLines: 2,
                  overflow: TextOverflow.ellipsis,
                  style: const TextStyle(color: C.muted, fontSize: 13),
                ),
              ),
            ],
          ),
        ),
        if (link != null) ...[
          item(Icons.open_in_new, 'Otwórz w nowej karcie', LinkAction.open, ctx),
          item(Icons.layers_outlined, 'Otwórz w tle', LinkAction.background, ctx),
          if (!privateTab) item(Icons.visibility_off_outlined, 'Otwórz w karcie prywatnej', LinkAction.private, ctx),
          item(Icons.link, 'Kopiuj adres linku', LinkAction.copy, ctx),
          item(Icons.share_outlined, 'Udostępnij link', LinkAction.share, ctx),
        ],
        if (image != null) ...[
          item(Icons.image_outlined, 'Otwórz obraz w nowej karcie', LinkAction.openImage, ctx),
          if (image.startsWith('http')) item(Icons.download_outlined, 'Zapisz obraz', LinkAction.saveImage, ctx),
          item(Icons.content_copy, 'Kopiuj adres obrazu', LinkAction.copyImage, ctx),
        ],
      ],
    ),
  );
}

String _size(num b) {
  if (b <= 0) return '';
  if (b < 1024 * 1024) return '${(b / 1024).toStringAsFixed(0)} KB';
  if (b < 1024 * 1024 * 1024) return '${(b / 1024 / 1024).toStringAsFixed(1)} MB';
  return '${(b / 1024 / 1024 / 1024).toStringAsFixed(2)} GB';
}

/// Pobrane: pliki pobrane w Lunie, z postępem trwających pobrań. Odświeżanie tylko gdy ekran jest otwarty i coś się pobiera.
class DownloadsScreen extends StatefulWidget {
  final LunaState s;
  const DownloadsScreen({super.key, required this.s});

  @override
  State<DownloadsScreen> createState() => _DownloadsScreenState();
}

class _DownloadsScreenState extends State<DownloadsScreen> {
  Map<int, Map> _info = {};
  Timer? _t;

  @override
  void initState() {
    super.initState();
    _refresh();
  }

  @override
  void dispose() {
    _t?.cancel();
    super.dispose();
  }

  Future<void> _refresh() async {
    final ids = [for (final d in widget.s.downloads) (d['id'] as num).toInt()];
    final rows = await LunaSystem.downloads(ids);
    if (!mounted) return;
    setState(() => _info = {for (final r in rows) (r['id'] as num).toInt(): r});
    _t?.cancel();
    if (rows.any((r) => r['status'] == 'running' || r['status'] == 'paused')) {
      _t = Timer(const Duration(milliseconds: 700), _refresh);
    }
  }

  void _remove(Map<String, dynamic> d, {bool file = false}) {
    widget.s.downloads.remove(d);
    widget.s.changed();
    if (file) LunaSystem.removeDownload((d['id'] as num).toInt());
    setState(() {});
  }

  @override
  Widget build(BuildContext context) {
    final list = widget.s.downloads;
    return Scaffold(
      backgroundColor: C.bg,
      appBar: AppBar(
        backgroundColor: C.bg,
        title: const Text('Pobrane'),
        actions: [
          if (list.isNotEmpty)
            TextButton(
              onPressed: () {
                widget.s.downloads.clear();
                widget.s.changed();
                setState(() {});
              },
              child: const Text('Wyczyść listę', style: TextStyle(color: C.text2)),
            ),
        ],
      ),
      body: list.isEmpty
          ? const Center(
              child: Padding(
                padding: EdgeInsets.all(32),
                child: Text(
                  'Pobrane pliki pojawią się tutaj. Znajdziesz je też w folderze Pobrane/Luna.',
                  textAlign: TextAlign.center,
                  style: TextStyle(color: C.muted, height: 1.5),
                ),
              ),
            )
          : ListView(
              padding: const EdgeInsets.fromLTRB(16, 8, 16, 32),
              children: [
                for (final (i, d) in list.indexed)
                  Reveal(
                    i,
                    stepMs: 30,
                    child: Padding(
                      padding: const EdgeInsets.only(bottom: 8),
                      child: Dismissible(key: ObjectKey(d), onDismissed: (_) => _remove(d), child: _row(d)),
                    ),
                  ),
              ],
            ),
    );
  }

  Widget _row(Map<String, dynamic> d) {
    final id = (d['id'] as num).toInt();
    final r = _info[id];
    final status = r?['status'] as String? ?? 'gone';
    final done = (r?['done'] as num?) ?? 0, total = (r?['total'] as num?) ?? 0;
    final name = (r?['name'] as String?) ?? (d['name'] as String? ?? 'plik');
    final sub = switch (status) {
      'ok' => [_size(total), hostOf(d['url'] as String? ?? '')].where((x) => x.isNotEmpty).join(' · '),
      'running' => total > 0 ? '${_size(done)} z ${_size(total)}' : 'Pobieranie…',
      'paused' => 'Wstrzymane – czeka na sieć',
      'failed' => 'Nie udało się pobrać',
      _ => 'Plik usunięty',
    };
    return LunaCard(
      onTap: status == 'ok'
          ? () async {
              if (!await LunaSystem.openDownload(id) && mounted) toast(context, 'Nie ma aplikacji do otwarcia tego pliku');
            }
          : null,
      onLongPress: () async {
        final del = await showLunaSheet<bool>(
          context,
          heightFactor: 0.3,
          (ctx) => ListView(
            children: [
              ListTile(leading: const Icon(Icons.playlist_remove), title: const Text('Usuń z listy'), onTap: () => Navigator.pop(ctx, false)),
              ListTile(leading: const Icon(Icons.delete_outline), title: const Text('Usuń plik z telefonu'), onTap: () => Navigator.pop(ctx, true)),
            ],
          ),
        );
        if (del != null) _remove(d, file: del);
      },
      child: Row(
        children: [
          Container(
            width: 36,
            height: 36,
            decoration: BoxDecoration(
              color: C.field,
              borderRadius: BorderRadius.circular(10),
              border: Border.all(color: C.border2),
            ),
            child: Icon(
              status == 'ok' ? Icons.insert_drive_file_outlined : (status == 'failed' ? Icons.error_outline : Icons.downloading),
              size: 18,
              color: C.text2,
            ),
          ),
          const SizedBox(width: 12),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(name, maxLines: 1, overflow: TextOverflow.ellipsis, style: const TextStyle(fontSize: 14)),
                const SizedBox(height: 3),
                Text(sub, style: const TextStyle(fontSize: 12, color: C.muted)),
                if (status == 'running') ...[
                  const SizedBox(height: 6),
                  ClipRRect(
                    borderRadius: BorderRadius.circular(2),
                    child: LinearProgressIndicator(value: total > 0 ? done / total : null, minHeight: 3, backgroundColor: C.border, color: C.cream),
                  ),
                ],
              ],
            ),
          ),
        ],
      ),
    );
  }
}

/// Prywatne karty zablokowane po powrocie do Luny – odblokowanie odciskiem palca albo blokadą ekranu.
class PrivateLockPane extends StatelessWidget {
  const PrivateLockPane({super.key});

  @override
  Widget build(BuildContext context) => GestureDetector(
    behavior: HitTestBehavior.opaque, // dotyk nie trafia do zablokowanej strony pod spodem
    onTap: () {},
    child: ColoredBox(
      color: C.bg,
      child: Center(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Container(
              width: 64,
              height: 64,
              decoration: BoxDecoration(
                color: C.card,
                shape: BoxShape.circle,
                border: Border.all(color: C.border2),
              ),
              child: const Icon(Icons.lock_outline, size: 28, color: C.text2),
            ),
            const SizedBox(height: 20),
            const Text('Prywatne karty są zablokowane', style: TextStyle(fontSize: 18, fontWeight: FontWeight.w500)),
            const SizedBox(height: 8),
            const Text('Odblokuj odciskiem palca albo blokadą ekranu.', style: TextStyle(color: C.muted)),
            const SizedBox(height: 24),
            CreamButton('Odblokuj', icon: Icons.fingerprint, onTap: () => LunaSystem.unlockPrivate()),
          ],
        ),
      ),
    ),
  );
}
