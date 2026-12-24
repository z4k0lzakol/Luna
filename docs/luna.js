// Strona Luny: Księżyc (WebGL), okno do wypróbowania i ruch przy przewijaniu. Bez bibliotek i bez połączeń z innymi serwerami.
(() => {
"use strict";
const $ = (s, r = document) => r.querySelector(s), $$ = (s, r = document) => [...r.querySelectorAll(s)];
const root = document.documentElement, PL = root.lang !== "en", calm = matchMedia("(prefers-reduced-motion: reduce)");
const clamp = (x, a, b) => Math.min(b, Math.max(a, x)), mix = (a, b, t) => a + (b - a) * t, ease = t => t * t * (3 - 2 * t);
root.classList.add("js");

/* ---------- prawdziwa faza Księżyca (J. Meeus, wzór skrócony): kąt 0 = nów, 180 = pełnia ---------- */
function moonAngle(date) {
  const T = (date / 864e5 + 2440587.5 - 2451545) / 36525, r = Math.PI / 180;
  const D = 297.8501921 + 445267.1114034 * T, M = 357.5291092 + 35999.0502909 * T, m = 134.9633964 + 477198.8675055 * T, s = x => Math.sin(x * r);
  const a = D + 6.289 * s(m) - 2.1 * s(M) + 1.274 * s(2 * D - m) + .658 * s(2 * D) + .214 * s(2 * m) + .11 * s(D);
  return ((a % 360) + 360) % 360;
}
const lit = a => (1 - Math.cos(a * Math.PI / 180)) / 2;
function phaseName(a) {
  const n = PL ? ["nów", "przybywający sierp", "pierwsza kwadra", "przybywający Księżyc", "pełnia", "ubywający Księżyc", "ostatnia kwadra", "ubywający sierp"]
               : ["new moon", "waxing crescent", "first quarter", "waxing gibbous", "full moon", "waning gibbous", "last quarter", "waning crescent"];
  const near = (x, w) => Math.abs(((a - x + 540) % 360) - 180) < w;
  return near(0, 7) ? n[0] : near(90, 6) ? n[2] : near(180, 9) ? n[4] : near(270, 6) ? n[6] : a < 90 ? n[1] : a < 180 ? n[3] : a < 270 ? n[5] : n[7];
}
/** Kształt oświetlonej części tarczy (SVG, środek 12,12). */
function phasePath(a, R = 9) {
  const k = Math.cos(a * Math.PI / 180), wax = a < 180, rx = Math.abs(k) * R;
  return `M12 ${12 - R}A${R} ${R} 0 0 ${wax ? 1 : 0} 12 ${12 + R}A${rx.toFixed(2)} ${R} 0 0 ${(k > 0) === wax ? 0 : 1} 12 ${12 - R}Z`;
}
const today = moonAngle(Date.now());
$$("[data-dzis]").forEach(e => e.textContent = PL ? `Dziś: ${phaseName(today)}, oświetlone ${Math.round(lit(today) * 100)}% tarczy` : `Tonight: ${phaseName(today)}, ${Math.round(lit(today) * 100)}% lit`);
$$("[data-faza]").forEach(e => e.setAttribute("d", phasePath(+e.dataset.faza)));

/* ---------- gwiazdy: rysowane raz ---------- */
const stars = $("#gwiazdy");
function drawStars() {
  const d = Math.min(devicePixelRatio || 1, 2), w = innerWidth, h = innerHeight, c = stars.getContext("2d"); stars.width = w * d; stars.height = h * d; c.scale(d, d);
  let s = 7; const rnd = () => (s = (s * 16807) % 2147483647) / 2147483647;
  for (let i = 0, n = Math.round(w * h / 5200); i < n; i++) { const b = rnd() ** 4; c.fillStyle = `rgba(${225 + rnd() * 30 | 0},${228 + rnd() * 20 | 0},240,${.1 + b * .6})`; c.beginPath(); c.arc(rnd() * w, rnd() * h, .35 + b * .85, 0, 7); c.fill(); }
}

/* ---------- Księżyc: rzeźba powierzchni liczona raz, potem samo światło ---------- */
let moon = $("#ksiezyc"); const BASE = 1000;
const VS = "attribute vec2 p;varying vec2 v;void main(){v=p;gl_Position=vec4(p,0.,1.);}";
const RELIEF = `precision highp float;varying vec2 v;
float h1(vec3 p){p=fract(p*vec3(.1031,.1030,.0973));p+=dot(p,p.yxz+33.33);return fract((p.x+p.y)*p.z);}
vec3 h3(vec3 p){p=fract(p*vec3(.1031,.1030,.0973));p+=dot(p,p.yxz+33.33);return fract((p.xxy+p.yxx)*p.zyx);}
float ns(vec3 p){vec3 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(mix(h1(i),h1(i+vec3(1,0,0)),f.x),mix(h1(i+vec3(0,1,0)),h1(i+vec3(1,1,0)),f.x),f.y),mix(mix(h1(i+vec3(0,0,1)),h1(i+vec3(1,0,1)),f.x),mix(h1(i+vec3(0,1,1)),h1(i+vec3(1,1,1)),f.x),f.y),f.z);}
float fbm(vec3 p){float a=.5,s=0.;for(int i=0;i<6;i++){s+=a*ns(p);p=p*2.03+7.1;a*=.5;}return s;}
vec2 crat(vec3 p,float f,float dens){vec3 q=p*f,c=floor(q);float H=0.,B=0.;for(int x=-1;x<=1;x++)for(int y=-1;y<=1;y++)for(int z=-1;z<=1;z++){vec3 g=c+vec3(x,y,z),r=h3(g+f);if(r.x>dens)continue;vec3 o=g+.5+(h3(g+f*3.1)-.5)*.8;o=normalize(o)*f;if(length(o-(g+.5))>1.1)continue;float R=mix(.16,.52,r.y*r.y),d=length(q-o)/R;if(d>2.2)continue;float bowl=d<1.?mix(-.9,.55,smoothstep(.45,1.,d)):.55*exp(-(d-1.)*4.5);if(R>.4)bowl+=.4*exp(-d*d*40.);H+=bowl*R;B+=r.z>.9?exp(-d*1.6)*.35:0.;}return vec2(H/f,B);}
float mare(vec2 p,vec2 c,vec2 r){return 1.-smoothstep(.55,1.15,length((p-c)/r));}
void main(){vec2 u=v/.86;float r2=dot(u,u);u*=min(1.,.9995/sqrt(max(r2,1e-6)));vec3 P=vec3(u,sqrt(max(0.,1.-dot(u,u))));
vec2 w=u+(vec2(fbm(P*3.+1.7),fbm(P*3.+9.2))-.5)*.34;float m=0.;
m=max(m,mare(w,vec2(-.27,.5),vec2(.34,.3)));m=max(m,mare(w,vec2(.24,.44),vec2(.21,.19)));m=max(m,mare(w,vec2(.42,.14),vec2(.27,.2)));m=max(m,mare(w,vec2(.77,.29),vec2(.1,.13)));m=max(m,mare(w,vec2(.67,-.08),vec2(.15,.2)));m=max(m,mare(w,vec2(.47,-.25),vec2(.11,.11)));m=max(m,mare(w,vec2(-.2,-.33),vec2(.25,.2)));m=max(m,mare(w,vec2(-.5,-.4),vec2(.13,.13)));m=max(m,.9*mare(w,vec2(-.6,.12),vec2(.3,.42)));m=max(m,.55*mare(w,vec2(0.,.83),vec2(.5,.07)));m*=.75+.5*fbm(P*7.);
float k0=.35+1.3*smoothstep(.35,.62,fbm(P*2.3+4.));vec2 a=crat(P,4.,.2),b=crat(P,9.,.24*k0),c=crat(P,21.,.3*k0),d=crat(P,46.,.34*k0);float hi=1.-.72*clamp(m,0.,1.);
float H=(a.x*.8*hi+b.x*hi+c.x*mix(.55,1.,hi)+d.x*.9)+fbm(P*16.)*.011*hi+fbm(P*50.)*.004;
vec2 t=u-vec2(-.13,-.7);float L=length(t),an=atan(t.y,t.x),ray=pow(ns(vec3(cos(an)*9.,sin(an)*9.,3.)),3.)*exp(-L*2.1)*smoothstep(.03,.1,L)+exp(-L*L*420.)*.5;
vec2 k=u-vec2(-.36,.15);float K=length(k);ray+=exp(-K*13.)*.55;vec2 z=u-vec2(-.62,.4);ray+=exp(-length(z)*24.)*.7;
float A=mix(.8+.22*(fbm(P*5.)-.5),.34+.12*fbm(P*9.),clamp(m,0.,1.))+ray*.5+(a.y+b.y+c.y)*.3+(fbm(P*60.)-.5)*.12;
float e=clamp(H*3.+.5,0.,.9999)*255.;gl_FragColor=vec4(floor(e)/255.,fract(e),clamp(A*.72,0.,1.),1.);}`;
const LIGHT = `precision highp float;varying vec2 v;uniform sampler2D t;uniform vec2 px;uniform vec3 L;uniform float glow;
float H(vec2 q){vec4 c=texture2D(t,q);return (c.r+c.g/255.-.5)/3.;}
void main(){vec2 u=v/.86;float r=length(u);vec2 q=v*.5+.5;float edge=1.-smoothstep(.9965,1.0015,r);
float side=.5+.5*dot(normalize(u+1e-5),normalize(L.xy+1e-5))*(1.-max(L.z,0.));float halo=glow*(exp(-(r-1.)*15.)*.2+exp(-(r-1.)*5.)*.07)*side*smoothstep(1.16,1.04,r);
vec3 col=vec3(0.);if(r<1.002){vec3 N=vec3(u,sqrt(max(0.,1.-r*r)));float dx=H(q+vec2(px.x,0.))-H(q-vec2(px.x,0.)),dy=H(q+vec2(0.,px.y))-H(q-vec2(0.,px.y));
float s=.43/px.x*.5;vec3 n=normalize(N-vec3(dx,dy,0.)*s*mix(.62,.3,max(L.z,0.))*smoothstep(1.,.93,r));float g=dot(N,L),nl=max(dot(n,L),0.),nv=max(N.z,.06);
float li=mix(nl,1.35*nl/(nl+nv),.62)*smoothstep(-.05,.16,g);float al=texture2D(t,q).b/.72;
col=vec3(1.,.985,.955)*pow(al,1.25)*li*1.12+vec3(.5,.62,.9)*al*.016*(1.-max(L.z,0.));col=1.-exp(-col*1.45);col=pow(col,vec3(.86));}
float o=max(edge,0.);vec3 hc=vec3(.86,.9,1.)*halo;gl_FragColor=vec4(col*o+hc*(1.-o),o+(1.-o)*halo);}`;
let gl = null, uni = null, drawn = "";
function initMoon() {
  const o = { alpha: true, premultipliedAlpha: true, antialias: false, depth: false, powerPreference: "low-power", failIfMajorPerformanceCaveat: true };
  gl = moon.getContext("webgl", o); if (!gl) return false;
  const size = Math.min(BASE * Math.min(devicePixelRatio || 1, 1.6), innerWidth < 700 ? 900 : 1500) | 0; moon.width = moon.height = size;
  const prog = fs => { const p = gl.createProgram(); for (const [t, s] of [[gl.VERTEX_SHADER, VS], [gl.FRAGMENT_SHADER, fs]]) { const x = gl.createShader(t); gl.shaderSource(x, s); gl.compileShader(x); if (!gl.getShaderParameter(x, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(x)); gl.attachShader(p, x); } gl.bindAttribLocation(p, 0, "p"); gl.linkProgram(p); return p; };
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer()); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW); gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
  const tex = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, tex); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, size, size, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
  for (const [k, x] of [[gl.TEXTURE_MIN_FILTER, gl.NEAREST], [gl.TEXTURE_MAG_FILTER, gl.NEAREST], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]]) gl.texParameteri(gl.TEXTURE_2D, k, x);
  const fb = gl.createFramebuffer(); gl.bindFramebuffer(gl.FRAMEBUFFER, fb); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
  gl.viewport(0, 0, size, size); gl.useProgram(prog(RELIEF)); gl.drawArrays(gl.TRIANGLES, 0, 3); gl.bindFramebuffer(gl.FRAMEBUFFER, null);
  const p = prog(LIGHT); gl.useProgram(p); uni = { L: gl.getUniformLocation(p, "L"), g: gl.getUniformLocation(p, "glow") }; gl.uniform2f(gl.getUniformLocation(p, "px"), 1 / size, 1 / size); return true;
}
function light(angle, tx, ty) {
  if (!gl) return; const key = [angle.toFixed(1), tx.toFixed(3), ty.toFixed(3)].join(); if (key === drawn) return; drawn = key;
  const a = angle * Math.PI / 180, v = [Math.sin(a) + tx, .1 + ty, -Math.cos(a)], n = Math.hypot(...v);
  gl.uniform3f(uni.L, v[0] / n, v[1] / n, v[2] / n); gl.uniform1f(uni.g, .25 + .75 * lit(angle)); gl.drawArrays(gl.TRIANGLES, 0, 3);
}
/* Klatki kluczowe: data-ksiezyc="x y wielkość kąt krycie" (x, y – środek w % okna, wielkość – % krótszego boku); data-ksiezyc-m na telefonie. */
let keys = [], cur = null, raf = 0, ptr = [0, 0], tilt = [0, 0], maxY = 1; const navMoon = $("#faza-nav");
function measure() {
  const small = innerWidth < 1100; maxY = Math.max(1, root.scrollHeight - innerHeight);
  keys = $$("[data-ksiezyc]").map(e => { const v = ((small && e.dataset.ksiezycM) || e.dataset.ksiezyc).split(" ").map((x, i) => x === "dzis" ? Math.max(today < 180 ? 38 : 0, Math.min(today, today < 180 ? 180 : 322)) : +x); return [e.dataset.start !== undefined ? 0 : Math.min(maxY, e.getBoundingClientRect().top + scrollY - innerHeight * .5), ...v]; }).sort((a, b) => a[0] - b[0]);
  wake();
}
function target() {
  const y = scrollY; let i = 0; while (i < keys.length - 2 && y > keys[i + 1][0]) i++; const a = keys[i], b = keys[i + 1] || a, t = ease(clamp((y - a[0]) / Math.max(1, b[0] - a[0]), 0, 1));
  return a.slice(1).map((x, j) => mix(x, b[j + 1], t));
}
function frame() {
  raf = 0; if (!keys.length) return; const g = target(), k = calm.matches || !cur ? 1 : .14; let move = false; cur = cur || g.slice();
  for (let i = 0; i < 5; i++) { const d = g[i] - cur[i]; if (Math.abs(d) > .02) { cur[i] += d * k; move = true; } else cur[i] = g[i]; }
  for (let i = 0; i < 2; i++) { const d = ptr[i] - tilt[i]; if (Math.abs(d) > .002) { tilt[i] += d * .08; move = true; } }
  const [x, y, s, a, o] = cur, px = Math.min(innerWidth, innerHeight) * s / 100 / .86;
  moon.style.transform = `translate3d(${(innerWidth * x / 100 - px / 2).toFixed(1)}px,${(innerHeight * y / 100 - px / 2).toFixed(1)}px,0) scale(${(px / BASE).toFixed(4)})`; moon.style.opacity = o.toFixed(3); moon.style.visibility = o < .01 ? "hidden" : "visible";
  if (o >= .01) light(a, tilt[0], tilt[1]); navMoon.setAttribute("d", phasePath(clamp(scrollY / maxY, .16, 1) * 180));
  if (move && !calm.matches) wake();
}
function wake() { if (!raf) raf = requestAnimationFrame(frame); }

