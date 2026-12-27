// Dodatki C++ do Qt dla kart (nazwy: t_…): pasek kart z własnym opisem rysowania karty (initStyleOption nie ma w rust/qt),
// zmiana rozmiaru okna przez system, okienko z polem tekstowym, czas lokalny.
#include "most.h"
#include <QtCore/QTimeZone>
static QString u(const char* s, size_t n) { return QString::fromUtf8(s, (qsizetype)n); }

enum { Move, Leave, Press, Release, Event, Pinned };
struct LunaTabBar : QTabBar {
    Held held; CR f;   // f(dane, {co, zdarzenie albo numer karty}) → 1: obsłużone, 0: jak w Qt
    LunaTabBar(void* d, CR a, DR r) : held(d, r), f(a) {}
    u64 ask(int k, u64 x) const { u64 a[] = {(u64)k, x}; return f(held.d, a, 2); }
    void mouseMoveEvent(QMouseEvent* e) override { if (!ask(Move, (u64)e)) QTabBar::mouseMoveEvent(e); }
    void leaveEvent(QEvent* e) override { if (!ask(Leave, (u64)e)) QTabBar::leaveEvent(e); }
    void mousePressEvent(QMouseEvent* e) override { if (!ask(Press, (u64)e)) QTabBar::mousePressEvent(e); }
    void mouseReleaseEvent(QMouseEvent* e) override { if (!ask(Release, (u64)e)) QTabBar::mouseReleaseEvent(e); }
    bool event(QEvent* e) override { return e->type() == QEvent::ToolTip ? true : QTabBar::event(e); }   // zamiast dymka – podgląd karty (z tymi samymi informacjami)
    // jak w filmie: każda karta ma tę samą szerokość (tytuł skracany); przypięta – sama ikona
    // Wysokość jest wspólna, a Qt pyta o nią dla każdej karty przy każdej zmianie paska – liczona raz, do zmiany stylu albo czcionki.
    mutable int high = -1;
    QSize tabSizeHint(int i) const override { int h = high; if (h < 0) { h = QTabBar::tabSizeHint(i).height(); if (testAttribute(Qt::WA_WState_Polished)) high = h; } return QSize(ask(Pinned, i) ? 44 : 210, h); }
    void changeEvent(QEvent* e) override { if (e->type() == QEvent::StyleChange || e->type() == QEvent::FontChange || e->type() == QEvent::ApplicationFontChange) high = -1; QTabBar::changeEvent(e); }
    QSize minimumTabSizeHint(int i) const override { QSize s = QTabBar::minimumTabSizeHint(i); return ask(Pinned, i) ? QSize(44, s.height()) : s; }
    // Tytuł skracany według pogrubionej czcionki (tak rysowana jest aktywna karta) – bez tego dłuższy tytuł
    // wyjeżdżał w lewo pod ikonę strony (ucięta pierwsza litera).
    void initStyleOption(QStyleOptionTab* o, int i) const override {
        QTabBar::initStyleOption(o, i); if (o->text.isEmpty()) return;
        QFontMetrics fm(font());
        // dokładne miejsce na tytuł (to samo, którego używa styl przy rysowaniu) – tekst nie wejdzie pod ikonę
        int avail = style()->subElementRect(QStyle::SE_TabBarTabText, o, this).width() - 4;
        const QChar pad(0xa0);   // jak w filmie: tytuł przy ikonie (Qt centruje tekst – dopełniamy go twardymi spacjami)
        QString lead; if (!o->icon.isNull()) while (fm.horizontalAdvance(lead) < 10) lead += pad;   // styl rysuje ikonę w tym samym prostokącie co tytuł – odstęp na ikonę
        QString t = lead + fm.elidedText(tabText(i), Qt::ElideRight, qMax(12, avail - fm.horizontalAdvance(lead)));
        // ile spacji się zmieści: najpierw z dzielenia, potem poprawka o pojedyncze – mierzenie po jednej było najdroższą częścią paska
        if (int one = fm.horizontalAdvance(pad); one > 0) t += QString(qMax(0, (avail - fm.horizontalAdvance(t)) / one), pad);
        while (t.endsWith(pad) && t.size() > lead.size() && fm.horizontalAdvance(t) > avail) t.chop(1);
        while (fm.horizontalAdvance(t + pad) <= avail) t += pad;
        o->text = t;
    }
    void base(int k, QEvent* e) {
        if (k == Move) QTabBar::mouseMoveEvent((QMouseEvent*)e); else if (k == Leave) QTabBar::leaveEvent(e);
        else if (k == Press) QTabBar::mousePressEvent((QMouseEvent*)e); else if (k == Release) QTabBar::mouseReleaseEvent((QMouseEvent*)e);
    }
};
E void* t_bar_new(void* d, CR f, DR r) { return reg(new LunaTabBar(d, f, r)); }
E void t_bar_base(void* b, int k, void* e) { ((LunaTabBar*)b)->base(k, (QEvent*)e); }
// wiersz komunikatora: QAbstractButton jest klasą abstrakcyjną, więc rysowanie i najechanie idą przez funkcję (0 rysuj, 1 wejście, 2 wyjście)
struct LunaRowButton : QAbstractButton {
    Held held; CR f; LunaRowButton(void* d, CR a, DR r) : held(d, r), f(a) {}
    void ask(int k) { u64 a[] = {(u64)k}; f(held.d, a, 1); }
    void paintEvent(QPaintEvent*) override { ask(0); }
    void enterEvent(QEnterEvent*) override { ask(1); }
    void leaveEvent(QEvent*) override { ask(2); }
};
E void* t_row_new(void* d, CR f, DR r) { return reg(new LunaRowButton(d, f, r)); }
E int t_system_resize(void* w, int edges) { auto* h = ((QWidget*)w)->window()->windowHandle(); return h && h->startSystemResize(Qt::Edges(edges)); }
E void* t_get_text(void* parent, const char* t, size_t tn, const char* l, size_t ln, const char* v, size_t vn) {   // nullptr – anulowano
    bool ok = false; QString r = QInputDialog::getText((QWidget*)parent, u(t, tn), u(l, ln), QLineEdit::Normal, u(v, vn), &ok); return ok ? new QString(r) : nullptr;
}
// czas lokalny (dni od 1970, sekunda doby) → sekundy od 1970; zmiana czasu tak jak datetime.timestamp() w Pythonie
E long long t_local_epoch(long long day, int sec) { return QDateTime(QDate(1970, 1, 1).addDays(day), QTime::fromMSecsSinceStartOfDay(sec * 1000), QTimeZone(QTimeZone::LocalTime), QDateTime::TransitionResolution::RelativeToBefore).toSecsSinceEpoch(); }
// --- tylko dla testów ---
E void t_send(void* o, void* e) { QCoreApplication::sendEvent((QObject*)o, (QEvent*)e); }
E void t_flush() { QCoreApplication::sendPostedEvents(nullptr, QEvent::DeferredDelete); }
E int t_count(void* o) { return (int)((QObject*)o)->findChildren<QObject*>().size(); }
E void* t_close_button(void* bar, int i) { auto* w = ((QTabBar*)bar)->tabButton(i, QTabBar::RightSide); return w ? reg(w->findChild<QToolButton*>()) : nullptr; }
E void* t_enter(int x, int y) { return new QEnterEvent(QPointF(x, y), QPointF(x, y), QPointF(x, y)); }
E void* t_leave_drag() { return new QDragLeaveEvent(); }
E void t_drag(void* o, int type, int x, int y, const char* mime, size_t mn, const char* d, size_t dn, int* out) {   // przeciągana karta: 60 wejście, 61 ruch, 63 upuszczenie
    QMimeData md; md.setData(u(mime, mn), QByteArray(d, (qsizetype)dn)); auto send = [&](QDropEvent&& e) { e.setAccepted(false); QCoreApplication::sendEvent((QObject*)o, &e); *out = e.isAccepted(); };
    if (type == 60) send(QDragEnterEvent(QPoint(x, y), Qt::MoveAction, &md, Qt::LeftButton, Qt::NoModifier));
    else if (type == 61) send(QDragMoveEvent(QPoint(x, y), Qt::MoveAction, &md, Qt::LeftButton, Qt::NoModifier));
    else send(QDropEvent(QPointF(x, y), Qt::MoveAction, &md, Qt::LeftButton, Qt::NoModifier));
}
E void t_group(void* w, int x, int y) { emit ((QWidget*)w)->customContextMenuRequested(QPoint(x, y)); }
E void* t_tool_button(void* w, int i) { return reg(((QWidget*)w)->findChildren<QToolButton*>().value(i)); }
E void* t_visual(void* tree, void* item) { return new QRect(((QTreeWidget*)tree)->visualItemRect((QTreeWidgetItem*)item)); }
E int t_scroll_y(void* page) { return (int)((QWebEnginePage*)page)->scrollPosition().y(); }
E int t_history(void* page, int back) { auto* h = ((QWebEnginePage*)page)->history(); return back ? h->backItems(99).size() : h->currentItemIndex(); }
E int t_lifecycle(void* page) { return (int)((QWebEnginePage*)page)->lifecycleState(); }
E void* t_actions(void* menu) { QStringList l; for (auto* a : ((QMenu*)menu)->actions()) l << a->text() + "|" + (a->isSeparator() ? "-" : "") + (a->isEnabled() ? "1" : "0"); return new QString(l.join("\n")); }
E void t_trigger(void* menu, int i) { auto* a = ((QMenu*)menu)->actions().value(i); if (a) a->trigger(); }
E void* t_popup_menu() { return reg(QApplication::activePopupWidget()); }
E void* t_handle(void* s, int i) { return reg(((QSplitter*)s)->handle(i)); }
E void* t_tree(void* t) { auto* w = (QTreeWidget*)t; auto* l = new QList<void*>; for (int i = 0; i < w->topLevelItemCount(); i++) { auto* x = w->topLevelItem(i); l->append(x); for (int j = 0; j < x->childCount(); j++) l->append(x->child(j)); } return l; }
E void* t_tree_info(void* i) { auto* x = (QTreeWidgetItem*)i; return new QString((x->isExpanded() ? "1|" : "0|") + x->toolTip(0)); }
E int t_loading(void* p) { return ((QWebEnginePage*)p)->isLoading(); }
E void t_setup() { QApplication::setCursorFlashTime(0); }
E void t_item_clicked(void* l, int i) { emit ((QListWidget*)l)->itemClicked(((QListWidget*)l)->item(i)); }
E void* t_props(void* o) { auto* w = (QWidget*)o; return new QString(QString("%1|%2|%3|%4").arg(w->isHidden()).arg(w->contentsMargins().left()).arg((int)w->cursor().shape()).arg(w->toolTip())); }

