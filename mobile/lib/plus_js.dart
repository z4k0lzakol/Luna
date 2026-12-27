// Skrypty stron dla nowszych funkcji (na komputerze: rust/page/src/zgoda.js, tnij.js, clips.rs i luna/src/recall.rs).
import 'dart:convert';

import 'package:flutter/services.dart' show rootBundle;

String _zgoda = '';
Future<void> loadPlusScripts() async {
  try {
    _zgoda = (await rootBundle.loadString('assets/zgoda.js')).trimRight();
  } catch (_) {}
}

/// Ciasteczka bez pytania. O wyjątki strona pyta Lunę przy każdym wczytaniu, więc zmiana w ustawieniach działa od razu.
String get refuseScript => _zgoda.isEmpty
    ? ''
    : '''(function(){var done=0;function go(){var f=window.flutter_inappwebview;if(done||!f||!f.callHandler)return;done=1;
Promise.resolve(f.callHandler('lunaZgoda','?')).then(function(l){if(Array.isArray(l))$_zgoda(l,function(){f.callHandler('lunaZgoda','!')})})}
go();if(!done)addEventListener('flutterInAppWebViewPlatformReady',go,{once:true})})()''';

/// Usuwa zapamiętaną odpowiedź strony i wczytuje ją od nowa, żeby zapytała sama.
const askAgainScript = r'''(function(){var R=/consent|optanon|didomi|cookie.?(law|notice|yes|script|first|bot|policy|info|ack|accept|hub)|gdpr|rodo|usercentrics|^uc_|iubenda|^_iub|klaro|tarteaucitron|borlabs|cmplz|cky|osano|^cmp|SOCS|notice_(gdpr|pref|beh)|zgod|axeptio|moove|termly|^_sp_(v1|user|enable)/i,h=location.hostname.split('.');
document.cookie.split(';').forEach(function(c){var n=c.split('=')[0].trim();if(!R.test(n))return;for(var i=-1;i<h.length-1;i++)document.cookie=n+'=;expires=Thu, 01 Jan 1970 00:00:00 GMT;path=/'+(i<0?'':';domain=.'+h.slice(i).join('.'))});
[localStorage,sessionStorage].forEach(function(s){Object.keys(s).filter(function(k){return R.test(k)}).forEach(function(k){s.removeItem(k)})});location.reload()})()''';

/// Wskazywanie kawałka strony palcem: dotknięcie zaznacza, reszta przygasa, strona dalej się przewija.
const clipPickScript = r'''(function(){if(window.__lunaTnij)window.__lunaTnij.stop();var D=document,R=D.documentElement,el=null,box=D.createElement('luna-ramka');
box.style.cssText='all:initial;position:fixed;box-sizing:border-box;z-index:2147483647;pointer-events:none;border:2px solid #efe9d8;border-radius:12px;box-shadow:0 0 0 200vmax rgba(8,8,8,.62);display:none';R.appendChild(box);
function grow(e){while(e&&e.parentElement&&e!==D.body){var r=e.getBoundingClientRect();if(e.namespaceURI==='http://www.w3.org/1999/xhtml'&&r.width>=140&&r.height>=48&&getComputedStyle(e).display!=='inline')break;e=e.parentElement}
while(e&&e.parentElement&&e.parentElement!==D.body){var a=e.getBoundingClientRect(),b=e.parentElement.getBoundingClientRect();if(Math.abs(a.width-b.width)<3&&Math.abs(a.height-b.height)<3)e=e.parentElement;else break}return e}
function show(){if(!el||!el.isConnected){box.style.display='none';return}var r=el.getBoundingClientRect(),m=4,q=parseFloat(getComputedStyle(el).borderTopLeftRadius)||0,s=box.style;s.display='block';s.left=r.left-m+'px';s.top=r.top-m+'px';s.width=r.width+2*m+'px';s.height=r.height+2*m+'px';s.borderRadius=Math.min(26,Math.max(6,q+m))+'px'}
function tell(){show();window.flutter_inappwebview.callHandler('lunaKafelek',!!el)}
function tap(e){e.preventDefault();e.stopImmediatePropagation();if(e.type!=='click')return;var x=grow(D.elementFromPoint(e.clientX,e.clientY));if(x&&x!==D.body&&x!==R){el=x;tell()}}
function hush(e){e.stopImmediatePropagation()}
var A=['click','dblclick','auxclick','contextmenu','mousedown','mouseup'],B=['touchstart','touchend','pointerdown','pointerup'];
A.forEach(function(k){addEventListener(k,tap,{capture:true,passive:false})});B.forEach(function(k){addEventListener(k,hush,{capture:true,passive:true})});addEventListener('scroll',show,true);addEventListener('resize',show);
function path(e){var p=[],n=e;while(n&&n.nodeType===1&&n!==R){if(n!==e&&n.id&&/^[a-zA-Z][\w-]{1,40}$/.test(n.id)&&!/\d{3,}/.test(n.id)&&D.querySelectorAll('#'+CSS.escape(n.id)).length===1){p.unshift('#'+CSS.escape(n.id));break}var k=1,q=n;while((q=q.previousElementSibling))if(q.tagName===n.tagName)k++;p.unshift(n.tagName.toLowerCase()+(n===D.body?'':':nth-of-type('+k+')'));n=n.parentElement}return p.join(' > ')}
function name(e){if(e.id&&!/\d{3,}/.test(e.id)&&D.querySelectorAll('#'+CSS.escape(e.id)).length===1)return'#'+CSS.escape(e.id);var c=Array.from(e.classList).filter(function(x){return!/\d{3,}|active|hover|open|selected|focus/i.test(x)}).slice(0,3);return e.tagName.toLowerCase()+c.map(function(x){return'.'+CSS.escape(x)}).join('')}
window.__lunaTnij={stop:function(){A.forEach(function(k){removeEventListener(k,tap,true)});B.forEach(function(k){removeEventListener(k,hush,true)});removeEventListener('scroll',show,true);removeEventListener('resize',show);box.remove();window.__lunaTnij=null},
wider:function(){if(!el)return;var r=el.getBoundingClientRect(),p=el.parentElement;while(p&&p!==D.body){var q=p.getBoundingClientRect();if(q.width>r.width+3||q.height>r.height+3)break;p=p.parentElement}if(p&&p!==D.body&&p!==R){el=p;tell()}},
place:function(){if(!el)return'';var s=name(el),i=0,r=el.getBoundingClientRect();try{i=[].indexOf.call(D.querySelectorAll(s),el)}catch(z){}return JSON.stringify({sel:s,idx:Math.max(i,0),alt:path(el),x:r.left,y:r.top,w:r.width,h:r.height,iw:innerWidth,ih:innerHeight,sx:scrollX,sy:scrollY})}}})()''';

