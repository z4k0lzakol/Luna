// Funkcje Qt pominięte przez generator: zapis do gniazda, uruchomienie osobnego procesu, folder pulpitu, uchwyt okna.
#include <QtCore/QIODevice>
#include <QtCore/QProcess>
#include <QtCore/QStandardPaths>
#include <QtWidgets/QWidget>
extern "C" long long lb_write(void* d, const char* s, size_t n) { return static_cast<QIODevice*>(static_cast<QObject*>(d))->write(s, (qint64)n); }
// argumenty rozdzielone znakiem zera; argc = ich liczba (pusta lista to nie to samo co jeden pusty argument)
extern "C" int lb_start_detached(const char* prog, size_t pn, const char* args, size_t an, int argc) {
    return QProcess::startDetached(QString::fromUtf8(prog, pn), argc ? QString::fromUtf8(args, an).split(QChar(0)) : QStringList());
}
extern "C" size_t lb_desktop(char* out, size_t cap) {
    const QByteArray b = QStandardPaths::writableLocation(QStandardPaths::DesktopLocation).toUtf8();
    if ((size_t)b.size() > cap) return 0;
    memcpy(out, b.constData(), b.size()); return b.size();
}
extern "C" long long lb_win_id(void* w) { return (long long)static_cast<QWidget*>(static_cast<QObject*>(w))->winId(); }
// Położenie urządzenia i języki systemu.
#include "most.h"
#include <QtCore/QPermissions>
#include <QtPositioning/QGeoPositionInfoSource>
extern "C" size_t lb_languages(char* out, size_t cap) {
    QStringList v; for (const auto& x : QLocale::system().uiLanguages()) if (x.count('-') < 2 && x.section('-', 1).size() != 4) v << x;   // bez pisma: „pl-Latn”, „zh-Hant-TW”
    const QByteArray b = v.join(',').toUtf8(); if ((size_t)b.size() > cap) return 0; memcpy(out, b.constData(), b.size()); return b.size();
}
// f(1, szerokość, długość) – jest; f(2) – brak zgody; f(0) – nie udało się ustalić
extern "C" void lb_locate(void* d, CB f, DR r) {
    auto h = std::make_shared<Held>(d, r); auto end = [h, f](u64 s, double la, double lo) { u64 a[]{s, enc(la), enc(lo)}; f(h->d, a, 3); };
    auto go = [end] {
        auto* s = QGeoPositionInfoSource::createDefaultSource(qApp); if (!s) return end(0, 0, 0);
        QObject::connect(s, &QGeoPositionInfoSource::positionUpdated, s, [s, end](const QGeoPositionInfo& i) { if (!i.coordinate().isValid()) return; const auto c = i.coordinate(); s->disconnect(); s->deleteLater(); end(1, c.latitude(), c.longitude()); });
        QObject::connect(s, &QGeoPositionInfoSource::errorOccurred, s, [s, end](QGeoPositionInfoSource::Error e) { if (e == QGeoPositionInfoSource::NoError) return; s->disconnect(); s->deleteLater(); end(e == QGeoPositionInfoSource::AccessError ? 2 : 0, 0, 0); });
        s->setPreferredPositioningMethods(QGeoPositionInfoSource::AllPositioningMethods); s->requestUpdate(20000);
    };
#if QT_CONFIG(permissions)
    QLocationPermission p; p.setAccuracy(QLocationPermission::Approximate);
    qApp->requestPermission(p, qApp, [go, end](const QPermission& x) { if (x.status() == Qt::PermissionStatus::Granted) go(); else end(2, 0, 0); });
#else
    go();
#endif
}
