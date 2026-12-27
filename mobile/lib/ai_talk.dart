// Rozmowa LunaAI z dostawcą: treść zapytania, odpowiedź czytana na bieżąco (SSE), narzędzia i błędy po polsku.
// Trzy sposoby rozmowy (AiApi): Chat Completions, Responses i Messages. Wiadomości modelu wracają do niego w całości, bo dostawcy
// wymagają swoich pól pomocniczych (podpisy myśli Gemini, `reasoning_content` DeepSeeka, bloki `thinking` Claude'a).
import 'dart:async';
import 'dart:convert';
import 'dart:io';
import 'dart:typed_data';

import 'ai.dart';

typedef J = Map<String, dynamic>;

/// Narzędzie dla modelu: nazwa, opis i parametry (JSON Schema).
class Tool {
  final String name, about;
  final J params;
  const Tool(this.name, this.about, this.params);
}

/// Wywołanie narzędzia przez model.
class Call {
  final String id, name;
  final J args;
  const Call(this.id, this.name, this.args);
}

/// Kolejne części rozmowy.
sealed class Turn {}

class UserTurn extends Turn {
  final String text;
  final Uint8List? image;
  UserTurn(this.text, [this.image]);
}

/// `by` – dostawca i model, od którego pochodzi `raw`; po zmianie modelu zostaje sam tekst.
class AiTurn extends Turn {
  final String text, by;
  final Object? raw;
  AiTurn(this.text, this.raw, this.by);
}

class ResultsTurn extends Turn {
  final List<(String id, String out, bool bad)> list;
  final String by;
  ResultsTurn(this.list, this.by);
}

/// Najwyżej tyle znaków rozmowy idzie do modelu; najstarsze wiadomości odpadają pierwsze.
const _maxChars = 240000;

/// Limit odpowiedzi (Messages go wymaga).
const _maxTokens = 16000;

/// Najdłuższa cisza w połączeniu: model w sieci i na własnym komputerze (wczytanie modelu trwa).
const _quiet = Duration(seconds: 120), _quietHome = Duration(seconds: 600);

int _size(Turn t) => switch (t) {
      UserTurn() => t.text.length,
      AiTurn() => t.text.length + (t.raw == null ? 0 : jsonEncode(t.raw).length),
      ResultsTurn() => t.list.fold(0, (a, x) => a + x.$2.length),
    };

/// Końcówka rozmowy, która zmieści się w zapytaniu; zaczyna się od wiadomości użytkownika.
List<Turn> _fit(List<Turn> all) {
  var sum = 0, from = all.length;
  for (var i = all.length - 1; i >= 0; i--) {
    sum += _size(all[i]);
    if (sum > _maxChars && from < all.length) break;
    if (all[i] is UserTurn) from = i;
  }
  return all.sublist(from);
}

/// Starsze modele OpenAI nie rozumują i odrzucają prośbę o zaszyfrowany ślad rozumowania.
bool _thinks(String m) => !const ['gpt-3', 'gpt-4', 'chatgpt'].any(m.startsWith);

