//! Markdown z odpowiedzi LunaAI → HTML dla pola tekstowego Qt. Wszystko spoza Markdowna jest cytowane, obrazy zostają linkami,
//! a linki prowadzą tylko do http(s) – odpowiedź modelu nie wczyta niczego z sieci i nie wstawi własnego HTML.
use luna_ui::escape;

/// Bloki kodu dostają link „kod:N”; `Page::codes[N]` to tekst do skopiowania.
#[derive(Default, Debug, PartialEq)]
pub struct Page { pub html: String, pub codes: Vec<String> }
const CODE: &str = "font-family:'Cascadia Mono','Consolas','Menlo','DejaVu Sans Mono',monospace";

/// `live` – odpowiedź jeszcze przychodzi: niedomknięte wyróżnienie na końcu już wygląda jak wyróżnienie.
pub fn markdown(src: &str, live: bool) -> Page { let mut p = Page::default(); let l: Vec<&str> = src.lines().collect(); blocks(&l, live, 0, &mut p); p }

fn indent(s: &str) -> usize { s.chars().take_while(|c| c.is_whitespace()).map(|c| if c == '\t' { 4 } else { 1 }).sum() }
/// Znacznik listy: (wcięcie, numer – None dla kropek, treść).
fn item(s: &str) -> Option<(usize, Option<u64>, &str)> {
    let t = s.trim_start(); let n = indent(s); if let Some(r) = ["- ", "* ", "+ "].iter().find_map(|m| t.strip_prefix(m)) { return Some((n, None, r.trim_start())); }
    let d = t.bytes().take_while(|b| b.is_ascii_digit()).count(); if d == 0 || d > 6 { return None; } let r = t[d..].strip_prefix(". ").or_else(|| t[d..].strip_prefix(") "))?; Some((n, t[..d].parse().ok(), r.trim_start()))
}
fn fence(s: &str) -> Option<(&str, &str)> { let t = s.trim_start(); let c = t.chars().next().filter(|c| *c == '`' || *c == '~')?; let n = t.chars().take_while(|x| *x == c).count(); if n < 3 || (c == '`' && t[n..].contains('`')) { return None; } Some((&t[..n], t[n..].trim())) }
fn heading(s: &str) -> Option<(usize, &str)> { let t = s.trim(); let n = t.bytes().take_while(|b| *b == b'#').count(); if n == 0 || n > 6 { return None; } let r = &t[n..]; if !r.starts_with(' ') { return None; } Some((n, r.trim().trim_end_matches('#').trim_end())) }
fn rule(s: &str) -> bool { let t: String = s.chars().filter(|c| !c.is_whitespace()).collect(); t.len() >= 3 && ["-", "*", "_"].iter().any(|c| t.replace(c, "").is_empty()) }
fn cells(s: &str) -> Vec<String> {
    let t = s.trim(); let t = t.strip_prefix('|').unwrap_or(t); let t = if t.ends_with("\\|") { t } else { t.strip_suffix('|').unwrap_or(t) }; let (mut out, mut cur, mut code, mut esc) = (vec![], String::new(), false, false);
    for c in t.chars() { if esc { if c != '|' { cur.push('\\'); } cur.push(c); esc = false; } else if c == '\\' { esc = true; } else if c == '|' && !code { out.push(cur.trim().to_owned()); cur.clear(); } else { if c == '`' { code = !code; } cur.push(c); } }
    if esc { cur.push('\\'); } out.push(cur.trim().to_owned()); out
}
/// Wiersz „|---|:--:|” pod nagłówkiem tabeli: wyrównanie kolumn.
fn aligns(s: &str) -> Option<Vec<&'static str>> {
    if !s.contains('-') { return None; } cells(s).iter().map(|c| { let b = c.trim_matches(':'); if b.is_empty() || !b.bytes().all(|x| x == b'-') { return None; } Some(match (c.starts_with(':'), c.ends_with(':')) { (true, true) => "center", (false, true) => "right", _ => "left" }) }).collect()
}
fn table_at(l: &[&str], i: usize) -> bool { l[i].contains('|') && l.get(i + 1).and_then(|n| aligns(n)).is_some_and(|a| a.len() == cells(l[i]).len()) }
fn starts_block(l: &[&str], i: usize) -> bool { let s = l[i]; s.trim().is_empty() || fence(s).is_some() || heading(s).is_some() || rule(s) || s.trim_start().starts_with('>') || item(s).is_some() || table_at(l, i) }

