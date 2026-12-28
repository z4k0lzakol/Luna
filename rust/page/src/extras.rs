//! Dodatki działające na samej stronie: Mapa strony, Nocne światło, woda Przypływu, głośność karty i wykrywanie rozmów.
//! Rysunki leżą w zamkniętym drzewie cienia i nie przeszkadzają stronie; skrypty profilu są podmieniane razem z przełącznikami.
use crate::*;
use luna_core::{qt::*, *};
use luna_secure::util::random;
use std::{cell::{Cell, RefCell}, sync::LazyLock};
use QWebEngineScriptE::InjectionPoint::{DocumentCreation, DocumentReady};

const PAPER: &str = "luna-tlo"; const MAP: &str = "luna-mapa"; const NIGHT: &str = "luna-noc"; const CALL: &str = "luna-rozmowa"; const CALL2: &str = "luna-rozmowa-odbior"; const SHARE: &str = "luna-ekran"; const SHARE2: &str = "luna-ekran-odbior"; const CONSENT_ID: &str = "luna-zgoda";
#[derive(Clone, Copy, Default, PartialEq)]
struct On { map: bool, call: bool, night: f64, share: bool }
thread_local! { static ON: Cell<On> = Cell::default(); static FIND: RefCell<String> = const { RefCell::new(String::new()) }; }

