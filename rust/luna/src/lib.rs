//! Luna: okno przeglądarki i start programu (`class Browser` i część po niej z luna.py).
#![allow(non_snake_case)]
/// Jak `luna_core::bind!`, ale przyjmuje też `&Browser`.
macro_rules! bind {
    ($me:ident, |$($a:pat_param),* $(,)?| $e:expr) => {{ let w_ = $me.weak(); move |$($a),*| { if let Some($me) = w_.up() { let _ = &$me; { $e }; } } }};
    ($me:ident => $d:expr, |$($a:pat_param),* $(,)?| $e:expr) => {{ let w_ = $me.weak(); move |$($a),*| { if let Some($me) = w_.up() { let _ = &$me; $e } else { $d } } }};
}
pub(crate) use bind;
mod aitools; pub mod board; pub mod browser; pub mod calm; pub mod curtain; mod consent; mod clips; mod recall; mod context; mod drafts; pub mod ext; mod features; pub mod hooks; mod later; mod menus; pub mod mixer; mod nav; mod night; mod pages; mod palette; pub mod shelf; mod watch; mod year; pub mod prelude; pub mod start; mod tabs; pub mod tide; pub mod trail; mod vault; mod workspaces;
pub use hooks::shield;
pub use start::main;