/* ---------- pojawianie się ---------- */
const seen = new IntersectionObserver(es => es.forEach(e => { if (e.isIntersecting) { e.target.classList.add("widac"); seen.unobserve(e.target); } }), { rootMargin: "0px 0px -12% 0px" });
$$("[data-wejscie]").forEach(e => seen.observe(e));

/* ---------- okno do wypróbowania ---------- */
const win = $("#okno"), area = $(".obszar", win), T = PL
  ? { ask: "Podsumuj stronę", ans: "Cykl faz trwa 29,5 dnia. Od nowiu do pełni oświetlona część rośnie z prawej strony, potem maleje. Widzimy zawsze tę samą półkulę.", blocked: n => `Zablokowano: ${n}`, off: "Blokada wyłączona", cmds: [["Podziel ekran", "split"], ["Przełącz blokadę reklam", "ads"], ["Asystent AI", "ai"], ["Komunikatory", "chat"], ["Pobierz Lunę", "#uruchom"], ["Obejrzyj film", "#film"], ["Co nowego w Lunie", "#nowosci"]], none: "Brak wyników", copied: "Skopiowano", copy: "Kopiuj" }
  : { ask: "Summarize page", ans: "The cycle of phases takes 29.5 days. From new moon to full, the lit part grows from the right, then shrinks. We always see the same side.", blocked: n => `Blocked: ${n}`, off: "Blocking is off", cmds: [["Split the screen", "split"], ["Toggle ad blocking", "ads"], ["AI assistant", "ai"], ["Messengers", "chat"], ["Download Luna", "#uruchom"], ["Watch the film", "#film"], ["What's new in Luna", "#nowosci"]], none: "No results", copied: "Copied", copy: "Copy" };
