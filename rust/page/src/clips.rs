//! Żywe kafelki: kawałki stron przypięte do ekranu głównego. Luna wczytuje stronę w tle i robi zdjęcie wskazanego miejsca,
//! ale tylko wtedy, gdy widać ekran główny. Lista i zdjęcia leżą zaszyfrowane na tym komputerze (.luna_kafelki.dat i folder .luna_kafelki).
use crate::{ext::*, profile::{PW_KEY, get_profile}, view::WebView, watch::Place};
use luna_base::{data_file, host_of, json_loads, now};
use luna_core::{qt::*, *};
use luna_secure::sealed::{load_sealed, save_sealed, seal, unseal};
use std::{cell::{Cell, OnceCell, RefCell}, collections::HashMap, path::PathBuf, rc::Rc};

unsafe extern "C" { fn p_quiet_view(_: P) -> P; }
/// Najwięcej kafelków: po trzy z każdej strony zegara.
pub const MAX_CLIPS: usize = 6;
/// Co ile minut robić nowe zdjęcie – do wyboru.
pub const CLIP_EVERY: [(i64, &str); 5] = [(1, "co minutę"), (5, "co 5 minut"), (15, "co 15 minut"), (30, "co 30 minut"), (60, "co godzinę")];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Clip { pub id: i64, pub url: String, pub name: String, pub container: String, pub place: Place, /** Rozmiar kawałka i szerokość strony w pikselach CSS. */ pub w: i64, pub h: i64, pub page_w: i64, /** Po prawej stronie zegara. */ pub right: bool, pub every: i64, /** Ostatnie zdjęcie i ostatnia próba. */ pub at: i64, pub tried: i64, pub fails: i64 }
impl Clip {
    fn to_v(&self) -> V {
        dict! {"id" => self.id, "url" => &self.url[..], "name" => &self.name[..], "container" => &self.container[..], "sel" => &self.place.sel[..], "idx" => self.place.idx, "alt" => &self.place.alt[..], "w" => self.w, "h" => self.h, "page_w" => self.page_w, "right" => self.right, "every" => self.every, "at" => self.at, "tried" => self.tried, "fails" => self.fails}.into()
    }
    fn from_v(v: &V) -> Option<Clip> {
        let g = |k: &str| v.get(k); let url = g("url").s(); if !(url.starts_with("http://") || url.starts_with("https://")) { return None; }
        Some(Clip { id: g("id").i(), url, name: g("name").s(), container: g("container").s(), place: Place { sel: g("sel").s(), idx: g("idx").i(), alt: g("alt").s(), text: String::new() }, w: g("w").i().max(1), h: g("h").i().max(1), page_w: g("page_w").i().clamp(320, 2600), right: g("right").truthy(), every: g("every").i().clamp(1, 1440), at: g("at").i(), tried: g("tried").i(), fails: g("fails").i() })
    }
    /// Po błędach przerwy się wydłużają, ale nie bardziej niż do godziny.
    pub fn due(&self, now: i64) -> bool { now - self.tried >= 60 * self.every.max(if self.fails > 0 { (self.fails * 5).min(60) } else { 0 }) }
}