/// Mapa: nagłówki, akapity, zakreślenia i trafienia szukania w proporcji do całej strony; tylko na długich stronach i nie w wąskich oknach (panel z boku).
const MAP_JS: &str = r##"(function(){if(window!==window.top)return;var M=window.__lunaMap;if(M){M.on();return}
var D=document,R=D.documentElement,h,cv,tip,W=16,items=[],hits=[],q='',off=false,hid=false,raf=0,tm=0,big=false,drag=false,hy=-1,show=false,ro,cost=0;
if(!R||!D.body||!/html/.test(D.contentType||''))return;
function sc(){return D.scrollingElement||R}
function make(){h=D.createElement('luna-mapa');h.setAttribute('aria-hidden','true');h.style.cssText='all:initial;position:fixed;top:0;right:0;width:16px;height:100%;z-index:2147483600;opacity:0;visibility:hidden;transition:opacity .25s;cursor:pointer;touch-action:none';
var s=h.attachShadow({mode:'closed'});cv=D.createElement('canvas');cv.style.cssText='position:absolute;top:0;right:0';tip=D.createElement('div');
tip.style.cssText='position:absolute;right:64px;max-width:320px;padding:6px 11px;border-radius:9px;background:#17171a;border:1px solid #333338;color:#ececef;font:500 12.5px/1.35 Inter,"Segoe UI","Noto Sans",sans-serif;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;opacity:0;transition:opacity .12s;pointer-events:none;box-shadow:0 6px 20px rgba(0,0,0,.35)';
s.appendChild(cv);s.appendChild(tip);
h.addEventListener('pointerenter',function(){big=true;size()});h.addEventListener('pointerleave',function(){hy=-1;if(!drag){big=false;size()}tip.style.opacity=0});
h.addEventListener('pointerdown',function(e){if(e.button)return;e.preventDefault();e.stopPropagation();drag=true;h.setPointerCapture(e.pointerId);var n=near(e.clientY);if(n)go(n.y-90,true);else go(at(e.clientY),true)});
h.addEventListener('pointermove',function(e){hy=e.clientY;if(drag&&e.buttons&&Math.abs(e.movementY)>0)go(at(e.clientY),false);label();draw()});
h.addEventListener('pointerup',function(e){drag=false;var r=h.getBoundingClientRect();if(e.clientX<r.left){big=false;size()}});h.addEventListener('pointercancel',function(){drag=false});
h.addEventListener('click',function(e){e.stopPropagation()});h.addEventListener('mousedown',function(e){e.preventDefault()})}
function at(y){return y/innerHeight*sc().scrollHeight-innerHeight/2}
function go(y,smooth){sc().scrollTo({top:Math.max(0,y),behavior:smooth?'smooth':'instant'})}
function near(y){var H=sc().scrollHeight,b=null,bd=7;items.concat(hits).forEach(function(i){if(!i.t)return;var d=Math.abs(i.y/H*innerHeight-y);if(d<bd){bd=d;b=i}});return b}
function label(){var n=hy>=0&&near(hy);if(!n){tip.style.opacity=0;return}tip.textContent=n.t;tip.style.top=Math.max(4,Math.min(innerHeight-36,n.y/sc().scrollHeight*innerHeight-15))+'px';tip.style.opacity=1}
function size(){W=big?56:16;h.style.width=W+'px';draw()}
function text(e){return (e.textContent||'').trim().replace(/\s+/g,' ').slice(0,90)}
function collect(){tm=0;if(off||!D.body)return;var c0=performance.now();var S=sc(),H=S.scrollHeight,y0=S.scrollTop;items=[];if(H>innerHeight*3){
var l=D.querySelectorAll('h1,h2,h3,h4'),n=0;for(var i=0;i<l.length&&n<400;i++){var r=l[i].getBoundingClientRect();if(r.width<2||r.height<2)continue;var t=text(l[i]);if(!t)continue;n++;items.push({k:'n',l:+l[i].tagName[1],y:r.top+y0,t:t})}
l=D.querySelectorAll('p,li,pre');for(i=0;i<l.length&&i<1500;i++){r=l[i].getBoundingClientRect();if(r.width<60||r.height<10)continue;items.push({k:'p',y:r.top+y0,h:r.height})}
l=D.querySelectorAll('mark[data-lhl]');for(i=0;i<l.length;i++){r=l[i].getBoundingClientRect();if(r.height)items.push({k:'z',y:r.top+y0,h:r.height,c:getComputedStyle(l[i]).backgroundColor,t:text(l[i])})}}
seek(H,y0);var heads=items.filter(function(x){return x.k!=='p'}).length;show=!hid&&innerWidth>=480&&H>innerHeight*3&&(heads>1||hits.length>0);
if(show&&!h)make();if(!h)return;if(show&&h.parentNode!==R)R.appendChild(h);h.style.opacity=show?1:0;h.style.visibility=show?'visible':'hidden';draw();cost=performance.now()-c0}
function seek(H,y0){hits=[];if(q.length<2||H<=innerHeight*3)return;var w=D.createTreeWalker(D.body,4),n,c=0,f=q.toLowerCase(),r=D.createRange();while((n=w.nextNode())&&hits.length<400&&c++<30000){var d=n.data.toLowerCase(),i=-1;if(d.length!==n.data.length)continue;
while((i=d.indexOf(f,i+1))>=0&&hits.length<400){r.setStart(n,i);r.setEnd(n,i+f.length);var b=r.getBoundingClientRect();if(b.width)hits.push({k:'s',y:b.top+y0,h:b.height,t:n.data.slice(Math.max(0,i-24),i+f.length+30).trim().replace(/\s+/g,' ')})}}}
function draw(){if(raf||!h||!show)return;raf=requestAnimationFrame(function(){raf=0;var p=devicePixelRatio||1,V=innerHeight,H=sc().scrollHeight,x=cv.getContext('2d');if(cv.width!==Math.round(W*p)||cv.height!==Math.round(V*p)){cv.width=Math.round(W*p);cv.height=Math.round(V*p);cv.style.width=W+'px';cv.style.height=V+'px'}
x.setTransform(p,0,0,p,0,0);x.clearRect(0,0,W,V);x.fillStyle=big?'rgba(17,17,19,.93)':'rgba(17,17,19,.62)';x.fillRect(0,0,W,V);var a=big?8:3,m=W-2*a;
items.forEach(function(i){var y=i.y/H*V;if(i.k==='p'){if(!big)return;x.fillStyle='rgba(255,255,255,.13)';var k=Math.max(1,Math.min(12,Math.round(i.h/H*V/4)));for(var j=0;j<k;j++)x.fillRect(a,y+j*4,j===k-1&&k>1?m*.6:m,1.5)}
else if(i.k==='n'){x.fillStyle=i.l<3?'rgba(255,255,255,.92)':'rgba(255,255,255,.6)';x.fillRect(a,y,m*(i.l<2?1:i.l<3?.8:i.l<4?.58:.42),2)}});
items.forEach(function(i){if(i.k==='z'){x.fillStyle=i.c;x.fillRect(a,i.y/H*V-1,m,Math.max(3.5,i.h/H*V))}});x.fillStyle='#ffb454';hits.forEach(function(i){x.fillRect(a,i.y/H*V-1,m,3)});
var t=sc().scrollTop/H*V,z=Math.max(14,V/H*V);x.fillStyle='rgba(255,255,255,.13)';x.strokeStyle='rgba(255,255,255,.38)';x.lineWidth=1;x.beginPath();x.roundRect(1.5,t+.5,W-3,z-1,4);x.fill();x.stroke()})}
function later(){if(!tm&&!off)tm=setTimeout(collect,Math.max(700,cost*40))}
M=window.__lunaMap={on:function(){off=false;collect()},off:function(){off=true;show=false;if(h)h.remove()},find:function(s){if(s!==q){q=s;collect()}},fresh:later,hide:function(v){hid=v;collect()},
state:function(){return JSON.stringify({show:show,n:items.filter(function(i){return i.k==='n'}).length,z:items.filter(function(i){return i.k==='z'}).length,s:hits.length,top:Math.round(sc().scrollTop)})}};
addEventListener('scroll',draw,{passive:true});addEventListener('resize',later);addEventListener('load',later);try{ro=new ResizeObserver(later);ro.observe(D.body)}catch(x){}
addEventListener('beforeprint',function(){if(h)h.style.display='none'});addEventListener('afterprint',function(){if(h)h.style.display=''});collect();setTimeout(later,2500)})();"##;

