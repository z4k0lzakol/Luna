// Wygenerowane przez gen.py – nie edytować.
#include "most.h"

/*@QAbstractFileIconProvider_new*/ E void* q_QAbstractFileIconProvider_new() { return new QAbstractFileIconProvider(); }
/*@QAbstractFileIconProvider_type*/ E void* q_QAbstractFileIconProvider_type(void*self, void*a0) { return new QString(((QAbstractFileIconProvider*)self)->type(*(QFileInfo*)a0)); }
/*@QAbstractFileIconProvider_icon*/ E void* q_QAbstractFileIconProvider_icon(void*self, long long a0) { return new QIcon(((QAbstractFileIconProvider*)self)->icon(static_cast<QAbstractFileIconProvider::IconType>(a0))); }
/*@QAbstractFileIconProvider_icon_FileInfo*/ E void* q_QAbstractFileIconProvider_icon_FileInfo(void*self, void*a0) { return new QIcon(((QAbstractFileIconProvider*)self)->icon(*(QFileInfo*)a0)); }
/*@QAbstractFileIconProvider_delete*/ E void q_QAbstractFileIconProvider_delete(void*p) { delete (QAbstractFileIconProvider*)p; }
/*@QAction_new*/ E void* q_QAction_new() { return reg(new QAction()); }
/*@QAction_menu*/ E void* q_QAction_menu(void*self) { return reg((QObject*)(((QAction*)self)->menu())); }
/*@QAction_shortcuts*/ E void* q_QAction_shortcuts(void*self) { return packvals(((QAction*)self)->shortcuts()); }
/*@QAction_toggle*/ E void q_QAction_toggle(void*self) { ((QAction*)self)->toggle(); }
/*@QAction_isVisible*/ E int q_QAction_isVisible(void*self) { return ((QAction*)self)->isVisible()?1:0; }
/*@QAction_isEnabled*/ E int q_QAction_isEnabled(void*self) { return ((QAction*)self)->isEnabled()?1:0; }
/*@QAction_isChecked*/ E int q_QAction_isChecked(void*self) { return ((QAction*)self)->isChecked()?1:0; }
/*@QAction_data*/ E void* q_QAction_data(void*self) { return new QString(tojson(((QAction*)self)->data())); }
/*@QAction_font*/ E void* q_QAction_font(void*self) { return new QFont(((QAction*)self)->font()); }
/*@QAction_text*/ E void* q_QAction_text(void*self) { return new QString(((QAction*)self)->text()); }
/*@QAction_icon*/ E void* q_QAction_icon(void*self) { return new QIcon(((QAction*)self)->icon()); }
/*@QAction_new_Object*/ E void* q_QAction_new_Object(void*a0) { return reg(new QAction((QObject*)a0)); }
/*@QAction_new_s*/ E void* q_QAction_new_s(const char*a0, size_t n0) { return reg(new QAction(QString::fromUtf8(a0,n0))); }
/*@QAction_setMenu*/ E void q_QAction_setMenu(void*self, void*a0) { ((QAction*)self)->setMenu((QMenu*)a0); }
/*@QAction_setVisible*/ E void q_QAction_setVisible(void*self, int a0) { ((QAction*)self)->setVisible((a0!=0)); }
/*@QAction_setEnabled*/ E void q_QAction_setEnabled(void*self, int a0) { ((QAction*)self)->setEnabled((a0!=0)); }
/*@QAction_setChecked*/ E void q_QAction_setChecked(void*self, int a0) { ((QAction*)self)->setChecked((a0!=0)); }
/*@QAction_activate*/ E void q_QAction_activate(void*self, long long a0) { ((QAction*)self)->activate(static_cast<QAction::ActionEvent>(a0)); }
/*@QAction_setData*/ E void q_QAction_setData(void*self, const char*a0, size_t n0) { ((QAction*)self)->setData(fromjson(a0,n0)); }
/*@QAction_setCheckable*/ E void q_QAction_setCheckable(void*self, int a0) { ((QAction*)self)->setCheckable((a0!=0)); }
/*@QAction_setFont*/ E void q_QAction_setFont(void*self, void*a0) { ((QAction*)self)->setFont(*(QFont*)a0); }
/*@QAction_setShortcutContext*/ E void q_QAction_setShortcutContext(void*self, long long a0) { ((QAction*)self)->setShortcutContext(static_cast<Qt::ShortcutContext>(a0)); }
/*@QAction_setShortcut*/ E void q_QAction_setShortcut(void*self, void*a0) { ((QAction*)self)->setShortcut(*(QKeySequence*)a0); }
/*@QAction_setToolTip*/ E void q_QAction_setToolTip(void*self, const char*a0, size_t n0) { ((QAction*)self)->setToolTip(QString::fromUtf8(a0,n0)); }
/*@QAction_setText*/ E void q_QAction_setText(void*self, const char*a0, size_t n0) { ((QAction*)self)->setText(QString::fromUtf8(a0,n0)); }
/*@QAction_setIcon*/ E void q_QAction_setIcon(void*self, void*a0) { ((QAction*)self)->setIcon(*(QIcon*)a0); }
/*@QAction_new_s_Object*/ E void* q_QAction_new_s_Object(const char*a0, size_t n0, void*a1) { return reg(new QAction(QString::fromUtf8(a0,n0), (QObject*)a1)); }
/*@QAction_new_Icon_s*/ E void* q_QAction_new_Icon_s(void*a0, const char*a1, size_t n1) { return reg(new QAction(*(QIcon*)a0, QString::fromUtf8(a1,n1))); }
/*@QAction_new_Icon_s_Object*/ E void* q_QAction_new_Icon_s_Object(void*a0, const char*a1, size_t n1, void*a2) { return reg(new QAction(*(QIcon*)a0, QString::fromUtf8(a1,n1), (QObject*)a2)); }
/*@QAction_on_toggled*/ E void q_QAction_on_toggled(void*self, void*ctx, void*d, CB f, DR r) { sig(((QAction*)self), (&QAction::toggled), ctx, mk1<bool>(d,f,r)); }
/*@QAction_on_triggered*/ E void q_QAction_on_triggered(void*self, void*ctx, void*d, CB f, DR r) { sig(((QAction*)self), (&QAction::triggered), ctx, mk1<bool>(d,f,r)); }
/*@QAction_on_changed*/ E void q_QAction_on_changed(void*self, void*ctx, void*d, CB f, DR r) { sig(((QAction*)self), (&QAction::changed), ctx, mk0(d,f,r)); }
/*@QPaintDevice_devicePixelRatioF*/ E double q_QPaintDevice_devicePixelRatioF(void*self) { return ((QPaintDevice*)self)->devicePixelRatioF(); }
/*@QPaintDevice_devicePixelRatio*/ E double q_QPaintDevice_devicePixelRatio(void*self) { return ((QPaintDevice*)self)->devicePixelRatio(); }
/*@QPaintDevice_height*/ E long long q_QPaintDevice_height(void*self) { return (long long)(((QPaintDevice*)self)->height()); }
/*@QPaintDevice_width*/ E long long q_QPaintDevice_width(void*self) { return (long long)(((QPaintDevice*)self)->width()); }
/*@QPaintDevice_delete*/ E void q_QPaintDevice_delete(void*p) { delete (QPaintDevice*)p; }
/*@QPixmap_new*/ E void* q_QPixmap_new() { return new QPixmap(); }
/*@QPixmap_devicePixelRatio*/ E double q_QPixmap_devicePixelRatio(void*self) { return ((QPixmap*)self)->devicePixelRatio(); }
/*@QPixmap_copy*/ E void* q_QPixmap_copy(void*self) { return new QPixmap(((QPixmap*)self)->copy()); }
/*@QPixmap_toImage*/ E void* q_QPixmap_toImage(void*self) { return new QImage(((QPixmap*)self)->toImage()); }
/*@QPixmap_fill*/ E void q_QPixmap_fill(void*self) { ((QPixmap*)self)->fill(); }
/*@QPixmap_rect*/ E void* q_QPixmap_rect(void*self) { return new QRect(((QPixmap*)self)->rect()); }
/*@QPixmap_size*/ E void* q_QPixmap_size(void*self) { return new QSize(((QPixmap*)self)->size()); }
/*@QPixmap_height*/ E long long q_QPixmap_height(void*self) { return (long long)(((QPixmap*)self)->height()); }
/*@QPixmap_width*/ E long long q_QPixmap_width(void*self) { return (long long)(((QPixmap*)self)->width()); }
/*@QPixmap_isNull*/ E int q_QPixmap_isNull(void*self) { return ((QPixmap*)self)->isNull()?1:0; }
/*@QPixmap_new_Size*/ E void* q_QPixmap_new_Size(void*a0) { return new QPixmap(*(QSize*)a0); }
/*@QPixmap_new_s*/ E void* q_QPixmap_new_s(const char*a0, size_t n0) { return new QPixmap(QString::fromUtf8(a0,n0)); }
/*@QPixmap_new_Pixmap*/ E void* q_QPixmap_new_Pixmap(void*a0) { return new QPixmap(*(QPixmap*)a0); }
/*@QPixmap_setDevicePixelRatio*/ E void q_QPixmap_setDevicePixelRatio(void*self, double a0) { ((QPixmap*)self)->setDevicePixelRatio(a0); }
/*@QPixmap_swap*/ E void q_QPixmap_swap(void*self, void*a0) { ((QPixmap*)self)->swap(*(QPixmap*)a0); }
/*@QPixmap_copy_Rect*/ E void* q_QPixmap_copy_Rect(void*self, void*a0) { return new QPixmap(((QPixmap*)self)->copy(*(QRect*)a0)); }
/*@QPixmap_save*/ E int q_QPixmap_save(void*self, const char*a0, size_t n0) { return ((QPixmap*)self)->save(Str{QByteArray(a0,n0)})?1:0; }
/*@QPixmap_save_IODevice*/ E int q_QPixmap_save_IODevice(void*self, void*a0) { return ((QPixmap*)self)->save((QIODevice*)a0)?1:0; }
/*@QPixmap_loadFromData*/ E int q_QPixmap_loadFromData(void*self, const char*a0, size_t n0) { return ((QPixmap*)self)->loadFromData(QByteArray(a0,n0))?1:0; }
/*@QPixmap_load*/ E int q_QPixmap_load(void*self, const char*a0, size_t n0) { return ((QPixmap*)self)->load(Str{QByteArray(a0,n0)})?1:0; }
/*@QPixmap_fromImage*/ E void* q_QPixmap_fromImage(void*a0) { return new QPixmap(QPixmap::fromImage(*(QImage*)a0)); }
/*@QPixmap_scaledToWidth*/ E void* q_QPixmap_scaledToWidth(void*self, long long a0) { return new QPixmap(((QPixmap*)self)->scaledToWidth((int)a0)); }
/*@QPixmap_scaled*/ E void* q_QPixmap_scaled(void*self, void*a0) { return new QPixmap(((QPixmap*)self)->scaled(*(QSize*)a0)); }
/*@QPixmap_fill_Color*/ E void q_QPixmap_fill_Color(void*self, void*a0) { ((QPixmap*)self)->fill(*(QColor*)a0); }
/*@QPixmap_new_i_i*/ E void* q_QPixmap_new_i_i(long long a0, long long a1) { return new QPixmap((int)a0, (int)a1); }
/*@QPixmap_new_s_s*/ E void* q_QPixmap_new_s_s(const char*a0, size_t n0, const char*a1, size_t n1) { return new QPixmap(Str{QByteArray(a0,n0)}, Str{QByteArray(a1,n1)}); }
/*@QPixmap_save_s_s*/ E int q_QPixmap_save_s_s(void*self, const char*a0, size_t n0, const char*a1, size_t n1) { return ((QPixmap*)self)->save(Str{QByteArray(a0,n0)}, Str{QByteArray(a1,n1)})?1:0; }
/*@QPixmap_save_IODevice_s*/ E int q_QPixmap_save_IODevice_s(void*self, void*a0, const char*a1, size_t n1) { return ((QPixmap*)self)->save((QIODevice*)a0, Str{QByteArray(a1,n1)})?1:0; }
/*@QPixmap_loadFromData_y_s*/ E int q_QPixmap_loadFromData_y_s(void*self, const char*a0, size_t n0, const char*a1, size_t n1) { return ((QPixmap*)self)->loadFromData(QByteArray(a0,n0), Str{QByteArray(a1,n1)})?1:0; }
/*@QPixmap_load_s_s*/ E int q_QPixmap_load_s_s(void*self, const char*a0, size_t n0, const char*a1, size_t n1) { return ((QPixmap*)self)->load(Str{QByteArray(a0,n0)}, Str{QByteArray(a1,n1)})?1:0; }
/*@QPixmap_fromImage_Image_ImageConversionFlag*/ E void* q_QPixmap_fromImage_Image_ImageConversionFlag(void*a0, long long a1) { return new QPixmap(QPixmap::fromImage(*(QImage*)a0, static_cast<Qt::ImageConversionFlag>(a1))); }
/*@QPixmap_scaledToWidth_i_TransformationMode*/ E void* q_QPixmap_scaledToWidth_i_TransformationMode(void*self, long long a0, long long a1) { return new QPixmap(((QPixmap*)self)->scaledToWidth((int)a0, static_cast<Qt::TransformationMode>(a1))); }
/*@QPixmap_scaled_i_i*/ E void* q_QPixmap_scaled_i_i(void*self, long long a0, long long a1) { return new QPixmap(((QPixmap*)self)->scaled((int)a0, (int)a1)); }
/*@QPixmap_scaled_Size_AspectRatioMode*/ E void* q_QPixmap_scaled_Size_AspectRatioMode(void*self, void*a0, long long a1) { return new QPixmap(((QPixmap*)self)->scaled(*(QSize*)a0, static_cast<Qt::AspectRatioMode>(a1))); }
/*@QPixmap_new_s_s_ImageConversionFlag*/ E void* q_QPixmap_new_s_s_ImageConversionFlag(const char*a0, size_t n0, const char*a1, size_t n1, long long a2) { return new QPixmap(Str{QByteArray(a0,n0)}, Str{QByteArray(a1,n1)}, AnyInt{a2}); }
/*@QPixmap_save_s_s_i*/ E int q_QPixmap_save_s_s_i(void*self, const char*a0, size_t n0, const char*a1, size_t n1, long long a2) { return ((QPixmap*)self)->save(Str{QByteArray(a0,n0)}, Str{QByteArray(a1,n1)}, AnyInt{a2})?1:0; }
/*@QPixmap_save_IODevice_s_i*/ E int q_QPixmap_save_IODevice_s_i(void*self, void*a0, const char*a1, size_t n1, long long a2) { return ((QPixmap*)self)->save((QIODevice*)a0, Str{QByteArray(a1,n1)}, AnyInt{a2})?1:0; }
/*@QPixmap_loadFromData_y_s_ImageConversionFlag*/ E int q_QPixmap_loadFromData_y_s_ImageConversionFlag(void*self, const char*a0, size_t n0, const char*a1, size_t n1, long long a2) { return ((QPixmap*)self)->loadFromData(QByteArray(a0,n0), Str{QByteArray(a1,n1)}, AnyInt{a2})?1:0; }
/*@QPixmap_load_s_s_ImageConversionFlag*/ E int q_QPixmap_load_s_s_ImageConversionFlag(void*self, const char*a0, size_t n0, const char*a1, size_t n1, long long a2) { return ((QPixmap*)self)->load(Str{QByteArray(a0,n0)}, Str{QByteArray(a1,n1)}, AnyInt{a2})?1:0; }
/*@QPixmap_scaled_i_i_AspectRatioMode*/ E void* q_QPixmap_scaled_i_i_AspectRatioMode(void*self, long long a0, long long a1, long long a2) { return new QPixmap(((QPixmap*)self)->scaled((int)a0, (int)a1, static_cast<Qt::AspectRatioMode>(a2))); }
/*@QPixmap_scaled_Size_AspectRatioMode_TransformationMode*/ E void* q_QPixmap_scaled_Size_AspectRatioMode_TransformationMode(void*self, void*a0, long long a1, long long a2) { return new QPixmap(((QPixmap*)self)->scaled(*(QSize*)a0, static_cast<Qt::AspectRatioMode>(a1), static_cast<Qt::TransformationMode>(a2))); }
/*@QPixmap_copy_i_i_i_i*/ E void* q_QPixmap_copy_i_i_i_i(void*self, long long a0, long long a1, long long a2, long long a3) { return new QPixmap(((QPixmap*)self)->copy((int)a0, (int)a1, (int)a2, (int)a3)); }
/*@QPixmap_scaled_i_i_AspectRatioMode_TransformationMode*/ E void* q_QPixmap_scaled_i_i_AspectRatioMode_TransformationMode(void*self, long long a0, long long a1, long long a2, long long a3) { return new QPixmap(((QPixmap*)self)->scaled((int)a0, (int)a1, static_cast<Qt::AspectRatioMode>(a2), static_cast<Qt::TransformationMode>(a3))); }
/*@QPixmap_clone*/ E void* q_QPixmap_clone(void*p) { return new QPixmap(*(QPixmap*)p); }
/*@QPixmap_drop*/ E void q_QPixmap_drop(void*p) { delete (QPixmap*)p; }
/*@QColor_new*/ E void* q_QColor_new() { return new QColor(); }
/*@QColor_lightnessF*/ E double q_QColor_lightnessF(void*self) { return ((QColor*)self)->lightnessF(); }
/*@QColor_isValid*/ E int q_QColor_isValid(void*self) { return ((QColor*)self)->isValid()?1:0; }
/*@QColor_value*/ E long long q_QColor_value(void*self) { return (long long)(((QColor*)self)->value()); }
/*@QColor_blue*/ E long long q_QColor_blue(void*self) { return (long long)(((QColor*)self)->blue()); }
/*@QColor_green*/ E long long q_QColor_green(void*self) { return (long long)(((QColor*)self)->green()); }
/*@QColor_red*/ E long long q_QColor_red(void*self) { return (long long)(((QColor*)self)->red()); }
/*@QColor_alpha*/ E long long q_QColor_alpha(void*self) { return (long long)(((QColor*)self)->alpha()); }
/*@QColor_name*/ E void* q_QColor_name(void*self) { return new QString(((QColor*)self)->name()); }
/*@QColor_new_GlobalColor*/ E void* q_QColor_new_GlobalColor(long long a0) { return new QColor(static_cast<Qt::GlobalColor>(a0)); }
/*@QColor_new_i*/ E void* q_QColor_new_i(long long a0) { return new QColor((int)a0); }
/*@QColor_new_s*/ E void* q_QColor_new_s(const char*a0, size_t n0) { return new QColor(QString::fromUtf8(a0,n0)); }
/*@QColor_new_Color*/ E void* q_QColor_new_Color(void*a0) { return new QColor(*(QColor*)a0); }
/*@QColor_fromString*/ E void* q_QColor_fromString(const char*a0, size_t n0) { return new QColor(QColor::fromString(QByteArray(a0,n0))); }
/*@QColor_setAlpha*/ E void q_QColor_setAlpha(void*self, long long a0) { ((QColor*)self)->setAlpha((int)a0); }
/*@QColor_name_NameFormat*/ E void* q_QColor_name_NameFormat(void*self, long long a0) { return new QString(((QColor*)self)->name(static_cast<QColor::NameFormat>(a0))); }
/*@QColor_new_i_i_i*/ E void* q_QColor_new_i_i_i(long long a0, long long a1, long long a2) { return new QColor((int)a0, (int)a1, (int)a2); }
/*@QColor_new_i_i_i_i*/ E void* q_QColor_new_i_i_i_i(long long a0, long long a1, long long a2, long long a3) { return new QColor((int)a0, (int)a1, (int)a2, (int)a3); }
/*@QColor_clone*/ E void* q_QColor_clone(void*p) { return new QColor(*(QColor*)p); }
/*@QColor_drop*/ E void q_QColor_drop(void*p) { delete (QColor*)p; }
/*@QBrush_new*/ E void* q_QBrush_new() { return new QBrush(); }
/*@QBrush_color*/ E void* q_QBrush_color(void*self) { return new QColor(((QBrush*)self)->color()); }
/*@QBrush_style*/ E long long q_QBrush_style(void*self) { return (long long)(((QBrush*)self)->style()); }
/*@QBrush_new_BrushStyle*/ E void* q_QBrush_new_BrushStyle(long long a0) { return new QBrush(static_cast<Qt::BrushStyle>(a0)); }
/*@QBrush_new_Color*/ E void* q_QBrush_new_Color(void*a0) { return new QBrush(*(QColor*)a0); }
/*@QBrush_new_Pixmap*/ E void* q_QBrush_new_Pixmap(void*a0) { return new QBrush(*(QPixmap*)a0); }
/*@QBrush_new_Image*/ E void* q_QBrush_new_Image(void*a0) { return new QBrush(*(QImage*)a0); }
/*@QBrush_new_Brush*/ E void* q_QBrush_new_Brush(void*a0) { return new QBrush(*(QBrush*)a0); }
/*@QBrush_swap*/ E void q_QBrush_swap(void*self, void*a0) { ((QBrush*)self)->swap(*(QBrush*)a0); }
/*@QBrush_setColor*/ E void q_QBrush_setColor(void*self, void*a0) { ((QBrush*)self)->setColor(*(QColor*)a0); }
/*@QBrush_setColor_GlobalColor*/ E void q_QBrush_setColor_GlobalColor(void*self, long long a0) { ((QBrush*)self)->setColor(static_cast<Qt::GlobalColor>(a0)); }
/*@QBrush_setStyle*/ E void q_QBrush_setStyle(void*self, long long a0) { ((QBrush*)self)->setStyle(static_cast<Qt::BrushStyle>(a0)); }
/*@QBrush_new_Color_BrushStyle*/ E void* q_QBrush_new_Color_BrushStyle(void*a0, long long a1) { return new QBrush(*(QColor*)a0, static_cast<Qt::BrushStyle>(a1)); }
/*@QBrush_new_Color_Pixmap*/ E void* q_QBrush_new_Color_Pixmap(void*a0, void*a1) { return new QBrush(*(QColor*)a0, *(QPixmap*)a1); }
/*@QBrush_clone*/ E void* q_QBrush_clone(void*p) { return new QBrush(*(QBrush*)p); }
/*@QBrush_drop*/ E void q_QBrush_drop(void*p) { delete (QBrush*)p; }
/*@QGradient_new*/ E void* q_QGradient_new() { return new QGradient(); }
/*@QGradient_type*/ E long long q_QGradient_type(void*self) { return (long long)(((QGradient*)self)->type()); }
/*@QGradient_new_Preset*/ E void* q_QGradient_new_Preset(long long a0) { return new QGradient(static_cast<QGradient::Preset>(a0)); }
/*@QGradient_new_Gradient*/ E void* q_QGradient_new_Gradient(void*a0) { return new QGradient(*(QGradient*)a0); }
/*@QGradient_setColorAt*/ E void q_QGradient_setColorAt(void*self, double a0, void*a1) { ((QGradient*)self)->setColorAt(a0, *(QColor*)a1); }
/*@QGradient_clone*/ E void* q_QGradient_clone(void*p) { return new QGradient(*(QGradient*)p); }
/*@QGradient_drop*/ E void q_QGradient_drop(void*p) { delete (QGradient*)p; }
/*@QLinearGradient_new*/ E void* q_QLinearGradient_new() { return new QLinearGradient(); }
/*@QLinearGradient_start*/ E void* q_QLinearGradient_start(void*self) { return new QPointF(((QLinearGradient*)self)->start()); }
/*@QLinearGradient_new_LinearGradient*/ E void* q_QLinearGradient_new_LinearGradient(void*a0) { return new QLinearGradient(*(QLinearGradient*)a0); }
/*@QLinearGradient_new_PointF_PointF*/ E void* q_QLinearGradient_new_PointF_PointF(void*a0, void*a1) { return new QLinearGradient(*(QPointF*)a0, *(QPointF*)a1); }
/*@QLinearGradient_new_f_f_f_f*/ E void* q_QLinearGradient_new_f_f_f_f(double a0, double a1, double a2, double a3) { return new QLinearGradient(a0, a1, a2, a3); }
/*@QLinearGradient_clone*/ E void* q_QLinearGradient_clone(void*p) { return new QLinearGradient(*(QLinearGradient*)p); }
/*@QLinearGradient_drop*/ E void q_QLinearGradient_drop(void*p) { delete (QLinearGradient*)p; }
/*@QRadialGradient_new*/ E void* q_QRadialGradient_new() { return new QRadialGradient(); }
/*@QRadialGradient_radius*/ E double q_QRadialGradient_radius(void*self) { return ((QRadialGradient*)self)->radius(); }
/*@QRadialGradient_center*/ E void* q_QRadialGradient_center(void*self) { return new QPointF(((QRadialGradient*)self)->center()); }
/*@QRadialGradient_new_RadialGradient*/ E void* q_QRadialGradient_new_RadialGradient(void*a0) { return new QRadialGradient(*(QRadialGradient*)a0); }
/*@QRadialGradient_new_PointF_f*/ E void* q_QRadialGradient_new_PointF_f(void*a0, double a1) { return new QRadialGradient(*(QPointF*)a0, a1); }
/*@QRadialGradient_new_PointF_f_PointF*/ E void* q_QRadialGradient_new_PointF_f_PointF(void*a0, double a1, void*a2) { return new QRadialGradient(*(QPointF*)a0, a1, *(QPointF*)a2); }
/*@QRadialGradient_new_f_f_f*/ E void* q_QRadialGradient_new_f_f_f(double a0, double a1, double a2) { return new QRadialGradient(a0, a1, a2); }
/*@QRadialGradient_new_PointF_f_PointF_f*/ E void* q_QRadialGradient_new_PointF_f_PointF_f(void*a0, double a1, void*a2, double a3) { return new QRadialGradient(*(QPointF*)a0, a1, *(QPointF*)a2, a3); }
/*@QRadialGradient_new_f_f_f_f_f*/ E void* q_QRadialGradient_new_f_f_f_f_f(double a0, double a1, double a2, double a3, double a4) { return new QRadialGradient(a0, a1, a2, a3, a4); }
/*@QRadialGradient_new_f_f_f_f_f_f*/ E void* q_QRadialGradient_new_f_f_f_f_f_f(double a0, double a1, double a2, double a3, double a4, double a5) { return new QRadialGradient(a0, a1, a2, a3, a4, a5); }
/*@QRadialGradient_clone*/ E void* q_QRadialGradient_clone(void*p) { return new QRadialGradient(*(QRadialGradient*)p); }
/*@QRadialGradient_drop*/ E void q_QRadialGradient_drop(void*p) { delete (QRadialGradient*)p; }
/*@QClipboard_pixmap*/ E void* q_QClipboard_pixmap(void*self) { return new QPixmap(((QClipboard*)self)->pixmap()); }
/*@QClipboard_image*/ E void* q_QClipboard_image(void*self) { return new QImage(((QClipboard*)self)->image()); }
/*@QClipboard_mimeData*/ E void* q_QClipboard_mimeData(void*self) { return reg((QObject*)(((QClipboard*)self)->mimeData())); }
/*@QClipboard_text*/ E void* q_QClipboard_text(void*self) { return new QString(((QClipboard*)self)->text()); }
/*@QClipboard_clear*/ E void q_QClipboard_clear(void*self) { ((QClipboard*)self)->clear(); }
/*@QClipboard_setPixmap*/ E void q_QClipboard_setPixmap(void*self, void*a0) { ((QClipboard*)self)->setPixmap(*(QPixmap*)a0); }
/*@QClipboard_pixmap_Mode*/ E void* q_QClipboard_pixmap_Mode(void*self, long long a0) { return new QPixmap(((QClipboard*)self)->pixmap(static_cast<QClipboard::Mode>(a0))); }
/*@QClipboard_image_Mode*/ E void* q_QClipboard_image_Mode(void*self, long long a0) { return new QImage(((QClipboard*)self)->image(static_cast<QClipboard::Mode>(a0))); }
/*@QClipboard_setMimeData*/ E void q_QClipboard_setMimeData(void*self, void*a0) { ((QClipboard*)self)->setMimeData((QMimeData*)a0); }
/*@QClipboard_mimeData_Mode*/ E void* q_QClipboard_mimeData_Mode(void*self, long long a0) { return reg((QObject*)(((QClipboard*)self)->mimeData(static_cast<QClipboard::Mode>(a0)))); }
/*@QClipboard_setText*/ E void q_QClipboard_setText(void*self, const char*a0, size_t n0) { ((QClipboard*)self)->setText(QString::fromUtf8(a0,n0)); }
/*@QClipboard_text_Mode*/ E void* q_QClipboard_text_Mode(void*self, long long a0) { return new QString(((QClipboard*)self)->text(static_cast<QClipboard::Mode>(a0))); }
/*@QClipboard_clear_Mode*/ E void q_QClipboard_clear_Mode(void*self, long long a0) { ((QClipboard*)self)->clear(static_cast<QClipboard::Mode>(a0)); }
/*@QClipboard_setPixmap_Pixmap_Mode*/ E void q_QClipboard_setPixmap_Pixmap_Mode(void*self, void*a0, long long a1) { ((QClipboard*)self)->setPixmap(*(QPixmap*)a0, static_cast<QClipboard::Mode>(a1)); }
/*@QClipboard_setMimeData_MimeData_Mode*/ E void q_QClipboard_setMimeData_MimeData_Mode(void*self, void*a0, long long a1) { ((QClipboard*)self)->setMimeData((QMimeData*)a0, static_cast<QClipboard::Mode>(a1)); }
/*@QClipboard_setText_s_Mode*/ E void q_QClipboard_setText_s_Mode(void*self, const char*a0, size_t n0, long long a1) { ((QClipboard*)self)->setText(QString::fromUtf8(a0,n0), static_cast<QClipboard::Mode>(a1)); }
/*@QClipboard_on_dataChanged*/ E void q_QClipboard_on_dataChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QClipboard*)self), (&QClipboard::dataChanged), ctx, mk0(d,f,r)); }
/*@QClipboard_on_changed*/ E void q_QClipboard_on_changed(void*self, void*ctx, void*d, CB f, DR r) { sig(((QClipboard*)self), (&QClipboard::changed), ctx, mk1<QClipboard::Mode>(d,f,r)); }
/*@QCursor_new*/ E void* q_QCursor_new() { return new QCursor(); }
/*@QCursor_pos*/ E void* q_QCursor_pos() { return new QPoint(QCursor::pos()); }
/*@QCursor_pixmap*/ E void* q_QCursor_pixmap(void*self) { return new QPixmap(((QCursor*)self)->pixmap()); }
/*@QCursor_new_Pixmap*/ E void* q_QCursor_new_Pixmap(void*a0) { return new QCursor(*(QPixmap*)a0); }
/*@QCursor_new_Cursor*/ E void* q_QCursor_new_Cursor(void*a0) { return new QCursor(*(QCursor*)a0); }
/*@QCursor_swap*/ E void q_QCursor_swap(void*self, void*a0) { ((QCursor*)self)->swap(*(QCursor*)a0); }
/*@QCursor_pos_Screen*/ E void* q_QCursor_pos_Screen(void*a0) { return new QPoint(QCursor::pos((QScreen*)a0)); }
/*@QCursor_new_Pixmap_i*/ E void* q_QCursor_new_Pixmap_i(void*a0, long long a1) { return new QCursor(*(QPixmap*)a0, (int)a1); }
/*@QCursor_new_Pixmap_i_i*/ E void* q_QCursor_new_Pixmap_i_i(void*a0, long long a1, long long a2) { return new QCursor(*(QPixmap*)a0, (int)a1, (int)a2); }
/*@QCursor_clone*/ E void* q_QCursor_clone(void*p) { return new QCursor(*(QCursor*)p); }
/*@QCursor_drop*/ E void q_QCursor_drop(void*p) { delete (QCursor*)p; }
/*@QDesktopServices_new*/ E void* q_QDesktopServices_new() { return new QDesktopServices(); }
/*@QDesktopServices_new_DesktopServices*/ E void* q_QDesktopServices_new_DesktopServices(void*a0) { return new QDesktopServices(*(QDesktopServices*)a0); }
/*@QDesktopServices_openUrl*/ E int q_QDesktopServices_openUrl(void*a0) { return QDesktopServices::openUrl(*(QUrl*)a0)?1:0; }
/*@QDesktopServices_clone*/ E void* q_QDesktopServices_clone(void*p) { return new QDesktopServices(*(QDesktopServices*)p); }
/*@QDesktopServices_drop*/ E void q_QDesktopServices_drop(void*p) { delete (QDesktopServices*)p; }
/*@QDrag_cancel*/ E void q_QDrag_cancel() { QDrag::cancel(); }
/*@QDrag_target*/ E void* q_QDrag_target(void*self) { return reg((QObject*)(((QDrag*)self)->target())); }
/*@QDrag_pixmap*/ E void* q_QDrag_pixmap(void*self) { return new QPixmap(((QDrag*)self)->pixmap()); }
/*@QDrag_mimeData*/ E void* q_QDrag_mimeData(void*self) { return reg((QObject*)(((QDrag*)self)->mimeData())); }
/*@QDrag_exec*/ E long long q_QDrag_exec(void*self) { return (long long)(((QDrag*)self)->exec()); }
/*@QDrag_new*/ E void* q_QDrag_new(void*a0) { return reg(new QDrag((QObject*)a0)); }
/*@QDrag_setHotSpot*/ E void q_QDrag_setHotSpot(void*self, void*a0) { ((QDrag*)self)->setHotSpot(*(QPoint*)a0); }
/*@QDrag_setPixmap*/ E void q_QDrag_setPixmap(void*self, void*a0) { ((QDrag*)self)->setPixmap(*(QPixmap*)a0); }
/*@QDrag_setMimeData*/ E void q_QDrag_setMimeData(void*self, void*a0) { ((QDrag*)self)->setMimeData((QMimeData*)a0); }
/*@QDrag_exec_DropAction*/ E long long q_QDrag_exec_DropAction(void*self, long long a0) { return (long long)(((QDrag*)self)->exec(static_cast<Qt::DropAction>(a0))); }
/*@QDrag_exec_DropAction_DropAction*/ E long long q_QDrag_exec_DropAction_DropAction(void*self, long long a0, long long a1) { return (long long)(((QDrag*)self)->exec(static_cast<Qt::DropAction>(a0), static_cast<Qt::DropAction>(a1))); }
/*@QInputEvent_timestamp*/ E long long q_QInputEvent_timestamp(void*self) { return (long long)(((QInputEvent*)self)->timestamp()); }
/*@QInputEvent_modifiers*/ E long long q_QInputEvent_modifiers(void*self) { return (long long)(((QInputEvent*)self)->modifiers()); }
/*@QInputEvent_delete*/ E void q_QInputEvent_delete(void*p) { delete (QInputEvent*)p; }
/*@QKeyEvent_count*/ E long long q_QKeyEvent_count(void*self) { return (long long)(((QKeyEvent*)self)->count()); }
/*@QKeyEvent_text*/ E void* q_QKeyEvent_text(void*self) { return new QString(((QKeyEvent*)self)->text()); }
/*@QKeyEvent_modifiers*/ E long long q_QKeyEvent_modifiers(void*self) { return (long long)(((QKeyEvent*)self)->modifiers()); }
/*@QKeyEvent_key*/ E long long q_QKeyEvent_key(void*self) { return (long long)(((QKeyEvent*)self)->key()); }
/*@QKeyEvent_new*/ E void* q_QKeyEvent_new(long long a0, long long a1, long long a2) { return new QKeyEvent(static_cast<QEvent::Type>(a0), (int)a1, static_cast<Qt::KeyboardModifier>(a2)); }
/*@QKeyEvent_new_Type_i_KeyboardModifier_s*/ E void* q_QKeyEvent_new_Type_i_KeyboardModifier_s(long long a0, long long a1, long long a2, const char*a3, size_t n3) { return new QKeyEvent(static_cast<QEvent::Type>(a0), (int)a1, static_cast<Qt::KeyboardModifier>(a2), QString::fromUtf8(a3,n3)); }
/*@QKeyEvent_new_Type_i_KeyboardModifier_s_b*/ E void* q_QKeyEvent_new_Type_i_KeyboardModifier_s_b(long long a0, long long a1, long long a2, const char*a3, size_t n3, int a4) { return new QKeyEvent(static_cast<QEvent::Type>(a0), (int)a1, static_cast<Qt::KeyboardModifier>(a2), QString::fromUtf8(a3,n3), (a4!=0)); }
/*@QKeyEvent_new_Type_i_KeyboardModifier_i_i_i*/ E void* q_QKeyEvent_new_Type_i_KeyboardModifier_i_i_i(long long a0, long long a1, long long a2, long long a3, long long a4, long long a5) { return new QKeyEvent(static_cast<QEvent::Type>(a0), (int)a1, static_cast<Qt::KeyboardModifier>(a2), (int)a3, (int)a4, (int)a5); }
/*@QKeyEvent_new_Type_i_KeyboardModifier_s_b_i*/ E void* q_QKeyEvent_new_Type_i_KeyboardModifier_s_b_i(long long a0, long long a1, long long a2, const char*a3, size_t n3, int a4, long long a5) { return new QKeyEvent(static_cast<QEvent::Type>(a0), (int)a1, static_cast<Qt::KeyboardModifier>(a2), QString::fromUtf8(a3,n3), (a4!=0), (int)a5); }
/*@QKeyEvent_new_Type_i_KeyboardModifier_i_i_i_s*/ E void* q_QKeyEvent_new_Type_i_KeyboardModifier_i_i_i_s(long long a0, long long a1, long long a2, long long a3, long long a4, long long a5, const char*a6, size_t n6) { return new QKeyEvent(static_cast<QEvent::Type>(a0), (int)a1, static_cast<Qt::KeyboardModifier>(a2), (int)a3, (int)a4, (int)a5, QString::fromUtf8(a6,n6)); }
/*@QKeyEvent_new_Type_i_KeyboardModifier_i_i_i_s_b*/ E void* q_QKeyEvent_new_Type_i_KeyboardModifier_i_i_i_s_b(long long a0, long long a1, long long a2, long long a3, long long a4, long long a5, const char*a6, size_t n6, int a7) { return new QKeyEvent(static_cast<QEvent::Type>(a0), (int)a1, static_cast<Qt::KeyboardModifier>(a2), (int)a3, (int)a4, (int)a5, QString::fromUtf8(a6,n6), (a7!=0)); }
/*@QKeyEvent_new_Type_i_KeyboardModifier_i_i_i_s_b_i*/ E void* q_QKeyEvent_new_Type_i_KeyboardModifier_i_i_i_s_b_i(long long a0, long long a1, long long a2, long long a3, long long a4, long long a5, const char*a6, size_t n6, int a7, long long a8) { return new QKeyEvent(static_cast<QEvent::Type>(a0), (int)a1, static_cast<Qt::KeyboardModifier>(a2), (int)a3, (int)a4, (int)a5, QString::fromUtf8(a6,n6), (a7!=0), (int)a8); }
/*@QKeyEvent_delete*/ E void q_QKeyEvent_delete(void*p) { delete (QKeyEvent*)p; }
/*@QPaintEvent_rect*/ E void* q_QPaintEvent_rect(void*self) { return new QRect(((QPaintEvent*)self)->rect()); }
/*@QPaintEvent_new*/ E void* q_QPaintEvent_new(void*a0) { return new QPaintEvent(*(QRect*)a0); }
/*@QPaintEvent_delete*/ E void q_QPaintEvent_delete(void*p) { delete (QPaintEvent*)p; }
/*@QMoveEvent_pos*/ E void* q_QMoveEvent_pos(void*self) { return new QPoint(((QMoveEvent*)self)->pos()); }
/*@QMoveEvent_new*/ E void* q_QMoveEvent_new(void*a0, void*a1) { return new QMoveEvent(*(QPoint*)a0, *(QPoint*)a1); }
/*@QMoveEvent_delete*/ E void q_QMoveEvent_delete(void*p) { delete (QMoveEvent*)p; }
/*@QResizeEvent_size*/ E void* q_QResizeEvent_size(void*self) { return new QSize(((QResizeEvent*)self)->size()); }
/*@QResizeEvent_new*/ E void* q_QResizeEvent_new(void*a0, void*a1) { return new QResizeEvent(*(QSize*)a0, *(QSize*)a1); }
/*@QResizeEvent_delete*/ E void q_QResizeEvent_delete(void*p) { delete (QResizeEvent*)p; }
/*@QCloseEvent_new*/ E void* q_QCloseEvent_new() { return new QCloseEvent(); }
/*@QCloseEvent_delete*/ E void q_QCloseEvent_delete(void*p) { delete (QCloseEvent*)p; }
/*@QShowEvent_new*/ E void* q_QShowEvent_new() { return new QShowEvent(); }
/*@QShowEvent_delete*/ E void q_QShowEvent_delete(void*p) { delete (QShowEvent*)p; }
/*@QHideEvent_new*/ E void* q_QHideEvent_new() { return new QHideEvent(); }
/*@QHideEvent_delete*/ E void q_QHideEvent_delete(void*p) { delete (QHideEvent*)p; }
/*@QContextMenuEvent_globalPos*/ E void* q_QContextMenuEvent_globalPos(void*self) { return new QPoint(((QContextMenuEvent*)self)->globalPos()); }
/*@QContextMenuEvent_pos*/ E void* q_QContextMenuEvent_pos(void*self) { return new QPoint(((QContextMenuEvent*)self)->pos()); }
/*@QContextMenuEvent_y*/ E long long q_QContextMenuEvent_y(void*self) { return (long long)(((QContextMenuEvent*)self)->y()); }
/*@QContextMenuEvent_x*/ E long long q_QContextMenuEvent_x(void*self) { return (long long)(((QContextMenuEvent*)self)->x()); }
/*@QContextMenuEvent_new*/ E void* q_QContextMenuEvent_new(long long a0, void*a1) { return new QContextMenuEvent(static_cast<QContextMenuEvent::Reason>(a0), *(QPoint*)a1); }
/*@QContextMenuEvent_new_Reason_Point_Point*/ E void* q_QContextMenuEvent_new_Reason_Point_Point(long long a0, void*a1, void*a2) { return new QContextMenuEvent(static_cast<QContextMenuEvent::Reason>(a0), *(QPoint*)a1, *(QPoint*)a2); }
/*@QContextMenuEvent_new_Reason_Point_Point_KeyboardModifier*/ E void* q_QContextMenuEvent_new_Reason_Point_Point_KeyboardModifier(long long a0, void*a1, void*a2, long long a3) { return new QContextMenuEvent(static_cast<QContextMenuEvent::Reason>(a0), *(QPoint*)a1, *(QPoint*)a2, static_cast<Qt::KeyboardModifier>(a3)); }
/*@QContextMenuEvent_delete*/ E void q_QContextMenuEvent_delete(void*p) { delete (QContextMenuEvent*)p; }
/*@QDropEvent_modifiers*/ E long long q_QDropEvent_modifiers(void*self) { return (long long)(((QDropEvent*)self)->modifiers()); }
/*@QDropEvent_buttons*/ E long long q_QDropEvent_buttons(void*self) { return (long long)(((QDropEvent*)self)->buttons()); }
/*@QDropEvent_position*/ E void* q_QDropEvent_position(void*self) { return new QPointF(((QDropEvent*)self)->position()); }
/*@QDropEvent_mimeData*/ E void* q_QDropEvent_mimeData(void*self) { return reg((QObject*)(((QDropEvent*)self)->mimeData())); }
/*@QDropEvent_acceptProposedAction*/ E void q_QDropEvent_acceptProposedAction(void*self) { ((QDropEvent*)self)->acceptProposedAction(); }
/*@QDropEvent_new*/ E void* q_QDropEvent_new(void*a0, long long a1, void*a2, long long a3, long long a4) { return new QDropEvent(*(QPointF*)a0, static_cast<Qt::DropAction>(a1), (QMimeData*)a2, static_cast<Qt::MouseButton>(a3), static_cast<Qt::KeyboardModifier>(a4)); }
/*@QDropEvent_new_PointF_DropAction_MimeData_MouseButton_KeyboardModifier_Type*/ E void* q_QDropEvent_new_PointF_DropAction_MimeData_MouseButton_KeyboardModifier_Type(void*a0, long long a1, void*a2, long long a3, long long a4, long long a5) { return new QDropEvent(*(QPointF*)a0, static_cast<Qt::DropAction>(a1), (QMimeData*)a2, static_cast<Qt::MouseButton>(a3), static_cast<Qt::KeyboardModifier>(a4), static_cast<QEvent::Type>(a5)); }
/*@QDropEvent_delete*/ E void q_QDropEvent_delete(void*p) { delete (QDropEvent*)p; }
/*@QDragMoveEvent_ignore*/ E void q_QDragMoveEvent_ignore(void*self) { ((QDragMoveEvent*)self)->ignore(); }
/*@QDragMoveEvent_accept*/ E void q_QDragMoveEvent_accept(void*self) { ((QDragMoveEvent*)self)->accept(); }
/*@QDragMoveEvent_ignore_Rect*/ E void q_QDragMoveEvent_ignore_Rect(void*self, void*a0) { ((QDragMoveEvent*)self)->ignore(*(QRect*)a0); }
/*@QDragMoveEvent_accept_Rect*/ E void q_QDragMoveEvent_accept_Rect(void*self, void*a0) { ((QDragMoveEvent*)self)->accept(*(QRect*)a0); }
/*@QDragMoveEvent_new*/ E void* q_QDragMoveEvent_new(void*a0, long long a1, void*a2, long long a3, long long a4) { return new QDragMoveEvent(*(QPoint*)a0, static_cast<Qt::DropAction>(a1), (QMimeData*)a2, static_cast<Qt::MouseButton>(a3), static_cast<Qt::KeyboardModifier>(a4)); }
/*@QDragMoveEvent_new_Point_DropAction_MimeData_MouseButton_KeyboardModifier_Type*/ E void* q_QDragMoveEvent_new_Point_DropAction_MimeData_MouseButton_KeyboardModifier_Type(void*a0, long long a1, void*a2, long long a3, long long a4, long long a5) { return new QDragMoveEvent(*(QPoint*)a0, static_cast<Qt::DropAction>(a1), (QMimeData*)a2, static_cast<Qt::MouseButton>(a3), static_cast<Qt::KeyboardModifier>(a4), static_cast<QEvent::Type>(a5)); }
/*@QDragMoveEvent_delete*/ E void q_QDragMoveEvent_delete(void*p) { delete (QDragMoveEvent*)p; }
/*@QDragEnterEvent_new*/ E void* q_QDragEnterEvent_new(void*a0, long long a1, void*a2, long long a3, long long a4) { return new QDragEnterEvent(*(QPoint*)a0, static_cast<Qt::DropAction>(a1), (QMimeData*)a2, static_cast<Qt::MouseButton>(a3), static_cast<Qt::KeyboardModifier>(a4)); }
/*@QDragEnterEvent_delete*/ E void q_QDragEnterEvent_delete(void*p) { delete (QDragEnterEvent*)p; }
/*@QDragLeaveEvent_new*/ E void* q_QDragLeaveEvent_new() { return new QDragLeaveEvent(); }
/*@QDragLeaveEvent_delete*/ E void q_QDragLeaveEvent_delete(void*p) { delete (QDragLeaveEvent*)p; }
/*@QPointerEvent_delete*/ E void q_QPointerEvent_delete(void*p) { delete (QPointerEvent*)p; }
/*@QSinglePointEvent_globalPosition*/ E void* q_QSinglePointEvent_globalPosition(void*self) { return new QPointF(((QSinglePointEvent*)self)->globalPosition()); }
/*@QSinglePointEvent_position*/ E void* q_QSinglePointEvent_position(void*self) { return new QPointF(((QSinglePointEvent*)self)->position()); }
/*@QSinglePointEvent_buttons*/ E long long q_QSinglePointEvent_buttons(void*self) { return (long long)(((QSinglePointEvent*)self)->buttons()); }
/*@QSinglePointEvent_button*/ E long long q_QSinglePointEvent_button(void*self) { return (long long)(((QSinglePointEvent*)self)->button()); }
/*@QSinglePointEvent_delete*/ E void q_QSinglePointEvent_delete(void*p) { delete (QSinglePointEvent*)p; }
/*@QEnterEvent_new*/ E void* q_QEnterEvent_new(void*a0, void*a1, void*a2) { return new QEnterEvent(*(QPointF*)a0, *(QPointF*)a1, *(QPointF*)a2); }
/*@QEnterEvent_delete*/ E void q_QEnterEvent_delete(void*p) { delete (QEnterEvent*)p; }
/*@QMouseEvent_flags*/ E long long q_QMouseEvent_flags(void*self) { return (long long)(((QMouseEvent*)self)->flags()); }
/*@QMouseEvent_pos*/ E void* q_QMouseEvent_pos(void*self) { return new QPoint(((QMouseEvent*)self)->pos()); }
/*@QMouseEvent_new*/ E void* q_QMouseEvent_new(long long a0, void*a1, long long a2, long long a3, long long a4) { return new QMouseEvent(static_cast<QEvent::Type>(a0), *(QPointF*)a1, static_cast<Qt::MouseButton>(a2), static_cast<Qt::MouseButton>(a3), static_cast<Qt::KeyboardModifier>(a4)); }
/*@QMouseEvent_new_Type_PointF_PointF_MouseButton_MouseButton_KeyboardModifier*/ E void* q_QMouseEvent_new_Type_PointF_PointF_MouseButton_MouseButton_KeyboardModifier(long long a0, void*a1, void*a2, long long a3, long long a4, long long a5) { return new QMouseEvent(static_cast<QEvent::Type>(a0), *(QPointF*)a1, *(QPointF*)a2, static_cast<Qt::MouseButton>(a3), static_cast<Qt::MouseButton>(a4), static_cast<Qt::KeyboardModifier>(a5)); }
/*@QMouseEvent_new_Type_PointF_PointF_PointF_MouseButton_MouseButton_KeyboardModifier*/ E void* q_QMouseEvent_new_Type_PointF_PointF_PointF_MouseButton_MouseButton_KeyboardModifier(long long a0, void*a1, void*a2, void*a3, long long a4, long long a5, long long a6) { return new QMouseEvent(static_cast<QEvent::Type>(a0), *(QPointF*)a1, *(QPointF*)a2, *(QPointF*)a3, static_cast<Qt::MouseButton>(a4), static_cast<Qt::MouseButton>(a5), static_cast<Qt::KeyboardModifier>(a6)); }
/*@QMouseEvent_delete*/ E void q_QMouseEvent_delete(void*p) { delete (QMouseEvent*)p; }
/*@QWheelEvent_phase*/ E long long q_QWheelEvent_phase(void*self) { return (long long)(((QWheelEvent*)self)->phase()); }
/*@QWheelEvent_angleDelta*/ E void* q_QWheelEvent_angleDelta(void*self) { return new QPoint(((QWheelEvent*)self)->angleDelta()); }
/*@QWheelEvent_pixelDelta*/ E void* q_QWheelEvent_pixelDelta(void*self) { return new QPoint(((QWheelEvent*)self)->pixelDelta()); }
/*@QWheelEvent_new*/ E void* q_QWheelEvent_new(void*a0, void*a1, void*a2, void*a3, long long a4, long long a5, long long a6, int a7) { return new QWheelEvent(*(QPointF*)a0, *(QPointF*)a1, *(QPoint*)a2, *(QPoint*)a3, static_cast<Qt::MouseButton>(a4), static_cast<Qt::KeyboardModifier>(a5), static_cast<Qt::ScrollPhase>(a6), (a7!=0)); }
/*@QWheelEvent_new_PointF_PointF_Point_Point_MouseButton_KeyboardModifier_ScrollPhase_b_MouseEventSource*/ E void* q_QWheelEvent_new_PointF_PointF_Point_Point_MouseButton_KeyboardModifier_ScrollPhase_b_MouseEventSource(void*a0, void*a1, void*a2, void*a3, long long a4, long long a5, long long a6, int a7, long long a8) { return new QWheelEvent(*(QPointF*)a0, *(QPointF*)a1, *(QPoint*)a2, *(QPoint*)a3, static_cast<Qt::MouseButton>(a4), static_cast<Qt::KeyboardModifier>(a5), static_cast<Qt::ScrollPhase>(a6), (a7!=0), static_cast<Qt::MouseEventSource>(a8)); }
/*@QWheelEvent_delete*/ E void q_QWheelEvent_delete(void*p) { delete (QWheelEvent*)p; }
/*@QFont_new*/ E void* q_QFont_new() { return new QFont(); }
/*@QFont_bold*/ E int q_QFont_bold(void*self) { return ((QFont*)self)->bold()?1:0; }
/*@QFont_toString*/ E void* q_QFont_toString(void*self) { return new QString(((QFont*)self)->toString()); }
/*@QFont_key*/ E void* q_QFont_key(void*self) { return new QString(((QFont*)self)->key()); }
/*@QFont_style*/ E long long q_QFont_style(void*self) { return (long long)(((QFont*)self)->style()); }
/*@QFont_pixelSize*/ E long long q_QFont_pixelSize(void*self) { return (long long)(((QFont*)self)->pixelSize()); }
/*@QFont_pointSizeF*/ E double q_QFont_pointSizeF(void*self) { return ((QFont*)self)->pointSizeF(); }
/*@QFont_new_ss*/ E void* q_QFont_new_ss(const char*a0, size_t n0) { return new QFont(unlist(a0,n0)); }
/*@QFont_new_s*/ E void* q_QFont_new_s(const char*a0, size_t n0) { return new QFont(QString::fromUtf8(a0,n0)); }
/*@QFont_new_Font*/ E void* q_QFont_new_Font(void*a0) { return new QFont(*(QFont*)a0); }
/*@QFont_swap*/ E void q_QFont_swap(void*self, void*a0) { ((QFont*)self)->swap(*(QFont*)a0); }
/*@QFont_setBold*/ E void q_QFont_setBold(void*self, int a0) { ((QFont*)self)->setBold((a0!=0)); }
/*@QFont_resolve*/ E void* q_QFont_resolve(void*self, void*a0) { return new QFont(((QFont*)self)->resolve(*(QFont*)a0)); }
/*@QFont_fromString*/ E int q_QFont_fromString(void*self, const char*a0, size_t n0) { return ((QFont*)self)->fromString(QString::fromUtf8(a0,n0))?1:0; }
/*@QFont_setStyle*/ E void q_QFont_setStyle(void*self, long long a0) { ((QFont*)self)->setStyle(static_cast<QFont::Style>(a0)); }
/*@QFont_setWeight*/ E void q_QFont_setWeight(void*self, long long a0) { ((QFont*)self)->setWeight(AnyInt{a0}); }
/*@QFont_setPixelSize*/ E void q_QFont_setPixelSize(void*self, long long a0) { ((QFont*)self)->setPixelSize((int)a0); }
/*@QFont_setPointSizeF*/ E void q_QFont_setPointSizeF(void*self, double a0) { ((QFont*)self)->setPointSizeF(a0); }
/*@QFont_new_ss_i*/ E void* q_QFont_new_ss_i(const char*a0, size_t n0, long long a1) { return new QFont(unlist(a0,n0), (int)a1); }
/*@QFont_new_s_i*/ E void* q_QFont_new_s_i(const char*a0, size_t n0, long long a1) { return new QFont(QString::fromUtf8(a0,n0), (int)a1); }
/*@QFont_setLetterSpacing*/ E void q_QFont_setLetterSpacing(void*self, long long a0, double a1) { ((QFont*)self)->setLetterSpacing(static_cast<QFont::SpacingType>(a0), a1); }
/*@QFont_new_ss_i_i*/ E void* q_QFont_new_ss_i_i(const char*a0, size_t n0, long long a1, long long a2) { return new QFont(unlist(a0,n0), (int)a1, (int)a2); }
/*@QFont_new_s_i_i*/ E void* q_QFont_new_s_i_i(const char*a0, size_t n0, long long a1, long long a2) { return new QFont(QString::fromUtf8(a0,n0), (int)a1, (int)a2); }
/*@QFont_new_ss_i_i_b*/ E void* q_QFont_new_ss_i_i_b(const char*a0, size_t n0, long long a1, long long a2, int a3) { return new QFont(unlist(a0,n0), (int)a1, (int)a2, (a3!=0)); }
/*@QFont_new_s_i_i_b*/ E void* q_QFont_new_s_i_i_b(const char*a0, size_t n0, long long a1, long long a2, int a3) { return new QFont(QString::fromUtf8(a0,n0), (int)a1, (int)a2, (a3!=0)); }
/*@QFont_clone*/ E void* q_QFont_clone(void*p) { return new QFont(*(QFont*)p); }
/*@QFont_drop*/ E void q_QFont_drop(void*p) { delete (QFont*)p; }
/*@QFontDatabase_new*/ E void* q_QFontDatabase_new(void*a0) { return new QFontDatabase(*(QFontDatabase*)a0); }
/*@QFontDatabase_addApplicationFont*/ E long long q_QFontDatabase_addApplicationFont(const char*a0, size_t n0) { return (long long)(QFontDatabase::addApplicationFont(QString::fromUtf8(a0,n0))); }
/*@QFontDatabase_bold*/ E int q_QFontDatabase_bold(const char*a0, size_t n0, const char*a1, size_t n1) { return QFontDatabase::bold(QString::fromUtf8(a0,n0), QString::fromUtf8(a1,n1))?1:0; }
/*@QFontDatabase_font*/ E void* q_QFontDatabase_font(const char*a0, size_t n0, const char*a1, size_t n1, long long a2) { return new QFont(QFontDatabase::font(QString::fromUtf8(a0,n0), QString::fromUtf8(a1,n1), (int)a2)); }
/*@QFontDatabase_clone*/ E void* q_QFontDatabase_clone(void*p) { return new QFontDatabase(*(QFontDatabase*)p); }
/*@QFontDatabase_drop*/ E void q_QFontDatabase_drop(void*p) { delete (QFontDatabase*)p; }
/*@QFontMetrics_height*/ E long long q_QFontMetrics_height(void*self) { return (long long)(((QFontMetrics*)self)->height()); }
/*@QFontMetrics_new*/ E void* q_QFontMetrics_new(void*a0) { return new QFontMetrics(*(QFont*)a0); }
/*@QFontMetrics_new_FontMetrics*/ E void* q_QFontMetrics_new_FontMetrics(void*a0) { return new QFontMetrics(*(QFontMetrics*)a0); }
/*@QFontMetrics_horizontalAdvance*/ E long long q_QFontMetrics_horizontalAdvance(void*self, const char*a0, size_t n0) { return (long long)(((QFontMetrics*)self)->horizontalAdvance(QString::fromUtf8(a0,n0))); }
/*@QFontMetrics_swap*/ E void q_QFontMetrics_swap(void*self, void*a0) { ((QFontMetrics*)self)->swap(*(QFontMetrics*)a0); }
/*@QFontMetrics_new_Font_PaintDevice*/ E void* q_QFontMetrics_new_Font_PaintDevice(void*a0, void*a1) { return new QFontMetrics(*(QFont*)a0, (QPaintDevice*)a1); }
/*@QFontMetrics_horizontalAdvance_s_i*/ E long long q_QFontMetrics_horizontalAdvance_s_i(void*self, const char*a0, size_t n0, long long a1) { return (long long)(((QFontMetrics*)self)->horizontalAdvance(QString::fromUtf8(a0,n0), (int)a1)); }
/*@QFontMetrics_size*/ E void* q_QFontMetrics_size(void*self, long long a0, const char*a1, size_t n1) { return new QSize(((QFontMetrics*)self)->size((int)a0, QString::fromUtf8(a1,n1))); }
/*@QFontMetrics_elidedText*/ E void* q_QFontMetrics_elidedText(void*self, const char*a0, size_t n0, long long a1, long long a2) { return new QString(((QFontMetrics*)self)->elidedText(QString::fromUtf8(a0,n0), static_cast<Qt::TextElideMode>(a1), (int)a2)); }
/*@QFontMetrics_size_i_s_i*/ E void* q_QFontMetrics_size_i_s_i(void*self, long long a0, const char*a1, size_t n1, long long a2) { return new QSize(((QFontMetrics*)self)->size((int)a0, QString::fromUtf8(a1,n1), (int)a2)); }
/*@QFontMetrics_elidedText_s_TextElideMode_i_i*/ E void* q_QFontMetrics_elidedText_s_TextElideMode_i_i(void*self, const char*a0, size_t n0, long long a1, long long a2, long long a3) { return new QString(((QFontMetrics*)self)->elidedText(QString::fromUtf8(a0,n0), static_cast<Qt::TextElideMode>(a1), (int)a2, (int)a3)); }
/*@QFontMetrics_clone*/ E void* q_QFontMetrics_clone(void*p) { return new QFontMetrics(*(QFontMetrics*)p); }
/*@QFontMetrics_drop*/ E void q_QFontMetrics_drop(void*p) { delete (QFontMetrics*)p; }
/*@QGuiApplication_sync*/ E void q_QGuiApplication_sync() { QGuiApplication::sync(); }
/*@QGuiApplication_devicePixelRatio*/ E double q_QGuiApplication_devicePixelRatio(void*self) { return ((QGuiApplication*)self)->devicePixelRatio(); }
/*@QGuiApplication_exec*/ E long long q_QGuiApplication_exec() { return (long long)(QGuiApplication::exec()); }
/*@QGuiApplication_palette*/ E void* q_QGuiApplication_palette() { return new QPalette(QGuiApplication::palette()); }
/*@QGuiApplication_clipboard*/ E void* q_QGuiApplication_clipboard() { return reg((QObject*)(QGuiApplication::clipboard())); }
/*@QGuiApplication_font*/ E void* q_QGuiApplication_font() { return new QFont(QGuiApplication::font()); }
/*@QGuiApplication_restoreOverrideCursor*/ E void q_QGuiApplication_restoreOverrideCursor() { QGuiApplication::restoreOverrideCursor(); }
/*@QGuiApplication_screens*/ E void* q_QGuiApplication_screens() { return packlist(QGuiApplication::screens()); }
/*@QGuiApplication_primaryScreen*/ E void* q_QGuiApplication_primaryScreen() { return reg((QObject*)(QGuiApplication::primaryScreen())); }
/*@QGuiApplication_screenAt*/ E void* q_QGuiApplication_screenAt(void*a0) { return reg((QObject*)(QGuiApplication::screenAt(*(QPoint*)a0))); }
/*@QGuiApplication_setWindowIcon*/ E void q_QGuiApplication_setWindowIcon(void*a0) { QGuiApplication::setWindowIcon(*(QIcon*)a0); }
/*@QGuiApplication_setLayoutDirection*/ E void q_QGuiApplication_setLayoutDirection(long long a0) { QGuiApplication::setLayoutDirection(static_cast<Qt::LayoutDirection>(a0)); }
/*@QGuiApplication_setFont*/ E void q_QGuiApplication_setFont(void*a0) { QGuiApplication::setFont(*(QFont*)a0); }
/*@QGuiApplication_setOverrideCursor*/ E void q_QGuiApplication_setOverrideCursor(void*a0) { QGuiApplication::setOverrideCursor(*(QCursor*)a0); }
/*@QGuiApplication_notify*/ E int q_QGuiApplication_notify(void*self, void*a0, void*a1) { return ((QGuiApplication*)self)->notify((QObject*)a0, (QEvent*)a1)?1:0; }
/*@QGuiApplication_on_applicationStateChanged*/ E void q_QGuiApplication_on_applicationStateChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QGuiApplication*)self), (&QGuiApplication::applicationStateChanged), ctx, mk1<Qt::ApplicationState>(d,f,r)); }
/*@QIcon_new*/ E void* q_QIcon_new() { return new QIcon(); }
/*@QIcon_name*/ E void* q_QIcon_name(void*self) { return new QString(((QIcon*)self)->name()); }
/*@QIcon_isNull*/ E int q_QIcon_isNull(void*self) { return ((QIcon*)self)->isNull()?1:0; }
/*@QIcon_new_Pixmap*/ E void* q_QIcon_new_Pixmap(void*a0) { return new QIcon(*(QPixmap*)a0); }
/*@QIcon_new_Icon*/ E void* q_QIcon_new_Icon(void*a0) { return new QIcon(*(QIcon*)a0); }
/*@QIcon_new_s*/ E void* q_QIcon_new_s(const char*a0, size_t n0) { return new QIcon(QString::fromUtf8(a0,n0)); }
/*@QIcon_swap*/ E void q_QIcon_swap(void*self, void*a0) { ((QIcon*)self)->swap(*(QIcon*)a0); }
/*@QIcon_addPixmap*/ E void q_QIcon_addPixmap(void*self, void*a0) { ((QIcon*)self)->addPixmap(*(QPixmap*)a0); }
/*@QIcon_pixmap*/ E void* q_QIcon_pixmap(void*self, void*a0) { return new QPixmap(((QIcon*)self)->pixmap(*(QSize*)a0)); }
/*@QIcon_pixmap_i*/ E void* q_QIcon_pixmap_i(void*self, long long a0) { return new QPixmap(((QIcon*)self)->pixmap((int)a0)); }
/*@QIcon_addPixmap_Pixmap_Mode*/ E void q_QIcon_addPixmap_Pixmap_Mode(void*self, void*a0, long long a1) { ((QIcon*)self)->addPixmap(*(QPixmap*)a0, static_cast<QIcon::Mode>(a1)); }
/*@QIcon_pixmap_Size_f*/ E void* q_QIcon_pixmap_Size_f(void*self, void*a0, double a1) { return new QPixmap(((QIcon*)self)->pixmap(*(QSize*)a0, a1)); }
/*@QIcon_pixmap_Size_Mode*/ E void* q_QIcon_pixmap_Size_Mode(void*self, void*a0, long long a1) { return new QPixmap(((QIcon*)self)->pixmap(*(QSize*)a0, static_cast<QIcon::Mode>(a1))); }
/*@QIcon_pixmap_i_i*/ E void* q_QIcon_pixmap_i_i(void*self, long long a0, long long a1) { return new QPixmap(((QIcon*)self)->pixmap((int)a0, (int)a1)); }
/*@QIcon_pixmap_i_Mode*/ E void* q_QIcon_pixmap_i_Mode(void*self, long long a0, long long a1) { return new QPixmap(((QIcon*)self)->pixmap((int)a0, static_cast<QIcon::Mode>(a1))); }
/*@QIcon_addPixmap_Pixmap_Mode_State*/ E void q_QIcon_addPixmap_Pixmap_Mode_State(void*self, void*a0, long long a1, long long a2) { ((QIcon*)self)->addPixmap(*(QPixmap*)a0, static_cast<QIcon::Mode>(a1), static_cast<QIcon::State>(a2)); }
/*@QIcon_pixmap_Size_f_Mode*/ E void* q_QIcon_pixmap_Size_f_Mode(void*self, void*a0, double a1, long long a2) { return new QPixmap(((QIcon*)self)->pixmap(*(QSize*)a0, a1, static_cast<QIcon::Mode>(a2))); }
/*@QIcon_pixmap_Size_Mode_State*/ E void* q_QIcon_pixmap_Size_Mode_State(void*self, void*a0, long long a1, long long a2) { return new QPixmap(((QIcon*)self)->pixmap(*(QSize*)a0, static_cast<QIcon::Mode>(a1), static_cast<QIcon::State>(a2))); }
/*@QIcon_pixmap_i_i_Mode*/ E void* q_QIcon_pixmap_i_i_Mode(void*self, long long a0, long long a1, long long a2) { return new QPixmap(((QIcon*)self)->pixmap((int)a0, (int)a1, static_cast<QIcon::Mode>(a2))); }
/*@QIcon_pixmap_i_Mode_State*/ E void* q_QIcon_pixmap_i_Mode_State(void*self, long long a0, long long a1, long long a2) { return new QPixmap(((QIcon*)self)->pixmap((int)a0, static_cast<QIcon::Mode>(a1), static_cast<QIcon::State>(a2))); }
/*@QIcon_pixmap_Size_f_Mode_State*/ E void* q_QIcon_pixmap_Size_f_Mode_State(void*self, void*a0, double a1, long long a2, long long a3) { return new QPixmap(((QIcon*)self)->pixmap(*(QSize*)a0, a1, static_cast<QIcon::Mode>(a2), static_cast<QIcon::State>(a3))); }
/*@QIcon_pixmap_i_i_Mode_State*/ E void* q_QIcon_pixmap_i_i_Mode_State(void*self, long long a0, long long a1, long long a2, long long a3) { return new QPixmap(((QIcon*)self)->pixmap((int)a0, (int)a1, static_cast<QIcon::Mode>(a2), static_cast<QIcon::State>(a3))); }
/*@QIcon_clone*/ E void* q_QIcon_clone(void*p) { return new QIcon(*(QIcon*)p); }
/*@QIcon_drop*/ E void q_QIcon_drop(void*p) { delete (QIcon*)p; }
/*@QImage_new*/ E void* q_QImage_new() { return new QImage(); }
/*@QImage_flip*/ E void q_QImage_flip(void*self) { ((QImage*)self)->flip(); }
/*@QImage_devicePixelRatio*/ E double q_QImage_devicePixelRatio(void*self) { return ((QImage*)self)->devicePixelRatio(); }
/*@QImage_text*/ E void* q_QImage_text(void*self) { return new QString(((QImage*)self)->text()); }
/*@QImage_rect*/ E void* q_QImage_rect(void*self) { return new QRect(((QImage*)self)->rect()); }
/*@QImage_size*/ E void* q_QImage_size(void*self) { return new QSize(((QImage*)self)->size()); }
/*@QImage_height*/ E long long q_QImage_height(void*self) { return (long long)(((QImage*)self)->height()); }
/*@QImage_width*/ E long long q_QImage_width(void*self) { return (long long)(((QImage*)self)->width()); }
/*@QImage_format*/ E long long q_QImage_format(void*self) { return (long long)(((QImage*)self)->format()); }
/*@QImage_copy*/ E void* q_QImage_copy(void*self) { return new QImage(((QImage*)self)->copy()); }
/*@QImage_isNull*/ E int q_QImage_isNull(void*self) { return ((QImage*)self)->isNull()?1:0; }
/*@QImage_new_s*/ E void* q_QImage_new_s(const char*a0, size_t n0) { return new QImage(QString::fromUtf8(a0,n0)); }
/*@QImage_new_Image*/ E void* q_QImage_new_Image(void*a0) { return new QImage(*(QImage*)a0); }
/*@QImage_flip_Orientation*/ E void q_QImage_flip_Orientation(void*self, long long a0) { ((QImage*)self)->flip(static_cast<Qt::Orientation>(a0)); }
/*@QImage_pixelColor*/ E void* q_QImage_pixelColor(void*self, void*a0) { return new QColor(((QImage*)self)->pixelColor(*(QPoint*)a0)); }
/*@QImage_setDevicePixelRatio*/ E void q_QImage_setDevicePixelRatio(void*self, double a0) { ((QImage*)self)->setDevicePixelRatio(a0); }
/*@QImage_swap*/ E void q_QImage_swap(void*self, void*a0) { ((QImage*)self)->swap(*(QImage*)a0); }
/*@QImage_text_s*/ E void* q_QImage_text_s(void*self, const char*a0, size_t n0) { return new QString(((QImage*)self)->text(QString::fromUtf8(a0,n0))); }
/*@QImage_setOffset*/ E void q_QImage_setOffset(void*self, void*a0) { ((QImage*)self)->setOffset(*(QPoint*)a0); }
/*@QImage_save*/ E int q_QImage_save(void*self, const char*a0, size_t n0) { return ((QImage*)self)->save(Str{QByteArray(a0,n0)})?1:0; }
/*@QImage_save_IODevice*/ E int q_QImage_save_IODevice(void*self, void*a0) { return ((QImage*)self)->save((QIODevice*)a0)?1:0; }
/*@QImage_loadFromData*/ E int q_QImage_loadFromData(void*self, const char*a0, size_t n0) { return ((QImage*)self)->loadFromData(QByteArray(a0,n0))?1:0; }
/*@QImage_load*/ E int q_QImage_load(void*self, const char*a0, size_t n0) { return ((QImage*)self)->load(Str{QByteArray(a0,n0)})?1:0; }
/*@QImage_scaledToWidth*/ E void* q_QImage_scaledToWidth(void*self, long long a0) { return new QImage(((QImage*)self)->scaledToWidth((int)a0)); }
/*@QImage_scaled*/ E void* q_QImage_scaled(void*self, void*a0) { return new QImage(((QImage*)self)->scaled(*(QSize*)a0)); }
/*@QImage_fill*/ E void q_QImage_fill(void*self, long long a0) { ((QImage*)self)->fill((int)a0); }
/*@QImage_fill_GlobalColor*/ E void q_QImage_fill_GlobalColor(void*self, long long a0) { ((QImage*)self)->fill(static_cast<Qt::GlobalColor>(a0)); }
/*@QImage_fill_Color*/ E void q_QImage_fill_Color(void*self, void*a0) { ((QImage*)self)->fill(*(QColor*)a0); }
/*@QImage_color*/ E long long q_QImage_color(void*self, long long a0) { return (long long)(((QImage*)self)->color((int)a0)); }
/*@QImage_copy_Rect*/ E void* q_QImage_copy_Rect(void*self, void*a0) { return new QImage(((QImage*)self)->copy(*(QRect*)a0)); }
/*@QImage_new_Size_Format*/ E void* q_QImage_new_Size_Format(void*a0, long long a1) { return new QImage(*(QSize*)a0, static_cast<QImage::Format>(a1)); }
/*@QImage_new_s_s*/ E void* q_QImage_new_s_s(const char*a0, size_t n0, const char*a1, size_t n1) { return new QImage(Str{QByteArray(a0,n0)}, Str{QByteArray(a1,n1)}); }
/*@QImage_pixelColor_i_i*/ E void* q_QImage_pixelColor_i_i(void*self, long long a0, long long a1) { return new QColor(((QImage*)self)->pixelColor((int)a0, (int)a1)); }
/*@QImage_setText*/ E void q_QImage_setText(void*self, const char*a0, size_t n0, const char*a1, size_t n1) { ((QImage*)self)->setText(QString::fromUtf8(a0,n0), QString::fromUtf8(a1,n1)); }
/*@QImage_save_s_s*/ E int q_QImage_save_s_s(void*self, const char*a0, size_t n0, const char*a1, size_t n1) { return ((QImage*)self)->save(Str{QByteArray(a0,n0)}, Str{QByteArray(a1,n1)})?1:0; }
/*@QImage_save_IODevice_s*/ E int q_QImage_save_IODevice_s(void*self, void*a0, const char*a1, size_t n1) { return ((QImage*)self)->save((QIODevice*)a0, Str{QByteArray(a1,n1)})?1:0; }
/*@QImage_loadFromData_y_s*/ E int q_QImage_loadFromData_y_s(void*self, const char*a0, size_t n0, const char*a1, size_t n1) { return ((QImage*)self)->loadFromData(QByteArray(a0,n0), Str{QByteArray(a1,n1)})?1:0; }
/*@QImage_load_IODevice_s*/ E int q_QImage_load_IODevice_s(void*self, void*a0, const char*a1, size_t n1) { return ((QImage*)self)->load((QIODevice*)a0, Str{QByteArray(a1,n1)})?1:0; }
/*@QImage_load_s_s*/ E int q_QImage_load_s_s(void*self, const char*a0, size_t n0, const char*a1, size_t n1) { return ((QImage*)self)->load(Str{QByteArray(a0,n0)}, Str{QByteArray(a1,n1)})?1:0; }
/*@QImage_scaledToWidth_i_TransformationMode*/ E void* q_QImage_scaledToWidth_i_TransformationMode(void*self, long long a0, long long a1) { return new QImage(((QImage*)self)->scaledToWidth((int)a0, static_cast<Qt::TransformationMode>(a1))); }
/*@QImage_scaled_i_i*/ E void* q_QImage_scaled_i_i(void*self, long long a0, long long a1) { return new QImage(((QImage*)self)->scaled((int)a0, (int)a1)); }
/*@QImage_scaled_Size_AspectRatioMode*/ E void* q_QImage_scaled_Size_AspectRatioMode(void*self, void*a0, long long a1) { return new QImage(((QImage*)self)->scaled(*(QSize*)a0, static_cast<Qt::AspectRatioMode>(a1))); }
/*@QImage_setColor*/ E void q_QImage_setColor(void*self, long long a0, long long a1) { ((QImage*)self)->setColor((int)a0, (int)a1); }
/*@QImage_new_i_i_Format*/ E void* q_QImage_new_i_i_Format(long long a0, long long a1, long long a2) { return new QImage((int)a0, (int)a1, static_cast<QImage::Format>(a2)); }
/*@QImage_save_s_s_i*/ E int q_QImage_save_s_s_i(void*self, const char*a0, size_t n0, const char*a1, size_t n1, long long a2) { return ((QImage*)self)->save(Str{QByteArray(a0,n0)}, Str{QByteArray(a1,n1)}, AnyInt{a2})?1:0; }
/*@QImage_save_IODevice_s_i*/ E int q_QImage_save_IODevice_s_i(void*self, void*a0, const char*a1, size_t n1, long long a2) { return ((QImage*)self)->save((QIODevice*)a0, Str{QByteArray(a1,n1)}, AnyInt{a2})?1:0; }
/*@QImage_scaled_i_i_AspectRatioMode*/ E void* q_QImage_scaled_i_i_AspectRatioMode(void*self, long long a0, long long a1, long long a2) { return new QImage(((QImage*)self)->scaled((int)a0, (int)a1, static_cast<Qt::AspectRatioMode>(a2))); }
/*@QImage_scaled_Size_AspectRatioMode_TransformationMode*/ E void* q_QImage_scaled_Size_AspectRatioMode_TransformationMode(void*self, void*a0, long long a1, long long a2) { return new QImage(((QImage*)self)->scaled(*(QSize*)a0, static_cast<Qt::AspectRatioMode>(a1), static_cast<Qt::TransformationMode>(a2))); }
/*@QImage_scaled_i_i_AspectRatioMode_TransformationMode*/ E void* q_QImage_scaled_i_i_AspectRatioMode_TransformationMode(void*self, long long a0, long long a1, long long a2, long long a3) { return new QImage(((QImage*)self)->scaled((int)a0, (int)a1, static_cast<Qt::AspectRatioMode>(a2), static_cast<Qt::TransformationMode>(a3))); }
/*@QImage_copy_i_i_i_i*/ E void* q_QImage_copy_i_i_i_i(void*self, long long a0, long long a1, long long a2, long long a3) { return new QImage(((QImage*)self)->copy((int)a0, (int)a1, (int)a2, (int)a3)); }
/*@QImage_clone*/ E void* q_QImage_clone(void*p) { return new QImage(*(QImage*)p); }
/*@QImage_drop*/ E void q_QImage_drop(void*p) { delete (QImage*)p; }
/*@QKeySequence_new*/ E void* q_QKeySequence_new() { return new QKeySequence(); }
/*@QKeySequence_toString*/ E void* q_QKeySequence_toString(void*self) { return new QString(((QKeySequence*)self)->toString()); }
/*@QKeySequence_isEmpty*/ E int q_QKeySequence_isEmpty(void*self) { return ((QKeySequence*)self)->isEmpty()?1:0; }
/*@QKeySequence_count*/ E long long q_QKeySequence_count(void*self) { return (long long)(((QKeySequence*)self)->count()); }
/*@QKeySequence_new_KeySequence*/ E void* q_QKeySequence_new_KeySequence(void*a0) { return new QKeySequence(*(QKeySequence*)a0); }
/*@QKeySequence_new_StandardKey*/ E void* q_QKeySequence_new_StandardKey(long long a0) { return new QKeySequence(static_cast<QKeySequence::StandardKey>(a0)); }
/*@QKeySequence_new_s*/ E void* q_QKeySequence_new_s(const char*a0, size_t n0) { return new QKeySequence(QString::fromUtf8(a0,n0)); }
/*@QKeySequence_new_i*/ E void* q_QKeySequence_new_i(long long a0) { return new QKeySequence((int)a0); }
/*@QKeySequence_fromString*/ E void* q_QKeySequence_fromString(const char*a0, size_t n0) { return new QKeySequence(QKeySequence::fromString(QString::fromUtf8(a0,n0))); }
/*@QKeySequence_toString_SequenceFormat*/ E void* q_QKeySequence_toString_SequenceFormat(void*self, long long a0) { return new QString(((QKeySequence*)self)->toString(static_cast<QKeySequence::SequenceFormat>(a0))); }
/*@QKeySequence_swap*/ E void q_QKeySequence_swap(void*self, void*a0) { ((QKeySequence*)self)->swap(*(QKeySequence*)a0); }
/*@QKeySequence_new_s_SequenceFormat*/ E void* q_QKeySequence_new_s_SequenceFormat(const char*a0, size_t n0, long long a1) { return new QKeySequence(QString::fromUtf8(a0,n0), static_cast<QKeySequence::SequenceFormat>(a1)); }
/*@QKeySequence_new_i_i*/ E void* q_QKeySequence_new_i_i(long long a0, long long a1) { return new QKeySequence((int)a0, (int)a1); }
/*@QKeySequence_fromString_s_SequenceFormat*/ E void* q_QKeySequence_fromString_s_SequenceFormat(const char*a0, size_t n0, long long a1) { return new QKeySequence(QKeySequence::fromString(QString::fromUtf8(a0,n0), static_cast<QKeySequence::SequenceFormat>(a1))); }
/*@QKeySequence_new_i_i_i*/ E void* q_QKeySequence_new_i_i_i(long long a0, long long a1, long long a2) { return new QKeySequence((int)a0, (int)a1, (int)a2); }
/*@QKeySequence_new_i_i_i_i*/ E void* q_QKeySequence_new_i_i_i_i(long long a0, long long a1, long long a2, long long a3) { return new QKeySequence((int)a0, (int)a1, (int)a2, (int)a3); }
/*@QKeySequence_clone*/ E void* q_QKeySequence_clone(void*p) { return new QKeySequence(*(QKeySequence*)p); }
/*@QKeySequence_drop*/ E void q_QKeySequence_drop(void*p) { delete (QKeySequence*)p; }
/*@QPagedPaintDevice_delete*/ E void q_QPagedPaintDevice_delete(void*p) { delete (QPagedPaintDevice*)p; }
/*@QPainter_new*/ E void* q_QPainter_new() { return new QPainter(); }
/*@QPainter_viewport*/ E void* q_QPainter_viewport(void*self) { return new QRect(((QPainter*)self)->viewport()); }
/*@QPainter_window*/ E void* q_QPainter_window(void*self) { return new QRect(((QPainter*)self)->window()); }
/*@QPainter_restore*/ E void q_QPainter_restore(void*self) { ((QPainter*)self)->restore(); }
/*@QPainter_save*/ E void q_QPainter_save(void*self) { ((QPainter*)self)->save(); }
/*@QPainter_fontMetrics*/ E void* q_QPainter_fontMetrics(void*self) { return new QFontMetrics(((QPainter*)self)->fontMetrics()); }
/*@QPainter_font*/ E void* q_QPainter_font(void*self) { return new QFont(((QPainter*)self)->font()); }
/*@QPainter_isActive*/ E int q_QPainter_isActive(void*self) { return ((QPainter*)self)->isActive()?1:0; }
/*@QPainter_end*/ E int q_QPainter_end(void*self) { return ((QPainter*)self)->end()?1:0; }
/*@QPainter_new_PaintDevice*/ E void* q_QPainter_new_PaintDevice(void*a0) { return new QPainter((QPaintDevice*)a0); }
/*@QPainter_setOpacity*/ E void q_QPainter_setOpacity(void*self, double a0) { ((QPainter*)self)->setOpacity(a0); }
/*@QPainter_drawPoint*/ E void q_QPainter_drawPoint(void*self, void*a0) { ((QPainter*)self)->drawPoint(*(QPointF*)a0); }
/*@QPainter_drawPoint_Point*/ E void q_QPainter_drawPoint_Point(void*self, void*a0) { ((QPainter*)self)->drawPoint(*(QPoint*)a0); }
/*@QPainter_drawRect*/ E void q_QPainter_drawRect(void*self, void*a0) { ((QPainter*)self)->drawRect(*(QRectF*)a0); }
/*@QPainter_drawRect_Rect*/ E void q_QPainter_drawRect_Rect(void*self, void*a0) { ((QPainter*)self)->drawRect(*(QRect*)a0); }
/*@QPainter_setRenderHint*/ E void q_QPainter_setRenderHint(void*self, long long a0) { ((QPainter*)self)->setRenderHint(static_cast<QPainter::RenderHint>(a0)); }
/*@QPainter_setLayoutDirection*/ E void q_QPainter_setLayoutDirection(void*self, long long a0) { ((QPainter*)self)->setLayoutDirection(static_cast<Qt::LayoutDirection>(a0)); }
/*@QPainter_drawPolygon*/ E void q_QPainter_drawPolygon(void*self, void*a0) { ((QPainter*)self)->drawPolygon(*(QPolygonF*)a0); }
/*@QPainter_drawPolyline*/ E void q_QPainter_drawPolyline(void*self, void*a0) { ((QPainter*)self)->drawPolyline(*(QPolygonF*)a0); }
/*@QPainter_drawEllipse*/ E void q_QPainter_drawEllipse(void*self, void*a0) { ((QPainter*)self)->drawEllipse(*(QRectF*)a0); }
/*@QPainter_drawEllipse_Rect*/ E void q_QPainter_drawEllipse_Rect(void*self, void*a0) { ((QPainter*)self)->drawEllipse(*(QRect*)a0); }
/*@QPainter_drawPath*/ E void q_QPainter_drawPath(void*self, void*a0) { ((QPainter*)self)->drawPath(*(QPainterPath*)a0); }
/*@QPainter_translate*/ E void q_QPainter_translate(void*self, void*a0) { ((QPainter*)self)->translate(*(QPointF*)a0); }
/*@QPainter_translate_Point*/ E void q_QPainter_translate_Point(void*self, void*a0) { ((QPainter*)self)->translate(*(QPoint*)a0); }
/*@QPainter_rotate*/ E void q_QPainter_rotate(void*self, double a0) { ((QPainter*)self)->rotate(a0); }
/*@QPainter_setClipping*/ E void q_QPainter_setClipping(void*self, int a0) { ((QPainter*)self)->setClipping((a0!=0)); }
/*@QPainter_setClipPath*/ E void q_QPainter_setClipPath(void*self, void*a0) { ((QPainter*)self)->setClipPath(*(QPainterPath*)a0); }
/*@QPainter_setBrush*/ E void q_QPainter_setBrush(void*self, void*a0) { ((QPainter*)self)->setBrush(*(QBrush*)a0); }
/*@QPainter_setBrush_BrushStyle*/ E void q_QPainter_setBrush_BrushStyle(void*self, long long a0) { ((QPainter*)self)->setBrush(static_cast<Qt::BrushStyle>(a0)); }
/*@QPainter_setPen*/ E void q_QPainter_setPen(void*self, void*a0) { ((QPainter*)self)->setPen(*(QColor*)a0); }
/*@QPainter_setPen_Pen*/ E void q_QPainter_setPen_Pen(void*self, void*a0) { ((QPainter*)self)->setPen(*(QPen*)a0); }
/*@QPainter_setPen_PenStyle*/ E void q_QPainter_setPen_PenStyle(void*self, long long a0) { ((QPainter*)self)->setPen(static_cast<Qt::PenStyle>(a0)); }
/*@QPainter_setFont*/ E void q_QPainter_setFont(void*self, void*a0) { ((QPainter*)self)->setFont(*(QFont*)a0); }
/*@QPainter_drawImage*/ E void q_QPainter_drawImage(void*self, void*a0, void*a1) { ((QPainter*)self)->drawImage(*(QRectF*)a0, *(QImage*)a1); }
/*@QPainter_drawImage_Rect_Image*/ E void q_QPainter_drawImage_Rect_Image(void*self, void*a0, void*a1) { ((QPainter*)self)->drawImage(*(QRect*)a0, *(QImage*)a1); }
/*@QPainter_drawImage_PointF_Image*/ E void q_QPainter_drawImage_PointF_Image(void*self, void*a0, void*a1) { ((QPainter*)self)->drawImage(*(QPointF*)a0, *(QImage*)a1); }
/*@QPainter_drawImage_Point_Image*/ E void q_QPainter_drawImage_Point_Image(void*self, void*a0, void*a1) { ((QPainter*)self)->drawImage(*(QPoint*)a0, *(QImage*)a1); }
/*@QPainter_drawPoint_i_i*/ E void q_QPainter_drawPoint_i_i(void*self, long long a0, long long a1) { ((QPainter*)self)->drawPoint((int)a0, (int)a1); }
/*@QPainter_drawLine*/ E void q_QPainter_drawLine(void*self, void*a0, void*a1) { ((QPainter*)self)->drawLine(*(QPoint*)a0, *(QPoint*)a1); }
/*@QPainter_drawLine_PointF_PointF*/ E void q_QPainter_drawLine_PointF_PointF(void*self, void*a0, void*a1) { ((QPainter*)self)->drawLine(*(QPointF*)a0, *(QPointF*)a1); }
/*@QPainter_setRenderHint_RenderHint_b*/ E void q_QPainter_setRenderHint_RenderHint_b(void*self, long long a0, int a1) { ((QPainter*)self)->setRenderHint(static_cast<QPainter::RenderHint>(a0), (a1!=0)); }
/*@QPainter_fillRect*/ E void q_QPainter_fillRect(void*self, void*a0, void*a1) { ((QPainter*)self)->fillRect(*(QRectF*)a0, *(QBrush*)a1); }
/*@QPainter_fillRect_Rect_Brush*/ E void q_QPainter_fillRect_Rect_Brush(void*self, void*a0, void*a1) { ((QPainter*)self)->fillRect(*(QRect*)a0, *(QBrush*)a1); }
/*@QPainter_fillRect_RectF_Color*/ E void q_QPainter_fillRect_RectF_Color(void*self, void*a0, void*a1) { ((QPainter*)self)->fillRect(*(QRectF*)a0, *(QColor*)a1); }
/*@QPainter_fillRect_Rect_Color*/ E void q_QPainter_fillRect_Rect_Color(void*self, void*a0, void*a1) { ((QPainter*)self)->fillRect(*(QRect*)a0, *(QColor*)a1); }
/*@QPainter_fillRect_Rect_GlobalColor*/ E void q_QPainter_fillRect_Rect_GlobalColor(void*self, void*a0, long long a1) { ((QPainter*)self)->fillRect(*(QRect*)a0, static_cast<Qt::GlobalColor>(a1)); }
/*@QPainter_fillRect_RectF_GlobalColor*/ E void q_QPainter_fillRect_RectF_GlobalColor(void*self, void*a0, long long a1) { ((QPainter*)self)->fillRect(*(QRectF*)a0, static_cast<Qt::GlobalColor>(a1)); }
/*@QPainter_fillRect_Rect_BrushStyle*/ E void q_QPainter_fillRect_Rect_BrushStyle(void*self, void*a0, long long a1) { ((QPainter*)self)->fillRect(*(QRect*)a0, static_cast<Qt::BrushStyle>(a1)); }
/*@QPainter_fillRect_RectF_BrushStyle*/ E void q_QPainter_fillRect_RectF_BrushStyle(void*self, void*a0, long long a1) { ((QPainter*)self)->fillRect(*(QRectF*)a0, static_cast<Qt::BrushStyle>(a1)); }
/*@QPainter_fillRect_Rect_Preset*/ E void q_QPainter_fillRect_Rect_Preset(void*self, void*a0, long long a1) { ((QPainter*)self)->fillRect(*(QRect*)a0, static_cast<QGradient::Preset>(a1)); }
/*@QPainter_fillRect_RectF_Preset*/ E void q_QPainter_fillRect_RectF_Preset(void*self, void*a0, long long a1) { ((QPainter*)self)->fillRect(*(QRectF*)a0, static_cast<QGradient::Preset>(a1)); }
/*@QPainter_drawText*/ E void q_QPainter_drawText(void*self, void*a0, const char*a1, size_t n1) { ((QPainter*)self)->drawText(*(QPointF*)a0, QString::fromUtf8(a1,n1)); }
/*@QPainter_drawText_RectF_s*/ E void q_QPainter_drawText_RectF_s(void*self, void*a0, const char*a1, size_t n1) { ((QPainter*)self)->drawText(*(QRectF*)a0, QString::fromUtf8(a1,n1)); }
/*@QPainter_drawText_Point_s*/ E void q_QPainter_drawText_Point_s(void*self, void*a0, const char*a1, size_t n1) { ((QPainter*)self)->drawText(*(QPoint*)a0, QString::fromUtf8(a1,n1)); }
/*@QPainter_drawPixmap*/ E void q_QPainter_drawPixmap(void*self, void*a0, void*a1) { ((QPainter*)self)->drawPixmap(*(QPointF*)a0, *(QPixmap*)a1); }
/*@QPainter_drawPixmap_Point_Pixmap*/ E void q_QPainter_drawPixmap_Point_Pixmap(void*self, void*a0, void*a1) { ((QPainter*)self)->drawPixmap(*(QPoint*)a0, *(QPixmap*)a1); }
/*@QPainter_drawPixmap_Rect_Pixmap*/ E void q_QPainter_drawPixmap_Rect_Pixmap(void*self, void*a0, void*a1) { ((QPainter*)self)->drawPixmap(*(QRect*)a0, *(QPixmap*)a1); }
/*@QPainter_drawTiledPixmap*/ E void q_QPainter_drawTiledPixmap(void*self, void*a0, void*a1) { ((QPainter*)self)->drawTiledPixmap(*(QRectF*)a0, *(QPixmap*)a1); }
/*@QPainter_drawTiledPixmap_Rect_Pixmap*/ E void q_QPainter_drawTiledPixmap_Rect_Pixmap(void*self, void*a0, void*a1) { ((QPainter*)self)->drawTiledPixmap(*(QRect*)a0, *(QPixmap*)a1); }
/*@QPainter_drawPolygon_PolygonF_FillRule*/ E void q_QPainter_drawPolygon_PolygonF_FillRule(void*self, void*a0, long long a1) { ((QPainter*)self)->drawPolygon(*(QPolygonF*)a0, static_cast<Qt::FillRule>(a1)); }
/*@QPainter_fillPath*/ E void q_QPainter_fillPath(void*self, void*a0, void*a1) { ((QPainter*)self)->fillPath(*(QPainterPath*)a0, *(QBrush*)a1); }
/*@QPainter_translate_f_f*/ E void q_QPainter_translate_f_f(void*self, double a0, double a1) { ((QPainter*)self)->translate(a0, a1); }
/*@QPainter_scale*/ E void q_QPainter_scale(void*self, double a0, double a1) { ((QPainter*)self)->scale(a0, a1); }
/*@QPainter_setClipPath_PainterPath_ClipOperation*/ E void q_QPainter_setClipPath_PainterPath_ClipOperation(void*self, void*a0, long long a1) { ((QPainter*)self)->setClipPath(*(QPainterPath*)a0, static_cast<Qt::ClipOperation>(a1)); }
/*@QPainter_drawRoundedRect*/ E void q_QPainter_drawRoundedRect(void*self, void*a0, double a1, double a2) { ((QPainter*)self)->drawRoundedRect(*(QRectF*)a0, a1, a2); }
/*@QPainter_drawRoundedRect_Rect_f_f*/ E void q_QPainter_drawRoundedRect_Rect_f_f(void*self, void*a0, double a1, double a2) { ((QPainter*)self)->drawRoundedRect(*(QRect*)a0, a1, a2); }
/*@QPainter_drawImage_RectF_Image_RectF*/ E void q_QPainter_drawImage_RectF_Image_RectF(void*self, void*a0, void*a1, void*a2) { ((QPainter*)self)->drawImage(*(QRectF*)a0, *(QImage*)a1, *(QRectF*)a2); }
/*@QPainter_drawImage_Rect_Image_Rect*/ E void q_QPainter_drawImage_Rect_Image_Rect(void*self, void*a0, void*a1, void*a2) { ((QPainter*)self)->drawImage(*(QRect*)a0, *(QImage*)a1, *(QRect*)a2); }
/*@QPainter_drawImage_PointF_Image_RectF*/ E void q_QPainter_drawImage_PointF_Image_RectF(void*self, void*a0, void*a1, void*a2) { ((QPainter*)self)->drawImage(*(QPointF*)a0, *(QImage*)a1, *(QRectF*)a2); }
/*@QPainter_drawImage_Point_Image_Rect*/ E void q_QPainter_drawImage_Point_Image_Rect(void*self, void*a0, void*a1, void*a2) { ((QPainter*)self)->drawImage(*(QPoint*)a0, *(QImage*)a1, *(QRect*)a2); }
/*@QPainter_drawImage_i_i_Image*/ E void q_QPainter_drawImage_i_i_Image(void*self, long long a0, long long a1, void*a2) { ((QPainter*)self)->drawImage((int)a0, (int)a1, *(QImage*)a2); }
/*@QPainter_drawText_RectF_i_s*/ E void q_QPainter_drawText_RectF_i_s(void*self, void*a0, long long a1, const char*a2, size_t n2) { ((QPainter*)self)->drawText(*(QRectF*)a0, AnyInt{a1}, Str{QByteArray(a2,n2)}); }
/*@QPainter_drawText_Rect_i_s*/ E void q_QPainter_drawText_Rect_i_s(void*self, void*a0, long long a1, const char*a2, size_t n2) { ((QPainter*)self)->drawText(*(QRect*)a0, AnyInt{a1}, Str{QByteArray(a2,n2)}); }
/*@QPainter_drawText_i_i_s*/ E void q_QPainter_drawText_i_i_s(void*self, long long a0, long long a1, const char*a2, size_t n2) { ((QPainter*)self)->drawText((int)a0, (int)a1, QString::fromUtf8(a2,n2)); }
/*@QPainter_drawPixmap_RectF_Pixmap_RectF*/ E void q_QPainter_drawPixmap_RectF_Pixmap_RectF(void*self, void*a0, void*a1, void*a2) { ((QPainter*)self)->drawPixmap(*(QRectF*)a0, *(QPixmap*)a1, *(QRectF*)a2); }
/*@QPainter_drawPixmap_Rect_Pixmap_Rect*/ E void q_QPainter_drawPixmap_Rect_Pixmap_Rect(void*self, void*a0, void*a1, void*a2) { ((QPainter*)self)->drawPixmap(*(QRect*)a0, *(QPixmap*)a1, *(QRect*)a2); }
/*@QPainter_drawPixmap_i_i_Pixmap*/ E void q_QPainter_drawPixmap_i_i_Pixmap(void*self, long long a0, long long a1, void*a2) { ((QPainter*)self)->drawPixmap((int)a0, (int)a1, *(QPixmap*)a2); }
/*@QPainter_drawPixmap_PointF_Pixmap_RectF*/ E void q_QPainter_drawPixmap_PointF_Pixmap_RectF(void*self, void*a0, void*a1, void*a2) { ((QPainter*)self)->drawPixmap(*(QPointF*)a0, *(QPixmap*)a1, *(QRectF*)a2); }
/*@QPainter_drawPixmap_Point_Pixmap_Rect*/ E void q_QPainter_drawPixmap_Point_Pixmap_Rect(void*self, void*a0, void*a1, void*a2) { ((QPainter*)self)->drawPixmap(*(QPoint*)a0, *(QPixmap*)a1, *(QRect*)a2); }
/*@QPainter_drawTiledPixmap_RectF_Pixmap_PointF*/ E void q_QPainter_drawTiledPixmap_RectF_Pixmap_PointF(void*self, void*a0, void*a1, void*a2) { ((QPainter*)self)->drawTiledPixmap(*(QRectF*)a0, *(QPixmap*)a1, *(QPointF*)a2); }
/*@QPainter_drawTiledPixmap_Rect_Pixmap_Point*/ E void q_QPainter_drawTiledPixmap_Rect_Pixmap_Point(void*self, void*a0, void*a1, void*a2) { ((QPainter*)self)->drawTiledPixmap(*(QRect*)a0, *(QPixmap*)a1, *(QPoint*)a2); }
/*@QPainter_drawArc*/ E void q_QPainter_drawArc(void*self, void*a0, long long a1, long long a2) { ((QPainter*)self)->drawArc(*(QRectF*)a0, (int)a1, (int)a2); }
/*@QPainter_drawArc_Rect_i_i*/ E void q_QPainter_drawArc_Rect_i_i(void*self, void*a0, long long a1, long long a2) { ((QPainter*)self)->drawArc(*(QRect*)a0, (int)a1, (int)a2); }
/*@QPainter_drawEllipse_PointF_f_f*/ E void q_QPainter_drawEllipse_PointF_f_f(void*self, void*a0, double a1, double a2) { ((QPainter*)self)->drawEllipse(*(QPointF*)a0, a1, a2); }
/*@QPainter_drawEllipse_Point_i_i*/ E void q_QPainter_drawEllipse_Point_i_i(void*self, void*a0, long long a1, long long a2) { ((QPainter*)self)->drawEllipse(*(QPoint*)a0, (int)a1, (int)a2); }
/*@QPainter_drawRoundedRect_RectF_f_f_SizeMode*/ E void q_QPainter_drawRoundedRect_RectF_f_f_SizeMode(void*self, void*a0, double a1, double a2, long long a3) { ((QPainter*)self)->drawRoundedRect(*(QRectF*)a0, a1, a2, static_cast<Qt::SizeMode>(a3)); }
/*@QPainter_drawRoundedRect_Rect_f_f_SizeMode*/ E void q_QPainter_drawRoundedRect_Rect_f_f_SizeMode(void*self, void*a0, double a1, double a2, long long a3) { ((QPainter*)self)->drawRoundedRect(*(QRect*)a0, a1, a2, static_cast<Qt::SizeMode>(a3)); }
/*@QPainter_drawImage_RectF_Image_RectF_ImageConversionFlag*/ E void q_QPainter_drawImage_RectF_Image_RectF_ImageConversionFlag(void*self, void*a0, void*a1, void*a2, long long a3) { ((QPainter*)self)->drawImage(*(QRectF*)a0, *(QImage*)a1, *(QRectF*)a2, static_cast<Qt::ImageConversionFlag>(a3)); }
/*@QPainter_drawImage_Rect_Image_Rect_ImageConversionFlag*/ E void q_QPainter_drawImage_Rect_Image_Rect_ImageConversionFlag(void*self, void*a0, void*a1, void*a2, long long a3) { ((QPainter*)self)->drawImage(*(QRect*)a0, *(QImage*)a1, *(QRect*)a2, static_cast<Qt::ImageConversionFlag>(a3)); }
/*@QPainter_drawImage_PointF_Image_RectF_ImageConversionFlag*/ E void q_QPainter_drawImage_PointF_Image_RectF_ImageConversionFlag(void*self, void*a0, void*a1, void*a2, long long a3) { ((QPainter*)self)->drawImage(*(QPointF*)a0, *(QImage*)a1, *(QRectF*)a2, static_cast<Qt::ImageConversionFlag>(a3)); }
/*@QPainter_drawImage_Point_Image_Rect_ImageConversionFlag*/ E void q_QPainter_drawImage_Point_Image_Rect_ImageConversionFlag(void*self, void*a0, void*a1, void*a2, long long a3) { ((QPainter*)self)->drawImage(*(QPoint*)a0, *(QImage*)a1, *(QRect*)a2, static_cast<Qt::ImageConversionFlag>(a3)); }
/*@QPainter_drawImage_i_i_Image_i*/ E void q_QPainter_drawImage_i_i_Image_i(void*self, long long a0, long long a1, void*a2, long long a3) { ((QPainter*)self)->drawImage((int)a0, (int)a1, *(QImage*)a2, (int)a3); }
/*@QPainter_drawRect_i_i_i_i*/ E void q_QPainter_drawRect_i_i_i_i(void*self, long long a0, long long a1, long long a2, long long a3) { ((QPainter*)self)->drawRect((int)a0, (int)a1, (int)a2, (int)a3); }
/*@QPainter_drawLine_i_i_i_i*/ E void q_QPainter_drawLine_i_i_i_i(void*self, long long a0, long long a1, long long a2, long long a3) { ((QPainter*)self)->drawLine((int)a0, (int)a1, (int)a2, (int)a3); }
/*@QPainter_drawEllipse_i_i_i_i*/ E void q_QPainter_drawEllipse_i_i_i_i(void*self, long long a0, long long a1, long long a2, long long a3) { ((QPainter*)self)->drawEllipse((int)a0, (int)a1, (int)a2, (int)a3); }
/*@QPainter_drawImage_i_i_Image_i_i*/ E void q_QPainter_drawImage_i_i_Image_i_i(void*self, long long a0, long long a1, void*a2, long long a3, long long a4) { ((QPainter*)self)->drawImage((int)a0, (int)a1, *(QImage*)a2, (int)a3, (int)a4); }
/*@QPainter_fillRect_i_i_i_i_Brush*/ E void q_QPainter_fillRect_i_i_i_i_Brush(void*self, long long a0, long long a1, long long a2, long long a3, void*a4) { ((QPainter*)self)->fillRect((int)a0, (int)a1, (int)a2, (int)a3, *(QBrush*)a4); }
/*@QPainter_fillRect_i_i_i_i_Color*/ E void q_QPainter_fillRect_i_i_i_i_Color(void*self, long long a0, long long a1, long long a2, long long a3, void*a4) { ((QPainter*)self)->fillRect((int)a0, (int)a1, (int)a2, (int)a3, *(QColor*)a4); }
/*@QPainter_fillRect_i_i_i_i_GlobalColor*/ E void q_QPainter_fillRect_i_i_i_i_GlobalColor(void*self, long long a0, long long a1, long long a2, long long a3, long long a4) { ((QPainter*)self)->fillRect((int)a0, (int)a1, (int)a2, (int)a3, static_cast<Qt::GlobalColor>(a4)); }
/*@QPainter_fillRect_i_i_i_i_BrushStyle*/ E void q_QPainter_fillRect_i_i_i_i_BrushStyle(void*self, long long a0, long long a1, long long a2, long long a3, long long a4) { ((QPainter*)self)->fillRect((int)a0, (int)a1, (int)a2, (int)a3, static_cast<Qt::BrushStyle>(a4)); }
/*@QPainter_fillRect_i_i_i_i_Preset*/ E void q_QPainter_fillRect_i_i_i_i_Preset(void*self, long long a0, long long a1, long long a2, long long a3, long long a4) { ((QPainter*)self)->fillRect((int)a0, (int)a1, (int)a2, (int)a3, static_cast<QGradient::Preset>(a4)); }
/*@QPainter_drawPixmap_i_i_i_i_Pixmap*/ E void q_QPainter_drawPixmap_i_i_i_i_Pixmap(void*self, long long a0, long long a1, long long a2, long long a3, void*a4) { ((QPainter*)self)->drawPixmap((int)a0, (int)a1, (int)a2, (int)a3, *(QPixmap*)a4); }
/*@QPainter_drawTiledPixmap_i_i_i_i_Pixmap*/ E void q_QPainter_drawTiledPixmap_i_i_i_i_Pixmap(void*self, long long a0, long long a1, long long a2, long long a3, void*a4) { ((QPainter*)self)->drawTiledPixmap((int)a0, (int)a1, (int)a2, (int)a3, *(QPixmap*)a4); }
/*@QPainter_drawRoundedRect_i_i_i_i_f_f*/ E void q_QPainter_drawRoundedRect_i_i_i_i_f_f(void*self, long long a0, long long a1, long long a2, long long a3, double a4, double a5) { ((QPainter*)self)->drawRoundedRect((int)a0, (int)a1, (int)a2, (int)a3, a4, a5); }
/*@QPainter_drawImage_i_i_Image_i_i_i*/ E void q_QPainter_drawImage_i_i_Image_i_i_i(void*self, long long a0, long long a1, void*a2, long long a3, long long a4, long long a5) { ((QPainter*)self)->drawImage((int)a0, (int)a1, *(QImage*)a2, (int)a3, (int)a4, (int)a5); }
/*@QPainter_drawText_i_i_i_i_i_s*/ E void q_QPainter_drawText_i_i_i_i_i_s(void*self, long long a0, long long a1, long long a2, long long a3, long long a4, const char*a5, size_t n5) { ((QPainter*)self)->drawText(AnyInt{a0}, AnyInt{a1}, AnyInt{a2}, AnyInt{a3}, AnyInt{a4}, Str{QByteArray(a5,n5)}); }
/*@QPainter_drawTiledPixmap_i_i_i_i_Pixmap_i*/ E void q_QPainter_drawTiledPixmap_i_i_i_i_Pixmap_i(void*self, long long a0, long long a1, long long a2, long long a3, void*a4, long long a5) { ((QPainter*)self)->drawTiledPixmap((int)a0, (int)a1, (int)a2, (int)a3, *(QPixmap*)a4, (int)a5); }
/*@QPainter_drawArc_i_i_i_i_i_i*/ E void q_QPainter_drawArc_i_i_i_i_i_i(void*self, long long a0, long long a1, long long a2, long long a3, long long a4, long long a5) { ((QPainter*)self)->drawArc((int)a0, (int)a1, (int)a2, (int)a3, (int)a4, (int)a5); }
/*@QPainter_drawRoundedRect_i_i_i_i_f_f_SizeMode*/ E void q_QPainter_drawRoundedRect_i_i_i_i_f_f_SizeMode(void*self, long long a0, long long a1, long long a2, long long a3, double a4, double a5, long long a6) { ((QPainter*)self)->drawRoundedRect((int)a0, (int)a1, (int)a2, (int)a3, a4, a5, static_cast<Qt::SizeMode>(a6)); }
/*@QPainter_drawImage_i_i_Image_i_i_i_i*/ E void q_QPainter_drawImage_i_i_Image_i_i_i_i(void*self, long long a0, long long a1, void*a2, long long a3, long long a4, long long a5, long long a6) { ((QPainter*)self)->drawImage((int)a0, (int)a1, *(QImage*)a2, (int)a3, (int)a4, (int)a5, (int)a6); }
/*@QPainter_drawPixmap_i_i_Pixmap_i_i_i_i*/ E void q_QPainter_drawPixmap_i_i_Pixmap_i_i_i_i(void*self, long long a0, long long a1, void*a2, long long a3, long long a4, long long a5, long long a6) { ((QPainter*)self)->drawPixmap((int)a0, (int)a1, *(QPixmap*)a2, (int)a3, (int)a4, (int)a5, (int)a6); }
/*@QPainter_drawTiledPixmap_i_i_i_i_Pixmap_i_i*/ E void q_QPainter_drawTiledPixmap_i_i_i_i_Pixmap_i_i(void*self, long long a0, long long a1, long long a2, long long a3, void*a4, long long a5, long long a6) { ((QPainter*)self)->drawTiledPixmap((int)a0, (int)a1, (int)a2, (int)a3, *(QPixmap*)a4, (int)a5, (int)a6); }
/*@QPainter_drawImage_i_i_Image_i_i_i_i_ImageConversionFlag*/ E void q_QPainter_drawImage_i_i_Image_i_i_i_i_ImageConversionFlag(void*self, long long a0, long long a1, void*a2, long long a3, long long a4, long long a5, long long a6, long long a7) { ((QPainter*)self)->drawImage((int)a0, (int)a1, *(QImage*)a2, (int)a3, (int)a4, (int)a5, (int)a6, static_cast<Qt::ImageConversionFlag>(a7)); }
/*@QPainter_drawPixmap_i_i_i_i_Pixmap_i_i_i_i*/ E void q_QPainter_drawPixmap_i_i_i_i_Pixmap_i_i_i_i(void*self, long long a0, long long a1, long long a2, long long a3, void*a4, long long a5, long long a6, long long a7, long long a8) { ((QPainter*)self)->drawPixmap((int)a0, (int)a1, (int)a2, (int)a3, *(QPixmap*)a4, (int)a5, (int)a6, (int)a7, (int)a8); }
/*@QPainter_delete*/ E void q_QPainter_delete(void*p) { delete (QPainter*)p; }
/*@QPainterPath_new*/ E void* q_QPainterPath_new() { return new QPainterPath(); }
/*@QPainterPath_clear*/ E void q_QPainterPath_clear(void*self) { ((QPainterPath*)self)->clear(); }
/*@QPainterPath_simplified*/ E void* q_QPainterPath_simplified(void*self) { return new QPainterPath(((QPainterPath*)self)->simplified()); }
/*@QPainterPath_isEmpty*/ E int q_QPainterPath_isEmpty(void*self) { return ((QPainterPath*)self)->isEmpty()?1:0; }
/*@QPainterPath_closeSubpath*/ E void q_QPainterPath_closeSubpath(void*self) { ((QPainterPath*)self)->closeSubpath(); }
/*@QPainterPath_new_PointF*/ E void* q_QPainterPath_new_PointF(void*a0) { return new QPainterPath(*(QPointF*)a0); }
/*@QPainterPath_new_PainterPath*/ E void* q_QPainterPath_new_PainterPath(void*a0) { return new QPainterPath(*(QPainterPath*)a0); }
/*@QPainterPath_swap*/ E void q_QPainterPath_swap(void*self, void*a0) { ((QPainterPath*)self)->swap(*(QPainterPath*)a0); }
/*@QPainterPath_translate*/ E void q_QPainterPath_translate(void*self, void*a0) { ((QPainterPath*)self)->translate(*(QPointF*)a0); }
/*@QPainterPath_subtracted*/ E void* q_QPainterPath_subtracted(void*self, void*a0) { return new QPainterPath(((QPainterPath*)self)->subtracted(*(QPainterPath*)a0)); }
/*@QPainterPath_setFillRule*/ E void q_QPainterPath_setFillRule(void*self, long long a0) { ((QPainterPath*)self)->setFillRule(static_cast<Qt::FillRule>(a0)); }
/*@QPainterPath_contains*/ E int q_QPainterPath_contains(void*self, void*a0) { return ((QPainterPath*)self)->contains(*(QPointF*)a0)?1:0; }
/*@QPainterPath_contains_RectF*/ E int q_QPainterPath_contains_RectF(void*self, void*a0) { return ((QPainterPath*)self)->contains(*(QRectF*)a0)?1:0; }
/*@QPainterPath_contains_PainterPath*/ E int q_QPainterPath_contains_PainterPath(void*self, void*a0) { return ((QPainterPath*)self)->contains(*(QPainterPath*)a0)?1:0; }
/*@QPainterPath_addPath*/ E void q_QPainterPath_addPath(void*self, void*a0) { ((QPainterPath*)self)->addPath(*(QPainterPath*)a0); }
/*@QPainterPath_addEllipse*/ E void q_QPainterPath_addEllipse(void*self, void*a0) { ((QPainterPath*)self)->addEllipse(*(QRectF*)a0); }
/*@QPainterPath_addRect*/ E void q_QPainterPath_addRect(void*self, void*a0) { ((QPainterPath*)self)->addRect(*(QRectF*)a0); }
/*@QPainterPath_lineTo*/ E void q_QPainterPath_lineTo(void*self, void*a0) { ((QPainterPath*)self)->lineTo(*(QPointF*)a0); }
/*@QPainterPath_moveTo*/ E void q_QPainterPath_moveTo(void*self, void*a0) { ((QPainterPath*)self)->moveTo(*(QPointF*)a0); }
/*@QPainterPath_translate_f_f*/ E void q_QPainterPath_translate_f_f(void*self, double a0, double a1) { ((QPainterPath*)self)->translate(a0, a1); }
/*@QPainterPath_quadTo*/ E void q_QPainterPath_quadTo(void*self, void*a0, void*a1) { ((QPainterPath*)self)->quadTo(*(QPointF*)a0, *(QPointF*)a1); }
/*@QPainterPath_lineTo_f_f*/ E void q_QPainterPath_lineTo_f_f(void*self, double a0, double a1) { ((QPainterPath*)self)->lineTo(a0, a1); }
/*@QPainterPath_moveTo_f_f*/ E void q_QPainterPath_moveTo_f_f(void*self, double a0, double a1) { ((QPainterPath*)self)->moveTo(a0, a1); }
/*@QPainterPath_addRoundedRect*/ E void q_QPainterPath_addRoundedRect(void*self, void*a0, double a1, double a2) { ((QPainterPath*)self)->addRoundedRect(*(QRectF*)a0, a1, a2); }
/*@QPainterPath_addEllipse_PointF_f_f*/ E void q_QPainterPath_addEllipse_PointF_f_f(void*self, void*a0, double a1, double a2) { ((QPainterPath*)self)->addEllipse(*(QPointF*)a0, a1, a2); }
/*@QPainterPath_addRoundedRect_RectF_f_f_SizeMode*/ E void q_QPainterPath_addRoundedRect_RectF_f_f_SizeMode(void*self, void*a0, double a1, double a2, long long a3) { ((QPainterPath*)self)->addRoundedRect(*(QRectF*)a0, a1, a2, static_cast<Qt::SizeMode>(a3)); }
/*@QPainterPath_addEllipse_f_f_f_f*/ E void q_QPainterPath_addEllipse_f_f_f_f(void*self, double a0, double a1, double a2, double a3) { ((QPainterPath*)self)->addEllipse(a0, a1, a2, a3); }
/*@QPainterPath_addRect_f_f_f_f*/ E void q_QPainterPath_addRect_f_f_f_f(void*self, double a0, double a1, double a2, double a3) { ((QPainterPath*)self)->addRect(a0, a1, a2, a3); }
/*@QPainterPath_quadTo_f_f_f_f*/ E void q_QPainterPath_quadTo_f_f_f_f(void*self, double a0, double a1, double a2, double a3) { ((QPainterPath*)self)->quadTo(a0, a1, a2, a3); }
/*@QPainterPath_addRoundedRect_f_f_f_f_f_f*/ E void q_QPainterPath_addRoundedRect_f_f_f_f_f_f(void*self, double a0, double a1, double a2, double a3, double a4, double a5) { ((QPainterPath*)self)->addRoundedRect(a0, a1, a2, a3, a4, a5); }
/*@QPainterPath_addRoundedRect_f_f_f_f_f_f_SizeMode*/ E void q_QPainterPath_addRoundedRect_f_f_f_f_f_f_SizeMode(void*self, double a0, double a1, double a2, double a3, double a4, double a5, long long a6) { ((QPainterPath*)self)->addRoundedRect(a0, a1, a2, a3, a4, a5, static_cast<Qt::SizeMode>(a6)); }
/*@QPainterPath_clone*/ E void* q_QPainterPath_clone(void*p) { return new QPainterPath(*(QPainterPath*)p); }
/*@QPainterPath_drop*/ E void q_QPainterPath_drop(void*p) { delete (QPainterPath*)p; }
/*@QPalette_new*/ E void* q_QPalette_new() { return new QPalette(); }
/*@QPalette_placeholderText*/ E void* q_QPalette_placeholderText(void*self) { return new QBrush(((QPalette*)self)->placeholderText()); }
/*@QPalette_link*/ E void* q_QPalette_link(void*self) { return new QBrush(((QPalette*)self)->link()); }
/*@QPalette_window*/ E void* q_QPalette_window(void*self) { return new QBrush(((QPalette*)self)->window()); }
/*@QPalette_text*/ E void* q_QPalette_text(void*self) { return new QBrush(((QPalette*)self)->text()); }
/*@QPalette_button*/ E void* q_QPalette_button(void*self) { return new QBrush(((QPalette*)self)->button()); }
/*@QPalette_new_Color*/ E void* q_QPalette_new_Color(void*a0) { return new QPalette(*(QColor*)a0); }
/*@QPalette_new_GlobalColor*/ E void* q_QPalette_new_GlobalColor(long long a0) { return new QPalette(static_cast<Qt::GlobalColor>(a0)); }
/*@QPalette_new_Palette*/ E void* q_QPalette_new_Palette(void*a0) { return new QPalette(*(QPalette*)a0); }
/*@QPalette_swap*/ E void q_QPalette_swap(void*self, void*a0) { ((QPalette*)self)->swap(*(QPalette*)a0); }
/*@QPalette_resolve*/ E void* q_QPalette_resolve(void*self, void*a0) { return new QPalette(((QPalette*)self)->resolve(*(QPalette*)a0)); }
/*@QPalette_color*/ E void* q_QPalette_color(void*self, long long a0) { return new QColor(((QPalette*)self)->color(static_cast<QPalette::ColorRole>(a0))); }
/*@QPalette_new_Color_Color*/ E void* q_QPalette_new_Color_Color(void*a0, void*a1) { return new QPalette(*(QColor*)a0, *(QColor*)a1); }
/*@QPalette_setColor*/ E void q_QPalette_setColor(void*self, long long a0, void*a1) { ((QPalette*)self)->setColor(static_cast<QPalette::ColorRole>(a0), *(QColor*)a1); }
/*@QPalette_setBrush*/ E void q_QPalette_setBrush(void*self, long long a0, void*a1) { ((QPalette*)self)->setBrush(static_cast<QPalette::ColorRole>(a0), *(QBrush*)a1); }
/*@QPalette_color_ColorGroup_ColorRole*/ E void* q_QPalette_color_ColorGroup_ColorRole(void*self, long long a0, long long a1) { return new QColor(((QPalette*)self)->color(static_cast<QPalette::ColorGroup>(a0), static_cast<QPalette::ColorRole>(a1))); }
/*@QPalette_setColor_ColorGroup_ColorRole_Color*/ E void q_QPalette_setColor_ColorGroup_ColorRole_Color(void*self, long long a0, long long a1, void*a2) { ((QPalette*)self)->setColor(static_cast<QPalette::ColorGroup>(a0), static_cast<QPalette::ColorRole>(a1), *(QColor*)a2); }
/*@QPalette_setBrush_ColorGroup_ColorRole_Brush*/ E void q_QPalette_setBrush_ColorGroup_ColorRole_Brush(void*self, long long a0, long long a1, void*a2) { ((QPalette*)self)->setBrush(static_cast<QPalette::ColorGroup>(a0), static_cast<QPalette::ColorRole>(a1), *(QBrush*)a2); }
/*@QPalette_new_Brush_Brush_Brush_Brush_Brush_Brush_Brush_Brush_Brush*/ E void* q_QPalette_new_Brush_Brush_Brush_Brush_Brush_Brush_Brush_Brush_Brush(void*a0, void*a1, void*a2, void*a3, void*a4, void*a5, void*a6, void*a7, void*a8) { return new QPalette(*(QBrush*)a0, *(QBrush*)a1, *(QBrush*)a2, *(QBrush*)a3, *(QBrush*)a4, *(QBrush*)a5, *(QBrush*)a6, *(QBrush*)a7, *(QBrush*)a8); }
/*@QPalette_clone*/ E void* q_QPalette_clone(void*p) { return new QPalette(*(QPalette*)p); }
/*@QPalette_drop*/ E void q_QPalette_drop(void*p) { delete (QPalette*)p; }
/*@QPen_new*/ E void* q_QPen_new() { return new QPen(); }
/*@QPen_color*/ E void* q_QPen_color(void*self) { return new QColor(((QPen*)self)->color()); }
/*@QPen_width*/ E long long q_QPen_width(void*self) { return (long long)(((QPen*)self)->width()); }
/*@QPen_style*/ E long long q_QPen_style(void*self) { return (long long)(((QPen*)self)->style()); }
/*@QPen_new_PenStyle*/ E void* q_QPen_new_PenStyle(long long a0) { return new QPen(static_cast<Qt::PenStyle>(a0)); }
/*@QPen_new_Pen*/ E void* q_QPen_new_Pen(void*a0) { return new QPen(*(QPen*)a0); }
/*@QPen_swap*/ E void q_QPen_swap(void*self, void*a0) { ((QPen*)self)->swap(*(QPen*)a0); }
/*@QPen_setBrush*/ E void q_QPen_setBrush(void*self, void*a0) { ((QPen*)self)->setBrush(*(QBrush*)a0); }
/*@QPen_setColor*/ E void q_QPen_setColor(void*self, void*a0) { ((QPen*)self)->setColor(*(QColor*)a0); }
/*@QPen_setStyle*/ E void q_QPen_setStyle(void*self, long long a0) { ((QPen*)self)->setStyle(static_cast<Qt::PenStyle>(a0)); }
/*@QPen_new_Brush_f*/ E void* q_QPen_new_Brush_f(void*a0, double a1) { return new QPen(*(QBrush*)a0, a1); }
/*@QPen_new_Brush_f_PenStyle*/ E void* q_QPen_new_Brush_f_PenStyle(void*a0, double a1, long long a2) { return new QPen(*(QBrush*)a0, a1, static_cast<Qt::PenStyle>(a2)); }
/*@QPen_new_Brush_f_PenStyle_PenCapStyle*/ E void* q_QPen_new_Brush_f_PenStyle_PenCapStyle(void*a0, double a1, long long a2, long long a3) { return new QPen(*(QBrush*)a0, a1, static_cast<Qt::PenStyle>(a2), static_cast<Qt::PenCapStyle>(a3)); }
/*@QPen_new_Brush_f_PenStyle_PenCapStyle_PenJoinStyle*/ E void* q_QPen_new_Brush_f_PenStyle_PenCapStyle_PenJoinStyle(void*a0, double a1, long long a2, long long a3, long long a4) { return new QPen(*(QBrush*)a0, a1, static_cast<Qt::PenStyle>(a2), static_cast<Qt::PenCapStyle>(a3), static_cast<Qt::PenJoinStyle>(a4)); }
/*@QPen_clone*/ E void* q_QPen_clone(void*p) { return new QPen(*(QPen*)p); }
/*@QPen_drop*/ E void q_QPen_drop(void*p) { delete (QPen*)p; }
/*@QPolygonF_new*/ E void* q_QPolygonF_new() { return new QPolygonF(); }
/*@QPolygonF_size*/ E long long q_QPolygonF_size(void*self) { return (long long)(((QPolygonF*)self)->size()); }
/*@QPolygonF_last*/ E void* q_QPolygonF_last(void*self) { return new QPointF(((QPolygonF*)self)->last()); }
/*@QPolygonF_isEmpty*/ E int q_QPolygonF_isEmpty(void*self) { return ((QPolygonF*)self)->isEmpty()?1:0; }
/*@QPolygonF_count*/ E long long q_QPolygonF_count(void*self) { return (long long)(((QPolygonF*)self)->count()); }
/*@QPolygonF_clear*/ E void q_QPolygonF_clear(void*self) { ((QPolygonF*)self)->clear(); }
/*@QPolygonF_new_RectF*/ E void* q_QPolygonF_new_RectF(void*a0) { return new QPolygonF(*(QRectF*)a0); }
/*@QPolygonF_new_PolygonF*/ E void* q_QPolygonF_new_PolygonF(void*a0) { return new QPolygonF(*(QPolygonF*)a0); }
/*@QPolygonF_value*/ E void* q_QPolygonF_value(void*self, long long a0) { return new QPointF(((QPolygonF*)self)->value((int)a0)); }
/*@QPolygonF_resize*/ E void q_QPolygonF_resize(void*self, long long a0) { ((QPolygonF*)self)->resize((int)a0); }
/*@QPolygonF_remove*/ E void q_QPolygonF_remove(void*self, long long a0) { ((QPolygonF*)self)->remove((int)a0); }
/*@QPolygonF_indexOf*/ E long long q_QPolygonF_indexOf(void*self, void*a0) { return (long long)(((QPolygonF*)self)->indexOf(*(QPointF*)a0)); }
/*@QPolygonF_fill*/ E void q_QPolygonF_fill(void*self, void*a0) { ((QPolygonF*)self)->fill(*(QPointF*)a0); }
/*@QPolygonF_count_PointF*/ E long long q_QPolygonF_count_PointF(void*self, void*a0) { return (long long)(((QPolygonF*)self)->count(*(QPointF*)a0)); }
/*@QPolygonF_contains*/ E int q_QPolygonF_contains(void*self, void*a0) { return ((QPolygonF*)self)->contains(*(QPointF*)a0)?1:0; }
/*@QPolygonF_append*/ E void q_QPolygonF_append(void*self, void*a0) { ((QPolygonF*)self)->append(*(QPointF*)a0); }
/*@QPolygonF_subtracted*/ E void* q_QPolygonF_subtracted(void*self, void*a0) { return new QPolygonF(((QPolygonF*)self)->subtracted(*(QPolygonF*)a0)); }
/*@QPolygonF_translate*/ E void q_QPolygonF_translate(void*self, void*a0) { ((QPolygonF*)self)->translate(*(QPointF*)a0); }
/*@QPolygonF_swap*/ E void q_QPolygonF_swap(void*self, void*a0) { ((QPolygonF*)self)->swap(*(QPolygonF*)a0); }
/*@QPolygonF_value_i_PointF*/ E void* q_QPolygonF_value_i_PointF(void*self, long long a0, void*a1) { return new QPointF(((QPolygonF*)self)->value((int)a0, *(QPointF*)a1)); }
/*@QPolygonF_replace*/ E void q_QPolygonF_replace(void*self, long long a0, void*a1) { ((QPolygonF*)self)->replace((int)a0, *(QPointF*)a1); }
/*@QPolygonF_remove_i_i*/ E void q_QPolygonF_remove_i_i(void*self, long long a0, long long a1) { ((QPolygonF*)self)->remove((int)a0, (int)a1); }
/*@QPolygonF_insert*/ E void q_QPolygonF_insert(void*self, long long a0, void*a1) { ((QPolygonF*)self)->insert((int)a0, *(QPointF*)a1); }
/*@QPolygonF_indexOf_PointF_i*/ E long long q_QPolygonF_indexOf_PointF_i(void*self, void*a0, long long a1) { return (long long)(((QPolygonF*)self)->indexOf(*(QPointF*)a0, (int)a1)); }
/*@QPolygonF_fill_PointF_i*/ E void q_QPolygonF_fill_PointF_i(void*self, void*a0, long long a1) { ((QPolygonF*)self)->fill(*(QPointF*)a0, (int)a1); }
/*@QPolygonF_translate_f_f*/ E void q_QPolygonF_translate_f_f(void*self, double a0, double a1) { ((QPolygonF*)self)->translate(a0, a1); }
/*@QPolygonF_clone*/ E void* q_QPolygonF_clone(void*p) { return new QPolygonF(*(QPolygonF*)p); }
/*@QPolygonF_drop*/ E void q_QPolygonF_drop(void*p) { delete (QPolygonF*)p; }
/*@QScreen_model*/ E void* q_QScreen_model(void*self) { return new QString(((QScreen*)self)->model()); }
/*@QScreen_devicePixelRatio*/ E double q_QScreen_devicePixelRatio(void*self) { return ((QScreen*)self)->devicePixelRatio(); }
/*@QScreen_refreshRate*/ E double q_QScreen_refreshRate(void*self) { return ((QScreen*)self)->refreshRate(); }
/*@QScreen_grabWindow*/ E void* q_QScreen_grabWindow(void*self) { return new QPixmap(((QScreen*)self)->grabWindow()); }
/*@QScreen_orientation*/ E long long q_QScreen_orientation(void*self) { return (long long)(((QScreen*)self)->orientation()); }
/*@QScreen_availableGeometry*/ E void* q_QScreen_availableGeometry(void*self) { return new QRect(((QScreen*)self)->availableGeometry()); }
/*@QScreen_geometry*/ E void* q_QScreen_geometry(void*self) { return new QRect(((QScreen*)self)->geometry()); }
/*@QScreen_size*/ E void* q_QScreen_size(void*self) { return new QSize(((QScreen*)self)->size()); }
/*@QScreen_name*/ E void* q_QScreen_name(void*self) { return new QString(((QScreen*)self)->name()); }
/*@QShortcut_keys*/ E void* q_QShortcut_keys(void*self) { return packvals(((QShortcut*)self)->keys()); }
/*@QShortcut_context*/ E long long q_QShortcut_context(void*self) { return (long long)(((QShortcut*)self)->context()); }
/*@QShortcut_isEnabled*/ E int q_QShortcut_isEnabled(void*self) { return ((QShortcut*)self)->isEnabled()?1:0; }
/*@QShortcut_key*/ E void* q_QShortcut_key(void*self) { return new QKeySequence(((QShortcut*)self)->key()); }
/*@QShortcut_setEnabled*/ E void q_QShortcut_setEnabled(void*self, int a0) { ((QShortcut*)self)->setEnabled((a0!=0)); }
/*@QShortcut_on_activated*/ E void q_QShortcut_on_activated(void*self, void*ctx, void*d, CB f, DR r) { sig(((QShortcut*)self), (&QShortcut::activated), ctx, mk0(d,f,r)); }
/*@QTextCursor_new*/ E void* q_QTextCursor_new() { return new QTextCursor(); }
/*@QTextCursor_selectedText*/ E void* q_QTextCursor_selectedText(void*self) { return new QString(((QTextCursor*)self)->selectedText()); }
/*@QTextCursor_clearSelection*/ E void q_QTextCursor_clearSelection(void*self) { ((QTextCursor*)self)->clearSelection(); }
/*@QTextCursor_position*/ E long long q_QTextCursor_position(void*self) { return (long long)(((QTextCursor*)self)->position()); }
/*@QTextCursor_isNull*/ E int q_QTextCursor_isNull(void*self) { return ((QTextCursor*)self)->isNull()?1:0; }
/*@QTextCursor_new_TextDocument*/ E void* q_QTextCursor_new_TextDocument(void*a0) { return new QTextCursor((QTextDocument*)a0); }
/*@QTextCursor_new_TextCursor*/ E void* q_QTextCursor_new_TextCursor(void*a0) { return new QTextCursor(*(QTextCursor*)a0); }
/*@QTextCursor_swap*/ E void q_QTextCursor_swap(void*self, void*a0) { ((QTextCursor*)self)->swap(*(QTextCursor*)a0); }
/*@QTextCursor_select*/ E void q_QTextCursor_select(void*self, long long a0) { ((QTextCursor*)self)->select(static_cast<QTextCursor::SelectionType>(a0)); }
/*@QTextCursor_setPosition*/ E void q_QTextCursor_setPosition(void*self, long long a0) { ((QTextCursor*)self)->setPosition((int)a0); }
/*@QTextCursor_setPosition_i_MoveMode*/ E void q_QTextCursor_setPosition_i_MoveMode(void*self, long long a0, long long a1) { ((QTextCursor*)self)->setPosition((int)a0, static_cast<QTextCursor::MoveMode>(a1)); }
/*@QTextCursor_clone*/ E void* q_QTextCursor_clone(void*p) { return new QTextCursor(*(QTextCursor*)p); }
/*@QTextCursor_drop*/ E void q_QTextCursor_drop(void*p) { delete (QTextCursor*)p; }
/*@QTextDocument_new*/ E void* q_QTextDocument_new() { return reg(new QTextDocument()); }
/*@QTextDocument_adjustSize*/ E void q_QTextDocument_adjustSize(void*self) { ((QTextDocument*)self)->adjustSize(); }
/*@QTextDocument_setModified*/ E void q_QTextDocument_setModified(void*self) { ((QTextDocument*)self)->setModified(); }
/*@QTextDocument_isModified*/ E int q_QTextDocument_isModified(void*self) { return ((QTextDocument*)self)->isModified()?1:0; }
/*@QTextDocument_toPlainText*/ E void* q_QTextDocument_toPlainText(void*self) { return new QString(((QTextDocument*)self)->toPlainText()); }
/*@QTextDocument_clear*/ E void q_QTextDocument_clear(void*self) { ((QTextDocument*)self)->clear(); }
/*@QTextDocument_isEmpty*/ E int q_QTextDocument_isEmpty(void*self) { return ((QTextDocument*)self)->isEmpty()?1:0; }
/*@QTextDocument_new_Object*/ E void* q_QTextDocument_new_Object(void*a0) { return reg(new QTextDocument((QObject*)a0)); }
/*@QTextDocument_new_s*/ E void* q_QTextDocument_new_s(const char*a0, size_t n0) { return reg(new QTextDocument(QString::fromUtf8(a0,n0))); }
/*@QTextDocument_setModified_b*/ E void q_QTextDocument_setModified_b(void*self, int a0) { ((QTextDocument*)self)->setModified((a0!=0)); }
/*@QTextDocument_print*/ E void q_QTextDocument_print(void*self, void*a0) { ((QTextDocument*)self)->print((QPagedPaintDevice*)a0); }
/*@QTextDocument_find*/ E void* q_QTextDocument_find(void*self, const char*a0, size_t n0) { return new QTextCursor(((QTextDocument*)self)->find(QString::fromUtf8(a0,n0))); }
/*@QTextDocument_setPlainText*/ E void q_QTextDocument_setPlainText(void*self, const char*a0, size_t n0) { ((QTextDocument*)self)->setPlainText(QString::fromUtf8(a0,n0)); }
/*@QTextDocument_setHtml*/ E void q_QTextDocument_setHtml(void*self, const char*a0, size_t n0) { ((QTextDocument*)self)->setHtml(QString::fromUtf8(a0,n0)); }
/*@QTextDocument_new_s_Object*/ E void* q_QTextDocument_new_s_Object(const char*a0, size_t n0, void*a1) { return reg(new QTextDocument(QString::fromUtf8(a0,n0), (QObject*)a1)); }
/*@QTextDocument_find_s_TextCursor*/ E void* q_QTextDocument_find_s_TextCursor(void*self, const char*a0, size_t n0, void*a1) { return new QTextCursor(((QTextDocument*)self)->find(QString::fromUtf8(a0,n0), *(QTextCursor*)a1)); }
/*@QTextDocument_find_s_i*/ E void* q_QTextDocument_find_s_i(void*self, const char*a0, size_t n0, long long a1) { return new QTextCursor(((QTextDocument*)self)->find(QString::fromUtf8(a0,n0), (int)a1)); }
/*@QTextDocument_find_s_TextCursor_FindFlag*/ E void* q_QTextDocument_find_s_TextCursor_FindFlag(void*self, const char*a0, size_t n0, void*a1, long long a2) { return new QTextCursor(((QTextDocument*)self)->find(QString::fromUtf8(a0,n0), *(QTextCursor*)a1, static_cast<QTextDocument::FindFlag>(a2))); }
/*@QTextDocument_find_s_i_FindFlag*/ E void* q_QTextDocument_find_s_i_FindFlag(void*self, const char*a0, size_t n0, long long a1, long long a2) { return new QTextCursor(((QTextDocument*)self)->find(QString::fromUtf8(a0,n0), (int)a1, static_cast<QTextDocument::FindFlag>(a2))); }