const S = { split: false, side: "r", ads: true, panel: "", pal: false, tab: 0 }; let typing = 0;
function render() {
  win.dataset.podzial = S.split ? S.side : ""; win.dataset.karta = S.tab; win.classList.toggle("reklamy", S.ads); win.classList.toggle("paleta-otwarta", S.pal); win.dataset.panel = S.panel;
  $$(".karta", win).forEach((k, i) => { k.setAttribute("aria-pressed", S.split || S.tab === i); });
  for (const [k, v] of [["ads", !S.ads], ["split", S.split], ["ai", !!S.panel], ["pal", S.pal]]) $$(`[data-rob=${k}]`, win).forEach(b => b.setAttribute("aria-pressed", v));
  $(".licznik", win).textContent = S.ads ? T.off : T.blocked(2); $(".strona-a", win).inert = !S.split && S.tab === 1; $(".strona-b", win).inert = !S.split && S.tab === 0; $(".panel", win).inert = !S.panel; $(".paleta", win).inert = !S.pal;
  $$("[data-panel-na]", win).forEach(b => b.setAttribute("aria-pressed", b.dataset.panelNa === S.panel)); $(".adres-tekst", win).textContent = S.tab ? (PL ? "kalendarz.example/ksiezyc" : "calendar.example/moon") : (PL ? "wiedza.example/fazy-ksiezyca" : "learn.example/moon-phases");
}
function answer() {
  const e = $(".odpowiedz", win); clearInterval(typing); if (calm.matches) { e.textContent = T.ans; return; } let i = 0; e.textContent = "";
  typing = setInterval(() => { i += 2; e.textContent = T.ans.slice(0, i); if (i >= T.ans.length) clearInterval(typing); }, 22);
}
function run(c) {
  if (c[0] === "#") { S.pal = false; render(); $(c).scrollIntoView(); return; }
  if (c === "split") S.split = !S.split; else if (c === "ads") S.ads = !S.ads; else if (c === "ai") { S.panel = S.panel === "ai" ? "" : "ai"; if (S.panel) answer(); } else if (c === "chat") S.panel = S.panel === "chat" ? "" : "chat"; else if (c === "pal") S.pal = !S.pal;
  if (c !== "pal") S.pal = false; else if (S.pal) { field.value = ""; list(); setTimeout(() => field.focus({ preventScroll: true }), 60); } touched = step; render();
}
const field = $(".paleta input", win), out = $(".paleta ul", win); let sel = 0;
function list() {
  const fold = s => s.toLowerCase().normalize("NFD").replace(/[\u0300-\u036f]/g, "").replace(/ł/g, "l"), q = fold(field.value.trim()), l = T.cmds.filter(c => fold(c[0]).includes(q)); sel = clamp(sel, 0, Math.max(0, l.length - 1));
  out.replaceChildren(...(l.length ? l : [[T.none, ""]]).map((c, i) => { const li = document.createElement("li"), b = document.createElement("button"); b.type = "button"; b.textContent = c[0]; b.disabled = !c[1]; b.className = i === sel && c[1] ? "wybrane" : ""; b.onclick = () => run(c[1]); li.append(b); return li; })); return l;
}
field.addEventListener("input", () => { sel = 0; list(); });
win.addEventListener("keydown", e => {
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") { e.preventDefault(); run("pal"); }
  else if (e.key === "Escape" && S.pal) { S.pal = false; render(); $("[data-rob=pal]", win).focus({ preventScroll: true }); }
  else if (S.pal && (e.key === "ArrowDown" || e.key === "ArrowUp")) { e.preventDefault(); const n = out.children.length; sel = (sel + (e.key === "ArrowDown" ? 1 : n - 1)) % n; list(); }
  else if (S.pal && e.key === "Enter" && e.target === field) { e.preventDefault(); const l = list(); if (l[sel]) run(l[sel][1]); }
});
$$("[data-rob]", win).forEach(b => b.addEventListener("click", () => run(b.dataset.rob)));
$$("[data-panel-na]", win).forEach(b => b.addEventListener("click", () => { S.panel = b.dataset.panelNa; if (S.panel === "ai") answer(); touched = step; render(); }));
/* karta przeciągana na stronę */
$$(".karta", win).forEach((k, i) => {
  let from = null, ghost = null, zone = "";
  k.addEventListener("pointerdown", e => { if (e.button) return; from = [e.clientX, e.clientY]; k.setPointerCapture(e.pointerId); });
  k.addEventListener("pointermove", e => {
    if (!from) return; if (!ghost && Math.hypot(e.clientX - from[0], e.clientY - from[1]) < 8) return;
    if (!ghost) { ghost = k.cloneNode(true); ghost.className = "karta duch"; ghost.style.fontSize = getComputedStyle(k).fontSize; document.body.append(ghost); win.classList.add("niesie"); }
    ghost.style.transform = `translate3d(${e.clientX}px,${e.clientY}px,0) translate(-50%,-50%)`; const r = area.getBoundingClientRect(), inside = e.clientX > r.left && e.clientX < r.right && e.clientY > r.top && e.clientY < r.bottom;
    zone = !inside ? "" : e.clientX < r.left + r.width / 2 ? "l" : "r"; area.dataset.cel = zone;
  });
  const end = e => { if (!from) return; const drag = !!ghost; from = null; ghost?.remove(); ghost = null; win.classList.remove("niesie"); area.dataset.cel = ""; if (e.type === "pointercancel") return; touched = step;
    if (drag) { if (zone) { S.split = true; S.side = i ? zone : zone === "l" ? "r" : "l"; } } else { S.tab = i; S.split = false; } render(); };
  k.addEventListener("pointerup", end); k.addEventListener("pointercancel", end);
  k.addEventListener("keydown", e => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); S.tab = i; S.split = false; touched = step; render(); } });
});
/* krok opowieści ustawia okno, chyba że ktoś już sam w nim klika */
const steps = $$(".krok"), PRE = [{}, { split: true }, { ads: false }, { ads: false, panel: "ai" }, { ads: false, pal: true }]; let step = -1, touched = -2;
const watch = new IntersectionObserver(es => es.forEach(e => {
  if (!e.isIntersecting) return; const i = steps.indexOf(e.target); if (i === step) return; step = i; steps.forEach((s, j) => s.classList.toggle("teraz", j === i));
  if (win.contains(document.activeElement) && document.activeElement !== document.body) document.activeElement.blur(); Object.assign(S, { split: false, side: "r", ads: true, panel: "", pal: false, tab: 0 }, PRE[i]); if (S.pal) { field.value = ""; sel = 0; list(); } if (S.panel === "ai") answer(); render();
}), { rootMargin: innerWidth < 1000 ? "-72% 0px -22% 0px" : "-48% 0px -48% 0px" });
steps.forEach(s => watch.observe(s));
/* kalendarz faz ze świętami: strzałki zmieniają miesiąc */
const HOL_ART = {
  hat: '<path d="M4.5 16.5C5 9.5 9 4.6 14.2 4.4c3.6-.1 5.3 2.6 5.9 6.3l-2.3.5c-.5-1.8-1.2-2.8-2.3-3 1.6 2.4 2.5 5.200 2.700 8.300z" fill="#d8333b"/><circle cx="19.200" cy="12" r="2.100" fill="#fff"/><rect x="2.800" y="15.600" width="17" height="4.400" rx="2.200" fill="#fff"/>',
  tree: '<path d="M12 5.200 6.800 11.400h2.300L5.400 15.800h2.700L4 20.200h16l-4.100-4.400h2.700l-3.700-4.400h2.300z" fill="#2f9a5d"/><path d="M10.700 20.200h2.600v2.300h-2.600z" fill="#9a6a43"/><path d="m12 1.200 1 2.200 2.400.3-1.800 1.600.5 2.400-2.100-1.200-2.100 1.200.5-2.400-1.800-1.600 2.400-.3z" fill="#ffd257"/><circle cx="9.800" cy="14" r="1" fill="#ff6b6b"/><circle cx="14" cy="17.600" r="1" fill="#ffd257"/><circle cx="8.600" cy="18.200" r="1" fill="#7cc7ff"/>',
  gift: '<path d="M4 11h16v10H4z" fill="#d8333b"/><path d="M3 7.600h18v4H3z" fill="#ef5058"/><path d="M10.700 7.600h2.600V21h-2.600z" fill="#ffd257"/><path d="M12 7.600C9.500 7.800 6.600 7 6.900 4.700c.4-2.600 4.300-1.600 5.100 2.900.8-4.500 4.700-5.500 5.100-2.900.3 2.300-2.600 3.100-5.100 2.900z" fill="none" stroke="#ffd257" stroke-width="1.700"/>',
  bell: '<path d="M12 3.500c-4 0-5.700 3-5.800 6.700-.1 4-1 5.600-2.500 7.300h16.600c-1.500-1.700-2.400-3.300-2.500-7.300C17.700 6.500 16 3.500 12 3.500z" fill="#ffc84a"/><circle cx="12" cy="19.600" r="2.100" fill="#e09a22"/><circle cx="12" cy="3.300" r="1.400" fill="#e09a22"/>',
  sparks: '<g fill="none" stroke-width="1.900" stroke-linecap="round"><path stroke="#ffd257" d="M12 8.500V3M12 15.500V21"/><path stroke="#ff7d9c" d="M8.500 12H3M15.500 12H21"/><path stroke="#7cc7ff" d="m9.500 9.500-3.900-3.900M14.500 14.500l3.900 3.900"/><path stroke="#9be08a" d="m14.500 9.500 3.900-3.900M9.500 14.500l-3.900 3.900"/></g><circle cx="12" cy="12" r="1.500" fill="#fff"/>',
  crown: '<path d="m3.500 7 4.300 4.200L12 4.500l4.200 6.700L20.500 7l-1.700 11H5.200z" fill="#ffc84a"/><path d="M5.200 18h13.600v2.500H5.200z" fill="#e09a22"/><circle cx="12" cy="14.500" r="1.500" fill="#d8333b"/><circle cx="8" cy="15" r="1.100" fill="#5aa9ff"/><circle cx="16" cy="15" r="1.100" fill="#5aa9ff"/>',
  heart: '<path d="M12 20.500C5.500 15.800 3 12.500 3 9a4.700 4.700 0 0 1 9-2 4.700 4.700 0 0 1 9 2c0 3.500-2.500 6.800-9 11.500z" fill="#ef476f"/><path d="M6.200 9.200c0-1.400.9-2.400 2.100-2.500" fill="none" stroke="#ffb3c5" stroke-width="1.500" stroke-linecap="round"/>',
  donut: '<circle cx="12" cy="12.500" r="9" fill="#c98a4b"/><path d="M12 4.200a8 8 0 0 1 8 8c0 2-1.500 2.300-2.500 1.700-1.200-.7-2 1.600-3.500 2.400-1.800.9-2.400-.9-4-.5-1.700.4-2.800 1.300-4-.1a8 8 0 0 1 6-11.500z" fill="#ff9ec2"/><circle cx="12" cy="11.500" r="2.500" fill="#0b0b0d"/><path d="M8 8.500 9.300 7.600M15.200 7.400l1 1.200M7 12.200h1.500M16.500 12l1-.9" stroke="#fff" stroke-width="1.300" stroke-linecap="round"/>',
  tulip: '<path d="M12 12v10M12 21c-3.600-.2-5-2.400-5.200-5.300 3 .2 5 2 5.200 5.300zM12 21c3.600-.2 5-2.400 5.200-5.300-3 .2-5 2-5.200 5.300z" fill="#3fa565" stroke="#3fa565" stroke-width="1.400"/><path d="M6.700 3.500 9.500 6 12 2.200 14.500 6l2.800-2.500c1 5-.9 9.500-5.300 9.500S5.700 8.500 6.700 3.500z" fill="#ff6f91"/>',
  egg: '<path d="M12 2.500c4 0 7 6 7 11a7 7 0 0 1-14 0c0-5 3-11 7-11z" fill="#8fd3c7"/><path d="m5.400 11.300 2.200-1.800 2.200 1.800L12 9.500l2.200 1.800 2.200-1.800 2.200 1.800" fill="none" stroke="#fff" stroke-width="1.500"/><circle cx="8.300" cy="15.200" r="1.200" fill="#ff7d9c"/><circle cx="12" cy="16.200" r="1.200" fill="#ffd257"/><circle cx="15.700" cy="15.200" r="1.200" fill="#ff7d9c"/>',
  drop: '<path d="M11 2.500c3.600 4.700 6 8 6 11.500a6 6 0 0 1-12 0c0-3.500 2.400-6.800 6-11.500z" fill="#4aa8ff"/><path d="M8 14.200c.1 1.700 1.100 2.800 2.600 3" fill="none" stroke="#d6ecff" stroke-width="1.500" stroke-linecap="round"/><path d="M19 3c1.300 1.800 2.200 3 2.200 4.300a2.200 2.200 0 0 1-4.400 0C16.800 6 17.700 4.800 19 3z" fill="#8cc9ff"/>',
  flag: '<path d="M5 3v19" stroke="#b9b9bf" stroke-width="1.800" stroke-linecap="round"/><path d="M5.900 4.200c5-2 8.500 2 14.600 0v5.600c-6.100 2-9.600-2-14.600 0z" fill="#fff"/><path d="M5.900 9.800c5-2 8.500 2 14.600 0v5.600c-6.100 2-9.600-2-14.600 0z" fill="#dc2f45"/>',
  balloon: '<path d="M12 16.500c-.8 2 1.200 3-.2 6" fill="none" stroke="#b9b9bf" stroke-width="1.200"/><path d="M12 2a6.500 6.500 0 0 1 6.500 6.700c0 3.700-3 7-6.500 7s-6.500-3.300-6.500-7A6.500 6.500 0 0 1 12 2z" fill="#ff7a59"/><path d="m10.500 17.300 1.500-2 1.500 2z" fill="#ff7a59"/><path d="M8.300 8c.1-1.600 1-2.700 2.400-3" fill="none" stroke="#ffd3c6" stroke-width="1.500" stroke-linecap="round"/>',
  party: '<path d="M12 5.500 18.500 20c-4 1.700-9 1.700-13 0z" fill="#8f6bf2"/><path d="m9.700 10.700 5.900 2.900M7.600 15.300l9.600 3.300" stroke="#ffd257" stroke-width="1.800"/><circle cx="12" cy="4.500" r="2.500" fill="#ff7d9c"/>',
  tie: '<path d="M9 2.500h6l-1.500 4h-3z" fill="#7fb2ff"/><path d="M10.500 6.500h3l3 10.500-4.500 5-4.500-5z" fill="#4c86e8"/><path d="m9.300 11 4.700 2.900M8.300 14.600l5.600 3.500" stroke="#cfe0ff" stroke-width="1.400"/>',
  candle: '<path d="M12 1.500c2 2.200 2.900 3.500 2.900 5a2.900 2.900 0 0 1-5.800 0c0-1.500.9-2.800 2.900-5z" fill="#ffc84a"/><path d="M7 11h10l-1 9.500H8z" fill="#c9343f"/><path d="M6 9.500h12v2.300H6zM7 20h10v2H7z" fill="#e8b64a"/><path d="M10 13.500v4.500" stroke="#ff8a8f" stroke-width="1.400" stroke-linecap="round"/>',
  pumpkin: '<path d="M11 6.500c0-2 .7-3.300 2.400-4l1 1.700c-1 .5-1.300 1.200-1.300 2.300z" fill="#4f9a50"/><ellipse cx="7.500" cy="13.700" rx="5" ry="6.700" fill="#ee7f22"/><ellipse cx="16.500" cy="13.700" rx="5" ry="6.700" fill="#ee7f22"/><ellipse cx="12" cy="13.700" rx="4.700" ry="7.200" fill="#ff9838"/><path d="m7 12.500 1.700-2.500 1.700 2.500zM13.600 12.500l1.700-2.500 1.700 2.500zM6.500 15h11c-1 2.700-3 3.700-5.500 3.700S7.500 17.700 6.500 15z" fill="#2a1406"/>',
  clover: '<path d="M12 12c.4 4 1.300 7 3.300 9.500" fill="none" stroke="#2f9a5d" stroke-width="1.800" stroke-linecap="round"/><g fill="#3fb86f"><circle cx="9.800" cy="6" r="3"/><circle cx="14.200" cy="6" r="3"/><path d="m7.200 7.500 4.800 5.300 4.800-5.300z"/><circle cx="6" cy="10.300" r="3"/><circle cx="6.700" cy="14.400" r="3"/><path d="m7 7.500 5.500 4.800-5 4.800z"/><circle cx="18" cy="10.300" r="3"/><circle cx="17.300" cy="14.400" r="3"/><path d="m17 7.500-5.500 4.800 5 4.800z"/></g>',
};
function holidays(y) {   // {"miesiąc-dzień": [rysunek, nazwa]}
  const o = {}, put = (d, art, name) => { o[`${d.getMonth()}-${d.getDate()}`] = [art, name]; }, day = (m, d) => new Date(y, m - 1, d);
  const a = y % 19, b = y / 100 | 0, c = y % 100, h = (19 * a + b - (b >> 2) - ((b - ((b + 8) / 25 | 0) + 1) / 3 | 0) + 15) % 30, l = (32 + 2 * (b % 4) + 2 * (c >> 2) - h - c % 4) % 7, k = h + l - 7 * ((a + 11 * h + 22 * l) / 451 | 0) + 114;
  const easter = n => new Date(y, (k / 31 | 0) - 1, k % 31 + 1 + n), sunday = (m, n) => day(m, 1 + (7 - day(m, 1).getDay()) % 7 + 7 * (n - 1));
  const list = PL ? [[day(1, 1), "sparks", "Nowy Rok"], [day(1, 6), "crown", "Trzech Króli"], [easter(-52), "donut", "Tłusty czwartek"], [day(2, 14), "heart", "Walentynki"], [day(3, 8), "tulip", "Dzień Kobiet"], [easter(0), "egg", "Wielkanoc"], [easter(1), "drop", "Śmigus-dyngus"], [day(4, 1), "party", "Prima aprilis"], [day(5, 1), "flag", "Święto Pracy"], [day(5, 2), "flag", "Dzień Flagi"], [easter(60), "tulip", "Boże Ciało"], [day(5, 3), "flag", "Święto Konstytucji 3 Maja"], [day(5, 26), "tulip", "Dzień Matki"], [day(6, 1), "balloon", "Dzień Dziecka"], [day(6, 23), "tie", "Dzień Ojca"], [day(8, 15), "flag", "Święto Wojska Polskiego"], [day(9, 30), "tie", "Dzień Chłopaka"], [day(10, 31), "pumpkin", "Halloween"], [day(11, 1), "candle", "Wszystkich Świętych"], [day(11, 11), "flag", "Święto Niepodległości"], [day(12, 6), "hat", "Mikołajki"], [day(12, 24), "tree", "Wigilia"], [day(12, 25), "gift", "Boże Narodzenie"], [day(12, 26), "bell", "Drugi dzień świąt"], [day(12, 31), "sparks", "Sylwester"]]
    : [[day(1, 1), "sparks", "New Year’s Day"], [day(2, 14), "heart", "Valentine’s Day"], [day(3, 8), "tulip", "Women’s Day"], [day(3, 17), "clover", "St Patrick’s Day"], [day(4, 1), "party", "April Fools’ Day"], [easter(0), "egg", "Easter"], [sunday(5, 2), "tulip", "Mother’s Day (US)"], [sunday(6, 3), "tie", "Father’s Day"], [day(10, 31), "pumpkin", "Halloween"], [day(12, 6), "hat", "St Nicholas Day"], [day(12, 24), "tree", "Christmas Eve"], [day(12, 25), "gift", "Christmas Day"], [day(12, 26), "bell", "Boxing Day"], [day(12, 31), "sparks", "New Year’s Eve"]];
  list.forEach(x => put(...x)); return o;
}
{ const now = new Date(), box = $(".miesiac", win), name = $(".miesiac-nazwa", win), note = $(".swieta", win); let shift = 0;
  const draw = () => {
    const f = new Date(now.getFullYear(), now.getMonth() + shift, 1), y = f.getFullYear(), m = f.getMonth(), days = new Date(y, m + 1, 0).getDate(), hol = holidays(y), names = [];
    name.textContent = new Intl.DateTimeFormat(PL ? "pl" : "en", { month: "long", year: "numeric" }).format(f); let h = "<i></i>".repeat((f.getDay() + 6) % 7);
    for (let d = 1; d <= days; d++) { const s = hol[`${m}-${d}`], cls = [!shift && d === now.getDate() ? "dzis" : "", s ? "swieto" : ""].join(" ").trim(); if (s) names.push(`<span><b>${d}</b> ${s[1]}</span>`);
      h += `<span${cls ? ` class="${cls}"` : ""}${s ? ` title="${s[1]}"` : ""}><svg class="ks" viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="9"/><path d="${phasePath(moonAngle(new Date(y, m, d, 21)))}"/></svg>${d}${s ? `<svg class="ozdoba oz-${s[0]}" viewBox="0 0 24 24" aria-hidden="true">${HOL_ART[s[0]]}</svg>` : ""}</span>`; }
    box.classList.toggle("szesc", (f.getDay() + 6) % 7 + days > 35); box.innerHTML = h; note.innerHTML = names.join("");
  };
  $$("[data-miesiac]", win).forEach(b => b.onclick = () => { shift += +b.dataset.miesiac; draw(); }); name.onclick = () => { shift = 0; draw(); }; draw(); }
