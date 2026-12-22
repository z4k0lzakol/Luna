//! Scenariusze tests/test_keychain.py na wersji Rust: prawdziwe strony (127.0.0.1), mysz i klawiatura, pytania na pasku, sejf.
//!     karty pek CZĘŚĆ            – karta | ramka | adres | formularz | nigdy | prywatny | pek
//!     karty pek-los DANE WYNIK   – losowe komunikaty stron (tests/pek_los.py porównuje z luna.py)
use super::*;
use luna_dialogs::KeychainDialog;
use luna_secure::{Vault, card_date, card_ok, saved, set_vault, vault};
use std::io::{Read, Write};

thread_local! { static ILE: Cell<(i64, i64)> = const { Cell::new((0, 0)) }; }
fn check(name: &str, ok: bool, detail: impl Fn() -> String) { ILE.with(|i| { let (n, z) = i.get(); i.set((n + 1, z + !ok as i64)); }); if ok { println!("ok   {name}"); } else { println!("FAIL {name}: {}", detail().replace(CARD, "[NUMER KARTY]")); } }
const CARD: &str = "4111111111111111";
fn page(p: &str, port: u16) -> String {
    let head = "<!doctype html><html lang=pl><head><meta charset=utf-8><title>t</title></head><body>"; let f = |x: &str| format!("{head}<form onsubmit='event.preventDefault()'>{x}</form></body></html>");
    match p {
        "/card" => f(r#"<input id=num autocomplete=cc-number><input id=exp autocomplete=cc-exp placeholder="MM/RR"><input id=cvc autocomplete=cc-csc><input id=nm autocomplete=cc-name><button id=b>Zapłać</button>"#),
        "/split" => f("<label for=num>Numer karty</label><input id=num><select id=m name=expMonth><option>--</option><option value=1>01</option><option value=4>04</option></select><select id=y name=expYear><option>--</option><option value=29>2029</option><option value=31>2031</option></select><input id=cvc name=cvv><button id=b>OK</button>"),
        "/addr" => f(r#"<input id=a1 autocomplete=name><input id=a2 autocomplete="shipping street-address"><input id=a3 autocomplete=postal-code><input id=a4 name=miasto><input id=a5 type=email name=email><button id=b>Dalej</button>"#),
        "/form" => f("<label for=f1>Nazwa klubu</label><input id=f1 name=klub><label for=f2>Numer legitymacji</label><input id=f2 name=legit><input id=f3 name=pin placeholder=PIN><input id=f4 name=sms autocomplete=one-time-code><button id=b>Wyślij</button>"),
        "/prefilled" => f("<input name=a value=jeden><input name=c value=dwa><button id=b>OK</button>"),
        "/reg" => f("<input id=u name=email type=email><input id=a2 autocomplete=street-address><input id=a4 name=city><input id=p type=password><button id=b>Załóż konto</button>"),
        "/fake" => head.to_owned() + r#"<script>for(const p of ['form:','__luna_:form:'])console.log(p+JSON.stringify({k:'card',number:'42424242'.repeat(2),month:'05',year:'30'}))</script></body></html>"#,
        "/frame" => format!("{head}<p>Płatność</p><iframe id=fr width=600 height=120 src='http://bank.localhost:{port}/card'></iframe><iframe style='width:1px;height:1px' src='http://zly.localhost:{port}/card'></iframe></body></html>"),
        _ => head.into(),
    }
}
fn serve() -> u16 {
    let s = std::net::TcpListener::bind("127.0.0.1:0").unwrap(); let port = s.local_addr().unwrap().port();
    std::thread::spawn(move || for c in s.incoming().flatten() { std::thread::spawn(move || {
        let mut c = c; let mut b = [0; 8192]; let n = c.read(&mut b).unwrap_or(0); let r = String::from_utf8_lossy(&b[..n]).into_owned(); let p = page(r.split(' ').nth(1).unwrap_or("").split('?').next().unwrap_or(""), port);
        let _ = write!(c, "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{p}", p.len());
    }); }); port
}
#[derive(Clone)] struct T { o: Okno, n: NoticeBar, port: u16 }
fn until(ms: u64, f: impl Fn() -> bool) -> bool { poki(ms, || !f()); f() }
fn target(v: &WebView) -> QWidget { let f = v.w.focusProxy(); if f.is_null() { *v.w } else { f } }
fn click_at(v: &WebView, x: i64, y: i64) { klik(&target(v), x, y, 1); wait(200); }
fn tap(v: &WebView, id: &str) { let p = js(v, &format!("(function(){{var r=document.getElementById('{id}').getBoundingClientRect();return JSON.stringify([r.x+12,r.y+9])}})()")); let p = V::parse(&p.s()).unwrap_or_default(); click_at(v, p.at(0).f() as i64, p.at(1).f() as i64); }
fn put(v: &WebView, id: &str, s: &str) {
    tap(v, id); let f = target(v); for c in s.chars() { for t in [6, 7] { let k = QKeyEvent::new_Type_i_KeyboardModifier_s(t, c.to_ascii_uppercase() as i64, 0, &c.to_string()); testy::send(&f, k.0); k.delete(); } } wait(120);
}
fn vals(v: &WebView, ids: &[&str]) -> Vec<String> { ids.iter().map(|i| js(v, &format!("document.getElementById('{i}').value")).s()).collect() }
impl T {
    fn new(store: &Store, port: u16, private: bool) -> T { let o = Okno::new(store, 1100, 800); o.prywatne.set(private); let n = NoticeBar::new(); n.w.setParent(o.w); set_attr(&o.w, "notice", n.clone()); o.w.show(); o.w.activateWindow(); wait(200); T { o, n, port } }
    fn tab(&self, host: &str, path: &str) -> WebView {
        self.n.w.hide(); self.n.queue.borrow_mut().clear(); let t = self.o.new_tab(NewTab { activate: true, ..NewTab::default() }); t.go(&format!("http://{host}.localhost:{}{path}", self.port));
        let v = t.web().unwrap(); let ok = until(15000, || js(&v, "document.readyState+location.pathname") == *format!("complete{path}")); if !ok { check("strona wczytana", false, || format!("{host}{path}")); } wait(400); v
    }
    fn text(&self) -> String { self.n.text.text() }
    fn btn(&self, s: &str) -> Option<QPushButton> { (0..self.n.btns.count()).map(|i| QPushButton(self.n.btns.itemAt(i).widget().0)).find(|b| b.text().starts_with(s)) }
    fn asked(&self, s: &str) -> bool { until(2500, || self.n.asking() && self.text().contains(s)) }
    fn ask(&self, name: &str, s: &str) { check(name, self.asked(s), || self.text()); }
    fn press(&self, s: &str) { match self.btn(s) { Some(b) => b.click(), None => check(&format!("przycisk {s}"), false, || self.text()) } wait(350); }
    fn quiet(&self, name: &str) { wait(500); check(name, !self.n.asking(), || self.text()); }
}
fn eq<A: PartialEq<B> + std::fmt::Debug, B: std::fmt::Debug>(name: &str, a: A, b: B) { check(name, a == b, || format!("{a:?} zamiast {b:?}")); }
fn data() -> Dict { vault().unwrap().data() }
fn rec(d: &Dict, k: &[&str]) -> Vec<String> { k.iter().map(|k| d.get(k).s()).collect() }
fn card() -> Dict { dict! {"number" => CARD, "month" => "04", "year" => "2029", "name" => "Jan Testowy", "ts" => 5} }

pub fn main(app: QApplication, part: &str) {
    app.setStyleSheet(&full_style()); std::thread::spawn(|| { std::thread::sleep(Duration::from_secs(100)); println!("FAIL WATCHDOG"); std::process::exit(3); });
    home_hooks(|h| *h.http.borrow_mut() = Some(Rc::new(|_, _| true))); let store = Store::new(); let v = Vault::new(); set_vault(Some(v.clone())); let t = T::new(&store, serve(), false);
    match part {
        "karta" => {
            check("Luhn", card_ok(CARD) && !card_ok("4111111111111112") && !card_ok("") && !card_ok("4111 1111"), String::new); eq("data karty", card_date(&"4".into(), &"29".into()), ("04".to_owned(), "2029".to_owned()));
            let w = t.tab("sklep", "/card"); put(&w, "num", "4111 1111 1111 1111"); put(&w, "exp", "04/29"); put(&w, "cvc", "987"); put(&w, "nm", "Jan Testowy"); tap(&w, "b");
            t.ask("pyta o zapis karty", "Zapisać kartę Visa •••• 1111?"); t.press("Zapisz"); let c = saved("cards").at(0).d(); eq("karta zapisana", rec(&c, &["number", "month", "year", "name"]), [CARD, "04", "2029", "Jan Testowy"]);
            check("informacja po zapisie", t.text() == "Karta zapisana – zaszyfrowana na tym komputerze, bez kodu CVC.", || t.text());
            c.set("ts", 0); check("CVC nigdzie nie zapisany", !V::from(data()).dumps(None).contains("987"), String::new); let raw = std::fs::read(data_file(".luna_hasla.bin")).unwrap_or_default(); check("plik sejfu zaszyfrowany", !raw.is_empty() && !raw.windows(16).any(|x| x == CARD.as_bytes()), String::new);
            tap(&w, "b"); t.quiet("ta sama karta – bez pytania"); put(&w, "nm", "X"); tap(&w, "b"); t.ask("zmiana danych karty", "Zaktualizować kartę Visa •••• 1111?"); t.press("Nie teraz"); eq("nadal jedna karta", (saved("cards").len(), saved("cards").at(0).get("name").s()), (1, "Jan Testowy".to_owned()));
            let w = t.tab("inny", "/card"); tap(&w, "num"); t.ask("proponuje kartę", "Wypełnić dane karty na inny.localhost? Kod CVC wpisz samodzielnie."); eq("nic nie wpisane przed zgodą", vals(&w, &["num"]), [""]); t.press("Visa"); eq("karta wypełniona bez CVC", vals(&w, &["num", "exp", "cvc", "nm"]), [CARD, "04/29", "", "Jan Testowy"]);
            let w = t.tab("inny2", "/split"); tap(&w, "num"); t.asked("Wypełnić dane karty"); t.press("Visa"); eq("miesiąc i rok z list", vals(&w, &["num", "m", "y", "cvc"]), [CARD, "4", "29", ""]);
            // karta przeszła na inną stronę, zanim użytkownik się zgodził
            let w = t.tab("przed", "/card"); tap(&w, "num"); t.asked("Wypełnić dane karty na przed"); owner_tab(&w).unwrap().go(&format!("http://po.localhost:{}/card", t.port)); until(8000, || js(&w, "document.readyState+location.hostname") == *"completepo.localhost"); wait(300); t.press("Visa"); eq("inna strona nie dostaje karty", vals(&w, &["num"]), [""]);
            t.tab("oszust", "/fake"); t.quiet("strona nie podszyje się pod komunikat Luny");
        }
        "ramka" => {
            saved("cards").push(card()); let w = t.tab("sklep2", "/frame"); let hosts = || luna_page::frames(&w.w.page()).iter().map(|f| f.url().host()).collect::<Vec<_>>(); until(8000, || hosts().iter().filter(|h| !h.is_empty()).count() == 3); wait(500); eq("ramki strony", hosts().len(), 3);
            let p = V::parse(&js(&w, "(function(){var r=document.getElementById('fr').getBoundingClientRect();return JSON.stringify([r.x,r.y])})()").s()).unwrap_or_default(); click_at(&w, p.at(0).f() as i64 + 40, p.at(1).f() as i64 + 22);
            t.ask("proponuje kartę w ramce", "Wypełnić dane karty"); t.press("Visa"); let got: Rc<RefCell<Vec<(String, String)>>> = Rc::default();
            for f in &luna_page::frames(&w.w.page())[1..] { let (g, h) = (got.clone(), f.url().host()); f.runJavaScript_s_i_cb("['num','exp','cvc'].map(i=>document.getElementById(i).value).join()", 0, move |r| g.borrow_mut().push((h.clone(), V::from(r).s()))); }
            until(4000, || got.borrow().len() == 2); let mut g = got.take(); g.sort(); eq("tylko ramka, w którą wszedł użytkownik; bez CVC", g, vec![("bank.localhost".to_owned(), format!("{CARD},04/29,")), ("zly.localhost".to_owned(), ",,".to_owned())]);
        }
        "adres" => {
            let w = t.tab("dostawa", "/addr"); for (i, s) in [("a1", "Anna Maria Nowak"), ("a2", "Polna 1/2"), ("a3", "00-001"), ("a4", "Warszawa"), ("a5", "a@example.org")] { put(&w, i, s); }
            tap(&w, "b"); t.ask("pyta o zapis adresu", "Zapisać adres Polna 1/2, Warszawa?"); t.press("Zapisz"); let a = luna_page::addresses().at(0).d();
            eq("adres zapisany", rec(&a, &["first", "last", "street", "postal", "city", "email"]), ["Anna Maria", "Nowak", "Polna 1/2", "00-001", "Warszawa", "a@example.org"]);
            let w = t.tab("dostawa2", "/addr"); let got = Rc::new(RefCell::new(V::Null)); let g = got.clone(); luna_page::fill_address(&w, &a, move |r| *g.borrow_mut() = r); until(3000, || got.borrow().truthy()); eq("adres wypełniony", vals(&w, &["a1", "a2", "a4"]), ["Anna Maria Nowak", "Polna 1/2", "Warszawa"]);
        }
        "formularz" => {
            let w = t.tab("klub", "/form"); for (i, s) in [("f1", "Orzel"), ("f2", "A-77"), ("f3", "4321"), ("f4", "998877")] { put(&w, i, s); } tap(&w, "b"); t.ask("pyta o zapis formularza", "Zapisać dane formularza ze strony klub.localhost?"); t.press("Zapisz");
            let f: Vec<_> = saved("forms").at(0).get("fields").l().iter().map(|x| rec(&x.d(), &["n", "l", "v"])).collect(); eq("bez PIN-u i kodu SMS", f, [["klub", "Nazwa klubu", "Orzel"], ["legit", "Numer legitymacji", "A-77"]]);
            let w = t.tab("klub", "/form"); tap(&w, "f1"); t.ask("proponuje formularz", "Wypełnić ten formularz zapisanymi danymi?"); t.press("Wypełnij"); eq("formularz wypełniony", vals(&w, &["f1", "f2", "f3"]), ["Orzel", "A-77", ""]);
            let w = t.tab("obcy", "/form"); tap(&w, "f1"); t.quiet("inna strona nie dostaje propozycji"); let w = t.tab("wzor", "/prefilled"); tap(&w, "b"); t.quiet("danych wpisanych przez stronę nie proponuje");
        }
        "nigdy" => {
            let w = t.tab("nigdy", "/form"); put(&w, "f1", "x1"); put(&w, "f2", "x2"); tap(&w, "b"); t.asked("Zapisać dane"); t.press("Nigdy"); tap(&w, "b"); t.quiet("„Nigdy” działa"); eq("zapisane „Nigdy”", data().get("never_fill").l().strs(), [format!("form http://nigdy.localhost:{}", t.port)]); eq("nic nie zapisano", saved("forms").len(), 0);
            let w = t.tab("konto", "/reg"); for (i, s) in [("u", "b@example.org"), ("a2", "Lesna 5"), ("a4", "Kielce"), ("p", "Haslo-testowe-1")] { put(&w, i, s); } tap(&w, "b");
            t.ask("najpierw hasło", "Zapisać hasło"); eq("adres czeka", t.n.queue.borrow().len(), 1); t.press("Zapisz"); t.ask("potem adres", "Zapisać adres Lesna 5, Kielce?"); t.press("Zapisz"); eq("oba zapisane", (v.logins(None).len(), luna_page::addresses().len()), (1, 1));
        }
        "prywatny" => {
            saved("cards").push(card()); v.save(); let lista = || ["cards", "addresses", "forms"].map(|k| V::from(data().get(k).l()).dumps(None)); let before = lista(); let p = T::new(&store, t.port, true);
            let w = p.tab("priv", "/form"); check("profil prywatny", w.page.w.profile().isOffTheRecord(), String::new); put(&w, "f1", "tajne1"); put(&w, "f2", "tajne2"); tap(&w, "b"); p.quiet("okno prywatne nie zapisuje formularza");
            let w = p.tab("priv", "/card"); put(&w, "num", "4242424242424242"); put(&w, "exp", "05/30"); p.n.w.hide(); tap(&w, "b"); p.quiet("okno prywatne nie zapisuje karty"); let w = p.tab("priv", "/addr"); put(&w, "a2", "Tajna 1"); put(&w, "a4", "Tajno"); tap(&w, "b"); p.quiet("okno prywatne nie zapisuje adresu");
            eq("sejf bez zmian", lista(), before); let w = p.tab("priv2", "/card"); tap(&w, "num"); p.ask("w oknie prywatnym można wypełnić", "Wypełnić dane karty");
            store.set_feature("autofill", false); let w = t.tab("off", "/card"); tap(&w, "num"); t.quiet("wyłączone – bez propozycji"); put(&w, "num", "4242424242424242"); put(&w, "exp", "05/30"); tap(&w, "b"); t.quiet("wyłączone – bez pytania o zapis"); store.set_feature("autofill", true);
        }
        _ => {
            v.put("https://a.localhost", "ja", "tajne-haslo-1"); saved("cards").push(card()); saved("cards").push(dict! {"number" => "5555555555554444", "month" => "01", "year" => "2030"}); v.data().sublist("addresses").push(dict! {"street" => "Polna 1"}); saved("forms").push(dict! {"origin" => "https://k.localhost", "fields" => list![dict! {"n" => "a", "l" => "A", "v" => "1"}]}); v.save();
            // pytanie wisi na pasku, a użytkownik tymczasem usuwa inną kartę w pęku kluczy
            let w = t.tab("czeka", "/card"); let d = dict! {"k" => "card", "origin" => "https://sklep.localhost", "number" => "4242424242424242", "month" => "5", "year" => "30"}; on_form(&t.o, &t.n, &w, &d); t.ask("pytanie o drugą kartę", "Zapisać kartę Visa •••• 4242?");
            let k = KeychainDialog::new(t.o.w); k.w.show(); wait(150); let l = k.list; let txt = || (0..l.count()).map(|i| l.item(i).text()).collect::<Vec<_>>(); let row = |s: &str| l.item(txt().iter().position(|x| x == s).unwrap() as i64);
            eq("rodzaje na liście", txt().into_iter().filter(|x| x.contains('(')).collect::<Vec<_>>(), ["Hasła (1)", "Karty (2)", "Adresy (1)", "Formularze (1)"]); check("numer karty zakryty na liście", !txt().iter().any(|x| x.contains("4111")), String::new);
            let usun = || single_shot(200, || { let w = okno_dialogowe("Usuń z pęku kluczy"); check("pytanie przed usunięciem", !w.is_null() && press_button(&w, "Usuń"), String::new); }); row("Mastercard •••• 4444").setSelected(true); usun(); k.remove(); t.press("Zapisz");
            eq("karta z czekającego pytania nie ginie", saved("cards").iter().map(|c| c.get("number").s()).collect::<Vec<_>>(), [CARD, "4242424242424242"]);
            k.fill(); single_shot(200, || { let w = okno_dialogowe("Karta"); check("szczegóły karty", !w.is_null(), String::new); press_button(&w, "Kopiuj"); check("nazwa skopiowana zwyczajnie", QGuiApplication::clipboard().text().is_empty(), String::new); press_button(&w, "Anuluj"); }); QGuiApplication::clipboard().setText("x"); k.open(&row("Visa •••• 1111"));
            k.search.setText("polna"); eq("szukanie", l.count(), 2); k.search.clear(); for i in 0..l.count() { l.item(i).setSelected(true); } usun(); k.remove(); check("usuwanie wszystkiego", ["logins", "cards", "addresses", "forms"].iter().all(|x| !data().get(x).truthy()) && data().get("deleted").truthy(), String::new); eq("lista pusta", l.count(), 0); k.w.close();
            let again = Vault::new().data(); check("po ponownym wczytaniu też pusto", !again.get("cards").truthy() && !again.get("logins").truthy(), String::new);
        }
    }
    let (n, z) = ILE.with(|i| i.get()); println!("{part}: sprawdzeń {n}, błędów {z}"); exit_process(if z > 0 { 1 } else { 0 });
}
fn okno_dialogowe(tytul: &str) -> QWidget { QApplication::topLevelWidgets().into_iter().find(|w| w.isVisible() && w.inherits("QDialog") && w.property("windowTitle").as_str() == Some(tytul)).unwrap_or(QWidget::null()) }

/// Losowe komunikaty: po każdym zapisuje pytanie, przyciski, kolejkę i sejf.
pub fn los(app: QApplication, input: &str, out: &str) {
    app.setStyleSheet(&full_style()); let v = Vault::new(); set_vault(Some(v)); let t = T::new(&Store::new(), 0, false); let tab = t.o.new_tab(NewTab { activate: true, ..NewTab::default() }); tab.go("about:blank"); wait(300); let w = tab.web().unwrap(); let r = List::new();
    for s in json_loads(&std::fs::read_to_string(input).unwrap()).unwrap().l().iter() {
        t.o.prywatne.set(s.get("prywatne").truthy()); on_form(&t.o, &t.n, &w, &s.get("d").d()); let b: List = if t.n.w.isVisible() { (0..t.n.btns.count()).map(|i| V::from(QPushButton(t.n.btns.itemAt(i).widget().0).text())).collect() } else { List::new() };
        let q: List = t.n.queue.borrow().iter().map(|q| V::from(list![&q.0[..], &q.2[..]])).collect(); let x = list![t.n.w.isVisible(), t.text(), b, q]; let a = s.get("klik").s(); if t.n.asking() && let Some(b) = t.btn(&a).filter(|_| !a.is_empty()) { b.click(); } pump(); x.push(t.text()); x.push(V::from(data()).deep()); r.push(x);
    }
    std::fs::write(out, V::from(r).dumps(None)).unwrap(); println!("rust: gotowe"); exit_process(0);
}