/// Strona bez własnego tła i z ciemnym tekstem dostaje białą kartkę, jak w każdej przeglądarce. Luna trzyma pod stronami czerń,
/// żeby nic nie błyskało przy wczytywaniu, więc bez tego czarny tekst leżałby na czarnym. Reguła jest poza drzewem strony i sama się
/// wyłącza, gdy strona ustawi tło; strony z jasnym tekstem (własny ciemny motyw) zostają bez zmian.
const PAPER_JS: &str = r#"(function(){if(window!==window.top||window.__lunaTlo||!/html|svg/.test(document.contentType||''))return;window.__lunaTlo=1;var D=document,R=D.documentElement,s,t=0,n=0;if(!R)return;
try{s=new CSSStyleSheet();s.replaceSync(':root{background-color:#fff}')}catch(e){return}
function clear(e){if(!e)return true;var c=getComputedStyle(e);if(c.backgroundImage!=='none')return false;var m=c.backgroundColor.match(/[\d.]+/g)||[];return m.length===4?+m[3]===0:c.backgroundColor==='transparent'}
function dark(){var v=(getComputedStyle(D.body||R).color.match(/[\d.]+/g)||[0,0,0]).map(Number);return .299*v[0]+.587*v[1]+.114*v[2]<140}
function go(){t=0;var l=D.adoptedStyleSheets,h=l.indexOf(s)>=0;s.disabled=true;var w=clear(R)&&clear(D.body)&&dark();s.disabled=!w;if(w&&!h)D.adoptedStyleSheets=[s].concat(Array.from(l))}
function later(){if(!t&&n++<400)t=setTimeout(go,60)}
go();addEventListener('load',later);D.addEventListener('load',function(e){var g=e.target;if(g&&(g.tagName==='LINK'||g.tagName==='STYLE'))later()},true);var o=new MutationObserver(later),f={attributes:true,attributeFilter:['class','style','bgcolor','data-theme']};o.observe(R,f);if(D.body)o.observe(D.body,f);
try{matchMedia('(prefers-color-scheme: dark)').addEventListener('change',later)}catch(e){}})();"#;

