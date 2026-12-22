// Funkcje Qt potrzebne blokadzie reklam, których nie ma w rust/qt: schemat adresów, przechwytywanie zapytań, pobieranie list i podproces kompilatora.
#include "most.h"

E int ab_scheme_register(const char* name) {
    if (QCoreApplication::instance()) return 0;
    QWebEngineUrlScheme s(name); s.setSyntax(QWebEngineUrlScheme::Syntax::Host); using S = QWebEngineUrlScheme;
    s.setFlags(S::SecureScheme | S::ContentSecurityPolicyIgnored | S::CorsEnabled | S::FetchApiAllowed); S::registerScheme(s); return 1;
}
E void* ab_url_encoded(void* u) { return new QByteArray(((QUrl*)u)->toEncoded()); }

struct Txt { const char* d; size_t n; Txt(const QByteArray& b) : d(b.constData()), n(b.size()) {} };
// ---- przechwytywanie zapytań: `rt` w numeracji netfilter::RT; host już w punycode
struct Info { QWebEngineUrlRequestInfo* info; Txt url, scheme, host, fp, initiator, method; int rt, worker; };
typedef QWebEngineUrlRequestInfo QI;
static int rt(QI::ResourceType t) {
    switch ((int)t) {
        case QI::ResourceTypeMainFrame: return 1; case QI::ResourceTypeSubFrame: return 2; case QI::ResourceTypeStylesheet: return 3;
        case QI::ResourceTypeScript: case QI::ResourceTypeWorker: case QI::ResourceTypeSharedWorker: case QI::ResourceTypeServiceWorker: return 4;
        case QI::ResourceTypeImage: case QI::ResourceTypeFavicon: return 5; case QI::ResourceTypeFontResource: return 6; case QI::ResourceTypeObject: case QI::ResourceTypePluginResource: return 7;
        case QI::ResourceTypeMedia: return 8; case QI::ResourceTypeXhr: case QI::ResourceTypeJson: return 9; case QI::ResourceTypePing: return 10; case QI::ResourceTypeWebSocket: return 11; default: return 12;
    }
}
struct Interceptor : QWebEngineUrlRequestInterceptor {
    Held h; CB f; Interceptor(QObject* p, void* d, CB c, DR r) : QWebEngineUrlRequestInterceptor(p), h(d, r), f(c) {}
    void interceptRequest(QI& i) override {
        QUrl u = i.requestUrl(); auto t = i.resourceType(); auto host = [](const QUrl& x) { return x.host(QUrl::EncodeUnicode).toUtf8(); };
        QByteArray url = u.toEncoded(), s = u.scheme().toUtf8(), h1 = host(u), h2 = host(i.firstPartyUrl()), in = i.initiator().scheme().toUtf8(), m = i.requestMethod();
        Info x{&i, url, s, h1, h2, in, m, rt(t), t == QI::ResourceTypeWorker || t == QI::ResourceTypeSharedWorker || t == QI::ResourceTypeServiceWorker};
        u64 a[] = {(u64)&x}; f(h.d, a, 1);
    }
};
E void* ab_intercept(void* profile, void* d, CB f, DR r) { auto* p = (QWebEngineProfile*)profile; auto* i = new Interceptor(p, d, f, r); p->setUrlRequestInterceptor(i); return i; }
E void ab_block(void* i) { ((QI*)i)->block(true); }
E void ab_redirect(void* i, const char* s, size_t n) { ((QI*)i)->redirect(QUrl::fromEncoded(QByteArray(s, n))); }