// --- LunaAI: tekst odpowiedzi (HTML tylko z luna_tabs::markdown), wysokość zawsze według treści, nic nie jest wczytywane ---
struct LunaText : QTextBrowser {
    Held held; CB f; bool busy = false;   // f(dane, {co, tekst}): 0 – kliknięty link, 1 – link pod myszą, 2 – prawy przycisk
    LunaText(void* d, CB a, DR r) : held(d, r), f(a) {
        setFrameShape(QFrame::NoFrame); setOpenLinks(false); setOpenExternalLinks(false); setUndoRedoEnabled(false); setFocusPolicy(Qt::ClickFocus); viewport()->setAutoFillBackground(false);
        setVerticalScrollBarPolicy(Qt::ScrollBarAlwaysOff); setHorizontalScrollBarPolicy(Qt::ScrollBarAlwaysOff); setWordWrapMode(QTextOption::WrapAtWordBoundaryOrAnywhere); setSizePolicy(QSizePolicy::Ignored, QSizePolicy::Fixed);
        document()->setDocumentMargin(0); document()->setIndentWidth(20); document()->setDefaultStyleSheet("a{color:#a9b1ff;text-decoration:none}");
        connect(this, &QTextBrowser::anchorClicked, this, [this](const QUrl& u) { say(0, u.toString(QUrl::FullyEncoded)); }); connect(this, &QTextBrowser::highlighted, this, [this](const QUrl& u) { say(1, u.toString()); });
    }
    void say(int k, const QString& s) { u64 a[] = {(u64)k, (u64)&s, 0}; f(held.d, a, 2); }
    QVariant loadResource(int, const QUrl&) override { return QVariant(); }
    void wheelEvent(QWheelEvent* e) override { e->ignore(); }
    void contextMenuEvent(QContextMenuEvent*) override { say(2, QString()); }
    void resizeEvent(QResizeEvent* e) override { QTextBrowser::resizeEvent(e); fit(); }
    QSize minimumSizeHint() const override { return QSize(40, 10); }
    void fit() { if (busy) return; busy = true; document()->setTextWidth(qMax(20, viewport()->width())); int h = qMax(10, qCeil(document()->size().height())); if (h != height()) setFixedHeight(h); busy = false; }
};
E void* t_text_new(void* d, CB f, DR r) { return reg(new LunaText(d, f, r)); }
E void t_text_set(LunaText* w, const char* s, size_t n) { w->setHtml(u(s, n)); w->fit(); }
E int t_text_ideal(LunaText* w) { w->document()->setTextWidth(-1); int k = qCeil(w->document()->idealWidth()) + 1; w->fit(); return k; }
E int t_text_op(LunaText* w, int k) { if (k == 1) w->selectAll(); if (k == 2) w->copy(); return w->textCursor().hasSelection(); }
E char* t_text_plain(LunaText* w) { return (char*)new QString(w->toPlainText()); }
/// Ile wierszy zajmuje tekst w polu wpisywania (razem z zawiniętymi) i wysokość wiersza (od 16. bitu).
E void t_edit_end(QPlainTextEdit* e) { e->moveCursor(QTextCursor::End); }
E int t_edit_lines(QPlainTextEdit* e) { return qBound(1, qRound(e->document()->size().height()), 999) | (QFontMetrics(e->font()).lineSpacing() << 16); }
E void t_on_range(QScrollBar* b, void* d, CB f, DR r) { auto s = std::make_shared<Held>(d, r); QObject::connect(b, &QAbstractSlider::rangeChanged, b, [s, f](int, int) { u64 a[] = {0}; f(s->d, a, 0); }); }
