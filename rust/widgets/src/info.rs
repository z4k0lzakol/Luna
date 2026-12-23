//! Widgety informacyjne: seria, zegar, pogoda, rynki, waluty, RSS, paczki, ping, system.
use crate::{basic::{self, *}, feed::parse_feed, fmt::*, hooks::*, kit::{now, *}, place::WeatherPlaceDialog, sysinfo::read_system};
use luna_base::*;
use luna_core::{qt::*, *};
use luna_ui::*;
use regex::Regex;
use std::{cell::{Cell, RefCell}, rc::Rc, sync::LazyLock};
use Qt::AlignmentFlag as Al;

// ---------------------------------------------------------------- seria i zegar
pub struct StreakWidget { f: W<WidgetFrame>, num: QLabel, unit: QLabel, best: QLabel, strip: QWidget, map: QWidget, vals: [QLabel; 4], t: QTimer, sub: Cell<u64> }
impl StreakWidget {
    pub fn new(f: &WidgetFrame) -> Rc<Self> {
        let l = f.lay; let row = hbox(8); let num = lbl("0", "bignum"); let unit = lbl("dni z rzędu", "muted2");
        row.addWidget(num); row.addWidget_Widget_i_AlignmentFlag(unit, 0, Al::AlignBottom); row.addStretch(); l.addLayout(row);
        let best = lbl("", "muted"); l.addWidget(best); l.addSpacing(4); let strip = week_strip(&f.store); l.addWidget(strip); l.addSpacing(4);
        l.addWidget(basic::section("Aktywność")); let map = heatmap(&f.store); l.addWidget_Widget_i_AlignmentFlag(map, 0, Al::AlignHCenter); l.addSpacing(4); l.addWidget(sep());
        let vals = ["Ten tydzień", "Ten miesiąc", "Dni aktywne łącznie", "Wszystkie aktywności"].map(|t| stat_row(&l, t)); let t = timer(&f.w, true);
        let me = Rc::new(StreakWidget { f: f.weak(), num, unit, best, strip, map, vals, t, sub: Cell::new(0) }); t.on_timeout(wk!(me, | | me.refresh())); me
    }
    pub fn refresh(&self) {
        let Some(f) = self.f.up() else { return }; let (cur, best) = f.store.streak(); let st = f.store.stats(); let m = st.get("month").i();
        self.num.setText(&cur.to_string()); self.unit.setText(&format!("{} z rzędu", dni(cur))); self.best.setText(&format!("Najdłuższa seria: {best} {}", dni(best)));
        for (v, t) in self.vals.iter().zip([format!("{} z 7 dni", st.get("week").i()), format!("{m} {}", dni(m)), st.get("total").text(), st.get("acts").text()]) { v.setText(&t); }
        self.strip.update(); self.map.update();
    }
}
impl Widget for StreakWidget {
    fn start(&self) { if let Some(f) = self.f.up() { let t = self.t; self.sub.set(f.store.changed.connect(f.w, move |_| t.start_i(250))); } self.refresh(); }   // zdarzeń „changed” bywa dużo – jedno odświeżenie na serię
    fn stop(&self) { if let Some(f) = self.f.up() { f.store.changed.disconnect(self.sub.get()); } }
    fn refresh_now(&self) { self.refresh(); }
    any!();
}

pub struct ClockWidget { time: QLabel, date: QLabel, timer: QTimer }
impl ClockWidget {
    pub fn new(f: &WidgetFrame) -> Rc<Self> {
        let time = lbl("", "clock"); time.setTextFormat(Qt::TextFormat::RichText); let date = lbl_wrap("", "muted2"); f.lay.addWidget(time); f.lay.addWidget(date);
        let t = timer(&f.w, false); let me = Rc::new(ClockWidget { time, date, timer: t }); t.on_timeout(wk!(me, | | me.tick())); me
    }
    pub fn tick(&self) {
        let n = current(); self.time.setText(&format!("{}<span style='color:#6b6b6b'>:{}</span>", n.toString_s("HH:mm"), n.toString_s("ss"))); self.date.setText(&upper_first(&pl_date(&n, "dddd, d MMMM yyyy")));
    }
}
impl Widget for ClockWidget { fn start(&self) { self.tick(); self.timer.start_i(1000); } fn stop(&self) { self.timer.stop(); } any!(); }

