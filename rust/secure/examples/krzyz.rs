//! Program pomocniczy testów krzyżowych (tests/krzyz_link.py, tests/krzyz_dane.py): Rust po jednej stronie, Python po drugiej.
//!   krzyz link <plik stanu> <opcje JSON>   – urządzenie Luna Link sterowane liniami JSON
//!   krzyz peer <folder>                    – to samo co tests/link_peer.py (dla mobile/test/link_test.dart)
//!   krzyz dane                             – szyfrowanie, sejf, zakładki, import… {"m": nazwa, "a": [argumenty]}
//! Katalog domowy musi być tymczasowy (USERPROFILE / HOME).
use luna_core::{Dict, List, V, dict};
use luna_secure::{link::*, util::*, *};
use serde_json::{Value as Json, json};
use std::{cell::RefCell, collections::HashMap, io::BufRead, path::{Path, PathBuf}, rc::Rc, sync::{Arc, Mutex, mpsc}, time::Duration};

fn out(v: Json) { use std::io::Write; let mut o = std::io::stdout().lock(); let _ = writeln!(o, "{v}"); let _ = o.flush(); }
fn lines() -> impl Iterator<Item = Json> { std::io::stdin().lock().lines().map_while(Result::ok).filter_map(|l| serde_json::from_str(&l).ok()) }
fn pj(p: &Peer) -> Json { json!({"id": p.id, "name": p.name, "type": p.kind, "fp": p.fp, "token": p.token, "addr": p.addr, "port": p.port, "since": p.since}) }