/// Treść zapytania. `tools` puste – bez narzędzi.
J aiBody(AiCfg c, String system, List<Turn> turns, List<Tool> tools) {
  final api = c.vendor.api, m = <Object?>[];
  var rawOk = false;
  for (final t in _fit(turns)) {
    switch (t) {
      case UserTurn():
        final b = t.image;
        if (b == null) {
          m.add({'role': 'user', 'content': t.text});
          break;
        }
        final kind = b.length > 1 && b[0] == 0xff && b[1] == 0xd8 ? 'image/jpeg' : 'image/png', d = base64Encode(b);
        m.add({
          'role': 'user',
          'content': switch (api) {
            AiApi.messages => [
                {'type': 'image', 'source': {'type': 'base64', 'media_type': kind, 'data': d}},
                {'type': 'text', 'text': t.text}
              ],
            AiApi.responses => [
                {'type': 'input_text', 'text': t.text},
                {'type': 'input_image', 'image_url': 'data:$kind;base64,$d'}
              ],
            AiApi.chat => [
                {'type': 'text', 'text': t.text},
                {'type': 'image_url', 'image_url': {'url': 'data:$kind;base64,$d'}}
              ],
          }
        });
      case AiTurn():
        rawOk = t.by == c.by && t.raw != null;
        if (rawOk) {
          final raw = t.raw;
          if (api == AiApi.responses && raw is List) {
            m.addAll(raw);
          } else {
            m.add(api == AiApi.messages ? {'role': 'assistant', 'content': raw} : raw);
          }
        } else if (t.text.isNotEmpty) {
          m.add({'role': 'assistant', 'content': t.text});
        }
      case ResultsTurn():
        if (!rawOk || t.by != c.by) break;
        switch (api) {
          case AiApi.chat:
            m.addAll([for (final (id, r, _) in t.list) {'role': 'tool', 'tool_call_id': id, 'content': r}]);
          case AiApi.responses:
            m.addAll([for (final (id, r, _) in t.list) {'type': 'function_call_output', 'call_id': id, 'output': r}]);
          case AiApi.messages:
            m.add({
              'role': 'user',
              'content': [for (final (id, r, bad) in t.list) {'type': 'tool_result', 'tool_use_id': id, 'content': r, if (bad) 'is_error': true}]
            });
        }
    }
  }
  return {
    'model': c.model,
    ...switch (api) {
      AiApi.chat => {'messages': [{'role': 'system', 'content': system}, ...m]},
      AiApi.responses => {'instructions': system, 'input': m, 'store': false, if (_thinks(c.model)) 'include': ['reasoning.encrypted_content']},
      AiApi.messages => {'max_tokens': _maxTokens, 'system': system, 'messages': m},
    },
    'stream': true,
    if (tools.isNotEmpty)
      'tools': [
        for (final t in tools)
          switch (api) {
            AiApi.chat => {'type': 'function', 'function': {'name': t.name, 'description': t.about, 'parameters': t.params}},
            AiApi.responses => {'type': 'function', 'name': t.name, 'description': t.about, 'parameters': t.params, 'strict': false},
            AiApi.messages => {'name': t.name, 'description': t.about, 'input_schema': t.params},
          }
      ],
  };
}

Object? _try(String s) {
  try {
    return jsonDecode(s);
  } catch (_) {
    return null;
  }
}

/// Wartość w głębi odpowiedzi; null, gdy po drodze czegoś nie ma.
Object? _at(Object? j, List<Object> way) {
  for (final k in way) {
    if (k is int) {
      if (j is! List || j.length <= k) return null;
      j = j[k];
    } else {
      if (j is! Map) return null;
      j = j[k];
    }
  }
  return j;
}

String _s(Object? v) => v is String ? v : '';
List _l(Object? v) => v is List ? v : const [];
J _args(String s) {
  if (s.trim().isEmpty) return {};
  final j = _try(s);
  return j is Map ? j.cast<String, dynamic>() : {};
}

/// Odpowiedź składana z kolejnych kawałków.
class Answer {
  final AiApi api;
  Answer(this.api);
  final _buf = <int>[], _plain = <int>[], _args1 = <String>[], _blocks = <J>[];
  final _msg = <String, dynamic>{};
  String _data = '';
  int events = 0;

  /// Tekst dotychczas.
  String text = '';

  /// Model się zastanawia (jeszcze bez tekstu).
  bool thinking = false;

  /// Powód końca: „”, „length”, „filter”, „cut”.
  String stop = '';
  String? error;
  bool get blank => events == 0 && _plain.isEmpty;

  /// Kolejne bajty z sieci (mogą się urwać w połowie znaku albo wiersza).
  void feed(List<int> b) {
    if (events == 0 && _plain.length < 1 << 20) _plain.addAll(b);
    var from = 0;
    for (var i = 0; i < b.length; i++) {
      if (b[i] != 10) continue;
      _buf.addAll(b.getRange(from, i));
      from = i + 1;
      final l = utf8.decode(_buf, allowMalformed: true).replaceFirst(RegExp(r'\r$'), '');
      _buf.clear();
      if (l.isEmpty) {
        _flush();
      } else if (l.startsWith('data:')) {
        final d = l.substring(5);
        _data += '${_data.isEmpty ? '' : '\n'}${d.startsWith(' ') ? d.substring(1) : d}';
      }
    }
    _buf.addAll(b.getRange(from, b.length));
  }