const _find = r'''(function(){var s=%s,a=%a,i=%i,e=null,m;try{m=document.querySelectorAll(s);if(m.length===1)e=m[0]}catch(z){}if(!e&&a)try{e=document.querySelector(a)}catch(z){}if(!e&&m&&m.length)e=m[i]||null;if(!e)return '';
var r=e.getBoundingClientRect();if(r.top<0||r.bottom>innerHeight||r.left<0||r.right>innerWidth)e.scrollIntoView({block:r.height>innerHeight?'start':'center',inline:'center',behavior:'instant'});r=e.getBoundingClientRect();
for(var k=0;k<4;k++){var hit=0;[.08,.5,.92].forEach(function(fx){[.1,.5,.9].forEach(function(fy){var t=document.elementFromPoint(r.left+r.width*fx,Math.min(innerHeight-2,r.top+r.height*fy));if(!t||e.contains(t)||t.contains(e))return;for(;t.parentElement&&!t.parentElement.contains(e);)t=t.parentElement;t.style.setProperty('visibility','hidden','important');hit=1})});if(!hit)break}
var wait=[].some.call(e.querySelectorAll('img'),function(x){return !x.complete});return JSON.stringify({x:r.left,y:r.top,w:r.width,h:r.height,ih:innerHeight,iw:innerWidth,sx:scrollX,sy:scrollY,wait:wait,n:(e.innerText||'').length})})()''';

/// Znajduje przypięty kawałek na wczytanej w tle stronie i podaje jego miejsce.
String clipFindScript(String sel, String alt, int idx) => _find.replaceFirst('%i', '$idx').replaceFirst('%a', jsonEncode(alt)).replaceFirst('%s', jsonEncode(sel));

/// Tekst strony; pusty, gdy widać na niej pole hasła albo karty płatniczej.
const readPageScript = r'''(function(){var l=document.querySelectorAll('input[type=password],input[autocomplete^=cc-]');for(var i=0;i<l.length;i++)if(l[i].getClientRects().length)return '';
var m=document.querySelector('article')||document.querySelector('main,[role=main]')||document.body,t=(m&&m.innerText||'').trim();if(t.length<400&&document.body)t=document.body.innerText.trim();return JSON.stringify({title:document.title,url:location.href,text:t.slice(0,24000)})})()''';

/// Przewija do zdania i podświetla je, nie zmieniając strony; na treść doczytywaną czeka kilka sekund. Dotknięcie gasi podświetlenie.
String showReadScript(String sentence, String words) => _show.replaceFirst('%w', jsonEncode(words)).replaceFirst('%s', jsonEncode(sentence));
const _show = r'''(function(S,H){var end=Date.now()+7000;function n(s){return s.replace(/\s+/g,' ').trim().toLowerCase()}S=n(S);H=n(H);
function go(){if(!document.body)return setTimeout(go,300);var w=document.createTreeWalker(document.body,4,{acceptNode:function(x){var p=x.parentElement;return p&&!/^(SCRIPT|STYLE|NOSCRIPT|TEXTAREA|TITLE)$/.test(p.tagName)?1:2}}),N=[],O=[],s='',x,sp=true;
while((x=w.nextNode())&&s.length<800000){var v=x.nodeValue;for(var i=0;i<v.length;i++){var c=v[i];if(/\s/.test(c)){if(sp)continue;sp=true;c=' '}else{sp=false;var k=c.toLowerCase();if(k.length===1)c=k}s+=c;N.push(x);O.push(i)}}
function range(t){for(var p=t?s.indexOf(t):-1;p>=0;p=s.indexOf(t,p+1)){var r=document.createRange();r.setStart(N[p],O[p]);r.setEnd(N[p+t.length-1],O[p+t.length-1]+1);if(r.getClientRects().length)return r}}
var r=range(S)||range(H);if(!r){if(Date.now()<end)setTimeout(go,500);return}r.startContainer.parentElement.scrollIntoView({block:'center',behavior:'instant'});var b=r.getBoundingClientRect();if(b.top<60||b.bottom>innerHeight-60)scrollBy({top:b.top-innerHeight/2,behavior:'instant'});
try{if(!CSS.highlights)return;if(!window.__lunaTu){window.__lunaTu=new CSSStyleSheet();window.__lunaTu.replaceSync('::highlight(luna-tu){background-color:#ffe27a;color:#1c1a14}');document.adoptedStyleSheets=[...document.adoptedStyleSheets,window.__lunaTu]}CSS.highlights.set('luna-tu',new Highlight(r));setTimeout(function(){addEventListener('pointerdown',function(){CSS.highlights.delete('luna-tu')},{once:true,capture:true})},400)}catch(e){}}
go()})(%s,%w)''';
