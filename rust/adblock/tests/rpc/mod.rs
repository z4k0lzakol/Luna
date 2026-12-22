//! Wywołania pakietu po nazwie (JSON) – używa ich serwer dla testów w Pythonie (examples/rpc.rs) i odtwarzanie zapisanych przypadków (tests/przypadki.rs).
#![allow(dead_code)]
use luna_adblock::{bin::Rd, catalog, compiler as c, cosmetic as cos, netfilter as nf, psl, py, pyre, resources as res, scriptlet_names as sn, scriptlets as sl};
use serde_json::{Map, Value as J, json};
use std::{collections::{HashMap, HashSet}, path::Path};

#[derive(Default)] pub struct Server { nets: Vec<nf::NetEngine>, builders: Vec<c::Builder>, psls: Vec<psl::Psl>, generic: cos::Generic, sites: Vec<c::SiteDb> }
fn s(v: &J) -> &str { v.as_str().unwrap_or("") }
fn strs(v: &J) -> Vec<&str> { match v { J::String(x) => vec![x], J::Array(a) => a.iter().filter_map(|x| x.as_str()).collect(), _ => vec![] } }
fn pstr(v: &J) -> String { match v { J::String(x) => x.clone(), J::Bool(true) => "True".into(), J::Bool(false) => "False".into(), J::Null => "None".into(), x => x.to_string() } }
fn hex(b: &[u8]) -> String { b.iter().map(|b| format!("{b:02x}")).collect() }
pub fn dec(d: Option<nf::Decision>) -> J { match d { None => J::Null, Some(nf::Decision::Block(t)) => json!(["block", &*t]), Some(nf::Decision::Redirect(n, t)) => json!(["redirect", n, t]), Some(nf::Decision::RemoveParam(u, t)) => json!(["removeparam", u, t]) } }
fn sel(r: Result<c::Sel, c::SelErr>) -> J { match r { Ok(c::Sel::Hide(x)) => json!(["hide", x]), Ok(c::Sel::Style(x, y)) => json!(["style", x, y]), Ok(c::Sel::Remove(x)) => json!(["remove", x]), Ok(c::Sel::Proc(x)) => json!(["proc", x]), Err(c::SelErr::Invalid(_)) => json!({"err": "invalid"}), Err(c::SelErr::Unsupported) => json!({"err": "unsupported"}) } }
pub fn rules(v: &J) -> Vec<sl::Rule> { v.as_array().into_iter().flatten().filter_map(|r| { let r = r.as_array()?; Some(sl::Rule { name: pstr(r.first()?), args: r.get(1)?.as_array()?.iter().map(pstr).collect(), trusted: r.get(2).is_some_and(|x| x.as_bool() == Some(true)) }) }).collect() }
fn stats(t: &nf::Stats) -> J { json!({"lines": t.lines, "accepted": t.accepted, "hosts": t.hosts, "duplicates": t.duplicates, "badfiltered": t.badfiltered, "badfilter_rules": t.badfilter_rules, "unsupported": t.unsupported, "unknown": t.unknown, "invalid": t.invalid, "per_list": t.per_list, "skipped_options": t.skipped_options, "by_set": nf::SETS.iter().zip(t.by_set).map(|(k, v)| (k.to_string(), v.into())).collect::<Map<_, _>>()}) }
fn cos_raw(b: &[u8]) -> J {
    let mut r = Rd::new(b, b"LUNACOS1").unwrap(); let list = |r: &mut Rd| -> Vec<String> { let n = r.n(4).unwrap(); (0..n).map(|_| r.str().unwrap().to_owned()).collect() };
    let n = r.n(8).unwrap(); let l: Map<String, J> = (0..n).map(|_| { let k = r.str().unwrap().to_owned(); (k, list(&mut r).into()) }).collect(); let h = list(&mut r); json!({"lowly": l, "high": h, "unhide": list(&mut r)})
}
impl Server {
    pub fn call(&mut self, m: &str, a: &[J]) -> J {
        let g = |i: usize| a.get(i).unwrap_or(&J::Null); let t = |i: usize| s(g(i)); let n = |i: usize| g(i).as_u64().unwrap_or(0); let push = |k: usize| (k - 1).into(); let rt = |i: usize| n(i).min(255) as u8;
        match m {
            "nf.compile" => {
                let known: Option<nf::Known> = g(1).as_array().map(|v| v.iter().map(|x| s(x).to_owned()).collect());
                let r = nf::compile_network(g(0).as_array().into_iter().flatten().map(|x| (s(&x[0]), s(&x[1]))), known.as_ref()); let b = r.bytes(); self.nets.push(nf::NetEngine::from_bytes(&b).unwrap());
                let ix = |m: &indexmap::IndexMap<String, Vec<u32>>| -> J { m.iter().map(|(k, v)| (k.clone(), v.len().into())).collect::<Map<_, _>>().into() };
                let sets: Map<String, J> = nf::SETS.iter().zip(&r.sets).map(|(k, x)| (k.to_string(), json!([ix(&x.host), ix(&x.token), ix(&x.domain), x.untok.iter().enumerate().filter(|u| !u.1.is_empty()).map(|(i, u)| (i.to_string(), u.len().into())).collect::<Map<_, _>>()]))).collect();
                json!({"id": self.nets.len() - 1, "stats": stats(&r.stats), "sets": sets, "hosts": r.hosts.len()})
            }
            "nf.load" => { self.nets.push(nf::NetEngine::from_bytes(&std::fs::read(t(0)).unwrap()).unwrap()); push(self.nets.len()) }
            "nf.psl" => { let p = self.psls[n(1) as usize].clone(); self.nets[n(0) as usize].set_registrable(p.has_data().then(|| Box::new(move |h: &str| p.registrable(h)) as nf::Registrable)); J::Null }
            "nf.match" => dec(self.nets[n(0) as usize].matches(t(1), t(2), t(3), rt(4), t(5), t(6))),
            "nf.flags" => self.nets[n(0) as usize].page_flags(t(1), t(2)).into(),
            "nf.popup" => self.nets[n(0) as usize].popup(t(1), t(2), t(3)).into(),
            "nf.all" => { let set = [nf::Role::B, nf::Role::E, nf::Role::R, nf::Role::RE, nf::Role::P, nf::Role::PE, nf::Role::F][nf::SETS.iter().position(|x| *x == t(1)).unwrap()]; self.nets[n(0) as usize].all_matching(set, t(2), t(3), t(4), rt(5), t(6)).into() }
            "nf.stats" => { let x = self.nets[n(0) as usize].stats(); json!([x.0, x.1]) }
            "nf.host_of" => nf::host_of(t(0)).into(), "nf.host_span" => { let x = nf::host_span(t(0)); json!([x.0, x.1]) } "nf.regex_tokens" => nf::regex_tokens(t(0)).into(),
            "nf.redirect" => nf::canonical_redirect(t(0), None).into(), "nf.registrable" => nf::default_registrable(t(0)).into(),
            "py.idna" => py::idna(t(0)).into(), "py.puny" => py::puny_labels(t(0)).into(), "py.quote" => py::quote(t(0)).into(), "py.unquote" => py::unquote(t(0)).into(), "py.strip" => py::strip(t(0)).into(),
            "py.lines" => py::lines(t(0)).collect::<Vec<_>>().into(), "py.js" => py::js(g(0)).into(),
            "re.search" => match pyre::PyRe::new(t(0), g(1).as_bool() == Some(true)) { None => "err".into(), Some(r) => g(2).as_array().into_iter().flatten().map(|x| r.search(s(x))).collect::<Vec<_>>().into() },
            "re.js" => match nf::filter_regex(t(0), g(1).as_bool() == Some(true)) { None => "err".into(), Some(r) => g(2).as_array().into_iter().flatten().map(|x| r.search(s(x))).collect::<Vec<_>>().into() },
            "c.eval_cond" => c::eval_cond(t(0)).into(), "c.safe_include" => catalog::safe_include_name(t(0)).into(),
            "c.preprocess" => { let (mut o, mut miss, mut st) = (vec![], vec![], c::Counts::new()); let inc = g(1).as_object().cloned().unwrap_or_default(); c::preprocess(t(0), &mut |n| match inc.get(n) { Some(x) => x.as_str().map(str::to_owned), None => { miss.push(n.to_owned()); None } }, &mut st, &mut |l| o.push(l.to_owned())); json!({"lines": o, "ask": miss, "stats": st}) }
            "c.split_args" => c::split_args(t(0)).into(), "c.selector" => sel(c::compile_selector(t(0), g(1).as_bool() == Some(true))), "c.valid_css" => c::valid_css(t(0)).into(),
            "c.lowly_key" => c::lowly_key(t(0)).into(), "c.split_top" => c::split_top(t(0)).into(), "c.norm_host" => c::norm_host(t(0)).into(), "c.split_domains" => c::split_domains(t(0)).into(),
            "c.parse_hosts" => { let h = c::parse_hosts(t(0)); json!([h.pos, h.neg, h.anc, h.bad, h.star]) } "c.parse_pat" => c::parse_pat(t(0)),
            "c.segments" => match c::segments(t(0)) { Err(_) => J::Null, Ok(v) => v.iter().map(|x| match x { c::Seg::Css(t) => json!(["css", t]), c::Seg::Op(n, a) => json!(["op", n, a]) }).collect::<Vec<_>>().into() },
            "c.build" => {   // [wiersze], lista, zaufana → wszystko, co zebrał Builder
                let mut b = c::Builder::new(); for l in strs(g(0)) { b.add(l, t(1), g(2).as_bool() == Some(true)) }
                let site: Vec<J> = b.site_rows().map(|(k, v)| json!([k, serde_json::from_str::<J>(&v).unwrap()])).collect();
                json!({"net": b.net.iter().map(|x| &x.0).collect::<Vec<_>>(), "site": site, "cos": cos_raw(&b.cos_bytes()), "dropped": b.dropped, "counts": b.counts, "detail": b.detail, "errors": b.errors})
            }
            "c.main" => c::main(&a.iter().map(|x| s(x).to_owned()).collect::<Vec<_>>()).into(),
            "c.read_build" => { let d = Path::new(t(0)); let rows = c::SiteDb::open(&d.join("site.luna")).unwrap().rows().unwrap(); json!({"cos": cos_raw(&std::fs::read(d.join("cos.luna")).unwrap()), "rows": rows}) }
            "site.open" => { self.sites.push(c::SiteDb::open(Path::new(t(0))).unwrap()); push(self.sites.len()) } "site.get" => self.sites[n(0) as usize].get(t(1)).into(),
            "psl.parse" => psl::parse(t(0)).into_iter().map(|(k, v)| (k.into(), v.into())).collect::<Map<_, _>>().into(),
            "psl.new" => { let d: Option<psl::Rules> = g(0).as_object().map(|m| m.iter().map(|(k, v)| (k.clone().into(), v.as_u64().unwrap_or(0) as u8)).collect()); self.psls.push(psl::Psl::new(d)); push(self.psls.len()) }
            "psl.load" => { self.psls.push(psl::Psl::load(Path::new(t(0)))); json!([self.psls.len() - 1, self.psls[self.psls.len() - 1].has_data()]) }
            "psl.suffix" => self.psls[n(0) as usize].public_suffix(t(1)).into(), "psl.registrable" => self.psls[n(0) as usize].registrable(t(1)).into(), "psl.keys" => self.psls[n(0) as usize].entity_keys(t(1)).into(),
            "cat.lists" => catalog::LISTS.iter().map(|l| json!({"id": l.id, "title": l.title, "desc": l.desc, "url": l.url, "fallback": l.fallback, "homepage": l.homepage, "license": l.license, "expires_h": l.expires_h, "trusted": l.trusted, "default_on": l.default_on, "includes": l.includes, "kind": l.kind})).collect::<Vec<_>>().into(),
            "cat.include_url" => catalog::get(t(0)).and_then(|l| catalog::include_url(l, t(1))).into(), "cat.enabled" => catalog::enabled_ids(|i| g(0).get(i).map(|x| x.as_bool() == Some(true))).into(),
            "cat.expired" => catalog::is_expired(t(0), &g(1).as_object().cloned().unwrap_or_default(), g(2).as_f64(), Path::new(t(3))).into(), "cat.next" => catalog::next_expiry(&strs(g(0)), &g(1).as_object().cloned().unwrap_or_default(), g(2).as_f64()).into(),
            "cat.config" => catalog::build_config(&strs(g(0)), t(1), Path::new(t(2))), "cat.save_meta" => catalog::save_meta(&g(0).as_object().cloned().unwrap_or_default(), Path::new(t(1))).is_ok().into(), "cat.load_meta" => J::Object(catalog::load_meta(Path::new(t(0)))),
            "cat.path" => { let h = Path::new(t(3)); let p = match t(0) { "root" => catalog::root(h), "lists" => catalog::lists_dir(h), "list" => catalog::list_path(t(1), h), "include" => catalog::include_path(t(1), t(2), h), _ => catalog::meta_path(h) }; p.to_string_lossy().into_owned().into() }
            "cos.load" => { let c = g(0); let l: Vec<(&str, Vec<&str>)> = c["lowly"].as_object().into_iter().flatten().map(|(k, v)| (&k[..], strs(v))).collect(); self.generic = cos::Generic::new(l, strs(&c["high"]), strs(&c["unhide"])); let x = self.generic.stats(); json!({"lowly_keys": x.0, "lowly": x.1, "high": x.2, "unhide": x.3}) }
            "cos.load_file" => { self.generic = cos::Generic::from_bytes(&std::fs::read(t(0)).unwrap()).unwrap(); let x = self.generic.stats(); json!({"lowly_keys": x.0, "lowly": x.1, "high": x.2, "unhide": x.3}) }
            "cos.lookup" => { let h: HashSet<String> = strs(g(1)).into_iter().map(str::to_owned).collect(); self.generic.lookup(&strs(g(0)), &h).into() }
            "cos.lookup_json" => { let h: HashSet<String> = strs(g(1)).into_iter().map(str::to_owned).collect(); String::from_utf8(self.generic.lookup_json(t(0), &h)).unwrap().into() }
            "cos.tokens" => cos::parse_tokens(t(0)).into(), "cos.host_script" => cos::host_script(t(0), g(1)).into(),
            "cos.host_data" => { let rows: Vec<J> = g(0).as_array().into_iter().flatten().filter_map(|r| match r { J::String(x) => serde_json::from_str(x).ok(), x => Some(x.clone()) }).collect(); cos::host_data(&rows, rt(1)) }
            "cos.static" => { let c = g(0); let gu = if c.get("gen_unhide").is_some() { strs(&c["gen_unhide"]) } else { self.generic.generic_unhide() }; let h: Vec<&str> = if c.get("high").is_some() { strs(&c["high"]) } else { self.generic.high_selectors().iter().map(|x| &**x).collect() }; cos::static_script(s(&c["sr"]), h, &gu, strs(&c["allow"])).into() }
            "res.table" => luna_adblock::tabele::RES.iter().map(|(n, m, x)| (n.to_string(), match x { luna_adblock::tabele::Src::Bytes(b) => json!([m, hex(b), null]), luna_adblock::tabele::Src::File(f) => json!([m, null, f]) })).collect::<Map<_, _>>().into(),
            "res.names" => { let mut v: Vec<&str> = res::names().collect(); v.sort_unstable(); v.dedup(); v.into() } "res.canonical" => res::canonical(t(0)).into(), "res.get" => res::get(t(0)).map_or(J::Null, |r| json!([r.0, hex(r.1)])),
            "res.body" => res::script_body(t(0)).into(), "res.default" => res::default_for(rt(0), t(1)).into(), "res.lib" => res::known_library(t(0), g(1).as_u64().map(|x| x as u8)).into(),
            "sn.canonical" => sn::canonical(t(0)).into(), "sn.trusted" => sn::is_trusted_only(t(0)).into(),
            "sn.tables" => { use luna_adblock::tabele::*; json!({"ALIASES": SN_ALIASES.iter().map(|x| (x.0.to_owned(), x.1.into())).collect::<Map<_, _>>(), "KNOWN": SN_KNOWN, "SUPPORTED": SN_SUPPORTED, "TRUSTED_ONLY": SN_TRUSTED_ONLY}) }
            "sl.configure" => { sl::configure(t(0)); J::Null } "sl.secret" => (&sl::SECRET[..]).into(), "sl.available" => sl::available().into(), "sl.strip" => sl::strip(t(0)).into(), "sl.runtime" => sl::runtime_source().into(),
            "sl.build" => sl::build(&rules(g(0)), g(1).as_str()).map_or(J::Null, |x| if g(2) == true { x.replace(&sl::SECRET[..], "SEKRET").into() } else { x.into() }), "sl.fake" => sl::fake_body(t(0), t(1)).map_or(J::Null, |r| json!([r.0, hex(&r.1)])),
            _ => json!({"err": format!("nieznane wywołanie {m}")}),
        }
    }
}
/// Długie wyniki zapisujemy w przypadkach jako skrót.
pub fn short(v: J) -> J { let s = v.to_string(); if s.len() > 600 { json!({"h64": format!("{:016x}", py::h64(s.as_bytes())), "len": s.len()}) } else { v } }
pub type Any = HashMap<String, J>;