  void _flush() {
    final d = _data;
    _data = '';
    if (d.isEmpty || d == '[DONE]') return;
    final j = _try(d);
    if (j == null) return;
    events++;
    _event(j);
  }

  /// Koniec połączenia; serwer, który nie umie wysyłać na bieżąco, oddaje wszystko naraz.
  void end() {
    if (_buf.isNotEmpty) feed(const [10]);
    _flush();
    if (events > 0) return;
    final j = _try(utf8.decode(_plain, allowMalformed: true));
    if (j == null) return;
    _plain.clear();
    if (_at(j, const ['error']) != null) {
      error = errText(j);
      return;
    }
    switch (api) {
      case AiApi.chat:
        _chat(_at(j, const ['choices', 0, 'message']), _at(j, const ['choices', 0, 'finish_reason']));
      case AiApi.responses:
        for (final x in _l(_at(j, const ['output']))) {
          _item(x);
          for (final p in _l(_at(x, const ['content']))) {
            text += _s(_at(p, const ['text']));
          }
        }
      case AiApi.messages:
        for (final x in _l(_at(j, const ['content'])).whereType<Map>()) {
          _blocks.add(x.cast());
          _args1.add('');
          text += _s(x['text']);
        }
        _msgStop(_at(j, const ['stop_reason']));
    }
    if (text.isNotEmpty || _blocks.isNotEmpty) events = 1;
  }

  void _event(Object j) {
    final type = _s(_at(j, const ['type']));
    if (type == 'error' || (type.isEmpty && _at(j, const ['error']) != null)) {
      error = errText(j);
      return;
    }
    switch (api) {
      case AiApi.chat:
        _chat(_at(j, const ['choices', 0, 'delta']), _at(j, const ['choices', 0, 'finish_reason']));
      case AiApi.responses:
        switch (type) {
          case 'response.output_text.delta' || 'response.refusal.delta':
            text += _s(_at(j, const ['delta']));
            thinking = false;
          case 'response.output_item.added':
            if (_at(j, const ['item', 'type']) == 'reasoning') thinking = true;
          case 'response.output_item.done':
            _item(_at(j, const ['item']));
          case 'response.incomplete':
            stop = _at(j, const ['response', 'incomplete_details', 'reason']) == 'content_filter' ? 'filter' : 'length';
          case 'response.failed':
            error = errText(_at(j, const ['response']));
        }
      case AiApi.messages:
        final n = _at(j, const ['index']), i = n is int && n >= 0 ? n : 0;
        switch (type) {
          case 'content_block_start':
            final b = _at(j, const ['content_block']);
            if (i > 4096 || b is! Map) return;
            while (_blocks.length <= i) {
              _blocks.add({});
              _args1.add('');
            }
            _blocks[i] = b.cast<String, dynamic>();
            text += _s(b['text']);
            if (b['type'] == 'thinking') thinking = true;
          case 'content_block_delta':
            if (i >= _blocks.length) return;
            final d = _at(j, const ['delta']), b = _blocks[i];
            void add(String k) => b[k] = _s(b[k]) + _s(_at(d, [k]));
            switch (_at(d, const ['type'])) {
              case 'text_delta':
                add('text');
                text += _s(_at(d, const ['text']));
                thinking = false;
              case 'thinking_delta':
                add('thinking');
              case 'signature_delta':
                add('signature');
              case 'input_json_delta':
                _args1[i] += _s(_at(d, const ['partial_json']));
            }
          case 'message_delta':
            _msgStop(_at(j, const ['delta', 'stop_reason']));
        }
    }
  }

  void _item(Object? x) {
    if (x is Map) _blocks.add(x.cast());
  }

  void _msgStop(Object? f) {
    if (f == 'max_tokens' || f == 'model_context_window_exceeded') stop = 'length';
    if (f == 'refusal') stop = 'filter';
  }