// ---------------------------------------------------------------- pogoda
pub struct WeatherWidget { f: W<WidgetFrame>, pub city: QLabel, icon: QLabel, temp: QLabel, pub desc: QLabel, det: [QLabel; 4], fc: Vec<[QLabel; 3]>, days: QLabel, timer: QTimer, sub: Cell<u64> }
impl WeatherWidget {
    pub fn new(f: &WidgetFrame) -> Rc<Self> {
        let l = f.lay; let city = lbl("Pogoda", "h3"); l.addWidget(city); hand(&city); city.setToolTip("Zmień lokalizację pogody");
        let row = hbox(10); let icon = QLabel::new(); icon.setFixedSize_i_i(60, 60); let c = vbox(0); let temp = lbl("…", "temp"); let desc = lbl_wrap("", "muted2");
        c.addWidget(temp); c.addWidget(desc); row.addWidget(icon); row.addLayout_Layout_i(c, 1); l.addLayout(row);
        let det = ["Odczuwalna", "Wiatr", "Wilgotność", "Min / max"].map(|t| stat_row(&l, t)); l.addSpacing(4); let days = basic::section("Kolejne dni"); l.addWidget(days);
        let fc = (0..5).map(|_| {
            let h = hbox(8); let d = lbl("", "muted2"); d.setFixedWidth(48); let ic = QLabel::new(); ic.setFixedSize_i_i(24, 24); let r = lbl("", "h3");
            h.addWidget(d); h.addWidget(ic); h.addStretch(); h.addWidget(r); l.addLayout(h); [d, ic, r]
        }).collect();
        l.addWidget(lbl_wrap("Dane pogodowe: Open-Meteo.com (CC BY 4.0)", "muted"));   // wymagane podanie źródła
        let t = timer(&f.w, false); let s = f.store.clone(); t.on_timeout(move || s.fetch_weather());
        let me = Rc::new(WeatherWidget { f: f.weak(), city, icon, temp, desc, det, fc, days, timer: t, sub: Cell::new(0) });
        f.menu.addAction_s_cb("Lokalizacja: automatycznie lub ręcznie…", wk!(me, | | me.change_city())); f.menu.addAction_s_cb("Wykryj lokalizację automatycznie", wk!(me, | | me.auto_city()));
        f.menu.addAction_s_cb("Odśwież pogodę", wk!(me, | | me.refresh_now())); city.set_mousePressEvent(wk!(me, |_e| me.change_city())); me.render(); me
    }
    pub fn change_city(&self) { let Some(f) = self.f.up() else { return }; let d = WeatherPlaceDialog::new(f.w.window(), &f.store); if d.exec() { self.desc.setText("Szukam…"); } }
    pub fn auto_city(&self) { self.desc.setText("Szukam…"); if let Some(f) = self.f.up() { f.store.auto_city(); } }
    /// Pokazuje pogodę z magazynu danych. None – niepełne dane (zostaje to, co już ustawiono).
    pub fn render(&self) -> Option<()> {
        let w = self.f.up()?.store.weather(); let full = !w.is_empty() && !w.has("error"); self.icon.setVisible(full); self.days.setVisible(full); for l in self.fc.iter().flatten() { l.clear(); l.setVisible(full); } for v in &self.det { v.setText("–"); }
        if w.is_empty() { self.temp.setText("…"); self.desc.setText("Ładowanie pogody…"); return None; }
        if w.has("error") { self.temp.setText("–"); self.desc.setText(&w.get("error").s()); self.icon.clear(); return None; }
        let (text, mut kind) = wmo(&w.get("code")).unwrap_or(("Pogoda".into(), "cloud".into())); if kind == "sun" && !get_or(&w, "day", 1).truthy() { kind = "moon".into(); }
        self.icon.setPixmap(&fit(&weather_pixmap(&kind), 60, false)); let r = |k: &str| py_round(w.get(k).num()?);
        self.city.setText(&w.get("city").text()); self.temp.setText(&format!("{}°C", r("temp")?)); self.desc.setText(&text);
        self.det[0].setText(&format!("{}°C", r("feels")?)); self.det[1].setText(&format!("{} km/h", r("wind")?)); self.det[2].setText(&format!("{}%", r("hum")?)); self.det[3].setText(&format!("{}° / {}°", r("min")?, r("max")?));
        for ([d, ic, t], x) in self.fc.iter().zip(w.get("daily").l().iter()) {
            d.setText(["pon.", "wt.", "śr.", "czw.", "pt.", "sob.", "niedz."][weekday(from_iso(&x.at(0).s())?) as usize]);
            ic.setPixmap(&fit(&weather_pixmap(&wmo(&x.at(1)).map_or("cloud".into(), |k| k.1)), 24, false)); t.setText(&format!("{}° / {}°", py_round(x.at(2).num()?)?, py_round(x.at(3).num()?)?));
        }
        Some(())
    }
}
impl Widget for WeatherWidget {
    fn start(&self) {
        let Some(f) = self.f.up() else { return }; let wf = self.f.clone();
        self.sub.set(f.store.weather_changed.connect(f.w, move |_| with::<WeatherWidget>(&wf, |w| { w.render(); })));
        if f.store.weather().is_empty() || now() - f.store.weather_ts() > 600.0 { f.store.fetch_weather(); }
        self.render(); self.timer.start_i(15 * 60 * 1000);
    }
    fn stop(&self) { self.timer.stop(); if let Some(f) = self.f.up() { f.store.weather_changed.disconnect(self.sub.get()); } }
    fn refresh_now(&self) { self.desc.setText("Odświeżam…"); if let Some(f) = self.f.up() { f.store.fetch_weather(); } }
    any!();
}

