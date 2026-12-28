//! `okno agent OPCJE.json` – pełne okno Luny sterowane liniami JSON {"id","c","a"} (tests/zlozone.py); to samo w tests/okno.py.
use super::*;
use luna_secure::link::Link;

fn out(v: V) { let mut o = std::io::stdout().lock(); let _ = writeln!(o, "{}", json_dumps(&v, None)); let _ = o.flush(); }
fn odp(id: &V, r: impl Into<V>) { out(dict! {"id" => id.clone(), "r" => r.into()}.into()); }
fn klawisz(x: &QWidget, c: char) {
    let (k, t) = match c { '\t' => (0x0100_0001, "\t".into()), '\n' => (0x0100_0004, "\r".into()), '\u{8}' => (0x0100_0003, "\u{8}".into()), c => (c.to_uppercase().next().unwrap_or(c) as i64, c.to_string()) }; testy::key(x, k, if c.is_uppercase() { 0x0200_0000 } else { 0 }, &t);
}
fn procesy() -> List { let mut l: Vec<i64> = okna().iter().flat_map(|b| b.tabs()).filter(|t| !t.asleep.get()).flat_map(|t| t.views()).map(|v| v.page.w.renderProcessPid()).filter(|p| *p > 0).collect(); l.sort(); l.dedup(); l.into_iter().lst() }
fn cmd(c: &V) -> Option<V> {
    let id = c.get("id"); let a = c.get("a").l(); let s = |i: i64| a.at(i).s();
    if c.get("c") == "koniec" { single_shot(0, || { for b in okna().iter().filter(|b| !b.primary) { b.w.close(); } for b in okna() { b.w.close(); } }); return Some(V::Null); }   // zwykłe zamknięcie: program kończy się sam po ostatnim oknie
    let b = w(); let lm = || link_manager(&b.store); let link = || lm().link().expect("bez połączenia");
    Some(match &c.get("c").s()[..] {
        "krok" => { let k = a.at(0).l(); let o = k.at(-1); let o = if o.get("odp") == V::Null { V::Null } else { o }; let k: List = if o == V::Null { k } else { k.iter().take(k.len() - 1).collect() }; ODP.with(|x| *x.borrow_mut() = o.get("odp").l().iter().map(|x| x.l()).collect()); krok(&k); ZAP.with(|z| z.take()).into_iter().lst().into() }
        "stan" => js(stan()), "laduje" => (laduje() || alive(popup().0)).into(), "animacje" => luna_ui::hires_count().into(), "procesy" => procesy().into(),
        "zwroc" => { let v = b.web()?; v.page.w.runJavaScript_s_cb(&s(0), move |r| odp(&id, r)); return None; }
        "pisz" => { let v = b.web()?; let x = v.w.focusProxy(); v.w.setFocus(); for c in s(0).chars() { klawisz(&x, c); } V::Null }
        "klik" => { let v = b.web()?; let x = v.w.focusProxy(); v.w.setFocus(); for t in ['m', 'd', 'u'] { mysz(&x, t, a.at(0).f(), a.at(1).f(), 1, 0); } V::Null }
        "licz" => { testy::flush(); dict! {"widzety" => testy::widgets() as i64, "obiekty" => okna().iter().map(|b| testy::children(&b.w) as i64).sum::<i64>() + testy::children(&QCoreApplication::instance()) as i64, "okna" => windows().len(), "karty" => b.tabs().len()}.into() }
        "plik" => std::fs::read_to_string(data_file(&s(0))).ok().and_then(|t| json_loads(&t)).unwrap_or_default(), "sejf" => vault().map(|v| V::from(v.data())).unwrap_or_default(), "sejf_plik" => Vault::new().data().into(),
        "html" => { b.web()?.page.w.setHtml_s_Url(&s(0), &QUrl::new_s(&s(1))); V::Null }
        "zapisz" => { b.store.settings.set(&s(0), a.at(1)); b.store.save_settings(); V::Null } "kafelki" => { b.store.set_items(a.at(0).l()); b.store.save(true); V::Null } "zakladki" => { Bookmarks::set_items(a.at(0).l()); Bookmarks::save(); V::Null } "sejf_ustaw" => { let v = vault()?; v.data().set(&s(0), a.at(1)); v.save(); V::Null }
        "kontenery" => okna().iter().map(|b| b.tabs().iter().map(|t| t.container.borrow().clone()).lst()).lst().into(),
        "dane" => dict! {"kafelki" => b.store.items(), "zakladki" => Bookmarks::items(), "zakreslenia" => Highlights::data(), "czytaj" => ReadLater::get().items(), "ostatnie" => b.store.recent(), "polaczone" => lm().other_tabs().into_iter().map(|t| V::from(list![t.0, t.2])).lst()}.into(),
        "pasek" => { let n = &b.ui.notice; dict! {"text" => n.text.text(), "visible" => n.w.isVisible(), "buttons" => (0..n.btns.count()).map(|i| V::from(QPushButton(n.btns.itemAt(i).widget().0).text())).lst()}.into() }
        "pobrane" => downloads().map(|d| d.items().iter().map(|r| V::from(list![r.downloadFileName(), r.state(), r.receivedBytes(), r.totalBytes()])).lst()).unwrap_or_default().into(),
        "schowek" => { let c = QGuiApplication::clipboard(); if !a.is_empty() { c.setText(&s(0)); } c.text().into() }
        "polacz" => { let ok = lm().start(); let l = lm().link(); dict! {"ok" => ok, "error" => lm().error(), "port" => l.as_ref().and_then(|l| l.port()).map(i64::from), "id" => l.as_ref().map(|l| l.id()), "fp" => l.as_ref().map(|l| l.fp())}.into() }
        "kod" => Link::parse_pair_uri(&link().pair_uri()).ok().and_then(|u| u["code"].as_str().map(str::to_owned)).unwrap_or_default().into(), "zgoda" => { lm().set_feat(&s(0), a.at(1).truthy()); V::Null }
        "paruj" => { let (l, n) = (link(), id.i()); let (x, p, f, k) = (s(0), a.at(1).i() as u16, s(2), s(3)); std::thread::spawn(move || { let r = l.pair_with(&x, p, &f, &k).map(|p| p.id).map_err(|e| e.to_string()); out(match r { Ok(v) => dict! {"id" => n, "r" => v}, Err(e) => dict! {"id" => n, "r" => format!("BŁĄD {e}")} }.into()); }); return None; }
        "widac" => { link().saw(&s(0), &s(1), &s(2), &s(3), &s(4), a.at(5).i() as u16); V::Null } "sparowane" => lm().peers().iter().map(|p| V::from(p.id.as_str())).lst().into(), "wyslij_adres" => { lm().send_url(&s(0), &s(1), &s(2)); V::Null } "synchronizuj" => { lm().sync_all(); V::Null }
        "wyslij_pliki" => { lm().send_files(luna_services::Dest::Peer(s(0)), a.at(1).l().strs()); V::Null }
        x => format!("nieznane polecenie {x}").into(),
    })
}
pub fn start(o: &V) {
    let o2 = o.clone(); luna_services::services_hooks(|h| { *h.test_link.borrow_mut() = Some(Rc::new(move |x| { x.listen = std::net::Ipv4Addr::LOCALHOST; x.port = 0; x.discovery = false; x.name = o2.get("name").s_or("Komputer testowy"); }));
        if let Some(f) = o.get("files").str().map(PathBuf::from) { *h.test_files_dir.borrow_mut() = Some(Rc::new(move || f.clone())); } });
    PORT.with(|p| *p.borrow_mut() = o.get("port").s()); OUT.with(|x| *x.borrow_mut() = PathBuf::from(o.get("out").s_or("."))); let app = QCoreApplication::instance();
    drop(luna_app::start::open_main()); let list: luna_base::Windows = Rc::new(|| windows().into_iter().map(|b| Rc::new(b) as Rc<dyn LunaWindow>).collect()); let _srv = listen_for_instances(&QApplication(app.0), list);
    let z = QTimer::new(); let ost = Cell::new((std::ptr::null_mut(), 0)); z.on_timeout(move || if !BEZ_PILNOWANIA.get() { pilnuj(&ost) }); z.start_i(25); BEZ_PILNOWANIA.set(o.get("bez_pilnowania").truthy());
    std::thread::spawn(|| { for l in std::io::stdin().lines() { let Ok(l) = l else { break }; post(move || { let c = json_loads(&l).unwrap_or_default(); if let Some(r) = cmd(&c) { odp(&c.get("id"), r); } }); } std::process::exit(7) });   // koniec wejścia = program sterujący zniknął
    out(dict! {"gotowe" => true}.into()); QApplication::exec(); z.stop();
}
thread_local! { static BEZ_PILNOWANIA: Cell<bool> = const { Cell::new(false) }; }
