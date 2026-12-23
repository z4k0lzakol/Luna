// Drobne dodatki do Qt dla ustawień i okien: okienka systemowe, zaznaczenie listy, schowek; na końcu pomoc dla testów.
#include "most.h"
static QString u(const char* s, size_t n) { return QString::fromUtf8(s, n); }
E void* d_get_text(void* parent, const char* t, size_t tn, const char* l, size_t ln, const char* v, size_t vn, int hidden) {   // nullptr – anulowano
    bool ok = false; QString r = QInputDialog::getText((QWidget*)parent, u(t, tn), u(l, ln), hidden ? QLineEdit::Password : QLineEdit::Normal, u(v, vn), &ok); return ok ? new QString(r) : nullptr;
}
E void* d_file(void* parent, const char* t, size_t tn, const char* p, size_t pn, const char* f, size_t fn, int save) {
    return new QString(save ? QFileDialog::getSaveFileName((QWidget*)parent, u(t, tn), u(p, pn), u(f, fn)) : QFileDialog::getOpenFileName((QWidget*)parent, u(t, tn), u(p, pn), u(f, fn)));
}
E size_t d_selected(void* list, void** out, size_t max) { auto v = ((QListWidget*)list)->selectedItems(); size_t n = qMin(max, (size_t)v.size()); for (size_t i = 0; i < n; i++) out[i] = v[i]; return n; }

