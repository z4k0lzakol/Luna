//! Ochrona logowania: domeny udające znane serwisy (literówki, podmienione litery, znak z innego alfabetu, marka w subdomenie
//! cudzej domeny). Znane = zapisane w sejfie haseł + popularne serwisy w Polsce i na świecie.
use luna_base::txt;
use luna_core::qt::QUrl;
use std::{cell::OnceCell, collections::{BTreeSet, HashMap, HashSet}};
use unicode_normalization::{UnicodeNormalization, char::canonical_combining_class};

/// Przybliżona domena główna: sklep.allegro.pl → allegro.pl, news.bbc.co.uk → bbc.co.uk.
pub fn base_domain(host: &str) -> String {
    let h = host.to_lowercase(); let p: Vec<&str> = h.trim_matches('.').split('.').collect(); let n = p.len();
    let k = if n >= 3 && ["co", "com", "org", "net", "gov", "edu", "ac", "gob"].contains(&p[n - 2]) { 3 } else { 2 }; p[n.saturating_sub(k)..].join(".")
}
struct Words { confusable: HashMap<char, String>, phish: HashSet<String> }
fn words<T>(f: impl FnOnce(&Words) -> T) -> T {
    thread_local! { static W: OnceCell<Words> = const { OnceCell::new() }; }
    W.with(|w| f(w.get_or_init(|| Words { confusable: txt::_CONFUSABLE().d().items().into_iter().filter_map(|(k, v)| Some((char::from_u32(k.parse().ok()?)?, v.s()))).collect(), phish: txt::_PHISH_WORDS().l().strs().into_iter().collect() })))
}
fn norm_label(s: &str) -> String {
    let t: String = words(|w| s.chars().map(|c| w.confusable.get(&c).cloned().unwrap_or_else(|| c.to_string())).collect());
    let mut t: String = t.nfkd().filter(|c| canonical_combining_class(*c) == 0).collect();
    for (a, b) in [("rn", "m"), ("vv", "w"), ("0", "o"), ("1", "l"), ("3", "e"), ("5", "s"), ("-", "")] { t = t.replace(a, b); }
    t
}
/// Odległość edycyjna ≤ 1 (zamiana, wstawienie, usunięcie jednego znaku albo przestawienie sąsiednich).
fn lev1(a: &str, b: &str) -> bool {
    let (mut a, mut b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect()); if a == b { return true; }
    if a.len().abs_diff(b.len()) > 1 { return false; }
    if a.len() == b.len() { let d: Vec<usize> = (0..a.len()).filter(|i| a[*i] != b[*i]).collect(); return d.len() == 1 || (d.len() == 2 && d[1] == d[0] + 1 && a[d[0]] == b[d[1]] && a[d[1]] == b[d[0]]); }
    if a.len() > b.len() { std::mem::swap(&mut a, &mut b); }
    (0..b.len()).any(|i| b[..i] == a[..i] && b[i + 1..] == a[i..])
}
/// xn--… → znaki narodowe; niepoprawny zapis zostaje bez zmian.
fn to_unicode(h: &str) -> String {
    if !h.contains("xn--") || !h.is_ascii() { return h.into(); }
    h.split('.').map(|l| match l.strip_prefix("xn--") { Some(p) => idna::punycode::decode_to_string(p), None => Some(l.into()) }).collect::<Option<Vec<_>>>().map_or_else(|| h.into(), |v| v.join("."))
}
/// Znana domena, pod którą host się podszywa, albo "" (host bezpieczny lub sam jest znaną domeną).
pub fn lookalike(host: &str, known: &BTreeSet<String>) -> String {
    let h = host.to_lowercase(); let host = h.trim_matches('.'); let uni = to_unicode(host); let reg = base_domain(&uni);
    if known.contains(&reg) || known.iter().any(|k| host == k || host.strip_suffix(k.as_str()).is_some_and(|r| r.ends_with('.'))) { return String::new(); }
    let (label, tld) = reg.split_once('.').unwrap_or((&reg, "")); let nl = norm_label(label); let parts: Vec<&str> = label.split('-').collect(); let phish = words(|w| parts.iter().any(|p| w.phish.contains(*p)));
    for k in known {
        let (kl, ktld) = k.split_once('.').unwrap_or((k, "")); let n = kl.chars().count(); if n < 4 { continue; }
        if !uni.is_ascii() && tld == ktld && nl == norm_label(kl) { return k.clone(); }   // znak z innego alfabetu (homograf)
        if label == kl { continue; }   // ta sama marka pod inną końcówką (amazon.com.br) – bywa prawdziwa
        // marka w cudzej domenie: mbank.pl.zly.com, login-mbank.pl
        if format!(".{uni}.").contains(&format!(".{k}.")) || uni.contains(&format!("{k}-")) || (parts.contains(&kl) && tld == ktld && phish) { return k.clone(); }
        // literówka / podmienione znaki w tej samej końcówce domeny (inna końcówka, np. github.io, bywa prawdziwa)
        if n >= 5 && tld == ktld && lev1(&nl, &norm_label(kl)) { return k.clone(); }
    }
    String::new()
}
/// Domeny logowania: popularne serwisy i strony z sejfu haseł.
pub fn known_login_domains() -> BTreeSet<String> {
    let mut s: BTreeSet<String> = txt::LOGIN_DOMAINS().l().strs().into_iter().collect();
    if let Some(v) = crate::vault::vault() { s.extend(v.logins(None).iter().map(|x| base_domain(&QUrl::new_s(x.get("origin").s().as_str()).host()))); }
    s.remove(""); s
}
