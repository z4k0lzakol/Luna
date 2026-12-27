// Nowsze funkcje podpięte pod strony: Ciasteczka bez pytania, Żywe kafelki, Kurtyna, szukanie w treści i Twoja noc.
part of 'browser.dart';

class _PlusTools {
  Timer? tick, chip;
  bool active = true, wide = false, busy = false;
  final refused = <String, String>{};   // karta → strona, na której Luna odmówiła zgody
  String chipFor = '', told = '';
  String? clipping;   // karta, na której wskazuje się kawałek
  bool chosen = false;
  final read = <String, String>{};      // karta → strona zapamiętana już przy tym wczytaniu
  final show = <String, ReadHit>{};     // karta → zdanie do pokazania po wczytaniu
  String seen = '';
}

/// Zrzut bez treści (jednolity kolor) – widok w tle jeszcze nic nie narysował.
Future<bool> _blankPicture(Uint8List png) async {
  try {
    final c = await ui.instantiateImageCodec(png, targetWidth: 32), im = (await c.getNextFrame()).image, d = await im.toByteData();
    im.dispose();
    if (d == null || d.lengthInBytes < 4) return true;
    final first = d.getUint32(0);
    for (var i = 4; i + 4 <= d.lengthInBytes; i += 4) {
      if (d.getUint32(i) != first) return false;
    }
  } catch (_) {}
  return true;
}

/// Wycinek widoku strony. Miejsce liczy się od początku strony albo od góry ekranu, zależnie od systemu.
Future<Uint8List?> _cut(InAppWebViewController c, Map m, double viewWidth) async {
  double n(String k) => (m[k] as num).toDouble();
  final k = viewWidth / math.max(n('iw'), 1), x = math.max(n('x'), 0.0), y = math.max(n('y'), 0.0);
  final w = math.min(n('x') + n('w'), n('iw')) - x, h = math.min(n('y') + n('h'), n('ih')) - y;
  if (w < 40 || h < 20) return null;
  final (dx, dy) = Platform.isAndroid ? (n('sx'), n('sy')) : (0.0, 0.0);
  final b = await c.takeScreenshot(screenshotConfiguration: ScreenshotConfiguration(rect: InAppWebViewRect(x: (x + dx) * k, y: (y + dy) * k, width: w * k, height: h * k)));
  return b == null || await _blankPicture(b) ? null : b;
}

extension _BrowserPlus on _BrowserScreenState {
  Plus get plus => Plus.i;

  void _plusInit() {
    _p.tick = Timer.periodic(const Duration(seconds: 5), (_) => _plusTick());
    plus.addListener(_plusChanged);
    s.addListener(_curtainGuard);
    LunaSystem.captured.addListener(_onCapture);
    Future.delayed(const Duration(seconds: 2), () {
      if (mounted) _onCapture();
    });
  }

  void _plusDispose() {
    _p.tick?.cancel();
    _p.chip?.cancel();
    plus.removeListener(_plusChanged);
    s.removeListener(_curtainGuard);
    LunaSystem.captured.removeListener(_onCapture);
  }

  void _plusChanged() {
    if (!mounted) return;
    if (_p.clipping != null && !plus.on('live_tiles')) _clipStop();
    _rebuild();
  }

  void _plusRun(String id, String js) {
    final c = _ctls[id];
    if (c != null) c.evaluateJavascript(source: js).then((_) {}, onError: (_) {});
  }

  void _plusTick() {
    if (!mounted || !_p.active) return;
    final cur = s.current, front = ModalRoute.of(context)?.isCurrent ?? false;
    // druga kolejna chwila na tej samej stronie, czyli co najmniej pięć sekund czytania
    if (front && _p.seen == '${cur.id} ${cur.url}') _readPage(cur);
    _p.seen = front ? '${cur.id} ${cur.url}' : '';
    if (front && cur.isHome && !cur.private && !_editing) _refreshClips();
  }

  List<UserScript> _plusScripts(TabData t) {
    final refuse = refuseScript;
    return [
      if (refuse.isNotEmpty) UserScript(source: refuse, injectionTime: UserScriptInjectionTime.AT_DOCUMENT_END, forMainFrameOnly: false),
      if (refuse.isEmpty || !plus.on('consent')) UserScript(source: consentScript, injectionTime: UserScriptInjectionTime.AT_DOCUMENT_END, forMainFrameOnly: true),
    ];
  }