list(); render();

/* ---------- filmy, menu, kopiowanie, system ---------- */
$$(".film").forEach(f => { const v = $("video", f), b = $(".graj", f); if (!b) return; b.onclick = () => { v.controls = true; v.play(); v.focus({ preventScroll: true }); }; v.controls = false; v.addEventListener("play", () => { v.controls = true; f.classList.add("gra"); $$("video").forEach(x => x !== v && x.pause()); }); });
const menu = $("#menu"), mb = $("#menu-guzik");
mb.onclick = () => menu.showModal(); menu.addEventListener("click", e => { if (e.target.closest("a,[data-zamknij]") || e.target === menu) menu.close(); });
$$(".copy").forEach(b => b.addEventListener("click", () => navigator.clipboard.writeText(b.parentElement.firstChild.textContent.trim()).then(() => { b.textContent = T.copied; setTimeout(() => b.textContent = T.copy, 1500); })));
{ const u = navigator.userAgent, os = /Android/.test(u) ? "android" : /Linux/.test(u) ? "linux" : /Mac/.test(u) && !/iPhone|iPad/.test(u) && navigator.maxTouchPoints < 2 ? "mac" : "windows"; $$("[data-system]").forEach(e => e.hidden = e.dataset.system !== os); }
const strip = $(".tasma"); if (strip) { const go = d => strip.scrollBy({ left: d * strip.clientWidth * .7, behavior: calm.matches ? "auto" : "smooth" }); $$("[data-tasma]").forEach(b => b.onclick = () => go(+b.dataset.tasma)); }