#[derive(Default)] struct Rpc { wait: Mutex<(u64, HashMap<u64, mpsc::Sender<Json>>)> }
impl Rpc {
    fn ask(&self, m: &str, a: Json) -> Json { let (t, r) = mpsc::channel(); let n = { let mut w = self.wait.lock().unwrap(); w.0 += 1; let n = w.0; w.1.insert(n, t); n }; out(json!({"cb": n, "m": m, "a": a})); r.recv_timeout(Duration::from_secs(30)).unwrap_or(Json::Null) }
}
fn fj(f: &FileMeta) -> Json { json!({"name": f.name, "size": f.size, "sha256": f.sha256, "type": f.kind}) }
fn pp(p: &[PathBuf]) -> Json { p.iter().map(|p| p.to_string_lossy().into_owned()).collect() }
impl Handler for Rpc {
    fn features(&self) -> Vec<String> { self.ask("features", json!([])).as_array().into_iter().flatten().map(py_text).collect() }
    fn allowed(&self, f: &str, p: Option<&Peer>) -> bool { self.ask("allowed", json!([f, p.map(pj)])) == true }
    fn on_paired(&self, p: &Peer) { self.ask("on_paired", json!([pj(p)])); }
    fn on_unpaired(&self, p: &Peer) { self.ask("on_unpaired", json!([pj(p)])); }
    fn on_open(&self, p: &Peer, u: &str, t: &str) { self.ask("on_open", json!([pj(p), u, t])); }
    fn get_tabs(&self, p: &Peer) -> Json { self.ask("get_tabs", json!([pj(p)])) }
    fn on_clip(&self, p: &Peer, t: &str) { self.ask("on_clip", json!([pj(p), t])); }
    fn on_sync(&self, p: &Peer, d: Json) -> Result<Json, String> { Ok(self.ask("on_sync", json!([pj(p), d]))) }
    fn offer_files(&self, p: &Peer, f: &[FileMeta]) -> Vec<usize> { self.ask("offer_files", json!([pj(p), f.iter().map(fj).collect::<Vec<_>>()])).as_array().into_iter().flatten().filter_map(|x| x.as_u64()).map(|x| x as usize).collect() }
    fn files_dir(&self) -> PathBuf { py_text(&self.ask("files_dir", json!([]))).into() }
    fn on_file(&self, p: &Peer, f: &Path, m: &FileMeta) { self.ask("on_file", json!([pj(p), f.to_string_lossy(), fj(m)])); }
    fn on_files_done(&self, p: &Peer, f: &[PathBuf]) { self.ask("on_files_done", json!([pj(p), pp(f)])); }
    fn on_remote(&self, p: &Peer, c: &str, v: &Json) { self.ask("on_remote", json!([pj(p), c, v])); }
    fn on_notify(&self, p: &Peer, t: &str, b: &str, k: &str) { self.ask("on_notify", json!([pj(p), t, b, k])); }
    fn on_approve(&self, p: &Peer, w: &str, d: &str) -> bool { self.ask("on_approve", json!([pj(p), w, d])) == true }
    fn nearby_changed(&self) { self.ask("nearby_changed", json!([])); }
}
fn near(n: &Nearby) -> Json { json!({"id": n.id, "name": n.name, "type": n.kind, "fp": n.fp, "addr": n.addr, "port": n.port, "seen": n.seen, "paired": n.paired, "clash": n.clash}) }
fn link_op(l: &Link, m: &str, a: &Json) -> Result<Json, LinkError> {
    let s = |i: usize| a[i].as_str().unwrap_or("").to_owned(); let n = |i: usize| a[i].as_u64().unwrap_or(0) as u16; let sec = |i: usize| Duration::from_secs_f64(a[i].as_f64().unwrap_or(10.0));
    Ok(match m {
        "start" => { l.start()?; json!(true) } "stop" => { l.stop(); json!(null) } "ensure_cert" => { l.ensure_cert()?; json!(null) }
        "id" => l.id().into(), "name" => l.name().into(), "fp" => l.fp().into(), "port" => l.port().into(), "udp" => l.discovering().into(), "code" => l.code().map(|c| json!([c, 0])).into(), "new_code" => l.new_code().into(), "pair_uri" => l.pair_uri().into(),
        "peers" => l.peers().iter().map(|p| (p.id.clone(), pj(p))).collect::<serde_json::Map<_, _>>().into(), "nearby" => l.nearby().iter().map(|p| (p.id.clone(), near(p))).collect::<serde_json::Map<_, _>>().into(),
        "set_addr" => { l.set_peer_addr(&s(0), &s(1), n(2)); json!(null) } "set_name" => { l.set_name(&s(0)); json!(null) } "rename_peer" => { l.rename_peer(&s(0), &s(1)); json!(null) }
        "pair_with" => pj(&l.pair_with(&s(0), n(1), &s(2), &s(3))?), "pair_from_uri" => pj(&l.pair_from_uri(&s(0))?), "forget" => { l.forget(&s(0), a[1] != false); json!(null) }
        "open_on" => l.open_on(&s(0), &s(1), &s(2))?, "tabs_of" => l.tabs_of(&s(0))?, "clip_to" => l.clip_to(&s(0), &s(1))?, "sync_with" => l.sync_with(&s(0), &a[1])?, "remote" => l.remote(&s(0), &s(1), a[2].clone())?,
        "notify" => l.notify(&s(0), &s(1), &s(2), &s(3))?, "approve" => l.approve(&s(0), &s(1), &s(2))?.into(),
        "_call" => l.call(&s(0), n(1), &s(2), &s(3), &s(4), (!a[5].is_null()).then_some(&a[5]), a[6].as_str(), sec(7))?,
        "send_files" => {
            let t = match a[0].as_str() { Some(id) => Target::from(id), None => Target::Near { addr: py_text(&a[0]["addr"]), port: a[0]["port"].as_u64().unwrap_or(0) as u16, fp: py_text(&a[0]["fp"]) } };
            let p: Vec<PathBuf> = a[1].as_array().into_iter().flatten().map(|p| py_text(p).into()).collect(); let stop = a[2].as_u64().unwrap_or(u64::MAX); let seen = Mutex::new(vec![]);
            let n = l.send_files(&t, &p, &|d, t, n| seen.lock().unwrap().push(json!([d, t, n])), &|| seen.lock().unwrap().last().is_some_and(|x| x[0].as_u64() >= Some(stop)))?; json!([n, *seen.lock().unwrap()])
        }
        _ => return Err(LinkError::Msg(format!("nieznane: {m}"))),
    })
}
fn link_main(path: &str, o: &str) {
    let o: Json = serde_json::from_str(o).unwrap_or_default(); let rpc = Arc::new(Rpc::default());
    let l = Link::new(path, rpc.clone(), Options { name: py_text(&o["name"]), kind: py_text(&o["type"]), port: o["port"].as_u64().unwrap_or(0) as u16, discovery: o["discovery"] == true, discovery_port: o["discovery_port"].as_u64().unwrap_or(0) as u16, listen: std::net::Ipv4Addr::LOCALHOST });
    out(json!({"ready": true}));
    for c in lines() {
        if let Some(n) = c["cb"].as_u64() { if let Some(t) = rpc.wait.lock().unwrap().1.remove(&n) { let _ = t.send(c["r"].clone()); } continue; }
        let l = l.clone();
        std::thread::spawn(move || match link_op(&l, c["m"].as_str().unwrap_or(""), &c["a"]) { Ok(r) => out(json!({"id": c["id"], "r": r})), Err(e) => out(json!({"id": c["id"], "err": e.to_string(), "kind": match e { LinkError::Msg(_) => "link", LinkError::Pin => "pin", LinkError::Os(_) => "os" }})) });
    }
    l.stop();
}

