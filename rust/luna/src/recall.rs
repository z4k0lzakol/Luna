//! „Gdzie ja to czytałem?”: zapamiętywanie treści otwartych stron, podpowiedzi z niej i przewinięcie do znalezionego zdania.
use crate::prelude::*;
use luna_secure::recall::{Hit, readable, reads};

/// Tekst strony; nic, gdy widać na niej pole hasła albo karty płatniczej.
const READ_JS: &str = r#"(function(){var l=document.querySelectorAll('input[type=password],input[autocomplete^=cc-],input[name*=card i][inputmode=numeric]');for(var i=0;i<l.length;i++)if(l[i].getClientRects().length)return '';if(document.designMode==='on')return '';return %s})()"#;
/// Przewija do zdania i podświetla je, nie zmieniając strony; na treść doczytywaną czeka kilka sekund. Klik gasi podświetlenie.
const SHOW_JS: &str = r#"(function(S,H){var end=Date.now()+7000;function n(s){return s.replace(/\s+/g,' ').trim().toLowerCase()}S=n(S);H=n(H);
function go(){var w=document.createTreeWalker(document.body,4,{acceptNode:function(x){var p=x.parentElement;return p&&!/^(SCRIPT|STYLE|NOSCRIPT|TEXTAREA|TITLE)$/.test(p.tagName)?1:2}}),N=[],O=[],s='',x,sp=true;
while((x=w.nextNode())&&s.length<800000){var v=x.nodeValue;for(var i=0;i<v.length;i++){var c=v[i];if(/\s/.test(c)){if(sp)continue;sp=true;c=' '}else{sp=false;var k=c.toLowerCase();if(k.length===1)c=k}s+=c;N.push(x);O.push(i)}}
function range(t){for(var p=t?s.indexOf(t):-1;p>=0;p=s.indexOf(t,p+1)){var r=document.createRange();r.setStart(N[p],O[p]);r.setEnd(N[p+t.length-1],O[p+t.length-1]+1);if(r.getClientRects().length)return r}}
var r=range(S)||range(H);if(!r){if(Date.now()<end)setTimeout(go,500);return}var b=r.getBoundingClientRect(),q=matchMedia('(prefers-reduced-motion:reduce)').matches;r.startContainer.parentElement.scrollIntoView({block:'center',behavior:'instant'});b=r.getBoundingClientRect();if(b.top<60||b.bottom>innerHeight-20)scrollBy({top:b.top-innerHeight/2,behavior:'instant'});
if(!CSS.highlights)return;if(!window.__lunaTu){window.__lunaTu=new CSSStyleSheet();window.__lunaTu.replaceSync('::highlight(luna-tu){background-color:#ffe27a;color:#1c1a14}');document.adoptedStyleSheets=[...document.adoptedStyleSheets,window.__lunaTu]}CSS.highlights.set('luna-tu',new Highlight(r));setTimeout(function(){addEventListener('pointerdown',function(){CSS.highlights.delete('luna-tu')},{once:true,capture:true})},400)}
go()})(%s,%s)"#;
thread_local! {
    /// Karta, która otwiera znalezioną stronę: (numer karty, adres, zdanie, słowa).
    static GOING: RefCell<Option<(u64, String, String, String)>> = const { RefCell::new(None) };
    static SEQ: Cell<i64> = const { Cell::new(0) };
}
fn page(u: &str) -> &str { u.split('#').next().unwrap_or(u) }
/// „dziś”, „wczoraj”, dzień tygodnia, a dalej data.
fn day_name(t: i64) -> String {
    let d = |x: i64| { let p = local_parts(UNIX_EPOCH + Duration::from_secs(x.max(0) as u64)); (days_from_civil(p[0], p[1], p[2]), p) }; let ((a, p), (b, q)) = (d(t), d(now() as i64));
    match b - a { ..=0 => "dziś".into(), 1 => "wczoraj".into(), 2..=6 => ["poniedziałek", "wtorek", "środa", "czwartek", "piątek", "sobota", "niedziela"][(a + 3).rem_euclid(7) as usize].into(), _ => { let m = ["stycznia", "lutego", "marca", "kwietnia", "maja", "czerwca", "lipca", "sierpnia", "września", "października", "listopada", "grudnia"][(p[1] - 1).clamp(0, 11) as usize]; if p[0] == q[0] { format!("{} {m}", p[2]) } else { format!("{} {m} {}", p[2], p[0]) } } }
}
fn row(h: &Hit) -> Dict { let m: List = h.marks.iter().map(|x| V::from(list![x.0 as i64, x.1 as i64])).collect(); dict! {"type" => "read", "text" => if h.title.is_empty() { host_of(&h.url) } else { h.title.clone() }, "hint" => day_name(h.t), "icon" => "recall", "url" => &h.url[..], "fav" => &h.url[..], "snip" => &h.snip[..], "marks" => m, "sentence" => &h.sentence[..], "words" => &h.words[..], "del" => true} }

