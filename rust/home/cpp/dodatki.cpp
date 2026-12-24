// Drobne dodatki do Qt dla ekranu głównego: okienko z polem tekstowym; reszta tylko dla testów (podanie zdarzenia, miejsce kafelka).
#include "most.h"
static QString u(const char* s, size_t n) { return QString::fromUtf8(s, n); }
E void* h_get_text(void* parent, const char* t, size_t tn, const char* l, size_t ln, const char* v, size_t vn) {   // nullptr – anulowano
    bool ok = false; QString r = QInputDialog::getText((QWidget*)parent, u(t, tn), u(l, ln), QLineEdit::Normal, u(v, vn), &ok); return ok ? new QString(r) : nullptr;
}
E int h_edit_cursor(void* e) { return ((QLineEdit*)e)->cursorPosition(); }
E void h_edit_select(void* e, int at, int n) { ((QLineEdit*)e)->setSelection(at, n); }
E void* h_visual_rect(void* list, void* item) { return new QRect(((QListWidget*)list)->visualItemRect((QListWidgetItem*)item)); }

// --- tylko dla testów: klawisze i mysz przez kolejkę okna, tak samo jak QTest (sygnatury z qtestkey.h / qtestmouse.h) ---
Q_GUI_EXPORT void qt_handleMouseEvent(QWindow* window, const QPointF& local, const QPointF& global, Qt::MouseButtons state, Qt::MouseButton button, QEvent::Type type, Qt::KeyboardModifiers mods, int timestamp);
Q_GUI_EXPORT void qt_handleKeyEvent(QWindow* window, QEvent::Type t, int k, Qt::KeyboardModifiers mods, const QString& text = QString(), bool autorep = false, ushort count = 1);
E void h_key(void* w, int key, int mods, const char* t, size_t tn) {
    auto* h = ((QWidget*)w)->window()->windowHandle(); if (!h) return; QPointer<QWindow> g(h);
    auto send = [&](QEvent::Type e, int k, int m, const QString& s) { if (g) { qt_handleKeyEvent(g, e, k, Qt::KeyboardModifiers(m), s); qApp->processEvents(); } };
    // jak QTest: Shift i Ctrl są naciskane i puszczane osobno
    const int sh = mods & Qt::ShiftModifier, ct = mods & Qt::ControlModifier;
    if (sh) send(QEvent::KeyPress, Qt::Key_Shift, 0, {});
    if (ct) send(QEvent::KeyPress, Qt::Key_Control, sh, {});
    send(QEvent::KeyPress, key, mods, u(t, tn)); send(QEvent::KeyRelease, key, mods, u(t, tn));
    if (ct) send(QEvent::KeyRelease, Qt::Key_Control, sh, {});
    if (sh) send(QEvent::KeyRelease, Qt::Key_Shift, 0, {});
}
E void h_mouse(void* w, int type, int x, int y, int button) {   // x, y – w układzie widżetu; type: 2 naciśnięcie, 3 puszczenie, 5 ruch
    static int ts = 0; static Qt::MouseButton last = Qt::NoButton; auto* q = (QWidget*)w; auto* h = q->window()->windowHandle(); if (!h) return;
    QPoint p = q->mapTo(q->window(), QPoint(x, y)); auto b = (Qt::MouseButton)button;
    if (type == 2) last = b; if (type == 3) { last = Qt::NoButton; ts += 500; }
    qt_handleMouseEvent(h, p, h->mapToGlobal(p), type == 5 ? Qt::MouseButtons(last) : type == 2 ? Qt::MouseButtons(b) : Qt::MouseButtons(), type == 5 ? Qt::NoButton : b, (QEvent::Type)type, Qt::NoModifier, ++ts); qApp->processEvents();
}
static QInputDialog* okienko() { for (auto* w : QApplication::topLevelWidgets()) if (auto* d = qobject_cast<QInputDialog*>(w); d && d->isVisible()) return d; return nullptr; }
E void* h_input_opis() { auto* d = okienko(); return d ? new QString(d->windowTitle() + "|" + d->labelText() + "|" + d->textValue()) : nullptr; }
E void h_input(const char* t, size_t tn, int ok) { auto* d = okienko(); if (!d) return; if (ok) { d->setTextValue(u(t, tn)); d->accept(); } else d->reject(); }
E void h_menu_at(void* w, int x, int y) { emit ((QWidget*)w)->customContextMenuRequested(QPoint(x, y)); }
E void* h_tool_button(void* w, int i) { return reg(((QWidget*)w)->findChildren<QToolButton*>().value(i)); }
E void* h_focus_name() { auto* w = QApplication::focusWidget(); return new QString(w ? w->objectName() : QString()); }
E void h_setup(int port) { QApplication::setCursorFlashTime(0); QNetworkProxy::setApplicationProxy(QNetworkProxy(QNetworkProxy::HttpProxy, "127.0.0.1", port)); }