struct PeerH(PathBuf);
impl Handler for PeerH {
    fn features(&self) -> Vec<String> { ["open", "tabs", "clip", "sync", "files", "remote", "notify"].map(String::from).into() }
    fn allowed(&self, _: &str, _: Option<&Peer>) -> bool { true }
    fn on_paired(&self, p: &Peer) { out(json!({"ev": "paired", "name": p.name, "type": p.kind})); }
    fn on_open(&self, _: &Peer, url: &str, title: &str) { out(json!({"ev": "open", "url": url, "title": title})); }
    fn get_tabs(&self, _: &Peer) -> Json { json!([{"url": "https://z-komputera.example.org/", "title": "Z komputera"}]) }
    fn on_clip(&self, _: &Peer, text: &str) { out(json!({"ev": "clip", "text": text})); }
    fn on_sync(&self, _: &Peer, d: Json) -> Result<Json, String> {
        let mut c: Vec<String> = d["cols"].as_object().into_iter().flatten().map(|x| x.0.clone()).collect(); c.sort(); out(json!({"ev": "sync", "cols": c, "tabs": d["tabs"].as_array().map_or(0, Vec::len)}));
        Ok(json!({"v": 1, "device": "pc", "name": "Komputer", "t": 2_000_000_000, "cols": {"bookmarks": [{"title": "Z komputera", "url": "https://bm.example.org", "folder": "Praca"}]}, "mtime": {"bookmarks": 2_000_000_000}, "logins": [], "deleted": {}, "tabs": [{"url": "https://karta.example.org", "title": "Karta"}]}))
    }
    fn offer_files(&self, _: &Peer, f: &[FileMeta]) -> Vec<usize> { (0..f.len()).collect() }
    fn files_dir(&self) -> PathBuf { self.0.join("odebrane") }
    fn on_files_done(&self, _: &Peer, p: &[PathBuf]) { out(json!({"ev": "files", "names": p.iter().map(|p| p.file_name().unwrap_or_default().to_string_lossy()).collect::<Vec<_>>(), "sizes": p.iter().map(|p| p.metadata().map_or(0, |m| m.len())).collect::<Vec<_>>()})); }
    fn on_remote(&self, _: &Peer, cmd: &str, value: &Json) { out(json!({"ev": "remote", "cmd": cmd, "value": value})); }
    fn on_notify(&self, _: &Peer, title: &str, body: &str, _: &str) { out(json!({"ev": "notify", "title": title, "body": body})); }
}
fn peer_main(dir: &Path) -> Result<(), LinkError> {
    std::fs::create_dir_all(dir)?; let l = Link::new(dir.join("pc.json"), Arc::new(PeerH(dir.into())), Options { name: "Komputer testowy".into(), port: 0, discovery: false, listen: std::net::Ipv4Addr::LOCALHOST, ..Default::default() });
    l.start()?; let d = Link::parse_pair_uri(&l.pair_uri())?; out(json!({"ev": "ready", "port": l.port(), "fp": l.fp(), "code": d["code"], "id": l.id()}));
    for c in lines() {
        let r = (|| {
            let p = l.peers().into_iter().next().ok_or(LinkError::Msg("brak urządzeń".into()))?; let s = |k: &str| py_text(&c[k]); if c["addr"].is_string() { l.set_peer_addr(&p.id, &s("addr"), c["port"].as_u64().unwrap_or(0) as u16); }
            match s("cmd").as_str() {
                "open" => { l.open_on(&p.id, &s("url"), "z komputera")?; } "clip" => { l.clip_to(&p.id, &s("text"))?; } "notify" => { l.notify(&p.id, &s("title"), c["body"].as_str().unwrap_or(""), "")?; }
                "files" => { let f = dir.join(s("name")); std::fs::write(&f, (0..=255u8).collect::<Vec<_>>().repeat(c["kb"].as_u64().unwrap_or(0) as usize * 4))?; let n = l.send_files(&Target::from(p.id.as_str()), std::slice::from_ref(&f), &|_, _, _| {}, &|| false)?; out(json!({"ev": "sent", "n": n, "size": f.metadata()?.len(), "peer": p.name})); }
                _ => {}
            }
            Ok::<_, LinkError>(())
        })();
        out(match r { Ok(()) => json!({"ev": "done", "cmd": c["cmd"]}), Err(e) => json!({"ev": "error", "error": e.to_string()}) });
    }
    l.stop(); Ok(())
}

