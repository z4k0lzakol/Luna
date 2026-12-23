// Wspólna część warstwy C++ między Rustem a Qt (dołączana do gen_*.cpp).
#pragma once
#include <QtCore>
#include <QtGui>
#include <QtWidgets>
#include <QtNetwork>
#include <QtSvg>
#include <QtMultimedia>
#include <QtPrintSupport>
#include <QtWebEngineCore>
#include <QtWebEngineWidgets>
#include <memory>
#include <cstring>
#define E extern "C"
typedef unsigned long long u64;
typedef void (*CB)(void*, const u64*, size_t);
typedef u64 (*CR)(void*, const u64*, size_t);
typedef void (*DR)(void*);

template<class T> struct IsFlags : std::false_type {}; template<class T> struct IsFlags<QFlags<T>> : std::true_type {};
struct AnyInt { long long v; template<class T> operator T() const { if constexpr (IsFlags<T>::value) return T::fromInt(typename T::Int(v)); else return static_cast<T>(v); } };
struct Str { QByteArray b; operator QString() const { return QString::fromUtf8(b); } operator const char*() const { return b.constData(); } };
void* reg(QObject* o);                    // zapamiętuje żywy obiekt (sprawdzane w Rust przed każdym wywołaniem)
QString tojson(const QVariant& v);
QVariant fromjson(const char* s, size_t n);
inline QStringList unlist(const char* s, size_t n) { return n ? QString::fromUtf8(s, n).split(QChar(0)) : QStringList(); }

struct Held { void* d; DR r; Held(void* a, DR b) : d(a), r(b) {} ~Held() { if (r) r(d); } Held(const Held&) = delete; };
inline u64 enc(const QString& v) { return (u64)&v; }
inline u64 enc(const QByteArray& v) { return (u64)&v; }
inline u64 enc(const QStringList& v) { return (u64) new QString(v.join(QChar(0))); }
inline u64 enc(const QVariant& v) { return (u64) new QString(tojson(v)); }
template<class T> u64 enc(const T& v) {
    if constexpr (std::is_pointer_v<T>) {
        if constexpr (std::is_base_of_v<QObject, std::remove_cv_t<std::remove_pointer_t<T>>>) return (u64)reg((QObject*)v);
        else return (u64)v;
    } else if constexpr (std::is_floating_point_v<T>) { double d = v; u64 r; memcpy(&r, &d, 8); return r;
    } else if constexpr (std::is_enum_v<T> || std::is_integral_v<T>) return (u64)(long long)v;
    else return (u64)&v;
}
template<class... A> auto mk(void* d, CB f, DR r) {
    auto s = std::make_shared<Held>(d, r);
    return [s, f](A... a) { auto keep = s; u64 v[] = {enc(a)..., 0}; f(keep->d, v, sizeof...(A)); };
}
inline auto mk0(void* d, CB f, DR r) { return mk<>(d, f, r); }
#define MK(n) template<class... A> auto mk##n(void* d, CB f, DR r) { return mk<A...>(d, f, r); }
MK(1) MK(2) MK(3) MK(4) MK(5) MK(6)
template<class O, class S, class F> void sig(O* o, S s, void* ctx, F f) { QObject::connect(o, s, ctx ? (QObject*)ctx : (QObject*)o, f); }

template<class L> void* packlist(const L& l) { auto* v = new QVector<void*>; for (auto* x : l) v->append(std::is_base_of_v<QObject, std::remove_pointer_t<std::decay_t<decltype(x)>>> ? reg((QObject*)x) : (void*)x); return v; }
template<class L> void* packvals(const L& l) { auto* v = new QVector<void*>; for (const auto& x : l) v->append(new std::decay_t<decltype(x)>(x)); return v; }

struct Hook { Held h; CR f; Hook(void* d, CR a, DR r) : h(d, r), f(a) {} u64 call(const u64* a, size_t n) { return f(h.d, a, n); } };
struct Hooks {
    std::shared_ptr<Hook> v[40];
    std::shared_ptr<Hook> get(int i) const { return v[i]; }
    void set(int i, void* d, CR f, DR r) { v[i] = f ? std::make_shared<Hook>(d, f, r) : nullptr; }
};
