// Wygenerowane przez gen.py – nie edytować.
use crate::*;
use std::ptr::null_mut;
unsafe extern "C" {
    fn q_QObject_new() -> P;
    fn q_QObject_disconnect(_: P);
    fn q_QObject_deleteLater(_: P);
    fn q_QObject_parent(_: P) -> P;
    fn q_QObject_objectName(_: P) -> P;
    fn q_QObject_new_Object(_: P) -> P;
    fn q_QObject_property(_: P, _: *const u8, _: usize) -> P;
    fn q_QObject_removeEventFilter(_: P, _: P);
    fn q_QObject_installEventFilter(_: P, _: P);
    fn q_QObject_setParent(_: P, _: P);
    fn q_QObject_blockSignals(_: P, _: i32) -> i32;
    fn q_QObject_setObjectName(_: P, _: *const u8, _: usize);
    fn q_QObject_setProperty(_: P, _: *const u8, _: usize, _: *const u8, _: usize) -> i32;
    fn q_QObject_on_destroyed(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QObject_v_eventFilter(_: P, _: P, _: P) -> i32;
    fn q_QObject_v_eventFilter_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QObject_v_event(_: P, _: P) -> i32;
    fn q_QObject_v_event_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QAbstractAnimation_stop(_: P);
    fn q_QAbstractAnimation_pause(_: P);
    fn q_QAbstractAnimation_start(_: P);
    fn q_QAbstractAnimation_state(_: P) -> i64;
    fn q_QAbstractAnimation_start_DeletionPolicy(_: P, _: i64);
    fn q_QAbstractAnimation_on_stateChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QAbstractAnimation_on_finished(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QModelIndex_new() -> P;
    fn q_QModelIndex_parent(_: P) -> P;
    fn q_QModelIndex_isValid(_: P) -> i32;
    fn q_QModelIndex_model(_: P) -> P;
    fn q_QModelIndex_flags(_: P) -> i64;
    fn q_QModelIndex_data(_: P) -> P;
    fn q_QModelIndex_row(_: P) -> i64;
    fn q_QModelIndex_new_ModelIndex(_: P) -> P;
    fn q_QModelIndex_data_i(_: P, _: i64) -> P;
    fn q_QModelIndex_clone(_: P) -> P;
    fn q_QModelIndex_drop(_: P);
    fn q_QAbstractItemModel_submit(_: P) -> i32;
    fn q_QAbstractItemModel_rowCount(_: P) -> i64;
    fn q_QAbstractItemModel_parent(_: P) -> P;
    fn q_QAbstractItemModel_sort(_: P, _: i64);
    fn q_QAbstractItemModel_flags(_: P, _: P) -> i64;
    fn q_QAbstractItemModel_data(_: P, _: P) -> P;
    fn q_QAbstractItemModel_rowCount_ModelIndex(_: P, _: P) -> i64;
    fn q_QAbstractItemModel_parent_ModelIndex(_: P, _: P) -> P;
    fn q_QAbstractItemModel_sort_i_SortOrder(_: P, _: i64, _: i64);
    fn q_QAbstractItemModel_setData(_: P, _: P, _: *const u8, _: usize) -> i32;
    fn q_QAbstractItemModel_data_ModelIndex_i(_: P, _: P, _: i64) -> P;
    fn q_QAbstractItemModel_index(_: P, _: i64, _: i64) -> P;
    fn q_QAbstractItemModel_match(_: P, _: P, _: i64, _: *const u8, _: usize) -> P;
    fn q_QAbstractItemModel_setData_ModelIndex_v_i(_: P, _: P, _: *const u8, _: usize, _: i64) -> i32;
    fn q_QAbstractItemModel_index_i_i_ModelIndex(_: P, _: i64, _: i64, _: P) -> P;
    fn q_QAbstractItemModel_match_ModelIndex_i_v_i(_: P, _: P, _: i64, _: *const u8, _: usize, _: i64) -> P;
    fn q_QAbstractItemModel_match_ModelIndex_i_v_i_MatchFlag(_: P, _: P, _: i64, _: *const u8, _: usize, _: i64, _: i64) -> P;
    fn q_QAbstractItemModel_on_rowsMoved(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QIODevice_errorString(_: P) -> P;
    fn q_QIODevice_readAll(_: P) -> P;
    fn q_QIODevice_reset(_: P) -> i32;
    fn q_QIODevice_size(_: P) -> i64;
    fn q_QIODevice_pos(_: P) -> i64;
    fn q_QIODevice_close(_: P);
    fn q_QIODevice_waitForBytesWritten(_: P, _: i64) -> i32;
    fn q_QIODevice_skip(_: P, _: i64) -> i64;
    fn q_QIODevice_peek(_: P, _: i64) -> P;
    fn q_QIODevice_read(_: P, _: i64) -> P;
    fn q_QIODevice_open(_: P, _: i64) -> i32;
    fn q_QIODevice_on_readyRead(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QBuffer_new() -> P;
    fn q_QBuffer_pos(_: P) -> i64;
    fn q_QBuffer_size(_: P) -> i64;
    fn q_QBuffer_close(_: P);
    fn q_QBuffer_data(_: P) -> P;
    fn q_QBuffer_new_Object(_: P) -> P;
    fn q_QBuffer_open(_: P, _: i64) -> i32;
    fn q_QBuffer_setData(_: P, _: *const u8, _: usize);
    fn q_QCoreApplication_exit();
    fn q_QCoreApplication_quit();
    fn q_QCoreApplication_closingDown() -> i32;
    fn q_QCoreApplication_processEvents();
    fn q_QCoreApplication_exec() -> i64;
    fn q_QCoreApplication_instance() -> P;
    fn q_QCoreApplication_exit_i(_: i64);
    fn q_QCoreApplication_testAttribute(_: i64) -> i32;
    fn q_QCoreApplication_setAttribute(_: i64);
    fn q_QCoreApplication_processEvents_ProcessEventsFlag(_: i64);
    fn q_QCoreApplication_setApplicationName(_: *const u8, _: usize);
    fn q_QCoreApplication_setAttribute_ApplicationAttribute_b(_: i64, _: i32);
    fn q_QCoreApplication_translate(_: *const u8, _: usize, _: *const u8, _: usize) -> P;
    fn q_QCoreApplication_notify(_: P, _: P, _: P) -> i32;
    fn q_QCoreApplication_postEvent(_: P, _: P);
    fn q_QCoreApplication_processEvents_ProcessEventsFlag_i(_: i64, _: i64);
    fn q_QCoreApplication_translate_s_s_s(_: *const u8, _: usize, _: *const u8, _: usize, _: *const u8, _: usize) -> P;
    fn q_QCoreApplication_postEvent_Object_Event_i(_: P, _: P, _: i64);
    fn q_QCoreApplication_translate_s_s_s_i(_: *const u8, _: usize, _: *const u8, _: usize, _: *const u8, _: usize, _: i64) -> P;
    fn q_QCoreApplication_on_aboutToQuit(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QEvent_ignore(_: P);
    fn q_QEvent_accept(_: P);
    fn q_QEvent_type(_: P) -> i64;
    fn q_QEvent_new(_: i64) -> P;
    fn q_QEvent_delete(_: P);
    fn q_QDateTime_new() -> P;
    fn q_QDateTime_currentDateTime() -> P;
    fn q_QDateTime_toString(_: P) -> P;
    fn q_QDateTime_isValid(_: P) -> i32;
    fn q_QDateTime_isNull(_: P) -> i32;
    fn q_QDateTime_new_DateTime(_: P) -> P;
    fn q_QDateTime_toTimeZone(_: P, _: P) -> P;
    fn q_QDateTime_swap(_: P, _: P);
    fn q_QDateTime_fromString(_: *const u8, _: usize) -> P;
    fn q_QDateTime_currentDateTime_TimeZone(_: P) -> P;
    fn q_QDateTime_secsTo(_: P, _: P) -> i64;
    fn q_QDateTime_addDays(_: P, _: i64) -> P;
    fn q_QDateTime_toString_s(_: P, _: *const u8, _: usize) -> P;
    fn q_QDateTime_toString_DateFormat(_: P, _: i64) -> P;
    fn q_QDateTime_fromString_s_DateFormat(_: *const u8, _: usize, _: i64) -> P;
    fn q_QDateTime_fromString_s_s(_: *const u8, _: usize, _: *const u8, _: usize) -> P;
    fn q_QDateTime_fromString_s_s_i(_: *const u8, _: usize, _: *const u8, _: usize, _: i64) -> P;
    fn q_QDateTime_clone(_: P) -> P;
    fn q_QDateTime_drop(_: P);
    fn q_QEasingCurve_new() -> P;
    fn q_QEasingCurve_type(_: P) -> i64;
    fn q_QEasingCurve_new_Type(_: i64) -> P;
    fn q_QEasingCurve_new_EasingCurve(_: P) -> P;
    fn q_QEasingCurve_swap(_: P, _: P);
    fn q_QEasingCurve_valueForProgress(_: P, _: f64) -> f64;
    fn q_QEasingCurve_clone(_: P) -> P;
    fn q_QEasingCurve_drop(_: P);
    fn q_QElapsedTimer_new() -> P;
    fn q_QElapsedTimer_nsecsElapsed(_: P) -> i64;
    fn q_QElapsedTimer_elapsed(_: P) -> i64;
    fn q_QElapsedTimer_isValid(_: P) -> i32;
    fn q_QElapsedTimer_start(_: P);
    fn q_QElapsedTimer_new_ElapsedTimer(_: P) -> P;
    fn q_QElapsedTimer_secsTo(_: P, _: P) -> i64;
    fn q_QElapsedTimer_clone(_: P) -> P;
    fn q_QElapsedTimer_drop(_: P);
    fn q_QFileInfo_new() -> P;
    fn q_QFileInfo_stat(_: P);
    fn q_QFileInfo_size(_: P) -> i64;
    fn q_QFileInfo_group(_: P) -> P;
    fn q_QFileInfo_owner(_: P) -> P;
    fn q_QFileInfo_path(_: P) -> P;
    fn q_QFileInfo_suffix(_: P) -> P;
    fn q_QFileInfo_refresh(_: P);
    fn q_QFileInfo_exists(_: P) -> i32;
    fn q_QFileInfo_new_s(_: *const u8, _: usize) -> P;
    fn q_QFileInfo_new_FileInfo(_: P) -> P;
    fn q_QFileInfo_swap(_: P, _: P);
    fn q_QFileInfo_exists_s(_: *const u8, _: usize) -> i32;
    fn q_QFileInfo_clone(_: P) -> P;
    fn q_QFileInfo_drop(_: P);
    fn q_QFileSystemWatcher_new() -> P;
    fn q_QFileSystemWatcher_files(_: P) -> P;
    fn q_QFileSystemWatcher_directories(_: P) -> P;
    fn q_QFileSystemWatcher_new_Object(_: P) -> P;
    fn q_QFileSystemWatcher_new_ss(_: *const u8, _: usize) -> P;
    fn q_QFileSystemWatcher_addPath(_: P, _: *const u8, _: usize) -> i32;
    fn q_QFileSystemWatcher_new_ss_Object(_: *const u8, _: usize, _: P) -> P;
    fn q_QFileSystemWatcher_on_directoryChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QItemSelectionModel_new() -> P;
    fn q_QItemSelectionModel_reset(_: P);
    fn q_QItemSelectionModel_clearSelection(_: P);
    fn q_QItemSelectionModel_clear(_: P);
    fn q_QItemSelectionModel_model(_: P) -> P;
    fn q_QItemSelectionModel_currentIndex(_: P) -> P;
    fn q_QItemSelectionModel_new_AbstractItemModel(_: P) -> P;
    fn q_QItemSelectionModel_isSelected(_: P, _: P) -> i32;
    fn q_QItemSelectionModel_new_AbstractItemModel_Object(_: P, _: P) -> P;
    fn q_QItemSelectionModel_setCurrentIndex(_: P, _: P, _: i64);
    fn q_QItemSelectionModel_select(_: P, _: P, _: i64);
    fn q_QItemSelectionModel_on_currentRowChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QItemSelectionModel_on_currentChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QLibraryInfo_new(_: P) -> P;
    fn q_QLibraryInfo_path(_: i64) -> P;
    fn q_QLibraryInfo_clone(_: P) -> P;
    fn q_QLibraryInfo_drop(_: P);
    fn q_QLocale_new() -> P;
    fn q_QLocale_percent(_: P) -> P;
    fn q_QLocale_name(_: P) -> P;
    fn q_QLocale_new_s(_: *const u8, _: usize) -> P;
    fn q_QLocale_new_Language(_: i64) -> P;
    fn q_QLocale_new_Locale(_: P) -> P;
    fn q_QLocale_swap(_: P, _: P);
    fn q_QLocale_name_TagSeparator(_: P, _: i64) -> P;
    fn q_QLocale_new_Language_Country(_: i64, _: i64) -> P;
    fn q_QLocale_new_Language_Script_Country(_: i64, _: i64, _: i64) -> P;
    fn q_QLocale_clone(_: P) -> P;
    fn q_QLocale_drop(_: P);
    fn q_QLockFile_error(_: P) -> i64;
    fn q_QLockFile_unlock(_: P);
    fn q_QLockFile_tryLock(_: P) -> i32;
    fn q_QLockFile_new(_: *const u8, _: usize) -> P;
    fn q_QLockFile_setStaleLockTime(_: P, _: i64);
    fn q_QLockFile_tryLock_i(_: P, _: i64) -> i32;
    fn q_QLockFile_delete(_: P);
    fn q_QMimeData_new() -> P;
    fn q_QMimeData_clear(_: P);
    fn q_QMimeData_text(_: P) -> P;
    fn q_QMimeData_hasFormat(_: P, _: *const u8, _: usize) -> i32;
    fn q_QMimeData_data(_: P, _: *const u8, _: usize) -> P;
    fn q_QMimeData_setHtml(_: P, _: *const u8, _: usize);
    fn q_QMimeData_setText(_: P, _: *const u8, _: usize);
    fn q_QMimeData_setData(_: P, _: *const u8, _: usize, _: *const u8, _: usize);
    fn q_QPoint_new() -> P;
    fn q_QPoint_y(_: P) -> i64;
    fn q_QPoint_x(_: P) -> i64;
    fn q_QPoint_isNull(_: P) -> i32;
    fn q_QPoint_manhattanLength(_: P) -> i64;
    fn q_QPoint_new_Point(_: P) -> P;
    fn q_QPoint_new_i_i(_: i64, _: i64) -> P;
    fn q_QPoint_clone(_: P) -> P;
    fn q_QPoint_drop(_: P);
    fn q_QPointF_new() -> P;
    fn q_QPointF_manhattanLength(_: P) -> f64;
    fn q_QPointF_toPoint(_: P) -> P;
    fn q_QPointF_y(_: P) -> f64;
    fn q_QPointF_x(_: P) -> f64;
    fn q_QPointF_isNull(_: P) -> i32;
    fn q_QPointF_new_Point(_: P) -> P;
    fn q_QPointF_new_PointF(_: P) -> P;
    fn q_QPointF_new_f_f(_: f64, _: f64) -> P;
    fn q_QPointF_clone(_: P) -> P;
    fn q_QPointF_drop(_: P);
    fn q_QProcess_new() -> P;
    fn q_QProcess_open(_: P) -> i32;
    fn q_QProcess_kill(_: P);
    fn q_QProcess_close(_: P);
    fn q_QProcess_waitForBytesWritten(_: P) -> i32;
    fn q_QProcess_state(_: P) -> i64;
    fn q_QProcess_error(_: P) -> i64;
    fn q_QProcess_start(_: P);
    fn q_QProcess_new_Object(_: P) -> P;
    fn q_QProcess_open_OpenModeFlag(_: P, _: i64) -> i32;
    fn q_QProcess_execute(_: *const u8, _: usize) -> i64;
    fn q_QProcess_waitForBytesWritten_i(_: P, _: i64) -> i32;
    fn q_QProcess_start_s(_: P, _: *const u8, _: usize);
    fn q_QProcess_start_OpenModeFlag(_: P, _: i64);
    fn q_QProcess_execute_s_ss(_: *const u8, _: usize, _: *const u8, _: usize) -> i64;
    fn q_QProcess_start_s_ss(_: P, _: *const u8, _: usize, _: *const u8, _: usize);
    fn q_QProcess_start_s_ss_OpenModeFlag(_: P, _: *const u8, _: usize, _: *const u8, _: usize, _: i64);
    fn q_QProcess_on_stateChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QProcess_on_finished(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QProcess_on_started(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QRect_new() -> P;
    fn q_QRect_size(_: P) -> P;
    fn q_QRect_height(_: P) -> i64;
    fn q_QRect_width(_: P) -> i64;
    fn q_QRect_center(_: P) -> P;
    fn q_QRect_y(_: P) -> i64;
    fn q_QRect_x(_: P) -> i64;
    fn q_QRect_bottom(_: P) -> i64;
    fn q_QRect_right(_: P) -> i64;
    fn q_QRect_top(_: P) -> i64;
    fn q_QRect_left(_: P) -> i64;
    fn q_QRect_isValid(_: P) -> i32;
    fn q_QRect_isEmpty(_: P) -> i32;
    fn q_QRect_isNull(_: P) -> i32;
    fn q_QRect_normalized(_: P) -> P;
    fn q_QRect_new_Rect(_: P) -> P;
    fn q_QRect_moveBottom(_: P, _: i64);
    fn q_QRect_moveRight(_: P, _: i64);
    fn q_QRect_moveTo(_: P, _: P);
    fn q_QRect_translate(_: P, _: P);
    fn q_QRect_contains(_: P, _: P) -> i32;
    fn q_QRect_contains_Rect(_: P, _: P) -> i32;
    fn q_QRect_new_Point_Point(_: P, _: P) -> P;
    fn q_QRect_new_Point_Size(_: P, _: P) -> P;
    fn q_QRect_moveTo_i_i(_: P, _: i64, _: i64);
    fn q_QRect_translate_i_i(_: P, _: i64, _: i64);
    fn q_QRect_contains_Point_b(_: P, _: P, _: i32) -> i32;
    fn q_QRect_contains_Rect_b(_: P, _: P, _: i32) -> i32;
    fn q_QRect_contains_i_i(_: P, _: i64, _: i64) -> i32;
    fn q_QRect_contains_i_i_b(_: P, _: i64, _: i64, _: i32) -> i32;
    fn q_QRect_new_i_i_i_i(_: i64, _: i64, _: i64, _: i64) -> P;
    fn q_QRect_adjusted(_: P, _: i64, _: i64, _: i64, _: i64) -> P;
    fn q_QRect_clone(_: P) -> P;
    fn q_QRect_drop(_: P);
    fn q_QRectF_new() -> P;
    fn q_QRectF_toRect(_: P) -> P;
    fn q_QRectF_height(_: P) -> f64;
    fn q_QRectF_width(_: P) -> f64;
    fn q_QRectF_center(_: P) -> P;
    fn q_QRectF_y(_: P) -> f64;
    fn q_QRectF_x(_: P) -> f64;
    fn q_QRectF_isValid(_: P) -> i32;
    fn q_QRectF_isEmpty(_: P) -> i32;
    fn q_QRectF_isNull(_: P) -> i32;
    fn q_QRectF_bottom(_: P) -> f64;
    fn q_QRectF_right(_: P) -> f64;
    fn q_QRectF_top(_: P) -> f64;
    fn q_QRectF_left(_: P) -> f64;
    fn q_QRectF_normalized(_: P) -> P;
    fn q_QRectF_new_Rect(_: P) -> P;
    fn q_QRectF_new_RectF(_: P) -> P;
    fn q_QRectF_moveTo(_: P, _: P);
    fn q_QRectF_translate(_: P, _: P);
    fn q_QRectF_moveBottom(_: P, _: f64);
    fn q_QRectF_moveRight(_: P, _: f64);
    fn q_QRectF_contains(_: P, _: P) -> i32;
    fn q_QRectF_contains_RectF(_: P, _: P) -> i32;
    fn q_QRectF_new_PointF_PointF(_: P, _: P) -> P;
    fn q_QRectF_moveTo_f_f(_: P, _: f64, _: f64);
    fn q_QRectF_translate_f_f(_: P, _: f64, _: f64);
    fn q_QRectF_contains_f_f(_: P, _: f64, _: f64) -> i32;
    fn q_QRectF_new_f_f_f_f(_: f64, _: f64, _: f64, _: f64) -> P;
    fn q_QRectF_adjusted(_: P, _: f64, _: f64, _: f64, _: f64) -> P;
    fn q_QRectF_clone(_: P) -> P;
    fn q_QRectF_drop(_: P);
    fn q_QSize_new() -> P;
    fn q_QSize_height(_: P) -> i64;
    fn q_QSize_width(_: P) -> i64;
    fn q_QSize_isValid(_: P) -> i32;
    fn q_QSize_isEmpty(_: P) -> i32;
    fn q_QSize_isNull(_: P) -> i32;
    fn q_QSize_new_Size(_: P) -> P;
    fn q_QSize_new_i_i(_: i64, _: i64) -> P;
    fn q_QSize_scaled(_: P, _: P, _: i64) -> P;
    fn q_QSize_scale(_: P, _: P, _: i64);
    fn q_QSize_scaled_i_i_AspectRatioMode(_: P, _: i64, _: i64, _: i64) -> P;
    fn q_QSize_scale_i_i_AspectRatioMode(_: P, _: i64, _: i64, _: i64);
    fn q_QSize_clone(_: P) -> P;
    fn q_QSize_drop(_: P);
    fn q_QTimer_new() -> P;
    fn q_QTimer_id(_: P) -> i64;
    fn q_QTimer_stop(_: P);
    fn q_QTimer_start(_: P);
    fn q_QTimer_interval(_: P) -> i64;
    fn q_QTimer_isActive(_: P) -> i32;
    fn q_QTimer_new_Object(_: P) -> P;
    fn q_QTimer_setTimerType(_: P, _: i64);
    fn q_QTimer_start_i(_: P, _: i64);
    fn q_QTimer_setSingleShot(_: P, _: i32);
    fn q_QTimer_setInterval(_: P, _: i64);
    fn q_QTimer_singleShot(_: i64, _: P, _: Cb, _: Dr);
    fn q_QTimer_singleShot_i_TimerType_cb(_: i64, _: i64, _: P, _: Cb, _: Dr);
    fn q_QTimer_on_timeout(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QTimeZone_new() -> P;
    fn q_QTimeZone_id(_: P) -> P;
    fn q_QTimeZone_isValid(_: P) -> i32;
    fn q_QTimeZone_new_Initialization(_: i64) -> P;
    fn q_QTimeZone_new_y(_: *const u8, _: usize) -> P;
    fn q_QTimeZone_new_i(_: i64) -> P;
    fn q_QTimeZone_new_TimeZone(_: P) -> P;
    fn q_QTimeZone_swap(_: P, _: P);
    fn q_QTimeZone_new_y_i_s_s(_: *const u8, _: usize, _: i64, _: *const u8, _: usize, _: *const u8, _: usize) -> P;
    fn q_QTimeZone_new_y_i_s_s_Country(_: *const u8, _: usize, _: i64, _: *const u8, _: usize, _: *const u8, _: usize, _: i64) -> P;
    fn q_QTimeZone_new_y_i_s_s_Country_s(_: *const u8, _: usize, _: i64, _: *const u8, _: usize, _: *const u8, _: usize, _: i64, _: *const u8, _: usize) -> P;
    fn q_QTimeZone_clone(_: P) -> P;
    fn q_QTimeZone_drop(_: P);
    fn q_QUrl_new() -> P;
    fn q_QUrl_query(_: P) -> P;
    fn q_QUrl_errorString(_: P) -> P;
    fn q_QUrl_toString(_: P) -> P;
    fn q_QUrl_fragment(_: P) -> P;
    fn q_QUrl_path(_: P) -> P;
    fn q_QUrl_port(_: P) -> i64;
    fn q_QUrl_host(_: P) -> P;
    fn q_QUrl_password(_: P) -> P;
    fn q_QUrl_scheme(_: P) -> P;
    fn q_QUrl_clear(_: P);
    fn q_QUrl_isEmpty(_: P) -> i32;
    fn q_QUrl_isValid(_: P) -> i32;
    fn q_QUrl_url(_: P) -> P;
    fn q_QUrl_new_s(_: *const u8, _: usize) -> P;
    fn q_QUrl_new_Url(_: P) -> P;
    fn q_QUrl_adjusted(_: P, _: i64) -> P;
    fn q_QUrl_query_ComponentFormattingOption(_: P, _: i64) -> P;
    fn q_QUrl_swap(_: P, _: P);
    fn q_QUrl_toPercentEncoding(_: *const u8, _: usize) -> P;
    fn q_QUrl_toString_UrlFormattingOption(_: P, _: i64) -> P;
    fn q_QUrl_toString_ComponentFormattingOption(_: P, _: i64) -> P;
    fn q_QUrl_fromLocalFile(_: *const u8, _: usize) -> P;
    fn q_QUrl_fragment_ComponentFormattingOption(_: P, _: i64) -> P;
    fn q_QUrl_path_ComponentFormattingOption(_: P, _: i64) -> P;
    fn q_QUrl_port_i(_: P, _: i64) -> i64;
    fn q_QUrl_host_ComponentFormattingOption(_: P, _: i64) -> P;
    fn q_QUrl_password_ComponentFormattingOption(_: P, _: i64) -> P;
    fn q_QUrl_setUrl(_: P, _: *const u8, _: usize);
    fn q_QUrl_url_UrlFormattingOption(_: P, _: i64) -> P;
    fn q_QUrl_new_s_ParsingMode(_: *const u8, _: usize, _: i64) -> P;
    fn q_QUrl_toPercentEncoding_s_y(_: *const u8, _: usize, _: *const u8, _: usize) -> P;
    fn q_QUrl_setUrl_s_ParsingMode(_: P, _: *const u8, _: usize, _: i64);
    fn q_QUrl_toPercentEncoding_s_y_y(_: *const u8, _: usize, _: *const u8, _: usize, _: *const u8, _: usize) -> P;
    fn q_QUrl_clone(_: P) -> P;
    fn q_QUrl_drop(_: P);
    fn q_QAbstractFileIconProvider_new() -> P;
    fn q_QAbstractFileIconProvider_type(_: P, _: P) -> P;
    fn q_QAbstractFileIconProvider_icon(_: P, _: i64) -> P;
    fn q_QAbstractFileIconProvider_icon_FileInfo(_: P, _: P) -> P;
    fn q_QAbstractFileIconProvider_delete(_: P);
    fn q_QAction_new() -> P;
    fn q_QAction_menu(_: P) -> P;
    fn q_QAction_shortcuts(_: P) -> P;
    fn q_QAction_toggle(_: P);
    fn q_QAction_isVisible(_: P) -> i32;
    fn q_QAction_isEnabled(_: P) -> i32;
    fn q_QAction_isChecked(_: P) -> i32;
    fn q_QAction_data(_: P) -> P;
    fn q_QAction_font(_: P) -> P;
    fn q_QAction_text(_: P) -> P;
    fn q_QAction_icon(_: P) -> P;
    fn q_QAction_new_Object(_: P) -> P;
    fn q_QAction_new_s(_: *const u8, _: usize) -> P;
    fn q_QAction_setMenu(_: P, _: P);
    fn q_QAction_setVisible(_: P, _: i32);
    fn q_QAction_setEnabled(_: P, _: i32);
    fn q_QAction_setChecked(_: P, _: i32);
    fn q_QAction_activate(_: P, _: i64);
    fn q_QAction_setData(_: P, _: *const u8, _: usize);
    fn q_QAction_setCheckable(_: P, _: i32);
    fn q_QAction_setFont(_: P, _: P);
    fn q_QAction_setShortcutContext(_: P, _: i64);
    fn q_QAction_setShortcut(_: P, _: P);
    fn q_QAction_setToolTip(_: P, _: *const u8, _: usize);
    fn q_QAction_setText(_: P, _: *const u8, _: usize);
    fn q_QAction_setIcon(_: P, _: P);
    fn q_QAction_new_s_Object(_: *const u8, _: usize, _: P) -> P;
    fn q_QAction_new_Icon_s(_: P, _: *const u8, _: usize) -> P;
    fn q_QAction_new_Icon_s_Object(_: P, _: *const u8, _: usize, _: P) -> P;
    fn q_QAction_on_toggled(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QAction_on_triggered(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QAction_on_changed(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QPaintDevice_devicePixelRatioF(_: P) -> f64;
    fn q_QPaintDevice_devicePixelRatio(_: P) -> f64;
    fn q_QPaintDevice_height(_: P) -> i64;
    fn q_QPaintDevice_width(_: P) -> i64;
    fn q_QPaintDevice_delete(_: P);
    fn q_QPixmap_new() -> P;
    fn q_QPixmap_devicePixelRatio(_: P) -> f64;
    fn q_QPixmap_copy(_: P) -> P;
    fn q_QPixmap_toImage(_: P) -> P;
    fn q_QPixmap_fill(_: P);
    fn q_QPixmap_rect(_: P) -> P;
    fn q_QPixmap_size(_: P) -> P;
    fn q_QPixmap_height(_: P) -> i64;
    fn q_QPixmap_width(_: P) -> i64;
    fn q_QPixmap_isNull(_: P) -> i32;
    fn q_QPixmap_new_Size(_: P) -> P;
    fn q_QPixmap_new_s(_: *const u8, _: usize) -> P;
    fn q_QPixmap_new_Pixmap(_: P) -> P;
    fn q_QPixmap_setDevicePixelRatio(_: P, _: f64);
    fn q_QPixmap_swap(_: P, _: P);
    fn q_QPixmap_copy_Rect(_: P, _: P) -> P;
    fn q_QPixmap_save(_: P, _: *const u8, _: usize) -> i32;
    fn q_QPixmap_save_IODevice(_: P, _: P) -> i32;
    fn q_QPixmap_loadFromData(_: P, _: *const u8, _: usize) -> i32;
    fn q_QPixmap_load(_: P, _: *const u8, _: usize) -> i32;
    fn q_QPixmap_fromImage(_: P) -> P;
    fn q_QPixmap_scaledToWidth(_: P, _: i64) -> P;
    fn q_QPixmap_scaled(_: P, _: P) -> P;
    fn q_QPixmap_fill_Color(_: P, _: P);
    fn q_QPixmap_new_i_i(_: i64, _: i64) -> P;
    fn q_QPixmap_new_s_s(_: *const u8, _: usize, _: *const u8, _: usize) -> P;
    fn q_QPixmap_save_s_s(_: P, _: *const u8, _: usize, _: *const u8, _: usize) -> i32;
    fn q_QPixmap_save_IODevice_s(_: P, _: P, _: *const u8, _: usize) -> i32;
    fn q_QPixmap_loadFromData_y_s(_: P, _: *const u8, _: usize, _: *const u8, _: usize) -> i32;
    fn q_QPixmap_load_s_s(_: P, _: *const u8, _: usize, _: *const u8, _: usize) -> i32;
    fn q_QPixmap_fromImage_Image_ImageConversionFlag(_: P, _: i64) -> P;
    fn q_QPixmap_scaledToWidth_i_TransformationMode(_: P, _: i64, _: i64) -> P;
    fn q_QPixmap_scaled_i_i(_: P, _: i64, _: i64) -> P;
    fn q_QPixmap_scaled_Size_AspectRatioMode(_: P, _: P, _: i64) -> P;
    fn q_QPixmap_new_s_s_ImageConversionFlag(_: *const u8, _: usize, _: *const u8, _: usize, _: i64) -> P;
    fn q_QPixmap_save_s_s_i(_: P, _: *const u8, _: usize, _: *const u8, _: usize, _: i64) -> i32;
    fn q_QPixmap_save_IODevice_s_i(_: P, _: P, _: *const u8, _: usize, _: i64) -> i32;
    fn q_QPixmap_loadFromData_y_s_ImageConversionFlag(_: P, _: *const u8, _: usize, _: *const u8, _: usize, _: i64) -> i32;
    fn q_QPixmap_load_s_s_ImageConversionFlag(_: P, _: *const u8, _: usize, _: *const u8, _: usize, _: i64) -> i32;
    fn q_QPixmap_scaled_i_i_AspectRatioMode(_: P, _: i64, _: i64, _: i64) -> P;
    fn q_QPixmap_scaled_Size_AspectRatioMode_TransformationMode(_: P, _: P, _: i64, _: i64) -> P;
    fn q_QPixmap_copy_i_i_i_i(_: P, _: i64, _: i64, _: i64, _: i64) -> P;
    fn q_QPixmap_scaled_i_i_AspectRatioMode_TransformationMode(_: P, _: i64, _: i64, _: i64, _: i64) -> P;
    fn q_QPixmap_clone(_: P) -> P;
    fn q_QPixmap_drop(_: P);
    fn q_QColor_new() -> P;
    fn q_QColor_lightnessF(_: P) -> f64;
    fn q_QColor_isValid(_: P) -> i32;
    fn q_QColor_value(_: P) -> i64;
    fn q_QColor_blue(_: P) -> i64;
    fn q_QColor_green(_: P) -> i64;
    fn q_QColor_red(_: P) -> i64;
    fn q_QColor_alpha(_: P) -> i64;
    fn q_QColor_name(_: P) -> P;
    fn q_QColor_new_GlobalColor(_: i64) -> P;
    fn q_QColor_new_i(_: i64) -> P;
    fn q_QColor_new_s(_: *const u8, _: usize) -> P;
    fn q_QColor_new_Color(_: P) -> P;
    fn q_QColor_fromString(_: *const u8, _: usize) -> P;
    fn q_QColor_setAlpha(_: P, _: i64);
    fn q_QColor_name_NameFormat(_: P, _: i64) -> P;
    fn q_QColor_new_i_i_i(_: i64, _: i64, _: i64) -> P;
    fn q_QColor_new_i_i_i_i(_: i64, _: i64, _: i64, _: i64) -> P;
    fn q_QColor_clone(_: P) -> P;
    fn q_QColor_drop(_: P);
    fn q_QBrush_new() -> P;
    fn q_QBrush_color(_: P) -> P;
    fn q_QBrush_style(_: P) -> i64;
    fn q_QBrush_new_BrushStyle(_: i64) -> P;
    fn q_QBrush_new_Color(_: P) -> P;
    fn q_QBrush_new_Pixmap(_: P) -> P;
    fn q_QBrush_new_Image(_: P) -> P;
    fn q_QBrush_new_Brush(_: P) -> P;
    fn q_QBrush_swap(_: P, _: P);
    fn q_QBrush_setColor(_: P, _: P);
    fn q_QBrush_setColor_GlobalColor(_: P, _: i64);
    fn q_QBrush_setStyle(_: P, _: i64);
    fn q_QBrush_new_Color_BrushStyle(_: P, _: i64) -> P;
    fn q_QBrush_new_Color_Pixmap(_: P, _: P) -> P;
    fn q_QBrush_clone(_: P) -> P;
    fn q_QBrush_drop(_: P);
    fn q_QGradient_new() -> P;
    fn q_QGradient_type(_: P) -> i64;
    fn q_QGradient_new_Preset(_: i64) -> P;
    fn q_QGradient_new_Gradient(_: P) -> P;
    fn q_QGradient_setColorAt(_: P, _: f64, _: P);
    fn q_QGradient_clone(_: P) -> P;
    fn q_QGradient_drop(_: P);
    fn q_QLinearGradient_new() -> P;
    fn q_QLinearGradient_start(_: P) -> P;
    fn q_QLinearGradient_new_LinearGradient(_: P) -> P;
    fn q_QLinearGradient_new_PointF_PointF(_: P, _: P) -> P;
    fn q_QLinearGradient_new_f_f_f_f(_: f64, _: f64, _: f64, _: f64) -> P;
    fn q_QLinearGradient_clone(_: P) -> P;
    fn q_QLinearGradient_drop(_: P);
    fn q_QRadialGradient_new() -> P;
    fn q_QRadialGradient_radius(_: P) -> f64;
    fn q_QRadialGradient_center(_: P) -> P;
    fn q_QRadialGradient_new_RadialGradient(_: P) -> P;
    fn q_QRadialGradient_new_PointF_f(_: P, _: f64) -> P;
    fn q_QRadialGradient_new_PointF_f_PointF(_: P, _: f64, _: P) -> P;
    fn q_QRadialGradient_new_f_f_f(_: f64, _: f64, _: f64) -> P;
    fn q_QRadialGradient_new_PointF_f_PointF_f(_: P, _: f64, _: P, _: f64) -> P;
    fn q_QRadialGradient_new_f_f_f_f_f(_: f64, _: f64, _: f64, _: f64, _: f64) -> P;
    fn q_QRadialGradient_new_f_f_f_f_f_f(_: f64, _: f64, _: f64, _: f64, _: f64, _: f64) -> P;
    fn q_QRadialGradient_clone(_: P) -> P;
    fn q_QRadialGradient_drop(_: P);
    fn q_QClipboard_pixmap(_: P) -> P;
    fn q_QClipboard_image(_: P) -> P;
    fn q_QClipboard_mimeData(_: P) -> P;
    fn q_QClipboard_text(_: P) -> P;
    fn q_QClipboard_clear(_: P);
    fn q_QClipboard_setPixmap(_: P, _: P);
    fn q_QClipboard_pixmap_Mode(_: P, _: i64) -> P;
    fn q_QClipboard_image_Mode(_: P, _: i64) -> P;
    fn q_QClipboard_setMimeData(_: P, _: P);
    fn q_QClipboard_mimeData_Mode(_: P, _: i64) -> P;
    fn q_QClipboard_setText(_: P, _: *const u8, _: usize);
    fn q_QClipboard_text_Mode(_: P, _: i64) -> P;
    fn q_QClipboard_clear_Mode(_: P, _: i64);
    fn q_QClipboard_setPixmap_Pixmap_Mode(_: P, _: P, _: i64);
    fn q_QClipboard_setMimeData_MimeData_Mode(_: P, _: P, _: i64);
    fn q_QClipboard_setText_s_Mode(_: P, _: *const u8, _: usize, _: i64);
    fn q_QClipboard_on_dataChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QClipboard_on_changed(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QCursor_new() -> P;
    fn q_QCursor_pos() -> P;
    fn q_QCursor_pixmap(_: P) -> P;
    fn q_QCursor_new_Pixmap(_: P) -> P;
    fn q_QCursor_new_Cursor(_: P) -> P;
    fn q_QCursor_swap(_: P, _: P);
    fn q_QCursor_pos_Screen(_: P) -> P;
    fn q_QCursor_new_Pixmap_i(_: P, _: i64) -> P;
    fn q_QCursor_new_Pixmap_i_i(_: P, _: i64, _: i64) -> P;
    fn q_QCursor_clone(_: P) -> P;
    fn q_QCursor_drop(_: P);
    fn q_QDesktopServices_new() -> P;
    fn q_QDesktopServices_new_DesktopServices(_: P) -> P;
    fn q_QDesktopServices_openUrl(_: P) -> i32;
    fn q_QDesktopServices_clone(_: P) -> P;
    fn q_QDesktopServices_drop(_: P);
    fn q_QDrag_cancel();
    fn q_QDrag_target(_: P) -> P;
    fn q_QDrag_pixmap(_: P) -> P;
    fn q_QDrag_mimeData(_: P) -> P;
    fn q_QDrag_exec(_: P) -> i64;
    fn q_QDrag_new(_: P) -> P;
    fn q_QDrag_setHotSpot(_: P, _: P);
    fn q_QDrag_setPixmap(_: P, _: P);
    fn q_QDrag_setMimeData(_: P, _: P);
    fn q_QDrag_exec_DropAction(_: P, _: i64) -> i64;
    fn q_QDrag_exec_DropAction_DropAction(_: P, _: i64, _: i64) -> i64;
    fn q_QInputEvent_timestamp(_: P) -> i64;
    fn q_QInputEvent_modifiers(_: P) -> i64;
    fn q_QInputEvent_delete(_: P);
    fn q_QKeyEvent_count(_: P) -> i64;
    fn q_QKeyEvent_text(_: P) -> P;
    fn q_QKeyEvent_modifiers(_: P) -> i64;
    fn q_QKeyEvent_key(_: P) -> i64;
    fn q_QKeyEvent_new(_: i64, _: i64, _: i64) -> P;
    fn q_QKeyEvent_new_Type_i_KeyboardModifier_s(_: i64, _: i64, _: i64, _: *const u8, _: usize) -> P;
    fn q_QKeyEvent_new_Type_i_KeyboardModifier_s_b(_: i64, _: i64, _: i64, _: *const u8, _: usize, _: i32) -> P;
    fn q_QKeyEvent_new_Type_i_KeyboardModifier_i_i_i(_: i64, _: i64, _: i64, _: i64, _: i64, _: i64) -> P;
    fn q_QKeyEvent_new_Type_i_KeyboardModifier_s_b_i(_: i64, _: i64, _: i64, _: *const u8, _: usize, _: i32, _: i64) -> P;
    fn q_QKeyEvent_new_Type_i_KeyboardModifier_i_i_i_s(_: i64, _: i64, _: i64, _: i64, _: i64, _: i64, _: *const u8, _: usize) -> P;
    fn q_QKeyEvent_new_Type_i_KeyboardModifier_i_i_i_s_b(_: i64, _: i64, _: i64, _: i64, _: i64, _: i64, _: *const u8, _: usize, _: i32) -> P;
    fn q_QKeyEvent_new_Type_i_KeyboardModifier_i_i_i_s_b_i(_: i64, _: i64, _: i64, _: i64, _: i64, _: i64, _: *const u8, _: usize, _: i32, _: i64) -> P;
    fn q_QKeyEvent_delete(_: P);
    fn q_QPaintEvent_rect(_: P) -> P;
    fn q_QPaintEvent_new(_: P) -> P;
    fn q_QPaintEvent_delete(_: P);
    fn q_QMoveEvent_pos(_: P) -> P;
    fn q_QMoveEvent_new(_: P, _: P) -> P;
    fn q_QMoveEvent_delete(_: P);
    fn q_QResizeEvent_size(_: P) -> P;
    fn q_QResizeEvent_new(_: P, _: P) -> P;
    fn q_QResizeEvent_delete(_: P);
    fn q_QCloseEvent_new() -> P;
    fn q_QCloseEvent_delete(_: P);
    fn q_QShowEvent_new() -> P;
    fn q_QShowEvent_delete(_: P);
    fn q_QHideEvent_new() -> P;
    fn q_QHideEvent_delete(_: P);
    fn q_QContextMenuEvent_globalPos(_: P) -> P;
    fn q_QContextMenuEvent_pos(_: P) -> P;
    fn q_QContextMenuEvent_y(_: P) -> i64;
    fn q_QContextMenuEvent_x(_: P) -> i64;
    fn q_QContextMenuEvent_new(_: i64, _: P) -> P;
    fn q_QContextMenuEvent_new_Reason_Point_Point(_: i64, _: P, _: P) -> P;
    fn q_QContextMenuEvent_new_Reason_Point_Point_KeyboardModifier(_: i64, _: P, _: P, _: i64) -> P;
    fn q_QContextMenuEvent_delete(_: P);
    fn q_QDropEvent_modifiers(_: P) -> i64;
    fn q_QDropEvent_buttons(_: P) -> i64;
    fn q_QDropEvent_position(_: P) -> P;
    fn q_QDropEvent_mimeData(_: P) -> P;
    fn q_QDropEvent_acceptProposedAction(_: P);
    fn q_QDropEvent_new(_: P, _: i64, _: P, _: i64, _: i64) -> P;
    fn q_QDropEvent_new_PointF_DropAction_MimeData_MouseButton_KeyboardModifier_Type(_: P, _: i64, _: P, _: i64, _: i64, _: i64) -> P;
    fn q_QDropEvent_delete(_: P);
    fn q_QDragMoveEvent_ignore(_: P);
    fn q_QDragMoveEvent_accept(_: P);
    fn q_QDragMoveEvent_ignore_Rect(_: P, _: P);
    fn q_QDragMoveEvent_accept_Rect(_: P, _: P);
    fn q_QDragMoveEvent_new(_: P, _: i64, _: P, _: i64, _: i64) -> P;
    fn q_QDragMoveEvent_new_Point_DropAction_MimeData_MouseButton_KeyboardModifier_Type(_: P, _: i64, _: P, _: i64, _: i64, _: i64) -> P;
    fn q_QDragMoveEvent_delete(_: P);
    fn q_QDragEnterEvent_new(_: P, _: i64, _: P, _: i64, _: i64) -> P;
    fn q_QDragEnterEvent_delete(_: P);
    fn q_QDragLeaveEvent_new() -> P;
    fn q_QDragLeaveEvent_delete(_: P);
    fn q_QPointerEvent_delete(_: P);
    fn q_QSinglePointEvent_globalPosition(_: P) -> P;
    fn q_QSinglePointEvent_position(_: P) -> P;
    fn q_QSinglePointEvent_buttons(_: P) -> i64;
    fn q_QSinglePointEvent_button(_: P) -> i64;
    fn q_QSinglePointEvent_delete(_: P);
    fn q_QEnterEvent_new(_: P, _: P, _: P) -> P;
    fn q_QEnterEvent_delete(_: P);
    fn q_QMouseEvent_flags(_: P) -> i64;
    fn q_QMouseEvent_pos(_: P) -> P;
    fn q_QMouseEvent_new(_: i64, _: P, _: i64, _: i64, _: i64) -> P;
    fn q_QMouseEvent_new_Type_PointF_PointF_MouseButton_MouseButton_KeyboardModifier(_: i64, _: P, _: P, _: i64, _: i64, _: i64) -> P;
    fn q_QMouseEvent_new_Type_PointF_PointF_PointF_MouseButton_MouseButton_KeyboardModifier(_: i64, _: P, _: P, _: P, _: i64, _: i64, _: i64) -> P;
    fn q_QMouseEvent_delete(_: P);
    fn q_QWheelEvent_phase(_: P) -> i64;
    fn q_QWheelEvent_angleDelta(_: P) -> P;
    fn q_QWheelEvent_pixelDelta(_: P) -> P;
    fn q_QWheelEvent_new(_: P, _: P, _: P, _: P, _: i64, _: i64, _: i64, _: i32) -> P;
    fn q_QWheelEvent_new_PointF_PointF_Point_Point_MouseButton_KeyboardModifier_ScrollPhase_b_MouseEventSource(_: P, _: P, _: P, _: P, _: i64, _: i64, _: i64, _: i32, _: i64) -> P;
    fn q_QWheelEvent_delete(_: P);
    fn q_QFont_new() -> P;
    fn q_QFont_bold(_: P) -> i32;
    fn q_QFont_toString(_: P) -> P;
    fn q_QFont_key(_: P) -> P;
    fn q_QFont_style(_: P) -> i64;
    fn q_QFont_pixelSize(_: P) -> i64;
    fn q_QFont_pointSizeF(_: P) -> f64;
    fn q_QFont_new_ss(_: *const u8, _: usize) -> P;
    fn q_QFont_new_s(_: *const u8, _: usize) -> P;
    fn q_QFont_new_Font(_: P) -> P;
    fn q_QFont_swap(_: P, _: P);
    fn q_QFont_setBold(_: P, _: i32);
    fn q_QFont_resolve(_: P, _: P) -> P;
    fn q_QFont_fromString(_: P, _: *const u8, _: usize) -> i32;
    fn q_QFont_setStyle(_: P, _: i64);
    fn q_QFont_setWeight(_: P, _: i64);
    fn q_QFont_setPixelSize(_: P, _: i64);
    fn q_QFont_setPointSizeF(_: P, _: f64);
    fn q_QFont_new_ss_i(_: *const u8, _: usize, _: i64) -> P;
    fn q_QFont_new_s_i(_: *const u8, _: usize, _: i64) -> P;
    fn q_QFont_setLetterSpacing(_: P, _: i64, _: f64);
    fn q_QFont_new_ss_i_i(_: *const u8, _: usize, _: i64, _: i64) -> P;
    fn q_QFont_new_s_i_i(_: *const u8, _: usize, _: i64, _: i64) -> P;
    fn q_QFont_new_ss_i_i_b(_: *const u8, _: usize, _: i64, _: i64, _: i32) -> P;
    fn q_QFont_new_s_i_i_b(_: *const u8, _: usize, _: i64, _: i64, _: i32) -> P;
    fn q_QFont_clone(_: P) -> P;
    fn q_QFont_drop(_: P);
    fn q_QFontDatabase_new(_: P) -> P;
    fn q_QFontDatabase_addApplicationFont(_: *const u8, _: usize) -> i64;
    fn q_QFontDatabase_bold(_: *const u8, _: usize, _: *const u8, _: usize) -> i32;
    fn q_QFontDatabase_font(_: *const u8, _: usize, _: *const u8, _: usize, _: i64) -> P;
    fn q_QFontDatabase_clone(_: P) -> P;
    fn q_QFontDatabase_drop(_: P);
    fn q_QFontMetrics_height(_: P) -> i64;
    fn q_QFontMetrics_new(_: P) -> P;
    fn q_QFontMetrics_new_FontMetrics(_: P) -> P;
    fn q_QFontMetrics_horizontalAdvance(_: P, _: *const u8, _: usize) -> i64;
    fn q_QFontMetrics_swap(_: P, _: P);
    fn q_QFontMetrics_new_Font_PaintDevice(_: P, _: P) -> P;
    fn q_QFontMetrics_horizontalAdvance_s_i(_: P, _: *const u8, _: usize, _: i64) -> i64;
    fn q_QFontMetrics_size(_: P, _: i64, _: *const u8, _: usize) -> P;
    fn q_QFontMetrics_elidedText(_: P, _: *const u8, _: usize, _: i64, _: i64) -> P;
    fn q_QFontMetrics_size_i_s_i(_: P, _: i64, _: *const u8, _: usize, _: i64) -> P;
    fn q_QFontMetrics_elidedText_s_TextElideMode_i_i(_: P, _: *const u8, _: usize, _: i64, _: i64, _: i64) -> P;
    fn q_QFontMetrics_clone(_: P) -> P;
    fn q_QFontMetrics_drop(_: P);
    fn q_QGuiApplication_sync();
    fn q_QGuiApplication_devicePixelRatio(_: P) -> f64;
    fn q_QGuiApplication_exec() -> i64;
    fn q_QGuiApplication_palette() -> P;
    fn q_QGuiApplication_clipboard() -> P;
    fn q_QGuiApplication_font() -> P;
    fn q_QGuiApplication_restoreOverrideCursor();
    fn q_QGuiApplication_screens() -> P;
    fn q_QGuiApplication_primaryScreen() -> P;
    fn q_QGuiApplication_screenAt(_: P) -> P;
    fn q_QGuiApplication_setWindowIcon(_: P);
    fn q_QGuiApplication_setLayoutDirection(_: i64);
    fn q_QGuiApplication_setFont(_: P);
    fn q_QGuiApplication_setOverrideCursor(_: P);
    fn q_QGuiApplication_notify(_: P, _: P, _: P) -> i32;
    fn q_QGuiApplication_on_applicationStateChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QIcon_new() -> P;
    fn q_QIcon_name(_: P) -> P;
    fn q_QIcon_isNull(_: P) -> i32;
    fn q_QIcon_new_Pixmap(_: P) -> P;
    fn q_QIcon_new_Icon(_: P) -> P;
    fn q_QIcon_new_s(_: *const u8, _: usize) -> P;
    fn q_QIcon_swap(_: P, _: P);
    fn q_QIcon_addPixmap(_: P, _: P);
    fn q_QIcon_pixmap(_: P, _: P) -> P;
    fn q_QIcon_pixmap_i(_: P, _: i64) -> P;
    fn q_QIcon_addPixmap_Pixmap_Mode(_: P, _: P, _: i64);
    fn q_QIcon_pixmap_Size_f(_: P, _: P, _: f64) -> P;
    fn q_QIcon_pixmap_Size_Mode(_: P, _: P, _: i64) -> P;
    fn q_QIcon_pixmap_i_i(_: P, _: i64, _: i64) -> P;
    fn q_QIcon_pixmap_i_Mode(_: P, _: i64, _: i64) -> P;
    fn q_QIcon_addPixmap_Pixmap_Mode_State(_: P, _: P, _: i64, _: i64);
    fn q_QIcon_pixmap_Size_f_Mode(_: P, _: P, _: f64, _: i64) -> P;
    fn q_QIcon_pixmap_Size_Mode_State(_: P, _: P, _: i64, _: i64) -> P;
    fn q_QIcon_pixmap_i_i_Mode(_: P, _: i64, _: i64, _: i64) -> P;
    fn q_QIcon_pixmap_i_Mode_State(_: P, _: i64, _: i64, _: i64) -> P;
    fn q_QIcon_pixmap_Size_f_Mode_State(_: P, _: P, _: f64, _: i64, _: i64) -> P;
    fn q_QIcon_pixmap_i_i_Mode_State(_: P, _: i64, _: i64, _: i64, _: i64) -> P;
    fn q_QIcon_clone(_: P) -> P;
    fn q_QIcon_drop(_: P);
    fn q_QImage_new() -> P;
    fn q_QImage_flip(_: P);
    fn q_QImage_devicePixelRatio(_: P) -> f64;
    fn q_QImage_text(_: P) -> P;
    fn q_QImage_rect(_: P) -> P;
    fn q_QImage_size(_: P) -> P;
    fn q_QImage_height(_: P) -> i64;
    fn q_QImage_width(_: P) -> i64;
    fn q_QImage_format(_: P) -> i64;
    fn q_QImage_copy(_: P) -> P;
    fn q_QImage_isNull(_: P) -> i32;
    fn q_QImage_new_s(_: *const u8, _: usize) -> P;
    fn q_QImage_new_Image(_: P) -> P;
    fn q_QImage_flip_Orientation(_: P, _: i64);
    fn q_QImage_pixelColor(_: P, _: P) -> P;
    fn q_QImage_setDevicePixelRatio(_: P, _: f64);
    fn q_QImage_swap(_: P, _: P);
    fn q_QImage_text_s(_: P, _: *const u8, _: usize) -> P;
    fn q_QImage_setOffset(_: P, _: P);
    fn q_QImage_save(_: P, _: *const u8, _: usize) -> i32;
    fn q_QImage_save_IODevice(_: P, _: P) -> i32;
    fn q_QImage_loadFromData(_: P, _: *const u8, _: usize) -> i32;
    fn q_QImage_load(_: P, _: *const u8, _: usize) -> i32;
    fn q_QImage_scaledToWidth(_: P, _: i64) -> P;
    fn q_QImage_scaled(_: P, _: P) -> P;
    fn q_QImage_fill(_: P, _: i64);
    fn q_QImage_fill_GlobalColor(_: P, _: i64);
    fn q_QImage_fill_Color(_: P, _: P);
    fn q_QImage_color(_: P, _: i64) -> i64;
    fn q_QImage_copy_Rect(_: P, _: P) -> P;
    fn q_QImage_new_Size_Format(_: P, _: i64) -> P;
    fn q_QImage_new_s_s(_: *const u8, _: usize, _: *const u8, _: usize) -> P;
    fn q_QImage_pixelColor_i_i(_: P, _: i64, _: i64) -> P;
    fn q_QImage_setText(_: P, _: *const u8, _: usize, _: *const u8, _: usize);
    fn q_QImage_save_s_s(_: P, _: *const u8, _: usize, _: *const u8, _: usize) -> i32;
    fn q_QImage_save_IODevice_s(_: P, _: P, _: *const u8, _: usize) -> i32;
    fn q_QImage_loadFromData_y_s(_: P, _: *const u8, _: usize, _: *const u8, _: usize) -> i32;
    fn q_QImage_load_IODevice_s(_: P, _: P, _: *const u8, _: usize) -> i32;
    fn q_QImage_load_s_s(_: P, _: *const u8, _: usize, _: *const u8, _: usize) -> i32;
    fn q_QImage_scaledToWidth_i_TransformationMode(_: P, _: i64, _: i64) -> P;
    fn q_QImage_scaled_i_i(_: P, _: i64, _: i64) -> P;
    fn q_QImage_scaled_Size_AspectRatioMode(_: P, _: P, _: i64) -> P;
    fn q_QImage_setColor(_: P, _: i64, _: i64);
    fn q_QImage_new_i_i_Format(_: i64, _: i64, _: i64) -> P;
    fn q_QImage_save_s_s_i(_: P, _: *const u8, _: usize, _: *const u8, _: usize, _: i64) -> i32;
    fn q_QImage_save_IODevice_s_i(_: P, _: P, _: *const u8, _: usize, _: i64) -> i32;
    fn q_QImage_scaled_i_i_AspectRatioMode(_: P, _: i64, _: i64, _: i64) -> P;
    fn q_QImage_scaled_Size_AspectRatioMode_TransformationMode(_: P, _: P, _: i64, _: i64) -> P;
    fn q_QImage_scaled_i_i_AspectRatioMode_TransformationMode(_: P, _: i64, _: i64, _: i64, _: i64) -> P;
    fn q_QImage_copy_i_i_i_i(_: P, _: i64, _: i64, _: i64, _: i64) -> P;
    fn q_QImage_clone(_: P) -> P;
    fn q_QImage_drop(_: P);
    fn q_QKeySequence_new() -> P;
    fn q_QKeySequence_toString(_: P) -> P;
    fn q_QKeySequence_isEmpty(_: P) -> i32;
    fn q_QKeySequence_count(_: P) -> i64;
    fn q_QKeySequence_new_KeySequence(_: P) -> P;
    fn q_QKeySequence_new_StandardKey(_: i64) -> P;
    fn q_QKeySequence_new_s(_: *const u8, _: usize) -> P;
    fn q_QKeySequence_new_i(_: i64) -> P;
    fn q_QKeySequence_fromString(_: *const u8, _: usize) -> P;
    fn q_QKeySequence_toString_SequenceFormat(_: P, _: i64) -> P;
    fn q_QKeySequence_swap(_: P, _: P);
    fn q_QKeySequence_new_s_SequenceFormat(_: *const u8, _: usize, _: i64) -> P;
    fn q_QKeySequence_new_i_i(_: i64, _: i64) -> P;
    fn q_QKeySequence_fromString_s_SequenceFormat(_: *const u8, _: usize, _: i64) -> P;
    fn q_QKeySequence_new_i_i_i(_: i64, _: i64, _: i64) -> P;
    fn q_QKeySequence_new_i_i_i_i(_: i64, _: i64, _: i64, _: i64) -> P;
    fn q_QKeySequence_clone(_: P) -> P;
    fn q_QKeySequence_drop(_: P);
    fn q_QPagedPaintDevice_delete(_: P);
    fn q_QPainter_new() -> P;
    fn q_QPainter_viewport(_: P) -> P;
    fn q_QPainter_window(_: P) -> P;
    fn q_QPainter_restore(_: P);
    fn q_QPainter_save(_: P);
    fn q_QPainter_fontMetrics(_: P) -> P;
    fn q_QPainter_font(_: P) -> P;
    fn q_QPainter_isActive(_: P) -> i32;
    fn q_QPainter_end(_: P) -> i32;
    fn q_QPainter_new_PaintDevice(_: P) -> P;
    fn q_QPainter_setOpacity(_: P, _: f64);
    fn q_QPainter_drawPoint(_: P, _: P);
    fn q_QPainter_drawPoint_Point(_: P, _: P);
    fn q_QPainter_drawRect(_: P, _: P);
    fn q_QPainter_drawRect_Rect(_: P, _: P);
    fn q_QPainter_setRenderHint(_: P, _: i64);
    fn q_QPainter_setLayoutDirection(_: P, _: i64);
    fn q_QPainter_drawPolygon(_: P, _: P);
    fn q_QPainter_drawPolyline(_: P, _: P);
    fn q_QPainter_drawEllipse(_: P, _: P);
    fn q_QPainter_drawEllipse_Rect(_: P, _: P);
    fn q_QPainter_drawPath(_: P, _: P);
    fn q_QPainter_translate(_: P, _: P);
    fn q_QPainter_translate_Point(_: P, _: P);
    fn q_QPainter_rotate(_: P, _: f64);
    fn q_QPainter_setClipping(_: P, _: i32);
    fn q_QPainter_setClipPath(_: P, _: P);
    fn q_QPainter_setBrush(_: P, _: P);
    fn q_QPainter_setBrush_BrushStyle(_: P, _: i64);
    fn q_QPainter_setPen(_: P, _: P);
    fn q_QPainter_setPen_Pen(_: P, _: P);
    fn q_QPainter_setPen_PenStyle(_: P, _: i64);
    fn q_QPainter_setFont(_: P, _: P);
    fn q_QPainter_drawImage(_: P, _: P, _: P);
    fn q_QPainter_drawImage_Rect_Image(_: P, _: P, _: P);
    fn q_QPainter_drawImage_PointF_Image(_: P, _: P, _: P);
    fn q_QPainter_drawImage_Point_Image(_: P, _: P, _: P);
    fn q_QPainter_drawPoint_i_i(_: P, _: i64, _: i64);
    fn q_QPainter_drawLine(_: P, _: P, _: P);
    fn q_QPainter_drawLine_PointF_PointF(_: P, _: P, _: P);
    fn q_QPainter_setRenderHint_RenderHint_b(_: P, _: i64, _: i32);
    fn q_QPainter_fillRect(_: P, _: P, _: P);
    fn q_QPainter_fillRect_Rect_Brush(_: P, _: P, _: P);
    fn q_QPainter_fillRect_RectF_Color(_: P, _: P, _: P);
    fn q_QPainter_fillRect_Rect_Color(_: P, _: P, _: P);
    fn q_QPainter_fillRect_Rect_GlobalColor(_: P, _: P, _: i64);
    fn q_QPainter_fillRect_RectF_GlobalColor(_: P, _: P, _: i64);
    fn q_QPainter_fillRect_Rect_BrushStyle(_: P, _: P, _: i64);
    fn q_QPainter_fillRect_RectF_BrushStyle(_: P, _: P, _: i64);
    fn q_QPainter_fillRect_Rect_Preset(_: P, _: P, _: i64);
    fn q_QPainter_fillRect_RectF_Preset(_: P, _: P, _: i64);
    fn q_QPainter_drawText(_: P, _: P, _: *const u8, _: usize);
    fn q_QPainter_drawText_RectF_s(_: P, _: P, _: *const u8, _: usize);
    fn q_QPainter_drawText_Point_s(_: P, _: P, _: *const u8, _: usize);
    fn q_QPainter_drawPixmap(_: P, _: P, _: P);
    fn q_QPainter_drawPixmap_Point_Pixmap(_: P, _: P, _: P);
    fn q_QPainter_drawPixmap_Rect_Pixmap(_: P, _: P, _: P);
    fn q_QPainter_drawTiledPixmap(_: P, _: P, _: P);
    fn q_QPainter_drawTiledPixmap_Rect_Pixmap(_: P, _: P, _: P);
    fn q_QPainter_drawPolygon_PolygonF_FillRule(_: P, _: P, _: i64);
    fn q_QPainter_fillPath(_: P, _: P, _: P);
    fn q_QPainter_translate_f_f(_: P, _: f64, _: f64);
    fn q_QPainter_scale(_: P, _: f64, _: f64);
    fn q_QPainter_setClipPath_PainterPath_ClipOperation(_: P, _: P, _: i64);
    fn q_QPainter_drawRoundedRect(_: P, _: P, _: f64, _: f64);
    fn q_QPainter_drawRoundedRect_Rect_f_f(_: P, _: P, _: f64, _: f64);
    fn q_QPainter_drawImage_RectF_Image_RectF(_: P, _: P, _: P, _: P);
    fn q_QPainter_drawImage_Rect_Image_Rect(_: P, _: P, _: P, _: P);
    fn q_QPainter_drawImage_PointF_Image_RectF(_: P, _: P, _: P, _: P);
    fn q_QPainter_drawImage_Point_Image_Rect(_: P, _: P, _: P, _: P);
    fn q_QPainter_drawImage_i_i_Image(_: P, _: i64, _: i64, _: P);
    fn q_QPainter_drawText_RectF_i_s(_: P, _: P, _: i64, _: *const u8, _: usize);
    fn q_QPainter_drawText_Rect_i_s(_: P, _: P, _: i64, _: *const u8, _: usize);
    fn q_QPainter_drawText_i_i_s(_: P, _: i64, _: i64, _: *const u8, _: usize);
    fn q_QPainter_drawPixmap_RectF_Pixmap_RectF(_: P, _: P, _: P, _: P);
    fn q_QPainter_drawPixmap_Rect_Pixmap_Rect(_: P, _: P, _: P, _: P);
    fn q_QPainter_drawPixmap_i_i_Pixmap(_: P, _: i64, _: i64, _: P);
    fn q_QPainter_drawPixmap_PointF_Pixmap_RectF(_: P, _: P, _: P, _: P);
    fn q_QPainter_drawPixmap_Point_Pixmap_Rect(_: P, _: P, _: P, _: P);
    fn q_QPainter_drawTiledPixmap_RectF_Pixmap_PointF(_: P, _: P, _: P, _: P);
    fn q_QPainter_drawTiledPixmap_Rect_Pixmap_Point(_: P, _: P, _: P, _: P);
    fn q_QPainter_drawArc(_: P, _: P, _: i64, _: i64);
    fn q_QPainter_drawArc_Rect_i_i(_: P, _: P, _: i64, _: i64);
    fn q_QPainter_drawEllipse_PointF_f_f(_: P, _: P, _: f64, _: f64);
    fn q_QPainter_drawEllipse_Point_i_i(_: P, _: P, _: i64, _: i64);
    fn q_QPainter_drawRoundedRect_RectF_f_f_SizeMode(_: P, _: P, _: f64, _: f64, _: i64);
    fn q_QPainter_drawRoundedRect_Rect_f_f_SizeMode(_: P, _: P, _: f64, _: f64, _: i64);
    fn q_QPainter_drawImage_RectF_Image_RectF_ImageConversionFlag(_: P, _: P, _: P, _: P, _: i64);
    fn q_QPainter_drawImage_Rect_Image_Rect_ImageConversionFlag(_: P, _: P, _: P, _: P, _: i64);
    fn q_QPainter_drawImage_PointF_Image_RectF_ImageConversionFlag(_: P, _: P, _: P, _: P, _: i64);
    fn q_QPainter_drawImage_Point_Image_Rect_ImageConversionFlag(_: P, _: P, _: P, _: P, _: i64);
    fn q_QPainter_drawImage_i_i_Image_i(_: P, _: i64, _: i64, _: P, _: i64);
    fn q_QPainter_drawRect_i_i_i_i(_: P, _: i64, _: i64, _: i64, _: i64);
    fn q_QPainter_drawLine_i_i_i_i(_: P, _: i64, _: i64, _: i64, _: i64);
    fn q_QPainter_drawEllipse_i_i_i_i(_: P, _: i64, _: i64, _: i64, _: i64);
    fn q_QPainter_drawImage_i_i_Image_i_i(_: P, _: i64, _: i64, _: P, _: i64, _: i64);
    fn q_QPainter_fillRect_i_i_i_i_Brush(_: P, _: i64, _: i64, _: i64, _: i64, _: P);
    fn q_QPainter_fillRect_i_i_i_i_Color(_: P, _: i64, _: i64, _: i64, _: i64, _: P);
    fn q_QPainter_fillRect_i_i_i_i_GlobalColor(_: P, _: i64, _: i64, _: i64, _: i64, _: i64);
    fn q_QPainter_fillRect_i_i_i_i_BrushStyle(_: P, _: i64, _: i64, _: i64, _: i64, _: i64);
    fn q_QPainter_fillRect_i_i_i_i_Preset(_: P, _: i64, _: i64, _: i64, _: i64, _: i64);
    fn q_QPainter_drawPixmap_i_i_i_i_Pixmap(_: P, _: i64, _: i64, _: i64, _: i64, _: P);
    fn q_QPainter_drawTiledPixmap_i_i_i_i_Pixmap(_: P, _: i64, _: i64, _: i64, _: i64, _: P);
    fn q_QPainter_drawRoundedRect_i_i_i_i_f_f(_: P, _: i64, _: i64, _: i64, _: i64, _: f64, _: f64);
    fn q_QPainter_drawImage_i_i_Image_i_i_i(_: P, _: i64, _: i64, _: P, _: i64, _: i64, _: i64);
    fn q_QPainter_drawText_i_i_i_i_i_s(_: P, _: i64, _: i64, _: i64, _: i64, _: i64, _: *const u8, _: usize);
    fn q_QPainter_drawTiledPixmap_i_i_i_i_Pixmap_i(_: P, _: i64, _: i64, _: i64, _: i64, _: P, _: i64);
    fn q_QPainter_drawArc_i_i_i_i_i_i(_: P, _: i64, _: i64, _: i64, _: i64, _: i64, _: i64);
    fn q_QPainter_drawRoundedRect_i_i_i_i_f_f_SizeMode(_: P, _: i64, _: i64, _: i64, _: i64, _: f64, _: f64, _: i64);
    fn q_QPainter_drawImage_i_i_Image_i_i_i_i(_: P, _: i64, _: i64, _: P, _: i64, _: i64, _: i64, _: i64);
    fn q_QPainter_drawPixmap_i_i_Pixmap_i_i_i_i(_: P, _: i64, _: i64, _: P, _: i64, _: i64, _: i64, _: i64);
    fn q_QPainter_drawTiledPixmap_i_i_i_i_Pixmap_i_i(_: P, _: i64, _: i64, _: i64, _: i64, _: P, _: i64, _: i64);
    fn q_QPainter_drawImage_i_i_Image_i_i_i_i_ImageConversionFlag(_: P, _: i64, _: i64, _: P, _: i64, _: i64, _: i64, _: i64, _: i64);
    fn q_QPainter_drawPixmap_i_i_i_i_Pixmap_i_i_i_i(_: P, _: i64, _: i64, _: i64, _: i64, _: P, _: i64, _: i64, _: i64, _: i64);
    fn q_QPainter_delete(_: P);
    fn q_QPainterPath_new() -> P;
    fn q_QPainterPath_clear(_: P);
    fn q_QPainterPath_simplified(_: P) -> P;
    fn q_QPainterPath_isEmpty(_: P) -> i32;
    fn q_QPainterPath_closeSubpath(_: P);
    fn q_QPainterPath_new_PointF(_: P) -> P;
    fn q_QPainterPath_new_PainterPath(_: P) -> P;
    fn q_QPainterPath_swap(_: P, _: P);
    fn q_QPainterPath_translate(_: P, _: P);
    fn q_QPainterPath_subtracted(_: P, _: P) -> P;
    fn q_QPainterPath_setFillRule(_: P, _: i64);
    fn q_QPainterPath_contains(_: P, _: P) -> i32;
    fn q_QPainterPath_contains_RectF(_: P, _: P) -> i32;
    fn q_QPainterPath_contains_PainterPath(_: P, _: P) -> i32;
    fn q_QPainterPath_addPath(_: P, _: P);
    fn q_QPainterPath_addEllipse(_: P, _: P);
    fn q_QPainterPath_addRect(_: P, _: P);
    fn q_QPainterPath_lineTo(_: P, _: P);
    fn q_QPainterPath_moveTo(_: P, _: P);
    fn q_QPainterPath_translate_f_f(_: P, _: f64, _: f64);
    fn q_QPainterPath_quadTo(_: P, _: P, _: P);
    fn q_QPainterPath_lineTo_f_f(_: P, _: f64, _: f64);
    fn q_QPainterPath_moveTo_f_f(_: P, _: f64, _: f64);
    fn q_QPainterPath_addRoundedRect(_: P, _: P, _: f64, _: f64);
    fn q_QPainterPath_addEllipse_PointF_f_f(_: P, _: P, _: f64, _: f64);
    fn q_QPainterPath_addRoundedRect_RectF_f_f_SizeMode(_: P, _: P, _: f64, _: f64, _: i64);
    fn q_QPainterPath_addEllipse_f_f_f_f(_: P, _: f64, _: f64, _: f64, _: f64);
    fn q_QPainterPath_addRect_f_f_f_f(_: P, _: f64, _: f64, _: f64, _: f64);
    fn q_QPainterPath_quadTo_f_f_f_f(_: P, _: f64, _: f64, _: f64, _: f64);
    fn q_QPainterPath_addRoundedRect_f_f_f_f_f_f(_: P, _: f64, _: f64, _: f64, _: f64, _: f64, _: f64);
    fn q_QPainterPath_addRoundedRect_f_f_f_f_f_f_SizeMode(_: P, _: f64, _: f64, _: f64, _: f64, _: f64, _: f64, _: i64);
    fn q_QPainterPath_clone(_: P) -> P;
    fn q_QPainterPath_drop(_: P);
    fn q_QPalette_new() -> P;
    fn q_QPalette_placeholderText(_: P) -> P;
    fn q_QPalette_link(_: P) -> P;
    fn q_QPalette_window(_: P) -> P;
    fn q_QPalette_text(_: P) -> P;
    fn q_QPalette_button(_: P) -> P;
    fn q_QPalette_new_Color(_: P) -> P;
    fn q_QPalette_new_GlobalColor(_: i64) -> P;
    fn q_QPalette_new_Palette(_: P) -> P;
    fn q_QPalette_swap(_: P, _: P);
    fn q_QPalette_resolve(_: P, _: P) -> P;
    fn q_QPalette_color(_: P, _: i64) -> P;
    fn q_QPalette_new_Color_Color(_: P, _: P) -> P;
    fn q_QPalette_setColor(_: P, _: i64, _: P);
    fn q_QPalette_setBrush(_: P, _: i64, _: P);
    fn q_QPalette_color_ColorGroup_ColorRole(_: P, _: i64, _: i64) -> P;
    fn q_QPalette_setColor_ColorGroup_ColorRole_Color(_: P, _: i64, _: i64, _: P);
    fn q_QPalette_setBrush_ColorGroup_ColorRole_Brush(_: P, _: i64, _: i64, _: P);
    fn q_QPalette_new_Brush_Brush_Brush_Brush_Brush_Brush_Brush_Brush_Brush(_: P, _: P, _: P, _: P, _: P, _: P, _: P, _: P, _: P) -> P;
    fn q_QPalette_clone(_: P) -> P;
    fn q_QPalette_drop(_: P);
    fn q_QPen_new() -> P;
    fn q_QPen_color(_: P) -> P;
    fn q_QPen_width(_: P) -> i64;
    fn q_QPen_style(_: P) -> i64;
    fn q_QPen_new_PenStyle(_: i64) -> P;
    fn q_QPen_new_Pen(_: P) -> P;
    fn q_QPen_swap(_: P, _: P);
    fn q_QPen_setBrush(_: P, _: P);
    fn q_QPen_setColor(_: P, _: P);
    fn q_QPen_setStyle(_: P, _: i64);
    fn q_QPen_new_Brush_f(_: P, _: f64) -> P;
    fn q_QPen_new_Brush_f_PenStyle(_: P, _: f64, _: i64) -> P;
    fn q_QPen_new_Brush_f_PenStyle_PenCapStyle(_: P, _: f64, _: i64, _: i64) -> P;
    fn q_QPen_new_Brush_f_PenStyle_PenCapStyle_PenJoinStyle(_: P, _: f64, _: i64, _: i64, _: i64) -> P;
    fn q_QPen_clone(_: P) -> P;
    fn q_QPen_drop(_: P);
    fn q_QPolygonF_new() -> P;
    fn q_QPolygonF_size(_: P) -> i64;
    fn q_QPolygonF_last(_: P) -> P;
    fn q_QPolygonF_isEmpty(_: P) -> i32;
    fn q_QPolygonF_count(_: P) -> i64;
    fn q_QPolygonF_clear(_: P);
    fn q_QPolygonF_new_RectF(_: P) -> P;
    fn q_QPolygonF_new_PolygonF(_: P) -> P;
    fn q_QPolygonF_value(_: P, _: i64) -> P;
    fn q_QPolygonF_resize(_: P, _: i64);
    fn q_QPolygonF_remove(_: P, _: i64);
    fn q_QPolygonF_indexOf(_: P, _: P) -> i64;
    fn q_QPolygonF_fill(_: P, _: P);
    fn q_QPolygonF_count_PointF(_: P, _: P) -> i64;
    fn q_QPolygonF_contains(_: P, _: P) -> i32;
    fn q_QPolygonF_append(_: P, _: P);
    fn q_QPolygonF_subtracted(_: P, _: P) -> P;
    fn q_QPolygonF_translate(_: P, _: P);
    fn q_QPolygonF_swap(_: P, _: P);
    fn q_QPolygonF_value_i_PointF(_: P, _: i64, _: P) -> P;
    fn q_QPolygonF_replace(_: P, _: i64, _: P);
    fn q_QPolygonF_remove_i_i(_: P, _: i64, _: i64);
    fn q_QPolygonF_insert(_: P, _: i64, _: P);
    fn q_QPolygonF_indexOf_PointF_i(_: P, _: P, _: i64) -> i64;
    fn q_QPolygonF_fill_PointF_i(_: P, _: P, _: i64);
    fn q_QPolygonF_translate_f_f(_: P, _: f64, _: f64);
    fn q_QPolygonF_clone(_: P) -> P;
    fn q_QPolygonF_drop(_: P);
    fn q_QScreen_model(_: P) -> P;
    fn q_QScreen_devicePixelRatio(_: P) -> f64;
    fn q_QScreen_refreshRate(_: P) -> f64;
    fn q_QScreen_grabWindow(_: P) -> P;
    fn q_QScreen_orientation(_: P) -> i64;
    fn q_QScreen_availableGeometry(_: P) -> P;
    fn q_QScreen_geometry(_: P) -> P;
    fn q_QScreen_size(_: P) -> P;
    fn q_QScreen_name(_: P) -> P;
    fn q_QShortcut_keys(_: P) -> P;
    fn q_QShortcut_context(_: P) -> i64;
    fn q_QShortcut_isEnabled(_: P) -> i32;
    fn q_QShortcut_key(_: P) -> P;
    fn q_QShortcut_setEnabled(_: P, _: i32);
    fn q_QShortcut_on_activated(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QTextCursor_new() -> P;
    fn q_QTextCursor_selectedText(_: P) -> P;
    fn q_QTextCursor_clearSelection(_: P);
    fn q_QTextCursor_position(_: P) -> i64;
    fn q_QTextCursor_isNull(_: P) -> i32;
    fn q_QTextCursor_new_TextDocument(_: P) -> P;
    fn q_QTextCursor_new_TextCursor(_: P) -> P;
    fn q_QTextCursor_swap(_: P, _: P);
    fn q_QTextCursor_select(_: P, _: i64);
    fn q_QTextCursor_setPosition(_: P, _: i64);
    fn q_QTextCursor_setPosition_i_MoveMode(_: P, _: i64, _: i64);
    fn q_QTextCursor_clone(_: P) -> P;
    fn q_QTextCursor_drop(_: P);
    fn q_QTextDocument_new() -> P;
    fn q_QTextDocument_adjustSize(_: P);
    fn q_QTextDocument_setModified(_: P);
    fn q_QTextDocument_isModified(_: P) -> i32;
    fn q_QTextDocument_toPlainText(_: P) -> P;
    fn q_QTextDocument_clear(_: P);
    fn q_QTextDocument_isEmpty(_: P) -> i32;
    fn q_QTextDocument_new_Object(_: P) -> P;
    fn q_QTextDocument_new_s(_: *const u8, _: usize) -> P;
    fn q_QTextDocument_setModified_b(_: P, _: i32);
    fn q_QTextDocument_print(_: P, _: P);
    fn q_QTextDocument_find(_: P, _: *const u8, _: usize) -> P;
    fn q_QTextDocument_setPlainText(_: P, _: *const u8, _: usize);
    fn q_QTextDocument_setHtml(_: P, _: *const u8, _: usize);
    fn q_QTextDocument_new_s_Object(_: *const u8, _: usize, _: P) -> P;
    fn q_QTextDocument_find_s_TextCursor(_: P, _: *const u8, _: usize, _: P) -> P;
    fn q_QTextDocument_find_s_i(_: P, _: *const u8, _: usize, _: i64) -> P;
    fn q_QTextDocument_find_s_TextCursor_FindFlag(_: P, _: *const u8, _: usize, _: P, _: i64) -> P;
    fn q_QTextDocument_find_s_i_FindFlag(_: P, _: *const u8, _: usize, _: i64, _: i64) -> P;
    fn q_QWidget_new() -> P;
    fn q_QWidget_screen(_: P) -> P;
    fn q_QWidget_grab(_: P) -> P;
    fn q_QWidget_graphicsEffect(_: P) -> P;
    fn q_QWidget_parentWidget(_: P) -> P;
    fn q_QWidget_height(_: P) -> i64;
    fn q_QWidget_width(_: P) -> i64;
    fn q_QWidget_size(_: P) -> P;
    fn q_QWidget_geometry(_: P) -> P;
    fn q_QWidget_rect(_: P) -> P;
    fn q_QWidget_isVisible(_: P) -> i32;
    fn q_QWidget_underMouse(_: P) -> i32;
    fn q_QWidget_fontMetrics(_: P) -> P;
    fn q_QWidget_font(_: P) -> P;
    fn q_QWidget_isEnabled(_: P) -> i32;
    fn q_QWidget_windowFlags(_: P) -> i64;
    fn q_QWidget_ensurePolished(_: P);
    fn q_QWidget_actions(_: P) -> P;
    fn q_QWidget_updateGeometry(_: P);
    fn q_QWidget_layout(_: P) -> P;
    fn q_QWidget_contentsRect(_: P) -> P;
    fn q_QWidget_sizePolicy(_: P) -> P;
    fn q_QWidget_minimumSizeHint(_: P) -> P;
    fn q_QWidget_sizeHint(_: P) -> P;
    fn q_QWidget_windowState(_: P) -> i64;
    fn q_QWidget_isFullScreen(_: P) -> i32;
    fn q_QWidget_isMaximized(_: P) -> i32;
    fn q_QWidget_isMinimized(_: P) -> i32;
    fn q_QWidget_adjustSize(_: P);
    fn q_QWidget_lower(_: P);
    fn q_QWidget_raise_(_: P);
    fn q_QWidget_close(_: P) -> i32;
    fn q_QWidget_showNormal(_: P);
    fn q_QWidget_showFullScreen(_: P);
    fn q_QWidget_showMaximized(_: P);
    fn q_QWidget_showMinimized(_: P);
    fn q_QWidget_hide(_: P);
    fn q_QWidget_show(_: P);
    fn q_QWidget_update(_: P);
    fn q_QWidget_focusProxy(_: P) -> P;
    fn q_QWidget_hasFocus(_: P) -> i32;
    fn q_QWidget_activateWindow(_: P);
    fn q_QWidget_isActiveWindow(_: P) -> i32;
    fn q_QWidget_setFocus(_: P);
    fn q_QWidget_unsetCursor(_: P);
    fn q_QWidget_palette(_: P) -> P;
    fn q_QWidget_window(_: P) -> P;
    fn q_QWidget_pos(_: P) -> P;
    fn q_QWidget_y(_: P) -> i64;
    fn q_QWidget_x(_: P) -> i64;
    fn q_QWidget_normalGeometry(_: P) -> P;
    fn q_QWidget_style(_: P) -> P;
    fn q_QWidget_new_Widget(_: P) -> P;
    fn q_QWidget_setWindowFlag(_: P, _: i64);
    fn q_QWidget_grab_Rect(_: P, _: P) -> P;
    fn q_QWidget_setGraphicsEffect(_: P, _: P);
    fn q_QWidget_render(_: P, _: P);
    fn q_QWidget_render_Painter(_: P, _: P);
    fn q_QWidget_setStyleSheet(_: P, _: *const u8, _: usize);
    fn q_QWidget_setAutoFillBackground(_: P, _: i32);
    fn q_QWidget_testAttribute(_: P, _: i64) -> i32;
    fn q_QWidget_setMouseTracking(_: P, _: i32);
    fn q_QWidget_isAncestorOf(_: P, _: P) -> i32;
    fn q_QWidget_setAttribute(_: P, _: i64);
    fn q_QWidget_setWindowFlags(_: P, _: i64);
    fn q_QWidget_addAction(_: P, _: *const u8, _: usize) -> P;
    fn q_QWidget_addAction_Action(_: P, _: P);
    fn q_QWidget_setAcceptDrops(_: P, _: i32);
    fn q_QWidget_setParent(_: P, _: P);
    fn q_QWidget_setLayout(_: P, _: P);
    fn q_QWidget_setSizePolicy(_: P, _: P);
    fn q_QWidget_setWindowState(_: P, _: i64);
    fn q_QWidget_isVisibleTo(_: P, _: P) -> i32;
    fn q_QWidget_setGeometry(_: P, _: P);
    fn q_QWidget_resize(_: P, _: P);
    fn q_QWidget_move(_: P, _: P);
    fn q_QWidget_setVisible(_: P, _: i32);
    fn q_QWidget_update_Rect(_: P, _: P);
    fn q_QWidget_setContextMenuPolicy(_: P, _: i64);
    fn q_QWidget_setFocusPolicy(_: P, _: i64);
    fn q_QWidget_setFocus_FocusReason(_: P, _: i64);
    fn q_QWidget_setLayoutDirection(_: P, _: i64);
    fn q_QWidget_setToolTip(_: P, _: *const u8, _: usize);
    fn q_QWidget_setWindowIcon(_: P, _: P);
    fn q_QWidget_setWindowTitle(_: P, _: *const u8, _: usize);
    fn q_QWidget_setCursor(_: P, _: P);
    fn q_QWidget_setFont(_: P, _: P);
    fn q_QWidget_mapFromGlobal(_: P, _: P) -> P;
    fn q_QWidget_mapFromGlobal_PointF(_: P, _: P) -> P;
    fn q_QWidget_mapToGlobal(_: P, _: P) -> P;
    fn q_QWidget_mapToGlobal_PointF(_: P, _: P) -> P;
    fn q_QWidget_setFixedHeight(_: P, _: i64);
    fn q_QWidget_setFixedWidth(_: P, _: i64);
    fn q_QWidget_setFixedSize(_: P, _: P);
    fn q_QWidget_setMaximumHeight(_: P, _: i64);
    fn q_QWidget_setMaximumWidth(_: P, _: i64);
    fn q_QWidget_setMinimumHeight(_: P, _: i64);
    fn q_QWidget_setMinimumWidth(_: P, _: i64);
    fn q_QWidget_setMinimumSize(_: P, _: P);
    fn q_QWidget_setEnabled(_: P, _: i32);
    fn q_QWidget_setStyle(_: P, _: P);
    fn q_QWidget_new_Widget_WindowType(_: P, _: i64) -> P;
    fn q_QWidget_setWindowFlag_WindowType_b(_: P, _: i64, _: i32);
    fn q_QWidget_render_PaintDevice_Point(_: P, _: P, _: P);
    fn q_QWidget_render_Painter_Point(_: P, _: P, _: P);
    fn q_QWidget_setAttribute_WidgetAttribute_b(_: P, _: i64, _: i32);
    fn q_QWidget_addAction_Icon_s(_: P, _: P, _: *const u8, _: usize) -> P;
    fn q_QWidget_addAction_s_KeySequence(_: P, _: *const u8, _: usize, _: P) -> P;
    fn q_QWidget_addAction_s_cb(_: P, _: *const u8, _: usize, _: P, _: Cb, _: Dr) -> P;
    fn q_QWidget_scroll(_: P, _: i64, _: i64);
    fn q_QWidget_setParent_Widget_WindowType(_: P, _: P, _: i64);
    fn q_QWidget_setSizePolicy_Policy_Policy(_: P, _: i64, _: i64);
    fn q_QWidget_resize_i_i(_: P, _: i64, _: i64);
    fn q_QWidget_move_i_i(_: P, _: i64, _: i64);
    fn q_QWidget_mapFrom(_: P, _: P, _: P) -> P;
    fn q_QWidget_mapFrom_Widget_PointF(_: P, _: P, _: P) -> P;
    fn q_QWidget_mapTo(_: P, _: P, _: P) -> P;
    fn q_QWidget_mapTo_Widget_PointF(_: P, _: P, _: P) -> P;
    fn q_QWidget_setFixedSize_i_i(_: P, _: i64, _: i64);
    fn q_QWidget_setMinimumSize_i_i(_: P, _: i64, _: i64);
    fn q_QWidget_addAction_Icon_s_cb(_: P, _: P, _: *const u8, _: usize, _: P, _: Cb, _: Dr) -> P;
    fn q_QWidget_addAction_Icon_s_KeySequence(_: P, _: P, _: *const u8, _: usize, _: P) -> P;
    fn q_QWidget_addAction_s_KeySequence_cb(_: P, _: *const u8, _: usize, _: P, _: P, _: Cb, _: Dr) -> P;
    fn q_QWidget_scroll_i_i_Rect(_: P, _: i64, _: i64, _: P);
    fn q_QWidget_addAction_Icon_s_KeySequence_cb(_: P, _: P, _: *const u8, _: usize, _: P, _: P, _: Cb, _: Dr) -> P;
    fn q_QWidget_setContentsMargins(_: P, _: i64, _: i64, _: i64, _: i64);
    fn q_QWidget_setGeometry_i_i_i_i(_: P, _: i64, _: i64, _: i64, _: i64);
    fn q_QWidget_update_i_i_i_i(_: P, _: i64, _: i64, _: i64, _: i64);
    fn q_QWidget_on_customContextMenuRequested(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QWidget_v_changeEvent(_: P, _: P);
    fn q_QWidget_v_changeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWidget_v_hideEvent(_: P, _: P);
    fn q_QWidget_v_hideEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWidget_v_showEvent(_: P, _: P);
    fn q_QWidget_v_showEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWidget_v_dropEvent(_: P, _: P);
    fn q_QWidget_v_dropEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWidget_v_dragLeaveEvent(_: P, _: P);
    fn q_QWidget_v_dragLeaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWidget_v_dragMoveEvent(_: P, _: P);
    fn q_QWidget_v_dragMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWidget_v_dragEnterEvent(_: P, _: P);
    fn q_QWidget_v_dragEnterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWidget_v_contextMenuEvent(_: P, _: P);
    fn q_QWidget_v_contextMenuEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWidget_v_closeEvent(_: P, _: P);
    fn q_QWidget_v_closeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWidget_v_resizeEvent(_: P, _: P);
    fn q_QWidget_v_resizeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWidget_v_moveEvent(_: P, _: P);
    fn q_QWidget_v_moveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWidget_v_paintEvent(_: P, _: P);
    fn q_QWidget_v_paintEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWidget_v_leaveEvent(_: P, _: P);
    fn q_QWidget_v_leaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWidget_v_enterEvent(_: P, _: P);
    fn q_QWidget_v_enterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWidget_v_keyPressEvent(_: P, _: P);
    fn q_QWidget_v_keyPressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWidget_v_wheelEvent(_: P, _: P);
    fn q_QWidget_v_wheelEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWidget_v_mouseMoveEvent(_: P, _: P);
    fn q_QWidget_v_mouseMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWidget_v_mouseDoubleClickEvent(_: P, _: P);
    fn q_QWidget_v_mouseDoubleClickEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWidget_v_mouseReleaseEvent(_: P, _: P);
    fn q_QWidget_v_mouseReleaseEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWidget_v_mousePressEvent(_: P, _: P);
    fn q_QWidget_v_mousePressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWidget_v_event(_: P, _: P) -> i32;
    fn q_QWidget_v_event_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWidget_v_minimumSizeHint(_: P) -> P;
    fn q_QWidget_v_minimumSizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWidget_v_sizeHint(_: P) -> P;
    fn q_QWidget_v_sizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWidget_v_eventFilter(_: P, _: P, _: P) -> i32;
    fn q_QWidget_v_eventFilter_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QAbstractButton_toggle(_: P);
    fn q_QAbstractButton_click(_: P);
    fn q_QAbstractButton_group(_: P) -> P;
    fn q_QAbstractButton_isChecked(_: P) -> i32;
    fn q_QAbstractButton_icon(_: P) -> P;
    fn q_QAbstractButton_text(_: P) -> P;
    fn q_QAbstractButton_setChecked(_: P, _: i32);
    fn q_QAbstractButton_setIconSize(_: P, _: P);
    fn q_QAbstractButton_setDown(_: P, _: i32);
    fn q_QAbstractButton_setCheckable(_: P, _: i32);
    fn q_QAbstractButton_setShortcut(_: P, _: P);
    fn q_QAbstractButton_setIcon(_: P, _: P);
    fn q_QAbstractButton_setText(_: P, _: *const u8, _: usize);
    fn q_QAbstractButton_on_toggled(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QAbstractButton_on_clicked(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QAbstractButton_on_pressed(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QAbstractItemDelegate_sizeHint(_: P, _: P, _: P) -> P;
    fn q_QFrame_new() -> P;
    fn q_QFrame_sizeHint(_: P) -> P;
    fn q_QFrame_new_Widget(_: P) -> P;
    fn q_QFrame_setFrameShape(_: P, _: i64);
    fn q_QFrame_new_Widget_WindowType(_: P, _: i64) -> P;
    fn q_QFrame_v_changeEvent(_: P, _: P);
    fn q_QFrame_v_changeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QFrame_v_paintEvent(_: P, _: P);
    fn q_QFrame_v_paintEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QFrame_v_event(_: P, _: P) -> i32;
    fn q_QFrame_v_event_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QFrame_v_sizeHint(_: P) -> P;
    fn q_QFrame_v_sizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QFrame_v_hideEvent(_: P, _: P);
    fn q_QFrame_v_hideEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QFrame_v_showEvent(_: P, _: P);
    fn q_QFrame_v_showEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QFrame_v_dropEvent(_: P, _: P);
    fn q_QFrame_v_dropEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QFrame_v_dragLeaveEvent(_: P, _: P);
    fn q_QFrame_v_dragLeaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QFrame_v_dragMoveEvent(_: P, _: P);
    fn q_QFrame_v_dragMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QFrame_v_dragEnterEvent(_: P, _: P);
    fn q_QFrame_v_dragEnterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QFrame_v_contextMenuEvent(_: P, _: P);
    fn q_QFrame_v_contextMenuEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QFrame_v_closeEvent(_: P, _: P);
    fn q_QFrame_v_closeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QFrame_v_resizeEvent(_: P, _: P);
    fn q_QFrame_v_resizeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QFrame_v_moveEvent(_: P, _: P);
    fn q_QFrame_v_moveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QFrame_v_leaveEvent(_: P, _: P);
    fn q_QFrame_v_leaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QFrame_v_enterEvent(_: P, _: P);
    fn q_QFrame_v_enterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QFrame_v_keyPressEvent(_: P, _: P);
    fn q_QFrame_v_keyPressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QFrame_v_wheelEvent(_: P, _: P);
    fn q_QFrame_v_wheelEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QFrame_v_mouseMoveEvent(_: P, _: P);
    fn q_QFrame_v_mouseMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QFrame_v_mouseDoubleClickEvent(_: P, _: P);
    fn q_QFrame_v_mouseDoubleClickEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QFrame_v_mouseReleaseEvent(_: P, _: P);
    fn q_QFrame_v_mouseReleaseEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QFrame_v_mousePressEvent(_: P, _: P);
    fn q_QFrame_v_mousePressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QFrame_v_minimumSizeHint(_: P) -> P;
    fn q_QFrame_v_minimumSizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QFrame_v_eventFilter(_: P, _: P, _: P) -> i32;
    fn q_QFrame_v_eventFilter_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QAbstractScrollArea_new() -> P;
    fn q_QAbstractScrollArea_sizeHint(_: P) -> P;
    fn q_QAbstractScrollArea_minimumSizeHint(_: P) -> P;
    fn q_QAbstractScrollArea_viewport(_: P) -> P;
    fn q_QAbstractScrollArea_new_Widget(_: P) -> P;
    fn q_QAbstractScrollArea_setSizeAdjustPolicy(_: P, _: i64);
    fn q_QAbstractScrollArea_setHorizontalScrollBarPolicy(_: P, _: i64);
    fn q_QAbstractScrollArea_setVerticalScrollBarPolicy(_: P, _: i64);
    fn q_QAbstractItemView_update(_: P);
    fn q_QAbstractItemView_clearSelection(_: P);
    fn q_QAbstractItemView_selectAll(_: P);
    fn q_QAbstractItemView_reset(_: P);
    fn q_QAbstractItemView_currentIndex(_: P) -> P;
    fn q_QAbstractItemView_model(_: P) -> P;
    fn q_QAbstractItemView_setDragDropMode(_: P, _: i64);
    fn q_QAbstractItemView_setVerticalScrollMode(_: P, _: i64);
    fn q_QAbstractItemView_update_ModelIndex(_: P, _: P);
    fn q_QAbstractItemView_setCurrentIndex(_: P, _: P);
    fn q_QAbstractItemView_edit(_: P, _: P);
    fn q_QAbstractItemView_setTextElideMode(_: P, _: i64);
    fn q_QAbstractItemView_setIconSize(_: P, _: P);
    fn q_QAbstractItemView_setSelectionMode(_: P, _: i64);
    fn q_QAbstractItemView_setItemDelegate(_: P, _: P);
    fn q_QAbstractItemView_on_activated(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QAbstractItemView_on_clicked(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QAbstractItemView_on_pressed(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QAbstractSlider_value(_: P) -> i64;
    fn q_QAbstractSlider_isSliderDown(_: P) -> i32;
    fn q_QAbstractSlider_maximum(_: P) -> i64;
    fn q_QAbstractSlider_minimum(_: P) -> i64;
    fn q_QAbstractSlider_orientation(_: P) -> i64;
    fn q_QAbstractSlider_setOrientation(_: P, _: i64);
    fn q_QAbstractSlider_setValue(_: P, _: i64);
    fn q_QAbstractSlider_triggerAction(_: P, _: i64);
    fn q_QAbstractSlider_setRange(_: P, _: i64, _: i64);
    fn q_QAbstractSlider_on_sliderReleased(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QAbstractSlider_on_sliderMoved(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QAbstractSlider_on_valueChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QAbstractSpinBox_new() -> P;
    fn q_QAbstractSpinBox_clear(_: P);
    fn q_QAbstractSpinBox_selectAll(_: P);
    fn q_QAbstractSpinBox_minimumSizeHint(_: P) -> P;
    fn q_QAbstractSpinBox_sizeHint(_: P) -> P;
    fn q_QAbstractSpinBox_alignment(_: P) -> i64;
    fn q_QAbstractSpinBox_text(_: P) -> P;
    fn q_QAbstractSpinBox_new_Widget(_: P) -> P;
    fn q_QAbstractSpinBox_setAlignment(_: P, _: i64);
    fn q_QAbstractSpinBox_setReadOnly(_: P, _: i32);
    fn q_QAbstractSpinBox_on_returnPressed(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QAbstractSpinBox_on_editingFinished(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QApplication_exec() -> i64;
    fn q_QApplication_startDragDistance() -> i64;
    fn q_QApplication_beep();
    fn q_QApplication_activeWindow() -> P;
    fn q_QApplication_activePopupWidget() -> P;
    fn q_QApplication_topLevelWidgets() -> P;
    fn q_QApplication_font() -> P;
    fn q_QApplication_palette() -> P;
    fn q_QApplication_style() -> P;
    fn q_QApplication_setStyleSheet(_: P, _: *const u8, _: usize);
    fn q_QApplication_setFont(_: P);
    fn q_QApplication_font_Widget(_: P) -> P;
    fn q_QApplication_font_s(_: *const u8, _: usize) -> P;
    fn q_QApplication_palette_Widget(_: P) -> P;
    fn q_QApplication_palette_s(_: *const u8, _: usize) -> P;
    fn q_QApplication_setStyle(_: P);
    fn q_QApplication_setStyle_s(_: *const u8, _: usize) -> P;
    fn q_QApplication_notify(_: P, _: P, _: P) -> i32;
    fn q_QApplication_setFont_Font_s(_: P, _: *const u8, _: usize);
    fn q_QApplication_on_focusChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QLayoutItem_alignment(_: P) -> i64;
    fn q_QLayoutItem_layout(_: P) -> P;
    fn q_QLayoutItem_widget(_: P) -> P;
    fn q_QLayoutItem_isEmpty(_: P) -> i32;
    fn q_QLayoutItem_geometry(_: P) -> P;
    fn q_QLayoutItem_sizeHint(_: P) -> P;
    fn q_QLayoutItem_setAlignment(_: P, _: i64);
    fn q_QLayoutItem_setGeometry(_: P, _: P);
    fn q_QLayoutItem_delete(_: P);
    fn q_QLayout_contentsRect(_: P) -> P;
    fn q_QLayout_isEnabled(_: P) -> i32;
    fn q_QLayout_layout(_: P) -> P;
    fn q_QLayout_isEmpty(_: P) -> i32;
    fn q_QLayout_count(_: P) -> i64;
    fn q_QLayout_update(_: P);
    fn q_QLayout_activate(_: P) -> i32;
    fn q_QLayout_geometry(_: P) -> P;
    fn q_QLayout_parentWidget(_: P) -> P;
    fn q_QLayout_setEnabled(_: P, _: i32);
    fn q_QLayout_indexOf(_: P, _: P) -> i64;
    fn q_QLayout_indexOf_LayoutItem(_: P, _: P) -> i64;
    fn q_QLayout_takeAt(_: P, _: i64) -> P;
    fn q_QLayout_itemAt(_: P, _: i64) -> P;
    fn q_QLayout_setGeometry(_: P, _: P);
    fn q_QLayout_removeItem(_: P, _: P);
    fn q_QLayout_removeWidget(_: P, _: P);
    fn q_QLayout_addItem(_: P, _: P);
    fn q_QLayout_addWidget(_: P, _: P);
    fn q_QLayout_setAlignment(_: P, _: i64);
    fn q_QLayout_setSpacing(_: P, _: i64);
    fn q_QLayout_setAlignment_Widget_AlignmentFlag(_: P, _: P, _: i64) -> i32;
    fn q_QLayout_setAlignment_Layout_AlignmentFlag(_: P, _: P, _: i64) -> i32;
    fn q_QLayout_setContentsMargins(_: P, _: i64, _: i64, _: i64, _: i64);
    fn q_QBoxLayout_count(_: P) -> i64;
    fn q_QBoxLayout_sizeHint(_: P) -> P;
    fn q_QBoxLayout_addStretch(_: P);
    fn q_QBoxLayout_new(_: i64) -> P;
    fn q_QBoxLayout_setSpacing(_: P, _: i64);
    fn q_QBoxLayout_setGeometry(_: P, _: P);
    fn q_QBoxLayout_takeAt(_: P, _: i64) -> P;
    fn q_QBoxLayout_itemAt(_: P, _: i64) -> P;
    fn q_QBoxLayout_addItem(_: P, _: P);
    fn q_QBoxLayout_addLayout(_: P, _: P);
    fn q_QBoxLayout_addWidget(_: P, _: P);
    fn q_QBoxLayout_addStretch_i(_: P, _: i64);
    fn q_QBoxLayout_addSpacing(_: P, _: i64);
    fn q_QBoxLayout_new_Direction_Widget(_: i64, _: P) -> P;
    fn q_QBoxLayout_insertWidget(_: P, _: i64, _: P);
    fn q_QBoxLayout_addLayout_Layout_i(_: P, _: P, _: i64);
    fn q_QBoxLayout_addWidget_Widget_i(_: P, _: P, _: i64);
    fn q_QBoxLayout_insertWidget_i_Widget_i(_: P, _: i64, _: P, _: i64);
    fn q_QBoxLayout_addWidget_Widget_i_AlignmentFlag(_: P, _: P, _: i64, _: i64);
    fn q_QBoxLayout_insertWidget_i_Widget_i_AlignmentFlag(_: P, _: i64, _: P, _: i64, _: i64);
    fn q_QHBoxLayout_new() -> P;
    fn q_QHBoxLayout_new_Widget(_: P) -> P;
    fn q_QVBoxLayout_new() -> P;
    fn q_QVBoxLayout_new_Widget(_: P) -> P;
    fn q_QButtonGroup_new() -> P;
    fn q_QButtonGroup_buttons(_: P) -> P;
    fn q_QButtonGroup_new_Object(_: P) -> P;
    fn q_QButtonGroup_id(_: P, _: P) -> i64;
    fn q_QButtonGroup_button(_: P, _: i64) -> P;
    fn q_QButtonGroup_removeButton(_: P, _: P);
    fn q_QButtonGroup_addButton(_: P, _: P);
    fn q_QButtonGroup_setExclusive(_: P, _: i32);
    fn q_QButtonGroup_addButton_AbstractButton_i(_: P, _: P, _: i64);
    fn q_QCheckBox_new() -> P;
    fn q_QCheckBox_minimumSizeHint(_: P) -> P;
    fn q_QCheckBox_checkState(_: P) -> i64;
    fn q_QCheckBox_sizeHint(_: P) -> P;
    fn q_QCheckBox_new_Widget(_: P) -> P;
    fn q_QCheckBox_new_s(_: *const u8, _: usize) -> P;
    fn q_QCheckBox_setCheckState(_: P, _: i64);
    fn q_QCheckBox_new_s_Widget(_: *const u8, _: usize, _: P) -> P;
    fn q_QCheckBox_on_stateChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QCheckBox_v_mouseMoveEvent(_: P, _: P);
    fn q_QCheckBox_v_mouseMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QCheckBox_v_paintEvent(_: P, _: P);
    fn q_QCheckBox_v_paintEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QCheckBox_v_event(_: P, _: P) -> i32;
    fn q_QCheckBox_v_event_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QCheckBox_v_minimumSizeHint(_: P) -> P;
    fn q_QCheckBox_v_minimumSizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QCheckBox_v_sizeHint(_: P) -> P;
    fn q_QCheckBox_v_sizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QCheckBox_v_changeEvent(_: P, _: P);
    fn q_QCheckBox_v_changeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QCheckBox_v_mouseReleaseEvent(_: P, _: P);
    fn q_QCheckBox_v_mouseReleaseEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QCheckBox_v_mousePressEvent(_: P, _: P);
    fn q_QCheckBox_v_mousePressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QCheckBox_v_keyPressEvent(_: P, _: P);
    fn q_QCheckBox_v_keyPressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QCheckBox_v_hideEvent(_: P, _: P);
    fn q_QCheckBox_v_hideEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QCheckBox_v_showEvent(_: P, _: P);
    fn q_QCheckBox_v_showEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QCheckBox_v_dropEvent(_: P, _: P);
    fn q_QCheckBox_v_dropEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QCheckBox_v_dragLeaveEvent(_: P, _: P);
    fn q_QCheckBox_v_dragLeaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QCheckBox_v_dragMoveEvent(_: P, _: P);
    fn q_QCheckBox_v_dragMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QCheckBox_v_dragEnterEvent(_: P, _: P);
    fn q_QCheckBox_v_dragEnterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QCheckBox_v_contextMenuEvent(_: P, _: P);
    fn q_QCheckBox_v_contextMenuEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QCheckBox_v_closeEvent(_: P, _: P);
    fn q_QCheckBox_v_closeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QCheckBox_v_resizeEvent(_: P, _: P);
    fn q_QCheckBox_v_resizeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QCheckBox_v_moveEvent(_: P, _: P);
    fn q_QCheckBox_v_moveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QCheckBox_v_leaveEvent(_: P, _: P);
    fn q_QCheckBox_v_leaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QCheckBox_v_enterEvent(_: P, _: P);
    fn q_QCheckBox_v_enterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QCheckBox_v_wheelEvent(_: P, _: P);
    fn q_QCheckBox_v_wheelEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QCheckBox_v_mouseDoubleClickEvent(_: P, _: P);
    fn q_QCheckBox_v_mouseDoubleClickEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QCheckBox_v_eventFilter(_: P, _: P, _: P) -> i32;
    fn q_QCheckBox_v_eventFilter_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QDialog_new() -> P;
    fn q_QDialog_open(_: P);
    fn q_QDialog_reject(_: P);
    fn q_QDialog_accept(_: P);
    fn q_QDialog_exec(_: P) -> i64;
    fn q_QDialog_minimumSizeHint(_: P) -> P;
    fn q_QDialog_sizeHint(_: P) -> P;
    fn q_QDialog_result(_: P) -> i64;
    fn q_QDialog_new_Widget(_: P) -> P;
    fn q_QDialog_done(_: P, _: i64);
    fn q_QDialog_setModal(_: P, _: i32);
    fn q_QDialog_setVisible(_: P, _: i32);
    fn q_QDialog_new_Widget_WindowType(_: P, _: i64) -> P;
    fn q_QDialog_on_rejected(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QDialog_on_finished(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QDialog_on_accepted(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QDialog_v_eventFilter(_: P, _: P, _: P) -> i32;
    fn q_QDialog_v_eventFilter_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QDialog_v_contextMenuEvent(_: P, _: P);
    fn q_QDialog_v_contextMenuEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QDialog_v_resizeEvent(_: P, _: P);
    fn q_QDialog_v_resizeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QDialog_v_showEvent(_: P, _: P);
    fn q_QDialog_v_showEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QDialog_v_closeEvent(_: P, _: P);
    fn q_QDialog_v_closeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QDialog_v_keyPressEvent(_: P, _: P);
    fn q_QDialog_v_keyPressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QDialog_v_done(_: P, _: i64);
    fn q_QDialog_v_done_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QDialog_v_minimumSizeHint(_: P) -> P;
    fn q_QDialog_v_minimumSizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QDialog_v_sizeHint(_: P) -> P;
    fn q_QDialog_v_sizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QDialog_v_changeEvent(_: P, _: P);
    fn q_QDialog_v_changeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QDialog_v_hideEvent(_: P, _: P);
    fn q_QDialog_v_hideEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QDialog_v_dropEvent(_: P, _: P);
    fn q_QDialog_v_dropEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QDialog_v_dragLeaveEvent(_: P, _: P);
    fn q_QDialog_v_dragLeaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QDialog_v_dragMoveEvent(_: P, _: P);
    fn q_QDialog_v_dragMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QDialog_v_dragEnterEvent(_: P, _: P);
    fn q_QDialog_v_dragEnterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QDialog_v_moveEvent(_: P, _: P);
    fn q_QDialog_v_moveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QDialog_v_paintEvent(_: P, _: P);
    fn q_QDialog_v_paintEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QDialog_v_leaveEvent(_: P, _: P);
    fn q_QDialog_v_leaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QDialog_v_enterEvent(_: P, _: P);
    fn q_QDialog_v_enterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QDialog_v_wheelEvent(_: P, _: P);
    fn q_QDialog_v_wheelEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QDialog_v_mouseMoveEvent(_: P, _: P);
    fn q_QDialog_v_mouseMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QDialog_v_mouseDoubleClickEvent(_: P, _: P);
    fn q_QDialog_v_mouseDoubleClickEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QDialog_v_mouseReleaseEvent(_: P, _: P);
    fn q_QDialog_v_mouseReleaseEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QDialog_v_mousePressEvent(_: P, _: P);
    fn q_QDialog_v_mousePressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QDialog_v_event(_: P, _: P) -> i32;
    fn q_QDialog_v_event_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QComboBox_new() -> P;
    fn q_QComboBox_placeholderText(_: P) -> P;
    fn q_QComboBox_currentData(_: P) -> P;
    fn q_QComboBox_clear(_: P);
    fn q_QComboBox_minimumSizeHint(_: P) -> P;
    fn q_QComboBox_sizeHint(_: P) -> P;
    fn q_QComboBox_view(_: P) -> P;
    fn q_QComboBox_currentText(_: P) -> P;
    fn q_QComboBox_currentIndex(_: P) -> i64;
    fn q_QComboBox_model(_: P) -> P;
    fn q_QComboBox_count(_: P) -> i64;
    fn q_QComboBox_new_Widget(_: P) -> P;
    fn q_QComboBox_setPlaceholderText(_: P, _: *const u8, _: usize);
    fn q_QComboBox_currentData_i(_: P, _: i64) -> P;
    fn q_QComboBox_setCurrentText(_: P, _: *const u8, _: usize);
    fn q_QComboBox_removeItem(_: P, _: i64);
    fn q_QComboBox_addItem(_: P, _: *const u8, _: usize);
    fn q_QComboBox_addItems(_: P, _: *const u8, _: usize);
    fn q_QComboBox_setCurrentIndex(_: P, _: i64);
    fn q_QComboBox_setItemDelegate(_: P, _: P);
    fn q_QComboBox_setIconSize(_: P, _: P);
    fn q_QComboBox_setMinimumContentsLength(_: P, _: i64);
    fn q_QComboBox_setSizeAdjustPolicy(_: P, _: i64);
    fn q_QComboBox_findData(_: P, _: *const u8, _: usize) -> i64;
    fn q_QComboBox_findText(_: P, _: *const u8, _: usize) -> i64;
    fn q_QComboBox_addItem_s_v(_: P, _: *const u8, _: usize, _: *const u8, _: usize);
    fn q_QComboBox_addItem_Icon_s(_: P, _: P, _: *const u8, _: usize);
    fn q_QComboBox_findData_v_i(_: P, _: *const u8, _: usize, _: i64) -> i64;
    fn q_QComboBox_findText_s_MatchFlag(_: P, _: *const u8, _: usize, _: i64) -> i64;
    fn q_QComboBox_addItem_Icon_s_v(_: P, _: P, _: *const u8, _: usize, _: *const u8, _: usize);
    fn q_QComboBox_findData_v_i_MatchFlag(_: P, _: *const u8, _: usize, _: i64, _: i64) -> i64;
    fn q_QComboBox_on_currentTextChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QComboBox_on_currentIndexChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QComboBox_on_activated(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QComboBox_v_contextMenuEvent(_: P, _: P);
    fn q_QComboBox_v_contextMenuEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QComboBox_v_wheelEvent(_: P, _: P);
    fn q_QComboBox_v_wheelEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QComboBox_v_keyPressEvent(_: P, _: P);
    fn q_QComboBox_v_keyPressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QComboBox_v_mouseReleaseEvent(_: P, _: P);
    fn q_QComboBox_v_mouseReleaseEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QComboBox_v_mousePressEvent(_: P, _: P);
    fn q_QComboBox_v_mousePressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QComboBox_v_hideEvent(_: P, _: P);
    fn q_QComboBox_v_hideEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QComboBox_v_showEvent(_: P, _: P);
    fn q_QComboBox_v_showEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QComboBox_v_paintEvent(_: P, _: P);
    fn q_QComboBox_v_paintEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QComboBox_v_resizeEvent(_: P, _: P);
    fn q_QComboBox_v_resizeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QComboBox_v_changeEvent(_: P, _: P);
    fn q_QComboBox_v_changeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QComboBox_v_event(_: P, _: P) -> i32;
    fn q_QComboBox_v_event_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QComboBox_v_minimumSizeHint(_: P) -> P;
    fn q_QComboBox_v_minimumSizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QComboBox_v_sizeHint(_: P) -> P;
    fn q_QComboBox_v_sizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QComboBox_v_dropEvent(_: P, _: P);
    fn q_QComboBox_v_dropEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QComboBox_v_dragLeaveEvent(_: P, _: P);
    fn q_QComboBox_v_dragLeaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QComboBox_v_dragMoveEvent(_: P, _: P);
    fn q_QComboBox_v_dragMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QComboBox_v_dragEnterEvent(_: P, _: P);
    fn q_QComboBox_v_dragEnterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QComboBox_v_closeEvent(_: P, _: P);
    fn q_QComboBox_v_closeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QComboBox_v_moveEvent(_: P, _: P);
    fn q_QComboBox_v_moveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QComboBox_v_leaveEvent(_: P, _: P);
    fn q_QComboBox_v_leaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QComboBox_v_enterEvent(_: P, _: P);
    fn q_QComboBox_v_enterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QComboBox_v_mouseMoveEvent(_: P, _: P);
    fn q_QComboBox_v_mouseMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QComboBox_v_mouseDoubleClickEvent(_: P, _: P);
    fn q_QComboBox_v_mouseDoubleClickEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QComboBox_v_eventFilter(_: P, _: P, _: P) -> i32;
    fn q_QComboBox_v_eventFilter_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPushButton_new() -> P;
    fn q_QPushButton_menu(_: P) -> P;
    fn q_QPushButton_minimumSizeHint(_: P) -> P;
    fn q_QPushButton_sizeHint(_: P) -> P;
    fn q_QPushButton_new_Widget(_: P) -> P;
    fn q_QPushButton_new_s(_: *const u8, _: usize) -> P;
    fn q_QPushButton_setMenu(_: P, _: P);
    fn q_QPushButton_new_s_Widget(_: *const u8, _: usize, _: P) -> P;
    fn q_QPushButton_new_Icon_s(_: P, _: *const u8, _: usize) -> P;
    fn q_QPushButton_new_Icon_s_Widget(_: P, _: *const u8, _: usize, _: P) -> P;
    fn q_QPushButton_v_mouseMoveEvent(_: P, _: P);
    fn q_QPushButton_v_mouseMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPushButton_v_keyPressEvent(_: P, _: P);
    fn q_QPushButton_v_keyPressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPushButton_v_paintEvent(_: P, _: P);
    fn q_QPushButton_v_paintEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPushButton_v_event(_: P, _: P) -> i32;
    fn q_QPushButton_v_event_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPushButton_v_minimumSizeHint(_: P) -> P;
    fn q_QPushButton_v_minimumSizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPushButton_v_sizeHint(_: P) -> P;
    fn q_QPushButton_v_sizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPushButton_v_changeEvent(_: P, _: P);
    fn q_QPushButton_v_changeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPushButton_v_mouseReleaseEvent(_: P, _: P);
    fn q_QPushButton_v_mouseReleaseEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPushButton_v_mousePressEvent(_: P, _: P);
    fn q_QPushButton_v_mousePressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPushButton_v_hideEvent(_: P, _: P);
    fn q_QPushButton_v_hideEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPushButton_v_showEvent(_: P, _: P);
    fn q_QPushButton_v_showEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPushButton_v_dropEvent(_: P, _: P);
    fn q_QPushButton_v_dropEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPushButton_v_dragLeaveEvent(_: P, _: P);
    fn q_QPushButton_v_dragLeaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPushButton_v_dragMoveEvent(_: P, _: P);
    fn q_QPushButton_v_dragMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPushButton_v_dragEnterEvent(_: P, _: P);
    fn q_QPushButton_v_dragEnterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPushButton_v_contextMenuEvent(_: P, _: P);
    fn q_QPushButton_v_contextMenuEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPushButton_v_closeEvent(_: P, _: P);
    fn q_QPushButton_v_closeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPushButton_v_resizeEvent(_: P, _: P);
    fn q_QPushButton_v_resizeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPushButton_v_moveEvent(_: P, _: P);
    fn q_QPushButton_v_moveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPushButton_v_leaveEvent(_: P, _: P);
    fn q_QPushButton_v_leaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPushButton_v_enterEvent(_: P, _: P);
    fn q_QPushButton_v_enterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPushButton_v_wheelEvent(_: P, _: P);
    fn q_QPushButton_v_wheelEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPushButton_v_mouseDoubleClickEvent(_: P, _: P);
    fn q_QPushButton_v_mouseDoubleClickEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPushButton_v_eventFilter(_: P, _: P, _: P) -> i32;
    fn q_QPushButton_v_eventFilter_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QStyle_name(_: P) -> P;
    fn q_QStyle_unpolish(_: P, _: P);
    fn q_QStyle_unpolish_Application(_: P, _: P);
    fn q_QStyle_polish(_: P, _: P);
    fn q_QStyle_polish_Application(_: P, _: P);
    fn q_QStyle_subElementRect(_: P, _: i64, _: P) -> P;
    fn q_QStyle_subElementRect_SubElement_StyleOption_Widget(_: P, _: i64, _: P, _: P) -> P;
    fn q_QDateTimeEdit_new() -> P;
    fn q_QDateTimeEdit_clear(_: P);
    fn q_QDateTimeEdit_sizeHint(_: P) -> P;
    fn q_QDateTimeEdit_dateTime(_: P) -> P;
    fn q_QDateTimeEdit_new_Widget(_: P) -> P;
    fn q_QDateTimeEdit_new_DateTime(_: P) -> P;
    fn q_QDateTimeEdit_setDateTime(_: P, _: P);
    fn q_QDateTimeEdit_setCalendarPopup(_: P, _: i32);
    fn q_QDateTimeEdit_setDisplayFormat(_: P, _: *const u8, _: usize);
    fn q_QDateTimeEdit_new_DateTime_Widget(_: P, _: P) -> P;
    fn q_QDateTimeEdit_on_dateTimeChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QDialogButtonBox_new() -> P;
    fn q_QDialogButtonBox_buttons(_: P) -> P;
    fn q_QDialogButtonBox_clear(_: P);
    fn q_QDialogButtonBox_orientation(_: P) -> i64;
    fn q_QDialogButtonBox_new_Widget(_: P) -> P;
    fn q_QDialogButtonBox_new_Orientation(_: i64) -> P;
    fn q_QDialogButtonBox_new_StandardButton(_: i64) -> P;
    fn q_QDialogButtonBox_button(_: P, _: i64) -> P;
    fn q_QDialogButtonBox_removeButton(_: P, _: P);
    fn q_QDialogButtonBox_addButton(_: P, _: i64) -> P;
    fn q_QDialogButtonBox_setOrientation(_: P, _: i64);
    fn q_QDialogButtonBox_new_Orientation_Widget(_: i64, _: P) -> P;
    fn q_QDialogButtonBox_new_StandardButton_Widget(_: i64, _: P) -> P;
    fn q_QDialogButtonBox_new_StandardButton_Orientation(_: i64, _: i64) -> P;
    fn q_QDialogButtonBox_addButton_AbstractButton_ButtonRole(_: P, _: P, _: i64);
    fn q_QDialogButtonBox_addButton_s_ButtonRole(_: P, _: *const u8, _: usize, _: i64) -> P;
    fn q_QDialogButtonBox_new_StandardButton_Orientation_Widget(_: i64, _: i64, _: P) -> P;
    fn q_QDialogButtonBox_on_rejected(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QDialogButtonBox_on_clicked(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QDialogButtonBox_on_accepted(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QFileDialog_new() -> P;
    fn q_QFileDialog_open(_: P);
    fn q_QFileDialog_getExistingDirectory() -> P;
    fn q_QFileDialog_history(_: P) -> P;
    fn q_QFileDialog_new_Widget(_: P) -> P;
    fn q_QFileDialog_setVisible(_: P, _: i32);
    fn q_QFileDialog_getExistingDirectory_Widget(_: P) -> P;
    fn q_QFileDialog_setItemDelegate(_: P, _: P);
    fn q_QFileDialog_setViewMode(_: P, _: i64);
    fn q_QFileDialog_new_Widget_WindowType(_: P, _: i64) -> P;
    fn q_QFileDialog_new_Widget_s(_: P, _: *const u8, _: usize) -> P;
    fn q_QFileDialog_getExistingDirectory_Widget_s(_: P, _: *const u8, _: usize) -> P;
    fn q_QFileDialog_new_Widget_s_s(_: P, _: *const u8, _: usize, _: *const u8, _: usize) -> P;
    fn q_QFileDialog_getExistingDirectory_Widget_s_s(_: P, _: *const u8, _: usize, _: *const u8, _: usize) -> P;
    fn q_QFileDialog_new_Widget_s_s_s(_: P, _: *const u8, _: usize, _: *const u8, _: usize, _: *const u8, _: usize) -> P;
    fn q_QFileDialog_getExistingDirectory_Widget_s_s_Option(_: P, _: *const u8, _: usize, _: *const u8, _: usize, _: i64) -> P;
    fn q_QFileDialog_on_currentChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QFileIconProvider_new() -> P;
    fn q_QFileIconProvider_icon(_: P, _: i64) -> P;
    fn q_QFileIconProvider_icon_FileInfo(_: P, _: P) -> P;
    fn q_QFileIconProvider_delete(_: P);
    fn q_QGraphicsEffect_update(_: P);
    fn q_QGraphicsEffect_isEnabled(_: P) -> i32;
    fn q_QGraphicsEffect_setEnabled(_: P, _: i32);
    fn q_QGraphicsDropShadowEffect_new() -> P;
    fn q_QGraphicsDropShadowEffect_color(_: P) -> P;
    fn q_QGraphicsDropShadowEffect_new_Object(_: P) -> P;
    fn q_QGraphicsDropShadowEffect_setColor(_: P, _: P);
    fn q_QGraphicsDropShadowEffect_setBlurRadius(_: P, _: f64);
    fn q_QGraphicsDropShadowEffect_setOffset(_: P, _: P);
    fn q_QGraphicsDropShadowEffect_setOffset_f(_: P, _: f64);
    fn q_QGraphicsDropShadowEffect_setOffset_f_f(_: P, _: f64, _: f64);
    fn q_QGraphicsOpacityEffect_new() -> P;
    fn q_QGraphicsOpacityEffect_new_Object(_: P) -> P;
    fn q_QGraphicsOpacityEffect_setOpacity(_: P, _: f64);
    fn q_QGridLayout_new() -> P;
    fn q_QGridLayout_count(_: P) -> i64;
    fn q_QGridLayout_rowCount(_: P) -> i64;
    fn q_QGridLayout_sizeHint(_: P) -> P;
    fn q_QGridLayout_new_Widget(_: P) -> P;
    fn q_QGridLayout_setSpacing(_: P, _: i64);
    fn q_QGridLayout_setVerticalSpacing(_: P, _: i64);
    fn q_QGridLayout_setHorizontalSpacing(_: P, _: i64);
    fn q_QGridLayout_setGeometry(_: P, _: P);
    fn q_QGridLayout_takeAt(_: P, _: i64) -> P;
    fn q_QGridLayout_itemAt(_: P, _: i64) -> P;
    fn q_QGridLayout_addWidget(_: P, _: P);
    fn q_QGridLayout_setColumnStretch(_: P, _: i64, _: i64);
    fn q_QGridLayout_addItem(_: P, _: P, _: i64, _: i64);
    fn q_QGridLayout_addLayout(_: P, _: P, _: i64, _: i64);
    fn q_QGridLayout_addWidget_Widget_i_i(_: P, _: P, _: i64, _: i64);
    fn q_QGridLayout_addItem_LayoutItem_i_i_i(_: P, _: P, _: i64, _: i64, _: i64);
    fn q_QGridLayout_addLayout_Layout_i_i_AlignmentFlag(_: P, _: P, _: i64, _: i64, _: i64);
    fn q_QGridLayout_addWidget_Widget_i_i_AlignmentFlag(_: P, _: P, _: i64, _: i64, _: i64);
    fn q_QGridLayout_addItem_LayoutItem_i_i_i_i(_: P, _: P, _: i64, _: i64, _: i64, _: i64);
    fn q_QGridLayout_addLayout_Layout_i_i_i_i(_: P, _: P, _: i64, _: i64, _: i64, _: i64);
    fn q_QGridLayout_addWidget_Widget_i_i_i_i(_: P, _: P, _: i64, _: i64, _: i64, _: i64);
    fn q_QGridLayout_addItem_LayoutItem_i_i_i_i_AlignmentFlag(_: P, _: P, _: i64, _: i64, _: i64, _: i64, _: i64);
    fn q_QGridLayout_addLayout_Layout_i_i_i_i_AlignmentFlag(_: P, _: P, _: i64, _: i64, _: i64, _: i64, _: i64);
    fn q_QGridLayout_addWidget_Widget_i_i_i_i_AlignmentFlag(_: P, _: P, _: i64, _: i64, _: i64, _: i64, _: i64);
    fn q_QHeaderView_reset(_: P);
    fn q_QHeaderView_count(_: P) -> i64;
    fn q_QHeaderView_sizeHint(_: P) -> P;
    fn q_QHeaderView_orientation(_: P) -> i64;
    fn q_QHeaderView_new(_: i64) -> P;
    fn q_QHeaderView_setVisible(_: P, _: i32);
    fn q_QHeaderView_setSectionResizeMode(_: P, _: i64);
    fn q_QHeaderView_setOffset(_: P, _: i64);
    fn q_QHeaderView_setStretchLastSection(_: P, _: i32);
    fn q_QHeaderView_new_Orientation_Widget(_: i64, _: P) -> P;
    fn q_QHeaderView_setSectionResizeMode_i_ResizeMode(_: P, _: i64, _: i64);
    fn q_QInputDialog_new() -> P;
    fn q_QInputDialog_sizeHint(_: P) -> P;
    fn q_QInputDialog_minimumSizeHint(_: P) -> P;
    fn q_QInputDialog_open(_: P);
    fn q_QInputDialog_new_Widget(_: P) -> P;
    fn q_QInputDialog_done(_: P, _: i64);
    fn q_QInputDialog_setVisible(_: P, _: i32);
    fn q_QInputDialog_new_Widget_WindowType(_: P, _: i64) -> P;
    fn q_QLabel_new() -> P;
    fn q_QLabel_selectedText(_: P) -> P;
    fn q_QLabel_clear(_: P);
    fn q_QLabel_textInteractionFlags(_: P) -> i64;
    fn q_QLabel_minimumSizeHint(_: P) -> P;
    fn q_QLabel_sizeHint(_: P) -> P;
    fn q_QLabel_indent(_: P) -> i64;
    fn q_QLabel_wordWrap(_: P) -> i32;
    fn q_QLabel_alignment(_: P) -> i64;
    fn q_QLabel_textFormat(_: P) -> i64;
    fn q_QLabel_pixmap(_: P) -> P;
    fn q_QLabel_text(_: P) -> P;
    fn q_QLabel_new_Widget(_: P) -> P;
    fn q_QLabel_new_s(_: *const u8, _: usize) -> P;
    fn q_QLabel_setText(_: P, _: *const u8, _: usize);
    fn q_QLabel_setPixmap(_: P, _: P);
    fn q_QLabel_setTextInteractionFlags(_: P, _: i64);
    fn q_QLabel_setScaledContents(_: P, _: i32);
    fn q_QLabel_setWordWrap(_: P, _: i32);
    fn q_QLabel_setAlignment(_: P, _: i64);
    fn q_QLabel_setTextFormat(_: P, _: i64);
    fn q_QLabel_new_Widget_WindowType(_: P, _: i64) -> P;
    fn q_QLabel_new_s_Widget(_: *const u8, _: usize, _: P) -> P;
    fn q_QLabel_new_s_Widget_WindowType(_: *const u8, _: usize, _: P, _: i64) -> P;
    fn q_QLabel_v_contextMenuEvent(_: P, _: P);
    fn q_QLabel_v_contextMenuEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLabel_v_mouseReleaseEvent(_: P, _: P);
    fn q_QLabel_v_mouseReleaseEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLabel_v_mouseMoveEvent(_: P, _: P);
    fn q_QLabel_v_mouseMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLabel_v_mousePressEvent(_: P, _: P);
    fn q_QLabel_v_mousePressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLabel_v_keyPressEvent(_: P, _: P);
    fn q_QLabel_v_keyPressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLabel_v_changeEvent(_: P, _: P);
    fn q_QLabel_v_changeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLabel_v_paintEvent(_: P, _: P);
    fn q_QLabel_v_paintEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLabel_v_event(_: P, _: P) -> i32;
    fn q_QLabel_v_event_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLabel_v_minimumSizeHint(_: P) -> P;
    fn q_QLabel_v_minimumSizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLabel_v_sizeHint(_: P) -> P;
    fn q_QLabel_v_sizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLabel_v_hideEvent(_: P, _: P);
    fn q_QLabel_v_hideEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLabel_v_showEvent(_: P, _: P);
    fn q_QLabel_v_showEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLabel_v_dropEvent(_: P, _: P);
    fn q_QLabel_v_dropEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLabel_v_dragLeaveEvent(_: P, _: P);
    fn q_QLabel_v_dragLeaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLabel_v_dragMoveEvent(_: P, _: P);
    fn q_QLabel_v_dragMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLabel_v_dragEnterEvent(_: P, _: P);
    fn q_QLabel_v_dragEnterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLabel_v_closeEvent(_: P, _: P);
    fn q_QLabel_v_closeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLabel_v_resizeEvent(_: P, _: P);
    fn q_QLabel_v_resizeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLabel_v_moveEvent(_: P, _: P);
    fn q_QLabel_v_moveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLabel_v_leaveEvent(_: P, _: P);
    fn q_QLabel_v_leaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLabel_v_enterEvent(_: P, _: P);
    fn q_QLabel_v_enterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLabel_v_wheelEvent(_: P, _: P);
    fn q_QLabel_v_wheelEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLabel_v_mouseDoubleClickEvent(_: P, _: P);
    fn q_QLabel_v_mouseDoubleClickEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLabel_v_eventFilter(_: P, _: P, _: P) -> i32;
    fn q_QLabel_v_eventFilter_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLineEdit_new() -> P;
    fn q_QLineEdit_placeholderText(_: P) -> P;
    fn q_QLineEdit_copy(_: P);
    fn q_QLineEdit_selectAll(_: P);
    fn q_QLineEdit_clear(_: P);
    fn q_QLineEdit_selectedText(_: P) -> P;
    fn q_QLineEdit_isModified(_: P) -> i32;
    fn q_QLineEdit_alignment(_: P) -> i64;
    fn q_QLineEdit_minimumSizeHint(_: P) -> P;
    fn q_QLineEdit_sizeHint(_: P) -> P;
    fn q_QLineEdit_text(_: P) -> P;
    fn q_QLineEdit_new_Widget(_: P) -> P;
    fn q_QLineEdit_new_s(_: *const u8, _: usize) -> P;
    fn q_QLineEdit_addAction(_: P, _: P);
    fn q_QLineEdit_setClearButtonEnabled(_: P, _: i32);
    fn q_QLineEdit_setPlaceholderText(_: P, _: *const u8, _: usize);
    fn q_QLineEdit_insert(_: P, _: *const u8, _: usize);
    fn q_QLineEdit_setText(_: P, _: *const u8, _: usize);
    fn q_QLineEdit_setModified(_: P, _: i32);
    fn q_QLineEdit_end(_: P, _: i32);
    fn q_QLineEdit_home(_: P, _: i32);
    fn q_QLineEdit_setAlignment(_: P, _: i64);
    fn q_QLineEdit_setReadOnly(_: P, _: i32);
    fn q_QLineEdit_new_s_Widget(_: *const u8, _: usize, _: P) -> P;
    fn q_QLineEdit_addAction_Action_ActionPosition(_: P, _: P, _: i64);
    fn q_QLineEdit_addAction_Icon_ActionPosition(_: P, _: P, _: i64) -> P;
    fn q_QLineEdit_setTextMargins(_: P, _: i64, _: i64, _: i64, _: i64);
    fn q_QLineEdit_on_editingFinished(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QLineEdit_on_returnPressed(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QLineEdit_on_textEdited(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QLineEdit_on_textChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QLineEdit_v_event(_: P, _: P) -> i32;
    fn q_QLineEdit_v_event_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLineEdit_v_contextMenuEvent(_: P, _: P);
    fn q_QLineEdit_v_contextMenuEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLineEdit_v_changeEvent(_: P, _: P);
    fn q_QLineEdit_v_changeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLineEdit_v_dropEvent(_: P, _: P);
    fn q_QLineEdit_v_dropEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLineEdit_v_dragLeaveEvent(_: P, _: P);
    fn q_QLineEdit_v_dragLeaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLineEdit_v_dragMoveEvent(_: P, _: P);
    fn q_QLineEdit_v_dragMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLineEdit_v_dragEnterEvent(_: P, _: P);
    fn q_QLineEdit_v_dragEnterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLineEdit_v_paintEvent(_: P, _: P);
    fn q_QLineEdit_v_paintEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLineEdit_v_keyPressEvent(_: P, _: P);
    fn q_QLineEdit_v_keyPressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLineEdit_v_mouseDoubleClickEvent(_: P, _: P);
    fn q_QLineEdit_v_mouseDoubleClickEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLineEdit_v_mouseReleaseEvent(_: P, _: P);
    fn q_QLineEdit_v_mouseReleaseEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLineEdit_v_mouseMoveEvent(_: P, _: P);
    fn q_QLineEdit_v_mouseMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLineEdit_v_mousePressEvent(_: P, _: P);
    fn q_QLineEdit_v_mousePressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLineEdit_v_minimumSizeHint(_: P) -> P;
    fn q_QLineEdit_v_minimumSizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLineEdit_v_sizeHint(_: P) -> P;
    fn q_QLineEdit_v_sizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLineEdit_v_hideEvent(_: P, _: P);
    fn q_QLineEdit_v_hideEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLineEdit_v_showEvent(_: P, _: P);
    fn q_QLineEdit_v_showEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLineEdit_v_closeEvent(_: P, _: P);
    fn q_QLineEdit_v_closeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLineEdit_v_resizeEvent(_: P, _: P);
    fn q_QLineEdit_v_resizeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLineEdit_v_moveEvent(_: P, _: P);
    fn q_QLineEdit_v_moveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLineEdit_v_leaveEvent(_: P, _: P);
    fn q_QLineEdit_v_leaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLineEdit_v_enterEvent(_: P, _: P);
    fn q_QLineEdit_v_enterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLineEdit_v_wheelEvent(_: P, _: P);
    fn q_QLineEdit_v_wheelEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QLineEdit_v_eventFilter(_: P, _: P, _: P) -> i32;
    fn q_QLineEdit_v_eventFilter_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QListView_new() -> P;
    fn q_QListView_wordWrap(_: P) -> i32;
    fn q_QListView_reset(_: P);
    fn q_QListView_gridSize(_: P) -> P;
    fn q_QListView_new_Widget(_: P) -> P;
    fn q_QListView_setWordWrap(_: P, _: i32);
    fn q_QListView_setUniformItemSizes(_: P, _: i32);
    fn q_QListView_setViewMode(_: P, _: i64);
    fn q_QListView_setGridSize(_: P, _: P);
    fn q_QListView_setSpacing(_: P, _: i64);
    fn q_QListView_setResizeMode(_: P, _: i64);
    fn q_QListView_setMovement(_: P, _: i64);
    fn q_QListWidgetItem_new() -> P;
    fn q_QListWidgetItem_isSelected(_: P) -> i32;
    fn q_QListWidgetItem_type(_: P) -> i64;
    fn q_QListWidgetItem_sizeHint(_: P) -> P;
    fn q_QListWidgetItem_checkState(_: P) -> i64;
    fn q_QListWidgetItem_font(_: P) -> P;
    fn q_QListWidgetItem_icon(_: P) -> P;
    fn q_QListWidgetItem_text(_: P) -> P;
    fn q_QListWidgetItem_flags(_: P) -> i64;
    fn q_QListWidgetItem_new_ListWidget(_: P) -> P;
    fn q_QListWidgetItem_new_s(_: *const u8, _: usize) -> P;
    fn q_QListWidgetItem_new_ListWidgetItem(_: P) -> P;
    fn q_QListWidgetItem_setSelected(_: P, _: i32);
    fn q_QListWidgetItem_setForeground(_: P, _: P);
    fn q_QListWidgetItem_setFont(_: P, _: P);
    fn q_QListWidgetItem_setToolTip(_: P, _: *const u8, _: usize);
    fn q_QListWidgetItem_setIcon(_: P, _: P);
    fn q_QListWidgetItem_setText(_: P, _: *const u8, _: usize);
    fn q_QListWidgetItem_setFlags(_: P, _: i64);
    fn q_QListWidgetItem_data(_: P, _: i64) -> P;
    fn q_QListWidgetItem_setSizeHint(_: P, _: P);
    fn q_QListWidgetItem_setCheckState(_: P, _: i64);
    fn q_QListWidgetItem_setTextAlignment(_: P, _: i64);
    fn q_QListWidgetItem_setTextAlignment_i(_: P, _: i64);
    fn q_QListWidgetItem_new_ListWidget_i(_: P, _: i64) -> P;
    fn q_QListWidgetItem_new_s_ListWidget(_: *const u8, _: usize, _: P) -> P;
    fn q_QListWidgetItem_new_Icon_s(_: P, _: *const u8, _: usize) -> P;
    fn q_QListWidgetItem_setData(_: P, _: i64, _: *const u8, _: usize);
    fn q_QListWidgetItem_new_s_ListWidget_i(_: *const u8, _: usize, _: P, _: i64) -> P;
    fn q_QListWidgetItem_new_Icon_s_ListWidget(_: P, _: *const u8, _: usize, _: P) -> P;
    fn q_QListWidgetItem_new_Icon_s_ListWidget_i(_: P, _: *const u8, _: usize, _: P, _: i64) -> P;
    fn q_QListWidgetItem_delete(_: P);
    fn q_QListWidget_new() -> P;
    fn q_QListWidget_clear(_: P);
    fn q_QListWidget_currentRow(_: P) -> i64;
    fn q_QListWidget_currentItem(_: P) -> P;
    fn q_QListWidget_count(_: P) -> i64;
    fn q_QListWidget_new_Widget(_: P) -> P;
    fn q_QListWidget_itemAt(_: P, _: P) -> P;
    fn q_QListWidget_setCurrentRow(_: P, _: i64);
    fn q_QListWidget_setCurrentItem(_: P, _: P);
    fn q_QListWidget_takeItem(_: P, _: i64) -> P;
    fn q_QListWidget_addItems(_: P, _: *const u8, _: usize);
    fn q_QListWidget_addItem(_: P, _: P);
    fn q_QListWidget_addItem_s(_: P, _: *const u8, _: usize);
    fn q_QListWidget_row(_: P, _: P) -> i64;
    fn q_QListWidget_item(_: P, _: i64) -> P;
    fn q_QListWidget_itemAt_i_i(_: P, _: i64, _: i64) -> P;
    fn q_QListWidget_setCurrentRow_i_SelectionFlag(_: P, _: i64, _: i64);
    fn q_QListWidget_setCurrentItem_ListWidgetItem_SelectionFlag(_: P, _: P, _: i64);
    fn q_QListWidget_on_currentRowChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QListWidget_on_currentTextChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QListWidget_on_currentItemChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QListWidget_on_itemActivated(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QListWidget_on_itemDoubleClicked(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QListWidget_on_itemClicked(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QListWidget_v_dropEvent(_: P, _: P);
    fn q_QListWidget_v_dropEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QListWidget_v_event(_: P, _: P) -> i32;
    fn q_QListWidget_v_event_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QListWidget_v_paintEvent(_: P, _: P);
    fn q_QListWidget_v_paintEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QListWidget_v_wheelEvent(_: P, _: P);
    fn q_QListWidget_v_wheelEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QListWidget_v_dragLeaveEvent(_: P, _: P);
    fn q_QListWidget_v_dragLeaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QListWidget_v_dragMoveEvent(_: P, _: P);
    fn q_QListWidget_v_dragMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QListWidget_v_resizeEvent(_: P, _: P);
    fn q_QListWidget_v_resizeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QListWidget_v_mouseReleaseEvent(_: P, _: P);
    fn q_QListWidget_v_mouseReleaseEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QListWidget_v_mouseMoveEvent(_: P, _: P);
    fn q_QListWidget_v_mouseMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QListWidget_v_eventFilter(_: P, _: P, _: P) -> i32;
    fn q_QListWidget_v_eventFilter_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QListWidget_v_keyPressEvent(_: P, _: P);
    fn q_QListWidget_v_keyPressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QListWidget_v_dragEnterEvent(_: P, _: P);
    fn q_QListWidget_v_dragEnterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QListWidget_v_mouseDoubleClickEvent(_: P, _: P);
    fn q_QListWidget_v_mouseDoubleClickEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QListWidget_v_mousePressEvent(_: P, _: P);
    fn q_QListWidget_v_mousePressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QListWidget_v_contextMenuEvent(_: P, _: P);
    fn q_QListWidget_v_contextMenuEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QListWidget_v_sizeHint(_: P) -> P;
    fn q_QListWidget_v_sizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QListWidget_v_minimumSizeHint(_: P) -> P;
    fn q_QListWidget_v_minimumSizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QListWidget_v_changeEvent(_: P, _: P);
    fn q_QListWidget_v_changeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QListWidget_v_hideEvent(_: P, _: P);
    fn q_QListWidget_v_hideEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QListWidget_v_showEvent(_: P, _: P);
    fn q_QListWidget_v_showEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QListWidget_v_closeEvent(_: P, _: P);
    fn q_QListWidget_v_closeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QListWidget_v_moveEvent(_: P, _: P);
    fn q_QListWidget_v_moveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QListWidget_v_leaveEvent(_: P, _: P);
    fn q_QListWidget_v_leaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QListWidget_v_enterEvent(_: P, _: P);
    fn q_QListWidget_v_enterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMainWindow_new() -> P;
    fn q_QMainWindow_centralWidget(_: P) -> P;
    fn q_QMainWindow_new_Widget(_: P) -> P;
    fn q_QMainWindow_setCentralWidget(_: P, _: P);
    fn q_QMainWindow_setToolButtonStyle(_: P, _: i64);
    fn q_QMainWindow_setIconSize(_: P, _: P);
    fn q_QMainWindow_new_Widget_WindowType(_: P, _: i64) -> P;
    fn q_QMainWindow_v_event(_: P, _: P) -> i32;
    fn q_QMainWindow_v_event_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMainWindow_v_contextMenuEvent(_: P, _: P);
    fn q_QMainWindow_v_contextMenuEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMainWindow_v_changeEvent(_: P, _: P);
    fn q_QMainWindow_v_changeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMainWindow_v_hideEvent(_: P, _: P);
    fn q_QMainWindow_v_hideEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMainWindow_v_showEvent(_: P, _: P);
    fn q_QMainWindow_v_showEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMainWindow_v_dropEvent(_: P, _: P);
    fn q_QMainWindow_v_dropEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMainWindow_v_dragLeaveEvent(_: P, _: P);
    fn q_QMainWindow_v_dragLeaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMainWindow_v_dragMoveEvent(_: P, _: P);
    fn q_QMainWindow_v_dragMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMainWindow_v_dragEnterEvent(_: P, _: P);
    fn q_QMainWindow_v_dragEnterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMainWindow_v_closeEvent(_: P, _: P);
    fn q_QMainWindow_v_closeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMainWindow_v_resizeEvent(_: P, _: P);
    fn q_QMainWindow_v_resizeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMainWindow_v_moveEvent(_: P, _: P);
    fn q_QMainWindow_v_moveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMainWindow_v_paintEvent(_: P, _: P);
    fn q_QMainWindow_v_paintEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMainWindow_v_leaveEvent(_: P, _: P);
    fn q_QMainWindow_v_leaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMainWindow_v_enterEvent(_: P, _: P);
    fn q_QMainWindow_v_enterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMainWindow_v_keyPressEvent(_: P, _: P);
    fn q_QMainWindow_v_keyPressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMainWindow_v_wheelEvent(_: P, _: P);
    fn q_QMainWindow_v_wheelEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMainWindow_v_mouseMoveEvent(_: P, _: P);
    fn q_QMainWindow_v_mouseMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMainWindow_v_mouseDoubleClickEvent(_: P, _: P);
    fn q_QMainWindow_v_mouseDoubleClickEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMainWindow_v_mouseReleaseEvent(_: P, _: P);
    fn q_QMainWindow_v_mouseReleaseEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMainWindow_v_mousePressEvent(_: P, _: P);
    fn q_QMainWindow_v_mousePressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMainWindow_v_minimumSizeHint(_: P) -> P;
    fn q_QMainWindow_v_minimumSizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMainWindow_v_sizeHint(_: P) -> P;
    fn q_QMainWindow_v_sizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMainWindow_v_eventFilter(_: P, _: P, _: P) -> i32;
    fn q_QMainWindow_v_eventFilter_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMenu_new() -> P;
    fn q_QMenu_isEmpty(_: P) -> i32;
    fn q_QMenu_icon(_: P) -> P;
    fn q_QMenu_title(_: P) -> P;
    fn q_QMenu_menuAction(_: P) -> P;
    fn q_QMenu_sizeHint(_: P) -> P;
    fn q_QMenu_exec(_: P) -> P;
    fn q_QMenu_clear(_: P);
    fn q_QMenu_addSeparator(_: P) -> P;
    fn q_QMenu_new_Widget(_: P) -> P;
    fn q_QMenu_new_s(_: *const u8, _: usize) -> P;
    fn q_QMenu_setIcon(_: P, _: P);
    fn q_QMenu_exec_Point(_: P, _: P) -> P;
    fn q_QMenu_popup(_: P, _: P);
    fn q_QMenu_addMenu(_: P, _: P) -> P;
    fn q_QMenu_addMenu_s(_: P, _: *const u8, _: usize) -> P;
    fn q_QMenu_new_s_Widget(_: *const u8, _: usize, _: P) -> P;
    fn q_QMenu_exec_Point_Action(_: P, _: P, _: P) -> P;
    fn q_QMenu_popup_Point_Action(_: P, _: P, _: P);
    fn q_QMenu_addMenu_Icon_s(_: P, _: P, _: *const u8, _: usize) -> P;
    fn q_QMenu_on_triggered(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QMenu_on_aboutToShow(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QMenu_on_aboutToHide(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QMenu_v_event(_: P, _: P) -> i32;
    fn q_QMenu_v_event_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMenu_v_paintEvent(_: P, _: P);
    fn q_QMenu_v_paintEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMenu_v_hideEvent(_: P, _: P);
    fn q_QMenu_v_hideEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMenu_v_leaveEvent(_: P, _: P);
    fn q_QMenu_v_leaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMenu_v_enterEvent(_: P, _: P);
    fn q_QMenu_v_enterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMenu_v_wheelEvent(_: P, _: P);
    fn q_QMenu_v_wheelEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMenu_v_mouseMoveEvent(_: P, _: P);
    fn q_QMenu_v_mouseMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMenu_v_mousePressEvent(_: P, _: P);
    fn q_QMenu_v_mousePressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMenu_v_mouseReleaseEvent(_: P, _: P);
    fn q_QMenu_v_mouseReleaseEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMenu_v_keyPressEvent(_: P, _: P);
    fn q_QMenu_v_keyPressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMenu_v_changeEvent(_: P, _: P);
    fn q_QMenu_v_changeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMenu_v_sizeHint(_: P) -> P;
    fn q_QMenu_v_sizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMenu_v_showEvent(_: P, _: P);
    fn q_QMenu_v_showEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMenu_v_dropEvent(_: P, _: P);
    fn q_QMenu_v_dropEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMenu_v_dragLeaveEvent(_: P, _: P);
    fn q_QMenu_v_dragLeaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMenu_v_dragMoveEvent(_: P, _: P);
    fn q_QMenu_v_dragMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMenu_v_dragEnterEvent(_: P, _: P);
    fn q_QMenu_v_dragEnterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMenu_v_contextMenuEvent(_: P, _: P);
    fn q_QMenu_v_contextMenuEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMenu_v_closeEvent(_: P, _: P);
    fn q_QMenu_v_closeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMenu_v_resizeEvent(_: P, _: P);
    fn q_QMenu_v_resizeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMenu_v_moveEvent(_: P, _: P);
    fn q_QMenu_v_moveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMenu_v_mouseDoubleClickEvent(_: P, _: P);
    fn q_QMenu_v_mouseDoubleClickEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMenu_v_minimumSizeHint(_: P) -> P;
    fn q_QMenu_v_minimumSizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMenu_v_eventFilter(_: P, _: P, _: P) -> i32;
    fn q_QMenu_v_eventFilter_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QMessageBox_new() -> P;
    fn q_QMessageBox_textInteractionFlags(_: P) -> i64;
    fn q_QMessageBox_buttons(_: P) -> P;
    fn q_QMessageBox_open(_: P);
    fn q_QMessageBox_clickedButton(_: P) -> P;
    fn q_QMessageBox_textFormat(_: P) -> i64;
    fn q_QMessageBox_icon(_: P) -> i64;
    fn q_QMessageBox_text(_: P) -> P;
    fn q_QMessageBox_new_Widget(_: P) -> P;
    fn q_QMessageBox_setTextInteractionFlags(_: P, _: i64);
    fn q_QMessageBox_setWindowTitle(_: P, _: *const u8, _: usize);
    fn q_QMessageBox_button(_: P, _: i64) -> P;
    fn q_QMessageBox_removeButton(_: P, _: P);
    fn q_QMessageBox_addButton(_: P, _: i64) -> P;
    fn q_QMessageBox_setTextFormat(_: P, _: i64);
    fn q_QMessageBox_setIcon(_: P, _: i64);
    fn q_QMessageBox_setText(_: P, _: *const u8, _: usize);
    fn q_QMessageBox_addButton_AbstractButton_ButtonRole(_: P, _: P, _: i64);
    fn q_QMessageBox_addButton_s_ButtonRole(_: P, _: *const u8, _: usize, _: i64) -> P;
    fn q_QMessageBox_new_Icon_s_s(_: i64, _: *const u8, _: usize, _: *const u8, _: usize) -> P;
    fn q_QMessageBox_about(_: P, _: *const u8, _: usize, _: *const u8, _: usize);
    fn q_QMessageBox_warning(_: P, _: *const u8, _: usize, _: *const u8, _: usize) -> i64;
    fn q_QMessageBox_question(_: P, _: *const u8, _: usize, _: *const u8, _: usize) -> i64;
    fn q_QMessageBox_information(_: P, _: *const u8, _: usize, _: *const u8, _: usize) -> i64;
    fn q_QMessageBox_new_Icon_s_s_StandardButton(_: i64, _: *const u8, _: usize, _: *const u8, _: usize, _: i64) -> P;
    fn q_QMessageBox_warning_Widget_s_s_StandardButton(_: P, _: *const u8, _: usize, _: *const u8, _: usize, _: i64) -> i64;
    fn q_QMessageBox_question_Widget_s_s_StandardButton(_: P, _: *const u8, _: usize, _: *const u8, _: usize, _: i64) -> i64;
    fn q_QMessageBox_information_Widget_s_s_StandardButton(_: P, _: *const u8, _: usize, _: *const u8, _: usize, _: i64) -> i64;
    fn q_QMessageBox_new_Icon_s_s_StandardButton_Widget(_: i64, _: *const u8, _: usize, _: *const u8, _: usize, _: i64, _: P) -> P;
    fn q_QMessageBox_warning_Widget_s_s_StandardButton_StandardButton(_: P, _: *const u8, _: usize, _: *const u8, _: usize, _: i64, _: i64) -> i64;
    fn q_QMessageBox_question_Widget_s_s_StandardButton_StandardButton(_: P, _: *const u8, _: usize, _: *const u8, _: usize, _: i64, _: i64) -> i64;
    fn q_QMessageBox_information_Widget_s_s_StandardButton_StandardButton(_: P, _: *const u8, _: usize, _: *const u8, _: usize, _: i64, _: i64) -> i64;
    fn q_QMessageBox_new_Icon_s_s_StandardButton_Widget_WindowType(_: i64, _: *const u8, _: usize, _: *const u8, _: usize, _: i64, _: P, _: i64) -> P;
    fn q_QPlainTextEdit_new() -> P;
    fn q_QPlainTextEdit_placeholderText(_: P) -> P;
    fn q_QPlainTextEdit_selectAll(_: P);
    fn q_QPlainTextEdit_clear(_: P);
    fn q_QPlainTextEdit_copy(_: P);
    fn q_QPlainTextEdit_toPlainText(_: P) -> P;
    fn q_QPlainTextEdit_textInteractionFlags(_: P) -> i64;
    fn q_QPlainTextEdit_new_Widget(_: P) -> P;
    fn q_QPlainTextEdit_new_s(_: *const u8, _: usize) -> P;
    fn q_QPlainTextEdit_setPlaceholderText(_: P, _: *const u8, _: usize);
    fn q_QPlainTextEdit_setPlainText(_: P, _: *const u8, _: usize);
    fn q_QPlainTextEdit_print(_: P, _: P);
    fn q_QPlainTextEdit_find(_: P, _: *const u8, _: usize) -> i32;
    fn q_QPlainTextEdit_setTextInteractionFlags(_: P, _: i64);
    fn q_QPlainTextEdit_setReadOnly(_: P, _: i32);
    fn q_QPlainTextEdit_new_s_Widget(_: *const u8, _: usize, _: P) -> P;
    fn q_QPlainTextEdit_find_s_FindFlag(_: P, _: *const u8, _: usize, _: i64) -> i32;
    fn q_QPlainTextEdit_on_textChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QPlainTextEdit_v_wheelEvent(_: P, _: P);
    fn q_QPlainTextEdit_v_wheelEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPlainTextEdit_v_changeEvent(_: P, _: P);
    fn q_QPlainTextEdit_v_changeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPlainTextEdit_v_showEvent(_: P, _: P);
    fn q_QPlainTextEdit_v_showEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPlainTextEdit_v_dropEvent(_: P, _: P);
    fn q_QPlainTextEdit_v_dropEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPlainTextEdit_v_dragMoveEvent(_: P, _: P);
    fn q_QPlainTextEdit_v_dragMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPlainTextEdit_v_dragLeaveEvent(_: P, _: P);
    fn q_QPlainTextEdit_v_dragLeaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPlainTextEdit_v_dragEnterEvent(_: P, _: P);
    fn q_QPlainTextEdit_v_dragEnterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPlainTextEdit_v_contextMenuEvent(_: P, _: P);
    fn q_QPlainTextEdit_v_contextMenuEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPlainTextEdit_v_mouseDoubleClickEvent(_: P, _: P);
    fn q_QPlainTextEdit_v_mouseDoubleClickEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPlainTextEdit_v_mouseReleaseEvent(_: P, _: P);
    fn q_QPlainTextEdit_v_mouseReleaseEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPlainTextEdit_v_mouseMoveEvent(_: P, _: P);
    fn q_QPlainTextEdit_v_mouseMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPlainTextEdit_v_mousePressEvent(_: P, _: P);
    fn q_QPlainTextEdit_v_mousePressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPlainTextEdit_v_paintEvent(_: P, _: P);
    fn q_QPlainTextEdit_v_paintEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPlainTextEdit_v_resizeEvent(_: P, _: P);
    fn q_QPlainTextEdit_v_resizeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPlainTextEdit_v_keyPressEvent(_: P, _: P);
    fn q_QPlainTextEdit_v_keyPressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPlainTextEdit_v_event(_: P, _: P) -> i32;
    fn q_QPlainTextEdit_v_event_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPlainTextEdit_v_eventFilter(_: P, _: P, _: P) -> i32;
    fn q_QPlainTextEdit_v_eventFilter_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPlainTextEdit_v_sizeHint(_: P) -> P;
    fn q_QPlainTextEdit_v_sizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPlainTextEdit_v_minimumSizeHint(_: P) -> P;
    fn q_QPlainTextEdit_v_minimumSizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPlainTextEdit_v_hideEvent(_: P, _: P);
    fn q_QPlainTextEdit_v_hideEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPlainTextEdit_v_closeEvent(_: P, _: P);
    fn q_QPlainTextEdit_v_closeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPlainTextEdit_v_moveEvent(_: P, _: P);
    fn q_QPlainTextEdit_v_moveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPlainTextEdit_v_leaveEvent(_: P, _: P);
    fn q_QPlainTextEdit_v_leaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QPlainTextEdit_v_enterEvent(_: P, _: P);
    fn q_QPlainTextEdit_v_enterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QProgressBar_new() -> P;
    fn q_QProgressBar_reset(_: P);
    fn q_QProgressBar_format(_: P) -> P;
    fn q_QProgressBar_orientation(_: P) -> i64;
    fn q_QProgressBar_minimumSizeHint(_: P) -> P;
    fn q_QProgressBar_sizeHint(_: P) -> P;
    fn q_QProgressBar_alignment(_: P) -> i64;
    fn q_QProgressBar_text(_: P) -> P;
    fn q_QProgressBar_value(_: P) -> i64;
    fn q_QProgressBar_maximum(_: P) -> i64;
    fn q_QProgressBar_minimum(_: P) -> i64;
    fn q_QProgressBar_new_Widget(_: P) -> P;
    fn q_QProgressBar_setOrientation(_: P, _: i64);
    fn q_QProgressBar_setValue(_: P, _: i64);
    fn q_QProgressBar_setAlignment(_: P, _: i64);
    fn q_QProgressBar_setTextVisible(_: P, _: i32);
    fn q_QProgressBar_setRange(_: P, _: i64, _: i64);
    fn q_QProgressBar_on_valueChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QRadioButton_new() -> P;
    fn q_QRadioButton_minimumSizeHint(_: P) -> P;
    fn q_QRadioButton_sizeHint(_: P) -> P;
    fn q_QRadioButton_new_Widget(_: P) -> P;
    fn q_QRadioButton_new_s(_: *const u8, _: usize) -> P;
    fn q_QRadioButton_new_s_Widget(_: *const u8, _: usize, _: P) -> P;
    fn q_QScrollArea_new() -> P;
    fn q_QScrollArea_sizeHint(_: P) -> P;
    fn q_QScrollArea_alignment(_: P) -> i64;
    fn q_QScrollArea_takeWidget(_: P) -> P;
    fn q_QScrollArea_widget(_: P) -> P;
    fn q_QScrollArea_new_Widget(_: P) -> P;
    fn q_QScrollArea_setAlignment(_: P, _: i64);
    fn q_QScrollArea_setWidgetResizable(_: P, _: i32);
    fn q_QScrollArea_setWidget(_: P, _: P);
    fn q_QScrollArea_v_resizeEvent(_: P, _: P);
    fn q_QScrollArea_v_resizeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QScrollArea_v_eventFilter(_: P, _: P, _: P) -> i32;
    fn q_QScrollArea_v_eventFilter_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QScrollArea_v_event(_: P, _: P) -> i32;
    fn q_QScrollArea_v_event_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QScrollArea_v_sizeHint(_: P) -> P;
    fn q_QScrollArea_v_sizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QScrollArea_v_keyPressEvent(_: P, _: P);
    fn q_QScrollArea_v_keyPressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QScrollArea_v_dropEvent(_: P, _: P);
    fn q_QScrollArea_v_dropEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QScrollArea_v_dragLeaveEvent(_: P, _: P);
    fn q_QScrollArea_v_dragLeaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QScrollArea_v_dragMoveEvent(_: P, _: P);
    fn q_QScrollArea_v_dragMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QScrollArea_v_dragEnterEvent(_: P, _: P);
    fn q_QScrollArea_v_dragEnterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QScrollArea_v_contextMenuEvent(_: P, _: P);
    fn q_QScrollArea_v_contextMenuEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QScrollArea_v_wheelEvent(_: P, _: P);
    fn q_QScrollArea_v_wheelEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QScrollArea_v_mouseMoveEvent(_: P, _: P);
    fn q_QScrollArea_v_mouseMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QScrollArea_v_mouseDoubleClickEvent(_: P, _: P);
    fn q_QScrollArea_v_mouseDoubleClickEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QScrollArea_v_mouseReleaseEvent(_: P, _: P);
    fn q_QScrollArea_v_mouseReleaseEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QScrollArea_v_mousePressEvent(_: P, _: P);
    fn q_QScrollArea_v_mousePressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QScrollArea_v_paintEvent(_: P, _: P);
    fn q_QScrollArea_v_paintEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QScrollArea_v_minimumSizeHint(_: P) -> P;
    fn q_QScrollArea_v_minimumSizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QScrollArea_v_changeEvent(_: P, _: P);
    fn q_QScrollArea_v_changeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QScrollArea_v_hideEvent(_: P, _: P);
    fn q_QScrollArea_v_hideEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QScrollArea_v_showEvent(_: P, _: P);
    fn q_QScrollArea_v_showEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QScrollArea_v_closeEvent(_: P, _: P);
    fn q_QScrollArea_v_closeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QScrollArea_v_moveEvent(_: P, _: P);
    fn q_QScrollArea_v_moveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QScrollArea_v_leaveEvent(_: P, _: P);
    fn q_QScrollArea_v_leaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QScrollArea_v_enterEvent(_: P, _: P);
    fn q_QScrollArea_v_enterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSizeGrip_sizeHint(_: P) -> P;
    fn q_QSizeGrip_new(_: P) -> P;
    fn q_QSizeGrip_setVisible(_: P, _: i32);
    fn q_QSizePolicy_new() -> P;
    fn q_QSizePolicy_new_SizePolicy(_: P) -> P;
    fn q_QSizePolicy_setRetainSizeWhenHidden(_: P, _: i32);
    fn q_QSizePolicy_new_Policy_Policy(_: i64, _: i64) -> P;
    fn q_QSizePolicy_new_Policy_Policy_ControlType(_: i64, _: i64, _: i64) -> P;
    fn q_QSizePolicy_clone(_: P) -> P;
    fn q_QSizePolicy_drop(_: P);
    fn q_QSlider_new() -> P;
    fn q_QSlider_minimumSizeHint(_: P) -> P;
    fn q_QSlider_sizeHint(_: P) -> P;
    fn q_QSlider_new_Widget(_: P) -> P;
    fn q_QSlider_new_Orientation(_: i64) -> P;
    fn q_QSlider_new_Orientation_Widget(_: i64, _: P) -> P;
    fn q_QSplitter_new() -> P;
    fn q_QSplitter_count(_: P) -> i64;
    fn q_QSplitter_handleWidth(_: P) -> i64;
    fn q_QSplitter_minimumSizeHint(_: P) -> P;
    fn q_QSplitter_sizeHint(_: P) -> P;
    fn q_QSplitter_refresh(_: P);
    fn q_QSplitter_orientation(_: P) -> i64;
    fn q_QSplitter_new_Widget(_: P) -> P;
    fn q_QSplitter_new_Orientation(_: i64) -> P;
    fn q_QSplitter_widget(_: P, _: i64) -> P;
    fn q_QSplitter_indexOf(_: P, _: P) -> i64;
    fn q_QSplitter_setHandleWidth(_: P, _: i64);
    fn q_QSplitter_setChildrenCollapsible(_: P, _: i32);
    fn q_QSplitter_setOrientation(_: P, _: i64);
    fn q_QSplitter_addWidget(_: P, _: P);
    fn q_QSplitter_new_Orientation_Widget(_: i64, _: P) -> P;
    fn q_QSplitter_insertWidget(_: P, _: i64, _: P);
    fn q_QSplitter_v_changeEvent(_: P, _: P);
    fn q_QSplitter_v_changeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitter_v_resizeEvent(_: P, _: P);
    fn q_QSplitter_v_resizeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitter_v_event(_: P, _: P) -> i32;
    fn q_QSplitter_v_event_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitter_v_createHandle(_: P) -> P;
    fn q_QSplitter_v_createHandle_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitter_v_minimumSizeHint(_: P) -> P;
    fn q_QSplitter_v_minimumSizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitter_v_sizeHint(_: P) -> P;
    fn q_QSplitter_v_sizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitter_v_paintEvent(_: P, _: P);
    fn q_QSplitter_v_paintEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitter_v_hideEvent(_: P, _: P);
    fn q_QSplitter_v_hideEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitter_v_showEvent(_: P, _: P);
    fn q_QSplitter_v_showEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitter_v_dropEvent(_: P, _: P);
    fn q_QSplitter_v_dropEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitter_v_dragLeaveEvent(_: P, _: P);
    fn q_QSplitter_v_dragLeaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitter_v_dragMoveEvent(_: P, _: P);
    fn q_QSplitter_v_dragMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitter_v_dragEnterEvent(_: P, _: P);
    fn q_QSplitter_v_dragEnterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitter_v_contextMenuEvent(_: P, _: P);
    fn q_QSplitter_v_contextMenuEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitter_v_closeEvent(_: P, _: P);
    fn q_QSplitter_v_closeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitter_v_moveEvent(_: P, _: P);
    fn q_QSplitter_v_moveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitter_v_leaveEvent(_: P, _: P);
    fn q_QSplitter_v_leaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitter_v_enterEvent(_: P, _: P);
    fn q_QSplitter_v_enterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitter_v_keyPressEvent(_: P, _: P);
    fn q_QSplitter_v_keyPressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitter_v_wheelEvent(_: P, _: P);
    fn q_QSplitter_v_wheelEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitter_v_mouseMoveEvent(_: P, _: P);
    fn q_QSplitter_v_mouseMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitter_v_mouseDoubleClickEvent(_: P, _: P);
    fn q_QSplitter_v_mouseDoubleClickEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitter_v_mouseReleaseEvent(_: P, _: P);
    fn q_QSplitter_v_mouseReleaseEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitter_v_mousePressEvent(_: P, _: P);
    fn q_QSplitter_v_mousePressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitter_v_eventFilter(_: P, _: P, _: P) -> i32;
    fn q_QSplitter_v_eventFilter_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitterHandle_sizeHint(_: P) -> P;
    fn q_QSplitterHandle_splitter(_: P) -> P;
    fn q_QSplitterHandle_orientation(_: P) -> i64;
    fn q_QSplitterHandle_setOrientation(_: P, _: i64);
    fn q_QSplitterHandle_new(_: i64, _: P) -> P;
    fn q_QSplitterHandle_v_resizeEvent(_: P, _: P);
    fn q_QSplitterHandle_v_resizeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitterHandle_v_event(_: P, _: P) -> i32;
    fn q_QSplitterHandle_v_event_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitterHandle_v_mouseReleaseEvent(_: P, _: P);
    fn q_QSplitterHandle_v_mouseReleaseEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitterHandle_v_mousePressEvent(_: P, _: P);
    fn q_QSplitterHandle_v_mousePressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitterHandle_v_mouseMoveEvent(_: P, _: P);
    fn q_QSplitterHandle_v_mouseMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitterHandle_v_paintEvent(_: P, _: P);
    fn q_QSplitterHandle_v_paintEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitterHandle_v_sizeHint(_: P) -> P;
    fn q_QSplitterHandle_v_sizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitterHandle_v_changeEvent(_: P, _: P);
    fn q_QSplitterHandle_v_changeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitterHandle_v_hideEvent(_: P, _: P);
    fn q_QSplitterHandle_v_hideEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitterHandle_v_showEvent(_: P, _: P);
    fn q_QSplitterHandle_v_showEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitterHandle_v_dropEvent(_: P, _: P);
    fn q_QSplitterHandle_v_dropEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitterHandle_v_dragLeaveEvent(_: P, _: P);
    fn q_QSplitterHandle_v_dragLeaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitterHandle_v_dragMoveEvent(_: P, _: P);
    fn q_QSplitterHandle_v_dragMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitterHandle_v_dragEnterEvent(_: P, _: P);
    fn q_QSplitterHandle_v_dragEnterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitterHandle_v_contextMenuEvent(_: P, _: P);
    fn q_QSplitterHandle_v_contextMenuEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitterHandle_v_closeEvent(_: P, _: P);
    fn q_QSplitterHandle_v_closeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitterHandle_v_moveEvent(_: P, _: P);
    fn q_QSplitterHandle_v_moveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitterHandle_v_leaveEvent(_: P, _: P);
    fn q_QSplitterHandle_v_leaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitterHandle_v_enterEvent(_: P, _: P);
    fn q_QSplitterHandle_v_enterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitterHandle_v_keyPressEvent(_: P, _: P);
    fn q_QSplitterHandle_v_keyPressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitterHandle_v_wheelEvent(_: P, _: P);
    fn q_QSplitterHandle_v_wheelEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitterHandle_v_mouseDoubleClickEvent(_: P, _: P);
    fn q_QSplitterHandle_v_mouseDoubleClickEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitterHandle_v_minimumSizeHint(_: P) -> P;
    fn q_QSplitterHandle_v_minimumSizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QSplitterHandle_v_eventFilter(_: P, _: P, _: P) -> i32;
    fn q_QSplitterHandle_v_eventFilter_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QStackedWidget_new() -> P;
    fn q_QStackedWidget_count(_: P) -> i64;
    fn q_QStackedWidget_currentIndex(_: P) -> i64;
    fn q_QStackedWidget_currentWidget(_: P) -> P;
    fn q_QStackedWidget_new_Widget(_: P) -> P;
    fn q_QStackedWidget_setCurrentWidget(_: P, _: P);
    fn q_QStackedWidget_setCurrentIndex(_: P, _: i64);
    fn q_QStackedWidget_widget(_: P, _: i64) -> P;
    fn q_QStackedWidget_indexOf(_: P, _: P) -> i64;
    fn q_QStackedWidget_removeWidget(_: P, _: P);
    fn q_QStackedWidget_addWidget(_: P, _: P) -> i64;
    fn q_QStackedWidget_insertWidget(_: P, _: i64, _: P) -> i64;
    fn q_QStackedWidget_on_currentChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QStackedWidget_v_event(_: P, _: P) -> i32;
    fn q_QStackedWidget_v_event_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QStackedWidget_v_changeEvent(_: P, _: P);
    fn q_QStackedWidget_v_changeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QStackedWidget_v_paintEvent(_: P, _: P);
    fn q_QStackedWidget_v_paintEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QStackedWidget_v_sizeHint(_: P) -> P;
    fn q_QStackedWidget_v_sizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QStackedWidget_v_hideEvent(_: P, _: P);
    fn q_QStackedWidget_v_hideEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QStackedWidget_v_showEvent(_: P, _: P);
    fn q_QStackedWidget_v_showEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QStackedWidget_v_dropEvent(_: P, _: P);
    fn q_QStackedWidget_v_dropEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QStackedWidget_v_dragLeaveEvent(_: P, _: P);
    fn q_QStackedWidget_v_dragLeaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QStackedWidget_v_dragMoveEvent(_: P, _: P);
    fn q_QStackedWidget_v_dragMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QStackedWidget_v_dragEnterEvent(_: P, _: P);
    fn q_QStackedWidget_v_dragEnterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QStackedWidget_v_contextMenuEvent(_: P, _: P);
    fn q_QStackedWidget_v_contextMenuEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QStackedWidget_v_closeEvent(_: P, _: P);
    fn q_QStackedWidget_v_closeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QStackedWidget_v_resizeEvent(_: P, _: P);
    fn q_QStackedWidget_v_resizeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QStackedWidget_v_moveEvent(_: P, _: P);
    fn q_QStackedWidget_v_moveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QStackedWidget_v_leaveEvent(_: P, _: P);
    fn q_QStackedWidget_v_leaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QStackedWidget_v_enterEvent(_: P, _: P);
    fn q_QStackedWidget_v_enterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QStackedWidget_v_keyPressEvent(_: P, _: P);
    fn q_QStackedWidget_v_keyPressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QStackedWidget_v_wheelEvent(_: P, _: P);
    fn q_QStackedWidget_v_wheelEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QStackedWidget_v_mouseMoveEvent(_: P, _: P);
    fn q_QStackedWidget_v_mouseMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QStackedWidget_v_mouseDoubleClickEvent(_: P, _: P);
    fn q_QStackedWidget_v_mouseDoubleClickEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QStackedWidget_v_mouseReleaseEvent(_: P, _: P);
    fn q_QStackedWidget_v_mouseReleaseEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QStackedWidget_v_mousePressEvent(_: P, _: P);
    fn q_QStackedWidget_v_mousePressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QStackedWidget_v_minimumSizeHint(_: P) -> P;
    fn q_QStackedWidget_v_minimumSizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QStackedWidget_v_eventFilter(_: P, _: P, _: P) -> i32;
    fn q_QStackedWidget_v_eventFilter_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QStyledItemDelegate_new() -> P;
    fn q_QStyledItemDelegate_new_Object(_: P) -> P;
    fn q_QStyledItemDelegate_sizeHint(_: P, _: P, _: P) -> P;
    fn q_QStyledItemDelegate_v_eventFilter(_: P, _: P, _: P) -> i32;
    fn q_QStyledItemDelegate_v_eventFilter_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QStyledItemDelegate_v_initStyleOption(_: P, _: P, _: P);
    fn q_QStyledItemDelegate_v_initStyleOption_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QStyledItemDelegate_v_sizeHint(_: P, _: P, _: P) -> P;
    fn q_QStyledItemDelegate_v_sizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QStyledItemDelegate_v_paint(_: P, _: P, _: P, _: P);
    fn q_QStyledItemDelegate_v_paint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QStyledItemDelegate_v_event(_: P, _: P) -> i32;
    fn q_QStyledItemDelegate_v_event_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QStyleOption_new() -> P;
    fn q_QStyleOption_new_i(_: i64) -> P;
    fn q_QStyleOption_new_StyleOption(_: P) -> P;
    fn q_QStyleOption_new_i_i(_: i64, _: i64) -> P;
    fn q_QStyleOption_delete(_: P);
    fn q_QStyleOptionViewItem_new() -> P;
    fn q_QStyleOptionViewItem_new_StyleOptionViewItem(_: P) -> P;
    fn q_QStyleOptionViewItem_delete(_: P);
    fn q_QSystemTrayIcon_new() -> P;
    fn q_QSystemTrayIcon_show(_: P);
    fn q_QSystemTrayIcon_hide(_: P);
    fn q_QSystemTrayIcon_isVisible(_: P) -> i32;
    fn q_QSystemTrayIcon_icon(_: P) -> P;
    fn q_QSystemTrayIcon_geometry(_: P) -> P;
    fn q_QSystemTrayIcon_new_Object(_: P) -> P;
    fn q_QSystemTrayIcon_new_Icon(_: P) -> P;
    fn q_QSystemTrayIcon_setVisible(_: P, _: i32);
    fn q_QSystemTrayIcon_setToolTip(_: P, _: *const u8, _: usize);
    fn q_QSystemTrayIcon_setIcon(_: P, _: P);
    fn q_QSystemTrayIcon_new_Icon_Object(_: P, _: P) -> P;
    fn q_QSystemTrayIcon_showMessage(_: P, _: *const u8, _: usize, _: *const u8, _: usize);
    fn q_QSystemTrayIcon_showMessage_s_s_MessageIcon(_: P, _: *const u8, _: usize, _: *const u8, _: usize, _: i64);
    fn q_QSystemTrayIcon_showMessage_s_s_Icon(_: P, _: *const u8, _: usize, _: *const u8, _: usize, _: P);
    fn q_QSystemTrayIcon_showMessage_s_s_MessageIcon_i(_: P, _: *const u8, _: usize, _: *const u8, _: usize, _: i64, _: i64);
    fn q_QSystemTrayIcon_showMessage_s_s_Icon_i(_: P, _: *const u8, _: usize, _: *const u8, _: usize, _: P, _: i64);
    fn q_QSystemTrayIcon_on_messageClicked(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QSystemTrayIcon_on_activated(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QTabBar_new() -> P;
    fn q_QTabBar_minimumSizeHint(_: P) -> P;
    fn q_QTabBar_sizeHint(_: P) -> P;
    fn q_QTabBar_count(_: P) -> i64;
    fn q_QTabBar_currentIndex(_: P) -> i64;
    fn q_QTabBar_new_Widget(_: P) -> P;
    fn q_QTabBar_isTabVisible(_: P, _: i64) -> i32;
    fn q_QTabBar_setMovable(_: P, _: i32);
    fn q_QTabBar_setExpanding(_: P, _: i32);
    fn q_QTabBar_setCurrentIndex(_: P, _: i64);
    fn q_QTabBar_setElideMode(_: P, _: i64);
    fn q_QTabBar_setIconSize(_: P, _: P);
    fn q_QTabBar_setDrawBase(_: P, _: i32);
    fn q_QTabBar_tabRect(_: P, _: i64) -> P;
    fn q_QTabBar_tabAt(_: P, _: P) -> i64;
    fn q_QTabBar_tabToolTip(_: P, _: i64) -> P;
    fn q_QTabBar_tabText(_: P, _: i64) -> P;
    fn q_QTabBar_removeTab(_: P, _: i64);
    fn q_QTabBar_addTab(_: P, _: *const u8, _: usize) -> i64;
    fn q_QTabBar_setTabVisible(_: P, _: i64, _: i32);
    fn q_QTabBar_tabButton(_: P, _: i64, _: i64) -> P;
    fn q_QTabBar_moveTab(_: P, _: i64, _: i64);
    fn q_QTabBar_setTabToolTip(_: P, _: i64, _: *const u8, _: usize);
    fn q_QTabBar_setTabIcon(_: P, _: i64, _: P);
    fn q_QTabBar_setTabText(_: P, _: i64, _: *const u8, _: usize);
    fn q_QTabBar_addTab_Icon_s(_: P, _: P, _: *const u8, _: usize) -> i64;
    fn q_QTabBar_setTabButton(_: P, _: i64, _: i64, _: P);
    fn q_QTabBar_on_tabMoved(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QTabBar_on_currentChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QTabBar_v_minimumTabSizeHint(_: P, _: i64) -> P;
    fn q_QTabBar_v_minimumTabSizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTabBar_v_wheelEvent(_: P, _: P);
    fn q_QTabBar_v_wheelEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTabBar_v_mouseDoubleClickEvent(_: P, _: P);
    fn q_QTabBar_v_mouseDoubleClickEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTabBar_v_hideEvent(_: P, _: P);
    fn q_QTabBar_v_hideEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTabBar_v_changeEvent(_: P, _: P);
    fn q_QTabBar_v_changeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTabBar_v_keyPressEvent(_: P, _: P);
    fn q_QTabBar_v_keyPressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTabBar_v_mouseReleaseEvent(_: P, _: P);
    fn q_QTabBar_v_mouseReleaseEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTabBar_v_mouseMoveEvent(_: P, _: P);
    fn q_QTabBar_v_mouseMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTabBar_v_mousePressEvent(_: P, _: P);
    fn q_QTabBar_v_mousePressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTabBar_v_paintEvent(_: P, _: P);
    fn q_QTabBar_v_paintEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTabBar_v_showEvent(_: P, _: P);
    fn q_QTabBar_v_showEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTabBar_v_resizeEvent(_: P, _: P);
    fn q_QTabBar_v_resizeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTabBar_v_event(_: P, _: P) -> i32;
    fn q_QTabBar_v_event_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTabBar_v_tabSizeHint(_: P, _: i64) -> P;
    fn q_QTabBar_v_tabSizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTabBar_v_minimumSizeHint(_: P) -> P;
    fn q_QTabBar_v_minimumSizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTabBar_v_sizeHint(_: P) -> P;
    fn q_QTabBar_v_sizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTabBar_v_dropEvent(_: P, _: P);
    fn q_QTabBar_v_dropEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTabBar_v_dragLeaveEvent(_: P, _: P);
    fn q_QTabBar_v_dragLeaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTabBar_v_dragMoveEvent(_: P, _: P);
    fn q_QTabBar_v_dragMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTabBar_v_dragEnterEvent(_: P, _: P);
    fn q_QTabBar_v_dragEnterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTabBar_v_contextMenuEvent(_: P, _: P);
    fn q_QTabBar_v_contextMenuEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTabBar_v_closeEvent(_: P, _: P);
    fn q_QTabBar_v_closeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTabBar_v_moveEvent(_: P, _: P);
    fn q_QTabBar_v_moveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTabBar_v_leaveEvent(_: P, _: P);
    fn q_QTabBar_v_leaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTabBar_v_enterEvent(_: P, _: P);
    fn q_QTabBar_v_enterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTabBar_v_eventFilter(_: P, _: P, _: P) -> i32;
    fn q_QTabBar_v_eventFilter_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QToolButton_new() -> P;
    fn q_QToolButton_menu(_: P) -> P;
    fn q_QToolButton_minimumSizeHint(_: P) -> P;
    fn q_QToolButton_sizeHint(_: P) -> P;
    fn q_QToolButton_new_Widget(_: P) -> P;
    fn q_QToolButton_setToolButtonStyle(_: P, _: i64);
    fn q_QToolButton_setPopupMode(_: P, _: i64);
    fn q_QToolButton_setMenu(_: P, _: P);
    fn q_QToolButton_on_triggered(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QToolButton_v_mouseReleaseEvent(_: P, _: P);
    fn q_QToolButton_v_mouseReleaseEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QToolButton_v_changeEvent(_: P, _: P);
    fn q_QToolButton_v_changeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QToolButton_v_leaveEvent(_: P, _: P);
    fn q_QToolButton_v_leaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QToolButton_v_enterEvent(_: P, _: P);
    fn q_QToolButton_v_enterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QToolButton_v_paintEvent(_: P, _: P);
    fn q_QToolButton_v_paintEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QToolButton_v_mousePressEvent(_: P, _: P);
    fn q_QToolButton_v_mousePressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QToolButton_v_event(_: P, _: P) -> i32;
    fn q_QToolButton_v_event_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QToolButton_v_minimumSizeHint(_: P) -> P;
    fn q_QToolButton_v_minimumSizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QToolButton_v_sizeHint(_: P) -> P;
    fn q_QToolButton_v_sizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QToolButton_v_mouseMoveEvent(_: P, _: P);
    fn q_QToolButton_v_mouseMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QToolButton_v_keyPressEvent(_: P, _: P);
    fn q_QToolButton_v_keyPressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QToolButton_v_hideEvent(_: P, _: P);
    fn q_QToolButton_v_hideEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QToolButton_v_showEvent(_: P, _: P);
    fn q_QToolButton_v_showEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QToolButton_v_dropEvent(_: P, _: P);
    fn q_QToolButton_v_dropEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QToolButton_v_dragLeaveEvent(_: P, _: P);
    fn q_QToolButton_v_dragLeaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QToolButton_v_dragMoveEvent(_: P, _: P);
    fn q_QToolButton_v_dragMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QToolButton_v_dragEnterEvent(_: P, _: P);
    fn q_QToolButton_v_dragEnterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QToolButton_v_contextMenuEvent(_: P, _: P);
    fn q_QToolButton_v_contextMenuEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QToolButton_v_closeEvent(_: P, _: P);
    fn q_QToolButton_v_closeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QToolButton_v_resizeEvent(_: P, _: P);
    fn q_QToolButton_v_resizeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QToolButton_v_moveEvent(_: P, _: P);
    fn q_QToolButton_v_moveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QToolButton_v_wheelEvent(_: P, _: P);
    fn q_QToolButton_v_wheelEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QToolButton_v_mouseDoubleClickEvent(_: P, _: P);
    fn q_QToolButton_v_mouseDoubleClickEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QToolButton_v_eventFilter(_: P, _: P, _: P) -> i32;
    fn q_QToolButton_v_eventFilter_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QToolTip_text() -> P;
    fn q_QToolTip_isVisible() -> i32;
    fn q_QToolTip_font() -> P;
    fn q_QToolTip_palette() -> P;
    fn q_QToolTip_new(_: P) -> P;
    fn q_QToolTip_setFont(_: P);
    fn q_QToolTip_showText(_: P, _: *const u8, _: usize);
    fn q_QToolTip_showText_Point_s_Widget(_: P, _: *const u8, _: usize, _: P);
    fn q_QToolTip_showText_Point_s_Widget_Rect(_: P, _: *const u8, _: usize, _: P, _: P);
    fn q_QToolTip_showText_Point_s_Widget_Rect_i(_: P, _: *const u8, _: usize, _: P, _: P, _: i64);
    fn q_QToolTip_clone(_: P) -> P;
    fn q_QToolTip_drop(_: P);
    fn q_QTreeView_new() -> P;
    fn q_QTreeView_wordWrap(_: P) -> i32;
    fn q_QTreeView_selectAll(_: P);
    fn q_QTreeView_reset(_: P);
    fn q_QTreeView_header(_: P) -> P;
    fn q_QTreeView_new_Widget(_: P) -> P;
    fn q_QTreeView_setHeaderHidden(_: P, _: i32);
    fn q_QTreeView_setWordWrap(_: P, _: i32);
    fn q_QTreeView_setRootIsDecorated(_: P, _: i32);
    fn q_QTreeView_setIndentation(_: P, _: i64);
    fn q_QTreeView_setHeader(_: P, _: P);
    fn q_QTreeView_dataChanged(_: P, _: P, _: P);
    fn q_QTreeView_setExpanded(_: P, _: P, _: i32);
    fn q_QTreeView_on_collapsed(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QTreeWidgetItem_new() -> P;
    fn q_QTreeWidgetItem_isSelected(_: P) -> i32;
    fn q_QTreeWidgetItem_type(_: P) -> i64;
    fn q_QTreeWidgetItem_childCount(_: P) -> i64;
    fn q_QTreeWidgetItem_parent(_: P) -> P;
    fn q_QTreeWidgetItem_flags(_: P) -> i64;
    fn q_QTreeWidgetItem_new_TreeWidgetItem(_: P) -> P;
    fn q_QTreeWidgetItem_new_TreeWidget(_: P) -> P;
    fn q_QTreeWidgetItem_new_ss(_: *const u8, _: usize) -> P;
    fn q_QTreeWidgetItem_new_i(_: i64) -> P;
    fn q_QTreeWidgetItem_setExpanded(_: P, _: i32);
    fn q_QTreeWidgetItem_setSelected(_: P, _: i32);
    fn q_QTreeWidgetItem_sizeHint(_: P, _: i64) -> P;
    fn q_QTreeWidgetItem_setFlags(_: P, _: i64);
    fn q_QTreeWidgetItem_addChild(_: P, _: P);
    fn q_QTreeWidgetItem_checkState(_: P, _: i64) -> i64;
    fn q_QTreeWidgetItem_font(_: P, _: i64) -> P;
    fn q_QTreeWidgetItem_icon(_: P, _: i64) -> P;
    fn q_QTreeWidgetItem_text(_: P, _: i64) -> P;
    fn q_QTreeWidgetItem_new_TreeWidgetItem_TreeWidgetItem(_: P, _: P) -> P;
    fn q_QTreeWidgetItem_new_TreeWidgetItem_ss(_: P, _: *const u8, _: usize) -> P;
    fn q_QTreeWidgetItem_new_TreeWidgetItem_i(_: P, _: i64) -> P;
    fn q_QTreeWidgetItem_new_TreeWidget_TreeWidgetItem(_: P, _: P) -> P;
    fn q_QTreeWidgetItem_new_TreeWidget_ss(_: P, _: *const u8, _: usize) -> P;
    fn q_QTreeWidgetItem_new_TreeWidget_i(_: P, _: i64) -> P;
    fn q_QTreeWidgetItem_new_ss_i(_: *const u8, _: usize, _: i64) -> P;
    fn q_QTreeWidgetItem_setForeground(_: P, _: i64, _: P);
    fn q_QTreeWidgetItem_setSizeHint(_: P, _: i64, _: P);
    fn q_QTreeWidgetItem_setFont(_: P, _: i64, _: P);
    fn q_QTreeWidgetItem_setToolTip(_: P, _: i64, _: *const u8, _: usize);
    fn q_QTreeWidgetItem_setIcon(_: P, _: i64, _: P);
    fn q_QTreeWidgetItem_setText(_: P, _: i64, _: *const u8, _: usize);
    fn q_QTreeWidgetItem_data(_: P, _: i64, _: i64) -> P;
    fn q_QTreeWidgetItem_setCheckState(_: P, _: i64, _: i64);
    fn q_QTreeWidgetItem_setTextAlignment(_: P, _: i64, _: i64);
    fn q_QTreeWidgetItem_setTextAlignment_i_i(_: P, _: i64, _: i64);
    fn q_QTreeWidgetItem_new_TreeWidgetItem_TreeWidgetItem_i(_: P, _: P, _: i64) -> P;
    fn q_QTreeWidgetItem_new_TreeWidgetItem_ss_i(_: P, _: *const u8, _: usize, _: i64) -> P;
    fn q_QTreeWidgetItem_new_TreeWidget_TreeWidgetItem_i(_: P, _: P, _: i64) -> P;
    fn q_QTreeWidgetItem_new_TreeWidget_ss_i(_: P, _: *const u8, _: usize, _: i64) -> P;
    fn q_QTreeWidgetItem_setData(_: P, _: i64, _: i64, _: *const u8, _: usize);
    fn q_QTreeWidgetItem_delete(_: P);
    fn q_QTreeWidget_new() -> P;
    fn q_QTreeWidget_invisibleRootItem(_: P) -> P;
    fn q_QTreeWidget_clear(_: P);
    fn q_QTreeWidget_currentItem(_: P) -> P;
    fn q_QTreeWidget_new_Widget(_: P) -> P;
    fn q_QTreeWidget_itemAt(_: P, _: P) -> P;
    fn q_QTreeWidget_setCurrentItem(_: P, _: P);
    fn q_QTreeWidget_setHeaderLabels(_: P, _: *const u8, _: usize);
    fn q_QTreeWidget_indexOfTopLevelItem(_: P, _: P) -> i64;
    fn q_QTreeWidget_addTopLevelItem(_: P, _: P);
    fn q_QTreeWidget_itemAt_i_i(_: P, _: i64, _: i64) -> P;
    fn q_QTreeWidget_setCurrentItem_TreeWidgetItem_i(_: P, _: P, _: i64);
    fn q_QTreeWidget_setCurrentItem_TreeWidgetItem_i_SelectionFlag(_: P, _: P, _: i64, _: i64);
    fn q_QTreeWidget_on_currentItemChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QTreeWidget_on_itemCollapsed(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QTreeWidget_on_itemExpanded(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QTreeWidget_on_itemActivated(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QTreeWidget_on_itemDoubleClicked(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QTreeWidget_on_itemClicked(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QTreeWidget_v_dropEvent(_: P, _: P);
    fn q_QTreeWidget_v_dropEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTreeWidget_v_event(_: P, _: P) -> i32;
    fn q_QTreeWidget_v_event_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTreeWidget_v_dragMoveEvent(_: P, _: P);
    fn q_QTreeWidget_v_dragMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTreeWidget_v_keyPressEvent(_: P, _: P);
    fn q_QTreeWidget_v_keyPressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTreeWidget_v_mouseDoubleClickEvent(_: P, _: P);
    fn q_QTreeWidget_v_mouseDoubleClickEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTreeWidget_v_mouseMoveEvent(_: P, _: P);
    fn q_QTreeWidget_v_mouseMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTreeWidget_v_mousePressEvent(_: P, _: P);
    fn q_QTreeWidget_v_mousePressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTreeWidget_v_mouseReleaseEvent(_: P, _: P);
    fn q_QTreeWidget_v_mouseReleaseEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTreeWidget_v_paintEvent(_: P, _: P);
    fn q_QTreeWidget_v_paintEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTreeWidget_v_changeEvent(_: P, _: P);
    fn q_QTreeWidget_v_changeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTreeWidget_v_eventFilter(_: P, _: P, _: P) -> i32;
    fn q_QTreeWidget_v_eventFilter_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTreeWidget_v_resizeEvent(_: P, _: P);
    fn q_QTreeWidget_v_resizeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTreeWidget_v_dragLeaveEvent(_: P, _: P);
    fn q_QTreeWidget_v_dragLeaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTreeWidget_v_dragEnterEvent(_: P, _: P);
    fn q_QTreeWidget_v_dragEnterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTreeWidget_v_contextMenuEvent(_: P, _: P);
    fn q_QTreeWidget_v_contextMenuEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTreeWidget_v_wheelEvent(_: P, _: P);
    fn q_QTreeWidget_v_wheelEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTreeWidget_v_sizeHint(_: P) -> P;
    fn q_QTreeWidget_v_sizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTreeWidget_v_minimumSizeHint(_: P) -> P;
    fn q_QTreeWidget_v_minimumSizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTreeWidget_v_hideEvent(_: P, _: P);
    fn q_QTreeWidget_v_hideEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTreeWidget_v_showEvent(_: P, _: P);
    fn q_QTreeWidget_v_showEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTreeWidget_v_closeEvent(_: P, _: P);
    fn q_QTreeWidget_v_closeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTreeWidget_v_moveEvent(_: P, _: P);
    fn q_QTreeWidget_v_moveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTreeWidget_v_leaveEvent(_: P, _: P);
    fn q_QTreeWidget_v_leaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QTreeWidget_v_enterEvent(_: P, _: P);
    fn q_QTreeWidget_v_enterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWidgetAction_new(_: P) -> P;
    fn q_QWidgetAction_setDefaultWidget(_: P, _: P);
    fn q_QAbstractSocket_waitForBytesWritten(_: P) -> i32;
    fn q_QAbstractSocket_waitForConnected(_: P) -> i32;
    fn q_QAbstractSocket_flush(_: P) -> i32;
    fn q_QAbstractSocket_close(_: P);
    fn q_QAbstractSocket_error(_: P) -> i64;
    fn q_QAbstractSocket_state(_: P) -> i64;
    fn q_QAbstractSocket_abort(_: P);
    fn q_QAbstractSocket_isValid(_: P) -> i32;
    fn q_QAbstractSocket_waitForBytesWritten_i(_: P, _: i64) -> i32;
    fn q_QAbstractSocket_waitForConnected_i(_: P, _: i64) -> i32;
    fn q_QAbstractSocket_new(_: i64, _: P) -> P;
    fn q_QAbstractSocket_connectToHost(_: P, _: *const u8, _: usize, _: i64);
    fn q_QAbstractSocket_connectToHost_s_i_OpenModeFlag(_: P, _: *const u8, _: usize, _: i64, _: i64);
    fn q_QAbstractSocket_connectToHost_s_i_OpenModeFlag_NetworkLayerProtocol(_: P, _: *const u8, _: usize, _: i64, _: i64, _: i64);
    fn q_QAbstractSocket_on_stateChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QAbstractSocket_on_disconnected(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QAbstractSocket_on_connected(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QLocalServer_new() -> P;
    fn q_QLocalServer_nextPendingConnection(_: P) -> P;
    fn q_QLocalServer_errorString(_: P) -> P;
    fn q_QLocalServer_close(_: P);
    fn q_QLocalServer_new_Object(_: P) -> P;
    fn q_QLocalServer_removeServer(_: *const u8, _: usize) -> i32;
    fn q_QLocalServer_listen(_: P, _: *const u8, _: usize) -> i32;
    fn q_QLocalServer_on_newConnection(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QLocalSocket_new() -> P;
    fn q_QLocalSocket_waitForConnected(_: P) -> i32;
    fn q_QLocalSocket_waitForBytesWritten(_: P) -> i32;
    fn q_QLocalSocket_state(_: P) -> i64;
    fn q_QLocalSocket_isValid(_: P) -> i32;
    fn q_QLocalSocket_flush(_: P) -> i32;
    fn q_QLocalSocket_error(_: P) -> i64;
    fn q_QLocalSocket_close(_: P);
    fn q_QLocalSocket_abort(_: P);
    fn q_QLocalSocket_open(_: P) -> i32;
    fn q_QLocalSocket_disconnectFromServer(_: P);
    fn q_QLocalSocket_connectToServer(_: P);
    fn q_QLocalSocket_new_Object(_: P) -> P;
    fn q_QLocalSocket_waitForConnected_i(_: P, _: i64) -> i32;
    fn q_QLocalSocket_waitForBytesWritten_i(_: P, _: i64) -> i32;
    fn q_QLocalSocket_open_OpenModeFlag(_: P, _: i64) -> i32;
    fn q_QLocalSocket_connectToServer_s(_: P, _: *const u8, _: usize);
    fn q_QLocalSocket_connectToServer_OpenModeFlag(_: P, _: i64);
    fn q_QLocalSocket_connectToServer_s_OpenModeFlag(_: P, _: *const u8, _: usize, _: i64);
    fn q_QLocalSocket_on_stateChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QLocalSocket_on_disconnected(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QLocalSocket_on_connected(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QNetworkAccessManager_new() -> P;
    fn q_QNetworkAccessManager_setTransferTimeout(_: P);
    fn q_QNetworkAccessManager_new_Object(_: P) -> P;
    fn q_QNetworkAccessManager_setTransferTimeout_i(_: P, _: i64);
    fn q_QNetworkAccessManager_connectToHost(_: P, _: *const u8, _: usize);
    fn q_QNetworkAccessManager_get(_: P, _: P) -> P;
    fn q_QNetworkAccessManager_head(_: P, _: P) -> P;
    fn q_QNetworkAccessManager_connectToHost_s_i(_: P, _: *const u8, _: usize, _: i64);
    fn q_QNetworkAccessManager_put(_: P, _: P, _: P) -> P;
    fn q_QNetworkAccessManager_put_NetworkRequest_y(_: P, _: P, _: *const u8, _: usize) -> P;
    fn q_QNetworkAccessManager_post(_: P, _: P, _: P) -> P;
    fn q_QNetworkAccessManager_post_NetworkRequest_y(_: P, _: P, _: *const u8, _: usize) -> P;
    fn q_QNetworkAccessManager_get_NetworkRequest_y(_: P, _: P, _: *const u8, _: usize) -> P;
    fn q_QNetworkAccessManager_get_NetworkRequest_IODevice(_: P, _: P, _: P) -> P;
    fn q_QNetworkAccessManager_on_finished(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QNetworkReply_url(_: P) -> P;
    fn q_QNetworkReply_error(_: P) -> i64;
    fn q_QNetworkReply_request(_: P) -> P;
    fn q_QNetworkReply_close(_: P);
    fn q_QNetworkReply_abort(_: P);
    fn q_QNetworkReply_attribute(_: P, _: i64) -> P;
    fn q_QNetworkReply_header(_: P, _: i64) -> P;
    fn q_QNetworkReply_on_finished(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QNetworkReply_on_metaDataChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QNetworkRequest_new() -> P;
    fn q_QNetworkRequest_setTransferTimeout(_: P);
    fn q_QNetworkRequest_url(_: P) -> P;
    fn q_QNetworkRequest_new_Url(_: P) -> P;
    fn q_QNetworkRequest_new_NetworkRequest(_: P) -> P;
    fn q_QNetworkRequest_setTransferTimeout_i(_: P, _: i64);
    fn q_QNetworkRequest_swap(_: P, _: P);
    fn q_QNetworkRequest_attribute(_: P, _: i64) -> P;
    fn q_QNetworkRequest_header(_: P, _: i64) -> P;
    fn q_QNetworkRequest_setUrl(_: P, _: P);
    fn q_QNetworkRequest_setAttribute(_: P, _: i64, _: *const u8, _: usize);
    fn q_QNetworkRequest_attribute_Attribute_v(_: P, _: i64, _: *const u8, _: usize) -> P;
    fn q_QNetworkRequest_setRawHeader(_: P, _: *const u8, _: usize, _: *const u8, _: usize);
    fn q_QNetworkRequest_setHeader(_: P, _: i64, _: *const u8, _: usize);
    fn q_QNetworkRequest_clone(_: P) -> P;
    fn q_QNetworkRequest_drop(_: P);
    fn q_QTcpSocket_new() -> P;
    fn q_QTcpSocket_new_Object(_: P) -> P;
    fn q_QSvgRenderer_new() -> P;
    fn q_QSvgRenderer_isValid(_: P) -> i32;
    fn q_QSvgRenderer_new_Object(_: P) -> P;
    fn q_QSvgRenderer_new_s(_: *const u8, _: usize) -> P;
    fn q_QSvgRenderer_new_y(_: *const u8, _: usize) -> P;
    fn q_QSvgRenderer_render(_: P, _: P);
    fn q_QSvgRenderer_load(_: P, _: *const u8, _: usize) -> i32;
    fn q_QSvgRenderer_load_y(_: P, _: *const u8, _: usize) -> i32;
    fn q_QSvgRenderer_new_s_Object(_: *const u8, _: usize, _: P) -> P;
    fn q_QSvgRenderer_new_y_Object(_: *const u8, _: usize, _: P) -> P;
    fn q_QSvgRenderer_render_Painter_RectF(_: P, _: P, _: P);
    fn q_QSvgRenderer_render_Painter_s(_: P, _: P, _: *const u8, _: usize);
    fn q_QSvgRenderer_render_Painter_s_RectF(_: P, _: P, _: *const u8, _: usize, _: P);
    fn q_QAudioOutput_new() -> P;
    fn q_QAudioOutput_new_Object(_: P) -> P;
    fn q_QAudioOutput_setVolume(_: P, _: f64);
    fn q_QMediaMetaData_new() -> P;
    fn q_QMediaMetaData_new_MediaMetaData(_: P) -> P;
    fn q_QMediaMetaData_stringValue(_: P, _: i64) -> P;
    fn q_QMediaMetaData_value(_: P, _: i64) -> P;
    fn q_QMediaMetaData_insert(_: P, _: i64, _: *const u8, _: usize);
    fn q_QMediaMetaData_clone(_: P) -> P;
    fn q_QMediaMetaData_drop(_: P);
    fn q_QMediaPlayer_new() -> P;
    fn q_QMediaPlayer_stop(_: P);
    fn q_QMediaPlayer_pause(_: P);
    fn q_QMediaPlayer_play(_: P);
    fn q_QMediaPlayer_metaData(_: P) -> P;
    fn q_QMediaPlayer_errorString(_: P) -> P;
    fn q_QMediaPlayer_error(_: P) -> i64;
    fn q_QMediaPlayer_position(_: P) -> i64;
    fn q_QMediaPlayer_playbackState(_: P) -> i64;
    fn q_QMediaPlayer_new_Object(_: P) -> P;
    fn q_QMediaPlayer_setSource(_: P, _: P);
    fn q_QMediaPlayer_setPosition(_: P, _: i64);
    fn q_QMediaPlayer_setAudioOutput(_: P, _: P);
    fn q_QMediaPlayer_on_metaDataChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QMediaPlayer_on_positionChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QMediaPlayer_on_durationChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QMediaPlayer_on_mediaStatusChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QMediaPlayer_on_playbackStateChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QSoundEffect_new() -> P;
    fn q_QSoundEffect_stop(_: P);
    fn q_QSoundEffect_play(_: P);
    fn q_QSoundEffect_status(_: P) -> i64;
    fn q_QSoundEffect_new_Object(_: P) -> P;
    fn q_QSoundEffect_setVolume(_: P, _: f64);
    fn q_QSoundEffect_setSource(_: P, _: P);
    fn q_QAbstractPrintDialog_new(_: P) -> P;
    fn q_QAbstractPrintDialog_new_Printer_Widget(_: P, _: P) -> P;
    fn q_QPrintDialog_new() -> P;
    fn q_QPrintDialog_open(_: P);
    fn q_QPrintDialog_exec(_: P) -> i64;
    fn q_QPrintDialog_new_Printer(_: P) -> P;
    fn q_QPrintDialog_new_Widget(_: P) -> P;
    fn q_QPrintDialog_setVisible(_: P, _: i32);
    fn q_QPrintDialog_done(_: P, _: i64);
    fn q_QPrintDialog_new_Printer_Widget(_: P, _: P) -> P;
    fn q_QPrinter_new() -> P;
    fn q_QPrinter_abort(_: P) -> i32;
    fn q_QPrinter_isValid(_: P) -> i32;
    fn q_QPrinter_new_PrinterMode(_: i64) -> P;
    fn q_QPrinter_delete(_: P);
    fn q_QWebEngineCertificateError_new() -> P;
    fn q_QWebEngineCertificateError_type(_: P) -> i64;
    fn q_QWebEngineCertificateError_url(_: P) -> P;
    fn q_QWebEngineCertificateError_new_WebEngineCertificateError(_: P) -> P;
    fn q_QWebEngineCertificateError_clone(_: P) -> P;
    fn q_QWebEngineCertificateError_drop(_: P);
    fn q_QWebEngineCookieStore_deleteAllCookies(_: P);
    fn q_QWebEngineDesktopMediaRequest_cancel(_: P);
    fn q_QWebEngineDesktopMediaRequest_selectWindow(_: P, _: P);
    fn q_QWebEngineDesktopMediaRequest_selectScreen(_: P, _: P);
    fn q_QWebEngineDesktopMediaRequest_delete(_: P);
    fn q_QWebEngineDownloadRequest_downloadFileName(_: P) -> P;
    fn q_QWebEngineDownloadRequest_downloadDirectory(_: P) -> P;
    fn q_QWebEngineDownloadRequest_page(_: P) -> P;
    fn q_QWebEngineDownloadRequest_isSavePageDownload(_: P) -> i32;
    fn q_QWebEngineDownloadRequest_pause(_: P);
    fn q_QWebEngineDownloadRequest_cancel(_: P);
    fn q_QWebEngineDownloadRequest_accept(_: P);
    fn q_QWebEngineDownloadRequest_url(_: P) -> P;
    fn q_QWebEngineDownloadRequest_receivedBytes(_: P) -> i64;
    fn q_QWebEngineDownloadRequest_totalBytes(_: P) -> i64;
    fn q_QWebEngineDownloadRequest_state(_: P) -> i64;
    fn q_QWebEngineDownloadRequest_id(_: P) -> i64;
    fn q_QWebEngineDownloadRequest_setDownloadFileName(_: P, _: *const u8, _: usize);
    fn q_QWebEngineDownloadRequest_setDownloadDirectory(_: P, _: *const u8, _: usize);
    fn q_QWebEngineDownloadRequest_on_receivedBytesChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QWebEngineDownloadRequest_on_stateChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QWebEngineFindTextResult_new() -> P;
    fn q_QWebEngineFindTextResult_activeMatch(_: P) -> i64;
    fn q_QWebEngineFindTextResult_numberOfMatches(_: P) -> i64;
    fn q_QWebEngineFindTextResult_new_WebEngineFindTextResult(_: P) -> P;
    fn q_QWebEngineFindTextResult_clone(_: P) -> P;
    fn q_QWebEngineFindTextResult_drop(_: P);
    fn q_QWebEngineFrame_url(_: P) -> P;
    fn q_QWebEngineFrame_name(_: P) -> P;
    fn q_QWebEngineFrame_isValid(_: P) -> i32;
    fn q_QWebEngineFrame_printToPdf(_: P, _: *const u8, _: usize);
    fn q_QWebEngineFrame_printToPdf_cb(_: P, _: P, _: Cb, _: Dr);
    fn q_QWebEngineFrame_runJavaScript(_: P, _: *const u8, _: usize);
    fn q_QWebEngineFrame_runJavaScript_s_i(_: P, _: *const u8, _: usize, _: i64);
    fn q_QWebEngineFrame_runJavaScript_s_cb(_: P, _: *const u8, _: usize, _: P, _: Cb, _: Dr);
    fn q_QWebEngineFrame_runJavaScript_s_i_cb(_: P, _: *const u8, _: usize, _: i64, _: P, _: Cb, _: Dr);
    fn q_QWebEngineFrame_clone(_: P) -> P;
    fn q_QWebEngineFrame_drop(_: P);
    fn q_QWebEngineFullScreenRequest_new() -> P;
    fn q_QWebEngineFullScreenRequest_origin(_: P) -> P;
    fn q_QWebEngineFullScreenRequest_toggleOn(_: P) -> i32;
    fn q_QWebEngineFullScreenRequest_accept(_: P);
    fn q_QWebEngineFullScreenRequest_reject(_: P);
    fn q_QWebEngineFullScreenRequest_new_WebEngineFullScreenRequest(_: P) -> P;
    fn q_QWebEngineFullScreenRequest_clone(_: P) -> P;
    fn q_QWebEngineFullScreenRequest_drop(_: P);
    fn q_QWebEngineHistoryItem_isValid(_: P) -> i32;
    fn q_QWebEngineHistoryItem_title(_: P) -> P;
    fn q_QWebEngineHistoryItem_url(_: P) -> P;
    fn q_QWebEngineHistoryItem_new(_: P) -> P;
    fn q_QWebEngineHistoryItem_swap(_: P, _: P);
    fn q_QWebEngineHistoryItem_clone(_: P) -> P;
    fn q_QWebEngineHistoryItem_drop(_: P);
    fn q_QWebEngineHistory_count(_: P) -> i64;
    fn q_QWebEngineHistory_currentItem(_: P) -> P;
    fn q_QWebEngineHistory_back(_: P);
    fn q_QWebEngineHistory_canGoForward(_: P) -> i32;
    fn q_QWebEngineHistory_canGoBack(_: P) -> i32;
    fn q_QWebEngineHistory_items(_: P) -> P;
    fn q_QWebEngineHistory_clear(_: P);
    fn q_QWebEngineHistory_itemAt(_: P, _: i64) -> P;
    fn q_QWebEngineHttpRequest_new() -> P;
    fn q_QWebEngineHttpRequest_url(_: P) -> P;
    fn q_QWebEngineHttpRequest_new_Url(_: P) -> P;
    fn q_QWebEngineHttpRequest_new_WebEngineHttpRequest(_: P) -> P;
    fn q_QWebEngineHttpRequest_header(_: P, _: *const u8, _: usize) -> P;
    fn q_QWebEngineHttpRequest_setPostData(_: P, _: *const u8, _: usize);
    fn q_QWebEngineHttpRequest_setUrl(_: P, _: P);
    fn q_QWebEngineHttpRequest_swap(_: P, _: P);
    fn q_QWebEngineHttpRequest_new_Url_Method(_: P, _: i64) -> P;
    fn q_QWebEngineHttpRequest_setHeader(_: P, _: *const u8, _: usize, _: *const u8, _: usize);
    fn q_QWebEngineHttpRequest_clone(_: P) -> P;
    fn q_QWebEngineHttpRequest_drop(_: P);
    fn q_QWebEngineLoadingInfo_new() -> P;
    fn q_QWebEngineLoadingInfo_isDownload(_: P) -> i32;
    fn q_QWebEngineLoadingInfo_errorCode(_: P) -> i64;
    fn q_QWebEngineLoadingInfo_errorDomain(_: P) -> i64;
    fn q_QWebEngineLoadingInfo_errorString(_: P) -> P;
    fn q_QWebEngineLoadingInfo_status(_: P) -> i64;
    fn q_QWebEngineLoadingInfo_isErrorPage(_: P) -> i32;
    fn q_QWebEngineLoadingInfo_url(_: P) -> P;
    fn q_QWebEngineLoadingInfo_new_WebEngineLoadingInfo(_: P) -> P;
    fn q_QWebEngineLoadingInfo_clone(_: P) -> P;
    fn q_QWebEngineLoadingInfo_drop(_: P);
    fn q_QWebEngineNotification_close(_: P);
    fn q_QWebEngineNotification_click(_: P);
    fn q_QWebEngineNotification_show(_: P);
    fn q_QWebEngineNotification_message(_: P) -> P;
    fn q_QWebEngineNotification_title(_: P) -> P;
    fn q_QWebEngineNotification_icon(_: P) -> P;
    fn q_QWebEngineNotification_origin(_: P) -> P;
    fn q_QWebEnginePage_new() -> P;
    fn q_QWebEnginePage_renderProcessPid(_: P) -> i64;
    fn q_QWebEnginePage_isVisible(_: P) -> i32;
    fn q_QWebEnginePage_recentlyAudible(_: P) -> i32;
    fn q_QWebEnginePage_isAudioMuted(_: P) -> i32;
    fn q_QWebEnginePage_icon(_: P) -> P;
    fn q_QWebEnginePage_scripts(_: P) -> P;
    fn q_QWebEnginePage_profile(_: P) -> P;
    fn q_QWebEnginePage_settings(_: P) -> P;
    fn q_QWebEnginePage_zoomFactor(_: P) -> f64;
    fn q_QWebEnginePage_url(_: P) -> P;
    fn q_QWebEnginePage_title(_: P) -> P;
    fn q_QWebEnginePage_selectedText(_: P) -> P;
    fn q_QWebEnginePage_history(_: P) -> P;
    fn q_QWebEnginePage_new_WebEngineProfile(_: P) -> P;
    fn q_QWebEnginePage_new_Object(_: P) -> P;
    fn q_QWebEnginePage_printToPdf(_: P, _: *const u8, _: usize);
    fn q_QWebEnginePage_printToPdf_cb(_: P, _: P, _: Cb, _: Dr);
    fn q_QWebEnginePage_runJavaScript(_: P, _: *const u8, _: usize);
    fn q_QWebEnginePage_toPlainText(_: P, _: P, _: Cb, _: Dr);
    fn q_QWebEnginePage_setVisible(_: P, _: i32);
    fn q_QWebEnginePage_setLifecycleState(_: P, _: i64);
    fn q_QWebEnginePage_setDevToolsPage(_: P, _: P);
    fn q_QWebEnginePage_save(_: P, _: *const u8, _: usize);
    fn q_QWebEnginePage_replaceMisspelledWord(_: P, _: *const u8, _: usize);
    fn q_QWebEnginePage_setAudioMuted(_: P, _: i32);
    fn q_QWebEnginePage_setBackgroundColor(_: P, _: P);
    fn q_QWebEnginePage_setZoomFactor(_: P, _: f64);
    fn q_QWebEnginePage_setUrl(_: P, _: P);
    fn q_QWebEnginePage_setHtml(_: P, _: *const u8, _: usize);
    fn q_QWebEnginePage_load(_: P, _: P);
    fn q_QWebEnginePage_load_WebEngineHttpRequest(_: P, _: P);
    fn q_QWebEnginePage_triggerAction(_: P, _: i64);
    fn q_QWebEnginePage_new_WebEngineProfile_Object(_: P, _: P) -> P;
    fn q_QWebEnginePage_runJavaScript_s_i(_: P, _: *const u8, _: usize, _: i64);
    fn q_QWebEnginePage_runJavaScript_s_cb(_: P, _: *const u8, _: usize, _: P, _: Cb, _: Dr);
    fn q_QWebEnginePage_save_s_SavePageFormat(_: P, _: *const u8, _: usize, _: i64);
    fn q_QWebEnginePage_setHtml_s_Url(_: P, _: *const u8, _: usize, _: P);
    fn q_QWebEnginePage_triggerAction_WebAction_b(_: P, _: i64, _: i32);
    fn q_QWebEnginePage_runJavaScript_s_i_cb(_: P, _: *const u8, _: usize, _: i64, _: P, _: Cb, _: Dr);
    fn q_QWebEnginePage_on_permissionRequested(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QWebEnginePage_on_desktopMediaRequested(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QWebEnginePage_on_loadingChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QWebEnginePage_on_pdfPrintingFinished(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QWebEnginePage_on_recentlyAudibleChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QWebEnginePage_on_iconChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QWebEnginePage_on_fullScreenRequested(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QWebEnginePage_on_urlChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QWebEnginePage_on_titleChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QWebEnginePage_on_windowCloseRequested(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QWebEnginePage_on_loadFinished(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QWebEnginePage_on_loadStarted(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QWebEnginePage_v_acceptNavigationRequest(_: P, _: P, _: i64, _: i32) -> i32;
    fn q_QWebEnginePage_v_acceptNavigationRequest_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWebEnginePage_v_javaScriptConsoleMessage(_: P, _: i64, _: *const u8, _: usize, _: i64, _: *const u8, _: usize);
    fn q_QWebEnginePage_v_javaScriptConsoleMessage_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWebEnginePage_v_createWindow(_: P, _: i64) -> P;
    fn q_QWebEnginePage_v_createWindow_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWebEnginePage_v_event(_: P, _: P) -> i32;
    fn q_QWebEnginePage_v_event_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWebEnginePage_v_eventFilter(_: P, _: P, _: P) -> i32;
    fn q_QWebEnginePage_v_eventFilter_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWebEnginePermission_new() -> P;
    fn q_QWebEnginePermission_reset(_: P);
    fn q_QWebEnginePermission_deny(_: P);
    fn q_QWebEnginePermission_grant(_: P);
    fn q_QWebEnginePermission_isValid(_: P) -> i32;
    fn q_QWebEnginePermission_state(_: P) -> i64;
    fn q_QWebEnginePermission_permissionType(_: P) -> i64;
    fn q_QWebEnginePermission_origin(_: P) -> P;
    fn q_QWebEnginePermission_new_WebEnginePermission(_: P) -> P;
    fn q_QWebEnginePermission_swap(_: P, _: P);
    fn q_QWebEnginePermission_clone(_: P) -> P;
    fn q_QWebEnginePermission_drop(_: P);
    fn q_QWebEngineProfile_new() -> P;
    fn q_QWebEngineProfile_listAllPermissions(_: P) -> P;
    fn q_QWebEngineProfile_clearHttpCache(_: P);
    fn q_QWebEngineProfile_cookieStore(_: P) -> P;
    fn q_QWebEngineProfile_scripts(_: P) -> P;
    fn q_QWebEngineProfile_settings(_: P) -> P;
    fn q_QWebEngineProfile_clearAllVisitedLinks(_: P);
    fn q_QWebEngineProfile_httpUserAgent(_: P) -> P;
    fn q_QWebEngineProfile_isOffTheRecord(_: P) -> i32;
    fn q_QWebEngineProfile_new_Object(_: P) -> P;
    fn q_QWebEngineProfile_new_s(_: *const u8, _: usize) -> P;
    fn q_QWebEngineProfile_setPersistentPermissionsPolicy(_: P, _: i64);
    fn q_QWebEngineProfile_setSpellCheckEnabled(_: P, _: i32);
    fn q_QWebEngineProfile_setSpellCheckLanguages(_: P, _: *const u8, _: usize);
    fn q_QWebEngineProfile_setHttpCacheMaximumSize(_: P, _: i64);
    fn q_QWebEngineProfile_setPersistentCookiesPolicy(_: P, _: i64);
    fn q_QWebEngineProfile_setHttpUserAgent(_: P, _: *const u8, _: usize);
    fn q_QWebEngineProfile_setCachePath(_: P, _: *const u8, _: usize);
    fn q_QWebEngineProfile_setPersistentStoragePath(_: P, _: *const u8, _: usize);
    fn q_QWebEngineProfile_new_s_Object(_: *const u8, _: usize, _: P) -> P;
    fn q_QWebEngineProfile_on_downloadRequested(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QWebEngineScript_new() -> P;
    fn q_QWebEngineScript_name(_: P) -> P;
    fn q_QWebEngineScript_new_WebEngineScript(_: P) -> P;
    fn q_QWebEngineScript_swap(_: P, _: P);
    fn q_QWebEngineScript_setRunsOnSubFrames(_: P, _: i32);
    fn q_QWebEngineScript_setWorldId(_: P, _: i64);
    fn q_QWebEngineScript_setInjectionPoint(_: P, _: i64);
    fn q_QWebEngineScript_setSourceCode(_: P, _: *const u8, _: usize);
    fn q_QWebEngineScript_setName(_: P, _: *const u8, _: usize);
    fn q_QWebEngineScript_clone(_: P) -> P;
    fn q_QWebEngineScript_drop(_: P);
    fn q_QWebEngineScriptCollection_clear(_: P);
    fn q_QWebEngineScriptCollection_count(_: P) -> i64;
    fn q_QWebEngineScriptCollection_isEmpty(_: P) -> i32;
    fn q_QWebEngineScriptCollection_find(_: P, _: *const u8, _: usize) -> P;
    fn q_QWebEngineScriptCollection_remove(_: P, _: P) -> i32;
    fn q_QWebEngineScriptCollection_insert(_: P, _: P);
    fn q_QWebEngineScriptCollection_contains(_: P, _: P) -> i32;
    fn q_QWebEngineScriptCollection_delete(_: P);
    fn q_QWebEngineSettings_testAttribute(_: P, _: i64) -> i32;
    fn q_QWebEngineSettings_setAttribute(_: P, _: i64, _: i32);
    fn q_QWebEngineSettings_delete(_: P);
    fn q_QWebEngineUrlRequestInfo_isDownload(_: P) -> i32;
    fn q_QWebEngineUrlRequestInfo_requestUrl(_: P) -> P;
    fn q_QWebEngineUrlRequestInfo_setHttpHeader(_: P, _: *const u8, _: usize, _: *const u8, _: usize);
    fn q_QWebEngineView_new() -> P;
    fn q_QWebEngineView_reload(_: P);
    fn q_QWebEngineView_back(_: P);
    fn q_QWebEngineView_stop(_: P);
    fn q_QWebEngineView_icon(_: P) -> P;
    fn q_QWebEngineView_settings(_: P) -> P;
    fn q_QWebEngineView_sizeHint(_: P) -> P;
    fn q_QWebEngineView_zoomFactor(_: P) -> f64;
    fn q_QWebEngineView_selectedText(_: P) -> P;
    fn q_QWebEngineView_url(_: P) -> P;
    fn q_QWebEngineView_title(_: P) -> P;
    fn q_QWebEngineView_history(_: P) -> P;
    fn q_QWebEngineView_page(_: P) -> P;
    fn q_QWebEngineView_new_WebEnginePage(_: P) -> P;
    fn q_QWebEngineView_new_WebEngineProfile(_: P) -> P;
    fn q_QWebEngineView_new_Widget(_: P) -> P;
    fn q_QWebEngineView_print(_: P, _: P);
    fn q_QWebEngineView_printToPdf(_: P, _: *const u8, _: usize);
    fn q_QWebEngineView_printToPdf_cb(_: P, _: P, _: Cb, _: Dr);
    fn q_QWebEngineView_forPage(_: P) -> P;
    fn q_QWebEngineView_setZoomFactor(_: P, _: f64);
    fn q_QWebEngineView_setUrl(_: P, _: P);
    fn q_QWebEngineView_setHtml(_: P, _: *const u8, _: usize);
    fn q_QWebEngineView_load(_: P, _: P);
    fn q_QWebEngineView_load_WebEngineHttpRequest(_: P, _: P);
    fn q_QWebEngineView_setPage(_: P, _: P);
    fn q_QWebEngineView_new_WebEnginePage_Widget(_: P, _: P) -> P;
    fn q_QWebEngineView_new_WebEngineProfile_Widget(_: P, _: P) -> P;
    fn q_QWebEngineView_setHtml_s_Url(_: P, _: *const u8, _: usize, _: P);
    fn q_QWebEngineView_on_printFinished(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QWebEngineView_on_pdfPrintingFinished(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QWebEngineView_on_renderProcessTerminated(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QWebEngineView_on_iconChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QWebEngineView_on_urlChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QWebEngineView_on_titleChanged(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QWebEngineView_on_loadFinished(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QWebEngineView_on_loadStarted(_: P, _: P, _: P, _: Cb, _: Dr);
    fn q_QWebEngineView_v_closeEvent(_: P, _: P);
    fn q_QWebEngineView_v_closeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWebEngineView_v_dropEvent(_: P, _: P);
    fn q_QWebEngineView_v_dropEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWebEngineView_v_dragMoveEvent(_: P, _: P);
    fn q_QWebEngineView_v_dragMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWebEngineView_v_dragLeaveEvent(_: P, _: P);
    fn q_QWebEngineView_v_dragLeaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWebEngineView_v_dragEnterEvent(_: P, _: P);
    fn q_QWebEngineView_v_dragEnterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWebEngineView_v_hideEvent(_: P, _: P);
    fn q_QWebEngineView_v_hideEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWebEngineView_v_showEvent(_: P, _: P);
    fn q_QWebEngineView_v_showEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWebEngineView_v_event(_: P, _: P) -> i32;
    fn q_QWebEngineView_v_event_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWebEngineView_v_contextMenuEvent(_: P, _: P);
    fn q_QWebEngineView_v_contextMenuEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWebEngineView_v_createWindow(_: P, _: i64) -> P;
    fn q_QWebEngineView_v_createWindow_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWebEngineView_v_sizeHint(_: P) -> P;
    fn q_QWebEngineView_v_sizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWebEngineView_v_changeEvent(_: P, _: P);
    fn q_QWebEngineView_v_changeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWebEngineView_v_resizeEvent(_: P, _: P);
    fn q_QWebEngineView_v_resizeEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWebEngineView_v_moveEvent(_: P, _: P);
    fn q_QWebEngineView_v_moveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWebEngineView_v_paintEvent(_: P, _: P);
    fn q_QWebEngineView_v_paintEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWebEngineView_v_leaveEvent(_: P, _: P);
    fn q_QWebEngineView_v_leaveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWebEngineView_v_enterEvent(_: P, _: P);
    fn q_QWebEngineView_v_enterEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWebEngineView_v_keyPressEvent(_: P, _: P);
    fn q_QWebEngineView_v_keyPressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWebEngineView_v_wheelEvent(_: P, _: P);
    fn q_QWebEngineView_v_wheelEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWebEngineView_v_mouseMoveEvent(_: P, _: P);
    fn q_QWebEngineView_v_mouseMoveEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWebEngineView_v_mouseDoubleClickEvent(_: P, _: P);
    fn q_QWebEngineView_v_mouseDoubleClickEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWebEngineView_v_mouseReleaseEvent(_: P, _: P);
    fn q_QWebEngineView_v_mouseReleaseEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWebEngineView_v_mousePressEvent(_: P, _: P);
    fn q_QWebEngineView_v_mousePressEvent_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWebEngineView_v_minimumSizeHint(_: P) -> P;
    fn q_QWebEngineView_v_minimumSizeHint_set(_: P, _: P, _: Cr, _: Dr);
    fn q_QWebEngineView_v_eventFilter(_: P, _: P, _: P) -> i32;
    fn q_QWebEngineView_v_eventFilter_set(_: P, _: P, _: Cr, _: Dr);
}
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QObject(pub P);
impl Ptr<QObject> for QObject { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QObject { fn p(&self) -> P { self.0 } }
impl Default for QObject { fn default() -> Self { QObject(null_mut()) } }

impl QObject {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QObject { QObject(null_mut()) }
    pub fn new() -> QObject { QObject(unsafe { q_QObject_new() }) }
    pub fn disconnect(&self) { if !alive(self.0) { return (); } unsafe { q_QObject_disconnect(self.0); } }
    pub fn deleteLater(&self) { if !alive(self.0) { return (); } unsafe { q_QObject_deleteLater(self.0); } }
    pub fn parent(&self) -> QObject { if !alive(self.0) { return QObject(null_mut()); } QObject(unsafe { q_QObject_parent(self.0) }) }
    pub fn objectName(&self) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QObject_objectName(self.0) }) }
    pub fn new_Object(a0: impl Ptr<QObject>) -> QObject { QObject(unsafe { q_QObject_new_Object(a0.p()) }) }
    pub fn property(&self, a0: &str) -> Json { if !alive(self.0) { return Json::Null; } parse_json(&take_str(unsafe { q_QObject_property(self.0, a0.as_ptr(), a0.len()) })) }
    pub fn removeEventFilter(&self, a0: impl Ptr<QObject>) { if !alive(self.0) { return (); } unsafe { q_QObject_removeEventFilter(self.0, a0.p()); } }
    pub fn installEventFilter(&self, a0: impl Ptr<QObject>) { if !alive(self.0) { return (); } unsafe { q_QObject_installEventFilter(self.0, a0.p()); } }
    pub fn setParent(&self, a0: impl Ptr<QObject>) { if !alive(self.0) { return (); } unsafe { q_QObject_setParent(self.0, a0.p()); } }
    pub fn blockSignals(&self, a0: bool) -> bool { if !alive(self.0) { return false; } unsafe { q_QObject_blockSignals(self.0, a0 as i32) != 0 } }
    pub fn setObjectName(&self, a0: &[u8]) { if !alive(self.0) { return (); } unsafe { q_QObject_setObjectName(self.0, a0.as_ptr(), a0.len()); } }
    pub fn setProperty(&self, a0: &str, a1: &Json) -> bool { if !alive(self.0) { return false; } let a1 = a1.to_string(); unsafe { q_QObject_setProperty(self.0, a0.as_ptr(), a0.len(), a1.as_ptr(), a1.len()) != 0 } }
    pub fn on_destroyed(&self, f: impl Fn(QObject) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(QObject(a[0] as P)) }); unsafe { q_QObject_on_destroyed(self.0, null_mut(), d, c, r) } }
    /// Przesłonięcie `eventFilter` (jak metoda w podklasie w Pythonie).
    pub fn set_eventFilter(&self, f: impl Fn(QObject, QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QObject(a[0] as P), QEvent(a[1] as P)); r as u64 }); unsafe { q_QObject_v_eventFilter_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().eventFilter(…)`.
    pub fn base_eventFilter(&self, a0: impl Ptr<QObject>, a1: impl Ptr<QEvent>) -> bool { unsafe { q_QObject_v_eventFilter(self.0, a0.p(), a1.p()) != 0 } }
    /// Przesłonięcie `event` (jak metoda w podklasie w Pythonie).
    pub fn set_event(&self, f: impl Fn(QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); r as u64 }); unsafe { q_QObject_v_event_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().event(…)`.
    pub fn base_event(&self, a0: impl Ptr<QEvent>) -> bool { unsafe { q_QObject_v_event(self.0, a0.p()) != 0 } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QAbstractAnimation(pub P);
impl Ptr<QAbstractAnimation> for QAbstractAnimation { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractAnimation> for &QAbstractAnimation { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QAbstractAnimation { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QAbstractAnimation { fn p(&self) -> P { self.0 } }
impl Default for QAbstractAnimation { fn default() -> Self { QAbstractAnimation(null_mut()) } }

impl std::ops::Deref for QAbstractAnimation { type Target = QObject; fn deref(&self) -> &QObject { unsafe { &*(self as *const QAbstractAnimation as *const QObject) } } }

impl QAbstractAnimation {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QAbstractAnimation { QAbstractAnimation(null_mut()) }
    pub fn stop(&self) { if !alive(self.0) { return (); } unsafe { q_QAbstractAnimation_stop(self.0); } }
    pub fn pause(&self) { if !alive(self.0) { return (); } unsafe { q_QAbstractAnimation_pause(self.0); } }
    pub fn start(&self) { if !alive(self.0) { return (); } unsafe { q_QAbstractAnimation_start(self.0); } }
    pub fn state(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QAbstractAnimation_state(self.0) } }
    pub fn start_DeletionPolicy(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QAbstractAnimation_start_DeletionPolicy(self.0, a0); } }
    pub fn on_stateChanged(&self, f: impl Fn(i64, i64) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(a[0] as i64, a[1] as i64) }); unsafe { q_QAbstractAnimation_on_stateChanged(self.0, null_mut(), d, c, r) } }
    pub fn on_finished(&self, f: impl Fn() + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f() }); unsafe { q_QAbstractAnimation_on_finished(self.0, null_mut(), d, c, r) } }
}

pub struct QModelIndex(pub P);
impl Clone for QModelIndex { fn clone(&self) -> Self { if self.0.is_null() { return QModelIndex(null_mut()); } QModelIndex(unsafe { q_QModelIndex_clone(self.0) }) } }
impl Drop for QModelIndex { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QModelIndex_drop(self.0) } } } }
impl QModelIndex { fn lend(self) -> QModelIndex { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QModelIndex> for &QModelIndex { fn p(&self) -> P { self.0 } }

impl QModelIndex {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QModelIndex { QModelIndex(null_mut()) }
    pub fn new() -> QModelIndex { QModelIndex(unsafe { q_QModelIndex_new() }) }
    pub fn parent(&self) -> QModelIndex { if self.0.is_null() { return QModelIndex(null_mut()); } QModelIndex(unsafe { q_QModelIndex_parent(self.0) }) }
    pub fn isValid(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QModelIndex_isValid(self.0) != 0 } }
    pub fn model(&self) -> QAbstractItemModel { if self.0.is_null() { return QAbstractItemModel(null_mut()); } QAbstractItemModel(unsafe { q_QModelIndex_model(self.0) }) }
    pub fn flags(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QModelIndex_flags(self.0) } }
    pub fn data(&self) -> Json { if self.0.is_null() { return Json::Null; } parse_json(&take_str(unsafe { q_QModelIndex_data(self.0) })) }
    pub fn row(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QModelIndex_row(self.0) } }
    pub fn new_ModelIndex(a0: &QModelIndex) -> QModelIndex { QModelIndex(unsafe { q_QModelIndex_new_ModelIndex(a0.0) }) }
    pub fn data_i(&self, a0: i64) -> Json { if self.0.is_null() { return Json::Null; } parse_json(&take_str(unsafe { q_QModelIndex_data_i(self.0, a0) })) }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QAbstractItemModel(pub P);
impl Ptr<QAbstractItemModel> for QAbstractItemModel { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractItemModel> for &QAbstractItemModel { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QAbstractItemModel { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QAbstractItemModel { fn p(&self) -> P { self.0 } }
impl Default for QAbstractItemModel { fn default() -> Self { QAbstractItemModel(null_mut()) } }

impl std::ops::Deref for QAbstractItemModel { type Target = QObject; fn deref(&self) -> &QObject { unsafe { &*(self as *const QAbstractItemModel as *const QObject) } } }

impl QAbstractItemModel {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QAbstractItemModel { QAbstractItemModel(null_mut()) }
    pub fn submit(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QAbstractItemModel_submit(self.0) != 0 } }
    pub fn rowCount(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QAbstractItemModel_rowCount(self.0) } }
    pub fn parent(&self) -> QObject { if !alive(self.0) { return QObject(null_mut()); } QObject(unsafe { q_QAbstractItemModel_parent(self.0) }) }
    pub fn sort(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QAbstractItemModel_sort(self.0, a0); } }
    pub fn flags(&self, a0: &QModelIndex) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QAbstractItemModel_flags(self.0, a0.0) } }
    pub fn data(&self, a0: &QModelIndex) -> Json { if !alive(self.0) { return Json::Null; } parse_json(&take_str(unsafe { q_QAbstractItemModel_data(self.0, a0.0) })) }
    pub fn rowCount_ModelIndex(&self, a0: &QModelIndex) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QAbstractItemModel_rowCount_ModelIndex(self.0, a0.0) } }
    pub fn parent_ModelIndex(&self, a0: &QModelIndex) -> QModelIndex { if !alive(self.0) { return QModelIndex(null_mut()); } QModelIndex(unsafe { q_QAbstractItemModel_parent_ModelIndex(self.0, a0.0) }) }
    pub fn sort_i_SortOrder(&self, a0: i64, a1: i64) { if !alive(self.0) { return (); } unsafe { q_QAbstractItemModel_sort_i_SortOrder(self.0, a0, a1); } }
    pub fn setData(&self, a0: &QModelIndex, a1: &Json) -> bool { if !alive(self.0) { return false; } let a1 = a1.to_string(); unsafe { q_QAbstractItemModel_setData(self.0, a0.0, a1.as_ptr(), a1.len()) != 0 } }
    pub fn data_ModelIndex_i(&self, a0: &QModelIndex, a1: i64) -> Json { if !alive(self.0) { return Json::Null; } parse_json(&take_str(unsafe { q_QAbstractItemModel_data_ModelIndex_i(self.0, a0.0, a1) })) }
    pub fn index(&self, a0: i64, a1: i64) -> QModelIndex { if !alive(self.0) { return QModelIndex(null_mut()); } QModelIndex(unsafe { q_QAbstractItemModel_index(self.0, a0, a1) }) }
    pub fn match_(&self, a0: &QModelIndex, a1: i64, a2: &Json) -> Vec<QModelIndex> { if !alive(self.0) { return Vec::new(); } let a2 = a2.to_string(); take_list(unsafe { q_QAbstractItemModel_match(self.0, a0.0, a1, a2.as_ptr(), a2.len()) }).into_iter().map(QModelIndex).collect() }
    pub fn setData_ModelIndex_v_i(&self, a0: &QModelIndex, a1: &Json, a2: i64) -> bool { if !alive(self.0) { return false; } let a1 = a1.to_string(); unsafe { q_QAbstractItemModel_setData_ModelIndex_v_i(self.0, a0.0, a1.as_ptr(), a1.len(), a2) != 0 } }
    pub fn index_i_i_ModelIndex(&self, a0: i64, a1: i64, a2: &QModelIndex) -> QModelIndex { if !alive(self.0) { return QModelIndex(null_mut()); } QModelIndex(unsafe { q_QAbstractItemModel_index_i_i_ModelIndex(self.0, a0, a1, a2.0) }) }
    pub fn match_ModelIndex_i_v_i(&self, a0: &QModelIndex, a1: i64, a2: &Json, a3: i64) -> Vec<QModelIndex> { if !alive(self.0) { return Vec::new(); } let a2 = a2.to_string(); take_list(unsafe { q_QAbstractItemModel_match_ModelIndex_i_v_i(self.0, a0.0, a1, a2.as_ptr(), a2.len(), a3) }).into_iter().map(QModelIndex).collect() }
    pub fn match_ModelIndex_i_v_i_MatchFlag(&self, a0: &QModelIndex, a1: i64, a2: &Json, a3: i64, a4: i64) -> Vec<QModelIndex> { if !alive(self.0) { return Vec::new(); } let a2 = a2.to_string(); take_list(unsafe { q_QAbstractItemModel_match_ModelIndex_i_v_i_MatchFlag(self.0, a0.0, a1, a2.as_ptr(), a2.len(), a3, a4) }).into_iter().map(QModelIndex).collect() }
    pub fn on_rowsMoved(&self, f: impl Fn(QModelIndex, i64, i64, QModelIndex, i64) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(QModelIndex(a[0] as P).lend(), a[1] as i64, a[2] as i64, QModelIndex(a[3] as P).lend(), a[4] as i64) }); unsafe { q_QAbstractItemModel_on_rowsMoved(self.0, null_mut(), d, c, r) } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QIODevice(pub P);
impl Ptr<QIODevice> for QIODevice { fn p(&self) -> P { self.0 } }
impl Ptr<QIODevice> for &QIODevice { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QIODevice { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QIODevice { fn p(&self) -> P { self.0 } }
impl Default for QIODevice { fn default() -> Self { QIODevice(null_mut()) } }

impl std::ops::Deref for QIODevice { type Target = QObject; fn deref(&self) -> &QObject { unsafe { &*(self as *const QIODevice as *const QObject) } } }

impl QIODevice {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QIODevice { QIODevice(null_mut()) }
    pub fn errorString(&self) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QIODevice_errorString(self.0) }) }
    pub fn readAll(&self) -> Vec<u8> { if !alive(self.0) { return Vec::new(); } take_bytes(unsafe { q_QIODevice_readAll(self.0) }) }
    pub fn reset(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QIODevice_reset(self.0) != 0 } }
    pub fn size(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QIODevice_size(self.0) } }
    pub fn pos(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QIODevice_pos(self.0) } }
    pub fn close(&self) { if !alive(self.0) { return (); } unsafe { q_QIODevice_close(self.0); } }
    pub fn waitForBytesWritten(&self, a0: i64) -> bool { if !alive(self.0) { return false; } unsafe { q_QIODevice_waitForBytesWritten(self.0, a0) != 0 } }
    pub fn skip(&self, a0: i64) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QIODevice_skip(self.0, a0) } }
    pub fn peek(&self, a0: i64) -> Vec<u8> { if !alive(self.0) { return Vec::new(); } take_bytes(unsafe { q_QIODevice_peek(self.0, a0) }) }
    pub fn read(&self, a0: i64) -> Vec<u8> { if !alive(self.0) { return Vec::new(); } take_bytes(unsafe { q_QIODevice_read(self.0, a0) }) }
    pub fn open(&self, a0: i64) -> bool { if !alive(self.0) { return false; } unsafe { q_QIODevice_open(self.0, a0) != 0 } }
    pub fn on_readyRead(&self, f: impl Fn() + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f() }); unsafe { q_QIODevice_on_readyRead(self.0, null_mut(), d, c, r) } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QBuffer(pub P);
impl Ptr<QBuffer> for QBuffer { fn p(&self) -> P { self.0 } }
impl Ptr<QBuffer> for &QBuffer { fn p(&self) -> P { self.0 } }
impl Ptr<QIODevice> for QBuffer { fn p(&self) -> P { self.0 } }
impl Ptr<QIODevice> for &QBuffer { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QBuffer { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QBuffer { fn p(&self) -> P { self.0 } }
impl Default for QBuffer { fn default() -> Self { QBuffer(null_mut()) } }

impl std::ops::Deref for QBuffer { type Target = QIODevice; fn deref(&self) -> &QIODevice { unsafe { &*(self as *const QBuffer as *const QIODevice) } } }

impl QBuffer {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QBuffer { QBuffer(null_mut()) }
    pub fn new() -> QBuffer { QBuffer(unsafe { q_QBuffer_new() }) }
    pub fn pos(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QBuffer_pos(self.0) } }
    pub fn size(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QBuffer_size(self.0) } }
    pub fn close(&self) { if !alive(self.0) { return (); } unsafe { q_QBuffer_close(self.0); } }
    pub fn data(&self) -> Vec<u8> { if !alive(self.0) { return Vec::new(); } take_bytes(unsafe { q_QBuffer_data(self.0) }) }
    pub fn new_Object(a0: impl Ptr<QObject>) -> QBuffer { QBuffer(unsafe { q_QBuffer_new_Object(a0.p()) }) }
    pub fn open(&self, a0: i64) -> bool { if !alive(self.0) { return false; } unsafe { q_QBuffer_open(self.0, a0) != 0 } }
    pub fn setData(&self, a0: &[u8]) { if !alive(self.0) { return (); } unsafe { q_QBuffer_setData(self.0, a0.as_ptr(), a0.len()); } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QCoreApplication(pub P);
impl Ptr<QCoreApplication> for QCoreApplication { fn p(&self) -> P { self.0 } }
impl Ptr<QCoreApplication> for &QCoreApplication { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QCoreApplication { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QCoreApplication { fn p(&self) -> P { self.0 } }
impl Default for QCoreApplication { fn default() -> Self { QCoreApplication(null_mut()) } }

impl std::ops::Deref for QCoreApplication { type Target = QObject; fn deref(&self) -> &QObject { unsafe { &*(self as *const QCoreApplication as *const QObject) } } }

impl QCoreApplication {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QCoreApplication { QCoreApplication(null_mut()) }
    pub fn exit() { unsafe { q_QCoreApplication_exit(); } }
    pub fn quit() { unsafe { q_QCoreApplication_quit(); } }
    pub fn closingDown() -> bool { unsafe { q_QCoreApplication_closingDown() != 0 } }
    pub fn processEvents() { unsafe { q_QCoreApplication_processEvents(); } }
    pub fn exec() -> i64 { unsafe { q_QCoreApplication_exec() } }
    pub fn instance() -> QCoreApplication { QCoreApplication(unsafe { q_QCoreApplication_instance() }) }
    pub fn exit_i(a0: i64) { unsafe { q_QCoreApplication_exit_i(a0); } }
    pub fn testAttribute(a0: i64) -> bool { unsafe { q_QCoreApplication_testAttribute(a0) != 0 } }
    pub fn setAttribute(a0: i64) { unsafe { q_QCoreApplication_setAttribute(a0); } }
    pub fn processEvents_ProcessEventsFlag(a0: i64) { unsafe { q_QCoreApplication_processEvents_ProcessEventsFlag(a0); } }
    pub fn setApplicationName(a0: &str) { unsafe { q_QCoreApplication_setApplicationName(a0.as_ptr(), a0.len()); } }
    pub fn setAttribute_ApplicationAttribute_b(a0: i64, a1: bool) { unsafe { q_QCoreApplication_setAttribute_ApplicationAttribute_b(a0, a1 as i32); } }
    pub fn translate(a0: &str, a1: &str) -> String { take_str(unsafe { q_QCoreApplication_translate(a0.as_ptr(), a0.len(), a1.as_ptr(), a1.len()) }) }
    pub fn notify(&self, a0: impl Ptr<QObject>, a1: impl Ptr<QEvent>) -> bool { if !alive(self.0) { return false; } unsafe { q_QCoreApplication_notify(self.0, a0.p(), a1.p()) != 0 } }
    pub fn postEvent(a0: impl Ptr<QObject>, a1: impl Ptr<QEvent>) { unsafe { q_QCoreApplication_postEvent(a0.p(), a1.p()); } }
    pub fn processEvents_ProcessEventsFlag_i(a0: i64, a1: i64) { unsafe { q_QCoreApplication_processEvents_ProcessEventsFlag_i(a0, a1); } }
    pub fn translate_s_s_s(a0: &str, a1: &str, a2: &str) -> String { take_str(unsafe { q_QCoreApplication_translate_s_s_s(a0.as_ptr(), a0.len(), a1.as_ptr(), a1.len(), a2.as_ptr(), a2.len()) }) }
    pub fn postEvent_Object_Event_i(a0: impl Ptr<QObject>, a1: impl Ptr<QEvent>, a2: i64) { unsafe { q_QCoreApplication_postEvent_Object_Event_i(a0.p(), a1.p(), a2); } }
    pub fn translate_s_s_s_i(a0: &str, a1: &str, a2: &str, a3: i64) -> String { take_str(unsafe { q_QCoreApplication_translate_s_s_s_i(a0.as_ptr(), a0.len(), a1.as_ptr(), a1.len(), a2.as_ptr(), a2.len(), a3) }) }
    pub fn on_aboutToQuit(&self, f: impl Fn() + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f() }); unsafe { q_QCoreApplication_on_aboutToQuit(self.0, null_mut(), d, c, r) } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QEvent(pub P);
impl Ptr<QEvent> for QEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEvent> for &QEvent { fn p(&self) -> P { self.0 } }
impl Default for QEvent { fn default() -> Self { QEvent(null_mut()) } }

impl QEvent {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QEvent { QEvent(null_mut()) }
    pub fn ignore(&self) { if self.0.is_null() { return (); } unsafe { q_QEvent_ignore(self.0); } }
    pub fn accept(&self) { if self.0.is_null() { return (); } unsafe { q_QEvent_accept(self.0); } }
    pub fn type_(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QEvent_type(self.0) } }
    pub fn new(a0: i64) -> QEvent { QEvent(unsafe { q_QEvent_new(a0) }) }
    pub fn delete(self) { if !self.0.is_null() { unsafe { q_QEvent_delete(self.0) } } }
}

pub struct QDateTime(pub P);
impl Clone for QDateTime { fn clone(&self) -> Self { if self.0.is_null() { return QDateTime(null_mut()); } QDateTime(unsafe { q_QDateTime_clone(self.0) }) } }
impl Drop for QDateTime { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QDateTime_drop(self.0) } } } }
impl QDateTime { fn lend(self) -> QDateTime { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QDateTime> for &QDateTime { fn p(&self) -> P { self.0 } }

impl QDateTime {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QDateTime { QDateTime(null_mut()) }
    pub fn new() -> QDateTime { QDateTime(unsafe { q_QDateTime_new() }) }
    pub fn currentDateTime() -> QDateTime { QDateTime(unsafe { q_QDateTime_currentDateTime() }) }
    pub fn toString(&self) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QDateTime_toString(self.0) }) }
    pub fn isValid(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QDateTime_isValid(self.0) != 0 } }
    pub fn isNull(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QDateTime_isNull(self.0) != 0 } }
    pub fn new_DateTime(a0: &QDateTime) -> QDateTime { QDateTime(unsafe { q_QDateTime_new_DateTime(a0.0) }) }
    pub fn toTimeZone(&self, a0: &QTimeZone) -> QDateTime { if self.0.is_null() { return QDateTime(null_mut()); } QDateTime(unsafe { q_QDateTime_toTimeZone(self.0, a0.0) }) }
    pub fn swap(&self, a0: &QDateTime) { if self.0.is_null() { return (); } unsafe { q_QDateTime_swap(self.0, a0.0); } }
    pub fn fromString(a0: &str) -> QDateTime { QDateTime(unsafe { q_QDateTime_fromString(a0.as_ptr(), a0.len()) }) }
    pub fn currentDateTime_TimeZone(a0: &QTimeZone) -> QDateTime { QDateTime(unsafe { q_QDateTime_currentDateTime_TimeZone(a0.0) }) }
    pub fn secsTo(&self, a0: &QDateTime) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QDateTime_secsTo(self.0, a0.0) } }
    pub fn addDays(&self, a0: i64) -> QDateTime { if self.0.is_null() { return QDateTime(null_mut()); } QDateTime(unsafe { q_QDateTime_addDays(self.0, a0) }) }
    pub fn toString_s(&self, a0: &str) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QDateTime_toString_s(self.0, a0.as_ptr(), a0.len()) }) }
    pub fn toString_DateFormat(&self, a0: i64) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QDateTime_toString_DateFormat(self.0, a0) }) }
    pub fn fromString_s_DateFormat(a0: &str, a1: i64) -> QDateTime { QDateTime(unsafe { q_QDateTime_fromString_s_DateFormat(a0.as_ptr(), a0.len(), a1) }) }
    pub fn fromString_s_s(a0: &str, a1: &str) -> QDateTime { QDateTime(unsafe { q_QDateTime_fromString_s_s(a0.as_ptr(), a0.len(), a1.as_ptr(), a1.len()) }) }
    pub fn fromString_s_s_i(a0: &str, a1: &str, a2: i64) -> QDateTime { QDateTime(unsafe { q_QDateTime_fromString_s_s_i(a0.as_ptr(), a0.len(), a1.as_ptr(), a1.len(), a2) }) }
}

pub struct QEasingCurve(pub P);
impl Clone for QEasingCurve { fn clone(&self) -> Self { if self.0.is_null() { return QEasingCurve(null_mut()); } QEasingCurve(unsafe { q_QEasingCurve_clone(self.0) }) } }
impl Drop for QEasingCurve { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QEasingCurve_drop(self.0) } } } }
impl QEasingCurve { fn lend(self) -> QEasingCurve { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QEasingCurve> for &QEasingCurve { fn p(&self) -> P { self.0 } }

impl QEasingCurve {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QEasingCurve { QEasingCurve(null_mut()) }
    pub fn new() -> QEasingCurve { QEasingCurve(unsafe { q_QEasingCurve_new() }) }
    pub fn type_(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QEasingCurve_type(self.0) } }
    pub fn new_Type(a0: i64) -> QEasingCurve { QEasingCurve(unsafe { q_QEasingCurve_new_Type(a0) }) }
    pub fn new_EasingCurve(a0: &QEasingCurve) -> QEasingCurve { QEasingCurve(unsafe { q_QEasingCurve_new_EasingCurve(a0.0) }) }
    pub fn swap(&self, a0: &QEasingCurve) { if self.0.is_null() { return (); } unsafe { q_QEasingCurve_swap(self.0, a0.0); } }
    pub fn valueForProgress(&self, a0: f64) -> f64 { if self.0.is_null() { return 0.0; } unsafe { q_QEasingCurve_valueForProgress(self.0, a0) } }
}

pub struct QElapsedTimer(pub P);
impl Clone for QElapsedTimer { fn clone(&self) -> Self { if self.0.is_null() { return QElapsedTimer(null_mut()); } QElapsedTimer(unsafe { q_QElapsedTimer_clone(self.0) }) } }
impl Drop for QElapsedTimer { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QElapsedTimer_drop(self.0) } } } }
impl QElapsedTimer { fn lend(self) -> QElapsedTimer { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QElapsedTimer> for &QElapsedTimer { fn p(&self) -> P { self.0 } }

impl QElapsedTimer {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QElapsedTimer { QElapsedTimer(null_mut()) }
    pub fn new() -> QElapsedTimer { QElapsedTimer(unsafe { q_QElapsedTimer_new() }) }
    pub fn nsecsElapsed(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QElapsedTimer_nsecsElapsed(self.0) } }
    pub fn elapsed(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QElapsedTimer_elapsed(self.0) } }
    pub fn isValid(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QElapsedTimer_isValid(self.0) != 0 } }
    pub fn start(&self) { if self.0.is_null() { return (); } unsafe { q_QElapsedTimer_start(self.0); } }
    pub fn new_ElapsedTimer(a0: &QElapsedTimer) -> QElapsedTimer { QElapsedTimer(unsafe { q_QElapsedTimer_new_ElapsedTimer(a0.0) }) }
    pub fn secsTo(&self, a0: &QElapsedTimer) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QElapsedTimer_secsTo(self.0, a0.0) } }
}

pub struct QFileInfo(pub P);
impl Clone for QFileInfo { fn clone(&self) -> Self { if self.0.is_null() { return QFileInfo(null_mut()); } QFileInfo(unsafe { q_QFileInfo_clone(self.0) }) } }
impl Drop for QFileInfo { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QFileInfo_drop(self.0) } } } }
impl QFileInfo { fn lend(self) -> QFileInfo { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QFileInfo> for &QFileInfo { fn p(&self) -> P { self.0 } }

impl QFileInfo {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QFileInfo { QFileInfo(null_mut()) }
    pub fn new() -> QFileInfo { QFileInfo(unsafe { q_QFileInfo_new() }) }
    pub fn stat(&self) { if self.0.is_null() { return (); } unsafe { q_QFileInfo_stat(self.0); } }
    pub fn size(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QFileInfo_size(self.0) } }
    pub fn group(&self) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QFileInfo_group(self.0) }) }
    pub fn owner(&self) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QFileInfo_owner(self.0) }) }
    pub fn path(&self) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QFileInfo_path(self.0) }) }
    pub fn suffix(&self) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QFileInfo_suffix(self.0) }) }
    pub fn refresh(&self) { if self.0.is_null() { return (); } unsafe { q_QFileInfo_refresh(self.0); } }
    pub fn exists(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QFileInfo_exists(self.0) != 0 } }
    pub fn new_s(a0: &str) -> QFileInfo { QFileInfo(unsafe { q_QFileInfo_new_s(a0.as_ptr(), a0.len()) }) }
    pub fn new_FileInfo(a0: &QFileInfo) -> QFileInfo { QFileInfo(unsafe { q_QFileInfo_new_FileInfo(a0.0) }) }
    pub fn swap(&self, a0: &QFileInfo) { if self.0.is_null() { return (); } unsafe { q_QFileInfo_swap(self.0, a0.0); } }
    pub fn exists_s(a0: &str) -> bool { unsafe { q_QFileInfo_exists_s(a0.as_ptr(), a0.len()) != 0 } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QFileSystemWatcher(pub P);
impl Ptr<QFileSystemWatcher> for QFileSystemWatcher { fn p(&self) -> P { self.0 } }
impl Ptr<QFileSystemWatcher> for &QFileSystemWatcher { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QFileSystemWatcher { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QFileSystemWatcher { fn p(&self) -> P { self.0 } }
impl Default for QFileSystemWatcher { fn default() -> Self { QFileSystemWatcher(null_mut()) } }

impl std::ops::Deref for QFileSystemWatcher { type Target = QObject; fn deref(&self) -> &QObject { unsafe { &*(self as *const QFileSystemWatcher as *const QObject) } } }

impl QFileSystemWatcher {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QFileSystemWatcher { QFileSystemWatcher(null_mut()) }
    pub fn new() -> QFileSystemWatcher { QFileSystemWatcher(unsafe { q_QFileSystemWatcher_new() }) }
    pub fn files(&self) -> Vec<String> { if !alive(self.0) { return Vec::new(); } split0(take_str(unsafe { q_QFileSystemWatcher_files(self.0) })) }
    pub fn directories(&self) -> Vec<String> { if !alive(self.0) { return Vec::new(); } split0(take_str(unsafe { q_QFileSystemWatcher_directories(self.0) })) }
    pub fn new_Object(a0: impl Ptr<QObject>) -> QFileSystemWatcher { QFileSystemWatcher(unsafe { q_QFileSystemWatcher_new_Object(a0.p()) }) }
    pub fn new_ss(a0: &[&str]) -> QFileSystemWatcher { let a0 = a0.join("\0"); QFileSystemWatcher(unsafe { q_QFileSystemWatcher_new_ss(a0.as_ptr(), a0.len()) }) }
    pub fn addPath(&self, a0: &str) -> bool { if !alive(self.0) { return false; } unsafe { q_QFileSystemWatcher_addPath(self.0, a0.as_ptr(), a0.len()) != 0 } }
    pub fn new_ss_Object(a0: &[&str], a1: impl Ptr<QObject>) -> QFileSystemWatcher { let a0 = a0.join("\0"); QFileSystemWatcher(unsafe { q_QFileSystemWatcher_new_ss_Object(a0.as_ptr(), a0.len(), a1.p()) }) }
    pub fn on_directoryChanged(&self, f: impl Fn(String) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(peek_str(a[0] as P)) }); unsafe { q_QFileSystemWatcher_on_directoryChanged(self.0, null_mut(), d, c, r) } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QItemSelectionModel(pub P);
impl Ptr<QItemSelectionModel> for QItemSelectionModel { fn p(&self) -> P { self.0 } }
impl Ptr<QItemSelectionModel> for &QItemSelectionModel { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QItemSelectionModel { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QItemSelectionModel { fn p(&self) -> P { self.0 } }
impl Default for QItemSelectionModel { fn default() -> Self { QItemSelectionModel(null_mut()) } }

impl std::ops::Deref for QItemSelectionModel { type Target = QObject; fn deref(&self) -> &QObject { unsafe { &*(self as *const QItemSelectionModel as *const QObject) } } }

impl QItemSelectionModel {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QItemSelectionModel { QItemSelectionModel(null_mut()) }
    pub fn new() -> QItemSelectionModel { QItemSelectionModel(unsafe { q_QItemSelectionModel_new() }) }
    pub fn reset(&self) { if !alive(self.0) { return (); } unsafe { q_QItemSelectionModel_reset(self.0); } }
    pub fn clearSelection(&self) { if !alive(self.0) { return (); } unsafe { q_QItemSelectionModel_clearSelection(self.0); } }
    pub fn clear(&self) { if !alive(self.0) { return (); } unsafe { q_QItemSelectionModel_clear(self.0); } }
    pub fn model(&self) -> QAbstractItemModel { if !alive(self.0) { return QAbstractItemModel(null_mut()); } QAbstractItemModel(unsafe { q_QItemSelectionModel_model(self.0) }) }
    pub fn currentIndex(&self) -> QModelIndex { if !alive(self.0) { return QModelIndex(null_mut()); } QModelIndex(unsafe { q_QItemSelectionModel_currentIndex(self.0) }) }
    pub fn new_AbstractItemModel(a0: impl Ptr<QAbstractItemModel>) -> QItemSelectionModel { QItemSelectionModel(unsafe { q_QItemSelectionModel_new_AbstractItemModel(a0.p()) }) }
    pub fn isSelected(&self, a0: &QModelIndex) -> bool { if !alive(self.0) { return false; } unsafe { q_QItemSelectionModel_isSelected(self.0, a0.0) != 0 } }
    pub fn new_AbstractItemModel_Object(a0: impl Ptr<QAbstractItemModel>, a1: impl Ptr<QObject>) -> QItemSelectionModel { QItemSelectionModel(unsafe { q_QItemSelectionModel_new_AbstractItemModel_Object(a0.p(), a1.p()) }) }
    pub fn setCurrentIndex(&self, a0: &QModelIndex, a1: i64) { if !alive(self.0) { return (); } unsafe { q_QItemSelectionModel_setCurrentIndex(self.0, a0.0, a1); } }
    pub fn select(&self, a0: &QModelIndex, a1: i64) { if !alive(self.0) { return (); } unsafe { q_QItemSelectionModel_select(self.0, a0.0, a1); } }
    pub fn on_currentRowChanged(&self, f: impl Fn(QModelIndex, QModelIndex) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(QModelIndex(a[0] as P).lend(), QModelIndex(a[1] as P).lend()) }); unsafe { q_QItemSelectionModel_on_currentRowChanged(self.0, null_mut(), d, c, r) } }
    pub fn on_currentChanged(&self, f: impl Fn(QModelIndex, QModelIndex) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(QModelIndex(a[0] as P).lend(), QModelIndex(a[1] as P).lend()) }); unsafe { q_QItemSelectionModel_on_currentChanged(self.0, null_mut(), d, c, r) } }
}

pub struct QLibraryInfo(pub P);
impl Clone for QLibraryInfo { fn clone(&self) -> Self { if self.0.is_null() { return QLibraryInfo(null_mut()); } QLibraryInfo(unsafe { q_QLibraryInfo_clone(self.0) }) } }
impl Drop for QLibraryInfo { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QLibraryInfo_drop(self.0) } } } }
impl QLibraryInfo { fn lend(self) -> QLibraryInfo { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QLibraryInfo> for &QLibraryInfo { fn p(&self) -> P { self.0 } }

impl QLibraryInfo {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QLibraryInfo { QLibraryInfo(null_mut()) }
    pub fn new(a0: &QLibraryInfo) -> QLibraryInfo { QLibraryInfo(unsafe { q_QLibraryInfo_new(a0.0) }) }
    pub fn path(a0: i64) -> String { take_str(unsafe { q_QLibraryInfo_path(a0) }) }
}

pub struct QLocale(pub P);
impl Clone for QLocale { fn clone(&self) -> Self { if self.0.is_null() { return QLocale(null_mut()); } QLocale(unsafe { q_QLocale_clone(self.0) }) } }
impl Drop for QLocale { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QLocale_drop(self.0) } } } }
impl QLocale { fn lend(self) -> QLocale { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QLocale> for &QLocale { fn p(&self) -> P { self.0 } }

impl QLocale {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QLocale { QLocale(null_mut()) }
    pub fn new() -> QLocale { QLocale(unsafe { q_QLocale_new() }) }
    pub fn percent(&self) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QLocale_percent(self.0) }) }
    pub fn name(&self) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QLocale_name(self.0) }) }
    pub fn new_s(a0: &str) -> QLocale { QLocale(unsafe { q_QLocale_new_s(a0.as_ptr(), a0.len()) }) }
    pub fn new_Language(a0: i64) -> QLocale { QLocale(unsafe { q_QLocale_new_Language(a0) }) }
    pub fn new_Locale(a0: &QLocale) -> QLocale { QLocale(unsafe { q_QLocale_new_Locale(a0.0) }) }
    pub fn swap(&self, a0: &QLocale) { if self.0.is_null() { return (); } unsafe { q_QLocale_swap(self.0, a0.0); } }
    pub fn name_TagSeparator(&self, a0: i64) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QLocale_name_TagSeparator(self.0, a0) }) }
    pub fn new_Language_Country(a0: i64, a1: i64) -> QLocale { QLocale(unsafe { q_QLocale_new_Language_Country(a0, a1) }) }
    pub fn new_Language_Script_Country(a0: i64, a1: i64, a2: i64) -> QLocale { QLocale(unsafe { q_QLocale_new_Language_Script_Country(a0, a1, a2) }) }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QLockFile(pub P);
impl Ptr<QLockFile> for QLockFile { fn p(&self) -> P { self.0 } }
impl Ptr<QLockFile> for &QLockFile { fn p(&self) -> P { self.0 } }
impl Default for QLockFile { fn default() -> Self { QLockFile(null_mut()) } }

impl QLockFile {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QLockFile { QLockFile(null_mut()) }
    pub fn error(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QLockFile_error(self.0) } }
    pub fn unlock(&self) { if self.0.is_null() { return (); } unsafe { q_QLockFile_unlock(self.0); } }
    pub fn tryLock(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QLockFile_tryLock(self.0) != 0 } }
    pub fn new(a0: &str) -> QLockFile { QLockFile(unsafe { q_QLockFile_new(a0.as_ptr(), a0.len()) }) }
    pub fn setStaleLockTime(&self, a0: i64) { if self.0.is_null() { return (); } unsafe { q_QLockFile_setStaleLockTime(self.0, a0); } }
    pub fn tryLock_i(&self, a0: i64) -> bool { if self.0.is_null() { return false; } unsafe { q_QLockFile_tryLock_i(self.0, a0) != 0 } }
    pub fn delete(self) { if !self.0.is_null() { unsafe { q_QLockFile_delete(self.0) } } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QMimeData(pub P);
impl Ptr<QMimeData> for QMimeData { fn p(&self) -> P { self.0 } }
impl Ptr<QMimeData> for &QMimeData { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QMimeData { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QMimeData { fn p(&self) -> P { self.0 } }
impl Default for QMimeData { fn default() -> Self { QMimeData(null_mut()) } }

impl std::ops::Deref for QMimeData { type Target = QObject; fn deref(&self) -> &QObject { unsafe { &*(self as *const QMimeData as *const QObject) } } }

impl QMimeData {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QMimeData { QMimeData(null_mut()) }
    pub fn new() -> QMimeData { QMimeData(unsafe { q_QMimeData_new() }) }
    pub fn clear(&self) { if !alive(self.0) { return (); } unsafe { q_QMimeData_clear(self.0); } }
    pub fn text(&self) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QMimeData_text(self.0) }) }
    pub fn hasFormat(&self, a0: &str) -> bool { if !alive(self.0) { return false; } unsafe { q_QMimeData_hasFormat(self.0, a0.as_ptr(), a0.len()) != 0 } }
    pub fn data(&self, a0: &str) -> Vec<u8> { if !alive(self.0) { return Vec::new(); } take_bytes(unsafe { q_QMimeData_data(self.0, a0.as_ptr(), a0.len()) }) }
    pub fn setHtml(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QMimeData_setHtml(self.0, a0.as_ptr(), a0.len()); } }
    pub fn setText(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QMimeData_setText(self.0, a0.as_ptr(), a0.len()); } }
    pub fn setData(&self, a0: &str, a1: &[u8]) { if !alive(self.0) { return (); } unsafe { q_QMimeData_setData(self.0, a0.as_ptr(), a0.len(), a1.as_ptr(), a1.len()); } }
}

pub struct QPoint(pub P);
impl Clone for QPoint { fn clone(&self) -> Self { if self.0.is_null() { return QPoint(null_mut()); } QPoint(unsafe { q_QPoint_clone(self.0) }) } }
impl Drop for QPoint { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QPoint_drop(self.0) } } } }
impl QPoint { fn lend(self) -> QPoint { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QPoint> for &QPoint { fn p(&self) -> P { self.0 } }

impl QPoint {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QPoint { QPoint(null_mut()) }
    pub fn new() -> QPoint { QPoint(unsafe { q_QPoint_new() }) }
    pub fn y(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QPoint_y(self.0) } }
    pub fn x(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QPoint_x(self.0) } }
    pub fn isNull(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QPoint_isNull(self.0) != 0 } }
    pub fn manhattanLength(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QPoint_manhattanLength(self.0) } }
    pub fn new_Point(a0: &QPoint) -> QPoint { QPoint(unsafe { q_QPoint_new_Point(a0.0) }) }
    pub fn new_i_i(a0: i64, a1: i64) -> QPoint { QPoint(unsafe { q_QPoint_new_i_i(a0, a1) }) }
}

pub struct QPointF(pub P);
impl Clone for QPointF { fn clone(&self) -> Self { if self.0.is_null() { return QPointF(null_mut()); } QPointF(unsafe { q_QPointF_clone(self.0) }) } }
impl Drop for QPointF { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QPointF_drop(self.0) } } } }
impl QPointF { fn lend(self) -> QPointF { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QPointF> for &QPointF { fn p(&self) -> P { self.0 } }

impl QPointF {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QPointF { QPointF(null_mut()) }
    pub fn new() -> QPointF { QPointF(unsafe { q_QPointF_new() }) }
    pub fn manhattanLength(&self) -> f64 { if self.0.is_null() { return 0.0; } unsafe { q_QPointF_manhattanLength(self.0) } }
    pub fn toPoint(&self) -> QPoint { if self.0.is_null() { return QPoint(null_mut()); } QPoint(unsafe { q_QPointF_toPoint(self.0) }) }
    pub fn y(&self) -> f64 { if self.0.is_null() { return 0.0; } unsafe { q_QPointF_y(self.0) } }
    pub fn x(&self) -> f64 { if self.0.is_null() { return 0.0; } unsafe { q_QPointF_x(self.0) } }
    pub fn isNull(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QPointF_isNull(self.0) != 0 } }
    pub fn new_Point(a0: &QPoint) -> QPointF { QPointF(unsafe { q_QPointF_new_Point(a0.0) }) }
    pub fn new_PointF(a0: &QPointF) -> QPointF { QPointF(unsafe { q_QPointF_new_PointF(a0.0) }) }
    pub fn new_f_f(a0: f64, a1: f64) -> QPointF { QPointF(unsafe { q_QPointF_new_f_f(a0, a1) }) }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QProcess(pub P);
impl Ptr<QProcess> for QProcess { fn p(&self) -> P { self.0 } }
impl Ptr<QProcess> for &QProcess { fn p(&self) -> P { self.0 } }
impl Ptr<QIODevice> for QProcess { fn p(&self) -> P { self.0 } }
impl Ptr<QIODevice> for &QProcess { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QProcess { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QProcess { fn p(&self) -> P { self.0 } }
impl Default for QProcess { fn default() -> Self { QProcess(null_mut()) } }

impl std::ops::Deref for QProcess { type Target = QIODevice; fn deref(&self) -> &QIODevice { unsafe { &*(self as *const QProcess as *const QIODevice) } } }

impl QProcess {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QProcess { QProcess(null_mut()) }
    pub fn new() -> QProcess { QProcess(unsafe { q_QProcess_new() }) }
    pub fn open(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QProcess_open(self.0) != 0 } }
    pub fn kill(&self) { if !alive(self.0) { return (); } unsafe { q_QProcess_kill(self.0); } }
    pub fn close(&self) { if !alive(self.0) { return (); } unsafe { q_QProcess_close(self.0); } }
    pub fn waitForBytesWritten(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QProcess_waitForBytesWritten(self.0) != 0 } }
    pub fn state(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QProcess_state(self.0) } }
    pub fn error(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QProcess_error(self.0) } }
    pub fn start(&self) { if !alive(self.0) { return (); } unsafe { q_QProcess_start(self.0); } }
    pub fn new_Object(a0: impl Ptr<QObject>) -> QProcess { QProcess(unsafe { q_QProcess_new_Object(a0.p()) }) }
    pub fn open_OpenModeFlag(&self, a0: i64) -> bool { if !alive(self.0) { return false; } unsafe { q_QProcess_open_OpenModeFlag(self.0, a0) != 0 } }
    pub fn execute(a0: &str) -> i64 { unsafe { q_QProcess_execute(a0.as_ptr(), a0.len()) } }
    pub fn waitForBytesWritten_i(&self, a0: i64) -> bool { if !alive(self.0) { return false; } unsafe { q_QProcess_waitForBytesWritten_i(self.0, a0) != 0 } }
    pub fn start_s(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QProcess_start_s(self.0, a0.as_ptr(), a0.len()); } }
    pub fn start_OpenModeFlag(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QProcess_start_OpenModeFlag(self.0, a0); } }
    pub fn execute_s_ss(a0: &str, a1: &[&str]) -> i64 { let a1 = a1.join("\0"); unsafe { q_QProcess_execute_s_ss(a0.as_ptr(), a0.len(), a1.as_ptr(), a1.len()) } }
    pub fn start_s_ss(&self, a0: &str, a1: &[&str]) { if !alive(self.0) { return (); } let a1 = a1.join("\0"); unsafe { q_QProcess_start_s_ss(self.0, a0.as_ptr(), a0.len(), a1.as_ptr(), a1.len()); } }
    pub fn start_s_ss_OpenModeFlag(&self, a0: &str, a1: &[&str], a2: i64) { if !alive(self.0) { return (); } let a1 = a1.join("\0"); unsafe { q_QProcess_start_s_ss_OpenModeFlag(self.0, a0.as_ptr(), a0.len(), a1.as_ptr(), a1.len(), a2); } }
    pub fn on_stateChanged(&self, f: impl Fn(i64) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(a[0] as i64) }); unsafe { q_QProcess_on_stateChanged(self.0, null_mut(), d, c, r) } }
    pub fn on_finished(&self, f: impl Fn(i64, i64) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(a[0] as i64, a[1] as i64) }); unsafe { q_QProcess_on_finished(self.0, null_mut(), d, c, r) } }
    pub fn on_started(&self, f: impl Fn() + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f() }); unsafe { q_QProcess_on_started(self.0, null_mut(), d, c, r) } }
}

pub struct QRect(pub P);
impl Clone for QRect { fn clone(&self) -> Self { if self.0.is_null() { return QRect(null_mut()); } QRect(unsafe { q_QRect_clone(self.0) }) } }
impl Drop for QRect { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QRect_drop(self.0) } } } }
impl QRect { fn lend(self) -> QRect { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QRect> for &QRect { fn p(&self) -> P { self.0 } }

impl QRect {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QRect { QRect(null_mut()) }
    pub fn new() -> QRect { QRect(unsafe { q_QRect_new() }) }
    pub fn size(&self) -> QSize { if self.0.is_null() { return QSize(null_mut()); } QSize(unsafe { q_QRect_size(self.0) }) }
    pub fn height(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QRect_height(self.0) } }
    pub fn width(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QRect_width(self.0) } }
    pub fn center(&self) -> QPoint { if self.0.is_null() { return QPoint(null_mut()); } QPoint(unsafe { q_QRect_center(self.0) }) }
    pub fn y(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QRect_y(self.0) } }
    pub fn x(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QRect_x(self.0) } }
    pub fn bottom(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QRect_bottom(self.0) } }
    pub fn right(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QRect_right(self.0) } }
    pub fn top(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QRect_top(self.0) } }
    pub fn left(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QRect_left(self.0) } }
    pub fn isValid(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QRect_isValid(self.0) != 0 } }
    pub fn isEmpty(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QRect_isEmpty(self.0) != 0 } }
    pub fn isNull(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QRect_isNull(self.0) != 0 } }
    pub fn normalized(&self) -> QRect { if self.0.is_null() { return QRect(null_mut()); } QRect(unsafe { q_QRect_normalized(self.0) }) }
    pub fn new_Rect(a0: &QRect) -> QRect { QRect(unsafe { q_QRect_new_Rect(a0.0) }) }
    pub fn moveBottom(&self, a0: i64) { if self.0.is_null() { return (); } unsafe { q_QRect_moveBottom(self.0, a0); } }
    pub fn moveRight(&self, a0: i64) { if self.0.is_null() { return (); } unsafe { q_QRect_moveRight(self.0, a0); } }
    pub fn moveTo(&self, a0: &QPoint) { if self.0.is_null() { return (); } unsafe { q_QRect_moveTo(self.0, a0.0); } }
    pub fn translate(&self, a0: &QPoint) { if self.0.is_null() { return (); } unsafe { q_QRect_translate(self.0, a0.0); } }
    pub fn contains(&self, a0: &QPoint) -> bool { if self.0.is_null() { return false; } unsafe { q_QRect_contains(self.0, a0.0) != 0 } }
    pub fn contains_Rect(&self, a0: &QRect) -> bool { if self.0.is_null() { return false; } unsafe { q_QRect_contains_Rect(self.0, a0.0) != 0 } }
    pub fn new_Point_Point(a0: &QPoint, a1: &QPoint) -> QRect { QRect(unsafe { q_QRect_new_Point_Point(a0.0, a1.0) }) }
    pub fn new_Point_Size(a0: &QPoint, a1: &QSize) -> QRect { QRect(unsafe { q_QRect_new_Point_Size(a0.0, a1.0) }) }
    pub fn moveTo_i_i(&self, a0: i64, a1: i64) { if self.0.is_null() { return (); } unsafe { q_QRect_moveTo_i_i(self.0, a0, a1); } }
    pub fn translate_i_i(&self, a0: i64, a1: i64) { if self.0.is_null() { return (); } unsafe { q_QRect_translate_i_i(self.0, a0, a1); } }
    pub fn contains_Point_b(&self, a0: &QPoint, a1: bool) -> bool { if self.0.is_null() { return false; } unsafe { q_QRect_contains_Point_b(self.0, a0.0, a1 as i32) != 0 } }
    pub fn contains_Rect_b(&self, a0: &QRect, a1: bool) -> bool { if self.0.is_null() { return false; } unsafe { q_QRect_contains_Rect_b(self.0, a0.0, a1 as i32) != 0 } }
    pub fn contains_i_i(&self, a0: i64, a1: i64) -> bool { if self.0.is_null() { return false; } unsafe { q_QRect_contains_i_i(self.0, a0, a1) != 0 } }
    pub fn contains_i_i_b(&self, a0: i64, a1: i64, a2: bool) -> bool { if self.0.is_null() { return false; } unsafe { q_QRect_contains_i_i_b(self.0, a0, a1, a2 as i32) != 0 } }
    pub fn new_i_i_i_i(a0: i64, a1: i64, a2: i64, a3: i64) -> QRect { QRect(unsafe { q_QRect_new_i_i_i_i(a0, a1, a2, a3) }) }
    pub fn adjusted(&self, a0: i64, a1: i64, a2: i64, a3: i64) -> QRect { if self.0.is_null() { return QRect(null_mut()); } QRect(unsafe { q_QRect_adjusted(self.0, a0, a1, a2, a3) }) }
}

pub struct QRectF(pub P);
impl Clone for QRectF { fn clone(&self) -> Self { if self.0.is_null() { return QRectF(null_mut()); } QRectF(unsafe { q_QRectF_clone(self.0) }) } }
impl Drop for QRectF { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QRectF_drop(self.0) } } } }
impl QRectF { fn lend(self) -> QRectF { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QRectF> for &QRectF { fn p(&self) -> P { self.0 } }

impl QRectF {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QRectF { QRectF(null_mut()) }
    pub fn new() -> QRectF { QRectF(unsafe { q_QRectF_new() }) }
    pub fn toRect(&self) -> QRect { if self.0.is_null() { return QRect(null_mut()); } QRect(unsafe { q_QRectF_toRect(self.0) }) }
    pub fn height(&self) -> f64 { if self.0.is_null() { return 0.0; } unsafe { q_QRectF_height(self.0) } }
    pub fn width(&self) -> f64 { if self.0.is_null() { return 0.0; } unsafe { q_QRectF_width(self.0) } }
    pub fn center(&self) -> QPointF { if self.0.is_null() { return QPointF(null_mut()); } QPointF(unsafe { q_QRectF_center(self.0) }) }
    pub fn y(&self) -> f64 { if self.0.is_null() { return 0.0; } unsafe { q_QRectF_y(self.0) } }
    pub fn x(&self) -> f64 { if self.0.is_null() { return 0.0; } unsafe { q_QRectF_x(self.0) } }
    pub fn isValid(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QRectF_isValid(self.0) != 0 } }
    pub fn isEmpty(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QRectF_isEmpty(self.0) != 0 } }
    pub fn isNull(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QRectF_isNull(self.0) != 0 } }
    pub fn bottom(&self) -> f64 { if self.0.is_null() { return 0.0; } unsafe { q_QRectF_bottom(self.0) } }
    pub fn right(&self) -> f64 { if self.0.is_null() { return 0.0; } unsafe { q_QRectF_right(self.0) } }
    pub fn top(&self) -> f64 { if self.0.is_null() { return 0.0; } unsafe { q_QRectF_top(self.0) } }
    pub fn left(&self) -> f64 { if self.0.is_null() { return 0.0; } unsafe { q_QRectF_left(self.0) } }
    pub fn normalized(&self) -> QRectF { if self.0.is_null() { return QRectF(null_mut()); } QRectF(unsafe { q_QRectF_normalized(self.0) }) }
    pub fn new_Rect(a0: &QRect) -> QRectF { QRectF(unsafe { q_QRectF_new_Rect(a0.0) }) }
    pub fn new_RectF(a0: &QRectF) -> QRectF { QRectF(unsafe { q_QRectF_new_RectF(a0.0) }) }
    pub fn moveTo(&self, a0: &QPointF) { if self.0.is_null() { return (); } unsafe { q_QRectF_moveTo(self.0, a0.0); } }
    pub fn translate(&self, a0: &QPointF) { if self.0.is_null() { return (); } unsafe { q_QRectF_translate(self.0, a0.0); } }
    pub fn moveBottom(&self, a0: f64) { if self.0.is_null() { return (); } unsafe { q_QRectF_moveBottom(self.0, a0); } }
    pub fn moveRight(&self, a0: f64) { if self.0.is_null() { return (); } unsafe { q_QRectF_moveRight(self.0, a0); } }
    pub fn contains(&self, a0: &QPointF) -> bool { if self.0.is_null() { return false; } unsafe { q_QRectF_contains(self.0, a0.0) != 0 } }
    pub fn contains_RectF(&self, a0: &QRectF) -> bool { if self.0.is_null() { return false; } unsafe { q_QRectF_contains_RectF(self.0, a0.0) != 0 } }
    pub fn new_PointF_PointF(a0: &QPointF, a1: &QPointF) -> QRectF { QRectF(unsafe { q_QRectF_new_PointF_PointF(a0.0, a1.0) }) }
    pub fn moveTo_f_f(&self, a0: f64, a1: f64) { if self.0.is_null() { return (); } unsafe { q_QRectF_moveTo_f_f(self.0, a0, a1); } }
    pub fn translate_f_f(&self, a0: f64, a1: f64) { if self.0.is_null() { return (); } unsafe { q_QRectF_translate_f_f(self.0, a0, a1); } }
    pub fn contains_f_f(&self, a0: f64, a1: f64) -> bool { if self.0.is_null() { return false; } unsafe { q_QRectF_contains_f_f(self.0, a0, a1) != 0 } }
    pub fn new_f_f_f_f(a0: f64, a1: f64, a2: f64, a3: f64) -> QRectF { QRectF(unsafe { q_QRectF_new_f_f_f_f(a0, a1, a2, a3) }) }
    pub fn adjusted(&self, a0: f64, a1: f64, a2: f64, a3: f64) -> QRectF { if self.0.is_null() { return QRectF(null_mut()); } QRectF(unsafe { q_QRectF_adjusted(self.0, a0, a1, a2, a3) }) }
}

pub struct QSize(pub P);
impl Clone for QSize { fn clone(&self) -> Self { if self.0.is_null() { return QSize(null_mut()); } QSize(unsafe { q_QSize_clone(self.0) }) } }
impl Drop for QSize { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QSize_drop(self.0) } } } }
impl QSize { fn lend(self) -> QSize { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QSize> for &QSize { fn p(&self) -> P { self.0 } }

impl QSize {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QSize { QSize(null_mut()) }
    pub fn new() -> QSize { QSize(unsafe { q_QSize_new() }) }
    pub fn height(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QSize_height(self.0) } }
    pub fn width(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QSize_width(self.0) } }
    pub fn isValid(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QSize_isValid(self.0) != 0 } }
    pub fn isEmpty(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QSize_isEmpty(self.0) != 0 } }
    pub fn isNull(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QSize_isNull(self.0) != 0 } }
    pub fn new_Size(a0: &QSize) -> QSize { QSize(unsafe { q_QSize_new_Size(a0.0) }) }
    pub fn new_i_i(a0: i64, a1: i64) -> QSize { QSize(unsafe { q_QSize_new_i_i(a0, a1) }) }
    pub fn scaled(&self, a0: &QSize, a1: i64) -> QSize { if self.0.is_null() { return QSize(null_mut()); } QSize(unsafe { q_QSize_scaled(self.0, a0.0, a1) }) }
    pub fn scale(&self, a0: &QSize, a1: i64) { if self.0.is_null() { return (); } unsafe { q_QSize_scale(self.0, a0.0, a1); } }
    pub fn scaled_i_i_AspectRatioMode(&self, a0: i64, a1: i64, a2: i64) -> QSize { if self.0.is_null() { return QSize(null_mut()); } QSize(unsafe { q_QSize_scaled_i_i_AspectRatioMode(self.0, a0, a1, a2) }) }
    pub fn scale_i_i_AspectRatioMode(&self, a0: i64, a1: i64, a2: i64) { if self.0.is_null() { return (); } unsafe { q_QSize_scale_i_i_AspectRatioMode(self.0, a0, a1, a2); } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QTimer(pub P);
impl Ptr<QTimer> for QTimer { fn p(&self) -> P { self.0 } }
impl Ptr<QTimer> for &QTimer { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QTimer { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QTimer { fn p(&self) -> P { self.0 } }
impl Default for QTimer { fn default() -> Self { QTimer(null_mut()) } }

impl std::ops::Deref for QTimer { type Target = QObject; fn deref(&self) -> &QObject { unsafe { &*(self as *const QTimer as *const QObject) } } }

impl QTimer {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QTimer { QTimer(null_mut()) }
    pub fn new() -> QTimer { QTimer(unsafe { q_QTimer_new() }) }
    pub fn id(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QTimer_id(self.0) } }
    pub fn stop(&self) { if !alive(self.0) { return (); } unsafe { q_QTimer_stop(self.0); } }
    pub fn start(&self) { if !alive(self.0) { return (); } unsafe { q_QTimer_start(self.0); } }
    pub fn interval(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QTimer_interval(self.0) } }
    pub fn isActive(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QTimer_isActive(self.0) != 0 } }
    pub fn new_Object(a0: impl Ptr<QObject>) -> QTimer { QTimer(unsafe { q_QTimer_new_Object(a0.p()) }) }
    pub fn setTimerType(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QTimer_setTimerType(self.0, a0); } }
    pub fn start_i(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QTimer_start_i(self.0, a0); } }
    pub fn setSingleShot(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QTimer_setSingleShot(self.0, a0 as i32); } }
    pub fn setInterval(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QTimer_setInterval(self.0, a0); } }
    pub fn singleShot(a0: i64, a1: impl Fn() + 'static) { let (d1, f1, r1) = pack_cb(move |a: &[u64]| { let _ = a; a1() }); unsafe { q_QTimer_singleShot(a0, d1, f1, r1); } }
    pub fn singleShot_i_TimerType_cb(a0: i64, a1: i64, a2: impl Fn() + 'static) { let (d2, f2, r2) = pack_cb(move |a: &[u64]| { let _ = a; a2() }); unsafe { q_QTimer_singleShot_i_TimerType_cb(a0, a1, d2, f2, r2); } }
    pub fn on_timeout(&self, f: impl Fn() + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f() }); unsafe { q_QTimer_on_timeout(self.0, null_mut(), d, c, r) } }
}

pub struct QTimeZone(pub P);
impl Clone for QTimeZone { fn clone(&self) -> Self { if self.0.is_null() { return QTimeZone(null_mut()); } QTimeZone(unsafe { q_QTimeZone_clone(self.0) }) } }
impl Drop for QTimeZone { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QTimeZone_drop(self.0) } } } }
impl QTimeZone { fn lend(self) -> QTimeZone { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QTimeZone> for &QTimeZone { fn p(&self) -> P { self.0 } }

impl QTimeZone {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QTimeZone { QTimeZone(null_mut()) }
    pub fn new() -> QTimeZone { QTimeZone(unsafe { q_QTimeZone_new() }) }
    pub fn id(&self) -> Vec<u8> { if self.0.is_null() { return Vec::new(); } take_bytes(unsafe { q_QTimeZone_id(self.0) }) }
    pub fn isValid(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QTimeZone_isValid(self.0) != 0 } }
    pub fn new_Initialization(a0: i64) -> QTimeZone { QTimeZone(unsafe { q_QTimeZone_new_Initialization(a0) }) }
    pub fn new_y(a0: &[u8]) -> QTimeZone { QTimeZone(unsafe { q_QTimeZone_new_y(a0.as_ptr(), a0.len()) }) }
    pub fn new_i(a0: i64) -> QTimeZone { QTimeZone(unsafe { q_QTimeZone_new_i(a0) }) }
    pub fn new_TimeZone(a0: &QTimeZone) -> QTimeZone { QTimeZone(unsafe { q_QTimeZone_new_TimeZone(a0.0) }) }
    pub fn swap(&self, a0: &QTimeZone) { if self.0.is_null() { return (); } unsafe { q_QTimeZone_swap(self.0, a0.0); } }
    pub fn new_y_i_s_s(a0: &[u8], a1: i64, a2: &str, a3: &str) -> QTimeZone { QTimeZone(unsafe { q_QTimeZone_new_y_i_s_s(a0.as_ptr(), a0.len(), a1, a2.as_ptr(), a2.len(), a3.as_ptr(), a3.len()) }) }
    pub fn new_y_i_s_s_Country(a0: &[u8], a1: i64, a2: &str, a3: &str, a4: i64) -> QTimeZone { QTimeZone(unsafe { q_QTimeZone_new_y_i_s_s_Country(a0.as_ptr(), a0.len(), a1, a2.as_ptr(), a2.len(), a3.as_ptr(), a3.len(), a4) }) }
    pub fn new_y_i_s_s_Country_s(a0: &[u8], a1: i64, a2: &str, a3: &str, a4: i64, a5: &str) -> QTimeZone { QTimeZone(unsafe { q_QTimeZone_new_y_i_s_s_Country_s(a0.as_ptr(), a0.len(), a1, a2.as_ptr(), a2.len(), a3.as_ptr(), a3.len(), a4, a5.as_ptr(), a5.len()) }) }
}

pub struct QUrl(pub P);
impl Clone for QUrl { fn clone(&self) -> Self { if self.0.is_null() { return QUrl(null_mut()); } QUrl(unsafe { q_QUrl_clone(self.0) }) } }
impl Drop for QUrl { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QUrl_drop(self.0) } } } }
impl QUrl { fn lend(self) -> QUrl { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QUrl> for &QUrl { fn p(&self) -> P { self.0 } }

impl QUrl {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QUrl { QUrl(null_mut()) }
    pub fn new() -> QUrl { QUrl(unsafe { q_QUrl_new() }) }
    pub fn query(&self) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QUrl_query(self.0) }) }
    pub fn errorString(&self) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QUrl_errorString(self.0) }) }
    pub fn toString(&self) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QUrl_toString(self.0) }) }
    pub fn fragment(&self) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QUrl_fragment(self.0) }) }
    pub fn path(&self) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QUrl_path(self.0) }) }
    pub fn port(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QUrl_port(self.0) } }
    pub fn host(&self) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QUrl_host(self.0) }) }
    pub fn password(&self) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QUrl_password(self.0) }) }
    pub fn scheme(&self) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QUrl_scheme(self.0) }) }
    pub fn clear(&self) { if self.0.is_null() { return (); } unsafe { q_QUrl_clear(self.0); } }
    pub fn isEmpty(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QUrl_isEmpty(self.0) != 0 } }
    pub fn isValid(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QUrl_isValid(self.0) != 0 } }
    pub fn url(&self) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QUrl_url(self.0) }) }
    pub fn new_s(a0: &str) -> QUrl { QUrl(unsafe { q_QUrl_new_s(a0.as_ptr(), a0.len()) }) }
    pub fn new_Url(a0: &QUrl) -> QUrl { QUrl(unsafe { q_QUrl_new_Url(a0.0) }) }
    pub fn adjusted(&self, a0: i64) -> QUrl { if self.0.is_null() { return QUrl(null_mut()); } QUrl(unsafe { q_QUrl_adjusted(self.0, a0) }) }
    pub fn query_ComponentFormattingOption(&self, a0: i64) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QUrl_query_ComponentFormattingOption(self.0, a0) }) }
    pub fn swap(&self, a0: &QUrl) { if self.0.is_null() { return (); } unsafe { q_QUrl_swap(self.0, a0.0); } }
    pub fn toPercentEncoding(a0: &str) -> Vec<u8> { take_bytes(unsafe { q_QUrl_toPercentEncoding(a0.as_ptr(), a0.len()) }) }
    pub fn toString_UrlFormattingOption(&self, a0: i64) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QUrl_toString_UrlFormattingOption(self.0, a0) }) }
    pub fn toString_ComponentFormattingOption(&self, a0: i64) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QUrl_toString_ComponentFormattingOption(self.0, a0) }) }
    pub fn fromLocalFile(a0: &str) -> QUrl { QUrl(unsafe { q_QUrl_fromLocalFile(a0.as_ptr(), a0.len()) }) }
    pub fn fragment_ComponentFormattingOption(&self, a0: i64) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QUrl_fragment_ComponentFormattingOption(self.0, a0) }) }
    pub fn path_ComponentFormattingOption(&self, a0: i64) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QUrl_path_ComponentFormattingOption(self.0, a0) }) }
    pub fn port_i(&self, a0: i64) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QUrl_port_i(self.0, a0) } }
    pub fn host_ComponentFormattingOption(&self, a0: i64) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QUrl_host_ComponentFormattingOption(self.0, a0) }) }
    pub fn password_ComponentFormattingOption(&self, a0: i64) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QUrl_password_ComponentFormattingOption(self.0, a0) }) }
    pub fn setUrl(&self, a0: &str) { if self.0.is_null() { return (); } unsafe { q_QUrl_setUrl(self.0, a0.as_ptr(), a0.len()); } }
    pub fn url_UrlFormattingOption(&self, a0: i64) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QUrl_url_UrlFormattingOption(self.0, a0) }) }
    pub fn new_s_ParsingMode(a0: &str, a1: i64) -> QUrl { QUrl(unsafe { q_QUrl_new_s_ParsingMode(a0.as_ptr(), a0.len(), a1) }) }
    pub fn toPercentEncoding_s_y(a0: &str, a1: &[u8]) -> Vec<u8> { take_bytes(unsafe { q_QUrl_toPercentEncoding_s_y(a0.as_ptr(), a0.len(), a1.as_ptr(), a1.len()) }) }
    pub fn setUrl_s_ParsingMode(&self, a0: &str, a1: i64) { if self.0.is_null() { return (); } unsafe { q_QUrl_setUrl_s_ParsingMode(self.0, a0.as_ptr(), a0.len(), a1); } }
    pub fn toPercentEncoding_s_y_y(a0: &str, a1: &[u8], a2: &[u8]) -> Vec<u8> { take_bytes(unsafe { q_QUrl_toPercentEncoding_s_y_y(a0.as_ptr(), a0.len(), a1.as_ptr(), a1.len(), a2.as_ptr(), a2.len()) }) }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QAbstractFileIconProvider(pub P);
impl Ptr<QAbstractFileIconProvider> for QAbstractFileIconProvider { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractFileIconProvider> for &QAbstractFileIconProvider { fn p(&self) -> P { self.0 } }
impl Default for QAbstractFileIconProvider { fn default() -> Self { QAbstractFileIconProvider(null_mut()) } }

impl QAbstractFileIconProvider {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QAbstractFileIconProvider { QAbstractFileIconProvider(null_mut()) }
    pub fn new() -> QAbstractFileIconProvider { QAbstractFileIconProvider(unsafe { q_QAbstractFileIconProvider_new() }) }
    pub fn type_(&self, a0: &QFileInfo) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QAbstractFileIconProvider_type(self.0, a0.0) }) }
    pub fn icon(&self, a0: i64) -> QIcon { if self.0.is_null() { return QIcon(null_mut()); } QIcon(unsafe { q_QAbstractFileIconProvider_icon(self.0, a0) }) }
    pub fn icon_FileInfo(&self, a0: &QFileInfo) -> QIcon { if self.0.is_null() { return QIcon(null_mut()); } QIcon(unsafe { q_QAbstractFileIconProvider_icon_FileInfo(self.0, a0.0) }) }
    pub fn delete(self) { if !self.0.is_null() { unsafe { q_QAbstractFileIconProvider_delete(self.0) } } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QAction(pub P);
impl Ptr<QAction> for QAction { fn p(&self) -> P { self.0 } }
impl Ptr<QAction> for &QAction { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QAction { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QAction { fn p(&self) -> P { self.0 } }
impl Default for QAction { fn default() -> Self { QAction(null_mut()) } }

impl std::ops::Deref for QAction { type Target = QObject; fn deref(&self) -> &QObject { unsafe { &*(self as *const QAction as *const QObject) } } }

impl QAction {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QAction { QAction(null_mut()) }
    pub fn new() -> QAction { QAction(unsafe { q_QAction_new() }) }
    pub fn menu(&self) -> QMenu { if !alive(self.0) { return QMenu(null_mut()); } QMenu(unsafe { q_QAction_menu(self.0) }) }
    pub fn shortcuts(&self) -> Vec<QKeySequence> { if !alive(self.0) { return Vec::new(); } take_list(unsafe { q_QAction_shortcuts(self.0) }).into_iter().map(QKeySequence).collect() }
    pub fn toggle(&self) { if !alive(self.0) { return (); } unsafe { q_QAction_toggle(self.0); } }
    pub fn isVisible(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QAction_isVisible(self.0) != 0 } }
    pub fn isEnabled(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QAction_isEnabled(self.0) != 0 } }
    pub fn isChecked(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QAction_isChecked(self.0) != 0 } }
    pub fn data(&self) -> Json { if !alive(self.0) { return Json::Null; } parse_json(&take_str(unsafe { q_QAction_data(self.0) })) }
    pub fn font(&self) -> QFont { if !alive(self.0) { return QFont(null_mut()); } QFont(unsafe { q_QAction_font(self.0) }) }
    pub fn text(&self) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QAction_text(self.0) }) }
    pub fn icon(&self) -> QIcon { if !alive(self.0) { return QIcon(null_mut()); } QIcon(unsafe { q_QAction_icon(self.0) }) }
    pub fn new_Object(a0: impl Ptr<QObject>) -> QAction { QAction(unsafe { q_QAction_new_Object(a0.p()) }) }
    pub fn new_s(a0: &str) -> QAction { QAction(unsafe { q_QAction_new_s(a0.as_ptr(), a0.len()) }) }
    pub fn setMenu(&self, a0: impl Ptr<QMenu>) { if !alive(self.0) { return (); } unsafe { q_QAction_setMenu(self.0, a0.p()); } }
    pub fn setVisible(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QAction_setVisible(self.0, a0 as i32); } }
    pub fn setEnabled(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QAction_setEnabled(self.0, a0 as i32); } }
    pub fn setChecked(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QAction_setChecked(self.0, a0 as i32); } }
    pub fn activate(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QAction_activate(self.0, a0); } }
    pub fn setData(&self, a0: &Json) { if !alive(self.0) { return (); } let a0 = a0.to_string(); unsafe { q_QAction_setData(self.0, a0.as_ptr(), a0.len()); } }
    pub fn setCheckable(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QAction_setCheckable(self.0, a0 as i32); } }
    pub fn setFont(&self, a0: &QFont) { if !alive(self.0) { return (); } unsafe { q_QAction_setFont(self.0, a0.0); } }
    pub fn setShortcutContext(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QAction_setShortcutContext(self.0, a0); } }
    pub fn setShortcut(&self, a0: &QKeySequence) { if !alive(self.0) { return (); } unsafe { q_QAction_setShortcut(self.0, a0.0); } }
    pub fn setToolTip(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QAction_setToolTip(self.0, a0.as_ptr(), a0.len()); } }
    pub fn setText(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QAction_setText(self.0, a0.as_ptr(), a0.len()); } }
    pub fn setIcon(&self, a0: &QIcon) { if !alive(self.0) { return (); } unsafe { q_QAction_setIcon(self.0, a0.0); } }
    pub fn new_s_Object(a0: &str, a1: impl Ptr<QObject>) -> QAction { QAction(unsafe { q_QAction_new_s_Object(a0.as_ptr(), a0.len(), a1.p()) }) }
    pub fn new_Icon_s(a0: &QIcon, a1: &str) -> QAction { QAction(unsafe { q_QAction_new_Icon_s(a0.0, a1.as_ptr(), a1.len()) }) }
    pub fn new_Icon_s_Object(a0: &QIcon, a1: &str, a2: impl Ptr<QObject>) -> QAction { QAction(unsafe { q_QAction_new_Icon_s_Object(a0.0, a1.as_ptr(), a1.len(), a2.p()) }) }
    pub fn on_toggled(&self, f: impl Fn(bool) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(a[0] != 0) }); unsafe { q_QAction_on_toggled(self.0, null_mut(), d, c, r) } }
    pub fn on_triggered(&self, f: impl Fn(bool) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(a[0] != 0) }); unsafe { q_QAction_on_triggered(self.0, null_mut(), d, c, r) } }
    pub fn on_changed(&self, f: impl Fn() + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f() }); unsafe { q_QAction_on_changed(self.0, null_mut(), d, c, r) } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QPaintDevice(pub P);
impl Ptr<QPaintDevice> for QPaintDevice { fn p(&self) -> P { self.0 } }
impl Ptr<QPaintDevice> for &QPaintDevice { fn p(&self) -> P { self.0 } }
impl Default for QPaintDevice { fn default() -> Self { QPaintDevice(null_mut()) } }

impl QPaintDevice {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QPaintDevice { QPaintDevice(null_mut()) }
    pub fn devicePixelRatioF(&self) -> f64 { if self.0.is_null() { return 0.0; } unsafe { q_QPaintDevice_devicePixelRatioF(self.0) } }
    pub fn devicePixelRatio(&self) -> f64 { if self.0.is_null() { return 0.0; } unsafe { q_QPaintDevice_devicePixelRatio(self.0) } }
    pub fn height(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QPaintDevice_height(self.0) } }
    pub fn width(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QPaintDevice_width(self.0) } }
    pub fn delete(self) { if !self.0.is_null() { unsafe { q_QPaintDevice_delete(self.0) } } }
}

pub struct QPixmap(pub P);
impl Clone for QPixmap { fn clone(&self) -> Self { if self.0.is_null() { return QPixmap(null_mut()); } QPixmap(unsafe { q_QPixmap_clone(self.0) }) } }
impl Drop for QPixmap { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QPixmap_drop(self.0) } } } }
impl QPixmap { fn lend(self) -> QPixmap { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QPixmap> for &QPixmap { fn p(&self) -> P { self.0 } }

impl QPixmap {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QPixmap { QPixmap(null_mut()) }
    pub fn new() -> QPixmap { QPixmap(unsafe { q_QPixmap_new() }) }
    pub fn devicePixelRatio(&self) -> f64 { if self.0.is_null() { return 0.0; } unsafe { q_QPixmap_devicePixelRatio(self.0) } }
    pub fn copy(&self) -> QPixmap { if self.0.is_null() { return QPixmap(null_mut()); } QPixmap(unsafe { q_QPixmap_copy(self.0) }) }
    pub fn toImage(&self) -> QImage { if self.0.is_null() { return QImage(null_mut()); } QImage(unsafe { q_QPixmap_toImage(self.0) }) }
    pub fn fill(&self) { if self.0.is_null() { return (); } unsafe { q_QPixmap_fill(self.0); } }
    pub fn rect(&self) -> QRect { if self.0.is_null() { return QRect(null_mut()); } QRect(unsafe { q_QPixmap_rect(self.0) }) }
    pub fn size(&self) -> QSize { if self.0.is_null() { return QSize(null_mut()); } QSize(unsafe { q_QPixmap_size(self.0) }) }
    pub fn height(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QPixmap_height(self.0) } }
    pub fn width(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QPixmap_width(self.0) } }
    pub fn isNull(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QPixmap_isNull(self.0) != 0 } }
    pub fn new_Size(a0: &QSize) -> QPixmap { QPixmap(unsafe { q_QPixmap_new_Size(a0.0) }) }
    pub fn new_s(a0: &str) -> QPixmap { QPixmap(unsafe { q_QPixmap_new_s(a0.as_ptr(), a0.len()) }) }
    pub fn new_Pixmap(a0: &QPixmap) -> QPixmap { QPixmap(unsafe { q_QPixmap_new_Pixmap(a0.0) }) }
    pub fn setDevicePixelRatio(&self, a0: f64) { if self.0.is_null() { return (); } unsafe { q_QPixmap_setDevicePixelRatio(self.0, a0); } }
    pub fn swap(&self, a0: &QPixmap) { if self.0.is_null() { return (); } unsafe { q_QPixmap_swap(self.0, a0.0); } }
    pub fn copy_Rect(&self, a0: &QRect) -> QPixmap { if self.0.is_null() { return QPixmap(null_mut()); } QPixmap(unsafe { q_QPixmap_copy_Rect(self.0, a0.0) }) }
    pub fn save(&self, a0: &str) -> bool { if self.0.is_null() { return false; } unsafe { q_QPixmap_save(self.0, a0.as_ptr(), a0.len()) != 0 } }
    pub fn save_IODevice(&self, a0: impl Ptr<QIODevice>) -> bool { if self.0.is_null() { return false; } unsafe { q_QPixmap_save_IODevice(self.0, a0.p()) != 0 } }
    pub fn loadFromData(&self, a0: &[u8]) -> bool { if self.0.is_null() { return false; } unsafe { q_QPixmap_loadFromData(self.0, a0.as_ptr(), a0.len()) != 0 } }
    pub fn load(&self, a0: &str) -> bool { if self.0.is_null() { return false; } unsafe { q_QPixmap_load(self.0, a0.as_ptr(), a0.len()) != 0 } }
    pub fn fromImage(a0: &QImage) -> QPixmap { QPixmap(unsafe { q_QPixmap_fromImage(a0.0) }) }
    pub fn scaledToWidth(&self, a0: i64) -> QPixmap { if self.0.is_null() { return QPixmap(null_mut()); } QPixmap(unsafe { q_QPixmap_scaledToWidth(self.0, a0) }) }
    pub fn scaled(&self, a0: &QSize) -> QPixmap { if self.0.is_null() { return QPixmap(null_mut()); } QPixmap(unsafe { q_QPixmap_scaled(self.0, a0.0) }) }
    pub fn fill_Color(&self, a0: &QColor) { if self.0.is_null() { return (); } unsafe { q_QPixmap_fill_Color(self.0, a0.0); } }
    pub fn new_i_i(a0: i64, a1: i64) -> QPixmap { QPixmap(unsafe { q_QPixmap_new_i_i(a0, a1) }) }
    pub fn new_s_s(a0: &str, a1: &str) -> QPixmap { QPixmap(unsafe { q_QPixmap_new_s_s(a0.as_ptr(), a0.len(), a1.as_ptr(), a1.len()) }) }
    pub fn save_s_s(&self, a0: &str, a1: &str) -> bool { if self.0.is_null() { return false; } unsafe { q_QPixmap_save_s_s(self.0, a0.as_ptr(), a0.len(), a1.as_ptr(), a1.len()) != 0 } }
    pub fn save_IODevice_s(&self, a0: impl Ptr<QIODevice>, a1: &str) -> bool { if self.0.is_null() { return false; } unsafe { q_QPixmap_save_IODevice_s(self.0, a0.p(), a1.as_ptr(), a1.len()) != 0 } }
    pub fn loadFromData_y_s(&self, a0: &[u8], a1: &str) -> bool { if self.0.is_null() { return false; } unsafe { q_QPixmap_loadFromData_y_s(self.0, a0.as_ptr(), a0.len(), a1.as_ptr(), a1.len()) != 0 } }
    pub fn load_s_s(&self, a0: &str, a1: &str) -> bool { if self.0.is_null() { return false; } unsafe { q_QPixmap_load_s_s(self.0, a0.as_ptr(), a0.len(), a1.as_ptr(), a1.len()) != 0 } }
    pub fn fromImage_Image_ImageConversionFlag(a0: &QImage, a1: i64) -> QPixmap { QPixmap(unsafe { q_QPixmap_fromImage_Image_ImageConversionFlag(a0.0, a1) }) }
    pub fn scaledToWidth_i_TransformationMode(&self, a0: i64, a1: i64) -> QPixmap { if self.0.is_null() { return QPixmap(null_mut()); } QPixmap(unsafe { q_QPixmap_scaledToWidth_i_TransformationMode(self.0, a0, a1) }) }
    pub fn scaled_i_i(&self, a0: i64, a1: i64) -> QPixmap { if self.0.is_null() { return QPixmap(null_mut()); } QPixmap(unsafe { q_QPixmap_scaled_i_i(self.0, a0, a1) }) }
    pub fn scaled_Size_AspectRatioMode(&self, a0: &QSize, a1: i64) -> QPixmap { if self.0.is_null() { return QPixmap(null_mut()); } QPixmap(unsafe { q_QPixmap_scaled_Size_AspectRatioMode(self.0, a0.0, a1) }) }
    pub fn new_s_s_ImageConversionFlag(a0: &str, a1: &str, a2: i64) -> QPixmap { QPixmap(unsafe { q_QPixmap_new_s_s_ImageConversionFlag(a0.as_ptr(), a0.len(), a1.as_ptr(), a1.len(), a2) }) }
    pub fn save_s_s_i(&self, a0: &str, a1: &str, a2: i64) -> bool { if self.0.is_null() { return false; } unsafe { q_QPixmap_save_s_s_i(self.0, a0.as_ptr(), a0.len(), a1.as_ptr(), a1.len(), a2) != 0 } }
    pub fn save_IODevice_s_i(&self, a0: impl Ptr<QIODevice>, a1: &str, a2: i64) -> bool { if self.0.is_null() { return false; } unsafe { q_QPixmap_save_IODevice_s_i(self.0, a0.p(), a1.as_ptr(), a1.len(), a2) != 0 } }
    pub fn loadFromData_y_s_ImageConversionFlag(&self, a0: &[u8], a1: &str, a2: i64) -> bool { if self.0.is_null() { return false; } unsafe { q_QPixmap_loadFromData_y_s_ImageConversionFlag(self.0, a0.as_ptr(), a0.len(), a1.as_ptr(), a1.len(), a2) != 0 } }
    pub fn load_s_s_ImageConversionFlag(&self, a0: &str, a1: &str, a2: i64) -> bool { if self.0.is_null() { return false; } unsafe { q_QPixmap_load_s_s_ImageConversionFlag(self.0, a0.as_ptr(), a0.len(), a1.as_ptr(), a1.len(), a2) != 0 } }
    pub fn scaled_i_i_AspectRatioMode(&self, a0: i64, a1: i64, a2: i64) -> QPixmap { if self.0.is_null() { return QPixmap(null_mut()); } QPixmap(unsafe { q_QPixmap_scaled_i_i_AspectRatioMode(self.0, a0, a1, a2) }) }
    pub fn scaled_Size_AspectRatioMode_TransformationMode(&self, a0: &QSize, a1: i64, a2: i64) -> QPixmap { if self.0.is_null() { return QPixmap(null_mut()); } QPixmap(unsafe { q_QPixmap_scaled_Size_AspectRatioMode_TransformationMode(self.0, a0.0, a1, a2) }) }
    pub fn copy_i_i_i_i(&self, a0: i64, a1: i64, a2: i64, a3: i64) -> QPixmap { if self.0.is_null() { return QPixmap(null_mut()); } QPixmap(unsafe { q_QPixmap_copy_i_i_i_i(self.0, a0, a1, a2, a3) }) }
    pub fn scaled_i_i_AspectRatioMode_TransformationMode(&self, a0: i64, a1: i64, a2: i64, a3: i64) -> QPixmap { if self.0.is_null() { return QPixmap(null_mut()); } QPixmap(unsafe { q_QPixmap_scaled_i_i_AspectRatioMode_TransformationMode(self.0, a0, a1, a2, a3) }) }
}

pub struct QColor(pub P);
impl Clone for QColor { fn clone(&self) -> Self { if self.0.is_null() { return QColor(null_mut()); } QColor(unsafe { q_QColor_clone(self.0) }) } }
impl Drop for QColor { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QColor_drop(self.0) } } } }
impl QColor { fn lend(self) -> QColor { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QColor> for &QColor { fn p(&self) -> P { self.0 } }

impl QColor {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QColor { QColor(null_mut()) }
    pub fn new() -> QColor { QColor(unsafe { q_QColor_new() }) }
    pub fn lightnessF(&self) -> f64 { if self.0.is_null() { return 0.0; } unsafe { q_QColor_lightnessF(self.0) } }
    pub fn isValid(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QColor_isValid(self.0) != 0 } }
    pub fn value(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QColor_value(self.0) } }
    pub fn blue(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QColor_blue(self.0) } }
    pub fn green(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QColor_green(self.0) } }
    pub fn red(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QColor_red(self.0) } }
    pub fn alpha(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QColor_alpha(self.0) } }
    pub fn name(&self) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QColor_name(self.0) }) }
    pub fn new_GlobalColor(a0: i64) -> QColor { QColor(unsafe { q_QColor_new_GlobalColor(a0) }) }
    pub fn new_i(a0: i64) -> QColor { QColor(unsafe { q_QColor_new_i(a0) }) }
    pub fn new_s(a0: &str) -> QColor { QColor(unsafe { q_QColor_new_s(a0.as_ptr(), a0.len()) }) }
    pub fn new_Color(a0: &QColor) -> QColor { QColor(unsafe { q_QColor_new_Color(a0.0) }) }
    pub fn fromString(a0: &[u8]) -> QColor { QColor(unsafe { q_QColor_fromString(a0.as_ptr(), a0.len()) }) }
    pub fn setAlpha(&self, a0: i64) { if self.0.is_null() { return (); } unsafe { q_QColor_setAlpha(self.0, a0); } }
    pub fn name_NameFormat(&self, a0: i64) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QColor_name_NameFormat(self.0, a0) }) }
    pub fn new_i_i_i(a0: i64, a1: i64, a2: i64) -> QColor { QColor(unsafe { q_QColor_new_i_i_i(a0, a1, a2) }) }
    pub fn new_i_i_i_i(a0: i64, a1: i64, a2: i64, a3: i64) -> QColor { QColor(unsafe { q_QColor_new_i_i_i_i(a0, a1, a2, a3) }) }
}

pub struct QBrush(pub P);
impl Clone for QBrush { fn clone(&self) -> Self { if self.0.is_null() { return QBrush(null_mut()); } QBrush(unsafe { q_QBrush_clone(self.0) }) } }
impl Drop for QBrush { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QBrush_drop(self.0) } } } }
impl QBrush { fn lend(self) -> QBrush { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QBrush> for &QBrush { fn p(&self) -> P { self.0 } }

impl QBrush {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QBrush { QBrush(null_mut()) }
    pub fn new() -> QBrush { QBrush(unsafe { q_QBrush_new() }) }
    pub fn color(&self) -> QColor { if self.0.is_null() { return QColor(null_mut()); } QColor(unsafe { q_QBrush_color(self.0) }) }
    pub fn style(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QBrush_style(self.0) } }
    pub fn new_BrushStyle(a0: i64) -> QBrush { QBrush(unsafe { q_QBrush_new_BrushStyle(a0) }) }
    pub fn new_Color(a0: &QColor) -> QBrush { QBrush(unsafe { q_QBrush_new_Color(a0.0) }) }
    pub fn new_Pixmap(a0: &QPixmap) -> QBrush { QBrush(unsafe { q_QBrush_new_Pixmap(a0.0) }) }
    pub fn new_Image(a0: &QImage) -> QBrush { QBrush(unsafe { q_QBrush_new_Image(a0.0) }) }
    pub fn new_Brush(a0: &QBrush) -> QBrush { QBrush(unsafe { q_QBrush_new_Brush(a0.0) }) }
    pub fn swap(&self, a0: &QBrush) { if self.0.is_null() { return (); } unsafe { q_QBrush_swap(self.0, a0.0); } }
    pub fn setColor(&self, a0: &QColor) { if self.0.is_null() { return (); } unsafe { q_QBrush_setColor(self.0, a0.0); } }
    pub fn setColor_GlobalColor(&self, a0: i64) { if self.0.is_null() { return (); } unsafe { q_QBrush_setColor_GlobalColor(self.0, a0); } }
    pub fn setStyle(&self, a0: i64) { if self.0.is_null() { return (); } unsafe { q_QBrush_setStyle(self.0, a0); } }
    pub fn new_Color_BrushStyle(a0: &QColor, a1: i64) -> QBrush { QBrush(unsafe { q_QBrush_new_Color_BrushStyle(a0.0, a1) }) }
    pub fn new_Color_Pixmap(a0: &QColor, a1: &QPixmap) -> QBrush { QBrush(unsafe { q_QBrush_new_Color_Pixmap(a0.0, a1.0) }) }
}

pub struct QGradient(pub P);
impl Clone for QGradient { fn clone(&self) -> Self { if self.0.is_null() { return QGradient(null_mut()); } QGradient(unsafe { q_QGradient_clone(self.0) }) } }
impl Drop for QGradient { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QGradient_drop(self.0) } } } }
impl QGradient { fn lend(self) -> QGradient { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QGradient> for &QGradient { fn p(&self) -> P { self.0 } }

impl QGradient {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QGradient { QGradient(null_mut()) }
    pub fn new() -> QGradient { QGradient(unsafe { q_QGradient_new() }) }
    pub fn type_(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QGradient_type(self.0) } }
    pub fn new_Preset(a0: i64) -> QGradient { QGradient(unsafe { q_QGradient_new_Preset(a0) }) }
    pub fn new_Gradient(a0: &QGradient) -> QGradient { QGradient(unsafe { q_QGradient_new_Gradient(a0.0) }) }
    pub fn setColorAt(&self, a0: f64, a1: &QColor) { if self.0.is_null() { return (); } unsafe { q_QGradient_setColorAt(self.0, a0, a1.0); } }
}

pub struct QLinearGradient(pub P);
impl Clone for QLinearGradient { fn clone(&self) -> Self { if self.0.is_null() { return QLinearGradient(null_mut()); } QLinearGradient(unsafe { q_QLinearGradient_clone(self.0) }) } }
impl Drop for QLinearGradient { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QLinearGradient_drop(self.0) } } } }
impl QLinearGradient { fn lend(self) -> QLinearGradient { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QLinearGradient> for &QLinearGradient { fn p(&self) -> P { self.0 } }

impl std::ops::Deref for QLinearGradient { type Target = QGradient; fn deref(&self) -> &QGradient { unsafe { &*(self as *const QLinearGradient as *const QGradient) } } }

impl QLinearGradient {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QLinearGradient { QLinearGradient(null_mut()) }
    pub fn new() -> QLinearGradient { QLinearGradient(unsafe { q_QLinearGradient_new() }) }
    pub fn start(&self) -> QPointF { if self.0.is_null() { return QPointF(null_mut()); } QPointF(unsafe { q_QLinearGradient_start(self.0) }) }
    pub fn new_LinearGradient(a0: &QLinearGradient) -> QLinearGradient { QLinearGradient(unsafe { q_QLinearGradient_new_LinearGradient(a0.0) }) }
    pub fn new_PointF_PointF(a0: &QPointF, a1: &QPointF) -> QLinearGradient { QLinearGradient(unsafe { q_QLinearGradient_new_PointF_PointF(a0.0, a1.0) }) }
    pub fn new_f_f_f_f(a0: f64, a1: f64, a2: f64, a3: f64) -> QLinearGradient { QLinearGradient(unsafe { q_QLinearGradient_new_f_f_f_f(a0, a1, a2, a3) }) }
}

pub struct QRadialGradient(pub P);
impl Clone for QRadialGradient { fn clone(&self) -> Self { if self.0.is_null() { return QRadialGradient(null_mut()); } QRadialGradient(unsafe { q_QRadialGradient_clone(self.0) }) } }
impl Drop for QRadialGradient { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QRadialGradient_drop(self.0) } } } }
impl QRadialGradient { fn lend(self) -> QRadialGradient { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QRadialGradient> for &QRadialGradient { fn p(&self) -> P { self.0 } }

impl std::ops::Deref for QRadialGradient { type Target = QGradient; fn deref(&self) -> &QGradient { unsafe { &*(self as *const QRadialGradient as *const QGradient) } } }

impl QRadialGradient {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QRadialGradient { QRadialGradient(null_mut()) }
    pub fn new() -> QRadialGradient { QRadialGradient(unsafe { q_QRadialGradient_new() }) }
    pub fn radius(&self) -> f64 { if self.0.is_null() { return 0.0; } unsafe { q_QRadialGradient_radius(self.0) } }
    pub fn center(&self) -> QPointF { if self.0.is_null() { return QPointF(null_mut()); } QPointF(unsafe { q_QRadialGradient_center(self.0) }) }
    pub fn new_RadialGradient(a0: &QRadialGradient) -> QRadialGradient { QRadialGradient(unsafe { q_QRadialGradient_new_RadialGradient(a0.0) }) }
    pub fn new_PointF_f(a0: &QPointF, a1: f64) -> QRadialGradient { QRadialGradient(unsafe { q_QRadialGradient_new_PointF_f(a0.0, a1) }) }
    pub fn new_PointF_f_PointF(a0: &QPointF, a1: f64, a2: &QPointF) -> QRadialGradient { QRadialGradient(unsafe { q_QRadialGradient_new_PointF_f_PointF(a0.0, a1, a2.0) }) }
    pub fn new_f_f_f(a0: f64, a1: f64, a2: f64) -> QRadialGradient { QRadialGradient(unsafe { q_QRadialGradient_new_f_f_f(a0, a1, a2) }) }
    pub fn new_PointF_f_PointF_f(a0: &QPointF, a1: f64, a2: &QPointF, a3: f64) -> QRadialGradient { QRadialGradient(unsafe { q_QRadialGradient_new_PointF_f_PointF_f(a0.0, a1, a2.0, a3) }) }
    pub fn new_f_f_f_f_f(a0: f64, a1: f64, a2: f64, a3: f64, a4: f64) -> QRadialGradient { QRadialGradient(unsafe { q_QRadialGradient_new_f_f_f_f_f(a0, a1, a2, a3, a4) }) }
    pub fn new_f_f_f_f_f_f(a0: f64, a1: f64, a2: f64, a3: f64, a4: f64, a5: f64) -> QRadialGradient { QRadialGradient(unsafe { q_QRadialGradient_new_f_f_f_f_f_f(a0, a1, a2, a3, a4, a5) }) }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QClipboard(pub P);
impl Ptr<QClipboard> for QClipboard { fn p(&self) -> P { self.0 } }
impl Ptr<QClipboard> for &QClipboard { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QClipboard { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QClipboard { fn p(&self) -> P { self.0 } }
impl Default for QClipboard { fn default() -> Self { QClipboard(null_mut()) } }

impl std::ops::Deref for QClipboard { type Target = QObject; fn deref(&self) -> &QObject { unsafe { &*(self as *const QClipboard as *const QObject) } } }

impl QClipboard {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QClipboard { QClipboard(null_mut()) }
    pub fn pixmap(&self) -> QPixmap { if !alive(self.0) { return QPixmap(null_mut()); } QPixmap(unsafe { q_QClipboard_pixmap(self.0) }) }
    pub fn image(&self) -> QImage { if !alive(self.0) { return QImage(null_mut()); } QImage(unsafe { q_QClipboard_image(self.0) }) }
    pub fn mimeData(&self) -> QMimeData { if !alive(self.0) { return QMimeData(null_mut()); } QMimeData(unsafe { q_QClipboard_mimeData(self.0) }) }
    pub fn text(&self) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QClipboard_text(self.0) }) }
    pub fn clear(&self) { if !alive(self.0) { return (); } unsafe { q_QClipboard_clear(self.0); } }
    pub fn setPixmap(&self, a0: &QPixmap) { if !alive(self.0) { return (); } unsafe { q_QClipboard_setPixmap(self.0, a0.0); } }
    pub fn pixmap_Mode(&self, a0: i64) -> QPixmap { if !alive(self.0) { return QPixmap(null_mut()); } QPixmap(unsafe { q_QClipboard_pixmap_Mode(self.0, a0) }) }
    pub fn image_Mode(&self, a0: i64) -> QImage { if !alive(self.0) { return QImage(null_mut()); } QImage(unsafe { q_QClipboard_image_Mode(self.0, a0) }) }
    pub fn setMimeData(&self, a0: impl Ptr<QMimeData>) { if !alive(self.0) { return (); } unsafe { q_QClipboard_setMimeData(self.0, a0.p()); } }
    pub fn mimeData_Mode(&self, a0: i64) -> QMimeData { if !alive(self.0) { return QMimeData(null_mut()); } QMimeData(unsafe { q_QClipboard_mimeData_Mode(self.0, a0) }) }
    pub fn setText(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QClipboard_setText(self.0, a0.as_ptr(), a0.len()); } }
    pub fn text_Mode(&self, a0: i64) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QClipboard_text_Mode(self.0, a0) }) }
    pub fn clear_Mode(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QClipboard_clear_Mode(self.0, a0); } }
    pub fn setPixmap_Pixmap_Mode(&self, a0: &QPixmap, a1: i64) { if !alive(self.0) { return (); } unsafe { q_QClipboard_setPixmap_Pixmap_Mode(self.0, a0.0, a1); } }
    pub fn setMimeData_MimeData_Mode(&self, a0: impl Ptr<QMimeData>, a1: i64) { if !alive(self.0) { return (); } unsafe { q_QClipboard_setMimeData_MimeData_Mode(self.0, a0.p(), a1); } }
    pub fn setText_s_Mode(&self, a0: &str, a1: i64) { if !alive(self.0) { return (); } unsafe { q_QClipboard_setText_s_Mode(self.0, a0.as_ptr(), a0.len(), a1); } }
    pub fn on_dataChanged(&self, f: impl Fn() + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f() }); unsafe { q_QClipboard_on_dataChanged(self.0, null_mut(), d, c, r) } }
    pub fn on_changed(&self, f: impl Fn(i64) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(a[0] as i64) }); unsafe { q_QClipboard_on_changed(self.0, null_mut(), d, c, r) } }
}

pub struct QCursor(pub P);
impl Clone for QCursor { fn clone(&self) -> Self { if self.0.is_null() { return QCursor(null_mut()); } QCursor(unsafe { q_QCursor_clone(self.0) }) } }
impl Drop for QCursor { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QCursor_drop(self.0) } } } }
impl QCursor { fn lend(self) -> QCursor { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QCursor> for &QCursor { fn p(&self) -> P { self.0 } }

impl QCursor {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QCursor { QCursor(null_mut()) }
    pub fn new() -> QCursor { QCursor(unsafe { q_QCursor_new() }) }
    pub fn pos() -> QPoint { QPoint(unsafe { q_QCursor_pos() }) }
    pub fn pixmap(&self) -> QPixmap { if self.0.is_null() { return QPixmap(null_mut()); } QPixmap(unsafe { q_QCursor_pixmap(self.0) }) }
    pub fn new_Pixmap(a0: &QPixmap) -> QCursor { QCursor(unsafe { q_QCursor_new_Pixmap(a0.0) }) }
    pub fn new_Cursor(a0: &QCursor) -> QCursor { QCursor(unsafe { q_QCursor_new_Cursor(a0.0) }) }
    pub fn swap(&self, a0: &QCursor) { if self.0.is_null() { return (); } unsafe { q_QCursor_swap(self.0, a0.0); } }
    pub fn pos_Screen(a0: impl Ptr<QScreen>) -> QPoint { QPoint(unsafe { q_QCursor_pos_Screen(a0.p()) }) }
    pub fn new_Pixmap_i(a0: &QPixmap, a1: i64) -> QCursor { QCursor(unsafe { q_QCursor_new_Pixmap_i(a0.0, a1) }) }
    pub fn new_Pixmap_i_i(a0: &QPixmap, a1: i64, a2: i64) -> QCursor { QCursor(unsafe { q_QCursor_new_Pixmap_i_i(a0.0, a1, a2) }) }
}

pub struct QDesktopServices(pub P);
impl Clone for QDesktopServices { fn clone(&self) -> Self { if self.0.is_null() { return QDesktopServices(null_mut()); } QDesktopServices(unsafe { q_QDesktopServices_clone(self.0) }) } }
impl Drop for QDesktopServices { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QDesktopServices_drop(self.0) } } } }
impl QDesktopServices { fn lend(self) -> QDesktopServices { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QDesktopServices> for &QDesktopServices { fn p(&self) -> P { self.0 } }

impl QDesktopServices {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QDesktopServices { QDesktopServices(null_mut()) }
    pub fn new() -> QDesktopServices { QDesktopServices(unsafe { q_QDesktopServices_new() }) }
    pub fn new_DesktopServices(a0: &QDesktopServices) -> QDesktopServices { QDesktopServices(unsafe { q_QDesktopServices_new_DesktopServices(a0.0) }) }
    pub fn openUrl(a0: &QUrl) -> bool { unsafe { q_QDesktopServices_openUrl(a0.0) != 0 } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QDrag(pub P);
impl Ptr<QDrag> for QDrag { fn p(&self) -> P { self.0 } }
impl Ptr<QDrag> for &QDrag { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QDrag { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QDrag { fn p(&self) -> P { self.0 } }
impl Default for QDrag { fn default() -> Self { QDrag(null_mut()) } }

impl std::ops::Deref for QDrag { type Target = QObject; fn deref(&self) -> &QObject { unsafe { &*(self as *const QDrag as *const QObject) } } }

impl QDrag {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QDrag { QDrag(null_mut()) }
    pub fn cancel() { unsafe { q_QDrag_cancel(); } }
    pub fn target(&self) -> QObject { if !alive(self.0) { return QObject(null_mut()); } QObject(unsafe { q_QDrag_target(self.0) }) }
    pub fn pixmap(&self) -> QPixmap { if !alive(self.0) { return QPixmap(null_mut()); } QPixmap(unsafe { q_QDrag_pixmap(self.0) }) }
    pub fn mimeData(&self) -> QMimeData { if !alive(self.0) { return QMimeData(null_mut()); } QMimeData(unsafe { q_QDrag_mimeData(self.0) }) }
    pub fn exec(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QDrag_exec(self.0) } }
    pub fn new(a0: impl Ptr<QObject>) -> QDrag { QDrag(unsafe { q_QDrag_new(a0.p()) }) }
    pub fn setHotSpot(&self, a0: &QPoint) { if !alive(self.0) { return (); } unsafe { q_QDrag_setHotSpot(self.0, a0.0); } }
    pub fn setPixmap(&self, a0: &QPixmap) { if !alive(self.0) { return (); } unsafe { q_QDrag_setPixmap(self.0, a0.0); } }
    pub fn setMimeData(&self, a0: impl Ptr<QMimeData>) { if !alive(self.0) { return (); } unsafe { q_QDrag_setMimeData(self.0, a0.p()); } }
    pub fn exec_DropAction(&self, a0: i64) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QDrag_exec_DropAction(self.0, a0) } }
    pub fn exec_DropAction_DropAction(&self, a0: i64, a1: i64) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QDrag_exec_DropAction_DropAction(self.0, a0, a1) } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QInputEvent(pub P);
impl Ptr<QInputEvent> for QInputEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QInputEvent> for &QInputEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEvent> for QInputEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEvent> for &QInputEvent { fn p(&self) -> P { self.0 } }
impl Default for QInputEvent { fn default() -> Self { QInputEvent(null_mut()) } }

impl std::ops::Deref for QInputEvent { type Target = QEvent; fn deref(&self) -> &QEvent { unsafe { &*(self as *const QInputEvent as *const QEvent) } } }

impl QInputEvent {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QInputEvent { QInputEvent(null_mut()) }
    pub fn timestamp(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QInputEvent_timestamp(self.0) } }
    pub fn modifiers(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QInputEvent_modifiers(self.0) } }
    pub fn delete(self) { if !self.0.is_null() { unsafe { q_QInputEvent_delete(self.0) } } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QKeyEvent(pub P);
impl Ptr<QKeyEvent> for QKeyEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QKeyEvent> for &QKeyEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QInputEvent> for QKeyEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QInputEvent> for &QKeyEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEvent> for QKeyEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEvent> for &QKeyEvent { fn p(&self) -> P { self.0 } }
impl Default for QKeyEvent { fn default() -> Self { QKeyEvent(null_mut()) } }

impl std::ops::Deref for QKeyEvent { type Target = QInputEvent; fn deref(&self) -> &QInputEvent { unsafe { &*(self as *const QKeyEvent as *const QInputEvent) } } }

impl QKeyEvent {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QKeyEvent { QKeyEvent(null_mut()) }
    pub fn count(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QKeyEvent_count(self.0) } }
    pub fn text(&self) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QKeyEvent_text(self.0) }) }
    pub fn modifiers(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QKeyEvent_modifiers(self.0) } }
    pub fn key(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QKeyEvent_key(self.0) } }
    pub fn new(a0: i64, a1: i64, a2: i64) -> QKeyEvent { QKeyEvent(unsafe { q_QKeyEvent_new(a0, a1, a2) }) }
    pub fn new_Type_i_KeyboardModifier_s(a0: i64, a1: i64, a2: i64, a3: &str) -> QKeyEvent { QKeyEvent(unsafe { q_QKeyEvent_new_Type_i_KeyboardModifier_s(a0, a1, a2, a3.as_ptr(), a3.len()) }) }
    pub fn new_Type_i_KeyboardModifier_s_b(a0: i64, a1: i64, a2: i64, a3: &str, a4: bool) -> QKeyEvent { QKeyEvent(unsafe { q_QKeyEvent_new_Type_i_KeyboardModifier_s_b(a0, a1, a2, a3.as_ptr(), a3.len(), a4 as i32) }) }
    pub fn new_Type_i_KeyboardModifier_i_i_i(a0: i64, a1: i64, a2: i64, a3: i64, a4: i64, a5: i64) -> QKeyEvent { QKeyEvent(unsafe { q_QKeyEvent_new_Type_i_KeyboardModifier_i_i_i(a0, a1, a2, a3, a4, a5) }) }
    pub fn new_Type_i_KeyboardModifier_s_b_i(a0: i64, a1: i64, a2: i64, a3: &str, a4: bool, a5: i64) -> QKeyEvent { QKeyEvent(unsafe { q_QKeyEvent_new_Type_i_KeyboardModifier_s_b_i(a0, a1, a2, a3.as_ptr(), a3.len(), a4 as i32, a5) }) }
    pub fn new_Type_i_KeyboardModifier_i_i_i_s(a0: i64, a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: &str) -> QKeyEvent { QKeyEvent(unsafe { q_QKeyEvent_new_Type_i_KeyboardModifier_i_i_i_s(a0, a1, a2, a3, a4, a5, a6.as_ptr(), a6.len()) }) }
    pub fn new_Type_i_KeyboardModifier_i_i_i_s_b(a0: i64, a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: &str, a7: bool) -> QKeyEvent { QKeyEvent(unsafe { q_QKeyEvent_new_Type_i_KeyboardModifier_i_i_i_s_b(a0, a1, a2, a3, a4, a5, a6.as_ptr(), a6.len(), a7 as i32) }) }
    pub fn new_Type_i_KeyboardModifier_i_i_i_s_b_i(a0: i64, a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: &str, a7: bool, a8: i64) -> QKeyEvent { QKeyEvent(unsafe { q_QKeyEvent_new_Type_i_KeyboardModifier_i_i_i_s_b_i(a0, a1, a2, a3, a4, a5, a6.as_ptr(), a6.len(), a7 as i32, a8) }) }
    pub fn delete(self) { if !self.0.is_null() { unsafe { q_QKeyEvent_delete(self.0) } } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QPaintEvent(pub P);
impl Ptr<QPaintEvent> for QPaintEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QPaintEvent> for &QPaintEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEvent> for QPaintEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEvent> for &QPaintEvent { fn p(&self) -> P { self.0 } }
impl Default for QPaintEvent { fn default() -> Self { QPaintEvent(null_mut()) } }

impl std::ops::Deref for QPaintEvent { type Target = QEvent; fn deref(&self) -> &QEvent { unsafe { &*(self as *const QPaintEvent as *const QEvent) } } }

impl QPaintEvent {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QPaintEvent { QPaintEvent(null_mut()) }
    pub fn rect(&self) -> QRect { if self.0.is_null() { return QRect(null_mut()); } QRect(unsafe { q_QPaintEvent_rect(self.0) }) }
    pub fn new(a0: &QRect) -> QPaintEvent { QPaintEvent(unsafe { q_QPaintEvent_new(a0.0) }) }
    pub fn delete(self) { if !self.0.is_null() { unsafe { q_QPaintEvent_delete(self.0) } } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QMoveEvent(pub P);
impl Ptr<QMoveEvent> for QMoveEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QMoveEvent> for &QMoveEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEvent> for QMoveEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEvent> for &QMoveEvent { fn p(&self) -> P { self.0 } }
impl Default for QMoveEvent { fn default() -> Self { QMoveEvent(null_mut()) } }

impl std::ops::Deref for QMoveEvent { type Target = QEvent; fn deref(&self) -> &QEvent { unsafe { &*(self as *const QMoveEvent as *const QEvent) } } }

impl QMoveEvent {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QMoveEvent { QMoveEvent(null_mut()) }
    pub fn pos(&self) -> QPoint { if self.0.is_null() { return QPoint(null_mut()); } QPoint(unsafe { q_QMoveEvent_pos(self.0) }) }
    pub fn new(a0: &QPoint, a1: &QPoint) -> QMoveEvent { QMoveEvent(unsafe { q_QMoveEvent_new(a0.0, a1.0) }) }
    pub fn delete(self) { if !self.0.is_null() { unsafe { q_QMoveEvent_delete(self.0) } } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QResizeEvent(pub P);
impl Ptr<QResizeEvent> for QResizeEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QResizeEvent> for &QResizeEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEvent> for QResizeEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEvent> for &QResizeEvent { fn p(&self) -> P { self.0 } }
impl Default for QResizeEvent { fn default() -> Self { QResizeEvent(null_mut()) } }

impl std::ops::Deref for QResizeEvent { type Target = QEvent; fn deref(&self) -> &QEvent { unsafe { &*(self as *const QResizeEvent as *const QEvent) } } }

impl QResizeEvent {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QResizeEvent { QResizeEvent(null_mut()) }
    pub fn size(&self) -> QSize { if self.0.is_null() { return QSize(null_mut()); } QSize(unsafe { q_QResizeEvent_size(self.0) }) }
    pub fn new(a0: &QSize, a1: &QSize) -> QResizeEvent { QResizeEvent(unsafe { q_QResizeEvent_new(a0.0, a1.0) }) }
    pub fn delete(self) { if !self.0.is_null() { unsafe { q_QResizeEvent_delete(self.0) } } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QCloseEvent(pub P);
impl Ptr<QCloseEvent> for QCloseEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QCloseEvent> for &QCloseEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEvent> for QCloseEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEvent> for &QCloseEvent { fn p(&self) -> P { self.0 } }
impl Default for QCloseEvent { fn default() -> Self { QCloseEvent(null_mut()) } }

impl std::ops::Deref for QCloseEvent { type Target = QEvent; fn deref(&self) -> &QEvent { unsafe { &*(self as *const QCloseEvent as *const QEvent) } } }

impl QCloseEvent {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QCloseEvent { QCloseEvent(null_mut()) }
    pub fn new() -> QCloseEvent { QCloseEvent(unsafe { q_QCloseEvent_new() }) }
    pub fn delete(self) { if !self.0.is_null() { unsafe { q_QCloseEvent_delete(self.0) } } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QShowEvent(pub P);
impl Ptr<QShowEvent> for QShowEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QShowEvent> for &QShowEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEvent> for QShowEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEvent> for &QShowEvent { fn p(&self) -> P { self.0 } }
impl Default for QShowEvent { fn default() -> Self { QShowEvent(null_mut()) } }

impl std::ops::Deref for QShowEvent { type Target = QEvent; fn deref(&self) -> &QEvent { unsafe { &*(self as *const QShowEvent as *const QEvent) } } }

impl QShowEvent {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QShowEvent { QShowEvent(null_mut()) }
    pub fn new() -> QShowEvent { QShowEvent(unsafe { q_QShowEvent_new() }) }
    pub fn delete(self) { if !self.0.is_null() { unsafe { q_QShowEvent_delete(self.0) } } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QHideEvent(pub P);
impl Ptr<QHideEvent> for QHideEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QHideEvent> for &QHideEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEvent> for QHideEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEvent> for &QHideEvent { fn p(&self) -> P { self.0 } }
impl Default for QHideEvent { fn default() -> Self { QHideEvent(null_mut()) } }

impl std::ops::Deref for QHideEvent { type Target = QEvent; fn deref(&self) -> &QEvent { unsafe { &*(self as *const QHideEvent as *const QEvent) } } }

impl QHideEvent {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QHideEvent { QHideEvent(null_mut()) }
    pub fn new() -> QHideEvent { QHideEvent(unsafe { q_QHideEvent_new() }) }
    pub fn delete(self) { if !self.0.is_null() { unsafe { q_QHideEvent_delete(self.0) } } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QContextMenuEvent(pub P);
impl Ptr<QContextMenuEvent> for QContextMenuEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QContextMenuEvent> for &QContextMenuEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QInputEvent> for QContextMenuEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QInputEvent> for &QContextMenuEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEvent> for QContextMenuEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEvent> for &QContextMenuEvent { fn p(&self) -> P { self.0 } }
impl Default for QContextMenuEvent { fn default() -> Self { QContextMenuEvent(null_mut()) } }

impl std::ops::Deref for QContextMenuEvent { type Target = QInputEvent; fn deref(&self) -> &QInputEvent { unsafe { &*(self as *const QContextMenuEvent as *const QInputEvent) } } }

impl QContextMenuEvent {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QContextMenuEvent { QContextMenuEvent(null_mut()) }
    pub fn globalPos(&self) -> QPoint { if self.0.is_null() { return QPoint(null_mut()); } QPoint(unsafe { q_QContextMenuEvent_globalPos(self.0) }) }
    pub fn pos(&self) -> QPoint { if self.0.is_null() { return QPoint(null_mut()); } QPoint(unsafe { q_QContextMenuEvent_pos(self.0) }) }
    pub fn y(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QContextMenuEvent_y(self.0) } }
    pub fn x(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QContextMenuEvent_x(self.0) } }
    pub fn new(a0: i64, a1: &QPoint) -> QContextMenuEvent { QContextMenuEvent(unsafe { q_QContextMenuEvent_new(a0, a1.0) }) }
    pub fn new_Reason_Point_Point(a0: i64, a1: &QPoint, a2: &QPoint) -> QContextMenuEvent { QContextMenuEvent(unsafe { q_QContextMenuEvent_new_Reason_Point_Point(a0, a1.0, a2.0) }) }
    pub fn new_Reason_Point_Point_KeyboardModifier(a0: i64, a1: &QPoint, a2: &QPoint, a3: i64) -> QContextMenuEvent { QContextMenuEvent(unsafe { q_QContextMenuEvent_new_Reason_Point_Point_KeyboardModifier(a0, a1.0, a2.0, a3) }) }
    pub fn delete(self) { if !self.0.is_null() { unsafe { q_QContextMenuEvent_delete(self.0) } } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QDropEvent(pub P);
impl Ptr<QDropEvent> for QDropEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QDropEvent> for &QDropEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEvent> for QDropEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEvent> for &QDropEvent { fn p(&self) -> P { self.0 } }
impl Default for QDropEvent { fn default() -> Self { QDropEvent(null_mut()) } }

impl std::ops::Deref for QDropEvent { type Target = QEvent; fn deref(&self) -> &QEvent { unsafe { &*(self as *const QDropEvent as *const QEvent) } } }

impl QDropEvent {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QDropEvent { QDropEvent(null_mut()) }
    pub fn modifiers(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QDropEvent_modifiers(self.0) } }
    pub fn buttons(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QDropEvent_buttons(self.0) } }
    pub fn position(&self) -> QPointF { if self.0.is_null() { return QPointF(null_mut()); } QPointF(unsafe { q_QDropEvent_position(self.0) }) }
    pub fn mimeData(&self) -> QMimeData { if self.0.is_null() { return QMimeData(null_mut()); } QMimeData(unsafe { q_QDropEvent_mimeData(self.0) }) }
    pub fn acceptProposedAction(&self) { if self.0.is_null() { return (); } unsafe { q_QDropEvent_acceptProposedAction(self.0); } }
    pub fn new(a0: &QPointF, a1: i64, a2: impl Ptr<QMimeData>, a3: i64, a4: i64) -> QDropEvent { QDropEvent(unsafe { q_QDropEvent_new(a0.0, a1, a2.p(), a3, a4) }) }
    pub fn new_PointF_DropAction_MimeData_MouseButton_KeyboardModifier_Type(a0: &QPointF, a1: i64, a2: impl Ptr<QMimeData>, a3: i64, a4: i64, a5: i64) -> QDropEvent { QDropEvent(unsafe { q_QDropEvent_new_PointF_DropAction_MimeData_MouseButton_KeyboardModifier_Type(a0.0, a1, a2.p(), a3, a4, a5) }) }
    pub fn delete(self) { if !self.0.is_null() { unsafe { q_QDropEvent_delete(self.0) } } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QDragMoveEvent(pub P);
impl Ptr<QDragMoveEvent> for QDragMoveEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QDragMoveEvent> for &QDragMoveEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QDropEvent> for QDragMoveEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QDropEvent> for &QDragMoveEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEvent> for QDragMoveEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEvent> for &QDragMoveEvent { fn p(&self) -> P { self.0 } }
impl Default for QDragMoveEvent { fn default() -> Self { QDragMoveEvent(null_mut()) } }

impl std::ops::Deref for QDragMoveEvent { type Target = QDropEvent; fn deref(&self) -> &QDropEvent { unsafe { &*(self as *const QDragMoveEvent as *const QDropEvent) } } }

impl QDragMoveEvent {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QDragMoveEvent { QDragMoveEvent(null_mut()) }
    pub fn ignore(&self) { if self.0.is_null() { return (); } unsafe { q_QDragMoveEvent_ignore(self.0); } }
    pub fn accept(&self) { if self.0.is_null() { return (); } unsafe { q_QDragMoveEvent_accept(self.0); } }
    pub fn ignore_Rect(&self, a0: &QRect) { if self.0.is_null() { return (); } unsafe { q_QDragMoveEvent_ignore_Rect(self.0, a0.0); } }
    pub fn accept_Rect(&self, a0: &QRect) { if self.0.is_null() { return (); } unsafe { q_QDragMoveEvent_accept_Rect(self.0, a0.0); } }
    pub fn new(a0: &QPoint, a1: i64, a2: impl Ptr<QMimeData>, a3: i64, a4: i64) -> QDragMoveEvent { QDragMoveEvent(unsafe { q_QDragMoveEvent_new(a0.0, a1, a2.p(), a3, a4) }) }
    pub fn new_Point_DropAction_MimeData_MouseButton_KeyboardModifier_Type(a0: &QPoint, a1: i64, a2: impl Ptr<QMimeData>, a3: i64, a4: i64, a5: i64) -> QDragMoveEvent { QDragMoveEvent(unsafe { q_QDragMoveEvent_new_Point_DropAction_MimeData_MouseButton_KeyboardModifier_Type(a0.0, a1, a2.p(), a3, a4, a5) }) }
    pub fn delete(self) { if !self.0.is_null() { unsafe { q_QDragMoveEvent_delete(self.0) } } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QDragEnterEvent(pub P);
impl Ptr<QDragEnterEvent> for QDragEnterEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QDragEnterEvent> for &QDragEnterEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QDragMoveEvent> for QDragEnterEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QDragMoveEvent> for &QDragEnterEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QDropEvent> for QDragEnterEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QDropEvent> for &QDragEnterEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEvent> for QDragEnterEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEvent> for &QDragEnterEvent { fn p(&self) -> P { self.0 } }
impl Default for QDragEnterEvent { fn default() -> Self { QDragEnterEvent(null_mut()) } }

impl std::ops::Deref for QDragEnterEvent { type Target = QDragMoveEvent; fn deref(&self) -> &QDragMoveEvent { unsafe { &*(self as *const QDragEnterEvent as *const QDragMoveEvent) } } }

impl QDragEnterEvent {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QDragEnterEvent { QDragEnterEvent(null_mut()) }
    pub fn new(a0: &QPoint, a1: i64, a2: impl Ptr<QMimeData>, a3: i64, a4: i64) -> QDragEnterEvent { QDragEnterEvent(unsafe { q_QDragEnterEvent_new(a0.0, a1, a2.p(), a3, a4) }) }
    pub fn delete(self) { if !self.0.is_null() { unsafe { q_QDragEnterEvent_delete(self.0) } } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QDragLeaveEvent(pub P);
impl Ptr<QDragLeaveEvent> for QDragLeaveEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QDragLeaveEvent> for &QDragLeaveEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEvent> for QDragLeaveEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEvent> for &QDragLeaveEvent { fn p(&self) -> P { self.0 } }
impl Default for QDragLeaveEvent { fn default() -> Self { QDragLeaveEvent(null_mut()) } }

impl std::ops::Deref for QDragLeaveEvent { type Target = QEvent; fn deref(&self) -> &QEvent { unsafe { &*(self as *const QDragLeaveEvent as *const QEvent) } } }

impl QDragLeaveEvent {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QDragLeaveEvent { QDragLeaveEvent(null_mut()) }
    pub fn new() -> QDragLeaveEvent { QDragLeaveEvent(unsafe { q_QDragLeaveEvent_new() }) }
    pub fn delete(self) { if !self.0.is_null() { unsafe { q_QDragLeaveEvent_delete(self.0) } } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QPointerEvent(pub P);
impl Ptr<QPointerEvent> for QPointerEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QPointerEvent> for &QPointerEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QInputEvent> for QPointerEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QInputEvent> for &QPointerEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEvent> for QPointerEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEvent> for &QPointerEvent { fn p(&self) -> P { self.0 } }
impl Default for QPointerEvent { fn default() -> Self { QPointerEvent(null_mut()) } }

impl std::ops::Deref for QPointerEvent { type Target = QInputEvent; fn deref(&self) -> &QInputEvent { unsafe { &*(self as *const QPointerEvent as *const QInputEvent) } } }

impl QPointerEvent {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QPointerEvent { QPointerEvent(null_mut()) }
    pub fn delete(self) { if !self.0.is_null() { unsafe { q_QPointerEvent_delete(self.0) } } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QSinglePointEvent(pub P);
impl Ptr<QSinglePointEvent> for QSinglePointEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QSinglePointEvent> for &QSinglePointEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QPointerEvent> for QSinglePointEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QPointerEvent> for &QSinglePointEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QInputEvent> for QSinglePointEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QInputEvent> for &QSinglePointEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEvent> for QSinglePointEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEvent> for &QSinglePointEvent { fn p(&self) -> P { self.0 } }
impl Default for QSinglePointEvent { fn default() -> Self { QSinglePointEvent(null_mut()) } }

impl std::ops::Deref for QSinglePointEvent { type Target = QPointerEvent; fn deref(&self) -> &QPointerEvent { unsafe { &*(self as *const QSinglePointEvent as *const QPointerEvent) } } }

impl QSinglePointEvent {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QSinglePointEvent { QSinglePointEvent(null_mut()) }
    pub fn globalPosition(&self) -> QPointF { if self.0.is_null() { return QPointF(null_mut()); } QPointF(unsafe { q_QSinglePointEvent_globalPosition(self.0) }) }
    pub fn position(&self) -> QPointF { if self.0.is_null() { return QPointF(null_mut()); } QPointF(unsafe { q_QSinglePointEvent_position(self.0) }) }
    pub fn buttons(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QSinglePointEvent_buttons(self.0) } }
    pub fn button(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QSinglePointEvent_button(self.0) } }
    pub fn delete(self) { if !self.0.is_null() { unsafe { q_QSinglePointEvent_delete(self.0) } } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QEnterEvent(pub P);
impl Ptr<QEnterEvent> for QEnterEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEnterEvent> for &QEnterEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QSinglePointEvent> for QEnterEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QSinglePointEvent> for &QEnterEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QPointerEvent> for QEnterEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QPointerEvent> for &QEnterEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QInputEvent> for QEnterEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QInputEvent> for &QEnterEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEvent> for QEnterEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEvent> for &QEnterEvent { fn p(&self) -> P { self.0 } }
impl Default for QEnterEvent { fn default() -> Self { QEnterEvent(null_mut()) } }

impl std::ops::Deref for QEnterEvent { type Target = QSinglePointEvent; fn deref(&self) -> &QSinglePointEvent { unsafe { &*(self as *const QEnterEvent as *const QSinglePointEvent) } } }

impl QEnterEvent {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QEnterEvent { QEnterEvent(null_mut()) }
    pub fn new(a0: &QPointF, a1: &QPointF, a2: &QPointF) -> QEnterEvent { QEnterEvent(unsafe { q_QEnterEvent_new(a0.0, a1.0, a2.0) }) }
    pub fn delete(self) { if !self.0.is_null() { unsafe { q_QEnterEvent_delete(self.0) } } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QMouseEvent(pub P);
impl Ptr<QMouseEvent> for QMouseEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QMouseEvent> for &QMouseEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QSinglePointEvent> for QMouseEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QSinglePointEvent> for &QMouseEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QPointerEvent> for QMouseEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QPointerEvent> for &QMouseEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QInputEvent> for QMouseEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QInputEvent> for &QMouseEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEvent> for QMouseEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEvent> for &QMouseEvent { fn p(&self) -> P { self.0 } }
impl Default for QMouseEvent { fn default() -> Self { QMouseEvent(null_mut()) } }

impl std::ops::Deref for QMouseEvent { type Target = QSinglePointEvent; fn deref(&self) -> &QSinglePointEvent { unsafe { &*(self as *const QMouseEvent as *const QSinglePointEvent) } } }

impl QMouseEvent {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QMouseEvent { QMouseEvent(null_mut()) }
    pub fn flags(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QMouseEvent_flags(self.0) } }
    pub fn pos(&self) -> QPoint { if self.0.is_null() { return QPoint(null_mut()); } QPoint(unsafe { q_QMouseEvent_pos(self.0) }) }
    pub fn new(a0: i64, a1: &QPointF, a2: i64, a3: i64, a4: i64) -> QMouseEvent { QMouseEvent(unsafe { q_QMouseEvent_new(a0, a1.0, a2, a3, a4) }) }
    pub fn new_Type_PointF_PointF_MouseButton_MouseButton_KeyboardModifier(a0: i64, a1: &QPointF, a2: &QPointF, a3: i64, a4: i64, a5: i64) -> QMouseEvent { QMouseEvent(unsafe { q_QMouseEvent_new_Type_PointF_PointF_MouseButton_MouseButton_KeyboardModifier(a0, a1.0, a2.0, a3, a4, a5) }) }
    pub fn new_Type_PointF_PointF_PointF_MouseButton_MouseButton_KeyboardModifier(a0: i64, a1: &QPointF, a2: &QPointF, a3: &QPointF, a4: i64, a5: i64, a6: i64) -> QMouseEvent { QMouseEvent(unsafe { q_QMouseEvent_new_Type_PointF_PointF_PointF_MouseButton_MouseButton_KeyboardModifier(a0, a1.0, a2.0, a3.0, a4, a5, a6) }) }
    pub fn delete(self) { if !self.0.is_null() { unsafe { q_QMouseEvent_delete(self.0) } } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QWheelEvent(pub P);
impl Ptr<QWheelEvent> for QWheelEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QWheelEvent> for &QWheelEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QSinglePointEvent> for QWheelEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QSinglePointEvent> for &QWheelEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QPointerEvent> for QWheelEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QPointerEvent> for &QWheelEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QInputEvent> for QWheelEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QInputEvent> for &QWheelEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEvent> for QWheelEvent { fn p(&self) -> P { self.0 } }
impl Ptr<QEvent> for &QWheelEvent { fn p(&self) -> P { self.0 } }
impl Default for QWheelEvent { fn default() -> Self { QWheelEvent(null_mut()) } }

impl std::ops::Deref for QWheelEvent { type Target = QSinglePointEvent; fn deref(&self) -> &QSinglePointEvent { unsafe { &*(self as *const QWheelEvent as *const QSinglePointEvent) } } }

impl QWheelEvent {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QWheelEvent { QWheelEvent(null_mut()) }
    pub fn phase(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QWheelEvent_phase(self.0) } }
    pub fn angleDelta(&self) -> QPoint { if self.0.is_null() { return QPoint(null_mut()); } QPoint(unsafe { q_QWheelEvent_angleDelta(self.0) }) }
    pub fn pixelDelta(&self) -> QPoint { if self.0.is_null() { return QPoint(null_mut()); } QPoint(unsafe { q_QWheelEvent_pixelDelta(self.0) }) }
    pub fn new(a0: &QPointF, a1: &QPointF, a2: &QPoint, a3: &QPoint, a4: i64, a5: i64, a6: i64, a7: bool) -> QWheelEvent { QWheelEvent(unsafe { q_QWheelEvent_new(a0.0, a1.0, a2.0, a3.0, a4, a5, a6, a7 as i32) }) }
    pub fn new_PointF_PointF_Point_Point_MouseButton_KeyboardModifier_ScrollPhase_b_MouseEventSource(a0: &QPointF, a1: &QPointF, a2: &QPoint, a3: &QPoint, a4: i64, a5: i64, a6: i64, a7: bool, a8: i64) -> QWheelEvent { QWheelEvent(unsafe { q_QWheelEvent_new_PointF_PointF_Point_Point_MouseButton_KeyboardModifier_ScrollPhase_b_MouseEventSource(a0.0, a1.0, a2.0, a3.0, a4, a5, a6, a7 as i32, a8) }) }
    pub fn delete(self) { if !self.0.is_null() { unsafe { q_QWheelEvent_delete(self.0) } } }
}

pub struct QFont(pub P);
impl Clone for QFont { fn clone(&self) -> Self { if self.0.is_null() { return QFont(null_mut()); } QFont(unsafe { q_QFont_clone(self.0) }) } }
impl Drop for QFont { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QFont_drop(self.0) } } } }
impl QFont { fn lend(self) -> QFont { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QFont> for &QFont { fn p(&self) -> P { self.0 } }

impl QFont {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QFont { QFont(null_mut()) }
    pub fn new() -> QFont { QFont(unsafe { q_QFont_new() }) }
    pub fn bold(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QFont_bold(self.0) != 0 } }
    pub fn toString(&self) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QFont_toString(self.0) }) }
    pub fn key(&self) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QFont_key(self.0) }) }
    pub fn style(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QFont_style(self.0) } }
    pub fn pixelSize(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QFont_pixelSize(self.0) } }
    pub fn pointSizeF(&self) -> f64 { if self.0.is_null() { return 0.0; } unsafe { q_QFont_pointSizeF(self.0) } }
    pub fn new_ss(a0: &[&str]) -> QFont { let a0 = a0.join("\0"); QFont(unsafe { q_QFont_new_ss(a0.as_ptr(), a0.len()) }) }
    pub fn new_s(a0: &str) -> QFont { QFont(unsafe { q_QFont_new_s(a0.as_ptr(), a0.len()) }) }
    pub fn new_Font(a0: &QFont) -> QFont { QFont(unsafe { q_QFont_new_Font(a0.0) }) }
    pub fn swap(&self, a0: &QFont) { if self.0.is_null() { return (); } unsafe { q_QFont_swap(self.0, a0.0); } }
    pub fn setBold(&self, a0: bool) { if self.0.is_null() { return (); } unsafe { q_QFont_setBold(self.0, a0 as i32); } }
    pub fn resolve(&self, a0: &QFont) -> QFont { if self.0.is_null() { return QFont(null_mut()); } QFont(unsafe { q_QFont_resolve(self.0, a0.0) }) }
    pub fn fromString(&self, a0: &str) -> bool { if self.0.is_null() { return false; } unsafe { q_QFont_fromString(self.0, a0.as_ptr(), a0.len()) != 0 } }
    pub fn setStyle(&self, a0: i64) { if self.0.is_null() { return (); } unsafe { q_QFont_setStyle(self.0, a0); } }
    pub fn setWeight(&self, a0: i64) { if self.0.is_null() { return (); } unsafe { q_QFont_setWeight(self.0, a0); } }
    pub fn setPixelSize(&self, a0: i64) { if self.0.is_null() { return (); } unsafe { q_QFont_setPixelSize(self.0, a0); } }
    pub fn setPointSizeF(&self, a0: f64) { if self.0.is_null() { return (); } unsafe { q_QFont_setPointSizeF(self.0, a0); } }
    pub fn new_ss_i(a0: &[&str], a1: i64) -> QFont { let a0 = a0.join("\0"); QFont(unsafe { q_QFont_new_ss_i(a0.as_ptr(), a0.len(), a1) }) }
    pub fn new_s_i(a0: &str, a1: i64) -> QFont { QFont(unsafe { q_QFont_new_s_i(a0.as_ptr(), a0.len(), a1) }) }
    pub fn setLetterSpacing(&self, a0: i64, a1: f64) { if self.0.is_null() { return (); } unsafe { q_QFont_setLetterSpacing(self.0, a0, a1); } }
    pub fn new_ss_i_i(a0: &[&str], a1: i64, a2: i64) -> QFont { let a0 = a0.join("\0"); QFont(unsafe { q_QFont_new_ss_i_i(a0.as_ptr(), a0.len(), a1, a2) }) }
    pub fn new_s_i_i(a0: &str, a1: i64, a2: i64) -> QFont { QFont(unsafe { q_QFont_new_s_i_i(a0.as_ptr(), a0.len(), a1, a2) }) }
    pub fn new_ss_i_i_b(a0: &[&str], a1: i64, a2: i64, a3: bool) -> QFont { let a0 = a0.join("\0"); QFont(unsafe { q_QFont_new_ss_i_i_b(a0.as_ptr(), a0.len(), a1, a2, a3 as i32) }) }
    pub fn new_s_i_i_b(a0: &str, a1: i64, a2: i64, a3: bool) -> QFont { QFont(unsafe { q_QFont_new_s_i_i_b(a0.as_ptr(), a0.len(), a1, a2, a3 as i32) }) }
}

pub struct QFontDatabase(pub P);
impl Clone for QFontDatabase { fn clone(&self) -> Self { if self.0.is_null() { return QFontDatabase(null_mut()); } QFontDatabase(unsafe { q_QFontDatabase_clone(self.0) }) } }
impl Drop for QFontDatabase { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QFontDatabase_drop(self.0) } } } }
impl QFontDatabase { fn lend(self) -> QFontDatabase { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QFontDatabase> for &QFontDatabase { fn p(&self) -> P { self.0 } }

impl QFontDatabase {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QFontDatabase { QFontDatabase(null_mut()) }
    pub fn new(a0: &QFontDatabase) -> QFontDatabase { QFontDatabase(unsafe { q_QFontDatabase_new(a0.0) }) }
    pub fn addApplicationFont(a0: &str) -> i64 { unsafe { q_QFontDatabase_addApplicationFont(a0.as_ptr(), a0.len()) } }
    pub fn bold(a0: &str, a1: &str) -> bool { unsafe { q_QFontDatabase_bold(a0.as_ptr(), a0.len(), a1.as_ptr(), a1.len()) != 0 } }
    pub fn font(a0: &str, a1: &str, a2: i64) -> QFont { QFont(unsafe { q_QFontDatabase_font(a0.as_ptr(), a0.len(), a1.as_ptr(), a1.len(), a2) }) }
}

pub struct QFontMetrics(pub P);
impl Clone for QFontMetrics { fn clone(&self) -> Self { if self.0.is_null() { return QFontMetrics(null_mut()); } QFontMetrics(unsafe { q_QFontMetrics_clone(self.0) }) } }
impl Drop for QFontMetrics { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QFontMetrics_drop(self.0) } } } }
impl QFontMetrics { fn lend(self) -> QFontMetrics { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QFontMetrics> for &QFontMetrics { fn p(&self) -> P { self.0 } }

impl QFontMetrics {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QFontMetrics { QFontMetrics(null_mut()) }
    pub fn height(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QFontMetrics_height(self.0) } }
    pub fn new(a0: &QFont) -> QFontMetrics { QFontMetrics(unsafe { q_QFontMetrics_new(a0.0) }) }
    pub fn new_FontMetrics(a0: &QFontMetrics) -> QFontMetrics { QFontMetrics(unsafe { q_QFontMetrics_new_FontMetrics(a0.0) }) }
    pub fn horizontalAdvance(&self, a0: &str) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QFontMetrics_horizontalAdvance(self.0, a0.as_ptr(), a0.len()) } }
    pub fn swap(&self, a0: &QFontMetrics) { if self.0.is_null() { return (); } unsafe { q_QFontMetrics_swap(self.0, a0.0); } }
    pub fn new_Font_PaintDevice(a0: &QFont, a1: &dyn PaintDevice) -> QFontMetrics { QFontMetrics(unsafe { q_QFontMetrics_new_Font_PaintDevice(a0.0, a1.device()) }) }
    pub fn horizontalAdvance_s_i(&self, a0: &str, a1: i64) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QFontMetrics_horizontalAdvance_s_i(self.0, a0.as_ptr(), a0.len(), a1) } }
    pub fn size(&self, a0: i64, a1: &str) -> QSize { if self.0.is_null() { return QSize(null_mut()); } QSize(unsafe { q_QFontMetrics_size(self.0, a0, a1.as_ptr(), a1.len()) }) }
    pub fn elidedText(&self, a0: &str, a1: i64, a2: i64) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QFontMetrics_elidedText(self.0, a0.as_ptr(), a0.len(), a1, a2) }) }
    pub fn size_i_s_i(&self, a0: i64, a1: &str, a2: i64) -> QSize { if self.0.is_null() { return QSize(null_mut()); } QSize(unsafe { q_QFontMetrics_size_i_s_i(self.0, a0, a1.as_ptr(), a1.len(), a2) }) }
    pub fn elidedText_s_TextElideMode_i_i(&self, a0: &str, a1: i64, a2: i64, a3: i64) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QFontMetrics_elidedText_s_TextElideMode_i_i(self.0, a0.as_ptr(), a0.len(), a1, a2, a3) }) }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QGuiApplication(pub P);
impl Ptr<QGuiApplication> for QGuiApplication { fn p(&self) -> P { self.0 } }
impl Ptr<QGuiApplication> for &QGuiApplication { fn p(&self) -> P { self.0 } }
impl Ptr<QCoreApplication> for QGuiApplication { fn p(&self) -> P { self.0 } }
impl Ptr<QCoreApplication> for &QGuiApplication { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QGuiApplication { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QGuiApplication { fn p(&self) -> P { self.0 } }
impl Default for QGuiApplication { fn default() -> Self { QGuiApplication(null_mut()) } }

impl std::ops::Deref for QGuiApplication { type Target = QCoreApplication; fn deref(&self) -> &QCoreApplication { unsafe { &*(self as *const QGuiApplication as *const QCoreApplication) } } }

impl QGuiApplication {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QGuiApplication { QGuiApplication(null_mut()) }
    pub fn sync() { unsafe { q_QGuiApplication_sync(); } }
    pub fn devicePixelRatio(&self) -> f64 { if !alive(self.0) { return 0.0; } unsafe { q_QGuiApplication_devicePixelRatio(self.0) } }
    pub fn exec() -> i64 { unsafe { q_QGuiApplication_exec() } }
    pub fn palette() -> QPalette { QPalette(unsafe { q_QGuiApplication_palette() }) }
    pub fn clipboard() -> QClipboard { QClipboard(unsafe { q_QGuiApplication_clipboard() }) }
    pub fn font() -> QFont { QFont(unsafe { q_QGuiApplication_font() }) }
    pub fn restoreOverrideCursor() { unsafe { q_QGuiApplication_restoreOverrideCursor(); } }
    pub fn screens() -> Vec<QScreen> { take_list(unsafe { q_QGuiApplication_screens() }).into_iter().map(QScreen).collect() }
    pub fn primaryScreen() -> QScreen { QScreen(unsafe { q_QGuiApplication_primaryScreen() }) }
    pub fn screenAt(a0: &QPoint) -> QScreen { QScreen(unsafe { q_QGuiApplication_screenAt(a0.0) }) }
    pub fn setWindowIcon(a0: &QIcon) { unsafe { q_QGuiApplication_setWindowIcon(a0.0); } }
    pub fn setLayoutDirection(a0: i64) { unsafe { q_QGuiApplication_setLayoutDirection(a0); } }
    pub fn setFont(a0: &QFont) { unsafe { q_QGuiApplication_setFont(a0.0); } }
    pub fn setOverrideCursor(a0: &QCursor) { unsafe { q_QGuiApplication_setOverrideCursor(a0.0); } }
    pub fn notify(&self, a0: impl Ptr<QObject>, a1: impl Ptr<QEvent>) -> bool { if !alive(self.0) { return false; } unsafe { q_QGuiApplication_notify(self.0, a0.p(), a1.p()) != 0 } }
    pub fn on_applicationStateChanged(&self, f: impl Fn(i64) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(a[0] as i64) }); unsafe { q_QGuiApplication_on_applicationStateChanged(self.0, null_mut(), d, c, r) } }
}

pub struct QIcon(pub P);
impl Clone for QIcon { fn clone(&self) -> Self { if self.0.is_null() { return QIcon(null_mut()); } QIcon(unsafe { q_QIcon_clone(self.0) }) } }
impl Drop for QIcon { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QIcon_drop(self.0) } } } }
impl QIcon { fn lend(self) -> QIcon { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QIcon> for &QIcon { fn p(&self) -> P { self.0 } }

impl QIcon {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QIcon { QIcon(null_mut()) }
    pub fn new() -> QIcon { QIcon(unsafe { q_QIcon_new() }) }
    pub fn name(&self) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QIcon_name(self.0) }) }
    pub fn isNull(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QIcon_isNull(self.0) != 0 } }
    pub fn new_Pixmap(a0: &QPixmap) -> QIcon { QIcon(unsafe { q_QIcon_new_Pixmap(a0.0) }) }
    pub fn new_Icon(a0: &QIcon) -> QIcon { QIcon(unsafe { q_QIcon_new_Icon(a0.0) }) }
    pub fn new_s(a0: &str) -> QIcon { QIcon(unsafe { q_QIcon_new_s(a0.as_ptr(), a0.len()) }) }
    pub fn swap(&self, a0: &QIcon) { if self.0.is_null() { return (); } unsafe { q_QIcon_swap(self.0, a0.0); } }
    pub fn addPixmap(&self, a0: &QPixmap) { if self.0.is_null() { return (); } unsafe { q_QIcon_addPixmap(self.0, a0.0); } }
    pub fn pixmap(&self, a0: &QSize) -> QPixmap { if self.0.is_null() { return QPixmap(null_mut()); } QPixmap(unsafe { q_QIcon_pixmap(self.0, a0.0) }) }
    pub fn pixmap_i(&self, a0: i64) -> QPixmap { if self.0.is_null() { return QPixmap(null_mut()); } QPixmap(unsafe { q_QIcon_pixmap_i(self.0, a0) }) }
    pub fn addPixmap_Pixmap_Mode(&self, a0: &QPixmap, a1: i64) { if self.0.is_null() { return (); } unsafe { q_QIcon_addPixmap_Pixmap_Mode(self.0, a0.0, a1); } }
    pub fn pixmap_Size_f(&self, a0: &QSize, a1: f64) -> QPixmap { if self.0.is_null() { return QPixmap(null_mut()); } QPixmap(unsafe { q_QIcon_pixmap_Size_f(self.0, a0.0, a1) }) }
    pub fn pixmap_Size_Mode(&self, a0: &QSize, a1: i64) -> QPixmap { if self.0.is_null() { return QPixmap(null_mut()); } QPixmap(unsafe { q_QIcon_pixmap_Size_Mode(self.0, a0.0, a1) }) }
    pub fn pixmap_i_i(&self, a0: i64, a1: i64) -> QPixmap { if self.0.is_null() { return QPixmap(null_mut()); } QPixmap(unsafe { q_QIcon_pixmap_i_i(self.0, a0, a1) }) }
    pub fn pixmap_i_Mode(&self, a0: i64, a1: i64) -> QPixmap { if self.0.is_null() { return QPixmap(null_mut()); } QPixmap(unsafe { q_QIcon_pixmap_i_Mode(self.0, a0, a1) }) }
    pub fn addPixmap_Pixmap_Mode_State(&self, a0: &QPixmap, a1: i64, a2: i64) { if self.0.is_null() { return (); } unsafe { q_QIcon_addPixmap_Pixmap_Mode_State(self.0, a0.0, a1, a2); } }
    pub fn pixmap_Size_f_Mode(&self, a0: &QSize, a1: f64, a2: i64) -> QPixmap { if self.0.is_null() { return QPixmap(null_mut()); } QPixmap(unsafe { q_QIcon_pixmap_Size_f_Mode(self.0, a0.0, a1, a2) }) }
    pub fn pixmap_Size_Mode_State(&self, a0: &QSize, a1: i64, a2: i64) -> QPixmap { if self.0.is_null() { return QPixmap(null_mut()); } QPixmap(unsafe { q_QIcon_pixmap_Size_Mode_State(self.0, a0.0, a1, a2) }) }
    pub fn pixmap_i_i_Mode(&self, a0: i64, a1: i64, a2: i64) -> QPixmap { if self.0.is_null() { return QPixmap(null_mut()); } QPixmap(unsafe { q_QIcon_pixmap_i_i_Mode(self.0, a0, a1, a2) }) }
    pub fn pixmap_i_Mode_State(&self, a0: i64, a1: i64, a2: i64) -> QPixmap { if self.0.is_null() { return QPixmap(null_mut()); } QPixmap(unsafe { q_QIcon_pixmap_i_Mode_State(self.0, a0, a1, a2) }) }
    pub fn pixmap_Size_f_Mode_State(&self, a0: &QSize, a1: f64, a2: i64, a3: i64) -> QPixmap { if self.0.is_null() { return QPixmap(null_mut()); } QPixmap(unsafe { q_QIcon_pixmap_Size_f_Mode_State(self.0, a0.0, a1, a2, a3) }) }
    pub fn pixmap_i_i_Mode_State(&self, a0: i64, a1: i64, a2: i64, a3: i64) -> QPixmap { if self.0.is_null() { return QPixmap(null_mut()); } QPixmap(unsafe { q_QIcon_pixmap_i_i_Mode_State(self.0, a0, a1, a2, a3) }) }
}

pub struct QImage(pub P);
impl Clone for QImage { fn clone(&self) -> Self { if self.0.is_null() { return QImage(null_mut()); } QImage(unsafe { q_QImage_clone(self.0) }) } }
impl Drop for QImage { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QImage_drop(self.0) } } } }
impl QImage { fn lend(self) -> QImage { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QImage> for &QImage { fn p(&self) -> P { self.0 } }

impl QImage {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QImage { QImage(null_mut()) }
    pub fn new() -> QImage { QImage(unsafe { q_QImage_new() }) }
    pub fn flip(&self) { if self.0.is_null() { return (); } unsafe { q_QImage_flip(self.0); } }
    pub fn devicePixelRatio(&self) -> f64 { if self.0.is_null() { return 0.0; } unsafe { q_QImage_devicePixelRatio(self.0) } }
    pub fn text(&self) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QImage_text(self.0) }) }
    pub fn rect(&self) -> QRect { if self.0.is_null() { return QRect(null_mut()); } QRect(unsafe { q_QImage_rect(self.0) }) }
    pub fn size(&self) -> QSize { if self.0.is_null() { return QSize(null_mut()); } QSize(unsafe { q_QImage_size(self.0) }) }
    pub fn height(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QImage_height(self.0) } }
    pub fn width(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QImage_width(self.0) } }
    pub fn format(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QImage_format(self.0) } }
    pub fn copy(&self) -> QImage { if self.0.is_null() { return QImage(null_mut()); } QImage(unsafe { q_QImage_copy(self.0) }) }
    pub fn isNull(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QImage_isNull(self.0) != 0 } }
    pub fn new_s(a0: &str) -> QImage { QImage(unsafe { q_QImage_new_s(a0.as_ptr(), a0.len()) }) }
    pub fn new_Image(a0: &QImage) -> QImage { QImage(unsafe { q_QImage_new_Image(a0.0) }) }
    pub fn flip_Orientation(&self, a0: i64) { if self.0.is_null() { return (); } unsafe { q_QImage_flip_Orientation(self.0, a0); } }
    pub fn pixelColor(&self, a0: &QPoint) -> QColor { if self.0.is_null() { return QColor(null_mut()); } QColor(unsafe { q_QImage_pixelColor(self.0, a0.0) }) }
    pub fn setDevicePixelRatio(&self, a0: f64) { if self.0.is_null() { return (); } unsafe { q_QImage_setDevicePixelRatio(self.0, a0); } }
    pub fn swap(&self, a0: &QImage) { if self.0.is_null() { return (); } unsafe { q_QImage_swap(self.0, a0.0); } }
    pub fn text_s(&self, a0: &str) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QImage_text_s(self.0, a0.as_ptr(), a0.len()) }) }
    pub fn setOffset(&self, a0: &QPoint) { if self.0.is_null() { return (); } unsafe { q_QImage_setOffset(self.0, a0.0); } }
    pub fn save(&self, a0: &str) -> bool { if self.0.is_null() { return false; } unsafe { q_QImage_save(self.0, a0.as_ptr(), a0.len()) != 0 } }
    pub fn save_IODevice(&self, a0: impl Ptr<QIODevice>) -> bool { if self.0.is_null() { return false; } unsafe { q_QImage_save_IODevice(self.0, a0.p()) != 0 } }
    pub fn loadFromData(&self, a0: &[u8]) -> bool { if self.0.is_null() { return false; } unsafe { q_QImage_loadFromData(self.0, a0.as_ptr(), a0.len()) != 0 } }
    pub fn load(&self, a0: &str) -> bool { if self.0.is_null() { return false; } unsafe { q_QImage_load(self.0, a0.as_ptr(), a0.len()) != 0 } }
    pub fn scaledToWidth(&self, a0: i64) -> QImage { if self.0.is_null() { return QImage(null_mut()); } QImage(unsafe { q_QImage_scaledToWidth(self.0, a0) }) }
    pub fn scaled(&self, a0: &QSize) -> QImage { if self.0.is_null() { return QImage(null_mut()); } QImage(unsafe { q_QImage_scaled(self.0, a0.0) }) }
    pub fn fill(&self, a0: i64) { if self.0.is_null() { return (); } unsafe { q_QImage_fill(self.0, a0); } }
    pub fn fill_GlobalColor(&self, a0: i64) { if self.0.is_null() { return (); } unsafe { q_QImage_fill_GlobalColor(self.0, a0); } }
    pub fn fill_Color(&self, a0: &QColor) { if self.0.is_null() { return (); } unsafe { q_QImage_fill_Color(self.0, a0.0); } }
    pub fn color(&self, a0: i64) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QImage_color(self.0, a0) } }
    pub fn copy_Rect(&self, a0: &QRect) -> QImage { if self.0.is_null() { return QImage(null_mut()); } QImage(unsafe { q_QImage_copy_Rect(self.0, a0.0) }) }
    pub fn new_Size_Format(a0: &QSize, a1: i64) -> QImage { QImage(unsafe { q_QImage_new_Size_Format(a0.0, a1) }) }
    pub fn new_s_s(a0: &str, a1: &str) -> QImage { QImage(unsafe { q_QImage_new_s_s(a0.as_ptr(), a0.len(), a1.as_ptr(), a1.len()) }) }
    pub fn pixelColor_i_i(&self, a0: i64, a1: i64) -> QColor { if self.0.is_null() { return QColor(null_mut()); } QColor(unsafe { q_QImage_pixelColor_i_i(self.0, a0, a1) }) }
    pub fn setText(&self, a0: &str, a1: &str) { if self.0.is_null() { return (); } unsafe { q_QImage_setText(self.0, a0.as_ptr(), a0.len(), a1.as_ptr(), a1.len()); } }
    pub fn save_s_s(&self, a0: &str, a1: &str) -> bool { if self.0.is_null() { return false; } unsafe { q_QImage_save_s_s(self.0, a0.as_ptr(), a0.len(), a1.as_ptr(), a1.len()) != 0 } }
    pub fn save_IODevice_s(&self, a0: impl Ptr<QIODevice>, a1: &str) -> bool { if self.0.is_null() { return false; } unsafe { q_QImage_save_IODevice_s(self.0, a0.p(), a1.as_ptr(), a1.len()) != 0 } }
    pub fn loadFromData_y_s(&self, a0: &[u8], a1: &str) -> bool { if self.0.is_null() { return false; } unsafe { q_QImage_loadFromData_y_s(self.0, a0.as_ptr(), a0.len(), a1.as_ptr(), a1.len()) != 0 } }
    pub fn load_IODevice_s(&self, a0: impl Ptr<QIODevice>, a1: &str) -> bool { if self.0.is_null() { return false; } unsafe { q_QImage_load_IODevice_s(self.0, a0.p(), a1.as_ptr(), a1.len()) != 0 } }
    pub fn load_s_s(&self, a0: &str, a1: &str) -> bool { if self.0.is_null() { return false; } unsafe { q_QImage_load_s_s(self.0, a0.as_ptr(), a0.len(), a1.as_ptr(), a1.len()) != 0 } }
    pub fn scaledToWidth_i_TransformationMode(&self, a0: i64, a1: i64) -> QImage { if self.0.is_null() { return QImage(null_mut()); } QImage(unsafe { q_QImage_scaledToWidth_i_TransformationMode(self.0, a0, a1) }) }
    pub fn scaled_i_i(&self, a0: i64, a1: i64) -> QImage { if self.0.is_null() { return QImage(null_mut()); } QImage(unsafe { q_QImage_scaled_i_i(self.0, a0, a1) }) }
    pub fn scaled_Size_AspectRatioMode(&self, a0: &QSize, a1: i64) -> QImage { if self.0.is_null() { return QImage(null_mut()); } QImage(unsafe { q_QImage_scaled_Size_AspectRatioMode(self.0, a0.0, a1) }) }
    pub fn setColor(&self, a0: i64, a1: i64) { if self.0.is_null() { return (); } unsafe { q_QImage_setColor(self.0, a0, a1); } }
    pub fn new_i_i_Format(a0: i64, a1: i64, a2: i64) -> QImage { QImage(unsafe { q_QImage_new_i_i_Format(a0, a1, a2) }) }
    pub fn save_s_s_i(&self, a0: &str, a1: &str, a2: i64) -> bool { if self.0.is_null() { return false; } unsafe { q_QImage_save_s_s_i(self.0, a0.as_ptr(), a0.len(), a1.as_ptr(), a1.len(), a2) != 0 } }
    pub fn save_IODevice_s_i(&self, a0: impl Ptr<QIODevice>, a1: &str, a2: i64) -> bool { if self.0.is_null() { return false; } unsafe { q_QImage_save_IODevice_s_i(self.0, a0.p(), a1.as_ptr(), a1.len(), a2) != 0 } }
    pub fn scaled_i_i_AspectRatioMode(&self, a0: i64, a1: i64, a2: i64) -> QImage { if self.0.is_null() { return QImage(null_mut()); } QImage(unsafe { q_QImage_scaled_i_i_AspectRatioMode(self.0, a0, a1, a2) }) }
    pub fn scaled_Size_AspectRatioMode_TransformationMode(&self, a0: &QSize, a1: i64, a2: i64) -> QImage { if self.0.is_null() { return QImage(null_mut()); } QImage(unsafe { q_QImage_scaled_Size_AspectRatioMode_TransformationMode(self.0, a0.0, a1, a2) }) }
    pub fn scaled_i_i_AspectRatioMode_TransformationMode(&self, a0: i64, a1: i64, a2: i64, a3: i64) -> QImage { if self.0.is_null() { return QImage(null_mut()); } QImage(unsafe { q_QImage_scaled_i_i_AspectRatioMode_TransformationMode(self.0, a0, a1, a2, a3) }) }
    pub fn copy_i_i_i_i(&self, a0: i64, a1: i64, a2: i64, a3: i64) -> QImage { if self.0.is_null() { return QImage(null_mut()); } QImage(unsafe { q_QImage_copy_i_i_i_i(self.0, a0, a1, a2, a3) }) }
}

pub struct QKeySequence(pub P);
impl Clone for QKeySequence { fn clone(&self) -> Self { if self.0.is_null() { return QKeySequence(null_mut()); } QKeySequence(unsafe { q_QKeySequence_clone(self.0) }) } }
impl Drop for QKeySequence { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QKeySequence_drop(self.0) } } } }
impl QKeySequence { fn lend(self) -> QKeySequence { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QKeySequence> for &QKeySequence { fn p(&self) -> P { self.0 } }

impl QKeySequence {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QKeySequence { QKeySequence(null_mut()) }
    pub fn new() -> QKeySequence { QKeySequence(unsafe { q_QKeySequence_new() }) }
    pub fn toString(&self) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QKeySequence_toString(self.0) }) }
    pub fn isEmpty(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QKeySequence_isEmpty(self.0) != 0 } }
    pub fn count(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QKeySequence_count(self.0) } }
    pub fn new_KeySequence(a0: &QKeySequence) -> QKeySequence { QKeySequence(unsafe { q_QKeySequence_new_KeySequence(a0.0) }) }
    pub fn new_StandardKey(a0: i64) -> QKeySequence { QKeySequence(unsafe { q_QKeySequence_new_StandardKey(a0) }) }
    pub fn new_s(a0: &str) -> QKeySequence { QKeySequence(unsafe { q_QKeySequence_new_s(a0.as_ptr(), a0.len()) }) }
    pub fn new_i(a0: i64) -> QKeySequence { QKeySequence(unsafe { q_QKeySequence_new_i(a0) }) }
    pub fn fromString(a0: &str) -> QKeySequence { QKeySequence(unsafe { q_QKeySequence_fromString(a0.as_ptr(), a0.len()) }) }
    pub fn toString_SequenceFormat(&self, a0: i64) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QKeySequence_toString_SequenceFormat(self.0, a0) }) }
    pub fn swap(&self, a0: &QKeySequence) { if self.0.is_null() { return (); } unsafe { q_QKeySequence_swap(self.0, a0.0); } }
    pub fn new_s_SequenceFormat(a0: &str, a1: i64) -> QKeySequence { QKeySequence(unsafe { q_QKeySequence_new_s_SequenceFormat(a0.as_ptr(), a0.len(), a1) }) }
    pub fn new_i_i(a0: i64, a1: i64) -> QKeySequence { QKeySequence(unsafe { q_QKeySequence_new_i_i(a0, a1) }) }
    pub fn fromString_s_SequenceFormat(a0: &str, a1: i64) -> QKeySequence { QKeySequence(unsafe { q_QKeySequence_fromString_s_SequenceFormat(a0.as_ptr(), a0.len(), a1) }) }
    pub fn new_i_i_i(a0: i64, a1: i64, a2: i64) -> QKeySequence { QKeySequence(unsafe { q_QKeySequence_new_i_i_i(a0, a1, a2) }) }
    pub fn new_i_i_i_i(a0: i64, a1: i64, a2: i64, a3: i64) -> QKeySequence { QKeySequence(unsafe { q_QKeySequence_new_i_i_i_i(a0, a1, a2, a3) }) }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QPagedPaintDevice(pub P);
impl Ptr<QPagedPaintDevice> for QPagedPaintDevice { fn p(&self) -> P { self.0 } }
impl Ptr<QPagedPaintDevice> for &QPagedPaintDevice { fn p(&self) -> P { self.0 } }
impl Ptr<QPaintDevice> for QPagedPaintDevice { fn p(&self) -> P { self.0 } }
impl Ptr<QPaintDevice> for &QPagedPaintDevice { fn p(&self) -> P { self.0 } }
impl Default for QPagedPaintDevice { fn default() -> Self { QPagedPaintDevice(null_mut()) } }

impl std::ops::Deref for QPagedPaintDevice { type Target = QPaintDevice; fn deref(&self) -> &QPaintDevice { unsafe { &*(self as *const QPagedPaintDevice as *const QPaintDevice) } } }

impl QPagedPaintDevice {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QPagedPaintDevice { QPagedPaintDevice(null_mut()) }
    pub fn delete(self) { if !self.0.is_null() { unsafe { q_QPagedPaintDevice_delete(self.0) } } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QPainter(pub P);
impl Ptr<QPainter> for QPainter { fn p(&self) -> P { self.0 } }
impl Ptr<QPainter> for &QPainter { fn p(&self) -> P { self.0 } }
impl Default for QPainter { fn default() -> Self { QPainter(null_mut()) } }

impl QPainter {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QPainter { QPainter(null_mut()) }
    pub fn new() -> QPainter { QPainter(unsafe { q_QPainter_new() }) }
    pub fn viewport(&self) -> QRect { if self.0.is_null() { return QRect(null_mut()); } QRect(unsafe { q_QPainter_viewport(self.0) }) }
    pub fn window(&self) -> QRect { if self.0.is_null() { return QRect(null_mut()); } QRect(unsafe { q_QPainter_window(self.0) }) }
    pub fn restore(&self) { if self.0.is_null() { return (); } unsafe { q_QPainter_restore(self.0); } }
    pub fn save(&self) { if self.0.is_null() { return (); } unsafe { q_QPainter_save(self.0); } }
    pub fn fontMetrics(&self) -> QFontMetrics { if self.0.is_null() { return QFontMetrics(null_mut()); } QFontMetrics(unsafe { q_QPainter_fontMetrics(self.0) }) }
    pub fn font(&self) -> QFont { if self.0.is_null() { return QFont(null_mut()); } QFont(unsafe { q_QPainter_font(self.0) }) }
    pub fn isActive(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QPainter_isActive(self.0) != 0 } }
    pub fn end(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QPainter_end(self.0) != 0 } }
    pub fn new_PaintDevice(a0: &dyn PaintDevice) -> QPainter { QPainter(unsafe { q_QPainter_new_PaintDevice(a0.device()) }) }
    pub fn setOpacity(&self, a0: f64) { if self.0.is_null() { return (); } unsafe { q_QPainter_setOpacity(self.0, a0); } }
    pub fn drawPoint(&self, a0: &QPointF) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawPoint(self.0, a0.0); } }
    pub fn drawPoint_Point(&self, a0: &QPoint) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawPoint_Point(self.0, a0.0); } }
    pub fn drawRect(&self, a0: &QRectF) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawRect(self.0, a0.0); } }
    pub fn drawRect_Rect(&self, a0: &QRect) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawRect_Rect(self.0, a0.0); } }
    pub fn setRenderHint(&self, a0: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_setRenderHint(self.0, a0); } }
    pub fn setLayoutDirection(&self, a0: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_setLayoutDirection(self.0, a0); } }
    pub fn drawPolygon(&self, a0: &QPolygonF) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawPolygon(self.0, a0.0); } }
    pub fn drawPolyline(&self, a0: &QPolygonF) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawPolyline(self.0, a0.0); } }
    pub fn drawEllipse(&self, a0: &QRectF) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawEllipse(self.0, a0.0); } }
    pub fn drawEllipse_Rect(&self, a0: &QRect) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawEllipse_Rect(self.0, a0.0); } }
    pub fn drawPath(&self, a0: &QPainterPath) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawPath(self.0, a0.0); } }
    pub fn translate(&self, a0: &QPointF) { if self.0.is_null() { return (); } unsafe { q_QPainter_translate(self.0, a0.0); } }
    pub fn translate_Point(&self, a0: &QPoint) { if self.0.is_null() { return (); } unsafe { q_QPainter_translate_Point(self.0, a0.0); } }
    pub fn rotate(&self, a0: f64) { if self.0.is_null() { return (); } unsafe { q_QPainter_rotate(self.0, a0); } }
    pub fn setClipping(&self, a0: bool) { if self.0.is_null() { return (); } unsafe { q_QPainter_setClipping(self.0, a0 as i32); } }
    pub fn setClipPath(&self, a0: &QPainterPath) { if self.0.is_null() { return (); } unsafe { q_QPainter_setClipPath(self.0, a0.0); } }
    pub fn setBrush(&self, a0: &QBrush) { if self.0.is_null() { return (); } unsafe { q_QPainter_setBrush(self.0, a0.0); } }
    pub fn setBrush_BrushStyle(&self, a0: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_setBrush_BrushStyle(self.0, a0); } }
    pub fn setPen(&self, a0: &QColor) { if self.0.is_null() { return (); } unsafe { q_QPainter_setPen(self.0, a0.0); } }
    pub fn setPen_Pen(&self, a0: &QPen) { if self.0.is_null() { return (); } unsafe { q_QPainter_setPen_Pen(self.0, a0.0); } }
    pub fn setPen_PenStyle(&self, a0: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_setPen_PenStyle(self.0, a0); } }
    pub fn setFont(&self, a0: &QFont) { if self.0.is_null() { return (); } unsafe { q_QPainter_setFont(self.0, a0.0); } }
    pub fn drawImage(&self, a0: &QRectF, a1: &QImage) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawImage(self.0, a0.0, a1.0); } }
    pub fn drawImage_Rect_Image(&self, a0: &QRect, a1: &QImage) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawImage_Rect_Image(self.0, a0.0, a1.0); } }
    pub fn drawImage_PointF_Image(&self, a0: &QPointF, a1: &QImage) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawImage_PointF_Image(self.0, a0.0, a1.0); } }
    pub fn drawImage_Point_Image(&self, a0: &QPoint, a1: &QImage) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawImage_Point_Image(self.0, a0.0, a1.0); } }
    pub fn drawPoint_i_i(&self, a0: i64, a1: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawPoint_i_i(self.0, a0, a1); } }
    pub fn drawLine(&self, a0: &QPoint, a1: &QPoint) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawLine(self.0, a0.0, a1.0); } }
    pub fn drawLine_PointF_PointF(&self, a0: &QPointF, a1: &QPointF) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawLine_PointF_PointF(self.0, a0.0, a1.0); } }
    pub fn setRenderHint_RenderHint_b(&self, a0: i64, a1: bool) { if self.0.is_null() { return (); } unsafe { q_QPainter_setRenderHint_RenderHint_b(self.0, a0, a1 as i32); } }
    pub fn fillRect(&self, a0: &QRectF, a1: &QBrush) { if self.0.is_null() { return (); } unsafe { q_QPainter_fillRect(self.0, a0.0, a1.0); } }
    pub fn fillRect_Rect_Brush(&self, a0: &QRect, a1: &QBrush) { if self.0.is_null() { return (); } unsafe { q_QPainter_fillRect_Rect_Brush(self.0, a0.0, a1.0); } }
    pub fn fillRect_RectF_Color(&self, a0: &QRectF, a1: &QColor) { if self.0.is_null() { return (); } unsafe { q_QPainter_fillRect_RectF_Color(self.0, a0.0, a1.0); } }
    pub fn fillRect_Rect_Color(&self, a0: &QRect, a1: &QColor) { if self.0.is_null() { return (); } unsafe { q_QPainter_fillRect_Rect_Color(self.0, a0.0, a1.0); } }
    pub fn fillRect_Rect_GlobalColor(&self, a0: &QRect, a1: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_fillRect_Rect_GlobalColor(self.0, a0.0, a1); } }
    pub fn fillRect_RectF_GlobalColor(&self, a0: &QRectF, a1: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_fillRect_RectF_GlobalColor(self.0, a0.0, a1); } }
    pub fn fillRect_Rect_BrushStyle(&self, a0: &QRect, a1: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_fillRect_Rect_BrushStyle(self.0, a0.0, a1); } }
    pub fn fillRect_RectF_BrushStyle(&self, a0: &QRectF, a1: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_fillRect_RectF_BrushStyle(self.0, a0.0, a1); } }
    pub fn fillRect_Rect_Preset(&self, a0: &QRect, a1: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_fillRect_Rect_Preset(self.0, a0.0, a1); } }
    pub fn fillRect_RectF_Preset(&self, a0: &QRectF, a1: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_fillRect_RectF_Preset(self.0, a0.0, a1); } }
    pub fn drawText(&self, a0: &QPointF, a1: &str) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawText(self.0, a0.0, a1.as_ptr(), a1.len()); } }
    pub fn drawText_RectF_s(&self, a0: &QRectF, a1: &str) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawText_RectF_s(self.0, a0.0, a1.as_ptr(), a1.len()); } }
    pub fn drawText_Point_s(&self, a0: &QPoint, a1: &str) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawText_Point_s(self.0, a0.0, a1.as_ptr(), a1.len()); } }
    pub fn drawPixmap(&self, a0: &QPointF, a1: &QPixmap) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawPixmap(self.0, a0.0, a1.0); } }
    pub fn drawPixmap_Point_Pixmap(&self, a0: &QPoint, a1: &QPixmap) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawPixmap_Point_Pixmap(self.0, a0.0, a1.0); } }
    pub fn drawPixmap_Rect_Pixmap(&self, a0: &QRect, a1: &QPixmap) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawPixmap_Rect_Pixmap(self.0, a0.0, a1.0); } }
    pub fn drawTiledPixmap(&self, a0: &QRectF, a1: &QPixmap) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawTiledPixmap(self.0, a0.0, a1.0); } }
    pub fn drawTiledPixmap_Rect_Pixmap(&self, a0: &QRect, a1: &QPixmap) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawTiledPixmap_Rect_Pixmap(self.0, a0.0, a1.0); } }
    pub fn drawPolygon_PolygonF_FillRule(&self, a0: &QPolygonF, a1: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawPolygon_PolygonF_FillRule(self.0, a0.0, a1); } }
    pub fn fillPath(&self, a0: &QPainterPath, a1: &QBrush) { if self.0.is_null() { return (); } unsafe { q_QPainter_fillPath(self.0, a0.0, a1.0); } }
    pub fn translate_f_f(&self, a0: f64, a1: f64) { if self.0.is_null() { return (); } unsafe { q_QPainter_translate_f_f(self.0, a0, a1); } }
    pub fn scale(&self, a0: f64, a1: f64) { if self.0.is_null() { return (); } unsafe { q_QPainter_scale(self.0, a0, a1); } }
    pub fn setClipPath_PainterPath_ClipOperation(&self, a0: &QPainterPath, a1: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_setClipPath_PainterPath_ClipOperation(self.0, a0.0, a1); } }
    pub fn drawRoundedRect(&self, a0: &QRectF, a1: f64, a2: f64) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawRoundedRect(self.0, a0.0, a1, a2); } }
    pub fn drawRoundedRect_Rect_f_f(&self, a0: &QRect, a1: f64, a2: f64) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawRoundedRect_Rect_f_f(self.0, a0.0, a1, a2); } }
    pub fn drawImage_RectF_Image_RectF(&self, a0: &QRectF, a1: &QImage, a2: &QRectF) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawImage_RectF_Image_RectF(self.0, a0.0, a1.0, a2.0); } }
    pub fn drawImage_Rect_Image_Rect(&self, a0: &QRect, a1: &QImage, a2: &QRect) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawImage_Rect_Image_Rect(self.0, a0.0, a1.0, a2.0); } }
    pub fn drawImage_PointF_Image_RectF(&self, a0: &QPointF, a1: &QImage, a2: &QRectF) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawImage_PointF_Image_RectF(self.0, a0.0, a1.0, a2.0); } }
    pub fn drawImage_Point_Image_Rect(&self, a0: &QPoint, a1: &QImage, a2: &QRect) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawImage_Point_Image_Rect(self.0, a0.0, a1.0, a2.0); } }
    pub fn drawImage_i_i_Image(&self, a0: i64, a1: i64, a2: &QImage) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawImage_i_i_Image(self.0, a0, a1, a2.0); } }
    pub fn drawText_RectF_i_s(&self, a0: &QRectF, a1: i64, a2: &str) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawText_RectF_i_s(self.0, a0.0, a1, a2.as_ptr(), a2.len()); } }
    pub fn drawText_Rect_i_s(&self, a0: &QRect, a1: i64, a2: &str) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawText_Rect_i_s(self.0, a0.0, a1, a2.as_ptr(), a2.len()); } }
    pub fn drawText_i_i_s(&self, a0: i64, a1: i64, a2: &str) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawText_i_i_s(self.0, a0, a1, a2.as_ptr(), a2.len()); } }
    pub fn drawPixmap_RectF_Pixmap_RectF(&self, a0: &QRectF, a1: &QPixmap, a2: &QRectF) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawPixmap_RectF_Pixmap_RectF(self.0, a0.0, a1.0, a2.0); } }
    pub fn drawPixmap_Rect_Pixmap_Rect(&self, a0: &QRect, a1: &QPixmap, a2: &QRect) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawPixmap_Rect_Pixmap_Rect(self.0, a0.0, a1.0, a2.0); } }
    pub fn drawPixmap_i_i_Pixmap(&self, a0: i64, a1: i64, a2: &QPixmap) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawPixmap_i_i_Pixmap(self.0, a0, a1, a2.0); } }
    pub fn drawPixmap_PointF_Pixmap_RectF(&self, a0: &QPointF, a1: &QPixmap, a2: &QRectF) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawPixmap_PointF_Pixmap_RectF(self.0, a0.0, a1.0, a2.0); } }
    pub fn drawPixmap_Point_Pixmap_Rect(&self, a0: &QPoint, a1: &QPixmap, a2: &QRect) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawPixmap_Point_Pixmap_Rect(self.0, a0.0, a1.0, a2.0); } }
    pub fn drawTiledPixmap_RectF_Pixmap_PointF(&self, a0: &QRectF, a1: &QPixmap, a2: &QPointF) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawTiledPixmap_RectF_Pixmap_PointF(self.0, a0.0, a1.0, a2.0); } }
    pub fn drawTiledPixmap_Rect_Pixmap_Point(&self, a0: &QRect, a1: &QPixmap, a2: &QPoint) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawTiledPixmap_Rect_Pixmap_Point(self.0, a0.0, a1.0, a2.0); } }
    pub fn drawArc(&self, a0: &QRectF, a1: i64, a2: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawArc(self.0, a0.0, a1, a2); } }
    pub fn drawArc_Rect_i_i(&self, a0: &QRect, a1: i64, a2: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawArc_Rect_i_i(self.0, a0.0, a1, a2); } }
    pub fn drawEllipse_PointF_f_f(&self, a0: &QPointF, a1: f64, a2: f64) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawEllipse_PointF_f_f(self.0, a0.0, a1, a2); } }
    pub fn drawEllipse_Point_i_i(&self, a0: &QPoint, a1: i64, a2: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawEllipse_Point_i_i(self.0, a0.0, a1, a2); } }
    pub fn drawRoundedRect_RectF_f_f_SizeMode(&self, a0: &QRectF, a1: f64, a2: f64, a3: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawRoundedRect_RectF_f_f_SizeMode(self.0, a0.0, a1, a2, a3); } }
    pub fn drawRoundedRect_Rect_f_f_SizeMode(&self, a0: &QRect, a1: f64, a2: f64, a3: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawRoundedRect_Rect_f_f_SizeMode(self.0, a0.0, a1, a2, a3); } }
    pub fn drawImage_RectF_Image_RectF_ImageConversionFlag(&self, a0: &QRectF, a1: &QImage, a2: &QRectF, a3: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawImage_RectF_Image_RectF_ImageConversionFlag(self.0, a0.0, a1.0, a2.0, a3); } }
    pub fn drawImage_Rect_Image_Rect_ImageConversionFlag(&self, a0: &QRect, a1: &QImage, a2: &QRect, a3: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawImage_Rect_Image_Rect_ImageConversionFlag(self.0, a0.0, a1.0, a2.0, a3); } }
    pub fn drawImage_PointF_Image_RectF_ImageConversionFlag(&self, a0: &QPointF, a1: &QImage, a2: &QRectF, a3: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawImage_PointF_Image_RectF_ImageConversionFlag(self.0, a0.0, a1.0, a2.0, a3); } }
    pub fn drawImage_Point_Image_Rect_ImageConversionFlag(&self, a0: &QPoint, a1: &QImage, a2: &QRect, a3: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawImage_Point_Image_Rect_ImageConversionFlag(self.0, a0.0, a1.0, a2.0, a3); } }
    pub fn drawImage_i_i_Image_i(&self, a0: i64, a1: i64, a2: &QImage, a3: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawImage_i_i_Image_i(self.0, a0, a1, a2.0, a3); } }
    pub fn drawRect_i_i_i_i(&self, a0: i64, a1: i64, a2: i64, a3: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawRect_i_i_i_i(self.0, a0, a1, a2, a3); } }
    pub fn drawLine_i_i_i_i(&self, a0: i64, a1: i64, a2: i64, a3: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawLine_i_i_i_i(self.0, a0, a1, a2, a3); } }
    pub fn drawEllipse_i_i_i_i(&self, a0: i64, a1: i64, a2: i64, a3: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawEllipse_i_i_i_i(self.0, a0, a1, a2, a3); } }
    pub fn drawImage_i_i_Image_i_i(&self, a0: i64, a1: i64, a2: &QImage, a3: i64, a4: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawImage_i_i_Image_i_i(self.0, a0, a1, a2.0, a3, a4); } }
    pub fn fillRect_i_i_i_i_Brush(&self, a0: i64, a1: i64, a2: i64, a3: i64, a4: &QBrush) { if self.0.is_null() { return (); } unsafe { q_QPainter_fillRect_i_i_i_i_Brush(self.0, a0, a1, a2, a3, a4.0); } }
    pub fn fillRect_i_i_i_i_Color(&self, a0: i64, a1: i64, a2: i64, a3: i64, a4: &QColor) { if self.0.is_null() { return (); } unsafe { q_QPainter_fillRect_i_i_i_i_Color(self.0, a0, a1, a2, a3, a4.0); } }
    pub fn fillRect_i_i_i_i_GlobalColor(&self, a0: i64, a1: i64, a2: i64, a3: i64, a4: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_fillRect_i_i_i_i_GlobalColor(self.0, a0, a1, a2, a3, a4); } }
    pub fn fillRect_i_i_i_i_BrushStyle(&self, a0: i64, a1: i64, a2: i64, a3: i64, a4: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_fillRect_i_i_i_i_BrushStyle(self.0, a0, a1, a2, a3, a4); } }
    pub fn fillRect_i_i_i_i_Preset(&self, a0: i64, a1: i64, a2: i64, a3: i64, a4: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_fillRect_i_i_i_i_Preset(self.0, a0, a1, a2, a3, a4); } }
    pub fn drawPixmap_i_i_i_i_Pixmap(&self, a0: i64, a1: i64, a2: i64, a3: i64, a4: &QPixmap) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawPixmap_i_i_i_i_Pixmap(self.0, a0, a1, a2, a3, a4.0); } }
    pub fn drawTiledPixmap_i_i_i_i_Pixmap(&self, a0: i64, a1: i64, a2: i64, a3: i64, a4: &QPixmap) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawTiledPixmap_i_i_i_i_Pixmap(self.0, a0, a1, a2, a3, a4.0); } }
    pub fn drawRoundedRect_i_i_i_i_f_f(&self, a0: i64, a1: i64, a2: i64, a3: i64, a4: f64, a5: f64) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawRoundedRect_i_i_i_i_f_f(self.0, a0, a1, a2, a3, a4, a5); } }
    pub fn drawImage_i_i_Image_i_i_i(&self, a0: i64, a1: i64, a2: &QImage, a3: i64, a4: i64, a5: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawImage_i_i_Image_i_i_i(self.0, a0, a1, a2.0, a3, a4, a5); } }
    pub fn drawText_i_i_i_i_i_s(&self, a0: i64, a1: i64, a2: i64, a3: i64, a4: i64, a5: &str) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawText_i_i_i_i_i_s(self.0, a0, a1, a2, a3, a4, a5.as_ptr(), a5.len()); } }
    pub fn drawTiledPixmap_i_i_i_i_Pixmap_i(&self, a0: i64, a1: i64, a2: i64, a3: i64, a4: &QPixmap, a5: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawTiledPixmap_i_i_i_i_Pixmap_i(self.0, a0, a1, a2, a3, a4.0, a5); } }
    pub fn drawArc_i_i_i_i_i_i(&self, a0: i64, a1: i64, a2: i64, a3: i64, a4: i64, a5: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawArc_i_i_i_i_i_i(self.0, a0, a1, a2, a3, a4, a5); } }
    pub fn drawRoundedRect_i_i_i_i_f_f_SizeMode(&self, a0: i64, a1: i64, a2: i64, a3: i64, a4: f64, a5: f64, a6: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawRoundedRect_i_i_i_i_f_f_SizeMode(self.0, a0, a1, a2, a3, a4, a5, a6); } }
    pub fn drawImage_i_i_Image_i_i_i_i(&self, a0: i64, a1: i64, a2: &QImage, a3: i64, a4: i64, a5: i64, a6: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawImage_i_i_Image_i_i_i_i(self.0, a0, a1, a2.0, a3, a4, a5, a6); } }
    pub fn drawPixmap_i_i_Pixmap_i_i_i_i(&self, a0: i64, a1: i64, a2: &QPixmap, a3: i64, a4: i64, a5: i64, a6: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawPixmap_i_i_Pixmap_i_i_i_i(self.0, a0, a1, a2.0, a3, a4, a5, a6); } }
    pub fn drawTiledPixmap_i_i_i_i_Pixmap_i_i(&self, a0: i64, a1: i64, a2: i64, a3: i64, a4: &QPixmap, a5: i64, a6: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawTiledPixmap_i_i_i_i_Pixmap_i_i(self.0, a0, a1, a2, a3, a4.0, a5, a6); } }
    pub fn drawImage_i_i_Image_i_i_i_i_ImageConversionFlag(&self, a0: i64, a1: i64, a2: &QImage, a3: i64, a4: i64, a5: i64, a6: i64, a7: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawImage_i_i_Image_i_i_i_i_ImageConversionFlag(self.0, a0, a1, a2.0, a3, a4, a5, a6, a7); } }
    pub fn drawPixmap_i_i_i_i_Pixmap_i_i_i_i(&self, a0: i64, a1: i64, a2: i64, a3: i64, a4: &QPixmap, a5: i64, a6: i64, a7: i64, a8: i64) { if self.0.is_null() { return (); } unsafe { q_QPainter_drawPixmap_i_i_i_i_Pixmap_i_i_i_i(self.0, a0, a1, a2, a3, a4.0, a5, a6, a7, a8); } }
    pub fn delete(self) { if !self.0.is_null() { unsafe { q_QPainter_delete(self.0) } } }
}

pub struct QPainterPath(pub P);
impl Clone for QPainterPath { fn clone(&self) -> Self { if self.0.is_null() { return QPainterPath(null_mut()); } QPainterPath(unsafe { q_QPainterPath_clone(self.0) }) } }
impl Drop for QPainterPath { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QPainterPath_drop(self.0) } } } }
impl QPainterPath { fn lend(self) -> QPainterPath { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QPainterPath> for &QPainterPath { fn p(&self) -> P { self.0 } }

impl QPainterPath {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QPainterPath { QPainterPath(null_mut()) }
    pub fn new() -> QPainterPath { QPainterPath(unsafe { q_QPainterPath_new() }) }
    pub fn clear(&self) { if self.0.is_null() { return (); } unsafe { q_QPainterPath_clear(self.0); } }
    pub fn simplified(&self) -> QPainterPath { if self.0.is_null() { return QPainterPath(null_mut()); } QPainterPath(unsafe { q_QPainterPath_simplified(self.0) }) }
    pub fn isEmpty(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QPainterPath_isEmpty(self.0) != 0 } }
    pub fn closeSubpath(&self) { if self.0.is_null() { return (); } unsafe { q_QPainterPath_closeSubpath(self.0); } }
    pub fn new_PointF(a0: &QPointF) -> QPainterPath { QPainterPath(unsafe { q_QPainterPath_new_PointF(a0.0) }) }
    pub fn new_PainterPath(a0: &QPainterPath) -> QPainterPath { QPainterPath(unsafe { q_QPainterPath_new_PainterPath(a0.0) }) }
    pub fn swap(&self, a0: &QPainterPath) { if self.0.is_null() { return (); } unsafe { q_QPainterPath_swap(self.0, a0.0); } }
    pub fn translate(&self, a0: &QPointF) { if self.0.is_null() { return (); } unsafe { q_QPainterPath_translate(self.0, a0.0); } }
    pub fn subtracted(&self, a0: &QPainterPath) -> QPainterPath { if self.0.is_null() { return QPainterPath(null_mut()); } QPainterPath(unsafe { q_QPainterPath_subtracted(self.0, a0.0) }) }
    pub fn setFillRule(&self, a0: i64) { if self.0.is_null() { return (); } unsafe { q_QPainterPath_setFillRule(self.0, a0); } }
    pub fn contains(&self, a0: &QPointF) -> bool { if self.0.is_null() { return false; } unsafe { q_QPainterPath_contains(self.0, a0.0) != 0 } }
    pub fn contains_RectF(&self, a0: &QRectF) -> bool { if self.0.is_null() { return false; } unsafe { q_QPainterPath_contains_RectF(self.0, a0.0) != 0 } }
    pub fn contains_PainterPath(&self, a0: &QPainterPath) -> bool { if self.0.is_null() { return false; } unsafe { q_QPainterPath_contains_PainterPath(self.0, a0.0) != 0 } }
    pub fn addPath(&self, a0: &QPainterPath) { if self.0.is_null() { return (); } unsafe { q_QPainterPath_addPath(self.0, a0.0); } }
    pub fn addEllipse(&self, a0: &QRectF) { if self.0.is_null() { return (); } unsafe { q_QPainterPath_addEllipse(self.0, a0.0); } }
    pub fn addRect(&self, a0: &QRectF) { if self.0.is_null() { return (); } unsafe { q_QPainterPath_addRect(self.0, a0.0); } }
    pub fn lineTo(&self, a0: &QPointF) { if self.0.is_null() { return (); } unsafe { q_QPainterPath_lineTo(self.0, a0.0); } }
    pub fn moveTo(&self, a0: &QPointF) { if self.0.is_null() { return (); } unsafe { q_QPainterPath_moveTo(self.0, a0.0); } }
    pub fn translate_f_f(&self, a0: f64, a1: f64) { if self.0.is_null() { return (); } unsafe { q_QPainterPath_translate_f_f(self.0, a0, a1); } }
    pub fn quadTo(&self, a0: &QPointF, a1: &QPointF) { if self.0.is_null() { return (); } unsafe { q_QPainterPath_quadTo(self.0, a0.0, a1.0); } }
    pub fn lineTo_f_f(&self, a0: f64, a1: f64) { if self.0.is_null() { return (); } unsafe { q_QPainterPath_lineTo_f_f(self.0, a0, a1); } }
    pub fn moveTo_f_f(&self, a0: f64, a1: f64) { if self.0.is_null() { return (); } unsafe { q_QPainterPath_moveTo_f_f(self.0, a0, a1); } }
    pub fn addRoundedRect(&self, a0: &QRectF, a1: f64, a2: f64) { if self.0.is_null() { return (); } unsafe { q_QPainterPath_addRoundedRect(self.0, a0.0, a1, a2); } }
    pub fn addEllipse_PointF_f_f(&self, a0: &QPointF, a1: f64, a2: f64) { if self.0.is_null() { return (); } unsafe { q_QPainterPath_addEllipse_PointF_f_f(self.0, a0.0, a1, a2); } }
    pub fn addRoundedRect_RectF_f_f_SizeMode(&self, a0: &QRectF, a1: f64, a2: f64, a3: i64) { if self.0.is_null() { return (); } unsafe { q_QPainterPath_addRoundedRect_RectF_f_f_SizeMode(self.0, a0.0, a1, a2, a3); } }
    pub fn addEllipse_f_f_f_f(&self, a0: f64, a1: f64, a2: f64, a3: f64) { if self.0.is_null() { return (); } unsafe { q_QPainterPath_addEllipse_f_f_f_f(self.0, a0, a1, a2, a3); } }
    pub fn addRect_f_f_f_f(&self, a0: f64, a1: f64, a2: f64, a3: f64) { if self.0.is_null() { return (); } unsafe { q_QPainterPath_addRect_f_f_f_f(self.0, a0, a1, a2, a3); } }
    pub fn quadTo_f_f_f_f(&self, a0: f64, a1: f64, a2: f64, a3: f64) { if self.0.is_null() { return (); } unsafe { q_QPainterPath_quadTo_f_f_f_f(self.0, a0, a1, a2, a3); } }
    pub fn addRoundedRect_f_f_f_f_f_f(&self, a0: f64, a1: f64, a2: f64, a3: f64, a4: f64, a5: f64) { if self.0.is_null() { return (); } unsafe { q_QPainterPath_addRoundedRect_f_f_f_f_f_f(self.0, a0, a1, a2, a3, a4, a5); } }
    pub fn addRoundedRect_f_f_f_f_f_f_SizeMode(&self, a0: f64, a1: f64, a2: f64, a3: f64, a4: f64, a5: f64, a6: i64) { if self.0.is_null() { return (); } unsafe { q_QPainterPath_addRoundedRect_f_f_f_f_f_f_SizeMode(self.0, a0, a1, a2, a3, a4, a5, a6); } }
}

pub struct QPalette(pub P);
impl Clone for QPalette { fn clone(&self) -> Self { if self.0.is_null() { return QPalette(null_mut()); } QPalette(unsafe { q_QPalette_clone(self.0) }) } }
impl Drop for QPalette { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QPalette_drop(self.0) } } } }
impl QPalette { fn lend(self) -> QPalette { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QPalette> for &QPalette { fn p(&self) -> P { self.0 } }

impl QPalette {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QPalette { QPalette(null_mut()) }
    pub fn new() -> QPalette { QPalette(unsafe { q_QPalette_new() }) }
    pub fn placeholderText(&self) -> QBrush { if self.0.is_null() { return QBrush(null_mut()); } QBrush(unsafe { q_QPalette_placeholderText(self.0) }) }
    pub fn link(&self) -> QBrush { if self.0.is_null() { return QBrush(null_mut()); } QBrush(unsafe { q_QPalette_link(self.0) }) }
    pub fn window(&self) -> QBrush { if self.0.is_null() { return QBrush(null_mut()); } QBrush(unsafe { q_QPalette_window(self.0) }) }
    pub fn text(&self) -> QBrush { if self.0.is_null() { return QBrush(null_mut()); } QBrush(unsafe { q_QPalette_text(self.0) }) }
    pub fn button(&self) -> QBrush { if self.0.is_null() { return QBrush(null_mut()); } QBrush(unsafe { q_QPalette_button(self.0) }) }
    pub fn new_Color(a0: &QColor) -> QPalette { QPalette(unsafe { q_QPalette_new_Color(a0.0) }) }
    pub fn new_GlobalColor(a0: i64) -> QPalette { QPalette(unsafe { q_QPalette_new_GlobalColor(a0) }) }
    pub fn new_Palette(a0: &QPalette) -> QPalette { QPalette(unsafe { q_QPalette_new_Palette(a0.0) }) }
    pub fn swap(&self, a0: &QPalette) { if self.0.is_null() { return (); } unsafe { q_QPalette_swap(self.0, a0.0); } }
    pub fn resolve(&self, a0: &QPalette) -> QPalette { if self.0.is_null() { return QPalette(null_mut()); } QPalette(unsafe { q_QPalette_resolve(self.0, a0.0) }) }
    pub fn color(&self, a0: i64) -> QColor { if self.0.is_null() { return QColor(null_mut()); } QColor(unsafe { q_QPalette_color(self.0, a0) }) }
    pub fn new_Color_Color(a0: &QColor, a1: &QColor) -> QPalette { QPalette(unsafe { q_QPalette_new_Color_Color(a0.0, a1.0) }) }
    pub fn setColor(&self, a0: i64, a1: &QColor) { if self.0.is_null() { return (); } unsafe { q_QPalette_setColor(self.0, a0, a1.0); } }
    pub fn setBrush(&self, a0: i64, a1: &QBrush) { if self.0.is_null() { return (); } unsafe { q_QPalette_setBrush(self.0, a0, a1.0); } }
    pub fn color_ColorGroup_ColorRole(&self, a0: i64, a1: i64) -> QColor { if self.0.is_null() { return QColor(null_mut()); } QColor(unsafe { q_QPalette_color_ColorGroup_ColorRole(self.0, a0, a1) }) }
    pub fn setColor_ColorGroup_ColorRole_Color(&self, a0: i64, a1: i64, a2: &QColor) { if self.0.is_null() { return (); } unsafe { q_QPalette_setColor_ColorGroup_ColorRole_Color(self.0, a0, a1, a2.0); } }
    pub fn setBrush_ColorGroup_ColorRole_Brush(&self, a0: i64, a1: i64, a2: &QBrush) { if self.0.is_null() { return (); } unsafe { q_QPalette_setBrush_ColorGroup_ColorRole_Brush(self.0, a0, a1, a2.0); } }
    pub fn new_Brush_Brush_Brush_Brush_Brush_Brush_Brush_Brush_Brush(a0: &QBrush, a1: &QBrush, a2: &QBrush, a3: &QBrush, a4: &QBrush, a5: &QBrush, a6: &QBrush, a7: &QBrush, a8: &QBrush) -> QPalette { QPalette(unsafe { q_QPalette_new_Brush_Brush_Brush_Brush_Brush_Brush_Brush_Brush_Brush(a0.0, a1.0, a2.0, a3.0, a4.0, a5.0, a6.0, a7.0, a8.0) }) }
}

pub struct QPen(pub P);
impl Clone for QPen { fn clone(&self) -> Self { if self.0.is_null() { return QPen(null_mut()); } QPen(unsafe { q_QPen_clone(self.0) }) } }
impl Drop for QPen { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QPen_drop(self.0) } } } }
impl QPen { fn lend(self) -> QPen { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QPen> for &QPen { fn p(&self) -> P { self.0 } }

impl QPen {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QPen { QPen(null_mut()) }
    pub fn new() -> QPen { QPen(unsafe { q_QPen_new() }) }
    pub fn color(&self) -> QColor { if self.0.is_null() { return QColor(null_mut()); } QColor(unsafe { q_QPen_color(self.0) }) }
    pub fn width(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QPen_width(self.0) } }
    pub fn style(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QPen_style(self.0) } }
    pub fn new_PenStyle(a0: i64) -> QPen { QPen(unsafe { q_QPen_new_PenStyle(a0) }) }
    pub fn new_Pen(a0: &QPen) -> QPen { QPen(unsafe { q_QPen_new_Pen(a0.0) }) }
    pub fn swap(&self, a0: &QPen) { if self.0.is_null() { return (); } unsafe { q_QPen_swap(self.0, a0.0); } }
    pub fn setBrush(&self, a0: &QBrush) { if self.0.is_null() { return (); } unsafe { q_QPen_setBrush(self.0, a0.0); } }
    pub fn setColor(&self, a0: &QColor) { if self.0.is_null() { return (); } unsafe { q_QPen_setColor(self.0, a0.0); } }
    pub fn setStyle(&self, a0: i64) { if self.0.is_null() { return (); } unsafe { q_QPen_setStyle(self.0, a0); } }
    pub fn new_Brush_f(a0: &QBrush, a1: f64) -> QPen { QPen(unsafe { q_QPen_new_Brush_f(a0.0, a1) }) }
    pub fn new_Brush_f_PenStyle(a0: &QBrush, a1: f64, a2: i64) -> QPen { QPen(unsafe { q_QPen_new_Brush_f_PenStyle(a0.0, a1, a2) }) }
    pub fn new_Brush_f_PenStyle_PenCapStyle(a0: &QBrush, a1: f64, a2: i64, a3: i64) -> QPen { QPen(unsafe { q_QPen_new_Brush_f_PenStyle_PenCapStyle(a0.0, a1, a2, a3) }) }
    pub fn new_Brush_f_PenStyle_PenCapStyle_PenJoinStyle(a0: &QBrush, a1: f64, a2: i64, a3: i64, a4: i64) -> QPen { QPen(unsafe { q_QPen_new_Brush_f_PenStyle_PenCapStyle_PenJoinStyle(a0.0, a1, a2, a3, a4) }) }
}

pub struct QPolygonF(pub P);
impl Clone for QPolygonF { fn clone(&self) -> Self { if self.0.is_null() { return QPolygonF(null_mut()); } QPolygonF(unsafe { q_QPolygonF_clone(self.0) }) } }
impl Drop for QPolygonF { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QPolygonF_drop(self.0) } } } }
impl QPolygonF { fn lend(self) -> QPolygonF { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QPolygonF> for &QPolygonF { fn p(&self) -> P { self.0 } }

impl QPolygonF {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QPolygonF { QPolygonF(null_mut()) }
    pub fn new() -> QPolygonF { QPolygonF(unsafe { q_QPolygonF_new() }) }
    pub fn size(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QPolygonF_size(self.0) } }
    pub fn last(&self) -> QPointF { if self.0.is_null() { return QPointF(null_mut()); } QPointF(unsafe { q_QPolygonF_last(self.0) }) }
    pub fn isEmpty(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QPolygonF_isEmpty(self.0) != 0 } }
    pub fn count(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QPolygonF_count(self.0) } }
    pub fn clear(&self) { if self.0.is_null() { return (); } unsafe { q_QPolygonF_clear(self.0); } }
    pub fn new_RectF(a0: &QRectF) -> QPolygonF { QPolygonF(unsafe { q_QPolygonF_new_RectF(a0.0) }) }
    pub fn new_PolygonF(a0: &QPolygonF) -> QPolygonF { QPolygonF(unsafe { q_QPolygonF_new_PolygonF(a0.0) }) }
    pub fn value(&self, a0: i64) -> QPointF { if self.0.is_null() { return QPointF(null_mut()); } QPointF(unsafe { q_QPolygonF_value(self.0, a0) }) }
    pub fn resize(&self, a0: i64) { if self.0.is_null() { return (); } unsafe { q_QPolygonF_resize(self.0, a0); } }
    pub fn remove(&self, a0: i64) { if self.0.is_null() { return (); } unsafe { q_QPolygonF_remove(self.0, a0); } }
    pub fn indexOf(&self, a0: &QPointF) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QPolygonF_indexOf(self.0, a0.0) } }
    pub fn fill(&self, a0: &QPointF) { if self.0.is_null() { return (); } unsafe { q_QPolygonF_fill(self.0, a0.0); } }
    pub fn count_PointF(&self, a0: &QPointF) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QPolygonF_count_PointF(self.0, a0.0) } }
    pub fn contains(&self, a0: &QPointF) -> bool { if self.0.is_null() { return false; } unsafe { q_QPolygonF_contains(self.0, a0.0) != 0 } }
    pub fn append(&self, a0: &QPointF) { if self.0.is_null() { return (); } unsafe { q_QPolygonF_append(self.0, a0.0); } }
    pub fn subtracted(&self, a0: &QPolygonF) -> QPolygonF { if self.0.is_null() { return QPolygonF(null_mut()); } QPolygonF(unsafe { q_QPolygonF_subtracted(self.0, a0.0) }) }
    pub fn translate(&self, a0: &QPointF) { if self.0.is_null() { return (); } unsafe { q_QPolygonF_translate(self.0, a0.0); } }
    pub fn swap(&self, a0: &QPolygonF) { if self.0.is_null() { return (); } unsafe { q_QPolygonF_swap(self.0, a0.0); } }
    pub fn value_i_PointF(&self, a0: i64, a1: &QPointF) -> QPointF { if self.0.is_null() { return QPointF(null_mut()); } QPointF(unsafe { q_QPolygonF_value_i_PointF(self.0, a0, a1.0) }) }
    pub fn replace(&self, a0: i64, a1: &QPointF) { if self.0.is_null() { return (); } unsafe { q_QPolygonF_replace(self.0, a0, a1.0); } }
    pub fn remove_i_i(&self, a0: i64, a1: i64) { if self.0.is_null() { return (); } unsafe { q_QPolygonF_remove_i_i(self.0, a0, a1); } }
    pub fn insert(&self, a0: i64, a1: &QPointF) { if self.0.is_null() { return (); } unsafe { q_QPolygonF_insert(self.0, a0, a1.0); } }
    pub fn indexOf_PointF_i(&self, a0: &QPointF, a1: i64) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QPolygonF_indexOf_PointF_i(self.0, a0.0, a1) } }
    pub fn fill_PointF_i(&self, a0: &QPointF, a1: i64) { if self.0.is_null() { return (); } unsafe { q_QPolygonF_fill_PointF_i(self.0, a0.0, a1); } }
    pub fn translate_f_f(&self, a0: f64, a1: f64) { if self.0.is_null() { return (); } unsafe { q_QPolygonF_translate_f_f(self.0, a0, a1); } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QScreen(pub P);
impl Ptr<QScreen> for QScreen { fn p(&self) -> P { self.0 } }
impl Ptr<QScreen> for &QScreen { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QScreen { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QScreen { fn p(&self) -> P { self.0 } }
impl Default for QScreen { fn default() -> Self { QScreen(null_mut()) } }

impl std::ops::Deref for QScreen { type Target = QObject; fn deref(&self) -> &QObject { unsafe { &*(self as *const QScreen as *const QObject) } } }

impl QScreen {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QScreen { QScreen(null_mut()) }
    pub fn model(&self) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QScreen_model(self.0) }) }
    pub fn devicePixelRatio(&self) -> f64 { if !alive(self.0) { return 0.0; } unsafe { q_QScreen_devicePixelRatio(self.0) } }
    pub fn refreshRate(&self) -> f64 { if !alive(self.0) { return 0.0; } unsafe { q_QScreen_refreshRate(self.0) } }
    pub fn grabWindow(&self) -> QPixmap { if !alive(self.0) { return QPixmap(null_mut()); } QPixmap(unsafe { q_QScreen_grabWindow(self.0) }) }
    pub fn orientation(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QScreen_orientation(self.0) } }
    pub fn availableGeometry(&self) -> QRect { if !alive(self.0) { return QRect(null_mut()); } QRect(unsafe { q_QScreen_availableGeometry(self.0) }) }
    pub fn geometry(&self) -> QRect { if !alive(self.0) { return QRect(null_mut()); } QRect(unsafe { q_QScreen_geometry(self.0) }) }
    pub fn size(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QScreen_size(self.0) }) }
    pub fn name(&self) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QScreen_name(self.0) }) }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QShortcut(pub P);
impl Ptr<QShortcut> for QShortcut { fn p(&self) -> P { self.0 } }
impl Ptr<QShortcut> for &QShortcut { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QShortcut { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QShortcut { fn p(&self) -> P { self.0 } }
impl Default for QShortcut { fn default() -> Self { QShortcut(null_mut()) } }

impl std::ops::Deref for QShortcut { type Target = QObject; fn deref(&self) -> &QObject { unsafe { &*(self as *const QShortcut as *const QObject) } } }

impl QShortcut {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QShortcut { QShortcut(null_mut()) }
    pub fn keys(&self) -> Vec<QKeySequence> { if !alive(self.0) { return Vec::new(); } take_list(unsafe { q_QShortcut_keys(self.0) }).into_iter().map(QKeySequence).collect() }
    pub fn context(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QShortcut_context(self.0) } }
    pub fn isEnabled(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QShortcut_isEnabled(self.0) != 0 } }
    pub fn key(&self) -> QKeySequence { if !alive(self.0) { return QKeySequence(null_mut()); } QKeySequence(unsafe { q_QShortcut_key(self.0) }) }
    pub fn setEnabled(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QShortcut_setEnabled(self.0, a0 as i32); } }
    pub fn on_activated(&self, f: impl Fn() + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f() }); unsafe { q_QShortcut_on_activated(self.0, null_mut(), d, c, r) } }
}

pub struct QTextCursor(pub P);
impl Clone for QTextCursor { fn clone(&self) -> Self { if self.0.is_null() { return QTextCursor(null_mut()); } QTextCursor(unsafe { q_QTextCursor_clone(self.0) }) } }
impl Drop for QTextCursor { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QTextCursor_drop(self.0) } } } }
impl QTextCursor { fn lend(self) -> QTextCursor { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QTextCursor> for &QTextCursor { fn p(&self) -> P { self.0 } }

impl QTextCursor {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QTextCursor { QTextCursor(null_mut()) }
    pub fn new() -> QTextCursor { QTextCursor(unsafe { q_QTextCursor_new() }) }
    pub fn selectedText(&self) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QTextCursor_selectedText(self.0) }) }
    pub fn clearSelection(&self) { if self.0.is_null() { return (); } unsafe { q_QTextCursor_clearSelection(self.0); } }
    pub fn position(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QTextCursor_position(self.0) } }
    pub fn isNull(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QTextCursor_isNull(self.0) != 0 } }
    pub fn new_TextDocument(a0: impl Ptr<QTextDocument>) -> QTextCursor { QTextCursor(unsafe { q_QTextCursor_new_TextDocument(a0.p()) }) }
    pub fn new_TextCursor(a0: &QTextCursor) -> QTextCursor { QTextCursor(unsafe { q_QTextCursor_new_TextCursor(a0.0) }) }
    pub fn swap(&self, a0: &QTextCursor) { if self.0.is_null() { return (); } unsafe { q_QTextCursor_swap(self.0, a0.0); } }
    pub fn select(&self, a0: i64) { if self.0.is_null() { return (); } unsafe { q_QTextCursor_select(self.0, a0); } }
    pub fn setPosition(&self, a0: i64) { if self.0.is_null() { return (); } unsafe { q_QTextCursor_setPosition(self.0, a0); } }
    pub fn setPosition_i_MoveMode(&self, a0: i64, a1: i64) { if self.0.is_null() { return (); } unsafe { q_QTextCursor_setPosition_i_MoveMode(self.0, a0, a1); } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QTextDocument(pub P);
impl Ptr<QTextDocument> for QTextDocument { fn p(&self) -> P { self.0 } }
impl Ptr<QTextDocument> for &QTextDocument { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QTextDocument { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QTextDocument { fn p(&self) -> P { self.0 } }
impl Default for QTextDocument { fn default() -> Self { QTextDocument(null_mut()) } }

impl std::ops::Deref for QTextDocument { type Target = QObject; fn deref(&self) -> &QObject { unsafe { &*(self as *const QTextDocument as *const QObject) } } }

impl QTextDocument {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QTextDocument { QTextDocument(null_mut()) }
    pub fn new() -> QTextDocument { QTextDocument(unsafe { q_QTextDocument_new() }) }
    pub fn adjustSize(&self) { if !alive(self.0) { return (); } unsafe { q_QTextDocument_adjustSize(self.0); } }
    pub fn setModified(&self) { if !alive(self.0) { return (); } unsafe { q_QTextDocument_setModified(self.0); } }
    pub fn isModified(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QTextDocument_isModified(self.0) != 0 } }
    pub fn toPlainText(&self) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QTextDocument_toPlainText(self.0) }) }
    pub fn clear(&self) { if !alive(self.0) { return (); } unsafe { q_QTextDocument_clear(self.0); } }
    pub fn isEmpty(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QTextDocument_isEmpty(self.0) != 0 } }
    pub fn new_Object(a0: impl Ptr<QObject>) -> QTextDocument { QTextDocument(unsafe { q_QTextDocument_new_Object(a0.p()) }) }
    pub fn new_s(a0: &str) -> QTextDocument { QTextDocument(unsafe { q_QTextDocument_new_s(a0.as_ptr(), a0.len()) }) }
    pub fn setModified_b(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QTextDocument_setModified_b(self.0, a0 as i32); } }
    pub fn print(&self, a0: impl Ptr<QPagedPaintDevice>) { if !alive(self.0) { return (); } unsafe { q_QTextDocument_print(self.0, a0.p()); } }
    pub fn find(&self, a0: &str) -> QTextCursor { if !alive(self.0) { return QTextCursor(null_mut()); } QTextCursor(unsafe { q_QTextDocument_find(self.0, a0.as_ptr(), a0.len()) }) }
    pub fn setPlainText(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QTextDocument_setPlainText(self.0, a0.as_ptr(), a0.len()); } }
    pub fn setHtml(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QTextDocument_setHtml(self.0, a0.as_ptr(), a0.len()); } }
    pub fn new_s_Object(a0: &str, a1: impl Ptr<QObject>) -> QTextDocument { QTextDocument(unsafe { q_QTextDocument_new_s_Object(a0.as_ptr(), a0.len(), a1.p()) }) }
    pub fn find_s_TextCursor(&self, a0: &str, a1: &QTextCursor) -> QTextCursor { if !alive(self.0) { return QTextCursor(null_mut()); } QTextCursor(unsafe { q_QTextDocument_find_s_TextCursor(self.0, a0.as_ptr(), a0.len(), a1.0) }) }
    pub fn find_s_i(&self, a0: &str, a1: i64) -> QTextCursor { if !alive(self.0) { return QTextCursor(null_mut()); } QTextCursor(unsafe { q_QTextDocument_find_s_i(self.0, a0.as_ptr(), a0.len(), a1) }) }
    pub fn find_s_TextCursor_FindFlag(&self, a0: &str, a1: &QTextCursor, a2: i64) -> QTextCursor { if !alive(self.0) { return QTextCursor(null_mut()); } QTextCursor(unsafe { q_QTextDocument_find_s_TextCursor_FindFlag(self.0, a0.as_ptr(), a0.len(), a1.0, a2) }) }
    pub fn find_s_i_FindFlag(&self, a0: &str, a1: i64, a2: i64) -> QTextCursor { if !alive(self.0) { return QTextCursor(null_mut()); } QTextCursor(unsafe { q_QTextDocument_find_s_i_FindFlag(self.0, a0.as_ptr(), a0.len(), a1, a2) }) }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QWidget(pub P);
impl Ptr<QWidget> for QWidget { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QWidget { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QWidget { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QWidget { fn p(&self) -> P { self.0 } }
impl Default for QWidget { fn default() -> Self { QWidget(null_mut()) } }

impl std::ops::Deref for QWidget { type Target = QObject; fn deref(&self) -> &QObject { unsafe { &*(self as *const QWidget as *const QObject) } } }

impl QWidget {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QWidget { QWidget(null_mut()) }
    pub fn new() -> QWidget { QWidget(unsafe { q_QWidget_new() }) }
    pub fn screen(&self) -> QScreen { if !alive(self.0) { return QScreen(null_mut()); } QScreen(unsafe { q_QWidget_screen(self.0) }) }
    pub fn grab(&self) -> QPixmap { if !alive(self.0) { return QPixmap(null_mut()); } QPixmap(unsafe { q_QWidget_grab(self.0) }) }
    pub fn graphicsEffect(&self) -> QGraphicsEffect { if !alive(self.0) { return QGraphicsEffect(null_mut()); } QGraphicsEffect(unsafe { q_QWidget_graphicsEffect(self.0) }) }
    pub fn parentWidget(&self) -> QWidget { if !alive(self.0) { return QWidget(null_mut()); } QWidget(unsafe { q_QWidget_parentWidget(self.0) }) }
    pub fn height(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QWidget_height(self.0) } }
    pub fn width(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QWidget_width(self.0) } }
    pub fn size(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QWidget_size(self.0) }) }
    pub fn geometry(&self) -> QRect { if !alive(self.0) { return QRect(null_mut()); } QRect(unsafe { q_QWidget_geometry(self.0) }) }
    pub fn rect(&self) -> QRect { if !alive(self.0) { return QRect(null_mut()); } QRect(unsafe { q_QWidget_rect(self.0) }) }
    pub fn isVisible(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QWidget_isVisible(self.0) != 0 } }
    pub fn underMouse(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QWidget_underMouse(self.0) != 0 } }
    pub fn fontMetrics(&self) -> QFontMetrics { if !alive(self.0) { return QFontMetrics(null_mut()); } QFontMetrics(unsafe { q_QWidget_fontMetrics(self.0) }) }
    pub fn font(&self) -> QFont { if !alive(self.0) { return QFont(null_mut()); } QFont(unsafe { q_QWidget_font(self.0) }) }
    pub fn isEnabled(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QWidget_isEnabled(self.0) != 0 } }
    pub fn windowFlags(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QWidget_windowFlags(self.0) } }
    pub fn ensurePolished(&self) { if !alive(self.0) { return (); } unsafe { q_QWidget_ensurePolished(self.0); } }
    pub fn actions(&self) -> Vec<QAction> { if !alive(self.0) { return Vec::new(); } take_list(unsafe { q_QWidget_actions(self.0) }).into_iter().map(QAction).collect() }
    pub fn updateGeometry(&self) { if !alive(self.0) { return (); } unsafe { q_QWidget_updateGeometry(self.0); } }
    pub fn layout(&self) -> QLayout { if !alive(self.0) { return QLayout(null_mut()); } QLayout(unsafe { q_QWidget_layout(self.0) }) }
    pub fn contentsRect(&self) -> QRect { if !alive(self.0) { return QRect(null_mut()); } QRect(unsafe { q_QWidget_contentsRect(self.0) }) }
    pub fn sizePolicy(&self) -> QSizePolicy { if !alive(self.0) { return QSizePolicy(null_mut()); } QSizePolicy(unsafe { q_QWidget_sizePolicy(self.0) }) }
    pub fn minimumSizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QWidget_minimumSizeHint(self.0) }) }
    pub fn sizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QWidget_sizeHint(self.0) }) }
    pub fn windowState(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QWidget_windowState(self.0) } }
    pub fn isFullScreen(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QWidget_isFullScreen(self.0) != 0 } }
    pub fn isMaximized(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QWidget_isMaximized(self.0) != 0 } }
    pub fn isMinimized(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QWidget_isMinimized(self.0) != 0 } }
    pub fn adjustSize(&self) { if !alive(self.0) { return (); } unsafe { q_QWidget_adjustSize(self.0); } }
    pub fn lower(&self) { if !alive(self.0) { return (); } unsafe { q_QWidget_lower(self.0); } }
    pub fn raise_(&self) { if !alive(self.0) { return (); } unsafe { q_QWidget_raise_(self.0); } }
    pub fn close(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QWidget_close(self.0) != 0 } }
    pub fn showNormal(&self) { if !alive(self.0) { return (); } unsafe { q_QWidget_showNormal(self.0); } }
    pub fn showFullScreen(&self) { if !alive(self.0) { return (); } unsafe { q_QWidget_showFullScreen(self.0); } }
    pub fn showMaximized(&self) { if !alive(self.0) { return (); } unsafe { q_QWidget_showMaximized(self.0); } }
    pub fn showMinimized(&self) { if !alive(self.0) { return (); } unsafe { q_QWidget_showMinimized(self.0); } }
    pub fn hide(&self) { if !alive(self.0) { return (); } unsafe { q_QWidget_hide(self.0); } }
    pub fn show(&self) { if !alive(self.0) { return (); } unsafe { q_QWidget_show(self.0); } }
    pub fn update(&self) { if !alive(self.0) { return (); } unsafe { q_QWidget_update(self.0); } }
    pub fn focusProxy(&self) -> QWidget { if !alive(self.0) { return QWidget(null_mut()); } QWidget(unsafe { q_QWidget_focusProxy(self.0) }) }
    pub fn hasFocus(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QWidget_hasFocus(self.0) != 0 } }
    pub fn activateWindow(&self) { if !alive(self.0) { return (); } unsafe { q_QWidget_activateWindow(self.0); } }
    pub fn isActiveWindow(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QWidget_isActiveWindow(self.0) != 0 } }
    pub fn setFocus(&self) { if !alive(self.0) { return (); } unsafe { q_QWidget_setFocus(self.0); } }
    pub fn unsetCursor(&self) { if !alive(self.0) { return (); } unsafe { q_QWidget_unsetCursor(self.0); } }
    pub fn palette(&self) -> QPalette { if !alive(self.0) { return QPalette(null_mut()); } QPalette(unsafe { q_QWidget_palette(self.0) }) }
    pub fn window(&self) -> QWidget { if !alive(self.0) { return QWidget(null_mut()); } QWidget(unsafe { q_QWidget_window(self.0) }) }
    pub fn pos(&self) -> QPoint { if !alive(self.0) { return QPoint(null_mut()); } QPoint(unsafe { q_QWidget_pos(self.0) }) }
    pub fn y(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QWidget_y(self.0) } }
    pub fn x(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QWidget_x(self.0) } }
    pub fn normalGeometry(&self) -> QRect { if !alive(self.0) { return QRect(null_mut()); } QRect(unsafe { q_QWidget_normalGeometry(self.0) }) }
    pub fn style(&self) -> QStyle { if !alive(self.0) { return QStyle(null_mut()); } QStyle(unsafe { q_QWidget_style(self.0) }) }
    pub fn new_Widget(a0: impl Ptr<QWidget>) -> QWidget { QWidget(unsafe { q_QWidget_new_Widget(a0.p()) }) }
    pub fn setWindowFlag(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QWidget_setWindowFlag(self.0, a0); } }
    pub fn grab_Rect(&self, a0: &QRect) -> QPixmap { if !alive(self.0) { return QPixmap(null_mut()); } QPixmap(unsafe { q_QWidget_grab_Rect(self.0, a0.0) }) }
    pub fn setGraphicsEffect(&self, a0: impl Ptr<QGraphicsEffect>) { if !alive(self.0) { return (); } unsafe { q_QWidget_setGraphicsEffect(self.0, a0.p()); } }
    pub fn render(&self, a0: &dyn PaintDevice) { if !alive(self.0) { return (); } unsafe { q_QWidget_render(self.0, a0.device()); } }
    pub fn render_Painter(&self, a0: impl Ptr<QPainter>) { if !alive(self.0) { return (); } unsafe { q_QWidget_render_Painter(self.0, a0.p()); } }
    pub fn setStyleSheet(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QWidget_setStyleSheet(self.0, a0.as_ptr(), a0.len()); } }
    pub fn setAutoFillBackground(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QWidget_setAutoFillBackground(self.0, a0 as i32); } }
    pub fn testAttribute(&self, a0: i64) -> bool { if !alive(self.0) { return false; } unsafe { q_QWidget_testAttribute(self.0, a0) != 0 } }
    pub fn setMouseTracking(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QWidget_setMouseTracking(self.0, a0 as i32); } }
    pub fn isAncestorOf(&self, a0: impl Ptr<QWidget>) -> bool { if !alive(self.0) { return false; } unsafe { q_QWidget_isAncestorOf(self.0, a0.p()) != 0 } }
    pub fn setAttribute(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QWidget_setAttribute(self.0, a0); } }
    pub fn setWindowFlags(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QWidget_setWindowFlags(self.0, a0); } }
    pub fn addAction(&self, a0: &str) -> QAction { if !alive(self.0) { return QAction(null_mut()); } QAction(unsafe { q_QWidget_addAction(self.0, a0.as_ptr(), a0.len()) }) }
    pub fn addAction_Action(&self, a0: impl Ptr<QAction>) { if !alive(self.0) { return (); } unsafe { q_QWidget_addAction_Action(self.0, a0.p()); } }
    pub fn setAcceptDrops(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QWidget_setAcceptDrops(self.0, a0 as i32); } }
    pub fn setParent(&self, a0: impl Ptr<QWidget>) { if !alive(self.0) { return (); } unsafe { q_QWidget_setParent(self.0, a0.p()); } }
    pub fn setLayout(&self, a0: impl Ptr<QLayout>) { if !alive(self.0) { return (); } unsafe { q_QWidget_setLayout(self.0, a0.p()); } }
    pub fn setSizePolicy(&self, a0: &QSizePolicy) { if !alive(self.0) { return (); } unsafe { q_QWidget_setSizePolicy(self.0, a0.0); } }
    pub fn setWindowState(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QWidget_setWindowState(self.0, a0); } }
    pub fn isVisibleTo(&self, a0: impl Ptr<QWidget>) -> bool { if !alive(self.0) { return false; } unsafe { q_QWidget_isVisibleTo(self.0, a0.p()) != 0 } }
    pub fn setGeometry(&self, a0: &QRect) { if !alive(self.0) { return (); } unsafe { q_QWidget_setGeometry(self.0, a0.0); } }
    pub fn resize(&self, a0: &QSize) { if !alive(self.0) { return (); } unsafe { q_QWidget_resize(self.0, a0.0); } }
    pub fn move_(&self, a0: &QPoint) { if !alive(self.0) { return (); } unsafe { q_QWidget_move(self.0, a0.0); } }
    pub fn setVisible(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QWidget_setVisible(self.0, a0 as i32); } }
    pub fn update_Rect(&self, a0: &QRect) { if !alive(self.0) { return (); } unsafe { q_QWidget_update_Rect(self.0, a0.0); } }
    pub fn setContextMenuPolicy(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QWidget_setContextMenuPolicy(self.0, a0); } }
    pub fn setFocusPolicy(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QWidget_setFocusPolicy(self.0, a0); } }
    pub fn setFocus_FocusReason(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QWidget_setFocus_FocusReason(self.0, a0); } }
    pub fn setLayoutDirection(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QWidget_setLayoutDirection(self.0, a0); } }
    pub fn setToolTip(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QWidget_setToolTip(self.0, a0.as_ptr(), a0.len()); } }
    pub fn setWindowIcon(&self, a0: &QIcon) { if !alive(self.0) { return (); } unsafe { q_QWidget_setWindowIcon(self.0, a0.0); } }
    pub fn setWindowTitle(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QWidget_setWindowTitle(self.0, a0.as_ptr(), a0.len()); } }
    pub fn setCursor(&self, a0: &QCursor) { if !alive(self.0) { return (); } unsafe { q_QWidget_setCursor(self.0, a0.0); } }
    pub fn setFont(&self, a0: &QFont) { if !alive(self.0) { return (); } unsafe { q_QWidget_setFont(self.0, a0.0); } }
    pub fn mapFromGlobal(&self, a0: &QPoint) -> QPoint { if !alive(self.0) { return QPoint(null_mut()); } QPoint(unsafe { q_QWidget_mapFromGlobal(self.0, a0.0) }) }
    pub fn mapFromGlobal_PointF(&self, a0: &QPointF) -> QPointF { if !alive(self.0) { return QPointF(null_mut()); } QPointF(unsafe { q_QWidget_mapFromGlobal_PointF(self.0, a0.0) }) }
    pub fn mapToGlobal(&self, a0: &QPoint) -> QPoint { if !alive(self.0) { return QPoint(null_mut()); } QPoint(unsafe { q_QWidget_mapToGlobal(self.0, a0.0) }) }
    pub fn mapToGlobal_PointF(&self, a0: &QPointF) -> QPointF { if !alive(self.0) { return QPointF(null_mut()); } QPointF(unsafe { q_QWidget_mapToGlobal_PointF(self.0, a0.0) }) }
    pub fn setFixedHeight(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QWidget_setFixedHeight(self.0, a0); } }
    pub fn setFixedWidth(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QWidget_setFixedWidth(self.0, a0); } }
    pub fn setFixedSize(&self, a0: &QSize) { if !alive(self.0) { return (); } unsafe { q_QWidget_setFixedSize(self.0, a0.0); } }
    pub fn setMaximumHeight(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QWidget_setMaximumHeight(self.0, a0); } }
    pub fn setMaximumWidth(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QWidget_setMaximumWidth(self.0, a0); } }
    pub fn setMinimumHeight(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QWidget_setMinimumHeight(self.0, a0); } }
    pub fn setMinimumWidth(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QWidget_setMinimumWidth(self.0, a0); } }
    pub fn setMinimumSize(&self, a0: &QSize) { if !alive(self.0) { return (); } unsafe { q_QWidget_setMinimumSize(self.0, a0.0); } }
    pub fn setEnabled(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QWidget_setEnabled(self.0, a0 as i32); } }
    pub fn setStyle(&self, a0: impl Ptr<QStyle>) { if !alive(self.0) { return (); } unsafe { q_QWidget_setStyle(self.0, a0.p()); } }
    pub fn new_Widget_WindowType(a0: impl Ptr<QWidget>, a1: i64) -> QWidget { QWidget(unsafe { q_QWidget_new_Widget_WindowType(a0.p(), a1) }) }
    pub fn setWindowFlag_WindowType_b(&self, a0: i64, a1: bool) { if !alive(self.0) { return (); } unsafe { q_QWidget_setWindowFlag_WindowType_b(self.0, a0, a1 as i32); } }
    pub fn render_PaintDevice_Point(&self, a0: &dyn PaintDevice, a1: &QPoint) { if !alive(self.0) { return (); } unsafe { q_QWidget_render_PaintDevice_Point(self.0, a0.device(), a1.0); } }
    pub fn render_Painter_Point(&self, a0: impl Ptr<QPainter>, a1: &QPoint) { if !alive(self.0) { return (); } unsafe { q_QWidget_render_Painter_Point(self.0, a0.p(), a1.0); } }
    pub fn setAttribute_WidgetAttribute_b(&self, a0: i64, a1: bool) { if !alive(self.0) { return (); } unsafe { q_QWidget_setAttribute_WidgetAttribute_b(self.0, a0, a1 as i32); } }
    pub fn addAction_Icon_s(&self, a0: &QIcon, a1: &str) -> QAction { if !alive(self.0) { return QAction(null_mut()); } QAction(unsafe { q_QWidget_addAction_Icon_s(self.0, a0.0, a1.as_ptr(), a1.len()) }) }
    pub fn addAction_s_KeySequence(&self, a0: &str, a1: &QKeySequence) -> QAction { if !alive(self.0) { return QAction(null_mut()); } QAction(unsafe { q_QWidget_addAction_s_KeySequence(self.0, a0.as_ptr(), a0.len(), a1.0) }) }
    pub fn addAction_s_cb(&self, a0: &str, a1: impl Fn() + 'static) -> QAction { if !alive(self.0) { return QAction(null_mut()); } let (d1, f1, r1) = pack_cb(move |a: &[u64]| { let _ = a; a1() }); QAction(unsafe { q_QWidget_addAction_s_cb(self.0, a0.as_ptr(), a0.len(), d1, f1, r1) }) }
    pub fn scroll(&self, a0: i64, a1: i64) { if !alive(self.0) { return (); } unsafe { q_QWidget_scroll(self.0, a0, a1); } }
    pub fn setParent_Widget_WindowType(&self, a0: impl Ptr<QWidget>, a1: i64) { if !alive(self.0) { return (); } unsafe { q_QWidget_setParent_Widget_WindowType(self.0, a0.p(), a1); } }
    pub fn setSizePolicy_Policy_Policy(&self, a0: i64, a1: i64) { if !alive(self.0) { return (); } unsafe { q_QWidget_setSizePolicy_Policy_Policy(self.0, a0, a1); } }
    pub fn resize_i_i(&self, a0: i64, a1: i64) { if !alive(self.0) { return (); } unsafe { q_QWidget_resize_i_i(self.0, a0, a1); } }
    pub fn move_i_i(&self, a0: i64, a1: i64) { if !alive(self.0) { return (); } unsafe { q_QWidget_move_i_i(self.0, a0, a1); } }
    pub fn mapFrom(&self, a0: impl Ptr<QWidget>, a1: &QPoint) -> QPoint { if !alive(self.0) { return QPoint(null_mut()); } QPoint(unsafe { q_QWidget_mapFrom(self.0, a0.p(), a1.0) }) }
    pub fn mapFrom_Widget_PointF(&self, a0: impl Ptr<QWidget>, a1: &QPointF) -> QPointF { if !alive(self.0) { return QPointF(null_mut()); } QPointF(unsafe { q_QWidget_mapFrom_Widget_PointF(self.0, a0.p(), a1.0) }) }
    pub fn mapTo(&self, a0: impl Ptr<QWidget>, a1: &QPoint) -> QPoint { if !alive(self.0) { return QPoint(null_mut()); } QPoint(unsafe { q_QWidget_mapTo(self.0, a0.p(), a1.0) }) }
    pub fn mapTo_Widget_PointF(&self, a0: impl Ptr<QWidget>, a1: &QPointF) -> QPointF { if !alive(self.0) { return QPointF(null_mut()); } QPointF(unsafe { q_QWidget_mapTo_Widget_PointF(self.0, a0.p(), a1.0) }) }
    pub fn setFixedSize_i_i(&self, a0: i64, a1: i64) { if !alive(self.0) { return (); } unsafe { q_QWidget_setFixedSize_i_i(self.0, a0, a1); } }
    pub fn setMinimumSize_i_i(&self, a0: i64, a1: i64) { if !alive(self.0) { return (); } unsafe { q_QWidget_setMinimumSize_i_i(self.0, a0, a1); } }
    pub fn addAction_Icon_s_cb(&self, a0: &QIcon, a1: &str, a2: impl Fn() + 'static) -> QAction { if !alive(self.0) { return QAction(null_mut()); } let (d2, f2, r2) = pack_cb(move |a: &[u64]| { let _ = a; a2() }); QAction(unsafe { q_QWidget_addAction_Icon_s_cb(self.0, a0.0, a1.as_ptr(), a1.len(), d2, f2, r2) }) }
    pub fn addAction_Icon_s_KeySequence(&self, a0: &QIcon, a1: &str, a2: &QKeySequence) -> QAction { if !alive(self.0) { return QAction(null_mut()); } QAction(unsafe { q_QWidget_addAction_Icon_s_KeySequence(self.0, a0.0, a1.as_ptr(), a1.len(), a2.0) }) }
    pub fn addAction_s_KeySequence_cb(&self, a0: &str, a1: &QKeySequence, a2: impl Fn() + 'static) -> QAction { if !alive(self.0) { return QAction(null_mut()); } let (d2, f2, r2) = pack_cb(move |a: &[u64]| { let _ = a; a2() }); QAction(unsafe { q_QWidget_addAction_s_KeySequence_cb(self.0, a0.as_ptr(), a0.len(), a1.0, d2, f2, r2) }) }
    pub fn scroll_i_i_Rect(&self, a0: i64, a1: i64, a2: &QRect) { if !alive(self.0) { return (); } unsafe { q_QWidget_scroll_i_i_Rect(self.0, a0, a1, a2.0); } }
    pub fn addAction_Icon_s_KeySequence_cb(&self, a0: &QIcon, a1: &str, a2: &QKeySequence, a3: impl Fn() + 'static) -> QAction { if !alive(self.0) { return QAction(null_mut()); } let (d3, f3, r3) = pack_cb(move |a: &[u64]| { let _ = a; a3() }); QAction(unsafe { q_QWidget_addAction_Icon_s_KeySequence_cb(self.0, a0.0, a1.as_ptr(), a1.len(), a2.0, d3, f3, r3) }) }
    pub fn setContentsMargins(&self, a0: i64, a1: i64, a2: i64, a3: i64) { if !alive(self.0) { return (); } unsafe { q_QWidget_setContentsMargins(self.0, a0, a1, a2, a3); } }
    pub fn setGeometry_i_i_i_i(&self, a0: i64, a1: i64, a2: i64, a3: i64) { if !alive(self.0) { return (); } unsafe { q_QWidget_setGeometry_i_i_i_i(self.0, a0, a1, a2, a3); } }
    pub fn update_i_i_i_i(&self, a0: i64, a1: i64, a2: i64, a3: i64) { if !alive(self.0) { return (); } unsafe { q_QWidget_update_i_i_i_i(self.0, a0, a1, a2, a3); } }
    pub fn on_customContextMenuRequested(&self, f: impl Fn(QPoint) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(QPoint(a[0] as P).lend()) }); unsafe { q_QWidget_on_customContextMenuRequested(self.0, null_mut(), d, c, r) } }
    /// Przesłonięcie `changeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_changeEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWidget_v_changeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().changeEvent(…)`.
    pub fn base_changeEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QWidget_v_changeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `hideEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_hideEvent(&self, f: impl Fn(QHideEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QHideEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWidget_v_hideEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().hideEvent(…)`.
    pub fn base_hideEvent(&self, a0: impl Ptr<QHideEvent>) { unsafe { q_QWidget_v_hideEvent(self.0, a0.p()); } }
    /// Przesłonięcie `showEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_showEvent(&self, f: impl Fn(QShowEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QShowEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWidget_v_showEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().showEvent(…)`.
    pub fn base_showEvent(&self, a0: impl Ptr<QShowEvent>) { unsafe { q_QWidget_v_showEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dropEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dropEvent(&self, f: impl Fn(QDropEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDropEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWidget_v_dropEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dropEvent(…)`.
    pub fn base_dropEvent(&self, a0: impl Ptr<QDropEvent>) { unsafe { q_QWidget_v_dropEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragLeaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragLeaveEvent(&self, f: impl Fn(QDragLeaveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragLeaveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWidget_v_dragLeaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragLeaveEvent(…)`.
    pub fn base_dragLeaveEvent(&self, a0: impl Ptr<QDragLeaveEvent>) { unsafe { q_QWidget_v_dragLeaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragMoveEvent(&self, f: impl Fn(QDragMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWidget_v_dragMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragMoveEvent(…)`.
    pub fn base_dragMoveEvent(&self, a0: impl Ptr<QDragMoveEvent>) { unsafe { q_QWidget_v_dragMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragEnterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragEnterEvent(&self, f: impl Fn(QDragEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWidget_v_dragEnterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragEnterEvent(…)`.
    pub fn base_dragEnterEvent(&self, a0: impl Ptr<QDragEnterEvent>) { unsafe { q_QWidget_v_dragEnterEvent(self.0, a0.p()); } }
    /// Przesłonięcie `contextMenuEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_contextMenuEvent(&self, f: impl Fn(QContextMenuEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QContextMenuEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWidget_v_contextMenuEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().contextMenuEvent(…)`.
    pub fn base_contextMenuEvent(&self, a0: impl Ptr<QContextMenuEvent>) { unsafe { q_QWidget_v_contextMenuEvent(self.0, a0.p()); } }
    /// Przesłonięcie `closeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_closeEvent(&self, f: impl Fn(QCloseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QCloseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWidget_v_closeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().closeEvent(…)`.
    pub fn base_closeEvent(&self, a0: impl Ptr<QCloseEvent>) { unsafe { q_QWidget_v_closeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `resizeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_resizeEvent(&self, f: impl Fn(QResizeEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QResizeEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWidget_v_resizeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().resizeEvent(…)`.
    pub fn base_resizeEvent(&self, a0: impl Ptr<QResizeEvent>) { unsafe { q_QWidget_v_resizeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `moveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_moveEvent(&self, f: impl Fn(QMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWidget_v_moveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().moveEvent(…)`.
    pub fn base_moveEvent(&self, a0: impl Ptr<QMoveEvent>) { unsafe { q_QWidget_v_moveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `paintEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_paintEvent(&self, f: impl Fn(QPaintEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QPaintEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWidget_v_paintEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().paintEvent(…)`.
    pub fn base_paintEvent(&self, a0: impl Ptr<QPaintEvent>) { unsafe { q_QWidget_v_paintEvent(self.0, a0.p()); } }
    /// Przesłonięcie `leaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_leaveEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWidget_v_leaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().leaveEvent(…)`.
    pub fn base_leaveEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QWidget_v_leaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `enterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_enterEvent(&self, f: impl Fn(QEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWidget_v_enterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().enterEvent(…)`.
    pub fn base_enterEvent(&self, a0: impl Ptr<QEnterEvent>) { unsafe { q_QWidget_v_enterEvent(self.0, a0.p()); } }
    /// Przesłonięcie `keyPressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_keyPressEvent(&self, f: impl Fn(QKeyEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QKeyEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWidget_v_keyPressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().keyPressEvent(…)`.
    pub fn base_keyPressEvent(&self, a0: impl Ptr<QKeyEvent>) { unsafe { q_QWidget_v_keyPressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `wheelEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_wheelEvent(&self, f: impl Fn(QWheelEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QWheelEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWidget_v_wheelEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().wheelEvent(…)`.
    pub fn base_wheelEvent(&self, a0: impl Ptr<QWheelEvent>) { unsafe { q_QWidget_v_wheelEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseMoveEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWidget_v_mouseMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseMoveEvent(…)`.
    pub fn base_mouseMoveEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QWidget_v_mouseMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseDoubleClickEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseDoubleClickEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWidget_v_mouseDoubleClickEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseDoubleClickEvent(…)`.
    pub fn base_mouseDoubleClickEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QWidget_v_mouseDoubleClickEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseReleaseEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseReleaseEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWidget_v_mouseReleaseEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseReleaseEvent(…)`.
    pub fn base_mouseReleaseEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QWidget_v_mouseReleaseEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mousePressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mousePressEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWidget_v_mousePressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mousePressEvent(…)`.
    pub fn base_mousePressEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QWidget_v_mousePressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `event` (jak metoda w podklasie w Pythonie).
    pub fn set_event(&self, f: impl Fn(QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); r as u64 }); unsafe { q_QWidget_v_event_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().event(…)`.
    pub fn base_event(&self, a0: impl Ptr<QEvent>) -> bool { unsafe { q_QWidget_v_event(self.0, a0.p()) != 0 } }
    /// Przesłonięcie `minimumSizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_minimumSizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QWidget_v_minimumSizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().minimumSizeHint(…)`.
    pub fn base_minimumSizeHint(&self) -> QSize { QSize(unsafe { q_QWidget_v_minimumSizeHint(self.0) }) }
    /// Przesłonięcie `sizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_sizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QWidget_v_sizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().sizeHint(…)`.
    pub fn base_sizeHint(&self) -> QSize { QSize(unsafe { q_QWidget_v_sizeHint(self.0) }) }
    /// Przesłonięcie `eventFilter` (jak metoda w podklasie w Pythonie).
    pub fn set_eventFilter(&self, f: impl Fn(QObject, QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QObject(a[0] as P), QEvent(a[1] as P)); r as u64 }); unsafe { q_QWidget_v_eventFilter_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().eventFilter(…)`.
    pub fn base_eventFilter(&self, a0: impl Ptr<QObject>, a1: impl Ptr<QEvent>) -> bool { unsafe { q_QWidget_v_eventFilter(self.0, a0.p(), a1.p()) != 0 } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QAbstractButton(pub P);
impl Ptr<QAbstractButton> for QAbstractButton { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractButton> for &QAbstractButton { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QAbstractButton { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QAbstractButton { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QAbstractButton { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QAbstractButton { fn p(&self) -> P { self.0 } }
impl Default for QAbstractButton { fn default() -> Self { QAbstractButton(null_mut()) } }

impl std::ops::Deref for QAbstractButton { type Target = QWidget; fn deref(&self) -> &QWidget { unsafe { &*(self as *const QAbstractButton as *const QWidget) } } }

impl QAbstractButton {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QAbstractButton { QAbstractButton(null_mut()) }
    pub fn toggle(&self) { if !alive(self.0) { return (); } unsafe { q_QAbstractButton_toggle(self.0); } }
    pub fn click(&self) { if !alive(self.0) { return (); } unsafe { q_QAbstractButton_click(self.0); } }
    pub fn group(&self) -> QButtonGroup { if !alive(self.0) { return QButtonGroup(null_mut()); } QButtonGroup(unsafe { q_QAbstractButton_group(self.0) }) }
    pub fn isChecked(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QAbstractButton_isChecked(self.0) != 0 } }
    pub fn icon(&self) -> QIcon { if !alive(self.0) { return QIcon(null_mut()); } QIcon(unsafe { q_QAbstractButton_icon(self.0) }) }
    pub fn text(&self) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QAbstractButton_text(self.0) }) }
    pub fn setChecked(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QAbstractButton_setChecked(self.0, a0 as i32); } }
    pub fn setIconSize(&self, a0: &QSize) { if !alive(self.0) { return (); } unsafe { q_QAbstractButton_setIconSize(self.0, a0.0); } }
    pub fn setDown(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QAbstractButton_setDown(self.0, a0 as i32); } }
    pub fn setCheckable(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QAbstractButton_setCheckable(self.0, a0 as i32); } }
    pub fn setShortcut(&self, a0: &QKeySequence) { if !alive(self.0) { return (); } unsafe { q_QAbstractButton_setShortcut(self.0, a0.0); } }
    pub fn setIcon(&self, a0: &QIcon) { if !alive(self.0) { return (); } unsafe { q_QAbstractButton_setIcon(self.0, a0.0); } }
    pub fn setText(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QAbstractButton_setText(self.0, a0.as_ptr(), a0.len()); } }
    pub fn on_toggled(&self, f: impl Fn(bool) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(a[0] != 0) }); unsafe { q_QAbstractButton_on_toggled(self.0, null_mut(), d, c, r) } }
    pub fn on_clicked(&self, f: impl Fn(bool) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(a[0] != 0) }); unsafe { q_QAbstractButton_on_clicked(self.0, null_mut(), d, c, r) } }
    pub fn on_pressed(&self, f: impl Fn() + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f() }); unsafe { q_QAbstractButton_on_pressed(self.0, null_mut(), d, c, r) } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QAbstractItemDelegate(pub P);
impl Ptr<QAbstractItemDelegate> for QAbstractItemDelegate { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractItemDelegate> for &QAbstractItemDelegate { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QAbstractItemDelegate { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QAbstractItemDelegate { fn p(&self) -> P { self.0 } }
impl Default for QAbstractItemDelegate { fn default() -> Self { QAbstractItemDelegate(null_mut()) } }

impl std::ops::Deref for QAbstractItemDelegate { type Target = QObject; fn deref(&self) -> &QObject { unsafe { &*(self as *const QAbstractItemDelegate as *const QObject) } } }

impl QAbstractItemDelegate {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QAbstractItemDelegate { QAbstractItemDelegate(null_mut()) }
    pub fn sizeHint(&self, a0: impl Ptr<QStyleOptionViewItem>, a1: &QModelIndex) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QAbstractItemDelegate_sizeHint(self.0, a0.p(), a1.0) }) }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QFrame(pub P);
impl Ptr<QFrame> for QFrame { fn p(&self) -> P { self.0 } }
impl Ptr<QFrame> for &QFrame { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QFrame { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QFrame { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QFrame { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QFrame { fn p(&self) -> P { self.0 } }
impl Default for QFrame { fn default() -> Self { QFrame(null_mut()) } }

impl std::ops::Deref for QFrame { type Target = QWidget; fn deref(&self) -> &QWidget { unsafe { &*(self as *const QFrame as *const QWidget) } } }

impl QFrame {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QFrame { QFrame(null_mut()) }
    pub fn new() -> QFrame { QFrame(unsafe { q_QFrame_new() }) }
    pub fn sizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QFrame_sizeHint(self.0) }) }
    pub fn new_Widget(a0: impl Ptr<QWidget>) -> QFrame { QFrame(unsafe { q_QFrame_new_Widget(a0.p()) }) }
    pub fn setFrameShape(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QFrame_setFrameShape(self.0, a0); } }
    pub fn new_Widget_WindowType(a0: impl Ptr<QWidget>, a1: i64) -> QFrame { QFrame(unsafe { q_QFrame_new_Widget_WindowType(a0.p(), a1) }) }
    /// Przesłonięcie `changeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_changeEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QFrame_v_changeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().changeEvent(…)`.
    pub fn base_changeEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QFrame_v_changeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `paintEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_paintEvent(&self, f: impl Fn(QPaintEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QPaintEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QFrame_v_paintEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().paintEvent(…)`.
    pub fn base_paintEvent(&self, a0: impl Ptr<QPaintEvent>) { unsafe { q_QFrame_v_paintEvent(self.0, a0.p()); } }
    /// Przesłonięcie `event` (jak metoda w podklasie w Pythonie).
    pub fn set_event(&self, f: impl Fn(QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); r as u64 }); unsafe { q_QFrame_v_event_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().event(…)`.
    pub fn base_event(&self, a0: impl Ptr<QEvent>) -> bool { unsafe { q_QFrame_v_event(self.0, a0.p()) != 0 } }
    /// Przesłonięcie `sizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_sizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QFrame_v_sizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().sizeHint(…)`.
    pub fn base_sizeHint(&self) -> QSize { QSize(unsafe { q_QFrame_v_sizeHint(self.0) }) }
    /// Przesłonięcie `hideEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_hideEvent(&self, f: impl Fn(QHideEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QHideEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QFrame_v_hideEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().hideEvent(…)`.
    pub fn base_hideEvent(&self, a0: impl Ptr<QHideEvent>) { unsafe { q_QFrame_v_hideEvent(self.0, a0.p()); } }
    /// Przesłonięcie `showEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_showEvent(&self, f: impl Fn(QShowEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QShowEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QFrame_v_showEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().showEvent(…)`.
    pub fn base_showEvent(&self, a0: impl Ptr<QShowEvent>) { unsafe { q_QFrame_v_showEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dropEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dropEvent(&self, f: impl Fn(QDropEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDropEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QFrame_v_dropEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dropEvent(…)`.
    pub fn base_dropEvent(&self, a0: impl Ptr<QDropEvent>) { unsafe { q_QFrame_v_dropEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragLeaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragLeaveEvent(&self, f: impl Fn(QDragLeaveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragLeaveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QFrame_v_dragLeaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragLeaveEvent(…)`.
    pub fn base_dragLeaveEvent(&self, a0: impl Ptr<QDragLeaveEvent>) { unsafe { q_QFrame_v_dragLeaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragMoveEvent(&self, f: impl Fn(QDragMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QFrame_v_dragMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragMoveEvent(…)`.
    pub fn base_dragMoveEvent(&self, a0: impl Ptr<QDragMoveEvent>) { unsafe { q_QFrame_v_dragMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragEnterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragEnterEvent(&self, f: impl Fn(QDragEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QFrame_v_dragEnterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragEnterEvent(…)`.
    pub fn base_dragEnterEvent(&self, a0: impl Ptr<QDragEnterEvent>) { unsafe { q_QFrame_v_dragEnterEvent(self.0, a0.p()); } }
    /// Przesłonięcie `contextMenuEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_contextMenuEvent(&self, f: impl Fn(QContextMenuEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QContextMenuEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QFrame_v_contextMenuEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().contextMenuEvent(…)`.
    pub fn base_contextMenuEvent(&self, a0: impl Ptr<QContextMenuEvent>) { unsafe { q_QFrame_v_contextMenuEvent(self.0, a0.p()); } }
    /// Przesłonięcie `closeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_closeEvent(&self, f: impl Fn(QCloseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QCloseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QFrame_v_closeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().closeEvent(…)`.
    pub fn base_closeEvent(&self, a0: impl Ptr<QCloseEvent>) { unsafe { q_QFrame_v_closeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `resizeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_resizeEvent(&self, f: impl Fn(QResizeEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QResizeEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QFrame_v_resizeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().resizeEvent(…)`.
    pub fn base_resizeEvent(&self, a0: impl Ptr<QResizeEvent>) { unsafe { q_QFrame_v_resizeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `moveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_moveEvent(&self, f: impl Fn(QMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QFrame_v_moveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().moveEvent(…)`.
    pub fn base_moveEvent(&self, a0: impl Ptr<QMoveEvent>) { unsafe { q_QFrame_v_moveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `leaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_leaveEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QFrame_v_leaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().leaveEvent(…)`.
    pub fn base_leaveEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QFrame_v_leaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `enterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_enterEvent(&self, f: impl Fn(QEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QFrame_v_enterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().enterEvent(…)`.
    pub fn base_enterEvent(&self, a0: impl Ptr<QEnterEvent>) { unsafe { q_QFrame_v_enterEvent(self.0, a0.p()); } }
    /// Przesłonięcie `keyPressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_keyPressEvent(&self, f: impl Fn(QKeyEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QKeyEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QFrame_v_keyPressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().keyPressEvent(…)`.
    pub fn base_keyPressEvent(&self, a0: impl Ptr<QKeyEvent>) { unsafe { q_QFrame_v_keyPressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `wheelEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_wheelEvent(&self, f: impl Fn(QWheelEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QWheelEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QFrame_v_wheelEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().wheelEvent(…)`.
    pub fn base_wheelEvent(&self, a0: impl Ptr<QWheelEvent>) { unsafe { q_QFrame_v_wheelEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseMoveEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QFrame_v_mouseMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseMoveEvent(…)`.
    pub fn base_mouseMoveEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QFrame_v_mouseMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseDoubleClickEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseDoubleClickEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QFrame_v_mouseDoubleClickEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseDoubleClickEvent(…)`.
    pub fn base_mouseDoubleClickEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QFrame_v_mouseDoubleClickEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseReleaseEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseReleaseEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QFrame_v_mouseReleaseEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseReleaseEvent(…)`.
    pub fn base_mouseReleaseEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QFrame_v_mouseReleaseEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mousePressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mousePressEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QFrame_v_mousePressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mousePressEvent(…)`.
    pub fn base_mousePressEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QFrame_v_mousePressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `minimumSizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_minimumSizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QFrame_v_minimumSizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().minimumSizeHint(…)`.
    pub fn base_minimumSizeHint(&self) -> QSize { QSize(unsafe { q_QFrame_v_minimumSizeHint(self.0) }) }
    /// Przesłonięcie `eventFilter` (jak metoda w podklasie w Pythonie).
    pub fn set_eventFilter(&self, f: impl Fn(QObject, QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QObject(a[0] as P), QEvent(a[1] as P)); r as u64 }); unsafe { q_QFrame_v_eventFilter_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().eventFilter(…)`.
    pub fn base_eventFilter(&self, a0: impl Ptr<QObject>, a1: impl Ptr<QEvent>) -> bool { unsafe { q_QFrame_v_eventFilter(self.0, a0.p(), a1.p()) != 0 } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QAbstractScrollArea(pub P);
impl Ptr<QAbstractScrollArea> for QAbstractScrollArea { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractScrollArea> for &QAbstractScrollArea { fn p(&self) -> P { self.0 } }
impl Ptr<QFrame> for QAbstractScrollArea { fn p(&self) -> P { self.0 } }
impl Ptr<QFrame> for &QAbstractScrollArea { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QAbstractScrollArea { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QAbstractScrollArea { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QAbstractScrollArea { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QAbstractScrollArea { fn p(&self) -> P { self.0 } }
impl Default for QAbstractScrollArea { fn default() -> Self { QAbstractScrollArea(null_mut()) } }

impl std::ops::Deref for QAbstractScrollArea { type Target = QFrame; fn deref(&self) -> &QFrame { unsafe { &*(self as *const QAbstractScrollArea as *const QFrame) } } }

impl QAbstractScrollArea {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QAbstractScrollArea { QAbstractScrollArea(null_mut()) }
    pub fn new() -> QAbstractScrollArea { QAbstractScrollArea(unsafe { q_QAbstractScrollArea_new() }) }
    pub fn sizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QAbstractScrollArea_sizeHint(self.0) }) }
    pub fn minimumSizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QAbstractScrollArea_minimumSizeHint(self.0) }) }
    pub fn viewport(&self) -> QWidget { if !alive(self.0) { return QWidget(null_mut()); } QWidget(unsafe { q_QAbstractScrollArea_viewport(self.0) }) }
    pub fn new_Widget(a0: impl Ptr<QWidget>) -> QAbstractScrollArea { QAbstractScrollArea(unsafe { q_QAbstractScrollArea_new_Widget(a0.p()) }) }
    pub fn setSizeAdjustPolicy(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QAbstractScrollArea_setSizeAdjustPolicy(self.0, a0); } }
    pub fn setHorizontalScrollBarPolicy(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QAbstractScrollArea_setHorizontalScrollBarPolicy(self.0, a0); } }
    pub fn setVerticalScrollBarPolicy(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QAbstractScrollArea_setVerticalScrollBarPolicy(self.0, a0); } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QAbstractItemView(pub P);
impl Ptr<QAbstractItemView> for QAbstractItemView { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractItemView> for &QAbstractItemView { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractScrollArea> for QAbstractItemView { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractScrollArea> for &QAbstractItemView { fn p(&self) -> P { self.0 } }
impl Ptr<QFrame> for QAbstractItemView { fn p(&self) -> P { self.0 } }
impl Ptr<QFrame> for &QAbstractItemView { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QAbstractItemView { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QAbstractItemView { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QAbstractItemView { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QAbstractItemView { fn p(&self) -> P { self.0 } }
impl Default for QAbstractItemView { fn default() -> Self { QAbstractItemView(null_mut()) } }

impl std::ops::Deref for QAbstractItemView { type Target = QAbstractScrollArea; fn deref(&self) -> &QAbstractScrollArea { unsafe { &*(self as *const QAbstractItemView as *const QAbstractScrollArea) } } }

impl QAbstractItemView {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QAbstractItemView { QAbstractItemView(null_mut()) }
    pub fn update(&self) { if !alive(self.0) { return (); } unsafe { q_QAbstractItemView_update(self.0); } }
    pub fn clearSelection(&self) { if !alive(self.0) { return (); } unsafe { q_QAbstractItemView_clearSelection(self.0); } }
    pub fn selectAll(&self) { if !alive(self.0) { return (); } unsafe { q_QAbstractItemView_selectAll(self.0); } }
    pub fn reset(&self) { if !alive(self.0) { return (); } unsafe { q_QAbstractItemView_reset(self.0); } }
    pub fn currentIndex(&self) -> QModelIndex { if !alive(self.0) { return QModelIndex(null_mut()); } QModelIndex(unsafe { q_QAbstractItemView_currentIndex(self.0) }) }
    pub fn model(&self) -> QAbstractItemModel { if !alive(self.0) { return QAbstractItemModel(null_mut()); } QAbstractItemModel(unsafe { q_QAbstractItemView_model(self.0) }) }
    pub fn setDragDropMode(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QAbstractItemView_setDragDropMode(self.0, a0); } }
    pub fn setVerticalScrollMode(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QAbstractItemView_setVerticalScrollMode(self.0, a0); } }
    pub fn update_ModelIndex(&self, a0: &QModelIndex) { if !alive(self.0) { return (); } unsafe { q_QAbstractItemView_update_ModelIndex(self.0, a0.0); } }
    pub fn setCurrentIndex(&self, a0: &QModelIndex) { if !alive(self.0) { return (); } unsafe { q_QAbstractItemView_setCurrentIndex(self.0, a0.0); } }
    pub fn edit(&self, a0: &QModelIndex) { if !alive(self.0) { return (); } unsafe { q_QAbstractItemView_edit(self.0, a0.0); } }
    pub fn setTextElideMode(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QAbstractItemView_setTextElideMode(self.0, a0); } }
    pub fn setIconSize(&self, a0: &QSize) { if !alive(self.0) { return (); } unsafe { q_QAbstractItemView_setIconSize(self.0, a0.0); } }
    pub fn setSelectionMode(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QAbstractItemView_setSelectionMode(self.0, a0); } }
    pub fn setItemDelegate(&self, a0: impl Ptr<QAbstractItemDelegate>) { if !alive(self.0) { return (); } unsafe { q_QAbstractItemView_setItemDelegate(self.0, a0.p()); } }
    pub fn on_activated(&self, f: impl Fn(QModelIndex) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(QModelIndex(a[0] as P).lend()) }); unsafe { q_QAbstractItemView_on_activated(self.0, null_mut(), d, c, r) } }
    pub fn on_clicked(&self, f: impl Fn(QModelIndex) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(QModelIndex(a[0] as P).lend()) }); unsafe { q_QAbstractItemView_on_clicked(self.0, null_mut(), d, c, r) } }
    pub fn on_pressed(&self, f: impl Fn(QModelIndex) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(QModelIndex(a[0] as P).lend()) }); unsafe { q_QAbstractItemView_on_pressed(self.0, null_mut(), d, c, r) } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QAbstractSlider(pub P);
impl Ptr<QAbstractSlider> for QAbstractSlider { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractSlider> for &QAbstractSlider { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QAbstractSlider { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QAbstractSlider { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QAbstractSlider { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QAbstractSlider { fn p(&self) -> P { self.0 } }
impl Default for QAbstractSlider { fn default() -> Self { QAbstractSlider(null_mut()) } }

impl std::ops::Deref for QAbstractSlider { type Target = QWidget; fn deref(&self) -> &QWidget { unsafe { &*(self as *const QAbstractSlider as *const QWidget) } } }

impl QAbstractSlider {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QAbstractSlider { QAbstractSlider(null_mut()) }
    pub fn value(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QAbstractSlider_value(self.0) } }
    pub fn isSliderDown(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QAbstractSlider_isSliderDown(self.0) != 0 } }
    pub fn maximum(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QAbstractSlider_maximum(self.0) } }
    pub fn minimum(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QAbstractSlider_minimum(self.0) } }
    pub fn orientation(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QAbstractSlider_orientation(self.0) } }
    pub fn setOrientation(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QAbstractSlider_setOrientation(self.0, a0); } }
    pub fn setValue(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QAbstractSlider_setValue(self.0, a0); } }
    pub fn triggerAction(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QAbstractSlider_triggerAction(self.0, a0); } }
    pub fn setRange(&self, a0: i64, a1: i64) { if !alive(self.0) { return (); } unsafe { q_QAbstractSlider_setRange(self.0, a0, a1); } }
    pub fn on_sliderReleased(&self, f: impl Fn() + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f() }); unsafe { q_QAbstractSlider_on_sliderReleased(self.0, null_mut(), d, c, r) } }
    pub fn on_sliderMoved(&self, f: impl Fn(i64) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(a[0] as i64) }); unsafe { q_QAbstractSlider_on_sliderMoved(self.0, null_mut(), d, c, r) } }
    pub fn on_valueChanged(&self, f: impl Fn(i64) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(a[0] as i64) }); unsafe { q_QAbstractSlider_on_valueChanged(self.0, null_mut(), d, c, r) } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QAbstractSpinBox(pub P);
impl Ptr<QAbstractSpinBox> for QAbstractSpinBox { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractSpinBox> for &QAbstractSpinBox { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QAbstractSpinBox { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QAbstractSpinBox { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QAbstractSpinBox { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QAbstractSpinBox { fn p(&self) -> P { self.0 } }
impl Default for QAbstractSpinBox { fn default() -> Self { QAbstractSpinBox(null_mut()) } }

impl std::ops::Deref for QAbstractSpinBox { type Target = QWidget; fn deref(&self) -> &QWidget { unsafe { &*(self as *const QAbstractSpinBox as *const QWidget) } } }

impl QAbstractSpinBox {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QAbstractSpinBox { QAbstractSpinBox(null_mut()) }
    pub fn new() -> QAbstractSpinBox { QAbstractSpinBox(unsafe { q_QAbstractSpinBox_new() }) }
    pub fn clear(&self) { if !alive(self.0) { return (); } unsafe { q_QAbstractSpinBox_clear(self.0); } }
    pub fn selectAll(&self) { if !alive(self.0) { return (); } unsafe { q_QAbstractSpinBox_selectAll(self.0); } }
    pub fn minimumSizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QAbstractSpinBox_minimumSizeHint(self.0) }) }
    pub fn sizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QAbstractSpinBox_sizeHint(self.0) }) }
    pub fn alignment(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QAbstractSpinBox_alignment(self.0) } }
    pub fn text(&self) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QAbstractSpinBox_text(self.0) }) }
    pub fn new_Widget(a0: impl Ptr<QWidget>) -> QAbstractSpinBox { QAbstractSpinBox(unsafe { q_QAbstractSpinBox_new_Widget(a0.p()) }) }
    pub fn setAlignment(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QAbstractSpinBox_setAlignment(self.0, a0); } }
    pub fn setReadOnly(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QAbstractSpinBox_setReadOnly(self.0, a0 as i32); } }
    pub fn on_returnPressed(&self, f: impl Fn() + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f() }); unsafe { q_QAbstractSpinBox_on_returnPressed(self.0, null_mut(), d, c, r) } }
    pub fn on_editingFinished(&self, f: impl Fn() + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f() }); unsafe { q_QAbstractSpinBox_on_editingFinished(self.0, null_mut(), d, c, r) } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QApplication(pub P);
impl Ptr<QApplication> for QApplication { fn p(&self) -> P { self.0 } }
impl Ptr<QApplication> for &QApplication { fn p(&self) -> P { self.0 } }
impl Ptr<QGuiApplication> for QApplication { fn p(&self) -> P { self.0 } }
impl Ptr<QGuiApplication> for &QApplication { fn p(&self) -> P { self.0 } }
impl Ptr<QCoreApplication> for QApplication { fn p(&self) -> P { self.0 } }
impl Ptr<QCoreApplication> for &QApplication { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QApplication { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QApplication { fn p(&self) -> P { self.0 } }
impl Default for QApplication { fn default() -> Self { QApplication(null_mut()) } }

impl std::ops::Deref for QApplication { type Target = QGuiApplication; fn deref(&self) -> &QGuiApplication { unsafe { &*(self as *const QApplication as *const QGuiApplication) } } }

impl QApplication {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QApplication { QApplication(null_mut()) }
    pub fn exec() -> i64 { unsafe { q_QApplication_exec() } }
    pub fn startDragDistance() -> i64 { unsafe { q_QApplication_startDragDistance() } }
    pub fn beep() { unsafe { q_QApplication_beep(); } }
    pub fn activeWindow() -> QWidget { QWidget(unsafe { q_QApplication_activeWindow() }) }
    pub fn activePopupWidget() -> QWidget { QWidget(unsafe { q_QApplication_activePopupWidget() }) }
    pub fn topLevelWidgets() -> Vec<QWidget> { take_list(unsafe { q_QApplication_topLevelWidgets() }).into_iter().map(QWidget).collect() }
    pub fn font() -> QFont { QFont(unsafe { q_QApplication_font() }) }
    pub fn palette() -> QPalette { QPalette(unsafe { q_QApplication_palette() }) }
    pub fn style() -> QStyle { QStyle(unsafe { q_QApplication_style() }) }
    pub fn setStyleSheet(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QApplication_setStyleSheet(self.0, a0.as_ptr(), a0.len()); } }
    pub fn setFont(a0: &QFont) { unsafe { q_QApplication_setFont(a0.0); } }
    pub fn font_Widget(a0: impl Ptr<QWidget>) -> QFont { QFont(unsafe { q_QApplication_font_Widget(a0.p()) }) }
    pub fn font_s(a0: &str) -> QFont { QFont(unsafe { q_QApplication_font_s(a0.as_ptr(), a0.len()) }) }
    pub fn palette_Widget(a0: impl Ptr<QWidget>) -> QPalette { QPalette(unsafe { q_QApplication_palette_Widget(a0.p()) }) }
    pub fn palette_s(a0: &str) -> QPalette { QPalette(unsafe { q_QApplication_palette_s(a0.as_ptr(), a0.len()) }) }
    pub fn setStyle(a0: impl Ptr<QStyle>) { unsafe { q_QApplication_setStyle(a0.p()); } }
    pub fn setStyle_s(a0: &str) -> QStyle { QStyle(unsafe { q_QApplication_setStyle_s(a0.as_ptr(), a0.len()) }) }
    pub fn notify(&self, a0: impl Ptr<QObject>, a1: impl Ptr<QEvent>) -> bool { if !alive(self.0) { return false; } unsafe { q_QApplication_notify(self.0, a0.p(), a1.p()) != 0 } }
    pub fn setFont_Font_s(a0: &QFont, a1: &str) { unsafe { q_QApplication_setFont_Font_s(a0.0, a1.as_ptr(), a1.len()); } }
    pub fn on_focusChanged(&self, f: impl Fn(QWidget, QWidget) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(QWidget(a[0] as P), QWidget(a[1] as P)) }); unsafe { q_QApplication_on_focusChanged(self.0, null_mut(), d, c, r) } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QLayoutItem(pub P);
impl Ptr<QLayoutItem> for QLayoutItem { fn p(&self) -> P { self.0 } }
impl Ptr<QLayoutItem> for &QLayoutItem { fn p(&self) -> P { self.0 } }
impl Default for QLayoutItem { fn default() -> Self { QLayoutItem(null_mut()) } }

impl QLayoutItem {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QLayoutItem { QLayoutItem(null_mut()) }
    pub fn alignment(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QLayoutItem_alignment(self.0) } }
    pub fn layout(&self) -> QLayout { if self.0.is_null() { return QLayout(null_mut()); } QLayout(unsafe { q_QLayoutItem_layout(self.0) }) }
    pub fn widget(&self) -> QWidget { if self.0.is_null() { return QWidget(null_mut()); } QWidget(unsafe { q_QLayoutItem_widget(self.0) }) }
    pub fn isEmpty(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QLayoutItem_isEmpty(self.0) != 0 } }
    pub fn geometry(&self) -> QRect { if self.0.is_null() { return QRect(null_mut()); } QRect(unsafe { q_QLayoutItem_geometry(self.0) }) }
    pub fn sizeHint(&self) -> QSize { if self.0.is_null() { return QSize(null_mut()); } QSize(unsafe { q_QLayoutItem_sizeHint(self.0) }) }
    pub fn setAlignment(&self, a0: i64) { if self.0.is_null() { return (); } unsafe { q_QLayoutItem_setAlignment(self.0, a0); } }
    pub fn setGeometry(&self, a0: &QRect) { if self.0.is_null() { return (); } unsafe { q_QLayoutItem_setGeometry(self.0, a0.0); } }
    pub fn delete(self) { if !self.0.is_null() { unsafe { q_QLayoutItem_delete(self.0) } } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QLayout(pub P);
impl Ptr<QLayout> for QLayout { fn p(&self) -> P { self.0 } }
impl Ptr<QLayout> for &QLayout { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QLayout { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QLayout { fn p(&self) -> P { self.0 } }
impl Default for QLayout { fn default() -> Self { QLayout(null_mut()) } }

impl std::ops::Deref for QLayout { type Target = QObject; fn deref(&self) -> &QObject { unsafe { &*(self as *const QLayout as *const QObject) } } }

impl QLayout {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QLayout { QLayout(null_mut()) }
    pub fn contentsRect(&self) -> QRect { if !alive(self.0) { return QRect(null_mut()); } QRect(unsafe { q_QLayout_contentsRect(self.0) }) }
    pub fn isEnabled(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QLayout_isEnabled(self.0) != 0 } }
    pub fn layout(&self) -> QLayout { if !alive(self.0) { return QLayout(null_mut()); } QLayout(unsafe { q_QLayout_layout(self.0) }) }
    pub fn isEmpty(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QLayout_isEmpty(self.0) != 0 } }
    pub fn count(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QLayout_count(self.0) } }
    pub fn update(&self) { if !alive(self.0) { return (); } unsafe { q_QLayout_update(self.0); } }
    pub fn activate(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QLayout_activate(self.0) != 0 } }
    pub fn geometry(&self) -> QRect { if !alive(self.0) { return QRect(null_mut()); } QRect(unsafe { q_QLayout_geometry(self.0) }) }
    pub fn parentWidget(&self) -> QWidget { if !alive(self.0) { return QWidget(null_mut()); } QWidget(unsafe { q_QLayout_parentWidget(self.0) }) }
    pub fn setEnabled(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QLayout_setEnabled(self.0, a0 as i32); } }
    pub fn indexOf(&self, a0: impl Ptr<QWidget>) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QLayout_indexOf(self.0, a0.p()) } }
    pub fn indexOf_LayoutItem(&self, a0: impl Ptr<QLayoutItem>) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QLayout_indexOf_LayoutItem(self.0, a0.p()) } }
    pub fn takeAt(&self, a0: i64) -> QLayoutItem { if !alive(self.0) { return QLayoutItem(null_mut()); } QLayoutItem(unsafe { q_QLayout_takeAt(self.0, a0) }) }
    pub fn itemAt(&self, a0: i64) -> QLayoutItem { if !alive(self.0) { return QLayoutItem(null_mut()); } QLayoutItem(unsafe { q_QLayout_itemAt(self.0, a0) }) }
    pub fn setGeometry(&self, a0: &QRect) { if !alive(self.0) { return (); } unsafe { q_QLayout_setGeometry(self.0, a0.0); } }
    pub fn removeItem(&self, a0: impl Ptr<QLayoutItem>) { if !alive(self.0) { return (); } unsafe { q_QLayout_removeItem(self.0, a0.p()); } }
    pub fn removeWidget(&self, a0: impl Ptr<QWidget>) { if !alive(self.0) { return (); } unsafe { q_QLayout_removeWidget(self.0, a0.p()); } }
    pub fn addItem(&self, a0: impl Ptr<QLayoutItem>) { if !alive(self.0) { return (); } unsafe { q_QLayout_addItem(self.0, a0.p()); } }
    pub fn addWidget(&self, a0: impl Ptr<QWidget>) { if !alive(self.0) { return (); } unsafe { q_QLayout_addWidget(self.0, a0.p()); } }
    pub fn setAlignment(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QLayout_setAlignment(self.0, a0); } }
    pub fn setSpacing(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QLayout_setSpacing(self.0, a0); } }
    pub fn setAlignment_Widget_AlignmentFlag(&self, a0: impl Ptr<QWidget>, a1: i64) -> bool { if !alive(self.0) { return false; } unsafe { q_QLayout_setAlignment_Widget_AlignmentFlag(self.0, a0.p(), a1) != 0 } }
    pub fn setAlignment_Layout_AlignmentFlag(&self, a0: impl Ptr<QLayout>, a1: i64) -> bool { if !alive(self.0) { return false; } unsafe { q_QLayout_setAlignment_Layout_AlignmentFlag(self.0, a0.p(), a1) != 0 } }
    pub fn setContentsMargins(&self, a0: i64, a1: i64, a2: i64, a3: i64) { if !alive(self.0) { return (); } unsafe { q_QLayout_setContentsMargins(self.0, a0, a1, a2, a3); } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QBoxLayout(pub P);
impl Ptr<QBoxLayout> for QBoxLayout { fn p(&self) -> P { self.0 } }
impl Ptr<QBoxLayout> for &QBoxLayout { fn p(&self) -> P { self.0 } }
impl Ptr<QLayout> for QBoxLayout { fn p(&self) -> P { self.0 } }
impl Ptr<QLayout> for &QBoxLayout { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QBoxLayout { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QBoxLayout { fn p(&self) -> P { self.0 } }
impl Default for QBoxLayout { fn default() -> Self { QBoxLayout(null_mut()) } }

impl std::ops::Deref for QBoxLayout { type Target = QLayout; fn deref(&self) -> &QLayout { unsafe { &*(self as *const QBoxLayout as *const QLayout) } } }

impl QBoxLayout {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QBoxLayout { QBoxLayout(null_mut()) }
    pub fn count(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QBoxLayout_count(self.0) } }
    pub fn sizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QBoxLayout_sizeHint(self.0) }) }
    pub fn addStretch(&self) { if !alive(self.0) { return (); } unsafe { q_QBoxLayout_addStretch(self.0); } }
    pub fn new(a0: i64) -> QBoxLayout { QBoxLayout(unsafe { q_QBoxLayout_new(a0) }) }
    pub fn setSpacing(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QBoxLayout_setSpacing(self.0, a0); } }
    pub fn setGeometry(&self, a0: &QRect) { if !alive(self.0) { return (); } unsafe { q_QBoxLayout_setGeometry(self.0, a0.0); } }
    pub fn takeAt(&self, a0: i64) -> QLayoutItem { if !alive(self.0) { return QLayoutItem(null_mut()); } QLayoutItem(unsafe { q_QBoxLayout_takeAt(self.0, a0) }) }
    pub fn itemAt(&self, a0: i64) -> QLayoutItem { if !alive(self.0) { return QLayoutItem(null_mut()); } QLayoutItem(unsafe { q_QBoxLayout_itemAt(self.0, a0) }) }
    pub fn addItem(&self, a0: impl Ptr<QLayoutItem>) { if !alive(self.0) { return (); } unsafe { q_QBoxLayout_addItem(self.0, a0.p()); } }
    pub fn addLayout(&self, a0: impl Ptr<QLayout>) { if !alive(self.0) { return (); } unsafe { q_QBoxLayout_addLayout(self.0, a0.p()); } }
    pub fn addWidget(&self, a0: impl Ptr<QWidget>) { if !alive(self.0) { return (); } unsafe { q_QBoxLayout_addWidget(self.0, a0.p()); } }
    pub fn addStretch_i(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QBoxLayout_addStretch_i(self.0, a0); } }
    pub fn addSpacing(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QBoxLayout_addSpacing(self.0, a0); } }
    pub fn new_Direction_Widget(a0: i64, a1: impl Ptr<QWidget>) -> QBoxLayout { QBoxLayout(unsafe { q_QBoxLayout_new_Direction_Widget(a0, a1.p()) }) }
    pub fn insertWidget(&self, a0: i64, a1: impl Ptr<QWidget>) { if !alive(self.0) { return (); } unsafe { q_QBoxLayout_insertWidget(self.0, a0, a1.p()); } }
    pub fn addLayout_Layout_i(&self, a0: impl Ptr<QLayout>, a1: i64) { if !alive(self.0) { return (); } unsafe { q_QBoxLayout_addLayout_Layout_i(self.0, a0.p(), a1); } }
    pub fn addWidget_Widget_i(&self, a0: impl Ptr<QWidget>, a1: i64) { if !alive(self.0) { return (); } unsafe { q_QBoxLayout_addWidget_Widget_i(self.0, a0.p(), a1); } }
    pub fn insertWidget_i_Widget_i(&self, a0: i64, a1: impl Ptr<QWidget>, a2: i64) { if !alive(self.0) { return (); } unsafe { q_QBoxLayout_insertWidget_i_Widget_i(self.0, a0, a1.p(), a2); } }
    pub fn addWidget_Widget_i_AlignmentFlag(&self, a0: impl Ptr<QWidget>, a1: i64, a2: i64) { if !alive(self.0) { return (); } unsafe { q_QBoxLayout_addWidget_Widget_i_AlignmentFlag(self.0, a0.p(), a1, a2); } }
    pub fn insertWidget_i_Widget_i_AlignmentFlag(&self, a0: i64, a1: impl Ptr<QWidget>, a2: i64, a3: i64) { if !alive(self.0) { return (); } unsafe { q_QBoxLayout_insertWidget_i_Widget_i_AlignmentFlag(self.0, a0, a1.p(), a2, a3); } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QHBoxLayout(pub P);
impl Ptr<QHBoxLayout> for QHBoxLayout { fn p(&self) -> P { self.0 } }
impl Ptr<QHBoxLayout> for &QHBoxLayout { fn p(&self) -> P { self.0 } }
impl Ptr<QBoxLayout> for QHBoxLayout { fn p(&self) -> P { self.0 } }
impl Ptr<QBoxLayout> for &QHBoxLayout { fn p(&self) -> P { self.0 } }
impl Ptr<QLayout> for QHBoxLayout { fn p(&self) -> P { self.0 } }
impl Ptr<QLayout> for &QHBoxLayout { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QHBoxLayout { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QHBoxLayout { fn p(&self) -> P { self.0 } }
impl Default for QHBoxLayout { fn default() -> Self { QHBoxLayout(null_mut()) } }

impl std::ops::Deref for QHBoxLayout { type Target = QBoxLayout; fn deref(&self) -> &QBoxLayout { unsafe { &*(self as *const QHBoxLayout as *const QBoxLayout) } } }

impl QHBoxLayout {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QHBoxLayout { QHBoxLayout(null_mut()) }
    pub fn new() -> QHBoxLayout { QHBoxLayout(unsafe { q_QHBoxLayout_new() }) }
    pub fn new_Widget(a0: impl Ptr<QWidget>) -> QHBoxLayout { QHBoxLayout(unsafe { q_QHBoxLayout_new_Widget(a0.p()) }) }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QVBoxLayout(pub P);
impl Ptr<QVBoxLayout> for QVBoxLayout { fn p(&self) -> P { self.0 } }
impl Ptr<QVBoxLayout> for &QVBoxLayout { fn p(&self) -> P { self.0 } }
impl Ptr<QBoxLayout> for QVBoxLayout { fn p(&self) -> P { self.0 } }
impl Ptr<QBoxLayout> for &QVBoxLayout { fn p(&self) -> P { self.0 } }
impl Ptr<QLayout> for QVBoxLayout { fn p(&self) -> P { self.0 } }
impl Ptr<QLayout> for &QVBoxLayout { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QVBoxLayout { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QVBoxLayout { fn p(&self) -> P { self.0 } }
impl Default for QVBoxLayout { fn default() -> Self { QVBoxLayout(null_mut()) } }

impl std::ops::Deref for QVBoxLayout { type Target = QBoxLayout; fn deref(&self) -> &QBoxLayout { unsafe { &*(self as *const QVBoxLayout as *const QBoxLayout) } } }

impl QVBoxLayout {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QVBoxLayout { QVBoxLayout(null_mut()) }
    pub fn new() -> QVBoxLayout { QVBoxLayout(unsafe { q_QVBoxLayout_new() }) }
    pub fn new_Widget(a0: impl Ptr<QWidget>) -> QVBoxLayout { QVBoxLayout(unsafe { q_QVBoxLayout_new_Widget(a0.p()) }) }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QButtonGroup(pub P);
impl Ptr<QButtonGroup> for QButtonGroup { fn p(&self) -> P { self.0 } }
impl Ptr<QButtonGroup> for &QButtonGroup { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QButtonGroup { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QButtonGroup { fn p(&self) -> P { self.0 } }
impl Default for QButtonGroup { fn default() -> Self { QButtonGroup(null_mut()) } }

impl std::ops::Deref for QButtonGroup { type Target = QObject; fn deref(&self) -> &QObject { unsafe { &*(self as *const QButtonGroup as *const QObject) } } }

impl QButtonGroup {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QButtonGroup { QButtonGroup(null_mut()) }
    pub fn new() -> QButtonGroup { QButtonGroup(unsafe { q_QButtonGroup_new() }) }
    pub fn buttons(&self) -> Vec<QAbstractButton> { if !alive(self.0) { return Vec::new(); } take_list(unsafe { q_QButtonGroup_buttons(self.0) }).into_iter().map(QAbstractButton).collect() }
    pub fn new_Object(a0: impl Ptr<QObject>) -> QButtonGroup { QButtonGroup(unsafe { q_QButtonGroup_new_Object(a0.p()) }) }
    pub fn id(&self, a0: impl Ptr<QAbstractButton>) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QButtonGroup_id(self.0, a0.p()) } }
    pub fn button(&self, a0: i64) -> QAbstractButton { if !alive(self.0) { return QAbstractButton(null_mut()); } QAbstractButton(unsafe { q_QButtonGroup_button(self.0, a0) }) }
    pub fn removeButton(&self, a0: impl Ptr<QAbstractButton>) { if !alive(self.0) { return (); } unsafe { q_QButtonGroup_removeButton(self.0, a0.p()); } }
    pub fn addButton(&self, a0: impl Ptr<QAbstractButton>) { if !alive(self.0) { return (); } unsafe { q_QButtonGroup_addButton(self.0, a0.p()); } }
    pub fn setExclusive(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QButtonGroup_setExclusive(self.0, a0 as i32); } }
    pub fn addButton_AbstractButton_i(&self, a0: impl Ptr<QAbstractButton>, a1: i64) { if !alive(self.0) { return (); } unsafe { q_QButtonGroup_addButton_AbstractButton_i(self.0, a0.p(), a1); } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QCheckBox(pub P);
impl Ptr<QCheckBox> for QCheckBox { fn p(&self) -> P { self.0 } }
impl Ptr<QCheckBox> for &QCheckBox { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractButton> for QCheckBox { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractButton> for &QCheckBox { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QCheckBox { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QCheckBox { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QCheckBox { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QCheckBox { fn p(&self) -> P { self.0 } }
impl Default for QCheckBox { fn default() -> Self { QCheckBox(null_mut()) } }

impl std::ops::Deref for QCheckBox { type Target = QAbstractButton; fn deref(&self) -> &QAbstractButton { unsafe { &*(self as *const QCheckBox as *const QAbstractButton) } } }

impl QCheckBox {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QCheckBox { QCheckBox(null_mut()) }
    pub fn new() -> QCheckBox { QCheckBox(unsafe { q_QCheckBox_new() }) }
    pub fn minimumSizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QCheckBox_minimumSizeHint(self.0) }) }
    pub fn checkState(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QCheckBox_checkState(self.0) } }
    pub fn sizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QCheckBox_sizeHint(self.0) }) }
    pub fn new_Widget(a0: impl Ptr<QWidget>) -> QCheckBox { QCheckBox(unsafe { q_QCheckBox_new_Widget(a0.p()) }) }
    pub fn new_s(a0: &str) -> QCheckBox { QCheckBox(unsafe { q_QCheckBox_new_s(a0.as_ptr(), a0.len()) }) }
    pub fn setCheckState(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QCheckBox_setCheckState(self.0, a0); } }
    pub fn new_s_Widget(a0: &str, a1: impl Ptr<QWidget>) -> QCheckBox { QCheckBox(unsafe { q_QCheckBox_new_s_Widget(a0.as_ptr(), a0.len(), a1.p()) }) }
    pub fn on_stateChanged(&self, f: impl Fn(i64) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(a[0] as i64) }); unsafe { q_QCheckBox_on_stateChanged(self.0, null_mut(), d, c, r) } }
    /// Przesłonięcie `mouseMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseMoveEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QCheckBox_v_mouseMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseMoveEvent(…)`.
    pub fn base_mouseMoveEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QCheckBox_v_mouseMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `paintEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_paintEvent(&self, f: impl Fn(QPaintEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QPaintEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QCheckBox_v_paintEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().paintEvent(…)`.
    pub fn base_paintEvent(&self, a0: impl Ptr<QPaintEvent>) { unsafe { q_QCheckBox_v_paintEvent(self.0, a0.p()); } }
    /// Przesłonięcie `event` (jak metoda w podklasie w Pythonie).
    pub fn set_event(&self, f: impl Fn(QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); r as u64 }); unsafe { q_QCheckBox_v_event_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().event(…)`.
    pub fn base_event(&self, a0: impl Ptr<QEvent>) -> bool { unsafe { q_QCheckBox_v_event(self.0, a0.p()) != 0 } }
    /// Przesłonięcie `minimumSizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_minimumSizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QCheckBox_v_minimumSizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().minimumSizeHint(…)`.
    pub fn base_minimumSizeHint(&self) -> QSize { QSize(unsafe { q_QCheckBox_v_minimumSizeHint(self.0) }) }
    /// Przesłonięcie `sizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_sizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QCheckBox_v_sizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().sizeHint(…)`.
    pub fn base_sizeHint(&self) -> QSize { QSize(unsafe { q_QCheckBox_v_sizeHint(self.0) }) }
    /// Przesłonięcie `changeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_changeEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QCheckBox_v_changeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().changeEvent(…)`.
    pub fn base_changeEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QCheckBox_v_changeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseReleaseEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseReleaseEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QCheckBox_v_mouseReleaseEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseReleaseEvent(…)`.
    pub fn base_mouseReleaseEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QCheckBox_v_mouseReleaseEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mousePressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mousePressEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QCheckBox_v_mousePressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mousePressEvent(…)`.
    pub fn base_mousePressEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QCheckBox_v_mousePressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `keyPressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_keyPressEvent(&self, f: impl Fn(QKeyEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QKeyEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QCheckBox_v_keyPressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().keyPressEvent(…)`.
    pub fn base_keyPressEvent(&self, a0: impl Ptr<QKeyEvent>) { unsafe { q_QCheckBox_v_keyPressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `hideEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_hideEvent(&self, f: impl Fn(QHideEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QHideEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QCheckBox_v_hideEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().hideEvent(…)`.
    pub fn base_hideEvent(&self, a0: impl Ptr<QHideEvent>) { unsafe { q_QCheckBox_v_hideEvent(self.0, a0.p()); } }
    /// Przesłonięcie `showEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_showEvent(&self, f: impl Fn(QShowEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QShowEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QCheckBox_v_showEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().showEvent(…)`.
    pub fn base_showEvent(&self, a0: impl Ptr<QShowEvent>) { unsafe { q_QCheckBox_v_showEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dropEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dropEvent(&self, f: impl Fn(QDropEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDropEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QCheckBox_v_dropEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dropEvent(…)`.
    pub fn base_dropEvent(&self, a0: impl Ptr<QDropEvent>) { unsafe { q_QCheckBox_v_dropEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragLeaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragLeaveEvent(&self, f: impl Fn(QDragLeaveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragLeaveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QCheckBox_v_dragLeaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragLeaveEvent(…)`.
    pub fn base_dragLeaveEvent(&self, a0: impl Ptr<QDragLeaveEvent>) { unsafe { q_QCheckBox_v_dragLeaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragMoveEvent(&self, f: impl Fn(QDragMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QCheckBox_v_dragMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragMoveEvent(…)`.
    pub fn base_dragMoveEvent(&self, a0: impl Ptr<QDragMoveEvent>) { unsafe { q_QCheckBox_v_dragMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragEnterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragEnterEvent(&self, f: impl Fn(QDragEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QCheckBox_v_dragEnterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragEnterEvent(…)`.
    pub fn base_dragEnterEvent(&self, a0: impl Ptr<QDragEnterEvent>) { unsafe { q_QCheckBox_v_dragEnterEvent(self.0, a0.p()); } }
    /// Przesłonięcie `contextMenuEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_contextMenuEvent(&self, f: impl Fn(QContextMenuEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QContextMenuEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QCheckBox_v_contextMenuEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().contextMenuEvent(…)`.
    pub fn base_contextMenuEvent(&self, a0: impl Ptr<QContextMenuEvent>) { unsafe { q_QCheckBox_v_contextMenuEvent(self.0, a0.p()); } }
    /// Przesłonięcie `closeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_closeEvent(&self, f: impl Fn(QCloseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QCloseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QCheckBox_v_closeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().closeEvent(…)`.
    pub fn base_closeEvent(&self, a0: impl Ptr<QCloseEvent>) { unsafe { q_QCheckBox_v_closeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `resizeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_resizeEvent(&self, f: impl Fn(QResizeEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QResizeEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QCheckBox_v_resizeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().resizeEvent(…)`.
    pub fn base_resizeEvent(&self, a0: impl Ptr<QResizeEvent>) { unsafe { q_QCheckBox_v_resizeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `moveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_moveEvent(&self, f: impl Fn(QMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QCheckBox_v_moveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().moveEvent(…)`.
    pub fn base_moveEvent(&self, a0: impl Ptr<QMoveEvent>) { unsafe { q_QCheckBox_v_moveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `leaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_leaveEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QCheckBox_v_leaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().leaveEvent(…)`.
    pub fn base_leaveEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QCheckBox_v_leaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `enterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_enterEvent(&self, f: impl Fn(QEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QCheckBox_v_enterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().enterEvent(…)`.
    pub fn base_enterEvent(&self, a0: impl Ptr<QEnterEvent>) { unsafe { q_QCheckBox_v_enterEvent(self.0, a0.p()); } }
    /// Przesłonięcie `wheelEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_wheelEvent(&self, f: impl Fn(QWheelEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QWheelEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QCheckBox_v_wheelEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().wheelEvent(…)`.
    pub fn base_wheelEvent(&self, a0: impl Ptr<QWheelEvent>) { unsafe { q_QCheckBox_v_wheelEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseDoubleClickEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseDoubleClickEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QCheckBox_v_mouseDoubleClickEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseDoubleClickEvent(…)`.
    pub fn base_mouseDoubleClickEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QCheckBox_v_mouseDoubleClickEvent(self.0, a0.p()); } }
    /// Przesłonięcie `eventFilter` (jak metoda w podklasie w Pythonie).
    pub fn set_eventFilter(&self, f: impl Fn(QObject, QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QObject(a[0] as P), QEvent(a[1] as P)); r as u64 }); unsafe { q_QCheckBox_v_eventFilter_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().eventFilter(…)`.
    pub fn base_eventFilter(&self, a0: impl Ptr<QObject>, a1: impl Ptr<QEvent>) -> bool { unsafe { q_QCheckBox_v_eventFilter(self.0, a0.p(), a1.p()) != 0 } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QDialog(pub P);
impl Ptr<QDialog> for QDialog { fn p(&self) -> P { self.0 } }
impl Ptr<QDialog> for &QDialog { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QDialog { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QDialog { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QDialog { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QDialog { fn p(&self) -> P { self.0 } }
impl Default for QDialog { fn default() -> Self { QDialog(null_mut()) } }

impl std::ops::Deref for QDialog { type Target = QWidget; fn deref(&self) -> &QWidget { unsafe { &*(self as *const QDialog as *const QWidget) } } }

impl QDialog {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QDialog { QDialog(null_mut()) }
    pub fn new() -> QDialog { QDialog(unsafe { q_QDialog_new() }) }
    pub fn open(&self) { if !alive(self.0) { return (); } unsafe { q_QDialog_open(self.0); } }
    pub fn reject(&self) { if !alive(self.0) { return (); } unsafe { q_QDialog_reject(self.0); } }
    pub fn accept(&self) { if !alive(self.0) { return (); } unsafe { q_QDialog_accept(self.0); } }
    pub fn exec(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QDialog_exec(self.0) } }
    pub fn minimumSizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QDialog_minimumSizeHint(self.0) }) }
    pub fn sizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QDialog_sizeHint(self.0) }) }
    pub fn result(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QDialog_result(self.0) } }
    pub fn new_Widget(a0: impl Ptr<QWidget>) -> QDialog { QDialog(unsafe { q_QDialog_new_Widget(a0.p()) }) }
    pub fn done(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QDialog_done(self.0, a0); } }
    pub fn setModal(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QDialog_setModal(self.0, a0 as i32); } }
    pub fn setVisible(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QDialog_setVisible(self.0, a0 as i32); } }
    pub fn new_Widget_WindowType(a0: impl Ptr<QWidget>, a1: i64) -> QDialog { QDialog(unsafe { q_QDialog_new_Widget_WindowType(a0.p(), a1) }) }
    pub fn on_rejected(&self, f: impl Fn() + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f() }); unsafe { q_QDialog_on_rejected(self.0, null_mut(), d, c, r) } }
    pub fn on_finished(&self, f: impl Fn(i64) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(a[0] as i64) }); unsafe { q_QDialog_on_finished(self.0, null_mut(), d, c, r) } }
    pub fn on_accepted(&self, f: impl Fn() + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f() }); unsafe { q_QDialog_on_accepted(self.0, null_mut(), d, c, r) } }
    /// Przesłonięcie `eventFilter` (jak metoda w podklasie w Pythonie).
    pub fn set_eventFilter(&self, f: impl Fn(QObject, QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QObject(a[0] as P), QEvent(a[1] as P)); r as u64 }); unsafe { q_QDialog_v_eventFilter_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().eventFilter(…)`.
    pub fn base_eventFilter(&self, a0: impl Ptr<QObject>, a1: impl Ptr<QEvent>) -> bool { unsafe { q_QDialog_v_eventFilter(self.0, a0.p(), a1.p()) != 0 } }
    /// Przesłonięcie `contextMenuEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_contextMenuEvent(&self, f: impl Fn(QContextMenuEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QContextMenuEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QDialog_v_contextMenuEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().contextMenuEvent(…)`.
    pub fn base_contextMenuEvent(&self, a0: impl Ptr<QContextMenuEvent>) { unsafe { q_QDialog_v_contextMenuEvent(self.0, a0.p()); } }
    /// Przesłonięcie `resizeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_resizeEvent(&self, f: impl Fn(QResizeEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QResizeEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QDialog_v_resizeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().resizeEvent(…)`.
    pub fn base_resizeEvent(&self, a0: impl Ptr<QResizeEvent>) { unsafe { q_QDialog_v_resizeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `showEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_showEvent(&self, f: impl Fn(QShowEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QShowEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QDialog_v_showEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().showEvent(…)`.
    pub fn base_showEvent(&self, a0: impl Ptr<QShowEvent>) { unsafe { q_QDialog_v_showEvent(self.0, a0.p()); } }
    /// Przesłonięcie `closeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_closeEvent(&self, f: impl Fn(QCloseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QCloseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QDialog_v_closeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().closeEvent(…)`.
    pub fn base_closeEvent(&self, a0: impl Ptr<QCloseEvent>) { unsafe { q_QDialog_v_closeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `keyPressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_keyPressEvent(&self, f: impl Fn(QKeyEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QKeyEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QDialog_v_keyPressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().keyPressEvent(…)`.
    pub fn base_keyPressEvent(&self, a0: impl Ptr<QKeyEvent>) { unsafe { q_QDialog_v_keyPressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `done` (jak metoda w podklasie w Pythonie).
    pub fn set_done(&self, f: impl Fn(i64) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(a[0] as i64); { let _ = r; 0 } }); unsafe { q_QDialog_v_done_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().done(…)`.
    pub fn base_done(&self, a0: i64) { unsafe { q_QDialog_v_done(self.0, a0); } }
    /// Przesłonięcie `minimumSizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_minimumSizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QDialog_v_minimumSizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().minimumSizeHint(…)`.
    pub fn base_minimumSizeHint(&self) -> QSize { QSize(unsafe { q_QDialog_v_minimumSizeHint(self.0) }) }
    /// Przesłonięcie `sizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_sizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QDialog_v_sizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().sizeHint(…)`.
    pub fn base_sizeHint(&self) -> QSize { QSize(unsafe { q_QDialog_v_sizeHint(self.0) }) }
    /// Przesłonięcie `changeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_changeEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QDialog_v_changeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().changeEvent(…)`.
    pub fn base_changeEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QDialog_v_changeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `hideEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_hideEvent(&self, f: impl Fn(QHideEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QHideEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QDialog_v_hideEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().hideEvent(…)`.
    pub fn base_hideEvent(&self, a0: impl Ptr<QHideEvent>) { unsafe { q_QDialog_v_hideEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dropEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dropEvent(&self, f: impl Fn(QDropEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDropEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QDialog_v_dropEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dropEvent(…)`.
    pub fn base_dropEvent(&self, a0: impl Ptr<QDropEvent>) { unsafe { q_QDialog_v_dropEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragLeaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragLeaveEvent(&self, f: impl Fn(QDragLeaveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragLeaveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QDialog_v_dragLeaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragLeaveEvent(…)`.
    pub fn base_dragLeaveEvent(&self, a0: impl Ptr<QDragLeaveEvent>) { unsafe { q_QDialog_v_dragLeaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragMoveEvent(&self, f: impl Fn(QDragMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QDialog_v_dragMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragMoveEvent(…)`.
    pub fn base_dragMoveEvent(&self, a0: impl Ptr<QDragMoveEvent>) { unsafe { q_QDialog_v_dragMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragEnterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragEnterEvent(&self, f: impl Fn(QDragEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QDialog_v_dragEnterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragEnterEvent(…)`.
    pub fn base_dragEnterEvent(&self, a0: impl Ptr<QDragEnterEvent>) { unsafe { q_QDialog_v_dragEnterEvent(self.0, a0.p()); } }
    /// Przesłonięcie `moveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_moveEvent(&self, f: impl Fn(QMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QDialog_v_moveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().moveEvent(…)`.
    pub fn base_moveEvent(&self, a0: impl Ptr<QMoveEvent>) { unsafe { q_QDialog_v_moveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `paintEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_paintEvent(&self, f: impl Fn(QPaintEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QPaintEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QDialog_v_paintEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().paintEvent(…)`.
    pub fn base_paintEvent(&self, a0: impl Ptr<QPaintEvent>) { unsafe { q_QDialog_v_paintEvent(self.0, a0.p()); } }
    /// Przesłonięcie `leaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_leaveEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QDialog_v_leaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().leaveEvent(…)`.
    pub fn base_leaveEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QDialog_v_leaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `enterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_enterEvent(&self, f: impl Fn(QEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QDialog_v_enterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().enterEvent(…)`.
    pub fn base_enterEvent(&self, a0: impl Ptr<QEnterEvent>) { unsafe { q_QDialog_v_enterEvent(self.0, a0.p()); } }
    /// Przesłonięcie `wheelEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_wheelEvent(&self, f: impl Fn(QWheelEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QWheelEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QDialog_v_wheelEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().wheelEvent(…)`.
    pub fn base_wheelEvent(&self, a0: impl Ptr<QWheelEvent>) { unsafe { q_QDialog_v_wheelEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseMoveEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QDialog_v_mouseMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseMoveEvent(…)`.
    pub fn base_mouseMoveEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QDialog_v_mouseMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseDoubleClickEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseDoubleClickEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QDialog_v_mouseDoubleClickEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseDoubleClickEvent(…)`.
    pub fn base_mouseDoubleClickEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QDialog_v_mouseDoubleClickEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseReleaseEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseReleaseEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QDialog_v_mouseReleaseEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseReleaseEvent(…)`.
    pub fn base_mouseReleaseEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QDialog_v_mouseReleaseEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mousePressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mousePressEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QDialog_v_mousePressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mousePressEvent(…)`.
    pub fn base_mousePressEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QDialog_v_mousePressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `event` (jak metoda w podklasie w Pythonie).
    pub fn set_event(&self, f: impl Fn(QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); r as u64 }); unsafe { q_QDialog_v_event_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().event(…)`.
    pub fn base_event(&self, a0: impl Ptr<QEvent>) -> bool { unsafe { q_QDialog_v_event(self.0, a0.p()) != 0 } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QComboBox(pub P);
impl Ptr<QComboBox> for QComboBox { fn p(&self) -> P { self.0 } }
impl Ptr<QComboBox> for &QComboBox { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QComboBox { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QComboBox { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QComboBox { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QComboBox { fn p(&self) -> P { self.0 } }
impl Default for QComboBox { fn default() -> Self { QComboBox(null_mut()) } }

impl std::ops::Deref for QComboBox { type Target = QWidget; fn deref(&self) -> &QWidget { unsafe { &*(self as *const QComboBox as *const QWidget) } } }

impl QComboBox {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QComboBox { QComboBox(null_mut()) }
    pub fn new() -> QComboBox { QComboBox(unsafe { q_QComboBox_new() }) }
    pub fn placeholderText(&self) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QComboBox_placeholderText(self.0) }) }
    pub fn currentData(&self) -> Json { if !alive(self.0) { return Json::Null; } parse_json(&take_str(unsafe { q_QComboBox_currentData(self.0) })) }
    pub fn clear(&self) { if !alive(self.0) { return (); } unsafe { q_QComboBox_clear(self.0); } }
    pub fn minimumSizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QComboBox_minimumSizeHint(self.0) }) }
    pub fn sizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QComboBox_sizeHint(self.0) }) }
    pub fn view(&self) -> QAbstractItemView { if !alive(self.0) { return QAbstractItemView(null_mut()); } QAbstractItemView(unsafe { q_QComboBox_view(self.0) }) }
    pub fn currentText(&self) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QComboBox_currentText(self.0) }) }
    pub fn currentIndex(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QComboBox_currentIndex(self.0) } }
    pub fn model(&self) -> QAbstractItemModel { if !alive(self.0) { return QAbstractItemModel(null_mut()); } QAbstractItemModel(unsafe { q_QComboBox_model(self.0) }) }
    pub fn count(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QComboBox_count(self.0) } }
    pub fn new_Widget(a0: impl Ptr<QWidget>) -> QComboBox { QComboBox(unsafe { q_QComboBox_new_Widget(a0.p()) }) }
    pub fn setPlaceholderText(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QComboBox_setPlaceholderText(self.0, a0.as_ptr(), a0.len()); } }
    pub fn currentData_i(&self, a0: i64) -> Json { if !alive(self.0) { return Json::Null; } parse_json(&take_str(unsafe { q_QComboBox_currentData_i(self.0, a0) })) }
    pub fn setCurrentText(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QComboBox_setCurrentText(self.0, a0.as_ptr(), a0.len()); } }
    pub fn removeItem(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QComboBox_removeItem(self.0, a0); } }
    pub fn addItem(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QComboBox_addItem(self.0, a0.as_ptr(), a0.len()); } }
    pub fn addItems(&self, a0: &[&str]) { if !alive(self.0) { return (); } let a0 = a0.join("\0"); unsafe { q_QComboBox_addItems(self.0, a0.as_ptr(), a0.len()); } }
    pub fn setCurrentIndex(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QComboBox_setCurrentIndex(self.0, a0); } }
    pub fn setItemDelegate(&self, a0: impl Ptr<QAbstractItemDelegate>) { if !alive(self.0) { return (); } unsafe { q_QComboBox_setItemDelegate(self.0, a0.p()); } }
    pub fn setIconSize(&self, a0: &QSize) { if !alive(self.0) { return (); } unsafe { q_QComboBox_setIconSize(self.0, a0.0); } }
    pub fn setMinimumContentsLength(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QComboBox_setMinimumContentsLength(self.0, a0); } }
    pub fn setSizeAdjustPolicy(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QComboBox_setSizeAdjustPolicy(self.0, a0); } }
    pub fn findData(&self, a0: &Json) -> i64 { if !alive(self.0) { return 0; } let a0 = a0.to_string(); unsafe { q_QComboBox_findData(self.0, a0.as_ptr(), a0.len()) } }
    pub fn findText(&self, a0: &str) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QComboBox_findText(self.0, a0.as_ptr(), a0.len()) } }
    pub fn addItem_s_v(&self, a0: &str, a1: &Json) { if !alive(self.0) { return (); } let a1 = a1.to_string(); unsafe { q_QComboBox_addItem_s_v(self.0, a0.as_ptr(), a0.len(), a1.as_ptr(), a1.len()); } }
    pub fn addItem_Icon_s(&self, a0: &QIcon, a1: &str) { if !alive(self.0) { return (); } unsafe { q_QComboBox_addItem_Icon_s(self.0, a0.0, a1.as_ptr(), a1.len()); } }
    pub fn findData_v_i(&self, a0: &Json, a1: i64) -> i64 { if !alive(self.0) { return 0; } let a0 = a0.to_string(); unsafe { q_QComboBox_findData_v_i(self.0, a0.as_ptr(), a0.len(), a1) } }
    pub fn findText_s_MatchFlag(&self, a0: &str, a1: i64) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QComboBox_findText_s_MatchFlag(self.0, a0.as_ptr(), a0.len(), a1) } }
    pub fn addItem_Icon_s_v(&self, a0: &QIcon, a1: &str, a2: &Json) { if !alive(self.0) { return (); } let a2 = a2.to_string(); unsafe { q_QComboBox_addItem_Icon_s_v(self.0, a0.0, a1.as_ptr(), a1.len(), a2.as_ptr(), a2.len()); } }
    pub fn findData_v_i_MatchFlag(&self, a0: &Json, a1: i64, a2: i64) -> i64 { if !alive(self.0) { return 0; } let a0 = a0.to_string(); unsafe { q_QComboBox_findData_v_i_MatchFlag(self.0, a0.as_ptr(), a0.len(), a1, a2) } }
    pub fn on_currentTextChanged(&self, f: impl Fn(String) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(peek_str(a[0] as P)) }); unsafe { q_QComboBox_on_currentTextChanged(self.0, null_mut(), d, c, r) } }
    pub fn on_currentIndexChanged(&self, f: impl Fn(i64) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(a[0] as i64) }); unsafe { q_QComboBox_on_currentIndexChanged(self.0, null_mut(), d, c, r) } }
    pub fn on_activated(&self, f: impl Fn(i64) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(a[0] as i64) }); unsafe { q_QComboBox_on_activated(self.0, null_mut(), d, c, r) } }
    /// Przesłonięcie `contextMenuEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_contextMenuEvent(&self, f: impl Fn(QContextMenuEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QContextMenuEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QComboBox_v_contextMenuEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().contextMenuEvent(…)`.
    pub fn base_contextMenuEvent(&self, a0: impl Ptr<QContextMenuEvent>) { unsafe { q_QComboBox_v_contextMenuEvent(self.0, a0.p()); } }
    /// Przesłonięcie `wheelEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_wheelEvent(&self, f: impl Fn(QWheelEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QWheelEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QComboBox_v_wheelEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().wheelEvent(…)`.
    pub fn base_wheelEvent(&self, a0: impl Ptr<QWheelEvent>) { unsafe { q_QComboBox_v_wheelEvent(self.0, a0.p()); } }
    /// Przesłonięcie `keyPressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_keyPressEvent(&self, f: impl Fn(QKeyEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QKeyEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QComboBox_v_keyPressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().keyPressEvent(…)`.
    pub fn base_keyPressEvent(&self, a0: impl Ptr<QKeyEvent>) { unsafe { q_QComboBox_v_keyPressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseReleaseEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseReleaseEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QComboBox_v_mouseReleaseEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseReleaseEvent(…)`.
    pub fn base_mouseReleaseEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QComboBox_v_mouseReleaseEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mousePressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mousePressEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QComboBox_v_mousePressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mousePressEvent(…)`.
    pub fn base_mousePressEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QComboBox_v_mousePressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `hideEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_hideEvent(&self, f: impl Fn(QHideEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QHideEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QComboBox_v_hideEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().hideEvent(…)`.
    pub fn base_hideEvent(&self, a0: impl Ptr<QHideEvent>) { unsafe { q_QComboBox_v_hideEvent(self.0, a0.p()); } }
    /// Przesłonięcie `showEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_showEvent(&self, f: impl Fn(QShowEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QShowEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QComboBox_v_showEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().showEvent(…)`.
    pub fn base_showEvent(&self, a0: impl Ptr<QShowEvent>) { unsafe { q_QComboBox_v_showEvent(self.0, a0.p()); } }
    /// Przesłonięcie `paintEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_paintEvent(&self, f: impl Fn(QPaintEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QPaintEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QComboBox_v_paintEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().paintEvent(…)`.
    pub fn base_paintEvent(&self, a0: impl Ptr<QPaintEvent>) { unsafe { q_QComboBox_v_paintEvent(self.0, a0.p()); } }
    /// Przesłonięcie `resizeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_resizeEvent(&self, f: impl Fn(QResizeEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QResizeEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QComboBox_v_resizeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().resizeEvent(…)`.
    pub fn base_resizeEvent(&self, a0: impl Ptr<QResizeEvent>) { unsafe { q_QComboBox_v_resizeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `changeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_changeEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QComboBox_v_changeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().changeEvent(…)`.
    pub fn base_changeEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QComboBox_v_changeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `event` (jak metoda w podklasie w Pythonie).
    pub fn set_event(&self, f: impl Fn(QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); r as u64 }); unsafe { q_QComboBox_v_event_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().event(…)`.
    pub fn base_event(&self, a0: impl Ptr<QEvent>) -> bool { unsafe { q_QComboBox_v_event(self.0, a0.p()) != 0 } }
    /// Przesłonięcie `minimumSizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_minimumSizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QComboBox_v_minimumSizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().minimumSizeHint(…)`.
    pub fn base_minimumSizeHint(&self) -> QSize { QSize(unsafe { q_QComboBox_v_minimumSizeHint(self.0) }) }
    /// Przesłonięcie `sizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_sizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QComboBox_v_sizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().sizeHint(…)`.
    pub fn base_sizeHint(&self) -> QSize { QSize(unsafe { q_QComboBox_v_sizeHint(self.0) }) }
    /// Przesłonięcie `dropEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dropEvent(&self, f: impl Fn(QDropEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDropEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QComboBox_v_dropEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dropEvent(…)`.
    pub fn base_dropEvent(&self, a0: impl Ptr<QDropEvent>) { unsafe { q_QComboBox_v_dropEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragLeaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragLeaveEvent(&self, f: impl Fn(QDragLeaveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragLeaveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QComboBox_v_dragLeaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragLeaveEvent(…)`.
    pub fn base_dragLeaveEvent(&self, a0: impl Ptr<QDragLeaveEvent>) { unsafe { q_QComboBox_v_dragLeaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragMoveEvent(&self, f: impl Fn(QDragMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QComboBox_v_dragMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragMoveEvent(…)`.
    pub fn base_dragMoveEvent(&self, a0: impl Ptr<QDragMoveEvent>) { unsafe { q_QComboBox_v_dragMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragEnterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragEnterEvent(&self, f: impl Fn(QDragEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QComboBox_v_dragEnterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragEnterEvent(…)`.
    pub fn base_dragEnterEvent(&self, a0: impl Ptr<QDragEnterEvent>) { unsafe { q_QComboBox_v_dragEnterEvent(self.0, a0.p()); } }
    /// Przesłonięcie `closeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_closeEvent(&self, f: impl Fn(QCloseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QCloseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QComboBox_v_closeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().closeEvent(…)`.
    pub fn base_closeEvent(&self, a0: impl Ptr<QCloseEvent>) { unsafe { q_QComboBox_v_closeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `moveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_moveEvent(&self, f: impl Fn(QMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QComboBox_v_moveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().moveEvent(…)`.
    pub fn base_moveEvent(&self, a0: impl Ptr<QMoveEvent>) { unsafe { q_QComboBox_v_moveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `leaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_leaveEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QComboBox_v_leaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().leaveEvent(…)`.
    pub fn base_leaveEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QComboBox_v_leaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `enterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_enterEvent(&self, f: impl Fn(QEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QComboBox_v_enterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().enterEvent(…)`.
    pub fn base_enterEvent(&self, a0: impl Ptr<QEnterEvent>) { unsafe { q_QComboBox_v_enterEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseMoveEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QComboBox_v_mouseMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseMoveEvent(…)`.
    pub fn base_mouseMoveEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QComboBox_v_mouseMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseDoubleClickEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseDoubleClickEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QComboBox_v_mouseDoubleClickEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseDoubleClickEvent(…)`.
    pub fn base_mouseDoubleClickEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QComboBox_v_mouseDoubleClickEvent(self.0, a0.p()); } }
    /// Przesłonięcie `eventFilter` (jak metoda w podklasie w Pythonie).
    pub fn set_eventFilter(&self, f: impl Fn(QObject, QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QObject(a[0] as P), QEvent(a[1] as P)); r as u64 }); unsafe { q_QComboBox_v_eventFilter_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().eventFilter(…)`.
    pub fn base_eventFilter(&self, a0: impl Ptr<QObject>, a1: impl Ptr<QEvent>) -> bool { unsafe { q_QComboBox_v_eventFilter(self.0, a0.p(), a1.p()) != 0 } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QPushButton(pub P);
impl Ptr<QPushButton> for QPushButton { fn p(&self) -> P { self.0 } }
impl Ptr<QPushButton> for &QPushButton { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractButton> for QPushButton { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractButton> for &QPushButton { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QPushButton { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QPushButton { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QPushButton { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QPushButton { fn p(&self) -> P { self.0 } }
impl Default for QPushButton { fn default() -> Self { QPushButton(null_mut()) } }

impl std::ops::Deref for QPushButton { type Target = QAbstractButton; fn deref(&self) -> &QAbstractButton { unsafe { &*(self as *const QPushButton as *const QAbstractButton) } } }

impl QPushButton {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QPushButton { QPushButton(null_mut()) }
    pub fn new() -> QPushButton { QPushButton(unsafe { q_QPushButton_new() }) }
    pub fn menu(&self) -> QMenu { if !alive(self.0) { return QMenu(null_mut()); } QMenu(unsafe { q_QPushButton_menu(self.0) }) }
    pub fn minimumSizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QPushButton_minimumSizeHint(self.0) }) }
    pub fn sizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QPushButton_sizeHint(self.0) }) }
    pub fn new_Widget(a0: impl Ptr<QWidget>) -> QPushButton { QPushButton(unsafe { q_QPushButton_new_Widget(a0.p()) }) }
    pub fn new_s(a0: &str) -> QPushButton { QPushButton(unsafe { q_QPushButton_new_s(a0.as_ptr(), a0.len()) }) }
    pub fn setMenu(&self, a0: impl Ptr<QMenu>) { if !alive(self.0) { return (); } unsafe { q_QPushButton_setMenu(self.0, a0.p()); } }
    pub fn new_s_Widget(a0: &str, a1: impl Ptr<QWidget>) -> QPushButton { QPushButton(unsafe { q_QPushButton_new_s_Widget(a0.as_ptr(), a0.len(), a1.p()) }) }
    pub fn new_Icon_s(a0: &QIcon, a1: &str) -> QPushButton { QPushButton(unsafe { q_QPushButton_new_Icon_s(a0.0, a1.as_ptr(), a1.len()) }) }
    pub fn new_Icon_s_Widget(a0: &QIcon, a1: &str, a2: impl Ptr<QWidget>) -> QPushButton { QPushButton(unsafe { q_QPushButton_new_Icon_s_Widget(a0.0, a1.as_ptr(), a1.len(), a2.p()) }) }
    /// Przesłonięcie `mouseMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseMoveEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPushButton_v_mouseMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseMoveEvent(…)`.
    pub fn base_mouseMoveEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QPushButton_v_mouseMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `keyPressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_keyPressEvent(&self, f: impl Fn(QKeyEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QKeyEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPushButton_v_keyPressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().keyPressEvent(…)`.
    pub fn base_keyPressEvent(&self, a0: impl Ptr<QKeyEvent>) { unsafe { q_QPushButton_v_keyPressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `paintEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_paintEvent(&self, f: impl Fn(QPaintEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QPaintEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPushButton_v_paintEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().paintEvent(…)`.
    pub fn base_paintEvent(&self, a0: impl Ptr<QPaintEvent>) { unsafe { q_QPushButton_v_paintEvent(self.0, a0.p()); } }
    /// Przesłonięcie `event` (jak metoda w podklasie w Pythonie).
    pub fn set_event(&self, f: impl Fn(QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); r as u64 }); unsafe { q_QPushButton_v_event_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().event(…)`.
    pub fn base_event(&self, a0: impl Ptr<QEvent>) -> bool { unsafe { q_QPushButton_v_event(self.0, a0.p()) != 0 } }
    /// Przesłonięcie `minimumSizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_minimumSizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QPushButton_v_minimumSizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().minimumSizeHint(…)`.
    pub fn base_minimumSizeHint(&self) -> QSize { QSize(unsafe { q_QPushButton_v_minimumSizeHint(self.0) }) }
    /// Przesłonięcie `sizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_sizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QPushButton_v_sizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().sizeHint(…)`.
    pub fn base_sizeHint(&self) -> QSize { QSize(unsafe { q_QPushButton_v_sizeHint(self.0) }) }
    /// Przesłonięcie `changeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_changeEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPushButton_v_changeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().changeEvent(…)`.
    pub fn base_changeEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QPushButton_v_changeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseReleaseEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseReleaseEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPushButton_v_mouseReleaseEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseReleaseEvent(…)`.
    pub fn base_mouseReleaseEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QPushButton_v_mouseReleaseEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mousePressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mousePressEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPushButton_v_mousePressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mousePressEvent(…)`.
    pub fn base_mousePressEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QPushButton_v_mousePressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `hideEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_hideEvent(&self, f: impl Fn(QHideEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QHideEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPushButton_v_hideEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().hideEvent(…)`.
    pub fn base_hideEvent(&self, a0: impl Ptr<QHideEvent>) { unsafe { q_QPushButton_v_hideEvent(self.0, a0.p()); } }
    /// Przesłonięcie `showEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_showEvent(&self, f: impl Fn(QShowEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QShowEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPushButton_v_showEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().showEvent(…)`.
    pub fn base_showEvent(&self, a0: impl Ptr<QShowEvent>) { unsafe { q_QPushButton_v_showEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dropEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dropEvent(&self, f: impl Fn(QDropEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDropEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPushButton_v_dropEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dropEvent(…)`.
    pub fn base_dropEvent(&self, a0: impl Ptr<QDropEvent>) { unsafe { q_QPushButton_v_dropEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragLeaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragLeaveEvent(&self, f: impl Fn(QDragLeaveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragLeaveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPushButton_v_dragLeaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragLeaveEvent(…)`.
    pub fn base_dragLeaveEvent(&self, a0: impl Ptr<QDragLeaveEvent>) { unsafe { q_QPushButton_v_dragLeaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragMoveEvent(&self, f: impl Fn(QDragMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPushButton_v_dragMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragMoveEvent(…)`.
    pub fn base_dragMoveEvent(&self, a0: impl Ptr<QDragMoveEvent>) { unsafe { q_QPushButton_v_dragMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragEnterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragEnterEvent(&self, f: impl Fn(QDragEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPushButton_v_dragEnterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragEnterEvent(…)`.
    pub fn base_dragEnterEvent(&self, a0: impl Ptr<QDragEnterEvent>) { unsafe { q_QPushButton_v_dragEnterEvent(self.0, a0.p()); } }
    /// Przesłonięcie `contextMenuEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_contextMenuEvent(&self, f: impl Fn(QContextMenuEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QContextMenuEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPushButton_v_contextMenuEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().contextMenuEvent(…)`.
    pub fn base_contextMenuEvent(&self, a0: impl Ptr<QContextMenuEvent>) { unsafe { q_QPushButton_v_contextMenuEvent(self.0, a0.p()); } }
    /// Przesłonięcie `closeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_closeEvent(&self, f: impl Fn(QCloseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QCloseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPushButton_v_closeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().closeEvent(…)`.
    pub fn base_closeEvent(&self, a0: impl Ptr<QCloseEvent>) { unsafe { q_QPushButton_v_closeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `resizeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_resizeEvent(&self, f: impl Fn(QResizeEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QResizeEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPushButton_v_resizeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().resizeEvent(…)`.
    pub fn base_resizeEvent(&self, a0: impl Ptr<QResizeEvent>) { unsafe { q_QPushButton_v_resizeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `moveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_moveEvent(&self, f: impl Fn(QMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPushButton_v_moveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().moveEvent(…)`.
    pub fn base_moveEvent(&self, a0: impl Ptr<QMoveEvent>) { unsafe { q_QPushButton_v_moveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `leaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_leaveEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPushButton_v_leaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().leaveEvent(…)`.
    pub fn base_leaveEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QPushButton_v_leaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `enterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_enterEvent(&self, f: impl Fn(QEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPushButton_v_enterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().enterEvent(…)`.
    pub fn base_enterEvent(&self, a0: impl Ptr<QEnterEvent>) { unsafe { q_QPushButton_v_enterEvent(self.0, a0.p()); } }
    /// Przesłonięcie `wheelEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_wheelEvent(&self, f: impl Fn(QWheelEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QWheelEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPushButton_v_wheelEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().wheelEvent(…)`.
    pub fn base_wheelEvent(&self, a0: impl Ptr<QWheelEvent>) { unsafe { q_QPushButton_v_wheelEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseDoubleClickEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseDoubleClickEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPushButton_v_mouseDoubleClickEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseDoubleClickEvent(…)`.
    pub fn base_mouseDoubleClickEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QPushButton_v_mouseDoubleClickEvent(self.0, a0.p()); } }
    /// Przesłonięcie `eventFilter` (jak metoda w podklasie w Pythonie).
    pub fn set_eventFilter(&self, f: impl Fn(QObject, QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QObject(a[0] as P), QEvent(a[1] as P)); r as u64 }); unsafe { q_QPushButton_v_eventFilter_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().eventFilter(…)`.
    pub fn base_eventFilter(&self, a0: impl Ptr<QObject>, a1: impl Ptr<QEvent>) -> bool { unsafe { q_QPushButton_v_eventFilter(self.0, a0.p(), a1.p()) != 0 } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QStyle(pub P);
impl Ptr<QStyle> for QStyle { fn p(&self) -> P { self.0 } }
impl Ptr<QStyle> for &QStyle { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QStyle { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QStyle { fn p(&self) -> P { self.0 } }
impl Default for QStyle { fn default() -> Self { QStyle(null_mut()) } }

impl std::ops::Deref for QStyle { type Target = QObject; fn deref(&self) -> &QObject { unsafe { &*(self as *const QStyle as *const QObject) } } }

impl QStyle {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QStyle { QStyle(null_mut()) }
    pub fn name(&self) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QStyle_name(self.0) }) }
    pub fn unpolish(&self, a0: impl Ptr<QWidget>) { if !alive(self.0) { return (); } unsafe { q_QStyle_unpolish(self.0, a0.p()); } }
    pub fn unpolish_Application(&self, a0: impl Ptr<QApplication>) { if !alive(self.0) { return (); } unsafe { q_QStyle_unpolish_Application(self.0, a0.p()); } }
    pub fn polish(&self, a0: impl Ptr<QWidget>) { if !alive(self.0) { return (); } unsafe { q_QStyle_polish(self.0, a0.p()); } }
    pub fn polish_Application(&self, a0: impl Ptr<QApplication>) { if !alive(self.0) { return (); } unsafe { q_QStyle_polish_Application(self.0, a0.p()); } }
    pub fn subElementRect(&self, a0: i64, a1: impl Ptr<QStyleOption>) -> QRect { if !alive(self.0) { return QRect(null_mut()); } QRect(unsafe { q_QStyle_subElementRect(self.0, a0, a1.p()) }) }
    pub fn subElementRect_SubElement_StyleOption_Widget(&self, a0: i64, a1: impl Ptr<QStyleOption>, a2: impl Ptr<QWidget>) -> QRect { if !alive(self.0) { return QRect(null_mut()); } QRect(unsafe { q_QStyle_subElementRect_SubElement_StyleOption_Widget(self.0, a0, a1.p(), a2.p()) }) }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QDateTimeEdit(pub P);
impl Ptr<QDateTimeEdit> for QDateTimeEdit { fn p(&self) -> P { self.0 } }
impl Ptr<QDateTimeEdit> for &QDateTimeEdit { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractSpinBox> for QDateTimeEdit { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractSpinBox> for &QDateTimeEdit { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QDateTimeEdit { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QDateTimeEdit { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QDateTimeEdit { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QDateTimeEdit { fn p(&self) -> P { self.0 } }
impl Default for QDateTimeEdit { fn default() -> Self { QDateTimeEdit(null_mut()) } }

impl std::ops::Deref for QDateTimeEdit { type Target = QAbstractSpinBox; fn deref(&self) -> &QAbstractSpinBox { unsafe { &*(self as *const QDateTimeEdit as *const QAbstractSpinBox) } } }

impl QDateTimeEdit {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QDateTimeEdit { QDateTimeEdit(null_mut()) }
    pub fn new() -> QDateTimeEdit { QDateTimeEdit(unsafe { q_QDateTimeEdit_new() }) }
    pub fn clear(&self) { if !alive(self.0) { return (); } unsafe { q_QDateTimeEdit_clear(self.0); } }
    pub fn sizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QDateTimeEdit_sizeHint(self.0) }) }
    pub fn dateTime(&self) -> QDateTime { if !alive(self.0) { return QDateTime(null_mut()); } QDateTime(unsafe { q_QDateTimeEdit_dateTime(self.0) }) }
    pub fn new_Widget(a0: impl Ptr<QWidget>) -> QDateTimeEdit { QDateTimeEdit(unsafe { q_QDateTimeEdit_new_Widget(a0.p()) }) }
    pub fn new_DateTime(a0: &QDateTime) -> QDateTimeEdit { QDateTimeEdit(unsafe { q_QDateTimeEdit_new_DateTime(a0.0) }) }
    pub fn setDateTime(&self, a0: &QDateTime) { if !alive(self.0) { return (); } unsafe { q_QDateTimeEdit_setDateTime(self.0, a0.0); } }
    pub fn setCalendarPopup(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QDateTimeEdit_setCalendarPopup(self.0, a0 as i32); } }
    pub fn setDisplayFormat(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QDateTimeEdit_setDisplayFormat(self.0, a0.as_ptr(), a0.len()); } }
    pub fn new_DateTime_Widget(a0: &QDateTime, a1: impl Ptr<QWidget>) -> QDateTimeEdit { QDateTimeEdit(unsafe { q_QDateTimeEdit_new_DateTime_Widget(a0.0, a1.p()) }) }
    pub fn on_dateTimeChanged(&self, f: impl Fn(QDateTime) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(QDateTime(a[0] as P).lend()) }); unsafe { q_QDateTimeEdit_on_dateTimeChanged(self.0, null_mut(), d, c, r) } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QDialogButtonBox(pub P);
impl Ptr<QDialogButtonBox> for QDialogButtonBox { fn p(&self) -> P { self.0 } }
impl Ptr<QDialogButtonBox> for &QDialogButtonBox { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QDialogButtonBox { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QDialogButtonBox { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QDialogButtonBox { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QDialogButtonBox { fn p(&self) -> P { self.0 } }
impl Default for QDialogButtonBox { fn default() -> Self { QDialogButtonBox(null_mut()) } }

impl std::ops::Deref for QDialogButtonBox { type Target = QWidget; fn deref(&self) -> &QWidget { unsafe { &*(self as *const QDialogButtonBox as *const QWidget) } } }

impl QDialogButtonBox {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QDialogButtonBox { QDialogButtonBox(null_mut()) }
    pub fn new() -> QDialogButtonBox { QDialogButtonBox(unsafe { q_QDialogButtonBox_new() }) }
    pub fn buttons(&self) -> Vec<QAbstractButton> { if !alive(self.0) { return Vec::new(); } take_list(unsafe { q_QDialogButtonBox_buttons(self.0) }).into_iter().map(QAbstractButton).collect() }
    pub fn clear(&self) { if !alive(self.0) { return (); } unsafe { q_QDialogButtonBox_clear(self.0); } }
    pub fn orientation(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QDialogButtonBox_orientation(self.0) } }
    pub fn new_Widget(a0: impl Ptr<QWidget>) -> QDialogButtonBox { QDialogButtonBox(unsafe { q_QDialogButtonBox_new_Widget(a0.p()) }) }
    pub fn new_Orientation(a0: i64) -> QDialogButtonBox { QDialogButtonBox(unsafe { q_QDialogButtonBox_new_Orientation(a0) }) }
    pub fn new_StandardButton(a0: i64) -> QDialogButtonBox { QDialogButtonBox(unsafe { q_QDialogButtonBox_new_StandardButton(a0) }) }
    pub fn button(&self, a0: i64) -> QPushButton { if !alive(self.0) { return QPushButton(null_mut()); } QPushButton(unsafe { q_QDialogButtonBox_button(self.0, a0) }) }
    pub fn removeButton(&self, a0: impl Ptr<QAbstractButton>) { if !alive(self.0) { return (); } unsafe { q_QDialogButtonBox_removeButton(self.0, a0.p()); } }
    pub fn addButton(&self, a0: i64) -> QPushButton { if !alive(self.0) { return QPushButton(null_mut()); } QPushButton(unsafe { q_QDialogButtonBox_addButton(self.0, a0) }) }
    pub fn setOrientation(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QDialogButtonBox_setOrientation(self.0, a0); } }
    pub fn new_Orientation_Widget(a0: i64, a1: impl Ptr<QWidget>) -> QDialogButtonBox { QDialogButtonBox(unsafe { q_QDialogButtonBox_new_Orientation_Widget(a0, a1.p()) }) }
    pub fn new_StandardButton_Widget(a0: i64, a1: impl Ptr<QWidget>) -> QDialogButtonBox { QDialogButtonBox(unsafe { q_QDialogButtonBox_new_StandardButton_Widget(a0, a1.p()) }) }
    pub fn new_StandardButton_Orientation(a0: i64, a1: i64) -> QDialogButtonBox { QDialogButtonBox(unsafe { q_QDialogButtonBox_new_StandardButton_Orientation(a0, a1) }) }
    pub fn addButton_AbstractButton_ButtonRole(&self, a0: impl Ptr<QAbstractButton>, a1: i64) { if !alive(self.0) { return (); } unsafe { q_QDialogButtonBox_addButton_AbstractButton_ButtonRole(self.0, a0.p(), a1); } }
    pub fn addButton_s_ButtonRole(&self, a0: &str, a1: i64) -> QPushButton { if !alive(self.0) { return QPushButton(null_mut()); } QPushButton(unsafe { q_QDialogButtonBox_addButton_s_ButtonRole(self.0, a0.as_ptr(), a0.len(), a1) }) }
    pub fn new_StandardButton_Orientation_Widget(a0: i64, a1: i64, a2: impl Ptr<QWidget>) -> QDialogButtonBox { QDialogButtonBox(unsafe { q_QDialogButtonBox_new_StandardButton_Orientation_Widget(a0, a1, a2.p()) }) }
    pub fn on_rejected(&self, f: impl Fn() + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f() }); unsafe { q_QDialogButtonBox_on_rejected(self.0, null_mut(), d, c, r) } }
    pub fn on_clicked(&self, f: impl Fn(QAbstractButton) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(QAbstractButton(a[0] as P)) }); unsafe { q_QDialogButtonBox_on_clicked(self.0, null_mut(), d, c, r) } }
    pub fn on_accepted(&self, f: impl Fn() + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f() }); unsafe { q_QDialogButtonBox_on_accepted(self.0, null_mut(), d, c, r) } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QFileDialog(pub P);
impl Ptr<QFileDialog> for QFileDialog { fn p(&self) -> P { self.0 } }
impl Ptr<QFileDialog> for &QFileDialog { fn p(&self) -> P { self.0 } }
impl Ptr<QDialog> for QFileDialog { fn p(&self) -> P { self.0 } }
impl Ptr<QDialog> for &QFileDialog { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QFileDialog { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QFileDialog { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QFileDialog { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QFileDialog { fn p(&self) -> P { self.0 } }
impl Default for QFileDialog { fn default() -> Self { QFileDialog(null_mut()) } }

impl std::ops::Deref for QFileDialog { type Target = QDialog; fn deref(&self) -> &QDialog { unsafe { &*(self as *const QFileDialog as *const QDialog) } } }

impl QFileDialog {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QFileDialog { QFileDialog(null_mut()) }
    pub fn new() -> QFileDialog { QFileDialog(unsafe { q_QFileDialog_new() }) }
    pub fn open(&self) { if !alive(self.0) { return (); } unsafe { q_QFileDialog_open(self.0); } }
    pub fn getExistingDirectory() -> String { take_str(unsafe { q_QFileDialog_getExistingDirectory() }) }
    pub fn history(&self) -> Vec<String> { if !alive(self.0) { return Vec::new(); } split0(take_str(unsafe { q_QFileDialog_history(self.0) })) }
    pub fn new_Widget(a0: impl Ptr<QWidget>) -> QFileDialog { QFileDialog(unsafe { q_QFileDialog_new_Widget(a0.p()) }) }
    pub fn setVisible(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QFileDialog_setVisible(self.0, a0 as i32); } }
    pub fn getExistingDirectory_Widget(a0: impl Ptr<QWidget>) -> String { take_str(unsafe { q_QFileDialog_getExistingDirectory_Widget(a0.p()) }) }
    pub fn setItemDelegate(&self, a0: impl Ptr<QAbstractItemDelegate>) { if !alive(self.0) { return (); } unsafe { q_QFileDialog_setItemDelegate(self.0, a0.p()); } }
    pub fn setViewMode(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QFileDialog_setViewMode(self.0, a0); } }
    pub fn new_Widget_WindowType(a0: impl Ptr<QWidget>, a1: i64) -> QFileDialog { QFileDialog(unsafe { q_QFileDialog_new_Widget_WindowType(a0.p(), a1) }) }
    pub fn new_Widget_s(a0: impl Ptr<QWidget>, a1: &str) -> QFileDialog { QFileDialog(unsafe { q_QFileDialog_new_Widget_s(a0.p(), a1.as_ptr(), a1.len()) }) }
    pub fn getExistingDirectory_Widget_s(a0: impl Ptr<QWidget>, a1: &str) -> String { take_str(unsafe { q_QFileDialog_getExistingDirectory_Widget_s(a0.p(), a1.as_ptr(), a1.len()) }) }
    pub fn new_Widget_s_s(a0: impl Ptr<QWidget>, a1: &str, a2: &str) -> QFileDialog { QFileDialog(unsafe { q_QFileDialog_new_Widget_s_s(a0.p(), a1.as_ptr(), a1.len(), a2.as_ptr(), a2.len()) }) }
    pub fn getExistingDirectory_Widget_s_s(a0: impl Ptr<QWidget>, a1: &str, a2: &str) -> String { take_str(unsafe { q_QFileDialog_getExistingDirectory_Widget_s_s(a0.p(), a1.as_ptr(), a1.len(), a2.as_ptr(), a2.len()) }) }
    pub fn new_Widget_s_s_s(a0: impl Ptr<QWidget>, a1: &str, a2: &str, a3: &str) -> QFileDialog { QFileDialog(unsafe { q_QFileDialog_new_Widget_s_s_s(a0.p(), a1.as_ptr(), a1.len(), a2.as_ptr(), a2.len(), a3.as_ptr(), a3.len()) }) }
    pub fn getExistingDirectory_Widget_s_s_Option(a0: impl Ptr<QWidget>, a1: &str, a2: &str, a3: i64) -> String { take_str(unsafe { q_QFileDialog_getExistingDirectory_Widget_s_s_Option(a0.p(), a1.as_ptr(), a1.len(), a2.as_ptr(), a2.len(), a3) }) }
    pub fn on_currentChanged(&self, f: impl Fn(String) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(peek_str(a[0] as P)) }); unsafe { q_QFileDialog_on_currentChanged(self.0, null_mut(), d, c, r) } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QFileIconProvider(pub P);
impl Ptr<QFileIconProvider> for QFileIconProvider { fn p(&self) -> P { self.0 } }
impl Ptr<QFileIconProvider> for &QFileIconProvider { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractFileIconProvider> for QFileIconProvider { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractFileIconProvider> for &QFileIconProvider { fn p(&self) -> P { self.0 } }
impl Default for QFileIconProvider { fn default() -> Self { QFileIconProvider(null_mut()) } }

impl std::ops::Deref for QFileIconProvider { type Target = QAbstractFileIconProvider; fn deref(&self) -> &QAbstractFileIconProvider { unsafe { &*(self as *const QFileIconProvider as *const QAbstractFileIconProvider) } } }

impl QFileIconProvider {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QFileIconProvider { QFileIconProvider(null_mut()) }
    pub fn new() -> QFileIconProvider { QFileIconProvider(unsafe { q_QFileIconProvider_new() }) }
    pub fn icon(&self, a0: i64) -> QIcon { if self.0.is_null() { return QIcon(null_mut()); } QIcon(unsafe { q_QFileIconProvider_icon(self.0, a0) }) }
    pub fn icon_FileInfo(&self, a0: &QFileInfo) -> QIcon { if self.0.is_null() { return QIcon(null_mut()); } QIcon(unsafe { q_QFileIconProvider_icon_FileInfo(self.0, a0.0) }) }
    pub fn delete(self) { if !self.0.is_null() { unsafe { q_QFileIconProvider_delete(self.0) } } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QGraphicsEffect(pub P);
impl Ptr<QGraphicsEffect> for QGraphicsEffect { fn p(&self) -> P { self.0 } }
impl Ptr<QGraphicsEffect> for &QGraphicsEffect { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QGraphicsEffect { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QGraphicsEffect { fn p(&self) -> P { self.0 } }
impl Default for QGraphicsEffect { fn default() -> Self { QGraphicsEffect(null_mut()) } }

impl std::ops::Deref for QGraphicsEffect { type Target = QObject; fn deref(&self) -> &QObject { unsafe { &*(self as *const QGraphicsEffect as *const QObject) } } }

impl QGraphicsEffect {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QGraphicsEffect { QGraphicsEffect(null_mut()) }
    pub fn update(&self) { if !alive(self.0) { return (); } unsafe { q_QGraphicsEffect_update(self.0); } }
    pub fn isEnabled(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QGraphicsEffect_isEnabled(self.0) != 0 } }
    pub fn setEnabled(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QGraphicsEffect_setEnabled(self.0, a0 as i32); } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QGraphicsDropShadowEffect(pub P);
impl Ptr<QGraphicsDropShadowEffect> for QGraphicsDropShadowEffect { fn p(&self) -> P { self.0 } }
impl Ptr<QGraphicsDropShadowEffect> for &QGraphicsDropShadowEffect { fn p(&self) -> P { self.0 } }
impl Ptr<QGraphicsEffect> for QGraphicsDropShadowEffect { fn p(&self) -> P { self.0 } }
impl Ptr<QGraphicsEffect> for &QGraphicsDropShadowEffect { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QGraphicsDropShadowEffect { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QGraphicsDropShadowEffect { fn p(&self) -> P { self.0 } }
impl Default for QGraphicsDropShadowEffect { fn default() -> Self { QGraphicsDropShadowEffect(null_mut()) } }

impl std::ops::Deref for QGraphicsDropShadowEffect { type Target = QGraphicsEffect; fn deref(&self) -> &QGraphicsEffect { unsafe { &*(self as *const QGraphicsDropShadowEffect as *const QGraphicsEffect) } } }

impl QGraphicsDropShadowEffect {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QGraphicsDropShadowEffect { QGraphicsDropShadowEffect(null_mut()) }
    pub fn new() -> QGraphicsDropShadowEffect { QGraphicsDropShadowEffect(unsafe { q_QGraphicsDropShadowEffect_new() }) }
    pub fn color(&self) -> QColor { if !alive(self.0) { return QColor(null_mut()); } QColor(unsafe { q_QGraphicsDropShadowEffect_color(self.0) }) }
    pub fn new_Object(a0: impl Ptr<QObject>) -> QGraphicsDropShadowEffect { QGraphicsDropShadowEffect(unsafe { q_QGraphicsDropShadowEffect_new_Object(a0.p()) }) }
    pub fn setColor(&self, a0: &QColor) { if !alive(self.0) { return (); } unsafe { q_QGraphicsDropShadowEffect_setColor(self.0, a0.0); } }
    pub fn setBlurRadius(&self, a0: f64) { if !alive(self.0) { return (); } unsafe { q_QGraphicsDropShadowEffect_setBlurRadius(self.0, a0); } }
    pub fn setOffset(&self, a0: &QPointF) { if !alive(self.0) { return (); } unsafe { q_QGraphicsDropShadowEffect_setOffset(self.0, a0.0); } }
    pub fn setOffset_f(&self, a0: f64) { if !alive(self.0) { return (); } unsafe { q_QGraphicsDropShadowEffect_setOffset_f(self.0, a0); } }
    pub fn setOffset_f_f(&self, a0: f64, a1: f64) { if !alive(self.0) { return (); } unsafe { q_QGraphicsDropShadowEffect_setOffset_f_f(self.0, a0, a1); } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QGraphicsOpacityEffect(pub P);
impl Ptr<QGraphicsOpacityEffect> for QGraphicsOpacityEffect { fn p(&self) -> P { self.0 } }
impl Ptr<QGraphicsOpacityEffect> for &QGraphicsOpacityEffect { fn p(&self) -> P { self.0 } }
impl Ptr<QGraphicsEffect> for QGraphicsOpacityEffect { fn p(&self) -> P { self.0 } }
impl Ptr<QGraphicsEffect> for &QGraphicsOpacityEffect { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QGraphicsOpacityEffect { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QGraphicsOpacityEffect { fn p(&self) -> P { self.0 } }
impl Default for QGraphicsOpacityEffect { fn default() -> Self { QGraphicsOpacityEffect(null_mut()) } }

impl std::ops::Deref for QGraphicsOpacityEffect { type Target = QGraphicsEffect; fn deref(&self) -> &QGraphicsEffect { unsafe { &*(self as *const QGraphicsOpacityEffect as *const QGraphicsEffect) } } }

impl QGraphicsOpacityEffect {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QGraphicsOpacityEffect { QGraphicsOpacityEffect(null_mut()) }
    pub fn new() -> QGraphicsOpacityEffect { QGraphicsOpacityEffect(unsafe { q_QGraphicsOpacityEffect_new() }) }
    pub fn new_Object(a0: impl Ptr<QObject>) -> QGraphicsOpacityEffect { QGraphicsOpacityEffect(unsafe { q_QGraphicsOpacityEffect_new_Object(a0.p()) }) }
    pub fn setOpacity(&self, a0: f64) { if !alive(self.0) { return (); } unsafe { q_QGraphicsOpacityEffect_setOpacity(self.0, a0); } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QGridLayout(pub P);
impl Ptr<QGridLayout> for QGridLayout { fn p(&self) -> P { self.0 } }
impl Ptr<QGridLayout> for &QGridLayout { fn p(&self) -> P { self.0 } }
impl Ptr<QLayout> for QGridLayout { fn p(&self) -> P { self.0 } }
impl Ptr<QLayout> for &QGridLayout { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QGridLayout { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QGridLayout { fn p(&self) -> P { self.0 } }
impl Default for QGridLayout { fn default() -> Self { QGridLayout(null_mut()) } }

impl std::ops::Deref for QGridLayout { type Target = QLayout; fn deref(&self) -> &QLayout { unsafe { &*(self as *const QGridLayout as *const QLayout) } } }

impl QGridLayout {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QGridLayout { QGridLayout(null_mut()) }
    pub fn new() -> QGridLayout { QGridLayout(unsafe { q_QGridLayout_new() }) }
    pub fn count(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QGridLayout_count(self.0) } }
    pub fn rowCount(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QGridLayout_rowCount(self.0) } }
    pub fn sizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QGridLayout_sizeHint(self.0) }) }
    pub fn new_Widget(a0: impl Ptr<QWidget>) -> QGridLayout { QGridLayout(unsafe { q_QGridLayout_new_Widget(a0.p()) }) }
    pub fn setSpacing(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QGridLayout_setSpacing(self.0, a0); } }
    pub fn setVerticalSpacing(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QGridLayout_setVerticalSpacing(self.0, a0); } }
    pub fn setHorizontalSpacing(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QGridLayout_setHorizontalSpacing(self.0, a0); } }
    pub fn setGeometry(&self, a0: &QRect) { if !alive(self.0) { return (); } unsafe { q_QGridLayout_setGeometry(self.0, a0.0); } }
    pub fn takeAt(&self, a0: i64) -> QLayoutItem { if !alive(self.0) { return QLayoutItem(null_mut()); } QLayoutItem(unsafe { q_QGridLayout_takeAt(self.0, a0) }) }
    pub fn itemAt(&self, a0: i64) -> QLayoutItem { if !alive(self.0) { return QLayoutItem(null_mut()); } QLayoutItem(unsafe { q_QGridLayout_itemAt(self.0, a0) }) }
    pub fn addWidget(&self, a0: impl Ptr<QWidget>) { if !alive(self.0) { return (); } unsafe { q_QGridLayout_addWidget(self.0, a0.p()); } }
    pub fn setColumnStretch(&self, a0: i64, a1: i64) { if !alive(self.0) { return (); } unsafe { q_QGridLayout_setColumnStretch(self.0, a0, a1); } }
    pub fn addItem(&self, a0: impl Ptr<QLayoutItem>, a1: i64, a2: i64) { if !alive(self.0) { return (); } unsafe { q_QGridLayout_addItem(self.0, a0.p(), a1, a2); } }
    pub fn addLayout(&self, a0: impl Ptr<QLayout>, a1: i64, a2: i64) { if !alive(self.0) { return (); } unsafe { q_QGridLayout_addLayout(self.0, a0.p(), a1, a2); } }
    pub fn addWidget_Widget_i_i(&self, a0: impl Ptr<QWidget>, a1: i64, a2: i64) { if !alive(self.0) { return (); } unsafe { q_QGridLayout_addWidget_Widget_i_i(self.0, a0.p(), a1, a2); } }
    pub fn addItem_LayoutItem_i_i_i(&self, a0: impl Ptr<QLayoutItem>, a1: i64, a2: i64, a3: i64) { if !alive(self.0) { return (); } unsafe { q_QGridLayout_addItem_LayoutItem_i_i_i(self.0, a0.p(), a1, a2, a3); } }
    pub fn addLayout_Layout_i_i_AlignmentFlag(&self, a0: impl Ptr<QLayout>, a1: i64, a2: i64, a3: i64) { if !alive(self.0) { return (); } unsafe { q_QGridLayout_addLayout_Layout_i_i_AlignmentFlag(self.0, a0.p(), a1, a2, a3); } }
    pub fn addWidget_Widget_i_i_AlignmentFlag(&self, a0: impl Ptr<QWidget>, a1: i64, a2: i64, a3: i64) { if !alive(self.0) { return (); } unsafe { q_QGridLayout_addWidget_Widget_i_i_AlignmentFlag(self.0, a0.p(), a1, a2, a3); } }
    pub fn addItem_LayoutItem_i_i_i_i(&self, a0: impl Ptr<QLayoutItem>, a1: i64, a2: i64, a3: i64, a4: i64) { if !alive(self.0) { return (); } unsafe { q_QGridLayout_addItem_LayoutItem_i_i_i_i(self.0, a0.p(), a1, a2, a3, a4); } }
    pub fn addLayout_Layout_i_i_i_i(&self, a0: impl Ptr<QLayout>, a1: i64, a2: i64, a3: i64, a4: i64) { if !alive(self.0) { return (); } unsafe { q_QGridLayout_addLayout_Layout_i_i_i_i(self.0, a0.p(), a1, a2, a3, a4); } }
    pub fn addWidget_Widget_i_i_i_i(&self, a0: impl Ptr<QWidget>, a1: i64, a2: i64, a3: i64, a4: i64) { if !alive(self.0) { return (); } unsafe { q_QGridLayout_addWidget_Widget_i_i_i_i(self.0, a0.p(), a1, a2, a3, a4); } }
    pub fn addItem_LayoutItem_i_i_i_i_AlignmentFlag(&self, a0: impl Ptr<QLayoutItem>, a1: i64, a2: i64, a3: i64, a4: i64, a5: i64) { if !alive(self.0) { return (); } unsafe { q_QGridLayout_addItem_LayoutItem_i_i_i_i_AlignmentFlag(self.0, a0.p(), a1, a2, a3, a4, a5); } }
    pub fn addLayout_Layout_i_i_i_i_AlignmentFlag(&self, a0: impl Ptr<QLayout>, a1: i64, a2: i64, a3: i64, a4: i64, a5: i64) { if !alive(self.0) { return (); } unsafe { q_QGridLayout_addLayout_Layout_i_i_i_i_AlignmentFlag(self.0, a0.p(), a1, a2, a3, a4, a5); } }
    pub fn addWidget_Widget_i_i_i_i_AlignmentFlag(&self, a0: impl Ptr<QWidget>, a1: i64, a2: i64, a3: i64, a4: i64, a5: i64) { if !alive(self.0) { return (); } unsafe { q_QGridLayout_addWidget_Widget_i_i_i_i_AlignmentFlag(self.0, a0.p(), a1, a2, a3, a4, a5); } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QHeaderView(pub P);
impl Ptr<QHeaderView> for QHeaderView { fn p(&self) -> P { self.0 } }
impl Ptr<QHeaderView> for &QHeaderView { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractItemView> for QHeaderView { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractItemView> for &QHeaderView { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractScrollArea> for QHeaderView { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractScrollArea> for &QHeaderView { fn p(&self) -> P { self.0 } }
impl Ptr<QFrame> for QHeaderView { fn p(&self) -> P { self.0 } }
impl Ptr<QFrame> for &QHeaderView { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QHeaderView { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QHeaderView { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QHeaderView { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QHeaderView { fn p(&self) -> P { self.0 } }
impl Default for QHeaderView { fn default() -> Self { QHeaderView(null_mut()) } }

impl std::ops::Deref for QHeaderView { type Target = QAbstractItemView; fn deref(&self) -> &QAbstractItemView { unsafe { &*(self as *const QHeaderView as *const QAbstractItemView) } } }

impl QHeaderView {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QHeaderView { QHeaderView(null_mut()) }
    pub fn reset(&self) { if !alive(self.0) { return (); } unsafe { q_QHeaderView_reset(self.0); } }
    pub fn count(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QHeaderView_count(self.0) } }
    pub fn sizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QHeaderView_sizeHint(self.0) }) }
    pub fn orientation(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QHeaderView_orientation(self.0) } }
    pub fn new(a0: i64) -> QHeaderView { QHeaderView(unsafe { q_QHeaderView_new(a0) }) }
    pub fn setVisible(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QHeaderView_setVisible(self.0, a0 as i32); } }
    pub fn setSectionResizeMode(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QHeaderView_setSectionResizeMode(self.0, a0); } }
    pub fn setOffset(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QHeaderView_setOffset(self.0, a0); } }
    pub fn setStretchLastSection(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QHeaderView_setStretchLastSection(self.0, a0 as i32); } }
    pub fn new_Orientation_Widget(a0: i64, a1: impl Ptr<QWidget>) -> QHeaderView { QHeaderView(unsafe { q_QHeaderView_new_Orientation_Widget(a0, a1.p()) }) }
    pub fn setSectionResizeMode_i_ResizeMode(&self, a0: i64, a1: i64) { if !alive(self.0) { return (); } unsafe { q_QHeaderView_setSectionResizeMode_i_ResizeMode(self.0, a0, a1); } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QInputDialog(pub P);
impl Ptr<QInputDialog> for QInputDialog { fn p(&self) -> P { self.0 } }
impl Ptr<QInputDialog> for &QInputDialog { fn p(&self) -> P { self.0 } }
impl Ptr<QDialog> for QInputDialog { fn p(&self) -> P { self.0 } }
impl Ptr<QDialog> for &QInputDialog { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QInputDialog { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QInputDialog { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QInputDialog { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QInputDialog { fn p(&self) -> P { self.0 } }
impl Default for QInputDialog { fn default() -> Self { QInputDialog(null_mut()) } }

impl std::ops::Deref for QInputDialog { type Target = QDialog; fn deref(&self) -> &QDialog { unsafe { &*(self as *const QInputDialog as *const QDialog) } } }

impl QInputDialog {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QInputDialog { QInputDialog(null_mut()) }
    pub fn new() -> QInputDialog { QInputDialog(unsafe { q_QInputDialog_new() }) }
    pub fn sizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QInputDialog_sizeHint(self.0) }) }
    pub fn minimumSizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QInputDialog_minimumSizeHint(self.0) }) }
    pub fn open(&self) { if !alive(self.0) { return (); } unsafe { q_QInputDialog_open(self.0); } }
    pub fn new_Widget(a0: impl Ptr<QWidget>) -> QInputDialog { QInputDialog(unsafe { q_QInputDialog_new_Widget(a0.p()) }) }
    pub fn done(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QInputDialog_done(self.0, a0); } }
    pub fn setVisible(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QInputDialog_setVisible(self.0, a0 as i32); } }
    pub fn new_Widget_WindowType(a0: impl Ptr<QWidget>, a1: i64) -> QInputDialog { QInputDialog(unsafe { q_QInputDialog_new_Widget_WindowType(a0.p(), a1) }) }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QLabel(pub P);
impl Ptr<QLabel> for QLabel { fn p(&self) -> P { self.0 } }
impl Ptr<QLabel> for &QLabel { fn p(&self) -> P { self.0 } }
impl Ptr<QFrame> for QLabel { fn p(&self) -> P { self.0 } }
impl Ptr<QFrame> for &QLabel { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QLabel { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QLabel { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QLabel { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QLabel { fn p(&self) -> P { self.0 } }
impl Default for QLabel { fn default() -> Self { QLabel(null_mut()) } }

impl std::ops::Deref for QLabel { type Target = QFrame; fn deref(&self) -> &QFrame { unsafe { &*(self as *const QLabel as *const QFrame) } } }

impl QLabel {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QLabel { QLabel(null_mut()) }
    pub fn new() -> QLabel { QLabel(unsafe { q_QLabel_new() }) }
    pub fn selectedText(&self) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QLabel_selectedText(self.0) }) }
    pub fn clear(&self) { if !alive(self.0) { return (); } unsafe { q_QLabel_clear(self.0); } }
    pub fn textInteractionFlags(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QLabel_textInteractionFlags(self.0) } }
    pub fn minimumSizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QLabel_minimumSizeHint(self.0) }) }
    pub fn sizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QLabel_sizeHint(self.0) }) }
    pub fn indent(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QLabel_indent(self.0) } }
    pub fn wordWrap(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QLabel_wordWrap(self.0) != 0 } }
    pub fn alignment(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QLabel_alignment(self.0) } }
    pub fn textFormat(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QLabel_textFormat(self.0) } }
    pub fn pixmap(&self) -> QPixmap { if !alive(self.0) { return QPixmap(null_mut()); } QPixmap(unsafe { q_QLabel_pixmap(self.0) }) }
    pub fn text(&self) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QLabel_text(self.0) }) }
    pub fn new_Widget(a0: impl Ptr<QWidget>) -> QLabel { QLabel(unsafe { q_QLabel_new_Widget(a0.p()) }) }
    pub fn new_s(a0: &str) -> QLabel { QLabel(unsafe { q_QLabel_new_s(a0.as_ptr(), a0.len()) }) }
    pub fn setText(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QLabel_setText(self.0, a0.as_ptr(), a0.len()); } }
    pub fn setPixmap(&self, a0: &QPixmap) { if !alive(self.0) { return (); } unsafe { q_QLabel_setPixmap(self.0, a0.0); } }
    pub fn setTextInteractionFlags(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QLabel_setTextInteractionFlags(self.0, a0); } }
    pub fn setScaledContents(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QLabel_setScaledContents(self.0, a0 as i32); } }
    pub fn setWordWrap(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QLabel_setWordWrap(self.0, a0 as i32); } }
    pub fn setAlignment(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QLabel_setAlignment(self.0, a0); } }
    pub fn setTextFormat(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QLabel_setTextFormat(self.0, a0); } }
    pub fn new_Widget_WindowType(a0: impl Ptr<QWidget>, a1: i64) -> QLabel { QLabel(unsafe { q_QLabel_new_Widget_WindowType(a0.p(), a1) }) }
    pub fn new_s_Widget(a0: &str, a1: impl Ptr<QWidget>) -> QLabel { QLabel(unsafe { q_QLabel_new_s_Widget(a0.as_ptr(), a0.len(), a1.p()) }) }
    pub fn new_s_Widget_WindowType(a0: &str, a1: impl Ptr<QWidget>, a2: i64) -> QLabel { QLabel(unsafe { q_QLabel_new_s_Widget_WindowType(a0.as_ptr(), a0.len(), a1.p(), a2) }) }
    /// Przesłonięcie `contextMenuEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_contextMenuEvent(&self, f: impl Fn(QContextMenuEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QContextMenuEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLabel_v_contextMenuEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().contextMenuEvent(…)`.
    pub fn base_contextMenuEvent(&self, a0: impl Ptr<QContextMenuEvent>) { unsafe { q_QLabel_v_contextMenuEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseReleaseEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseReleaseEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLabel_v_mouseReleaseEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseReleaseEvent(…)`.
    pub fn base_mouseReleaseEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QLabel_v_mouseReleaseEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseMoveEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLabel_v_mouseMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseMoveEvent(…)`.
    pub fn base_mouseMoveEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QLabel_v_mouseMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mousePressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mousePressEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLabel_v_mousePressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mousePressEvent(…)`.
    pub fn base_mousePressEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QLabel_v_mousePressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `keyPressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_keyPressEvent(&self, f: impl Fn(QKeyEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QKeyEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLabel_v_keyPressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().keyPressEvent(…)`.
    pub fn base_keyPressEvent(&self, a0: impl Ptr<QKeyEvent>) { unsafe { q_QLabel_v_keyPressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `changeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_changeEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLabel_v_changeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().changeEvent(…)`.
    pub fn base_changeEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QLabel_v_changeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `paintEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_paintEvent(&self, f: impl Fn(QPaintEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QPaintEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLabel_v_paintEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().paintEvent(…)`.
    pub fn base_paintEvent(&self, a0: impl Ptr<QPaintEvent>) { unsafe { q_QLabel_v_paintEvent(self.0, a0.p()); } }
    /// Przesłonięcie `event` (jak metoda w podklasie w Pythonie).
    pub fn set_event(&self, f: impl Fn(QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); r as u64 }); unsafe { q_QLabel_v_event_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().event(…)`.
    pub fn base_event(&self, a0: impl Ptr<QEvent>) -> bool { unsafe { q_QLabel_v_event(self.0, a0.p()) != 0 } }
    /// Przesłonięcie `minimumSizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_minimumSizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QLabel_v_minimumSizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().minimumSizeHint(…)`.
    pub fn base_minimumSizeHint(&self) -> QSize { QSize(unsafe { q_QLabel_v_minimumSizeHint(self.0) }) }
    /// Przesłonięcie `sizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_sizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QLabel_v_sizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().sizeHint(…)`.
    pub fn base_sizeHint(&self) -> QSize { QSize(unsafe { q_QLabel_v_sizeHint(self.0) }) }
    /// Przesłonięcie `hideEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_hideEvent(&self, f: impl Fn(QHideEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QHideEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLabel_v_hideEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().hideEvent(…)`.
    pub fn base_hideEvent(&self, a0: impl Ptr<QHideEvent>) { unsafe { q_QLabel_v_hideEvent(self.0, a0.p()); } }
    /// Przesłonięcie `showEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_showEvent(&self, f: impl Fn(QShowEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QShowEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLabel_v_showEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().showEvent(…)`.
    pub fn base_showEvent(&self, a0: impl Ptr<QShowEvent>) { unsafe { q_QLabel_v_showEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dropEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dropEvent(&self, f: impl Fn(QDropEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDropEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLabel_v_dropEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dropEvent(…)`.
    pub fn base_dropEvent(&self, a0: impl Ptr<QDropEvent>) { unsafe { q_QLabel_v_dropEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragLeaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragLeaveEvent(&self, f: impl Fn(QDragLeaveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragLeaveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLabel_v_dragLeaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragLeaveEvent(…)`.
    pub fn base_dragLeaveEvent(&self, a0: impl Ptr<QDragLeaveEvent>) { unsafe { q_QLabel_v_dragLeaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragMoveEvent(&self, f: impl Fn(QDragMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLabel_v_dragMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragMoveEvent(…)`.
    pub fn base_dragMoveEvent(&self, a0: impl Ptr<QDragMoveEvent>) { unsafe { q_QLabel_v_dragMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragEnterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragEnterEvent(&self, f: impl Fn(QDragEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLabel_v_dragEnterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragEnterEvent(…)`.
    pub fn base_dragEnterEvent(&self, a0: impl Ptr<QDragEnterEvent>) { unsafe { q_QLabel_v_dragEnterEvent(self.0, a0.p()); } }
    /// Przesłonięcie `closeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_closeEvent(&self, f: impl Fn(QCloseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QCloseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLabel_v_closeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().closeEvent(…)`.
    pub fn base_closeEvent(&self, a0: impl Ptr<QCloseEvent>) { unsafe { q_QLabel_v_closeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `resizeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_resizeEvent(&self, f: impl Fn(QResizeEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QResizeEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLabel_v_resizeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().resizeEvent(…)`.
    pub fn base_resizeEvent(&self, a0: impl Ptr<QResizeEvent>) { unsafe { q_QLabel_v_resizeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `moveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_moveEvent(&self, f: impl Fn(QMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLabel_v_moveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().moveEvent(…)`.
    pub fn base_moveEvent(&self, a0: impl Ptr<QMoveEvent>) { unsafe { q_QLabel_v_moveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `leaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_leaveEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLabel_v_leaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().leaveEvent(…)`.
    pub fn base_leaveEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QLabel_v_leaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `enterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_enterEvent(&self, f: impl Fn(QEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLabel_v_enterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().enterEvent(…)`.
    pub fn base_enterEvent(&self, a0: impl Ptr<QEnterEvent>) { unsafe { q_QLabel_v_enterEvent(self.0, a0.p()); } }
    /// Przesłonięcie `wheelEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_wheelEvent(&self, f: impl Fn(QWheelEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QWheelEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLabel_v_wheelEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().wheelEvent(…)`.
    pub fn base_wheelEvent(&self, a0: impl Ptr<QWheelEvent>) { unsafe { q_QLabel_v_wheelEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseDoubleClickEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseDoubleClickEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLabel_v_mouseDoubleClickEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseDoubleClickEvent(…)`.
    pub fn base_mouseDoubleClickEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QLabel_v_mouseDoubleClickEvent(self.0, a0.p()); } }
    /// Przesłonięcie `eventFilter` (jak metoda w podklasie w Pythonie).
    pub fn set_eventFilter(&self, f: impl Fn(QObject, QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QObject(a[0] as P), QEvent(a[1] as P)); r as u64 }); unsafe { q_QLabel_v_eventFilter_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().eventFilter(…)`.
    pub fn base_eventFilter(&self, a0: impl Ptr<QObject>, a1: impl Ptr<QEvent>) -> bool { unsafe { q_QLabel_v_eventFilter(self.0, a0.p(), a1.p()) != 0 } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QLineEdit(pub P);
impl Ptr<QLineEdit> for QLineEdit { fn p(&self) -> P { self.0 } }
impl Ptr<QLineEdit> for &QLineEdit { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QLineEdit { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QLineEdit { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QLineEdit { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QLineEdit { fn p(&self) -> P { self.0 } }
impl Default for QLineEdit { fn default() -> Self { QLineEdit(null_mut()) } }

impl std::ops::Deref for QLineEdit { type Target = QWidget; fn deref(&self) -> &QWidget { unsafe { &*(self as *const QLineEdit as *const QWidget) } } }

impl QLineEdit {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QLineEdit { QLineEdit(null_mut()) }
    pub fn new() -> QLineEdit { QLineEdit(unsafe { q_QLineEdit_new() }) }
    pub fn placeholderText(&self) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QLineEdit_placeholderText(self.0) }) }
    pub fn copy(&self) { if !alive(self.0) { return (); } unsafe { q_QLineEdit_copy(self.0); } }
    pub fn selectAll(&self) { if !alive(self.0) { return (); } unsafe { q_QLineEdit_selectAll(self.0); } }
    pub fn clear(&self) { if !alive(self.0) { return (); } unsafe { q_QLineEdit_clear(self.0); } }
    pub fn selectedText(&self) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QLineEdit_selectedText(self.0) }) }
    pub fn isModified(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QLineEdit_isModified(self.0) != 0 } }
    pub fn alignment(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QLineEdit_alignment(self.0) } }
    pub fn minimumSizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QLineEdit_minimumSizeHint(self.0) }) }
    pub fn sizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QLineEdit_sizeHint(self.0) }) }
    pub fn text(&self) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QLineEdit_text(self.0) }) }
    pub fn new_Widget(a0: impl Ptr<QWidget>) -> QLineEdit { QLineEdit(unsafe { q_QLineEdit_new_Widget(a0.p()) }) }
    pub fn new_s(a0: &str) -> QLineEdit { QLineEdit(unsafe { q_QLineEdit_new_s(a0.as_ptr(), a0.len()) }) }
    pub fn addAction(&self, a0: impl Ptr<QAction>) { if !alive(self.0) { return (); } unsafe { q_QLineEdit_addAction(self.0, a0.p()); } }
    pub fn setClearButtonEnabled(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QLineEdit_setClearButtonEnabled(self.0, a0 as i32); } }
    pub fn setPlaceholderText(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QLineEdit_setPlaceholderText(self.0, a0.as_ptr(), a0.len()); } }
    pub fn insert(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QLineEdit_insert(self.0, a0.as_ptr(), a0.len()); } }
    pub fn setText(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QLineEdit_setText(self.0, a0.as_ptr(), a0.len()); } }
    pub fn setModified(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QLineEdit_setModified(self.0, a0 as i32); } }
    pub fn end(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QLineEdit_end(self.0, a0 as i32); } }
    pub fn home(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QLineEdit_home(self.0, a0 as i32); } }
    pub fn setAlignment(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QLineEdit_setAlignment(self.0, a0); } }
    pub fn setReadOnly(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QLineEdit_setReadOnly(self.0, a0 as i32); } }
    pub fn new_s_Widget(a0: &str, a1: impl Ptr<QWidget>) -> QLineEdit { QLineEdit(unsafe { q_QLineEdit_new_s_Widget(a0.as_ptr(), a0.len(), a1.p()) }) }
    pub fn addAction_Action_ActionPosition(&self, a0: impl Ptr<QAction>, a1: i64) { if !alive(self.0) { return (); } unsafe { q_QLineEdit_addAction_Action_ActionPosition(self.0, a0.p(), a1); } }
    pub fn addAction_Icon_ActionPosition(&self, a0: &QIcon, a1: i64) -> QAction { if !alive(self.0) { return QAction(null_mut()); } QAction(unsafe { q_QLineEdit_addAction_Icon_ActionPosition(self.0, a0.0, a1) }) }
    pub fn setTextMargins(&self, a0: i64, a1: i64, a2: i64, a3: i64) { if !alive(self.0) { return (); } unsafe { q_QLineEdit_setTextMargins(self.0, a0, a1, a2, a3); } }
    pub fn on_editingFinished(&self, f: impl Fn() + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f() }); unsafe { q_QLineEdit_on_editingFinished(self.0, null_mut(), d, c, r) } }
    pub fn on_returnPressed(&self, f: impl Fn() + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f() }); unsafe { q_QLineEdit_on_returnPressed(self.0, null_mut(), d, c, r) } }
    pub fn on_textEdited(&self, f: impl Fn(String) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(peek_str(a[0] as P)) }); unsafe { q_QLineEdit_on_textEdited(self.0, null_mut(), d, c, r) } }
    pub fn on_textChanged(&self, f: impl Fn(String) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(peek_str(a[0] as P)) }); unsafe { q_QLineEdit_on_textChanged(self.0, null_mut(), d, c, r) } }
    /// Przesłonięcie `event` (jak metoda w podklasie w Pythonie).
    pub fn set_event(&self, f: impl Fn(QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); r as u64 }); unsafe { q_QLineEdit_v_event_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().event(…)`.
    pub fn base_event(&self, a0: impl Ptr<QEvent>) -> bool { unsafe { q_QLineEdit_v_event(self.0, a0.p()) != 0 } }
    /// Przesłonięcie `contextMenuEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_contextMenuEvent(&self, f: impl Fn(QContextMenuEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QContextMenuEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLineEdit_v_contextMenuEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().contextMenuEvent(…)`.
    pub fn base_contextMenuEvent(&self, a0: impl Ptr<QContextMenuEvent>) { unsafe { q_QLineEdit_v_contextMenuEvent(self.0, a0.p()); } }
    /// Przesłonięcie `changeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_changeEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLineEdit_v_changeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().changeEvent(…)`.
    pub fn base_changeEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QLineEdit_v_changeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dropEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dropEvent(&self, f: impl Fn(QDropEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDropEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLineEdit_v_dropEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dropEvent(…)`.
    pub fn base_dropEvent(&self, a0: impl Ptr<QDropEvent>) { unsafe { q_QLineEdit_v_dropEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragLeaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragLeaveEvent(&self, f: impl Fn(QDragLeaveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragLeaveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLineEdit_v_dragLeaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragLeaveEvent(…)`.
    pub fn base_dragLeaveEvent(&self, a0: impl Ptr<QDragLeaveEvent>) { unsafe { q_QLineEdit_v_dragLeaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragMoveEvent(&self, f: impl Fn(QDragMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLineEdit_v_dragMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragMoveEvent(…)`.
    pub fn base_dragMoveEvent(&self, a0: impl Ptr<QDragMoveEvent>) { unsafe { q_QLineEdit_v_dragMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragEnterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragEnterEvent(&self, f: impl Fn(QDragEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLineEdit_v_dragEnterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragEnterEvent(…)`.
    pub fn base_dragEnterEvent(&self, a0: impl Ptr<QDragEnterEvent>) { unsafe { q_QLineEdit_v_dragEnterEvent(self.0, a0.p()); } }
    /// Przesłonięcie `paintEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_paintEvent(&self, f: impl Fn(QPaintEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QPaintEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLineEdit_v_paintEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().paintEvent(…)`.
    pub fn base_paintEvent(&self, a0: impl Ptr<QPaintEvent>) { unsafe { q_QLineEdit_v_paintEvent(self.0, a0.p()); } }
    /// Przesłonięcie `keyPressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_keyPressEvent(&self, f: impl Fn(QKeyEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QKeyEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLineEdit_v_keyPressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().keyPressEvent(…)`.
    pub fn base_keyPressEvent(&self, a0: impl Ptr<QKeyEvent>) { unsafe { q_QLineEdit_v_keyPressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseDoubleClickEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseDoubleClickEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLineEdit_v_mouseDoubleClickEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseDoubleClickEvent(…)`.
    pub fn base_mouseDoubleClickEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QLineEdit_v_mouseDoubleClickEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseReleaseEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseReleaseEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLineEdit_v_mouseReleaseEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseReleaseEvent(…)`.
    pub fn base_mouseReleaseEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QLineEdit_v_mouseReleaseEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseMoveEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLineEdit_v_mouseMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseMoveEvent(…)`.
    pub fn base_mouseMoveEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QLineEdit_v_mouseMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mousePressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mousePressEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLineEdit_v_mousePressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mousePressEvent(…)`.
    pub fn base_mousePressEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QLineEdit_v_mousePressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `minimumSizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_minimumSizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QLineEdit_v_minimumSizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().minimumSizeHint(…)`.
    pub fn base_minimumSizeHint(&self) -> QSize { QSize(unsafe { q_QLineEdit_v_minimumSizeHint(self.0) }) }
    /// Przesłonięcie `sizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_sizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QLineEdit_v_sizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().sizeHint(…)`.
    pub fn base_sizeHint(&self) -> QSize { QSize(unsafe { q_QLineEdit_v_sizeHint(self.0) }) }
    /// Przesłonięcie `hideEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_hideEvent(&self, f: impl Fn(QHideEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QHideEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLineEdit_v_hideEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().hideEvent(…)`.
    pub fn base_hideEvent(&self, a0: impl Ptr<QHideEvent>) { unsafe { q_QLineEdit_v_hideEvent(self.0, a0.p()); } }
    /// Przesłonięcie `showEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_showEvent(&self, f: impl Fn(QShowEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QShowEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLineEdit_v_showEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().showEvent(…)`.
    pub fn base_showEvent(&self, a0: impl Ptr<QShowEvent>) { unsafe { q_QLineEdit_v_showEvent(self.0, a0.p()); } }
    /// Przesłonięcie `closeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_closeEvent(&self, f: impl Fn(QCloseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QCloseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLineEdit_v_closeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().closeEvent(…)`.
    pub fn base_closeEvent(&self, a0: impl Ptr<QCloseEvent>) { unsafe { q_QLineEdit_v_closeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `resizeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_resizeEvent(&self, f: impl Fn(QResizeEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QResizeEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLineEdit_v_resizeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().resizeEvent(…)`.
    pub fn base_resizeEvent(&self, a0: impl Ptr<QResizeEvent>) { unsafe { q_QLineEdit_v_resizeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `moveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_moveEvent(&self, f: impl Fn(QMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLineEdit_v_moveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().moveEvent(…)`.
    pub fn base_moveEvent(&self, a0: impl Ptr<QMoveEvent>) { unsafe { q_QLineEdit_v_moveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `leaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_leaveEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLineEdit_v_leaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().leaveEvent(…)`.
    pub fn base_leaveEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QLineEdit_v_leaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `enterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_enterEvent(&self, f: impl Fn(QEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLineEdit_v_enterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().enterEvent(…)`.
    pub fn base_enterEvent(&self, a0: impl Ptr<QEnterEvent>) { unsafe { q_QLineEdit_v_enterEvent(self.0, a0.p()); } }
    /// Przesłonięcie `wheelEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_wheelEvent(&self, f: impl Fn(QWheelEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QWheelEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QLineEdit_v_wheelEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().wheelEvent(…)`.
    pub fn base_wheelEvent(&self, a0: impl Ptr<QWheelEvent>) { unsafe { q_QLineEdit_v_wheelEvent(self.0, a0.p()); } }
    /// Przesłonięcie `eventFilter` (jak metoda w podklasie w Pythonie).
    pub fn set_eventFilter(&self, f: impl Fn(QObject, QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QObject(a[0] as P), QEvent(a[1] as P)); r as u64 }); unsafe { q_QLineEdit_v_eventFilter_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().eventFilter(…)`.
    pub fn base_eventFilter(&self, a0: impl Ptr<QObject>, a1: impl Ptr<QEvent>) -> bool { unsafe { q_QLineEdit_v_eventFilter(self.0, a0.p(), a1.p()) != 0 } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QListView(pub P);
impl Ptr<QListView> for QListView { fn p(&self) -> P { self.0 } }
impl Ptr<QListView> for &QListView { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractItemView> for QListView { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractItemView> for &QListView { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractScrollArea> for QListView { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractScrollArea> for &QListView { fn p(&self) -> P { self.0 } }
impl Ptr<QFrame> for QListView { fn p(&self) -> P { self.0 } }
impl Ptr<QFrame> for &QListView { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QListView { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QListView { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QListView { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QListView { fn p(&self) -> P { self.0 } }
impl Default for QListView { fn default() -> Self { QListView(null_mut()) } }

impl std::ops::Deref for QListView { type Target = QAbstractItemView; fn deref(&self) -> &QAbstractItemView { unsafe { &*(self as *const QListView as *const QAbstractItemView) } } }

impl QListView {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QListView { QListView(null_mut()) }
    pub fn new() -> QListView { QListView(unsafe { q_QListView_new() }) }
    pub fn wordWrap(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QListView_wordWrap(self.0) != 0 } }
    pub fn reset(&self) { if !alive(self.0) { return (); } unsafe { q_QListView_reset(self.0); } }
    pub fn gridSize(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QListView_gridSize(self.0) }) }
    pub fn new_Widget(a0: impl Ptr<QWidget>) -> QListView { QListView(unsafe { q_QListView_new_Widget(a0.p()) }) }
    pub fn setWordWrap(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QListView_setWordWrap(self.0, a0 as i32); } }
    pub fn setUniformItemSizes(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QListView_setUniformItemSizes(self.0, a0 as i32); } }
    pub fn setViewMode(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QListView_setViewMode(self.0, a0); } }
    pub fn setGridSize(&self, a0: &QSize) { if !alive(self.0) { return (); } unsafe { q_QListView_setGridSize(self.0, a0.0); } }
    pub fn setSpacing(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QListView_setSpacing(self.0, a0); } }
    pub fn setResizeMode(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QListView_setResizeMode(self.0, a0); } }
    pub fn setMovement(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QListView_setMovement(self.0, a0); } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QListWidgetItem(pub P);
impl Ptr<QListWidgetItem> for QListWidgetItem { fn p(&self) -> P { self.0 } }
impl Ptr<QListWidgetItem> for &QListWidgetItem { fn p(&self) -> P { self.0 } }
impl Default for QListWidgetItem { fn default() -> Self { QListWidgetItem(null_mut()) } }

impl QListWidgetItem {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QListWidgetItem { QListWidgetItem(null_mut()) }
    pub fn new() -> QListWidgetItem { QListWidgetItem(unsafe { q_QListWidgetItem_new() }) }
    pub fn isSelected(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QListWidgetItem_isSelected(self.0) != 0 } }
    pub fn type_(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QListWidgetItem_type(self.0) } }
    pub fn sizeHint(&self) -> QSize { if self.0.is_null() { return QSize(null_mut()); } QSize(unsafe { q_QListWidgetItem_sizeHint(self.0) }) }
    pub fn checkState(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QListWidgetItem_checkState(self.0) } }
    pub fn font(&self) -> QFont { if self.0.is_null() { return QFont(null_mut()); } QFont(unsafe { q_QListWidgetItem_font(self.0) }) }
    pub fn icon(&self) -> QIcon { if self.0.is_null() { return QIcon(null_mut()); } QIcon(unsafe { q_QListWidgetItem_icon(self.0) }) }
    pub fn text(&self) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QListWidgetItem_text(self.0) }) }
    pub fn flags(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QListWidgetItem_flags(self.0) } }
    pub fn new_ListWidget(a0: impl Ptr<QListWidget>) -> QListWidgetItem { QListWidgetItem(unsafe { q_QListWidgetItem_new_ListWidget(a0.p()) }) }
    pub fn new_s(a0: &str) -> QListWidgetItem { QListWidgetItem(unsafe { q_QListWidgetItem_new_s(a0.as_ptr(), a0.len()) }) }
    pub fn new_ListWidgetItem(a0: impl Ptr<QListWidgetItem>) -> QListWidgetItem { QListWidgetItem(unsafe { q_QListWidgetItem_new_ListWidgetItem(a0.p()) }) }
    pub fn setSelected(&self, a0: bool) { if self.0.is_null() { return (); } unsafe { q_QListWidgetItem_setSelected(self.0, a0 as i32); } }
    pub fn setForeground(&self, a0: &QBrush) { if self.0.is_null() { return (); } unsafe { q_QListWidgetItem_setForeground(self.0, a0.0); } }
    pub fn setFont(&self, a0: &QFont) { if self.0.is_null() { return (); } unsafe { q_QListWidgetItem_setFont(self.0, a0.0); } }
    pub fn setToolTip(&self, a0: &str) { if self.0.is_null() { return (); } unsafe { q_QListWidgetItem_setToolTip(self.0, a0.as_ptr(), a0.len()); } }
    pub fn setIcon(&self, a0: &QIcon) { if self.0.is_null() { return (); } unsafe { q_QListWidgetItem_setIcon(self.0, a0.0); } }
    pub fn setText(&self, a0: &str) { if self.0.is_null() { return (); } unsafe { q_QListWidgetItem_setText(self.0, a0.as_ptr(), a0.len()); } }
    pub fn setFlags(&self, a0: i64) { if self.0.is_null() { return (); } unsafe { q_QListWidgetItem_setFlags(self.0, a0); } }
    pub fn data(&self, a0: i64) -> Json { if self.0.is_null() { return Json::Null; } parse_json(&take_str(unsafe { q_QListWidgetItem_data(self.0, a0) })) }
    pub fn setSizeHint(&self, a0: &QSize) { if self.0.is_null() { return (); } unsafe { q_QListWidgetItem_setSizeHint(self.0, a0.0); } }
    pub fn setCheckState(&self, a0: i64) { if self.0.is_null() { return (); } unsafe { q_QListWidgetItem_setCheckState(self.0, a0); } }
    pub fn setTextAlignment(&self, a0: i64) { if self.0.is_null() { return (); } unsafe { q_QListWidgetItem_setTextAlignment(self.0, a0); } }
    pub fn setTextAlignment_i(&self, a0: i64) { if self.0.is_null() { return (); } unsafe { q_QListWidgetItem_setTextAlignment_i(self.0, a0); } }
    pub fn new_ListWidget_i(a0: impl Ptr<QListWidget>, a1: i64) -> QListWidgetItem { QListWidgetItem(unsafe { q_QListWidgetItem_new_ListWidget_i(a0.p(), a1) }) }
    pub fn new_s_ListWidget(a0: &str, a1: impl Ptr<QListWidget>) -> QListWidgetItem { QListWidgetItem(unsafe { q_QListWidgetItem_new_s_ListWidget(a0.as_ptr(), a0.len(), a1.p()) }) }
    pub fn new_Icon_s(a0: &QIcon, a1: &str) -> QListWidgetItem { QListWidgetItem(unsafe { q_QListWidgetItem_new_Icon_s(a0.0, a1.as_ptr(), a1.len()) }) }
    pub fn setData(&self, a0: i64, a1: &Json) { if self.0.is_null() { return (); } let a1 = a1.to_string(); unsafe { q_QListWidgetItem_setData(self.0, a0, a1.as_ptr(), a1.len()); } }
    pub fn new_s_ListWidget_i(a0: &str, a1: impl Ptr<QListWidget>, a2: i64) -> QListWidgetItem { QListWidgetItem(unsafe { q_QListWidgetItem_new_s_ListWidget_i(a0.as_ptr(), a0.len(), a1.p(), a2) }) }
    pub fn new_Icon_s_ListWidget(a0: &QIcon, a1: &str, a2: impl Ptr<QListWidget>) -> QListWidgetItem { QListWidgetItem(unsafe { q_QListWidgetItem_new_Icon_s_ListWidget(a0.0, a1.as_ptr(), a1.len(), a2.p()) }) }
    pub fn new_Icon_s_ListWidget_i(a0: &QIcon, a1: &str, a2: impl Ptr<QListWidget>, a3: i64) -> QListWidgetItem { QListWidgetItem(unsafe { q_QListWidgetItem_new_Icon_s_ListWidget_i(a0.0, a1.as_ptr(), a1.len(), a2.p(), a3) }) }
    pub fn delete(self) { if !self.0.is_null() { unsafe { q_QListWidgetItem_delete(self.0) } } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QListWidget(pub P);
impl Ptr<QListWidget> for QListWidget { fn p(&self) -> P { self.0 } }
impl Ptr<QListWidget> for &QListWidget { fn p(&self) -> P { self.0 } }
impl Ptr<QListView> for QListWidget { fn p(&self) -> P { self.0 } }
impl Ptr<QListView> for &QListWidget { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractItemView> for QListWidget { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractItemView> for &QListWidget { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractScrollArea> for QListWidget { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractScrollArea> for &QListWidget { fn p(&self) -> P { self.0 } }
impl Ptr<QFrame> for QListWidget { fn p(&self) -> P { self.0 } }
impl Ptr<QFrame> for &QListWidget { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QListWidget { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QListWidget { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QListWidget { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QListWidget { fn p(&self) -> P { self.0 } }
impl Default for QListWidget { fn default() -> Self { QListWidget(null_mut()) } }

impl std::ops::Deref for QListWidget { type Target = QListView; fn deref(&self) -> &QListView { unsafe { &*(self as *const QListWidget as *const QListView) } } }

impl QListWidget {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QListWidget { QListWidget(null_mut()) }
    pub fn new() -> QListWidget { QListWidget(unsafe { q_QListWidget_new() }) }
    pub fn clear(&self) { if !alive(self.0) { return (); } unsafe { q_QListWidget_clear(self.0); } }
    pub fn currentRow(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QListWidget_currentRow(self.0) } }
    pub fn currentItem(&self) -> QListWidgetItem { if !alive(self.0) { return QListWidgetItem(null_mut()); } QListWidgetItem(unsafe { q_QListWidget_currentItem(self.0) }) }
    pub fn count(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QListWidget_count(self.0) } }
    pub fn new_Widget(a0: impl Ptr<QWidget>) -> QListWidget { QListWidget(unsafe { q_QListWidget_new_Widget(a0.p()) }) }
    pub fn itemAt(&self, a0: &QPoint) -> QListWidgetItem { if !alive(self.0) { return QListWidgetItem(null_mut()); } QListWidgetItem(unsafe { q_QListWidget_itemAt(self.0, a0.0) }) }
    pub fn setCurrentRow(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QListWidget_setCurrentRow(self.0, a0); } }
    pub fn setCurrentItem(&self, a0: impl Ptr<QListWidgetItem>) { if !alive(self.0) { return (); } unsafe { q_QListWidget_setCurrentItem(self.0, a0.p()); } }
    pub fn takeItem(&self, a0: i64) -> QListWidgetItem { if !alive(self.0) { return QListWidgetItem(null_mut()); } QListWidgetItem(unsafe { q_QListWidget_takeItem(self.0, a0) }) }
    pub fn addItems(&self, a0: &[&str]) { if !alive(self.0) { return (); } let a0 = a0.join("\0"); unsafe { q_QListWidget_addItems(self.0, a0.as_ptr(), a0.len()); } }
    pub fn addItem(&self, a0: impl Ptr<QListWidgetItem>) { if !alive(self.0) { return (); } unsafe { q_QListWidget_addItem(self.0, a0.p()); } }
    pub fn addItem_s(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QListWidget_addItem_s(self.0, a0.as_ptr(), a0.len()); } }
    pub fn row(&self, a0: impl Ptr<QListWidgetItem>) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QListWidget_row(self.0, a0.p()) } }
    pub fn item(&self, a0: i64) -> QListWidgetItem { if !alive(self.0) { return QListWidgetItem(null_mut()); } QListWidgetItem(unsafe { q_QListWidget_item(self.0, a0) }) }
    pub fn itemAt_i_i(&self, a0: i64, a1: i64) -> QListWidgetItem { if !alive(self.0) { return QListWidgetItem(null_mut()); } QListWidgetItem(unsafe { q_QListWidget_itemAt_i_i(self.0, a0, a1) }) }
    pub fn setCurrentRow_i_SelectionFlag(&self, a0: i64, a1: i64) { if !alive(self.0) { return (); } unsafe { q_QListWidget_setCurrentRow_i_SelectionFlag(self.0, a0, a1); } }
    pub fn setCurrentItem_ListWidgetItem_SelectionFlag(&self, a0: impl Ptr<QListWidgetItem>, a1: i64) { if !alive(self.0) { return (); } unsafe { q_QListWidget_setCurrentItem_ListWidgetItem_SelectionFlag(self.0, a0.p(), a1); } }
    pub fn on_currentRowChanged(&self, f: impl Fn(i64) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(a[0] as i64) }); unsafe { q_QListWidget_on_currentRowChanged(self.0, null_mut(), d, c, r) } }
    pub fn on_currentTextChanged(&self, f: impl Fn(String) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(peek_str(a[0] as P)) }); unsafe { q_QListWidget_on_currentTextChanged(self.0, null_mut(), d, c, r) } }
    pub fn on_currentItemChanged(&self, f: impl Fn(QListWidgetItem, QListWidgetItem) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(QListWidgetItem(a[0] as P), QListWidgetItem(a[1] as P)) }); unsafe { q_QListWidget_on_currentItemChanged(self.0, null_mut(), d, c, r) } }
    pub fn on_itemActivated(&self, f: impl Fn(QListWidgetItem) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(QListWidgetItem(a[0] as P)) }); unsafe { q_QListWidget_on_itemActivated(self.0, null_mut(), d, c, r) } }
    pub fn on_itemDoubleClicked(&self, f: impl Fn(QListWidgetItem) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(QListWidgetItem(a[0] as P)) }); unsafe { q_QListWidget_on_itemDoubleClicked(self.0, null_mut(), d, c, r) } }
    pub fn on_itemClicked(&self, f: impl Fn(QListWidgetItem) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(QListWidgetItem(a[0] as P)) }); unsafe { q_QListWidget_on_itemClicked(self.0, null_mut(), d, c, r) } }
    /// Przesłonięcie `dropEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dropEvent(&self, f: impl Fn(QDropEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDropEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QListWidget_v_dropEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dropEvent(…)`.
    pub fn base_dropEvent(&self, a0: impl Ptr<QDropEvent>) { unsafe { q_QListWidget_v_dropEvent(self.0, a0.p()); } }
    /// Przesłonięcie `event` (jak metoda w podklasie w Pythonie).
    pub fn set_event(&self, f: impl Fn(QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); r as u64 }); unsafe { q_QListWidget_v_event_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().event(…)`.
    pub fn base_event(&self, a0: impl Ptr<QEvent>) -> bool { unsafe { q_QListWidget_v_event(self.0, a0.p()) != 0 } }
    /// Przesłonięcie `paintEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_paintEvent(&self, f: impl Fn(QPaintEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QPaintEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QListWidget_v_paintEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().paintEvent(…)`.
    pub fn base_paintEvent(&self, a0: impl Ptr<QPaintEvent>) { unsafe { q_QListWidget_v_paintEvent(self.0, a0.p()); } }
    /// Przesłonięcie `wheelEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_wheelEvent(&self, f: impl Fn(QWheelEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QWheelEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QListWidget_v_wheelEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().wheelEvent(…)`.
    pub fn base_wheelEvent(&self, a0: impl Ptr<QWheelEvent>) { unsafe { q_QListWidget_v_wheelEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragLeaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragLeaveEvent(&self, f: impl Fn(QDragLeaveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragLeaveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QListWidget_v_dragLeaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragLeaveEvent(…)`.
    pub fn base_dragLeaveEvent(&self, a0: impl Ptr<QDragLeaveEvent>) { unsafe { q_QListWidget_v_dragLeaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragMoveEvent(&self, f: impl Fn(QDragMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QListWidget_v_dragMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragMoveEvent(…)`.
    pub fn base_dragMoveEvent(&self, a0: impl Ptr<QDragMoveEvent>) { unsafe { q_QListWidget_v_dragMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `resizeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_resizeEvent(&self, f: impl Fn(QResizeEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QResizeEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QListWidget_v_resizeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().resizeEvent(…)`.
    pub fn base_resizeEvent(&self, a0: impl Ptr<QResizeEvent>) { unsafe { q_QListWidget_v_resizeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseReleaseEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseReleaseEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QListWidget_v_mouseReleaseEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseReleaseEvent(…)`.
    pub fn base_mouseReleaseEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QListWidget_v_mouseReleaseEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseMoveEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QListWidget_v_mouseMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseMoveEvent(…)`.
    pub fn base_mouseMoveEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QListWidget_v_mouseMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `eventFilter` (jak metoda w podklasie w Pythonie).
    pub fn set_eventFilter(&self, f: impl Fn(QObject, QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QObject(a[0] as P), QEvent(a[1] as P)); r as u64 }); unsafe { q_QListWidget_v_eventFilter_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().eventFilter(…)`.
    pub fn base_eventFilter(&self, a0: impl Ptr<QObject>, a1: impl Ptr<QEvent>) -> bool { unsafe { q_QListWidget_v_eventFilter(self.0, a0.p(), a1.p()) != 0 } }
    /// Przesłonięcie `keyPressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_keyPressEvent(&self, f: impl Fn(QKeyEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QKeyEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QListWidget_v_keyPressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().keyPressEvent(…)`.
    pub fn base_keyPressEvent(&self, a0: impl Ptr<QKeyEvent>) { unsafe { q_QListWidget_v_keyPressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragEnterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragEnterEvent(&self, f: impl Fn(QDragEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QListWidget_v_dragEnterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragEnterEvent(…)`.
    pub fn base_dragEnterEvent(&self, a0: impl Ptr<QDragEnterEvent>) { unsafe { q_QListWidget_v_dragEnterEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseDoubleClickEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseDoubleClickEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QListWidget_v_mouseDoubleClickEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseDoubleClickEvent(…)`.
    pub fn base_mouseDoubleClickEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QListWidget_v_mouseDoubleClickEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mousePressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mousePressEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QListWidget_v_mousePressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mousePressEvent(…)`.
    pub fn base_mousePressEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QListWidget_v_mousePressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `contextMenuEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_contextMenuEvent(&self, f: impl Fn(QContextMenuEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QContextMenuEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QListWidget_v_contextMenuEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().contextMenuEvent(…)`.
    pub fn base_contextMenuEvent(&self, a0: impl Ptr<QContextMenuEvent>) { unsafe { q_QListWidget_v_contextMenuEvent(self.0, a0.p()); } }
    /// Przesłonięcie `sizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_sizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QListWidget_v_sizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().sizeHint(…)`.
    pub fn base_sizeHint(&self) -> QSize { QSize(unsafe { q_QListWidget_v_sizeHint(self.0) }) }
    /// Przesłonięcie `minimumSizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_minimumSizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QListWidget_v_minimumSizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().minimumSizeHint(…)`.
    pub fn base_minimumSizeHint(&self) -> QSize { QSize(unsafe { q_QListWidget_v_minimumSizeHint(self.0) }) }
    /// Przesłonięcie `changeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_changeEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QListWidget_v_changeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().changeEvent(…)`.
    pub fn base_changeEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QListWidget_v_changeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `hideEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_hideEvent(&self, f: impl Fn(QHideEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QHideEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QListWidget_v_hideEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().hideEvent(…)`.
    pub fn base_hideEvent(&self, a0: impl Ptr<QHideEvent>) { unsafe { q_QListWidget_v_hideEvent(self.0, a0.p()); } }
    /// Przesłonięcie `showEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_showEvent(&self, f: impl Fn(QShowEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QShowEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QListWidget_v_showEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().showEvent(…)`.
    pub fn base_showEvent(&self, a0: impl Ptr<QShowEvent>) { unsafe { q_QListWidget_v_showEvent(self.0, a0.p()); } }
    /// Przesłonięcie `closeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_closeEvent(&self, f: impl Fn(QCloseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QCloseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QListWidget_v_closeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().closeEvent(…)`.
    pub fn base_closeEvent(&self, a0: impl Ptr<QCloseEvent>) { unsafe { q_QListWidget_v_closeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `moveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_moveEvent(&self, f: impl Fn(QMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QListWidget_v_moveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().moveEvent(…)`.
    pub fn base_moveEvent(&self, a0: impl Ptr<QMoveEvent>) { unsafe { q_QListWidget_v_moveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `leaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_leaveEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QListWidget_v_leaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().leaveEvent(…)`.
    pub fn base_leaveEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QListWidget_v_leaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `enterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_enterEvent(&self, f: impl Fn(QEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QListWidget_v_enterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().enterEvent(…)`.
    pub fn base_enterEvent(&self, a0: impl Ptr<QEnterEvent>) { unsafe { q_QListWidget_v_enterEvent(self.0, a0.p()); } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QMainWindow(pub P);
impl Ptr<QMainWindow> for QMainWindow { fn p(&self) -> P { self.0 } }
impl Ptr<QMainWindow> for &QMainWindow { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QMainWindow { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QMainWindow { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QMainWindow { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QMainWindow { fn p(&self) -> P { self.0 } }
impl Default for QMainWindow { fn default() -> Self { QMainWindow(null_mut()) } }

impl std::ops::Deref for QMainWindow { type Target = QWidget; fn deref(&self) -> &QWidget { unsafe { &*(self as *const QMainWindow as *const QWidget) } } }

impl QMainWindow {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QMainWindow { QMainWindow(null_mut()) }
    pub fn new() -> QMainWindow { QMainWindow(unsafe { q_QMainWindow_new() }) }
    pub fn centralWidget(&self) -> QWidget { if !alive(self.0) { return QWidget(null_mut()); } QWidget(unsafe { q_QMainWindow_centralWidget(self.0) }) }
    pub fn new_Widget(a0: impl Ptr<QWidget>) -> QMainWindow { QMainWindow(unsafe { q_QMainWindow_new_Widget(a0.p()) }) }
    pub fn setCentralWidget(&self, a0: impl Ptr<QWidget>) { if !alive(self.0) { return (); } unsafe { q_QMainWindow_setCentralWidget(self.0, a0.p()); } }
    pub fn setToolButtonStyle(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QMainWindow_setToolButtonStyle(self.0, a0); } }
    pub fn setIconSize(&self, a0: &QSize) { if !alive(self.0) { return (); } unsafe { q_QMainWindow_setIconSize(self.0, a0.0); } }
    pub fn new_Widget_WindowType(a0: impl Ptr<QWidget>, a1: i64) -> QMainWindow { QMainWindow(unsafe { q_QMainWindow_new_Widget_WindowType(a0.p(), a1) }) }
    /// Przesłonięcie `event` (jak metoda w podklasie w Pythonie).
    pub fn set_event(&self, f: impl Fn(QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); r as u64 }); unsafe { q_QMainWindow_v_event_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().event(…)`.
    pub fn base_event(&self, a0: impl Ptr<QEvent>) -> bool { unsafe { q_QMainWindow_v_event(self.0, a0.p()) != 0 } }
    /// Przesłonięcie `contextMenuEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_contextMenuEvent(&self, f: impl Fn(QContextMenuEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QContextMenuEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMainWindow_v_contextMenuEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().contextMenuEvent(…)`.
    pub fn base_contextMenuEvent(&self, a0: impl Ptr<QContextMenuEvent>) { unsafe { q_QMainWindow_v_contextMenuEvent(self.0, a0.p()); } }
    /// Przesłonięcie `changeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_changeEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMainWindow_v_changeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().changeEvent(…)`.
    pub fn base_changeEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QMainWindow_v_changeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `hideEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_hideEvent(&self, f: impl Fn(QHideEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QHideEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMainWindow_v_hideEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().hideEvent(…)`.
    pub fn base_hideEvent(&self, a0: impl Ptr<QHideEvent>) { unsafe { q_QMainWindow_v_hideEvent(self.0, a0.p()); } }
    /// Przesłonięcie `showEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_showEvent(&self, f: impl Fn(QShowEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QShowEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMainWindow_v_showEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().showEvent(…)`.
    pub fn base_showEvent(&self, a0: impl Ptr<QShowEvent>) { unsafe { q_QMainWindow_v_showEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dropEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dropEvent(&self, f: impl Fn(QDropEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDropEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMainWindow_v_dropEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dropEvent(…)`.
    pub fn base_dropEvent(&self, a0: impl Ptr<QDropEvent>) { unsafe { q_QMainWindow_v_dropEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragLeaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragLeaveEvent(&self, f: impl Fn(QDragLeaveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragLeaveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMainWindow_v_dragLeaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragLeaveEvent(…)`.
    pub fn base_dragLeaveEvent(&self, a0: impl Ptr<QDragLeaveEvent>) { unsafe { q_QMainWindow_v_dragLeaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragMoveEvent(&self, f: impl Fn(QDragMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMainWindow_v_dragMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragMoveEvent(…)`.
    pub fn base_dragMoveEvent(&self, a0: impl Ptr<QDragMoveEvent>) { unsafe { q_QMainWindow_v_dragMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragEnterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragEnterEvent(&self, f: impl Fn(QDragEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMainWindow_v_dragEnterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragEnterEvent(…)`.
    pub fn base_dragEnterEvent(&self, a0: impl Ptr<QDragEnterEvent>) { unsafe { q_QMainWindow_v_dragEnterEvent(self.0, a0.p()); } }
    /// Przesłonięcie `closeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_closeEvent(&self, f: impl Fn(QCloseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QCloseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMainWindow_v_closeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().closeEvent(…)`.
    pub fn base_closeEvent(&self, a0: impl Ptr<QCloseEvent>) { unsafe { q_QMainWindow_v_closeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `resizeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_resizeEvent(&self, f: impl Fn(QResizeEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QResizeEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMainWindow_v_resizeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().resizeEvent(…)`.
    pub fn base_resizeEvent(&self, a0: impl Ptr<QResizeEvent>) { unsafe { q_QMainWindow_v_resizeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `moveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_moveEvent(&self, f: impl Fn(QMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMainWindow_v_moveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().moveEvent(…)`.
    pub fn base_moveEvent(&self, a0: impl Ptr<QMoveEvent>) { unsafe { q_QMainWindow_v_moveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `paintEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_paintEvent(&self, f: impl Fn(QPaintEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QPaintEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMainWindow_v_paintEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().paintEvent(…)`.
    pub fn base_paintEvent(&self, a0: impl Ptr<QPaintEvent>) { unsafe { q_QMainWindow_v_paintEvent(self.0, a0.p()); } }
    /// Przesłonięcie `leaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_leaveEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMainWindow_v_leaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().leaveEvent(…)`.
    pub fn base_leaveEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QMainWindow_v_leaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `enterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_enterEvent(&self, f: impl Fn(QEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMainWindow_v_enterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().enterEvent(…)`.
    pub fn base_enterEvent(&self, a0: impl Ptr<QEnterEvent>) { unsafe { q_QMainWindow_v_enterEvent(self.0, a0.p()); } }
    /// Przesłonięcie `keyPressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_keyPressEvent(&self, f: impl Fn(QKeyEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QKeyEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMainWindow_v_keyPressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().keyPressEvent(…)`.
    pub fn base_keyPressEvent(&self, a0: impl Ptr<QKeyEvent>) { unsafe { q_QMainWindow_v_keyPressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `wheelEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_wheelEvent(&self, f: impl Fn(QWheelEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QWheelEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMainWindow_v_wheelEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().wheelEvent(…)`.
    pub fn base_wheelEvent(&self, a0: impl Ptr<QWheelEvent>) { unsafe { q_QMainWindow_v_wheelEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseMoveEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMainWindow_v_mouseMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseMoveEvent(…)`.
    pub fn base_mouseMoveEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QMainWindow_v_mouseMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseDoubleClickEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseDoubleClickEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMainWindow_v_mouseDoubleClickEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseDoubleClickEvent(…)`.
    pub fn base_mouseDoubleClickEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QMainWindow_v_mouseDoubleClickEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseReleaseEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseReleaseEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMainWindow_v_mouseReleaseEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseReleaseEvent(…)`.
    pub fn base_mouseReleaseEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QMainWindow_v_mouseReleaseEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mousePressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mousePressEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMainWindow_v_mousePressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mousePressEvent(…)`.
    pub fn base_mousePressEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QMainWindow_v_mousePressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `minimumSizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_minimumSizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QMainWindow_v_minimumSizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().minimumSizeHint(…)`.
    pub fn base_minimumSizeHint(&self) -> QSize { QSize(unsafe { q_QMainWindow_v_minimumSizeHint(self.0) }) }
    /// Przesłonięcie `sizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_sizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QMainWindow_v_sizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().sizeHint(…)`.
    pub fn base_sizeHint(&self) -> QSize { QSize(unsafe { q_QMainWindow_v_sizeHint(self.0) }) }
    /// Przesłonięcie `eventFilter` (jak metoda w podklasie w Pythonie).
    pub fn set_eventFilter(&self, f: impl Fn(QObject, QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QObject(a[0] as P), QEvent(a[1] as P)); r as u64 }); unsafe { q_QMainWindow_v_eventFilter_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().eventFilter(…)`.
    pub fn base_eventFilter(&self, a0: impl Ptr<QObject>, a1: impl Ptr<QEvent>) -> bool { unsafe { q_QMainWindow_v_eventFilter(self.0, a0.p(), a1.p()) != 0 } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QMenu(pub P);
impl Ptr<QMenu> for QMenu { fn p(&self) -> P { self.0 } }
impl Ptr<QMenu> for &QMenu { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QMenu { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QMenu { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QMenu { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QMenu { fn p(&self) -> P { self.0 } }
impl Default for QMenu { fn default() -> Self { QMenu(null_mut()) } }

impl std::ops::Deref for QMenu { type Target = QWidget; fn deref(&self) -> &QWidget { unsafe { &*(self as *const QMenu as *const QWidget) } } }

impl QMenu {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QMenu { QMenu(null_mut()) }
    pub fn new() -> QMenu { QMenu(unsafe { q_QMenu_new() }) }
    pub fn isEmpty(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QMenu_isEmpty(self.0) != 0 } }
    pub fn icon(&self) -> QIcon { if !alive(self.0) { return QIcon(null_mut()); } QIcon(unsafe { q_QMenu_icon(self.0) }) }
    pub fn title(&self) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QMenu_title(self.0) }) }
    pub fn menuAction(&self) -> QAction { if !alive(self.0) { return QAction(null_mut()); } QAction(unsafe { q_QMenu_menuAction(self.0) }) }
    pub fn sizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QMenu_sizeHint(self.0) }) }
    pub fn exec(&self) -> QAction { if !alive(self.0) { return QAction(null_mut()); } QAction(unsafe { q_QMenu_exec(self.0) }) }
    pub fn clear(&self) { if !alive(self.0) { return (); } unsafe { q_QMenu_clear(self.0); } }
    pub fn addSeparator(&self) -> QAction { if !alive(self.0) { return QAction(null_mut()); } QAction(unsafe { q_QMenu_addSeparator(self.0) }) }
    pub fn new_Widget(a0: impl Ptr<QWidget>) -> QMenu { QMenu(unsafe { q_QMenu_new_Widget(a0.p()) }) }
    pub fn new_s(a0: &str) -> QMenu { QMenu(unsafe { q_QMenu_new_s(a0.as_ptr(), a0.len()) }) }
    pub fn setIcon(&self, a0: &QIcon) { if !alive(self.0) { return (); } unsafe { q_QMenu_setIcon(self.0, a0.0); } }
    pub fn exec_Point(&self, a0: &QPoint) -> QAction { if !alive(self.0) { return QAction(null_mut()); } QAction(unsafe { q_QMenu_exec_Point(self.0, a0.0) }) }
    pub fn popup(&self, a0: &QPoint) { if !alive(self.0) { return (); } unsafe { q_QMenu_popup(self.0, a0.0); } }
    pub fn addMenu(&self, a0: impl Ptr<QMenu>) -> QAction { if !alive(self.0) { return QAction(null_mut()); } QAction(unsafe { q_QMenu_addMenu(self.0, a0.p()) }) }
    pub fn addMenu_s(&self, a0: &str) -> QMenu { if !alive(self.0) { return QMenu(null_mut()); } QMenu(unsafe { q_QMenu_addMenu_s(self.0, a0.as_ptr(), a0.len()) }) }
    pub fn new_s_Widget(a0: &str, a1: impl Ptr<QWidget>) -> QMenu { QMenu(unsafe { q_QMenu_new_s_Widget(a0.as_ptr(), a0.len(), a1.p()) }) }
    pub fn exec_Point_Action(&self, a0: &QPoint, a1: impl Ptr<QAction>) -> QAction { if !alive(self.0) { return QAction(null_mut()); } QAction(unsafe { q_QMenu_exec_Point_Action(self.0, a0.0, a1.p()) }) }
    pub fn popup_Point_Action(&self, a0: &QPoint, a1: impl Ptr<QAction>) { if !alive(self.0) { return (); } unsafe { q_QMenu_popup_Point_Action(self.0, a0.0, a1.p()); } }
    pub fn addMenu_Icon_s(&self, a0: &QIcon, a1: &str) -> QMenu { if !alive(self.0) { return QMenu(null_mut()); } QMenu(unsafe { q_QMenu_addMenu_Icon_s(self.0, a0.0, a1.as_ptr(), a1.len()) }) }
    pub fn on_triggered(&self, f: impl Fn(QAction) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(QAction(a[0] as P)) }); unsafe { q_QMenu_on_triggered(self.0, null_mut(), d, c, r) } }
    pub fn on_aboutToShow(&self, f: impl Fn() + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f() }); unsafe { q_QMenu_on_aboutToShow(self.0, null_mut(), d, c, r) } }
    pub fn on_aboutToHide(&self, f: impl Fn() + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f() }); unsafe { q_QMenu_on_aboutToHide(self.0, null_mut(), d, c, r) } }
    /// Przesłonięcie `event` (jak metoda w podklasie w Pythonie).
    pub fn set_event(&self, f: impl Fn(QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); r as u64 }); unsafe { q_QMenu_v_event_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().event(…)`.
    pub fn base_event(&self, a0: impl Ptr<QEvent>) -> bool { unsafe { q_QMenu_v_event(self.0, a0.p()) != 0 } }
    /// Przesłonięcie `paintEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_paintEvent(&self, f: impl Fn(QPaintEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QPaintEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMenu_v_paintEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().paintEvent(…)`.
    pub fn base_paintEvent(&self, a0: impl Ptr<QPaintEvent>) { unsafe { q_QMenu_v_paintEvent(self.0, a0.p()); } }
    /// Przesłonięcie `hideEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_hideEvent(&self, f: impl Fn(QHideEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QHideEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMenu_v_hideEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().hideEvent(…)`.
    pub fn base_hideEvent(&self, a0: impl Ptr<QHideEvent>) { unsafe { q_QMenu_v_hideEvent(self.0, a0.p()); } }
    /// Przesłonięcie `leaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_leaveEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMenu_v_leaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().leaveEvent(…)`.
    pub fn base_leaveEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QMenu_v_leaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `enterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_enterEvent(&self, f: impl Fn(QEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMenu_v_enterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().enterEvent(…)`.
    pub fn base_enterEvent(&self, a0: impl Ptr<QEnterEvent>) { unsafe { q_QMenu_v_enterEvent(self.0, a0.p()); } }
    /// Przesłonięcie `wheelEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_wheelEvent(&self, f: impl Fn(QWheelEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QWheelEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMenu_v_wheelEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().wheelEvent(…)`.
    pub fn base_wheelEvent(&self, a0: impl Ptr<QWheelEvent>) { unsafe { q_QMenu_v_wheelEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseMoveEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMenu_v_mouseMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseMoveEvent(…)`.
    pub fn base_mouseMoveEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QMenu_v_mouseMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mousePressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mousePressEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMenu_v_mousePressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mousePressEvent(…)`.
    pub fn base_mousePressEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QMenu_v_mousePressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseReleaseEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseReleaseEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMenu_v_mouseReleaseEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseReleaseEvent(…)`.
    pub fn base_mouseReleaseEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QMenu_v_mouseReleaseEvent(self.0, a0.p()); } }
    /// Przesłonięcie `keyPressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_keyPressEvent(&self, f: impl Fn(QKeyEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QKeyEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMenu_v_keyPressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().keyPressEvent(…)`.
    pub fn base_keyPressEvent(&self, a0: impl Ptr<QKeyEvent>) { unsafe { q_QMenu_v_keyPressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `changeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_changeEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMenu_v_changeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().changeEvent(…)`.
    pub fn base_changeEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QMenu_v_changeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `sizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_sizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QMenu_v_sizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().sizeHint(…)`.
    pub fn base_sizeHint(&self) -> QSize { QSize(unsafe { q_QMenu_v_sizeHint(self.0) }) }
    /// Przesłonięcie `showEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_showEvent(&self, f: impl Fn(QShowEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QShowEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMenu_v_showEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().showEvent(…)`.
    pub fn base_showEvent(&self, a0: impl Ptr<QShowEvent>) { unsafe { q_QMenu_v_showEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dropEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dropEvent(&self, f: impl Fn(QDropEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDropEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMenu_v_dropEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dropEvent(…)`.
    pub fn base_dropEvent(&self, a0: impl Ptr<QDropEvent>) { unsafe { q_QMenu_v_dropEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragLeaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragLeaveEvent(&self, f: impl Fn(QDragLeaveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragLeaveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMenu_v_dragLeaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragLeaveEvent(…)`.
    pub fn base_dragLeaveEvent(&self, a0: impl Ptr<QDragLeaveEvent>) { unsafe { q_QMenu_v_dragLeaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragMoveEvent(&self, f: impl Fn(QDragMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMenu_v_dragMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragMoveEvent(…)`.
    pub fn base_dragMoveEvent(&self, a0: impl Ptr<QDragMoveEvent>) { unsafe { q_QMenu_v_dragMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragEnterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragEnterEvent(&self, f: impl Fn(QDragEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMenu_v_dragEnterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragEnterEvent(…)`.
    pub fn base_dragEnterEvent(&self, a0: impl Ptr<QDragEnterEvent>) { unsafe { q_QMenu_v_dragEnterEvent(self.0, a0.p()); } }
    /// Przesłonięcie `contextMenuEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_contextMenuEvent(&self, f: impl Fn(QContextMenuEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QContextMenuEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMenu_v_contextMenuEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().contextMenuEvent(…)`.
    pub fn base_contextMenuEvent(&self, a0: impl Ptr<QContextMenuEvent>) { unsafe { q_QMenu_v_contextMenuEvent(self.0, a0.p()); } }
    /// Przesłonięcie `closeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_closeEvent(&self, f: impl Fn(QCloseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QCloseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMenu_v_closeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().closeEvent(…)`.
    pub fn base_closeEvent(&self, a0: impl Ptr<QCloseEvent>) { unsafe { q_QMenu_v_closeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `resizeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_resizeEvent(&self, f: impl Fn(QResizeEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QResizeEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMenu_v_resizeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().resizeEvent(…)`.
    pub fn base_resizeEvent(&self, a0: impl Ptr<QResizeEvent>) { unsafe { q_QMenu_v_resizeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `moveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_moveEvent(&self, f: impl Fn(QMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMenu_v_moveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().moveEvent(…)`.
    pub fn base_moveEvent(&self, a0: impl Ptr<QMoveEvent>) { unsafe { q_QMenu_v_moveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseDoubleClickEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseDoubleClickEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QMenu_v_mouseDoubleClickEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseDoubleClickEvent(…)`.
    pub fn base_mouseDoubleClickEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QMenu_v_mouseDoubleClickEvent(self.0, a0.p()); } }
    /// Przesłonięcie `minimumSizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_minimumSizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QMenu_v_minimumSizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().minimumSizeHint(…)`.
    pub fn base_minimumSizeHint(&self) -> QSize { QSize(unsafe { q_QMenu_v_minimumSizeHint(self.0) }) }
    /// Przesłonięcie `eventFilter` (jak metoda w podklasie w Pythonie).
    pub fn set_eventFilter(&self, f: impl Fn(QObject, QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QObject(a[0] as P), QEvent(a[1] as P)); r as u64 }); unsafe { q_QMenu_v_eventFilter_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().eventFilter(…)`.
    pub fn base_eventFilter(&self, a0: impl Ptr<QObject>, a1: impl Ptr<QEvent>) -> bool { unsafe { q_QMenu_v_eventFilter(self.0, a0.p(), a1.p()) != 0 } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QMessageBox(pub P);
impl Ptr<QMessageBox> for QMessageBox { fn p(&self) -> P { self.0 } }
impl Ptr<QMessageBox> for &QMessageBox { fn p(&self) -> P { self.0 } }
impl Ptr<QDialog> for QMessageBox { fn p(&self) -> P { self.0 } }
impl Ptr<QDialog> for &QMessageBox { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QMessageBox { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QMessageBox { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QMessageBox { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QMessageBox { fn p(&self) -> P { self.0 } }
impl Default for QMessageBox { fn default() -> Self { QMessageBox(null_mut()) } }

impl std::ops::Deref for QMessageBox { type Target = QDialog; fn deref(&self) -> &QDialog { unsafe { &*(self as *const QMessageBox as *const QDialog) } } }

impl QMessageBox {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QMessageBox { QMessageBox(null_mut()) }
    pub fn new() -> QMessageBox { QMessageBox(unsafe { q_QMessageBox_new() }) }
    pub fn textInteractionFlags(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QMessageBox_textInteractionFlags(self.0) } }
    pub fn buttons(&self) -> Vec<QAbstractButton> { if !alive(self.0) { return Vec::new(); } take_list(unsafe { q_QMessageBox_buttons(self.0) }).into_iter().map(QAbstractButton).collect() }
    pub fn open(&self) { if !alive(self.0) { return (); } unsafe { q_QMessageBox_open(self.0); } }
    pub fn clickedButton(&self) -> QAbstractButton { if !alive(self.0) { return QAbstractButton(null_mut()); } QAbstractButton(unsafe { q_QMessageBox_clickedButton(self.0) }) }
    pub fn textFormat(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QMessageBox_textFormat(self.0) } }
    pub fn icon(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QMessageBox_icon(self.0) } }
    pub fn text(&self) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QMessageBox_text(self.0) }) }
    pub fn new_Widget(a0: impl Ptr<QWidget>) -> QMessageBox { QMessageBox(unsafe { q_QMessageBox_new_Widget(a0.p()) }) }
    pub fn setTextInteractionFlags(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QMessageBox_setTextInteractionFlags(self.0, a0); } }
    pub fn setWindowTitle(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QMessageBox_setWindowTitle(self.0, a0.as_ptr(), a0.len()); } }
    pub fn button(&self, a0: i64) -> QAbstractButton { if !alive(self.0) { return QAbstractButton(null_mut()); } QAbstractButton(unsafe { q_QMessageBox_button(self.0, a0) }) }
    pub fn removeButton(&self, a0: impl Ptr<QAbstractButton>) { if !alive(self.0) { return (); } unsafe { q_QMessageBox_removeButton(self.0, a0.p()); } }
    pub fn addButton(&self, a0: i64) -> QPushButton { if !alive(self.0) { return QPushButton(null_mut()); } QPushButton(unsafe { q_QMessageBox_addButton(self.0, a0) }) }
    pub fn setTextFormat(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QMessageBox_setTextFormat(self.0, a0); } }
    pub fn setIcon(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QMessageBox_setIcon(self.0, a0); } }
    pub fn setText(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QMessageBox_setText(self.0, a0.as_ptr(), a0.len()); } }
    pub fn addButton_AbstractButton_ButtonRole(&self, a0: impl Ptr<QAbstractButton>, a1: i64) { if !alive(self.0) { return (); } unsafe { q_QMessageBox_addButton_AbstractButton_ButtonRole(self.0, a0.p(), a1); } }
    pub fn addButton_s_ButtonRole(&self, a0: &str, a1: i64) -> QPushButton { if !alive(self.0) { return QPushButton(null_mut()); } QPushButton(unsafe { q_QMessageBox_addButton_s_ButtonRole(self.0, a0.as_ptr(), a0.len(), a1) }) }
    pub fn new_Icon_s_s(a0: i64, a1: &str, a2: &str) -> QMessageBox { QMessageBox(unsafe { q_QMessageBox_new_Icon_s_s(a0, a1.as_ptr(), a1.len(), a2.as_ptr(), a2.len()) }) }
    pub fn about(a0: impl Ptr<QWidget>, a1: &str, a2: &str) { unsafe { q_QMessageBox_about(a0.p(), a1.as_ptr(), a1.len(), a2.as_ptr(), a2.len()); } }
    pub fn warning(a0: impl Ptr<QWidget>, a1: &str, a2: &str) -> i64 { unsafe { q_QMessageBox_warning(a0.p(), a1.as_ptr(), a1.len(), a2.as_ptr(), a2.len()) } }
    pub fn question(a0: impl Ptr<QWidget>, a1: &str, a2: &str) -> i64 { unsafe { q_QMessageBox_question(a0.p(), a1.as_ptr(), a1.len(), a2.as_ptr(), a2.len()) } }
    pub fn information(a0: impl Ptr<QWidget>, a1: &str, a2: &str) -> i64 { unsafe { q_QMessageBox_information(a0.p(), a1.as_ptr(), a1.len(), a2.as_ptr(), a2.len()) } }
    pub fn new_Icon_s_s_StandardButton(a0: i64, a1: &str, a2: &str, a3: i64) -> QMessageBox { QMessageBox(unsafe { q_QMessageBox_new_Icon_s_s_StandardButton(a0, a1.as_ptr(), a1.len(), a2.as_ptr(), a2.len(), a3) }) }
    pub fn warning_Widget_s_s_StandardButton(a0: impl Ptr<QWidget>, a1: &str, a2: &str, a3: i64) -> i64 { unsafe { q_QMessageBox_warning_Widget_s_s_StandardButton(a0.p(), a1.as_ptr(), a1.len(), a2.as_ptr(), a2.len(), a3) } }
    pub fn question_Widget_s_s_StandardButton(a0: impl Ptr<QWidget>, a1: &str, a2: &str, a3: i64) -> i64 { unsafe { q_QMessageBox_question_Widget_s_s_StandardButton(a0.p(), a1.as_ptr(), a1.len(), a2.as_ptr(), a2.len(), a3) } }
    pub fn information_Widget_s_s_StandardButton(a0: impl Ptr<QWidget>, a1: &str, a2: &str, a3: i64) -> i64 { unsafe { q_QMessageBox_information_Widget_s_s_StandardButton(a0.p(), a1.as_ptr(), a1.len(), a2.as_ptr(), a2.len(), a3) } }
    pub fn new_Icon_s_s_StandardButton_Widget(a0: i64, a1: &str, a2: &str, a3: i64, a4: impl Ptr<QWidget>) -> QMessageBox { QMessageBox(unsafe { q_QMessageBox_new_Icon_s_s_StandardButton_Widget(a0, a1.as_ptr(), a1.len(), a2.as_ptr(), a2.len(), a3, a4.p()) }) }
    pub fn warning_Widget_s_s_StandardButton_StandardButton(a0: impl Ptr<QWidget>, a1: &str, a2: &str, a3: i64, a4: i64) -> i64 { unsafe { q_QMessageBox_warning_Widget_s_s_StandardButton_StandardButton(a0.p(), a1.as_ptr(), a1.len(), a2.as_ptr(), a2.len(), a3, a4) } }
    pub fn question_Widget_s_s_StandardButton_StandardButton(a0: impl Ptr<QWidget>, a1: &str, a2: &str, a3: i64, a4: i64) -> i64 { unsafe { q_QMessageBox_question_Widget_s_s_StandardButton_StandardButton(a0.p(), a1.as_ptr(), a1.len(), a2.as_ptr(), a2.len(), a3, a4) } }
    pub fn information_Widget_s_s_StandardButton_StandardButton(a0: impl Ptr<QWidget>, a1: &str, a2: &str, a3: i64, a4: i64) -> i64 { unsafe { q_QMessageBox_information_Widget_s_s_StandardButton_StandardButton(a0.p(), a1.as_ptr(), a1.len(), a2.as_ptr(), a2.len(), a3, a4) } }
    pub fn new_Icon_s_s_StandardButton_Widget_WindowType(a0: i64, a1: &str, a2: &str, a3: i64, a4: impl Ptr<QWidget>, a5: i64) -> QMessageBox { QMessageBox(unsafe { q_QMessageBox_new_Icon_s_s_StandardButton_Widget_WindowType(a0, a1.as_ptr(), a1.len(), a2.as_ptr(), a2.len(), a3, a4.p(), a5) }) }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QPlainTextEdit(pub P);
impl Ptr<QPlainTextEdit> for QPlainTextEdit { fn p(&self) -> P { self.0 } }
impl Ptr<QPlainTextEdit> for &QPlainTextEdit { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractScrollArea> for QPlainTextEdit { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractScrollArea> for &QPlainTextEdit { fn p(&self) -> P { self.0 } }
impl Ptr<QFrame> for QPlainTextEdit { fn p(&self) -> P { self.0 } }
impl Ptr<QFrame> for &QPlainTextEdit { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QPlainTextEdit { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QPlainTextEdit { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QPlainTextEdit { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QPlainTextEdit { fn p(&self) -> P { self.0 } }
impl Default for QPlainTextEdit { fn default() -> Self { QPlainTextEdit(null_mut()) } }

impl std::ops::Deref for QPlainTextEdit { type Target = QAbstractScrollArea; fn deref(&self) -> &QAbstractScrollArea { unsafe { &*(self as *const QPlainTextEdit as *const QAbstractScrollArea) } } }

impl QPlainTextEdit {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QPlainTextEdit { QPlainTextEdit(null_mut()) }
    pub fn new() -> QPlainTextEdit { QPlainTextEdit(unsafe { q_QPlainTextEdit_new() }) }
    pub fn placeholderText(&self) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QPlainTextEdit_placeholderText(self.0) }) }
    pub fn selectAll(&self) { if !alive(self.0) { return (); } unsafe { q_QPlainTextEdit_selectAll(self.0); } }
    pub fn clear(&self) { if !alive(self.0) { return (); } unsafe { q_QPlainTextEdit_clear(self.0); } }
    pub fn copy(&self) { if !alive(self.0) { return (); } unsafe { q_QPlainTextEdit_copy(self.0); } }
    pub fn toPlainText(&self) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QPlainTextEdit_toPlainText(self.0) }) }
    pub fn textInteractionFlags(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QPlainTextEdit_textInteractionFlags(self.0) } }
    pub fn new_Widget(a0: impl Ptr<QWidget>) -> QPlainTextEdit { QPlainTextEdit(unsafe { q_QPlainTextEdit_new_Widget(a0.p()) }) }
    pub fn new_s(a0: &str) -> QPlainTextEdit { QPlainTextEdit(unsafe { q_QPlainTextEdit_new_s(a0.as_ptr(), a0.len()) }) }
    pub fn setPlaceholderText(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QPlainTextEdit_setPlaceholderText(self.0, a0.as_ptr(), a0.len()); } }
    pub fn setPlainText(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QPlainTextEdit_setPlainText(self.0, a0.as_ptr(), a0.len()); } }
    pub fn print(&self, a0: impl Ptr<QPagedPaintDevice>) { if !alive(self.0) { return (); } unsafe { q_QPlainTextEdit_print(self.0, a0.p()); } }
    pub fn find(&self, a0: &str) -> bool { if !alive(self.0) { return false; } unsafe { q_QPlainTextEdit_find(self.0, a0.as_ptr(), a0.len()) != 0 } }
    pub fn setTextInteractionFlags(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QPlainTextEdit_setTextInteractionFlags(self.0, a0); } }
    pub fn setReadOnly(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QPlainTextEdit_setReadOnly(self.0, a0 as i32); } }
    pub fn new_s_Widget(a0: &str, a1: impl Ptr<QWidget>) -> QPlainTextEdit { QPlainTextEdit(unsafe { q_QPlainTextEdit_new_s_Widget(a0.as_ptr(), a0.len(), a1.p()) }) }
    pub fn find_s_FindFlag(&self, a0: &str, a1: i64) -> bool { if !alive(self.0) { return false; } unsafe { q_QPlainTextEdit_find_s_FindFlag(self.0, a0.as_ptr(), a0.len(), a1) != 0 } }
    pub fn on_textChanged(&self, f: impl Fn() + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f() }); unsafe { q_QPlainTextEdit_on_textChanged(self.0, null_mut(), d, c, r) } }
    /// Przesłonięcie `wheelEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_wheelEvent(&self, f: impl Fn(QWheelEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QWheelEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPlainTextEdit_v_wheelEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().wheelEvent(…)`.
    pub fn base_wheelEvent(&self, a0: impl Ptr<QWheelEvent>) { unsafe { q_QPlainTextEdit_v_wheelEvent(self.0, a0.p()); } }
    /// Przesłonięcie `changeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_changeEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPlainTextEdit_v_changeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().changeEvent(…)`.
    pub fn base_changeEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QPlainTextEdit_v_changeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `showEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_showEvent(&self, f: impl Fn(QShowEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QShowEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPlainTextEdit_v_showEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().showEvent(…)`.
    pub fn base_showEvent(&self, a0: impl Ptr<QShowEvent>) { unsafe { q_QPlainTextEdit_v_showEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dropEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dropEvent(&self, f: impl Fn(QDropEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDropEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPlainTextEdit_v_dropEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dropEvent(…)`.
    pub fn base_dropEvent(&self, a0: impl Ptr<QDropEvent>) { unsafe { q_QPlainTextEdit_v_dropEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragMoveEvent(&self, f: impl Fn(QDragMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPlainTextEdit_v_dragMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragMoveEvent(…)`.
    pub fn base_dragMoveEvent(&self, a0: impl Ptr<QDragMoveEvent>) { unsafe { q_QPlainTextEdit_v_dragMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragLeaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragLeaveEvent(&self, f: impl Fn(QDragLeaveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragLeaveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPlainTextEdit_v_dragLeaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragLeaveEvent(…)`.
    pub fn base_dragLeaveEvent(&self, a0: impl Ptr<QDragLeaveEvent>) { unsafe { q_QPlainTextEdit_v_dragLeaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragEnterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragEnterEvent(&self, f: impl Fn(QDragEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPlainTextEdit_v_dragEnterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragEnterEvent(…)`.
    pub fn base_dragEnterEvent(&self, a0: impl Ptr<QDragEnterEvent>) { unsafe { q_QPlainTextEdit_v_dragEnterEvent(self.0, a0.p()); } }
    /// Przesłonięcie `contextMenuEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_contextMenuEvent(&self, f: impl Fn(QContextMenuEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QContextMenuEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPlainTextEdit_v_contextMenuEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().contextMenuEvent(…)`.
    pub fn base_contextMenuEvent(&self, a0: impl Ptr<QContextMenuEvent>) { unsafe { q_QPlainTextEdit_v_contextMenuEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseDoubleClickEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseDoubleClickEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPlainTextEdit_v_mouseDoubleClickEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseDoubleClickEvent(…)`.
    pub fn base_mouseDoubleClickEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QPlainTextEdit_v_mouseDoubleClickEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseReleaseEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseReleaseEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPlainTextEdit_v_mouseReleaseEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseReleaseEvent(…)`.
    pub fn base_mouseReleaseEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QPlainTextEdit_v_mouseReleaseEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseMoveEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPlainTextEdit_v_mouseMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseMoveEvent(…)`.
    pub fn base_mouseMoveEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QPlainTextEdit_v_mouseMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mousePressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mousePressEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPlainTextEdit_v_mousePressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mousePressEvent(…)`.
    pub fn base_mousePressEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QPlainTextEdit_v_mousePressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `paintEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_paintEvent(&self, f: impl Fn(QPaintEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QPaintEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPlainTextEdit_v_paintEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().paintEvent(…)`.
    pub fn base_paintEvent(&self, a0: impl Ptr<QPaintEvent>) { unsafe { q_QPlainTextEdit_v_paintEvent(self.0, a0.p()); } }
    /// Przesłonięcie `resizeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_resizeEvent(&self, f: impl Fn(QResizeEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QResizeEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPlainTextEdit_v_resizeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().resizeEvent(…)`.
    pub fn base_resizeEvent(&self, a0: impl Ptr<QResizeEvent>) { unsafe { q_QPlainTextEdit_v_resizeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `keyPressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_keyPressEvent(&self, f: impl Fn(QKeyEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QKeyEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPlainTextEdit_v_keyPressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().keyPressEvent(…)`.
    pub fn base_keyPressEvent(&self, a0: impl Ptr<QKeyEvent>) { unsafe { q_QPlainTextEdit_v_keyPressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `event` (jak metoda w podklasie w Pythonie).
    pub fn set_event(&self, f: impl Fn(QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); r as u64 }); unsafe { q_QPlainTextEdit_v_event_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().event(…)`.
    pub fn base_event(&self, a0: impl Ptr<QEvent>) -> bool { unsafe { q_QPlainTextEdit_v_event(self.0, a0.p()) != 0 } }
    /// Przesłonięcie `eventFilter` (jak metoda w podklasie w Pythonie).
    pub fn set_eventFilter(&self, f: impl Fn(QObject, QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QObject(a[0] as P), QEvent(a[1] as P)); r as u64 }); unsafe { q_QPlainTextEdit_v_eventFilter_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().eventFilter(…)`.
    pub fn base_eventFilter(&self, a0: impl Ptr<QObject>, a1: impl Ptr<QEvent>) -> bool { unsafe { q_QPlainTextEdit_v_eventFilter(self.0, a0.p(), a1.p()) != 0 } }
    /// Przesłonięcie `sizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_sizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QPlainTextEdit_v_sizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().sizeHint(…)`.
    pub fn base_sizeHint(&self) -> QSize { QSize(unsafe { q_QPlainTextEdit_v_sizeHint(self.0) }) }
    /// Przesłonięcie `minimumSizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_minimumSizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QPlainTextEdit_v_minimumSizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().minimumSizeHint(…)`.
    pub fn base_minimumSizeHint(&self) -> QSize { QSize(unsafe { q_QPlainTextEdit_v_minimumSizeHint(self.0) }) }
    /// Przesłonięcie `hideEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_hideEvent(&self, f: impl Fn(QHideEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QHideEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPlainTextEdit_v_hideEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().hideEvent(…)`.
    pub fn base_hideEvent(&self, a0: impl Ptr<QHideEvent>) { unsafe { q_QPlainTextEdit_v_hideEvent(self.0, a0.p()); } }
    /// Przesłonięcie `closeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_closeEvent(&self, f: impl Fn(QCloseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QCloseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPlainTextEdit_v_closeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().closeEvent(…)`.
    pub fn base_closeEvent(&self, a0: impl Ptr<QCloseEvent>) { unsafe { q_QPlainTextEdit_v_closeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `moveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_moveEvent(&self, f: impl Fn(QMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPlainTextEdit_v_moveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().moveEvent(…)`.
    pub fn base_moveEvent(&self, a0: impl Ptr<QMoveEvent>) { unsafe { q_QPlainTextEdit_v_moveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `leaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_leaveEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPlainTextEdit_v_leaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().leaveEvent(…)`.
    pub fn base_leaveEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QPlainTextEdit_v_leaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `enterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_enterEvent(&self, f: impl Fn(QEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QPlainTextEdit_v_enterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().enterEvent(…)`.
    pub fn base_enterEvent(&self, a0: impl Ptr<QEnterEvent>) { unsafe { q_QPlainTextEdit_v_enterEvent(self.0, a0.p()); } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QProgressBar(pub P);
impl Ptr<QProgressBar> for QProgressBar { fn p(&self) -> P { self.0 } }
impl Ptr<QProgressBar> for &QProgressBar { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QProgressBar { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QProgressBar { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QProgressBar { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QProgressBar { fn p(&self) -> P { self.0 } }
impl Default for QProgressBar { fn default() -> Self { QProgressBar(null_mut()) } }

impl std::ops::Deref for QProgressBar { type Target = QWidget; fn deref(&self) -> &QWidget { unsafe { &*(self as *const QProgressBar as *const QWidget) } } }

impl QProgressBar {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QProgressBar { QProgressBar(null_mut()) }
    pub fn new() -> QProgressBar { QProgressBar(unsafe { q_QProgressBar_new() }) }
    pub fn reset(&self) { if !alive(self.0) { return (); } unsafe { q_QProgressBar_reset(self.0); } }
    pub fn format(&self) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QProgressBar_format(self.0) }) }
    pub fn orientation(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QProgressBar_orientation(self.0) } }
    pub fn minimumSizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QProgressBar_minimumSizeHint(self.0) }) }
    pub fn sizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QProgressBar_sizeHint(self.0) }) }
    pub fn alignment(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QProgressBar_alignment(self.0) } }
    pub fn text(&self) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QProgressBar_text(self.0) }) }
    pub fn value(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QProgressBar_value(self.0) } }
    pub fn maximum(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QProgressBar_maximum(self.0) } }
    pub fn minimum(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QProgressBar_minimum(self.0) } }
    pub fn new_Widget(a0: impl Ptr<QWidget>) -> QProgressBar { QProgressBar(unsafe { q_QProgressBar_new_Widget(a0.p()) }) }
    pub fn setOrientation(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QProgressBar_setOrientation(self.0, a0); } }
    pub fn setValue(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QProgressBar_setValue(self.0, a0); } }
    pub fn setAlignment(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QProgressBar_setAlignment(self.0, a0); } }
    pub fn setTextVisible(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QProgressBar_setTextVisible(self.0, a0 as i32); } }
    pub fn setRange(&self, a0: i64, a1: i64) { if !alive(self.0) { return (); } unsafe { q_QProgressBar_setRange(self.0, a0, a1); } }
    pub fn on_valueChanged(&self, f: impl Fn(i64) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(a[0] as i64) }); unsafe { q_QProgressBar_on_valueChanged(self.0, null_mut(), d, c, r) } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QRadioButton(pub P);
impl Ptr<QRadioButton> for QRadioButton { fn p(&self) -> P { self.0 } }
impl Ptr<QRadioButton> for &QRadioButton { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractButton> for QRadioButton { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractButton> for &QRadioButton { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QRadioButton { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QRadioButton { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QRadioButton { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QRadioButton { fn p(&self) -> P { self.0 } }
impl Default for QRadioButton { fn default() -> Self { QRadioButton(null_mut()) } }

impl std::ops::Deref for QRadioButton { type Target = QAbstractButton; fn deref(&self) -> &QAbstractButton { unsafe { &*(self as *const QRadioButton as *const QAbstractButton) } } }

impl QRadioButton {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QRadioButton { QRadioButton(null_mut()) }
    pub fn new() -> QRadioButton { QRadioButton(unsafe { q_QRadioButton_new() }) }
    pub fn minimumSizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QRadioButton_minimumSizeHint(self.0) }) }
    pub fn sizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QRadioButton_sizeHint(self.0) }) }
    pub fn new_Widget(a0: impl Ptr<QWidget>) -> QRadioButton { QRadioButton(unsafe { q_QRadioButton_new_Widget(a0.p()) }) }
    pub fn new_s(a0: &str) -> QRadioButton { QRadioButton(unsafe { q_QRadioButton_new_s(a0.as_ptr(), a0.len()) }) }
    pub fn new_s_Widget(a0: &str, a1: impl Ptr<QWidget>) -> QRadioButton { QRadioButton(unsafe { q_QRadioButton_new_s_Widget(a0.as_ptr(), a0.len(), a1.p()) }) }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QScrollArea(pub P);
impl Ptr<QScrollArea> for QScrollArea { fn p(&self) -> P { self.0 } }
impl Ptr<QScrollArea> for &QScrollArea { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractScrollArea> for QScrollArea { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractScrollArea> for &QScrollArea { fn p(&self) -> P { self.0 } }
impl Ptr<QFrame> for QScrollArea { fn p(&self) -> P { self.0 } }
impl Ptr<QFrame> for &QScrollArea { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QScrollArea { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QScrollArea { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QScrollArea { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QScrollArea { fn p(&self) -> P { self.0 } }
impl Default for QScrollArea { fn default() -> Self { QScrollArea(null_mut()) } }

impl std::ops::Deref for QScrollArea { type Target = QAbstractScrollArea; fn deref(&self) -> &QAbstractScrollArea { unsafe { &*(self as *const QScrollArea as *const QAbstractScrollArea) } } }

impl QScrollArea {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QScrollArea { QScrollArea(null_mut()) }
    pub fn new() -> QScrollArea { QScrollArea(unsafe { q_QScrollArea_new() }) }
    pub fn sizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QScrollArea_sizeHint(self.0) }) }
    pub fn alignment(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QScrollArea_alignment(self.0) } }
    pub fn takeWidget(&self) -> QWidget { if !alive(self.0) { return QWidget(null_mut()); } QWidget(unsafe { q_QScrollArea_takeWidget(self.0) }) }
    pub fn widget(&self) -> QWidget { if !alive(self.0) { return QWidget(null_mut()); } QWidget(unsafe { q_QScrollArea_widget(self.0) }) }
    pub fn new_Widget(a0: impl Ptr<QWidget>) -> QScrollArea { QScrollArea(unsafe { q_QScrollArea_new_Widget(a0.p()) }) }
    pub fn setAlignment(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QScrollArea_setAlignment(self.0, a0); } }
    pub fn setWidgetResizable(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QScrollArea_setWidgetResizable(self.0, a0 as i32); } }
    pub fn setWidget(&self, a0: impl Ptr<QWidget>) { if !alive(self.0) { return (); } unsafe { q_QScrollArea_setWidget(self.0, a0.p()); } }
    /// Przesłonięcie `resizeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_resizeEvent(&self, f: impl Fn(QResizeEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QResizeEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QScrollArea_v_resizeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().resizeEvent(…)`.
    pub fn base_resizeEvent(&self, a0: impl Ptr<QResizeEvent>) { unsafe { q_QScrollArea_v_resizeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `eventFilter` (jak metoda w podklasie w Pythonie).
    pub fn set_eventFilter(&self, f: impl Fn(QObject, QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QObject(a[0] as P), QEvent(a[1] as P)); r as u64 }); unsafe { q_QScrollArea_v_eventFilter_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().eventFilter(…)`.
    pub fn base_eventFilter(&self, a0: impl Ptr<QObject>, a1: impl Ptr<QEvent>) -> bool { unsafe { q_QScrollArea_v_eventFilter(self.0, a0.p(), a1.p()) != 0 } }
    /// Przesłonięcie `event` (jak metoda w podklasie w Pythonie).
    pub fn set_event(&self, f: impl Fn(QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); r as u64 }); unsafe { q_QScrollArea_v_event_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().event(…)`.
    pub fn base_event(&self, a0: impl Ptr<QEvent>) -> bool { unsafe { q_QScrollArea_v_event(self.0, a0.p()) != 0 } }
    /// Przesłonięcie `sizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_sizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QScrollArea_v_sizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().sizeHint(…)`.
    pub fn base_sizeHint(&self) -> QSize { QSize(unsafe { q_QScrollArea_v_sizeHint(self.0) }) }
    /// Przesłonięcie `keyPressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_keyPressEvent(&self, f: impl Fn(QKeyEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QKeyEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QScrollArea_v_keyPressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().keyPressEvent(…)`.
    pub fn base_keyPressEvent(&self, a0: impl Ptr<QKeyEvent>) { unsafe { q_QScrollArea_v_keyPressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dropEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dropEvent(&self, f: impl Fn(QDropEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDropEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QScrollArea_v_dropEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dropEvent(…)`.
    pub fn base_dropEvent(&self, a0: impl Ptr<QDropEvent>) { unsafe { q_QScrollArea_v_dropEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragLeaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragLeaveEvent(&self, f: impl Fn(QDragLeaveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragLeaveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QScrollArea_v_dragLeaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragLeaveEvent(…)`.
    pub fn base_dragLeaveEvent(&self, a0: impl Ptr<QDragLeaveEvent>) { unsafe { q_QScrollArea_v_dragLeaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragMoveEvent(&self, f: impl Fn(QDragMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QScrollArea_v_dragMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragMoveEvent(…)`.
    pub fn base_dragMoveEvent(&self, a0: impl Ptr<QDragMoveEvent>) { unsafe { q_QScrollArea_v_dragMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragEnterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragEnterEvent(&self, f: impl Fn(QDragEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QScrollArea_v_dragEnterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragEnterEvent(…)`.
    pub fn base_dragEnterEvent(&self, a0: impl Ptr<QDragEnterEvent>) { unsafe { q_QScrollArea_v_dragEnterEvent(self.0, a0.p()); } }
    /// Przesłonięcie `contextMenuEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_contextMenuEvent(&self, f: impl Fn(QContextMenuEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QContextMenuEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QScrollArea_v_contextMenuEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().contextMenuEvent(…)`.
    pub fn base_contextMenuEvent(&self, a0: impl Ptr<QContextMenuEvent>) { unsafe { q_QScrollArea_v_contextMenuEvent(self.0, a0.p()); } }
    /// Przesłonięcie `wheelEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_wheelEvent(&self, f: impl Fn(QWheelEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QWheelEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QScrollArea_v_wheelEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().wheelEvent(…)`.
    pub fn base_wheelEvent(&self, a0: impl Ptr<QWheelEvent>) { unsafe { q_QScrollArea_v_wheelEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseMoveEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QScrollArea_v_mouseMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseMoveEvent(…)`.
    pub fn base_mouseMoveEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QScrollArea_v_mouseMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseDoubleClickEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseDoubleClickEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QScrollArea_v_mouseDoubleClickEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseDoubleClickEvent(…)`.
    pub fn base_mouseDoubleClickEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QScrollArea_v_mouseDoubleClickEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseReleaseEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseReleaseEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QScrollArea_v_mouseReleaseEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseReleaseEvent(…)`.
    pub fn base_mouseReleaseEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QScrollArea_v_mouseReleaseEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mousePressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mousePressEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QScrollArea_v_mousePressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mousePressEvent(…)`.
    pub fn base_mousePressEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QScrollArea_v_mousePressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `paintEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_paintEvent(&self, f: impl Fn(QPaintEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QPaintEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QScrollArea_v_paintEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().paintEvent(…)`.
    pub fn base_paintEvent(&self, a0: impl Ptr<QPaintEvent>) { unsafe { q_QScrollArea_v_paintEvent(self.0, a0.p()); } }
    /// Przesłonięcie `minimumSizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_minimumSizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QScrollArea_v_minimumSizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().minimumSizeHint(…)`.
    pub fn base_minimumSizeHint(&self) -> QSize { QSize(unsafe { q_QScrollArea_v_minimumSizeHint(self.0) }) }
    /// Przesłonięcie `changeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_changeEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QScrollArea_v_changeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().changeEvent(…)`.
    pub fn base_changeEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QScrollArea_v_changeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `hideEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_hideEvent(&self, f: impl Fn(QHideEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QHideEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QScrollArea_v_hideEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().hideEvent(…)`.
    pub fn base_hideEvent(&self, a0: impl Ptr<QHideEvent>) { unsafe { q_QScrollArea_v_hideEvent(self.0, a0.p()); } }
    /// Przesłonięcie `showEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_showEvent(&self, f: impl Fn(QShowEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QShowEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QScrollArea_v_showEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().showEvent(…)`.
    pub fn base_showEvent(&self, a0: impl Ptr<QShowEvent>) { unsafe { q_QScrollArea_v_showEvent(self.0, a0.p()); } }
    /// Przesłonięcie `closeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_closeEvent(&self, f: impl Fn(QCloseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QCloseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QScrollArea_v_closeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().closeEvent(…)`.
    pub fn base_closeEvent(&self, a0: impl Ptr<QCloseEvent>) { unsafe { q_QScrollArea_v_closeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `moveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_moveEvent(&self, f: impl Fn(QMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QScrollArea_v_moveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().moveEvent(…)`.
    pub fn base_moveEvent(&self, a0: impl Ptr<QMoveEvent>) { unsafe { q_QScrollArea_v_moveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `leaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_leaveEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QScrollArea_v_leaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().leaveEvent(…)`.
    pub fn base_leaveEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QScrollArea_v_leaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `enterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_enterEvent(&self, f: impl Fn(QEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QScrollArea_v_enterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().enterEvent(…)`.
    pub fn base_enterEvent(&self, a0: impl Ptr<QEnterEvent>) { unsafe { q_QScrollArea_v_enterEvent(self.0, a0.p()); } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QSizeGrip(pub P);
impl Ptr<QSizeGrip> for QSizeGrip { fn p(&self) -> P { self.0 } }
impl Ptr<QSizeGrip> for &QSizeGrip { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QSizeGrip { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QSizeGrip { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QSizeGrip { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QSizeGrip { fn p(&self) -> P { self.0 } }
impl Default for QSizeGrip { fn default() -> Self { QSizeGrip(null_mut()) } }

impl std::ops::Deref for QSizeGrip { type Target = QWidget; fn deref(&self) -> &QWidget { unsafe { &*(self as *const QSizeGrip as *const QWidget) } } }

impl QSizeGrip {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QSizeGrip { QSizeGrip(null_mut()) }
    pub fn sizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QSizeGrip_sizeHint(self.0) }) }
    pub fn new(a0: impl Ptr<QWidget>) -> QSizeGrip { QSizeGrip(unsafe { q_QSizeGrip_new(a0.p()) }) }
    pub fn setVisible(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QSizeGrip_setVisible(self.0, a0 as i32); } }
}

pub struct QSizePolicy(pub P);
impl Clone for QSizePolicy { fn clone(&self) -> Self { if self.0.is_null() { return QSizePolicy(null_mut()); } QSizePolicy(unsafe { q_QSizePolicy_clone(self.0) }) } }
impl Drop for QSizePolicy { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QSizePolicy_drop(self.0) } } } }
impl QSizePolicy { fn lend(self) -> QSizePolicy { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QSizePolicy> for &QSizePolicy { fn p(&self) -> P { self.0 } }

impl QSizePolicy {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QSizePolicy { QSizePolicy(null_mut()) }
    pub fn new() -> QSizePolicy { QSizePolicy(unsafe { q_QSizePolicy_new() }) }
    pub fn new_SizePolicy(a0: &QSizePolicy) -> QSizePolicy { QSizePolicy(unsafe { q_QSizePolicy_new_SizePolicy(a0.0) }) }
    pub fn setRetainSizeWhenHidden(&self, a0: bool) { if self.0.is_null() { return (); } unsafe { q_QSizePolicy_setRetainSizeWhenHidden(self.0, a0 as i32); } }
    pub fn new_Policy_Policy(a0: i64, a1: i64) -> QSizePolicy { QSizePolicy(unsafe { q_QSizePolicy_new_Policy_Policy(a0, a1) }) }
    pub fn new_Policy_Policy_ControlType(a0: i64, a1: i64, a2: i64) -> QSizePolicy { QSizePolicy(unsafe { q_QSizePolicy_new_Policy_Policy_ControlType(a0, a1, a2) }) }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QSlider(pub P);
impl Ptr<QSlider> for QSlider { fn p(&self) -> P { self.0 } }
impl Ptr<QSlider> for &QSlider { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractSlider> for QSlider { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractSlider> for &QSlider { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QSlider { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QSlider { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QSlider { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QSlider { fn p(&self) -> P { self.0 } }
impl Default for QSlider { fn default() -> Self { QSlider(null_mut()) } }

impl std::ops::Deref for QSlider { type Target = QAbstractSlider; fn deref(&self) -> &QAbstractSlider { unsafe { &*(self as *const QSlider as *const QAbstractSlider) } } }

impl QSlider {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QSlider { QSlider(null_mut()) }
    pub fn new() -> QSlider { QSlider(unsafe { q_QSlider_new() }) }
    pub fn minimumSizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QSlider_minimumSizeHint(self.0) }) }
    pub fn sizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QSlider_sizeHint(self.0) }) }
    pub fn new_Widget(a0: impl Ptr<QWidget>) -> QSlider { QSlider(unsafe { q_QSlider_new_Widget(a0.p()) }) }
    pub fn new_Orientation(a0: i64) -> QSlider { QSlider(unsafe { q_QSlider_new_Orientation(a0) }) }
    pub fn new_Orientation_Widget(a0: i64, a1: impl Ptr<QWidget>) -> QSlider { QSlider(unsafe { q_QSlider_new_Orientation_Widget(a0, a1.p()) }) }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QSplitter(pub P);
impl Ptr<QSplitter> for QSplitter { fn p(&self) -> P { self.0 } }
impl Ptr<QSplitter> for &QSplitter { fn p(&self) -> P { self.0 } }
impl Ptr<QFrame> for QSplitter { fn p(&self) -> P { self.0 } }
impl Ptr<QFrame> for &QSplitter { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QSplitter { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QSplitter { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QSplitter { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QSplitter { fn p(&self) -> P { self.0 } }
impl Default for QSplitter { fn default() -> Self { QSplitter(null_mut()) } }

impl std::ops::Deref for QSplitter { type Target = QFrame; fn deref(&self) -> &QFrame { unsafe { &*(self as *const QSplitter as *const QFrame) } } }

impl QSplitter {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QSplitter { QSplitter(null_mut()) }
    pub fn new() -> QSplitter { QSplitter(unsafe { q_QSplitter_new() }) }
    pub fn count(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QSplitter_count(self.0) } }
    pub fn handleWidth(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QSplitter_handleWidth(self.0) } }
    pub fn minimumSizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QSplitter_minimumSizeHint(self.0) }) }
    pub fn sizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QSplitter_sizeHint(self.0) }) }
    pub fn refresh(&self) { if !alive(self.0) { return (); } unsafe { q_QSplitter_refresh(self.0); } }
    pub fn orientation(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QSplitter_orientation(self.0) } }
    pub fn new_Widget(a0: impl Ptr<QWidget>) -> QSplitter { QSplitter(unsafe { q_QSplitter_new_Widget(a0.p()) }) }
    pub fn new_Orientation(a0: i64) -> QSplitter { QSplitter(unsafe { q_QSplitter_new_Orientation(a0) }) }
    pub fn widget(&self, a0: i64) -> QWidget { if !alive(self.0) { return QWidget(null_mut()); } QWidget(unsafe { q_QSplitter_widget(self.0, a0) }) }
    pub fn indexOf(&self, a0: impl Ptr<QWidget>) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QSplitter_indexOf(self.0, a0.p()) } }
    pub fn setHandleWidth(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QSplitter_setHandleWidth(self.0, a0); } }
    pub fn setChildrenCollapsible(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QSplitter_setChildrenCollapsible(self.0, a0 as i32); } }
    pub fn setOrientation(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QSplitter_setOrientation(self.0, a0); } }
    pub fn addWidget(&self, a0: impl Ptr<QWidget>) { if !alive(self.0) { return (); } unsafe { q_QSplitter_addWidget(self.0, a0.p()); } }
    pub fn new_Orientation_Widget(a0: i64, a1: impl Ptr<QWidget>) -> QSplitter { QSplitter(unsafe { q_QSplitter_new_Orientation_Widget(a0, a1.p()) }) }
    pub fn insertWidget(&self, a0: i64, a1: impl Ptr<QWidget>) { if !alive(self.0) { return (); } unsafe { q_QSplitter_insertWidget(self.0, a0, a1.p()); } }
    /// Przesłonięcie `changeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_changeEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitter_v_changeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().changeEvent(…)`.
    pub fn base_changeEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QSplitter_v_changeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `resizeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_resizeEvent(&self, f: impl Fn(QResizeEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QResizeEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitter_v_resizeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().resizeEvent(…)`.
    pub fn base_resizeEvent(&self, a0: impl Ptr<QResizeEvent>) { unsafe { q_QSplitter_v_resizeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `event` (jak metoda w podklasie w Pythonie).
    pub fn set_event(&self, f: impl Fn(QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); r as u64 }); unsafe { q_QSplitter_v_event_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().event(…)`.
    pub fn base_event(&self, a0: impl Ptr<QEvent>) -> bool { unsafe { q_QSplitter_v_event(self.0, a0.p()) != 0 } }
    /// Przesłonięcie `createHandle` (jak metoda w podklasie w Pythonie).
    pub fn set_createHandle(&self, f: impl Fn() -> QSplitterHandle + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); r.0 as u64 }); unsafe { q_QSplitter_v_createHandle_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().createHandle(…)`.
    pub fn base_createHandle(&self) -> QSplitterHandle { QSplitterHandle(unsafe { q_QSplitter_v_createHandle(self.0) }) }
    /// Przesłonięcie `minimumSizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_minimumSizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QSplitter_v_minimumSizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().minimumSizeHint(…)`.
    pub fn base_minimumSizeHint(&self) -> QSize { QSize(unsafe { q_QSplitter_v_minimumSizeHint(self.0) }) }
    /// Przesłonięcie `sizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_sizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QSplitter_v_sizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().sizeHint(…)`.
    pub fn base_sizeHint(&self) -> QSize { QSize(unsafe { q_QSplitter_v_sizeHint(self.0) }) }
    /// Przesłonięcie `paintEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_paintEvent(&self, f: impl Fn(QPaintEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QPaintEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitter_v_paintEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().paintEvent(…)`.
    pub fn base_paintEvent(&self, a0: impl Ptr<QPaintEvent>) { unsafe { q_QSplitter_v_paintEvent(self.0, a0.p()); } }
    /// Przesłonięcie `hideEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_hideEvent(&self, f: impl Fn(QHideEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QHideEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitter_v_hideEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().hideEvent(…)`.
    pub fn base_hideEvent(&self, a0: impl Ptr<QHideEvent>) { unsafe { q_QSplitter_v_hideEvent(self.0, a0.p()); } }
    /// Przesłonięcie `showEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_showEvent(&self, f: impl Fn(QShowEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QShowEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitter_v_showEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().showEvent(…)`.
    pub fn base_showEvent(&self, a0: impl Ptr<QShowEvent>) { unsafe { q_QSplitter_v_showEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dropEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dropEvent(&self, f: impl Fn(QDropEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDropEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitter_v_dropEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dropEvent(…)`.
    pub fn base_dropEvent(&self, a0: impl Ptr<QDropEvent>) { unsafe { q_QSplitter_v_dropEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragLeaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragLeaveEvent(&self, f: impl Fn(QDragLeaveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragLeaveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitter_v_dragLeaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragLeaveEvent(…)`.
    pub fn base_dragLeaveEvent(&self, a0: impl Ptr<QDragLeaveEvent>) { unsafe { q_QSplitter_v_dragLeaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragMoveEvent(&self, f: impl Fn(QDragMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitter_v_dragMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragMoveEvent(…)`.
    pub fn base_dragMoveEvent(&self, a0: impl Ptr<QDragMoveEvent>) { unsafe { q_QSplitter_v_dragMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragEnterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragEnterEvent(&self, f: impl Fn(QDragEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitter_v_dragEnterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragEnterEvent(…)`.
    pub fn base_dragEnterEvent(&self, a0: impl Ptr<QDragEnterEvent>) { unsafe { q_QSplitter_v_dragEnterEvent(self.0, a0.p()); } }
    /// Przesłonięcie `contextMenuEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_contextMenuEvent(&self, f: impl Fn(QContextMenuEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QContextMenuEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitter_v_contextMenuEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().contextMenuEvent(…)`.
    pub fn base_contextMenuEvent(&self, a0: impl Ptr<QContextMenuEvent>) { unsafe { q_QSplitter_v_contextMenuEvent(self.0, a0.p()); } }
    /// Przesłonięcie `closeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_closeEvent(&self, f: impl Fn(QCloseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QCloseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitter_v_closeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().closeEvent(…)`.
    pub fn base_closeEvent(&self, a0: impl Ptr<QCloseEvent>) { unsafe { q_QSplitter_v_closeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `moveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_moveEvent(&self, f: impl Fn(QMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitter_v_moveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().moveEvent(…)`.
    pub fn base_moveEvent(&self, a0: impl Ptr<QMoveEvent>) { unsafe { q_QSplitter_v_moveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `leaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_leaveEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitter_v_leaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().leaveEvent(…)`.
    pub fn base_leaveEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QSplitter_v_leaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `enterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_enterEvent(&self, f: impl Fn(QEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitter_v_enterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().enterEvent(…)`.
    pub fn base_enterEvent(&self, a0: impl Ptr<QEnterEvent>) { unsafe { q_QSplitter_v_enterEvent(self.0, a0.p()); } }
    /// Przesłonięcie `keyPressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_keyPressEvent(&self, f: impl Fn(QKeyEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QKeyEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitter_v_keyPressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().keyPressEvent(…)`.
    pub fn base_keyPressEvent(&self, a0: impl Ptr<QKeyEvent>) { unsafe { q_QSplitter_v_keyPressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `wheelEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_wheelEvent(&self, f: impl Fn(QWheelEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QWheelEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitter_v_wheelEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().wheelEvent(…)`.
    pub fn base_wheelEvent(&self, a0: impl Ptr<QWheelEvent>) { unsafe { q_QSplitter_v_wheelEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseMoveEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitter_v_mouseMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseMoveEvent(…)`.
    pub fn base_mouseMoveEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QSplitter_v_mouseMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseDoubleClickEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseDoubleClickEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitter_v_mouseDoubleClickEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseDoubleClickEvent(…)`.
    pub fn base_mouseDoubleClickEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QSplitter_v_mouseDoubleClickEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseReleaseEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseReleaseEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitter_v_mouseReleaseEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseReleaseEvent(…)`.
    pub fn base_mouseReleaseEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QSplitter_v_mouseReleaseEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mousePressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mousePressEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitter_v_mousePressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mousePressEvent(…)`.
    pub fn base_mousePressEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QSplitter_v_mousePressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `eventFilter` (jak metoda w podklasie w Pythonie).
    pub fn set_eventFilter(&self, f: impl Fn(QObject, QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QObject(a[0] as P), QEvent(a[1] as P)); r as u64 }); unsafe { q_QSplitter_v_eventFilter_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().eventFilter(…)`.
    pub fn base_eventFilter(&self, a0: impl Ptr<QObject>, a1: impl Ptr<QEvent>) -> bool { unsafe { q_QSplitter_v_eventFilter(self.0, a0.p(), a1.p()) != 0 } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QSplitterHandle(pub P);
impl Ptr<QSplitterHandle> for QSplitterHandle { fn p(&self) -> P { self.0 } }
impl Ptr<QSplitterHandle> for &QSplitterHandle { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QSplitterHandle { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QSplitterHandle { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QSplitterHandle { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QSplitterHandle { fn p(&self) -> P { self.0 } }
impl Default for QSplitterHandle { fn default() -> Self { QSplitterHandle(null_mut()) } }

impl std::ops::Deref for QSplitterHandle { type Target = QWidget; fn deref(&self) -> &QWidget { unsafe { &*(self as *const QSplitterHandle as *const QWidget) } } }

impl QSplitterHandle {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QSplitterHandle { QSplitterHandle(null_mut()) }
    pub fn sizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QSplitterHandle_sizeHint(self.0) }) }
    pub fn splitter(&self) -> QSplitter { if !alive(self.0) { return QSplitter(null_mut()); } QSplitter(unsafe { q_QSplitterHandle_splitter(self.0) }) }
    pub fn orientation(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QSplitterHandle_orientation(self.0) } }
    pub fn setOrientation(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QSplitterHandle_setOrientation(self.0, a0); } }
    pub fn new(a0: i64, a1: impl Ptr<QSplitter>) -> QSplitterHandle { QSplitterHandle(unsafe { q_QSplitterHandle_new(a0, a1.p()) }) }
    /// Przesłonięcie `resizeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_resizeEvent(&self, f: impl Fn(QResizeEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QResizeEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitterHandle_v_resizeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().resizeEvent(…)`.
    pub fn base_resizeEvent(&self, a0: impl Ptr<QResizeEvent>) { unsafe { q_QSplitterHandle_v_resizeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `event` (jak metoda w podklasie w Pythonie).
    pub fn set_event(&self, f: impl Fn(QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); r as u64 }); unsafe { q_QSplitterHandle_v_event_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().event(…)`.
    pub fn base_event(&self, a0: impl Ptr<QEvent>) -> bool { unsafe { q_QSplitterHandle_v_event(self.0, a0.p()) != 0 } }
    /// Przesłonięcie `mouseReleaseEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseReleaseEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitterHandle_v_mouseReleaseEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseReleaseEvent(…)`.
    pub fn base_mouseReleaseEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QSplitterHandle_v_mouseReleaseEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mousePressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mousePressEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitterHandle_v_mousePressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mousePressEvent(…)`.
    pub fn base_mousePressEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QSplitterHandle_v_mousePressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseMoveEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitterHandle_v_mouseMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseMoveEvent(…)`.
    pub fn base_mouseMoveEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QSplitterHandle_v_mouseMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `paintEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_paintEvent(&self, f: impl Fn(QPaintEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QPaintEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitterHandle_v_paintEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().paintEvent(…)`.
    pub fn base_paintEvent(&self, a0: impl Ptr<QPaintEvent>) { unsafe { q_QSplitterHandle_v_paintEvent(self.0, a0.p()); } }
    /// Przesłonięcie `sizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_sizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QSplitterHandle_v_sizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().sizeHint(…)`.
    pub fn base_sizeHint(&self) -> QSize { QSize(unsafe { q_QSplitterHandle_v_sizeHint(self.0) }) }
    /// Przesłonięcie `changeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_changeEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitterHandle_v_changeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().changeEvent(…)`.
    pub fn base_changeEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QSplitterHandle_v_changeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `hideEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_hideEvent(&self, f: impl Fn(QHideEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QHideEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitterHandle_v_hideEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().hideEvent(…)`.
    pub fn base_hideEvent(&self, a0: impl Ptr<QHideEvent>) { unsafe { q_QSplitterHandle_v_hideEvent(self.0, a0.p()); } }
    /// Przesłonięcie `showEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_showEvent(&self, f: impl Fn(QShowEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QShowEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitterHandle_v_showEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().showEvent(…)`.
    pub fn base_showEvent(&self, a0: impl Ptr<QShowEvent>) { unsafe { q_QSplitterHandle_v_showEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dropEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dropEvent(&self, f: impl Fn(QDropEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDropEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitterHandle_v_dropEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dropEvent(…)`.
    pub fn base_dropEvent(&self, a0: impl Ptr<QDropEvent>) { unsafe { q_QSplitterHandle_v_dropEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragLeaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragLeaveEvent(&self, f: impl Fn(QDragLeaveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragLeaveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitterHandle_v_dragLeaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragLeaveEvent(…)`.
    pub fn base_dragLeaveEvent(&self, a0: impl Ptr<QDragLeaveEvent>) { unsafe { q_QSplitterHandle_v_dragLeaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragMoveEvent(&self, f: impl Fn(QDragMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitterHandle_v_dragMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragMoveEvent(…)`.
    pub fn base_dragMoveEvent(&self, a0: impl Ptr<QDragMoveEvent>) { unsafe { q_QSplitterHandle_v_dragMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragEnterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragEnterEvent(&self, f: impl Fn(QDragEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitterHandle_v_dragEnterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragEnterEvent(…)`.
    pub fn base_dragEnterEvent(&self, a0: impl Ptr<QDragEnterEvent>) { unsafe { q_QSplitterHandle_v_dragEnterEvent(self.0, a0.p()); } }
    /// Przesłonięcie `contextMenuEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_contextMenuEvent(&self, f: impl Fn(QContextMenuEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QContextMenuEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitterHandle_v_contextMenuEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().contextMenuEvent(…)`.
    pub fn base_contextMenuEvent(&self, a0: impl Ptr<QContextMenuEvent>) { unsafe { q_QSplitterHandle_v_contextMenuEvent(self.0, a0.p()); } }
    /// Przesłonięcie `closeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_closeEvent(&self, f: impl Fn(QCloseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QCloseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitterHandle_v_closeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().closeEvent(…)`.
    pub fn base_closeEvent(&self, a0: impl Ptr<QCloseEvent>) { unsafe { q_QSplitterHandle_v_closeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `moveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_moveEvent(&self, f: impl Fn(QMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitterHandle_v_moveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().moveEvent(…)`.
    pub fn base_moveEvent(&self, a0: impl Ptr<QMoveEvent>) { unsafe { q_QSplitterHandle_v_moveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `leaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_leaveEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitterHandle_v_leaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().leaveEvent(…)`.
    pub fn base_leaveEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QSplitterHandle_v_leaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `enterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_enterEvent(&self, f: impl Fn(QEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitterHandle_v_enterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().enterEvent(…)`.
    pub fn base_enterEvent(&self, a0: impl Ptr<QEnterEvent>) { unsafe { q_QSplitterHandle_v_enterEvent(self.0, a0.p()); } }
    /// Przesłonięcie `keyPressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_keyPressEvent(&self, f: impl Fn(QKeyEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QKeyEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitterHandle_v_keyPressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().keyPressEvent(…)`.
    pub fn base_keyPressEvent(&self, a0: impl Ptr<QKeyEvent>) { unsafe { q_QSplitterHandle_v_keyPressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `wheelEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_wheelEvent(&self, f: impl Fn(QWheelEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QWheelEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitterHandle_v_wheelEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().wheelEvent(…)`.
    pub fn base_wheelEvent(&self, a0: impl Ptr<QWheelEvent>) { unsafe { q_QSplitterHandle_v_wheelEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseDoubleClickEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseDoubleClickEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QSplitterHandle_v_mouseDoubleClickEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseDoubleClickEvent(…)`.
    pub fn base_mouseDoubleClickEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QSplitterHandle_v_mouseDoubleClickEvent(self.0, a0.p()); } }
    /// Przesłonięcie `minimumSizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_minimumSizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QSplitterHandle_v_minimumSizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().minimumSizeHint(…)`.
    pub fn base_minimumSizeHint(&self) -> QSize { QSize(unsafe { q_QSplitterHandle_v_minimumSizeHint(self.0) }) }
    /// Przesłonięcie `eventFilter` (jak metoda w podklasie w Pythonie).
    pub fn set_eventFilter(&self, f: impl Fn(QObject, QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QObject(a[0] as P), QEvent(a[1] as P)); r as u64 }); unsafe { q_QSplitterHandle_v_eventFilter_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().eventFilter(…)`.
    pub fn base_eventFilter(&self, a0: impl Ptr<QObject>, a1: impl Ptr<QEvent>) -> bool { unsafe { q_QSplitterHandle_v_eventFilter(self.0, a0.p(), a1.p()) != 0 } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QStackedWidget(pub P);
impl Ptr<QStackedWidget> for QStackedWidget { fn p(&self) -> P { self.0 } }
impl Ptr<QStackedWidget> for &QStackedWidget { fn p(&self) -> P { self.0 } }
impl Ptr<QFrame> for QStackedWidget { fn p(&self) -> P { self.0 } }
impl Ptr<QFrame> for &QStackedWidget { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QStackedWidget { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QStackedWidget { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QStackedWidget { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QStackedWidget { fn p(&self) -> P { self.0 } }
impl Default for QStackedWidget { fn default() -> Self { QStackedWidget(null_mut()) } }

impl std::ops::Deref for QStackedWidget { type Target = QFrame; fn deref(&self) -> &QFrame { unsafe { &*(self as *const QStackedWidget as *const QFrame) } } }

impl QStackedWidget {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QStackedWidget { QStackedWidget(null_mut()) }
    pub fn new() -> QStackedWidget { QStackedWidget(unsafe { q_QStackedWidget_new() }) }
    pub fn count(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QStackedWidget_count(self.0) } }
    pub fn currentIndex(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QStackedWidget_currentIndex(self.0) } }
    pub fn currentWidget(&self) -> QWidget { if !alive(self.0) { return QWidget(null_mut()); } QWidget(unsafe { q_QStackedWidget_currentWidget(self.0) }) }
    pub fn new_Widget(a0: impl Ptr<QWidget>) -> QStackedWidget { QStackedWidget(unsafe { q_QStackedWidget_new_Widget(a0.p()) }) }
    pub fn setCurrentWidget(&self, a0: impl Ptr<QWidget>) { if !alive(self.0) { return (); } unsafe { q_QStackedWidget_setCurrentWidget(self.0, a0.p()); } }
    pub fn setCurrentIndex(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QStackedWidget_setCurrentIndex(self.0, a0); } }
    pub fn widget(&self, a0: i64) -> QWidget { if !alive(self.0) { return QWidget(null_mut()); } QWidget(unsafe { q_QStackedWidget_widget(self.0, a0) }) }
    pub fn indexOf(&self, a0: impl Ptr<QWidget>) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QStackedWidget_indexOf(self.0, a0.p()) } }
    pub fn removeWidget(&self, a0: impl Ptr<QWidget>) { if !alive(self.0) { return (); } unsafe { q_QStackedWidget_removeWidget(self.0, a0.p()); } }
    pub fn addWidget(&self, a0: impl Ptr<QWidget>) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QStackedWidget_addWidget(self.0, a0.p()) } }
    pub fn insertWidget(&self, a0: i64, a1: impl Ptr<QWidget>) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QStackedWidget_insertWidget(self.0, a0, a1.p()) } }
    pub fn on_currentChanged(&self, f: impl Fn(i64) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(a[0] as i64) }); unsafe { q_QStackedWidget_on_currentChanged(self.0, null_mut(), d, c, r) } }
    /// Przesłonięcie `event` (jak metoda w podklasie w Pythonie).
    pub fn set_event(&self, f: impl Fn(QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); r as u64 }); unsafe { q_QStackedWidget_v_event_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().event(…)`.
    pub fn base_event(&self, a0: impl Ptr<QEvent>) -> bool { unsafe { q_QStackedWidget_v_event(self.0, a0.p()) != 0 } }
    /// Przesłonięcie `changeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_changeEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QStackedWidget_v_changeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().changeEvent(…)`.
    pub fn base_changeEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QStackedWidget_v_changeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `paintEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_paintEvent(&self, f: impl Fn(QPaintEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QPaintEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QStackedWidget_v_paintEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().paintEvent(…)`.
    pub fn base_paintEvent(&self, a0: impl Ptr<QPaintEvent>) { unsafe { q_QStackedWidget_v_paintEvent(self.0, a0.p()); } }
    /// Przesłonięcie `sizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_sizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QStackedWidget_v_sizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().sizeHint(…)`.
    pub fn base_sizeHint(&self) -> QSize { QSize(unsafe { q_QStackedWidget_v_sizeHint(self.0) }) }
    /// Przesłonięcie `hideEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_hideEvent(&self, f: impl Fn(QHideEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QHideEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QStackedWidget_v_hideEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().hideEvent(…)`.
    pub fn base_hideEvent(&self, a0: impl Ptr<QHideEvent>) { unsafe { q_QStackedWidget_v_hideEvent(self.0, a0.p()); } }
    /// Przesłonięcie `showEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_showEvent(&self, f: impl Fn(QShowEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QShowEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QStackedWidget_v_showEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().showEvent(…)`.
    pub fn base_showEvent(&self, a0: impl Ptr<QShowEvent>) { unsafe { q_QStackedWidget_v_showEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dropEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dropEvent(&self, f: impl Fn(QDropEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDropEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QStackedWidget_v_dropEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dropEvent(…)`.
    pub fn base_dropEvent(&self, a0: impl Ptr<QDropEvent>) { unsafe { q_QStackedWidget_v_dropEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragLeaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragLeaveEvent(&self, f: impl Fn(QDragLeaveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragLeaveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QStackedWidget_v_dragLeaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragLeaveEvent(…)`.
    pub fn base_dragLeaveEvent(&self, a0: impl Ptr<QDragLeaveEvent>) { unsafe { q_QStackedWidget_v_dragLeaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragMoveEvent(&self, f: impl Fn(QDragMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QStackedWidget_v_dragMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragMoveEvent(…)`.
    pub fn base_dragMoveEvent(&self, a0: impl Ptr<QDragMoveEvent>) { unsafe { q_QStackedWidget_v_dragMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragEnterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragEnterEvent(&self, f: impl Fn(QDragEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QStackedWidget_v_dragEnterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragEnterEvent(…)`.
    pub fn base_dragEnterEvent(&self, a0: impl Ptr<QDragEnterEvent>) { unsafe { q_QStackedWidget_v_dragEnterEvent(self.0, a0.p()); } }
    /// Przesłonięcie `contextMenuEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_contextMenuEvent(&self, f: impl Fn(QContextMenuEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QContextMenuEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QStackedWidget_v_contextMenuEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().contextMenuEvent(…)`.
    pub fn base_contextMenuEvent(&self, a0: impl Ptr<QContextMenuEvent>) { unsafe { q_QStackedWidget_v_contextMenuEvent(self.0, a0.p()); } }
    /// Przesłonięcie `closeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_closeEvent(&self, f: impl Fn(QCloseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QCloseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QStackedWidget_v_closeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().closeEvent(…)`.
    pub fn base_closeEvent(&self, a0: impl Ptr<QCloseEvent>) { unsafe { q_QStackedWidget_v_closeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `resizeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_resizeEvent(&self, f: impl Fn(QResizeEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QResizeEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QStackedWidget_v_resizeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().resizeEvent(…)`.
    pub fn base_resizeEvent(&self, a0: impl Ptr<QResizeEvent>) { unsafe { q_QStackedWidget_v_resizeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `moveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_moveEvent(&self, f: impl Fn(QMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QStackedWidget_v_moveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().moveEvent(…)`.
    pub fn base_moveEvent(&self, a0: impl Ptr<QMoveEvent>) { unsafe { q_QStackedWidget_v_moveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `leaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_leaveEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QStackedWidget_v_leaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().leaveEvent(…)`.
    pub fn base_leaveEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QStackedWidget_v_leaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `enterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_enterEvent(&self, f: impl Fn(QEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QStackedWidget_v_enterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().enterEvent(…)`.
    pub fn base_enterEvent(&self, a0: impl Ptr<QEnterEvent>) { unsafe { q_QStackedWidget_v_enterEvent(self.0, a0.p()); } }
    /// Przesłonięcie `keyPressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_keyPressEvent(&self, f: impl Fn(QKeyEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QKeyEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QStackedWidget_v_keyPressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().keyPressEvent(…)`.
    pub fn base_keyPressEvent(&self, a0: impl Ptr<QKeyEvent>) { unsafe { q_QStackedWidget_v_keyPressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `wheelEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_wheelEvent(&self, f: impl Fn(QWheelEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QWheelEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QStackedWidget_v_wheelEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().wheelEvent(…)`.
    pub fn base_wheelEvent(&self, a0: impl Ptr<QWheelEvent>) { unsafe { q_QStackedWidget_v_wheelEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseMoveEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QStackedWidget_v_mouseMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseMoveEvent(…)`.
    pub fn base_mouseMoveEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QStackedWidget_v_mouseMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseDoubleClickEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseDoubleClickEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QStackedWidget_v_mouseDoubleClickEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseDoubleClickEvent(…)`.
    pub fn base_mouseDoubleClickEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QStackedWidget_v_mouseDoubleClickEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseReleaseEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseReleaseEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QStackedWidget_v_mouseReleaseEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseReleaseEvent(…)`.
    pub fn base_mouseReleaseEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QStackedWidget_v_mouseReleaseEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mousePressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mousePressEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QStackedWidget_v_mousePressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mousePressEvent(…)`.
    pub fn base_mousePressEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QStackedWidget_v_mousePressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `minimumSizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_minimumSizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QStackedWidget_v_minimumSizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().minimumSizeHint(…)`.
    pub fn base_minimumSizeHint(&self) -> QSize { QSize(unsafe { q_QStackedWidget_v_minimumSizeHint(self.0) }) }
    /// Przesłonięcie `eventFilter` (jak metoda w podklasie w Pythonie).
    pub fn set_eventFilter(&self, f: impl Fn(QObject, QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QObject(a[0] as P), QEvent(a[1] as P)); r as u64 }); unsafe { q_QStackedWidget_v_eventFilter_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().eventFilter(…)`.
    pub fn base_eventFilter(&self, a0: impl Ptr<QObject>, a1: impl Ptr<QEvent>) -> bool { unsafe { q_QStackedWidget_v_eventFilter(self.0, a0.p(), a1.p()) != 0 } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QStyledItemDelegate(pub P);
impl Ptr<QStyledItemDelegate> for QStyledItemDelegate { fn p(&self) -> P { self.0 } }
impl Ptr<QStyledItemDelegate> for &QStyledItemDelegate { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractItemDelegate> for QStyledItemDelegate { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractItemDelegate> for &QStyledItemDelegate { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QStyledItemDelegate { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QStyledItemDelegate { fn p(&self) -> P { self.0 } }
impl Default for QStyledItemDelegate { fn default() -> Self { QStyledItemDelegate(null_mut()) } }

impl std::ops::Deref for QStyledItemDelegate { type Target = QAbstractItemDelegate; fn deref(&self) -> &QAbstractItemDelegate { unsafe { &*(self as *const QStyledItemDelegate as *const QAbstractItemDelegate) } } }

impl QStyledItemDelegate {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QStyledItemDelegate { QStyledItemDelegate(null_mut()) }
    pub fn new() -> QStyledItemDelegate { QStyledItemDelegate(unsafe { q_QStyledItemDelegate_new() }) }
    pub fn new_Object(a0: impl Ptr<QObject>) -> QStyledItemDelegate { QStyledItemDelegate(unsafe { q_QStyledItemDelegate_new_Object(a0.p()) }) }
    pub fn sizeHint(&self, a0: impl Ptr<QStyleOptionViewItem>, a1: &QModelIndex) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QStyledItemDelegate_sizeHint(self.0, a0.p(), a1.0) }) }
    /// Przesłonięcie `eventFilter` (jak metoda w podklasie w Pythonie).
    pub fn set_eventFilter(&self, f: impl Fn(QObject, QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QObject(a[0] as P), QEvent(a[1] as P)); r as u64 }); unsafe { q_QStyledItemDelegate_v_eventFilter_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().eventFilter(…)`.
    pub fn base_eventFilter(&self, a0: impl Ptr<QObject>, a1: impl Ptr<QEvent>) -> bool { unsafe { q_QStyledItemDelegate_v_eventFilter(self.0, a0.p(), a1.p()) != 0 } }
    /// Przesłonięcie `initStyleOption` (jak metoda w podklasie w Pythonie).
    pub fn set_initStyleOption(&self, f: impl Fn(QStyleOptionViewItem, QModelIndex) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QStyleOptionViewItem(a[0] as P), QModelIndex(a[1] as P).lend()); { let _ = r; 0 } }); unsafe { q_QStyledItemDelegate_v_initStyleOption_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().initStyleOption(…)`.
    pub fn base_initStyleOption(&self, a0: impl Ptr<QStyleOptionViewItem>, a1: &QModelIndex) { unsafe { q_QStyledItemDelegate_v_initStyleOption(self.0, a0.p(), a1.0); } }
    /// Przesłonięcie `sizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_sizeHint(&self, f: impl Fn(QStyleOptionViewItem, QModelIndex) -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QStyleOptionViewItem(a[0] as P), QModelIndex(a[1] as P).lend()); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QStyledItemDelegate_v_sizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().sizeHint(…)`.
    pub fn base_sizeHint(&self, a0: impl Ptr<QStyleOptionViewItem>, a1: &QModelIndex) -> QSize { QSize(unsafe { q_QStyledItemDelegate_v_sizeHint(self.0, a0.p(), a1.0) }) }
    /// Przesłonięcie `paint` (jak metoda w podklasie w Pythonie).
    pub fn set_paint(&self, f: impl Fn(QPainter, QStyleOptionViewItem, QModelIndex) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QPainter(a[0] as P), QStyleOptionViewItem(a[1] as P), QModelIndex(a[2] as P).lend()); { let _ = r; 0 } }); unsafe { q_QStyledItemDelegate_v_paint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().paint(…)`.
    pub fn base_paint(&self, a0: impl Ptr<QPainter>, a1: impl Ptr<QStyleOptionViewItem>, a2: &QModelIndex) { unsafe { q_QStyledItemDelegate_v_paint(self.0, a0.p(), a1.p(), a2.0); } }
    /// Przesłonięcie `event` (jak metoda w podklasie w Pythonie).
    pub fn set_event(&self, f: impl Fn(QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); r as u64 }); unsafe { q_QStyledItemDelegate_v_event_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().event(…)`.
    pub fn base_event(&self, a0: impl Ptr<QEvent>) -> bool { unsafe { q_QStyledItemDelegate_v_event(self.0, a0.p()) != 0 } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QStyleOption(pub P);
impl Ptr<QStyleOption> for QStyleOption { fn p(&self) -> P { self.0 } }
impl Ptr<QStyleOption> for &QStyleOption { fn p(&self) -> P { self.0 } }
impl Default for QStyleOption { fn default() -> Self { QStyleOption(null_mut()) } }

impl QStyleOption {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QStyleOption { QStyleOption(null_mut()) }
    pub fn new() -> QStyleOption { QStyleOption(unsafe { q_QStyleOption_new() }) }
    pub fn new_i(a0: i64) -> QStyleOption { QStyleOption(unsafe { q_QStyleOption_new_i(a0) }) }
    pub fn new_StyleOption(a0: impl Ptr<QStyleOption>) -> QStyleOption { QStyleOption(unsafe { q_QStyleOption_new_StyleOption(a0.p()) }) }
    pub fn new_i_i(a0: i64, a1: i64) -> QStyleOption { QStyleOption(unsafe { q_QStyleOption_new_i_i(a0, a1) }) }
    pub fn delete(self) { if !self.0.is_null() { unsafe { q_QStyleOption_delete(self.0) } } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QStyleOptionViewItem(pub P);
impl Ptr<QStyleOptionViewItem> for QStyleOptionViewItem { fn p(&self) -> P { self.0 } }
impl Ptr<QStyleOptionViewItem> for &QStyleOptionViewItem { fn p(&self) -> P { self.0 } }
impl Ptr<QStyleOption> for QStyleOptionViewItem { fn p(&self) -> P { self.0 } }
impl Ptr<QStyleOption> for &QStyleOptionViewItem { fn p(&self) -> P { self.0 } }
impl Default for QStyleOptionViewItem { fn default() -> Self { QStyleOptionViewItem(null_mut()) } }

impl std::ops::Deref for QStyleOptionViewItem { type Target = QStyleOption; fn deref(&self) -> &QStyleOption { unsafe { &*(self as *const QStyleOptionViewItem as *const QStyleOption) } } }

impl QStyleOptionViewItem {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QStyleOptionViewItem { QStyleOptionViewItem(null_mut()) }
    pub fn new() -> QStyleOptionViewItem { QStyleOptionViewItem(unsafe { q_QStyleOptionViewItem_new() }) }
    pub fn new_StyleOptionViewItem(a0: impl Ptr<QStyleOptionViewItem>) -> QStyleOptionViewItem { QStyleOptionViewItem(unsafe { q_QStyleOptionViewItem_new_StyleOptionViewItem(a0.p()) }) }
    pub fn delete(self) { if !self.0.is_null() { unsafe { q_QStyleOptionViewItem_delete(self.0) } } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QSystemTrayIcon(pub P);
impl Ptr<QSystemTrayIcon> for QSystemTrayIcon { fn p(&self) -> P { self.0 } }
impl Ptr<QSystemTrayIcon> for &QSystemTrayIcon { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QSystemTrayIcon { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QSystemTrayIcon { fn p(&self) -> P { self.0 } }
impl Default for QSystemTrayIcon { fn default() -> Self { QSystemTrayIcon(null_mut()) } }

impl std::ops::Deref for QSystemTrayIcon { type Target = QObject; fn deref(&self) -> &QObject { unsafe { &*(self as *const QSystemTrayIcon as *const QObject) } } }

impl QSystemTrayIcon {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QSystemTrayIcon { QSystemTrayIcon(null_mut()) }
    pub fn new() -> QSystemTrayIcon { QSystemTrayIcon(unsafe { q_QSystemTrayIcon_new() }) }
    pub fn show(&self) { if !alive(self.0) { return (); } unsafe { q_QSystemTrayIcon_show(self.0); } }
    pub fn hide(&self) { if !alive(self.0) { return (); } unsafe { q_QSystemTrayIcon_hide(self.0); } }
    pub fn isVisible(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QSystemTrayIcon_isVisible(self.0) != 0 } }
    pub fn icon(&self) -> QIcon { if !alive(self.0) { return QIcon(null_mut()); } QIcon(unsafe { q_QSystemTrayIcon_icon(self.0) }) }
    pub fn geometry(&self) -> QRect { if !alive(self.0) { return QRect(null_mut()); } QRect(unsafe { q_QSystemTrayIcon_geometry(self.0) }) }
    pub fn new_Object(a0: impl Ptr<QObject>) -> QSystemTrayIcon { QSystemTrayIcon(unsafe { q_QSystemTrayIcon_new_Object(a0.p()) }) }
    pub fn new_Icon(a0: &QIcon) -> QSystemTrayIcon { QSystemTrayIcon(unsafe { q_QSystemTrayIcon_new_Icon(a0.0) }) }
    pub fn setVisible(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QSystemTrayIcon_setVisible(self.0, a0 as i32); } }
    pub fn setToolTip(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QSystemTrayIcon_setToolTip(self.0, a0.as_ptr(), a0.len()); } }
    pub fn setIcon(&self, a0: &QIcon) { if !alive(self.0) { return (); } unsafe { q_QSystemTrayIcon_setIcon(self.0, a0.0); } }
    pub fn new_Icon_Object(a0: &QIcon, a1: impl Ptr<QObject>) -> QSystemTrayIcon { QSystemTrayIcon(unsafe { q_QSystemTrayIcon_new_Icon_Object(a0.0, a1.p()) }) }
    pub fn showMessage(&self, a0: &str, a1: &str) { if !alive(self.0) { return (); } unsafe { q_QSystemTrayIcon_showMessage(self.0, a0.as_ptr(), a0.len(), a1.as_ptr(), a1.len()); } }
    pub fn showMessage_s_s_MessageIcon(&self, a0: &str, a1: &str, a2: i64) { if !alive(self.0) { return (); } unsafe { q_QSystemTrayIcon_showMessage_s_s_MessageIcon(self.0, a0.as_ptr(), a0.len(), a1.as_ptr(), a1.len(), a2); } }
    pub fn showMessage_s_s_Icon(&self, a0: &str, a1: &str, a2: &QIcon) { if !alive(self.0) { return (); } unsafe { q_QSystemTrayIcon_showMessage_s_s_Icon(self.0, a0.as_ptr(), a0.len(), a1.as_ptr(), a1.len(), a2.0); } }
    pub fn showMessage_s_s_MessageIcon_i(&self, a0: &str, a1: &str, a2: i64, a3: i64) { if !alive(self.0) { return (); } unsafe { q_QSystemTrayIcon_showMessage_s_s_MessageIcon_i(self.0, a0.as_ptr(), a0.len(), a1.as_ptr(), a1.len(), a2, a3); } }
    pub fn showMessage_s_s_Icon_i(&self, a0: &str, a1: &str, a2: &QIcon, a3: i64) { if !alive(self.0) { return (); } unsafe { q_QSystemTrayIcon_showMessage_s_s_Icon_i(self.0, a0.as_ptr(), a0.len(), a1.as_ptr(), a1.len(), a2.0, a3); } }
    pub fn on_messageClicked(&self, f: impl Fn() + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f() }); unsafe { q_QSystemTrayIcon_on_messageClicked(self.0, null_mut(), d, c, r) } }
    pub fn on_activated(&self, f: impl Fn(i64) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(a[0] as i64) }); unsafe { q_QSystemTrayIcon_on_activated(self.0, null_mut(), d, c, r) } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QTabBar(pub P);
impl Ptr<QTabBar> for QTabBar { fn p(&self) -> P { self.0 } }
impl Ptr<QTabBar> for &QTabBar { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QTabBar { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QTabBar { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QTabBar { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QTabBar { fn p(&self) -> P { self.0 } }
impl Default for QTabBar { fn default() -> Self { QTabBar(null_mut()) } }

impl std::ops::Deref for QTabBar { type Target = QWidget; fn deref(&self) -> &QWidget { unsafe { &*(self as *const QTabBar as *const QWidget) } } }

impl QTabBar {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QTabBar { QTabBar(null_mut()) }
    pub fn new() -> QTabBar { QTabBar(unsafe { q_QTabBar_new() }) }
    pub fn minimumSizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QTabBar_minimumSizeHint(self.0) }) }
    pub fn sizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QTabBar_sizeHint(self.0) }) }
    pub fn count(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QTabBar_count(self.0) } }
    pub fn currentIndex(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QTabBar_currentIndex(self.0) } }
    pub fn new_Widget(a0: impl Ptr<QWidget>) -> QTabBar { QTabBar(unsafe { q_QTabBar_new_Widget(a0.p()) }) }
    pub fn isTabVisible(&self, a0: i64) -> bool { if !alive(self.0) { return false; } unsafe { q_QTabBar_isTabVisible(self.0, a0) != 0 } }
    pub fn setMovable(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QTabBar_setMovable(self.0, a0 as i32); } }
    pub fn setExpanding(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QTabBar_setExpanding(self.0, a0 as i32); } }
    pub fn setCurrentIndex(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QTabBar_setCurrentIndex(self.0, a0); } }
    pub fn setElideMode(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QTabBar_setElideMode(self.0, a0); } }
    pub fn setIconSize(&self, a0: &QSize) { if !alive(self.0) { return (); } unsafe { q_QTabBar_setIconSize(self.0, a0.0); } }
    pub fn setDrawBase(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QTabBar_setDrawBase(self.0, a0 as i32); } }
    pub fn tabRect(&self, a0: i64) -> QRect { if !alive(self.0) { return QRect(null_mut()); } QRect(unsafe { q_QTabBar_tabRect(self.0, a0) }) }
    pub fn tabAt(&self, a0: &QPoint) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QTabBar_tabAt(self.0, a0.0) } }
    pub fn tabToolTip(&self, a0: i64) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QTabBar_tabToolTip(self.0, a0) }) }
    pub fn tabText(&self, a0: i64) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QTabBar_tabText(self.0, a0) }) }
    pub fn removeTab(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QTabBar_removeTab(self.0, a0); } }
    pub fn addTab(&self, a0: &str) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QTabBar_addTab(self.0, a0.as_ptr(), a0.len()) } }
    pub fn setTabVisible(&self, a0: i64, a1: bool) { if !alive(self.0) { return (); } unsafe { q_QTabBar_setTabVisible(self.0, a0, a1 as i32); } }
    pub fn tabButton(&self, a0: i64, a1: i64) -> QWidget { if !alive(self.0) { return QWidget(null_mut()); } QWidget(unsafe { q_QTabBar_tabButton(self.0, a0, a1) }) }
    pub fn moveTab(&self, a0: i64, a1: i64) { if !alive(self.0) { return (); } unsafe { q_QTabBar_moveTab(self.0, a0, a1); } }
    pub fn setTabToolTip(&self, a0: i64, a1: &str) { if !alive(self.0) { return (); } unsafe { q_QTabBar_setTabToolTip(self.0, a0, a1.as_ptr(), a1.len()); } }
    pub fn setTabIcon(&self, a0: i64, a1: &QIcon) { if !alive(self.0) { return (); } unsafe { q_QTabBar_setTabIcon(self.0, a0, a1.0); } }
    pub fn setTabText(&self, a0: i64, a1: &str) { if !alive(self.0) { return (); } unsafe { q_QTabBar_setTabText(self.0, a0, a1.as_ptr(), a1.len()); } }
    pub fn addTab_Icon_s(&self, a0: &QIcon, a1: &str) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QTabBar_addTab_Icon_s(self.0, a0.0, a1.as_ptr(), a1.len()) } }
    pub fn setTabButton(&self, a0: i64, a1: i64, a2: impl Ptr<QWidget>) { if !alive(self.0) { return (); } unsafe { q_QTabBar_setTabButton(self.0, a0, a1, a2.p()); } }
    pub fn on_tabMoved(&self, f: impl Fn(i64, i64) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(a[0] as i64, a[1] as i64) }); unsafe { q_QTabBar_on_tabMoved(self.0, null_mut(), d, c, r) } }
    pub fn on_currentChanged(&self, f: impl Fn(i64) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(a[0] as i64) }); unsafe { q_QTabBar_on_currentChanged(self.0, null_mut(), d, c, r) } }
    /// Przesłonięcie `minimumTabSizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_minimumTabSizeHint(&self, f: impl Fn(i64) -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(a[0] as i64); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QTabBar_v_minimumTabSizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().minimumTabSizeHint(…)`.
    pub fn base_minimumTabSizeHint(&self, a0: i64) -> QSize { QSize(unsafe { q_QTabBar_v_minimumTabSizeHint(self.0, a0) }) }
    /// Przesłonięcie `wheelEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_wheelEvent(&self, f: impl Fn(QWheelEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QWheelEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTabBar_v_wheelEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().wheelEvent(…)`.
    pub fn base_wheelEvent(&self, a0: impl Ptr<QWheelEvent>) { unsafe { q_QTabBar_v_wheelEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseDoubleClickEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseDoubleClickEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTabBar_v_mouseDoubleClickEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseDoubleClickEvent(…)`.
    pub fn base_mouseDoubleClickEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QTabBar_v_mouseDoubleClickEvent(self.0, a0.p()); } }
    /// Przesłonięcie `hideEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_hideEvent(&self, f: impl Fn(QHideEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QHideEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTabBar_v_hideEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().hideEvent(…)`.
    pub fn base_hideEvent(&self, a0: impl Ptr<QHideEvent>) { unsafe { q_QTabBar_v_hideEvent(self.0, a0.p()); } }
    /// Przesłonięcie `changeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_changeEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTabBar_v_changeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().changeEvent(…)`.
    pub fn base_changeEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QTabBar_v_changeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `keyPressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_keyPressEvent(&self, f: impl Fn(QKeyEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QKeyEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTabBar_v_keyPressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().keyPressEvent(…)`.
    pub fn base_keyPressEvent(&self, a0: impl Ptr<QKeyEvent>) { unsafe { q_QTabBar_v_keyPressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseReleaseEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseReleaseEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTabBar_v_mouseReleaseEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseReleaseEvent(…)`.
    pub fn base_mouseReleaseEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QTabBar_v_mouseReleaseEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseMoveEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTabBar_v_mouseMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseMoveEvent(…)`.
    pub fn base_mouseMoveEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QTabBar_v_mouseMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mousePressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mousePressEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTabBar_v_mousePressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mousePressEvent(…)`.
    pub fn base_mousePressEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QTabBar_v_mousePressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `paintEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_paintEvent(&self, f: impl Fn(QPaintEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QPaintEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTabBar_v_paintEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().paintEvent(…)`.
    pub fn base_paintEvent(&self, a0: impl Ptr<QPaintEvent>) { unsafe { q_QTabBar_v_paintEvent(self.0, a0.p()); } }
    /// Przesłonięcie `showEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_showEvent(&self, f: impl Fn(QShowEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QShowEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTabBar_v_showEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().showEvent(…)`.
    pub fn base_showEvent(&self, a0: impl Ptr<QShowEvent>) { unsafe { q_QTabBar_v_showEvent(self.0, a0.p()); } }
    /// Przesłonięcie `resizeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_resizeEvent(&self, f: impl Fn(QResizeEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QResizeEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTabBar_v_resizeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().resizeEvent(…)`.
    pub fn base_resizeEvent(&self, a0: impl Ptr<QResizeEvent>) { unsafe { q_QTabBar_v_resizeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `event` (jak metoda w podklasie w Pythonie).
    pub fn set_event(&self, f: impl Fn(QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); r as u64 }); unsafe { q_QTabBar_v_event_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().event(…)`.
    pub fn base_event(&self, a0: impl Ptr<QEvent>) -> bool { unsafe { q_QTabBar_v_event(self.0, a0.p()) != 0 } }
    /// Przesłonięcie `tabSizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_tabSizeHint(&self, f: impl Fn(i64) -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(a[0] as i64); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QTabBar_v_tabSizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().tabSizeHint(…)`.
    pub fn base_tabSizeHint(&self, a0: i64) -> QSize { QSize(unsafe { q_QTabBar_v_tabSizeHint(self.0, a0) }) }
    /// Przesłonięcie `minimumSizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_minimumSizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QTabBar_v_minimumSizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().minimumSizeHint(…)`.
    pub fn base_minimumSizeHint(&self) -> QSize { QSize(unsafe { q_QTabBar_v_minimumSizeHint(self.0) }) }
    /// Przesłonięcie `sizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_sizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QTabBar_v_sizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().sizeHint(…)`.
    pub fn base_sizeHint(&self) -> QSize { QSize(unsafe { q_QTabBar_v_sizeHint(self.0) }) }
    /// Przesłonięcie `dropEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dropEvent(&self, f: impl Fn(QDropEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDropEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTabBar_v_dropEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dropEvent(…)`.
    pub fn base_dropEvent(&self, a0: impl Ptr<QDropEvent>) { unsafe { q_QTabBar_v_dropEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragLeaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragLeaveEvent(&self, f: impl Fn(QDragLeaveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragLeaveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTabBar_v_dragLeaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragLeaveEvent(…)`.
    pub fn base_dragLeaveEvent(&self, a0: impl Ptr<QDragLeaveEvent>) { unsafe { q_QTabBar_v_dragLeaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragMoveEvent(&self, f: impl Fn(QDragMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTabBar_v_dragMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragMoveEvent(…)`.
    pub fn base_dragMoveEvent(&self, a0: impl Ptr<QDragMoveEvent>) { unsafe { q_QTabBar_v_dragMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragEnterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragEnterEvent(&self, f: impl Fn(QDragEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTabBar_v_dragEnterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragEnterEvent(…)`.
    pub fn base_dragEnterEvent(&self, a0: impl Ptr<QDragEnterEvent>) { unsafe { q_QTabBar_v_dragEnterEvent(self.0, a0.p()); } }
    /// Przesłonięcie `contextMenuEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_contextMenuEvent(&self, f: impl Fn(QContextMenuEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QContextMenuEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTabBar_v_contextMenuEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().contextMenuEvent(…)`.
    pub fn base_contextMenuEvent(&self, a0: impl Ptr<QContextMenuEvent>) { unsafe { q_QTabBar_v_contextMenuEvent(self.0, a0.p()); } }
    /// Przesłonięcie `closeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_closeEvent(&self, f: impl Fn(QCloseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QCloseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTabBar_v_closeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().closeEvent(…)`.
    pub fn base_closeEvent(&self, a0: impl Ptr<QCloseEvent>) { unsafe { q_QTabBar_v_closeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `moveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_moveEvent(&self, f: impl Fn(QMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTabBar_v_moveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().moveEvent(…)`.
    pub fn base_moveEvent(&self, a0: impl Ptr<QMoveEvent>) { unsafe { q_QTabBar_v_moveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `leaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_leaveEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTabBar_v_leaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().leaveEvent(…)`.
    pub fn base_leaveEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QTabBar_v_leaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `enterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_enterEvent(&self, f: impl Fn(QEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTabBar_v_enterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().enterEvent(…)`.
    pub fn base_enterEvent(&self, a0: impl Ptr<QEnterEvent>) { unsafe { q_QTabBar_v_enterEvent(self.0, a0.p()); } }
    /// Przesłonięcie `eventFilter` (jak metoda w podklasie w Pythonie).
    pub fn set_eventFilter(&self, f: impl Fn(QObject, QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QObject(a[0] as P), QEvent(a[1] as P)); r as u64 }); unsafe { q_QTabBar_v_eventFilter_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().eventFilter(…)`.
    pub fn base_eventFilter(&self, a0: impl Ptr<QObject>, a1: impl Ptr<QEvent>) -> bool { unsafe { q_QTabBar_v_eventFilter(self.0, a0.p(), a1.p()) != 0 } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QToolButton(pub P);
impl Ptr<QToolButton> for QToolButton { fn p(&self) -> P { self.0 } }
impl Ptr<QToolButton> for &QToolButton { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractButton> for QToolButton { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractButton> for &QToolButton { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QToolButton { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QToolButton { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QToolButton { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QToolButton { fn p(&self) -> P { self.0 } }
impl Default for QToolButton { fn default() -> Self { QToolButton(null_mut()) } }

impl std::ops::Deref for QToolButton { type Target = QAbstractButton; fn deref(&self) -> &QAbstractButton { unsafe { &*(self as *const QToolButton as *const QAbstractButton) } } }

impl QToolButton {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QToolButton { QToolButton(null_mut()) }
    pub fn new() -> QToolButton { QToolButton(unsafe { q_QToolButton_new() }) }
    pub fn menu(&self) -> QMenu { if !alive(self.0) { return QMenu(null_mut()); } QMenu(unsafe { q_QToolButton_menu(self.0) }) }
    pub fn minimumSizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QToolButton_minimumSizeHint(self.0) }) }
    pub fn sizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QToolButton_sizeHint(self.0) }) }
    pub fn new_Widget(a0: impl Ptr<QWidget>) -> QToolButton { QToolButton(unsafe { q_QToolButton_new_Widget(a0.p()) }) }
    pub fn setToolButtonStyle(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QToolButton_setToolButtonStyle(self.0, a0); } }
    pub fn setPopupMode(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QToolButton_setPopupMode(self.0, a0); } }
    pub fn setMenu(&self, a0: impl Ptr<QMenu>) { if !alive(self.0) { return (); } unsafe { q_QToolButton_setMenu(self.0, a0.p()); } }
    pub fn on_triggered(&self, f: impl Fn(QAction) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(QAction(a[0] as P)) }); unsafe { q_QToolButton_on_triggered(self.0, null_mut(), d, c, r) } }
    /// Przesłonięcie `mouseReleaseEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseReleaseEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QToolButton_v_mouseReleaseEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseReleaseEvent(…)`.
    pub fn base_mouseReleaseEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QToolButton_v_mouseReleaseEvent(self.0, a0.p()); } }
    /// Przesłonięcie `changeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_changeEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QToolButton_v_changeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().changeEvent(…)`.
    pub fn base_changeEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QToolButton_v_changeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `leaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_leaveEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QToolButton_v_leaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().leaveEvent(…)`.
    pub fn base_leaveEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QToolButton_v_leaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `enterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_enterEvent(&self, f: impl Fn(QEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QToolButton_v_enterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().enterEvent(…)`.
    pub fn base_enterEvent(&self, a0: impl Ptr<QEnterEvent>) { unsafe { q_QToolButton_v_enterEvent(self.0, a0.p()); } }
    /// Przesłonięcie `paintEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_paintEvent(&self, f: impl Fn(QPaintEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QPaintEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QToolButton_v_paintEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().paintEvent(…)`.
    pub fn base_paintEvent(&self, a0: impl Ptr<QPaintEvent>) { unsafe { q_QToolButton_v_paintEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mousePressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mousePressEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QToolButton_v_mousePressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mousePressEvent(…)`.
    pub fn base_mousePressEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QToolButton_v_mousePressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `event` (jak metoda w podklasie w Pythonie).
    pub fn set_event(&self, f: impl Fn(QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); r as u64 }); unsafe { q_QToolButton_v_event_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().event(…)`.
    pub fn base_event(&self, a0: impl Ptr<QEvent>) -> bool { unsafe { q_QToolButton_v_event(self.0, a0.p()) != 0 } }
    /// Przesłonięcie `minimumSizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_minimumSizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QToolButton_v_minimumSizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().minimumSizeHint(…)`.
    pub fn base_minimumSizeHint(&self) -> QSize { QSize(unsafe { q_QToolButton_v_minimumSizeHint(self.0) }) }
    /// Przesłonięcie `sizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_sizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QToolButton_v_sizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().sizeHint(…)`.
    pub fn base_sizeHint(&self) -> QSize { QSize(unsafe { q_QToolButton_v_sizeHint(self.0) }) }
    /// Przesłonięcie `mouseMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseMoveEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QToolButton_v_mouseMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseMoveEvent(…)`.
    pub fn base_mouseMoveEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QToolButton_v_mouseMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `keyPressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_keyPressEvent(&self, f: impl Fn(QKeyEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QKeyEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QToolButton_v_keyPressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().keyPressEvent(…)`.
    pub fn base_keyPressEvent(&self, a0: impl Ptr<QKeyEvent>) { unsafe { q_QToolButton_v_keyPressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `hideEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_hideEvent(&self, f: impl Fn(QHideEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QHideEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QToolButton_v_hideEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().hideEvent(…)`.
    pub fn base_hideEvent(&self, a0: impl Ptr<QHideEvent>) { unsafe { q_QToolButton_v_hideEvent(self.0, a0.p()); } }
    /// Przesłonięcie `showEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_showEvent(&self, f: impl Fn(QShowEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QShowEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QToolButton_v_showEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().showEvent(…)`.
    pub fn base_showEvent(&self, a0: impl Ptr<QShowEvent>) { unsafe { q_QToolButton_v_showEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dropEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dropEvent(&self, f: impl Fn(QDropEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDropEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QToolButton_v_dropEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dropEvent(…)`.
    pub fn base_dropEvent(&self, a0: impl Ptr<QDropEvent>) { unsafe { q_QToolButton_v_dropEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragLeaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragLeaveEvent(&self, f: impl Fn(QDragLeaveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragLeaveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QToolButton_v_dragLeaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragLeaveEvent(…)`.
    pub fn base_dragLeaveEvent(&self, a0: impl Ptr<QDragLeaveEvent>) { unsafe { q_QToolButton_v_dragLeaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragMoveEvent(&self, f: impl Fn(QDragMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QToolButton_v_dragMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragMoveEvent(…)`.
    pub fn base_dragMoveEvent(&self, a0: impl Ptr<QDragMoveEvent>) { unsafe { q_QToolButton_v_dragMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragEnterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragEnterEvent(&self, f: impl Fn(QDragEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QToolButton_v_dragEnterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragEnterEvent(…)`.
    pub fn base_dragEnterEvent(&self, a0: impl Ptr<QDragEnterEvent>) { unsafe { q_QToolButton_v_dragEnterEvent(self.0, a0.p()); } }
    /// Przesłonięcie `contextMenuEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_contextMenuEvent(&self, f: impl Fn(QContextMenuEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QContextMenuEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QToolButton_v_contextMenuEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().contextMenuEvent(…)`.
    pub fn base_contextMenuEvent(&self, a0: impl Ptr<QContextMenuEvent>) { unsafe { q_QToolButton_v_contextMenuEvent(self.0, a0.p()); } }
    /// Przesłonięcie `closeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_closeEvent(&self, f: impl Fn(QCloseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QCloseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QToolButton_v_closeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().closeEvent(…)`.
    pub fn base_closeEvent(&self, a0: impl Ptr<QCloseEvent>) { unsafe { q_QToolButton_v_closeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `resizeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_resizeEvent(&self, f: impl Fn(QResizeEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QResizeEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QToolButton_v_resizeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().resizeEvent(…)`.
    pub fn base_resizeEvent(&self, a0: impl Ptr<QResizeEvent>) { unsafe { q_QToolButton_v_resizeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `moveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_moveEvent(&self, f: impl Fn(QMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QToolButton_v_moveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().moveEvent(…)`.
    pub fn base_moveEvent(&self, a0: impl Ptr<QMoveEvent>) { unsafe { q_QToolButton_v_moveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `wheelEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_wheelEvent(&self, f: impl Fn(QWheelEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QWheelEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QToolButton_v_wheelEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().wheelEvent(…)`.
    pub fn base_wheelEvent(&self, a0: impl Ptr<QWheelEvent>) { unsafe { q_QToolButton_v_wheelEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseDoubleClickEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseDoubleClickEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QToolButton_v_mouseDoubleClickEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseDoubleClickEvent(…)`.
    pub fn base_mouseDoubleClickEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QToolButton_v_mouseDoubleClickEvent(self.0, a0.p()); } }
    /// Przesłonięcie `eventFilter` (jak metoda w podklasie w Pythonie).
    pub fn set_eventFilter(&self, f: impl Fn(QObject, QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QObject(a[0] as P), QEvent(a[1] as P)); r as u64 }); unsafe { q_QToolButton_v_eventFilter_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().eventFilter(…)`.
    pub fn base_eventFilter(&self, a0: impl Ptr<QObject>, a1: impl Ptr<QEvent>) -> bool { unsafe { q_QToolButton_v_eventFilter(self.0, a0.p(), a1.p()) != 0 } }
}

pub struct QToolTip(pub P);
impl Clone for QToolTip { fn clone(&self) -> Self { if self.0.is_null() { return QToolTip(null_mut()); } QToolTip(unsafe { q_QToolTip_clone(self.0) }) } }
impl Drop for QToolTip { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QToolTip_drop(self.0) } } } }
impl QToolTip { fn lend(self) -> QToolTip { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QToolTip> for &QToolTip { fn p(&self) -> P { self.0 } }

impl QToolTip {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QToolTip { QToolTip(null_mut()) }
    pub fn text() -> String { take_str(unsafe { q_QToolTip_text() }) }
    pub fn isVisible() -> bool { unsafe { q_QToolTip_isVisible() != 0 } }
    pub fn font() -> QFont { QFont(unsafe { q_QToolTip_font() }) }
    pub fn palette() -> QPalette { QPalette(unsafe { q_QToolTip_palette() }) }
    pub fn new(a0: &QToolTip) -> QToolTip { QToolTip(unsafe { q_QToolTip_new(a0.0) }) }
    pub fn setFont(a0: &QFont) { unsafe { q_QToolTip_setFont(a0.0); } }
    pub fn showText(a0: &QPoint, a1: &str) { unsafe { q_QToolTip_showText(a0.0, a1.as_ptr(), a1.len()); } }
    pub fn showText_Point_s_Widget(a0: &QPoint, a1: &str, a2: impl Ptr<QWidget>) { unsafe { q_QToolTip_showText_Point_s_Widget(a0.0, a1.as_ptr(), a1.len(), a2.p()); } }
    pub fn showText_Point_s_Widget_Rect(a0: &QPoint, a1: &str, a2: impl Ptr<QWidget>, a3: &QRect) { unsafe { q_QToolTip_showText_Point_s_Widget_Rect(a0.0, a1.as_ptr(), a1.len(), a2.p(), a3.0); } }
    pub fn showText_Point_s_Widget_Rect_i(a0: &QPoint, a1: &str, a2: impl Ptr<QWidget>, a3: &QRect, a4: i64) { unsafe { q_QToolTip_showText_Point_s_Widget_Rect_i(a0.0, a1.as_ptr(), a1.len(), a2.p(), a3.0, a4); } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QTreeView(pub P);
impl Ptr<QTreeView> for QTreeView { fn p(&self) -> P { self.0 } }
impl Ptr<QTreeView> for &QTreeView { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractItemView> for QTreeView { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractItemView> for &QTreeView { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractScrollArea> for QTreeView { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractScrollArea> for &QTreeView { fn p(&self) -> P { self.0 } }
impl Ptr<QFrame> for QTreeView { fn p(&self) -> P { self.0 } }
impl Ptr<QFrame> for &QTreeView { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QTreeView { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QTreeView { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QTreeView { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QTreeView { fn p(&self) -> P { self.0 } }
impl Default for QTreeView { fn default() -> Self { QTreeView(null_mut()) } }

impl std::ops::Deref for QTreeView { type Target = QAbstractItemView; fn deref(&self) -> &QAbstractItemView { unsafe { &*(self as *const QTreeView as *const QAbstractItemView) } } }

impl QTreeView {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QTreeView { QTreeView(null_mut()) }
    pub fn new() -> QTreeView { QTreeView(unsafe { q_QTreeView_new() }) }
    pub fn wordWrap(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QTreeView_wordWrap(self.0) != 0 } }
    pub fn selectAll(&self) { if !alive(self.0) { return (); } unsafe { q_QTreeView_selectAll(self.0); } }
    pub fn reset(&self) { if !alive(self.0) { return (); } unsafe { q_QTreeView_reset(self.0); } }
    pub fn header(&self) -> QHeaderView { if !alive(self.0) { return QHeaderView(null_mut()); } QHeaderView(unsafe { q_QTreeView_header(self.0) }) }
    pub fn new_Widget(a0: impl Ptr<QWidget>) -> QTreeView { QTreeView(unsafe { q_QTreeView_new_Widget(a0.p()) }) }
    pub fn setHeaderHidden(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QTreeView_setHeaderHidden(self.0, a0 as i32); } }
    pub fn setWordWrap(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QTreeView_setWordWrap(self.0, a0 as i32); } }
    pub fn setRootIsDecorated(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QTreeView_setRootIsDecorated(self.0, a0 as i32); } }
    pub fn setIndentation(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QTreeView_setIndentation(self.0, a0); } }
    pub fn setHeader(&self, a0: impl Ptr<QHeaderView>) { if !alive(self.0) { return (); } unsafe { q_QTreeView_setHeader(self.0, a0.p()); } }
    pub fn dataChanged(&self, a0: &QModelIndex, a1: &QModelIndex) { if !alive(self.0) { return (); } unsafe { q_QTreeView_dataChanged(self.0, a0.0, a1.0); } }
    pub fn setExpanded(&self, a0: &QModelIndex, a1: bool) { if !alive(self.0) { return (); } unsafe { q_QTreeView_setExpanded(self.0, a0.0, a1 as i32); } }
    pub fn on_collapsed(&self, f: impl Fn(QModelIndex) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(QModelIndex(a[0] as P).lend()) }); unsafe { q_QTreeView_on_collapsed(self.0, null_mut(), d, c, r) } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QTreeWidgetItem(pub P);
impl Ptr<QTreeWidgetItem> for QTreeWidgetItem { fn p(&self) -> P { self.0 } }
impl Ptr<QTreeWidgetItem> for &QTreeWidgetItem { fn p(&self) -> P { self.0 } }
impl Default for QTreeWidgetItem { fn default() -> Self { QTreeWidgetItem(null_mut()) } }

impl QTreeWidgetItem {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QTreeWidgetItem { QTreeWidgetItem(null_mut()) }
    pub fn new() -> QTreeWidgetItem { QTreeWidgetItem(unsafe { q_QTreeWidgetItem_new() }) }
    pub fn isSelected(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QTreeWidgetItem_isSelected(self.0) != 0 } }
    pub fn type_(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QTreeWidgetItem_type(self.0) } }
    pub fn childCount(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QTreeWidgetItem_childCount(self.0) } }
    pub fn parent(&self) -> QTreeWidgetItem { if self.0.is_null() { return QTreeWidgetItem(null_mut()); } QTreeWidgetItem(unsafe { q_QTreeWidgetItem_parent(self.0) }) }
    pub fn flags(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QTreeWidgetItem_flags(self.0) } }
    pub fn new_TreeWidgetItem(a0: impl Ptr<QTreeWidgetItem>) -> QTreeWidgetItem { QTreeWidgetItem(unsafe { q_QTreeWidgetItem_new_TreeWidgetItem(a0.p()) }) }
    pub fn new_TreeWidget(a0: impl Ptr<QTreeWidget>) -> QTreeWidgetItem { QTreeWidgetItem(unsafe { q_QTreeWidgetItem_new_TreeWidget(a0.p()) }) }
    pub fn new_ss(a0: &[&str]) -> QTreeWidgetItem { let a0 = a0.join("\0"); QTreeWidgetItem(unsafe { q_QTreeWidgetItem_new_ss(a0.as_ptr(), a0.len()) }) }
    pub fn new_i(a0: i64) -> QTreeWidgetItem { QTreeWidgetItem(unsafe { q_QTreeWidgetItem_new_i(a0) }) }
    pub fn setExpanded(&self, a0: bool) { if self.0.is_null() { return (); } unsafe { q_QTreeWidgetItem_setExpanded(self.0, a0 as i32); } }
    pub fn setSelected(&self, a0: bool) { if self.0.is_null() { return (); } unsafe { q_QTreeWidgetItem_setSelected(self.0, a0 as i32); } }
    pub fn sizeHint(&self, a0: i64) -> QSize { if self.0.is_null() { return QSize(null_mut()); } QSize(unsafe { q_QTreeWidgetItem_sizeHint(self.0, a0) }) }
    pub fn setFlags(&self, a0: i64) { if self.0.is_null() { return (); } unsafe { q_QTreeWidgetItem_setFlags(self.0, a0); } }
    pub fn addChild(&self, a0: impl Ptr<QTreeWidgetItem>) { if self.0.is_null() { return (); } unsafe { q_QTreeWidgetItem_addChild(self.0, a0.p()); } }
    pub fn checkState(&self, a0: i64) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QTreeWidgetItem_checkState(self.0, a0) } }
    pub fn font(&self, a0: i64) -> QFont { if self.0.is_null() { return QFont(null_mut()); } QFont(unsafe { q_QTreeWidgetItem_font(self.0, a0) }) }
    pub fn icon(&self, a0: i64) -> QIcon { if self.0.is_null() { return QIcon(null_mut()); } QIcon(unsafe { q_QTreeWidgetItem_icon(self.0, a0) }) }
    pub fn text(&self, a0: i64) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QTreeWidgetItem_text(self.0, a0) }) }
    pub fn new_TreeWidgetItem_TreeWidgetItem(a0: impl Ptr<QTreeWidgetItem>, a1: impl Ptr<QTreeWidgetItem>) -> QTreeWidgetItem { QTreeWidgetItem(unsafe { q_QTreeWidgetItem_new_TreeWidgetItem_TreeWidgetItem(a0.p(), a1.p()) }) }
    pub fn new_TreeWidgetItem_ss(a0: impl Ptr<QTreeWidgetItem>, a1: &[&str]) -> QTreeWidgetItem { let a1 = a1.join("\0"); QTreeWidgetItem(unsafe { q_QTreeWidgetItem_new_TreeWidgetItem_ss(a0.p(), a1.as_ptr(), a1.len()) }) }
    pub fn new_TreeWidgetItem_i(a0: impl Ptr<QTreeWidgetItem>, a1: i64) -> QTreeWidgetItem { QTreeWidgetItem(unsafe { q_QTreeWidgetItem_new_TreeWidgetItem_i(a0.p(), a1) }) }
    pub fn new_TreeWidget_TreeWidgetItem(a0: impl Ptr<QTreeWidget>, a1: impl Ptr<QTreeWidgetItem>) -> QTreeWidgetItem { QTreeWidgetItem(unsafe { q_QTreeWidgetItem_new_TreeWidget_TreeWidgetItem(a0.p(), a1.p()) }) }
    pub fn new_TreeWidget_ss(a0: impl Ptr<QTreeWidget>, a1: &[&str]) -> QTreeWidgetItem { let a1 = a1.join("\0"); QTreeWidgetItem(unsafe { q_QTreeWidgetItem_new_TreeWidget_ss(a0.p(), a1.as_ptr(), a1.len()) }) }
    pub fn new_TreeWidget_i(a0: impl Ptr<QTreeWidget>, a1: i64) -> QTreeWidgetItem { QTreeWidgetItem(unsafe { q_QTreeWidgetItem_new_TreeWidget_i(a0.p(), a1) }) }
    pub fn new_ss_i(a0: &[&str], a1: i64) -> QTreeWidgetItem { let a0 = a0.join("\0"); QTreeWidgetItem(unsafe { q_QTreeWidgetItem_new_ss_i(a0.as_ptr(), a0.len(), a1) }) }
    pub fn setForeground(&self, a0: i64, a1: &QBrush) { if self.0.is_null() { return (); } unsafe { q_QTreeWidgetItem_setForeground(self.0, a0, a1.0); } }
    pub fn setSizeHint(&self, a0: i64, a1: &QSize) { if self.0.is_null() { return (); } unsafe { q_QTreeWidgetItem_setSizeHint(self.0, a0, a1.0); } }
    pub fn setFont(&self, a0: i64, a1: &QFont) { if self.0.is_null() { return (); } unsafe { q_QTreeWidgetItem_setFont(self.0, a0, a1.0); } }
    pub fn setToolTip(&self, a0: i64, a1: &str) { if self.0.is_null() { return (); } unsafe { q_QTreeWidgetItem_setToolTip(self.0, a0, a1.as_ptr(), a1.len()); } }
    pub fn setIcon(&self, a0: i64, a1: &QIcon) { if self.0.is_null() { return (); } unsafe { q_QTreeWidgetItem_setIcon(self.0, a0, a1.0); } }
    pub fn setText(&self, a0: i64, a1: &str) { if self.0.is_null() { return (); } unsafe { q_QTreeWidgetItem_setText(self.0, a0, a1.as_ptr(), a1.len()); } }
    pub fn data(&self, a0: i64, a1: i64) -> Json { if self.0.is_null() { return Json::Null; } parse_json(&take_str(unsafe { q_QTreeWidgetItem_data(self.0, a0, a1) })) }
    pub fn setCheckState(&self, a0: i64, a1: i64) { if self.0.is_null() { return (); } unsafe { q_QTreeWidgetItem_setCheckState(self.0, a0, a1); } }
    pub fn setTextAlignment(&self, a0: i64, a1: i64) { if self.0.is_null() { return (); } unsafe { q_QTreeWidgetItem_setTextAlignment(self.0, a0, a1); } }
    pub fn setTextAlignment_i_i(&self, a0: i64, a1: i64) { if self.0.is_null() { return (); } unsafe { q_QTreeWidgetItem_setTextAlignment_i_i(self.0, a0, a1); } }
    pub fn new_TreeWidgetItem_TreeWidgetItem_i(a0: impl Ptr<QTreeWidgetItem>, a1: impl Ptr<QTreeWidgetItem>, a2: i64) -> QTreeWidgetItem { QTreeWidgetItem(unsafe { q_QTreeWidgetItem_new_TreeWidgetItem_TreeWidgetItem_i(a0.p(), a1.p(), a2) }) }
    pub fn new_TreeWidgetItem_ss_i(a0: impl Ptr<QTreeWidgetItem>, a1: &[&str], a2: i64) -> QTreeWidgetItem { let a1 = a1.join("\0"); QTreeWidgetItem(unsafe { q_QTreeWidgetItem_new_TreeWidgetItem_ss_i(a0.p(), a1.as_ptr(), a1.len(), a2) }) }
    pub fn new_TreeWidget_TreeWidgetItem_i(a0: impl Ptr<QTreeWidget>, a1: impl Ptr<QTreeWidgetItem>, a2: i64) -> QTreeWidgetItem { QTreeWidgetItem(unsafe { q_QTreeWidgetItem_new_TreeWidget_TreeWidgetItem_i(a0.p(), a1.p(), a2) }) }
    pub fn new_TreeWidget_ss_i(a0: impl Ptr<QTreeWidget>, a1: &[&str], a2: i64) -> QTreeWidgetItem { let a1 = a1.join("\0"); QTreeWidgetItem(unsafe { q_QTreeWidgetItem_new_TreeWidget_ss_i(a0.p(), a1.as_ptr(), a1.len(), a2) }) }
    pub fn setData(&self, a0: i64, a1: i64, a2: &Json) { if self.0.is_null() { return (); } let a2 = a2.to_string(); unsafe { q_QTreeWidgetItem_setData(self.0, a0, a1, a2.as_ptr(), a2.len()); } }
    pub fn delete(self) { if !self.0.is_null() { unsafe { q_QTreeWidgetItem_delete(self.0) } } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QTreeWidget(pub P);
impl Ptr<QTreeWidget> for QTreeWidget { fn p(&self) -> P { self.0 } }
impl Ptr<QTreeWidget> for &QTreeWidget { fn p(&self) -> P { self.0 } }
impl Ptr<QTreeView> for QTreeWidget { fn p(&self) -> P { self.0 } }
impl Ptr<QTreeView> for &QTreeWidget { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractItemView> for QTreeWidget { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractItemView> for &QTreeWidget { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractScrollArea> for QTreeWidget { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractScrollArea> for &QTreeWidget { fn p(&self) -> P { self.0 } }
impl Ptr<QFrame> for QTreeWidget { fn p(&self) -> P { self.0 } }
impl Ptr<QFrame> for &QTreeWidget { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QTreeWidget { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QTreeWidget { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QTreeWidget { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QTreeWidget { fn p(&self) -> P { self.0 } }
impl Default for QTreeWidget { fn default() -> Self { QTreeWidget(null_mut()) } }

impl std::ops::Deref for QTreeWidget { type Target = QTreeView; fn deref(&self) -> &QTreeView { unsafe { &*(self as *const QTreeWidget as *const QTreeView) } } }

impl QTreeWidget {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QTreeWidget { QTreeWidget(null_mut()) }
    pub fn new() -> QTreeWidget { QTreeWidget(unsafe { q_QTreeWidget_new() }) }
    pub fn invisibleRootItem(&self) -> QTreeWidgetItem { if !alive(self.0) { return QTreeWidgetItem(null_mut()); } QTreeWidgetItem(unsafe { q_QTreeWidget_invisibleRootItem(self.0) }) }
    pub fn clear(&self) { if !alive(self.0) { return (); } unsafe { q_QTreeWidget_clear(self.0); } }
    pub fn currentItem(&self) -> QTreeWidgetItem { if !alive(self.0) { return QTreeWidgetItem(null_mut()); } QTreeWidgetItem(unsafe { q_QTreeWidget_currentItem(self.0) }) }
    pub fn new_Widget(a0: impl Ptr<QWidget>) -> QTreeWidget { QTreeWidget(unsafe { q_QTreeWidget_new_Widget(a0.p()) }) }
    pub fn itemAt(&self, a0: &QPoint) -> QTreeWidgetItem { if !alive(self.0) { return QTreeWidgetItem(null_mut()); } QTreeWidgetItem(unsafe { q_QTreeWidget_itemAt(self.0, a0.0) }) }
    pub fn setCurrentItem(&self, a0: impl Ptr<QTreeWidgetItem>) { if !alive(self.0) { return (); } unsafe { q_QTreeWidget_setCurrentItem(self.0, a0.p()); } }
    pub fn setHeaderLabels(&self, a0: &[&str]) { if !alive(self.0) { return (); } let a0 = a0.join("\0"); unsafe { q_QTreeWidget_setHeaderLabels(self.0, a0.as_ptr(), a0.len()); } }
    pub fn indexOfTopLevelItem(&self, a0: impl Ptr<QTreeWidgetItem>) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QTreeWidget_indexOfTopLevelItem(self.0, a0.p()) } }
    pub fn addTopLevelItem(&self, a0: impl Ptr<QTreeWidgetItem>) { if !alive(self.0) { return (); } unsafe { q_QTreeWidget_addTopLevelItem(self.0, a0.p()); } }
    pub fn itemAt_i_i(&self, a0: i64, a1: i64) -> QTreeWidgetItem { if !alive(self.0) { return QTreeWidgetItem(null_mut()); } QTreeWidgetItem(unsafe { q_QTreeWidget_itemAt_i_i(self.0, a0, a1) }) }
    pub fn setCurrentItem_TreeWidgetItem_i(&self, a0: impl Ptr<QTreeWidgetItem>, a1: i64) { if !alive(self.0) { return (); } unsafe { q_QTreeWidget_setCurrentItem_TreeWidgetItem_i(self.0, a0.p(), a1); } }
    pub fn setCurrentItem_TreeWidgetItem_i_SelectionFlag(&self, a0: impl Ptr<QTreeWidgetItem>, a1: i64, a2: i64) { if !alive(self.0) { return (); } unsafe { q_QTreeWidget_setCurrentItem_TreeWidgetItem_i_SelectionFlag(self.0, a0.p(), a1, a2); } }
    pub fn on_currentItemChanged(&self, f: impl Fn(QTreeWidgetItem, QTreeWidgetItem) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(QTreeWidgetItem(a[0] as P), QTreeWidgetItem(a[1] as P)) }); unsafe { q_QTreeWidget_on_currentItemChanged(self.0, null_mut(), d, c, r) } }
    pub fn on_itemCollapsed(&self, f: impl Fn(QTreeWidgetItem) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(QTreeWidgetItem(a[0] as P)) }); unsafe { q_QTreeWidget_on_itemCollapsed(self.0, null_mut(), d, c, r) } }
    pub fn on_itemExpanded(&self, f: impl Fn(QTreeWidgetItem) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(QTreeWidgetItem(a[0] as P)) }); unsafe { q_QTreeWidget_on_itemExpanded(self.0, null_mut(), d, c, r) } }
    pub fn on_itemActivated(&self, f: impl Fn(QTreeWidgetItem, i64) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(QTreeWidgetItem(a[0] as P), a[1] as i64) }); unsafe { q_QTreeWidget_on_itemActivated(self.0, null_mut(), d, c, r) } }
    pub fn on_itemDoubleClicked(&self, f: impl Fn(QTreeWidgetItem, i64) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(QTreeWidgetItem(a[0] as P), a[1] as i64) }); unsafe { q_QTreeWidget_on_itemDoubleClicked(self.0, null_mut(), d, c, r) } }
    pub fn on_itemClicked(&self, f: impl Fn(QTreeWidgetItem, i64) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(QTreeWidgetItem(a[0] as P), a[1] as i64) }); unsafe { q_QTreeWidget_on_itemClicked(self.0, null_mut(), d, c, r) } }
    /// Przesłonięcie `dropEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dropEvent(&self, f: impl Fn(QDropEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDropEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTreeWidget_v_dropEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dropEvent(…)`.
    pub fn base_dropEvent(&self, a0: impl Ptr<QDropEvent>) { unsafe { q_QTreeWidget_v_dropEvent(self.0, a0.p()); } }
    /// Przesłonięcie `event` (jak metoda w podklasie w Pythonie).
    pub fn set_event(&self, f: impl Fn(QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); r as u64 }); unsafe { q_QTreeWidget_v_event_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().event(…)`.
    pub fn base_event(&self, a0: impl Ptr<QEvent>) -> bool { unsafe { q_QTreeWidget_v_event(self.0, a0.p()) != 0 } }
    /// Przesłonięcie `dragMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragMoveEvent(&self, f: impl Fn(QDragMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTreeWidget_v_dragMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragMoveEvent(…)`.
    pub fn base_dragMoveEvent(&self, a0: impl Ptr<QDragMoveEvent>) { unsafe { q_QTreeWidget_v_dragMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `keyPressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_keyPressEvent(&self, f: impl Fn(QKeyEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QKeyEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTreeWidget_v_keyPressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().keyPressEvent(…)`.
    pub fn base_keyPressEvent(&self, a0: impl Ptr<QKeyEvent>) { unsafe { q_QTreeWidget_v_keyPressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseDoubleClickEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseDoubleClickEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTreeWidget_v_mouseDoubleClickEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseDoubleClickEvent(…)`.
    pub fn base_mouseDoubleClickEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QTreeWidget_v_mouseDoubleClickEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseMoveEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTreeWidget_v_mouseMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseMoveEvent(…)`.
    pub fn base_mouseMoveEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QTreeWidget_v_mouseMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mousePressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mousePressEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTreeWidget_v_mousePressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mousePressEvent(…)`.
    pub fn base_mousePressEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QTreeWidget_v_mousePressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseReleaseEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseReleaseEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTreeWidget_v_mouseReleaseEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseReleaseEvent(…)`.
    pub fn base_mouseReleaseEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QTreeWidget_v_mouseReleaseEvent(self.0, a0.p()); } }
    /// Przesłonięcie `paintEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_paintEvent(&self, f: impl Fn(QPaintEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QPaintEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTreeWidget_v_paintEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().paintEvent(…)`.
    pub fn base_paintEvent(&self, a0: impl Ptr<QPaintEvent>) { unsafe { q_QTreeWidget_v_paintEvent(self.0, a0.p()); } }
    /// Przesłonięcie `changeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_changeEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTreeWidget_v_changeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().changeEvent(…)`.
    pub fn base_changeEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QTreeWidget_v_changeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `eventFilter` (jak metoda w podklasie w Pythonie).
    pub fn set_eventFilter(&self, f: impl Fn(QObject, QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QObject(a[0] as P), QEvent(a[1] as P)); r as u64 }); unsafe { q_QTreeWidget_v_eventFilter_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().eventFilter(…)`.
    pub fn base_eventFilter(&self, a0: impl Ptr<QObject>, a1: impl Ptr<QEvent>) -> bool { unsafe { q_QTreeWidget_v_eventFilter(self.0, a0.p(), a1.p()) != 0 } }
    /// Przesłonięcie `resizeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_resizeEvent(&self, f: impl Fn(QResizeEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QResizeEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTreeWidget_v_resizeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().resizeEvent(…)`.
    pub fn base_resizeEvent(&self, a0: impl Ptr<QResizeEvent>) { unsafe { q_QTreeWidget_v_resizeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragLeaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragLeaveEvent(&self, f: impl Fn(QDragLeaveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragLeaveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTreeWidget_v_dragLeaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragLeaveEvent(…)`.
    pub fn base_dragLeaveEvent(&self, a0: impl Ptr<QDragLeaveEvent>) { unsafe { q_QTreeWidget_v_dragLeaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragEnterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragEnterEvent(&self, f: impl Fn(QDragEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTreeWidget_v_dragEnterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragEnterEvent(…)`.
    pub fn base_dragEnterEvent(&self, a0: impl Ptr<QDragEnterEvent>) { unsafe { q_QTreeWidget_v_dragEnterEvent(self.0, a0.p()); } }
    /// Przesłonięcie `contextMenuEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_contextMenuEvent(&self, f: impl Fn(QContextMenuEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QContextMenuEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTreeWidget_v_contextMenuEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().contextMenuEvent(…)`.
    pub fn base_contextMenuEvent(&self, a0: impl Ptr<QContextMenuEvent>) { unsafe { q_QTreeWidget_v_contextMenuEvent(self.0, a0.p()); } }
    /// Przesłonięcie `wheelEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_wheelEvent(&self, f: impl Fn(QWheelEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QWheelEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTreeWidget_v_wheelEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().wheelEvent(…)`.
    pub fn base_wheelEvent(&self, a0: impl Ptr<QWheelEvent>) { unsafe { q_QTreeWidget_v_wheelEvent(self.0, a0.p()); } }
    /// Przesłonięcie `sizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_sizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QTreeWidget_v_sizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().sizeHint(…)`.
    pub fn base_sizeHint(&self) -> QSize { QSize(unsafe { q_QTreeWidget_v_sizeHint(self.0) }) }
    /// Przesłonięcie `minimumSizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_minimumSizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QTreeWidget_v_minimumSizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().minimumSizeHint(…)`.
    pub fn base_minimumSizeHint(&self) -> QSize { QSize(unsafe { q_QTreeWidget_v_minimumSizeHint(self.0) }) }
    /// Przesłonięcie `hideEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_hideEvent(&self, f: impl Fn(QHideEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QHideEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTreeWidget_v_hideEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().hideEvent(…)`.
    pub fn base_hideEvent(&self, a0: impl Ptr<QHideEvent>) { unsafe { q_QTreeWidget_v_hideEvent(self.0, a0.p()); } }
    /// Przesłonięcie `showEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_showEvent(&self, f: impl Fn(QShowEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QShowEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTreeWidget_v_showEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().showEvent(…)`.
    pub fn base_showEvent(&self, a0: impl Ptr<QShowEvent>) { unsafe { q_QTreeWidget_v_showEvent(self.0, a0.p()); } }
    /// Przesłonięcie `closeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_closeEvent(&self, f: impl Fn(QCloseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QCloseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTreeWidget_v_closeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().closeEvent(…)`.
    pub fn base_closeEvent(&self, a0: impl Ptr<QCloseEvent>) { unsafe { q_QTreeWidget_v_closeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `moveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_moveEvent(&self, f: impl Fn(QMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTreeWidget_v_moveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().moveEvent(…)`.
    pub fn base_moveEvent(&self, a0: impl Ptr<QMoveEvent>) { unsafe { q_QTreeWidget_v_moveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `leaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_leaveEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTreeWidget_v_leaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().leaveEvent(…)`.
    pub fn base_leaveEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QTreeWidget_v_leaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `enterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_enterEvent(&self, f: impl Fn(QEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QTreeWidget_v_enterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().enterEvent(…)`.
    pub fn base_enterEvent(&self, a0: impl Ptr<QEnterEvent>) { unsafe { q_QTreeWidget_v_enterEvent(self.0, a0.p()); } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QWidgetAction(pub P);
impl Ptr<QWidgetAction> for QWidgetAction { fn p(&self) -> P { self.0 } }
impl Ptr<QWidgetAction> for &QWidgetAction { fn p(&self) -> P { self.0 } }
impl Ptr<QAction> for QWidgetAction { fn p(&self) -> P { self.0 } }
impl Ptr<QAction> for &QWidgetAction { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QWidgetAction { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QWidgetAction { fn p(&self) -> P { self.0 } }
impl Default for QWidgetAction { fn default() -> Self { QWidgetAction(null_mut()) } }

impl std::ops::Deref for QWidgetAction { type Target = QAction; fn deref(&self) -> &QAction { unsafe { &*(self as *const QWidgetAction as *const QAction) } } }

impl QWidgetAction {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QWidgetAction { QWidgetAction(null_mut()) }
    pub fn new(a0: impl Ptr<QObject>) -> QWidgetAction { QWidgetAction(unsafe { q_QWidgetAction_new(a0.p()) }) }
    pub fn setDefaultWidget(&self, a0: impl Ptr<QWidget>) { if !alive(self.0) { return (); } unsafe { q_QWidgetAction_setDefaultWidget(self.0, a0.p()); } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QAbstractSocket(pub P);
impl Ptr<QAbstractSocket> for QAbstractSocket { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractSocket> for &QAbstractSocket { fn p(&self) -> P { self.0 } }
impl Ptr<QIODevice> for QAbstractSocket { fn p(&self) -> P { self.0 } }
impl Ptr<QIODevice> for &QAbstractSocket { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QAbstractSocket { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QAbstractSocket { fn p(&self) -> P { self.0 } }
impl Default for QAbstractSocket { fn default() -> Self { QAbstractSocket(null_mut()) } }

impl std::ops::Deref for QAbstractSocket { type Target = QIODevice; fn deref(&self) -> &QIODevice { unsafe { &*(self as *const QAbstractSocket as *const QIODevice) } } }

impl QAbstractSocket {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QAbstractSocket { QAbstractSocket(null_mut()) }
    pub fn waitForBytesWritten(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QAbstractSocket_waitForBytesWritten(self.0) != 0 } }
    pub fn waitForConnected(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QAbstractSocket_waitForConnected(self.0) != 0 } }
    pub fn flush(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QAbstractSocket_flush(self.0) != 0 } }
    pub fn close(&self) { if !alive(self.0) { return (); } unsafe { q_QAbstractSocket_close(self.0); } }
    pub fn error(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QAbstractSocket_error(self.0) } }
    pub fn state(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QAbstractSocket_state(self.0) } }
    pub fn abort(&self) { if !alive(self.0) { return (); } unsafe { q_QAbstractSocket_abort(self.0); } }
    pub fn isValid(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QAbstractSocket_isValid(self.0) != 0 } }
    pub fn waitForBytesWritten_i(&self, a0: i64) -> bool { if !alive(self.0) { return false; } unsafe { q_QAbstractSocket_waitForBytesWritten_i(self.0, a0) != 0 } }
    pub fn waitForConnected_i(&self, a0: i64) -> bool { if !alive(self.0) { return false; } unsafe { q_QAbstractSocket_waitForConnected_i(self.0, a0) != 0 } }
    pub fn new(a0: i64, a1: impl Ptr<QObject>) -> QAbstractSocket { QAbstractSocket(unsafe { q_QAbstractSocket_new(a0, a1.p()) }) }
    pub fn connectToHost(&self, a0: &str, a1: i64) { if !alive(self.0) { return (); } unsafe { q_QAbstractSocket_connectToHost(self.0, a0.as_ptr(), a0.len(), a1); } }
    pub fn connectToHost_s_i_OpenModeFlag(&self, a0: &str, a1: i64, a2: i64) { if !alive(self.0) { return (); } unsafe { q_QAbstractSocket_connectToHost_s_i_OpenModeFlag(self.0, a0.as_ptr(), a0.len(), a1, a2); } }
    pub fn connectToHost_s_i_OpenModeFlag_NetworkLayerProtocol(&self, a0: &str, a1: i64, a2: i64, a3: i64) { if !alive(self.0) { return (); } unsafe { q_QAbstractSocket_connectToHost_s_i_OpenModeFlag_NetworkLayerProtocol(self.0, a0.as_ptr(), a0.len(), a1, a2, a3); } }
    pub fn on_stateChanged(&self, f: impl Fn(i64) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(a[0] as i64) }); unsafe { q_QAbstractSocket_on_stateChanged(self.0, null_mut(), d, c, r) } }
    pub fn on_disconnected(&self, f: impl Fn() + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f() }); unsafe { q_QAbstractSocket_on_disconnected(self.0, null_mut(), d, c, r) } }
    pub fn on_connected(&self, f: impl Fn() + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f() }); unsafe { q_QAbstractSocket_on_connected(self.0, null_mut(), d, c, r) } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QLocalServer(pub P);
impl Ptr<QLocalServer> for QLocalServer { fn p(&self) -> P { self.0 } }
impl Ptr<QLocalServer> for &QLocalServer { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QLocalServer { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QLocalServer { fn p(&self) -> P { self.0 } }
impl Default for QLocalServer { fn default() -> Self { QLocalServer(null_mut()) } }

impl std::ops::Deref for QLocalServer { type Target = QObject; fn deref(&self) -> &QObject { unsafe { &*(self as *const QLocalServer as *const QObject) } } }

impl QLocalServer {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QLocalServer { QLocalServer(null_mut()) }
    pub fn new() -> QLocalServer { QLocalServer(unsafe { q_QLocalServer_new() }) }
    pub fn nextPendingConnection(&self) -> QLocalSocket { if !alive(self.0) { return QLocalSocket(null_mut()); } QLocalSocket(unsafe { q_QLocalServer_nextPendingConnection(self.0) }) }
    pub fn errorString(&self) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QLocalServer_errorString(self.0) }) }
    pub fn close(&self) { if !alive(self.0) { return (); } unsafe { q_QLocalServer_close(self.0); } }
    pub fn new_Object(a0: impl Ptr<QObject>) -> QLocalServer { QLocalServer(unsafe { q_QLocalServer_new_Object(a0.p()) }) }
    pub fn removeServer(a0: &str) -> bool { unsafe { q_QLocalServer_removeServer(a0.as_ptr(), a0.len()) != 0 } }
    pub fn listen(&self, a0: &str) -> bool { if !alive(self.0) { return false; } unsafe { q_QLocalServer_listen(self.0, a0.as_ptr(), a0.len()) != 0 } }
    pub fn on_newConnection(&self, f: impl Fn() + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f() }); unsafe { q_QLocalServer_on_newConnection(self.0, null_mut(), d, c, r) } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QLocalSocket(pub P);
impl Ptr<QLocalSocket> for QLocalSocket { fn p(&self) -> P { self.0 } }
impl Ptr<QLocalSocket> for &QLocalSocket { fn p(&self) -> P { self.0 } }
impl Ptr<QIODevice> for QLocalSocket { fn p(&self) -> P { self.0 } }
impl Ptr<QIODevice> for &QLocalSocket { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QLocalSocket { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QLocalSocket { fn p(&self) -> P { self.0 } }
impl Default for QLocalSocket { fn default() -> Self { QLocalSocket(null_mut()) } }

impl std::ops::Deref for QLocalSocket { type Target = QIODevice; fn deref(&self) -> &QIODevice { unsafe { &*(self as *const QLocalSocket as *const QIODevice) } } }

impl QLocalSocket {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QLocalSocket { QLocalSocket(null_mut()) }
    pub fn new() -> QLocalSocket { QLocalSocket(unsafe { q_QLocalSocket_new() }) }
    pub fn waitForConnected(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QLocalSocket_waitForConnected(self.0) != 0 } }
    pub fn waitForBytesWritten(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QLocalSocket_waitForBytesWritten(self.0) != 0 } }
    pub fn state(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QLocalSocket_state(self.0) } }
    pub fn isValid(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QLocalSocket_isValid(self.0) != 0 } }
    pub fn flush(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QLocalSocket_flush(self.0) != 0 } }
    pub fn error(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QLocalSocket_error(self.0) } }
    pub fn close(&self) { if !alive(self.0) { return (); } unsafe { q_QLocalSocket_close(self.0); } }
    pub fn abort(&self) { if !alive(self.0) { return (); } unsafe { q_QLocalSocket_abort(self.0); } }
    pub fn open(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QLocalSocket_open(self.0) != 0 } }
    pub fn disconnectFromServer(&self) { if !alive(self.0) { return (); } unsafe { q_QLocalSocket_disconnectFromServer(self.0); } }
    pub fn connectToServer(&self) { if !alive(self.0) { return (); } unsafe { q_QLocalSocket_connectToServer(self.0); } }
    pub fn new_Object(a0: impl Ptr<QObject>) -> QLocalSocket { QLocalSocket(unsafe { q_QLocalSocket_new_Object(a0.p()) }) }
    pub fn waitForConnected_i(&self, a0: i64) -> bool { if !alive(self.0) { return false; } unsafe { q_QLocalSocket_waitForConnected_i(self.0, a0) != 0 } }
    pub fn waitForBytesWritten_i(&self, a0: i64) -> bool { if !alive(self.0) { return false; } unsafe { q_QLocalSocket_waitForBytesWritten_i(self.0, a0) != 0 } }
    pub fn open_OpenModeFlag(&self, a0: i64) -> bool { if !alive(self.0) { return false; } unsafe { q_QLocalSocket_open_OpenModeFlag(self.0, a0) != 0 } }
    pub fn connectToServer_s(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QLocalSocket_connectToServer_s(self.0, a0.as_ptr(), a0.len()); } }
    pub fn connectToServer_OpenModeFlag(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QLocalSocket_connectToServer_OpenModeFlag(self.0, a0); } }
    pub fn connectToServer_s_OpenModeFlag(&self, a0: &str, a1: i64) { if !alive(self.0) { return (); } unsafe { q_QLocalSocket_connectToServer_s_OpenModeFlag(self.0, a0.as_ptr(), a0.len(), a1); } }
    pub fn on_stateChanged(&self, f: impl Fn(i64) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(a[0] as i64) }); unsafe { q_QLocalSocket_on_stateChanged(self.0, null_mut(), d, c, r) } }
    pub fn on_disconnected(&self, f: impl Fn() + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f() }); unsafe { q_QLocalSocket_on_disconnected(self.0, null_mut(), d, c, r) } }
    pub fn on_connected(&self, f: impl Fn() + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f() }); unsafe { q_QLocalSocket_on_connected(self.0, null_mut(), d, c, r) } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QNetworkAccessManager(pub P);
impl Ptr<QNetworkAccessManager> for QNetworkAccessManager { fn p(&self) -> P { self.0 } }
impl Ptr<QNetworkAccessManager> for &QNetworkAccessManager { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QNetworkAccessManager { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QNetworkAccessManager { fn p(&self) -> P { self.0 } }
impl Default for QNetworkAccessManager { fn default() -> Self { QNetworkAccessManager(null_mut()) } }

impl std::ops::Deref for QNetworkAccessManager { type Target = QObject; fn deref(&self) -> &QObject { unsafe { &*(self as *const QNetworkAccessManager as *const QObject) } } }

impl QNetworkAccessManager {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QNetworkAccessManager { QNetworkAccessManager(null_mut()) }
    pub fn new() -> QNetworkAccessManager { QNetworkAccessManager(unsafe { q_QNetworkAccessManager_new() }) }
    pub fn setTransferTimeout(&self) { if !alive(self.0) { return (); } unsafe { q_QNetworkAccessManager_setTransferTimeout(self.0); } }
    pub fn new_Object(a0: impl Ptr<QObject>) -> QNetworkAccessManager { QNetworkAccessManager(unsafe { q_QNetworkAccessManager_new_Object(a0.p()) }) }
    pub fn setTransferTimeout_i(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QNetworkAccessManager_setTransferTimeout_i(self.0, a0); } }
    pub fn connectToHost(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QNetworkAccessManager_connectToHost(self.0, a0.as_ptr(), a0.len()); } }
    pub fn get(&self, a0: &QNetworkRequest) -> QNetworkReply { if !alive(self.0) { return QNetworkReply(null_mut()); } QNetworkReply(unsafe { q_QNetworkAccessManager_get(self.0, a0.0) }) }
    pub fn head(&self, a0: &QNetworkRequest) -> QNetworkReply { if !alive(self.0) { return QNetworkReply(null_mut()); } QNetworkReply(unsafe { q_QNetworkAccessManager_head(self.0, a0.0) }) }
    pub fn connectToHost_s_i(&self, a0: &str, a1: i64) { if !alive(self.0) { return (); } unsafe { q_QNetworkAccessManager_connectToHost_s_i(self.0, a0.as_ptr(), a0.len(), a1); } }
    pub fn put(&self, a0: &QNetworkRequest, a1: impl Ptr<QIODevice>) -> QNetworkReply { if !alive(self.0) { return QNetworkReply(null_mut()); } QNetworkReply(unsafe { q_QNetworkAccessManager_put(self.0, a0.0, a1.p()) }) }
    pub fn put_NetworkRequest_y(&self, a0: &QNetworkRequest, a1: &[u8]) -> QNetworkReply { if !alive(self.0) { return QNetworkReply(null_mut()); } QNetworkReply(unsafe { q_QNetworkAccessManager_put_NetworkRequest_y(self.0, a0.0, a1.as_ptr(), a1.len()) }) }
    pub fn post(&self, a0: &QNetworkRequest, a1: impl Ptr<QIODevice>) -> QNetworkReply { if !alive(self.0) { return QNetworkReply(null_mut()); } QNetworkReply(unsafe { q_QNetworkAccessManager_post(self.0, a0.0, a1.p()) }) }
    pub fn post_NetworkRequest_y(&self, a0: &QNetworkRequest, a1: &[u8]) -> QNetworkReply { if !alive(self.0) { return QNetworkReply(null_mut()); } QNetworkReply(unsafe { q_QNetworkAccessManager_post_NetworkRequest_y(self.0, a0.0, a1.as_ptr(), a1.len()) }) }
    pub fn get_NetworkRequest_y(&self, a0: &QNetworkRequest, a1: &[u8]) -> QNetworkReply { if !alive(self.0) { return QNetworkReply(null_mut()); } QNetworkReply(unsafe { q_QNetworkAccessManager_get_NetworkRequest_y(self.0, a0.0, a1.as_ptr(), a1.len()) }) }
    pub fn get_NetworkRequest_IODevice(&self, a0: &QNetworkRequest, a1: impl Ptr<QIODevice>) -> QNetworkReply { if !alive(self.0) { return QNetworkReply(null_mut()); } QNetworkReply(unsafe { q_QNetworkAccessManager_get_NetworkRequest_IODevice(self.0, a0.0, a1.p()) }) }
    pub fn on_finished(&self, f: impl Fn(QNetworkReply) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(QNetworkReply(a[0] as P)) }); unsafe { q_QNetworkAccessManager_on_finished(self.0, null_mut(), d, c, r) } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QNetworkReply(pub P);
impl Ptr<QNetworkReply> for QNetworkReply { fn p(&self) -> P { self.0 } }
impl Ptr<QNetworkReply> for &QNetworkReply { fn p(&self) -> P { self.0 } }
impl Ptr<QIODevice> for QNetworkReply { fn p(&self) -> P { self.0 } }
impl Ptr<QIODevice> for &QNetworkReply { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QNetworkReply { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QNetworkReply { fn p(&self) -> P { self.0 } }
impl Default for QNetworkReply { fn default() -> Self { QNetworkReply(null_mut()) } }

impl std::ops::Deref for QNetworkReply { type Target = QIODevice; fn deref(&self) -> &QIODevice { unsafe { &*(self as *const QNetworkReply as *const QIODevice) } } }

impl QNetworkReply {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QNetworkReply { QNetworkReply(null_mut()) }
    pub fn url(&self) -> QUrl { if !alive(self.0) { return QUrl(null_mut()); } QUrl(unsafe { q_QNetworkReply_url(self.0) }) }
    pub fn error(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QNetworkReply_error(self.0) } }
    pub fn request(&self) -> QNetworkRequest { if !alive(self.0) { return QNetworkRequest(null_mut()); } QNetworkRequest(unsafe { q_QNetworkReply_request(self.0) }) }
    pub fn close(&self) { if !alive(self.0) { return (); } unsafe { q_QNetworkReply_close(self.0); } }
    pub fn abort(&self) { if !alive(self.0) { return (); } unsafe { q_QNetworkReply_abort(self.0); } }
    pub fn attribute(&self, a0: i64) -> Json { if !alive(self.0) { return Json::Null; } parse_json(&take_str(unsafe { q_QNetworkReply_attribute(self.0, a0) })) }
    pub fn header(&self, a0: i64) -> Json { if !alive(self.0) { return Json::Null; } parse_json(&take_str(unsafe { q_QNetworkReply_header(self.0, a0) })) }
    pub fn on_finished(&self, f: impl Fn() + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f() }); unsafe { q_QNetworkReply_on_finished(self.0, null_mut(), d, c, r) } }
    pub fn on_metaDataChanged(&self, f: impl Fn() + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f() }); unsafe { q_QNetworkReply_on_metaDataChanged(self.0, null_mut(), d, c, r) } }
}

pub struct QNetworkRequest(pub P);
impl Clone for QNetworkRequest { fn clone(&self) -> Self { if self.0.is_null() { return QNetworkRequest(null_mut()); } QNetworkRequest(unsafe { q_QNetworkRequest_clone(self.0) }) } }
impl Drop for QNetworkRequest { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QNetworkRequest_drop(self.0) } } } }
impl QNetworkRequest { fn lend(self) -> QNetworkRequest { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QNetworkRequest> for &QNetworkRequest { fn p(&self) -> P { self.0 } }

impl QNetworkRequest {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QNetworkRequest { QNetworkRequest(null_mut()) }
    pub fn new() -> QNetworkRequest { QNetworkRequest(unsafe { q_QNetworkRequest_new() }) }
    pub fn setTransferTimeout(&self) { if self.0.is_null() { return (); } unsafe { q_QNetworkRequest_setTransferTimeout(self.0); } }
    pub fn url(&self) -> QUrl { if self.0.is_null() { return QUrl(null_mut()); } QUrl(unsafe { q_QNetworkRequest_url(self.0) }) }
    pub fn new_Url(a0: &QUrl) -> QNetworkRequest { QNetworkRequest(unsafe { q_QNetworkRequest_new_Url(a0.0) }) }
    pub fn new_NetworkRequest(a0: &QNetworkRequest) -> QNetworkRequest { QNetworkRequest(unsafe { q_QNetworkRequest_new_NetworkRequest(a0.0) }) }
    pub fn setTransferTimeout_i(&self, a0: i64) { if self.0.is_null() { return (); } unsafe { q_QNetworkRequest_setTransferTimeout_i(self.0, a0); } }
    pub fn swap(&self, a0: &QNetworkRequest) { if self.0.is_null() { return (); } unsafe { q_QNetworkRequest_swap(self.0, a0.0); } }
    pub fn attribute(&self, a0: i64) -> Json { if self.0.is_null() { return Json::Null; } parse_json(&take_str(unsafe { q_QNetworkRequest_attribute(self.0, a0) })) }
    pub fn header(&self, a0: i64) -> Json { if self.0.is_null() { return Json::Null; } parse_json(&take_str(unsafe { q_QNetworkRequest_header(self.0, a0) })) }
    pub fn setUrl(&self, a0: &QUrl) { if self.0.is_null() { return (); } unsafe { q_QNetworkRequest_setUrl(self.0, a0.0); } }
    pub fn setAttribute(&self, a0: i64, a1: &Json) { if self.0.is_null() { return (); } let a1 = a1.to_string(); unsafe { q_QNetworkRequest_setAttribute(self.0, a0, a1.as_ptr(), a1.len()); } }
    pub fn attribute_Attribute_v(&self, a0: i64, a1: &Json) -> Json { if self.0.is_null() { return Json::Null; } let a1 = a1.to_string(); parse_json(&take_str(unsafe { q_QNetworkRequest_attribute_Attribute_v(self.0, a0, a1.as_ptr(), a1.len()) })) }
    pub fn setRawHeader(&self, a0: &[u8], a1: &[u8]) { if self.0.is_null() { return (); } unsafe { q_QNetworkRequest_setRawHeader(self.0, a0.as_ptr(), a0.len(), a1.as_ptr(), a1.len()); } }
    pub fn setHeader(&self, a0: i64, a1: &Json) { if self.0.is_null() { return (); } let a1 = a1.to_string(); unsafe { q_QNetworkRequest_setHeader(self.0, a0, a1.as_ptr(), a1.len()); } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QTcpSocket(pub P);
impl Ptr<QTcpSocket> for QTcpSocket { fn p(&self) -> P { self.0 } }
impl Ptr<QTcpSocket> for &QTcpSocket { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractSocket> for QTcpSocket { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractSocket> for &QTcpSocket { fn p(&self) -> P { self.0 } }
impl Ptr<QIODevice> for QTcpSocket { fn p(&self) -> P { self.0 } }
impl Ptr<QIODevice> for &QTcpSocket { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QTcpSocket { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QTcpSocket { fn p(&self) -> P { self.0 } }
impl Default for QTcpSocket { fn default() -> Self { QTcpSocket(null_mut()) } }

impl std::ops::Deref for QTcpSocket { type Target = QAbstractSocket; fn deref(&self) -> &QAbstractSocket { unsafe { &*(self as *const QTcpSocket as *const QAbstractSocket) } } }

impl QTcpSocket {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QTcpSocket { QTcpSocket(null_mut()) }
    pub fn new() -> QTcpSocket { QTcpSocket(unsafe { q_QTcpSocket_new() }) }
    pub fn new_Object(a0: impl Ptr<QObject>) -> QTcpSocket { QTcpSocket(unsafe { q_QTcpSocket_new_Object(a0.p()) }) }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QSvgRenderer(pub P);
impl Ptr<QSvgRenderer> for QSvgRenderer { fn p(&self) -> P { self.0 } }
impl Ptr<QSvgRenderer> for &QSvgRenderer { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QSvgRenderer { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QSvgRenderer { fn p(&self) -> P { self.0 } }
impl Default for QSvgRenderer { fn default() -> Self { QSvgRenderer(null_mut()) } }

impl std::ops::Deref for QSvgRenderer { type Target = QObject; fn deref(&self) -> &QObject { unsafe { &*(self as *const QSvgRenderer as *const QObject) } } }

impl QSvgRenderer {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QSvgRenderer { QSvgRenderer(null_mut()) }
    pub fn new() -> QSvgRenderer { QSvgRenderer(unsafe { q_QSvgRenderer_new() }) }
    pub fn isValid(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QSvgRenderer_isValid(self.0) != 0 } }
    pub fn new_Object(a0: impl Ptr<QObject>) -> QSvgRenderer { QSvgRenderer(unsafe { q_QSvgRenderer_new_Object(a0.p()) }) }
    pub fn new_s(a0: &str) -> QSvgRenderer { QSvgRenderer(unsafe { q_QSvgRenderer_new_s(a0.as_ptr(), a0.len()) }) }
    pub fn new_y(a0: &[u8]) -> QSvgRenderer { QSvgRenderer(unsafe { q_QSvgRenderer_new_y(a0.as_ptr(), a0.len()) }) }
    pub fn render(&self, a0: impl Ptr<QPainter>) { if !alive(self.0) { return (); } unsafe { q_QSvgRenderer_render(self.0, a0.p()); } }
    pub fn load(&self, a0: &str) -> bool { if !alive(self.0) { return false; } unsafe { q_QSvgRenderer_load(self.0, a0.as_ptr(), a0.len()) != 0 } }
    pub fn load_y(&self, a0: &[u8]) -> bool { if !alive(self.0) { return false; } unsafe { q_QSvgRenderer_load_y(self.0, a0.as_ptr(), a0.len()) != 0 } }
    pub fn new_s_Object(a0: &str, a1: impl Ptr<QObject>) -> QSvgRenderer { QSvgRenderer(unsafe { q_QSvgRenderer_new_s_Object(a0.as_ptr(), a0.len(), a1.p()) }) }
    pub fn new_y_Object(a0: &[u8], a1: impl Ptr<QObject>) -> QSvgRenderer { QSvgRenderer(unsafe { q_QSvgRenderer_new_y_Object(a0.as_ptr(), a0.len(), a1.p()) }) }
    pub fn render_Painter_RectF(&self, a0: impl Ptr<QPainter>, a1: &QRectF) { if !alive(self.0) { return (); } unsafe { q_QSvgRenderer_render_Painter_RectF(self.0, a0.p(), a1.0); } }
    pub fn render_Painter_s(&self, a0: impl Ptr<QPainter>, a1: &str) { if !alive(self.0) { return (); } unsafe { q_QSvgRenderer_render_Painter_s(self.0, a0.p(), a1.as_ptr(), a1.len()); } }
    pub fn render_Painter_s_RectF(&self, a0: impl Ptr<QPainter>, a1: &str, a2: &QRectF) { if !alive(self.0) { return (); } unsafe { q_QSvgRenderer_render_Painter_s_RectF(self.0, a0.p(), a1.as_ptr(), a1.len(), a2.0); } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QAudioOutput(pub P);
impl Ptr<QAudioOutput> for QAudioOutput { fn p(&self) -> P { self.0 } }
impl Ptr<QAudioOutput> for &QAudioOutput { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QAudioOutput { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QAudioOutput { fn p(&self) -> P { self.0 } }
impl Default for QAudioOutput { fn default() -> Self { QAudioOutput(null_mut()) } }

impl std::ops::Deref for QAudioOutput { type Target = QObject; fn deref(&self) -> &QObject { unsafe { &*(self as *const QAudioOutput as *const QObject) } } }

impl QAudioOutput {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QAudioOutput { QAudioOutput(null_mut()) }
    pub fn new() -> QAudioOutput { QAudioOutput(unsafe { q_QAudioOutput_new() }) }
    pub fn new_Object(a0: impl Ptr<QObject>) -> QAudioOutput { QAudioOutput(unsafe { q_QAudioOutput_new_Object(a0.p()) }) }
    pub fn setVolume(&self, a0: f64) { if !alive(self.0) { return (); } unsafe { q_QAudioOutput_setVolume(self.0, a0); } }
}

pub struct QMediaMetaData(pub P);
impl Clone for QMediaMetaData { fn clone(&self) -> Self { if self.0.is_null() { return QMediaMetaData(null_mut()); } QMediaMetaData(unsafe { q_QMediaMetaData_clone(self.0) }) } }
impl Drop for QMediaMetaData { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QMediaMetaData_drop(self.0) } } } }
impl QMediaMetaData { fn lend(self) -> QMediaMetaData { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QMediaMetaData> for &QMediaMetaData { fn p(&self) -> P { self.0 } }

impl QMediaMetaData {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QMediaMetaData { QMediaMetaData(null_mut()) }
    pub fn new() -> QMediaMetaData { QMediaMetaData(unsafe { q_QMediaMetaData_new() }) }
    pub fn new_MediaMetaData(a0: &QMediaMetaData) -> QMediaMetaData { QMediaMetaData(unsafe { q_QMediaMetaData_new_MediaMetaData(a0.0) }) }
    pub fn stringValue(&self, a0: i64) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QMediaMetaData_stringValue(self.0, a0) }) }
    pub fn value(&self, a0: i64) -> Json { if self.0.is_null() { return Json::Null; } parse_json(&take_str(unsafe { q_QMediaMetaData_value(self.0, a0) })) }
    pub fn insert(&self, a0: i64, a1: &Json) { if self.0.is_null() { return (); } let a1 = a1.to_string(); unsafe { q_QMediaMetaData_insert(self.0, a0, a1.as_ptr(), a1.len()); } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QMediaPlayer(pub P);
impl Ptr<QMediaPlayer> for QMediaPlayer { fn p(&self) -> P { self.0 } }
impl Ptr<QMediaPlayer> for &QMediaPlayer { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QMediaPlayer { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QMediaPlayer { fn p(&self) -> P { self.0 } }
impl Default for QMediaPlayer { fn default() -> Self { QMediaPlayer(null_mut()) } }

impl std::ops::Deref for QMediaPlayer { type Target = QObject; fn deref(&self) -> &QObject { unsafe { &*(self as *const QMediaPlayer as *const QObject) } } }

impl QMediaPlayer {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QMediaPlayer { QMediaPlayer(null_mut()) }
    pub fn new() -> QMediaPlayer { QMediaPlayer(unsafe { q_QMediaPlayer_new() }) }
    pub fn stop(&self) { if !alive(self.0) { return (); } unsafe { q_QMediaPlayer_stop(self.0); } }
    pub fn pause(&self) { if !alive(self.0) { return (); } unsafe { q_QMediaPlayer_pause(self.0); } }
    pub fn play(&self) { if !alive(self.0) { return (); } unsafe { q_QMediaPlayer_play(self.0); } }
    pub fn metaData(&self) -> QMediaMetaData { if !alive(self.0) { return QMediaMetaData(null_mut()); } QMediaMetaData(unsafe { q_QMediaPlayer_metaData(self.0) }) }
    pub fn errorString(&self) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QMediaPlayer_errorString(self.0) }) }
    pub fn error(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QMediaPlayer_error(self.0) } }
    pub fn position(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QMediaPlayer_position(self.0) } }
    pub fn playbackState(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QMediaPlayer_playbackState(self.0) } }
    pub fn new_Object(a0: impl Ptr<QObject>) -> QMediaPlayer { QMediaPlayer(unsafe { q_QMediaPlayer_new_Object(a0.p()) }) }
    pub fn setSource(&self, a0: &QUrl) { if !alive(self.0) { return (); } unsafe { q_QMediaPlayer_setSource(self.0, a0.0); } }
    pub fn setPosition(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QMediaPlayer_setPosition(self.0, a0); } }
    pub fn setAudioOutput(&self, a0: impl Ptr<QAudioOutput>) { if !alive(self.0) { return (); } unsafe { q_QMediaPlayer_setAudioOutput(self.0, a0.p()); } }
    pub fn on_metaDataChanged(&self, f: impl Fn() + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f() }); unsafe { q_QMediaPlayer_on_metaDataChanged(self.0, null_mut(), d, c, r) } }
    pub fn on_positionChanged(&self, f: impl Fn(i64) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(a[0] as i64) }); unsafe { q_QMediaPlayer_on_positionChanged(self.0, null_mut(), d, c, r) } }
    pub fn on_durationChanged(&self, f: impl Fn(i64) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(a[0] as i64) }); unsafe { q_QMediaPlayer_on_durationChanged(self.0, null_mut(), d, c, r) } }
    pub fn on_mediaStatusChanged(&self, f: impl Fn(i64) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(a[0] as i64) }); unsafe { q_QMediaPlayer_on_mediaStatusChanged(self.0, null_mut(), d, c, r) } }
    pub fn on_playbackStateChanged(&self, f: impl Fn(i64) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(a[0] as i64) }); unsafe { q_QMediaPlayer_on_playbackStateChanged(self.0, null_mut(), d, c, r) } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QSoundEffect(pub P);
impl Ptr<QSoundEffect> for QSoundEffect { fn p(&self) -> P { self.0 } }
impl Ptr<QSoundEffect> for &QSoundEffect { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QSoundEffect { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QSoundEffect { fn p(&self) -> P { self.0 } }
impl Default for QSoundEffect { fn default() -> Self { QSoundEffect(null_mut()) } }

impl std::ops::Deref for QSoundEffect { type Target = QObject; fn deref(&self) -> &QObject { unsafe { &*(self as *const QSoundEffect as *const QObject) } } }

impl QSoundEffect {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QSoundEffect { QSoundEffect(null_mut()) }
    pub fn new() -> QSoundEffect { QSoundEffect(unsafe { q_QSoundEffect_new() }) }
    pub fn stop(&self) { if !alive(self.0) { return (); } unsafe { q_QSoundEffect_stop(self.0); } }
    pub fn play(&self) { if !alive(self.0) { return (); } unsafe { q_QSoundEffect_play(self.0); } }
    pub fn status(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QSoundEffect_status(self.0) } }
    pub fn new_Object(a0: impl Ptr<QObject>) -> QSoundEffect { QSoundEffect(unsafe { q_QSoundEffect_new_Object(a0.p()) }) }
    pub fn setVolume(&self, a0: f64) { if !alive(self.0) { return (); } unsafe { q_QSoundEffect_setVolume(self.0, a0); } }
    pub fn setSource(&self, a0: &QUrl) { if !alive(self.0) { return (); } unsafe { q_QSoundEffect_setSource(self.0, a0.0); } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QAbstractPrintDialog(pub P);
impl Ptr<QAbstractPrintDialog> for QAbstractPrintDialog { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractPrintDialog> for &QAbstractPrintDialog { fn p(&self) -> P { self.0 } }
impl Ptr<QDialog> for QAbstractPrintDialog { fn p(&self) -> P { self.0 } }
impl Ptr<QDialog> for &QAbstractPrintDialog { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QAbstractPrintDialog { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QAbstractPrintDialog { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QAbstractPrintDialog { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QAbstractPrintDialog { fn p(&self) -> P { self.0 } }
impl Default for QAbstractPrintDialog { fn default() -> Self { QAbstractPrintDialog(null_mut()) } }

impl std::ops::Deref for QAbstractPrintDialog { type Target = QDialog; fn deref(&self) -> &QDialog { unsafe { &*(self as *const QAbstractPrintDialog as *const QDialog) } } }

impl QAbstractPrintDialog {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QAbstractPrintDialog { QAbstractPrintDialog(null_mut()) }
    pub fn new(a0: impl Ptr<QPrinter>) -> QAbstractPrintDialog { QAbstractPrintDialog(unsafe { q_QAbstractPrintDialog_new(a0.p()) }) }
    pub fn new_Printer_Widget(a0: impl Ptr<QPrinter>, a1: impl Ptr<QWidget>) -> QAbstractPrintDialog { QAbstractPrintDialog(unsafe { q_QAbstractPrintDialog_new_Printer_Widget(a0.p(), a1.p()) }) }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QPrintDialog(pub P);
impl Ptr<QPrintDialog> for QPrintDialog { fn p(&self) -> P { self.0 } }
impl Ptr<QPrintDialog> for &QPrintDialog { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractPrintDialog> for QPrintDialog { fn p(&self) -> P { self.0 } }
impl Ptr<QAbstractPrintDialog> for &QPrintDialog { fn p(&self) -> P { self.0 } }
impl Ptr<QDialog> for QPrintDialog { fn p(&self) -> P { self.0 } }
impl Ptr<QDialog> for &QPrintDialog { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QPrintDialog { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QPrintDialog { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QPrintDialog { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QPrintDialog { fn p(&self) -> P { self.0 } }
impl Default for QPrintDialog { fn default() -> Self { QPrintDialog(null_mut()) } }

impl std::ops::Deref for QPrintDialog { type Target = QAbstractPrintDialog; fn deref(&self) -> &QAbstractPrintDialog { unsafe { &*(self as *const QPrintDialog as *const QAbstractPrintDialog) } } }

impl QPrintDialog {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QPrintDialog { QPrintDialog(null_mut()) }
    pub fn new() -> QPrintDialog { QPrintDialog(unsafe { q_QPrintDialog_new() }) }
    pub fn open(&self) { if !alive(self.0) { return (); } unsafe { q_QPrintDialog_open(self.0); } }
    pub fn exec(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QPrintDialog_exec(self.0) } }
    pub fn new_Printer(a0: impl Ptr<QPrinter>) -> QPrintDialog { QPrintDialog(unsafe { q_QPrintDialog_new_Printer(a0.p()) }) }
    pub fn new_Widget(a0: impl Ptr<QWidget>) -> QPrintDialog { QPrintDialog(unsafe { q_QPrintDialog_new_Widget(a0.p()) }) }
    pub fn setVisible(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QPrintDialog_setVisible(self.0, a0 as i32); } }
    pub fn done(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QPrintDialog_done(self.0, a0); } }
    pub fn new_Printer_Widget(a0: impl Ptr<QPrinter>, a1: impl Ptr<QWidget>) -> QPrintDialog { QPrintDialog(unsafe { q_QPrintDialog_new_Printer_Widget(a0.p(), a1.p()) }) }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QPrinter(pub P);
impl Ptr<QPrinter> for QPrinter { fn p(&self) -> P { self.0 } }
impl Ptr<QPrinter> for &QPrinter { fn p(&self) -> P { self.0 } }
impl Ptr<QPagedPaintDevice> for QPrinter { fn p(&self) -> P { self.0 } }
impl Ptr<QPagedPaintDevice> for &QPrinter { fn p(&self) -> P { self.0 } }
impl Ptr<QPaintDevice> for QPrinter { fn p(&self) -> P { self.0 } }
impl Ptr<QPaintDevice> for &QPrinter { fn p(&self) -> P { self.0 } }
impl Default for QPrinter { fn default() -> Self { QPrinter(null_mut()) } }

impl std::ops::Deref for QPrinter { type Target = QPagedPaintDevice; fn deref(&self) -> &QPagedPaintDevice { unsafe { &*(self as *const QPrinter as *const QPagedPaintDevice) } } }

impl QPrinter {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QPrinter { QPrinter(null_mut()) }
    pub fn new() -> QPrinter { QPrinter(unsafe { q_QPrinter_new() }) }
    pub fn abort(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QPrinter_abort(self.0) != 0 } }
    pub fn isValid(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QPrinter_isValid(self.0) != 0 } }
    pub fn new_PrinterMode(a0: i64) -> QPrinter { QPrinter(unsafe { q_QPrinter_new_PrinterMode(a0) }) }
    pub fn delete(self) { if !self.0.is_null() { unsafe { q_QPrinter_delete(self.0) } } }
}

pub struct QWebEngineCertificateError(pub P);
impl Clone for QWebEngineCertificateError { fn clone(&self) -> Self { if self.0.is_null() { return QWebEngineCertificateError(null_mut()); } QWebEngineCertificateError(unsafe { q_QWebEngineCertificateError_clone(self.0) }) } }
impl Drop for QWebEngineCertificateError { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QWebEngineCertificateError_drop(self.0) } } } }
impl QWebEngineCertificateError { fn lend(self) -> QWebEngineCertificateError { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QWebEngineCertificateError> for &QWebEngineCertificateError { fn p(&self) -> P { self.0 } }

impl QWebEngineCertificateError {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QWebEngineCertificateError { QWebEngineCertificateError(null_mut()) }
    pub fn new() -> QWebEngineCertificateError { QWebEngineCertificateError(unsafe { q_QWebEngineCertificateError_new() }) }
    pub fn type_(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QWebEngineCertificateError_type(self.0) } }
    pub fn url(&self) -> QUrl { if self.0.is_null() { return QUrl(null_mut()); } QUrl(unsafe { q_QWebEngineCertificateError_url(self.0) }) }
    pub fn new_WebEngineCertificateError(a0: &QWebEngineCertificateError) -> QWebEngineCertificateError { QWebEngineCertificateError(unsafe { q_QWebEngineCertificateError_new_WebEngineCertificateError(a0.0) }) }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QWebEngineCookieStore(pub P);
impl Ptr<QWebEngineCookieStore> for QWebEngineCookieStore { fn p(&self) -> P { self.0 } }
impl Ptr<QWebEngineCookieStore> for &QWebEngineCookieStore { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QWebEngineCookieStore { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QWebEngineCookieStore { fn p(&self) -> P { self.0 } }
impl Default for QWebEngineCookieStore { fn default() -> Self { QWebEngineCookieStore(null_mut()) } }

impl std::ops::Deref for QWebEngineCookieStore { type Target = QObject; fn deref(&self) -> &QObject { unsafe { &*(self as *const QWebEngineCookieStore as *const QObject) } } }

impl QWebEngineCookieStore {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QWebEngineCookieStore { QWebEngineCookieStore(null_mut()) }
    pub fn deleteAllCookies(&self) { if !alive(self.0) { return (); } unsafe { q_QWebEngineCookieStore_deleteAllCookies(self.0); } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QWebEngineDesktopMediaRequest(pub P);
impl Ptr<QWebEngineDesktopMediaRequest> for QWebEngineDesktopMediaRequest { fn p(&self) -> P { self.0 } }
impl Ptr<QWebEngineDesktopMediaRequest> for &QWebEngineDesktopMediaRequest { fn p(&self) -> P { self.0 } }
impl Default for QWebEngineDesktopMediaRequest { fn default() -> Self { QWebEngineDesktopMediaRequest(null_mut()) } }

impl QWebEngineDesktopMediaRequest {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QWebEngineDesktopMediaRequest { QWebEngineDesktopMediaRequest(null_mut()) }
    pub fn cancel(&self) { if self.0.is_null() { return (); } unsafe { q_QWebEngineDesktopMediaRequest_cancel(self.0); } }
    pub fn selectWindow(&self, a0: &QModelIndex) { if self.0.is_null() { return (); } unsafe { q_QWebEngineDesktopMediaRequest_selectWindow(self.0, a0.0); } }
    pub fn selectScreen(&self, a0: &QModelIndex) { if self.0.is_null() { return (); } unsafe { q_QWebEngineDesktopMediaRequest_selectScreen(self.0, a0.0); } }
    pub fn delete(self) { if !self.0.is_null() { unsafe { q_QWebEngineDesktopMediaRequest_delete(self.0) } } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QWebEngineDownloadRequest(pub P);
impl Ptr<QWebEngineDownloadRequest> for QWebEngineDownloadRequest { fn p(&self) -> P { self.0 } }
impl Ptr<QWebEngineDownloadRequest> for &QWebEngineDownloadRequest { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QWebEngineDownloadRequest { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QWebEngineDownloadRequest { fn p(&self) -> P { self.0 } }
impl Default for QWebEngineDownloadRequest { fn default() -> Self { QWebEngineDownloadRequest(null_mut()) } }

impl std::ops::Deref for QWebEngineDownloadRequest { type Target = QObject; fn deref(&self) -> &QObject { unsafe { &*(self as *const QWebEngineDownloadRequest as *const QObject) } } }

impl QWebEngineDownloadRequest {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QWebEngineDownloadRequest { QWebEngineDownloadRequest(null_mut()) }
    pub fn downloadFileName(&self) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QWebEngineDownloadRequest_downloadFileName(self.0) }) }
    pub fn downloadDirectory(&self) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QWebEngineDownloadRequest_downloadDirectory(self.0) }) }
    pub fn page(&self) -> QWebEnginePage { if !alive(self.0) { return QWebEnginePage(null_mut()); } QWebEnginePage(unsafe { q_QWebEngineDownloadRequest_page(self.0) }) }
    pub fn isSavePageDownload(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QWebEngineDownloadRequest_isSavePageDownload(self.0) != 0 } }
    pub fn pause(&self) { if !alive(self.0) { return (); } unsafe { q_QWebEngineDownloadRequest_pause(self.0); } }
    pub fn cancel(&self) { if !alive(self.0) { return (); } unsafe { q_QWebEngineDownloadRequest_cancel(self.0); } }
    pub fn accept(&self) { if !alive(self.0) { return (); } unsafe { q_QWebEngineDownloadRequest_accept(self.0); } }
    pub fn url(&self) -> QUrl { if !alive(self.0) { return QUrl(null_mut()); } QUrl(unsafe { q_QWebEngineDownloadRequest_url(self.0) }) }
    pub fn receivedBytes(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QWebEngineDownloadRequest_receivedBytes(self.0) } }
    pub fn totalBytes(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QWebEngineDownloadRequest_totalBytes(self.0) } }
    pub fn state(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QWebEngineDownloadRequest_state(self.0) } }
    pub fn id(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QWebEngineDownloadRequest_id(self.0) } }
    pub fn setDownloadFileName(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QWebEngineDownloadRequest_setDownloadFileName(self.0, a0.as_ptr(), a0.len()); } }
    pub fn setDownloadDirectory(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QWebEngineDownloadRequest_setDownloadDirectory(self.0, a0.as_ptr(), a0.len()); } }
    pub fn on_receivedBytesChanged(&self, f: impl Fn() + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f() }); unsafe { q_QWebEngineDownloadRequest_on_receivedBytesChanged(self.0, null_mut(), d, c, r) } }
    pub fn on_stateChanged(&self, f: impl Fn(i64) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(a[0] as i64) }); unsafe { q_QWebEngineDownloadRequest_on_stateChanged(self.0, null_mut(), d, c, r) } }
}

pub struct QWebEngineFindTextResult(pub P);
impl Clone for QWebEngineFindTextResult { fn clone(&self) -> Self { if self.0.is_null() { return QWebEngineFindTextResult(null_mut()); } QWebEngineFindTextResult(unsafe { q_QWebEngineFindTextResult_clone(self.0) }) } }
impl Drop for QWebEngineFindTextResult { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QWebEngineFindTextResult_drop(self.0) } } } }
impl QWebEngineFindTextResult { fn lend(self) -> QWebEngineFindTextResult { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QWebEngineFindTextResult> for &QWebEngineFindTextResult { fn p(&self) -> P { self.0 } }

impl QWebEngineFindTextResult {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QWebEngineFindTextResult { QWebEngineFindTextResult(null_mut()) }
    pub fn new() -> QWebEngineFindTextResult { QWebEngineFindTextResult(unsafe { q_QWebEngineFindTextResult_new() }) }
    pub fn activeMatch(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QWebEngineFindTextResult_activeMatch(self.0) } }
    pub fn numberOfMatches(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QWebEngineFindTextResult_numberOfMatches(self.0) } }
    pub fn new_WebEngineFindTextResult(a0: &QWebEngineFindTextResult) -> QWebEngineFindTextResult { QWebEngineFindTextResult(unsafe { q_QWebEngineFindTextResult_new_WebEngineFindTextResult(a0.0) }) }
}

pub struct QWebEngineFrame(pub P);
impl Clone for QWebEngineFrame { fn clone(&self) -> Self { if self.0.is_null() { return QWebEngineFrame(null_mut()); } QWebEngineFrame(unsafe { q_QWebEngineFrame_clone(self.0) }) } }
impl Drop for QWebEngineFrame { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QWebEngineFrame_drop(self.0) } } } }
impl QWebEngineFrame { fn lend(self) -> QWebEngineFrame { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QWebEngineFrame> for &QWebEngineFrame { fn p(&self) -> P { self.0 } }

impl QWebEngineFrame {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QWebEngineFrame { QWebEngineFrame(null_mut()) }
    pub fn url(&self) -> QUrl { if self.0.is_null() { return QUrl(null_mut()); } QUrl(unsafe { q_QWebEngineFrame_url(self.0) }) }
    pub fn name(&self) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QWebEngineFrame_name(self.0) }) }
    pub fn isValid(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QWebEngineFrame_isValid(self.0) != 0 } }
    pub fn printToPdf(&self, a0: &str) { if self.0.is_null() { return (); } unsafe { q_QWebEngineFrame_printToPdf(self.0, a0.as_ptr(), a0.len()); } }
    pub fn printToPdf_cb(&self, a0: impl Fn(Vec<u8>) + 'static) { if self.0.is_null() { return (); } let (d0, f0, r0) = pack_cb(move |a: &[u64]| { let _ = a; a0(peek_bytes(a[0] as P)) }); unsafe { q_QWebEngineFrame_printToPdf_cb(self.0, d0, f0, r0); } }
    pub fn runJavaScript(&self, a0: &str) { if self.0.is_null() { return (); } unsafe { q_QWebEngineFrame_runJavaScript(self.0, a0.as_ptr(), a0.len()); } }
    pub fn runJavaScript_s_i(&self, a0: &str, a1: i64) { if self.0.is_null() { return (); } unsafe { q_QWebEngineFrame_runJavaScript_s_i(self.0, a0.as_ptr(), a0.len(), a1); } }
    pub fn runJavaScript_s_cb(&self, a0: &str, a1: impl Fn(Json) + 'static) { if self.0.is_null() { return (); } let (d1, f1, r1) = pack_cb(move |a: &[u64]| { let _ = a; a1(parse_json(&take_str(a[0] as P))) }); unsafe { q_QWebEngineFrame_runJavaScript_s_cb(self.0, a0.as_ptr(), a0.len(), d1, f1, r1); } }
    pub fn runJavaScript_s_i_cb(&self, a0: &str, a1: i64, a2: impl Fn(Json) + 'static) { if self.0.is_null() { return (); } let (d2, f2, r2) = pack_cb(move |a: &[u64]| { let _ = a; a2(parse_json(&take_str(a[0] as P))) }); unsafe { q_QWebEngineFrame_runJavaScript_s_i_cb(self.0, a0.as_ptr(), a0.len(), a1, d2, f2, r2); } }
}

pub struct QWebEngineFullScreenRequest(pub P);
impl Clone for QWebEngineFullScreenRequest { fn clone(&self) -> Self { if self.0.is_null() { return QWebEngineFullScreenRequest(null_mut()); } QWebEngineFullScreenRequest(unsafe { q_QWebEngineFullScreenRequest_clone(self.0) }) } }
impl Drop for QWebEngineFullScreenRequest { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QWebEngineFullScreenRequest_drop(self.0) } } } }
impl QWebEngineFullScreenRequest { fn lend(self) -> QWebEngineFullScreenRequest { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QWebEngineFullScreenRequest> for &QWebEngineFullScreenRequest { fn p(&self) -> P { self.0 } }

impl QWebEngineFullScreenRequest {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QWebEngineFullScreenRequest { QWebEngineFullScreenRequest(null_mut()) }
    pub fn new() -> QWebEngineFullScreenRequest { QWebEngineFullScreenRequest(unsafe { q_QWebEngineFullScreenRequest_new() }) }
    pub fn origin(&self) -> QUrl { if self.0.is_null() { return QUrl(null_mut()); } QUrl(unsafe { q_QWebEngineFullScreenRequest_origin(self.0) }) }
    pub fn toggleOn(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QWebEngineFullScreenRequest_toggleOn(self.0) != 0 } }
    pub fn accept(&self) { if self.0.is_null() { return (); } unsafe { q_QWebEngineFullScreenRequest_accept(self.0); } }
    pub fn reject(&self) { if self.0.is_null() { return (); } unsafe { q_QWebEngineFullScreenRequest_reject(self.0); } }
    pub fn new_WebEngineFullScreenRequest(a0: &QWebEngineFullScreenRequest) -> QWebEngineFullScreenRequest { QWebEngineFullScreenRequest(unsafe { q_QWebEngineFullScreenRequest_new_WebEngineFullScreenRequest(a0.0) }) }
}

pub struct QWebEngineHistoryItem(pub P);
impl Clone for QWebEngineHistoryItem { fn clone(&self) -> Self { if self.0.is_null() { return QWebEngineHistoryItem(null_mut()); } QWebEngineHistoryItem(unsafe { q_QWebEngineHistoryItem_clone(self.0) }) } }
impl Drop for QWebEngineHistoryItem { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QWebEngineHistoryItem_drop(self.0) } } } }
impl QWebEngineHistoryItem { fn lend(self) -> QWebEngineHistoryItem { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QWebEngineHistoryItem> for &QWebEngineHistoryItem { fn p(&self) -> P { self.0 } }

impl QWebEngineHistoryItem {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QWebEngineHistoryItem { QWebEngineHistoryItem(null_mut()) }
    pub fn isValid(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QWebEngineHistoryItem_isValid(self.0) != 0 } }
    pub fn title(&self) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QWebEngineHistoryItem_title(self.0) }) }
    pub fn url(&self) -> QUrl { if self.0.is_null() { return QUrl(null_mut()); } QUrl(unsafe { q_QWebEngineHistoryItem_url(self.0) }) }
    pub fn new(a0: &QWebEngineHistoryItem) -> QWebEngineHistoryItem { QWebEngineHistoryItem(unsafe { q_QWebEngineHistoryItem_new(a0.0) }) }
    pub fn swap(&self, a0: &QWebEngineHistoryItem) { if self.0.is_null() { return (); } unsafe { q_QWebEngineHistoryItem_swap(self.0, a0.0); } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QWebEngineHistory(pub P);
impl Ptr<QWebEngineHistory> for QWebEngineHistory { fn p(&self) -> P { self.0 } }
impl Ptr<QWebEngineHistory> for &QWebEngineHistory { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QWebEngineHistory { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QWebEngineHistory { fn p(&self) -> P { self.0 } }
impl Default for QWebEngineHistory { fn default() -> Self { QWebEngineHistory(null_mut()) } }

impl std::ops::Deref for QWebEngineHistory { type Target = QObject; fn deref(&self) -> &QObject { unsafe { &*(self as *const QWebEngineHistory as *const QObject) } } }

impl QWebEngineHistory {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QWebEngineHistory { QWebEngineHistory(null_mut()) }
    pub fn count(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QWebEngineHistory_count(self.0) } }
    pub fn currentItem(&self) -> QWebEngineHistoryItem { if !alive(self.0) { return QWebEngineHistoryItem(null_mut()); } QWebEngineHistoryItem(unsafe { q_QWebEngineHistory_currentItem(self.0) }) }
    pub fn back(&self) { if !alive(self.0) { return (); } unsafe { q_QWebEngineHistory_back(self.0); } }
    pub fn canGoForward(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QWebEngineHistory_canGoForward(self.0) != 0 } }
    pub fn canGoBack(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QWebEngineHistory_canGoBack(self.0) != 0 } }
    pub fn items(&self) -> Vec<QWebEngineHistoryItem> { if !alive(self.0) { return Vec::new(); } take_list(unsafe { q_QWebEngineHistory_items(self.0) }).into_iter().map(QWebEngineHistoryItem).collect() }
    pub fn clear(&self) { if !alive(self.0) { return (); } unsafe { q_QWebEngineHistory_clear(self.0); } }
    pub fn itemAt(&self, a0: i64) -> QWebEngineHistoryItem { if !alive(self.0) { return QWebEngineHistoryItem(null_mut()); } QWebEngineHistoryItem(unsafe { q_QWebEngineHistory_itemAt(self.0, a0) }) }
}

pub struct QWebEngineHttpRequest(pub P);
impl Clone for QWebEngineHttpRequest { fn clone(&self) -> Self { if self.0.is_null() { return QWebEngineHttpRequest(null_mut()); } QWebEngineHttpRequest(unsafe { q_QWebEngineHttpRequest_clone(self.0) }) } }
impl Drop for QWebEngineHttpRequest { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QWebEngineHttpRequest_drop(self.0) } } } }
impl QWebEngineHttpRequest { fn lend(self) -> QWebEngineHttpRequest { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QWebEngineHttpRequest> for &QWebEngineHttpRequest { fn p(&self) -> P { self.0 } }

impl QWebEngineHttpRequest {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QWebEngineHttpRequest { QWebEngineHttpRequest(null_mut()) }
    pub fn new() -> QWebEngineHttpRequest { QWebEngineHttpRequest(unsafe { q_QWebEngineHttpRequest_new() }) }
    pub fn url(&self) -> QUrl { if self.0.is_null() { return QUrl(null_mut()); } QUrl(unsafe { q_QWebEngineHttpRequest_url(self.0) }) }
    pub fn new_Url(a0: &QUrl) -> QWebEngineHttpRequest { QWebEngineHttpRequest(unsafe { q_QWebEngineHttpRequest_new_Url(a0.0) }) }
    pub fn new_WebEngineHttpRequest(a0: &QWebEngineHttpRequest) -> QWebEngineHttpRequest { QWebEngineHttpRequest(unsafe { q_QWebEngineHttpRequest_new_WebEngineHttpRequest(a0.0) }) }
    pub fn header(&self, a0: &[u8]) -> Vec<u8> { if self.0.is_null() { return Vec::new(); } take_bytes(unsafe { q_QWebEngineHttpRequest_header(self.0, a0.as_ptr(), a0.len()) }) }
    pub fn setPostData(&self, a0: &[u8]) { if self.0.is_null() { return (); } unsafe { q_QWebEngineHttpRequest_setPostData(self.0, a0.as_ptr(), a0.len()); } }
    pub fn setUrl(&self, a0: &QUrl) { if self.0.is_null() { return (); } unsafe { q_QWebEngineHttpRequest_setUrl(self.0, a0.0); } }
    pub fn swap(&self, a0: &QWebEngineHttpRequest) { if self.0.is_null() { return (); } unsafe { q_QWebEngineHttpRequest_swap(self.0, a0.0); } }
    pub fn new_Url_Method(a0: &QUrl, a1: i64) -> QWebEngineHttpRequest { QWebEngineHttpRequest(unsafe { q_QWebEngineHttpRequest_new_Url_Method(a0.0, a1) }) }
    pub fn setHeader(&self, a0: &[u8], a1: &[u8]) { if self.0.is_null() { return (); } unsafe { q_QWebEngineHttpRequest_setHeader(self.0, a0.as_ptr(), a0.len(), a1.as_ptr(), a1.len()); } }
}

pub struct QWebEngineLoadingInfo(pub P);
impl Clone for QWebEngineLoadingInfo { fn clone(&self) -> Self { if self.0.is_null() { return QWebEngineLoadingInfo(null_mut()); } QWebEngineLoadingInfo(unsafe { q_QWebEngineLoadingInfo_clone(self.0) }) } }
impl Drop for QWebEngineLoadingInfo { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QWebEngineLoadingInfo_drop(self.0) } } } }
impl QWebEngineLoadingInfo { fn lend(self) -> QWebEngineLoadingInfo { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QWebEngineLoadingInfo> for &QWebEngineLoadingInfo { fn p(&self) -> P { self.0 } }

impl QWebEngineLoadingInfo {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QWebEngineLoadingInfo { QWebEngineLoadingInfo(null_mut()) }
    pub fn new() -> QWebEngineLoadingInfo { QWebEngineLoadingInfo(unsafe { q_QWebEngineLoadingInfo_new() }) }
    pub fn isDownload(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QWebEngineLoadingInfo_isDownload(self.0) != 0 } }
    pub fn errorCode(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QWebEngineLoadingInfo_errorCode(self.0) } }
    pub fn errorDomain(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QWebEngineLoadingInfo_errorDomain(self.0) } }
    pub fn errorString(&self) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QWebEngineLoadingInfo_errorString(self.0) }) }
    pub fn status(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QWebEngineLoadingInfo_status(self.0) } }
    pub fn isErrorPage(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QWebEngineLoadingInfo_isErrorPage(self.0) != 0 } }
    pub fn url(&self) -> QUrl { if self.0.is_null() { return QUrl(null_mut()); } QUrl(unsafe { q_QWebEngineLoadingInfo_url(self.0) }) }
    pub fn new_WebEngineLoadingInfo(a0: &QWebEngineLoadingInfo) -> QWebEngineLoadingInfo { QWebEngineLoadingInfo(unsafe { q_QWebEngineLoadingInfo_new_WebEngineLoadingInfo(a0.0) }) }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QWebEngineNewWindowRequest(pub P);
impl Ptr<QWebEngineNewWindowRequest> for QWebEngineNewWindowRequest { fn p(&self) -> P { self.0 } }
impl Ptr<QWebEngineNewWindowRequest> for &QWebEngineNewWindowRequest { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QWebEngineNewWindowRequest { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QWebEngineNewWindowRequest { fn p(&self) -> P { self.0 } }
impl Default for QWebEngineNewWindowRequest { fn default() -> Self { QWebEngineNewWindowRequest(null_mut()) } }

impl std::ops::Deref for QWebEngineNewWindowRequest { type Target = QObject; fn deref(&self) -> &QObject { unsafe { &*(self as *const QWebEngineNewWindowRequest as *const QObject) } } }

impl QWebEngineNewWindowRequest {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QWebEngineNewWindowRequest { QWebEngineNewWindowRequest(null_mut()) }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QWebEngineNotification(pub P);
impl Ptr<QWebEngineNotification> for QWebEngineNotification { fn p(&self) -> P { self.0 } }
impl Ptr<QWebEngineNotification> for &QWebEngineNotification { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QWebEngineNotification { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QWebEngineNotification { fn p(&self) -> P { self.0 } }
impl Default for QWebEngineNotification { fn default() -> Self { QWebEngineNotification(null_mut()) } }

impl std::ops::Deref for QWebEngineNotification { type Target = QObject; fn deref(&self) -> &QObject { unsafe { &*(self as *const QWebEngineNotification as *const QObject) } } }

impl QWebEngineNotification {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QWebEngineNotification { QWebEngineNotification(null_mut()) }
    pub fn close(&self) { if !alive(self.0) { return (); } unsafe { q_QWebEngineNotification_close(self.0); } }
    pub fn click(&self) { if !alive(self.0) { return (); } unsafe { q_QWebEngineNotification_click(self.0); } }
    pub fn show(&self) { if !alive(self.0) { return (); } unsafe { q_QWebEngineNotification_show(self.0); } }
    pub fn message(&self) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QWebEngineNotification_message(self.0) }) }
    pub fn title(&self) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QWebEngineNotification_title(self.0) }) }
    pub fn icon(&self) -> QImage { if !alive(self.0) { return QImage(null_mut()); } QImage(unsafe { q_QWebEngineNotification_icon(self.0) }) }
    pub fn origin(&self) -> QUrl { if !alive(self.0) { return QUrl(null_mut()); } QUrl(unsafe { q_QWebEngineNotification_origin(self.0) }) }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QWebEnginePage(pub P);
impl Ptr<QWebEnginePage> for QWebEnginePage { fn p(&self) -> P { self.0 } }
impl Ptr<QWebEnginePage> for &QWebEnginePage { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QWebEnginePage { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QWebEnginePage { fn p(&self) -> P { self.0 } }
impl Default for QWebEnginePage { fn default() -> Self { QWebEnginePage(null_mut()) } }

impl std::ops::Deref for QWebEnginePage { type Target = QObject; fn deref(&self) -> &QObject { unsafe { &*(self as *const QWebEnginePage as *const QObject) } } }

impl QWebEnginePage {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QWebEnginePage { QWebEnginePage(null_mut()) }
    pub fn new() -> QWebEnginePage { QWebEnginePage(unsafe { q_QWebEnginePage_new() }) }
    pub fn renderProcessPid(&self) -> i64 { if !alive(self.0) { return 0; } unsafe { q_QWebEnginePage_renderProcessPid(self.0) } }
    pub fn isVisible(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QWebEnginePage_isVisible(self.0) != 0 } }
    pub fn recentlyAudible(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QWebEnginePage_recentlyAudible(self.0) != 0 } }
    pub fn isAudioMuted(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QWebEnginePage_isAudioMuted(self.0) != 0 } }
    pub fn icon(&self) -> QIcon { if !alive(self.0) { return QIcon(null_mut()); } QIcon(unsafe { q_QWebEnginePage_icon(self.0) }) }
    pub fn scripts(&self) -> QWebEngineScriptCollection { if !alive(self.0) { return QWebEngineScriptCollection(null_mut()); } QWebEngineScriptCollection(unsafe { q_QWebEnginePage_scripts(self.0) }) }
    pub fn profile(&self) -> QWebEngineProfile { if !alive(self.0) { return QWebEngineProfile(null_mut()); } QWebEngineProfile(unsafe { q_QWebEnginePage_profile(self.0) }) }
    pub fn settings(&self) -> QWebEngineSettings { if !alive(self.0) { return QWebEngineSettings(null_mut()); } QWebEngineSettings(unsafe { q_QWebEnginePage_settings(self.0) }) }
    pub fn zoomFactor(&self) -> f64 { if !alive(self.0) { return 0.0; } unsafe { q_QWebEnginePage_zoomFactor(self.0) } }
    pub fn url(&self) -> QUrl { if !alive(self.0) { return QUrl(null_mut()); } QUrl(unsafe { q_QWebEnginePage_url(self.0) }) }
    pub fn title(&self) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QWebEnginePage_title(self.0) }) }
    pub fn selectedText(&self) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QWebEnginePage_selectedText(self.0) }) }
    pub fn history(&self) -> QWebEngineHistory { if !alive(self.0) { return QWebEngineHistory(null_mut()); } QWebEngineHistory(unsafe { q_QWebEnginePage_history(self.0) }) }
    pub fn new_WebEngineProfile(a0: impl Ptr<QWebEngineProfile>) -> QWebEnginePage { QWebEnginePage(unsafe { q_QWebEnginePage_new_WebEngineProfile(a0.p()) }) }
    pub fn new_Object(a0: impl Ptr<QObject>) -> QWebEnginePage { QWebEnginePage(unsafe { q_QWebEnginePage_new_Object(a0.p()) }) }
    pub fn printToPdf(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QWebEnginePage_printToPdf(self.0, a0.as_ptr(), a0.len()); } }
    pub fn printToPdf_cb(&self, a0: impl Fn(Vec<u8>) + 'static) { if !alive(self.0) { return (); } let (d0, f0, r0) = pack_cb(move |a: &[u64]| { let _ = a; a0(peek_bytes(a[0] as P)) }); unsafe { q_QWebEnginePage_printToPdf_cb(self.0, d0, f0, r0); } }
    pub fn runJavaScript(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QWebEnginePage_runJavaScript(self.0, a0.as_ptr(), a0.len()); } }
    pub fn toPlainText(&self, a0: impl Fn(String) + 'static) { if !alive(self.0) { return (); } let (d0, f0, r0) = pack_cb(move |a: &[u64]| { let _ = a; a0(peek_str(a[0] as P)) }); unsafe { q_QWebEnginePage_toPlainText(self.0, d0, f0, r0); } }
    pub fn setVisible(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QWebEnginePage_setVisible(self.0, a0 as i32); } }
    pub fn setLifecycleState(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QWebEnginePage_setLifecycleState(self.0, a0); } }
    pub fn setDevToolsPage(&self, a0: impl Ptr<QWebEnginePage>) { if !alive(self.0) { return (); } unsafe { q_QWebEnginePage_setDevToolsPage(self.0, a0.p()); } }
    pub fn save(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QWebEnginePage_save(self.0, a0.as_ptr(), a0.len()); } }
    pub fn replaceMisspelledWord(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QWebEnginePage_replaceMisspelledWord(self.0, a0.as_ptr(), a0.len()); } }
    pub fn setAudioMuted(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QWebEnginePage_setAudioMuted(self.0, a0 as i32); } }
    pub fn setBackgroundColor(&self, a0: &QColor) { if !alive(self.0) { return (); } unsafe { q_QWebEnginePage_setBackgroundColor(self.0, a0.0); } }
    pub fn setZoomFactor(&self, a0: f64) { if !alive(self.0) { return (); } unsafe { q_QWebEnginePage_setZoomFactor(self.0, a0); } }
    pub fn setUrl(&self, a0: &QUrl) { if !alive(self.0) { return (); } unsafe { q_QWebEnginePage_setUrl(self.0, a0.0); } }
    pub fn setHtml(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QWebEnginePage_setHtml(self.0, a0.as_ptr(), a0.len()); } }
    pub fn load(&self, a0: &QUrl) { if !alive(self.0) { return (); } unsafe { q_QWebEnginePage_load(self.0, a0.0); } }
    pub fn load_WebEngineHttpRequest(&self, a0: &QWebEngineHttpRequest) { if !alive(self.0) { return (); } unsafe { q_QWebEnginePage_load_WebEngineHttpRequest(self.0, a0.0); } }
    pub fn triggerAction(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QWebEnginePage_triggerAction(self.0, a0); } }
    pub fn new_WebEngineProfile_Object(a0: impl Ptr<QWebEngineProfile>, a1: impl Ptr<QObject>) -> QWebEnginePage { QWebEnginePage(unsafe { q_QWebEnginePage_new_WebEngineProfile_Object(a0.p(), a1.p()) }) }
    pub fn runJavaScript_s_i(&self, a0: &str, a1: i64) { if !alive(self.0) { return (); } unsafe { q_QWebEnginePage_runJavaScript_s_i(self.0, a0.as_ptr(), a0.len(), a1); } }
    pub fn runJavaScript_s_cb(&self, a0: &str, a1: impl Fn(Json) + 'static) { if !alive(self.0) { return (); } let (d1, f1, r1) = pack_cb(move |a: &[u64]| { let _ = a; a1(parse_json(&take_str(a[0] as P))) }); unsafe { q_QWebEnginePage_runJavaScript_s_cb(self.0, a0.as_ptr(), a0.len(), d1, f1, r1); } }
    pub fn save_s_SavePageFormat(&self, a0: &str, a1: i64) { if !alive(self.0) { return (); } unsafe { q_QWebEnginePage_save_s_SavePageFormat(self.0, a0.as_ptr(), a0.len(), a1); } }
    pub fn setHtml_s_Url(&self, a0: &str, a1: &QUrl) { if !alive(self.0) { return (); } unsafe { q_QWebEnginePage_setHtml_s_Url(self.0, a0.as_ptr(), a0.len(), a1.0); } }
    pub fn triggerAction_WebAction_b(&self, a0: i64, a1: bool) { if !alive(self.0) { return (); } unsafe { q_QWebEnginePage_triggerAction_WebAction_b(self.0, a0, a1 as i32); } }
    pub fn runJavaScript_s_i_cb(&self, a0: &str, a1: i64, a2: impl Fn(Json) + 'static) { if !alive(self.0) { return (); } let (d2, f2, r2) = pack_cb(move |a: &[u64]| { let _ = a; a2(parse_json(&take_str(a[0] as P))) }); unsafe { q_QWebEnginePage_runJavaScript_s_i_cb(self.0, a0.as_ptr(), a0.len(), a1, d2, f2, r2); } }
    pub fn on_permissionRequested(&self, f: impl Fn(QWebEnginePermission) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(QWebEnginePermission(a[0] as P).lend()) }); unsafe { q_QWebEnginePage_on_permissionRequested(self.0, null_mut(), d, c, r) } }
    pub fn on_desktopMediaRequested(&self, f: impl Fn(QWebEngineDesktopMediaRequest) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(QWebEngineDesktopMediaRequest(a[0] as P)) }); unsafe { q_QWebEnginePage_on_desktopMediaRequested(self.0, null_mut(), d, c, r) } }
    pub fn on_loadingChanged(&self, f: impl Fn(QWebEngineLoadingInfo) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(QWebEngineLoadingInfo(a[0] as P).lend()) }); unsafe { q_QWebEnginePage_on_loadingChanged(self.0, null_mut(), d, c, r) } }
    pub fn on_pdfPrintingFinished(&self, f: impl Fn(String, bool) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(peek_str(a[0] as P), a[1] != 0) }); unsafe { q_QWebEnginePage_on_pdfPrintingFinished(self.0, null_mut(), d, c, r) } }
    pub fn on_recentlyAudibleChanged(&self, f: impl Fn(bool) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(a[0] != 0) }); unsafe { q_QWebEnginePage_on_recentlyAudibleChanged(self.0, null_mut(), d, c, r) } }
    pub fn on_iconChanged(&self, f: impl Fn(QIcon) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(QIcon(a[0] as P).lend()) }); unsafe { q_QWebEnginePage_on_iconChanged(self.0, null_mut(), d, c, r) } }
    pub fn on_fullScreenRequested(&self, f: impl Fn(QWebEngineFullScreenRequest) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(QWebEngineFullScreenRequest(a[0] as P).lend()) }); unsafe { q_QWebEnginePage_on_fullScreenRequested(self.0, null_mut(), d, c, r) } }
    pub fn on_urlChanged(&self, f: impl Fn(QUrl) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(QUrl(a[0] as P).lend()) }); unsafe { q_QWebEnginePage_on_urlChanged(self.0, null_mut(), d, c, r) } }
    pub fn on_titleChanged(&self, f: impl Fn(String) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(peek_str(a[0] as P)) }); unsafe { q_QWebEnginePage_on_titleChanged(self.0, null_mut(), d, c, r) } }
    pub fn on_windowCloseRequested(&self, f: impl Fn() + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f() }); unsafe { q_QWebEnginePage_on_windowCloseRequested(self.0, null_mut(), d, c, r) } }
    pub fn on_loadFinished(&self, f: impl Fn(bool) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(a[0] != 0) }); unsafe { q_QWebEnginePage_on_loadFinished(self.0, null_mut(), d, c, r) } }
    pub fn on_loadStarted(&self, f: impl Fn() + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f() }); unsafe { q_QWebEnginePage_on_loadStarted(self.0, null_mut(), d, c, r) } }
    /// Przesłonięcie `acceptNavigationRequest` (jak metoda w podklasie w Pythonie).
    pub fn set_acceptNavigationRequest(&self, f: impl Fn(QUrl, i64, bool) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QUrl(a[0] as P).lend(), a[1] as i64, a[2] != 0); r as u64 }); unsafe { q_QWebEnginePage_v_acceptNavigationRequest_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().acceptNavigationRequest(…)`.
    pub fn base_acceptNavigationRequest(&self, a0: &QUrl, a1: i64, a2: bool) -> bool { unsafe { q_QWebEnginePage_v_acceptNavigationRequest(self.0, a0.0, a1, a2 as i32) != 0 } }
    /// Przesłonięcie `javaScriptConsoleMessage` (jak metoda w podklasie w Pythonie).
    pub fn set_javaScriptConsoleMessage(&self, f: impl Fn(i64, String, i64, String) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(a[0] as i64, peek_str(a[1] as P), a[2] as i64, peek_str(a[3] as P)); { let _ = r; 0 } }); unsafe { q_QWebEnginePage_v_javaScriptConsoleMessage_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().javaScriptConsoleMessage(…)`.
    pub fn base_javaScriptConsoleMessage(&self, a0: i64, a1: &str, a2: i64, a3: &str) { unsafe { q_QWebEnginePage_v_javaScriptConsoleMessage(self.0, a0, a1.as_ptr(), a1.len(), a2, a3.as_ptr(), a3.len()); } }
    /// Przesłonięcie `createWindow` (jak metoda w podklasie w Pythonie).
    pub fn set_createWindow(&self, f: impl Fn(i64) -> QWebEnginePage + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(a[0] as i64); r.0 as u64 }); unsafe { q_QWebEnginePage_v_createWindow_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().createWindow(…)`.
    pub fn base_createWindow(&self, a0: i64) -> QWebEnginePage { QWebEnginePage(unsafe { q_QWebEnginePage_v_createWindow(self.0, a0) }) }
    /// Przesłonięcie `event` (jak metoda w podklasie w Pythonie).
    pub fn set_event(&self, f: impl Fn(QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); r as u64 }); unsafe { q_QWebEnginePage_v_event_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().event(…)`.
    pub fn base_event(&self, a0: impl Ptr<QEvent>) -> bool { unsafe { q_QWebEnginePage_v_event(self.0, a0.p()) != 0 } }
    /// Przesłonięcie `eventFilter` (jak metoda w podklasie w Pythonie).
    pub fn set_eventFilter(&self, f: impl Fn(QObject, QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QObject(a[0] as P), QEvent(a[1] as P)); r as u64 }); unsafe { q_QWebEnginePage_v_eventFilter_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().eventFilter(…)`.
    pub fn base_eventFilter(&self, a0: impl Ptr<QObject>, a1: impl Ptr<QEvent>) -> bool { unsafe { q_QWebEnginePage_v_eventFilter(self.0, a0.p(), a1.p()) != 0 } }
}

pub struct QWebEnginePermission(pub P);
impl Clone for QWebEnginePermission { fn clone(&self) -> Self { if self.0.is_null() { return QWebEnginePermission(null_mut()); } QWebEnginePermission(unsafe { q_QWebEnginePermission_clone(self.0) }) } }
impl Drop for QWebEnginePermission { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QWebEnginePermission_drop(self.0) } } } }
impl QWebEnginePermission { fn lend(self) -> QWebEnginePermission { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QWebEnginePermission> for &QWebEnginePermission { fn p(&self) -> P { self.0 } }

impl QWebEnginePermission {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QWebEnginePermission { QWebEnginePermission(null_mut()) }
    pub fn new() -> QWebEnginePermission { QWebEnginePermission(unsafe { q_QWebEnginePermission_new() }) }
    pub fn reset(&self) { if self.0.is_null() { return (); } unsafe { q_QWebEnginePermission_reset(self.0); } }
    pub fn deny(&self) { if self.0.is_null() { return (); } unsafe { q_QWebEnginePermission_deny(self.0); } }
    pub fn grant(&self) { if self.0.is_null() { return (); } unsafe { q_QWebEnginePermission_grant(self.0); } }
    pub fn isValid(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QWebEnginePermission_isValid(self.0) != 0 } }
    pub fn state(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QWebEnginePermission_state(self.0) } }
    pub fn permissionType(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QWebEnginePermission_permissionType(self.0) } }
    pub fn origin(&self) -> QUrl { if self.0.is_null() { return QUrl(null_mut()); } QUrl(unsafe { q_QWebEnginePermission_origin(self.0) }) }
    pub fn new_WebEnginePermission(a0: &QWebEnginePermission) -> QWebEnginePermission { QWebEnginePermission(unsafe { q_QWebEnginePermission_new_WebEnginePermission(a0.0) }) }
    pub fn swap(&self, a0: &QWebEnginePermission) { if self.0.is_null() { return (); } unsafe { q_QWebEnginePermission_swap(self.0, a0.0); } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QWebEngineProfile(pub P);
impl Ptr<QWebEngineProfile> for QWebEngineProfile { fn p(&self) -> P { self.0 } }
impl Ptr<QWebEngineProfile> for &QWebEngineProfile { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QWebEngineProfile { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QWebEngineProfile { fn p(&self) -> P { self.0 } }
impl Default for QWebEngineProfile { fn default() -> Self { QWebEngineProfile(null_mut()) } }

impl std::ops::Deref for QWebEngineProfile { type Target = QObject; fn deref(&self) -> &QObject { unsafe { &*(self as *const QWebEngineProfile as *const QObject) } } }

impl QWebEngineProfile {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QWebEngineProfile { QWebEngineProfile(null_mut()) }
    pub fn new() -> QWebEngineProfile { QWebEngineProfile(unsafe { q_QWebEngineProfile_new() }) }
    pub fn listAllPermissions(&self) -> Vec<QWebEnginePermission> { if !alive(self.0) { return Vec::new(); } take_list(unsafe { q_QWebEngineProfile_listAllPermissions(self.0) }).into_iter().map(QWebEnginePermission).collect() }
    pub fn clearHttpCache(&self) { if !alive(self.0) { return (); } unsafe { q_QWebEngineProfile_clearHttpCache(self.0); } }
    pub fn cookieStore(&self) -> QWebEngineCookieStore { if !alive(self.0) { return QWebEngineCookieStore(null_mut()); } QWebEngineCookieStore(unsafe { q_QWebEngineProfile_cookieStore(self.0) }) }
    pub fn scripts(&self) -> QWebEngineScriptCollection { if !alive(self.0) { return QWebEngineScriptCollection(null_mut()); } QWebEngineScriptCollection(unsafe { q_QWebEngineProfile_scripts(self.0) }) }
    pub fn settings(&self) -> QWebEngineSettings { if !alive(self.0) { return QWebEngineSettings(null_mut()); } QWebEngineSettings(unsafe { q_QWebEngineProfile_settings(self.0) }) }
    pub fn clearAllVisitedLinks(&self) { if !alive(self.0) { return (); } unsafe { q_QWebEngineProfile_clearAllVisitedLinks(self.0); } }
    pub fn httpUserAgent(&self) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QWebEngineProfile_httpUserAgent(self.0) }) }
    pub fn isOffTheRecord(&self) -> bool { if !alive(self.0) { return false; } unsafe { q_QWebEngineProfile_isOffTheRecord(self.0) != 0 } }
    pub fn new_Object(a0: impl Ptr<QObject>) -> QWebEngineProfile { QWebEngineProfile(unsafe { q_QWebEngineProfile_new_Object(a0.p()) }) }
    pub fn new_s(a0: &str) -> QWebEngineProfile { QWebEngineProfile(unsafe { q_QWebEngineProfile_new_s(a0.as_ptr(), a0.len()) }) }
    pub fn setPersistentPermissionsPolicy(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QWebEngineProfile_setPersistentPermissionsPolicy(self.0, a0); } }
    pub fn setSpellCheckEnabled(&self, a0: bool) { if !alive(self.0) { return (); } unsafe { q_QWebEngineProfile_setSpellCheckEnabled(self.0, a0 as i32); } }
    pub fn setSpellCheckLanguages(&self, a0: &[&str]) { if !alive(self.0) { return (); } let a0 = a0.join("\0"); unsafe { q_QWebEngineProfile_setSpellCheckLanguages(self.0, a0.as_ptr(), a0.len()); } }
    pub fn setHttpCacheMaximumSize(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QWebEngineProfile_setHttpCacheMaximumSize(self.0, a0); } }
    pub fn setPersistentCookiesPolicy(&self, a0: i64) { if !alive(self.0) { return (); } unsafe { q_QWebEngineProfile_setPersistentCookiesPolicy(self.0, a0); } }
    pub fn setHttpUserAgent(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QWebEngineProfile_setHttpUserAgent(self.0, a0.as_ptr(), a0.len()); } }
    pub fn setCachePath(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QWebEngineProfile_setCachePath(self.0, a0.as_ptr(), a0.len()); } }
    pub fn setPersistentStoragePath(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QWebEngineProfile_setPersistentStoragePath(self.0, a0.as_ptr(), a0.len()); } }
    pub fn new_s_Object(a0: &str, a1: impl Ptr<QObject>) -> QWebEngineProfile { QWebEngineProfile(unsafe { q_QWebEngineProfile_new_s_Object(a0.as_ptr(), a0.len(), a1.p()) }) }
    pub fn on_downloadRequested(&self, f: impl Fn(QWebEngineDownloadRequest) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(QWebEngineDownloadRequest(a[0] as P)) }); unsafe { q_QWebEngineProfile_on_downloadRequested(self.0, null_mut(), d, c, r) } }
}

pub struct QWebEngineScript(pub P);
impl Clone for QWebEngineScript { fn clone(&self) -> Self { if self.0.is_null() { return QWebEngineScript(null_mut()); } QWebEngineScript(unsafe { q_QWebEngineScript_clone(self.0) }) } }
impl Drop for QWebEngineScript { fn drop(&mut self) { if !self.0.is_null() { unsafe { q_QWebEngineScript_drop(self.0) } } } }
impl QWebEngineScript { fn lend(self) -> QWebEngineScript { let c = self.clone(); std::mem::forget(self); c } }
impl Ptr<QWebEngineScript> for &QWebEngineScript { fn p(&self) -> P { self.0 } }

impl QWebEngineScript {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QWebEngineScript { QWebEngineScript(null_mut()) }
    pub fn new() -> QWebEngineScript { QWebEngineScript(unsafe { q_QWebEngineScript_new() }) }
    pub fn name(&self) -> String { if self.0.is_null() { return String::new(); } take_str(unsafe { q_QWebEngineScript_name(self.0) }) }
    pub fn new_WebEngineScript(a0: &QWebEngineScript) -> QWebEngineScript { QWebEngineScript(unsafe { q_QWebEngineScript_new_WebEngineScript(a0.0) }) }
    pub fn swap(&self, a0: &QWebEngineScript) { if self.0.is_null() { return (); } unsafe { q_QWebEngineScript_swap(self.0, a0.0); } }
    pub fn setRunsOnSubFrames(&self, a0: bool) { if self.0.is_null() { return (); } unsafe { q_QWebEngineScript_setRunsOnSubFrames(self.0, a0 as i32); } }
    pub fn setWorldId(&self, a0: i64) { if self.0.is_null() { return (); } unsafe { q_QWebEngineScript_setWorldId(self.0, a0); } }
    pub fn setInjectionPoint(&self, a0: i64) { if self.0.is_null() { return (); } unsafe { q_QWebEngineScript_setInjectionPoint(self.0, a0); } }
    pub fn setSourceCode(&self, a0: &str) { if self.0.is_null() { return (); } unsafe { q_QWebEngineScript_setSourceCode(self.0, a0.as_ptr(), a0.len()); } }
    pub fn setName(&self, a0: &str) { if self.0.is_null() { return (); } unsafe { q_QWebEngineScript_setName(self.0, a0.as_ptr(), a0.len()); } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QWebEngineScriptCollection(pub P);
impl Ptr<QWebEngineScriptCollection> for QWebEngineScriptCollection { fn p(&self) -> P { self.0 } }
impl Ptr<QWebEngineScriptCollection> for &QWebEngineScriptCollection { fn p(&self) -> P { self.0 } }
impl Default for QWebEngineScriptCollection { fn default() -> Self { QWebEngineScriptCollection(null_mut()) } }

impl QWebEngineScriptCollection {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QWebEngineScriptCollection { QWebEngineScriptCollection(null_mut()) }
    pub fn clear(&self) { if self.0.is_null() { return (); } unsafe { q_QWebEngineScriptCollection_clear(self.0); } }
    pub fn count(&self) -> i64 { if self.0.is_null() { return 0; } unsafe { q_QWebEngineScriptCollection_count(self.0) } }
    pub fn isEmpty(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QWebEngineScriptCollection_isEmpty(self.0) != 0 } }
    pub fn find(&self, a0: &str) -> Vec<QWebEngineScript> { if self.0.is_null() { return Vec::new(); } take_list(unsafe { q_QWebEngineScriptCollection_find(self.0, a0.as_ptr(), a0.len()) }).into_iter().map(QWebEngineScript).collect() }
    pub fn remove(&self, a0: &QWebEngineScript) -> bool { if self.0.is_null() { return false; } unsafe { q_QWebEngineScriptCollection_remove(self.0, a0.0) != 0 } }
    pub fn insert(&self, a0: &QWebEngineScript) { if self.0.is_null() { return (); } unsafe { q_QWebEngineScriptCollection_insert(self.0, a0.0); } }
    pub fn contains(&self, a0: &QWebEngineScript) -> bool { if self.0.is_null() { return false; } unsafe { q_QWebEngineScriptCollection_contains(self.0, a0.0) != 0 } }
    pub fn delete(self) { if !self.0.is_null() { unsafe { q_QWebEngineScriptCollection_delete(self.0) } } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QWebEngineSettings(pub P);
impl Ptr<QWebEngineSettings> for QWebEngineSettings { fn p(&self) -> P { self.0 } }
impl Ptr<QWebEngineSettings> for &QWebEngineSettings { fn p(&self) -> P { self.0 } }
impl Default for QWebEngineSettings { fn default() -> Self { QWebEngineSettings(null_mut()) } }

impl QWebEngineSettings {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QWebEngineSettings { QWebEngineSettings(null_mut()) }
    pub fn testAttribute(&self, a0: i64) -> bool { if self.0.is_null() { return false; } unsafe { q_QWebEngineSettings_testAttribute(self.0, a0) != 0 } }
    pub fn setAttribute(&self, a0: i64, a1: bool) { if self.0.is_null() { return (); } unsafe { q_QWebEngineSettings_setAttribute(self.0, a0, a1 as i32); } }
    pub fn delete(self) { if !self.0.is_null() { unsafe { q_QWebEngineSettings_delete(self.0) } } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QWebEngineUrlRequestInfo(pub P);
impl Ptr<QWebEngineUrlRequestInfo> for QWebEngineUrlRequestInfo { fn p(&self) -> P { self.0 } }
impl Ptr<QWebEngineUrlRequestInfo> for &QWebEngineUrlRequestInfo { fn p(&self) -> P { self.0 } }
impl Default for QWebEngineUrlRequestInfo { fn default() -> Self { QWebEngineUrlRequestInfo(null_mut()) } }

impl QWebEngineUrlRequestInfo {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QWebEngineUrlRequestInfo { QWebEngineUrlRequestInfo(null_mut()) }
    pub fn isDownload(&self) -> bool { if self.0.is_null() { return false; } unsafe { q_QWebEngineUrlRequestInfo_isDownload(self.0) != 0 } }
    pub fn requestUrl(&self) -> QUrl { if self.0.is_null() { return QUrl(null_mut()); } QUrl(unsafe { q_QWebEngineUrlRequestInfo_requestUrl(self.0) }) }
    pub fn setHttpHeader(&self, a0: &[u8], a1: &[u8]) { if self.0.is_null() { return (); } unsafe { q_QWebEngineUrlRequestInfo_setHttpHeader(self.0, a0.as_ptr(), a0.len(), a1.as_ptr(), a1.len()); } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct QWebEngineView(pub P);
impl Ptr<QWebEngineView> for QWebEngineView { fn p(&self) -> P { self.0 } }
impl Ptr<QWebEngineView> for &QWebEngineView { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for QWebEngineView { fn p(&self) -> P { self.0 } }
impl Ptr<QWidget> for &QWebEngineView { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for QWebEngineView { fn p(&self) -> P { self.0 } }
impl Ptr<QObject> for &QWebEngineView { fn p(&self) -> P { self.0 } }
impl Default for QWebEngineView { fn default() -> Self { QWebEngineView(null_mut()) } }

impl std::ops::Deref for QWebEngineView { type Target = QWidget; fn deref(&self) -> &QWidget { unsafe { &*(self as *const QWebEngineView as *const QWidget) } } }

impl QWebEngineView {
    pub fn is_null(&self) -> bool { self.0.is_null() }
    pub fn null() -> QWebEngineView { QWebEngineView(null_mut()) }
    pub fn new() -> QWebEngineView { QWebEngineView(unsafe { q_QWebEngineView_new() }) }
    pub fn reload(&self) { if !alive(self.0) { return (); } unsafe { q_QWebEngineView_reload(self.0); } }
    pub fn back(&self) { if !alive(self.0) { return (); } unsafe { q_QWebEngineView_back(self.0); } }
    pub fn stop(&self) { if !alive(self.0) { return (); } unsafe { q_QWebEngineView_stop(self.0); } }
    pub fn icon(&self) -> QIcon { if !alive(self.0) { return QIcon(null_mut()); } QIcon(unsafe { q_QWebEngineView_icon(self.0) }) }
    pub fn settings(&self) -> QWebEngineSettings { if !alive(self.0) { return QWebEngineSettings(null_mut()); } QWebEngineSettings(unsafe { q_QWebEngineView_settings(self.0) }) }
    pub fn sizeHint(&self) -> QSize { if !alive(self.0) { return QSize(null_mut()); } QSize(unsafe { q_QWebEngineView_sizeHint(self.0) }) }
    pub fn zoomFactor(&self) -> f64 { if !alive(self.0) { return 0.0; } unsafe { q_QWebEngineView_zoomFactor(self.0) } }
    pub fn selectedText(&self) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QWebEngineView_selectedText(self.0) }) }
    pub fn url(&self) -> QUrl { if !alive(self.0) { return QUrl(null_mut()); } QUrl(unsafe { q_QWebEngineView_url(self.0) }) }
    pub fn title(&self) -> String { if !alive(self.0) { return String::new(); } take_str(unsafe { q_QWebEngineView_title(self.0) }) }
    pub fn history(&self) -> QWebEngineHistory { if !alive(self.0) { return QWebEngineHistory(null_mut()); } QWebEngineHistory(unsafe { q_QWebEngineView_history(self.0) }) }
    pub fn page(&self) -> QWebEnginePage { if !alive(self.0) { return QWebEnginePage(null_mut()); } QWebEnginePage(unsafe { q_QWebEngineView_page(self.0) }) }
    pub fn new_WebEnginePage(a0: impl Ptr<QWebEnginePage>) -> QWebEngineView { QWebEngineView(unsafe { q_QWebEngineView_new_WebEnginePage(a0.p()) }) }
    pub fn new_WebEngineProfile(a0: impl Ptr<QWebEngineProfile>) -> QWebEngineView { QWebEngineView(unsafe { q_QWebEngineView_new_WebEngineProfile(a0.p()) }) }
    pub fn new_Widget(a0: impl Ptr<QWidget>) -> QWebEngineView { QWebEngineView(unsafe { q_QWebEngineView_new_Widget(a0.p()) }) }
    pub fn print(&self, a0: impl Ptr<QPrinter>) { if !alive(self.0) { return (); } unsafe { q_QWebEngineView_print(self.0, a0.p()); } }
    pub fn printToPdf(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QWebEngineView_printToPdf(self.0, a0.as_ptr(), a0.len()); } }
    pub fn printToPdf_cb(&self, a0: impl Fn(Vec<u8>) + 'static) { if !alive(self.0) { return (); } let (d0, f0, r0) = pack_cb(move |a: &[u64]| { let _ = a; a0(peek_bytes(a[0] as P)) }); unsafe { q_QWebEngineView_printToPdf_cb(self.0, d0, f0, r0); } }
    pub fn forPage(a0: impl Ptr<QWebEnginePage>) -> QWebEngineView { QWebEngineView(unsafe { q_QWebEngineView_forPage(a0.p()) }) }
    pub fn setZoomFactor(&self, a0: f64) { if !alive(self.0) { return (); } unsafe { q_QWebEngineView_setZoomFactor(self.0, a0); } }
    pub fn setUrl(&self, a0: &QUrl) { if !alive(self.0) { return (); } unsafe { q_QWebEngineView_setUrl(self.0, a0.0); } }
    pub fn setHtml(&self, a0: &str) { if !alive(self.0) { return (); } unsafe { q_QWebEngineView_setHtml(self.0, a0.as_ptr(), a0.len()); } }
    pub fn load(&self, a0: &QUrl) { if !alive(self.0) { return (); } unsafe { q_QWebEngineView_load(self.0, a0.0); } }
    pub fn load_WebEngineHttpRequest(&self, a0: &QWebEngineHttpRequest) { if !alive(self.0) { return (); } unsafe { q_QWebEngineView_load_WebEngineHttpRequest(self.0, a0.0); } }
    pub fn setPage(&self, a0: impl Ptr<QWebEnginePage>) { if !alive(self.0) { return (); } unsafe { q_QWebEngineView_setPage(self.0, a0.p()); } }
    pub fn new_WebEnginePage_Widget(a0: impl Ptr<QWebEnginePage>, a1: impl Ptr<QWidget>) -> QWebEngineView { QWebEngineView(unsafe { q_QWebEngineView_new_WebEnginePage_Widget(a0.p(), a1.p()) }) }
    pub fn new_WebEngineProfile_Widget(a0: impl Ptr<QWebEngineProfile>, a1: impl Ptr<QWidget>) -> QWebEngineView { QWebEngineView(unsafe { q_QWebEngineView_new_WebEngineProfile_Widget(a0.p(), a1.p()) }) }
    pub fn setHtml_s_Url(&self, a0: &str, a1: &QUrl) { if !alive(self.0) { return (); } unsafe { q_QWebEngineView_setHtml_s_Url(self.0, a0.as_ptr(), a0.len(), a1.0); } }
    pub fn on_printFinished(&self, f: impl Fn(bool) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(a[0] != 0) }); unsafe { q_QWebEngineView_on_printFinished(self.0, null_mut(), d, c, r) } }
    pub fn on_pdfPrintingFinished(&self, f: impl Fn(String, bool) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(peek_str(a[0] as P), a[1] != 0) }); unsafe { q_QWebEngineView_on_pdfPrintingFinished(self.0, null_mut(), d, c, r) } }
    pub fn on_renderProcessTerminated(&self, f: impl Fn(i64, i64) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(a[0] as i64, a[1] as i64) }); unsafe { q_QWebEngineView_on_renderProcessTerminated(self.0, null_mut(), d, c, r) } }
    pub fn on_iconChanged(&self, f: impl Fn(QIcon) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(QIcon(a[0] as P).lend()) }); unsafe { q_QWebEngineView_on_iconChanged(self.0, null_mut(), d, c, r) } }
    pub fn on_urlChanged(&self, f: impl Fn(QUrl) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(QUrl(a[0] as P).lend()) }); unsafe { q_QWebEngineView_on_urlChanged(self.0, null_mut(), d, c, r) } }
    pub fn on_titleChanged(&self, f: impl Fn(String) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(peek_str(a[0] as P)) }); unsafe { q_QWebEngineView_on_titleChanged(self.0, null_mut(), d, c, r) } }
    pub fn on_loadFinished(&self, f: impl Fn(bool) + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f(a[0] != 0) }); unsafe { q_QWebEngineView_on_loadFinished(self.0, null_mut(), d, c, r) } }
    pub fn on_loadStarted(&self, f: impl Fn() + 'static) { if !alive(self.0) { return; } let (d, c, r) = pack_cb(move |a: &[u64]| { let _ = a; f() }); unsafe { q_QWebEngineView_on_loadStarted(self.0, null_mut(), d, c, r) } }
    /// Przesłonięcie `closeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_closeEvent(&self, f: impl Fn(QCloseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QCloseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWebEngineView_v_closeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().closeEvent(…)`.
    pub fn base_closeEvent(&self, a0: impl Ptr<QCloseEvent>) { unsafe { q_QWebEngineView_v_closeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dropEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dropEvent(&self, f: impl Fn(QDropEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDropEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWebEngineView_v_dropEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dropEvent(…)`.
    pub fn base_dropEvent(&self, a0: impl Ptr<QDropEvent>) { unsafe { q_QWebEngineView_v_dropEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragMoveEvent(&self, f: impl Fn(QDragMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWebEngineView_v_dragMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragMoveEvent(…)`.
    pub fn base_dragMoveEvent(&self, a0: impl Ptr<QDragMoveEvent>) { unsafe { q_QWebEngineView_v_dragMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragLeaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragLeaveEvent(&self, f: impl Fn(QDragLeaveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragLeaveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWebEngineView_v_dragLeaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragLeaveEvent(…)`.
    pub fn base_dragLeaveEvent(&self, a0: impl Ptr<QDragLeaveEvent>) { unsafe { q_QWebEngineView_v_dragLeaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `dragEnterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_dragEnterEvent(&self, f: impl Fn(QDragEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QDragEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWebEngineView_v_dragEnterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().dragEnterEvent(…)`.
    pub fn base_dragEnterEvent(&self, a0: impl Ptr<QDragEnterEvent>) { unsafe { q_QWebEngineView_v_dragEnterEvent(self.0, a0.p()); } }
    /// Przesłonięcie `hideEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_hideEvent(&self, f: impl Fn(QHideEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QHideEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWebEngineView_v_hideEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().hideEvent(…)`.
    pub fn base_hideEvent(&self, a0: impl Ptr<QHideEvent>) { unsafe { q_QWebEngineView_v_hideEvent(self.0, a0.p()); } }
    /// Przesłonięcie `showEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_showEvent(&self, f: impl Fn(QShowEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QShowEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWebEngineView_v_showEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().showEvent(…)`.
    pub fn base_showEvent(&self, a0: impl Ptr<QShowEvent>) { unsafe { q_QWebEngineView_v_showEvent(self.0, a0.p()); } }
    /// Przesłonięcie `event` (jak metoda w podklasie w Pythonie).
    pub fn set_event(&self, f: impl Fn(QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); r as u64 }); unsafe { q_QWebEngineView_v_event_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().event(…)`.
    pub fn base_event(&self, a0: impl Ptr<QEvent>) -> bool { unsafe { q_QWebEngineView_v_event(self.0, a0.p()) != 0 } }
    /// Przesłonięcie `contextMenuEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_contextMenuEvent(&self, f: impl Fn(QContextMenuEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QContextMenuEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWebEngineView_v_contextMenuEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().contextMenuEvent(…)`.
    pub fn base_contextMenuEvent(&self, a0: impl Ptr<QContextMenuEvent>) { unsafe { q_QWebEngineView_v_contextMenuEvent(self.0, a0.p()); } }
    /// Przesłonięcie `createWindow` (jak metoda w podklasie w Pythonie).
    pub fn set_createWindow(&self, f: impl Fn(i64) -> QWebEngineView + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(a[0] as i64); r.0 as u64 }); unsafe { q_QWebEngineView_v_createWindow_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().createWindow(…)`.
    pub fn base_createWindow(&self, a0: i64) -> QWebEngineView { QWebEngineView(unsafe { q_QWebEngineView_v_createWindow(self.0, a0) }) }
    /// Przesłonięcie `sizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_sizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QWebEngineView_v_sizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().sizeHint(…)`.
    pub fn base_sizeHint(&self) -> QSize { QSize(unsafe { q_QWebEngineView_v_sizeHint(self.0) }) }
    /// Przesłonięcie `changeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_changeEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWebEngineView_v_changeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().changeEvent(…)`.
    pub fn base_changeEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QWebEngineView_v_changeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `resizeEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_resizeEvent(&self, f: impl Fn(QResizeEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QResizeEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWebEngineView_v_resizeEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().resizeEvent(…)`.
    pub fn base_resizeEvent(&self, a0: impl Ptr<QResizeEvent>) { unsafe { q_QWebEngineView_v_resizeEvent(self.0, a0.p()); } }
    /// Przesłonięcie `moveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_moveEvent(&self, f: impl Fn(QMoveEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMoveEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWebEngineView_v_moveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().moveEvent(…)`.
    pub fn base_moveEvent(&self, a0: impl Ptr<QMoveEvent>) { unsafe { q_QWebEngineView_v_moveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `paintEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_paintEvent(&self, f: impl Fn(QPaintEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QPaintEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWebEngineView_v_paintEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().paintEvent(…)`.
    pub fn base_paintEvent(&self, a0: impl Ptr<QPaintEvent>) { unsafe { q_QWebEngineView_v_paintEvent(self.0, a0.p()); } }
    /// Przesłonięcie `leaveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_leaveEvent(&self, f: impl Fn(QEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWebEngineView_v_leaveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().leaveEvent(…)`.
    pub fn base_leaveEvent(&self, a0: impl Ptr<QEvent>) { unsafe { q_QWebEngineView_v_leaveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `enterEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_enterEvent(&self, f: impl Fn(QEnterEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QEnterEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWebEngineView_v_enterEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().enterEvent(…)`.
    pub fn base_enterEvent(&self, a0: impl Ptr<QEnterEvent>) { unsafe { q_QWebEngineView_v_enterEvent(self.0, a0.p()); } }
    /// Przesłonięcie `keyPressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_keyPressEvent(&self, f: impl Fn(QKeyEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QKeyEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWebEngineView_v_keyPressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().keyPressEvent(…)`.
    pub fn base_keyPressEvent(&self, a0: impl Ptr<QKeyEvent>) { unsafe { q_QWebEngineView_v_keyPressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `wheelEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_wheelEvent(&self, f: impl Fn(QWheelEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QWheelEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWebEngineView_v_wheelEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().wheelEvent(…)`.
    pub fn base_wheelEvent(&self, a0: impl Ptr<QWheelEvent>) { unsafe { q_QWebEngineView_v_wheelEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseMoveEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseMoveEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWebEngineView_v_mouseMoveEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseMoveEvent(…)`.
    pub fn base_mouseMoveEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QWebEngineView_v_mouseMoveEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseDoubleClickEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseDoubleClickEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWebEngineView_v_mouseDoubleClickEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseDoubleClickEvent(…)`.
    pub fn base_mouseDoubleClickEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QWebEngineView_v_mouseDoubleClickEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mouseReleaseEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mouseReleaseEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWebEngineView_v_mouseReleaseEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mouseReleaseEvent(…)`.
    pub fn base_mouseReleaseEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QWebEngineView_v_mouseReleaseEvent(self.0, a0.p()); } }
    /// Przesłonięcie `mousePressEvent` (jak metoda w podklasie w Pythonie).
    pub fn set_mousePressEvent(&self, f: impl Fn(QMouseEvent) + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QMouseEvent(a[0] as P)); { let _ = r; 0 } }); unsafe { q_QWebEngineView_v_mousePressEvent_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().mousePressEvent(…)`.
    pub fn base_mousePressEvent(&self, a0: impl Ptr<QMouseEvent>) { unsafe { q_QWebEngineView_v_mousePressEvent(self.0, a0.p()); } }
    /// Przesłonięcie `minimumSizeHint` (jak metoda w podklasie w Pythonie).
    pub fn set_minimumSizeHint(&self, f: impl Fn() -> QSize + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(); { let p = r.0 as u64; std::mem::forget(r); p } }); unsafe { q_QWebEngineView_v_minimumSizeHint_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().minimumSizeHint(…)`.
    pub fn base_minimumSizeHint(&self) -> QSize { QSize(unsafe { q_QWebEngineView_v_minimumSizeHint(self.0) }) }
    /// Przesłonięcie `eventFilter` (jak metoda w podklasie w Pythonie).
    pub fn set_eventFilter(&self, f: impl Fn(QObject, QEvent) -> bool + 'static) { let (d, c, r) = pack_cr(move |a: &[u64]| { let _ = a; let r = f(QObject(a[0] as P), QEvent(a[1] as P)); r as u64 }); unsafe { q_QWebEngineView_v_eventFilter_set(self.0, d, c, r) } }
    /// Wersja Qt: `super().eventFilter(…)`.
    pub fn base_eventFilter(&self, a0: impl Ptr<QObject>, a1: impl Ptr<QEvent>) -> bool { unsafe { q_QWebEngineView_v_eventFilter(self.0, a0.p(), a1.p()) != 0 } }
}

/// Wyliczenia klasy Qt.
pub mod Qt {
    pub mod AlignmentFlag { pub const AlignLeft: i64 = 1; pub const AlignRight: i64 = 2; pub const AlignHCenter: i64 = 4; pub const AlignAbsolute: i64 = 16; pub const AlignTop: i64 = 32; pub const AlignBottom: i64 = 64; pub const AlignVCenter: i64 = 128; pub const AlignCenter: i64 = 132; }
    pub mod ApplicationState { pub const ApplicationActive: i64 = 4; }
    pub mod AspectRatioMode { pub const IgnoreAspectRatio: i64 = 0; pub const KeepAspectRatio: i64 = 1; pub const KeepAspectRatioByExpanding: i64 = 2; }
    pub mod BrushStyle { pub const NoBrush: i64 = 0; }
    pub mod CheckState { pub const Unchecked: i64 = 0; pub const Checked: i64 = 2; }
    pub mod ContextMenuPolicy { pub const CustomContextMenu: i64 = 3; }
    pub mod CursorShape { pub const CrossCursor: i64 = 2; pub const WaitCursor: i64 = 3; pub const SizeVerCursor: i64 = 5; pub const SizeHorCursor: i64 = 6; pub const SizeBDiagCursor: i64 = 7; pub const SizeFDiagCursor: i64 = 8; pub const PointingHandCursor: i64 = 13; }
    pub mod DateFormat { pub const ISODate: i64 = 1; }
    pub mod DropAction { pub const MoveAction: i64 = 2; }
    pub mod Edge { pub const TopEdge: i64 = 1; pub const LeftEdge: i64 = 2; pub const RightEdge: i64 = 4; pub const BottomEdge: i64 = 8; }
    pub mod FillRule { pub const WindingFill: i64 = 1; }
    pub mod FocusPolicy { pub const NoFocus: i64 = 0; }
    pub mod GlobalColor { pub const red: i64 = 7; pub const green: i64 = 8; pub const blue: i64 = 9; pub const transparent: i64 = 19; }
    pub mod ItemDataRole { pub const DisplayRole: i64 = 0; pub const DecorationRole: i64 = 1; pub const FontRole: i64 = 6; pub const ForegroundRole: i64 = 9; pub const UserRole: i64 = 256; }
    pub mod ItemFlag { pub const NoItemFlags: i64 = 0; pub const ItemIsUserCheckable: i64 = 16; pub const ItemIsEnabled: i64 = 32; }
    pub mod Key { pub const Key_Escape: i64 = 16777216; pub const Key_Return: i64 = 16777220; pub const Key_Enter: i64 = 16777221; pub const Key_Up: i64 = 16777235; pub const Key_Down: i64 = 16777237; }
    pub mod KeyboardModifier { pub const NoModifier: i64 = 0; pub const ControlModifier: i64 = 67108864; }
    pub mod LayoutDirection { pub const LeftToRight: i64 = 0; pub const RightToLeft: i64 = 1; }
    pub mod MouseButton { pub const NoButton: i64 = 0; pub const LeftButton: i64 = 1; pub const MiddleButton: i64 = 4; }
    pub mod Orientation { pub const Horizontal: i64 = 1; pub const Vertical: i64 = 2; }
    pub mod PenCapStyle { pub const RoundCap: i64 = 32; }
    pub mod PenJoinStyle { pub const RoundJoin: i64 = 128; }
    pub mod PenStyle { pub const NoPen: i64 = 0; pub const SolidLine: i64 = 1; pub const DashLine: i64 = 2; }
    pub mod ScrollBarPolicy { pub const ScrollBarAlwaysOff: i64 = 1; }
    pub mod ShortcutContext { pub const WidgetShortcut: i64 = 0; }
    pub mod TextElideMode { pub const ElideRight: i64 = 1; }
    pub mod TextFlag { pub const TextWordWrap: i64 = 4096; }
    pub mod TextFormat { pub const PlainText: i64 = 0; pub const RichText: i64 = 1; }
    pub mod TextInteractionFlag { pub const NoTextInteraction: i64 = 0; pub const TextSelectableByMouse: i64 = 1; }
    pub mod TimerType { pub const PreciseTimer: i64 = 0; }
    pub mod ToolButtonStyle { pub const ToolButtonTextBesideIcon: i64 = 2; pub const ToolButtonTextUnderIcon: i64 = 3; }
    pub mod TransformationMode { pub const SmoothTransformation: i64 = 1; }
    pub mod WidgetAttribute { pub const WA_NoSystemBackground: i64 = 9; pub const WA_TransparentForMouseEvents: i64 = 51; pub const WA_DeleteOnClose: i64 = 55; pub const WA_Hover: i64 = 74; pub const WA_StyledBackground: i64 = 93; pub const WA_ShowWithoutActivating: i64 = 98; pub const WA_TranslucentBackground: i64 = 120; }
    pub mod WindowState { pub const WindowMaximized: i64 = 2; }
    pub mod WindowType { pub const Window: i64 = 1; pub const Dialog: i64 = 3; pub const Popup: i64 = 9; pub const Tool: i64 = 11; pub const ToolTip: i64 = 13; pub const FramelessWindowHint: i64 = 2048; pub const WindowStaysOnTopHint: i64 = 262144; pub const WindowDoesNotAcceptFocus: i64 = 2097152; pub const NoDropShadowWindowHint: i64 = 1073741824; }
}

/// Wyliczenia klasy QAbstractAnimation.
pub mod QAbstractAnimationE {
    pub mod State { pub const Stopped: i64 = 0; pub const Running: i64 = 2; }
}

/// Wyliczenia klasy QEvent.
pub mod QEventE {
    pub mod Type { pub const MouseButtonRelease: i64 = 3; pub const KeyPress: i64 = 6; pub const KeyRelease: i64 = 7; pub const FocusOut: i64 = 9; pub const Enter: i64 = 10; pub const Leave: i64 = 11; pub const Resize: i64 = 14; pub const Show: i64 = 17; pub const ParentChange: i64 = 21; pub const DragEnter: i64 = 60; pub const DragMove: i64 = 61; pub const Drop: i64 = 63; pub const ChildAdded: i64 = 68; pub const Polish: i64 = 75; pub const WindowStateChange: i64 = 105; pub const ToolTip: i64 = 110; }
}

/// Wyliczenia klasy QEasingCurve.
pub mod QEasingCurveE {
    pub mod Type { pub const Linear: i64 = 0; pub const OutCubic: i64 = 6; pub const InOutCubic: i64 = 7; pub const InOutSine: i64 = 19; }
}

/// Wyliczenia klasy QLibraryInfo.
pub mod QLibraryInfoE {
    pub mod LibraryPath { pub const DataPath: i64 = 9; }
}

/// Wyliczenia klasy QLocale.
pub mod QLocaleE {
    pub mod Language { pub const C: i64 = 1; pub const Polish: i64 = 230; }
}

/// Wyliczenia klasy QUrl.
pub mod QUrlE {
    pub mod UrlFormattingOption { pub const RemoveFragment: i64 = 128; }
}

/// Wyliczenia klasy QGradient.
pub mod QGradientE {
    pub mod Type {  }
}

/// Wyliczenia klasy QFont.
pub mod QFontE {
    pub mod SpacingType { pub const AbsoluteSpacing: i64 = 1; }
    pub mod Stretch {  }
    pub mod Weight { pub const Light: i64 = 300; pub const Normal: i64 = 400; pub const DemiBold: i64 = 600; pub const Bold: i64 = 700; pub const ExtraBold: i64 = 800; }
}

/// Wyliczenia klasy QIcon.
pub mod QIconE {
    pub mod State {  }
}

/// Wyliczenia klasy QImage.
pub mod QImageE {
    pub mod Format { pub const Format_ARGB32_Premultiplied: i64 = 6; pub const Format_RGBA8888: i64 = 17; }
}

/// Wyliczenia klasy QPainter.
pub mod QPainterE {
    pub mod RenderHint { pub const Antialiasing: i64 = 1; pub const SmoothPixmapTransform: i64 = 4; }
}

/// Wyliczenia klasy QPalette.
pub mod QPaletteE {
    pub mod ColorRole { pub const WindowText: i64 = 0; pub const Light: i64 = 2; pub const Window: i64 = 10; pub const Link: i64 = 14; }
}

/// Wyliczenia klasy QTextDocument.
pub mod QTextDocumentE {
    pub mod FindFlag { pub const FindBackward: i64 = 1; }
}

/// Wyliczenia klasy QFrame.
pub mod QFrameE {
    pub mod Shape { pub const NoFrame: i64 = 0; }
}

/// Wyliczenia klasy QAbstractScrollArea.
pub mod QAbstractScrollAreaE {
    pub mod SizeAdjustPolicy {  }
}

/// Wyliczenia klasy QAbstractItemView.
pub mod QAbstractItemViewE {
    pub mod DragDropMode { pub const InternalMove: i64 = 4; }
    pub mod ScrollMode { pub const ScrollPerPixel: i64 = 1; }
    pub mod SelectionMode { pub const ExtendedSelection: i64 = 3; }
    pub mod State {  }
}

/// Wyliczenia klasy QDialog.
pub mod QDialogE {
    pub mod DialogCode { pub const Accepted: i64 = 1; }
}

/// Wyliczenia klasy QComboBox.
pub mod QComboBoxE {
    pub mod SizeAdjustPolicy { pub const AdjustToMinimumContentsLengthWithIcon: i64 = 2; }
}

/// Wyliczenia klasy QStyle.
pub mod QStyleE {
    pub mod StateFlag { pub const State_MouseOver: i64 = 8192; pub const State_Selected: i64 = 32768; }
    pub mod SubElement { pub const SE_TabBarTabText: i64 = 50; }
}

/// Wyliczenia klasy QDialogButtonBox.
pub mod QDialogButtonBoxE {
    pub mod ButtonRole { pub const AcceptRole: i64 = 0; pub const RejectRole: i64 = 1; }
    pub mod StandardButton { pub const NoButton: i64 = 0; pub const Ok: i64 = 1024; pub const Save: i64 = 2048; pub const Yes: i64 = 16384; pub const Cancel: i64 = 4194304; }
}

/// Wyliczenia klasy QFileDialog.
pub mod QFileDialogE {
    pub mod ViewMode {  }
}

/// Wyliczenia klasy QHeaderView.
pub mod QHeaderViewE {
    pub mod ResizeMode { pub const Fixed: i64 = 2; pub const Stretch: i64 = 1; pub const ResizeToContents: i64 = 3; }
}

/// Wyliczenia klasy QLineEdit.
pub mod QLineEditE {
    pub mod ActionPosition { pub const LeadingPosition: i64 = 0; }
    pub mod EchoMode { pub const Normal: i64 = 0; pub const Password: i64 = 2; }
}

/// Wyliczenia klasy QListView.
pub mod QListViewE {
    pub mod Movement { pub const Static: i64 = 0; pub const Snap: i64 = 2; }
    pub mod ResizeMode { pub const Fixed: i64 = 0; pub const Adjust: i64 = 1; }
    pub mod ViewMode { pub const IconMode: i64 = 1; }
}

/// Wyliczenia klasy QMessageBox.
pub mod QMessageBoxE {
    pub mod ButtonRole { pub const AcceptRole: i64 = 0; pub const RejectRole: i64 = 1; }
    pub mod StandardButton { pub const NoButton: i64 = 0; pub const Ok: i64 = 1024; pub const Save: i64 = 2048; pub const Yes: i64 = 16384; pub const Cancel: i64 = 4194304; }
}

/// Wyliczenia klasy QSizePolicy.
pub mod QSizePolicyE {
    pub mod Policy { pub const Fixed: i64 = 0; pub const Minimum: i64 = 1; pub const Maximum: i64 = 4; pub const Preferred: i64 = 5; pub const Expanding: i64 = 7; pub const Ignored: i64 = 13; }
}

/// Wyliczenia klasy QTabBar.
pub mod QTabBarE {
    pub mod ButtonPosition { pub const RightSide: i64 = 1; }
    pub mod Shape {  }
}

/// Wyliczenia klasy QToolButton.
pub mod QToolButtonE {
    pub mod ToolButtonPopupMode { pub const InstantPopup: i64 = 2; }
}

/// Wyliczenia klasy QNetworkReply.
pub mod QNetworkReplyE {
    pub mod NetworkError { pub const NoError: i64 = 0; }
}

/// Wyliczenia klasy QNetworkRequest.
pub mod QNetworkRequestE {
    pub mod Attribute { pub const HttpStatusCodeAttribute: i64 = 0; pub const RedirectPolicyAttribute: i64 = 22; }
    pub mod KnownHeaders { pub const ContentTypeHeader: i64 = 0; pub const UserAgentHeader: i64 = 7; }
    pub mod RedirectPolicy { pub const NoLessSafeRedirectPolicy: i64 = 1; }
}

/// Wyliczenia klasy QMediaMetaData.
pub mod QMediaMetaDataE {
    pub mod Key { pub const Title: i64 = 0; pub const Language: i64 = 6; pub const ContributingArtist: i64 = 20; pub const ThumbnailImage: i64 = 24; pub const CoverArtImage: i64 = 25; pub const Orientation: i64 = 26; }
}

/// Wyliczenia klasy QMediaPlayer.
pub mod QMediaPlayerE {
    pub mod MediaStatus { pub const EndOfMedia: i64 = 6; }
    pub mod PlaybackState { pub const PlayingState: i64 = 1; }
}

/// Wyliczenia klasy QPrinter.
pub mod QPrinterE {
    pub mod PrinterMode { pub const HighResolution: i64 = 2; }
}

/// Wyliczenia klasy QWebEngineCertificateError.
pub mod QWebEngineCertificateErrorE {
    pub mod Type { pub const Ok: i64 = 0; }
}

/// Wyliczenia klasy QWebEngineDownloadRequest.
pub mod QWebEngineDownloadRequestE {
    pub mod DownloadState { pub const DownloadRequested: i64 = 0; pub const DownloadInProgress: i64 = 1; pub const DownloadCompleted: i64 = 2; pub const DownloadCancelled: i64 = 3; pub const DownloadInterrupted: i64 = 4; }
    pub mod SavePageFormat { pub const SingleHtmlSaveFormat: i64 = 0; pub const MimeHtmlSaveFormat: i64 = 2; }
}

/// Wyliczenia klasy QWebEngineHttpRequest.
pub mod QWebEngineHttpRequestE {
    pub mod Method { pub const Post: i64 = 1; }
}

/// Wyliczenia klasy QWebEngineLoadingInfo.
pub mod QWebEngineLoadingInfoE {
    pub mod ErrorDomain { pub const CertificateErrorDomain: i64 = 3; }
    pub mod LoadStatus { pub const LoadStartedStatus: i64 = 0; pub const LoadFailedStatus: i64 = 3; }
}

/// Wyliczenia klasy QWebEnginePage.
pub mod QWebEnginePageE {
    pub mod FindFlag { pub const FindBackward: i64 = 1; }
    pub mod LifecycleState { pub const Active: i64 = 0; pub const Discarded: i64 = 2; }
    pub mod RenderProcessTerminationStatus { pub const NormalTerminationStatus: i64 = 0; }
    pub mod WebAction { pub const Back: i64 = 0; pub const Forward: i64 = 1; pub const Reload: i64 = 3; pub const Cut: i64 = 4; pub const Copy: i64 = 5; pub const Paste: i64 = 6; pub const Undo: i64 = 7; pub const Redo: i64 = 8; pub const SelectAll: i64 = 9; pub const PasteAndMatchStyle: i64 = 11; pub const OpenLinkInNewWindow: i64 = 13; pub const DownloadLinkToDisk: i64 = 16; pub const CopyImageToClipboard: i64 = 17; pub const CopyImageUrlToClipboard: i64 = 18; pub const DownloadImageToDisk: i64 = 19; pub const ToggleMediaControls: i64 = 21; pub const ToggleMediaPlayPause: i64 = 23; pub const InspectElement: i64 = 26; pub const ExitFullScreen: i64 = 27; pub const AlignLeft: i64 = 37; pub const AlignCenter: i64 = 38; pub const AlignRight: i64 = 39; }
    pub mod WebWindowType { pub const WebBrowserWindow: i64 = 0; pub const WebDialog: i64 = 2; }
}

/// Wyliczenia klasy QWebEnginePermission.
pub mod QWebEnginePermissionE {
    pub mod PermissionType { pub const Unsupported: i64 = 0; }
    pub mod State { pub const Granted: i64 = 2; pub const Denied: i64 = 3; }
}

/// Wyliczenia klasy QWebEngineProfile.
pub mod QWebEngineProfileE {
    pub mod PersistentCookiesPolicy { pub const ForcePersistentCookies: i64 = 2; }
    pub mod PersistentPermissionsPolicy { pub const StoreInMemory: i64 = 1; pub const StoreOnDisk: i64 = 2; }
}

/// Wyliczenia klasy QWebEngineScript.
pub mod QWebEngineScriptE {
    pub mod InjectionPoint { pub const DocumentReady: i64 = 1; pub const DocumentCreation: i64 = 2; }
    pub mod ScriptWorldId { pub const MainWorld: i64 = 0; pub const ApplicationWorld: i64 = 1; }
}

/// Wyliczenia klasy QWebEngineSettings.
pub mod QWebEngineSettingsE {
    pub mod WebAttribute { pub const PlaybackRequiresUserGesture: i64 = 26; pub const ForceDarkMode: i64 = 33; pub const BackForwardCacheEnabled: i64 = 37; }
}
