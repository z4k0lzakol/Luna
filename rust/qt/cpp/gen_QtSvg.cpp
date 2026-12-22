// Wygenerowane przez gen.py – nie edytować.
#include "most.h"

/*@QSvgRenderer_new*/ E void* q_QSvgRenderer_new() { return reg(new QSvgRenderer()); }
/*@QSvgRenderer_isValid*/ E int q_QSvgRenderer_isValid(void*self) { return ((QSvgRenderer*)self)->isValid()?1:0; }
/*@QSvgRenderer_new_Object*/ E void* q_QSvgRenderer_new_Object(void*a0) { return reg(new QSvgRenderer((QObject*)a0)); }
/*@QSvgRenderer_new_s*/ E void* q_QSvgRenderer_new_s(const char*a0, size_t n0) { return reg(new QSvgRenderer(QString::fromUtf8(a0,n0))); }
/*@QSvgRenderer_new_y*/ E void* q_QSvgRenderer_new_y(const char*a0, size_t n0) { return reg(new QSvgRenderer(QByteArray(a0,n0))); }
/*@QSvgRenderer_render*/ E void q_QSvgRenderer_render(void*self, void*a0) { ((QSvgRenderer*)self)->render((QPainter*)a0); }
/*@QSvgRenderer_load*/ E int q_QSvgRenderer_load(void*self, const char*a0, size_t n0) { return ((QSvgRenderer*)self)->load(QString::fromUtf8(a0,n0))?1:0; }
/*@QSvgRenderer_load_y*/ E int q_QSvgRenderer_load_y(void*self, const char*a0, size_t n0) { return ((QSvgRenderer*)self)->load(QByteArray(a0,n0))?1:0; }
/*@QSvgRenderer_new_s_Object*/ E void* q_QSvgRenderer_new_s_Object(const char*a0, size_t n0, void*a1) { return reg(new QSvgRenderer(QString::fromUtf8(a0,n0), (QObject*)a1)); }
/*@QSvgRenderer_new_y_Object*/ E void* q_QSvgRenderer_new_y_Object(const char*a0, size_t n0, void*a1) { return reg(new QSvgRenderer(QByteArray(a0,n0), (QObject*)a1)); }
/*@QSvgRenderer_render_Painter_RectF*/ E void q_QSvgRenderer_render_Painter_RectF(void*self, void*a0, void*a1) { ((QSvgRenderer*)self)->render((QPainter*)a0, *(QRectF*)a1); }
/*@QSvgRenderer_render_Painter_s*/ E void q_QSvgRenderer_render_Painter_s(void*self, void*a0, const char*a1, size_t n1) { ((QSvgRenderer*)self)->render((QPainter*)a0, QString::fromUtf8(a1,n1)); }
/*@QSvgRenderer_render_Painter_s_RectF*/ E void q_QSvgRenderer_render_Painter_s_RectF(void*self, void*a0, const char*a1, size_t n1, void*a2) { ((QSvgRenderer*)self)->render((QPainter*)a0, QString::fromUtf8(a1,n1), *(QRectF*)a2); }
