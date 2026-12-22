// Wygenerowane przez gen.py – nie edytować.
#include "most.h"
class L_QWebEnginePage : public QWebEnginePage { public: using QWebEnginePage::QWebEnginePage; Hooks h;
/*@QWebEnginePage_v_acceptNavigationRequest*/ bool acceptNavigationRequest(const QUrl &a0, QWebEnginePage::NavigationType a1, bool a2) override { if(auto k=h.get(1)) { unsigned long long a[]={enc(a0), enc(a1), enc(a2)}; auto r=k->call(a,3); (void)r; return r!=0;  } return QWebEnginePage::acceptNavigationRequest(a0, a1, a2); }
/*@QWebEnginePage_v_acceptNavigationRequest*/ int b_acceptNavigationRequest(void*a0, long long a1, int a2) { return QWebEnginePage::acceptNavigationRequest(*(QUrl*)a0, static_cast<QWebEnginePage::NavigationType>(a1), (a2!=0))?1:0; }
/*@QWebEnginePage_v_javaScriptConsoleMessage*/ void javaScriptConsoleMessage(QWebEnginePage::JavaScriptConsoleMessageLevel a0, const QString &a1, int a2, const QString &a3) override { if(auto k=h.get(2)) { unsigned long long a[]={enc(a0), enc(a1), enc(a2), enc(a3)}; auto r=k->call(a,4); (void)r;  return; } QWebEnginePage::javaScriptConsoleMessage(a0, a1, a2, a3); }
/*@QWebEnginePage_v_javaScriptConsoleMessage*/ void b_javaScriptConsoleMessage(long long a0, const char*a1, size_t n1, long long a2, const char*a3, size_t n3) { QWebEnginePage::javaScriptConsoleMessage(static_cast<QWebEnginePage::JavaScriptConsoleMessageLevel>(a0), QString::fromUtf8(a1,n1), (int)a2, QString::fromUtf8(a3,n3)); }
/*@QWebEnginePage_v_createWindow*/ QWebEnginePage* createWindow(QWebEnginePage::WebWindowType a0) override { if(auto k=h.get(7)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r; return (QWebEnginePage*)r;  } return QWebEnginePage::createWindow(a0); }
/*@QWebEnginePage_v_createWindow*/ void* b_createWindow(long long a0) { return reg((QObject*)(QWebEnginePage::createWindow(static_cast<QWebEnginePage::WebWindowType>(a0)))); }
/*@QWebEnginePage_v_event*/ bool event(QEvent *a0) override { if(auto k=h.get(25)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r; return r!=0;  } return QWebEnginePage::event(a0); }
/*@QWebEnginePage_v_event*/ int b_event(void*a0) { return QWebEnginePage::event((QEvent*)a0)?1:0; }
/*@QWebEnginePage_v_eventFilter*/ bool eventFilter(QObject *a0, QEvent *a1) override { if(auto k=h.get(0)) { unsigned long long a[]={enc(a0), enc(a1)}; auto r=k->call(a,2); (void)r; return r!=0;  } return QWebEnginePage::eventFilter(a0, a1); }
/*@QWebEnginePage_v_eventFilter*/ int b_eventFilter(void*a0, void*a1) { return QWebEnginePage::eventFilter((QObject*)a0, (QEvent*)a1)?1:0; }
};
/*@QWebEngineCertificateError_new*/ E void* q_QWebEngineCertificateError_new() { return new QWebEngineCertificateError(); }
/*@QWebEngineCertificateError_type*/ E long long q_QWebEngineCertificateError_type(void*self) { return (long long)(((QWebEngineCertificateError*)self)->type()); }
/*@QWebEngineCertificateError_url*/ E void* q_QWebEngineCertificateError_url(void*self) { return new QUrl(((QWebEngineCertificateError*)self)->url()); }
/*@QWebEngineCertificateError_new_WebEngineCertificateError*/ E void* q_QWebEngineCertificateError_new_WebEngineCertificateError(void*a0) { return new QWebEngineCertificateError(*(QWebEngineCertificateError*)a0); }
/*@QWebEngineCertificateError_clone*/ E void* q_QWebEngineCertificateError_clone(void*p) { return new QWebEngineCertificateError(*(QWebEngineCertificateError*)p); }
/*@QWebEngineCertificateError_drop*/ E void q_QWebEngineCertificateError_drop(void*p) { delete (QWebEngineCertificateError*)p; }
/*@QWebEngineCookieStore_deleteAllCookies*/ E void q_QWebEngineCookieStore_deleteAllCookies(void*self) { ((QWebEngineCookieStore*)self)->deleteAllCookies(); }
/*@QWebEngineDesktopMediaRequest_cancel*/ E void q_QWebEngineDesktopMediaRequest_cancel(void*self) { ((QWebEngineDesktopMediaRequest*)self)->cancel(); }
/*@QWebEngineDesktopMediaRequest_selectWindow*/ E void q_QWebEngineDesktopMediaRequest_selectWindow(void*self, void*a0) { ((QWebEngineDesktopMediaRequest*)self)->selectWindow(*(QModelIndex*)a0); }
/*@QWebEngineDesktopMediaRequest_selectScreen*/ E void q_QWebEngineDesktopMediaRequest_selectScreen(void*self, void*a0) { ((QWebEngineDesktopMediaRequest*)self)->selectScreen(*(QModelIndex*)a0); }
/*@QWebEngineDesktopMediaRequest_delete*/ E void q_QWebEngineDesktopMediaRequest_delete(void*p) { delete (QWebEngineDesktopMediaRequest*)p; }
/*@QWebEngineDownloadRequest_downloadFileName*/ E void* q_QWebEngineDownloadRequest_downloadFileName(void*self) { return new QString(((QWebEngineDownloadRequest*)self)->downloadFileName()); }
/*@QWebEngineDownloadRequest_downloadDirectory*/ E void* q_QWebEngineDownloadRequest_downloadDirectory(void*self) { return new QString(((QWebEngineDownloadRequest*)self)->downloadDirectory()); }
/*@QWebEngineDownloadRequest_page*/ E void* q_QWebEngineDownloadRequest_page(void*self) { return reg((QObject*)(((QWebEngineDownloadRequest*)self)->page())); }
/*@QWebEngineDownloadRequest_isSavePageDownload*/ E int q_QWebEngineDownloadRequest_isSavePageDownload(void*self) { return ((QWebEngineDownloadRequest*)self)->isSavePageDownload()?1:0; }
/*@QWebEngineDownloadRequest_pause*/ E void q_QWebEngineDownloadRequest_pause(void*self) { ((QWebEngineDownloadRequest*)self)->pause(); }
/*@QWebEngineDownloadRequest_cancel*/ E void q_QWebEngineDownloadRequest_cancel(void*self) { ((QWebEngineDownloadRequest*)self)->cancel(); }
/*@QWebEngineDownloadRequest_accept*/ E void q_QWebEngineDownloadRequest_accept(void*self) { ((QWebEngineDownloadRequest*)self)->accept(); }
/*@QWebEngineDownloadRequest_url*/ E void* q_QWebEngineDownloadRequest_url(void*self) { return new QUrl(((QWebEngineDownloadRequest*)self)->url()); }
/*@QWebEngineDownloadRequest_receivedBytes*/ E long long q_QWebEngineDownloadRequest_receivedBytes(void*self) { return (long long)(((QWebEngineDownloadRequest*)self)->receivedBytes()); }
/*@QWebEngineDownloadRequest_totalBytes*/ E long long q_QWebEngineDownloadRequest_totalBytes(void*self) { return (long long)(((QWebEngineDownloadRequest*)self)->totalBytes()); }
/*@QWebEngineDownloadRequest_state*/ E long long q_QWebEngineDownloadRequest_state(void*self) { return (long long)(((QWebEngineDownloadRequest*)self)->state()); }
/*@QWebEngineDownloadRequest_id*/ E long long q_QWebEngineDownloadRequest_id(void*self) { return (long long)(((QWebEngineDownloadRequest*)self)->id()); }
/*@QWebEngineDownloadRequest_setDownloadFileName*/ E void q_QWebEngineDownloadRequest_setDownloadFileName(void*self, const char*a0, size_t n0) { ((QWebEngineDownloadRequest*)self)->setDownloadFileName(QString::fromUtf8(a0,n0)); }
/*@QWebEngineDownloadRequest_setDownloadDirectory*/ E void q_QWebEngineDownloadRequest_setDownloadDirectory(void*self, const char*a0, size_t n0) { ((QWebEngineDownloadRequest*)self)->setDownloadDirectory(QString::fromUtf8(a0,n0)); }
/*@QWebEngineDownloadRequest_on_receivedBytesChanged*/ E void q_QWebEngineDownloadRequest_on_receivedBytesChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QWebEngineDownloadRequest*)self), (&QWebEngineDownloadRequest::receivedBytesChanged), ctx, mk0(d,f,r)); }
/*@QWebEngineDownloadRequest_on_stateChanged*/ E void q_QWebEngineDownloadRequest_on_stateChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QWebEngineDownloadRequest*)self), (&QWebEngineDownloadRequest::stateChanged), ctx, mk1<QWebEngineDownloadRequest::DownloadState>(d,f,r)); }
/*@QWebEngineFindTextResult_new*/ E void* q_QWebEngineFindTextResult_new() { return new QWebEngineFindTextResult(); }
/*@QWebEngineFindTextResult_activeMatch*/ E long long q_QWebEngineFindTextResult_activeMatch(void*self) { return (long long)(((QWebEngineFindTextResult*)self)->activeMatch()); }
/*@QWebEngineFindTextResult_numberOfMatches*/ E long long q_QWebEngineFindTextResult_numberOfMatches(void*self) { return (long long)(((QWebEngineFindTextResult*)self)->numberOfMatches()); }
/*@QWebEngineFindTextResult_new_WebEngineFindTextResult*/ E void* q_QWebEngineFindTextResult_new_WebEngineFindTextResult(void*a0) { return new QWebEngineFindTextResult(*(QWebEngineFindTextResult*)a0); }
/*@QWebEngineFindTextResult_clone*/ E void* q_QWebEngineFindTextResult_clone(void*p) { return new QWebEngineFindTextResult(*(QWebEngineFindTextResult*)p); }
/*@QWebEngineFindTextResult_drop*/ E void q_QWebEngineFindTextResult_drop(void*p) { delete (QWebEngineFindTextResult*)p; }
/*@QWebEngineFrame_url*/ E void* q_QWebEngineFrame_url(void*self) { return new QUrl(((QWebEngineFrame*)self)->url()); }
/*@QWebEngineFrame_name*/ E void* q_QWebEngineFrame_name(void*self) { return new QString(((QWebEngineFrame*)self)->name()); }
/*@QWebEngineFrame_isValid*/ E int q_QWebEngineFrame_isValid(void*self) { return ((QWebEngineFrame*)self)->isValid()?1:0; }
/*@QWebEngineFrame_printToPdf*/ E void q_QWebEngineFrame_printToPdf(void*self, const char*a0, size_t n0) { ((QWebEngineFrame*)self)->printToPdf(QString::fromUtf8(a0,n0)); }
/*@QWebEngineFrame_printToPdf_cb*/ E void q_QWebEngineFrame_printToPdf_cb(void*self, void*a0, CB f0, DR d0) { ((QWebEngineFrame*)self)->printToPdf(mk1<const QByteArray&>(a0,f0,d0)); }
/*@QWebEngineFrame_runJavaScript*/ E void q_QWebEngineFrame_runJavaScript(void*self, const char*a0, size_t n0) { ((QWebEngineFrame*)self)->runJavaScript(QString::fromUtf8(a0,n0)); }
/*@QWebEngineFrame_runJavaScript_s_i*/ E void q_QWebEngineFrame_runJavaScript_s_i(void*self, const char*a0, size_t n0, long long a1) { ((QWebEngineFrame*)self)->runJavaScript(QString::fromUtf8(a0,n0), (int)a1); }
/*@QWebEngineFrame_runJavaScript_s_cb*/ E void q_QWebEngineFrame_runJavaScript_s_cb(void*self, const char*a0, size_t n0, void*a1, CB f1, DR d1) { ((QWebEngineFrame*)self)->runJavaScript(QString::fromUtf8(a0,n0), mk1<const QVariant&>(a1,f1,d1)); }
/*@QWebEngineFrame_runJavaScript_s_i_cb*/ E void q_QWebEngineFrame_runJavaScript_s_i_cb(void*self, const char*a0, size_t n0, long long a1, void*a2, CB f2, DR d2) { ((QWebEngineFrame*)self)->runJavaScript(QString::fromUtf8(a0,n0), (int)a1, mk1<const QVariant&>(a2,f2,d2)); }
/*@QWebEngineFrame_clone*/ E void* q_QWebEngineFrame_clone(void*p) { return new QWebEngineFrame(*(QWebEngineFrame*)p); }
/*@QWebEngineFrame_drop*/ E void q_QWebEngineFrame_drop(void*p) { delete (QWebEngineFrame*)p; }
/*@QWebEngineFullScreenRequest_new*/ E void* q_QWebEngineFullScreenRequest_new() { return new QWebEngineFullScreenRequest(); }
/*@QWebEngineFullScreenRequest_origin*/ E void* q_QWebEngineFullScreenRequest_origin(void*self) { return new QUrl(((QWebEngineFullScreenRequest*)self)->origin()); }
/*@QWebEngineFullScreenRequest_toggleOn*/ E int q_QWebEngineFullScreenRequest_toggleOn(void*self) { return ((QWebEngineFullScreenRequest*)self)->toggleOn()?1:0; }
/*@QWebEngineFullScreenRequest_accept*/ E void q_QWebEngineFullScreenRequest_accept(void*self) { ((QWebEngineFullScreenRequest*)self)->accept(); }
/*@QWebEngineFullScreenRequest_reject*/ E void q_QWebEngineFullScreenRequest_reject(void*self) { ((QWebEngineFullScreenRequest*)self)->reject(); }
/*@QWebEngineFullScreenRequest_new_WebEngineFullScreenRequest*/ E void* q_QWebEngineFullScreenRequest_new_WebEngineFullScreenRequest(void*a0) { return new QWebEngineFullScreenRequest(*(QWebEngineFullScreenRequest*)a0); }
/*@QWebEngineFullScreenRequest_clone*/ E void* q_QWebEngineFullScreenRequest_clone(void*p) { return new QWebEngineFullScreenRequest(*(QWebEngineFullScreenRequest*)p); }
/*@QWebEngineFullScreenRequest_drop*/ E void q_QWebEngineFullScreenRequest_drop(void*p) { delete (QWebEngineFullScreenRequest*)p; }
/*@QWebEngineHistoryItem_isValid*/ E int q_QWebEngineHistoryItem_isValid(void*self) { return ((QWebEngineHistoryItem*)self)->isValid()?1:0; }
/*@QWebEngineHistoryItem_title*/ E void* q_QWebEngineHistoryItem_title(void*self) { return new QString(((QWebEngineHistoryItem*)self)->title()); }
/*@QWebEngineHistoryItem_url*/ E void* q_QWebEngineHistoryItem_url(void*self) { return new QUrl(((QWebEngineHistoryItem*)self)->url()); }
/*@QWebEngineHistoryItem_new*/ E void* q_QWebEngineHistoryItem_new(void*a0) { return new QWebEngineHistoryItem(*(QWebEngineHistoryItem*)a0); }
/*@QWebEngineHistoryItem_swap*/ E void q_QWebEngineHistoryItem_swap(void*self, void*a0) { ((QWebEngineHistoryItem*)self)->swap(*(QWebEngineHistoryItem*)a0); }
/*@QWebEngineHistoryItem_clone*/ E void* q_QWebEngineHistoryItem_clone(void*p) { return new QWebEngineHistoryItem(*(QWebEngineHistoryItem*)p); }
/*@QWebEngineHistoryItem_drop*/ E void q_QWebEngineHistoryItem_drop(void*p) { delete (QWebEngineHistoryItem*)p; }
/*@QWebEngineHistory_count*/ E long long q_QWebEngineHistory_count(void*self) { return (long long)(((QWebEngineHistory*)self)->count()); }
/*@QWebEngineHistory_currentItem*/ E void* q_QWebEngineHistory_currentItem(void*self) { return new QWebEngineHistoryItem(((QWebEngineHistory*)self)->currentItem()); }
/*@QWebEngineHistory_back*/ E void q_QWebEngineHistory_back(void*self) { ((QWebEngineHistory*)self)->back(); }
/*@QWebEngineHistory_canGoForward*/ E int q_QWebEngineHistory_canGoForward(void*self) { return ((QWebEngineHistory*)self)->canGoForward()?1:0; }
/*@QWebEngineHistory_canGoBack*/ E int q_QWebEngineHistory_canGoBack(void*self) { return ((QWebEngineHistory*)self)->canGoBack()?1:0; }
/*@QWebEngineHistory_items*/ E void* q_QWebEngineHistory_items(void*self) { return packvals(((QWebEngineHistory*)self)->items()); }
/*@QWebEngineHistory_clear*/ E void q_QWebEngineHistory_clear(void*self) { ((QWebEngineHistory*)self)->clear(); }
/*@QWebEngineHistory_itemAt*/ E void* q_QWebEngineHistory_itemAt(void*self, long long a0) { return new QWebEngineHistoryItem(((QWebEngineHistory*)self)->itemAt((int)a0)); }
/*@QWebEngineHttpRequest_new*/ E void* q_QWebEngineHttpRequest_new() { return new QWebEngineHttpRequest(); }
/*@QWebEngineHttpRequest_url*/ E void* q_QWebEngineHttpRequest_url(void*self) { return new QUrl(((QWebEngineHttpRequest*)self)->url()); }
/*@QWebEngineHttpRequest_new_Url*/ E void* q_QWebEngineHttpRequest_new_Url(void*a0) { return new QWebEngineHttpRequest(*(QUrl*)a0); }
/*@QWebEngineHttpRequest_new_WebEngineHttpRequest*/ E void* q_QWebEngineHttpRequest_new_WebEngineHttpRequest(void*a0) { return new QWebEngineHttpRequest(*(QWebEngineHttpRequest*)a0); }
/*@QWebEngineHttpRequest_header*/ E void* q_QWebEngineHttpRequest_header(void*self, const char*a0, size_t n0) { return new QByteArray(((QWebEngineHttpRequest*)self)->header(QByteArray(a0,n0))); }
/*@QWebEngineHttpRequest_setPostData*/ E void q_QWebEngineHttpRequest_setPostData(void*self, const char*a0, size_t n0) { ((QWebEngineHttpRequest*)self)->setPostData(QByteArray(a0,n0)); }
/*@QWebEngineHttpRequest_setUrl*/ E void q_QWebEngineHttpRequest_setUrl(void*self, void*a0) { ((QWebEngineHttpRequest*)self)->setUrl(*(QUrl*)a0); }
/*@QWebEngineHttpRequest_swap*/ E void q_QWebEngineHttpRequest_swap(void*self, void*a0) { ((QWebEngineHttpRequest*)self)->swap(*(QWebEngineHttpRequest*)a0); }
/*@QWebEngineHttpRequest_new_Url_Method*/ E void* q_QWebEngineHttpRequest_new_Url_Method(void*a0, long long a1) { return new QWebEngineHttpRequest(*(QUrl*)a0, static_cast<QWebEngineHttpRequest::Method>(a1)); }
/*@QWebEngineHttpRequest_setHeader*/ E void q_QWebEngineHttpRequest_setHeader(void*self, const char*a0, size_t n0, const char*a1, size_t n1) { ((QWebEngineHttpRequest*)self)->setHeader(QByteArray(a0,n0), QByteArray(a1,n1)); }
/*@QWebEngineHttpRequest_clone*/ E void* q_QWebEngineHttpRequest_clone(void*p) { return new QWebEngineHttpRequest(*(QWebEngineHttpRequest*)p); }
/*@QWebEngineHttpRequest_drop*/ E void q_QWebEngineHttpRequest_drop(void*p) { delete (QWebEngineHttpRequest*)p; }
/*@QWebEngineLoadingInfo_new*/ E void* q_QWebEngineLoadingInfo_new() { return new QWebEngineLoadingInfo(); }
/*@QWebEngineLoadingInfo_isDownload*/ E int q_QWebEngineLoadingInfo_isDownload(void*self) { return ((QWebEngineLoadingInfo*)self)->isDownload()?1:0; }
/*@QWebEngineLoadingInfo_errorCode*/ E long long q_QWebEngineLoadingInfo_errorCode(void*self) { return (long long)(((QWebEngineLoadingInfo*)self)->errorCode()); }
/*@QWebEngineLoadingInfo_errorDomain*/ E long long q_QWebEngineLoadingInfo_errorDomain(void*self) { return (long long)(((QWebEngineLoadingInfo*)self)->errorDomain()); }
/*@QWebEngineLoadingInfo_errorString*/ E void* q_QWebEngineLoadingInfo_errorString(void*self) { return new QString(((QWebEngineLoadingInfo*)self)->errorString()); }
/*@QWebEngineLoadingInfo_status*/ E long long q_QWebEngineLoadingInfo_status(void*self) { return (long long)(((QWebEngineLoadingInfo*)self)->status()); }
/*@QWebEngineLoadingInfo_isErrorPage*/ E int q_QWebEngineLoadingInfo_isErrorPage(void*self) { return ((QWebEngineLoadingInfo*)self)->isErrorPage()?1:0; }
/*@QWebEngineLoadingInfo_url*/ E void* q_QWebEngineLoadingInfo_url(void*self) { return new QUrl(((QWebEngineLoadingInfo*)self)->url()); }
/*@QWebEngineLoadingInfo_new_WebEngineLoadingInfo*/ E void* q_QWebEngineLoadingInfo_new_WebEngineLoadingInfo(void*a0) { return new QWebEngineLoadingInfo(*(QWebEngineLoadingInfo*)a0); }
/*@QWebEngineLoadingInfo_clone*/ E void* q_QWebEngineLoadingInfo_clone(void*p) { return new QWebEngineLoadingInfo(*(QWebEngineLoadingInfo*)p); }
/*@QWebEngineLoadingInfo_drop*/ E void q_QWebEngineLoadingInfo_drop(void*p) { delete (QWebEngineLoadingInfo*)p; }
/*@QWebEngineNotification_close*/ E void q_QWebEngineNotification_close(void*self) { ((QWebEngineNotification*)self)->close(); }
/*@QWebEngineNotification_click*/ E void q_QWebEngineNotification_click(void*self) { ((QWebEngineNotification*)self)->click(); }
/*@QWebEngineNotification_show*/ E void q_QWebEngineNotification_show(void*self) { ((QWebEngineNotification*)self)->show(); }
/*@QWebEngineNotification_message*/ E void* q_QWebEngineNotification_message(void*self) { return new QString(((QWebEngineNotification*)self)->message()); }
/*@QWebEngineNotification_title*/ E void* q_QWebEngineNotification_title(void*self) { return new QString(((QWebEngineNotification*)self)->title()); }
/*@QWebEngineNotification_icon*/ E void* q_QWebEngineNotification_icon(void*self) { return new QImage(((QWebEngineNotification*)self)->icon()); }
/*@QWebEngineNotification_origin*/ E void* q_QWebEngineNotification_origin(void*self) { return new QUrl(((QWebEngineNotification*)self)->origin()); }
/*@QWebEnginePage_new*/ E void* q_QWebEnginePage_new() { return reg(new L_QWebEnginePage()); }
/*@QWebEnginePage_renderProcessPid*/ E long long q_QWebEnginePage_renderProcessPid(void*self) { return (long long)(((QWebEnginePage*)self)->renderProcessPid()); }
/*@QWebEnginePage_isVisible*/ E int q_QWebEnginePage_isVisible(void*self) { return ((QWebEnginePage*)self)->isVisible()?1:0; }
/*@QWebEnginePage_recentlyAudible*/ E int q_QWebEnginePage_recentlyAudible(void*self) { return ((QWebEnginePage*)self)->recentlyAudible()?1:0; }
/*@QWebEnginePage_isAudioMuted*/ E int q_QWebEnginePage_isAudioMuted(void*self) { return ((QWebEnginePage*)self)->isAudioMuted()?1:0; }
/*@QWebEnginePage_icon*/ E void* q_QWebEnginePage_icon(void*self) { return new QIcon(((QWebEnginePage*)self)->icon()); }
/*@QWebEnginePage_scripts*/ E void* q_QWebEnginePage_scripts(void*self) { return (void*)&(((QWebEnginePage*)self)->scripts()); }
/*@QWebEnginePage_profile*/ E void* q_QWebEnginePage_profile(void*self) { return reg((QObject*)(((QWebEnginePage*)self)->profile())); }
/*@QWebEnginePage_settings*/ E void* q_QWebEnginePage_settings(void*self) { return (void*)(((QWebEnginePage*)self)->settings()); }
/*@QWebEnginePage_zoomFactor*/ E double q_QWebEnginePage_zoomFactor(void*self) { return ((QWebEnginePage*)self)->zoomFactor(); }
/*@QWebEnginePage_url*/ E void* q_QWebEnginePage_url(void*self) { return new QUrl(((QWebEnginePage*)self)->url()); }
/*@QWebEnginePage_title*/ E void* q_QWebEnginePage_title(void*self) { return new QString(((QWebEnginePage*)self)->title()); }
/*@QWebEnginePage_selectedText*/ E void* q_QWebEnginePage_selectedText(void*self) { return new QString(((QWebEnginePage*)self)->selectedText()); }
/*@QWebEnginePage_history*/ E void* q_QWebEnginePage_history(void*self) { return reg((QObject*)(((QWebEnginePage*)self)->history())); }
/*@QWebEnginePage_new_WebEngineProfile*/ E void* q_QWebEnginePage_new_WebEngineProfile(void*a0) { return reg(new L_QWebEnginePage((QWebEngineProfile*)a0)); }
/*@QWebEnginePage_new_Object*/ E void* q_QWebEnginePage_new_Object(void*a0) { return reg(new L_QWebEnginePage((QObject*)a0)); }
/*@QWebEnginePage_printToPdf*/ E void q_QWebEnginePage_printToPdf(void*self, const char*a0, size_t n0) { ((QWebEnginePage*)self)->printToPdf(QString::fromUtf8(a0,n0)); }
/*@QWebEnginePage_printToPdf_cb*/ E void q_QWebEnginePage_printToPdf_cb(void*self, void*a0, CB f0, DR d0) { ((QWebEnginePage*)self)->printToPdf(mk1<const QByteArray&>(a0,f0,d0)); }
/*@QWebEnginePage_runJavaScript*/ E void q_QWebEnginePage_runJavaScript(void*self, const char*a0, size_t n0) { ((QWebEnginePage*)self)->runJavaScript(QString::fromUtf8(a0,n0)); }
/*@QWebEnginePage_toPlainText*/ E void q_QWebEnginePage_toPlainText(void*self, void*a0, CB f0, DR d0) { ((QWebEnginePage*)self)->toPlainText(mk1<const QString&>(a0,f0,d0)); }
/*@QWebEnginePage_setVisible*/ E void q_QWebEnginePage_setVisible(void*self, int a0) { ((QWebEnginePage*)self)->setVisible((a0!=0)); }
/*@QWebEnginePage_setLifecycleState*/ E void q_QWebEnginePage_setLifecycleState(void*self, long long a0) { ((QWebEnginePage*)self)->setLifecycleState(static_cast<QWebEnginePage::LifecycleState>(a0)); }
/*@QWebEnginePage_setDevToolsPage*/ E void q_QWebEnginePage_setDevToolsPage(void*self, void*a0) { ((QWebEnginePage*)self)->setDevToolsPage((QWebEnginePage*)a0); }
/*@QWebEnginePage_save*/ E void q_QWebEnginePage_save(void*self, const char*a0, size_t n0) { ((QWebEnginePage*)self)->save(QString::fromUtf8(a0,n0)); }
/*@QWebEnginePage_replaceMisspelledWord*/ E void q_QWebEnginePage_replaceMisspelledWord(void*self, const char*a0, size_t n0) { ((QWebEnginePage*)self)->replaceMisspelledWord(QString::fromUtf8(a0,n0)); }
/*@QWebEnginePage_setAudioMuted*/ E void q_QWebEnginePage_setAudioMuted(void*self, int a0) { ((QWebEnginePage*)self)->setAudioMuted((a0!=0)); }
/*@QWebEnginePage_setBackgroundColor*/ E void q_QWebEnginePage_setBackgroundColor(void*self, void*a0) { ((QWebEnginePage*)self)->setBackgroundColor(*(QColor*)a0); }
/*@QWebEnginePage_setZoomFactor*/ E void q_QWebEnginePage_setZoomFactor(void*self, double a0) { ((QWebEnginePage*)self)->setZoomFactor(a0); }
/*@QWebEnginePage_setUrl*/ E void q_QWebEnginePage_setUrl(void*self, void*a0) { ((QWebEnginePage*)self)->setUrl(*(QUrl*)a0); }
/*@QWebEnginePage_setHtml*/ E void q_QWebEnginePage_setHtml(void*self, const char*a0, size_t n0) { ((QWebEnginePage*)self)->setHtml(QString::fromUtf8(a0,n0)); }
/*@QWebEnginePage_load*/ E void q_QWebEnginePage_load(void*self, void*a0) { ((QWebEnginePage*)self)->load(*(QUrl*)a0); }
/*@QWebEnginePage_load_WebEngineHttpRequest*/ E void q_QWebEnginePage_load_WebEngineHttpRequest(void*self, void*a0) { ((QWebEnginePage*)self)->load(*(QWebEngineHttpRequest*)a0); }
/*@QWebEnginePage_triggerAction*/ E void q_QWebEnginePage_triggerAction(void*self, long long a0) { ((QWebEnginePage*)self)->triggerAction(static_cast<QWebEnginePage::WebAction>(a0)); }
/*@QWebEnginePage_new_WebEngineProfile_Object*/ E void* q_QWebEnginePage_new_WebEngineProfile_Object(void*a0, void*a1) { return reg(new L_QWebEnginePage((QWebEngineProfile*)a0, (QObject*)a1)); }
/*@QWebEnginePage_runJavaScript_s_i*/ E void q_QWebEnginePage_runJavaScript_s_i(void*self, const char*a0, size_t n0, long long a1) { ((QWebEnginePage*)self)->runJavaScript(QString::fromUtf8(a0,n0), (int)a1); }
/*@QWebEnginePage_runJavaScript_s_cb*/ E void q_QWebEnginePage_runJavaScript_s_cb(void*self, const char*a0, size_t n0, void*a1, CB f1, DR d1) { ((QWebEnginePage*)self)->runJavaScript(QString::fromUtf8(a0,n0), mk1<const QVariant&>(a1,f1,d1)); }
/*@QWebEnginePage_save_s_SavePageFormat*/ E void q_QWebEnginePage_save_s_SavePageFormat(void*self, const char*a0, size_t n0, long long a1) { ((QWebEnginePage*)self)->save(QString::fromUtf8(a0,n0), static_cast<QWebEngineDownloadRequest::SavePageFormat>(a1)); }
/*@QWebEnginePage_setHtml_s_Url*/ E void q_QWebEnginePage_setHtml_s_Url(void*self, const char*a0, size_t n0, void*a1) { ((QWebEnginePage*)self)->setHtml(QString::fromUtf8(a0,n0), *(QUrl*)a1); }
/*@QWebEnginePage_triggerAction_WebAction_b*/ E void q_QWebEnginePage_triggerAction_WebAction_b(void*self, long long a0, int a1) { ((QWebEnginePage*)self)->triggerAction(static_cast<QWebEnginePage::WebAction>(a0), (a1!=0)); }
/*@QWebEnginePage_runJavaScript_s_i_cb*/ E void q_QWebEnginePage_runJavaScript_s_i_cb(void*self, const char*a0, size_t n0, long long a1, void*a2, CB f2, DR d2) { ((QWebEnginePage*)self)->runJavaScript(QString::fromUtf8(a0,n0), (int)a1, mk1<const QVariant&>(a2,f2,d2)); }
/*@QWebEnginePage_on_permissionRequested*/ E void q_QWebEnginePage_on_permissionRequested(void*self, void*ctx, void*d, CB f, DR r) { sig(((QWebEnginePage*)self), (&QWebEnginePage::permissionRequested), ctx, mk1<const QWebEnginePermission&>(d,f,r)); }
/*@QWebEnginePage_on_desktopMediaRequested*/ E void q_QWebEnginePage_on_desktopMediaRequested(void*self, void*ctx, void*d, CB f, DR r) { sig(((QWebEnginePage*)self), (&QWebEnginePage::desktopMediaRequested), ctx, mk1<const QWebEngineDesktopMediaRequest&>(d,f,r)); }
/*@QWebEnginePage_on_loadingChanged*/ E void q_QWebEnginePage_on_loadingChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QWebEnginePage*)self), (&QWebEnginePage::loadingChanged), ctx, mk1<const QWebEngineLoadingInfo&>(d,f,r)); }
/*@QWebEnginePage_on_pdfPrintingFinished*/ E void q_QWebEnginePage_on_pdfPrintingFinished(void*self, void*ctx, void*d, CB f, DR r) { sig(((QWebEnginePage*)self), (&QWebEnginePage::pdfPrintingFinished), ctx, mk2<const QString&,bool>(d,f,r)); }
/*@QWebEnginePage_on_recentlyAudibleChanged*/ E void q_QWebEnginePage_on_recentlyAudibleChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QWebEnginePage*)self), (&QWebEnginePage::recentlyAudibleChanged), ctx, mk1<bool>(d,f,r)); }
/*@QWebEnginePage_on_iconChanged*/ E void q_QWebEnginePage_on_iconChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QWebEnginePage*)self), (&QWebEnginePage::iconChanged), ctx, mk1<const QIcon&>(d,f,r)); }
/*@QWebEnginePage_on_fullScreenRequested*/ E void q_QWebEnginePage_on_fullScreenRequested(void*self, void*ctx, void*d, CB f, DR r) { sig(((QWebEnginePage*)self), (&QWebEnginePage::fullScreenRequested), ctx, mk1<const QWebEngineFullScreenRequest&>(d,f,r)); }
/*@QWebEnginePage_on_urlChanged*/ E void q_QWebEnginePage_on_urlChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QWebEnginePage*)self), (&QWebEnginePage::urlChanged), ctx, mk1<const QUrl&>(d,f,r)); }
/*@QWebEnginePage_on_titleChanged*/ E void q_QWebEnginePage_on_titleChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QWebEnginePage*)self), (&QWebEnginePage::titleChanged), ctx, mk1<const QString&>(d,f,r)); }
/*@QWebEnginePage_on_windowCloseRequested*/ E void q_QWebEnginePage_on_windowCloseRequested(void*self, void*ctx, void*d, CB f, DR r) { sig(((QWebEnginePage*)self), (&QWebEnginePage::windowCloseRequested), ctx, mk0(d,f,r)); }
/*@QWebEnginePage_on_loadFinished*/ E void q_QWebEnginePage_on_loadFinished(void*self, void*ctx, void*d, CB f, DR r) { sig(((QWebEnginePage*)self), (&QWebEnginePage::loadFinished), ctx, mk1<bool>(d,f,r)); }
/*@QWebEnginePage_on_loadStarted*/ E void q_QWebEnginePage_on_loadStarted(void*self, void*ctx, void*d, CB f, DR r) { sig(((QWebEnginePage*)self), (&QWebEnginePage::loadStarted), ctx, mk0(d,f,r)); }
/*@QWebEnginePage_v_acceptNavigationRequest*/ E int q_QWebEnginePage_v_acceptNavigationRequest(void*self, void*a0, long long a1, int a2) { return ((L_QWebEnginePage*)self)->b_acceptNavigationRequest(a0, a1, a2); }
/*@QWebEnginePage_v_acceptNavigationRequest*/ E void q_QWebEnginePage_v_acceptNavigationRequest_set(void*self, void*d, CR f, DR r) { ((L_QWebEnginePage*)self)->h.set(1, d, f, r); }
/*@QWebEnginePage_v_javaScriptConsoleMessage*/ E void q_QWebEnginePage_v_javaScriptConsoleMessage(void*self, long long a0, const char*a1, size_t n1, long long a2, const char*a3, size_t n3) { return ((L_QWebEnginePage*)self)->b_javaScriptConsoleMessage(a0, a1, n1, a2, a3, n3); }
/*@QWebEnginePage_v_javaScriptConsoleMessage*/ E void q_QWebEnginePage_v_javaScriptConsoleMessage_set(void*self, void*d, CR f, DR r) { ((L_QWebEnginePage*)self)->h.set(2, d, f, r); }
/*@QWebEnginePage_v_createWindow*/ E void* q_QWebEnginePage_v_createWindow(void*self, long long a0) { return ((L_QWebEnginePage*)self)->b_createWindow(a0); }
/*@QWebEnginePage_v_createWindow*/ E void q_QWebEnginePage_v_createWindow_set(void*self, void*d, CR f, DR r) { ((L_QWebEnginePage*)self)->h.set(7, d, f, r); }
/*@QWebEnginePage_v_event*/ E int q_QWebEnginePage_v_event(void*self, void*a0) { return ((L_QWebEnginePage*)self)->b_event(a0); }
/*@QWebEnginePage_v_event*/ E void q_QWebEnginePage_v_event_set(void*self, void*d, CR f, DR r) { ((L_QWebEnginePage*)self)->h.set(25, d, f, r); }
/*@QWebEnginePage_v_eventFilter*/ E int q_QWebEnginePage_v_eventFilter(void*self, void*a0, void*a1) { return ((L_QWebEnginePage*)self)->b_eventFilter(a0, a1); }
/*@QWebEnginePage_v_eventFilter*/ E void q_QWebEnginePage_v_eventFilter_set(void*self, void*d, CR f, DR r) { ((L_QWebEnginePage*)self)->h.set(0, d, f, r); }
/*@QWebEnginePermission_new*/ E void* q_QWebEnginePermission_new() { return new QWebEnginePermission(); }
/*@QWebEnginePermission_reset*/ E void q_QWebEnginePermission_reset(void*self) { ((QWebEnginePermission*)self)->reset(); }
/*@QWebEnginePermission_deny*/ E void q_QWebEnginePermission_deny(void*self) { ((QWebEnginePermission*)self)->deny(); }
/*@QWebEnginePermission_grant*/ E void q_QWebEnginePermission_grant(void*self) { ((QWebEnginePermission*)self)->grant(); }
/*@QWebEnginePermission_isValid*/ E int q_QWebEnginePermission_isValid(void*self) { return ((QWebEnginePermission*)self)->isValid()?1:0; }
/*@QWebEnginePermission_state*/ E long long q_QWebEnginePermission_state(void*self) { return (long long)(((QWebEnginePermission*)self)->state()); }
/*@QWebEnginePermission_permissionType*/ E long long q_QWebEnginePermission_permissionType(void*self) { return (long long)(((QWebEnginePermission*)self)->permissionType()); }
/*@QWebEnginePermission_origin*/ E void* q_QWebEnginePermission_origin(void*self) { return new QUrl(((QWebEnginePermission*)self)->origin()); }
/*@QWebEnginePermission_new_WebEnginePermission*/ E void* q_QWebEnginePermission_new_WebEnginePermission(void*a0) { return new QWebEnginePermission(*(QWebEnginePermission*)a0); }
/*@QWebEnginePermission_swap*/ E void q_QWebEnginePermission_swap(void*self, void*a0) { ((QWebEnginePermission*)self)->swap(*(QWebEnginePermission*)a0); }
/*@QWebEnginePermission_clone*/ E void* q_QWebEnginePermission_clone(void*p) { return new QWebEnginePermission(*(QWebEnginePermission*)p); }
/*@QWebEnginePermission_drop*/ E void q_QWebEnginePermission_drop(void*p) { delete (QWebEnginePermission*)p; }
/*@QWebEngineProfile_new*/ E void* q_QWebEngineProfile_new() { return reg(new QWebEngineProfile()); }
/*@QWebEngineProfile_listAllPermissions*/ E void* q_QWebEngineProfile_listAllPermissions(void*self) { return packvals(((QWebEngineProfile*)self)->listAllPermissions()); }
/*@QWebEngineProfile_clearHttpCache*/ E void q_QWebEngineProfile_clearHttpCache(void*self) { ((QWebEngineProfile*)self)->clearHttpCache(); }
/*@QWebEngineProfile_cookieStore*/ E void* q_QWebEngineProfile_cookieStore(void*self) { return reg((QObject*)(((QWebEngineProfile*)self)->cookieStore())); }
/*@QWebEngineProfile_scripts*/ E void* q_QWebEngineProfile_scripts(void*self) { return (void*)(((QWebEngineProfile*)self)->scripts()); }
/*@QWebEngineProfile_settings*/ E void* q_QWebEngineProfile_settings(void*self) { return (void*)(((QWebEngineProfile*)self)->settings()); }
/*@QWebEngineProfile_clearAllVisitedLinks*/ E void q_QWebEngineProfile_clearAllVisitedLinks(void*self) { ((QWebEngineProfile*)self)->clearAllVisitedLinks(); }
/*@QWebEngineProfile_httpUserAgent*/ E void* q_QWebEngineProfile_httpUserAgent(void*self) { return new QString(((QWebEngineProfile*)self)->httpUserAgent()); }
/*@QWebEngineProfile_isOffTheRecord*/ E int q_QWebEngineProfile_isOffTheRecord(void*self) { return ((QWebEngineProfile*)self)->isOffTheRecord()?1:0; }
/*@QWebEngineProfile_new_Object*/ E void* q_QWebEngineProfile_new_Object(void*a0) { return reg(new QWebEngineProfile((QObject*)a0)); }
/*@QWebEngineProfile_new_s*/ E void* q_QWebEngineProfile_new_s(const char*a0, size_t n0) { return reg(new QWebEngineProfile(QString::fromUtf8(a0,n0))); }
/*@QWebEngineProfile_setPersistentPermissionsPolicy*/ E void q_QWebEngineProfile_setPersistentPermissionsPolicy(void*self, long long a0) { ((QWebEngineProfile*)self)->setPersistentPermissionsPolicy(static_cast<QWebEngineProfile::PersistentPermissionsPolicy>(a0)); }
/*@QWebEngineProfile_setSpellCheckEnabled*/ E void q_QWebEngineProfile_setSpellCheckEnabled(void*self, int a0) { ((QWebEngineProfile*)self)->setSpellCheckEnabled((a0!=0)); }
/*@QWebEngineProfile_setSpellCheckLanguages*/ E void q_QWebEngineProfile_setSpellCheckLanguages(void*self, const char*a0, size_t n0) { ((QWebEngineProfile*)self)->setSpellCheckLanguages(unlist(a0,n0)); }
/*@QWebEngineProfile_setHttpCacheMaximumSize*/ E void q_QWebEngineProfile_setHttpCacheMaximumSize(void*self, long long a0) { ((QWebEngineProfile*)self)->setHttpCacheMaximumSize((int)a0); }
/*@QWebEngineProfile_setPersistentCookiesPolicy*/ E void q_QWebEngineProfile_setPersistentCookiesPolicy(void*self, long long a0) { ((QWebEngineProfile*)self)->setPersistentCookiesPolicy(static_cast<QWebEngineProfile::PersistentCookiesPolicy>(a0)); }
/*@QWebEngineProfile_setHttpUserAgent*/ E void q_QWebEngineProfile_setHttpUserAgent(void*self, const char*a0, size_t n0) { ((QWebEngineProfile*)self)->setHttpUserAgent(QString::fromUtf8(a0,n0)); }
/*@QWebEngineProfile_setCachePath*/ E void q_QWebEngineProfile_setCachePath(void*self, const char*a0, size_t n0) { ((QWebEngineProfile*)self)->setCachePath(QString::fromUtf8(a0,n0)); }
/*@QWebEngineProfile_setPersistentStoragePath*/ E void q_QWebEngineProfile_setPersistentStoragePath(void*self, const char*a0, size_t n0) { ((QWebEngineProfile*)self)->setPersistentStoragePath(QString::fromUtf8(a0,n0)); }
/*@QWebEngineProfile_new_s_Object*/ E void* q_QWebEngineProfile_new_s_Object(const char*a0, size_t n0, void*a1) { return reg(new QWebEngineProfile(QString::fromUtf8(a0,n0), (QObject*)a1)); }
/*@QWebEngineProfile_on_downloadRequested*/ E void q_QWebEngineProfile_on_downloadRequested(void*self, void*ctx, void*d, CB f, DR r) { sig(((QWebEngineProfile*)self), (&QWebEngineProfile::downloadRequested), ctx, mk1<QWebEngineDownloadRequest*>(d,f,r)); }
/*@QWebEngineScript_new*/ E void* q_QWebEngineScript_new() { return new QWebEngineScript(); }
/*@QWebEngineScript_name*/ E void* q_QWebEngineScript_name(void*self) { return new QString(((QWebEngineScript*)self)->name()); }
/*@QWebEngineScript_new_WebEngineScript*/ E void* q_QWebEngineScript_new_WebEngineScript(void*a0) { return new QWebEngineScript(*(QWebEngineScript*)a0); }
/*@QWebEngineScript_swap*/ E void q_QWebEngineScript_swap(void*self, void*a0) { ((QWebEngineScript*)self)->swap(*(QWebEngineScript*)a0); }
/*@QWebEngineScript_setRunsOnSubFrames*/ E void q_QWebEngineScript_setRunsOnSubFrames(void*self, int a0) { ((QWebEngineScript*)self)->setRunsOnSubFrames((a0!=0)); }
/*@QWebEngineScript_setWorldId*/ E void q_QWebEngineScript_setWorldId(void*self, long long a0) { ((QWebEngineScript*)self)->setWorldId((int)a0); }
/*@QWebEngineScript_setInjectionPoint*/ E void q_QWebEngineScript_setInjectionPoint(void*self, long long a0) { ((QWebEngineScript*)self)->setInjectionPoint(static_cast<QWebEngineScript::InjectionPoint>(a0)); }
/*@QWebEngineScript_setSourceCode*/ E void q_QWebEngineScript_setSourceCode(void*self, const char*a0, size_t n0) { ((QWebEngineScript*)self)->setSourceCode(QString::fromUtf8(a0,n0)); }
/*@QWebEngineScript_setName*/ E void q_QWebEngineScript_setName(void*self, const char*a0, size_t n0) { ((QWebEngineScript*)self)->setName(QString::fromUtf8(a0,n0)); }
/*@QWebEngineScript_clone*/ E void* q_QWebEngineScript_clone(void*p) { return new QWebEngineScript(*(QWebEngineScript*)p); }
/*@QWebEngineScript_drop*/ E void q_QWebEngineScript_drop(void*p) { delete (QWebEngineScript*)p; }
/*@QWebEngineScriptCollection_clear*/ E void q_QWebEngineScriptCollection_clear(void*self) { ((QWebEngineScriptCollection*)self)->clear(); }
/*@QWebEngineScriptCollection_count*/ E long long q_QWebEngineScriptCollection_count(void*self) { return (long long)(((QWebEngineScriptCollection*)self)->count()); }
/*@QWebEngineScriptCollection_isEmpty*/ E int q_QWebEngineScriptCollection_isEmpty(void*self) { return ((QWebEngineScriptCollection*)self)->isEmpty()?1:0; }
/*@QWebEngineScriptCollection_find*/ E void* q_QWebEngineScriptCollection_find(void*self, const char*a0, size_t n0) { return packvals(((QWebEngineScriptCollection*)self)->find(QString::fromUtf8(a0,n0))); }
/*@QWebEngineScriptCollection_remove*/ E int q_QWebEngineScriptCollection_remove(void*self, void*a0) { return ((QWebEngineScriptCollection*)self)->remove(*(QWebEngineScript*)a0)?1:0; }
/*@QWebEngineScriptCollection_insert*/ E void q_QWebEngineScriptCollection_insert(void*self, void*a0) { ((QWebEngineScriptCollection*)self)->insert(*(QWebEngineScript*)a0); }
/*@QWebEngineScriptCollection_contains*/ E int q_QWebEngineScriptCollection_contains(void*self, void*a0) { return ((QWebEngineScriptCollection*)self)->contains(*(QWebEngineScript*)a0)?1:0; }
/*@QWebEngineScriptCollection_delete*/ E void q_QWebEngineScriptCollection_delete(void*p) { delete (QWebEngineScriptCollection*)p; }
/*@QWebEngineSettings_testAttribute*/ E int q_QWebEngineSettings_testAttribute(void*self, long long a0) { return ((QWebEngineSettings*)self)->testAttribute(static_cast<QWebEngineSettings::WebAttribute>(a0))?1:0; }
/*@QWebEngineSettings_setAttribute*/ E void q_QWebEngineSettings_setAttribute(void*self, long long a0, int a1) { ((QWebEngineSettings*)self)->setAttribute(static_cast<QWebEngineSettings::WebAttribute>(a0), (a1!=0)); }
/*@QWebEngineSettings_delete*/ E void q_QWebEngineSettings_delete(void*p) { delete (QWebEngineSettings*)p; }
/*@QWebEngineUrlRequestInfo_isDownload*/ E int q_QWebEngineUrlRequestInfo_isDownload(void*self) { return ((QWebEngineUrlRequestInfo*)self)->isDownload()?1:0; }
/*@QWebEngineUrlRequestInfo_requestUrl*/ E void* q_QWebEngineUrlRequestInfo_requestUrl(void*self) { return new QUrl(((QWebEngineUrlRequestInfo*)self)->requestUrl()); }
/*@QWebEngineUrlRequestInfo_setHttpHeader*/ E void q_QWebEngineUrlRequestInfo_setHttpHeader(void*self, const char*a0, size_t n0, const char*a1, size_t n1) { ((QWebEngineUrlRequestInfo*)self)->setHttpHeader(QByteArray(a0,n0), QByteArray(a1,n1)); }
