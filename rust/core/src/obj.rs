//! Klasy Luny powiązane z obiektami Qt. Obiekt Rust żyje tak długo jak jego obiekt Qt (jak w PyQt, gdy właścicielem jest rodzic).
use luna_qt::*;
use std::{any::Any, cell::{Cell, RefCell}, collections::HashMap, rc::{Rc, Weak}};

thread_local! { static LIVE: RefCell<HashMap<(usize, std::any::TypeId), Rc<dyn Any>>> = RefCell::default(); }
/// Trzyma `rc` przy obiekcie Qt aż do jego usunięcia.
pub fn keep<T: 'static>(o: &QObject, rc: Rc<T>) {
    let k = (o.0 as usize, std::any::TypeId::of::<T>());
    LIVE.with(|l| l.borrow_mut().insert(k, rc));
    o.on_destroyed(move |_| { let x = LIVE.try_with(|l| l.borrow_mut().remove(&k)); drop(x); });
}
/// Obiekt Luny typu `T` należący do obiektu Qt (odpowiednik `isinstance` + użycie).
pub fn find<T: 'static>(p: P) -> Option<Rc<T>> { if p.is_null() { return None; } LIVE.with(|l| l.borrow().get(&(p as usize, std::any::TypeId::of::<T>())).cloned()).and_then(|r| r.downcast::<T>().ok()) }

/// Deklaruje klasę Luny: `class!{ pub struct NotesWidget(QFrame) { pub edit: QPlainTextEdit, n: Cell<i64> } }`.
/// Powstaje tani w kopiowaniu uchwyt `NotesWidget` (pole `w` = obiekt Qt) i `NotesWidget::make(w, pola…)`.
#[macro_export] macro_rules! class {
    ($(#[$m:meta])* $v:vis struct $N:ident($B:ty) { $($(#[$fm:meta])* $fv:vis $f:ident : $t:ty),* $(,)? }) => { $crate::paste_class!{ $(#[$m])* $v $N $B { $($(#[$fm])* $fv $f : $t),* } } };
}
#[doc(hidden)] #[macro_export] macro_rules! paste_class {
    ($(#[$m:meta])* $v:vis $N:ident $B:ty { $($(#[$fm:meta])* $fv:vis $f:ident : $t:ty),* }) => {
        $(#[$m])* #[derive(Clone)] $v struct $N(pub std::rc::Rc<<$N as $crate::Class>::Inner>);
        const _: () = {
            pub struct Inner { pub w: $B, $($(#[$fm])* $fv $f : $t),* }
            impl $crate::Class for $N { type Inner = Inner; type Qt = $B; fn rc(&self) -> &std::rc::Rc<Inner> { &self.0 } fn of(r: std::rc::Rc<Inner>) -> Self { $N(r) } fn qt(&self) -> $B { self.0.w } }
            impl std::ops::Deref for $N { type Target = Inner; fn deref(&self) -> &Inner { &self.0 } }
            impl $N { #[allow(clippy::too_many_arguments)] $v fn make(w: $B, $($f: $t),*) -> $N { let rc = std::rc::Rc::new(Inner { w, $($f),* }); $crate::keep(&w, rc.clone()); $N(rc) } }
            impl PartialEq for $N { fn eq(&self, o: &$N) -> bool { std::rc::Rc::ptr_eq(&self.0, &o.0) } }
        };
    };
}
pub trait Class: Clone + 'static { type Inner: 'static; type Qt: Copy; fn rc(&self) -> &Rc<Self::Inner>; fn of(r: Rc<Self::Inner>) -> Self; fn qt(&self) -> Self::Qt;
    fn weak(&self) -> W<Self> where Self: Sized { W(Rc::downgrade(self.rc())) }
    /// `isinstance(widget, T)`: zwraca uchwyt, gdy obiekt Qt należy do tej klasy.
    fn from_qt(p: P) -> Option<Self> where Self: Sized { find::<Self::Inner>(p).map(Self::of) } }
/// Słaby uchwyt – nie podtrzymuje życia obiektu.
pub struct W<T: Class>(Weak<T::Inner>);
impl<T: Class> Clone for W<T> { fn clone(&self) -> Self { W(self.0.clone()) } }
impl<T: Class> W<T> { pub fn none() -> Self { W(Weak::new()) } pub fn up(&self) -> Option<T> { self.0.upgrade().map(T::of) } }

/// `bind!(me, |a, b| …)` – domknięcie do sygnałów i timerów: `me` w środku to uchwyt; gdy obiekt już nie istnieje, nic się nie dzieje.
/// `bind!(me => wartość, |a| …)` – jak wyżej, ale zwraca wartość domyślną, gdy obiektu nie ma.
#[macro_export] macro_rules! bind {
    ($me:ident, || $e:expr) => { $crate::bind!($me, | | $e) };
    ($me:ident => $d:expr, || $e:expr) => { $crate::bind!($me => $d, | | $e) };
    ($me:ident, |$($a:pat_param),* $(,)?| $e:expr) => {{ let w_ = $crate::Class::weak(&$me); move |$($a),*| { if let Some($me) = w_.up() { let _ = &$me; { $e }; } } }};
    ($me:ident => $d:expr, |$($a:pat_param),* $(,)?| $e:expr) => {{ let w_ = $crate::Class::weak(&$me); move |$($a),*| { if let Some($me) = w_.up() { let _ = &$me; $e } else { $d } } }};
}

/// Własny sygnał (`pyqtSignal`). Odbiorca znika razem z obiektem `ctx`.
pub struct Signal<A: Clone + 'static = ()> { s: Rc<RefCell<Vec<(u64, Option<(P, u64)>, Rc<dyn Fn(A)>)>>>, n: Cell<u64> }
impl<A: Clone + 'static> Default for Signal<A> { fn default() -> Self { Signal { s: Rc::default(), n: Cell::new(1) } } }
impl<A: Clone + 'static> Signal<A> {
    pub fn new() -> Self { Self::default() }
    pub fn connect(&self, ctx: impl Ptr<QObject>, f: impl Fn(A) + 'static) -> u64 { let id = self.n.get(); self.n.set(id + 1); self.s.borrow_mut().push((id, Some(ctx.p()).filter(|p| !p.is_null()).map(|p| (p, serial(p))), Rc::new(f))); id }
    /// Odbiorca na zawsze (bez obiektu).
    pub fn connect_static(&self, f: impl Fn(A) + 'static) -> u64 { self.connect(Nil, f) }
    pub fn disconnect(&self, id: u64) { let mut v = self.s.borrow_mut(); let i = v.iter().position(|x| x.0 == id); let old = i.map(|i| v.remove(i)); drop(v); drop(old); }
    pub fn emit(&self, a: A) {
        let v: Vec<_> = self.s.borrow().iter().map(|x| (x.0, x.1, x.2.clone())).collect();
        let mut dead = vec![];
        for (id, p, f) in v { if p.is_some_and(|(p, n)| n == 0 || serial(p) != n) { dead.push(id); continue; } if self.s.borrow().iter().any(|x| x.0 == id) { f(a.clone()); } }
        for d in dead { self.disconnect(d); }
    }
}