/// Ciepły filtr mnożony przez kolory strony. Film na pełnym ekranie leży nad nim, więc zostaje bez zmian.
const NIGHT_JS: &str = r#"(function(k){if(window!==window.top)return;var D=document,S=window.__lunaNight||(window.__lunaNight={e:null,k:0,w:0});S.k=k;
S.go=function(){var R=D.documentElement,e=S.e;if(!R)return;if(S.k<=0){if(e){e.style.opacity=0;setTimeout(function(){if(S.k<=0&&S.e){S.e.remove();S.e=null}},2200)}return}
if(!e){e=S.e=D.createElement('luna-noc');e.setAttribute('aria-hidden','true');e.style.cssText='all:initial;position:fixed;inset:0;z-index:2147483646;pointer-events:none;background:rgb(221,189,139);mix-blend-mode:multiply;transition:opacity 2s linear';e.style.opacity=S.w?0:S.k;S.w=1}
if(e.parentNode!==R)R.appendChild(e);requestAnimationFrame(function(){e.style.opacity=S.k})};
if(D.documentElement)S.go();else new MutationObserver(function(m,o){if(D.documentElement){o.disconnect();S.go()}}).observe(D,{childList:true});
if(!S.l){S.l=1;D.addEventListener('DOMContentLoaded',function(){S.go()});addEventListener('load',function(){S.go()});addEventListener('beforeprint',function(){if(S.e)S.e.style.display='none'});addEventListener('afterprint',function(){if(S.e)S.e.style.display=''})}S.w=1})(%V%);"#;

/// Woda: `level` 0–1, fale przesuwa sam kompozytor (bez rysowania klatek).
const TIDE_JS: &str = r#"(function(l,still){if(window!==window.top)return;var D=document,S=window.__lunaTide||(window.__lunaTide={});function N(t,a){var e=D.createElementNS('http://www.w3.org/2000/svg',t);for(var k in a)e.setAttribute(k,a[k]);return e}
if(l<=0){if(S.e){S.e.remove();S.e=null}return}
if(!S.e){var h=S.e=D.createElement('luna-woda');h.setAttribute('aria-hidden','true');h.style.cssText='all:initial;position:fixed;inset:0;overflow:hidden;z-index:2147483500;pointer-events:none;contain:strict';var s=h.attachShadow({mode:'closed'}),b=S.b=D.createElement('div');
b.style.cssText='position:absolute;left:0;top:0;width:100%;height:100%;transform:translateY(100%);transition:transform 4s ease-out';[['rgba(48,78,112,.36)',13000,0],['rgba(20,40,64,.42)',9000,12]].forEach(function(c){var w=D.createElement('div');w.style.cssText='position:absolute;left:0;top:'+(c[2]-14)+'px;width:200%;height:calc(100% + 20px)';
var g=N('svg',{viewBox:'0 0 2400 28',preserveAspectRatio:'none'});g.style.cssText='display:block;width:100%;height:28px';var d='M0 28L0 14';for(var i=0;i<=2400;i+=20)d+='L'+i+' '+(14+9*Math.sin(i/1200*Math.PI*2*3+c[2])).toFixed(1);g.appendChild(N('path',{d:d+'L2400 28Z',fill:c[0]}));
var f=D.createElement('div');f.style.cssText='position:absolute;left:0;top:28px;width:100%;bottom:0;background:'+c[0];w.appendChild(g);w.appendChild(f);b.appendChild(w);if(!still)w.animate([{transform:'translateX(0)'},{transform:'translateX(-50%)'}],{duration:c[1],iterations:Infinity})});s.appendChild(b)}
if(S.e.parentNode!==D.documentElement)D.documentElement.appendChild(S.e);S.b.getBoundingClientRect();S.b.style.transform='translateY('+(100-l*100)+'%)'})(%s,%s);"#;