  void _chat(Object? d, Object? end) {
    if (end == 'length') stop = 'length';
    if (end == 'content_filter') stop = 'filter';
    if (d is! Map) return;
    for (final MapEntry(:key, value: v) in d.entries) {
      if (v == null || key == 'role') continue;
      if (key == 'content' && v is String) {
        text += v;
        if (v.isNotEmpty) thinking = false;
        _msg['content'] = _s(_msg['content']) + v;
      } else if ((key == 'reasoning_content' || key == 'reasoning') && v is String) {
        thinking = text.isEmpty;
        _msg['$key'] = _s(_msg[key]) + v;
      } else if (key == 'tool_calls' && v is List) {
        for (final (n, t) in v.indexed) {
          if (t is! Map) continue;
          final i = t['index'] is int ? t['index'] as int : n;
          if (i < 0 || i > 256) continue;
          while (_blocks.length <= i) {
            _blocks.add({'id': '', 'type': 'function', 'function': <String, dynamic>{'name': '', 'arguments': ''}});
          }
          final b = _blocks[i], f = b['function'] as Map;
          for (final e in t.entries) {
            if (e.key == 'index' || e.value == null) continue;
            if (e.key == 'function') {
              final name = _s(_at(e.value, const ['name'])), a = _at(e.value, const ['arguments']);
              if (name.isNotEmpty) f['name'] = name;
              if (a != null) f['arguments'] = _s(f['arguments']) + (a is String ? a : jsonEncode(a));
            } else if (e.value != '') {
              b['${e.key}'] = e.value;   // też pola dostawcy, np. podpis myśli
            }
          }
        }
      } else {
        _msg['$key'] = v;
      }
    }
  }

  /// Wywołania narzędzi z gotowej odpowiedzi.
  List<Call> get calls => switch (api) {
        AiApi.chat => [
            for (final (i, b) in _blocks.indexed) Call(_s(b['id']).isEmpty ? 'call_$i' : _s(b['id']), _s(_at(b, const ['function', 'name'])), _args(_s(_at(b, const ['function', 'arguments']))))
          ],
        AiApi.responses => [for (final b in _blocks) if (b['type'] == 'function_call') Call(_s(b['call_id']), _s(b['name']), _args(_s(b['arguments'])))],
        AiApi.messages => [
            for (final (i, b) in _blocks.indexed)
              if (b['type'] == 'tool_use') Call(_s(b['id']), _s(b['name']), _args1[i].isEmpty ? (b['input'] is Map ? (b['input'] as Map).cast() : {}) : _args(_args1[i]))
          ],
      };

  /// Wiadomość modelu w jego własnej postaci – wraca do niego w następnym zapytaniu.
  Object get raw => switch (api) {
        AiApi.chat => {
            'content': _blocks.isEmpty ? '' : null,
            ..._msg,
            'role': 'assistant',
            if (_blocks.isNotEmpty)
              'tool_calls': [
                for (final (i, b) in _blocks.indexed)
                  {
                    ...b,
                    if (b['id'] == '') 'id': 'call_$i',
                    'function': {...b['function'] as Map, if (_at(b, const ['function', 'arguments']) == '') 'arguments': '{}'}
                  }
              ],
          },
        AiApi.responses => [..._blocks],
        AiApi.messages => [
            for (final (i, b) in _blocks.indexed)
              if (b.isNotEmpty && !(b['type'] == 'text' && b['text'] == '')) {...b, if (b['type'] == 'tool_use' && _args1[i].isNotEmpty) 'input': _args(_args1[i])}
          ],
      };
}

/// Opis błędu z odpowiedzi dostawcy: `{"error": {"message": …}}`, `{"error": "…"}`, `{"message": …}`, `{"detail": …}`.
String errText(Object? j) {
  if (j is List) j = j.isEmpty ? null : j.first;
  for (final w in const [['error', 'message'], ['error'], ['message'], ['detail']]) {
    final v = _at(j, w);
    if (v is String) return v.trim();
  }
  return '';
}

