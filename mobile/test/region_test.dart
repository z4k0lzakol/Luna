// Język, region i położenie telefonu: wybór, wyszukiwarki, pogoda i zapis.
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:luna/region.dart';
import 'package:luna/state.dart';
import 'package:luna/system.dart';
import 'package:luna/ui/common.dart';
import 'package:luna/ui/settings.dart';
import 'package:shared_preferences/shared_preferences.dart';

void main() {
  final b = TestWidgetsFlutterBinding.ensureInitialized();
  final calls = <String>[];
  Object? answer;
  setUp(() {
    calls.clear();
    answer = {'lat': 48.20849, 'lon': 16.37208, 'name': 'Wiedeń', 'admin': 'Wiedeń', 'country': 'at'};
    testLanguages = ['pl-PL', 'en-US'];
    LunaSystem.testing = true;
    b.defaultBinaryMessenger.setMockMethodCallHandler(const MethodChannel('luna/system'), (c) async {
      calls.add(c.method);
      return c.method == 'locate' ? answer : true;
    });
  });
  Future<LunaState> state([Map<String, Object> m = const {}]) async {
    SharedPreferences.setMockInitialValues(m);
    final s = LunaState();
    await s.load();
    return s;
  }

  test('język i region: automatycznie i wybrane', () async {
    final s = await state();
    expect((languageOf(s), countryOf(s)), ('pl', 'PL'));
    expect(pageLanguages(s), isEmpty);
    s.lang = 'de';
    s.country = 'AT';
    expect((languageOf(s), countryOf(s)), ('de', 'AT'));
    expect(pageLanguages(s), ['de-AT', 'de', 'pl-PL', 'en-US', 'en']);
    s.country = 'PL';
    expect(pageLanguages(s).first, 'de');
  });
  test('wyszukiwarki dostają język i region', () async {
    final s = await state();
    s.engine = 'Google';
    expect(s.resolve('co to jest'), endsWith('search?q=co+to+jest&hl=pl&gl=PL'));
    expect(searchParams('Bing', 'de', 'AT'), '&setlang=de&cc=AT');
    expect(searchParams('DuckDuckGo', 'de', 'AT'), '&kl=at-de');
    expect(searchParams('Brave', 'de', 'AT'), '');
  });
  test('położenie zmienia pogodę i region, a wyłączenie je usuwa', () async {
    var s = await state();
    expect(s.cityAuto, true);
    await Place.askOnce(s);
    expect((s.geoOn, s.geoAsked), (true, true));
    expect((s.city['name'], s.city['lat'], s.city['lon']), ('Wiedeń', 48.21, 16.37));
    expect(countryOf(s), 'AT');
    s.flush();
    s = LunaState();
    await s.load();
    expect((s.place['name'], s.geoOn, s.cityAuto), ('Wiedeń', true, true));
    Place.turnOff(s);
    expect((s.place.isEmpty, countryOf(s), s.city['name']), (true, 'PL', 'Wiedeń'));
  });
  test('odmowa: Luna pyta tylko raz', () async {
    answer = {'error': 'denied'};
    final s = await state();
    await Place.askOnce(s);
    await Place.askOnce(s);
    expect(calls, ['locate']);
    expect((s.geoOn, s.city['name']), (false, 'Warszawa'));
  });
  test('ręcznie wybrane miasto zostaje', () async {
    final s = await state({'luna': '{"city":{"name":"Gdynia","admin":"","lat":54.5,"lon":18.5}}'});
    expect(s.cityAuto, false);
    await Place.turnOn(s);
    expect((s.city['name'], s.place['name']), ('Gdynia', 'Wiedeń'));
  });
  testWidgets('ustawienia: język, region i lokalizacja', (t) async {
    final s = await state();
    await t.pumpWidget(MaterialApp(theme: lunaTheme(), home: SettingsScreen(s: s, onOpen: (_) {}, onGuide: () {}, onBlockerChanged: () {})));
    await t.enterText(find.byType(TextField), 'lokalizacja');
    await t.pumpAndSettle();
    expect(find.text('Lokalizacja telefonu'), findsOneWidget);
    final all = SettingsScreen(s: s, onOpen: (_) {}, onGuide: () {}, onBlockerChanged: () {}).sections();
    String first(String q) => findSettings(all, q).map((h) => h.$2?.title ?? h.$1.name).firstOrNull ?? '';
    expect((first('język'), first('region'), first('gps')), ('Język stron', 'Region', 'Lokalizacja telefonu'));
    await t.pumpWidget(const SizedBox());
    await t.pump(const Duration(seconds: 3));   // zapis z opóźnieniem
  });
}