fn blocks(l: &[&str], live: bool, depth: usize, p: &mut Page) {
    let mut i = 0; let last = l.iter().rposition(|s| !s.trim().is_empty()).unwrap_or(0);
    while i < l.len() {
        let s = l[i]; if s.trim().is_empty() { i += 1; continue; }
        if let Some((mark, lang)) = fence(s) {
            let cut = indent(s); let mut code: Vec<String> = vec![]; i += 1;
            while i < l.len() && !(l[i].trim().starts_with(mark) && l[i].trim().trim_start_matches(&mark[..1]).is_empty()) { let k = l[i].char_indices().take_while(|(n, c)| *n < cut && c.is_whitespace()).count(); code.push(l[i].chars().skip(k).collect()); i += 1; }
            i += 1; code_block(lang, code.join("\n"), p); continue;
        }
        if let Some((n, t)) = heading(s) { let px = [19, 17, 15, 14, 14, 14][n - 1]; p.html += &format!("<p style='margin-top:{}px;margin-bottom:6px;font-size:{px}px;font-weight:600;color:#f3f4ff'>{}</p>", if p.html.is_empty() { 0 } else { 14 }, inline(t, live && i == last)); i += 1; continue; }
        if rule(s) { p.html += "<table width='100%' cellspacing='0' cellpadding='0' style='margin-top:10px;margin-bottom:10px'><tr><td bgcolor='#2b2d45' style='font-size:1px;line-height:1px'>&nbsp;</td></tr></table>"; i += 1; continue; }
        if s.trim_start().starts_with('>') {
            let mut q: Vec<&str> = vec![]; while i < l.len() && !l[i].trim().is_empty() && (l[i].trim_start().starts_with('>') || !starts_block(l, i)) { let t = l[i].trim_start(); q.push(t.strip_prefix('>').map(|t| t.strip_prefix(' ').unwrap_or(t)).unwrap_or(t)); i += 1; }
            if depth > 6 { p.html += &para(&q, false); continue; } p.html += "<table width='100%' cellspacing='0' cellpadding='0' style='margin-top:4px;margin-bottom:10px'><tr><td width='3' bgcolor='#5b5fc7'></td><td width='10'></td><td style='color:#b9bcd2'>"; blocks(&q, live && i > last, depth + 1, p); p.html += "</td></tr></table>"; continue;
        }
        if table_at(l, i) {
            let al = aligns(l[i + 1]).unwrap_or_default(); let row = |s: &str, head: bool, p: &mut Page| { p.html += "<tr>"; let c = cells(s); for (k, a) in al.iter().enumerate() { let t = inline(c.get(k).map_or("", |x| x), false); p.html += &if head { format!("<td align='{a}' bgcolor='#1d2040' style='color:#e4e6fb;font-weight:600'>{t}</td>") } else { format!("<td align='{a}' bgcolor='#14151f'>{t}</td>") }; } p.html += "</tr>"; };
            p.html += "<table width='100%' cellspacing='1' cellpadding='6' bgcolor='#2b2d45' style='margin-top:6px;margin-bottom:12px'>"; row(l[i], true, p); i += 2; while i < l.len() && l[i].contains('|') && !l[i].trim().is_empty() { row(l[i], false, p); i += 1; } p.html += "</table>"; continue;
        }
        if item(s).is_some() { i = list(l, i, live, depth, p); continue; }
        let from = i; i += 1; while i < l.len() && !starts_block(l, i) { i += 1; } p.html += &para(&l[from..i], live && i > last);
    }
}
fn para(l: &[&str], live: bool) -> String { let t = l.iter().map(|s| s.trim()).collect::<Vec<_>>().join("\n"); format!("<p style='margin-top:0;margin-bottom:10px'>{}</p>", inline(&t, live)) }
fn code_block(lang: &str, code: String, p: &mut Page) {
    let n = p.codes.len(); let lang: String = lang.split_whitespace().next().unwrap_or("").chars().take(24).collect();
    p.html += &format!("<table width='100%' cellspacing='0' cellpadding='8' bgcolor='#15172a' style='margin-top:6px;margin-bottom:12px'><tr><td bgcolor='#1d2040' style='color:#9aa0c8;font-size:11px'>{}</td><td bgcolor='#1d2040' align='right' style='font-size:11px'><a href='kod:{n}'>Kopiuj</a></td></tr><tr><td colspan='2' style=\"white-space:pre-wrap;color:#d9dcf2;font-size:12px;{CODE}\">{}</td></tr></table>", if lang.is_empty() { "kod".into() } else { escape(&lang) }, escape(&code).replace('\n', "<br>"));
    p.codes.push(code);
}
/// Lista od wiersza `i`; zwraca pierwszy wiersz za nią. Wcięte wiersze należą do pozycji (też bloki kodu i listy w liście).
fn list(l: &[&str], mut i: usize, live: bool, depth: usize, p: &mut Page) -> usize {
    let (base, num, _) = item(l[i]).unwrap_or((0, None, "")); let last = l.iter().rposition(|s| !s.trim().is_empty()).unwrap_or(0);
    p.html += &match num { Some(n) => format!("<ol start='{n}' style='margin-top:0;margin-bottom:8px'>"), None => "<ul style='margin-top:0;margin-bottom:8px'>".into() };
    while i < l.len() {
        let Some((ind, n, text)) = item(l[i]).filter(|x| x.0 <= base + 1 && x.1.is_some() == num.is_some() && !(rule(l[i]))) else { break }; let _ = n;
        let mut sub: Vec<&str> = vec![]; let body = ind + 2; i += 1;
        let mut open: Option<&str> = None;   // wewnątrz bloku kodu wcięcie nie kończy pozycji
        while i < l.len() {
            let s = l[i]; if let Some(m) = open { if s.trim().starts_with(m) { open = None; } sub.push(s); i += 1; continue; }
            if s.trim().is_empty() { let next = l[i..].iter().find(|x| !x.trim().is_empty()); if next.is_some_and(|x| indent(x) >= body) { sub.push(s); i += 1; continue; } break; }
            if indent(s) < body && (item(s).is_some() || starts_block(l, i)) { break; } if let Some((m, _)) = fence(s) { open = Some(m); } sub.push(s); i += 1;
        }
        let (text, box_) = match text.get(..4) { Some("[ ] ") => (&text[4..], "<span style='color:#7d80a0'>[&nbsp;&nbsp;]</span> "), Some("[x] ") | Some("[X] ") => (&text[4..], "<span style='color:#a9b1ff'>[x]</span> "), _ => (text, "") };
        let k = sub.iter().position(|s| s.trim().is_empty() || starts_block(&[s], 0)).unwrap_or(sub.len()); let mut head = vec![text]; head.extend(sub[..k].iter().map(|s| s.trim()));
        p.html += &format!("<li style='margin-bottom:3px'>{box_}{}", inline(&head.join("\n"), live && i > last && k == sub.len())); if k < sub.len() && depth < 8 { blocks(&sub[k..], live && i > last, depth + 1, p); } p.html += "</li>";
        let mut j = i; while j < l.len() && l[j].trim().is_empty() { j += 1; } if j > i && j < l.len() && item(l[j]).is_some_and(|x| x.0 <= base + 1 && x.0 + 1 >= base) { i = j; }   // pusty wiersz między pozycjami
        if i < l.len() && item(l[i]).is_some_and(|x| x.0 + 1 < base) { break; }
    }
    p.html += if num.is_some() { "</ol>" } else { "</ul>" }; i
}