  void _plusHandlers(TabData t, InAppWebViewController c) {
    c.addJavaScriptHandler(
        handlerName: 'lunaZgoda',
        callback: (a) {
          if (a.isNotEmpty && a.first == '?') return plus.consentHosts;
          if (!plus.on('consent') || t.isHome) return null;
          _p.refused[t.id] = hostOf(t.url);
          _p.chipFor = t.id;
          _p.chip?.cancel();
          _p.chip = Timer(const Duration(seconds: 4), () {
            _p.chipFor = '';
            _rebuild();
          });
          _rebuild();
          return null;
        });
    c.addJavaScriptHandler(
        handlerName: 'lunaKafelek',
        callback: (a) {
          if (_p.clipping != t.id || !mounted) return;
          _p.chosen = a.isNotEmpty && a.first == true;
          _rebuild();
        });
  }

  void _plusStarted(TabData t) {
    _p.read.remove(t.id);
    if (_p.clipping == t.id) _clipStop();
  }

  void _plusLoaded(TabData t) {
    if (_p.refused[t.id] != hostOf(t.url)) _p.refused.remove(t.id);
    final h = _p.show.remove(t.id);
    if (h != null && (h.url == pageOf(t.url) || hostOf(h.url) == hostOf(t.url))) _plusRun(t.id, showReadScript(h.sentence, h.words));
  }

  void _plusForget(bool Function(String id, String? url) gone) {
    _p.refused.removeWhere(gone);
    _p.read.removeWhere(gone);
    _p.show.removeWhere((k, _) => gone(k, null));
  }

  // ---------------------------------------------------------------- Ciasteczka
  /// Odmowa zgody na tej stronie; pasek adresu mówi o niej przez chwilę.
  bool _refusedOn(TabData t) => !t.isHome && _p.refused[t.id] == hostOf(t.url);
  bool _chipOn(TabData t) => _p.chipFor == t.id && _refusedOn(t);

  void _askCookies(TabData t) {
    plus.askAgain(hostOf(t.url));
    _p.refused.remove(t.id);
    _plusRun(t.id, askAgainScript);
    _rebuild();
  }

  // ---------------------------------------------------------------- Szukanie w treści
  Future<void> _readPage(TabData t) async {
    final c = _ctls[t.id], url = pageOf(t.url);
    if (!plus.on('recall') || t.private || t.isHome || c == null || _p.read[t.id] == url || _loading.contains(t.id) || _errors.containsKey(t.id) || !readable(url)) return;
    _p.read[t.id] = url;
    try {
      final r = await c.evaluateJavascript(source: readPageScript);
      if (r is! String || r.isEmpty) return;
      final m = jsonDecode(r) as Map;
      // adres z paska, nie od strony – strona nie podstawi treści innej
      if (pageOf('${m['url']}') != url || t.url.isEmpty || pageOf(t.url) != url || !plus.on('recall')) return;
      if (plus.reads.add(url, '${m['title']}', '${m['text']}', DateTime.now().millisecondsSinceEpoch ~/ 1000)) plus.later();
    } catch (_) {}
  }

  void _openRead(TabData t, ReadHit h) {
    if (pageOf(t.url) == h.url && _ctls[t.id] != null) {
      _plusRun(t.id, showReadScript(h.sentence, h.words));
      s.activate(t.id);
      return;
    }
    _p.show[t.id] = h;
    _openIn(t, h.url);
  }

  // ---------------------------------------------------------------- Żywe kafelki
  void _clipStart() {
    if (plus.clips.length >= maxClips) {
      toast(context, 'Na ekranie głównym jest już $maxClips kafelków. Przytrzymaj któryś i wybierz „Odepnij kafelek”.', ms: 4500);
      return;
    }
    _p.clipping = s.currentId;
    _p.chosen = false;
    _barVisible = true;
    _plusRun(s.currentId, clipPickScript);
    _rebuild();
  }

  void _clipStop() {
    final id = _p.clipping;
    _p.clipping = null;
    _p.chosen = false;
    if (id != null) _plusRun(id, 'window.__lunaTnij&&window.__lunaTnij.stop()');
    _rebuild();
  }