/* nowości: start Luny 1.0 i 1.1 obok siebie, w prawdziwym tempie */
const race = $(".wyscig"); if (race) {
  const lanes = $$(".tor", race).map(e => [e, +e.dataset.czas, $("b", e)]), top = Math.max(...lanes.map(l => l[1])), btn = $("button", race); let id = 0;
  const put = t => lanes.forEach(([e, s, b]) => { const x = Math.min(t, s); e.style.setProperty("--dl", (x / top).toFixed(4)); b.textContent = `${PL ? x.toFixed(2).replace(".", ",") : x.toFixed(2)}\u00a0s`; });
  const go = () => { cancelAnimationFrame(id); let t0 = 0; const f = n => { t0 = t0 || n; const t = (n - t0) / 1000; put(t); if (t < top) id = requestAnimationFrame(f); }; id = requestAnimationFrame(f); };
  put(top); if (!calm.matches) { btn.hidden = false; btn.onclick = go; new IntersectionObserver((es, o) => { if (es.some(e => e.isIntersecting)) { o.disconnect(); put(0); setTimeout(go, 500); } }, { threshold: .6 }).observe(race); }
}

/** Bez WebGL: ten sam Księżyc jako obraz. */
function still() { gl = null; const i = $("#ksiezyc-obraz"); i.src = i.dataset.src; i.hidden = false; moon.remove(); moon = i; }

/* ---------- start ---------- */
drawStars(); try { if (!initMoon()) still(); }  catch (e) { console.warn("Księżyc:", e.message); still(); }
moon.addEventListener("webglcontextlost", e => { e.preventDefault(); gl = null; }); moon.addEventListener("webglcontextrestored", () => { drawn = ""; initMoon(); wake(); });
measure(); addEventListener("scroll", wake, { passive: true }); let rt = 0, rw = innerWidth; addEventListener("resize", () => { clearTimeout(rt); rt = setTimeout(() => { if (innerWidth !== rw) { rw = innerWidth; drawStars(); } measure(); }, 120); });
new ResizeObserver(() => measure()).observe(document.body); if (matchMedia("(pointer: fine)").matches) addEventListener("pointermove", e => { ptr = [(e.clientX / innerWidth - .5) * .34, (.5 - e.clientY / innerHeight) * .3]; if (scrollY < innerHeight) wake(); }, { passive: true });
requestAnimationFrame(() => root.classList.add("gotowe"));
})();