fn url_ok(u: &str) -> bool { (u.starts_with("https://") || u.starts_with("http://")) && !u.contains(char::is_whitespace) && u.len() > 10 }
fn anchor(u: &str, inner: &str) -> String { format!("<a href='{}'>{inner}</a>", escape(u)) }
fn find(c: &[char], from: usize, pat: &[char]) -> Option<usize> { (from..(c.len() + 1).saturating_sub(pat.len())).find(|&i| c[i..i + pat.len()] == *pat) }
/// Wyróżnienia, kod, linki; reszta cytowana.
pub(crate) fn inline(s: &str, live: bool) -> String { let c: Vec<char> = s.chars().collect(); run(&c, live, 0) }
fn run(c: &[char], live: bool, depth: usize) -> String {
    let (mut o, mut i) = (String::new(), 0); let text = |c: &[char]| c.iter().collect::<String>(); let word = |k: Option<&char>| k.is_some_and(|x| x.is_alphanumeric());
    let put = |o: &mut String, x: char| match x { '&' => o.push_str("&amp;"), '<' => o.push_str("&lt;"), '>' => o.push_str("&gt;"), '"' => o.push_str("&quot;"), '\'' => o.push_str("&#x27;"), '\n' => o.push_str("<br>"), x => o.push(x) };
    while i < c.len() {
        let x = c[i];
        if x == '\\' && c.get(i + 1).is_some_and(|n| n.is_ascii_punctuation()) { put(&mut o, c[i + 1]); i += 2; continue; }
        if x == '`' {
            let n = c[i..].iter().take_while(|x| **x == '`').count(); let mark = &c[i..i + n]; let mut j = i + n;
            let end = loop { match find(c, j, mark) { Some(e) => { let m = c[e..].iter().take_while(|x| **x == '`').count(); if m == n { break Some(e); } j = e + m; } None => break None } };
            if let Some(e) = end.or(if live { Some(c.len()) } else { None }) { let t = text(&c[i + n..e]); let t = if t.starts_with(' ') && t.ends_with(' ') && t.trim() != "" { t[1..t.len() - 1].to_owned() } else { t }; o += &format!("<span style=\"background-color:#20233f;color:#dfe2fb;font-size:12px;{CODE}\">&nbsp;{}&nbsp;</span>", escape(&t).replace('\n', " ")); i = (e + n).min(c.len()); continue; }
            for _ in 0..n { o.push('`'); } i += n; continue;
        }
        let pic = x == '!' && c.get(i + 1) == Some(&'['); if x == '[' || pic {
            let a = i + 1 + pic as usize; let (mut d, mut e) = (1, a); while e < c.len() { match c[e] { '[' => d += 1, ']' => { d -= 1; if d == 0 { break; } } _ => {} } e += 1; }
            if e < c.len() && c.get(e + 1) == Some(&'(') {
                let (mut d, mut z) = (1, e + 2); while z < c.len() { match c[z] { '(' => d += 1, ')' => { d -= 1; if d == 0 { break; } } _ => {} } z += 1; }
                if z < c.len() { let u = text(&c[e + 2..z]); let u = u.trim().split(" \"").next().unwrap_or("").trim_matches(['<', '>']).to_owned(); let t = if depth < 6 { run(&c[a..e], false, depth + 1) } else { escape(&text(&c[a..e])) }; let t = if t.is_empty() { escape(&u) } else { t }; o += &if url_ok(&u) { anchor(&u, &t) } else { t }; i = z + 1; continue; }
                if live { o += &run(&c[a..e], false, depth + 1); break; }   // adres linku jeszcze przychodzi
            }
        }
        if x == '<' && let Some(e) = find(c, i, &['>']) { let u = text(&c[i + 1..e]); if url_ok(&u) { o += &anchor(&u, &escape(&u)); i = e + 1; continue; } }
        if x == 'h' && !word(i.checked_sub(1).and_then(|k| c.get(k))) && (c[i..].starts_with(&['h', 't', 't', 'p', ':', '/', '/']) || c[i..].starts_with(&['h', 't', 't', 'p', 's', ':', '/', '/'])) {
            let mut e = i; while e < c.len() && !c[e].is_whitespace() && !['<', '>', '"', '`', '|'].contains(&c[e]) { e += 1; } while e > i && ".,;:!?*_'”)]}".contains(c[e - 1]) && !(c[e - 1] == ')' && c[i..e].contains(&'(')) { e -= 1; }
            let u = text(&c[i..e]); if url_ok(&u) { o += &anchor(&u, &escape(&u)); i = e; continue; }
        }
        if depth < 6 && ['*', '_', '~'].contains(&x) {
            let n = c[i..].iter().take_while(|y| **y == x).count().min(3); let before = i.checked_sub(1).and_then(|k| c.get(k)); let opens = c.get(i + n).is_some_and(|y| !y.is_whitespace()) && !(x == '_' && word(before));
            if opens && (x != '~' || n == 2) {
                let mark = vec![x; n]; let mut j = i + n; let end = loop { match find(c, j, &mark) { Some(e) if !c[e - 1].is_whitespace() && !(x == '_' && word(c.get(e + n))) && (n > 1 || (c.get(e + 1) != Some(&x) && (e == 0 || c[e - 1] != x))) => break Some(e), Some(e) => j = e + 1, None => break None } };
                let (a, b) = match (x, n) { ('~', _) => ("<s>", "</s>"), (_, 1) => ("<i>", "</i>"), (_, 2) => ("<b>", "</b>"), _ => ("<b><i>", "</i></b>") };
                if let Some(e) = end { o += a; o += &run(&c[i + n..e], false, depth + 1); o += b; i = e + n; continue; }
                if live && n > 1 { o += a; o += &run(&c[i + n..], true, depth + 1); o += b; break; }
            } else if live && i + n == c.len() { break; }   // sam znacznik na końcu – reszta zaraz przyjdzie
            for _ in 0..n { put(&mut o, x); } i += n; continue;
        }
        put(&mut o, x); i += 1;
    } o
}

