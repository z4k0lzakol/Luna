/* Żywy kafelek: wskazywanie kawałka strony. Reszta przygasa, klik przypina, Esc anuluje. */
(function(X,Y,LOW,say){if(window.__lunaTnij)window.__lunaTnij();var D=document,R=D.documentElement,calm=matchMedia('(prefers-reduced-motion:reduce)').matches;
function el(css,t){var e=D.createElement('div');e.style.cssText=css;if(t)e.textContent=t;return e}
var host=el('all:initial;position:fixed;inset:0;z-index:2147483647;cursor:pointer'),s=host.attachShadow({mode:'closed'});
var box=el('position:fixed;box-sizing:border-box;border:2px solid #efe9d8;border-radius:12px;box-shadow:0 0 0 200vmax rgba(8,8,8,.66);pointer-events:none;'+(calm?'':'transition:left .14s,top .14s,width .14s,height .14s'));
var pill=el('position:fixed;left:50%;bottom:26px;transform:translateX(-50%);background:#161615;color:#f3f0e6;border:1px solid #34332f;border-radius:13px;padding:12px 22px;font:500 14px/20px Inter,"Segoe UI",system-ui,sans-serif;white-space:nowrap;pointer-events:none;box-shadow:0 14px 44px rgba(0,0,0,.5)','Kliknij, żeby przypiąć');
var esc=el('display:inline-block;margin-left:14px;color:#8f8b80;font-weight:400','Esc anuluje');pill.append(esc);s.append(box,pill);R.append(host);
var cur=null;
function at(x,y){host.style.pointerEvents='none';var e=D.elementFromPoint(x,y);host.style.pointerEvents='auto';return e}
/* mały napis to za mało na kafelek: rośniemy do najbliższego bloku, który ma sens sam */
function grow(e){while(e&&e.parentElement&&e!==D.body){var r=e.getBoundingClientRect(),p=e.parentElement.getBoundingClientRect();if(e.namespaceURI==='http://www.w3.org/1999/xhtml'&&r.width>=150&&r.height>=56&&getComputedStyle(e).display!=='inline')break;if(p.width>innerWidth*.98&&p.height>innerHeight*1.5&&r.width>=60&&r.height>=24)break;e=e.parentElement}
while(e&&e.parentElement&&e.parentElement!==D.body){var a=e.getBoundingClientRect(),b=e.parentElement.getBoundingClientRect();if(Math.abs(a.width-b.width)<3&&Math.abs(a.height-b.height)<3)e=e.parentElement;else break}return e}
function show(e){if(!e||e===D.body||e===R)return;cur=e;var r=e.getBoundingClientRect(),m=4;box.style.left=r.left-m+'px';box.style.top=r.top-m+'px';box.style.width=r.width+2*m+'px';box.style.height=r.height+2*m+'px';var q=parseFloat(getComputedStyle(e).borderTopLeftRadius)||0;box.style.borderRadius=Math.min(26,Math.max(6,q+m))+'px'}
var mx=X,my=Y;function move(e){stop(e);mx=e.clientX;my=e.clientY;show(grow(at(mx,my)))}
function scrolled(){show(grow(at(mx,my)))}
function stop(e){if(e.cancelable)e.preventDefault();e.stopImmediatePropagation()}
function path(e){var p=[],n=e;while(n&&n.nodeType===1&&n!==R){if(n!==e&&n.id&&/^[a-zA-Z][\w-]{1,40}$/.test(n.id)&&!/\d{3,}/.test(n.id)&&D.querySelectorAll('#'+CSS.escape(n.id)).length===1){p.unshift('#'+CSS.escape(n.id));break}var k=1,q=n;while((q=q.previousElementSibling))if(q.tagName===n.tagName)k++;p.unshift(n.tagName.toLowerCase()+(n===D.body?'':':nth-of-type('+k+')'));n=n.parentElement}return p.join(' > ')}
function name(e){if(e.id&&!/\d{3,}/.test(e.id)&&D.querySelectorAll('#'+CSS.escape(e.id)).length===1)return'#'+CSS.escape(e.id);var c=Array.from(e.classList).filter(function(x){return!/\d{3,}|active|hover|open|selected|focus/i.test(x)}).slice(0,3);return e.tagName.toLowerCase()+c.map(function(x){return'.'+CSS.escape(x)}).join('')}
function end(){['pointermove','pointerdown','pointerup','mousedown','mouseup','contextmenu','dblclick','auxclick'].forEach(function(t){removeEventListener(t,t==='pointermove'?move:stop,true)});removeEventListener('click',click,true);removeEventListener('keydown',key,true);removeEventListener('scroll',scrolled,true);host.remove();delete window.__lunaTnij}
function click(e){stop(e);if(!cur){return}if(e.clientX||e.clientY){mx=e.clientX;my=e.clientY;show(grow(at(mx,my)))}var c=cur;end();requestAnimationFrame(function(){setTimeout(function(){var r=c.getBoundingClientRect(),sel=name(c),i=0;try{i=[].indexOf.call(D.querySelectorAll(sel),c)}catch(z){}
say({sel:sel,idx:Math.max(i,0),alt:path(c),x:r.left,y:r.top,w:r.width,h:r.height,vw:innerWidth,vh:innerHeight})},60)})}
function key(e){if(e.key==='Escape'){stop(e);end();say({off:1})}else if(e.key==='Enter'){click(e)}}
['pointermove','pointerdown','pointerup','mousedown','mouseup','contextmenu','dblclick','auxclick'].forEach(function(t){addEventListener(t,t==='pointermove'?move:stop,{capture:true,passive:false})});
addEventListener('click',click,true);addEventListener('keydown',key,true);addEventListener('scroll',scrolled,true);window.__lunaTnij=end;show(grow(at(X,Y)))})