/// Nieudana rozmowa: co się stało, słowa dostawcy (bez klucza) i czy model nie zna narzędzi – wtedy można spróbować bez nich.
class Fail implements Exception {
  final String text, more;
  final bool tools;
  const Fail(this.text, [this.more = '', this.tools = false]);

  /// Całość do pokazania.
  String get all => more.isEmpty ? text : '$text\nOdpowiedź dostawcy: $more';
}

enum Net { ok, slow, unsafe, lost }

/// `status` – kod HTTP (0: brak odpowiedzi), `said` – opis z serwera.
Fail explain(AiCfg c, int status, String said, [Net net = Net.ok]) {
  if (c.key.length > 5) said = said.replaceAll(c.key, '…');
  said = said.split(RegExp(r'\s+')).join(' ').trim();
  if (said.length > 300) said = said.substring(0, 300);
  final low = said.toLowerCase(), who = c.vendor.open ? c.host : c.vendor.short;
  bool has(List<String> l) => l.any(low.contains);
  final badKey = '$who nie przyjmuje tego klucza API. Sprawdź, czy jest wklejony w całości i czy należy do tego dostawcy.';
  const long = 'Rozmowa jest za długa dla tego modelu. Zacznij nową.';
  final text = switch (status) {
    401 || 403 => badKey,
    400 when has(const ['api key', 'api_key']) => badKey,
    402 => 'Skończyły się środki na koncie u dostawcy ($who).',
    404 => 'Nie ma modelu „${c.model}” albo adres API jest inny.',
    413 => long,
    400 when low.contains('context') && has(const ['length', 'window', 'long']) => long,
    429 when has(const ['quota', 'credit', 'billing', 'balance']) => 'Wyczerpany limit albo środki na koncie u dostawcy ($who).',
    429 => '$who: za dużo zapytań naraz. Spróbuj za chwilę.',
    >= 300 && < 400 => 'Serwer odsyła pod inny adres. Popraw adres API w ustawieniach.',
    >= 500 => '$who ma teraz kłopoty po swojej stronie (kod $status). Spróbuj za chwilę.',
    0 when net == Net.slow => '$who nie odpowiada. Spróbuj jeszcze raz.',
    0 when homeNet(c.host) => 'Nie ma połączenia z ${c.host}. Sprawdź, czy program z modelem jest uruchomiony, a telefon jest w tej samej sieci.',
    0 when net == Net.unsafe => 'Połączenie z ${c.host} nie jest bezpieczne, więc Luna nie wysłała klucza.',
    0 => 'Nie ma połączenia z ${c.host}. Sprawdź internet i adres API.',
    _ => '$who nie przyjmuje tego zapytania (kod $status).',
  };
  return Fail(text, said, const {400, 404, 422, 501}.contains(status) && has(const ['tool', 'function call']));
}

/// Jedno połączenie z dostawcą.
class Talk {
  final _http = HttpClient()
    ..userAgent = 'Luna'
    ..connectionTimeout = const Duration(seconds: 20)
    ..autoUncompress = true;
  bool stopped = false;

  /// Przerywa odpowiedź; to, co już przyszło, zostaje.
  void stop() {
    stopped = true;
    _http.close(force: true);
  }

  Future<HttpClientResponse> _send(AiCfg c, String path, [J? body]) async {
    final u = Uri.parse('${c.url}/$path'), q = homeNet(c.host) ? _quietHome : _quiet;
    final r = body == null ? await _http.getUrl(u) : await _http.postUrl(u);
    r.followRedirects = false;   // klucz nie idzie za przekierowaniem na inny serwer
    r.headers.contentType = ContentType.json;
    if (c.vendor.api == AiApi.messages) {
      r.headers
        ..set('x-api-key', c.key)
        ..set('anthropic-version', '2026-10-21');
    } else if (c.key.isNotEmpty) {
      r.headers.set('Authorization', 'Bearer ${c.key}');
    }
    if (body != null) r.add(utf8.encode(jsonEncode(body)));
    return r.close().timeout(q);
  }

