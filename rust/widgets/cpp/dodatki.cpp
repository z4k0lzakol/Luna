// Drobne dodatki do Qt dla widgetów: okienka wyboru, polskie daty, okładki utworów, HSL, sieć odcięta w testach.
#include "most.h"
static void* str(const QString& s) { return new QString(s); }
static QString u(const char* s, size_t n) { return QString::fromUtf8(s, n); }
E void* w_get_text(void* parent, const char* t, size_t tn, const char* l, size_t ln, const char* v, size_t vn) {   // nullptr – anulowano
    bool ok = false; QString r = QInputDialog::getText((QWidget*)parent, u(t, tn), u(l, ln), QLineEdit::Normal, u(v, vn), &ok); return ok ? str(r) : nullptr;
}
E void* w_open_files(void* parent, const char* t, size_t tn, const char* d, size_t dn, const char* f, size_t fn) {
    return str(QFileDialog::getOpenFileNames((QWidget*)parent, u(t, tn), u(d, dn), u(f, fn)).join(QChar(0)));
}
E void* w_save_file(void* parent, const char* t, size_t tn, const char* d, size_t dn, const char* f, size_t fn) {
    return str(QFileDialog::getSaveFileName((QWidget*)parent, u(t, tn), u(d, dn), u(f, fn)));
}
E void* w_pl_date(void* dt, const char* f, size_t fn) { return str(QLocale(QLocale::Polish).toString(((QDateTime*)dt)->date(), u(f, fn))); }
E void* w_pl_datetime(void* dt, const char* f, size_t fn) { return str(QLocale(QLocale::Polish).toString(*(QDateTime*)dt, u(f, fn))); }
E void* w_from_msecs(long long ms) { return new QDateTime(QDateTime::fromMSecsSinceEpoch(ms)); }
E void* w_meta_image(void* md, long long key) {   // nullptr – utwór bez okładki
    QImage i = ((QMediaMetaData*)md)->value((QMediaMetaData::Key)key).value<QImage>(); return i.isNull() ? nullptr : new QImage(i);
}
E void w_hsl(void* c, float* o) { ((QColor*)c)->getHslF(o, o + 1, o + 2, o + 3); }
E void w_offline() { QNetworkProxy::setApplicationProxy(QNetworkProxy(QNetworkProxy::HttpProxy, "127.0.0.1", 1)); }
E int w_find(void* p, const char* cls, void** o, int cap) {   // testy: wszystkie obiekty potomne danej klasy
    int n = 0; for (QObject* c : ((QObject*)p)->findChildren<QObject*>()) if (c->inherits(cls)) { if (n < cap) o[n] = reg(c); n++; } return n;
}
E void w_trigger(void* a) { ((QAction*)a)->trigger(); }   // testy: wybór pozycji menu
E void w_send(void* o, void* e) { QCoreApplication::sendEvent((QObject*)o, (QEvent*)e); delete (QEvent*)e; }   // testy: zdarzenie jak z systemu
