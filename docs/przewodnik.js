// Przewodnik po Lunie: mapa okna, spis treści, wyszukiwarka i małe pokazy. Działa po luna.js; bez bibliotek i bez połączeń z innymi serwerami.
(() => {
"use strict";
const $ = (s, r = document) => r.querySelector(s), $$ = (s, r = document) => [...r.querySelectorAll(s)];
const root = document.documentElement, L = window.LunaStrona, calm = matchMedia("(prefers-reduced-motion:reduce)"), narrow = matchMedia("(max-width:760px)"), side = matchMedia("(max-width:1099px)");
const fold = s => s.toLowerCase().replace(/ł/g, "l").normalize("NFD").replace(/[\u0300-\u036f]/g, "");

/* ---------- mapa okna ---------- */
$$(".widok").forEach(w => {
  const dots = $$(".punkt", w), rows = $$(".punkty button", w), note = $(".krokomierz p", w), cam = $(".kadr", w); if (!dots.length) return; let at = 0;
  const show = i => { at = (i + dots.length) % dots.length; [dots, rows].forEach(l => l.forEach((e, j) => e.classList.toggle("jest", j === at))); const d = dots[at], r = rows[at];
    note.innerHTML = `<b>${$("b", r).innerHTML}</b> ${narrow.matches ? "" : "– "}${$("small", r).innerHTML}`; const x = parseFloat(d.style.getPropertyValue("--x")), y = parseFloat(d.style.getPropertyValue("--y")), e = v => Math.max(0, Math.min(100, (v - 20) / 60 * 100));
    cam.style.setProperty("--ox", e(x) + "%"); cam.style.setProperty("--oy", e(y) + "%"); cam.style.setProperty("--z", 1.9); };
  [dots, rows].forEach(l => l.forEach((e, i) => { e.addEventListener("pointerenter", ev => ev.pointerType === "mouse" && show(i)); e.addEventListener("focus", () => show(i)); e.addEventListener("click", () => show(i)); }));
  $$("[data-krok]", w).forEach(b => b.onclick = () => show(at + +b.dataset.krok)); show(w.id === "w-start" ? 4 : 0);
});
const tabs = $$(".zakladki [role=tab]"), pick = (t, focus) => { tabs.forEach(x => { const on = x === t; x.setAttribute("aria-selected", on); x.tabIndex = on ? 0 : -1; $("#" + x.getAttribute("aria-controls")).hidden = !on; }); if (focus) t.focus(); t.scrollIntoView({ block: "nearest", inline: "center", behavior: calm.matches ? "auto" : "smooth" }); };
tabs.forEach((t, i) => { t.onclick = () => pick(t); t.onkeydown = e => { const d = { ArrowRight: 1, ArrowLeft: -1 }[e.key]; if (d) { e.preventDefault(); pick(tabs[(i + d + tabs.length) % tabs.length], true); } }; });

/* ---------- karty funkcji: płynna zmiana kafla w opis ---------- */
const cards = $$(".fn"), all = $("#rozwin"), allText = all.textContent;
function toggle(card, open) {
  if (card.open === open) return Promise.resolve(); const grid = card.parentElement;
  if (!document.startViewTransition || calm.matches || narrow.matches) { card.open = open; return Promise.resolve(); }
  const near = [...grid.children].filter(c => { const r = c.getBoundingClientRect(); return r.bottom > -200 && r.top < innerHeight + 200; }); near.forEach((c, i) => c.style.viewTransitionName = "karta" + i); root.classList.add("zmiana");
  const y = card.getBoundingClientRect().top, t = document.startViewTransition(() => { card.open = open; const n = card.getBoundingClientRect().top; if (n < 90 || Math.abs(n - y) > innerHeight * .4) scrollBy({ top: n - Math.max(100, Math.min(y, innerHeight * .3)), behavior: "instant" }); });
  t.finished.finally(() => { near.forEach(c => c.style.viewTransitionName = ""); root.classList.remove("zmiana"); }); return t.updateCallbackDone;
}
cards.forEach(c => $("summary", c).addEventListener("click", e => { e.preventDefault(); toggle(c, !c.open); }));
all.onclick = () => { const open = !cards.every(c => c.open); cards.forEach(c => c.open = open); all.textContent = open ? all.dataset.zwin : allText; };

/* ---------- przejście do miejsca w przewodniku ---------- */
function go(id, push = true) {
  const e = document.getElementById(id); if (!e) return false; for (let p = e; p; p = p.parentElement) if (p.tagName === "DETAILS") p.open = true; if (push) history.pushState(null, "", "#" + id);
  const target = e.classList.contains("rozdzial") ? e : e; requestAnimationFrame(() => { target.scrollIntoView({ behavior: "instant", block: "start" }); if (e.matches(".fn,tr,.faq-grupa details,.dzial,.klopoty dl>div")) { e.classList.remove("blysk"); void e.offsetWidth; e.classList.add("blysk"); } const f = $("summary,h2,a", e); f && f.focus && f.focus({ preventScroll: true }); }); return true;
}
document.addEventListener("click", e => { const a = e.target.closest('a[href^="#"]'); if (!a || e.ctrlKey || e.metaKey || e.shiftKey) return; const id = a.getAttribute("href").slice(1), t = document.getElementById(id); if (t && (t.tagName === "DETAILS" || t.tagName === "TR" || a.closest("#spis-cialo") || t.matches(".klopoty dl>div"))) { e.preventDefault(); go(id); shut(); } });
addEventListener("popstate", () => location.hash && go(location.hash.slice(1), false)); if (location.hash) addEventListener("load", () => go(location.hash.slice(1), false));

/* ---------- spis treści ---------- */
const box = $(".bok"), btn = $("#spis-guzik"), links = $$("#spis-cialo a"), parts = links.map(a => document.getElementById(a.hash.slice(1)));
function shut() { box.classList.remove("otwarty"); btn.setAttribute("aria-expanded", false); }
btn.onclick = () => btn.setAttribute("aria-expanded", box.classList.toggle("otwarty")); document.addEventListener("pointerdown", e => { if (!box.contains(e.target)) shut(); });
let now = -1; const mark = () => { let i = 0; parts.forEach((p, j) => { if (p && p.getBoundingClientRect().top < innerHeight * .45) i = j; }); if (i === now) return; now = i; links.forEach((a, j) => j === i ? a.setAttribute("aria-current", "true") : a.removeAttribute("aria-current")); if (i) { $("span", btn).textContent = links[i].textContent.trim(); $("path", btn).setAttribute("d", $("path", links[i]).getAttribute("d")); } if (!side.matches) { const n = links[i].closest("nav"), a = links[i]; if (a.offsetTop < n.scrollTop || a.offsetTop > n.scrollTop + n.clientHeight - 60) n.scrollTop = a.offsetTop - n.clientHeight / 2; } };

/* ---------- wyszukiwarka: funkcje, ustawienia, skróty, a przede wszystkim objawy i komunikaty Luny ---------- */
// słowa potoczne → początki słów użytych w przewodniku (kilka po „|”)
const alias = { wideo: "film", filmik: "film", pip: "film", netflix: "film", adblock: "reklam", reklamy: "reklam", cookies: "ciasteczk", cookie: "ciasteczk", login: "hasl", logowanie: "logow|hasl", loguje: "logow", zalogowac: "logow", wylogowalo: "logow", wylogowuje: "logow", chatgpt: "asystent", claude: "asystent", gemini: "asystent", chat: "asystent", czat: "asystent|czat", inkognito: "prywatn", incognito: "private", ram: "pamiec|pamieci", screen: "zrzut", screenshot: "zrzut|screenshot", rozmiar: "powieksz", czcionka: "powieksz", litery: "powieksz", przeniesc: "import", laduje: "wczyt|otwiera", laduja: "wczyt|otwiera", zaladowac: "wczyt|otwiera", ladowanie: "wczyt", wlacza: "otwiera|uruchamia", wlaczyc: "uruchamia", odpala: "uruchamia", wolno: "wolno|zwalnia", wolny: "wolno|zwalnia", wolna: "wolno|zwalnia", muli: "zwalnia", laguje: "zacina|zwalnia", tnie: "zacina", lagi: "zacina|zwalnia", widze: "widac|widze", widzi: "widzi|widza|widac", znalezc: "znalezc|wiadomo", wiesza: "zawiesila", zawiesza: "zawiesila", crash: "przestala dzialac|crashed", wywala: "przestala dzialac|zawiesila", glos: "dzwiek", glosno: "glosn", cicho: "glosn|cicho", slychac: "dzwiek|slychac", mikrofonu: "mikrofon", kamerka: "kamer", kamerki: "kamer", ikonka: "ikon", ikonki: "ikon", okienko: "okienk", tapeta: "tlo", motyw: "tlo|ciemny", komorka: "telefon", smartfon: "telefon", wifi: "wi-fi", internetu: "internet", siec: "sieci|internet", aktualizacja: "aktualiz|wersj", update: "aktualiz|update", drukarka: "drukar|druk", tlumacz: "tlumacz", pin: "pin", whatsapp: "whatsapp", dyskord: "discord", freezes: "frozen", freeze: "frozen", stuck: "frozen", laggy: "slow", lag: "slow", audio: "sound", mic: "microphone", popup: "window", ads: "ad ", adverts: "ad ", adblocker: "blocker", webcam: "camera" };
const skip = new Set("jak jaki jaka jakie gdzie czy czemu dlaczego kiedy dla oraz moge moja moje moj chce luna lunie luny lune nie sie mam mnie juz ciagle nadal caly czas tego tym tej jest sa ale cos nic dziala dzialaja dzialac problem blad bledy pomoc pomocy prosze zeby gdy how the what where when why can does for and with luna not cannot doesn don won isn working work works problem error issue help please get have has just still".split(" "));
const trouble = /(^| )(nie|brak\w*|blad\w*|problem\w*|zepsu\w*|znik\w*|zacina|zawies\w*|wolno|stracil\w*|zapomn\w*|not|no|cannot|can t|won t|doesn t|isn t|missing|error|broken|gone|lost|forgot|stuck|slow|crash\w*|fail\w*)( |$)/;
const text = e => { const t = document.createElement("div"); t.innerHTML = e.innerHTML.replace(/<\/kbd>\s*<kbd>/g, "+").replace(/<span class="strz"><\/span>/g, "›"); return t.textContent.replace(/\u00a0/g, " ").trim(); };   // „Ctrl+K”, a nie „CtrlK”
const meta = $("#indeks"), kind = JSON.parse(meta.dataset.rodz), plain = s => fold(s).replace(/[„”“"'’.,!?()…]/g, " ").replace(/\s+/g, " ").trim(), raw = JSON.parse(meta.textContent), said = Object.fromEntries(raw.filter(r => r[1] === "+").map(r => [r[0], r[2]])), advice = x => x.k === "n" || x.k === "p", index = raw.filter(r => r[1] !== "+").map(([id, k, name, more]) => ({ id, k, name, more, text: k === "f" ? text($(".glowny", document.getElementById(id))) : k === "p" ? text($("p", document.getElementById(id))) : "" }));
$$(".klopoty dl>div").forEach(d => index.push({ id: d.id, k: "n", name: text($("dt", d)), more: text($("dd", d)), text: $("h3", d.closest(".fn")).firstChild.textContent.trim() }));
index.forEach(x => { x.s = " " + plain(said[x.id] || ""); if (x.k === "p") x.more = x.text; x.a = " " + plain(x.name); x.b = x.a + " " + plain(advice(x) ? x.text : x.more); x.c = plain(advice(x) ? x.more : x.text); });
// literówka: najbliższe słowo z przewodnika (różnica jednej litery, w długich słowach dwóch)
let vocabulary; const near = new Map(); function nearest(w) {
  if (near.has(w)) return near.get(w); vocabulary ||= [...new Set(index.flatMap(x => (x.b + x.s + " " + x.c).split(" ")).filter(t => t.length > 3))]; const max = w.length > 6 ? 2 : 1; let best = "", low = max + 1;
  if (w.length > 3) for (const t of vocabulary) { if (Math.abs(t.length - w.length) > max || t[0] !== w[0] && t[1] !== w[1]) continue; let p2 = [], p = Array.from({ length: t.length + 1 }, (_, i) => i); for (let i = 1; i <= w.length; i++) { const r = [i]; for (let j = 1; j <= t.length; j++) { r[j] = Math.min(p[j] + 1, r[j - 1] + 1, p[j - 1] + (w[i - 1] !== t[j - 1])); if (i > 1 && j > 1 && w[i - 1] === t[j - 2] && w[i - 2] === t[j - 1]) r[j] = Math.min(r[j], p2[j - 2] + 1); } p2 = p; p = r; } if (p[t.length] < low) { low = p[t.length]; best = t; } }
  near.set(w, best); return best;
}
function search(q, help) {
  const words = q.split(" ").filter(Boolean), has = (x, w) => { const f = t => x.a.includes(" " + t) || x.s.includes(" " + t) ? 1.3 : x.b.includes(t) ? 1 : x.c.includes(t) ? .5 : 0, n = w.length; return Math.max(f(w), ...(alias[w] || "").split("|").filter(Boolean).map(t => f(t) * .95), n > 4 ? f(w.slice(0, -1)) * .9 : 0, n > 5 ? f(w.slice(0, -2)) * .8 : 0, n > 7 ? f(w.slice(0, -3)) * .7 : 0); };
  const long = words.filter(w => w.length > 2 && !skip.has(w)), bad = trouble.test(q); let need = long.length ? long : words; need = need.map(w => index.some(x => has(x, w)) ? w : nearest(w) || w);
  const rated = index.map(x => { const v = need.map(w => has(x, w)), n = v.filter(Boolean).length; return [x, n, v.reduce((a, b) => a + b, 0)]; }), best = Math.max(...rated.map(r => r[1]));
  const place = { r: q.includes("+") ? 1 : .1, f: 0, u: .4, p: .3, s: .5, w: .2, m: .45, k: .45, n: .6 };
  return best ? rated.filter(r => r[1] >= Math.max(1, best - (need.length > 3 ? 1 : 0))).map(([x, n, sum]) => [x, (x.a.trim() === q ? 0 : x.a.startsWith(" " + q) ? 1 : (x.a + x.s).includes(" " + need[0]) ? 2 : x.a.includes(q) ? 3 : 5) * (bad || help ? .35 : 1) + (need.length * 1.3 - sum) * 3 + place[x.k] + (x.id.includes("android") ? .5 : 0) - ((bad || help) && advice(x) ? 2.2 : 0)]).sort((a, b) => a[1] - b[1]).map(x => x[0]).filter((x, i, l) => !advice(x) || l.findIndex(y => advice(y) && y.a === x.a) === i).slice(0, 14) : [];
}
function finder(field, help) {
  const list = document.getElementById(field.getAttribute("aria-controls")); let hits = [], sel = 0;
  const li = (x, i) => { const e = document.createElement("li"), n = document.createElement("b"), k = document.createElement("span"), m = document.createElement("small"); e.id = list.id + i; e.role = "option"; n.textContent = x.name; k.textContent = x.k === "n" ? x.text : kind[x.k]; m.textContent = x.more; if (advice(x)) e.className = "rada"; e.append(n, k, ...(x.more ? [m] : [])); e.onclick = () => open(i); e.onpointermove = () => sel !== i && choose(i); return e; };
  const find = () => { const q = plain(field.value); list.hidden = !q; field.setAttribute("aria-expanded", !!q); if (!q) return; hits = search(q, help); sel = 0; list.replaceChildren(...(hits.length ? hits.map(li) : [Object.assign(document.createElement("li"), { className: "pusto", textContent: meta.dataset.brak })])); if (hits.length) choose(0); list.scrollTop = 0; };
  const choose = i => { sel = (i + hits.length) % hits.length; [...list.children].forEach((l, j) => l.setAttribute("aria-selected", j === sel)); field.setAttribute("aria-activedescendant", list.id + sel); const l = list.children[sel]; if (l.offsetTop < list.scrollTop) list.scrollTop = l.offsetTop - 8; else if (l.offsetTop + l.offsetHeight > list.scrollTop + list.clientHeight) list.scrollTop = l.offsetTop + l.offsetHeight - list.clientHeight + 8; };
  const open = i => { const x = hits[i]; if (!x) return; hide(); shut(); go(x.id); }, hide = () => { list.hidden = true; field.setAttribute("aria-expanded", false); };
  field.oninput = find; field.onfocus = () => field.value && find(); field.onkeydown = e => { if (e.key === "ArrowDown" || e.key === "ArrowUp") { e.preventDefault(); hits.length && choose(sel + (e.key === "ArrowDown" ? 1 : -1)); } else if (e.key === "Enter") { e.preventDefault(); open(sel); } else if (e.key === "Escape") { hide(); field.blur(); } };
  document.addEventListener("pointerdown", e => { if (!field.parentElement.contains(e.target)) hide(); }); return field;
}
const field = finder($("#szukaj"), false); finder($("#szukaj-pomoc"), true);
addEventListener("keydown", e => { if (e.key === "/" && !/INPUT|TEXTAREA|SELECT/.test(document.activeElement.tagName)) { e.preventDefault(); if (side.matches) { box.classList.add("otwarty"); btn.setAttribute("aria-expanded", true); } field.focus(); } });

/* ---------- klawiatura ---------- */
{ const k = $(".klawiatura"), board = $(".klaw", k), cap = $(".podpis-k", k), hint = cap.textContent, map = { c: {}, cs: {}, ca: {}, 0: {} }, same = { Spacja: "Space", Delete: "Del", "=": "=" };
  const rows = ["Esc F1 F2 F3 F4 F5 F6 F7 F8 F9 F10 F11 F12 Del", "` 1 2 3 4 5 6 7 8 9 0 - = ⌫:2", "Tab:1.5 Q W E R T Y U I O P [ ] \\:1.5", "Caps:1.8 A S D F G H J K L ; ' Enter:2.2", "Shift:2.3 Z X C V B N M , . / Shift:2.7", "Ctrl:1.5 Alt:1.5 Space:6 Alt:1.5 ← → PgUp PgDn"];
  $$(".skroty .kl").forEach(s => { const keys = $$("kbd", s).map(x => same[x.textContent] || x.textContent), last = keys.at(-1), c = keys.includes("Ctrl"), sh = keys.includes("Shift"), alt = keys.includes("Alt"); if (/^(Ctrl|Shift|Alt)$/.test(last)) return; const m = c && sh ? "cs" : c && alt ? "ca" : c ? "c" : "0"; map[m][last] = [s.innerHTML, s.closest("li").firstElementChild.innerHTML]; });
  board.innerHTML = rows.map(r => "<div>" + r.split(" ").map(x => { const [n, w] = x.split(/:(?=[\d.]+$)/); return `<button type="button" tabindex="-1" data-n="${n === "\\" ? "\\\\" : n.replace('"', "&quot;")}"${w ? ` style="--s:${w}"` : ""}>${n === "⌫" ? "" : n}</button>`; }).join("") + "</div>").join("");
  const keys = $$("button", board); let mode = "c"; const nm = b => b.dataset.n === "\\\\" ? "\\" : b.dataset.n;
  const say = b => { const x = map[mode][nm(b)]; keys.forEach(y => y.classList.toggle("wybrany", y === b && !!x)); cap.innerHTML = x ? `${x[0]} &nbsp;${x[1]}` : hint; };
  const paint = () => { const held = { c: ["Ctrl"], cs: ["Ctrl", "Shift"], ca: ["Ctrl", "Alt"], 0: [] }[mode]; keys.forEach(b => { const on = !!map[mode][nm(b)]; b.classList.toggle("swieci", on); b.classList.toggle("trzyma", held.includes(nm(b))); b.classList.remove("wybrany"); b.tabIndex = on ? 0 : -1; b.setAttribute("aria-label", on ? `${nm(b)}: ${map[mode][nm(b)][1].replace(/<[^>]*>|&nbsp;/g, " ")}` : nm(b)); }); cap.textContent = hint; };
  keys.forEach(b => { b.onpointerenter = () => map[mode][nm(b)] && say(b); b.onfocus = () => say(b); b.onclick = () => say(b); }); $$("[data-tryb]", k).forEach(b => b.onclick = () => { mode = b.dataset.tryb; $$("[data-tryb]", k).forEach(x => x.setAttribute("aria-pressed", x === b)); paint(); }); paint(); k.hidden = false; }

/* ---------- LunaAI krok po kroku ---------- */
const steps = $$(".kroki-ai li"), shots = $$(".kadr-ai img"); let step = -1;
function setStep(i) { if (i === step) return; step = i; const b = $("button", steps[i]), [x, y, z] = b.dataset.kadr.split(" ").map(Number); steps.forEach((s, j) => s.classList.toggle("teraz", j === i)); shots.forEach(m => { const on = m.dataset.o === b.dataset.obraz; m.classList.toggle("jest", on); if (on) { m.style.transformOrigin = `${x}% ${y}%`; m.style.transform = `scale(${z})`; } }); }
steps.forEach((s, i) => $("button", s).onclick = () => { const r = s.getBoundingClientRect(); scrollBy({ top: r.top - innerHeight * (narrow.matches ? .56 : .36), behavior: calm.matches ? "auto" : "smooth" }); setStep(i); }); setStep(0);
const nearStep = () => { const line = innerHeight * (narrow.matches ? .7 : .45); let k = 0; steps.forEach((s, i) => { if (s.getBoundingClientRect().top < line) k = i; }); setStep(k); };

/* ---------- warianty Księżyca ---------- */
$$(".wariant [data-k]").forEach(b => b.onclick = () => { $$(".wariant [data-k]").forEach(x => x.setAttribute("aria-pressed", x === b)); $$(".stos img").forEach(m => m.classList.toggle("jest", m.dataset.o === b.dataset.k)); });

/* ---------- Twoja noc: prawdziwy Księżyc strony w fazie z wybranego dnia ---------- */
{ const n = $(".noc"), f = $("input", n), out = $(".wynik", n), end = n.nextElementSibling, set = (a, e) => { for (const k of ["ksiezyc", "ksiezycM"]) if (e.dataset[k]) { const v = e.dataset[k].split(" "); v[3] = a.toFixed(1); e.dataset[k] = v.join(" "); } };
  const draw = () => { if (!f.value) return; const [y, m, d] = f.value.split("-").map(Number), day = new Date(y, m - 1, d, 21); if (y < 1900 || y > 2100) return; const a = L.moonAngle(day); set(a, n); set(a, $("label", n)); set(a, end); out.textContent = out.dataset.wzor.replace("{d}", new Intl.DateTimeFormat(root.lang, { day: "numeric", month: "long", year: "numeric" }).format(day)).replace("{f}", L.phaseName(a)).replace("{p}", Math.round(L.lit(a) * 100)); L.odswiez(); };
  const t = new Date(); f.value = `${t.getFullYear()}-${String(t.getMonth() + 1).padStart(2, "0")}-${String(t.getDate()).padStart(2, "0")}`; f.oninput = draw; n.hidden = false; draw(); }

/* ---------- szybki start: od nowiu do pełni ---------- */
{ const s = $(".lista-start"), c = $$("input", s), p = $(".postep p", s), path = $(".postep path", s), paint = () => { const k = c.filter(x => x.checked).length; path.setAttribute("d", L.phasePath(6 + k / c.length * 174)); p.textContent = k === c.length ? p.dataset.koniec : p.dataset.wzor.replace("{a}", k).replace("{b}", c.length); }; c.forEach(x => { x.checked = false; x.onchange = paint; }); paint(); }

let tick = 0; const onScroll = () => { if (!tick) tick = requestAnimationFrame(() => { tick = 0; mark(); nearStep(); }); }; addEventListener("scroll", onScroll, { passive: true }); addEventListener("resize", onScroll); onScroll();
})();
