//! Ratunek tekstu: skrypt strony zgłasza dłuższe teksty wpisywane przez użytkownika; po powrocie na stronę wpisuje je z powrotem.
//! Hasła, dane kart, kody i wyszukiwarki są pomijane już na stronie. W oknie prywatnym skryptu nie ma wcale.
use crate::*;
use luna_base::json_loads;
use luna_core::{qt::*, *};
use std::cell::Cell;

/// Od tylu znaków tekst jest zachowywany.
pub const DRAFT_MIN: i64 = 40;
const NAME: &str = "luna-teksty";
const DRAFT_JS: &str = r#"(function(){if(window.__lunaDraft||window!==window.top)return;var K="%K%draft:",MIN=40,MAX=100000,seen=new Map();
var SKIP=/otp|one-time|jednoraz|captcha|kod.?(sms|weryf|autor)|\bpin\b|pesel|iban|passw|has[lł]o|search|szuk|query|cc-|card.?n|cvc|cvv|numer.?karty|(seed|recovery|mnemonic|private|secret|wallet).?(phrase|key)|mnemonic|klucz.?pryw|fraz[aę].?odzysk/;
function lab(e){var t='';if(e.id){try{var l=document.querySelector('label[for="'+CSS.escape(e.id)+'"]');if(l)t=l.textContent}catch(x){}}if(!t&&e.closest&&e.closest('label')&&e.tagName!=='DIV')t=e.closest('label').textContent;
return (t||e.getAttribute('aria-label')||e.getAttribute('placeholder')||e.getAttribute('data-placeholder')||e.getAttribute('title')||'').trim().replace(/\s+/g,' ').slice(0,60)}
function root(t){if(!t||t.nodeType!==1)return null;if(t.tagName==='TEXTAREA')return t;if(t.tagName==='INPUT')return /^(text|)$/.test((t.getAttribute('type')||'').toLowerCase())?t:null;
if(!t.isContentEditable)return null;while(t.parentElement&&t.parentElement.isContentEditable)t=t.parentElement;return t}
function ok(e){if(e.readOnly||e.disabled)return false;var a=(e.getAttribute('autocomplete')||'').toLowerCase();if(e.tagName==='INPUT'&&a==='off')return false;
return !SKIP.test((a+' '+(e.getAttribute('name')||'')+' '+(e.id||'')+' '+(e.getAttribute('role')||'')+' '+lab(e)).toLowerCase())}
function get(e){return e.tagName==='TEXTAREA'||e.tagName==='INPUT'?e.value:(e.innerText||'').replace(/\n$/,'')}
function base(e){var i=e.id||'';if(/:|\d{3}/.test(i))i='';return (e.tagName==='TEXTAREA'?'t':e.tagName==='INPUT'?'i':'e')+':'+(e.getAttribute('name')||i||e.getAttribute('aria-label')||e.getAttribute('placeholder')||'')}
function docs(){var o=[document];[].forEach.call(document.querySelectorAll('iframe'),function(f){try{if(f.contentDocument&&f.contentDocument.body&&f.contentDocument.body.isContentEditable)o.push(f.contentDocument)}catch(x){}});return o}
function all(){var o=[],n=0;function walk(r){[].forEach.call(r.querySelectorAll('*'),function(e){if(++n>30000)return;if(e.shadowRoot)walk(e.shadowRoot);if(/^(TEXTAREA|INPUT)$/.test(e.tagName)||(e.isContentEditable&&!(e.parentElement&&e.parentElement.isContentEditable))){var f=root(e);if(f&&ok(f))o.push(f)}})}
docs().forEach(function(d){if(d!==document)o.push(d.body);else walk(d)});return o}
function key(e){var b=base(e),i=0,l=all();for(var j=0;j<l.length;j++){if(l[j]===e)return b+'#'+i;if(base(l[j])===b)i++}return b+'#0'}
function say(d){d.u=location.href;console.log(K+JSON.stringify(d))}
function send(e){var s=seen.get(e);if(!s)return;clearTimeout(s.t);s.t=0;var v=get(e).slice(0,MAX);if(v===s.v)return;if(v.trim().length<MIN){if(s.v){s.v='';say({k:'gone',key:s.k})}return}s.v=v;say({k:'put',key:s.k,label:lab(e),text:v})}
function typed(ev){if(!ev.isTrusted)return;var e=root((ev.composedPath&&ev.composedPath()[0])||ev.target);if(!e||!ok(e))return;var s=seen.get(e);if(!s){if(get(e).length<MIN)return;s={k:key(e),v:'',t:0};seen.set(e,s)}
if(!s.t)s.t=setTimeout(function(){s.t=0;send(e)},get(e).length>20000?3000:700)}
function flush(){seen.forEach(function(s,e){send(e)})}
function sent(){flush();seen.forEach(function(s,e){if(s.v)say({k:'sent',key:s.k})})}
function later(){var had=[];seen.forEach(function(s,e){send(e);if(s.v)had.push(e)});if(had.length)setTimeout(function(){had.forEach(function(e){var s=seen.get(e);if(s&&s.v&&(!e.isConnected||!get(e).trim())){s.v='';say({k:'sent',key:s.k})}})},1500)}
function watch(d){d.addEventListener('input',typed,true);d.addEventListener('submit',function(e){if(e.target&&e.target.querySelectorAll)sent()},true);
d.addEventListener('click',function(e){if(e.isTrusted&&e.target.closest&&e.target.closest('button,input[type=submit],[role=button],a'))later()},true);d.addEventListener('keydown',function(e){if(e.isTrusted&&e.key==='Enter')later()},true)}
watch(document);addEventListener('pagehide',flush);document.addEventListener('visibilitychange',function(){if(document.hidden)flush()});
addEventListener('blur',function(){setTimeout(function(){var f=document.activeElement;if(f&&f.tagName==='IFRAME')try{var d=f.contentDocument;if(d&&d.body&&d.body.isContentEditable&&!d.__lunaDraft){d.__lunaDraft=1;watch(d)}}catch(x){}},0)});
function put(e,v){var d=e.ownerDocument,w=d.defaultView;e.scrollIntoView({block:'center'});e.focus();var ed=!/^(TEXTAREA|INPUT)$/.test(e.tagName);
if(ed){var r=d.createRange();r.selectNodeContents(e);var s=w.getSelection();s.removeAllRanges();s.addRange(r)}else e.select();
try{d.execCommand('insertText',false,v)}catch(x){}
if(!ed&&get(e).replace(/\r/g,'')!==v.replace(/\r/g,'')){Object.getOwnPropertyDescriptor((e.tagName==='INPUT'?w.HTMLInputElement:w.HTMLTextAreaElement).prototype,'value').set.call(e,v);e.dispatchEvent(new Event('input',{bubbles:true}));e.dispatchEvent(new Event('change',{bubbles:true}))}
else if(ed&&!get(e).trim()){e.innerText=v;e.dispatchEvent(new Event('input',{bubbles:true}))}
var ok=!!get(e).trim();if(ok)seen.set(e,{k:key(e),v:get(e),t:0});return ok}
window.__lunaDraft={state:function(H){var o={},T=H.length&&document.body?document.body.innerText.replace(/\s+/g," "):"";all().forEach(function(e){o[key(e)]=get(e).trim().length});var p=[].some.call(document.querySelectorAll('input[type=password]'),function(i){return i.getBoundingClientRect().width>0});
return JSON.stringify({f:o,p:p,h:H.map(function(h){return T.indexOf(h)>=0}),x:/sesja (wygas|zako)|session (has )?(expired|timed)|zaloguj si[eę] ponownie|log ?in again|token (wygas|expired|mismatch)|csrf/i.test((document.body?document.body.innerText:'').slice(0,6000))})},
put:function(k,v){var l=all().filter(function(e){return key(e)===k});return l.length&&!get(l[0]).trim()?put(l[0],v):false}};
})();"#;