/// Dane wyższych pakietów w pamięci – do testu scalania.
struct Mem { st: Dict, tiles: RefCell<List>, hl: RefCell<Dict>, rl: RefCell<List> }
impl SyncData for Mem {
    fn settings(&self) -> Dict { self.st.clone() } fn tiles(&self) -> List { self.tiles.borrow().clone() } fn set_tiles(&self, l: List) { *self.tiles.borrow_mut() = l; }
    fn highlights(&self) -> Dict { self.hl.borrow().clone() } fn set_highlights(&self, d: Dict) { *self.hl.borrow_mut() = d; } fn readlater(&self) -> List { self.rl.borrow().clone() } fn set_readlater(&self, l: List) { *self.rl.borrow_mut() = l; }
    fn tabs(&self) -> List { List::new() } fn save_quiet(&self) {} fn settings_merged(&self) {}
}
fn dane(m: &str, a: &V, sync: &RefCell<Option<(Rc<Mem>, Rc<Sync>)>>) -> Result<V, String> {
    let s = |i| a.at(i).s(); let b = |i| unb64(&a.at(i).s()).unwrap_or_default(); let dicts = |v: Vec<Dict>| V::from(v);
    Ok(match m {
        "backup_encrypt" => b64(&backup_encrypt(&a.at(0), &s(1))?).into(), "backup_decrypt" => backup_decrypt(&b(0), &s(1))?,
        "aes_enc" => { let (c, t) = aes_gcm_encrypt(&b(0), &b(1), &b(2))?; vec![b64(&c), b64(&t)].into() } "aes_dec" => b64(&aes_gcm_decrypt(&b(0), &b(1), &b(2), &b(3))?).into(),
        "dpapi" => b64(&dpapi(&b(0), a.at(1).truthy())?).into(), "card" => { let (m, y) = card_date(&a.at(1), &a.at(2)); vec![V::from(card_ok(&s(0))), card_brand(&s(0)).into(), m.into(), y.into(), card_title(&a.at(3).d()).into()].into() }
        "totp" => totp_code(&s(0), a.at(1).int()).map_or(V::Null, |(c, l)| V::from(vec![V::from(c), l.into()])), "gen_password" => gen_password(a.at(0).i() as usize).into(),
        "safe_name" => safe_name(&s(0)).into(), "mime" => mime(&s(0)).into(), "origin_of" => origin_of(&s(0)).into(), "base_domain" => base_domain(&s(0)).into(), "lookalike" => lookalike(&s(0), &a.at(1).l().strs().into_iter().collect()).into(), "known" => known_login_domains().into_iter().collect::<Vec<_>>().into(),
        "bookmarks_html" => bookmarks_html(&a.at(0).l(), &a.at(1).l()).into(), "parse_html" => dicts(parse_bookmarks_html(&s(0))), "unescape" => unescape(&s(0)).into(), "hash" => Sync::hash(&a.at(0)).into(),
        "import_bookmarks" => dicts(import_bookmarks(Path::new(&s(0)))), "import_history" => dicts(import_history(Path::new(&s(0)), 1000)?), "import_csv" => dicts(import_passwords_csv(Path::new(&s(0)))?),
        "import_passwords" => { let (l, n) = import_passwords(Path::new(&s(0)), Path::new(&s(1)))?; V::from(vec![dicts(l), n.into()]) }
        "vault_open" => { let v = Vault::new(); let r = dict! {"data" => v.data(), "error" => v.error.borrow().clone()}; set_vault(Some(v)); r.into() }
        "vault" => { let v = vault().ok_or("brak sejfu")?; match s(0).as_str() { "put" => v.put(&s(1), &s(2), &s(3)), "add" => { v.data().sublist(&s(1)).push(a.at(2)); v.save() } "add_quiet" => v.data().sublist(&s(1)).push(a.at(2)), "save" => v.save(), "remove" => v.remove(&s(1), &s(2)), "never" => v.set_never(&s(1), true), "merge" => v.merge_logins(&a.at(1).l(), &a.at(2).d()), "sync_pw" => v.set_sync_password(&s(1)), x => return Err(x.into()) } v.data().into() }
        "payload" => backup_payload(&BackupParts { items: a.at(0).l(), recent: List::new(), history: List::new(), settings: a.at(1).d(), highlights: Dict::new(), readlater: List::new() }), "apply_backup" => { apply_backup(&a.at(0)); luna_base::set_frozen_data(false); V::Null }
        "store_load" => luna_base::load_json(Path::new(&s(0)), a.at(1), true), "store_write" => { luna_base::write_json(Path::new(&s(0)), a.at(1)); V::Null } "bookmarks" => Bookmarks::items().into(), "bookmark_add" => Bookmarks::add(&s(0), &s(1), &s(2)).into(),
        "sync_new" => { let d = a.at(0); let h = Rc::new(Mem { st: d.get("settings").d(), tiles: d.get("tiles").l().into(), hl: d.get("highlights").d().into(), rl: d.get("readlater").l().into() }); Bookmarks::set_items(d.get("bookmarks").l()); let y = Sync::new(h.clone()); *sync.borrow_mut() = Some((h, y)); V::Null }
        "sync" => { let g = sync.borrow(); let (h, y) = g.as_ref().ok_or("brak")?; match s(0).as_str() { "write" => y.write(), "read" => y.read_all(), "merge" => y.merge(&a.at(1).d(), true, None), "payload" => return Ok(y.payload(true, None).into()), _ => {} }
            dict! {"error" => y.error.borrow().clone(), "settings" => &h.st, "tiles" => h.tiles(), "bookmarks" => Bookmarks::items(), "highlights" => h.highlights(), "readlater" => h.readlater(), "vault" => vault().map(|v| v.data())}.into() }
        _ => return Err(format!("nieznane: {m}")),
    })
}
fn main() {
    let a: Vec<String> = std::env::args().collect(); let g = |i: usize| a.get(i).map_or("", String::as_str);
    match g(1) {
        "link" => link_main(g(2), g(3)), "peer" => if let Err(e) = peer_main(Path::new(g(2))) { eprintln!("{e}"); },
        _ => { let y = RefCell::default(); for l in std::io::stdin().lock().lines().map_while(Result::ok) { let c = luna_base::json_loads(&l).unwrap_or_default(); let r = match dane(&c.get("m").s(), &c.get("a"), &y) { Ok(r) => dict! {"r" => r}, Err(e) => dict! {"err" => e} }; println!("{}", luna_base::json_dumps(&V::from(r), None)); } }
    }
}