/// Szeroki kawałek układa na nowo w węższej kolumnie (jeśli strona to zniesie), żeby napisy na kafelku dało się przeczytać; zdejmuje to,
/// co go zasłania (paski i okienka strony), przewija do niego i podaje jego miejsce na widocznej części.
const FIND_JS: &str = r#"(function(){var s=%s,a=%s,i=%d,e=null,m;try{m=document.querySelectorAll(s);if(m.length===1)e=m[0]}catch(z){}if(!e&&a)try{e=document.querySelector(a)}catch(z){}if(!e&&m&&m.length)e=m[i]||null;if(!e)return '';
if(!e.__luna){e.__luna=1;var o=e.style.cssText,full=e.getBoundingClientRect().width;if(full>430&&!/^(IMG|VIDEO|CANVAS|IFRAME|SVG|TABLE|TR|TBODY)$/i.test(e.tagName)&&!e.querySelector('canvas,iframe,video'))for(var q=360;q<full*.82;q+=80){['width','min-width','max-width'].forEach(function(k){e.style.setProperty(k,k==='min-width'?'0':q+'px','important')});e.style.setProperty('box-sizing','border-box','important');if(e.scrollWidth<=e.clientWidth+2&&![].some.call(e.querySelectorAll('*'),function(x){return x.scrollWidth>x.clientWidth+4&&x.clientWidth>0&&getComputedStyle(x).display!=='inline'}))break;e.style.cssText=o}}
var r=e.getBoundingClientRect();if(r.top<0||r.bottom>innerHeight||r.left<0||r.right>innerWidth)e.scrollIntoView({block:r.height>innerHeight?'start':'center',inline:'center',behavior:'instant'});r=e.getBoundingClientRect();
for(var k=0;k<4;k++){var hit=0;[.08,.5,.92].forEach(function(fx){[.1,.5,.9].forEach(function(fy){var t=document.elementFromPoint(r.left+r.width*fx,Math.min(innerHeight-2,r.top+r.height*fy));if(!t||e.contains(t)||t.contains(e))return;for(;t.parentElement&&!t.parentElement.contains(e);)t=t.parentElement;t.style.setProperty('visibility','hidden','important');hit=1})});if(!hit)break}
var wait=[].some.call(e.querySelectorAll('img'),function(x){return !x.complete});return JSON.stringify({x:r.left,y:r.top,w:r.width,h:r.height,ih:innerHeight,wait:wait,n:(e.innerText||'').length})})()"#;

