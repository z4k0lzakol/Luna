// Wygenerowane przez gen.py – nie edytować.
#include "most.h"

/*@QAbstractSocket_waitForBytesWritten*/ E int q_QAbstractSocket_waitForBytesWritten(void*self) { return ((QAbstractSocket*)self)->waitForBytesWritten()?1:0; }
/*@QAbstractSocket_waitForConnected*/ E int q_QAbstractSocket_waitForConnected(void*self) { return ((QAbstractSocket*)self)->waitForConnected()?1:0; }
/*@QAbstractSocket_flush*/ E int q_QAbstractSocket_flush(void*self) { return ((QAbstractSocket*)self)->flush()?1:0; }
/*@QAbstractSocket_close*/ E void q_QAbstractSocket_close(void*self) { ((QAbstractSocket*)self)->close(); }
/*@QAbstractSocket_error*/ E long long q_QAbstractSocket_error(void*self) { return (long long)(((QAbstractSocket*)self)->error()); }
/*@QAbstractSocket_state*/ E long long q_QAbstractSocket_state(void*self) { return (long long)(((QAbstractSocket*)self)->state()); }
/*@QAbstractSocket_abort*/ E void q_QAbstractSocket_abort(void*self) { ((QAbstractSocket*)self)->abort(); }
/*@QAbstractSocket_isValid*/ E int q_QAbstractSocket_isValid(void*self) { return ((QAbstractSocket*)self)->isValid()?1:0; }
/*@QAbstractSocket_waitForBytesWritten_i*/ E int q_QAbstractSocket_waitForBytesWritten_i(void*self, long long a0) { return ((QAbstractSocket*)self)->waitForBytesWritten((int)a0)?1:0; }
/*@QAbstractSocket_waitForConnected_i*/ E int q_QAbstractSocket_waitForConnected_i(void*self, long long a0) { return ((QAbstractSocket*)self)->waitForConnected((int)a0)?1:0; }
/*@QAbstractSocket_new*/ E void* q_QAbstractSocket_new(long long a0, void*a1) { return reg(new QAbstractSocket(static_cast<QAbstractSocket::SocketType>(a0), (QObject*)a1)); }
/*@QAbstractSocket_connectToHost*/ E void q_QAbstractSocket_connectToHost(void*self, const char*a0, size_t n0, long long a1) { ((QAbstractSocket*)self)->connectToHost(QString::fromUtf8(a0,n0), (int)a1); }
/*@QAbstractSocket_connectToHost_s_i_OpenModeFlag*/ E void q_QAbstractSocket_connectToHost_s_i_OpenModeFlag(void*self, const char*a0, size_t n0, long long a1, long long a2) { ((QAbstractSocket*)self)->connectToHost(QString::fromUtf8(a0,n0), (int)a1, static_cast<QIODeviceBase::OpenModeFlag>(a2)); }
/*@QAbstractSocket_connectToHost_s_i_OpenModeFlag_NetworkLayerProtocol*/ E void q_QAbstractSocket_connectToHost_s_i_OpenModeFlag_NetworkLayerProtocol(void*self, const char*a0, size_t n0, long long a1, long long a2, long long a3) { ((QAbstractSocket*)self)->connectToHost(QString::fromUtf8(a0,n0), (int)a1, static_cast<QIODeviceBase::OpenModeFlag>(a2), static_cast<QAbstractSocket::NetworkLayerProtocol>(a3)); }
/*@QAbstractSocket_on_stateChanged*/ E void q_QAbstractSocket_on_stateChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QAbstractSocket*)self), (&QAbstractSocket::stateChanged), ctx, mk1<QAbstractSocket::SocketState>(d,f,r)); }
/*@QAbstractSocket_on_disconnected*/ E void q_QAbstractSocket_on_disconnected(void*self, void*ctx, void*d, CB f, DR r) { sig(((QAbstractSocket*)self), (&QAbstractSocket::disconnected), ctx, mk0(d,f,r)); }
/*@QAbstractSocket_on_connected*/ E void q_QAbstractSocket_on_connected(void*self, void*ctx, void*d, CB f, DR r) { sig(((QAbstractSocket*)self), (&QAbstractSocket::connected), ctx, mk0(d,f,r)); }
/*@QLocalServer_new*/ E void* q_QLocalServer_new() { return reg(new QLocalServer()); }
/*@QLocalServer_nextPendingConnection*/ E void* q_QLocalServer_nextPendingConnection(void*self) { return reg((QObject*)(((QLocalServer*)self)->nextPendingConnection())); }
/*@QLocalServer_errorString*/ E void* q_QLocalServer_errorString(void*self) { return new QString(((QLocalServer*)self)->errorString()); }
/*@QLocalServer_close*/ E void q_QLocalServer_close(void*self) { ((QLocalServer*)self)->close(); }
/*@QLocalServer_new_Object*/ E void* q_QLocalServer_new_Object(void*a0) { return reg(new QLocalServer((QObject*)a0)); }
/*@QLocalServer_removeServer*/ E int q_QLocalServer_removeServer(const char*a0, size_t n0) { return QLocalServer::removeServer(QString::fromUtf8(a0,n0))?1:0; }
/*@QLocalServer_listen*/ E int q_QLocalServer_listen(void*self, const char*a0, size_t n0) { return ((QLocalServer*)self)->listen(QString::fromUtf8(a0,n0))?1:0; }
/*@QLocalServer_on_newConnection*/ E void q_QLocalServer_on_newConnection(void*self, void*ctx, void*d, CB f, DR r) { sig(((QLocalServer*)self), (&QLocalServer::newConnection), ctx, mk0(d,f,r)); }
/*@QLocalSocket_new*/ E void* q_QLocalSocket_new() { return reg(new QLocalSocket()); }
/*@QLocalSocket_waitForConnected*/ E int q_QLocalSocket_waitForConnected(void*self) { return ((QLocalSocket*)self)->waitForConnected()?1:0; }
/*@QLocalSocket_waitForBytesWritten*/ E int q_QLocalSocket_waitForBytesWritten(void*self) { return ((QLocalSocket*)self)->waitForBytesWritten()?1:0; }
/*@QLocalSocket_state*/ E long long q_QLocalSocket_state(void*self) { return (long long)(((QLocalSocket*)self)->state()); }
/*@QLocalSocket_isValid*/ E int q_QLocalSocket_isValid(void*self) { return ((QLocalSocket*)self)->isValid()?1:0; }
/*@QLocalSocket_flush*/ E int q_QLocalSocket_flush(void*self) { return ((QLocalSocket*)self)->flush()?1:0; }
/*@QLocalSocket_error*/ E long long q_QLocalSocket_error(void*self) { return (long long)(((QLocalSocket*)self)->error()); }
/*@QLocalSocket_close*/ E void q_QLocalSocket_close(void*self) { ((QLocalSocket*)self)->close(); }
/*@QLocalSocket_abort*/ E void q_QLocalSocket_abort(void*self) { ((QLocalSocket*)self)->abort(); }
/*@QLocalSocket_open*/ E int q_QLocalSocket_open(void*self) { return ((QLocalSocket*)self)->open()?1:0; }
/*@QLocalSocket_disconnectFromServer*/ E void q_QLocalSocket_disconnectFromServer(void*self) { ((QLocalSocket*)self)->disconnectFromServer(); }
/*@QLocalSocket_connectToServer*/ E void q_QLocalSocket_connectToServer(void*self) { ((QLocalSocket*)self)->connectToServer(); }
/*@QLocalSocket_new_Object*/ E void* q_QLocalSocket_new_Object(void*a0) { return reg(new QLocalSocket((QObject*)a0)); }
/*@QLocalSocket_waitForConnected_i*/ E int q_QLocalSocket_waitForConnected_i(void*self, long long a0) { return ((QLocalSocket*)self)->waitForConnected((int)a0)?1:0; }
/*@QLocalSocket_waitForBytesWritten_i*/ E int q_QLocalSocket_waitForBytesWritten_i(void*self, long long a0) { return ((QLocalSocket*)self)->waitForBytesWritten((int)a0)?1:0; }
/*@QLocalSocket_open_OpenModeFlag*/ E int q_QLocalSocket_open_OpenModeFlag(void*self, long long a0) { return ((QLocalSocket*)self)->open(static_cast<QIODeviceBase::OpenModeFlag>(a0))?1:0; }
/*@QLocalSocket_connectToServer_s*/ E void q_QLocalSocket_connectToServer_s(void*self, const char*a0, size_t n0) { ((QLocalSocket*)self)->connectToServer(QString::fromUtf8(a0,n0)); }
/*@QLocalSocket_connectToServer_OpenModeFlag*/ E void q_QLocalSocket_connectToServer_OpenModeFlag(void*self, long long a0) { ((QLocalSocket*)self)->connectToServer(static_cast<QIODeviceBase::OpenModeFlag>(a0)); }
/*@QLocalSocket_connectToServer_s_OpenModeFlag*/ E void q_QLocalSocket_connectToServer_s_OpenModeFlag(void*self, const char*a0, size_t n0, long long a1) { ((QLocalSocket*)self)->connectToServer(QString::fromUtf8(a0,n0), static_cast<QIODeviceBase::OpenModeFlag>(a1)); }
/*@QLocalSocket_on_stateChanged*/ E void q_QLocalSocket_on_stateChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QLocalSocket*)self), (&QLocalSocket::stateChanged), ctx, mk1<QLocalSocket::LocalSocketState>(d,f,r)); }
/*@QLocalSocket_on_disconnected*/ E void q_QLocalSocket_on_disconnected(void*self, void*ctx, void*d, CB f, DR r) { sig(((QLocalSocket*)self), (&QLocalSocket::disconnected), ctx, mk0(d,f,r)); }
/*@QLocalSocket_on_connected*/ E void q_QLocalSocket_on_connected(void*self, void*ctx, void*d, CB f, DR r) { sig(((QLocalSocket*)self), (&QLocalSocket::connected), ctx, mk0(d,f,r)); }
/*@QNetworkAccessManager_new*/ E void* q_QNetworkAccessManager_new() { return reg(new QNetworkAccessManager()); }
/*@QNetworkAccessManager_setTransferTimeout*/ E void q_QNetworkAccessManager_setTransferTimeout(void*self) { ((QNetworkAccessManager*)self)->setTransferTimeout(); }
/*@QNetworkAccessManager_new_Object*/ E void* q_QNetworkAccessManager_new_Object(void*a0) { return reg(new QNetworkAccessManager((QObject*)a0)); }
/*@QNetworkAccessManager_setTransferTimeout_i*/ E void q_QNetworkAccessManager_setTransferTimeout_i(void*self, long long a0) { ((QNetworkAccessManager*)self)->setTransferTimeout((int)a0); }
/*@QNetworkAccessManager_connectToHost*/ E void q_QNetworkAccessManager_connectToHost(void*self, const char*a0, size_t n0) { ((QNetworkAccessManager*)self)->connectToHost(QString::fromUtf8(a0,n0)); }
/*@QNetworkAccessManager_get*/ E void* q_QNetworkAccessManager_get(void*self, void*a0) { return reg((QObject*)(((QNetworkAccessManager*)self)->get(*(QNetworkRequest*)a0))); }
/*@QNetworkAccessManager_head*/ E void* q_QNetworkAccessManager_head(void*self, void*a0) { return reg((QObject*)(((QNetworkAccessManager*)self)->head(*(QNetworkRequest*)a0))); }
/*@QNetworkAccessManager_connectToHost_s_i*/ E void q_QNetworkAccessManager_connectToHost_s_i(void*self, const char*a0, size_t n0, long long a1) { ((QNetworkAccessManager*)self)->connectToHost(QString::fromUtf8(a0,n0), (int)a1); }
/*@QNetworkAccessManager_put*/ E void* q_QNetworkAccessManager_put(void*self, void*a0, void*a1) { return reg((QObject*)(((QNetworkAccessManager*)self)->put(*(QNetworkRequest*)a0, (QIODevice*)a1))); }
/*@QNetworkAccessManager_put_NetworkRequest_y*/ E void* q_QNetworkAccessManager_put_NetworkRequest_y(void*self, void*a0, const char*a1, size_t n1) { return reg((QObject*)(((QNetworkAccessManager*)self)->put(*(QNetworkRequest*)a0, QByteArray(a1,n1)))); }
/*@QNetworkAccessManager_post*/ E void* q_QNetworkAccessManager_post(void*self, void*a0, void*a1) { return reg((QObject*)(((QNetworkAccessManager*)self)->post(*(QNetworkRequest*)a0, (QIODevice*)a1))); }
/*@QNetworkAccessManager_post_NetworkRequest_y*/ E void* q_QNetworkAccessManager_post_NetworkRequest_y(void*self, void*a0, const char*a1, size_t n1) { return reg((QObject*)(((QNetworkAccessManager*)self)->post(*(QNetworkRequest*)a0, QByteArray(a1,n1)))); }
/*@QNetworkAccessManager_get_NetworkRequest_y*/ E void* q_QNetworkAccessManager_get_NetworkRequest_y(void*self, void*a0, const char*a1, size_t n1) { return reg((QObject*)(((QNetworkAccessManager*)self)->get(*(QNetworkRequest*)a0, QByteArray(a1,n1)))); }
/*@QNetworkAccessManager_get_NetworkRequest_IODevice*/ E void* q_QNetworkAccessManager_get_NetworkRequest_IODevice(void*self, void*a0, void*a1) { return reg((QObject*)(((QNetworkAccessManager*)self)->get(*(QNetworkRequest*)a0, (QIODevice*)a1))); }
/*@QNetworkAccessManager_on_finished*/ E void q_QNetworkAccessManager_on_finished(void*self, void*ctx, void*d, CB f, DR r) { sig(((QNetworkAccessManager*)self), (&QNetworkAccessManager::finished), ctx, mk1<QNetworkReply*>(d,f,r)); }
/*@QNetworkReply_url*/ E void* q_QNetworkReply_url(void*self) { return new QUrl(((QNetworkReply*)self)->url()); }
/*@QNetworkReply_error*/ E long long q_QNetworkReply_error(void*self) { return (long long)(((QNetworkReply*)self)->error()); }
/*@QNetworkReply_request*/ E void* q_QNetworkReply_request(void*self) { return new QNetworkRequest(((QNetworkReply*)self)->request()); }
/*@QNetworkReply_close*/ E void q_QNetworkReply_close(void*self) { ((QNetworkReply*)self)->close(); }
/*@QNetworkReply_abort*/ E void q_QNetworkReply_abort(void*self) { ((QNetworkReply*)self)->abort(); }
/*@QNetworkReply_attribute*/ E void* q_QNetworkReply_attribute(void*self, long long a0) { return new QString(tojson(((QNetworkReply*)self)->attribute(static_cast<QNetworkRequest::Attribute>(a0)))); }
/*@QNetworkReply_header*/ E void* q_QNetworkReply_header(void*self, long long a0) { return new QString(tojson(((QNetworkReply*)self)->header(static_cast<QNetworkRequest::KnownHeaders>(a0)))); }
/*@QNetworkReply_on_finished*/ E void q_QNetworkReply_on_finished(void*self, void*ctx, void*d, CB f, DR r) { sig(((QNetworkReply*)self), qOverload<>(&QNetworkReply::finished), ctx, mk0(d,f,r)); }
/*@QNetworkReply_on_metaDataChanged*/ E void q_QNetworkReply_on_metaDataChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QNetworkReply*)self), qOverload<>(&QNetworkReply::metaDataChanged), ctx, mk0(d,f,r)); }
/*@QNetworkRequest_new*/ E void* q_QNetworkRequest_new() { return new QNetworkRequest(); }
/*@QNetworkRequest_setTransferTimeout*/ E void q_QNetworkRequest_setTransferTimeout(void*self) { ((QNetworkRequest*)self)->setTransferTimeout(); }
/*@QNetworkRequest_url*/ E void* q_QNetworkRequest_url(void*self) { return new QUrl(((QNetworkRequest*)self)->url()); }
/*@QNetworkRequest_new_Url*/ E void* q_QNetworkRequest_new_Url(void*a0) { return new QNetworkRequest(*(QUrl*)a0); }
/*@QNetworkRequest_new_NetworkRequest*/ E void* q_QNetworkRequest_new_NetworkRequest(void*a0) { return new QNetworkRequest(*(QNetworkRequest*)a0); }
/*@QNetworkRequest_setTransferTimeout_i*/ E void q_QNetworkRequest_setTransferTimeout_i(void*self, long long a0) { ((QNetworkRequest*)self)->setTransferTimeout((int)a0); }
/*@QNetworkRequest_swap*/ E void q_QNetworkRequest_swap(void*self, void*a0) { ((QNetworkRequest*)self)->swap(*(QNetworkRequest*)a0); }
/*@QNetworkRequest_attribute*/ E void* q_QNetworkRequest_attribute(void*self, long long a0) { return new QString(tojson(((QNetworkRequest*)self)->attribute(static_cast<QNetworkRequest::Attribute>(a0)))); }
/*@QNetworkRequest_header*/ E void* q_QNetworkRequest_header(void*self, long long a0) { return new QString(tojson(((QNetworkRequest*)self)->header(static_cast<QNetworkRequest::KnownHeaders>(a0)))); }
/*@QNetworkRequest_setUrl*/ E void q_QNetworkRequest_setUrl(void*self, void*a0) { ((QNetworkRequest*)self)->setUrl(*(QUrl*)a0); }
/*@QNetworkRequest_setAttribute*/ E void q_QNetworkRequest_setAttribute(void*self, long long a0, const char*a1, size_t n1) { ((QNetworkRequest*)self)->setAttribute(static_cast<QNetworkRequest::Attribute>(a0), fromjson(a1,n1)); }
/*@QNetworkRequest_attribute_Attribute_v*/ E void* q_QNetworkRequest_attribute_Attribute_v(void*self, long long a0, const char*a1, size_t n1) { return new QString(tojson(((QNetworkRequest*)self)->attribute(static_cast<QNetworkRequest::Attribute>(a0), fromjson(a1,n1)))); }
/*@QNetworkRequest_setRawHeader*/ E void q_QNetworkRequest_setRawHeader(void*self, const char*a0, size_t n0, const char*a1, size_t n1) { ((QNetworkRequest*)self)->setRawHeader(QByteArray(a0,n0), QByteArray(a1,n1)); }
/*@QNetworkRequest_setHeader*/ E void q_QNetworkRequest_setHeader(void*self, long long a0, const char*a1, size_t n1) { ((QNetworkRequest*)self)->setHeader(static_cast<QNetworkRequest::KnownHeaders>(a0), fromjson(a1,n1)); }
/*@QNetworkRequest_clone*/ E void* q_QNetworkRequest_clone(void*p) { return new QNetworkRequest(*(QNetworkRequest*)p); }
/*@QNetworkRequest_drop*/ E void q_QNetworkRequest_drop(void*p) { delete (QNetworkRequest*)p; }
/*@QTcpSocket_new*/ E void* q_QTcpSocket_new() { return reg(new QTcpSocket()); }
/*@QTcpSocket_new_Object*/ E void* q_QTcpSocket_new_Object(void*a0) { return reg(new QTcpSocket((QObject*)a0)); }