/// Głośność elementów audio i wideo pomnożona przez `k`. Strona dalej widzi i zmienia swoją własną głośność.
/// Wstrzykiwany dopiero, gdy ktoś naprawdę zmieni głośność karty; zwraca liczbę odtwarzaczy.
const VOL_JS: &str = r#"(function(k){var w=window,P=w.HTMLMediaElement&&HTMLMediaElement.prototype,n='__lunaVol';if(!P)return 0;var S=w[n];if(!S){if(k===1)return document.querySelectorAll('video,audio').length;
var d=Object.getOwnPropertyDescriptor(P,'volume'),B=new WeakMap(),L=[];S={k:1};S.fit=function(e){if(!B.has(e))B.set(e,d.get.call(e));d.set.call(e,B.get(e)*S.k)};
S.all=function(){L=L.filter(function(r){return r.deref()});var a=new Set(L.map(function(r){return r.deref()}));(function walk(r,x){r.querySelectorAll('video,audio').forEach(function(e){a.add(e)});if(x<3)r.querySelectorAll('*').forEach(function(e){if(e.shadowRoot)walk(e.shadowRoot,x+1)})})(document,0);return a};
Object.defineProperty(P,'volume',{configurable:true,enumerable:d.enumerable,get:function(){return B.has(this)?B.get(this):d.get.call(this)},set:function(v){d.set.call(this,v);B.set(this,+v);d.set.call(this,v*S.k)}});
P.play=new Proxy(P.play,{apply:function(f,e,a){try{if(!e.isConnected&&!L.some(function(r){return r.deref()===e}))L.push(new WeakRef(e));S.fit(e)}catch(x){}return Reflect.apply(f,e,a)}});
document.addEventListener('play',function(e){try{S.fit(e.target)}catch(x){}},true);Object.defineProperty(w,n,{value:S})}
S.to=k;if(!S.t)S.t=setInterval(function(){S.k+=(S.to-S.k)*(document.hidden?1:.4);if(Math.abs(S.to-S.k)<.01){S.k=S.to;clearInterval(S.t);S.t=0}S.all().forEach(S.fit)},40);return S.all().size})(%V%)"#;

/// Rozmowa: strona dostała mikrofon i ścieżka jeszcze żyje. Zdarzenie o losowej nazwie odbiera skrypt Luny w tej samej ramce.
const CALL_JS: &str = r#"(function(){var m=window.MediaDevices&&MediaDevices.prototype;if(!m||!m.getUserMedia)return;var L=new Set(),t=0,on=false,D=document,C=CustomEvent,I=setInterval,X=clearInterval;
function chk(){L.forEach(function(x){if(x.readyState!=='live')L.delete(x)});var n=L.size>0;if(n!==on){on=n;D.dispatchEvent(new C('%E%',{detail:n?1:0}))}if(!n&&t){X(t);t=0}}
m.getUserMedia=new Proxy(m.getUserMedia,{apply:function(f,s,a){var r=Reflect.apply(f,s,a);r.then(function(st){st.getAudioTracks().forEach(function(x){L.add(x)});chk();if(L.size&&!t)t=I(chk,1000)},function(){});return r}})})();"#;
const CALL_IN_JS: &str = r#"(function(){var o=0;function s(v){if(v!==o){o=v;console.log('%K%call:'+v)}}document.addEventListener('%E%',function(e){s(e.detail?1:0)});addEventListener('pagehide',function(){s(0)})})();"#;
/// Udostępnianie ekranu: trwa, dopóki żyje choć jedna ścieżka obrazu. Zdarzenie jak przy rozmowie.
const SHARE_JS: &str = r#"(function(){var m=window.MediaDevices&&MediaDevices.prototype;if(!m||!m.getDisplayMedia)return;var L=new Set(),t=0,D=document,C=CustomEvent,I=setInterval,X=clearInterval;
function say(n){D.dispatchEvent(new C('%E%s',{detail:n}))}function chk(){L.forEach(function(x){if(x.readyState!=='live')L.delete(x)});if(!L.size){if(t){X(t);t=0}say(0)}}
m.getDisplayMedia=new Proxy(m.getDisplayMedia,{apply:function(f,s,a){var r=Reflect.apply(f,s,a);r.then(function(st){st.getVideoTracks().forEach(function(x){L.add(x);x.addEventListener('ended',chk)});say(1);if(!t)t=I(chk,700)},function(){if(!L.size)say(0)});return r}})})();"#;
const SHARE_IN_JS: &str = r#"(function(){var o=0;function s(v){o=v;console.log('%K%x:'+JSON.stringify({k:'share',on:v}))}document.addEventListener('%E%s',function(e){s(e.detail?1:0)});addEventListener('pagehide',function(){if(o)s(0)})})();"#;
const DDG_IN_JS: &str = r#"/(^|\.)duckduckgo\.com$/.test(location.hostname)&&document.addEventListener('%E%d',function(e){typeof e.detail==='string'&&console.log('%K%ddg:'+e.detail)})"#;
static EVENT: LazyLock<String> = LazyLock::new(|| format!("e{}", random::<8>().iter().map(|b| format!("{b:02x}")).collect::<String>()));

