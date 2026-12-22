// Ręczna część warstwy C++: rejestr żywych obiektów, zamiana typów, start programu.
#include "most.h"
#include <private/qobject_p.h>
#include <private/qwidget_p.h>
static QHash<QObject*, quint64>& live() { static auto* s = new QHash<QObject*, quint64>; return *s; }
static QMutex& lk() { static auto* m = new QMutex; return *m; }
// Obiekt w trakcie niszczenia (np. argument sygnału destroyed albo zdarzenie z destruktora) nie może wrócić do rejestru:
// sygnał destroyed już był, więc nikt by go z niego nie usunął i „żywy” wskaźnik prowadziłby do zwolnionej pamięci.
static bool dying(QObject* o) { return QObjectPrivate::get(o)->wasDeleted || (o->isWidgetType() && QWidgetPrivate::get((QWidget*)o)->data.in_destructor); }
void* reg(QObject* o) {
    if (!o || dying(o)) return o;
    { QMutexLocker l(&lk()); if (live().contains(o)) return o; static quint64 next = 0; live().insert(o, ++next); }
    QObject::connect(o, &QObject::destroyed, o, [](QObject* x) { QMutexLocker l(&lk()); live().remove(x); }, Qt::DirectConnection);
    return o;
}
// Numer nadany obiektowi przy rejestracji: nowy obiekt pod adresem usuniętego ma inny.
E quint64 q_serial(void* o) { QMutexLocker l(&lk()); return live().value((QObject*)o, 0); }
E int q_alive(void* o) { QMutexLocker l(&lk()); return live().contains((QObject*)o); }
QString tojson(const QVariant& v) {
    if (!v.isValid()) return QStringLiteral("null");
    QByteArray b = QJsonDocument(QJsonArray{QJsonValue::fromVariant(v)}).toJson(QJsonDocument::Compact);
    return QString::fromUtf8(b.mid(1, b.size() - 2));
}
QVariant fromjson(const char* s, size_t n) {
    auto v = QJsonDocument::fromJson("[" + QByteArray(s, n) + "]").array().at(0);
    if (v.isDouble() && v.toDouble() == (int)v.toDouble()) return QVariant((int)v.toDouble());
    return v.toVariant();
}
E void* q_str_utf8(void* s) { return new QByteArray(((QString*)s)->toUtf8()); }
E void q_str_free(void* s) { delete (QString*)s; }
E const char* q_bytes(void* b, size_t* n) { *n = ((QByteArray*)b)->size(); return ((QByteArray*)b)->constData(); }
E void q_bytes_free(void* b) { delete (QByteArray*)b; }
E void* const* q_list(void* v, size_t* n) { *n = ((QVector<void*>*)v)->size(); return ((QVector<void*>*)v)->constData(); }
E void q_list_free(void* v) { delete (QVector<void*>*)v; }
E void* q_widget_device(void* w) { return (QPaintDevice*)(QWidget*)w; }
E int q_inherits(void* o, const char* c) { return o && ((QObject*)o)->inherits(c); }
E void* q_app(int argc, char** argv) { static int n = argc; auto* a = new QApplication(n, argv); return reg(a); }
E void q_attr_early(int a) { QCoreApplication::setAttribute((Qt::ApplicationAttribute)a); }
// wykonanie w wątku okna (z dowolnego wątku)
E void q_post(void* d, CB f, DR r) { auto s = std::make_shared<Held>(d, r); QMetaObject::invokeMethod(qApp, [s, f] { f(s->d, nullptr, 0); }, Qt::QueuedConnection); }
E void q_event_accept(void* e, int a) { ((QEvent*)e)->setAccepted(a != 0); }
// ---- funkcje, których generator nie obejmuje ----
E void* q_shortcut(const char* k, size_t n, void* parent) { return reg(new QShortcut(QKeySequence(QString::fromUtf8(k, n)), (QWidget*)parent)); }
E void q_poly(void* p, const double* xy, size_t n, int closed) {
    QPolygonF f; for (size_t i = 0; i < n; i++) f << QPointF(xy[2 * i], xy[2 * i + 1]);
    if (closed) ((QPainter*)p)->drawPolygon(f); else ((QPainter*)p)->drawPolyline(f);
}
E void* q_image_data(const uchar* d, int w, int h, int stride, int fmt) { return new QImage(QImage(d, w, h, stride, (QImage::Format)fmt).copy()); }
E void q_find(void* page, const char* s, size_t n, long long flags, void* d, CB f, DR r) {
    auto t = QString::fromUtf8(s, n);
    if (!f) { ((QWebEnginePage*)page)->findText(t); return; }
    auto h = std::make_shared<Held>(d, r);
    ((QWebEnginePage*)page)->findText(t, QWebEnginePage::FindFlags((int)flags), [h, f](const QWebEngineFindTextResult& x) { u64 v[] = {(u64)x.activeMatch(), (u64)x.numberOfMatches()}; f(h->d, v, 2); });
}
E void q_presenter(void* prof, void* d, CB f, DR r) {
    auto h = std::make_shared<Held>(d, r);
    ((QWebEngineProfile*)prof)->setNotificationPresenter([h, f](std::unique_ptr<QWebEngineNotification> n) { u64 v[] = {(u64)reg(n.release())}; f(h->d, v, 1); });
}
E void* q_pixmap_png(void* pm) { auto* b = new QByteArray; QBuffer o(b); o.open(QIODevice::WriteOnly); ((QPixmap*)pm)->save(&o, "PNG"); return b; }
E void* q_datetime_zone(void* dt, const char* z, size_t n) { auto* t = (QDateTime*)dt; return new QDateTime(t->date(), t->time(), QTimeZone(QByteArray(z, n))); }
E void* q_datetime_to_zone(void* dt, const char* z, size_t n) { return new QDateTime(((QDateTime*)dt)->toTimeZone(QTimeZone(QByteArray(z, n)))); }
E void q_set_data_ptr(void* item, int role, void* pm, int kind) {   // ikony / kolory w rolach list
    QVariant v = kind == 0 ? QVariant(*(QIcon*)pm) : kind == 1 ? QVariant(*(QColor*)pm) : kind == 2 ? QVariant(*(QFont*)pm) : QVariant(*(QSize*)pm);
    ((QListWidgetItem*)item)->setData(role, v);
}
E void* q_index_icon(void* ix, int role) { return new QIcon(((QModelIndex*)ix)->data(role).value<QIcon>()); }
E void q_msg_handler(void (*f)(int, const char*)) {
    static void (*g)(int, const char*) = f; g = f;
    qInstallMessageHandler([](QtMsgType t, const QMessageLogContext&, const QString& m) { g((int)t, m.toUtf8().constData()); });
}
