// Język, region i położenie telefonu: korzystają z nich pogoda, wyszukiwarki i język stron (jak region.rs na komputerze).
import 'dart:ui' show PlatformDispatcher;

import 'package:flutter/foundation.dart';

import 'state.dart';
import 'system.dart';
import 'ui/widgets.dart' show Weather;

/// Języki stron do wyboru.
const languages = {
  'af': 'afrikaans',
  'sq': 'albański',
  'am': 'amharski',
  'en': 'angielski',
  'ar': 'arabski',
  'az': 'azerski',
  'eu': 'baskijski',
  'bn': 'bengalski',
  'be': 'białoruski',
  'my': 'birmański',
  'bs': 'bośniacki',
  'bg': 'bułgarski',
  'ceb': 'cebuański',
  'zh': 'chiński',
  'hr': 'chorwacki',
  'cs': 'czeski',
  'da': 'duński',
  'eo': 'esperanto',
  'et': 'estoński',
  'fil': 'filipiński',
  'fi': 'fiński',
  'fr': 'francuski',
  'fy': 'fryzyjski',
  'gl': 'galicyjski',
  'el': 'grecki',
  'ka': 'gruziński',
  'gu': 'gudżarati',
  'ha': 'hausa',
  'haw': 'hawajski',
  'he': 'hebrajski',
  'hi': 'hindi',
  'es': 'hiszpański',
  'hmn': 'hmong',
  'ig': 'igbo',
  'id': 'indonezyjski',
  'ga': 'irlandzki',
  'is': 'islandzki',
  'ja': 'japoński',
  'jv': 'jawajski',
  'yi': 'jidysz',
  'yo': 'joruba',
  'kn': 'kannada',
  'ca': 'kataloński',
  'kk': 'kazachski',
  'km': 'khmerski',
  'rw': 'kinyarwanda',
  'ky': 'kirgiski',
  'ko': 'koreański',
  'co': 'korsykański',
  'ht': 'kreolski haitański',
  'ku': 'kurdyjski',
  'la': 'łaciński',
  'lo': 'laotański',
  'lt': 'litewski',
  'lv': 'łotewski',
  'lb': 'luksemburski',
  'mk': 'macedoński',
  'ml': 'malajalam',
  'ms': 'malajski',
  'mg': 'malgaski',
  'mt': 'maltański',
  'mi': 'maoryski',
  'mr': 'marathi',
  'mn': 'mongolski',
  'ne': 'nepalski',
  'nl': 'niderlandzki',
  'de': 'niemiecki',
  'ny': 'njandża',
  'nb': 'norweski',
  'or': 'orija',
  'hy': 'ormiański',
  'ps': 'paszto',
  'pa': 'pendżabski',
  'fa': 'perski',
  'pl': 'polski',
  'pt': 'portugalski',
  'ru': 'rosyjski',
  'ro': 'rumuński',
  'sm': 'samoański',
  'sr': 'serbski',
  'sn': 'shona',
  'sd': 'sindhi',
  'sk': 'słowacki',
  'sl': 'słoweński',
  'so': 'somalijski',
  'st': 'sotho',
  'sw': 'suahili',
  'su': 'sundajski',
  'si': 'syngaleski',
  'gd': 'szkocki gaelicki',
  'sv': 'szwedzki',
  'tg': 'tadżycki',
  'th': 'tajski',
  'ta': 'tamilski',
  'tt': 'tatarski',
  'te': 'telugu',
  'tr': 'turecki',
  'tk': 'turkmeński',
  'ug': 'ujgurski',
  'uk': 'ukraiński',
  'ur': 'urdu',
  'uz': 'uzbecki',
  'cy': 'walijski',
  'hu': 'węgierski',
  'vi': 'wietnamski',
  'it': 'włoski',
  'xh': 'xhosa',
  'zu': 'zulu',
};

