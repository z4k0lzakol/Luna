// Ustawienia nowszych funkcji – te same w każdej wersji na telefon.
part of 'settings.dart';

Opt _plusOpt(String k, String group, {String words = ''}) {
  final f = plusFeatures[k]!;
  return Opt(f.$1, (_) => _toggle(f.$1, f.$2, Plus.i.on(k), (v) => Plus.i.setOn(k, v)), words: '${f.$2} $words', group: group);
}

List<Opt> plusLook() {
  const g = 'Ekran główny i strony';
  final x = Plus.i, n = x.night;
  return [
    _plusOpt('your_night', g, words: 'księżyc urodziny plakat faza'),
    if (n != null)
      Opt('Księżyc z wybranej nocy', words: 'twoja noc usuń tło', group: g,
          (_) => _row('Księżyc z wybranej nocy', '${n.text}. Dotknij, aby wrócić do zwykłego ekranu.', () {
                x.homeNight = '';
                x.changed();
              }, icon: Icons.close)),
    _plusOpt('live_tiles', g, words: 'kafelek przypnij kawałek strony widget'),
  ];
}

List<Opt> plusPrivacy(String group) {
  final x = Plus.i;
  return [
    _plusOpt('consent', group, words: 'cookies zgoda rodo okienko'),
    if (x.on('consent') && x.consentOff.isNotEmpty)
      Opt('Strony, które pytają same', words: 'ciasteczka wyjątki', group: group,
          (_) => _row('Strony, które pytają same', '${x.consentOff.join(', ')}. Dotknij, aby usunąć te wyjątki.', () {
                x.consentOff.clear();
                x.changed();
              }, icon: Icons.delete_outline)),
    _plusOpt('curtain', group, words: 'udostępnianie nagrywanie ekranu spotkanie ukryj karty'),
  ];
}

List<Opt> plusSearch() {
  final x = Plus.i, n = x.reads.list.length;
  return [
    _plusOpt('recall', 'Przeczytane strony', words: 'gdzie ja to czytałem historia tekst'),
    if (n > 0)
      Opt('Zapamiętany tekst', words: 'przeczytane strony usuń wyczyść', group: 'Przeczytane strony',
          (c) => _row('Zapamiętany tekst', 'Strony: $n, razem ${x.reads.bytes < 104858 ? 'mniej niż 0,1' : (x.reads.bytes / 1048576).toStringAsFixed(1).replaceAll('.', ',')} MB. Dotknij, aby usunąć.', icon: Icons.delete_outline, () async {
                final ok = await showDialog<bool>(
                    context: c,
                    builder: (ctx) => AlertDialog(
                            backgroundColor: C.sheet,
                            title: const Text('Usunąć zapamiętany tekst?'),
                            content: const Text('Luna zapomni treść przeczytanych stron. Historia zostanie bez zmian.', style: TextStyle(height: 1.45)),
                            actions: [
                              TextButton(onPressed: () => Navigator.pop(ctx, false), child: const Text('Anuluj')),
                              TextButton(onPressed: () => Navigator.pop(ctx, true), child: const Text('Usuń')),
                            ]));
                if (ok != true) return;
                await x.reads.clear();
                x.changed();
              })),
  ];
}