fn put(p: &QWebEngineProfile, name: &str, src: &str, world: i64, point: i64, sub: bool, on: bool) {
    let c = p.scripts(); for s in c.find(name) { c.remove(&s); } if !on { return; }
    let s = QWebEngineScript::new(); s.setName(name); s.setSourceCode(&with_key(src).replace("%E%", &EVENT)); s.setWorldId(world); s.setInjectionPoint(point); s.setRunsOnSubFrames(sub); c.insert(&s);
}
fn scripts(p: &QWebEngineProfile, map: bool, call: bool, night: bool) {
    let on = ON.get(); if map { put(p, MAP, MAP_JS, APP_WORLD, DocumentReady, false, on.map); }
    if call { put(p, CALL, CALL_JS, MAIN_WORLD, DocumentCreation, true, on.call); put(p, CALL2, CALL_IN_JS, APP_WORLD, DocumentCreation, true, on.call); }
    if night { put(p, NIGHT, &night_src(on.night), APP_WORLD, DocumentCreation, false, on.night > 0.0); }
}
/// Skrypty nowego profilu zgodnie z przełącznikami.
pub(crate) fn extra_scripts(p: &QWebEngineProfile) { put(p, PAPER, PAPER_JS, APP_WORLD, DocumentReady, false, true); scripts(p, true, true, true); share_scripts(p); consent_script(p); put(p, "luna-ddg", luna_base::txt::DDG_JS, MAIN_WORLD, DocumentCreation, false, true); put(p, "luna-ddg2", DDG_IN_JS, APP_WORLD, DocumentCreation, false, true); }
fn night_src(k: f64) -> String { NIGHT_JS.replace("%V%", &format!("{k:.3}")) }
fn each(src: &str) { for p in luna_pages() { p.w.runJavaScript_s_i(src, APP_WORLD); } }

pub fn set_page_map(on: bool) {
    let mut o = ON.get(); if o.map == on { return; } o.map = on; ON.set(o); for p in all_profiles() { scripts(&p, true, false, false); } each(if on { MAP_JS } else { "window.__lunaMap&&window.__lunaMap.off()" });
}
/// Trafienia paska „Znajdź na stronie” na mapie.
pub fn map_find(p: &QWebEnginePage, text: &str) { if ON.get().map && living(p.0) { p.runJavaScript_s_i(&js_fmt("window.__lunaMap&&window.__lunaMap.find(%s)", &[&js_str(text)]), APP_WORLD); } }
/// Zmieniły się zakreślenia.
pub fn map_fresh(v: &WebView) { if ON.get().map { safe_js(&v.w, "window.__lunaMap&&window.__lunaMap.fresh()"); } }
/// Tryb czytania zasłania stronę, więc jej mapa znika.
pub fn map_hide(v: &WebView, on: bool) { if ON.get().map { safe_js(&v.w, &format!("window.__lunaMap&&window.__lunaMap.hide({on})")); } }

