// Funkcje Qt potrzebne warstwie wyglądu, a nieobecne w rust/qt (nazwy: u_…).
#include "most.h"
#include <private/qobject_p.h>
#include <private/qmetaobjectbuilder_p.h>
// Okno ze stroną WWW rysuje karta graficzna i każde odmalowanie czekało na odświeżenie ekranu (do 16 ms) – panele i widgety się
// przycinały. Bez czekania; obraz i tak składa system (bez rozrywania). Wołać przed utworzeniem programu.
E void u_no_vsync() { auto f = QSurfaceFormat::defaultFormat(); f.setSwapInterval(0); QSurfaceFormat::setDefaultFormat(f); }
// Lista czcionek w stylu każe Qt przy pierwszym napisie przeczytać wszystkie czcionki systemu (ok. 200 ms, zanim pojawi się okno), jedna nazwa – nie.
// Bez listy arabski i hebrajski dostałyby inną czcionkę zapasową niż dotąd, więc jest wskazana wprost.
E void u_fallback_fonts() {
#if QT_VERSION >= QT_VERSION_CHECK(6, 8, 0)
    for (auto s : {QChar::Script_Arabic, QChar::Script_Hebrew}) QFontDatabase::addApplicationFallbackFontFamily(s, QStringLiteral("Segoe UI"));
#endif
}
// Pozostałe czcionki (litery, których Inter nie ma: emoji, inne alfabety) czyta po starcie osobny wątek; baza czcionek ma własną blokadę.
E void u_read_fonts() { auto* t = QThread::create([] { for (const QString& f : QFontDatabase::families()) QFontDatabase::writingSystems(f); }); QObject::connect(t, &QThread::finished, t, &QObject::deleteLater); t->start(QThread::LowPriority); }
// Rączka nad wszystkim, co się klika: przyciski, przełączniki, listy rozwijane – chyba że mają już własny kursor – oraz nad
// wierszami i kafelkami list (tylko nad samym wpisem).
struct HandFilter : QObject {
    using QObject::QObject;
    static void set(QWidget* w, bool on) { if (on == (w->testAttribute(Qt::WA_SetCursor) && w->cursor().shape() == Qt::PointingHandCursor)) return; if (on) w->setCursor(Qt::PointingHandCursor); else w->unsetCursor(); }
    bool eventFilter(QObject* o, QEvent* e) override {
        auto t = e->type(); if (t != QEvent::Polish && t != QEvent::MouseMove && t != QEvent::EnabledChange) return false;
        if (!o->isWidgetType()) return false; auto* w = static_cast<QWidget*>(o);
        if (t == QEvent::MouseMove) {
            auto* v = qobject_cast<QAbstractItemView*>(w->parentWidget()); if (!v || v->viewport() != w || static_cast<QMouseEvent*>(e)->buttons()) return false;
            auto i = v->indexAt(static_cast<QMouseEvent*>(e)->position().toPoint()); set(w, i.isValid() && (i.flags() & Qt::ItemIsEnabled) && v->isEnabled()); return false;
        }
        if (auto* v = qobject_cast<QAbstractItemView*>(w)) { if (t == QEvent::Polish) v->viewport()->setMouseTracking(true); return false; }
        auto* c = qobject_cast<QComboBox*>(w); if (!qobject_cast<QAbstractButton*>(w) && !(c && !c->isEditable())) return false;
        if (t == QEvent::Polish) { auto* tb = qobject_cast<QToolButton*>(w); bool x = tb && tb->defaultAction() && tb->defaultAction()->objectName() == QLatin1String("_q_qlineeditclearaction");   // krzyżyk czyszczenia w polu
            if ((x || !w->testAttribute(Qt::WA_SetCursor)) && w->isEnabled()) w->setCursor(Qt::PointingHandCursor); }
        else if (w->testAttribute(Qt::WA_WState_Polished)) set(w, w->isEnabled());
        return false;
    }
};
E void u_hands() { static QPointer<HandFilter> f; if (!f) { f = new HandFilter(qApp); qApp->installEventFilter(f); } }
// Nazwa kontrolki dla czytnika ekranu (podpis stoi obok, w osobnej etykiecie); przycisk z własnym tekstem zostaje.
E void u_name(void* w, const char* s, size_t n) { auto* q = (QWidget*)w; auto* b = qobject_cast<QAbstractButton*>(q); if (q->accessibleName().isEmpty() && !(b && !b->text().isEmpty())) q->setAccessibleName(QString::fromUtf8(s, n)); }
E void* u_vbar(void* a) { return reg(((QAbstractScrollArea*)a)->verticalScrollBar()); }
E void* u_hbar(void* a) { return reg(((QAbstractScrollArea*)a)->horizontalScrollBar()); }
E double u_dpr(void* w) { return ((QWidget*)w)->devicePixelRatioF(); }
E int u_system_move(void* w) { auto* h = ((QWidget*)w)->windowHandle(); return h && h->startSystemMove(); }
E void u_split_set(void* s, const int* v, size_t n) { ((QSplitter*)s)->setSizes(QList<int>(v, v + n)); }
E size_t u_split_get(void* s, int* v, size_t n) { auto l = ((QSplitter*)s)->sizes(); for (size_t i = 0; i < n && i < (size_t)l.size(); i++) v[i] = l[i]; return l.size(); }
E void u_icon_paint(void* i, void* p, int x, int y, int w, int h) { ((QIcon*)i)->paint((QPainter*)p, QRect(x, y, w, h)); }
E void* u_grad_brush(void* g) { return new QBrush(*(QGradient*)g); }
E void* u_chromium() { return new QString(QString::fromLatin1(qWebEngineChromiumVersion())); }
E int u_rich(const char* s, size_t n) { return Qt::mightBeRichText(QString::fromUtf8(s, n)); }
E void* u_opt_rect(void* o) { return new QRect(((QStyleOptionViewItem*)o)->rect); }
E void* u_opt_font(void* o) { return new QFont(((QStyleOptionViewItem*)o)->font); }
E long long u_opt_state(void* o) { return (long long)((QStyleOptionViewItem*)o)->state.toInt(); }
E int u_index_bold(void* i) { auto v = ((QModelIndex*)i)->data(Qt::FontRole); return v.userType() == QMetaType::QFont ? (int)v.value<QFont>().bold() : -1; }
E void* u_index_fg(void* i) {
    auto v = ((QModelIndex*)i)->data(Qt::ForegroundRole);
    if (v.userType() == QMetaType::QBrush) return new QColor(v.value<QBrush>().color());
    if (v.userType() == QMetaType::QColor) return new QColor(v.value<QColor>());
    return nullptr;
}
E int u_has_child(void* w, const char* c) { for (auto* o : ((QObject*)w)->findChildren<QObject*>()) if (o->inherits(c)) return 1; return 0; }
E void* u_cursor(int shape) { return new QCursor((Qt::CursorShape)shape); }
// Klasa Pythona dziedzicząca po QWidget ma własny QMetaObject, a wtedy styl (QSS) NIE maluje jej tła (robi to tylko dla czystego
// QWidget, QFrame, QDialog…). Obiektom z Rusta nadajemy więc tak samo własną nazwę klasy.
namespace {
struct Meta : QDynamicMetaObjectData {
    QMetaObject* m; Meta(QMetaObject* x) : m(x) {}
    QMetaObject* toDynamicMetaObject(QObject*) override { return m; }
    int metaCall(QObject* o, QMetaObject::Call c, int i, void** a) override { return o->qt_metacall(c, i, a); }
};
struct Acc : QObject { static QObjectData* d(QObject* o) { return static_cast<Acc*>(o)->d_ptr.data(); } };
}
E void u_subclass(void* p, const char* name) {
    static QHash<QPair<const QMetaObject*, QByteArray>, QMetaObject*> all; auto* o = (QObject*)p; auto* d = Acc::d(o); if (d->metaObject) return;
    auto& m = all[{o->metaObject(), name}];
    if (!m) { QMetaObjectBuilder b; b.setClassName(name); b.setSuperClass(o->metaObject()); m = b.toMetaObject(); }
    d->metaObject = new Meta(m);
}
E void u_clip_clear() { QGuiApplication::clipboard()->clear(); }
// --- układ okien (layout.rs) ---
E void u_opacity(void* w, double v) { ((QWidget*)w)->setWindowOpacity(v); }
E double u_opacity_get(void* w) { return ((QWidget*)w)->windowOpacity(); }
// Pasek przewijania zajmuje miejsce prawego marginesu, więc szerokość i prawa krawędź treści się nie zmieniają.
E void u_gutter(void* area, void* lay, int base) {
    auto* sb = ((QAbstractScrollArea*)area)->verticalScrollBar(); auto* l = (QLayout*)lay;
    auto f = [sb, l, base] { auto m = l->contentsMargins(); int r = sb->maximum() > sb->minimum() ? base - sb->sizeHint().width() : base; if (m.right() != r) { m.setRight(r); l->setContentsMargins(m); } };
    QObject::connect(sb, &QAbstractSlider::rangeChanged, l, f); f();
}
// Wysokość potrzebna treści przy tej szerokości okna (etykiety z zawijaniem liczone dokładnie).
E int u_need_height(void* w, int width) {
    auto* q = (QWidget*)w; auto* l = q->layout(); if (!l) return q->height(); q->ensurePolished(); for (auto* c : q->findChildren<QWidget*>()) c->ensurePolished();
    for (auto* c : q->findChildren<QLayout*>()) c->invalidate(); l->invalidate(); l->activate();
    return l->hasHeightForWidth() ? l->totalHeightForWidth(width) : l->totalSizeHint().height();
}
E void u_tree_align(void* t, int col, int a, int width) { if (width > 0) ((QTreeWidget*)t)->setColumnWidth(col, width); ((QTreeWidget*)t)->headerItem()->setTextAlignment(col, Qt::Alignment(a)); }
E void u_no_auto_default(void* b) { ((QPushButton*)b)->setAutoDefault(false); }
E int u_spontaneous(void* e) { return ((QEvent*)e)->spontaneous(); }
E void u_repaint(void* w) { ((QWidget*)w)->repaint(); }
// --- Księżyc (moon.rs): obraz z pliku jako surowe RGB; zwraca bok kwadratu albo 0 ---
E int u_rgb(const uchar* d, size_t n, uchar* out, size_t max) {
    auto i = QImage::fromData(d, int(n)).convertToFormat(QImage::Format_RGB888); int s = i.width(); if (i.isNull() || s != i.height() || size_t(s) * s * 3 > max) return 0;
    for (int y = 0; y < s; y++) memcpy(out + size_t(y) * s * 3, i.constScanLine(y), size_t(s) * 3); return s;
}
// Style całego poddrzewa policzone przed pokazaniem (Qt robi to dopiero przy pierwszym show).
E void u_polish(void* w) { auto* q = (QWidget*)w; q->ensurePolished(); for (auto* c : q->findChildren<QWidget*>()) c->ensurePolished(); }
