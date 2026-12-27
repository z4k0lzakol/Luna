// Atrapa dostawcy AI na 127.0.0.1: Chat Completions, Responses i Messages. Odpowiedzi układa `plan(pytanie, wyniki narzędzi)`.
import 'dart:convert';
import 'dart:io';

import 'package:luna/ai.dart';
import 'package:luna/ai_tools.dart';
import 'package:luna/state.dart';

/// Tekst, narzędzia, sposób zakończenia ('' | length | filter) i przerwa między kawałkami w ms.
typedef Reply = ({String text, List<(String, Map<String, Object?>)> calls, String stop, int gap});
Reply say(String text, {List<(String, Map<String, Object?>)> calls = const [], String stop = '', int gap = 0}) => (text: text, calls: calls, stop: stop, gap: gap);

class FakeVendor {
  final HttpServer _s;
  Reply Function(String q, List<String> done) plan = (q, done) => say('Odpowiedź na: $q');
  final got = <({String path, Map<String, dynamic> body, String key})>[];
  FakeVendor._(this._s) {
    _s.listen(_on);
  }
  static Future<FakeVendor> start() async => FakeVendor._(await HttpServer.bind(InternetAddress.loopbackIPv4, 0));
  String get url => 'http://127.0.0.1:${_s.port}/v1';
  Future<void> stop() => _s.close(force: true);

  Future<void> _json(HttpRequest r, int code, Object b) async {
    r.response
      ..statusCode = code
      ..headers.contentType = ContentType.json
      ..write(jsonEncode(b));
    await r.response.close();
  }

