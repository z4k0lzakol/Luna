//! Nazwy scriptletów: aliasy, znane, zaufane, zaimplementowane (tabele w tabele.rs).
use crate::tabele::*;
use rustc_hash::{FxHashMap, FxHashSet};
use std::sync::LazyLock;
pub static ALIASES: LazyLock<FxHashMap<&str, &str>> = LazyLock::new(|| SN_ALIASES.iter().copied().collect());
pub static KNOWN: LazyLock<FxHashSet<&str>> = LazyLock::new(|| SN_KNOWN.iter().copied().collect());
pub static SUPPORTED: LazyLock<FxHashSet<&str>> = LazyLock::new(|| SN_SUPPORTED.iter().copied().collect());
pub static TRUSTED_ONLY: LazyLock<FxHashSet<&str>> = LazyLock::new(|| SN_TRUSTED_ONLY.iter().copied().collect());
/// 'nostif.js' → 'prevent-setTimeout'; 'ubo-aopr' → 'abort-on-property-read'; nieznana → None.
pub fn canonical(name: &str) -> Option<&'static str> {
    let n = crate::py::strip(name); let n = n.strip_prefix("ubo-").unwrap_or(n);
    let f = |n: &str| ALIASES.get(n).or_else(|| KNOWN.get(n)).copied();
    f(n).or_else(|| n.strip_suffix(".js").and_then(f))
}
pub fn is_trusted_only(name: &str) -> bool { TRUSTED_ONLY.contains(name) || canonical(name).is_some_and(|c| TRUSTED_ONLY.contains(c)) }