  static Net _net(Object e) => switch (e) {
        TimeoutException() => Net.slow,
        TlsException() => Net.unsafe,
        _ => Net.lost,
      };

  Future<Object?> _json(HttpClientResponse r) async {
    final b = BytesBuilder(copy: false);
    await for (final x in r.timeout(_quiet)) {
      b.add(x);
      if (b.length > 8 << 20) break;
    }
    return _try(utf8.decode(b.takeBytes(), allowMalformed: true));
  }

  /// Wysyła zapytanie. `on` – po każdym kawałku. Zwraca całą odpowiedź (też przerwaną) albo rzuca [Fail].
  Future<Answer> ask(AiCfg c, J body, void Function(Answer) on) async {
    final a = Answer(c.vendor.api);
    try {
      final r = await _send(c, switch (c.vendor.api) { AiApi.chat => 'chat/completions', AiApi.responses => 'responses', AiApi.messages => 'messages' }, body);
      if (r.statusCode >= 300) {
        Object? j;
        try {
          j = await _json(r);
        } catch (_) {}
        throw explain(c, r.statusCode, errText(j));
      }
      await for (final b in r.timeout(homeNet(c.host) ? _quietHome : _quiet)) {
        a.feed(b);
        on(a);
      }
      a.end();
    } on Fail {
      rethrow;
    } catch (e) {
      a.end();
      if (stopped) return a;
      if (a.error == null && a.text.isEmpty) throw explain(c, 0, '', _net(e));
      a.stop = 'cut';
    } finally {
      _http.close(force: true);
    }
    final t = a.error;
    if (t != null && !stopped) throw explain(c, t.toLowerCase().contains('overload') ? 529 : 400, t);
    return a;
  }

  /// Nazwy modeli dostawcy, które nadają się do rozmowy.
  Future<List<String>> models(AiCfg c) async {
    try {
      final r = await _send(c, 'models${c.vendor.api == AiApi.messages ? '?limit=100' : ''}'), j = await _json(r);
      if (r.statusCode >= 300) throw explain(c, r.statusCode, errText(j));
      return chatModels(j);
    } on Fail {
      rethrow;
    } catch (e) {
      throw explain(c, 0, '', _net(e));
    } finally {
      _http.close(force: true);
    }
  }
}

/// Z odpowiedzi `/models`: bez modeli do obrazów, dźwięku, wyszukiwania i moderacji.
List<String> chatModels(Object? j) {
  const no = ['embed', 'tts', 'whisper', 'moderation', 'dall-e', 'image', 'audio', 'realtime', 'transcri', 'rerank', 'veo', 'imagen', 'lyria', 'aqa', 'robotics', '-live', 'sora', 'clip', 'translate', 'speech', 'bge-'];
  return {
    for (final x in _l(_at(j, const ['data'])))
      if (_s(_at(x, const ['id'])).replaceFirst(RegExp('^models/'), '') case final n when n.isNotEmpty && !no.any(n.toLowerCase().contains)) n
  }.toList();
}

/// Sprawdza połączenie: lista modeli, a potem jedno krótkie pytanie do wybranego modelu. Rzuca [Fail].
Future<({List<String> models, String model, int ms})> testLink(AiCfg c) async {
  final need = (c.model.isEmpty ? c.withModel('?') : c).missing;
  if (need != null) throw Fail(need);
  var list = <String>[];
  try {
    list = await Talk().models(c);
  } on Fail {
    if (c.model.isEmpty) rethrow;   // brak listy to nie błąd – liczy się odpowiedź modelu
  }
  if (c.model.isEmpty) {
    if (list.isEmpty) throw const Fail('Serwer działa, ale nie ma na nim żadnego modelu.');
    c = c.withModel(list.first);
  }
  final t = Stopwatch()..start();
  final a = await Talk().ask(c, aiBody(c, 'Odpowiadaj jednym słowem.', [UserTurn('Napisz: działa')], const []), (_) {});
  if (a.events == 0) throw const Fail('Serwer odpowiada, ale nie tak jak API zgodne z OpenAI. Sprawdź adres.');
  return (models: list, model: c.model, ms: t.elapsedMilliseconds);
}
