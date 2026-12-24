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
E void* l_menu_at(void* m, int x, int y) { auto* a = ((QMenu*)m)->actionAt(QPoint(x, y)); return a ? reg(a) : nullptr; }
E void l_menu_fire(void* a) { ((QAction*)a)->trigger(); }
E void* l_menu_active(void* m) { auto* a = ((QMenu*)m)->activeAction(); return a ? reg(a) : nullptr; }
E void l_menu_select(void* m, void* a) { ((QMenu*)m)->setActiveAction((QAction*)a); }
E void l_menu_rect(void* m, void* a, int* r) { QRect g = ((QMenu*)m)->actionGeometry((QAction*)a); r[0] = g.x(); r[1] = g.y(); r[2] = g.width(); r[3] = g.height(); }
E void l_menu_head(void* m, void* head, void* sep) {   // nagłówek z powrotem na sam początek
    auto* w = (QMenu*)m; for (void* x : {sep, head}) { auto* a = (QAction*)x; w->removeAction(a); w->insertAction(w->actions().value(0), a); }
    auto* h = (QAction*)head; QFont f = w->font(); f.setBold(true); h->setFont(f);
}
E void l_menu_again(void* m, int x, int y) {   // otwarte menu z nową treścią: nowe miejsce i rozmiar, bez animacji systemu
    bool a = QApplication::isEffectEnabled(Qt::UI_AnimateMenu), f = QApplication::isEffectEnabled(Qt::UI_FadeMenu); QApplication::setEffectEnabled(Qt::UI_AnimateMenu, false); QApplication::setEffectEnabled(Qt::UI_FadeMenu, false);
    ((QMenu*)m)->popup(QPoint(x, y)); QApplication::setEffectEnabled(Qt::UI_AnimateMenu, a); QApplication::setEffectEnabled(Qt::UI_FadeMenu, f);
}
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
#pragma comment(lib, "user32.lib")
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
// --- Półka (shelf.rs) ---
#ifdef Q_OS_WIN
#include <windows.h>
#endif
// Przeciąganie czegokolwiek nad oknem Luny (poza kartami, kafelkami i widgetami) zgłasza to okno.
struct ShelfFilter : QObject {
    std::function<void(QWidget*)> f;
    bool eventFilter(QObject* o, QEvent* e) override {
        if (e->type() != QEvent::DragEnter || !o->isWidgetType()) return false; auto* m = static_cast<QDragEnterEvent*>(e)->mimeData(); if (!m) return false;
        for (auto& x : m->formats()) if (x.startsWith(QLatin1String("application/x-luna"))) return false;
        if ((m->hasUrls() || m->hasText() || m->hasHtml() || m->hasImage()) && f) f(static_cast<QWidget*>(o)->window()); return false;
    }
};
E void l_shelf_watch(void* d, CB cb, DR r) { static QPointer<ShelfFilter> s; if (s) { if (r) r(d); return; } s = new ShelfFilter; s->setParent(qApp); s->f = mk<QWidget*>(d, cb, r); qApp->installEventFilter(s); }
E int l_mouse_down() {
#ifdef Q_OS_WIN
    return (GetAsyncKeyState(VK_LBUTTON) | GetAsyncKeyState(VK_RBUTTON)) & 0x8000 ? 1 : 0;   // przeciąganie z innego programu: Qt nie zna stanu myszy
#else
    return QGuiApplication::mouseButtons() != Qt::NoButton;
#endif
}
E void* l_mime_read(void* mime) {
    auto* m = (const QMimeData*)mime; QJsonArray a; if (m->hasUrls()) for (auto& x : m->urls()) a << (x.isLocalFile() ? QJsonObject{{"file", x.toLocalFile()}} : QJsonObject{{"url", QString::fromUtf8(x.toEncoded())}});
    QJsonObject o{{"urls", a}, {"text", m->hasText() ? m->text().left(20000) : QString()}, {"html", m->hasHtml() ? m->html().left(200000) : QString()}, {"image", m->hasImage()}}; return new QString(QString::fromUtf8(QJsonDocument(o).toJson(QJsonDocument::Compact)));
}
E int l_mime_image(void* mime, const char* p, size_t n) { auto i = qvariant_cast<QImage>(((const QMimeData*)mime)->imageData()); return !i.isNull() && i.save(u(p, n), "PNG"); }
E int l_pixmap_save(void* pm, const char* p, size_t n) { return ((QPixmap*)pm)->save(u(p, n), "PNG"); }
// Rozszerzenie pliku obrazu z jego treści; pusty – to nie obraz.
E void* l_image_kind(const uchar* d, size_t n) { QByteArray b = QByteArray::fromRawData((const char*)d, (qsizetype)n); QBuffer f(&b); f.open(QIODevice::ReadOnly); QImageReader r(&f); r.setDecideFormatFromContent(true); return new QString(r.canRead() ? QString::fromLatin1(r.format()) : QString()); }
E void* l_data_url(const char* s, size_t n, size_t* len) {   // data:image/…;base64,… → bajty
    QByteArray b(s, (qsizetype)n); auto i = b.indexOf(','); auto* o = new QByteArray(i < 0 ? QByteArray() : b.left(i).contains("base64") ? QByteArray::fromBase64(QByteArray::fromPercentEncoding(b.mid(i + 1))) : QByteArray::fromPercentEncoding(b.mid(i + 1))); *len = (size_t)o->size(); return o;
}
E const char* l_bytes(void* b) { return ((QByteArray*)b)->constData(); }
E void l_bytes_free(void* b) { delete (QByteArray*)b; }
// Obrazek karty: kadrowany do środka, z zaokrąglonymi rogami; nullptr – pliku nie ma albo to nie obraz.
E void* l_thumb(const char* p, size_t n, int w, int h, double radius) {
    QImageReader r(u(p, n)); r.setDecideFormatFromContent(true); r.setAutoTransform(true); auto s = r.size(); if (s.isValid()) { auto z = s.scaled(w, h, Qt::KeepAspectRatioByExpanding); if (z.width() < s.width()) r.setScaledSize(z); }
    QImage i = r.read(); if (i.isNull()) return nullptr; i = i.scaled(w, h, Qt::KeepAspectRatioByExpanding, Qt::SmoothTransformation); QPixmap o(w, h); o.fill(Qt::transparent); QPainter q(&o); q.setRenderHint(QPainter::Antialiasing);
    QBrush b(i); QTransform t; t.translate(-(i.width() - w) / 2.0, -(i.height() - h) / 2.0); b.setTransform(t); q.setBrush(b); q.setPen(Qt::NoPen); q.drawRoundedRect(QRectF(0, 0, w, h), radius, radius); q.end(); return new QPixmap(o);
}
// Dane przeciągane z Półki: 0 – tekst, 1 – link, 2 – obraz, 3 – plik.
E void* l_mime_make(int kind, const char* t, size_t tn, const char* p, size_t pn) {
    auto* m = new QMimeData; auto s = u(t, tn), f = u(p, pn);
    if (kind == 0) m->setText(s); else if (kind == 1) { m->setUrls({QUrl(s)}); m->setText(s); } else { m->setUrls({QUrl::fromLocalFile(f)}); if (kind == 2) { QImageReader r(f); r.setDecideFormatFromContent(true); auto i = r.read(); if (!i.isNull()) m->setImageData(i); } } return reg(m);
}
E void l_copy_mime(void* m) { QGuiApplication::clipboard()->setMimeData((QMimeData*)m); }
E void* l_resolve(const char* a, size_t an, const char* b, size_t bn) { return new QString(QString::fromUtf8(QUrl(u(a, an)).resolved(QUrl(u(b, bn))).toEncoded())); }
E void* l_origin(const char* a, size_t an) { return new QString(QUrl(u(a, an)).adjusted(QUrl::RemovePath | QUrl::RemoveQuery | QUrl::RemoveFragment | QUrl::RemoveUserInfo).toString() + '/'); }
E void l_clip(void* p, double x, double y, double w, double h) { ((QPainter*)p)->setClipRect(QRectF(x, y, w, h)); }
// Do testów: przeciągnięcie danych nad widżet (0) albo upuszczenie (1); prawdziwe wymaga myszy i ekranu.
E void l_test_drag(void* w, const char* j, size_t n, int drop) {
    auto o = QJsonDocument::fromJson(QByteArray(j, (qsizetype)n)).object(); QMimeData m; if (o.contains("text")) m.setText(o["text"].toString()); if (o.contains("html")) m.setHtml(o["html"].toString());
    QList<QUrl> l; if (o.contains("url")) l << QUrl(o["url"].toString()); if (o.contains("file")) l << QUrl::fromLocalFile(o["file"].toString()); if (!l.isEmpty()) m.setUrls(l); QPoint c(30, 80);
    QDragEnterEvent e(c, Qt::CopyAction, &m, Qt::LeftButton, Qt::NoModifier); QCoreApplication::sendEvent((QObject*)w, &e); if (drop) { QDropEvent d(QPointF(c), Qt::CopyAction, &m, Qt::LeftButton, Qt::NoModifier); QCoreApplication::sendEvent((QObject*)w, &d); }
}
// Sekundy od ostatniego ruchu myszą albo klawisza w całym systemie; -1 – nie wiadomo.
E int l_idle_sec() {
#ifdef Q_OS_WIN
    LASTINPUTINFO i{sizeof(LASTINPUTINFO), 0}; return GetLastInputInfo(&i) ? int((GetTickCount() - i.dwTime) / 1000) : -1;
#else
    return -1;
#endif
}
// Sekundy od ostatniego ruchu myszą albo klawisza w oknach Luny (każdy system).
struct IdleFilter : QObject {
    qint64 last = QDateTime::currentMSecsSinceEpoch(); QPoint pos;
    bool eventFilter(QObject*, QEvent* e) override {
        auto t = e->type(); if (t == QEvent::MouseMove) { auto p = QCursor::pos(); if (p == pos) return false; pos = p; } else if (t != QEvent::KeyPress && t != QEvent::MouseButtonPress && t != QEvent::Wheel && t != QEvent::TouchBegin && t != QEvent::TouchUpdate && t != QEvent::ApplicationActivate) return false;
        last = QDateTime::currentMSecsSinceEpoch(); return false;
    }
};
static QPointer<IdleFilter> IDLE;
E int l_app_idle() { if (!IDLE) { IDLE = new IdleFilter; IDLE->setParent(qApp); qApp->installEventFilter(IDLE); } return int((QDateTime::currentMSecsSinceEpoch() - IDLE->last) / 1000); }
E void l_test_idle(int sec) { l_app_idle(); IDLE->last -= qint64(sec) * 1000; }
// Historia karty: {"i": bieżący wpis, "u": [adresy]}.
E void* l_history(void* page) { auto* h = ((QWebEnginePage*)page)->history(); QJsonArray a; for (auto& x : h->items()) a << QString::fromUtf8(x.url().toEncoded()); return new QString(QString::fromUtf8(QJsonDocument(QJsonObject{{"i", h->currentItemIndex()}, {"u", a}}).toJson(QJsonDocument::Compact))); }
E void l_history_go(void* page, int i) { auto* h = ((QWebEnginePage*)page)->history(); if (i >= 0 && i < h->count()) h->goToItem(h->itemAt(i)); }
// Tablica: wymiary obrazu (po obrocie z EXIF) i wysokość zawiniętego tekstu.
E qint64 l_image_size(const char* p, size_t n) { QImageReader r(u(p, n)); r.setDecideFormatFromContent(true); auto s = r.size(); if (!s.isValid()) s = r.read().size(); if (s.isEmpty()) return 0; if (r.transformation() & QImageIOHandler::TransformationRotate90) s.transpose(); return (qint64(s.width()) << 32) | s.height(); }
E int l_text_height(const char* t, size_t n, int w, int px, int wt) { QFont f(QStringLiteral("Inter, Segoe UI, Noto Sans")); f.setPixelSize(px); f.setWeight(QFont::Weight(wt)); auto r = QFontMetrics(f).boundingRect(QRect(0, 0, qMax(20, w), 100000), Qt::TextWordWrap, u(t, n)); return int(qCeil(r.height() / double(QFontMetrics(f).height()) * px * 1.42)) + 4; }
E void* l_focus() { return reg(QApplication::focusWidget()); }
E void* l_test_top(const char* t, size_t n) { for (auto* w : QApplication::topLevelWidgets()) if (w->isVisible() && w->windowTitle() == u(t, n)) return reg(w); return nullptr; }
E int l_test_scroll(void* w, int v) { int n = 0; for (auto* s : ((QWidget*)w)->findChildren<QScrollArea*>()) if (s->isVisible() && s->verticalScrollBar()->maximum() > 0) { auto* b = s->verticalScrollBar(); b->setValue(v < 0 ? b->maximum() + v + 1 : v); n = b->maximum(); } return n; }