// --- tylko dla testów: zdarzenia przez kolejkę okna, tak samo jak QTest (sygnatury z qtestkey.h / qtestmouse.h) ---
Q_GUI_EXPORT void qt_handleMouseEvent(QWindow* window, const QPointF& local, const QPointF& global, Qt::MouseButtons state, Qt::MouseButton button, QEvent::Type type, Qt::KeyboardModifiers mods, int timestamp);
Q_GUI_EXPORT void qt_handleKeyEvent(QWindow* window, QEvent::Type t, int k, Qt::KeyboardModifiers mods, const QString& text = QString(), bool autorep = false, ushort count = 1);
E void d_key(void* w, int key, int mods, const char* t, size_t tn) {
    auto* h = ((QWidget*)w)->window()->windowHandle(); if (!h) return; QPointer<QWindow> g(h);
    for (auto e : {QEvent::KeyPress, QEvent::KeyRelease}) if (g) { qt_handleKeyEvent(g, e, key, Qt::KeyboardModifiers(mods), u(t, tn)); qApp->processEvents(); }
}
E void d_mouse(void* w, int type, int x, int y, int button, int mods) {   // x, y – w układzie widżetu; type: 1 klik, 2 dwuklik
    static int ts = 0; auto* q = (QWidget*)w; QPointer<QWindow> h(q->window()->windowHandle()); if (!h) return;
    QPoint p = q->mapTo(q->window(), QPoint(x, y)), g = h->mapToGlobal(p); auto b = (Qt::MouseButton)button; ts += 1000; qt_handleMouseEvent(h, p, g, Qt::NoButton, Qt::NoButton, QEvent::MouseMove, Qt::NoModifier, ++ts); qApp->processEvents();
    for (int i = 0; i < type; i++) for (auto e : {QEvent::MouseButtonPress, QEvent::MouseButtonRelease}) if (h) { qt_handleMouseEvent(h, p, g, e == QEvent::MouseButtonPress ? Qt::MouseButtons(b) : Qt::MouseButtons(), b, e, Qt::KeyboardModifiers(mods), ++ts); }
    qApp->processEvents();
}
// Widoczne elementy okna od góry do dołu: rodzaj, nazwa, tekst, podpowiedź, stan i położenie – to samo liczy tests/okna.py.
struct El { QWidget* w; const char* k; QString t; QPoint p; };
static QList<El> elements(QWidget* w) {
    QList<El> v; for (auto* c : w->findChildren<QWidget*>()) {
        if (!c->isVisible() || c->objectName().startsWith("qt_") || c->inherits("QLineEditIconButton") || c->property("nowe").toBool()) continue; El e{c, nullptr, {}, c->mapTo(w, QPoint(0, 0))};
        if (auto* x = qobject_cast<QLabel*>(c)) e.k = "L", e.t = x->text(); else if (auto* x = qobject_cast<QAbstractButton*>(c)) e.k = "B", e.t = x->text(); else if (auto* x = qobject_cast<QLineEdit*>(c)) e.k = "E", e.t = x->text();
        else if (auto* x = qobject_cast<QComboBox*>(c)) e.k = "C", e.t = x->currentText(); else if (auto* x = qobject_cast<QSlider*>(c)) e.k = "S", e.t = QString::number(x->value()); else if (auto* x = qobject_cast<QScrollBar*>(c)) e.k = "R", e.t = QString("%1/%2").arg(x->value()).arg(x->maximum());
        else if (qobject_cast<QListWidget*>(c)) e.k = "W"; else if (qobject_cast<QTreeWidget*>(c)) e.k = "T"; else if (auto* x = qobject_cast<QPlainTextEdit*>(c)) e.k = "P", e.t = x->toPlainText();
        if (e.k) v << e;
    }
    std::stable_sort(v.begin(), v.end(), [](const El& a, const El& b) { return std::make_tuple(a.p.y(), a.p.x(), QByteArray(a.k), a.t) < std::make_tuple(b.p.y(), b.p.x(), QByteArray(b.k), b.t); }); return v;
}
E void d_flush() { QCoreApplication::sendPostedEvents(nullptr, QEvent::DeferredDelete); }   // processEvents nie wykonuje deleteLater poza pętlą
E int d_kids(void* w) { return ((QWidget*)w)->findChildren<QWidget*>(Qt::FindDirectChildrenOnly).size(); }
E double d_opacity(void* w) { return ((QWidget*)w)->windowOpacity(); }
E void* d_dump(void* w) {
    QJsonArray o; auto* q = (QWidget*)w; for (auto& e : elements(q)) {
        QJsonArray r{e.k, e.w->objectName(), e.t, e.w->toolTip(), e.w->isEnabled(), e.p.x(), e.p.y(), e.w->width(), e.w->height()};
        if (auto* b = qobject_cast<QAbstractButton*>(e.w)) r << b->isChecked(); if (auto* x = qobject_cast<QLineEdit*>(e.w)) r << x->placeholderText() << x->echoMode();
        if (auto* l = qobject_cast<QListWidget*>(e.w)) { r << l->currentRow(); for (int i = 0; i < l->count(); i++) r << QJsonArray{l->item(i)->text(), l->item(i)->toolTip(), l->item(i)->isSelected()}; }
        if (auto* t = qobject_cast<QTreeWidget*>(e.w)) { r << t->indexOfTopLevelItem(t->currentItem()); for (int i = 0; i < t->topLevelItemCount(); i++) { auto* x = t->topLevelItem(i); r << QJsonArray{x->text(0), x->text(1), x->text(2)}; } }
        o << r;
    }
    QJsonArray f{q->windowTitle(), q->width(), q->height(), o}; return new QString(QString::fromUtf8(QJsonDocument(f).toJson(QJsonDocument::Compact)));
}
E void* d_pick(void* w, const char* k, const char* t, size_t tn, int n) {   // n-ty element rodzaju k o tekście, podpowiedzi albo opisie pola t
    QString s = u(t, tn); for (auto& e : elements((QWidget*)w)) { auto* l = qobject_cast<QLineEdit*>(e.w); if (!strcmp(e.k, k) && (s.isEmpty() || e.t == s || e.w->toolTip() == s || e.w->accessibleName() == s || (l && l->placeholderText() == s)) && !n--) return reg(e.w); } return nullptr;
}
E void d_reveal(void* w) { for (auto* p = ((QWidget*)w)->parentWidget(); p; p = p->parentWidget()) if (auto* s = qobject_cast<QScrollArea*>(p)) { s->ensureWidgetVisible((QWidget*)w); qApp->processEvents(); return; } }
E int d_scroll(void* w, double f) { for (auto* s : ((QWidget*)w)->findChildren<QScrollArea*>()) if (s->isVisible()) { auto* b = s->verticalScrollBar(); b->setValue(qRound(f * b->maximum())); return b->value(); } return -1; }
E void d_visual_rect(void* list, void* item, int* o) { QRect r = ((QListWidget*)list)->visualItemRect((QListWidgetItem*)item); o[0] = r.x(); o[1] = r.y(); o[2] = r.width(); o[3] = r.height(); }
E int d_find(void* w, const char* cls, void** out, int max) { int n = 0; for (auto* o : ((QObject*)w)->findChildren<QObject*>()) if (n < max && o->inherits(cls)) out[n++] = reg(o); return n; }
E void* d_modal() { auto* w = QApplication::activePopupWidget(); if (!w) w = QApplication::activeModalWidget(); return w ? reg(w) : nullptr; }
E void* d_describe(void* w) {   // klasa|tytuł|treść okienka systemowego
    auto* q = (QWidget*)w; if (auto* d = qobject_cast<QInputDialog*>(q)) return new QString("input|" + d->windowTitle() + "|" + d->labelText() + "|" + d->textValue() + "|" + QString::number(d->textEchoMode()));
    if (auto* d = qobject_cast<QMessageBox*>(q)) return new QString("message|" + d->windowTitle() + "|" + d->text() + "|" + QString::number(d->icon()));
    if (auto* d = qobject_cast<QFileDialog*>(q)) return new QString("file|" + d->windowTitle() + "|" + d->directory().dirName() + "|" + d->selectedFiles().value(0).section('/', -1) + "|" + d->nameFilters().join(";") + "|" + QString::number(d->acceptMode()));
    if (auto* m = qobject_cast<QMenu*>(q)) { QStringList l; for (auto* a : m->actions()) l << (a->isSeparator() ? QString("-") : a->text()); return new QString("menu|" + l.join("|")); }
    return new QString("okno|" + q->windowTitle());
}
E void d_answer(void* w, int ok, const char* t, size_t tn) {   // odpowiedź w okienku systemowym; menu: tekst pozycji
    auto* q = (QWidget*)w; QString s = u(t, tn);
    if (auto* d = qobject_cast<QInputDialog*>(q)) { if (ok) { d->setTextValue(s); d->accept(); } else d->reject(); }
    else if (auto* d = qobject_cast<QMessageBox*>(q)) { auto* b = d->button(ok ? QMessageBox::Yes : QMessageBox::No); if (!b) b = d->button(QMessageBox::Ok); if (b) b->click(); }
    else if (auto* d = qobject_cast<QFileDialog*>(q)) { if (ok) { d->findChild<QLineEdit*>("fileNameEdit")->setText(QDir::toNativeSeparators(s)); QMetaObject::invokeMethod(d, "accept"); } else d->reject(); }
    else if (auto* m = qobject_cast<QMenu*>(q)) { for (auto* a : m->actions()) if (ok && a->text() == s) { m->setActiveAction(a); qt_handleKeyEvent(m->windowHandle(), QEvent::KeyPress, Qt::Key_Return, Qt::NoModifier); return; } m->close(); }
}
E int d_clip_has(const char* f, size_t n) { auto* m = QGuiApplication::clipboard()->mimeData(); return m && m->hasFormat(u(f, n)); }
E void d_context(void* w, int x, int y) { emit ((QWidget*)w)->customContextMenuRequested(QPoint(x, y)); }
E void d_setup(int port) { QApplication::setCursorFlashTime(0); QNetworkProxy::setApplicationProxy(QNetworkProxy(QNetworkProxy::HttpProxy, "127.0.0.1", port)); }
E bool d_icon_buttons(void* w) { for (auto* b : ((QWidget*)w)->findChildren<QAbstractButton*>()) if (b->inherits("QLineEditIconButton")) return true; return false; }
E void d_no_hover(void* w) { for (auto* b : ((QWidget*)w)->findChildren<QAbstractButton*>()) { b->setAttribute(Qt::WA_UnderMouse, false); b->update(); } }   // jak w tests/okna.py
E void d_scroll_to(void* l, void* i) { ((QListWidget*)l)->scrollToItem((QListWidgetItem*)i); }
E void d_tree_select(void* t, int i) { auto* w = (QTreeWidget*)t; if (auto* x = w->topLevelItem(i)) w->setCurrentItem(x); }
// QLineEdit::setEchoMode: znaki zakryte (1) albo widoczne (0)
E void d_hide_text(void* e, int on) { ((QLineEdit*)e)->setEchoMode(on ? QLineEdit::Password : QLineEdit::Normal); }