/// Kraje do wyboru.
const countries = {
  'AL': 'Albania',
  'SA': 'Arabia Saudyjska',
  'AR': 'Argentyna',
  'AU': 'Australia',
  'AT': 'Austria',
  'BE': 'Belgia',
  'BY': 'Białoruś',
  'BA': 'Bośnia i Hercegowina',
  'BR': 'Brazylia',
  'BG': 'Bułgaria',
  'CL': 'Chile',
  'CN': 'Chiny',
  'HR': 'Chorwacja',
  'CY': 'Cypr',
  'ME': 'Czarnogóra',
  'CZ': 'Czechy',
  'DK': 'Dania',
  'EG': 'Egipt',
  'EE': 'Estonia',
  'PH': 'Filipiny',
  'FI': 'Finlandia',
  'FR': 'Francja',
  'GR': 'Grecja',
  'GE': 'Gruzja',
  'ES': 'Hiszpania',
  'NL': 'Holandia',
  'IN': 'Indie',
  'ID': 'Indonezja',
  'IE': 'Irlandia',
  'IS': 'Islandia',
  'IL': 'Izrael',
  'JP': 'Japonia',
  'CA': 'Kanada',
  'KZ': 'Kazachstan',
  'CO': 'Kolumbia',
  'KR': 'Korea Południowa',
  'LI': 'Liechtenstein',
  'LT': 'Litwa',
  'LU': 'Luksemburg',
  'LV': 'Łotwa',
  'MK': 'Macedonia Północna',
  'MT': 'Malta',
  'MA': 'Maroko',
  'MX': 'Meksyk',
  'MD': 'Mołdawia',
  'DE': 'Niemcy',
  'NO': 'Norwegia',
  'NZ': 'Nowa Zelandia',
  'PL': 'Polska',
  'PT': 'Portugalia',
  'ZA': 'Republika Południowej Afryki',
  'RU': 'Rosja',
  'RO': 'Rumunia',
  'RS': 'Serbia',
  'SG': 'Singapur',
  'SK': 'Słowacja',
  'SI': 'Słowenia',
  'US': 'Stany Zjednoczone',
  'CH': 'Szwajcaria',
  'SE': 'Szwecja',
  'TH': 'Tajlandia',
  'TR': 'Turcja',
  'UA': 'Ukraina',
  'HU': 'Węgry',
  'GB': 'Wielka Brytania',
  'VN': 'Wietnam',
  'IT': 'Włochy',
  'AE': 'Zjednoczone Emiraty Arabskie',
};

/// Regiony, które zna DuckDuckGo (parametr kl).
const _ddg = {
  'AR': 'ar-es',
  'AU': 'au-en',
  'AT': 'at-de',
  'BE': 'be-fr',
  'BR': 'br-pt',
  'BG': 'bg-bg',
  'CA': 'ca-en',
  'CL': 'cl-es',
  'HR': 'hr-hr',
  'CZ': 'cz-cs',
  'DK': 'dk-da',
  'EE': 'ee-et',
  'FI': 'fi-fi',
  'FR': 'fr-fr',
  'DE': 'de-de',
  'GR': 'gr-el',
  'HU': 'hu-hu',
  'IN': 'in-en',
  'IE': 'ie-en',
  'IT': 'it-it',
  'JP': 'jp-jp',
  'LV': 'lv-lv',
  'LT': 'lt-lt',
  'MX': 'mx-es',
  'NL': 'nl-nl',
  'NZ': 'nz-en',
  'NO': 'no-no',
  'PL': 'pl-pl',
  'PT': 'pt-pt',
  'RO': 'ro-ro',
  'SK': 'sk-sk',
  'SI': 'sl-sl',
  'ZA': 'za-en',
  'ES': 'es-es',
  'SE': 'se-sv',
  'CH': 'ch-de',
  'TR': 'tr-tr',
  'UA': 'ua-uk',
  'GB': 'uk-en',
  'US': 'us-en',
};

final _cc = RegExp(r'^[A-Z]{2}$');

/// Języki telefonu od najważniejszego, np. [pl-PL, en-US].
@visibleForTesting
List<String>? testLanguages;
List<String> deviceLanguages() => testLanguages ?? [
      for (final l in PlatformDispatcher.instance.locales) l.countryCode == null || l.countryCode!.isEmpty ? l.languageCode : '${l.languageCode}-${l.countryCode}'
    ];

String languageOf(LunaState s) {
  if (languages.containsKey(s.lang)) return s.lang;
  final d = deviceLanguages();
  return d.isEmpty ? 'pl' : d.first.split('-').first;
}

