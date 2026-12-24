// Funkcje Qt potrzebne stronom, a nieobecne w rust/qt (nazwy: p_…).
#include "most.h"
#include <QtWebEngineCore/QWebEngineContextMenuRequest>
#include <QtWebEngineCore/QWebEngineDesktopMediaRequest>
#include <QtWebEngineCore/QWebEngineFrame>
#include "strona.h"
// Strona, która przed okienkiem alert/confirm/prompt pyta Lunę (0 = nie pokazuj), a po zamknięciu daje znać (1).
struct P_Page : L_QWebEnginePage {
    using L_QWebEnginePage::L_QWebEnginePage; std::shared_ptr<Hook> dlg;
    bool ask(u64 closed) { auto k = dlg; u64 a[]{closed}; return !k || k->call(a, 1); }
    void javaScriptAlert(const QUrl& u, const QString& m) override { if (!ask(0)) return; QPointer<QObject> me(this); QWebEnginePage::javaScriptAlert(u, m); if (me) ask(1); }
    bool javaScriptConfirm(const QUrl& u, const QString& m) override { if (!ask(0)) return false; QPointer<QObject> me(this); bool r = QWebEnginePage::javaScriptConfirm(u, m); if (me) ask(1); return r; }
    bool javaScriptPrompt(const QUrl& u, const QString& m, const QString& d, QString* o) override { if (!ask(0)) return false; QPointer<QObject> me(this); bool r = QWebEnginePage::javaScriptPrompt(u, m, d, o); if (me) ask(1); return r; }
};
E void* p_page(void* prof, void* parent) { return reg(new P_Page((QWebEngineProfile*)prof, (QObject*)parent)); }
E void p_dialog(void* page, void* d, CR f, DR r) { static_cast<P_Page*>((L_QWebEnginePage*)page)->dlg = std::make_shared<Hook>(d, f, r); }
E int p_url_eq(void* a, void* b) { static const QUrl z; return (a ? *(QUrl*)a : z) == (b ? *(QUrl*)b : z); }
E void p_render_gone(void* page, void* d, CB f, DR r) { sig((QWebEnginePage*)page, &QWebEnginePage::renderProcessTerminated, nullptr, mk2<QWebEnginePage::RenderProcessTerminationStatus, int>(d, f, r)); }
static QString js(const QJsonDocument& d) { return QString::fromUtf8(d.toJson(QJsonDocument::Compact)); }
// lastContextMenuRequest() jako JSON; pusty wskaźnik – brak
E void* p_menu_request(void* view) {
    auto* q = ((QWebEngineView*)view)->lastContextMenuRequest(); if (!q) return nullptr;
    auto u = [](const QUrl& x) { return x.isValid() ? x.toString() : QString(); };
    return new QString(js(QJsonDocument(QJsonObject{{"link", u(q->linkUrl())}, {"link_text", q->linkText()}, {"media", (int)q->mediaType()}, {"media_url", u(q->mediaUrl())},
        {"sel", q->selectedText()}, {"edit", q->isContentEditable()}, {"miss", q->misspelledWord()}, {"sugg", QJsonArray::fromStringList(q->spellCheckerSuggestions())}})));
}
// ekrany (0) albo okna (1) do udostępnienia: nazwy kolejnych wierszy
E void* p_media_rows(void* req, int window) {
    auto* q = (QWebEngineDesktopMediaRequest*)req; auto* m = window ? q->windowsModel() : q->screensModel(); QJsonArray a;
    for (int i = 0; m && i < m->rowCount(); i++) a.append(m->data(m->index(i, 0), Qt::DisplayRole).toString());
    return new QString(js(QJsonDocument(a)));
}
E void p_media_select(void* req, int window, int row) {
    auto* q = (QWebEngineDesktopMediaRequest*)req;
    if (window) q->selectWindow(q->windowsModel()->index(row, 0)); else q->selectScreen(q->screensModel()->index(row, 0));
}
// wszystkie ramki strony, główna pierwsza
E void* p_frames(void* page) {
    QList<QWebEngineFrame> q{((QWebEnginePage*)page)->mainFrame()}; auto* r = new QList<void*>;
    while (!q.isEmpty()) { auto f = q.takeLast(); q += f.children(); r->append(new QWebEngineFrame(f)); }
    return r;
}
E void* p_downloads_dir() { return new QString(QStandardPaths::writableLocation(QStandardPaths::DownloadLocation)); }
// osobna pętla zdarzeń na podany czas (testy)
E void p_wait(int ms) { QEventLoop l; QTimer::singleShot(ms, &l, &QEventLoop::quit); l.exec(); }
E int p_send(void* o, void* e) { QCoreApplication::sendEvent((QObject*)o, (QEvent*)e); return ((QEvent*)e)->isAccepted(); }
E void p_download(void* page, void* url) { ((QWebEnginePage*)page)->download(*(QUrl*)url); }
// teksty przycisków (1) albo etykiet (0) w oknie; naciśnięcie przycisku o podanym tekście (testy)
E void* p_texts(void* w, int buttons) {
    QJsonArray a; if (buttons) for (auto* b : ((QWidget*)w)->findChildren<QPushButton*>()) a.append(b->text()); else for (auto* b : ((QWidget*)w)->findChildren<QLabel*>()) a.append(b->text());
    return new QString(js(QJsonDocument(a)));
}
E int p_press(void* w, const char* t, size_t n) { for (auto* b : ((QWidget*)w)->findChildren<QPushButton*>()) if (b->text() == QString::fromUtf8(t, (qsizetype)n)) { b->click(); return 1; } return 0; }
// Czy śledzony obiekt żyje: q_alive z rust/qt myli się dla obiektów z on_destroyed (argument sygnału zniszczenia trafia z powrotem do rejestru żywych)
static QSet<void*>& dead() { static auto* s = new QSet<void*>; return *s; }
E void p_track(void* o) { dead().remove(o); QObject::connect((QObject*)o, &QObject::destroyed, (QObject*)o, [](QObject* x) { dead().insert(x); }, Qt::DirectConnection); }
E int p_dead(void* o) { return dead().contains(o); }
E void p_delete(void* o) { delete (QObject*)o; }
// Strona wczytywana w tle przez „Obserwuj fragment”: niewidoczna, cicha, bez okienek, nowych kart i niepewnych certyfikatów.
struct P_Quiet : QWebEnginePage {
    using QWebEnginePage::QWebEnginePage;
    void javaScriptAlert(const QUrl&, const QString&) override {} bool javaScriptConfirm(const QUrl&, const QString&) override { return false; } bool javaScriptPrompt(const QUrl&, const QString&, const QString&, QString*) override { return false; }
    void javaScriptConsoleMessage(JavaScriptConsoleMessageLevel, const QString&, int, const QString&) override {} QWebEnginePage* createWindow(WebWindowType) override { return nullptr; }
    bool acceptNavigationRequest(const QUrl& u, NavigationType, bool main) override { return !main || u.scheme() == "https" || u.scheme() == "http" || u.scheme() == "about"; }
};
E void* p_quiet_view(void* prof) {
    auto* v = new QWebEngineView; v->setAttribute(Qt::WA_DontShowOnScreen); v->setAttribute(Qt::WA_ShowWithoutActivating); v->setAttribute(Qt::WA_QuitOnClose, false); v->setWindowFlags(Qt::Tool | Qt::FramelessWindowHint | Qt::WindowDoesNotAcceptFocus);
    auto* p = new P_Quiet((QWebEngineProfile*)prof, v); p->setAudioMuted(true); QObject::connect(p, &QWebEnginePage::certificateError, p, [](QWebEngineCertificateError e) { e.rejectCertificate(); }); v->setPage(p); v->resize(1280, 900); v->show(); return reg(v);
}
E void p_accept(void* prof, const char* s, size_t n) { ((QWebEngineProfile*)prof)->setHttpAcceptLanguage(QString::fromUtf8(s, (qsizetype)n)); }
