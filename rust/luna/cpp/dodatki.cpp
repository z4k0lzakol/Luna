#include "most.h"
#include <QtWidgets>
#include <QtWebEngineCore/QtWebEngineCore>
#include <QtWebEngineWidgets/QWebEngineView>
#if QT_VERSION >= QT_VERSION_CHECK(6, 10, 0)
#include <QtWebEngineCore/QWebEngineExtensionInfo>
#include <QtWebEngineCore/QWebEngineExtensionManager>
#endif
static QString u(const char* s, size_t n) { return QString::fromUtf8(s, (qsizetype)n); }

E int l_get_item(void* parent, const char* t, size_t tn, const char* l, size_t ln, const char* v, size_t vn) {   // numer pozycji, -1 – anulowano
    bool ok = false; QStringList items = u(v, vn).split(QChar(0)); QString r = QInputDialog::getItem((QWidget*)parent, u(t, tn), u(l, ln), items, 0, false, &ok); return ok ? int(items.indexOf(r)) : -1;
}
E void* l_get_text(void* parent, const char* t, size_t tn, const char* l, size_t ln, const char* v, size_t vn, int multi) {   // nullptr – anulowano
    bool ok = false; auto* p = (QWidget*)parent; QString r = multi ? QInputDialog::getMultiLineText(p, u(t, tn), u(l, ln), u(v, vn), &ok) : QInputDialog::getText(p, u(t, tn), u(l, ln), QLineEdit::Normal, u(v, vn), &ok); return ok ? new QString(r) : nullptr;
}
E void* l_file(void* parent, const char* t, size_t tn, const char* d, size_t dn, const char* f, size_t fn, int save) {
    auto* p = (QWidget*)parent; return new QString(save ? QFileDialog::getSaveFileName(p, u(t, tn), u(d, dn), u(f, fn)) : QFileDialog::getOpenFileName(p, u(t, tn), u(d, dn), u(f, fn)));
}
E void* l_pictures() { return new QString(QStandardPaths::writableLocation(QStandardPaths::PicturesLocation)); }
E void* l_no_hand(void* w) {   // włączone przyciski i listy rozwijane bez rączki (test)
    QStringList v; for (auto* c : ((QWidget*)w)->findChildren<QWidget*>()) { auto* b = qobject_cast<QAbstractButton*>(c); auto* k = qobject_cast<QComboBox*>(c); if (!c->isEnabled() || c->inherits("QLineEditIconButton") || !(b || (k && !k->isEditable())) || c->cursor().shape() == Qt::PointingHandCursor || !c->testAttribute(Qt::WA_WState_Polished)) continue; v << QString("%1#%2 „%3” %4 w %5").arg(c->metaObject()->className(), c->objectName(), b ? b->text() : QString(), c->toolTip(), c->parentWidget()->metaObject()->className()); }
    v.sort(); return new QString(v.join('\n'));
}
E double l_dpr(void* w) { return ((QWidget*)w)->devicePixelRatioF(); }
E void* l_close_button(void* bar, int i) { auto* w = ((QTabBar*)bar)->tabButton(i, QTabBar::RightSide); return w ? reg(w->findChild<QToolButton*>()) : nullptr; }
E void l_round_submenus(void* m) {   // podmenu też jako ciemne karty z zaokrąglonymi rogami
    for (auto* s : ((QMenu*)m)->findChildren<QMenu*>()) {
        if (s->property("lunaRounded").toBool()) continue;
        s->setProperty("lunaRounded", true); s->setObjectName("lunasub"); s->setWindowFlags(s->windowFlags() | Qt::FramelessWindowHint | Qt::NoDropShadowWindowHint); s->setAttribute(Qt::WA_TranslucentBackground, true);
    }
}
E void l_drop_submenus(void* m) { for (auto* s : ((QMenu*)m)->findChildren<QMenu*>(Qt::FindDirectChildrenOnly)) if (!s->isVisible()) { s->setObjectName(QString()); s->deleteLater(); } }
extern "C" void l_delete(void* o) { delete static_cast<QObject*>(o); }
E void l_enter(void* view) {   // Enter w polu strony
    auto* v = (QWidget*)view; QWidget* t = v->focusProxy() ? v->focusProxy() : v;
    for (auto k : {QEvent::KeyPress, QEvent::KeyRelease}) QCoreApplication::postEvent(t, new QKeyEvent(k, Qt::Key_Return, Qt::NoModifier, "\r"));
}
#if QT_VERSION >= QT_VERSION_CHECK(6, 10, 0)
E void* l_extensions(void* profile) {   // JSON: [{id, name, on, builtin}]; nullptr – brak menedżera
    auto* m = ((QWebEngineProfile*)profile)->extensionManager(); if (!m) return nullptr;
    QDir res(QLibraryInfo::path(QLibraryInfo::DataPath) + "/resources"); QJsonArray a;
    for (const auto& e : m->extensions()) {
        // wbudowane w silnik (czytnik PDF, usługi Hangouts) leżą w zasobach Qt – ich przełączenie wywraca Qt
        bool in = !e.isInstalled() && (e.path().isEmpty() || QFileInfo(QFileInfo(e.path()).absolutePath()).canonicalFilePath() == res.canonicalPath());
        a.append(QJsonObject{{"id", e.id()}, {"name", e.name().isEmpty() ? e.id() : e.name()}, {"on", e.isEnabled()}, {"builtin", in}});
    }
    return new QString(QString::fromUtf8(QJsonDocument(a).toJson(QJsonDocument::Compact)));
}
E void l_extension(void* profile, const char* id, size_t n, int act) {   // 0 wyłącz, 1 włącz, 2 usuń
    auto* m = ((QWebEngineProfile*)profile)->extensionManager(); if (!m) return; const QString key = u(id, n);
    for (const auto& e : m->extensions()) if (e.id() == key) { if (act == 2) { if (e.isInstalled()) m->uninstallExtension(e); else m->unloadExtension(e); } else m->setExtensionEnabled(e, act == 1); return; }
}
E void l_extension_add(void* profile, const char* p, size_t n, int folder) { auto* m = ((QWebEngineProfile*)profile)->extensionManager(); if (m) { if (folder) m->loadExtension(u(p, n)); else m->installExtension(u(p, n)); } }
#else
E void* l_extensions(void*) { return nullptr; }
E void l_extension(void*, const char*, size_t, int) {}
E void l_extension_add(void*, const char*, size_t, int) {}
#endif

