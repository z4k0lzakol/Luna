/* Ciasteczka bez pytania: Luna odmawia zgody w okienkach, które rozpoznaje. Zgody nie klika nigdy. Ten sam plik jest w aplikacji na telefon. */
(function(OFF,say){if(window.__lunaZgoda)return;window.__lunaZgoda=1;var W=window,D=document,main=W===W.top,ao=location.ancestorOrigins,host=location.hostname;
try{if(!main&&ao&&ao.length)host=new URL(ao[ao.length-1]).hostname}catch(e){}host=host.replace(/^www\./,'');
if(!/^http/.test(location.protocol)||!host||OFF.some(function(h){return host===h||host.endsWith('.'+h)}))return;
if(!main&&!/consent|cmp|privacy|gdpr|cookie|sourcepoint|trustarc|usercentrics|didomi|zgod/i.test(location.href))return;
/* znane okienka: [okno, odmowa, wejście w ustawienia, zapis po wyłączeniu wszystkich zgód] */
var K=[['#onetrust-banner-sdk,#onetrust-pc-sdk','#onetrust-reject-all-handler,.ot-pc-refuse-all-handler','#onetrust-pc-btn-handler','.save-preference-btn-handler'],
['#CybotCookiebotDialog','#CybotCookiebotDialogBodyButtonDecline,#CybotCookiebotDialogBodyLevelButtonLevelOptinDeclineAll'],
['#didomi-popup,#didomi-notice,.didomi-popup-container','#didomi-notice-disagree-button,.didomi-continue-without-agreeing'],
['#usercentrics-root,#usercentrics-cmp-ui','[data-testid=uc-deny-all-button],#deny,.uc-deny-button'],['.cky-consent-container,.cky-modal','.cky-btn-reject'],
['#cmplz-cookiebanner-container,.cmplz-cookiebanner','.cmplz-deny'],['#BorlabsCookieBox,#BorlabsCookieEntranceA11YE','._brlbs-refuse-btn a,.brlbs-btn-accept-only-essential'],['.klaro .cookie-notice,.klaro .cookie-modal','.cm-btn-decline,.cn-decline'],
['.cookiefirst-root','[data-cookiefirst-action=reject]'],['.osano-cm-window','.osano-cm-denyAll,.osano-cm-deny'],['#iubenda-cs-banner','.iubenda-cs-reject-btn'],['#shopify-pc__banner','#shopify-pc__banner__btn-decline'],
['#cookiescript_injected','#cookiescript_reject'],['#termly-code-snippet-support','[data-tid=banner-decline]'],['#moove_gdpr_cookie_info_bar','.moove-gdpr-infobar-reject-btn'],['#cookie-notice','#cn-refuse-cookie'],
['.ccm-root,#ccm-widget','.ccm--decline-cookies'],['#cmpbox','#cmpwelcomebtnno a,.cmpboxbtnno'],['#tarteaucitronAlertBig','#tarteaucitronAllDenied2'],['#ccc','#ccc-reject-settings,#ccc-notify-reject'],['#truste-consent-track,#consent_blackbar','#truste-consent-required'],
['#rasp_cmp','','.cmp-intro_rejectAll'],['form.rodo-popup','.rodo-popup-reject','.rodo-popup-main-settings'],['#cookie-consent','','.btn--settings','.btn--save'],['#qc-cmp2-container',''],['#CXQnmb','#W0wltc'],['ytd-consent-bump-v2-lightbox',''],['.fc-consent-root','.fc-cta-do-not-consent'],['#cookie-law-info-bar','#cookie_action_close_header_reject'],['.sp_message_container,.message-container','.sp_choice_type_13'],['.cc-window','.cc-deny']];
if(/^consent\.(google|youtube)\./.test(host))K.push(['form','']);
var NO=/^(nie(,)? (zgadzam się|wyrażam zgody|akceptuję|dziękuję)|odrzu[cć]|odmów|odmaw|odmow|tylko (niezbędne|konieczne|wymagane)|(za)?akceptuj(ę)? (tylko|jedynie|wyłącznie) |zezwól (tylko|jedynie) |zgadzam się tylko na niezbędne|kontynuuj bez|przejdź (dalej )?bez|używaj tylko niezbędnych|reject|decline|deny|refuse|disagree|i (disagree|refuse|decline|do not (agree|accept|consent))|do not (consent|accept|agree)|don.t (accept|allow)|no,? thanks|only (allow |accept |use )?(necessary|essential|required|strictly)|(strictly )?(necessary|essential|required)( cookies)? only|(use|accept|allow) (only )?(strictly )?(necessary|essential|required)|continue without|alles? (ablehnen|verweigern|weigeren)|ablehnen|nur (notwendige|essenzielle|erforderliche|technisch)|nicht zustimmen|weigeren|alleen noodzakelijke|(tout|je) refuse|refuser|continuer sans|rechazar|solo (las )?necesarias|rifiuta|continua senza|rejeitar|recusar|odmítn|odmietn|pouze nezbytné|len nevyhnutné|відхил|лише необхідні|avvisa|afvis|avvis|endast nödvändiga|kun nødvendige)/i;
/* płatność, wyjście ze strony i „zgadzam się na wszystko” – tego Luna nie kliknie, nawet gdy zaczyna się od odmowy */
var BAD=/subskr|abonam|zapłac|zapłać|płac[ęi]|płać|płatn|opłat|dowiedzie|learn more|kup |subscri|purchase|\bpay\b|premium|opuść|wyjdź|\bleave\b|\bexit\b|abonn|kaufen|konto|account/i,ALL=/^(za)?akceptuj( wszyst|ę wszyst|$|ę$)|^zgadzam się$|^zgoda$|^przejdź do serwisu$|accept all|allow all|agree to all|^(i )?(accept|agree|allow|ok)$|alle akzeptieren|tout accepter/i;
var YES=/akceptuj|zgadzam|zgoda|wyrażam|zezw|przejdź do serwisu|accept|allow|agree|got it|\bok\b|zustimmen|akzeptier|accepter|aceptar|accetta|aceitar|přijm|souhlas|прийн/i,TOPIC=/cookie|ciastecz|consent|zgod[ayę]|przetwarzani\w* (\w+ ){0,3}danych|zaufan\w+ partner|gdpr|rodo/i;
var BTN='button,[role=button],input[type=button],input[type=submit],a',ANY='dialog[open],[role=dialog],[role=alertdialog],[aria-modal=true],[id*=cookie i],[class*=cookie i],[id*=consent i],[class*=consent i],[id*=gdpr i],[class*=gdpr i],[id*=rodo i],[class*=rodo i],[id*=zgod i],[class*=zgod i],[id*=privacy i],[class*=privacy i],[id*=cmp i],[class*=cmp- i]';
function seen(e){if(!e||!e.isConnected)return false;var r=e.getBoundingClientRect();return r.width>1&&r.height>1&&(!e.checkVisibility||e.checkVisibility({opacityProperty:true,visibilityProperty:true}))}
function deep(e){return e.shadowRoot||e}
function text(b){return((b.innerText||b.value||'').trim()||b.getAttribute('aria-label')||b.title||'').replace(/\s+/g,' ').trim()}
function safe(b,t){return t.length<70&&!BAD.test(t)&&!ALL.test(t)&&!(b.tagName==='A'&&!/^(#|javascript:|$)/.test(b.getAttribute('href')||''))}
function pick(r){var l=deep(r).querySelectorAll(BTN);for(var i=0;i<l.length&&i<400;i++){var t=text(l[i]);if(t&&NO.test(t)&&safe(l[i],t)&&seen(l[i]))return l[i]}return null}
function agrees(r){return Array.prototype.some.call(deep(r).querySelectorAll(BTN),function(b){return YES.test(text(b))})}
function floats(e,n){for(var i=0;e&&e!==D.body&&i<(n||5);i++,e=e.parentElement||e.getRootNode().host){if(/dialog/.test(e.getAttribute('role')||'')||e.tagName==='DIALOG'||e.getAttribute('aria-modal')==='true')return true;var p=getComputedStyle(e).position;if(p==='fixed'||p==='sticky')return true}return false}
var end=Date.now()+25000,t=0,tries=0,opened=false,over=false,ob,last=null;
function stop(){over=true;if(ob)ob.disconnect();removeEventListener('pointerdown',user,true)}
/* ktoś sam klika w okienko – Luna się nie wtrąca */
function user(e){if(e.isTrusted&&last&&e.composedPath().indexOf(last)>=0)stop()}
function gone(r,n){if(over)return;if(!seen(r)||(r.shadowRoot&&!pick(r)&&!agrees(r))){stop();say();return}if(n<20)setTimeout(gone,150,r,n+1);else later()}
function press(r,b){tries++;last=r;setTimeout(function(){if(over||!seen(b))return later();b.click();setTimeout(gone,200,r,0)},140)}
function known(){for(var i=0;i<K.length;i++){var l=D.querySelectorAll(K[i][0]);for(var j=0;j<l.length;j++){var r=l[j];last=last||r;if(!seen(r)&&!r.shadowRoot)continue;var q=K[i][1]?deep(r).querySelectorAll(K[i][1]):[],b=null;
for(var m=0;m<q.length&&!b;m++)if(seen(q[m])&&safe(q[m],text(q[m])))b=q[m];b=b||pick(r);if(b)return[r,b];
if(K[i][3]&&opened){var s=deep(r).querySelector(K[i][3]);if(seen(s)){r.querySelectorAll('input[type=checkbox]:checked:not(:disabled)').forEach(function(x){x.click()});return[r,s]}}
if(K[i][2]&&!opened){var o=deep(r).querySelector(K[i][2]);if(seen(o)){opened=true;o.click();return later()}}}}}
function other(){var l=D.querySelectorAll(ANY);for(var i=0;i<l.length&&i<80;i++){var r=l[i];if(r===D.body||r===D.documentElement||!seen(r)||!floats(r))continue;var x=r.innerText||'';if(x.length<20||x.length>9000||!TOPIC.test(x))continue;last=r;var b=pick(r);if(b&&agrees(r))return[r,b]}}
/* okienka w drzewie cienia nieznanych elementów */
function shade(){var l=D.querySelectorAll('*'),n=0;for(var i=0;i<l.length&&n<40;i++){var r=l[i];if(!r.shadowRoot)continue;n++;if(!TOPIC.test(r.shadowRoot.textContent||''))continue;var b=pick(r);if(b&&agrees(r)&&floats(b,14))return[r,b]}}
function go(){t=0;if(over)return;if(Date.now()>end||tries>3)return stop();var f=known()||(over?null:other()||shade());if(f)press(f[0],f[1])}
function later(){if(!t&&!over)t=setTimeout(go,350)}
addEventListener('pointerdown',user,true);ob=new MutationObserver(later);ob.observe(D.documentElement,{childList:true,subtree:true,attributes:true,attributeFilter:['class','style','open','hidden']});go();[600,1500,3000,6000].forEach(function(n){setTimeout(later,n)});setTimeout(stop,25500)})