  Future<void> _clipSave() async {
    final id = _p.clipping, t = id == null ? null : s.byId(id), c = _ctls[id], width = _pageSize[id]?.width ?? 0;
    if (t == null || c == null) return;
    LiveClip? clip;
    try {
      final r = await c.evaluateJavascript(source: "window.__lunaTnij?window.__lunaTnij.place():''");
      await c.evaluateJavascript(source: 'window.__lunaTnij&&window.__lunaTnij.stop()');
      if (r is! String || r.isEmpty || !mounted) return _clipStop();
      final m = jsonDecode(r) as Map;
      clip = LiveClip(
          id: plus.newId(),
          url: t.url,
          name: hostOf(t.url),
          sel: '${m['sel']}',
          alt: '${m['alt']}',
          idx: (m['idx'] as num).toInt(),
          page: width > 0 ? width.round() : 390,
          w: (m['w'] as num).round(),
          h: (m['h'] as num).round());
      plus.clips.add(clip);
      // pierwszy obrazek od razu z widocznej strony; w całości wczyta się go w tle
      await Future<void>.delayed(const Duration(milliseconds: 60));
      final b = width > 0 ? await _cut(c, m, width) : null;
      if (b != null) {
        plus.setPic(clip, b);
        clip.at = DateTime.now().millisecondsSinceEpoch ~/ 1000;
      }
    } catch (_) {}
    _p.clipping = null;
    _p.chosen = false;
    plus.changed();
    if (mounted) toast(context, clip == null ? 'Nie udało się przypiąć tego miejsca' : 'Przypięto do ekranu głównego');
  }

  Widget _clipBar() => Padding(
        padding: const EdgeInsets.fromLTRB(16, 8, 8, 10),
        child: Row(children: [
          Expanded(
              child: Text(_p.chosen ? 'Przypiąć ten kawałek?' : 'Dotknij kawałka strony, który chcesz mieć na ekranie głównym',
                  maxLines: 2, overflow: TextOverflow.ellipsis, style: TextStyle(fontSize: 14, color: _p.chosen ? C.text : C.muted))),
          if (_p.chosen) ...[
            TextButton(onPressed: () => _plusRun(_p.clipping!, 'window.__lunaTnij&&window.__lunaTnij.wider()'), child: const Text('Szerzej', style: TextStyle(color: C.text2))),
            CreamButton('Przypnij', onTap: _clipSave),
          ],
          IconButton(tooltip: 'Anuluj', onPressed: _clipStop, icon: const Icon(Icons.close, size: 20, color: C.text2)),
        ]),
      );

  /// Odświeża po jednym kafelku naraz, tylko gdy widać ekran główny.
  Future<void> _refreshClips() async {
    if (_p.busy || !plus.on('live_tiles') || plus.curtain || plus.clips.isEmpty) return;
    final now = DateTime.now().millisecondsSinceEpoch ~/ 1000, c = plus.clips.where((c) => c.due(now)).firstOrNull;
    if (c != null) await _refreshClip(c);
  }

  Future<void> _refreshClip(LiveClip c, {bool asked = false}) async {
    if (_p.busy) return;
    _p.busy = true;
    try {
      if (!await LunaSystem.online()) {
        if (asked && mounted) toast(context, 'Brak połączenia z internetem');
        return;
      }
      c.tried = DateTime.now().millisecondsSinceEpoch ~/ 1000;
      final b = await _clipPicture(c);
      if (!plus.clips.contains(c)) return;
      if (b == null) {
        c.fails++;
        if (asked && mounted) toast(context, 'Nie udało się odświeżyć kafelka');
      } else {
        c.fails = 0;
        c.at = DateTime.now().millisecondsSinceEpoch ~/ 1000;
        plus.setPic(c, b);
      }
      plus.changed();
    } finally {
      _p.busy = false;
    }
  }

