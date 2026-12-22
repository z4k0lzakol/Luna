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