// ---------------------------------------------------------------- finanse
#[derive(Clone)]
struct MarketRow { w: QWidget, price: QLabel, chg: QLabel, spark: Sparkline }
impl MarketRow {
    fn new(it: &V) -> MarketRow {
        let w = sub_widget("MarketRow", Nil); w.setObjectName(b"clear"); let h = QHBoxLayout::new_Widget(w); h.setContentsMargins(0, 3, 0, 3); h.setSpacing(8);
        let left = vbox(0); left.addWidget(lbl(&it.get("label").s(), "h3")); left.addWidget(lbl(&it.get("name").s(), "muted")); let spark = Sparkline::new(60, 26);
        let right = vbox(0); let price = al(lbl("…", "h3"), Al::AlignRight); let chg = al(lbl("", "muted"), Al::AlignRight); right.addWidget(price); right.addWidget(chg);
        h.addLayout_Layout_i(left, 1); h.addWidget(spark.w); h.addLayout(right); MarketRow { w, price, chg, spark }
    }
    fn set_data(&self, price: Option<f64>, chg: Option<f64>, spark: &[V], cur: &str) {
        self.price.setText(&money(price, cur)); let Some(c) = chg else { self.chg.setText(""); return }; let up = c >= 0.0;
        self.chg.setText(&format!("{}{}%", if up { '+' } else { '−' }, py_f(c.abs(), 2))); self.chg.setStyleSheet(&format!("color:{}; font-size:12px; background:transparent;", if up { "#3ddc84" } else { "#ff5c5c" }));
        self.spark.set_data(spark.iter().map(|v| v.num()), up);
    }
}
pub struct MarketsWidget { f: W<WidgetFrame>, rm: QMenu, rows_lay: QVBoxLayout, skel: Skeleton, note: QLabel, rows: RefCell<Vec<(String, String, MarketRow)>>, t_last: Cell<f64>, timer: QTimer }
impl MarketsWidget {
    pub fn new(f: &WidgetFrame) -> Rc<Self> {
        let rows_lay = vbox(0); f.lay.addLayout(rows_lay); let skel = Skeleton::new(3); f.lay.addWidget(skel.w); let note = lbl_wrap("Notowania: CoinGecko, Yahoo Finance.", "muted"); f.lay.addWidget(note);
        let add = [f.menu.addAction("Dodaj akcję…"), f.menu.addAction("Dodaj kryptowalutę…")]; let rm = f.menu.addMenu_s("Usuń z listy"); let t = timer(&f.w, false);
        let me = Rc::new(MarketsWidget { f: f.weak(), rm, rows_lay, skel, note, rows: RefCell::default(), t_last: Cell::new(0.0), timer: t });
        add[0].on_triggered(wk!(me, |_c| me.add("stock"))); add[1].on_triggered(wk!(me, |_c| me.add("crypto"))); t.on_timeout(wk!(me, | | me.fetch())); me.rebuild(); me
    }
    /// Lista użytkownika; pusta to jego wybór, nie powód do przywrócenia domyślnych.
    pub fn items(&self) -> Vec<V> { let w = self.f.up().map(|f| f.store.settings.get("watch")).unwrap_or_default(); if w.is_null() { txt::DEFAULT_WATCH() } else { w }.l().to_vec() }
    pub fn rebuild(&self) {
        empty(&self.rows_lay); let mut rows: Vec<(String, String, MarketRow)> = vec![]; let items = self.items();
        for it in &items { let r = MarketRow::new(it); self.rows_lay.addWidget(r.w); let (k, id) = (it.get("k").s(), it.get("id").s()); rows.retain(|x| x.0 != k || x.1 != id); rows.push((k, id, r)); }
        let old = self.rows.replace(rows); drop(old); self.rm.clear();
        for it in items { let wf = self.f.clone(); self.rm.addAction_s_cb(&it.get("label").s(), move || with::<MarketsWidget>(&wf, |m| { m.remove(&it); })); }
    }
    fn add(&self, kind: &str) {
        let Some(f) = self.f.up() else { return }; let stock = kind == "stock";
        if let Some(t) = get_text(&f.w, "Dodaj do listy", if stock { "Symbol giełdowy (np. AAPL, PKO.WA):" } else { "Id z CoinGecko (np. bitcoin, solana):" }, "") { self.add_symbol(kind, &t); }
    }
    /// Dodaje spółkę („stock”) albo kryptowalutę („crypto”).
    pub fn add_symbol(&self, kind: &str, t: &str) {
        let Some(f) = self.f.up() else { return }; let t = strip(t); if t.is_empty() { return; } let stock = kind == "stock"; let sym = if stock { t.to_uppercase() } else { t.to_lowercase() };
        let l: List = self.items().into_iter().collect(); l.push(dict! {"k" => kind, "id" => sym.as_str(), "label" => cut(&sym.to_uppercase(), 8), "name" => if stock { "Akcja" } else { "Krypto" }});
        f.store.settings.set("watch", l); f.store.save_soon(); self.rebuild(); self.fetch();
    }
    pub fn remove(&self, it: &V) { if let Some(f) = self.f.up() { f.store.settings.set("watch", self.items().into_iter().filter(|x| x != it).collect::<List>()); f.store.save_soon(); self.rebuild(); } }
    fn row(&self, k: &str, id: &str) -> Option<MarketRow> { self.rows.borrow().iter().find(|x| x.0 == k && x.1 == id).map(|x| x.2.clone()) }
    pub fn fetch(&self) {
        let Some(f) = self.f.up() else { return }; if !f.store.feature("markets") { return; }
        self.t_last.set(now()); self.skel.w.setVisible(true); let items = self.items(); let of = |k: &str| items.iter().filter(|i| i.get("k") == k).map(|i| i.get("id").s()).collect::<Vec<_>>(); let ids = of("crypto");
        let me = |g: fn(&MarketsWidget, &str, HttpReply), id: String| { let wf = self.f.clone(); move |r: HttpReply| with::<MarketsWidget>(&wf, |m| { g(m, &id, r) }) };
        if !ids.is_empty() { net(&f, &format!("https://api.coingecko.com/api/v3/coins/markets?vs_currency=usd&sparkline=true&price_change_percentage=24h&ids={}", ids.join(",")), false, me(|m, _, r| m.crypto(&r.json), String::new())); }
        for s in of("stock") { net(&f, &format!("https://query1.finance.yahoo.com/v8/finance/chart/{}?range=1d&interval=5m", quote(&s, "/")), false, me(|m, s, r| m.stock(s, &r.json), s)); }
    }
    fn crypto(&self, j: &V) {
        self.skel.w.hide(); let Some(l) = j.list() else { self.note.setText("Nie udało się pobrać kursów krypto."); return };
        for c in l.iter() { if let Some(r) = self.row("crypto", &c.get("id").s()) { let sp = c.get("sparkline_in_7d").get("price").l().to_vec(); r.set_data(c.get("current_price").num(), c.get("price_change_percentage_24h").num(), &sp[sp.len().saturating_sub(48)..], "$"); } }
    }
    fn stock(&self, sym: &str, j: &V) {
        self.skel.w.hide(); let Some(r) = self.row("stock", sym) else { return };
        let ok = (|| {
            let res = j.get("chart").get("result").at(0); let meta = res.get("meta").dict()?; let price = meta.get("regularMarketPrice").num()?; let prev = or(meta.get("chartPreviousClose"), meta.get("previousClose"));
            let q = res.get("indicators").get("quote").at(0).get("close").list()?; let closes: Vec<V> = q.iter().filter(|v| !v.is_null()).collect();
            let chg = if prev.truthy() { let p = prev.num()?; Some((price - p) / p * 100.0) } else { None };
            r.set_data(Some(price), chg, &closes, &txt::CUR_SYMBOLS().get(&get_or(&meta, "currency", "USD").s()).s()); Some(())
        })();
        if ok.is_none() { r.price.setText("–"); r.chg.setText("brak danych"); }
    }
}
impl Widget for MarketsWidget { fn start(&self) { if now() - self.t_last.get() > 45.0 { self.fetch(); } self.timer.start_i(60000); } fn stop(&self) { self.timer.stop(); } fn refresh_now(&self) { self.fetch(); } any!(); }