/// Jedno zdjęcie w toku.
struct Job { id: i64, view: QWebEngineView, t: QTimer, tries: Cell<i64>, loaded: Cell<Option<bool>>, last: RefCell<String>, same: Cell<i64> }
pub struct Clips { list: RefCell<Vec<Clip>>, pics: RefCell<HashMap<i64, QPixmap>>, /** Lista albo któreś zdjęcie się zmieniły. */ pub changed: Signal, next: Cell<i64>, job: RefCell<Option<Rc<Job>>>, queue: RefCell<Vec<i64>>, stopped: Cell<bool> }
thread_local! { static INST: OnceCell<Rc<Clips>> = const { OnceCell::new() }; }
fn list_file() -> PathBuf { data_file(".luna_kafelki.dat") }
fn pic_file(id: i64) -> PathBuf { data_file(".luna_kafelki").join(format!("{id}.dat")) }
pub fn clips() -> Rc<Clips> {
    INST.with(|i| i.get_or_init(|| {
        let l: Vec<Clip> = load_sealed(&list_file()).unwrap_or_default().l().iter().filter_map(|x| Clip::from_v(&x)).take(MAX_CLIPS).collect(); let next = l.iter().map(|x| x.id).max().unwrap_or(0) + 1;
        Rc::new(Clips { list: RefCell::new(l), pics: RefCell::default(), changed: Signal::new(), next: Cell::new(next), job: RefCell::default(), queue: RefCell::default(), stopped: Cell::new(false) })
    }).clone())
}
/// Włącza wskazywanie na stronie; wynik przychodzi przez `LunaPage::extra_event` jako „tile”. Punkt w pikselach widoku.
pub fn clip_pick(v: &WebView, x: i64, y: i64) {
    let z = Some(v.w.zoomFactor()).filter(|z| *z > 0.0).unwrap_or(1.0); v.w.setFocus();
    v.w.page().runJavaScript_s_i(&format!("{}({:.1},{:.1},0,function(d){{d.k='tile';console.log('%K%x:'+JSON.stringify(d))}})", include_str!("tnij.js").trim_end(), x as f64 / z, y as f64 / z).replace("%K%", PW_KEY.as_str()), crate::APP_WORLD);
}
/// Zdjęcie części widoku (piksele widoku, przycięte do jego brzegów).
fn cut(v: &QWebEngineView, x: f64, y: f64, w: f64, h: f64) -> Option<QPixmap> {
    let pm = v.grab(); let d = pm.devicePixelRatio(); let (a, b) = ((x * d).round().max(0.0), (y * d).round().max(0.0)); let (c, e) = (((x + w) * d).round().min(pm.width() as f64), ((y + h) * d).round().min(pm.height() as f64)); if c - a < 8.0 || e - b < 8.0 { return None; }
    let r = pm.copy_Rect(&QRect::new_i_i_i_i(a as i64, b as i64, (c - a) as i64, (e - b) as i64)); r.setDevicePixelRatio(d); Some(r)
}
/// Obraz w jednym kolorze: strona jeszcze się nie narysowała.
fn blank(p: &QPixmap) -> bool { let i = p.toImage().scaled_i_i(24, 24); let c = i.pixelColor_i_i(0, 0).name(); (0..24).all(|y| (0..24).all(|x| i.pixelColor_i_i(x, y).name() == c)) }
impl Clips {
    pub fn all(&self) -> Vec<Clip> { self.list.borrow().clone() }
    pub fn get(&self, id: i64) -> Option<Clip> { self.list.borrow().iter().find(|x| x.id == id).cloned() }
    pub fn len(&self) -> usize { self.list.borrow().len() }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    pub fn busy(&self) -> Option<i64> { self.job.borrow().as_ref().map(|j| j.id) }
    fn save(&self) { let l: List = self.list.borrow().iter().map(Clip::to_v).collect(); let _ = save_sealed(&list_file(), &l.into()); self.changed.emit(()); }
    pub fn edit(&self, id: i64, f: impl FnOnce(&mut Clip)) { let hit = { let mut l = self.list.borrow_mut(); l.iter_mut().find(|x| x.id == id).map(f).is_some() }; if hit { self.save(); } }
    pub fn pic(&self, id: i64) -> Option<QPixmap> {
        if let Some(p) = self.pics.borrow().get(&id) { return Some(p.clone()); }
        let b = std::fs::read(pic_file(id)).ok().and_then(|b| unseal(&b).ok())?; let (d, b) = b.split_at_checked(8)?; let p = QPixmap::new(); if !p.loadFromData(b) { return None; } p.setDevicePixelRatio(f64::from_le_bytes(d.try_into().ok()?).clamp(0.5, 8.0)); self.pics.borrow_mut().insert(id, p.clone()); Some(p)
    }
    fn set_pic(&self, id: i64, p: QPixmap) {
        let b = QBuffer::new(); b.open(3); if p.save_IODevice_s(b, "PNG") { let data = [&p.devicePixelRatio().to_le_bytes()[..], &b.data()].concat(); let f = pic_file(id); if let Some(d) = f.parent() { let _ = std::fs::create_dir_all(d); } if let Ok(s) = seal(&data) { let _ = std::fs::write(f, s); } } b.deleteLater(); self.pics.borrow_mut().insert(id, p);
    }
    /// Przypina kawałek opisany przez `clip_pick`; None – nie ma już miejsca albo nic nie wskazano.
    pub fn add(self: &Rc<Self>, v: &WebView, d: &Dict) -> Option<i64> {
        if self.len() >= MAX_CLIPS || d.get("sel").s().is_empty() { return None; } let f = |k: &str| d.get(k).f(); let z = Some(v.w.zoomFactor()).filter(|z| *z > 0.0).unwrap_or(1.0);
        let id = self.next.replace(self.next.get() + 1); let t = now() as i64; let left = self.list.borrow().iter().filter(|x| !x.right).count(); let right = left > self.len() - left;
        if let Some(p) = cut(&v.w, f("x") * z, f("y") * z, f("w") * z, f("h") * z) { self.set_pic(id, p); }
        let c = Clip { id, url: v.url(), name: host_of(&v.url()), container: v.container.clone(), place: Place { sel: d.get("sel").s(), idx: d.get("idx").i(), alt: d.get("alt").s(), text: String::new() }, w: f("w").round() as i64, h: f("h").round() as i64, page_w: (f("vw").round() as i64).clamp(320, 2600), right, every: 5, at: t, tried: 0, fails: 0 };   // zaraz po pokazaniu ekranu głównego zdjęcie zrobi się od nowa, już w układzie kafelka
        self.list.borrow_mut().push(c); self.save(); Some(id)
    }
    /// Usuwa kafelek; zwraca go razem ze zdjęciem, żeby dało się cofnąć.
    pub fn remove(self: &Rc<Self>, id: i64) -> Option<(usize, Clip, Option<QPixmap>)> {
        let i = self.list.borrow().iter().position(|x| x.id == id)?; let pic = self.pic(id); self.queue.borrow_mut().retain(|x| *x != id); if self.busy() == Some(id) { self.finish(); }
        let c = self.list.borrow_mut().remove(i); self.pics.borrow_mut().remove(&id); let _ = std::fs::remove_file(pic_file(id)); self.save(); Some((i, c, pic))
    }
    pub fn put_back(&self, (i, c, pic): (usize, Clip, Option<QPixmap>)) { if self.get(c.id).is_some() { return; } if let Some(p) = pic { self.set_pic(c.id, p); } { let mut l = self.list.borrow_mut(); let i = i.min(l.len()); l.insert(i, c); } self.save(); }
    /// Przesuwa kafelek w górę albo w dół jego kolumny.
    pub fn shift(&self, id: i64, up: bool) {
        { let mut l = self.list.borrow_mut(); let Some(i) = l.iter().position(|x| x.id == id) else { return }; let side = l[i].right; let j = if up { l[..i].iter().rposition(|x| x.right == side) } else { l[i + 1..].iter().position(|x| x.right == side).map(|k| i + 1 + k) }; let Some(j) = j else { return }; l.swap(i, j); } self.save();
    }