  /// Wczytuje stronę w ukrytym widoku i robi zrzut przypiętego kawałka.
  Future<Uint8List?> _clipPicture(LiveClip k) async {
    final loaded = Completer<bool>(), size = Size(k.page.toDouble(), 844), host = Uri.tryParse(k.url)?.host ?? '';
    InAppWebViewController? c;
    void done(bool v) {
      if (!loaded.isCompleted) loaded.complete(v);
    }

    final guard = s.adblock && !s.allowedHere(host), refuse = refuseScript;
    final view = HeadlessInAppWebView(
      initialSize: size,
      initialUrlRequest: URLRequest(url: WebUri(k.url)),
      initialSettings: InAppWebViewSettings(
          userAgent: Platform.isAndroid && widget.userAgent.isNotEmpty ? widget.userAgent : null,
          applicationNameForUserAgent: Platform.isIOS ? 'Version/18.0 Safari/604.1' : null,
          mediaPlaybackRequiresUserGesture: true,
          javaScriptCanOpenWindowsAutomatically: false,
          useShouldInterceptRequest: Platform.isAndroid && guard,
          contentBlockers: Platform.isIOS && guard ? AdBlock.instance.iosRules() : []),
      initialUserScripts: UnmodifiableListView([if (refuse.isNotEmpty) UserScript(source: refuse, injectionTime: UserScriptInjectionTime.AT_DOCUMENT_END, forMainFrameOnly: false)]),
      shouldInterceptRequest: Platform.isAndroid && guard
          ? (_, r) async => r.isForMainFrame != true && AdBlock.instance.blocks(r.url.host, host)
              ? WebResourceResponse(contentType: 'text/plain', data: Uint8List(0), statusCode: 200, reasonPhrase: 'OK')
              : null
          : null,
      onWebViewCreated: (v) {
        c = v;
        v.addJavaScriptHandler(handlerName: 'lunaZgoda', callback: (a) => a.isNotEmpty && a.first == '?' ? plus.consentHosts : null);
      },
      onLoadStop: (_, _) => done(true),
      onReceivedError: (_, r, _) {
        if (r.isForMainFrame == true) done(false);
      },
      onReceivedHttpError: (_, r, _) {
        if (r.isForMainFrame == true) done(false);
      },
    );
    try {
      await view.run();
      if (!await loaded.future.timeout(const Duration(seconds: 25), onTimeout: () => false)) return null;
      // strona dorysowuje treść po wczytaniu: zrzut dopiero, gdy kawałek przestaje się zmieniać
      var last = '';
      for (var i = 0; i < 12; i++) {
        final r = await c?.evaluateJavascript(source: clipFindScript(k.sel, k.alt, k.idx));
        if (r is String && r.isNotEmpty) {
          final m = jsonDecode(r) as Map;
          final now = '${m['w']} ${m['h']} ${m['n']}';
          if (now == last && (m['wait'] != true || i > 7)) {
            k.w = (m['w'] as num).round();
            k.h = (m['h'] as num).round();
            final b = await _cut(c!, m, size.width);
            if (b != null || i > 7) return b;
          }
          last = now;
        }
        await Future<void>.delayed(const Duration(milliseconds: 700));
      }
    } catch (_) {
    } finally {
      await view.dispose();
    }
    return null;
  }

  // ---------------------------------------------------------------- Kurtyna
  List<TabData> _inFront(List<TabData> l) => plus.curtain ? [for (final t in l) if (!plus.behind.contains(t.id)) t] : l;

  void _curtainToggle({bool share = false}) {
    if (plus.curtain) {
      final n = plus.held;
      plus.lift();
      toast(context, n > 0 ? 'Kurtyna podniesiona. W tym czasie: ${counted(n, 'powiadomienie', 'powiadomienia', 'powiadomień')}.' : 'Kurtyna podniesiona');
      return;
    }
    final keep = {s.currentId, if (_split) ...[_sTop, _sBot]};
    plus.drop([for (final t in s.tabs) if (!keep.contains(t.id)) t.id], share: share);
    toast(context, 'Kurtyna opuszczona. Podniesiesz ją w menu Luny albo na liście kart.', ms: 3500);
  }

  /// Zamknięcie karty albo zmiana przestrzeni nie odsłania schowanej karty.
  void _curtainGuard() {
    if (!plus.curtain || !plus.behind.contains(s.currentId)) return;
    final l = _inFront(s.openTabs);
    l.isEmpty ? s.newTab() : s.activate(l.last.id);
  }

  /// Ekran jest nagrywany albo udostępniany: propozycja opuszczenia kurtyny, a po zakończeniu – podniesienie.
  void _onCapture() {
    if (!mounted) return;
    if (!LunaSystem.captured.value) {
      if (plus.curtain && plus.byShare) _curtainToggle();
      return;
    }
    if (plus.on('curtain') && !plus.curtain) {
      toast(context, 'Ekran jest nagrywany lub udostępniany', action: 'Opuść kurtynę', ms: 9000, onAction: () {
        if (mounted && !plus.curtain) _curtainToggle(share: true);
      });
    }
  }

  // ---------------------------------------------------------------- Twoja noc
  void _night() => _push(NightScreen(onHome: (n) {
        final was = plus.homeNight;
        plus.homeNight = n.iso;
        plus.changed();
        if (!mounted) return;
        toast(context, 'Na ekranie głównym świeci Księżyc z ${n.text}', action: 'Cofnij', onAction: () {
          plus.homeNight = was;
          plus.changed();
        });
      }));

  // ---------------------------------------------------------------- menu
  Set<String> get _plusHide => {if (!plus.on('your_night')) 'night', if (!plus.on('curtain')) 'curtain', if (!plus.on('live_tiles')) 'clip'};

  bool _plusMenu(String id) {
    switch (id) {
      case 'night':
        _night();
      case 'curtain':
        _curtainToggle();
      case 'clip':
        if (s.current.private) {
          toast(context, 'Z prywatnej karty Luna niczego nie przypina');
        } else {
          _clipStart();
        }
      default:
        return false;
    }
    return true;
  }
}
