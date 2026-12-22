use crate::*;

#[test] fn wstawianie_do_skryptu() {
    assert_eq!(js_fmt("f(%s, '%s')%%", &["\"a%s\"", "b"]), "f(\"a%s\", 'b')%"); assert_eq!(js_str("</script>\u{2028}\"\n"), r#""</script>\u2028\"\n""#);
}
#[test] fn pochodzenie_bez_listy_domen() {   // bez Shield: tylko ten sam host
    assert!(same_site("https://a.pl/x", "https://a.pl/y")); assert!(!same_site("https://a.pl", "https://b.a.pl")); assert!(!same_site("https://a.pl.zla.test", "https://a.pl")); assert!(!same_site("", ""));
    assert_ne!(origin_of("http://a.pl"), origin_of("https://a.pl")); assert_ne!(origin_of("http://a.pl:81"), origin_of("http://a.pl"));
}
#[test] fn klucz_konsoli_losowy() { assert!(PW_KEY.len() >= 16); assert_eq!(with_key("x%K%").contains(PW_KEY.as_str()), with_key("x%K%") != "x%K%"); }
#[test] fn czyszczenie_adresu() { assert_eq!(clean_url("https://a.pl/x?utm_source=1&id=2&fbclid=3#k"), "https://a.pl/x?id=2#k"); }
