// Wygenerowane przez gen.py – nie edytować.
#include "most.h"
class L_QObject : public QObject { public: using QObject::QObject; Hooks h;
/*@QObject_v_eventFilter*/ bool eventFilter(QObject *a0, QEvent *a1) override { if(auto k=h.get(0)) { unsigned long long a[]={enc(a0), enc(a1)}; auto r=k->call(a,2); (void)r; return r!=0;  } return QObject::eventFilter(a0, a1); }
/*@QObject_v_eventFilter*/ int b_eventFilter(void*a0, void*a1) { return QObject::eventFilter((QObject*)a0, (QEvent*)a1)?1:0; }
/*@QObject_v_event*/ bool event(QEvent *a0) override { if(auto k=h.get(25)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r; return r!=0;  } return QObject::event(a0); }
/*@QObject_v_event*/ int b_event(void*a0) { return QObject::event((QEvent*)a0)?1:0; }
};
/*@QObject_new*/ E void* q_QObject_new() { return reg(new L_QObject()); }
/*@QObject_disconnect*/ E void q_QObject_disconnect(void*self) { ((QObject*)self)->disconnect(); }
/*@QObject_deleteLater*/ E void q_QObject_deleteLater(void*self) { ((QObject*)self)->deleteLater(); }
/*@QObject_parent*/ E void* q_QObject_parent(void*self) { return reg((QObject*)(((QObject*)self)->parent())); }
/*@QObject_objectName*/ E void* q_QObject_objectName(void*self) { return new QString(((QObject*)self)->objectName()); }
/*@QObject_new_Object*/ E void* q_QObject_new_Object(void*a0) { return reg(new L_QObject((QObject*)a0)); }
/*@QObject_property*/ E void* q_QObject_property(void*self, const char*a0, size_t n0) { return new QString(tojson(((QObject*)self)->property(Str{QByteArray(a0,n0)}))); }
/*@QObject_removeEventFilter*/ E void q_QObject_removeEventFilter(void*self, void*a0) { ((QObject*)self)->removeEventFilter((QObject*)a0); }
/*@QObject_installEventFilter*/ E void q_QObject_installEventFilter(void*self, void*a0) { ((QObject*)self)->installEventFilter((QObject*)a0); }
/*@QObject_setParent*/ E void q_QObject_setParent(void*self, void*a0) { ((QObject*)self)->setParent((QObject*)a0); }
/*@QObject_blockSignals*/ E int q_QObject_blockSignals(void*self, int a0) { return ((QObject*)self)->blockSignals((a0!=0))?1:0; }
/*@QObject_setObjectName*/ E void q_QObject_setObjectName(void*self, const char*a0, size_t n0) { ((QObject*)self)->setObjectName(QByteArray(a0,n0)); }
/*@QObject_setProperty*/ E int q_QObject_setProperty(void*self, const char*a0, size_t n0, const char*a1, size_t n1) { return ((QObject*)self)->setProperty(Str{QByteArray(a0,n0)}, fromjson(a1,n1))?1:0; }
/*@QObject_on_destroyed*/ E void q_QObject_on_destroyed(void*self, void*ctx, void*d, CB f, DR r) { sig(((QObject*)self), (&QObject::destroyed), ctx, mk1<QObject*>(d,f,r)); }
/*@QObject_v_eventFilter*/ E int q_QObject_v_eventFilter(void*self, void*a0, void*a1) { return ((L_QObject*)self)->b_eventFilter(a0, a1); }
/*@QObject_v_eventFilter*/ E void q_QObject_v_eventFilter_set(void*self, void*d, CR f, DR r) { ((L_QObject*)self)->h.set(0, d, f, r); }
/*@QObject_v_event*/ E int q_QObject_v_event(void*self, void*a0) { return ((L_QObject*)self)->b_event(a0); }
/*@QObject_v_event*/ E void q_QObject_v_event_set(void*self, void*d, CR f, DR r) { ((L_QObject*)self)->h.set(25, d, f, r); }
/*@QAbstractAnimation_stop*/ E void q_QAbstractAnimation_stop(void*self) { ((QAbstractAnimation*)self)->stop(); }
/*@QAbstractAnimation_pause*/ E void q_QAbstractAnimation_pause(void*self) { ((QAbstractAnimation*)self)->pause(); }
/*@QAbstractAnimation_start*/ E void q_QAbstractAnimation_start(void*self) { ((QAbstractAnimation*)self)->start(); }
/*@QAbstractAnimation_state*/ E long long q_QAbstractAnimation_state(void*self) { return (long long)(((QAbstractAnimation*)self)->state()); }
/*@QAbstractAnimation_start_DeletionPolicy*/ E void q_QAbstractAnimation_start_DeletionPolicy(void*self, long long a0) { ((QAbstractAnimation*)self)->start(static_cast<QAbstractAnimation::DeletionPolicy>(a0)); }
/*@QAbstractAnimation_on_stateChanged*/ E void q_QAbstractAnimation_on_stateChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QAbstractAnimation*)self), (&QAbstractAnimation::stateChanged), ctx, mk2<QAbstractAnimation::State,QAbstractAnimation::State>(d,f,r)); }
/*@QAbstractAnimation_on_finished*/ E void q_QAbstractAnimation_on_finished(void*self, void*ctx, void*d, CB f, DR r) { sig(((QAbstractAnimation*)self), (&QAbstractAnimation::finished), ctx, mk0(d,f,r)); }
/*@QModelIndex_new*/ E void* q_QModelIndex_new() { return new QModelIndex(); }
/*@QModelIndex_parent*/ E void* q_QModelIndex_parent(void*self) { return new QModelIndex(((QModelIndex*)self)->parent()); }
/*@QModelIndex_isValid*/ E int q_QModelIndex_isValid(void*self) { return ((QModelIndex*)self)->isValid()?1:0; }
/*@QModelIndex_model*/ E void* q_QModelIndex_model(void*self) { return reg((QObject*)(((QModelIndex*)self)->model())); }
/*@QModelIndex_flags*/ E long long q_QModelIndex_flags(void*self) { return (long long)(((QModelIndex*)self)->flags()); }
/*@QModelIndex_data*/ E void* q_QModelIndex_data(void*self) { return new QString(tojson(((QModelIndex*)self)->data())); }
/*@QModelIndex_row*/ E long long q_QModelIndex_row(void*self) { return (long long)(((QModelIndex*)self)->row()); }
/*@QModelIndex_new_ModelIndex*/ E void* q_QModelIndex_new_ModelIndex(void*a0) { return new QModelIndex(*(QModelIndex*)a0); }
/*@QModelIndex_data_i*/ E void* q_QModelIndex_data_i(void*self, long long a0) { return new QString(tojson(((QModelIndex*)self)->data((int)a0))); }
/*@QModelIndex_clone*/ E void* q_QModelIndex_clone(void*p) { return new QModelIndex(*(QModelIndex*)p); }
/*@QModelIndex_drop*/ E void q_QModelIndex_drop(void*p) { delete (QModelIndex*)p; }
/*@QAbstractItemModel_submit*/ E int q_QAbstractItemModel_submit(void*self) { return ((QAbstractItemModel*)self)->submit()?1:0; }
/*@QAbstractItemModel_rowCount*/ E long long q_QAbstractItemModel_rowCount(void*self) { return (long long)(((QAbstractItemModel*)self)->rowCount()); }
/*@QAbstractItemModel_parent*/ E void* q_QAbstractItemModel_parent(void*self) { return reg((QObject*)(((QAbstractItemModel*)self)->parent())); }
/*@QAbstractItemModel_sort*/ E void q_QAbstractItemModel_sort(void*self, long long a0) { ((QAbstractItemModel*)self)->sort((int)a0); }
/*@QAbstractItemModel_flags*/ E long long q_QAbstractItemModel_flags(void*self, void*a0) { return (long long)(((QAbstractItemModel*)self)->flags(*(QModelIndex*)a0)); }
/*@QAbstractItemModel_data*/ E void* q_QAbstractItemModel_data(void*self, void*a0) { return new QString(tojson(((QAbstractItemModel*)self)->data(*(QModelIndex*)a0))); }
/*@QAbstractItemModel_rowCount_ModelIndex*/ E long long q_QAbstractItemModel_rowCount_ModelIndex(void*self, void*a0) { return (long long)(((QAbstractItemModel*)self)->rowCount(*(QModelIndex*)a0)); }
/*@QAbstractItemModel_parent_ModelIndex*/ E void* q_QAbstractItemModel_parent_ModelIndex(void*self, void*a0) { return new QModelIndex(((QAbstractItemModel*)self)->parent(*(QModelIndex*)a0)); }
/*@QAbstractItemModel_sort_i_SortOrder*/ E void q_QAbstractItemModel_sort_i_SortOrder(void*self, long long a0, long long a1) { ((QAbstractItemModel*)self)->sort((int)a0, static_cast<Qt::SortOrder>(a1)); }
/*@QAbstractItemModel_setData*/ E int q_QAbstractItemModel_setData(void*self, void*a0, const char*a1, size_t n1) { return ((QAbstractItemModel*)self)->setData(*(QModelIndex*)a0, fromjson(a1,n1))?1:0; }
/*@QAbstractItemModel_data_ModelIndex_i*/ E void* q_QAbstractItemModel_data_ModelIndex_i(void*self, void*a0, long long a1) { return new QString(tojson(((QAbstractItemModel*)self)->data(*(QModelIndex*)a0, (int)a1))); }
/*@QAbstractItemModel_index*/ E void* q_QAbstractItemModel_index(void*self, long long a0, long long a1) { return new QModelIndex(((QAbstractItemModel*)self)->index((int)a0, (int)a1)); }
/*@QAbstractItemModel_match*/ E void* q_QAbstractItemModel_match(void*self, void*a0, long long a1, const char*a2, size_t n2) { return packvals(((QAbstractItemModel*)self)->match(*(QModelIndex*)a0, (int)a1, fromjson(a2,n2))); }
/*@QAbstractItemModel_setData_ModelIndex_v_i*/ E int q_QAbstractItemModel_setData_ModelIndex_v_i(void*self, void*a0, const char*a1, size_t n1, long long a2) { return ((QAbstractItemModel*)self)->setData(*(QModelIndex*)a0, fromjson(a1,n1), (int)a2)?1:0; }
/*@QAbstractItemModel_index_i_i_ModelIndex*/ E void* q_QAbstractItemModel_index_i_i_ModelIndex(void*self, long long a0, long long a1, void*a2) { return new QModelIndex(((QAbstractItemModel*)self)->index((int)a0, (int)a1, *(QModelIndex*)a2)); }
/*@QAbstractItemModel_match_ModelIndex_i_v_i*/ E void* q_QAbstractItemModel_match_ModelIndex_i_v_i(void*self, void*a0, long long a1, const char*a2, size_t n2, long long a3) { return packvals(((QAbstractItemModel*)self)->match(*(QModelIndex*)a0, (int)a1, fromjson(a2,n2), (int)a3)); }
/*@QAbstractItemModel_match_ModelIndex_i_v_i_MatchFlag*/ E void* q_QAbstractItemModel_match_ModelIndex_i_v_i_MatchFlag(void*self, void*a0, long long a1, const char*a2, size_t n2, long long a3, long long a4) { return packvals(((QAbstractItemModel*)self)->match(*(QModelIndex*)a0, (int)a1, fromjson(a2,n2), (int)a3, static_cast<Qt::MatchFlag>(a4))); }
/*@QAbstractItemModel_on_rowsMoved*/ E void q_QAbstractItemModel_on_rowsMoved(void*self, void*ctx, void*d, CB f, DR r) { sig(((QAbstractItemModel*)self), (&QAbstractItemModel::rowsMoved), ctx, mk5<const QModelIndex&,int,int,const QModelIndex&,int>(d,f,r)); }
/*@QIODevice_errorString*/ E void* q_QIODevice_errorString(void*self) { return new QString(((QIODevice*)self)->errorString()); }
/*@QIODevice_readAll*/ E void* q_QIODevice_readAll(void*self) { return new QByteArray(((QIODevice*)self)->readAll()); }
/*@QIODevice_reset*/ E int q_QIODevice_reset(void*self) { return ((QIODevice*)self)->reset()?1:0; }
/*@QIODevice_size*/ E long long q_QIODevice_size(void*self) { return (long long)(((QIODevice*)self)->size()); }
/*@QIODevice_pos*/ E long long q_QIODevice_pos(void*self) { return (long long)(((QIODevice*)self)->pos()); }
/*@QIODevice_close*/ E void q_QIODevice_close(void*self) { ((QIODevice*)self)->close(); }
/*@QIODevice_waitForBytesWritten*/ E int q_QIODevice_waitForBytesWritten(void*self, long long a0) { return ((QIODevice*)self)->waitForBytesWritten((int)a0)?1:0; }
/*@QIODevice_skip*/ E long long q_QIODevice_skip(void*self, long long a0) { return (long long)(((QIODevice*)self)->skip((int)a0)); }
/*@QIODevice_peek*/ E void* q_QIODevice_peek(void*self, long long a0) { return new QByteArray(((QIODevice*)self)->peek((int)a0)); }
/*@QIODevice_read*/ E void* q_QIODevice_read(void*self, long long a0) { return new QByteArray(((QIODevice*)self)->read((int)a0)); }
/*@QIODevice_open*/ E int q_QIODevice_open(void*self, long long a0) { return ((QIODevice*)self)->open(static_cast<QIODeviceBase::OpenModeFlag>(a0))?1:0; }
/*@QIODevice_on_readyRead*/ E void q_QIODevice_on_readyRead(void*self, void*ctx, void*d, CB f, DR r) { sig(((QIODevice*)self), (&QIODevice::readyRead), ctx, mk0(d,f,r)); }
/*@QBuffer_new*/ E void* q_QBuffer_new() { return reg(new QBuffer()); }
/*@QBuffer_pos*/ E long long q_QBuffer_pos(void*self) { return (long long)(((QBuffer*)self)->pos()); }
/*@QBuffer_size*/ E long long q_QBuffer_size(void*self) { return (long long)(((QBuffer*)self)->size()); }
/*@QBuffer_close*/ E void q_QBuffer_close(void*self) { ((QBuffer*)self)->close(); }
/*@QBuffer_data*/ E void* q_QBuffer_data(void*self) { return new QByteArray(((QBuffer*)self)->data()); }
/*@QBuffer_new_Object*/ E void* q_QBuffer_new_Object(void*a0) { return reg(new QBuffer((QObject*)a0)); }
/*@QBuffer_open*/ E int q_QBuffer_open(void*self, long long a0) { return ((QBuffer*)self)->open(static_cast<QIODeviceBase::OpenModeFlag>(a0))?1:0; }
/*@QBuffer_setData*/ E void q_QBuffer_setData(void*self, const char*a0, size_t n0) { ((QBuffer*)self)->setData(QByteArray(a0,n0)); }
/*@QCoreApplication_exit*/ E void q_QCoreApplication_exit() { QCoreApplication::exit(); }
/*@QCoreApplication_quit*/ E void q_QCoreApplication_quit() { QCoreApplication::quit(); }
/*@QCoreApplication_closingDown*/ E int q_QCoreApplication_closingDown() { return QCoreApplication::closingDown()?1:0; }
/*@QCoreApplication_processEvents*/ E void q_QCoreApplication_processEvents() { QCoreApplication::processEvents(); }
/*@QCoreApplication_exec*/ E long long q_QCoreApplication_exec() { return (long long)(QCoreApplication::exec()); }
/*@QCoreApplication_instance*/ E void* q_QCoreApplication_instance() { return reg((QObject*)(QCoreApplication::instance())); }
/*@QCoreApplication_exit_i*/ E void q_QCoreApplication_exit_i(long long a0) { QCoreApplication::exit((int)a0); }
/*@QCoreApplication_testAttribute*/ E int q_QCoreApplication_testAttribute(long long a0) { return QCoreApplication::testAttribute(static_cast<Qt::ApplicationAttribute>(a0))?1:0; }
/*@QCoreApplication_setAttribute*/ E void q_QCoreApplication_setAttribute(long long a0) { QCoreApplication::setAttribute(static_cast<Qt::ApplicationAttribute>(a0)); }
/*@QCoreApplication_processEvents_ProcessEventsFlag*/ E void q_QCoreApplication_processEvents_ProcessEventsFlag(long long a0) { QCoreApplication::processEvents(static_cast<QEventLoop::ProcessEventsFlag>(a0)); }
/*@QCoreApplication_setApplicationName*/ E void q_QCoreApplication_setApplicationName(const char*a0, size_t n0) { QCoreApplication::setApplicationName(QString::fromUtf8(a0,n0)); }
/*@QCoreApplication_setAttribute_ApplicationAttribute_b*/ E void q_QCoreApplication_setAttribute_ApplicationAttribute_b(long long a0, int a1) { QCoreApplication::setAttribute(static_cast<Qt::ApplicationAttribute>(a0), (a1!=0)); }
/*@QCoreApplication_translate*/ E void* q_QCoreApplication_translate(const char*a0, size_t n0, const char*a1, size_t n1) { return new QString(QCoreApplication::translate(Str{QByteArray(a0,n0)}, Str{QByteArray(a1,n1)})); }
/*@QCoreApplication_notify*/ E int q_QCoreApplication_notify(void*self, void*a0, void*a1) { return ((QCoreApplication*)self)->notify((QObject*)a0, (QEvent*)a1)?1:0; }
/*@QCoreApplication_postEvent*/ E void q_QCoreApplication_postEvent(void*a0, void*a1) { QCoreApplication::postEvent((QObject*)a0, (QEvent*)a1); }
/*@QCoreApplication_processEvents_ProcessEventsFlag_i*/ E void q_QCoreApplication_processEvents_ProcessEventsFlag_i(long long a0, long long a1) { QCoreApplication::processEvents(static_cast<QEventLoop::ProcessEventsFlag>(a0), (int)a1); }
/*@QCoreApplication_translate_s_s_s*/ E void* q_QCoreApplication_translate_s_s_s(const char*a0, size_t n0, const char*a1, size_t n1, const char*a2, size_t n2) { return new QString(QCoreApplication::translate(Str{QByteArray(a0,n0)}, Str{QByteArray(a1,n1)}, Str{QByteArray(a2,n2)})); }
/*@QCoreApplication_postEvent_Object_Event_i*/ E void q_QCoreApplication_postEvent_Object_Event_i(void*a0, void*a1, long long a2) { QCoreApplication::postEvent((QObject*)a0, (QEvent*)a1, (int)a2); }
/*@QCoreApplication_translate_s_s_s_i*/ E void* q_QCoreApplication_translate_s_s_s_i(const char*a0, size_t n0, const char*a1, size_t n1, const char*a2, size_t n2, long long a3) { return new QString(QCoreApplication::translate(Str{QByteArray(a0,n0)}, Str{QByteArray(a1,n1)}, Str{QByteArray(a2,n2)}, AnyInt{a3})); }
/*@QCoreApplication_on_aboutToQuit*/ E void q_QCoreApplication_on_aboutToQuit(void*self, void*ctx, void*d, CB f, DR r) { sig(((QCoreApplication*)self), (&QCoreApplication::aboutToQuit), ctx, mk0(d,f,r)); }
/*@QEvent_ignore*/ E void q_QEvent_ignore(void*self) { ((QEvent*)self)->ignore(); }
/*@QEvent_accept*/ E void q_QEvent_accept(void*self) { ((QEvent*)self)->accept(); }
/*@QEvent_type*/ E long long q_QEvent_type(void*self) { return (long long)(((QEvent*)self)->type()); }
/*@QEvent_new*/ E void* q_QEvent_new(long long a0) { return new QEvent(static_cast<QEvent::Type>(a0)); }
/*@QEvent_delete*/ E void q_QEvent_delete(void*p) { delete (QEvent*)p; }
/*@QDateTime_new*/ E void* q_QDateTime_new() { return new QDateTime(); }
/*@QDateTime_currentDateTime*/ E void* q_QDateTime_currentDateTime() { return new QDateTime(QDateTime::currentDateTime()); }
/*@QDateTime_toString*/ E void* q_QDateTime_toString(void*self) { return new QString(((QDateTime*)self)->toString()); }
/*@QDateTime_isValid*/ E int q_QDateTime_isValid(void*self) { return ((QDateTime*)self)->isValid()?1:0; }
/*@QDateTime_isNull*/ E int q_QDateTime_isNull(void*self) { return ((QDateTime*)self)->isNull()?1:0; }
/*@QDateTime_new_DateTime*/ E void* q_QDateTime_new_DateTime(void*a0) { return new QDateTime(*(QDateTime*)a0); }
/*@QDateTime_toTimeZone*/ E void* q_QDateTime_toTimeZone(void*self, void*a0) { return new QDateTime(((QDateTime*)self)->toTimeZone(*(QTimeZone*)a0)); }
/*@QDateTime_swap*/ E void q_QDateTime_swap(void*self, void*a0) { ((QDateTime*)self)->swap(*(QDateTime*)a0); }
/*@QDateTime_fromString*/ E void* q_QDateTime_fromString(const char*a0, size_t n0) { return new QDateTime(QDateTime::fromString(QString::fromUtf8(a0,n0))); }
/*@QDateTime_currentDateTime_TimeZone*/ E void* q_QDateTime_currentDateTime_TimeZone(void*a0) { return new QDateTime(QDateTime::currentDateTime(*(QTimeZone*)a0)); }
/*@QDateTime_secsTo*/ E long long q_QDateTime_secsTo(void*self, void*a0) { return (long long)(((QDateTime*)self)->secsTo(*(QDateTime*)a0)); }
/*@QDateTime_addDays*/ E void* q_QDateTime_addDays(void*self, long long a0) { return new QDateTime(((QDateTime*)self)->addDays((int)a0)); }
/*@QDateTime_toString_s*/ E void* q_QDateTime_toString_s(void*self, const char*a0, size_t n0) { return new QString(((QDateTime*)self)->toString(QString::fromUtf8(a0,n0))); }
/*@QDateTime_toString_DateFormat*/ E void* q_QDateTime_toString_DateFormat(void*self, long long a0) { return new QString(((QDateTime*)self)->toString(static_cast<Qt::DateFormat>(a0))); }
/*@QDateTime_fromString_s_DateFormat*/ E void* q_QDateTime_fromString_s_DateFormat(const char*a0, size_t n0, long long a1) { return new QDateTime(QDateTime::fromString(QString::fromUtf8(a0,n0), static_cast<Qt::DateFormat>(a1))); }
/*@QDateTime_fromString_s_s*/ E void* q_QDateTime_fromString_s_s(const char*a0, size_t n0, const char*a1, size_t n1) { return new QDateTime(QDateTime::fromString(QString::fromUtf8(a0,n0), QString::fromUtf8(a1,n1))); }
/*@QDateTime_fromString_s_s_i*/ E void* q_QDateTime_fromString_s_s_i(const char*a0, size_t n0, const char*a1, size_t n1, long long a2) { return new QDateTime(QDateTime::fromString(QString::fromUtf8(a0,n0), QString::fromUtf8(a1,n1), (int)a2)); }
/*@QDateTime_clone*/ E void* q_QDateTime_clone(void*p) { return new QDateTime(*(QDateTime*)p); }
/*@QDateTime_drop*/ E void q_QDateTime_drop(void*p) { delete (QDateTime*)p; }
/*@QEasingCurve_new*/ E void* q_QEasingCurve_new() { return new QEasingCurve(); }
/*@QEasingCurve_type*/ E long long q_QEasingCurve_type(void*self) { return (long long)(((QEasingCurve*)self)->type()); }
/*@QEasingCurve_new_Type*/ E void* q_QEasingCurve_new_Type(long long a0) { return new QEasingCurve(static_cast<QEasingCurve::Type>(a0)); }
/*@QEasingCurve_new_EasingCurve*/ E void* q_QEasingCurve_new_EasingCurve(void*a0) { return new QEasingCurve(*(QEasingCurve*)a0); }
/*@QEasingCurve_swap*/ E void q_QEasingCurve_swap(void*self, void*a0) { ((QEasingCurve*)self)->swap(*(QEasingCurve*)a0); }
/*@QEasingCurve_valueForProgress*/ E double q_QEasingCurve_valueForProgress(void*self, double a0) { return ((QEasingCurve*)self)->valueForProgress(a0); }
/*@QEasingCurve_clone*/ E void* q_QEasingCurve_clone(void*p) { return new QEasingCurve(*(QEasingCurve*)p); }
/*@QEasingCurve_drop*/ E void q_QEasingCurve_drop(void*p) { delete (QEasingCurve*)p; }
/*@QElapsedTimer_new*/ E void* q_QElapsedTimer_new() { return new QElapsedTimer(); }
/*@QElapsedTimer_nsecsElapsed*/ E long long q_QElapsedTimer_nsecsElapsed(void*self) { return (long long)(((QElapsedTimer*)self)->nsecsElapsed()); }
/*@QElapsedTimer_elapsed*/ E long long q_QElapsedTimer_elapsed(void*self) { return (long long)(((QElapsedTimer*)self)->elapsed()); }
/*@QElapsedTimer_isValid*/ E int q_QElapsedTimer_isValid(void*self) { return ((QElapsedTimer*)self)->isValid()?1:0; }
/*@QElapsedTimer_start*/ E void q_QElapsedTimer_start(void*self) { ((QElapsedTimer*)self)->start(); }
/*@QElapsedTimer_new_ElapsedTimer*/ E void* q_QElapsedTimer_new_ElapsedTimer(void*a0) { return new QElapsedTimer(*(QElapsedTimer*)a0); }
/*@QElapsedTimer_secsTo*/ E long long q_QElapsedTimer_secsTo(void*self, void*a0) { return (long long)(((QElapsedTimer*)self)->secsTo(*(QElapsedTimer*)a0)); }
/*@QElapsedTimer_clone*/ E void* q_QElapsedTimer_clone(void*p) { return new QElapsedTimer(*(QElapsedTimer*)p); }
/*@QElapsedTimer_drop*/ E void q_QElapsedTimer_drop(void*p) { delete (QElapsedTimer*)p; }
/*@QFileInfo_new*/ E void* q_QFileInfo_new() { return new QFileInfo(); }
/*@QFileInfo_stat*/ E void q_QFileInfo_stat(void*self) { ((QFileInfo*)self)->stat(); }
/*@QFileInfo_size*/ E long long q_QFileInfo_size(void*self) { return (long long)(((QFileInfo*)self)->size()); }
/*@QFileInfo_group*/ E void* q_QFileInfo_group(void*self) { return new QString(((QFileInfo*)self)->group()); }
/*@QFileInfo_owner*/ E void* q_QFileInfo_owner(void*self) { return new QString(((QFileInfo*)self)->owner()); }
/*@QFileInfo_path*/ E void* q_QFileInfo_path(void*self) { return new QString(((QFileInfo*)self)->path()); }
/*@QFileInfo_suffix*/ E void* q_QFileInfo_suffix(void*self) { return new QString(((QFileInfo*)self)->suffix()); }
/*@QFileInfo_refresh*/ E void q_QFileInfo_refresh(void*self) { ((QFileInfo*)self)->refresh(); }
/*@QFileInfo_exists*/ E int q_QFileInfo_exists(void*self) { return ((QFileInfo*)self)->exists()?1:0; }
/*@QFileInfo_new_s*/ E void* q_QFileInfo_new_s(const char*a0, size_t n0) { return new QFileInfo(QString::fromUtf8(a0,n0)); }
/*@QFileInfo_new_FileInfo*/ E void* q_QFileInfo_new_FileInfo(void*a0) { return new QFileInfo(*(QFileInfo*)a0); }
/*@QFileInfo_swap*/ E void q_QFileInfo_swap(void*self, void*a0) { ((QFileInfo*)self)->swap(*(QFileInfo*)a0); }
/*@QFileInfo_exists_s*/ E int q_QFileInfo_exists_s(const char*a0, size_t n0) { return QFileInfo::exists(QString::fromUtf8(a0,n0))?1:0; }
/*@QFileInfo_clone*/ E void* q_QFileInfo_clone(void*p) { return new QFileInfo(*(QFileInfo*)p); }
/*@QFileInfo_drop*/ E void q_QFileInfo_drop(void*p) { delete (QFileInfo*)p; }
/*@QFileSystemWatcher_new*/ E void* q_QFileSystemWatcher_new() { return reg(new QFileSystemWatcher()); }
/*@QFileSystemWatcher_files*/ E void* q_QFileSystemWatcher_files(void*self) { return new QString(((QFileSystemWatcher*)self)->files().join(QChar(0))); }
/*@QFileSystemWatcher_directories*/ E void* q_QFileSystemWatcher_directories(void*self) { return new QString(((QFileSystemWatcher*)self)->directories().join(QChar(0))); }
/*@QFileSystemWatcher_new_Object*/ E void* q_QFileSystemWatcher_new_Object(void*a0) { return reg(new QFileSystemWatcher((QObject*)a0)); }
/*@QFileSystemWatcher_new_ss*/ E void* q_QFileSystemWatcher_new_ss(const char*a0, size_t n0) { return reg(new QFileSystemWatcher(unlist(a0,n0))); }
/*@QFileSystemWatcher_addPath*/ E int q_QFileSystemWatcher_addPath(void*self, const char*a0, size_t n0) { return ((QFileSystemWatcher*)self)->addPath(QString::fromUtf8(a0,n0))?1:0; }
/*@QFileSystemWatcher_new_ss_Object*/ E void* q_QFileSystemWatcher_new_ss_Object(const char*a0, size_t n0, void*a1) { return reg(new QFileSystemWatcher(unlist(a0,n0), (QObject*)a1)); }
/*@QFileSystemWatcher_on_directoryChanged*/ E void q_QFileSystemWatcher_on_directoryChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QFileSystemWatcher*)self), (&QFileSystemWatcher::directoryChanged), ctx, mk1<const QString&>(d,f,r)); }
/*@QItemSelectionModel_new*/ E void* q_QItemSelectionModel_new() { return reg(new QItemSelectionModel()); }
/*@QItemSelectionModel_reset*/ E void q_QItemSelectionModel_reset(void*self) { ((QItemSelectionModel*)self)->reset(); }
/*@QItemSelectionModel_clearSelection*/ E void q_QItemSelectionModel_clearSelection(void*self) { ((QItemSelectionModel*)self)->clearSelection(); }
/*@QItemSelectionModel_clear*/ E void q_QItemSelectionModel_clear(void*self) { ((QItemSelectionModel*)self)->clear(); }
/*@QItemSelectionModel_model*/ E void* q_QItemSelectionModel_model(void*self) { return reg((QObject*)(((QItemSelectionModel*)self)->model())); }
/*@QItemSelectionModel_currentIndex*/ E void* q_QItemSelectionModel_currentIndex(void*self) { return new QModelIndex(((QItemSelectionModel*)self)->currentIndex()); }
/*@QItemSelectionModel_new_AbstractItemModel*/ E void* q_QItemSelectionModel_new_AbstractItemModel(void*a0) { return reg(new QItemSelectionModel((QAbstractItemModel*)a0)); }
/*@QItemSelectionModel_isSelected*/ E int q_QItemSelectionModel_isSelected(void*self, void*a0) { return ((QItemSelectionModel*)self)->isSelected(*(QModelIndex*)a0)?1:0; }
/*@QItemSelectionModel_new_AbstractItemModel_Object*/ E void* q_QItemSelectionModel_new_AbstractItemModel_Object(void*a0, void*a1) { return reg(new QItemSelectionModel((QAbstractItemModel*)a0, (QObject*)a1)); }
/*@QItemSelectionModel_setCurrentIndex*/ E void q_QItemSelectionModel_setCurrentIndex(void*self, void*a0, long long a1) { ((QItemSelectionModel*)self)->setCurrentIndex(*(QModelIndex*)a0, static_cast<QItemSelectionModel::SelectionFlag>(a1)); }
/*@QItemSelectionModel_select*/ E void q_QItemSelectionModel_select(void*self, void*a0, long long a1) { ((QItemSelectionModel*)self)->select(*(QModelIndex*)a0, static_cast<QItemSelectionModel::SelectionFlag>(a1)); }
/*@QItemSelectionModel_on_currentRowChanged*/ E void q_QItemSelectionModel_on_currentRowChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QItemSelectionModel*)self), (&QItemSelectionModel::currentRowChanged), ctx, mk2<const QModelIndex&,const QModelIndex&>(d,f,r)); }
/*@QItemSelectionModel_on_currentChanged*/ E void q_QItemSelectionModel_on_currentChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QItemSelectionModel*)self), (&QItemSelectionModel::currentChanged), ctx, mk2<const QModelIndex&,const QModelIndex&>(d,f,r)); }
/*@QLibraryInfo_new*/ E void* q_QLibraryInfo_new(void*a0) { return new QLibraryInfo(*(QLibraryInfo*)a0); }
/*@QLibraryInfo_path*/ E void* q_QLibraryInfo_path(long long a0) { return new QString(QLibraryInfo::path(static_cast<QLibraryInfo::LibraryPath>(a0))); }
/*@QLibraryInfo_clone*/ E void* q_QLibraryInfo_clone(void*p) { return new QLibraryInfo(*(QLibraryInfo*)p); }
/*@QLibraryInfo_drop*/ E void q_QLibraryInfo_drop(void*p) { delete (QLibraryInfo*)p; }
/*@QLocale_new*/ E void* q_QLocale_new() { return new QLocale(); }
/*@QLocale_percent*/ E void* q_QLocale_percent(void*self) { return new QString(((QLocale*)self)->percent()); }
/*@QLocale_name*/ E void* q_QLocale_name(void*self) { return new QString(((QLocale*)self)->name()); }
/*@QLocale_new_s*/ E void* q_QLocale_new_s(const char*a0, size_t n0) { return new QLocale(QString::fromUtf8(a0,n0)); }
/*@QLocale_new_Language*/ E void* q_QLocale_new_Language(long long a0) { return new QLocale(static_cast<QLocale::Language>(a0)); }
/*@QLocale_new_Locale*/ E void* q_QLocale_new_Locale(void*a0) { return new QLocale(*(QLocale*)a0); }
/*@QLocale_swap*/ E void q_QLocale_swap(void*self, void*a0) { ((QLocale*)self)->swap(*(QLocale*)a0); }
/*@QLocale_name_TagSeparator*/ E void* q_QLocale_name_TagSeparator(void*self, long long a0) { return new QString(((QLocale*)self)->name(static_cast<QLocale::TagSeparator>(a0))); }
/*@QLocale_new_Language_Country*/ E void* q_QLocale_new_Language_Country(long long a0, long long a1) { return new QLocale(static_cast<QLocale::Language>(a0), static_cast<QLocale::Country>(a1)); }
/*@QLocale_new_Language_Script_Country*/ E void* q_QLocale_new_Language_Script_Country(long long a0, long long a1, long long a2) { return new QLocale(static_cast<QLocale::Language>(a0), static_cast<QLocale::Script>(a1), static_cast<QLocale::Country>(a2)); }
/*@QLocale_clone*/ E void* q_QLocale_clone(void*p) { return new QLocale(*(QLocale*)p); }
/*@QLocale_drop*/ E void q_QLocale_drop(void*p) { delete (QLocale*)p; }
/*@QLockFile_error*/ E long long q_QLockFile_error(void*self) { return (long long)(((QLockFile*)self)->error()); }
/*@QLockFile_unlock*/ E void q_QLockFile_unlock(void*self) { ((QLockFile*)self)->unlock(); }
/*@QLockFile_tryLock*/ E int q_QLockFile_tryLock(void*self) { return ((QLockFile*)self)->tryLock()?1:0; }
/*@QLockFile_new*/ E void* q_QLockFile_new(const char*a0, size_t n0) { return new QLockFile(QString::fromUtf8(a0,n0)); }
/*@QLockFile_setStaleLockTime*/ E void q_QLockFile_setStaleLockTime(void*self, long long a0) { ((QLockFile*)self)->setStaleLockTime((int)a0); }
/*@QLockFile_tryLock_i*/ E int q_QLockFile_tryLock_i(void*self, long long a0) { return ((QLockFile*)self)->tryLock((int)a0)?1:0; }
/*@QLockFile_delete*/ E void q_QLockFile_delete(void*p) { delete (QLockFile*)p; }
/*@QMimeData_new*/ E void* q_QMimeData_new() { return reg(new QMimeData()); }
/*@QMimeData_clear*/ E void q_QMimeData_clear(void*self) { ((QMimeData*)self)->clear(); }
/*@QMimeData_text*/ E void* q_QMimeData_text(void*self) { return new QString(((QMimeData*)self)->text()); }
/*@QMimeData_hasFormat*/ E int q_QMimeData_hasFormat(void*self, const char*a0, size_t n0) { return ((QMimeData*)self)->hasFormat(QString::fromUtf8(a0,n0))?1:0; }
/*@QMimeData_data*/ E void* q_QMimeData_data(void*self, const char*a0, size_t n0) { return new QByteArray(((QMimeData*)self)->data(QString::fromUtf8(a0,n0))); }
/*@QMimeData_setHtml*/ E void q_QMimeData_setHtml(void*self, const char*a0, size_t n0) { ((QMimeData*)self)->setHtml(QString::fromUtf8(a0,n0)); }
/*@QMimeData_setText*/ E void q_QMimeData_setText(void*self, const char*a0, size_t n0) { ((QMimeData*)self)->setText(QString::fromUtf8(a0,n0)); }
/*@QMimeData_setData*/ E void q_QMimeData_setData(void*self, const char*a0, size_t n0, const char*a1, size_t n1) { ((QMimeData*)self)->setData(QString::fromUtf8(a0,n0), QByteArray(a1,n1)); }
/*@QPoint_new*/ E void* q_QPoint_new() { return new QPoint(); }
/*@QPoint_y*/ E long long q_QPoint_y(void*self) { return (long long)(((QPoint*)self)->y()); }
/*@QPoint_x*/ E long long q_QPoint_x(void*self) { return (long long)(((QPoint*)self)->x()); }
/*@QPoint_isNull*/ E int q_QPoint_isNull(void*self) { return ((QPoint*)self)->isNull()?1:0; }
/*@QPoint_manhattanLength*/ E long long q_QPoint_manhattanLength(void*self) { return (long long)(((QPoint*)self)->manhattanLength()); }
/*@QPoint_new_Point*/ E void* q_QPoint_new_Point(void*a0) { return new QPoint(*(QPoint*)a0); }
/*@QPoint_new_i_i*/ E void* q_QPoint_new_i_i(long long a0, long long a1) { return new QPoint((int)a0, (int)a1); }
/*@QPoint_clone*/ E void* q_QPoint_clone(void*p) { return new QPoint(*(QPoint*)p); }
/*@QPoint_drop*/ E void q_QPoint_drop(void*p) { delete (QPoint*)p; }
/*@QPointF_new*/ E void* q_QPointF_new() { return new QPointF(); }
/*@QPointF_manhattanLength*/ E double q_QPointF_manhattanLength(void*self) { return ((QPointF*)self)->manhattanLength(); }
/*@QPointF_toPoint*/ E void* q_QPointF_toPoint(void*self) { return new QPoint(((QPointF*)self)->toPoint()); }
/*@QPointF_y*/ E double q_QPointF_y(void*self) { return ((QPointF*)self)->y(); }
/*@QPointF_x*/ E double q_QPointF_x(void*self) { return ((QPointF*)self)->x(); }
/*@QPointF_isNull*/ E int q_QPointF_isNull(void*self) { return ((QPointF*)self)->isNull()?1:0; }
/*@QPointF_new_Point*/ E void* q_QPointF_new_Point(void*a0) { return new QPointF(*(QPoint*)a0); }
/*@QPointF_new_PointF*/ E void* q_QPointF_new_PointF(void*a0) { return new QPointF(*(QPointF*)a0); }
/*@QPointF_new_f_f*/ E void* q_QPointF_new_f_f(double a0, double a1) { return new QPointF(a0, a1); }
/*@QPointF_clone*/ E void* q_QPointF_clone(void*p) { return new QPointF(*(QPointF*)p); }
/*@QPointF_drop*/ E void q_QPointF_drop(void*p) { delete (QPointF*)p; }
/*@QProcess_new*/ E void* q_QProcess_new() { return reg(new QProcess()); }
/*@QProcess_open*/ E int q_QProcess_open(void*self) { return ((QProcess*)self)->open()?1:0; }
/*@QProcess_kill*/ E void q_QProcess_kill(void*self) { ((QProcess*)self)->kill(); }
/*@QProcess_close*/ E void q_QProcess_close(void*self) { ((QProcess*)self)->close(); }
/*@QProcess_waitForBytesWritten*/ E int q_QProcess_waitForBytesWritten(void*self) { return ((QProcess*)self)->waitForBytesWritten()?1:0; }
/*@QProcess_state*/ E long long q_QProcess_state(void*self) { return (long long)(((QProcess*)self)->state()); }
/*@QProcess_error*/ E long long q_QProcess_error(void*self) { return (long long)(((QProcess*)self)->error()); }
/*@QProcess_start*/ E void q_QProcess_start(void*self) { ((QProcess*)self)->start(); }
/*@QProcess_new_Object*/ E void* q_QProcess_new_Object(void*a0) { return reg(new QProcess((QObject*)a0)); }
/*@QProcess_open_OpenModeFlag*/ E int q_QProcess_open_OpenModeFlag(void*self, long long a0) { return ((QProcess*)self)->open(static_cast<QIODeviceBase::OpenModeFlag>(a0))?1:0; }
/*@QProcess_execute*/ E long long q_QProcess_execute(const char*a0, size_t n0) { return (long long)(QProcess::execute(QString::fromUtf8(a0,n0))); }
/*@QProcess_waitForBytesWritten_i*/ E int q_QProcess_waitForBytesWritten_i(void*self, long long a0) { return ((QProcess*)self)->waitForBytesWritten((int)a0)?1:0; }
/*@QProcess_start_s*/ E void q_QProcess_start_s(void*self, const char*a0, size_t n0) { ((QProcess*)self)->start(QString::fromUtf8(a0,n0)); }
/*@QProcess_start_OpenModeFlag*/ E void q_QProcess_start_OpenModeFlag(void*self, long long a0) { ((QProcess*)self)->start(static_cast<QIODeviceBase::OpenModeFlag>(a0)); }
/*@QProcess_execute_s_ss*/ E long long q_QProcess_execute_s_ss(const char*a0, size_t n0, const char*a1, size_t n1) { return (long long)(QProcess::execute(QString::fromUtf8(a0,n0), unlist(a1,n1))); }
/*@QProcess_start_s_ss*/ E void q_QProcess_start_s_ss(void*self, const char*a0, size_t n0, const char*a1, size_t n1) { ((QProcess*)self)->start(QString::fromUtf8(a0,n0), unlist(a1,n1)); }
/*@QProcess_start_s_ss_OpenModeFlag*/ E void q_QProcess_start_s_ss_OpenModeFlag(void*self, const char*a0, size_t n0, const char*a1, size_t n1, long long a2) { ((QProcess*)self)->start(QString::fromUtf8(a0,n0), unlist(a1,n1), static_cast<QIODeviceBase::OpenModeFlag>(a2)); }
/*@QProcess_on_stateChanged*/ E void q_QProcess_on_stateChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QProcess*)self), (&QProcess::stateChanged), ctx, mk1<QProcess::ProcessState>(d,f,r)); }
/*@QProcess_on_finished*/ E void q_QProcess_on_finished(void*self, void*ctx, void*d, CB f, DR r) { sig(((QProcess*)self), (&QProcess::finished), ctx, mk2<int,QProcess::ExitStatus>(d,f,r)); }
/*@QProcess_on_started*/ E void q_QProcess_on_started(void*self, void*ctx, void*d, CB f, DR r) { sig(((QProcess*)self), (&QProcess::started), ctx, mk0(d,f,r)); }
/*@QRect_new*/ E void* q_QRect_new() { return new QRect(); }
/*@QRect_size*/ E void* q_QRect_size(void*self) { return new QSize(((QRect*)self)->size()); }
/*@QRect_height*/ E long long q_QRect_height(void*self) { return (long long)(((QRect*)self)->height()); }
/*@QRect_width*/ E long long q_QRect_width(void*self) { return (long long)(((QRect*)self)->width()); }
/*@QRect_center*/ E void* q_QRect_center(void*self) { return new QPoint(((QRect*)self)->center()); }
/*@QRect_y*/ E long long q_QRect_y(void*self) { return (long long)(((QRect*)self)->y()); }
/*@QRect_x*/ E long long q_QRect_x(void*self) { return (long long)(((QRect*)self)->x()); }
/*@QRect_bottom*/ E long long q_QRect_bottom(void*self) { return (long long)(((QRect*)self)->bottom()); }
/*@QRect_right*/ E long long q_QRect_right(void*self) { return (long long)(((QRect*)self)->right()); }
/*@QRect_top*/ E long long q_QRect_top(void*self) { return (long long)(((QRect*)self)->top()); }
/*@QRect_left*/ E long long q_QRect_left(void*self) { return (long long)(((QRect*)self)->left()); }
/*@QRect_isValid*/ E int q_QRect_isValid(void*self) { return ((QRect*)self)->isValid()?1:0; }
/*@QRect_isEmpty*/ E int q_QRect_isEmpty(void*self) { return ((QRect*)self)->isEmpty()?1:0; }
/*@QRect_isNull*/ E int q_QRect_isNull(void*self) { return ((QRect*)self)->isNull()?1:0; }
/*@QRect_normalized*/ E void* q_QRect_normalized(void*self) { return new QRect(((QRect*)self)->normalized()); }
/*@QRect_new_Rect*/ E void* q_QRect_new_Rect(void*a0) { return new QRect(*(QRect*)a0); }
/*@QRect_moveBottom*/ E void q_QRect_moveBottom(void*self, long long a0) { ((QRect*)self)->moveBottom((int)a0); }
/*@QRect_moveRight*/ E void q_QRect_moveRight(void*self, long long a0) { ((QRect*)self)->moveRight((int)a0); }
/*@QRect_moveTo*/ E void q_QRect_moveTo(void*self, void*a0) { ((QRect*)self)->moveTo(*(QPoint*)a0); }
/*@QRect_translate*/ E void q_QRect_translate(void*self, void*a0) { ((QRect*)self)->translate(*(QPoint*)a0); }
/*@QRect_contains*/ E int q_QRect_contains(void*self, void*a0) { return ((QRect*)self)->contains(*(QPoint*)a0)?1:0; }
/*@QRect_contains_Rect*/ E int q_QRect_contains_Rect(void*self, void*a0) { return ((QRect*)self)->contains(*(QRect*)a0)?1:0; }
/*@QRect_new_Point_Point*/ E void* q_QRect_new_Point_Point(void*a0, void*a1) { return new QRect(*(QPoint*)a0, *(QPoint*)a1); }
/*@QRect_new_Point_Size*/ E void* q_QRect_new_Point_Size(void*a0, void*a1) { return new QRect(*(QPoint*)a0, *(QSize*)a1); }
/*@QRect_moveTo_i_i*/ E void q_QRect_moveTo_i_i(void*self, long long a0, long long a1) { ((QRect*)self)->moveTo((int)a0, (int)a1); }
/*@QRect_translate_i_i*/ E void q_QRect_translate_i_i(void*self, long long a0, long long a1) { ((QRect*)self)->translate((int)a0, (int)a1); }
/*@QRect_contains_Point_b*/ E int q_QRect_contains_Point_b(void*self, void*a0, int a1) { return ((QRect*)self)->contains(*(QPoint*)a0, (a1!=0))?1:0; }
/*@QRect_contains_Rect_b*/ E int q_QRect_contains_Rect_b(void*self, void*a0, int a1) { return ((QRect*)self)->contains(*(QRect*)a0, (a1!=0))?1:0; }
/*@QRect_contains_i_i*/ E int q_QRect_contains_i_i(void*self, long long a0, long long a1) { return ((QRect*)self)->contains((int)a0, (int)a1)?1:0; }
/*@QRect_contains_i_i_b*/ E int q_QRect_contains_i_i_b(void*self, long long a0, long long a1, int a2) { return ((QRect*)self)->contains((int)a0, (int)a1, (a2!=0))?1:0; }
/*@QRect_new_i_i_i_i*/ E void* q_QRect_new_i_i_i_i(long long a0, long long a1, long long a2, long long a3) { return new QRect((int)a0, (int)a1, (int)a2, (int)a3); }
/*@QRect_adjusted*/ E void* q_QRect_adjusted(void*self, long long a0, long long a1, long long a2, long long a3) { return new QRect(((QRect*)self)->adjusted((int)a0, (int)a1, (int)a2, (int)a3)); }
/*@QRect_clone*/ E void* q_QRect_clone(void*p) { return new QRect(*(QRect*)p); }
/*@QRect_drop*/ E void q_QRect_drop(void*p) { delete (QRect*)p; }
/*@QRectF_new*/ E void* q_QRectF_new() { return new QRectF(); }
/*@QRectF_toRect*/ E void* q_QRectF_toRect(void*self) { return new QRect(((QRectF*)self)->toRect()); }
/*@QRectF_height*/ E double q_QRectF_height(void*self) { return ((QRectF*)self)->height(); }
/*@QRectF_width*/ E double q_QRectF_width(void*self) { return ((QRectF*)self)->width(); }
/*@QRectF_center*/ E void* q_QRectF_center(void*self) { return new QPointF(((QRectF*)self)->center()); }
/*@QRectF_y*/ E double q_QRectF_y(void*self) { return ((QRectF*)self)->y(); }
/*@QRectF_x*/ E double q_QRectF_x(void*self) { return ((QRectF*)self)->x(); }
/*@QRectF_isValid*/ E int q_QRectF_isValid(void*self) { return ((QRectF*)self)->isValid()?1:0; }
/*@QRectF_isEmpty*/ E int q_QRectF_isEmpty(void*self) { return ((QRectF*)self)->isEmpty()?1:0; }
/*@QRectF_isNull*/ E int q_QRectF_isNull(void*self) { return ((QRectF*)self)->isNull()?1:0; }
/*@QRectF_bottom*/ E double q_QRectF_bottom(void*self) { return ((QRectF*)self)->bottom(); }
/*@QRectF_right*/ E double q_QRectF_right(void*self) { return ((QRectF*)self)->right(); }
/*@QRectF_top*/ E double q_QRectF_top(void*self) { return ((QRectF*)self)->top(); }
/*@QRectF_left*/ E double q_QRectF_left(void*self) { return ((QRectF*)self)->left(); }
/*@QRectF_normalized*/ E void* q_QRectF_normalized(void*self) { return new QRectF(((QRectF*)self)->normalized()); }
/*@QRectF_new_Rect*/ E void* q_QRectF_new_Rect(void*a0) { return new QRectF(*(QRect*)a0); }
/*@QRectF_new_RectF*/ E void* q_QRectF_new_RectF(void*a0) { return new QRectF(*(QRectF*)a0); }
/*@QRectF_moveTo*/ E void q_QRectF_moveTo(void*self, void*a0) { ((QRectF*)self)->moveTo(*(QPointF*)a0); }
/*@QRectF_translate*/ E void q_QRectF_translate(void*self, void*a0) { ((QRectF*)self)->translate(*(QPointF*)a0); }
/*@QRectF_moveBottom*/ E void q_QRectF_moveBottom(void*self, double a0) { ((QRectF*)self)->moveBottom(a0); }
/*@QRectF_moveRight*/ E void q_QRectF_moveRight(void*self, double a0) { ((QRectF*)self)->moveRight(a0); }
/*@QRectF_contains*/ E int q_QRectF_contains(void*self, void*a0) { return ((QRectF*)self)->contains(*(QPointF*)a0)?1:0; }
/*@QRectF_contains_RectF*/ E int q_QRectF_contains_RectF(void*self, void*a0) { return ((QRectF*)self)->contains(*(QRectF*)a0)?1:0; }
/*@QRectF_new_PointF_PointF*/ E void* q_QRectF_new_PointF_PointF(void*a0, void*a1) { return new QRectF(*(QPointF*)a0, *(QPointF*)a1); }
/*@QRectF_moveTo_f_f*/ E void q_QRectF_moveTo_f_f(void*self, double a0, double a1) { ((QRectF*)self)->moveTo(a0, a1); }
/*@QRectF_translate_f_f*/ E void q_QRectF_translate_f_f(void*self, double a0, double a1) { ((QRectF*)self)->translate(a0, a1); }
/*@QRectF_contains_f_f*/ E int q_QRectF_contains_f_f(void*self, double a0, double a1) { return ((QRectF*)self)->contains(a0, a1)?1:0; }
/*@QRectF_new_f_f_f_f*/ E void* q_QRectF_new_f_f_f_f(double a0, double a1, double a2, double a3) { return new QRectF(a0, a1, a2, a3); }
/*@QRectF_adjusted*/ E void* q_QRectF_adjusted(void*self, double a0, double a1, double a2, double a3) { return new QRectF(((QRectF*)self)->adjusted(a0, a1, a2, a3)); }
/*@QRectF_clone*/ E void* q_QRectF_clone(void*p) { return new QRectF(*(QRectF*)p); }
/*@QRectF_drop*/ E void q_QRectF_drop(void*p) { delete (QRectF*)p; }
/*@QSize_new*/ E void* q_QSize_new() { return new QSize(); }
/*@QSize_height*/ E long long q_QSize_height(void*self) { return (long long)(((QSize*)self)->height()); }
/*@QSize_width*/ E long long q_QSize_width(void*self) { return (long long)(((QSize*)self)->width()); }
/*@QSize_isValid*/ E int q_QSize_isValid(void*self) { return ((QSize*)self)->isValid()?1:0; }
/*@QSize_isEmpty*/ E int q_QSize_isEmpty(void*self) { return ((QSize*)self)->isEmpty()?1:0; }
/*@QSize_isNull*/ E int q_QSize_isNull(void*self) { return ((QSize*)self)->isNull()?1:0; }
/*@QSize_new_Size*/ E void* q_QSize_new_Size(void*a0) { return new QSize(*(QSize*)a0); }
/*@QSize_new_i_i*/ E void* q_QSize_new_i_i(long long a0, long long a1) { return new QSize((int)a0, (int)a1); }
/*@QSize_scaled*/ E void* q_QSize_scaled(void*self, void*a0, long long a1) { return new QSize(((QSize*)self)->scaled(*(QSize*)a0, static_cast<Qt::AspectRatioMode>(a1))); }
/*@QSize_scale*/ E void q_QSize_scale(void*self, void*a0, long long a1) { ((QSize*)self)->scale(*(QSize*)a0, static_cast<Qt::AspectRatioMode>(a1)); }
/*@QSize_scaled_i_i_AspectRatioMode*/ E void* q_QSize_scaled_i_i_AspectRatioMode(void*self, long long a0, long long a1, long long a2) { return new QSize(((QSize*)self)->scaled((int)a0, (int)a1, static_cast<Qt::AspectRatioMode>(a2))); }
/*@QSize_scale_i_i_AspectRatioMode*/ E void q_QSize_scale_i_i_AspectRatioMode(void*self, long long a0, long long a1, long long a2) { ((QSize*)self)->scale((int)a0, (int)a1, static_cast<Qt::AspectRatioMode>(a2)); }
/*@QSize_clone*/ E void* q_QSize_clone(void*p) { return new QSize(*(QSize*)p); }
/*@QSize_drop*/ E void q_QSize_drop(void*p) { delete (QSize*)p; }
/*@QTimer_new*/ E void* q_QTimer_new() { return reg(new QTimer()); }
/*@QTimer_id*/ E long long q_QTimer_id(void*self) { return (long long)(((QTimer*)self)->id()); }
/*@QTimer_stop*/ E void q_QTimer_stop(void*self) { ((QTimer*)self)->stop(); }
/*@QTimer_start*/ E void q_QTimer_start(void*self) { ((QTimer*)self)->start(); }
/*@QTimer_interval*/ E long long q_QTimer_interval(void*self) { return (long long)(((QTimer*)self)->interval()); }
/*@QTimer_isActive*/ E int q_QTimer_isActive(void*self) { return ((QTimer*)self)->isActive()?1:0; }
/*@QTimer_new_Object*/ E void* q_QTimer_new_Object(void*a0) { return reg(new QTimer((QObject*)a0)); }
/*@QTimer_setTimerType*/ E void q_QTimer_setTimerType(void*self, long long a0) { ((QTimer*)self)->setTimerType(static_cast<Qt::TimerType>(a0)); }
/*@QTimer_start_i*/ E void q_QTimer_start_i(void*self, long long a0) { ((QTimer*)self)->start((int)a0); }
/*@QTimer_setSingleShot*/ E void q_QTimer_setSingleShot(void*self, int a0) { ((QTimer*)self)->setSingleShot((a0!=0)); }
/*@QTimer_setInterval*/ E void q_QTimer_setInterval(void*self, long long a0) { ((QTimer*)self)->setInterval((int)a0); }
/*@QTimer_singleShot*/ E void q_QTimer_singleShot(long long a0, void*a1, CB f1, DR d1) { QTimer::singleShot((int)a0, mk0(a1,f1,d1)); }
/*@QTimer_singleShot_i_TimerType_cb*/ E void q_QTimer_singleShot_i_TimerType_cb(long long a0, long long a1, void*a2, CB f2, DR d2) { QTimer::singleShot((int)a0, static_cast<Qt::TimerType>(a1), mk0(a2,f2,d2)); }
/*@QTimer_on_timeout*/ E void q_QTimer_on_timeout(void*self, void*ctx, void*d, CB f, DR r) { sig(((QTimer*)self), (&QTimer::timeout), ctx, mk0(d,f,r)); }
/*@QTimeZone_new*/ E void* q_QTimeZone_new() { return new QTimeZone(); }
/*@QTimeZone_id*/ E void* q_QTimeZone_id(void*self) { return new QByteArray(((QTimeZone*)self)->id()); }
/*@QTimeZone_isValid*/ E int q_QTimeZone_isValid(void*self) { return ((QTimeZone*)self)->isValid()?1:0; }
/*@QTimeZone_new_Initialization*/ E void* q_QTimeZone_new_Initialization(long long a0) { return new QTimeZone(static_cast<QTimeZone::Initialization>(a0)); }
/*@QTimeZone_new_y*/ E void* q_QTimeZone_new_y(const char*a0, size_t n0) { return new QTimeZone(QByteArray(a0,n0)); }
/*@QTimeZone_new_i*/ E void* q_QTimeZone_new_i(long long a0) { return new QTimeZone((int)a0); }
/*@QTimeZone_new_TimeZone*/ E void* q_QTimeZone_new_TimeZone(void*a0) { return new QTimeZone(*(QTimeZone*)a0); }
/*@QTimeZone_swap*/ E void q_QTimeZone_swap(void*self, void*a0) { ((QTimeZone*)self)->swap(*(QTimeZone*)a0); }
/*@QTimeZone_new_y_i_s_s*/ E void* q_QTimeZone_new_y_i_s_s(const char*a0, size_t n0, long long a1, const char*a2, size_t n2, const char*a3, size_t n3) { return new QTimeZone(QByteArray(a0,n0), (int)a1, QString::fromUtf8(a2,n2), QString::fromUtf8(a3,n3)); }
/*@QTimeZone_new_y_i_s_s_Country*/ E void* q_QTimeZone_new_y_i_s_s_Country(const char*a0, size_t n0, long long a1, const char*a2, size_t n2, const char*a3, size_t n3, long long a4) { return new QTimeZone(QByteArray(a0,n0), (int)a1, QString::fromUtf8(a2,n2), QString::fromUtf8(a3,n3), static_cast<QLocale::Country>(a4)); }
/*@QTimeZone_new_y_i_s_s_Country_s*/ E void* q_QTimeZone_new_y_i_s_s_Country_s(const char*a0, size_t n0, long long a1, const char*a2, size_t n2, const char*a3, size_t n3, long long a4, const char*a5, size_t n5) { return new QTimeZone(QByteArray(a0,n0), (int)a1, QString::fromUtf8(a2,n2), QString::fromUtf8(a3,n3), static_cast<QLocale::Country>(a4), QString::fromUtf8(a5,n5)); }
/*@QTimeZone_clone*/ E void* q_QTimeZone_clone(void*p) { return new QTimeZone(*(QTimeZone*)p); }
/*@QTimeZone_drop*/ E void q_QTimeZone_drop(void*p) { delete (QTimeZone*)p; }
/*@QUrl_new*/ E void* q_QUrl_new() { return new QUrl(); }
/*@QUrl_query*/ E void* q_QUrl_query(void*self) { return new QString(((QUrl*)self)->query()); }
/*@QUrl_errorString*/ E void* q_QUrl_errorString(void*self) { return new QString(((QUrl*)self)->errorString()); }
/*@QUrl_toString*/ E void* q_QUrl_toString(void*self) { return new QString(((QUrl*)self)->toString()); }
/*@QUrl_fragment*/ E void* q_QUrl_fragment(void*self) { return new QString(((QUrl*)self)->fragment()); }
/*@QUrl_path*/ E void* q_QUrl_path(void*self) { return new QString(((QUrl*)self)->path()); }
/*@QUrl_port*/ E long long q_QUrl_port(void*self) { return (long long)(((QUrl*)self)->port()); }
/*@QUrl_host*/ E void* q_QUrl_host(void*self) { return new QString(((QUrl*)self)->host()); }
/*@QUrl_password*/ E void* q_QUrl_password(void*self) { return new QString(((QUrl*)self)->password()); }
/*@QUrl_scheme*/ E void* q_QUrl_scheme(void*self) { return new QString(((QUrl*)self)->scheme()); }
/*@QUrl_clear*/ E void q_QUrl_clear(void*self) { ((QUrl*)self)->clear(); }
/*@QUrl_isEmpty*/ E int q_QUrl_isEmpty(void*self) { return ((QUrl*)self)->isEmpty()?1:0; }
/*@QUrl_isValid*/ E int q_QUrl_isValid(void*self) { return ((QUrl*)self)->isValid()?1:0; }
/*@QUrl_url*/ E void* q_QUrl_url(void*self) { return new QString(((QUrl*)self)->url()); }
/*@QUrl_new_s*/ E void* q_QUrl_new_s(const char*a0, size_t n0) { return new QUrl(QString::fromUtf8(a0,n0)); }
/*@QUrl_new_Url*/ E void* q_QUrl_new_Url(void*a0) { return new QUrl(*(QUrl*)a0); }
/*@QUrl_adjusted*/ E void* q_QUrl_adjusted(void*self, long long a0) { return new QUrl(((QUrl*)self)->adjusted(static_cast<QUrl::UrlFormattingOption>(a0))); }
/*@QUrl_query_ComponentFormattingOption*/ E void* q_QUrl_query_ComponentFormattingOption(void*self, long long a0) { return new QString(((QUrl*)self)->query(static_cast<QUrl::ComponentFormattingOption>(a0))); }
/*@QUrl_swap*/ E void q_QUrl_swap(void*self, void*a0) { ((QUrl*)self)->swap(*(QUrl*)a0); }
/*@QUrl_toPercentEncoding*/ E void* q_QUrl_toPercentEncoding(const char*a0, size_t n0) { return new QByteArray(QUrl::toPercentEncoding(QString::fromUtf8(a0,n0))); }
/*@QUrl_toString_UrlFormattingOption*/ E void* q_QUrl_toString_UrlFormattingOption(void*self, long long a0) { return new QString(((QUrl*)self)->toString(static_cast<QUrl::UrlFormattingOption>(a0))); }
/*@QUrl_toString_ComponentFormattingOption*/ E void* q_QUrl_toString_ComponentFormattingOption(void*self, long long a0) { return new QString(((QUrl*)self)->toString(static_cast<QUrl::ComponentFormattingOption>(a0))); }
/*@QUrl_fromLocalFile*/ E void* q_QUrl_fromLocalFile(const char*a0, size_t n0) { return new QUrl(QUrl::fromLocalFile(QString::fromUtf8(a0,n0))); }
/*@QUrl_fragment_ComponentFormattingOption*/ E void* q_QUrl_fragment_ComponentFormattingOption(void*self, long long a0) { return new QString(((QUrl*)self)->fragment(static_cast<QUrl::ComponentFormattingOption>(a0))); }
/*@QUrl_path_ComponentFormattingOption*/ E void* q_QUrl_path_ComponentFormattingOption(void*self, long long a0) { return new QString(((QUrl*)self)->path(static_cast<QUrl::ComponentFormattingOption>(a0))); }
/*@QUrl_port_i*/ E long long q_QUrl_port_i(void*self, long long a0) { return (long long)(((QUrl*)self)->port((int)a0)); }
/*@QUrl_host_ComponentFormattingOption*/ E void* q_QUrl_host_ComponentFormattingOption(void*self, long long a0) { return new QString(((QUrl*)self)->host(static_cast<QUrl::ComponentFormattingOption>(a0))); }
/*@QUrl_password_ComponentFormattingOption*/ E void* q_QUrl_password_ComponentFormattingOption(void*self, long long a0) { return new QString(((QUrl*)self)->password(static_cast<QUrl::ComponentFormattingOption>(a0))); }
/*@QUrl_setUrl*/ E void q_QUrl_setUrl(void*self, const char*a0, size_t n0) { ((QUrl*)self)->setUrl(QString::fromUtf8(a0,n0)); }
/*@QUrl_url_UrlFormattingOption*/ E void* q_QUrl_url_UrlFormattingOption(void*self, long long a0) { return new QString(((QUrl*)self)->url(static_cast<QUrl::UrlFormattingOption>(a0))); }
/*@QUrl_new_s_ParsingMode*/ E void* q_QUrl_new_s_ParsingMode(const char*a0, size_t n0, long long a1) { return new QUrl(QString::fromUtf8(a0,n0), static_cast<QUrl::ParsingMode>(a1)); }
/*@QUrl_toPercentEncoding_s_y*/ E void* q_QUrl_toPercentEncoding_s_y(const char*a0, size_t n0, const char*a1, size_t n1) { return new QByteArray(QUrl::toPercentEncoding(QString::fromUtf8(a0,n0), QByteArray(a1,n1))); }
/*@QUrl_setUrl_s_ParsingMode*/ E void q_QUrl_setUrl_s_ParsingMode(void*self, const char*a0, size_t n0, long long a1) { ((QUrl*)self)->setUrl(QString::fromUtf8(a0,n0), static_cast<QUrl::ParsingMode>(a1)); }
/*@QUrl_toPercentEncoding_s_y_y*/ E void* q_QUrl_toPercentEncoding_s_y_y(const char*a0, size_t n0, const char*a1, size_t n1, const char*a2, size_t n2) { return new QByteArray(QUrl::toPercentEncoding(QString::fromUtf8(a0,n0), QByteArray(a1,n1), QByteArray(a2,n2))); }
/*@QUrl_clone*/ E void* q_QUrl_clone(void*p) { return new QUrl(*(QUrl*)p); }
/*@QUrl_drop*/ E void q_QUrl_drop(void*p) { delete (QUrl*)p; }