  Future<void> _on(HttpRequest r) async {
    try {
      final p = r.uri.path;
      if (r.method == 'GET') return await _json(r, 200, {'data': [{'id': 'ksiezyc-duzy'}, {'id': 'ksiezyc-maly'}]});
      final b = jsonDecode(await utf8.decodeStream(r)) as Map<String, dynamic>, key = r.headers.value('authorization') ?? r.headers.value('x-api-key') ?? '';
      got.add((path: p, body: b, key: key));
      if (key.contains('zly')) return await _json(r, 401, {'error': {'message': 'Incorrect API key provided'}});
      if (b['model'] == 'bez-narzedzi' && b['tools'] != null) return await _json(r, 400, {'error': {'message': 'this model does not support tools'}});
      var q = '', done = <String>[];
      void user(Object? c) {
        q = c is String ? c : [for (final x in c as List) (x as Map)['text'] ?? ''].join(' ');
        done = [];
      }

      for (final m in (b['messages'] ?? b['input']) as List) {
        m as Map;
        final c = m['content'];
        if (m['role'] == 'user' && c is List && c.any((x) => (x as Map)['type'] == 'tool_result')) {
          done.addAll([for (final x in c) '${(x as Map)['content']}']);
        } else if (m['role'] == 'user') {
          user(c);
        } else if (m['role'] == 'tool') {
          done.add('$c');
        } else if (m['type'] == 'function_call_output') {
          done.add('${m['output']}');
        }
      }
      final a = plan(q.split('Pytanie: ').last, done);
      r.response
        ..bufferOutput = false
        ..headers.set('content-type', 'text/event-stream; charset=utf-8');
      Future<void> ev(Object d) async {
        r.response.add(utf8.encode('data: ${d is String ? d : jsonEncode(d)}\n\n'));
        await r.response.flush();
      }

      final bits = RegExp(r'\S*\s*').allMatches(a.text).map((m) => m[0]!).where((x) => x.isNotEmpty).toList(), id = 'c${done.length}_';
      Future<void> wait() => a.gap > 0 ? Future.delayed(Duration(milliseconds: a.gap)) : Future.value();
      if (p.endsWith('/chat/completions')) {
        for (final x in bits) {
          await ev({'choices': [{'index': 0, 'delta': {'content': x}}]});
          await wait();
        }
        for (final (i, (n, x)) in a.calls.indexed) {
          await ev({'choices': [{'index': 0, 'delta': {'tool_calls': [{'index': i, 'id': '$id$i', 'type': 'function', 'function': {'name': n, 'arguments': jsonEncode(x)}}]}}]});
        }
        await ev({'choices': [{'index': 0, 'delta': {}, 'finish_reason': a.calls.isNotEmpty ? 'tool_calls' : a.stop == 'filter' ? 'content_filter' : a.stop.isEmpty ? 'stop' : a.stop}]});
        await ev('[DONE]');
      } else if (p.endsWith('/responses')) {
        final out = <Object>[];
        for (final x in bits) {
          await ev({'type': 'response.output_text.delta', 'output_index': 0, 'delta': x});
          await wait();
        }
        if (a.text.isNotEmpty) out.add({'type': 'message', 'id': 'm1', 'role': 'assistant', 'content': [{'type': 'output_text', 'text': a.text, 'annotations': []}]});
        for (final (i, (n, x)) in a.calls.indexed) {
          out.add({'type': 'function_call', 'id': 'f$i', 'call_id': '$id$i', 'name': n, 'arguments': jsonEncode(x)});
        }
        for (final (i, x) in out.indexed) {
          await ev({'type': 'response.output_item.done', 'output_index': i, 'item': x});
        }
        await ev({'type': 'response.completed', 'response': {'status': 'completed', 'output': out}});
      } else {
        await ev({'type': 'message_start', 'message': {'role': 'assistant', 'content': []}});
        var i = 0;
        if (a.text.isNotEmpty) {
          await ev({'type': 'content_block_start', 'index': 0, 'content_block': {'type': 'text', 'text': ''}});
          for (final x in bits) {
            await ev({'type': 'content_block_delta', 'index': 0, 'delta': {'type': 'text_delta', 'text': x}});
            await wait();
          }
          await ev({'type': 'content_block_stop', 'index': 0});
          i = 1;
        }
        for (final (n, x) in a.calls) {
          await ev({'type': 'content_block_start', 'index': i, 'content_block': {'type': 'tool_use', 'id': 't$id$i', 'name': n, 'input': {}}});
          await ev({'type': 'content_block_delta', 'index': i, 'delta': {'type': 'input_json_delta', 'partial_json': jsonEncode(x)}});
          await ev({'type': 'content_block_stop', 'index': i++});
        }
        await ev({'type': 'message_delta', 'delta': {'stop_reason': a.calls.isEmpty ? 'end_turn' : 'tool_use'}});
        await ev({'type': 'message_stop'});
      }
      await r.response.close();
    } catch (_) {}   // rozłączono w trakcie
  }
}

/// Ustawienia LunaAI bez schowka telefonu; `api` wybiera sposób rozmowy.
class FakeAi extends Ai {
  AiCfg conf;
  bool act;
  FakeAi(this.conf, {this.act = false}) {
    ready = true;
  }
  @override
  AiCfg get cfg => conf;
  @override
  bool get mayAct => act;
}

/// Przeglądarka bez WebView: strony to słownik adres → tekst.
class FakeHost implements AiHost {
  @override
  final LunaState s;
  final pages = <String, String>{};
  final forms = <String, List<Map<String, Object?>>>{};
  Map? wrote;
  FakeHost(this.s);
  @override
  Map<String, AiSetting> get settings => const {};
  @override
  void go(TabData t, String url) => t.url = url;
  @override
  Future<String?> js(TabData t, String code) async {
    if (code.contains('__lunaAiForm=A')) return forms[t.url] == null ? null : jsonEncode({'url': t.url, 'fields': forms[t.url]});
    if (code.contains('__lunaAiForm||')) {
      final m = RegExp(r'\}\)\((\[.*\]),(".*")\)').firstMatch(code);
      wrote = {'fields': jsonDecode(m![1]!), 'url': jsonDecode(m[2]!)};
      return jsonEncode({'n': (wrote!['fields'] as List).length, 'bad': []});
    }
    final x = pages[t.url];
    return x == null ? null : jsonEncode({'title': t.title, 'url': t.url, 'length': x.length, 'text': x});
  }
}