// --- tylko dla testów ---
E void l_setup(int port) {   // kursor bez migania, sieć programu tylko przez martwy adres (poza 127.0.0.1)
    QApplication::setCursorFlashTime(0); QNetworkProxy p(QNetworkProxy::HttpProxy, "127.0.0.1", (quint16)port); QNetworkProxy::setApplicationProxy(p);
}
static void opis(QMenu* m, QJsonArray& a) {
    for (auto* x : m->actions()) {
        if (x->isSeparator()) { a.append("-"); continue; }
        QJsonObject o{{"t", x->text()}, {"e", x->isEnabled()}}; if (!x->shortcut().isEmpty()) o["k"] = x->shortcut().toString(); if (x->isCheckable()) o["c"] = x->isChecked();
        if (x->menu()) { QJsonArray s; opis(x->menu(), s); o["m"] = s; }
        if (auto* w = qobject_cast<QWidgetAction*>(x)) if (auto* d = w->defaultWidget()) {
            QJsonArray b; for (auto* l : d->findChildren<QLabel*>()) b.append(l->text());
            for (auto* t : d->findChildren<QToolButton*>()) { QJsonObject q{{"t", t->text()}, {"tip", t->toolTip()}, {"e", t->isEnabled()}}; if (t->isCheckable()) q["c"] = t->isChecked(); if (t->menu()) { QJsonArray s; opis(t->menu(), s); q["m"] = s; } b.append(q); }
            o["w"] = b;
        }
        a.append(o);
    }
}
E void* l_menu(void* m) { QJsonArray a; opis((QMenu*)m, a); return new QString(QString::fromUtf8(QJsonDocument(a).toJson(QJsonDocument::Compact))); }
E void* l_popup() { return reg(QApplication::activePopupWidget()); }
E void* l_modal() { return reg(QApplication::activeModalWidget()); }
E int l_children(void* o) { return int(((QObject*)o)->findChildren<QObject*>().size()); }
E int l_widgets() { return int(QApplication::allWidgets().size()); }
E void l_steady(void* w) {   // przed zrzutem: zużycie pamięci i nazwa domu testowego zależą od przebiegu, więc zastępuje je stały tekst
    auto* r = (QWidget*)w; static const QRegularExpression mb("\\d+ MB"), dom("dom_[a-z]{2}"); auto z = [](QString s) { return s.replace(mb, "0 MB").replace(dom, "dom_xx"); };
    for (auto* l : r->findChildren<QLabel*>()) { QString t = l->text(), n = z(t); if (n != t) l->setText(n); }
    for (auto* t : r->findChildren<QTreeWidget*>()) for (int i = 0; i < t->topLevelItemCount(); i++) { auto* x = t->topLevelItem(i); for (int k = 0; k < x->columnCount(); k++) { QString s = x->text(k), n = z(s); if (n != s) x->setText(k, n); } }
    QCoreApplication::sendPostedEvents(nullptr, QEvent::LayoutRequest);
}
E void l_flush() { QCoreApplication::sendPostedEvents(nullptr, QEvent::DeferredDelete); }
E void l_key(void* w, int key, int mods, const char* t, size_t n) { for (auto k : {QEvent::ShortcutOverride, QEvent::KeyPress, QEvent::KeyRelease}) { QKeyEvent e(k, key, Qt::KeyboardModifiers(mods), u(t, n)); QCoreApplication::sendEvent((QObject*)w, &e); } }
E void* l_get_item_text(void* parent, const char* t, size_t tn, const char* l, size_t ln, const char* v, size_t vn) {   // z wpisywaniem własnej nazwy
    bool ok = false; QString r = QInputDialog::getItem((QWidget*)parent, u(t, tn), u(l, ln), u(v, vn).split(QChar(0)), 0, true, &ok); return ok ? new QString(r) : nullptr;
}
static QString qclass(QObject* o) { auto* m = o->metaObject(); while (m && !(m->className()[0] == 'Q' && m->className()[1] >= 'A' && m->className()[1] <= 'Z')) m = m->superClass(); return m ? m->className() : ""; }
E void* l_tree(void* w) {   // widoczne elementy: klasa, nazwa, położenie w oknie, tekst, podpowiedź, włączony, zaznaczony
    auto* r = (QWidget*)w; QJsonArray a;
    for (auto* x : r->findChildren<QWidget*>()) {
        if (!x->isVisibleTo(r) || x->window() != r) continue; QPoint p = x->mapTo(r, QPoint(0, 0)); QString t; QJsonValue c;
        if (auto* l = qobject_cast<QLabel*>(x)) t = l->text(); else if (auto* b = qobject_cast<QAbstractButton*>(x)) { t = b->text(); if (b->isCheckable()) c = b->isChecked(); } else if (auto* e = qobject_cast<QLineEdit*>(x)) t = e->text() + "|" + e->placeholderText(); else if (auto* k = qobject_cast<QComboBox*>(x)) t = k->currentText();
        else if (auto* q = qobject_cast<QTabBar*>(x)) for (int i = 0; i < q->count(); i++) { QRect g = q->tabRect(i); t += QString("[%1%2 %3 %4,%5]").arg(q->tabText(i), q->isTabVisible(i) ? "" : " (ukryta)", q->tabToolTip(i)).arg(g.x()).arg(g.width()); }
        a.append(QJsonArray{qclass(x), x->objectName(), p.x(), p.y(), x->width(), x->height(), t, x->toolTip(), x->isEnabled(), c});
    }
    return new QString(QString::fromUtf8(QJsonDocument(a).toJson(QJsonDocument::Compact)));
}
E void* l_shortcuts(void* w) { QStringList l; for (auto* s : ((QWidget*)w)->findChildren<QShortcut*>()) l << s->key().toString() + (s->isEnabled() ? "" : " (wył.)") + QString(" %1").arg(int(s->context())); l.sort(); return new QString(l.join("\n")); }
E int l_shortcut(void* w, const char* k, size_t n) { for (auto* s : ((QWidget*)w)->findChildren<QShortcut*>()) if (s->isEnabled() && s->key() == QKeySequence(u(k, n))) { emit s->activated(); return 1; } return 0; }
E int l_press(void* w, const char* k, size_t n) {   // widoczny przycisk o podpowiedzi albo tekście zaczynającym się od podanego
    auto* r = (QWidget*)w; const QString t = u(k, n);
    for (int cale : {1, 0}) for (auto* b : r->findChildren<QAbstractButton*>()) if (b->isVisibleTo(r) && (cale ? b->text() == t : b->toolTip().startsWith(t) || b->text().startsWith(t)) && b->isEnabled()) {   // najpierw cały napis
        auto* q = qobject_cast<QToolButton*>(b); if (q && q->menu() && q->popupMode() == QToolButton::InstantPopup && q->objectName() != "burgerbtn" && q->toolTip() != "Menu Luny") q->showMenu(); else b->click(); return 1; }
    return 0;
}
E int l_select(void* w, const char* k, size_t n) {   // zaznacza na widocznej liście wiersz zawierający podany tekst
    for (auto* l : ((QWidget*)w)->findChildren<QListWidget*>()) if (l->isVisibleTo((QWidget*)w)) for (int i = 0; i < l->count(); i++) if (l->item(i)->text().contains(u(k, n))) { l->setCurrentRow(i); return 1; }
    return 0;
}
E int l_choose(void* m, const char* k, size_t n) {   // ścieżka pozycji menu rozdzielona znakiem 0
    auto* top = (QMenu*)m; QMenu* c = top; const auto p = u(k, n).split(QChar(0));
    for (int i = 0; i < p.size(); i++) {
        QAction* f = nullptr; for (auto* a : c->actions()) if (a->text().startsWith(p[i]) && !p[i].isEmpty()) { f = a; break; }
        if (!f) { for (auto* a : c->actions()) if (auto* w = qobject_cast<QWidgetAction*>(a)) if (w->defaultWidget()) for (auto* b : w->defaultWidget()->findChildren<QToolButton*>()) if (b->text().startsWith(p[i]) || b->toolTip().startsWith(p[i])) { if (b->menu() && i + 1 < p.size()) { c = b->menu(); emit c->aboutToShow(); goto next; } b->click(); return 1; } return 0; }
        if (f->menu() && i + 1 < p.size()) { c = f->menu(); emit c->aboutToShow(); }
        else if (c == top) { top->setActiveAction(f); QKeyEvent e(QEvent::KeyPress, Qt::Key_Return, Qt::NoModifier); QCoreApplication::sendEvent(top, &e); return 1; }
        else { top->close(); f->trigger(); return 1; }
        next:;
    }
    return 0;
}
E int l_type(void* w, const char* k, size_t n) {
    auto* r = (QWidget*)w; for (auto* x : r->findChildren<QWidget*>()) if (x->isVisibleTo(r) && x->isEnabled()) { if (auto* e = qobject_cast<QLineEdit*>(x)) { e->setText(u(k, n)); return 1; } if (auto* e = qobject_cast<QPlainTextEdit*>(x)) { e->setPlainText(u(k, n)); return 1; } if (auto* e = qobject_cast<QTextEdit*>(x)) { e->setPlainText(u(k, n)); return 1; } } return 0;
}
E void* l_title(void* w) { return new QString(((QWidget*)w)->windowTitle()); }
E int l_loading(void* p) { return ((QWebEnginePage*)p)->isLoading(); }
E void l_emit(void* o, const char* name, int x, int y) {   // sygnał bez argumentów albo z punktem (x = INT_MIN: bez punktu; karta przewinięta poza pasek ma x < 0)
    if (x == INT_MIN) QMetaObject::invokeMethod((QObject*)o, name, Qt::DirectConnection); else QMetaObject::invokeMethod((QObject*)o, name, Qt::DirectConnection, Q_ARG(QPoint, QPoint(x, y)));
}
#ifdef Q_OS_WIN
#include <windows.h>
#endif
// Okno od razu rysowane przez Direct3D: bez tego Qt przy pierwszej otwartej stronie tworzy całe okno od nowa (mignięcie i przycięcie).
// Wystarczy ukryte dziecko, które tego wymaga. Sterownik karty graficznej zajmuje wtedy ok. 100 MB, więc na komputerze z 8 GB pamięci
// albo gdy pamięci właśnie brakuje, ważniejsza jest oszczędność.
E void l_direct3d(void* w) {
#ifdef Q_OS_WIN
    MEMORYSTATUSEX m; m.dwLength = sizeof(m);
    if (GlobalMemoryStatusEx(&m) && (m.ullTotalPhys < 9ull << 30 || m.dwMemoryLoad >= 85)) return;
    auto* r = new QRhiWidget((QWidget*)w); r->setApi(QRhiWidget::Api::Direct3D11); r->setFixedSize(1, 1); r->hide();
#endif
}
E void l_context(void* w, int x, int y) { QContextMenuEvent e(QContextMenuEvent::Mouse, {x, y}, ((QWidget*)w)->mapToGlobal(QPoint(x, y))); QCoreApplication::sendEvent((QObject*)w, &e); }
E void l_mouse(void* w, int type, double x, double y, int b, int mods) {
    auto* q = (QWidget*)w; QPointF p(x, y), g = QPointF(q->mapToGlobal(QPoint(0, 0))) + p; auto t = QEvent::Type(type); auto B = Qt::MouseButton(b);
    QMouseEvent e(t, p, g, t == QEvent::MouseMove ? Qt::NoButton : B, t == QEvent::MouseButtonRelease ? Qt::NoButton : B, Qt::KeyboardModifiers(mods)); QCoreApplication::sendEvent(q, &e);
}