thread_local! { static ON: Cell<bool> = const { Cell::new(true) }; }
/// Skrypt w profilu zgodnie z przełącznikiem „Ratunek tekstu”.
pub(crate) fn draft_script(p: &QWebEngineProfile) {
    let c = p.scripts(); for s in c.find(NAME) { c.remove(&s); } if p.isOffTheRecord() || !ON.with(Cell::get) { return; }
    let s = QWebEngineScript::new(); s.setName(NAME); s.setSourceCode(&with_key(DRAFT_JS)); s.setWorldId(APP_WORLD); s.setInjectionPoint(QWebEngineScriptE::InjectionPoint::DocumentReady); s.setRunsOnSubFrames(false); c.insert(&s);
}
/// Włącza albo wyłącza śledzenie wpisywanego tekstu we wszystkich profilach (od następnego wczytania strony).
pub fn set_drafts(on: bool) { if ON.with(|x| x.replace(on)) != on { for p in all_profiles() { draft_script(&p); } } }
/// Pola tekstowe na stronie: {"f": {pole: długość}, "p": jest pole hasła, "x": strona mówi o wygaśnięciu sesji, "h": które z `heads` widać w treści}; Null – skryptu nie ma.
pub fn draft_state(v: &WebView, heads: &[String], cb: impl Fn(V) + 'static) { safe_js_cb(&v.w, &js_fmt("window.__lunaDraft?window.__lunaDraft.state(%s):''", &[&js_str(heads.to_vec())]), move |r| cb(r.str().and_then(json_loads).unwrap_or_default())); }
/// Wpisuje zachowany tekst w puste pole; cb(false) – pola nie ma albo nie jest już puste.
pub fn draft_restore(v: &WebView, key: &str, text: &str, cb: impl Fn(bool) + 'static) { safe_js_cb(&v.w, &js_fmt("window.__lunaDraft?window.__lunaDraft.put(%s,%s):false", &[&js_str(key), &js_str(text)]), move |r| cb(r.truthy())); }