#[cfg(test)] mod t {
    use super::*; fn h(s: &str) -> String { markdown(s, false).html } fn li(s: &str) -> String { inline(s, false) }
    #[test] fn wyroznienia_i_linki() {
        assert_eq!(li("**a** *b* ~~c~~ ***d***"), "<b>a</b> <i>b</i> <s>c</s> <b><i>d</i></b>"); assert_eq!(li("snake_case_x i 2*3*4 oraz 5 * 6"), "snake_case_x i 2<i>3</i>4 oraz 5 * 6"); assert_eq!(li("**niedomknięte"), "**niedomknięte"); assert_eq!(inline("**nied", true), "<b>nied</b>"); assert_eq!(inline("ok **", true), "ok ");
        assert_eq!(li("[Luna](https://a.pl/x?a=1&b=2)"), "<a href='https://a.pl/x?a=1&amp;b=2'>Luna</a>"); assert_eq!(li("[zły](javascript:alert(1)) i [plik](file:///c:/x)"), "zły i plik"); assert_eq!(li("![obraz](https://zly.pl/p.png)"), "<a href='https://zly.pl/p.png'>obraz</a>");
        assert_eq!(li("Zob. https://a.pl/b, albo (https://a.pl/c)."), "Zob. <a href='https://a.pl/b'>https://a.pl/b</a>, albo (<a href='https://a.pl/c'>https://a.pl/c</a>)."); assert_eq!(li("a\\*b\\*"), "a*b*"); assert_eq!(li("**[t](https://a.pl/xx)**"), "<b><a href='https://a.pl/xx'>t</a></b>");
    }
    #[test] fn nic_obcego_nie_przechodzi() {
        for s in ["<img src=x onerror=1>", "<script>x</script>", "`<b>`", "```\n<img src='http://z'>\n```", "[<img src=a>](https://a.pl/x)", "# <u>x</u>", "| <i>a</i> | b |\n|---|---|\n| <img> | x |", "- <img>\n  > <img>", "[a](https://a.pl/'onx='1)", "<https://a.pl/'><img>"] {
            let o = h(s); for bad in ["<img", "<script", "<u>", "href='https://a.pl/'"] { assert!(!o.contains(bad), "{s} → {o}"); }
        }
    }
    #[test] fn bloki() {
        let p = markdown("Tak:\n```rust\nfn a() {\n    1 < 2\n}\n```\nKoniec", false); assert_eq!(p.codes, ["fn a() {\n    1 < 2\n}"]); assert!(p.html.contains("kod:0") && p.html.contains("1 &lt; 2") && p.html.ends_with("Koniec</p>"));
        assert_eq!(markdown("```py\nx = 1", true).codes, ["x = 1"]); assert!(h("a\nb").contains("a<br>b")); assert!(h("# T").contains("font-size:19px")); assert_eq!(h("#hash").matches("<p").count(), 1); assert!(h("a\n\n---\n\nb").contains("line-height:1px"));
        let t = h("| A | B |\n|:--|--:|\n| 1 | `a|b` |\n| 2 |\nkoniec"); assert_eq!(t.matches("<tr>").count(), 3); assert!(t.contains("align='right'") && t.contains("a|b") && t.ends_with("koniec</p>"), "{t}"); assert!(!h("a | b\nc").contains("<table"));
        assert!(h("> cytat\n> dalej\n\npo").contains("cytat<br>dalej"));
    }
    #[test] fn listy() {
        let o = h("1. raz\n2. dwa\n   - pod\n   - pod2\n3. trzy"); assert_eq!(o.matches("<ol").count(), 1, "{o}"); assert_eq!(o.matches("<ul").count(), 1); assert_eq!(o.matches("<li").count(), 5);
        let o = h("1. raz\n\n   ```\n   kod\n   ```\n2. dwa"); assert_eq!((o.matches("<ol").count(), o.matches("<li").count()), (1, 2), "{o}"); assert!(o.contains(">kod<") || o.contains("kod</td>"), "{o}"); assert!(h("3. trzy").contains("start='3'"));
        let o = h("- a\n- b\n\nTekst\n- c"); assert_eq!(o.matches("<ul").count(), 2, "{o}"); assert!(h("- [x] zrobione\n- [ ] nie").contains("[x]")); let o = h("- a\n\n- b"); assert_eq!(o.matches("<ul").count(), 1, "{o}");
        let o = h("Kroki:\n* **A**: x\n* B\n    1. c\n    2. d\n* E"); assert_eq!((o.matches("<ul").count(), o.matches("<ol").count(), o.matches("<li").count()), (1, 1, 5), "{o}");
    }
    #[test] fn zawsze_konczy() {   // dowolny początek długiej odpowiedzi – jak w trakcie pisania
        let s = "# T\n1. **a** `b`\n   - [x](https://a.pl/y) ![i](z)\n\n> q\n> - w\n\n| a | b |\n|---|---|\n| *c* | ~~d~~ |\n```js\nlet x = `1`;\n```\n***x** y_z_ \\* <b>ą</b> https://a.pl/(x)\n- - -\n+ ż\n";
        let c: Vec<char> = s.chars().collect(); for n in 0..=c.len() { let t: String = c[..n].iter().collect(); for l in [false, true] { let p = markdown(&t, l); assert!(!p.html.contains("<b>ą") && p.html.matches("<table").count() == p.html.matches("</table>").count()); } }
        markdown(&"> ".repeat(500), true); markdown(&"[".repeat(3000), true); markdown(&"*".repeat(3000), false); markdown(&"- ".repeat(300), true);
    }
}