// ---- zasoby zastępcze pod własnym schematem
struct Job { QWebEngineUrlRequestJob* job; Txt host, path, query, method; };
struct Handler : QWebEngineUrlSchemeHandler {
    Held h; CB f; Handler(QObject* p, void* d, CB c, DR r) : QWebEngineUrlSchemeHandler(p), h(d, r), f(c) {}
    void requestStarted(QWebEngineUrlRequestJob* j) override {
        QUrl u = j->requestUrl(); QByteArray h1 = u.host().toUtf8(), p = u.path(QUrl::FullyEncoded).toUtf8(), q = u.query(QUrl::FullyEncoded).toUtf8(), m = j->requestMethod();
        Job x{j, h1, p, q, m}; u64 a[] = {(u64)&x}; f(h.d, a, 1);
    }
};
E void* ab_handler(void* parent, void* d, CB f, DR r) { return new Handler((QObject*)parent, d, f, r); }
E void ab_install(void* profile, const char* scheme, void* h) { ((QWebEngineProfile*)profile)->installUrlSchemeHandler(scheme, (Handler*)h); }
E void ab_fail(void* j, int missing) { ((QWebEngineUrlRequestJob*)j)->fail(missing ? QWebEngineUrlRequestJob::UrlNotFound : QWebEngineUrlRequestJob::RequestFailed); }
E void ab_reply(void* job, const char* mime, size_t mn, const char* d, size_t n) {
    auto* j = (QWebEngineUrlRequestJob*)job; j->setAdditionalResponseHeaders({{"Access-Control-Allow-Origin", "*"}});
    auto* b = new QBuffer(j); b->setData(QByteArray(d, n)); b->open(QIODevice::ReadOnly); j->reply(QByteArray(mime, mn), b);
}

// ---- pobieranie: f(status, czy https, czy bez błędu, treść, ETag, Last-Modified)
E void ab_fetch(void* nam, const char* url, const char* etag, const char* lm, long long cap, void* d, CB f, DR r) {
    QNetworkRequest q{QUrl(QString::fromUtf8(url))}; q.setAttribute(QNetworkRequest::RedirectPolicyAttribute, QNetworkRequest::NoLessSafeRedirectPolicy);
    q.setHeader(QNetworkRequest::UserAgentHeader, "Mozilla/5.0"); q.setTransferTimeout(60000);
    if (*etag) q.setRawHeader("If-None-Match", etag); if (*lm) q.setRawHeader("If-Modified-Since", lm);
    auto* p = ((QNetworkAccessManager*)nam)->get(q); auto h = std::make_shared<Held>(d, r);
    QObject::connect(p, &QNetworkReply::downloadProgress, p, [p, cap](qint64 a, qint64 b) { if (a > cap || b > cap) p->abort(); });
    QObject::connect(p, &QNetworkReply::finished, p, [p, h, f] {
        QByteArray b = p->readAll(), e = p->rawHeader("ETag"), l = p->rawHeader("Last-Modified"); Txt t[] = {b, e, l};
        u64 a[] = {(u64)p->attribute(QNetworkRequest::HttpStatusCodeAttribute).toInt(), (u64)(p->url().scheme().toLower() == "https"), (u64)(p->error() == QNetworkReply::NoError), (u64)t}; f(h->d, a, 4); p->deleteLater();
    });
}
// ---- podproces bez okna konsoli: f(kod albo -1, wyjście)
E void* ab_process(void* parent, const char* prog, const char* args, size_t n, int timeout, void* d, CB f, DR r) {
    auto* p = new QProcess((QObject*)parent); auto h = std::make_shared<Held>(d, r); p->setProcessChannelMode(QProcess::MergedChannels);
#ifdef Q_OS_WIN
    p->setCreateProcessArgumentsModifier([](QProcess::CreateProcessArguments* a) { a->flags |= 0x08000000; });
#endif
    auto end = [p, h, f](long long code) { QByteArray b = p->readAll(); Txt t(b); u64 a[] = {(u64)code, (u64)&t}; f(h->d, a, 2); p->deleteLater(); };
    auto* k = new QTimer(p); k->setSingleShot(true); QObject::connect(k, &QTimer::timeout, p, &QProcess::kill); k->start(timeout);
    QObject::connect(p, &QProcess::finished, p, [end](int c, QProcess::ExitStatus) { end(c); });
    QObject::connect(p, &QProcess::errorOccurred, p, [end](QProcess::ProcessError e) { if (e == QProcess::FailedToStart) end(-1); }, Qt::QueuedConnection);
    p->start(QString::fromUtf8(prog), unlist(args, n)); return p;
}
E long long ab_script_world(void* s) { return ((QWebEngineScript*)s)->worldId(); }
