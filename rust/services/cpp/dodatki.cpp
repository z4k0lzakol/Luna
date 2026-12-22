// Drobne dodatki do Qt: okienka z polem i listą, wybór plików, folder pobranych, nagłówek odpowiedzi; na końcu pomoc dla testów.
#include "most.h"
static QString u(const char* s, size_t n) { return QString::fromUtf8(s, n); }
E void* s_get_text(void* parent, const char* t, size_t tn, const char* l, size_t ln, int password) {   // nullptr – anulowano
    bool ok = false; QString r = QInputDialog::getText((QWidget*)parent, u(t, tn), u(l, ln), password ? QLineEdit::Password : QLineEdit::Normal, QString(), &ok); return ok ? new QString(r) : nullptr;
}
E int s_get_item(void* parent, const char* t, size_t tn, const char* l, size_t ln, const char* v, size_t vn) {   // numer pozycji, -1 – anulowano
    bool ok = false; QStringList items = u(v, vn).split(QChar(0)); QString r = QInputDialog::getItem((QWidget*)parent, u(t, tn), u(l, ln), items, 0, false, &ok); return ok ? int(items.indexOf(r)) : -1;
}
E void* s_open_files(void* parent, const char* t, size_t tn, const char* d, size_t dn) { return new QString(QFileDialog::getOpenFileNames((QWidget*)parent, u(t, tn), u(d, dn)).join(QChar(0))); }
E void* s_downloads() { return new QString(QStandardPaths::writableLocation(QStandardPaths::DownloadLocation)); }
E void* s_reason(void* reply) { return new QString(((QNetworkReply*)reply)->attribute(QNetworkRequest::HttpReasonPhraseAttribute).toString()); }

// --- tylko dla testów: okienka i przyciski jak po kliknięciu użytkownika ---
E void* s_okno() {   // „tytuł|treść” otwartego okienka
    auto* w = QApplication::activeModalWidget(); if (!w) return nullptr;
    if (auto* d = qobject_cast<QInputDialog*>(w)) return new QString("input|" + d->windowTitle() + "|" + d->labelText() + "|" + d->comboBoxItems().join(";"));
    if (auto* d = qobject_cast<QMessageBox*>(w)) return new QString("msg|" + d->windowTitle() + "|" + d->text());
    return new QString("okno|" + w->windowTitle() + "|");
}
E void s_odpowiedz(const char* t, size_t tn, int ok) {
    auto* w = QApplication::activeModalWidget(); if (!w) return;
    if (auto* d = qobject_cast<QInputDialog*>(w)) { if (ok) { d->setTextValue(u(t, tn)); d->accept(); } else d->reject(); return; }
    if (auto* d = qobject_cast<QMessageBox*>(w)) { for (auto* b : d->buttons()) { auto s = d->standardButton(b); if (ok ? (s == QMessageBox::Yes || s == QMessageBox::Ok) : s == QMessageBox::No) { b->click(); return; } } d->reject(); return; }
    if (auto* d = qobject_cast<QDialog*>(w)) d->reject();
}
E int s_kliknij(void* w, const char* t, size_t tn, int nth) { for (auto* b : ((QWidget*)w)->findChildren<QAbstractButton*>()) if (b->text() == u(t, tn) && nth-- == 0) { b->click(); return 1; } return 0; }
E void* s_teksty(void* w) {   // widoczne napisy okna
    QStringList l; for (auto* x : ((QWidget*)w)->findChildren<QLabel*>()) if (!x->isHidden()) l << x->text(); return new QString(l.join(QChar(0)));
}
E void* s_przelacznik(void* w, int nth) { return reg(((QWidget*)w)->findChildren<QCheckBox*>().value(nth)); }
E void* s_pole(void* w, int nth) { return reg(((QWidget*)w)->findChildren<QLineEdit*>().value(nth)); }
E void s_akcja_opis(void* menu, void (*f)(void*, const char*, int, int), void* d) {
    for (auto* a : ((QMenu*)menu)->actions()) { f(d, a->text().toUtf8().constData(), a->isEnabled(), a->menu() != nullptr); }
}
E void* s_podmenu(void* menu, int nth) { auto* a = ((QMenu*)menu)->actions().value(nth); return a ? reg(a->menu()) : nullptr; }
E void s_uruchom(void* menu, int nth) { if (auto* a = ((QMenu*)menu)->actions().value(nth)) a->trigger(); }
E void s_kursor() { QApplication::setCursorFlashTime(0); }
// Żadnych połączeń poza ten komputer: wszystko oprócz 127.0.0.1 idzie do pośrednika na porcie 1, którego nie ma.
struct TylkoTu : QNetworkProxyFactory { QList<QNetworkProxy> queryProxy(const QNetworkProxyQuery& q) override { return {q.peerHostName() == "127.0.0.1" ? QNetworkProxy(QNetworkProxy::NoProxy) : QNetworkProxy(QNetworkProxy::HttpProxy, "127.0.0.1", 1)}; } };
E void s_siec() { QNetworkProxyFactory::setApplicationProxyFactory(new TylkoTu); QGuiApplication::setQuitOnLastWindowClosed(false); }
E void s_wpisz(void* e, const char* t, size_t tn) { ((QLineEdit*)e)->setText(u(t, tn)); emit ((QLineEdit*)e)->editingFinished(); }