impl Browser {
    /// Raz na program: podpowiedzi z treści stron i usuwanie tekstu razem z historią.
    pub(crate) fn start_recall(&self) {
        home_hooks(|h| *h.recall.borrow_mut() = Some(Rc::new(|q: &str, skip: &dyn Fn(&str) -> bool| if feature_on("recall") && !curtain_down() { reads().search(q, 2, skip).iter().map(row).collect() } else { vec![] })));
        on_history_gone(Rc::new(|l: Option<&HashSet<String>>| match l { None => reads().clear(), Some(l) => { let l: HashSet<&str> = l.iter().map(|u| page(u)).collect(); reads().forget(|u| l.contains(u)); } }));
        if self.feature("recall") { reads(); } let t = QTimer::new_Object(self.w); t.on_timeout(|| if feature_on("recall") { reads().save() }); t.start_i(60_000);
    }
    /// Strona się wczytała albo zmieniła adres: po pięciu sekundach czytania jej tekst trafia do pamięci.
    pub(crate) fn recall_later(&self, v: &WebView) {
        if self.private || !self.feature("recall") || &v.container[..] == PRIVATE { return; } let u = v.url(); if !readable(&u) { return; } let n = SEQ.with(|s| { s.set(s.get() + 1); s.get() }); set_attr(&v.w, "_czyta", n); let v = v.clone();
        self.later(5000, move |b| if v.exists() && get_attr::<i64>(&v.w, "_czyta").is_some_and(|x| *x == n) && page(&v.url()) == page(&u) { b.recall_take(&v); });
    }
    fn recall_take(&self, v: &WebView) { if !self.feature("recall") { return; } let u = v.url(); safe_js_cb(&v.w, &js_fmt(READ_JS, &[&js_fmt(txt::PAGE_TEXT_JS, &["24000"])]), move |r| { let Some(d) = r.str().and_then(json_loads) else { return }; if page(&d.get("url").s()) == page(&u) { reads().add(&u, &d.get("title").s(), &d.get("text").s(), now() as i64); } }); }
    /// Otwiera znalezioną stronę; po wczytaniu przewinie się do zdania.
    pub(crate) fn open_read(&self, t: &Tab, e: &Dict) {
        let (u, s, w) = (e.get("url").s(), e.get("sentence").s(), e.get("words").s()); if let Some(v) = t.web().filter(|v| !t.on_home() && page(&v.url()) == u) { return Self::recall_show(&v, &s, &w); }
        GOING.with(|g| *g.borrow_mut() = Some((serial(t.w.0), u.clone(), s, w))); t.go(&u);
    }
    fn recall_show(v: &WebView, s: &str, w: &str) { v.w.page().runJavaScript_s_i(&js_fmt(SHOW_JS, &[&js_str(s), &js_str(w)]), APP_WORLD); }
    pub(crate) fn recall_loaded(&self, t: &Tab, v: &WebView) { let nr = serial(t.w.0); let Some((_, _, s, w)) = GOING.with(|g| { let mut g = g.borrow_mut(); if g.as_ref().is_some_and(|x| x.0 == nr) { g.take() } else { None } }) else { return }; Self::recall_show(v, &s, &w); }
    #[doc(hidden)] pub fn test_reads(&self) -> V { list![reads().len(), reads().bytes()].into() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn dni() { let n = now() as i64; assert_eq!(day_name(n), "dziś"); assert_eq!(day_name(n - 86_400), "wczoraj"); assert!(day_name(n - 3 * 86_400).chars().all(|c| c.is_alphabetic())); assert!(day_name(n - 40 * 86_400).contains(' ')); }
}