    // --- zdjęcia ---
    /// Odświeża kafelki, na które przyszła pora; wołać tylko, gdy widać ekran główny.
    pub fn check_due(self: &Rc<Self>) { let t = now() as i64; let l: Vec<i64> = self.list.borrow().iter().filter(|c| c.due(t)).map(|c| c.id).collect(); for id in l { self.check(id); } }
    pub fn check(self: &Rc<Self>, id: i64) { if self.stopped.get() || self.busy() == Some(id) || self.queue.borrow().contains(&id) { return; } self.queue.borrow_mut().push(id); self.pump(); }
    /// Ekran główny zniknął: czekające zdjęcia nie są już potrzebne (trwające się dokończy).
    pub fn calm(&self) { self.queue.borrow_mut().clear(); }
    fn pump(self: &Rc<Self>) {
        if self.stopped.get() || self.job.borrow().is_some() { return; } let id = { let mut q = self.queue.borrow_mut(); if q.is_empty() { return; } q.remove(0) }; let Some(c) = self.get(id) else { return self.pump() };
        let view = QWebEngineView(unsafe { p_quiet_view(get_profile(&c.container).0) }); view.resize_i_i(c.page_w + 17, (c.h + 60).clamp(900, 2400)); let t = QTimer::new_Object(view); let job = Rc::new(Job { id, view, t, tries: Cell::new(0), loaded: Cell::new(None), last: RefCell::default(), same: Cell::new(0) }); *self.job.borrow_mut() = Some(job.clone());
        { let j = Rc::downgrade(&job); view.on_loadFinished(move |ok| if let Some(j) = j.upgrade() { j.loaded.set(Some(ok || j.loaded.get() == Some(true))); }); } let (me, j) = (Rc::downgrade(self), Rc::downgrade(&job)); t.on_timeout(move || if let (Some(me), Some(j)) = (me.upgrade(), j.upgrade()) { me.tick(&j); });
        view.load(&QUrl::new_s(&c.url)); t.start_i(500);
    }
    /// Zdjęcie robi się, gdy kawałek przestał się zmieniać (trzy takie same odczyty) i nie jest pusty.
    fn tick(self: &Rc<Self>, j: &Rc<Job>) {
        let n = j.tries.get() + 1; j.tries.set(n); let Some(c) = self.get(j.id) else { return self.finish() };
        if n > 60 || (n > 10 && j.loaded.get() == Some(false)) { return self.done(j.id, None); } if j.loaded.get().is_none() && n < 12 { return; }
        let (me, k) = (Rc::downgrade(self), Rc::downgrade(j)); let js = js_fmt(FIND_JS, &[&js_str(&c.place.sel[..]), &js_str(&c.place.alt[..]), &c.place.idx.to_string()]);
        safe_js_cb(&j.view, &js, move |r| {
            let (Some(me), Some(j)) = (me.upgrade(), k.upgrade()) else { return }; if me.busy() != Some(j.id) { return; } let s = r.s(); let Some(d) = Some(&s).filter(|s| !s.is_empty()).and_then(|s| json_loads(s)) else { return }; let f = |k: &str| d.get(k).f();
            if f("w") < 8.0 || f("h") < 8.0 { return; } let same = j.last.replace(s.clone()) == s; j.same.set(if same { j.same.get() + 1 } else { 0 }); let late = j.tries.get() > 24; if (d.get("wait").truthy() && !late) || j.same.get() < if late { 1 } else { 2 } { return; }
            if let Some(p) = cut(&j.view, f("x"), f("y"), f("w"), f("h").min(f("ih") - f("y"))).filter(|p| late || !blank(p)) { me.done(j.id, Some((p, f("w").round() as i64, f("h").round() as i64))); }
        });
    }
    fn done(self: &Rc<Self>, id: i64, r: Option<(QPixmap, i64, i64)>) {
        self.finish(); let t = now() as i64; let ok = r.map(|(p, w, h)| { self.set_pic(id, p); (w, h) });
        self.edit(id, |c| { c.tried = t; match ok { Some((w, h)) => { c.at = t; c.fails = 0; c.w = w; c.h = h; } None => c.fails += 1 } });
    }
    fn finish(self: &Rc<Self>) { let j = self.job.take(); if let Some(j) = j { j.t.stop(); j.view.hide(); j.view.deleteLater(); let me = Rc::downgrade(self); single_shot(700, move || if let Some(m) = me.upgrade() { m.pump(); }); } }
    /// Koniec programu: strona w tle znika przed profilami.
    pub fn stop(&self) { self.stopped.set(true); self.queue.borrow_mut().clear(); let j = self.job.take(); if let Some(j) = j { j.t.stop(); delete_object(&j.view); } }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn c() -> Clip { Clip { id: 3, url: "https://a.pl/x".into(), name: "a.pl".into(), place: Place { sel: ".k".into(), idx: 1, alt: "body > div:nth-of-type(2)".into(), text: String::new() }, w: 420, h: 150, page_w: 1280, right: true, every: 5, at: 1000, tried: 1000, ..Clip::default() } }
    #[test] fn zapis_i_odczyt() { assert_eq!(Clip::from_v(&c().to_v()), Some(c())); let mut z = c(); z.url = "file:///c:/x".into(); assert_eq!(Clip::from_v(&z.to_v()), None); }
    #[test] fn pora() { let mut x = c(); assert!(!x.due(1299) && x.due(1300)); x.fails = 3; assert!(!x.due(1000 + 14 * 60) && x.due(1000 + 15 * 60)); x.fails = 90; assert!(x.due(1000 + 3600)); }
}