/// Wynik przeliczenia walut (tekst z kodem waluty); None – zła liczba albo brak kursu. `rates` – ile waluty za 1 EUR.
pub fn convert_money(amount: &str, rate_a: Option<f64>, rate_b: Option<f64>, b: &str) -> Option<String> {
    let amt = parse_float(&amount.replace(' ', "").replace(',', "."))?; let (ra, rb) = (rate_a?, rate_b?); if ra == 0.0 { return None; } let out = amt / ra * rb;
    let s = if b == "BTC" { let s = py_f(out, 8); s.trim_end_matches('0').trim_end_matches('.').to_owned() } else { py_group(out, 2) }; Some(format!("{s} {b}"))
}
pub struct CurrencyWidget { f: W<WidgetFrame>, pub amount: QLineEdit, pub a: QComboBox, pub b: QComboBox, pub res: QLabel, info: QLabel, rates: RefCell<Vec<(&'static str, f64)>>, t_last: Cell<f64> }
impl CurrencyWidget {
    pub fn new(f: &WidgetFrame) -> Rc<Self> {
        let l = f.lay; let amount = QLineEdit::new_s("100"); amount.setObjectName(b"glassin"); let row = hbox(6); let (a, b) = (shrinkable(QComboBox::new()), shrinkable(QComboBox::new()));
        for c in ["PLN", "USD", "EUR", "GBP", "BTC"] { a.addItem(c); b.addItem(c); } b.setCurrentIndex(1);
        let sw = tool("swap", 16, 28, "Zamień waluty"); row.addWidget_Widget_i(a, 1); row.addWidget(sw); row.addWidget_Widget_i(b, 1);
        let res = lbl("–", "temp"); selectable(&res); let info = lbl_wrap("", "muted"); l.addWidget(amount); l.addLayout(row); l.addWidget(res); l.addWidget(info);
        let me = Rc::new(CurrencyWidget { f: f.weak(), amount, a, b, res, info, rates: RefCell::default(), t_last: Cell::new(0.0) });
        amount.on_textChanged(wk!(me, |_t| me.calc())); a.on_currentTextChanged(wk!(me, |_t| me.calc())); b.on_currentTextChanged(wk!(me, |_t| me.calc()));
        sw.on_clicked(move |_| { let (x, y) = (a.currentIndex(), b.currentIndex()); a.setCurrentIndex(y); b.setCurrentIndex(x); }); me
    }
    fn set(&self, c: &'static str, v: f64) { let mut r = self.rates.borrow_mut(); r.retain(|x| x.0 != c); r.push((c, v)); }
    fn rate(&self, c: &str) -> Option<f64> { self.rates.borrow().iter().find(|x| x.0 == c).map(|x| x.1) }
    pub fn fetch(&self) {
        let Some(f) = self.f.up() else { return }; self.t_last.set(now()); self.info.setText("Pobieram kursy…");
        let me = |g: fn(&CurrencyWidget, &V)| { let wf = self.f.clone(); move |r: HttpReply| with::<CurrencyWidget>(&wf, |m| { g(m, &r.json); m.calc(); }) };
        net(&f, "https://open.er-api.com/v6/latest/EUR", false, me(|m, j| {
            let r = j.get("rates"); let v = ["PLN", "USD", "GBP"].map(|c| (c, py_to_float(&r.get(c))));
            if v.iter().all(|x| x.1.is_some()) { for (c, x) in v { m.set(c, x.unwrap_or(0.0)); } m.set("EUR", 1.0); m.info.setText("Kursy: ExchangeRate-API (open.er-api.com), dane CoinGecko"); } else { m.info.setText("Nie udało się pobrać kursów walut."); }
        }));
        net(&f, "https://api.coingecko.com/api/v3/simple/price?ids=bitcoin&vs_currencies=eur", false, me(|m, j| if let Some(x) = py_to_float(&j.get("bitcoin").get("eur")).filter(|x| *x != 0.0) { m.set("BTC", 1.0 / x) }));
    }
    pub fn calc(&self) { let (a, b) = (self.a.currentText(), self.b.currentText()); self.res.setText(&convert_money(&self.amount.text(), self.rate(&a), self.rate(&b), &b).unwrap_or_else(|| "–".into())); }
}
impl Widget for CurrencyWidget { fn start(&self) { if now() - self.t_last.get() > 1800.0 || self.rates.borrow().is_empty() { self.fetch(); } self.calc(); } fn refresh_now(&self) { self.fetch(); } any!(); }

// ---------------------------------------------------------------- RSS
pub struct RssWidget { f: W<WidgetFrame>, rows: QVBoxLayout, skel: Skeleton, src: QLabel, t_last: Cell<f64>, timer: QTimer }
impl RssWidget {
    pub fn new(f: &WidgetFrame) -> Rc<Self> {
        let rows = vbox(6); f.lay.addLayout(rows); let skel = Skeleton::new(4); f.lay.addWidget(skel.w); let src = lbl("", "muted"); f.lay.addWidget(src); let t = timer(&f.w, false);
        let me = Rc::new(RssWidget { f: f.weak(), rows, skel, src, t_last: Cell::new(0.0), timer: t }); t.on_timeout(wk!(me, | | me.fetch()));
        for r in txt::RSS_FEEDS().l().iter() { let u = r.at(1).s(); f.menu.addAction_s_cb(&format!("Źródło: {}", r.at(0).s()), wk!(me, | | me.set_feed(&u))); }
        f.menu.addAction_s_cb("Własny adres RSS…", wk!(me, | | me.custom())); me
    }
    pub fn feed(&self) -> String { self.f.up().map(|f| get_or(&f.store.settings, "rss", txt::RSS_FEEDS().at(0).at(1)).s()).unwrap_or_default() }
    pub fn set_feed(&self, u: &str) { if let Some(f) = self.f.up() { f.store.settings.set("rss", u); f.store.save_soon(); self.fetch(); } }
    fn custom(&self) { let Some(f) = self.f.up() else { return }; if let Some(u) = get_text(&f.w, "Źródło RSS", "Adres kanału RSS/Atom:", &self.feed()) && !strip(&u).is_empty() { self.set_feed(strip(&u)); } }
    pub fn fetch(&self) {
        let Some(f) = self.f.up() else { return }; self.t_last.set(now()); self.skel.w.show(); let wf = self.f.clone();
        net(&f, &self.feed(), true, move |r| with::<RssWidget>(&wf, |m| { m.got(&r.data) }));
    }
    fn got(&self, data: &[u8]) {
        self.skel.w.hide(); empty(&self.rows); let items = parse_feed(data);
        for it in items.iter().flatten() {
            let b = ElideButton::new(&cut(&it.title, 90)); b.w.setObjectName(b"newsitem"); b.w.setToolTip(&plain_tip(&it.title)); let (wf, u) = (self.f.clone(), it.link.clone());
            b.w.on_clicked(move |_| if !u.is_empty() && let Some(f) = wf.up() { open_url(&f, &u); }); self.rows.addWidget(b.w);
        }
        if items.is_some() { self.src.setText(&format!("Źródło: {}", host_of(&self.feed()))); }
        if items.is_none_or(|i| i.is_empty()) { self.rows.addWidget(lbl("Nie udało się wczytać kanału RSS.", "muted2")); }
    }
}
impl Widget for RssWidget { fn start(&self) { if now() - self.t_last.get() > 300.0 { self.fetch(); } self.timer.start_i(10 * 60 * 1000); } fn stop(&self) { self.timer.stop(); } fn refresh_now(&self) { self.fetch(); } any!(); }

// ---------------------------------------------------------------- paczki
const LINKS: [(&str, &str); 7] = [("InPost", "https://inpost.pl/sledzenie-przesylek?number={}"), ("DPD", "https://tracktrace.dpd.com.pl/parcelDetails?typ=1&p1={}"), ("DHL", "https://www.dhl.com/pl-pl/home/sledzenie-przesylek.html?tracking-id={}"),
    ("Poczta Polska", "https://emonitoring.poczta-polska.pl/?numer={}"), ("GLS", "https://gls-group.com/PL/pl/sledzenie-paczek?match={}"), ("UPS", "https://www.ups.com/track?loc=pl_PL&tracknum={}"), ("Orlen Paczka", "https://www.orlenpaczka.pl/sledz-paczke/?numer={}")];
const PARCEL_READY: [&str; 4] = ["ready_to_pickup", "out_for_delivery", "ready_to_pickup_from_branch", "avizo"];
thread_local! { static STATUSES: RefCell<Vec<(String, String)>> = RefCell::default(); }
/// Przewoźnik rozpoznany po numerze przesyłki.
pub fn detect_carrier(n: &str) -> &'static str {
    static R: LazyLock<[Regex; 3]> = LazyLock::new(|| [r"^\d{24}$", r"^(?:[A-Z]{2}\d{9}PL|\d{20})$", r"^(?:\d{13}[A-Z]?|\d{14})$"].map(|r| Regex::new(r).unwrap()));
    if R[0].is_match(n) { "InPost" } else if R[1].is_match(n) { "Poczta Polska" } else if n.to_uppercase().starts_with("1Z") { "UPS" } else if R[2].is_match(n) { "DPD" } else { "InPost" }
}
/// Strona śledzenia przewoźnika z numerem.
pub fn parcel_link(carrier: &str, n: &str) -> String { LINKS.iter().find(|l| l.0 == carrier).unwrap_or(&LINKS[0]).1.replace("{}", &quote(n, "/")) }
/// Zapisuje w paczce `p` odpowiedź InPost (status, opis, data).
pub fn parcel_update(p: &Dict, j: &V, status: Option<i64>) {
    let s = j.get("status");   // odpowiedź 404 niesie liczbę {"status":404}; oryginał gubi się na niej i zostawia „sprawdzanie”
    if s.truthy() && matches!(s, V::Str(_)) {
        let code = s.text(); let name = STATUSES.with(|m| m.borrow().iter().rev().find(|x| x.0 == code).map(|x| x.1.clone())); p.set("code", s); p.set("st", name.unwrap_or_else(|| code.replace('_', " ")));
        let w: Vec<char> = or(or(j.get("tracking_details").at(0).get("datetime"), j.get("updated_at")), "").s().chars().collect(); let part = |a: usize, b: usize| w[a..b].iter().collect::<String>();
        p.set("when", if w.len() >= 16 { format!("{}.{} {}", part(8, 10), part(5, 7), part(11, 16)) } else { String::new() });
    } else if status == Some(404) { p.set("st", "Nie znaleziono – sprawdź numer"); p.set("code", ""); }
}
/// Śledzenie przesyłek: InPost wprost w widgecie (publiczne API ShipX, bez logowania), pozostali przewoźnicy –
/// jedno kliknięcie otwiera ich stronę śledzenia z numerem. Odświeża co 15 min, tylko gdy widget jest widoczny.
pub struct ParcelsWidget { f: W<WidgetFrame>, pub inp: QLineEdit, pub carrier: QComboBox, list: QVBoxLayout, timer: QTimer, asked: Cell<bool> }
impl ParcelsWidget {
    pub fn new(f: &WidgetFrame) -> Rc<Self> {
        let row = hbox(6); let inp = glass_in("Numer przesyłki"); let carrier = QComboBox::new(); carrier.addItem("Auto"); for l in LINKS { carrier.addItem(l.0); } carrier.setFixedWidth(84);
        row.addWidget_Widget_i(inp, 1); row.addWidget(carrier); f.lay.addLayout(row); let list = vbox(4); f.lay.addLayout(list); let t = timer(&f.w, false);
        let me = Rc::new(ParcelsWidget { f: f.weak(), inp, carrier, list, timer: t, asked: Cell::new(false) });
        inp.on_returnPressed(wk!(me, | | me.add())); f.menu.addAction_s_cb("Odśwież statusy", wk!(me, | | me.refresh_now())); t.on_timeout(wk!(me, | | me.refresh_now())); me.render(); me
    }
    pub fn items(&self) -> List { self.f.up().map(|f| f.store.settings.sublist("parcels")).unwrap_or_default() }
    pub fn add(&self) {
        let Some(f) = self.f.up() else { return }; let n = self.inp.text().chars().filter(|c| !is_space(*c)).collect::<String>().to_uppercase(); let l = self.items();
        if n.is_empty() || l.iter().any(|p| p.get("n") == *n) { return; }
        let c = self.carrier.currentText(); let c = if c == "Auto" { detect_carrier(&n).to_owned() } else { c }; l.insert(0, dict! {"n" => n, "c" => c, "st" => "", "code" => "", "when" => ""});
        l.replace(l.iter().enumerate().filter(|(i, p)| *i < 12 || p.get("code") != "delivered").map(|x| x.1).collect());   // ponad 12: znikają tylko doręczone
        f.store.save_soon(); self.inp.clear(); self.render(); self.refresh_now();
    }
    pub fn remove(&self, n: &str) { let Some(f) = self.f.up() else { return }; f.store.settings.set("parcels", self.items().iter().filter(|p| p.get("n") != n).collect::<List>()); f.store.save_soon(); self.render(); }
    fn cb(&self, g: impl Fn(&ParcelsWidget, HttpReply) + 'static) -> impl Fn(HttpReply) + 'static { let wf = self.f.clone(); move |r| with::<ParcelsWidget>(&wf, |m| { g(m, r) }) }
    fn statuses(&self, j: &V) {
        for it in j.get("items").l().iter() { STATUSES.with(|m| m.borrow_mut().push((it.get("name").s(), it.get("title").s().trim_end_matches('.').to_owned()))); }
        self.refresh_now(); self.asked.set(false);   // przy następnym odświeżeniu spróbuje znowu
    }
    fn got(&self, n: &str, r: &HttpReply) { let Some(f) = self.f.up() else { return }; let Some(p) = self.items().iter().find(|x| x.get("n") == n).and_then(|p| p.dict()) else { return }; parcel_update(&p, &r.json, r.status); f.store.save_soon(); self.render(); }
    pub fn render(&self) {
        empty(&self.list); let mut ready = 0; let items = self.items();
        for p in items.iter() {
            let (c, n) = (p.get("c").s(), p.get("n").s()); let fr = QFrame::new(); fr.setObjectName(b"mailitem"); let v = QVBoxLayout::new_Widget(fr); v.setContentsMargins(10, 6, 6, 6); v.setSpacing(1);
            let top = hbox(4); top.addWidget_Widget_i(lbl(&format!("{c} · {n}"), "h3"), 1); let b = tool("external", 14, 22, "Otwórz stronę śledzenia"); let x = tool("close", 14, 22, "Usuń z listy"); top.addWidget(b); top.addWidget(x);
            let (wf, u) = (self.f.clone(), parcel_link(&c, &n)); b.on_clicked(move |_| if let Some(f) = wf.up() { open_url(&f, &u); });
            let wf = self.f.clone(); x.on_clicked(move |_| with::<ParcelsWidget>(&wf, |m| { m.remove(&n) })); v.addLayout(top);
            let t = if c != "InPost" { "Status na stronie przewoźnika (ikona obok)".into() } else { or(p.get("st"), "Sprawdzanie…").text() }; let when = p.get("when");
            let st = lbl_wrap(&if when.truthy() { format!("{t}  ·  {}", when.text()) } else { t }, "muted2"); let code = p.get("code").s();
            if PARCEL_READY.contains(&code.as_str()) { st.setStyleSheet("color:#3ddc84"); ready += 1; } else if code == "delivered" { st.setStyleSheet("color:#8c8c8c"); }
            v.addWidget(st); self.list.addWidget(fr);
        }
        if items.is_empty() { self.list.addWidget(lbl_wrap("Dodaj numer przesyłki – InPost pokaże status od razu.", "muted2")); }
        if let Some(f) = self.f.up() { f.set_badge(ready); }
    }
}
impl Widget for ParcelsWidget {
    fn start(&self) { self.refresh_now(); self.timer.start_i(15 * 60 * 1000); }
    fn stop(&self) { self.timer.stop(); }
    fn refresh_now(&self) {
        let Some(f) = self.f.up() else { return }; let v: Vec<String> = self.items().iter().filter(|p| p.get("c") == "InPost").map(|p| p.get("n").s()).collect(); if v.is_empty() { return; }
        if STATUSES.with(|m| m.borrow().is_empty()) && !self.asked.replace(true) {   // raz na odświeżenie: gdy słownik nazw nie odpowiada, paczki i tak się sprawdzają
            net(&f, "https://api-shipx-pl.easypack24.net/v1/statuses?lang=pl_PL", false, self.cb(|m, r| m.statuses(&r.json))); return;
        }
        for n in v { let url = format!("https://api-shipx-pl.easypack24.net/v1/tracking/{}", quote(&n, "/")); net(&f, &url, false, self.cb(move |m, r| m.got(&n, &r))); }
    }
    any!();
}

// ---------------------------------------------------------------- ping i system
#[derive(Default)]
struct PingLog { hist: Vec<Option<f64>>, lost: i64, sent: i64, sock: Option<(u64, QTcpSocket)>, n: u64 }
/// Opóźnienie sieci: czas połączenia z 8.8.8.8 (Google DNS, port 53) co 3 s – bez uruchamiania programu ping.
pub struct PingWidget { f: W<WidgetFrame>, val: QLabel, q: QLabel, spark: Sparkline, stats: QLabel, timer: QTimer, log: RefCell<PingLog> }
impl PingWidget {
    pub fn new(f: &WidgetFrame) -> Rc<Self> {
        let top = QHBoxLayout::new(); let val = lbl("– ms", "temp"); let q = lbl("", "muted2"); top.addWidget(val); top.addStretch(); top.addWidget(q); f.lay.addLayout(top);
        let spark = Sparkline::new(252, 40); f.lay.addWidget(spark.w); let stats = lbl_wrap("", "muted2"); f.lay.addWidget(stats); let t = timer(&f.w, false);
        let me = Rc::new(PingWidget { f: f.weak(), val, q, spark, stats, timer: t, log: RefCell::default() }); t.on_timeout(wk!(me, | | me.probe())); me
    }
    pub fn probe(&self) {
        let Some(f) = self.f.up() else { return }; let old = self.log.borrow_mut().sock.take();
        if let Some((_, s)) = old { s.abort(); s.deleteLater(); self.log.borrow_mut().lost += 1; self.record(None); }   // poprzednia próba bez odpowiedzi = utracony pakiet
        let s = QTcpSocket::new_Object(f.w); let n = { let mut l = self.log.borrow_mut(); l.n += 1; l.sent += 1; l.sock = Some((l.n, s)); l.n }; let t = std::time::Instant::now(); let wf = self.f.clone();
        s.on_connected(move || {
            let ms = t.elapsed().as_nanos() as f64 / 1e6; s.abort(); s.deleteLater();
            with::<PingWidget>(&wf, |m| { let mine = m.log.borrow().sock.is_some_and(|x| x.0 == n); if mine { m.log.borrow_mut().sock = None; m.record(Some(ms)); } })
        });
        s.connectToHost("8.8.8.8", 53);
    }
    #[doc(hidden)] pub fn test_counts(&self, sent: i64, lost: i64) { let mut l = self.log.borrow_mut(); l.sent = sent; l.lost = lost; }
    /// Dopisuje wynik próby (None – brak odpowiedzi) i odświeża widok.
    pub fn record(&self, ms: Option<f64>) {
        let (hist, lost, sent) = { let mut l = self.log.borrow_mut(); l.hist.push(ms); let k = l.hist.len().saturating_sub(40); l.hist.drain(..k); (l.hist.clone(), l.lost, l.sent) }; let ok: Vec<f64> = hist.iter().flatten().copied().collect();
        let (t, q, c) = match ms { Some(m) => (format!("{} ms", py_f(m, 0)), if m < 50.0 { "Świetne połączenie" } else if m < 120.0 { "Dobre połączenie" } else { "Słabe połączenie" }, if m < 50.0 { "#3ddc84" } else if m < 120.0 { "#f0b232" } else { "#ff5c5c" }), None => ("brak odp.".into(), "Brak połączenia", "#ff5c5c") };
        self.val.setText(&t); self.q.setText(q); self.q.setStyleSheet(&format!("color:{c}"));
        let (mut avg, mut max) = (0.0, 0.0);
        if !ok.is_empty() {
            avg = ok.iter().sum::<f64>() / ok.len() as f64; max = ok.iter().copied().fold(f64::MIN, f64::max); let min = ok.iter().copied().fold(f64::MAX, f64::min); let jit = 0.0 + ok.windows(2).map(|w| (w[0] - w[1]).abs()).sum::<f64>() / (ok.len() - 1).max(1) as f64;
            self.stats.setText(&format!("średnio {} ms · min {} · max {} · wahania {} ms · utracone {}%", py_f(avg, 0), py_f(min, 0), py_f(max, 0), py_f(jit, 0), lost * 100 / sent.max(1)));
        }
        self.spark.set_data(hist.iter().map(|v| Some(v.unwrap_or(max))), ok.last().is_none_or(|l| *l <= avg * 1.2));
    }
}
impl Widget for PingWidget {
    fn start(&self) { self.probe(); self.timer.start_i(3000); }
    fn stop(&self) { self.timer.stop(); let s = self.log.borrow_mut().sock.take(); if let Some((_, s)) = s { s.abort(); s.deleteLater(); } }   // bez tego pierwsza próba po ponownym pokazaniu liczyłaby się jako utracona
    any!();
}

pub struct SystemWidget { f: W<WidgetFrame>, bars: [(QLabel, QProgressBar); 3], bat: QWidget, timer: QTimer }
impl SystemWidget {
    pub fn new(f: &WidgetFrame) -> Rc<Self> {
        let mut bat = QWidget::null();
        let bars = ["Procesor", "Pamięć RAM", "Bateria"].map(|t| {
            let w = clear_widget(); let l = QVBoxLayout::new_Widget(w); l.setContentsMargins(0, 0, 0, 0); l.setSpacing(4); let row = QHBoxLayout::new(); let v = lbl("–", "h3"); row.addWidget(lbl(t, "muted2")); row.addStretch(); row.addWidget(v); l.addLayout(row);
            let pb = QProgressBar::new(); pb.setRange(0, 100); pb.setTextVisible(false); pb.setFixedHeight(6); l.addWidget(pb); f.lay.addWidget(w); bat = w; (v, pb)
        });
        bat.setVisible(read_system().bat.is_some());   // komputer stacjonarny: bez wiersza baterii
        let t = timer(&f.w, false); let me = Rc::new(SystemWidget { f: f.weak(), bars, bat, timer: t }); t.on_timeout(wk!(me, | | me.tick())); me
    }
    pub fn tick(&self) { self.show(&read_system()); }
    pub fn show(&self, s: &crate::sysinfo::SystemState) {
        let Some(f) = self.f.up() else { return }; if self.bat.isVisibleTo(f.w) != s.bat.is_some() { self.bat.setVisible(s.bat.is_some()); }
        for (i, ((v, pb), x)) in self.bars.iter().zip([s.cpu, s.ram, s.bat]).enumerate() { v.setText(&x.map_or("–".into(), |x| format!("{}%{}", py_f(x, 0), if i == 2 && s.plugged { " · ładuje" } else { "" }))); pb.setValue(x.unwrap_or(0.0) as i64); }
    }
}
impl Widget for SystemWidget {
    fn start(&self) { read_system(); self.timer.start_i(2000); let wf = self.f.clone(); single_shot(400, move || with::<SystemWidget>(&wf, |m| { m.tick() })); }
    fn stop(&self) { self.timer.stop(); }
    any!();
}
/// Zapomina nazwy statusów InPost (testy).
#[doc(hidden)] pub fn test_clear_statuses() { STATUSES.with(|m| m.borrow_mut().clear()) }