/// Region: wybrany, z położenia telefonu albo z jego ustawień.
String countryOf(LunaState s) {
  if (_cc.hasMatch(s.country)) return s.country;
  final p = s.geoOn ? '${s.place['country'] ?? ''}' : '';
  if (_cc.hasMatch(p)) return p;
  for (final l in deviceLanguages()) {
    final c = l.split('-').last;
    if (_cc.hasMatch(c)) return c;
  }
  return 'PL';
}

String countryName(String c) => countries[c] ?? c;

/// Język i region w adresie wyszukiwarki; pozostałe biorą je z języka stron.
String searchParams(String engine, String lang, String country) => switch (engine) {
      'Google' => '&hl=$lang&gl=$country',
      'Bing' => '&setlang=$lang&cc=$country',
      'DuckDuckGo' => _ddg.containsKey(country) ? '&kl=${_ddg[country]}' : '',
      _ => '',
    };

/// Języki, które Luna podaje stronom; pusta lista – jak w telefonie.
List<String> pageLanguages(LunaState s) {
  if (!languages.containsKey(s.lang)) return const [];
  final own = deviceLanguages();
  final tag = own.firstWhere((x) => x.split('-').first == s.lang, orElse: () => _spoken(s.lang, countryOf(s)));
  return {tag, s.lang, ...own, 'en'}.take(6).toList();
}

/// „de” w Austrii → de-AT; gdy w tym kraju mówi się inaczej, sam język.
String _spoken(String l, String c) => const {
      'en': {'US', 'GB', 'AU', 'CA', 'IE', 'NZ', 'ZA', 'IN', 'SG'},
      'de': {'DE', 'AT', 'CH', 'LI', 'LU'},
      'fr': {'FR', 'BE', 'CH', 'CA', 'LU'},
      'es': {'ES', 'MX', 'AR', 'CL', 'CO'},
      'it': {'IT', 'CH'},
      'nl': {'NL', 'BE'},
      'pt': {'PT', 'BR'},
    }[l]?.contains(c) ??
        false
    ? '$l-$c'
    : l;

Future<void> applyLanguage(LunaState s) => LunaSystem.setLanguages(pageLanguages(s));

/// Do dwóch miejsc po przecinku (około kilometra): tyle wystarcza pogodzie.
double _rough(num x) => (x * 100).round() / 100;

/// Położenie telefonu. „busy” – trwa ustalanie; wynik: ok, denied, off albo failed.
class Place {
  Place._();
  static final busy = ValueNotifier<bool>(false);
  static DateTime? _at;

  /// Pyta telefon o zgodę (system pokazuje swoje okno tylko raz) i zapisuje miejsce.
  static Future<String> locate(LunaState s) async {
    if (busy.value) return 'busy';
    busy.value = true;
    try {
      final r = await LunaSystem.locate(languageOf(s));
      final e = r?['error'] as String?;
      if (r == null || e != null || r['lat'] is! num || r['lon'] is! num) return e ?? 'failed';
      _at = DateTime.now();
      s.setPlace({
        'name': '${r['name'] ?? ''}'.isEmpty ? 'Twoja lokalizacja' : r['name'],
        'admin': r['admin'] ?? '',
        'country': '${r['country'] ?? ''}'.toUpperCase(),
        'lat': _rough(r['lat'] as num),
        'lon': _rough(r['lon'] as num),
      });
      if (s.cityAuto) Weather.instance.refresh(s);
      return 'ok';
    } finally {
      busy.value = false;
    }
  }

  /// Po otwarciu Luny i po powrocie do niej: odświeża miejsce, najwyżej raz na pół godziny.
  static Future<void> refresh(LunaState s) async {
    if (!s.geoOn || (_at != null && DateTime.now().difference(_at!) < const Duration(minutes: 30))) return;
    await locate(s);
  }

  /// Raz, przy pierwszym otwarciu przeglądarki: okno systemu z pytaniem o lokalizację.
  static Future<void> askOnce(LunaState s) async {
    if (s.geoAsked) return refresh(s);
    s.geoAsked = true;
    s.changed();
    await turnOn(s);
  }

  static Future<String> turnOn(LunaState s) async {
    s.geoAsked = true;
    s.geoOn = true;
    final r = await locate(s);
    if (r == 'denied') s.geoOn = false;
    s.changed();
    return r;
  }

  static void turnOff(LunaState s) {
    s.geoOn = false;
    s.place = {};
    s.changed();
  }
}