/// Siła ciepłego światła 0–1 na wszystkich stronach.
pub fn set_night(k: f64) {
    let k = (k.clamp(0.0, 1.0) * 50.0).round() / 50.0; let mut o = ON.get(); if o.night == k { return; } o.night = k; ON.set(o); for p in all_profiles() { scripts(&p, false, false, true); } each(&night_src(k));
}
pub fn night_level() -> f64 { ON.get().night }
/// Wykrywanie rozmów (od następnego wczytania strony).
pub fn set_call_watch(on: bool) { let mut o = ON.get(); if o.call != on { o.call = on; ON.set(o); for p in all_profiles() { scripts(&p, false, true, false); } } }
/// Wykrywanie końca udostępniania ekranu (od następnego wczytania strony).
pub fn set_share_watch(on: bool) { let mut o = ON.get(); if o.share != on { o.share = on; ON.set(o); for p in all_profiles() { share_scripts(&p); } } }
/// Odmowa zgody w okienkach ciasteczek; treść wspólna z aplikacją na telefon.
const CONSENT_JS: &str = include_str!("zgoda.js");
/// Kasuje zapamiętaną odpowiedź na pytanie o ciasteczka (tylko nią: nazwy znanych okienek), żeby strona zapytała jeszcze raz.
const ASK_AGAIN_JS: &str = r#"(function(){var R=/consent|optanon|didomi|cookie.?(law|notice|yes|script|first|bot|policy|info|ack|accept|hub)|gdpr|rodo|usercentrics|^uc_|iubenda|^_iub|klaro|tarteaucitron|borlabs|cmplz|cky|osano|^cmp|SOCS|notice_(gdpr|pref|beh)|zgod|axeptio|moove|termly|^_sp_(v1|user|enable)/i,h=location.hostname.split('.');
document.cookie.split(';').forEach(function(c){var n=c.split('=')[0].trim();if(!R.test(n))return;for(var i=-1;i<h.length-1;i++)document.cookie=n+'=;expires=Thu, 01 Jan 1970 00:00:00 GMT;path=/'+(i<0?'':';domain=.'+h.slice(i).join('.'))});
[localStorage,sessionStorage].forEach(function(s){Object.keys(s).filter(function(k){return R.test(k)}).forEach(function(k){s.removeItem(k)})});location.reload()})()"#;
thread_local! { static CONSENT: RefCell<Option<Vec<String>>> = const { RefCell::new(None) }; }
/// Odmawianie zgody na ciasteczka; `off` – hosty (bez „www.”), na których strona ma pytać sama. None – wyłączone. Od następnego wczytania strony.
pub fn set_consent(off: Option<Vec<String>>) { if CONSENT.with(|c| *c.borrow() == off) { return; } CONSENT.with(|c| *c.borrow_mut() = off); for p in all_profiles() { consent_script(&p); } }
fn consent_script(p: &QWebEngineProfile) {
    let off = CONSENT.with(|c| c.borrow().clone()); let src = off.as_ref().map(|l| format!("{}({},function(){{console.log('%K%x:'+JSON.stringify({{k:'consent'}}))}});", CONSENT_JS.trim_end(), luna_base::json_dumps(&l.iter().map(|x| V::from(&x[..])).collect::<List>().into(), None))).unwrap_or_default(); put(p, CONSENT_ID, &src, APP_WORLD, DocumentReady, true, off.is_some());
}
/// Strona zapyta o ciasteczka jeszcze raz (najpierw dopisz jej host do `off`).
pub fn ask_consent_again(v: &WebView) { v.w.page().runJavaScript_s_i(ASK_AGAIN_JS, APP_WORLD); }
#[doc(hidden)] pub fn test_share(v: &WebView) { v.w.page().runJavaScript_s_i(&with_key(SHARE_JS).replace("%E%", &EVENT), MAIN_WORLD); }
fn share_scripts(p: &QWebEngineProfile) { let on = ON.get().share; put(p, SHARE, SHARE_JS, MAIN_WORLD, DocumentCreation, true, on); put(p, SHARE2, SHARE_IN_JS, APP_WORLD, DocumentCreation, true, on); }
/// Woda na stronie; 0 – brak. `still` – bez ruchu fal.
pub fn set_tide(v: &WebView, level: f64, still: bool) { safe_js(&v.w, &js_fmt(TIDE_JS, &[&format!("{level:.4}"), &still.to_string()])); }
/// Głośność karty 0–1 we wszystkich ramkach; `cb` dostaje liczbę odtwarzaczy z każdej ramki.
pub fn set_volume(v: &WebView, k: f64, cb: impl Fn(i64) + Clone + 'static) { let s = VOL_JS.replace("%V%", &format!("{:.3}", k.clamp(0.0, 1.0))); for f in frames(&v.w.page()) { let cb = cb.clone(); f.runJavaScript_s_i_cb(&s, MAIN_WORLD, move |r| cb(V::from(r).i())); } }
/// Wstrzymuje wszystko, co gra na stronie, i wychodzi z pełnego ekranu.
pub fn pause_page(v: &WebView) { for f in frames(&v.w.page()) { f.runJavaScript_s_i("document.querySelectorAll('video,audio').forEach(function(e){e.pause()});if(document.fullscreenElement)document.exitFullscreen()", APP_WORLD); } }
#[doc(hidden)] pub fn test_map(v: &WebView, cb: impl Fn(V) + 'static) { safe_js_cb(&v.w, "window.__lunaMap?window.__lunaMap.state():''", move |r| cb(r.str().and_then(luna_base::json_loads).unwrap_or_default())); }
