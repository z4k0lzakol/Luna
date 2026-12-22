// Wygenerowane przez gen.py – nie edytować.
#include "most.h"
class L_QWebEngineView : public QWebEngineView { public: using QWebEngineView::QWebEngineView; Hooks h;
/*@QWebEngineView_v_closeEvent*/ void closeEvent(QCloseEvent *a0) override { if(auto k=h.get(4)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWebEngineView::closeEvent(a0); }
/*@QWebEngineView_v_closeEvent*/ void b_closeEvent(void*a0) { QWebEngineView::closeEvent((QCloseEvent*)a0); }
/*@QWebEngineView_v_dropEvent*/ void dropEvent(QDropEvent *a0) override { if(auto k=h.get(17)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWebEngineView::dropEvent(a0); }
/*@QWebEngineView_v_dropEvent*/ void b_dropEvent(void*a0) { QWebEngineView::dropEvent((QDropEvent*)a0); }
/*@QWebEngineView_v_dragMoveEvent*/ void dragMoveEvent(QDragMoveEvent *a0) override { if(auto k=h.get(15)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWebEngineView::dragMoveEvent(a0); }
/*@QWebEngineView_v_dragMoveEvent*/ void b_dragMoveEvent(void*a0) { QWebEngineView::dragMoveEvent((QDragMoveEvent*)a0); }
/*@QWebEngineView_v_dragLeaveEvent*/ void dragLeaveEvent(QDragLeaveEvent *a0) override { if(auto k=h.get(16)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWebEngineView::dragLeaveEvent(a0); }
/*@QWebEngineView_v_dragLeaveEvent*/ void b_dragLeaveEvent(void*a0) { QWebEngineView::dragLeaveEvent((QDragLeaveEvent*)a0); }
/*@QWebEngineView_v_dragEnterEvent*/ void dragEnterEvent(QDragEnterEvent *a0) override { if(auto k=h.get(14)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWebEngineView::dragEnterEvent(a0); }
/*@QWebEngineView_v_dragEnterEvent*/ void b_dragEnterEvent(void*a0) { QWebEngineView::dragEnterEvent((QDragEnterEvent*)a0); }
/*@QWebEngineView_v_hideEvent*/ void hideEvent(QHideEvent *a0) override { if(auto k=h.get(10)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWebEngineView::hideEvent(a0); }
/*@QWebEngineView_v_hideEvent*/ void b_hideEvent(void*a0) { QWebEngineView::hideEvent((QHideEvent*)a0); }
/*@QWebEngineView_v_showEvent*/ void showEvent(QShowEvent *a0) override { if(auto k=h.get(5)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWebEngineView::showEvent(a0); }
/*@QWebEngineView_v_showEvent*/ void b_showEvent(void*a0) { QWebEngineView::showEvent((QShowEvent*)a0); }
/*@QWebEngineView_v_event*/ bool event(QEvent *a0) override { if(auto k=h.get(25)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r; return r!=0;  } return QWebEngineView::event(a0); }
/*@QWebEngineView_v_event*/ int b_event(void*a0) { return QWebEngineView::event((QEvent*)a0)?1:0; }
/*@QWebEngineView_v_contextMenuEvent*/ void contextMenuEvent(QContextMenuEvent *a0) override { if(auto k=h.get(6)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWebEngineView::contextMenuEvent(a0); }
/*@QWebEngineView_v_contextMenuEvent*/ void b_contextMenuEvent(void*a0) { QWebEngineView::contextMenuEvent((QContextMenuEvent*)a0); }
/*@QWebEngineView_v_createWindow*/ QWebEngineView* createWindow(QWebEnginePage::WebWindowType a0) override { if(auto k=h.get(7)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r; return (QWebEngineView*)r;  } return QWebEngineView::createWindow(a0); }
/*@QWebEngineView_v_createWindow*/ void* b_createWindow(long long a0) { return reg((QObject*)(QWebEngineView::createWindow(static_cast<QWebEnginePage::WebWindowType>(a0)))); }
/*@QWebEngineView_v_sizeHint*/ QSize sizeHint() const override { if(auto k=h.get(12)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QWebEngineView::sizeHint(); }
/*@QWebEngineView_v_sizeHint*/ void* b_sizeHint() { return new QSize(QWebEngineView::sizeHint()); }
/*@QWebEngineView_v_changeEvent*/ void changeEvent(QEvent *a0) override { if(auto k=h.get(30)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWebEngineView::changeEvent(a0); }
/*@QWebEngineView_v_changeEvent*/ void b_changeEvent(void*a0) { QWebEngineView::changeEvent((QEvent*)a0); }
/*@QWebEngineView_v_resizeEvent*/ void resizeEvent(QResizeEvent *a0) override { if(auto k=h.get(3)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWebEngineView::resizeEvent(a0); }
/*@QWebEngineView_v_resizeEvent*/ void b_resizeEvent(void*a0) { QWebEngineView::resizeEvent((QResizeEvent*)a0); }
/*@QWebEngineView_v_moveEvent*/ void moveEvent(QMoveEvent *a0) override { if(auto k=h.get(29)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWebEngineView::moveEvent(a0); }
/*@QWebEngineView_v_moveEvent*/ void b_moveEvent(void*a0) { QWebEngineView::moveEvent((QMoveEvent*)a0); }
/*@QWebEngineView_v_paintEvent*/ void paintEvent(QPaintEvent *a0) override { if(auto k=h.get(8)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWebEngineView::paintEvent(a0); }
/*@QWebEngineView_v_paintEvent*/ void b_paintEvent(void*a0) { QWebEngineView::paintEvent((QPaintEvent*)a0); }
/*@QWebEngineView_v_leaveEvent*/ void leaveEvent(QEvent *a0) override { if(auto k=h.get(19)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWebEngineView::leaveEvent(a0); }
/*@QWebEngineView_v_leaveEvent*/ void b_leaveEvent(void*a0) { QWebEngineView::leaveEvent((QEvent*)a0); }
/*@QWebEngineView_v_enterEvent*/ void enterEvent(QEnterEvent *a0) override { if(auto k=h.get(18)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWebEngineView::enterEvent(a0); }
/*@QWebEngineView_v_enterEvent*/ void b_enterEvent(void*a0) { QWebEngineView::enterEvent((QEnterEvent*)a0); }
/*@QWebEngineView_v_keyPressEvent*/ void keyPressEvent(QKeyEvent *a0) override { if(auto k=h.get(21)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWebEngineView::keyPressEvent(a0); }
/*@QWebEngineView_v_keyPressEvent*/ void b_keyPressEvent(void*a0) { QWebEngineView::keyPressEvent((QKeyEvent*)a0); }
/*@QWebEngineView_v_wheelEvent*/ void wheelEvent(QWheelEvent *a0) override { if(auto k=h.get(11)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWebEngineView::wheelEvent(a0); }
/*@QWebEngineView_v_wheelEvent*/ void b_wheelEvent(void*a0) { QWebEngineView::wheelEvent((QWheelEvent*)a0); }
/*@QWebEngineView_v_mouseMoveEvent*/ void mouseMoveEvent(QMouseEvent *a0) override { if(auto k=h.get(9)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWebEngineView::mouseMoveEvent(a0); }
/*@QWebEngineView_v_mouseMoveEvent*/ void b_mouseMoveEvent(void*a0) { QWebEngineView::mouseMoveEvent((QMouseEvent*)a0); }
/*@QWebEngineView_v_mouseDoubleClickEvent*/ void mouseDoubleClickEvent(QMouseEvent *a0) override { if(auto k=h.get(23)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWebEngineView::mouseDoubleClickEvent(a0); }
/*@QWebEngineView_v_mouseDoubleClickEvent*/ void b_mouseDoubleClickEvent(void*a0) { QWebEngineView::mouseDoubleClickEvent((QMouseEvent*)a0); }
/*@QWebEngineView_v_mouseReleaseEvent*/ void mouseReleaseEvent(QMouseEvent *a0) override { if(auto k=h.get(22)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWebEngineView::mouseReleaseEvent(a0); }
/*@QWebEngineView_v_mouseReleaseEvent*/ void b_mouseReleaseEvent(void*a0) { QWebEngineView::mouseReleaseEvent((QMouseEvent*)a0); }
/*@QWebEngineView_v_mousePressEvent*/ void mousePressEvent(QMouseEvent *a0) override { if(auto k=h.get(20)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWebEngineView::mousePressEvent(a0); }
/*@QWebEngineView_v_mousePressEvent*/ void b_mousePressEvent(void*a0) { QWebEngineView::mousePressEvent((QMouseEvent*)a0); }
/*@QWebEngineView_v_minimumSizeHint*/ QSize minimumSizeHint() const override { if(auto k=h.get(13)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QWebEngineView::minimumSizeHint(); }
/*@QWebEngineView_v_minimumSizeHint*/ void* b_minimumSizeHint() { return new QSize(QWebEngineView::minimumSizeHint()); }
/*@QWebEngineView_v_eventFilter*/ bool eventFilter(QObject *a0, QEvent *a1) override { if(auto k=h.get(0)) { unsigned long long a[]={enc(a0), enc(a1)}; auto r=k->call(a,2); (void)r; return r!=0;  } return QWebEngineView::eventFilter(a0, a1); }
/*@QWebEngineView_v_eventFilter*/ int b_eventFilter(void*a0, void*a1) { return QWebEngineView::eventFilter((QObject*)a0, (QEvent*)a1)?1:0; }
};
/*@QWebEngineView_new*/ E void* q_QWebEngineView_new() { return reg(new L_QWebEngineView()); }
/*@QWebEngineView_reload*/ E void q_QWebEngineView_reload(void*self) { ((QWebEngineView*)self)->reload(); }
/*@QWebEngineView_back*/ E void q_QWebEngineView_back(void*self) { ((QWebEngineView*)self)->back(); }
/*@QWebEngineView_stop*/ E void q_QWebEngineView_stop(void*self) { ((QWebEngineView*)self)->stop(); }
/*@QWebEngineView_icon*/ E void* q_QWebEngineView_icon(void*self) { return new QIcon(((QWebEngineView*)self)->icon()); }
/*@QWebEngineView_settings*/ E void* q_QWebEngineView_settings(void*self) { return (void*)(((QWebEngineView*)self)->settings()); }
/*@QWebEngineView_sizeHint*/ E void* q_QWebEngineView_sizeHint(void*self) { return new QSize(((QWebEngineView*)self)->sizeHint()); }
/*@QWebEngineView_zoomFactor*/ E double q_QWebEngineView_zoomFactor(void*self) { return ((QWebEngineView*)self)->zoomFactor(); }
/*@QWebEngineView_selectedText*/ E void* q_QWebEngineView_selectedText(void*self) { return new QString(((QWebEngineView*)self)->selectedText()); }
/*@QWebEngineView_url*/ E void* q_QWebEngineView_url(void*self) { return new QUrl(((QWebEngineView*)self)->url()); }
/*@QWebEngineView_title*/ E void* q_QWebEngineView_title(void*self) { return new QString(((QWebEngineView*)self)->title()); }
/*@QWebEngineView_history*/ E void* q_QWebEngineView_history(void*self) { return reg((QObject*)(((QWebEngineView*)self)->history())); }
/*@QWebEngineView_page*/ E void* q_QWebEngineView_page(void*self) { return reg((QObject*)(((QWebEngineView*)self)->page())); }
/*@QWebEngineView_new_WebEnginePage*/ E void* q_QWebEngineView_new_WebEnginePage(void*a0) { return reg(new L_QWebEngineView((QWebEnginePage*)a0)); }
/*@QWebEngineView_new_WebEngineProfile*/ E void* q_QWebEngineView_new_WebEngineProfile(void*a0) { return reg(new L_QWebEngineView((QWebEngineProfile*)a0)); }
/*@QWebEngineView_new_Widget*/ E void* q_QWebEngineView_new_Widget(void*a0) { return reg(new L_QWebEngineView((QWidget*)a0)); }
/*@QWebEngineView_print*/ E void q_QWebEngineView_print(void*self, void*a0) { ((QWebEngineView*)self)->print((QPrinter*)a0); }
/*@QWebEngineView_printToPdf*/ E void q_QWebEngineView_printToPdf(void*self, const char*a0, size_t n0) { ((QWebEngineView*)self)->printToPdf(QString::fromUtf8(a0,n0)); }
/*@QWebEngineView_printToPdf_cb*/ E void q_QWebEngineView_printToPdf_cb(void*self, void*a0, CB f0, DR d0) { ((QWebEngineView*)self)->printToPdf(mk1<const QByteArray&>(a0,f0,d0)); }
/*@QWebEngineView_forPage*/ E void* q_QWebEngineView_forPage(void*a0) { return reg((QObject*)(QWebEngineView::forPage((QWebEnginePage*)a0))); }
/*@QWebEngineView_setZoomFactor*/ E void q_QWebEngineView_setZoomFactor(void*self, double a0) { ((QWebEngineView*)self)->setZoomFactor(a0); }
/*@QWebEngineView_setUrl*/ E void q_QWebEngineView_setUrl(void*self, void*a0) { ((QWebEngineView*)self)->setUrl(*(QUrl*)a0); }
/*@QWebEngineView_setHtml*/ E void q_QWebEngineView_setHtml(void*self, const char*a0, size_t n0) { ((QWebEngineView*)self)->setHtml(QString::fromUtf8(a0,n0)); }
/*@QWebEngineView_load*/ E void q_QWebEngineView_load(void*self, void*a0) { ((QWebEngineView*)self)->load(*(QUrl*)a0); }
/*@QWebEngineView_load_WebEngineHttpRequest*/ E void q_QWebEngineView_load_WebEngineHttpRequest(void*self, void*a0) { ((QWebEngineView*)self)->load(*(QWebEngineHttpRequest*)a0); }
/*@QWebEngineView_setPage*/ E void q_QWebEngineView_setPage(void*self, void*a0) { ((QWebEngineView*)self)->setPage((QWebEnginePage*)a0); }
/*@QWebEngineView_new_WebEnginePage_Widget*/ E void* q_QWebEngineView_new_WebEnginePage_Widget(void*a0, void*a1) { return reg(new L_QWebEngineView((QWebEnginePage*)a0, (QWidget*)a1)); }
/*@QWebEngineView_new_WebEngineProfile_Widget*/ E void* q_QWebEngineView_new_WebEngineProfile_Widget(void*a0, void*a1) { return reg(new L_QWebEngineView((QWebEngineProfile*)a0, (QWidget*)a1)); }
/*@QWebEngineView_setHtml_s_Url*/ E void q_QWebEngineView_setHtml_s_Url(void*self, const char*a0, size_t n0, void*a1) { ((QWebEngineView*)self)->setHtml(QString::fromUtf8(a0,n0), *(QUrl*)a1); }
/*@QWebEngineView_on_printFinished*/ E void q_QWebEngineView_on_printFinished(void*self, void*ctx, void*d, CB f, DR r) { sig(((QWebEngineView*)self), (&QWebEngineView::printFinished), ctx, mk1<bool>(d,f,r)); }
/*@QWebEngineView_on_pdfPrintingFinished*/ E void q_QWebEngineView_on_pdfPrintingFinished(void*self, void*ctx, void*d, CB f, DR r) { sig(((QWebEngineView*)self), (&QWebEngineView::pdfPrintingFinished), ctx, mk2<const QString&,bool>(d,f,r)); }
/*@QWebEngineView_on_renderProcessTerminated*/ E void q_QWebEngineView_on_renderProcessTerminated(void*self, void*ctx, void*d, CB f, DR r) { sig(((QWebEngineView*)self), (&QWebEngineView::renderProcessTerminated), ctx, mk2<QWebEnginePage::RenderProcessTerminationStatus,int>(d,f,r)); }
/*@QWebEngineView_on_iconChanged*/ E void q_QWebEngineView_on_iconChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QWebEngineView*)self), (&QWebEngineView::iconChanged), ctx, mk1<const QIcon&>(d,f,r)); }
/*@QWebEngineView_on_urlChanged*/ E void q_QWebEngineView_on_urlChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QWebEngineView*)self), (&QWebEngineView::urlChanged), ctx, mk1<const QUrl&>(d,f,r)); }
/*@QWebEngineView_on_titleChanged*/ E void q_QWebEngineView_on_titleChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QWebEngineView*)self), (&QWebEngineView::titleChanged), ctx, mk1<const QString&>(d,f,r)); }
/*@QWebEngineView_on_loadFinished*/ E void q_QWebEngineView_on_loadFinished(void*self, void*ctx, void*d, CB f, DR r) { sig(((QWebEngineView*)self), (&QWebEngineView::loadFinished), ctx, mk1<bool>(d,f,r)); }
/*@QWebEngineView_on_loadStarted*/ E void q_QWebEngineView_on_loadStarted(void*self, void*ctx, void*d, CB f, DR r) { sig(((QWebEngineView*)self), (&QWebEngineView::loadStarted), ctx, mk0(d,f,r)); }
/*@QWebEngineView_v_closeEvent*/ E void q_QWebEngineView_v_closeEvent(void*self, void*a0) { return ((L_QWebEngineView*)self)->b_closeEvent(a0); }
/*@QWebEngineView_v_closeEvent*/ E void q_QWebEngineView_v_closeEvent_set(void*self, void*d, CR f, DR r) { ((L_QWebEngineView*)self)->h.set(4, d, f, r); }
/*@QWebEngineView_v_dropEvent*/ E void q_QWebEngineView_v_dropEvent(void*self, void*a0) { return ((L_QWebEngineView*)self)->b_dropEvent(a0); }
/*@QWebEngineView_v_dropEvent*/ E void q_QWebEngineView_v_dropEvent_set(void*self, void*d, CR f, DR r) { ((L_QWebEngineView*)self)->h.set(17, d, f, r); }
/*@QWebEngineView_v_dragMoveEvent*/ E void q_QWebEngineView_v_dragMoveEvent(void*self, void*a0) { return ((L_QWebEngineView*)self)->b_dragMoveEvent(a0); }
/*@QWebEngineView_v_dragMoveEvent*/ E void q_QWebEngineView_v_dragMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QWebEngineView*)self)->h.set(15, d, f, r); }
/*@QWebEngineView_v_dragLeaveEvent*/ E void q_QWebEngineView_v_dragLeaveEvent(void*self, void*a0) { return ((L_QWebEngineView*)self)->b_dragLeaveEvent(a0); }
/*@QWebEngineView_v_dragLeaveEvent*/ E void q_QWebEngineView_v_dragLeaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QWebEngineView*)self)->h.set(16, d, f, r); }
/*@QWebEngineView_v_dragEnterEvent*/ E void q_QWebEngineView_v_dragEnterEvent(void*self, void*a0) { return ((L_QWebEngineView*)self)->b_dragEnterEvent(a0); }
/*@QWebEngineView_v_dragEnterEvent*/ E void q_QWebEngineView_v_dragEnterEvent_set(void*self, void*d, CR f, DR r) { ((L_QWebEngineView*)self)->h.set(14, d, f, r); }
/*@QWebEngineView_v_hideEvent*/ E void q_QWebEngineView_v_hideEvent(void*self, void*a0) { return ((L_QWebEngineView*)self)->b_hideEvent(a0); }
/*@QWebEngineView_v_hideEvent*/ E void q_QWebEngineView_v_hideEvent_set(void*self, void*d, CR f, DR r) { ((L_QWebEngineView*)self)->h.set(10, d, f, r); }
/*@QWebEngineView_v_showEvent*/ E void q_QWebEngineView_v_showEvent(void*self, void*a0) { return ((L_QWebEngineView*)self)->b_showEvent(a0); }
/*@QWebEngineView_v_showEvent*/ E void q_QWebEngineView_v_showEvent_set(void*self, void*d, CR f, DR r) { ((L_QWebEngineView*)self)->h.set(5, d, f, r); }
/*@QWebEngineView_v_event*/ E int q_QWebEngineView_v_event(void*self, void*a0) { return ((L_QWebEngineView*)self)->b_event(a0); }
/*@QWebEngineView_v_event*/ E void q_QWebEngineView_v_event_set(void*self, void*d, CR f, DR r) { ((L_QWebEngineView*)self)->h.set(25, d, f, r); }
/*@QWebEngineView_v_contextMenuEvent*/ E void q_QWebEngineView_v_contextMenuEvent(void*self, void*a0) { return ((L_QWebEngineView*)self)->b_contextMenuEvent(a0); }
/*@QWebEngineView_v_contextMenuEvent*/ E void q_QWebEngineView_v_contextMenuEvent_set(void*self, void*d, CR f, DR r) { ((L_QWebEngineView*)self)->h.set(6, d, f, r); }
/*@QWebEngineView_v_createWindow*/ E void* q_QWebEngineView_v_createWindow(void*self, long long a0) { return ((L_QWebEngineView*)self)->b_createWindow(a0); }
/*@QWebEngineView_v_createWindow*/ E void q_QWebEngineView_v_createWindow_set(void*self, void*d, CR f, DR r) { ((L_QWebEngineView*)self)->h.set(7, d, f, r); }
/*@QWebEngineView_v_sizeHint*/ E void* q_QWebEngineView_v_sizeHint(void*self) { return ((L_QWebEngineView*)self)->b_sizeHint(); }
/*@QWebEngineView_v_sizeHint*/ E void q_QWebEngineView_v_sizeHint_set(void*self, void*d, CR f, DR r) { ((L_QWebEngineView*)self)->h.set(12, d, f, r); }
/*@QWebEngineView_v_changeEvent*/ E void q_QWebEngineView_v_changeEvent(void*self, void*a0) { return ((L_QWebEngineView*)self)->b_changeEvent(a0); }
/*@QWebEngineView_v_changeEvent*/ E void q_QWebEngineView_v_changeEvent_set(void*self, void*d, CR f, DR r) { ((L_QWebEngineView*)self)->h.set(30, d, f, r); }
/*@QWebEngineView_v_resizeEvent*/ E void q_QWebEngineView_v_resizeEvent(void*self, void*a0) { return ((L_QWebEngineView*)self)->b_resizeEvent(a0); }
/*@QWebEngineView_v_resizeEvent*/ E void q_QWebEngineView_v_resizeEvent_set(void*self, void*d, CR f, DR r) { ((L_QWebEngineView*)self)->h.set(3, d, f, r); }
/*@QWebEngineView_v_moveEvent*/ E void q_QWebEngineView_v_moveEvent(void*self, void*a0) { return ((L_QWebEngineView*)self)->b_moveEvent(a0); }
/*@QWebEngineView_v_moveEvent*/ E void q_QWebEngineView_v_moveEvent_set(void*self, void*d, CR f, DR r) { ((L_QWebEngineView*)self)->h.set(29, d, f, r); }
/*@QWebEngineView_v_paintEvent*/ E void q_QWebEngineView_v_paintEvent(void*self, void*a0) { return ((L_QWebEngineView*)self)->b_paintEvent(a0); }
/*@QWebEngineView_v_paintEvent*/ E void q_QWebEngineView_v_paintEvent_set(void*self, void*d, CR f, DR r) { ((L_QWebEngineView*)self)->h.set(8, d, f, r); }
/*@QWebEngineView_v_leaveEvent*/ E void q_QWebEngineView_v_leaveEvent(void*self, void*a0) { return ((L_QWebEngineView*)self)->b_leaveEvent(a0); }
/*@QWebEngineView_v_leaveEvent*/ E void q_QWebEngineView_v_leaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QWebEngineView*)self)->h.set(19, d, f, r); }
/*@QWebEngineView_v_enterEvent*/ E void q_QWebEngineView_v_enterEvent(void*self, void*a0) { return ((L_QWebEngineView*)self)->b_enterEvent(a0); }
/*@QWebEngineView_v_enterEvent*/ E void q_QWebEngineView_v_enterEvent_set(void*self, void*d, CR f, DR r) { ((L_QWebEngineView*)self)->h.set(18, d, f, r); }
/*@QWebEngineView_v_keyPressEvent*/ E void q_QWebEngineView_v_keyPressEvent(void*self, void*a0) { return ((L_QWebEngineView*)self)->b_keyPressEvent(a0); }
/*@QWebEngineView_v_keyPressEvent*/ E void q_QWebEngineView_v_keyPressEvent_set(void*self, void*d, CR f, DR r) { ((L_QWebEngineView*)self)->h.set(21, d, f, r); }
/*@QWebEngineView_v_wheelEvent*/ E void q_QWebEngineView_v_wheelEvent(void*self, void*a0) { return ((L_QWebEngineView*)self)->b_wheelEvent(a0); }
/*@QWebEngineView_v_wheelEvent*/ E void q_QWebEngineView_v_wheelEvent_set(void*self, void*d, CR f, DR r) { ((L_QWebEngineView*)self)->h.set(11, d, f, r); }
/*@QWebEngineView_v_mouseMoveEvent*/ E void q_QWebEngineView_v_mouseMoveEvent(void*self, void*a0) { return ((L_QWebEngineView*)self)->b_mouseMoveEvent(a0); }
/*@QWebEngineView_v_mouseMoveEvent*/ E void q_QWebEngineView_v_mouseMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QWebEngineView*)self)->h.set(9, d, f, r); }
/*@QWebEngineView_v_mouseDoubleClickEvent*/ E void q_QWebEngineView_v_mouseDoubleClickEvent(void*self, void*a0) { return ((L_QWebEngineView*)self)->b_mouseDoubleClickEvent(a0); }
/*@QWebEngineView_v_mouseDoubleClickEvent*/ E void q_QWebEngineView_v_mouseDoubleClickEvent_set(void*self, void*d, CR f, DR r) { ((L_QWebEngineView*)self)->h.set(23, d, f, r); }
/*@QWebEngineView_v_mouseReleaseEvent*/ E void q_QWebEngineView_v_mouseReleaseEvent(void*self, void*a0) { return ((L_QWebEngineView*)self)->b_mouseReleaseEvent(a0); }
/*@QWebEngineView_v_mouseReleaseEvent*/ E void q_QWebEngineView_v_mouseReleaseEvent_set(void*self, void*d, CR f, DR r) { ((L_QWebEngineView*)self)->h.set(22, d, f, r); }
/*@QWebEngineView_v_mousePressEvent*/ E void q_QWebEngineView_v_mousePressEvent(void*self, void*a0) { return ((L_QWebEngineView*)self)->b_mousePressEvent(a0); }
/*@QWebEngineView_v_mousePressEvent*/ E void q_QWebEngineView_v_mousePressEvent_set(void*self, void*d, CR f, DR r) { ((L_QWebEngineView*)self)->h.set(20, d, f, r); }
/*@QWebEngineView_v_minimumSizeHint*/ E void* q_QWebEngineView_v_minimumSizeHint(void*self) { return ((L_QWebEngineView*)self)->b_minimumSizeHint(); }
/*@QWebEngineView_v_minimumSizeHint*/ E void q_QWebEngineView_v_minimumSizeHint_set(void*self, void*d, CR f, DR r) { ((L_QWebEngineView*)self)->h.set(13, d, f, r); }
/*@QWebEngineView_v_eventFilter*/ E int q_QWebEngineView_v_eventFilter(void*self, void*a0, void*a1) { return ((L_QWebEngineView*)self)->b_eventFilter(a0, a1); }
/*@QWebEngineView_v_eventFilter*/ E void q_QWebEngineView_v_eventFilter_set(void*self, void*d, CR f, DR r) { ((L_QWebEngineView*)self)->h.set(0, d, f, r); }
