// Wygenerowane przez gen.py – nie edytować.
#include "most.h"
class L_QWidget : public QWidget { public: using QWidget::QWidget; Hooks h;
/*@QWidget_v_changeEvent*/ void changeEvent(QEvent *a0) override { if(auto k=h.get(30)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWidget::changeEvent(a0); }
/*@QWidget_v_changeEvent*/ void b_changeEvent(void*a0) { QWidget::changeEvent((QEvent*)a0); }
/*@QWidget_v_hideEvent*/ void hideEvent(QHideEvent *a0) override { if(auto k=h.get(10)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWidget::hideEvent(a0); }
/*@QWidget_v_hideEvent*/ void b_hideEvent(void*a0) { QWidget::hideEvent((QHideEvent*)a0); }
/*@QWidget_v_showEvent*/ void showEvent(QShowEvent *a0) override { if(auto k=h.get(5)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWidget::showEvent(a0); }
/*@QWidget_v_showEvent*/ void b_showEvent(void*a0) { QWidget::showEvent((QShowEvent*)a0); }
/*@QWidget_v_dropEvent*/ void dropEvent(QDropEvent *a0) override { if(auto k=h.get(17)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWidget::dropEvent(a0); }
/*@QWidget_v_dropEvent*/ void b_dropEvent(void*a0) { QWidget::dropEvent((QDropEvent*)a0); }
/*@QWidget_v_dragLeaveEvent*/ void dragLeaveEvent(QDragLeaveEvent *a0) override { if(auto k=h.get(16)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWidget::dragLeaveEvent(a0); }
/*@QWidget_v_dragLeaveEvent*/ void b_dragLeaveEvent(void*a0) { QWidget::dragLeaveEvent((QDragLeaveEvent*)a0); }
/*@QWidget_v_dragMoveEvent*/ void dragMoveEvent(QDragMoveEvent *a0) override { if(auto k=h.get(15)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWidget::dragMoveEvent(a0); }
/*@QWidget_v_dragMoveEvent*/ void b_dragMoveEvent(void*a0) { QWidget::dragMoveEvent((QDragMoveEvent*)a0); }
/*@QWidget_v_dragEnterEvent*/ void dragEnterEvent(QDragEnterEvent *a0) override { if(auto k=h.get(14)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWidget::dragEnterEvent(a0); }
/*@QWidget_v_dragEnterEvent*/ void b_dragEnterEvent(void*a0) { QWidget::dragEnterEvent((QDragEnterEvent*)a0); }
/*@QWidget_v_contextMenuEvent*/ void contextMenuEvent(QContextMenuEvent *a0) override { if(auto k=h.get(6)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWidget::contextMenuEvent(a0); }
/*@QWidget_v_contextMenuEvent*/ void b_contextMenuEvent(void*a0) { QWidget::contextMenuEvent((QContextMenuEvent*)a0); }
/*@QWidget_v_closeEvent*/ void closeEvent(QCloseEvent *a0) override { if(auto k=h.get(4)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWidget::closeEvent(a0); }
/*@QWidget_v_closeEvent*/ void b_closeEvent(void*a0) { QWidget::closeEvent((QCloseEvent*)a0); }
/*@QWidget_v_resizeEvent*/ void resizeEvent(QResizeEvent *a0) override { if(auto k=h.get(3)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWidget::resizeEvent(a0); }
/*@QWidget_v_resizeEvent*/ void b_resizeEvent(void*a0) { QWidget::resizeEvent((QResizeEvent*)a0); }
/*@QWidget_v_moveEvent*/ void moveEvent(QMoveEvent *a0) override { if(auto k=h.get(29)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWidget::moveEvent(a0); }
/*@QWidget_v_moveEvent*/ void b_moveEvent(void*a0) { QWidget::moveEvent((QMoveEvent*)a0); }
/*@QWidget_v_paintEvent*/ void paintEvent(QPaintEvent *a0) override { if(auto k=h.get(8)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWidget::paintEvent(a0); }
/*@QWidget_v_paintEvent*/ void b_paintEvent(void*a0) { QWidget::paintEvent((QPaintEvent*)a0); }
/*@QWidget_v_leaveEvent*/ void leaveEvent(QEvent *a0) override { if(auto k=h.get(19)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWidget::leaveEvent(a0); }
/*@QWidget_v_leaveEvent*/ void b_leaveEvent(void*a0) { QWidget::leaveEvent((QEvent*)a0); }
/*@QWidget_v_enterEvent*/ void enterEvent(QEnterEvent *a0) override { if(auto k=h.get(18)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWidget::enterEvent(a0); }
/*@QWidget_v_enterEvent*/ void b_enterEvent(void*a0) { QWidget::enterEvent((QEnterEvent*)a0); }
/*@QWidget_v_keyPressEvent*/ void keyPressEvent(QKeyEvent *a0) override { if(auto k=h.get(21)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWidget::keyPressEvent(a0); }
/*@QWidget_v_keyPressEvent*/ void b_keyPressEvent(void*a0) { QWidget::keyPressEvent((QKeyEvent*)a0); }
/*@QWidget_v_wheelEvent*/ void wheelEvent(QWheelEvent *a0) override { if(auto k=h.get(11)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWidget::wheelEvent(a0); }
/*@QWidget_v_wheelEvent*/ void b_wheelEvent(void*a0) { QWidget::wheelEvent((QWheelEvent*)a0); }
/*@QWidget_v_mouseMoveEvent*/ void mouseMoveEvent(QMouseEvent *a0) override { if(auto k=h.get(9)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWidget::mouseMoveEvent(a0); }
/*@QWidget_v_mouseMoveEvent*/ void b_mouseMoveEvent(void*a0) { QWidget::mouseMoveEvent((QMouseEvent*)a0); }
/*@QWidget_v_mouseDoubleClickEvent*/ void mouseDoubleClickEvent(QMouseEvent *a0) override { if(auto k=h.get(23)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWidget::mouseDoubleClickEvent(a0); }
/*@QWidget_v_mouseDoubleClickEvent*/ void b_mouseDoubleClickEvent(void*a0) { QWidget::mouseDoubleClickEvent((QMouseEvent*)a0); }
/*@QWidget_v_mouseReleaseEvent*/ void mouseReleaseEvent(QMouseEvent *a0) override { if(auto k=h.get(22)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWidget::mouseReleaseEvent(a0); }
/*@QWidget_v_mouseReleaseEvent*/ void b_mouseReleaseEvent(void*a0) { QWidget::mouseReleaseEvent((QMouseEvent*)a0); }
/*@QWidget_v_mousePressEvent*/ void mousePressEvent(QMouseEvent *a0) override { if(auto k=h.get(20)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QWidget::mousePressEvent(a0); }
/*@QWidget_v_mousePressEvent*/ void b_mousePressEvent(void*a0) { QWidget::mousePressEvent((QMouseEvent*)a0); }
/*@QWidget_v_event*/ bool event(QEvent *a0) override { if(auto k=h.get(25)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r; return r!=0;  } return QWidget::event(a0); }
/*@QWidget_v_event*/ int b_event(void*a0) { return QWidget::event((QEvent*)a0)?1:0; }
/*@QWidget_v_minimumSizeHint*/ QSize minimumSizeHint() const override { if(auto k=h.get(13)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QWidget::minimumSizeHint(); }
/*@QWidget_v_minimumSizeHint*/ void* b_minimumSizeHint() { return new QSize(QWidget::minimumSizeHint()); }
/*@QWidget_v_sizeHint*/ QSize sizeHint() const override { if(auto k=h.get(12)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QWidget::sizeHint(); }
/*@QWidget_v_sizeHint*/ void* b_sizeHint() { return new QSize(QWidget::sizeHint()); }
/*@QWidget_v_eventFilter*/ bool eventFilter(QObject *a0, QEvent *a1) override { if(auto k=h.get(0)) { unsigned long long a[]={enc(a0), enc(a1)}; auto r=k->call(a,2); (void)r; return r!=0;  } return QWidget::eventFilter(a0, a1); }
/*@QWidget_v_eventFilter*/ int b_eventFilter(void*a0, void*a1) { return QWidget::eventFilter((QObject*)a0, (QEvent*)a1)?1:0; }
};
class L_QFrame : public QFrame { public: using QFrame::QFrame; Hooks h;
/*@QFrame_v_changeEvent*/ void changeEvent(QEvent *a0) override { if(auto k=h.get(30)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QFrame::changeEvent(a0); }
/*@QFrame_v_changeEvent*/ void b_changeEvent(void*a0) { QFrame::changeEvent((QEvent*)a0); }
/*@QFrame_v_paintEvent*/ void paintEvent(QPaintEvent *a0) override { if(auto k=h.get(8)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QFrame::paintEvent(a0); }
/*@QFrame_v_paintEvent*/ void b_paintEvent(void*a0) { QFrame::paintEvent((QPaintEvent*)a0); }
/*@QFrame_v_event*/ bool event(QEvent *a0) override { if(auto k=h.get(25)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r; return r!=0;  } return QFrame::event(a0); }
/*@QFrame_v_event*/ int b_event(void*a0) { return QFrame::event((QEvent*)a0)?1:0; }
/*@QFrame_v_sizeHint*/ QSize sizeHint() const override { if(auto k=h.get(12)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QFrame::sizeHint(); }
/*@QFrame_v_sizeHint*/ void* b_sizeHint() { return new QSize(QFrame::sizeHint()); }
/*@QFrame_v_hideEvent*/ void hideEvent(QHideEvent *a0) override { if(auto k=h.get(10)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QFrame::hideEvent(a0); }
/*@QFrame_v_hideEvent*/ void b_hideEvent(void*a0) { QFrame::hideEvent((QHideEvent*)a0); }
/*@QFrame_v_showEvent*/ void showEvent(QShowEvent *a0) override { if(auto k=h.get(5)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QFrame::showEvent(a0); }
/*@QFrame_v_showEvent*/ void b_showEvent(void*a0) { QFrame::showEvent((QShowEvent*)a0); }
/*@QFrame_v_dropEvent*/ void dropEvent(QDropEvent *a0) override { if(auto k=h.get(17)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QFrame::dropEvent(a0); }
/*@QFrame_v_dropEvent*/ void b_dropEvent(void*a0) { QFrame::dropEvent((QDropEvent*)a0); }
/*@QFrame_v_dragLeaveEvent*/ void dragLeaveEvent(QDragLeaveEvent *a0) override { if(auto k=h.get(16)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QFrame::dragLeaveEvent(a0); }
/*@QFrame_v_dragLeaveEvent*/ void b_dragLeaveEvent(void*a0) { QFrame::dragLeaveEvent((QDragLeaveEvent*)a0); }
/*@QFrame_v_dragMoveEvent*/ void dragMoveEvent(QDragMoveEvent *a0) override { if(auto k=h.get(15)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QFrame::dragMoveEvent(a0); }
/*@QFrame_v_dragMoveEvent*/ void b_dragMoveEvent(void*a0) { QFrame::dragMoveEvent((QDragMoveEvent*)a0); }
/*@QFrame_v_dragEnterEvent*/ void dragEnterEvent(QDragEnterEvent *a0) override { if(auto k=h.get(14)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QFrame::dragEnterEvent(a0); }
/*@QFrame_v_dragEnterEvent*/ void b_dragEnterEvent(void*a0) { QFrame::dragEnterEvent((QDragEnterEvent*)a0); }
/*@QFrame_v_contextMenuEvent*/ void contextMenuEvent(QContextMenuEvent *a0) override { if(auto k=h.get(6)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QFrame::contextMenuEvent(a0); }
/*@QFrame_v_contextMenuEvent*/ void b_contextMenuEvent(void*a0) { QFrame::contextMenuEvent((QContextMenuEvent*)a0); }
/*@QFrame_v_closeEvent*/ void closeEvent(QCloseEvent *a0) override { if(auto k=h.get(4)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QFrame::closeEvent(a0); }
/*@QFrame_v_closeEvent*/ void b_closeEvent(void*a0) { QFrame::closeEvent((QCloseEvent*)a0); }
/*@QFrame_v_resizeEvent*/ void resizeEvent(QResizeEvent *a0) override { if(auto k=h.get(3)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QFrame::resizeEvent(a0); }
/*@QFrame_v_resizeEvent*/ void b_resizeEvent(void*a0) { QFrame::resizeEvent((QResizeEvent*)a0); }
/*@QFrame_v_moveEvent*/ void moveEvent(QMoveEvent *a0) override { if(auto k=h.get(29)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QFrame::moveEvent(a0); }
/*@QFrame_v_moveEvent*/ void b_moveEvent(void*a0) { QFrame::moveEvent((QMoveEvent*)a0); }
/*@QFrame_v_leaveEvent*/ void leaveEvent(QEvent *a0) override { if(auto k=h.get(19)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QFrame::leaveEvent(a0); }
/*@QFrame_v_leaveEvent*/ void b_leaveEvent(void*a0) { QFrame::leaveEvent((QEvent*)a0); }
/*@QFrame_v_enterEvent*/ void enterEvent(QEnterEvent *a0) override { if(auto k=h.get(18)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QFrame::enterEvent(a0); }
/*@QFrame_v_enterEvent*/ void b_enterEvent(void*a0) { QFrame::enterEvent((QEnterEvent*)a0); }
/*@QFrame_v_keyPressEvent*/ void keyPressEvent(QKeyEvent *a0) override { if(auto k=h.get(21)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QFrame::keyPressEvent(a0); }
/*@QFrame_v_keyPressEvent*/ void b_keyPressEvent(void*a0) { QFrame::keyPressEvent((QKeyEvent*)a0); }
/*@QFrame_v_wheelEvent*/ void wheelEvent(QWheelEvent *a0) override { if(auto k=h.get(11)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QFrame::wheelEvent(a0); }
/*@QFrame_v_wheelEvent*/ void b_wheelEvent(void*a0) { QFrame::wheelEvent((QWheelEvent*)a0); }
/*@QFrame_v_mouseMoveEvent*/ void mouseMoveEvent(QMouseEvent *a0) override { if(auto k=h.get(9)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QFrame::mouseMoveEvent(a0); }
/*@QFrame_v_mouseMoveEvent*/ void b_mouseMoveEvent(void*a0) { QFrame::mouseMoveEvent((QMouseEvent*)a0); }
/*@QFrame_v_mouseDoubleClickEvent*/ void mouseDoubleClickEvent(QMouseEvent *a0) override { if(auto k=h.get(23)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QFrame::mouseDoubleClickEvent(a0); }
/*@QFrame_v_mouseDoubleClickEvent*/ void b_mouseDoubleClickEvent(void*a0) { QFrame::mouseDoubleClickEvent((QMouseEvent*)a0); }
/*@QFrame_v_mouseReleaseEvent*/ void mouseReleaseEvent(QMouseEvent *a0) override { if(auto k=h.get(22)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QFrame::mouseReleaseEvent(a0); }
/*@QFrame_v_mouseReleaseEvent*/ void b_mouseReleaseEvent(void*a0) { QFrame::mouseReleaseEvent((QMouseEvent*)a0); }
/*@QFrame_v_mousePressEvent*/ void mousePressEvent(QMouseEvent *a0) override { if(auto k=h.get(20)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QFrame::mousePressEvent(a0); }
/*@QFrame_v_mousePressEvent*/ void b_mousePressEvent(void*a0) { QFrame::mousePressEvent((QMouseEvent*)a0); }
/*@QFrame_v_minimumSizeHint*/ QSize minimumSizeHint() const override { if(auto k=h.get(13)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QFrame::minimumSizeHint(); }
/*@QFrame_v_minimumSizeHint*/ void* b_minimumSizeHint() { return new QSize(QFrame::minimumSizeHint()); }
/*@QFrame_v_eventFilter*/ bool eventFilter(QObject *a0, QEvent *a1) override { if(auto k=h.get(0)) { unsigned long long a[]={enc(a0), enc(a1)}; auto r=k->call(a,2); (void)r; return r!=0;  } return QFrame::eventFilter(a0, a1); }
/*@QFrame_v_eventFilter*/ int b_eventFilter(void*a0, void*a1) { return QFrame::eventFilter((QObject*)a0, (QEvent*)a1)?1:0; }
};
class L_QCheckBox : public QCheckBox { public: using QCheckBox::QCheckBox; Hooks h;
/*@QCheckBox_v_mouseMoveEvent*/ void mouseMoveEvent(QMouseEvent *a0) override { if(auto k=h.get(9)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QCheckBox::mouseMoveEvent(a0); }
/*@QCheckBox_v_mouseMoveEvent*/ void b_mouseMoveEvent(void*a0) { QCheckBox::mouseMoveEvent((QMouseEvent*)a0); }
/*@QCheckBox_v_paintEvent*/ void paintEvent(QPaintEvent *a0) override { if(auto k=h.get(8)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QCheckBox::paintEvent(a0); }
/*@QCheckBox_v_paintEvent*/ void b_paintEvent(void*a0) { QCheckBox::paintEvent((QPaintEvent*)a0); }
/*@QCheckBox_v_event*/ bool event(QEvent *a0) override { if(auto k=h.get(25)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r; return r!=0;  } return QCheckBox::event(a0); }
/*@QCheckBox_v_event*/ int b_event(void*a0) { return QCheckBox::event((QEvent*)a0)?1:0; }
/*@QCheckBox_v_minimumSizeHint*/ QSize minimumSizeHint() const override { if(auto k=h.get(13)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QCheckBox::minimumSizeHint(); }
/*@QCheckBox_v_minimumSizeHint*/ void* b_minimumSizeHint() { return new QSize(QCheckBox::minimumSizeHint()); }
/*@QCheckBox_v_sizeHint*/ QSize sizeHint() const override { if(auto k=h.get(12)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QCheckBox::sizeHint(); }
/*@QCheckBox_v_sizeHint*/ void* b_sizeHint() { return new QSize(QCheckBox::sizeHint()); }
/*@QCheckBox_v_changeEvent*/ void changeEvent(QEvent *a0) override { if(auto k=h.get(30)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QCheckBox::changeEvent(a0); }
/*@QCheckBox_v_changeEvent*/ void b_changeEvent(void*a0) { QCheckBox::changeEvent((QEvent*)a0); }
/*@QCheckBox_v_mouseReleaseEvent*/ void mouseReleaseEvent(QMouseEvent *a0) override { if(auto k=h.get(22)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QCheckBox::mouseReleaseEvent(a0); }
/*@QCheckBox_v_mouseReleaseEvent*/ void b_mouseReleaseEvent(void*a0) { QCheckBox::mouseReleaseEvent((QMouseEvent*)a0); }
/*@QCheckBox_v_mousePressEvent*/ void mousePressEvent(QMouseEvent *a0) override { if(auto k=h.get(20)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QCheckBox::mousePressEvent(a0); }
/*@QCheckBox_v_mousePressEvent*/ void b_mousePressEvent(void*a0) { QCheckBox::mousePressEvent((QMouseEvent*)a0); }
/*@QCheckBox_v_keyPressEvent*/ void keyPressEvent(QKeyEvent *a0) override { if(auto k=h.get(21)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QCheckBox::keyPressEvent(a0); }
/*@QCheckBox_v_keyPressEvent*/ void b_keyPressEvent(void*a0) { QCheckBox::keyPressEvent((QKeyEvent*)a0); }
/*@QCheckBox_v_hideEvent*/ void hideEvent(QHideEvent *a0) override { if(auto k=h.get(10)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QCheckBox::hideEvent(a0); }
/*@QCheckBox_v_hideEvent*/ void b_hideEvent(void*a0) { QCheckBox::hideEvent((QHideEvent*)a0); }
/*@QCheckBox_v_showEvent*/ void showEvent(QShowEvent *a0) override { if(auto k=h.get(5)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QCheckBox::showEvent(a0); }
/*@QCheckBox_v_showEvent*/ void b_showEvent(void*a0) { QCheckBox::showEvent((QShowEvent*)a0); }
/*@QCheckBox_v_dropEvent*/ void dropEvent(QDropEvent *a0) override { if(auto k=h.get(17)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QCheckBox::dropEvent(a0); }
/*@QCheckBox_v_dropEvent*/ void b_dropEvent(void*a0) { QCheckBox::dropEvent((QDropEvent*)a0); }
/*@QCheckBox_v_dragLeaveEvent*/ void dragLeaveEvent(QDragLeaveEvent *a0) override { if(auto k=h.get(16)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QCheckBox::dragLeaveEvent(a0); }
/*@QCheckBox_v_dragLeaveEvent*/ void b_dragLeaveEvent(void*a0) { QCheckBox::dragLeaveEvent((QDragLeaveEvent*)a0); }
/*@QCheckBox_v_dragMoveEvent*/ void dragMoveEvent(QDragMoveEvent *a0) override { if(auto k=h.get(15)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QCheckBox::dragMoveEvent(a0); }
/*@QCheckBox_v_dragMoveEvent*/ void b_dragMoveEvent(void*a0) { QCheckBox::dragMoveEvent((QDragMoveEvent*)a0); }
/*@QCheckBox_v_dragEnterEvent*/ void dragEnterEvent(QDragEnterEvent *a0) override { if(auto k=h.get(14)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QCheckBox::dragEnterEvent(a0); }
/*@QCheckBox_v_dragEnterEvent*/ void b_dragEnterEvent(void*a0) { QCheckBox::dragEnterEvent((QDragEnterEvent*)a0); }
/*@QCheckBox_v_contextMenuEvent*/ void contextMenuEvent(QContextMenuEvent *a0) override { if(auto k=h.get(6)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QCheckBox::contextMenuEvent(a0); }
/*@QCheckBox_v_contextMenuEvent*/ void b_contextMenuEvent(void*a0) { QCheckBox::contextMenuEvent((QContextMenuEvent*)a0); }
/*@QCheckBox_v_closeEvent*/ void closeEvent(QCloseEvent *a0) override { if(auto k=h.get(4)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QCheckBox::closeEvent(a0); }
/*@QCheckBox_v_closeEvent*/ void b_closeEvent(void*a0) { QCheckBox::closeEvent((QCloseEvent*)a0); }
/*@QCheckBox_v_resizeEvent*/ void resizeEvent(QResizeEvent *a0) override { if(auto k=h.get(3)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QCheckBox::resizeEvent(a0); }
/*@QCheckBox_v_resizeEvent*/ void b_resizeEvent(void*a0) { QCheckBox::resizeEvent((QResizeEvent*)a0); }
/*@QCheckBox_v_moveEvent*/ void moveEvent(QMoveEvent *a0) override { if(auto k=h.get(29)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QCheckBox::moveEvent(a0); }
/*@QCheckBox_v_moveEvent*/ void b_moveEvent(void*a0) { QCheckBox::moveEvent((QMoveEvent*)a0); }
/*@QCheckBox_v_leaveEvent*/ void leaveEvent(QEvent *a0) override { if(auto k=h.get(19)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QCheckBox::leaveEvent(a0); }
/*@QCheckBox_v_leaveEvent*/ void b_leaveEvent(void*a0) { QCheckBox::leaveEvent((QEvent*)a0); }
/*@QCheckBox_v_enterEvent*/ void enterEvent(QEnterEvent *a0) override { if(auto k=h.get(18)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QCheckBox::enterEvent(a0); }
/*@QCheckBox_v_enterEvent*/ void b_enterEvent(void*a0) { QCheckBox::enterEvent((QEnterEvent*)a0); }
/*@QCheckBox_v_wheelEvent*/ void wheelEvent(QWheelEvent *a0) override { if(auto k=h.get(11)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QCheckBox::wheelEvent(a0); }
/*@QCheckBox_v_wheelEvent*/ void b_wheelEvent(void*a0) { QCheckBox::wheelEvent((QWheelEvent*)a0); }
/*@QCheckBox_v_mouseDoubleClickEvent*/ void mouseDoubleClickEvent(QMouseEvent *a0) override { if(auto k=h.get(23)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QCheckBox::mouseDoubleClickEvent(a0); }
/*@QCheckBox_v_mouseDoubleClickEvent*/ void b_mouseDoubleClickEvent(void*a0) { QCheckBox::mouseDoubleClickEvent((QMouseEvent*)a0); }
/*@QCheckBox_v_eventFilter*/ bool eventFilter(QObject *a0, QEvent *a1) override { if(auto k=h.get(0)) { unsigned long long a[]={enc(a0), enc(a1)}; auto r=k->call(a,2); (void)r; return r!=0;  } return QCheckBox::eventFilter(a0, a1); }
/*@QCheckBox_v_eventFilter*/ int b_eventFilter(void*a0, void*a1) { return QCheckBox::eventFilter((QObject*)a0, (QEvent*)a1)?1:0; }
};
class L_QDialog : public QDialog { public: using QDialog::QDialog; Hooks h;
/*@QDialog_v_eventFilter*/ bool eventFilter(QObject *a0, QEvent *a1) override { if(auto k=h.get(0)) { unsigned long long a[]={enc(a0), enc(a1)}; auto r=k->call(a,2); (void)r; return r!=0;  } return QDialog::eventFilter(a0, a1); }
/*@QDialog_v_eventFilter*/ int b_eventFilter(void*a0, void*a1) { return QDialog::eventFilter((QObject*)a0, (QEvent*)a1)?1:0; }
/*@QDialog_v_contextMenuEvent*/ void contextMenuEvent(QContextMenuEvent *a0) override { if(auto k=h.get(6)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QDialog::contextMenuEvent(a0); }
/*@QDialog_v_contextMenuEvent*/ void b_contextMenuEvent(void*a0) { QDialog::contextMenuEvent((QContextMenuEvent*)a0); }
/*@QDialog_v_resizeEvent*/ void resizeEvent(QResizeEvent *a0) override { if(auto k=h.get(3)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QDialog::resizeEvent(a0); }
/*@QDialog_v_resizeEvent*/ void b_resizeEvent(void*a0) { QDialog::resizeEvent((QResizeEvent*)a0); }
/*@QDialog_v_showEvent*/ void showEvent(QShowEvent *a0) override { if(auto k=h.get(5)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QDialog::showEvent(a0); }
/*@QDialog_v_showEvent*/ void b_showEvent(void*a0) { QDialog::showEvent((QShowEvent*)a0); }
/*@QDialog_v_closeEvent*/ void closeEvent(QCloseEvent *a0) override { if(auto k=h.get(4)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QDialog::closeEvent(a0); }
/*@QDialog_v_closeEvent*/ void b_closeEvent(void*a0) { QDialog::closeEvent((QCloseEvent*)a0); }
/*@QDialog_v_keyPressEvent*/ void keyPressEvent(QKeyEvent *a0) override { if(auto k=h.get(21)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QDialog::keyPressEvent(a0); }
/*@QDialog_v_keyPressEvent*/ void b_keyPressEvent(void*a0) { QDialog::keyPressEvent((QKeyEvent*)a0); }
/*@QDialog_v_done*/ void done(int a0) override { if(auto k=h.get(32)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QDialog::done(a0); }
/*@QDialog_v_done*/ void b_done(long long a0) { QDialog::done((int)a0); }
/*@QDialog_v_minimumSizeHint*/ QSize minimumSizeHint() const override { if(auto k=h.get(13)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QDialog::minimumSizeHint(); }
/*@QDialog_v_minimumSizeHint*/ void* b_minimumSizeHint() { return new QSize(QDialog::minimumSizeHint()); }
/*@QDialog_v_sizeHint*/ QSize sizeHint() const override { if(auto k=h.get(12)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QDialog::sizeHint(); }
/*@QDialog_v_sizeHint*/ void* b_sizeHint() { return new QSize(QDialog::sizeHint()); }
/*@QDialog_v_changeEvent*/ void changeEvent(QEvent *a0) override { if(auto k=h.get(30)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QDialog::changeEvent(a0); }
/*@QDialog_v_changeEvent*/ void b_changeEvent(void*a0) { QDialog::changeEvent((QEvent*)a0); }
/*@QDialog_v_hideEvent*/ void hideEvent(QHideEvent *a0) override { if(auto k=h.get(10)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QDialog::hideEvent(a0); }
/*@QDialog_v_hideEvent*/ void b_hideEvent(void*a0) { QDialog::hideEvent((QHideEvent*)a0); }
/*@QDialog_v_dropEvent*/ void dropEvent(QDropEvent *a0) override { if(auto k=h.get(17)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QDialog::dropEvent(a0); }
/*@QDialog_v_dropEvent*/ void b_dropEvent(void*a0) { QDialog::dropEvent((QDropEvent*)a0); }
/*@QDialog_v_dragLeaveEvent*/ void dragLeaveEvent(QDragLeaveEvent *a0) override { if(auto k=h.get(16)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QDialog::dragLeaveEvent(a0); }
/*@QDialog_v_dragLeaveEvent*/ void b_dragLeaveEvent(void*a0) { QDialog::dragLeaveEvent((QDragLeaveEvent*)a0); }
/*@QDialog_v_dragMoveEvent*/ void dragMoveEvent(QDragMoveEvent *a0) override { if(auto k=h.get(15)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QDialog::dragMoveEvent(a0); }
/*@QDialog_v_dragMoveEvent*/ void b_dragMoveEvent(void*a0) { QDialog::dragMoveEvent((QDragMoveEvent*)a0); }
/*@QDialog_v_dragEnterEvent*/ void dragEnterEvent(QDragEnterEvent *a0) override { if(auto k=h.get(14)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QDialog::dragEnterEvent(a0); }
/*@QDialog_v_dragEnterEvent*/ void b_dragEnterEvent(void*a0) { QDialog::dragEnterEvent((QDragEnterEvent*)a0); }
/*@QDialog_v_moveEvent*/ void moveEvent(QMoveEvent *a0) override { if(auto k=h.get(29)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QDialog::moveEvent(a0); }
/*@QDialog_v_moveEvent*/ void b_moveEvent(void*a0) { QDialog::moveEvent((QMoveEvent*)a0); }
/*@QDialog_v_paintEvent*/ void paintEvent(QPaintEvent *a0) override { if(auto k=h.get(8)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QDialog::paintEvent(a0); }
/*@QDialog_v_paintEvent*/ void b_paintEvent(void*a0) { QDialog::paintEvent((QPaintEvent*)a0); }
/*@QDialog_v_leaveEvent*/ void leaveEvent(QEvent *a0) override { if(auto k=h.get(19)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QDialog::leaveEvent(a0); }
/*@QDialog_v_leaveEvent*/ void b_leaveEvent(void*a0) { QDialog::leaveEvent((QEvent*)a0); }
/*@QDialog_v_enterEvent*/ void enterEvent(QEnterEvent *a0) override { if(auto k=h.get(18)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QDialog::enterEvent(a0); }
/*@QDialog_v_enterEvent*/ void b_enterEvent(void*a0) { QDialog::enterEvent((QEnterEvent*)a0); }
/*@QDialog_v_wheelEvent*/ void wheelEvent(QWheelEvent *a0) override { if(auto k=h.get(11)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QDialog::wheelEvent(a0); }
/*@QDialog_v_wheelEvent*/ void b_wheelEvent(void*a0) { QDialog::wheelEvent((QWheelEvent*)a0); }
/*@QDialog_v_mouseMoveEvent*/ void mouseMoveEvent(QMouseEvent *a0) override { if(auto k=h.get(9)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QDialog::mouseMoveEvent(a0); }
/*@QDialog_v_mouseMoveEvent*/ void b_mouseMoveEvent(void*a0) { QDialog::mouseMoveEvent((QMouseEvent*)a0); }
/*@QDialog_v_mouseDoubleClickEvent*/ void mouseDoubleClickEvent(QMouseEvent *a0) override { if(auto k=h.get(23)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QDialog::mouseDoubleClickEvent(a0); }
/*@QDialog_v_mouseDoubleClickEvent*/ void b_mouseDoubleClickEvent(void*a0) { QDialog::mouseDoubleClickEvent((QMouseEvent*)a0); }
/*@QDialog_v_mouseReleaseEvent*/ void mouseReleaseEvent(QMouseEvent *a0) override { if(auto k=h.get(22)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QDialog::mouseReleaseEvent(a0); }
/*@QDialog_v_mouseReleaseEvent*/ void b_mouseReleaseEvent(void*a0) { QDialog::mouseReleaseEvent((QMouseEvent*)a0); }
/*@QDialog_v_mousePressEvent*/ void mousePressEvent(QMouseEvent *a0) override { if(auto k=h.get(20)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QDialog::mousePressEvent(a0); }
/*@QDialog_v_mousePressEvent*/ void b_mousePressEvent(void*a0) { QDialog::mousePressEvent((QMouseEvent*)a0); }
/*@QDialog_v_event*/ bool event(QEvent *a0) override { if(auto k=h.get(25)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r; return r!=0;  } return QDialog::event(a0); }
/*@QDialog_v_event*/ int b_event(void*a0) { return QDialog::event((QEvent*)a0)?1:0; }
};
class L_QComboBox : public QComboBox { public: using QComboBox::QComboBox; Hooks h;
/*@QComboBox_v_contextMenuEvent*/ void contextMenuEvent(QContextMenuEvent *a0) override { if(auto k=h.get(6)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QComboBox::contextMenuEvent(a0); }
/*@QComboBox_v_contextMenuEvent*/ void b_contextMenuEvent(void*a0) { QComboBox::contextMenuEvent((QContextMenuEvent*)a0); }
/*@QComboBox_v_wheelEvent*/ void wheelEvent(QWheelEvent *a0) override { if(auto k=h.get(11)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QComboBox::wheelEvent(a0); }
/*@QComboBox_v_wheelEvent*/ void b_wheelEvent(void*a0) { QComboBox::wheelEvent((QWheelEvent*)a0); }
/*@QComboBox_v_keyPressEvent*/ void keyPressEvent(QKeyEvent *a0) override { if(auto k=h.get(21)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QComboBox::keyPressEvent(a0); }
/*@QComboBox_v_keyPressEvent*/ void b_keyPressEvent(void*a0) { QComboBox::keyPressEvent((QKeyEvent*)a0); }
/*@QComboBox_v_mouseReleaseEvent*/ void mouseReleaseEvent(QMouseEvent *a0) override { if(auto k=h.get(22)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QComboBox::mouseReleaseEvent(a0); }
/*@QComboBox_v_mouseReleaseEvent*/ void b_mouseReleaseEvent(void*a0) { QComboBox::mouseReleaseEvent((QMouseEvent*)a0); }
/*@QComboBox_v_mousePressEvent*/ void mousePressEvent(QMouseEvent *a0) override { if(auto k=h.get(20)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QComboBox::mousePressEvent(a0); }
/*@QComboBox_v_mousePressEvent*/ void b_mousePressEvent(void*a0) { QComboBox::mousePressEvent((QMouseEvent*)a0); }
/*@QComboBox_v_hideEvent*/ void hideEvent(QHideEvent *a0) override { if(auto k=h.get(10)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QComboBox::hideEvent(a0); }
/*@QComboBox_v_hideEvent*/ void b_hideEvent(void*a0) { QComboBox::hideEvent((QHideEvent*)a0); }
/*@QComboBox_v_showEvent*/ void showEvent(QShowEvent *a0) override { if(auto k=h.get(5)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QComboBox::showEvent(a0); }
/*@QComboBox_v_showEvent*/ void b_showEvent(void*a0) { QComboBox::showEvent((QShowEvent*)a0); }
/*@QComboBox_v_paintEvent*/ void paintEvent(QPaintEvent *a0) override { if(auto k=h.get(8)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QComboBox::paintEvent(a0); }
/*@QComboBox_v_paintEvent*/ void b_paintEvent(void*a0) { QComboBox::paintEvent((QPaintEvent*)a0); }
/*@QComboBox_v_resizeEvent*/ void resizeEvent(QResizeEvent *a0) override { if(auto k=h.get(3)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QComboBox::resizeEvent(a0); }
/*@QComboBox_v_resizeEvent*/ void b_resizeEvent(void*a0) { QComboBox::resizeEvent((QResizeEvent*)a0); }
/*@QComboBox_v_changeEvent*/ void changeEvent(QEvent *a0) override { if(auto k=h.get(30)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QComboBox::changeEvent(a0); }
/*@QComboBox_v_changeEvent*/ void b_changeEvent(void*a0) { QComboBox::changeEvent((QEvent*)a0); }
/*@QComboBox_v_event*/ bool event(QEvent *a0) override { if(auto k=h.get(25)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r; return r!=0;  } return QComboBox::event(a0); }
/*@QComboBox_v_event*/ int b_event(void*a0) { return QComboBox::event((QEvent*)a0)?1:0; }
/*@QComboBox_v_minimumSizeHint*/ QSize minimumSizeHint() const override { if(auto k=h.get(13)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QComboBox::minimumSizeHint(); }
/*@QComboBox_v_minimumSizeHint*/ void* b_minimumSizeHint() { return new QSize(QComboBox::minimumSizeHint()); }
/*@QComboBox_v_sizeHint*/ QSize sizeHint() const override { if(auto k=h.get(12)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QComboBox::sizeHint(); }
/*@QComboBox_v_sizeHint*/ void* b_sizeHint() { return new QSize(QComboBox::sizeHint()); }
/*@QComboBox_v_dropEvent*/ void dropEvent(QDropEvent *a0) override { if(auto k=h.get(17)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QComboBox::dropEvent(a0); }
/*@QComboBox_v_dropEvent*/ void b_dropEvent(void*a0) { QComboBox::dropEvent((QDropEvent*)a0); }
/*@QComboBox_v_dragLeaveEvent*/ void dragLeaveEvent(QDragLeaveEvent *a0) override { if(auto k=h.get(16)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QComboBox::dragLeaveEvent(a0); }
/*@QComboBox_v_dragLeaveEvent*/ void b_dragLeaveEvent(void*a0) { QComboBox::dragLeaveEvent((QDragLeaveEvent*)a0); }
/*@QComboBox_v_dragMoveEvent*/ void dragMoveEvent(QDragMoveEvent *a0) override { if(auto k=h.get(15)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QComboBox::dragMoveEvent(a0); }
/*@QComboBox_v_dragMoveEvent*/ void b_dragMoveEvent(void*a0) { QComboBox::dragMoveEvent((QDragMoveEvent*)a0); }
/*@QComboBox_v_dragEnterEvent*/ void dragEnterEvent(QDragEnterEvent *a0) override { if(auto k=h.get(14)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QComboBox::dragEnterEvent(a0); }
/*@QComboBox_v_dragEnterEvent*/ void b_dragEnterEvent(void*a0) { QComboBox::dragEnterEvent((QDragEnterEvent*)a0); }
/*@QComboBox_v_closeEvent*/ void closeEvent(QCloseEvent *a0) override { if(auto k=h.get(4)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QComboBox::closeEvent(a0); }
/*@QComboBox_v_closeEvent*/ void b_closeEvent(void*a0) { QComboBox::closeEvent((QCloseEvent*)a0); }
/*@QComboBox_v_moveEvent*/ void moveEvent(QMoveEvent *a0) override { if(auto k=h.get(29)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QComboBox::moveEvent(a0); }
/*@QComboBox_v_moveEvent*/ void b_moveEvent(void*a0) { QComboBox::moveEvent((QMoveEvent*)a0); }
/*@QComboBox_v_leaveEvent*/ void leaveEvent(QEvent *a0) override { if(auto k=h.get(19)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QComboBox::leaveEvent(a0); }
/*@QComboBox_v_leaveEvent*/ void b_leaveEvent(void*a0) { QComboBox::leaveEvent((QEvent*)a0); }
/*@QComboBox_v_enterEvent*/ void enterEvent(QEnterEvent *a0) override { if(auto k=h.get(18)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QComboBox::enterEvent(a0); }
/*@QComboBox_v_enterEvent*/ void b_enterEvent(void*a0) { QComboBox::enterEvent((QEnterEvent*)a0); }
/*@QComboBox_v_mouseMoveEvent*/ void mouseMoveEvent(QMouseEvent *a0) override { if(auto k=h.get(9)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QComboBox::mouseMoveEvent(a0); }
/*@QComboBox_v_mouseMoveEvent*/ void b_mouseMoveEvent(void*a0) { QComboBox::mouseMoveEvent((QMouseEvent*)a0); }
/*@QComboBox_v_mouseDoubleClickEvent*/ void mouseDoubleClickEvent(QMouseEvent *a0) override { if(auto k=h.get(23)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QComboBox::mouseDoubleClickEvent(a0); }
/*@QComboBox_v_mouseDoubleClickEvent*/ void b_mouseDoubleClickEvent(void*a0) { QComboBox::mouseDoubleClickEvent((QMouseEvent*)a0); }
/*@QComboBox_v_eventFilter*/ bool eventFilter(QObject *a0, QEvent *a1) override { if(auto k=h.get(0)) { unsigned long long a[]={enc(a0), enc(a1)}; auto r=k->call(a,2); (void)r; return r!=0;  } return QComboBox::eventFilter(a0, a1); }
/*@QComboBox_v_eventFilter*/ int b_eventFilter(void*a0, void*a1) { return QComboBox::eventFilter((QObject*)a0, (QEvent*)a1)?1:0; }
};
class L_QPushButton : public QPushButton { public: using QPushButton::QPushButton; Hooks h;
/*@QPushButton_v_mouseMoveEvent*/ void mouseMoveEvent(QMouseEvent *a0) override { if(auto k=h.get(9)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPushButton::mouseMoveEvent(a0); }
/*@QPushButton_v_mouseMoveEvent*/ void b_mouseMoveEvent(void*a0) { QPushButton::mouseMoveEvent((QMouseEvent*)a0); }
/*@QPushButton_v_keyPressEvent*/ void keyPressEvent(QKeyEvent *a0) override { if(auto k=h.get(21)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPushButton::keyPressEvent(a0); }
/*@QPushButton_v_keyPressEvent*/ void b_keyPressEvent(void*a0) { QPushButton::keyPressEvent((QKeyEvent*)a0); }
/*@QPushButton_v_paintEvent*/ void paintEvent(QPaintEvent *a0) override { if(auto k=h.get(8)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPushButton::paintEvent(a0); }
/*@QPushButton_v_paintEvent*/ void b_paintEvent(void*a0) { QPushButton::paintEvent((QPaintEvent*)a0); }
/*@QPushButton_v_event*/ bool event(QEvent *a0) override { if(auto k=h.get(25)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r; return r!=0;  } return QPushButton::event(a0); }
/*@QPushButton_v_event*/ int b_event(void*a0) { return QPushButton::event((QEvent*)a0)?1:0; }
/*@QPushButton_v_minimumSizeHint*/ QSize minimumSizeHint() const override { if(auto k=h.get(13)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QPushButton::minimumSizeHint(); }
/*@QPushButton_v_minimumSizeHint*/ void* b_minimumSizeHint() { return new QSize(QPushButton::minimumSizeHint()); }
/*@QPushButton_v_sizeHint*/ QSize sizeHint() const override { if(auto k=h.get(12)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QPushButton::sizeHint(); }
/*@QPushButton_v_sizeHint*/ void* b_sizeHint() { return new QSize(QPushButton::sizeHint()); }
/*@QPushButton_v_changeEvent*/ void changeEvent(QEvent *a0) override { if(auto k=h.get(30)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPushButton::changeEvent(a0); }
/*@QPushButton_v_changeEvent*/ void b_changeEvent(void*a0) { QPushButton::changeEvent((QEvent*)a0); }
/*@QPushButton_v_mouseReleaseEvent*/ void mouseReleaseEvent(QMouseEvent *a0) override { if(auto k=h.get(22)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPushButton::mouseReleaseEvent(a0); }
/*@QPushButton_v_mouseReleaseEvent*/ void b_mouseReleaseEvent(void*a0) { QPushButton::mouseReleaseEvent((QMouseEvent*)a0); }
/*@QPushButton_v_mousePressEvent*/ void mousePressEvent(QMouseEvent *a0) override { if(auto k=h.get(20)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPushButton::mousePressEvent(a0); }
/*@QPushButton_v_mousePressEvent*/ void b_mousePressEvent(void*a0) { QPushButton::mousePressEvent((QMouseEvent*)a0); }
/*@QPushButton_v_hideEvent*/ void hideEvent(QHideEvent *a0) override { if(auto k=h.get(10)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPushButton::hideEvent(a0); }
/*@QPushButton_v_hideEvent*/ void b_hideEvent(void*a0) { QPushButton::hideEvent((QHideEvent*)a0); }
/*@QPushButton_v_showEvent*/ void showEvent(QShowEvent *a0) override { if(auto k=h.get(5)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPushButton::showEvent(a0); }
/*@QPushButton_v_showEvent*/ void b_showEvent(void*a0) { QPushButton::showEvent((QShowEvent*)a0); }
/*@QPushButton_v_dropEvent*/ void dropEvent(QDropEvent *a0) override { if(auto k=h.get(17)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPushButton::dropEvent(a0); }
/*@QPushButton_v_dropEvent*/ void b_dropEvent(void*a0) { QPushButton::dropEvent((QDropEvent*)a0); }
/*@QPushButton_v_dragLeaveEvent*/ void dragLeaveEvent(QDragLeaveEvent *a0) override { if(auto k=h.get(16)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPushButton::dragLeaveEvent(a0); }
/*@QPushButton_v_dragLeaveEvent*/ void b_dragLeaveEvent(void*a0) { QPushButton::dragLeaveEvent((QDragLeaveEvent*)a0); }
/*@QPushButton_v_dragMoveEvent*/ void dragMoveEvent(QDragMoveEvent *a0) override { if(auto k=h.get(15)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPushButton::dragMoveEvent(a0); }
/*@QPushButton_v_dragMoveEvent*/ void b_dragMoveEvent(void*a0) { QPushButton::dragMoveEvent((QDragMoveEvent*)a0); }
/*@QPushButton_v_dragEnterEvent*/ void dragEnterEvent(QDragEnterEvent *a0) override { if(auto k=h.get(14)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPushButton::dragEnterEvent(a0); }
/*@QPushButton_v_dragEnterEvent*/ void b_dragEnterEvent(void*a0) { QPushButton::dragEnterEvent((QDragEnterEvent*)a0); }
/*@QPushButton_v_contextMenuEvent*/ void contextMenuEvent(QContextMenuEvent *a0) override { if(auto k=h.get(6)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPushButton::contextMenuEvent(a0); }
/*@QPushButton_v_contextMenuEvent*/ void b_contextMenuEvent(void*a0) { QPushButton::contextMenuEvent((QContextMenuEvent*)a0); }
/*@QPushButton_v_closeEvent*/ void closeEvent(QCloseEvent *a0) override { if(auto k=h.get(4)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPushButton::closeEvent(a0); }
/*@QPushButton_v_closeEvent*/ void b_closeEvent(void*a0) { QPushButton::closeEvent((QCloseEvent*)a0); }
/*@QPushButton_v_resizeEvent*/ void resizeEvent(QResizeEvent *a0) override { if(auto k=h.get(3)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPushButton::resizeEvent(a0); }
/*@QPushButton_v_resizeEvent*/ void b_resizeEvent(void*a0) { QPushButton::resizeEvent((QResizeEvent*)a0); }
/*@QPushButton_v_moveEvent*/ void moveEvent(QMoveEvent *a0) override { if(auto k=h.get(29)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPushButton::moveEvent(a0); }
/*@QPushButton_v_moveEvent*/ void b_moveEvent(void*a0) { QPushButton::moveEvent((QMoveEvent*)a0); }
/*@QPushButton_v_leaveEvent*/ void leaveEvent(QEvent *a0) override { if(auto k=h.get(19)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPushButton::leaveEvent(a0); }
/*@QPushButton_v_leaveEvent*/ void b_leaveEvent(void*a0) { QPushButton::leaveEvent((QEvent*)a0); }
/*@QPushButton_v_enterEvent*/ void enterEvent(QEnterEvent *a0) override { if(auto k=h.get(18)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPushButton::enterEvent(a0); }
/*@QPushButton_v_enterEvent*/ void b_enterEvent(void*a0) { QPushButton::enterEvent((QEnterEvent*)a0); }
/*@QPushButton_v_wheelEvent*/ void wheelEvent(QWheelEvent *a0) override { if(auto k=h.get(11)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPushButton::wheelEvent(a0); }
/*@QPushButton_v_wheelEvent*/ void b_wheelEvent(void*a0) { QPushButton::wheelEvent((QWheelEvent*)a0); }
/*@QPushButton_v_mouseDoubleClickEvent*/ void mouseDoubleClickEvent(QMouseEvent *a0) override { if(auto k=h.get(23)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPushButton::mouseDoubleClickEvent(a0); }
/*@QPushButton_v_mouseDoubleClickEvent*/ void b_mouseDoubleClickEvent(void*a0) { QPushButton::mouseDoubleClickEvent((QMouseEvent*)a0); }
/*@QPushButton_v_eventFilter*/ bool eventFilter(QObject *a0, QEvent *a1) override { if(auto k=h.get(0)) { unsigned long long a[]={enc(a0), enc(a1)}; auto r=k->call(a,2); (void)r; return r!=0;  } return QPushButton::eventFilter(a0, a1); }
/*@QPushButton_v_eventFilter*/ int b_eventFilter(void*a0, void*a1) { return QPushButton::eventFilter((QObject*)a0, (QEvent*)a1)?1:0; }
};
class L_QLabel : public QLabel { public: using QLabel::QLabel; Hooks h;
/*@QLabel_v_contextMenuEvent*/ void contextMenuEvent(QContextMenuEvent *a0) override { if(auto k=h.get(6)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLabel::contextMenuEvent(a0); }
/*@QLabel_v_contextMenuEvent*/ void b_contextMenuEvent(void*a0) { QLabel::contextMenuEvent((QContextMenuEvent*)a0); }
/*@QLabel_v_mouseReleaseEvent*/ void mouseReleaseEvent(QMouseEvent *a0) override { if(auto k=h.get(22)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLabel::mouseReleaseEvent(a0); }
/*@QLabel_v_mouseReleaseEvent*/ void b_mouseReleaseEvent(void*a0) { QLabel::mouseReleaseEvent((QMouseEvent*)a0); }
/*@QLabel_v_mouseMoveEvent*/ void mouseMoveEvent(QMouseEvent *a0) override { if(auto k=h.get(9)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLabel::mouseMoveEvent(a0); }
/*@QLabel_v_mouseMoveEvent*/ void b_mouseMoveEvent(void*a0) { QLabel::mouseMoveEvent((QMouseEvent*)a0); }
/*@QLabel_v_mousePressEvent*/ void mousePressEvent(QMouseEvent *a0) override { if(auto k=h.get(20)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLabel::mousePressEvent(a0); }
/*@QLabel_v_mousePressEvent*/ void b_mousePressEvent(void*a0) { QLabel::mousePressEvent((QMouseEvent*)a0); }
/*@QLabel_v_keyPressEvent*/ void keyPressEvent(QKeyEvent *a0) override { if(auto k=h.get(21)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLabel::keyPressEvent(a0); }
/*@QLabel_v_keyPressEvent*/ void b_keyPressEvent(void*a0) { QLabel::keyPressEvent((QKeyEvent*)a0); }
/*@QLabel_v_changeEvent*/ void changeEvent(QEvent *a0) override { if(auto k=h.get(30)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLabel::changeEvent(a0); }
/*@QLabel_v_changeEvent*/ void b_changeEvent(void*a0) { QLabel::changeEvent((QEvent*)a0); }
/*@QLabel_v_paintEvent*/ void paintEvent(QPaintEvent *a0) override { if(auto k=h.get(8)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLabel::paintEvent(a0); }
/*@QLabel_v_paintEvent*/ void b_paintEvent(void*a0) { QLabel::paintEvent((QPaintEvent*)a0); }
/*@QLabel_v_event*/ bool event(QEvent *a0) override { if(auto k=h.get(25)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r; return r!=0;  } return QLabel::event(a0); }
/*@QLabel_v_event*/ int b_event(void*a0) { return QLabel::event((QEvent*)a0)?1:0; }
/*@QLabel_v_minimumSizeHint*/ QSize minimumSizeHint() const override { if(auto k=h.get(13)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QLabel::minimumSizeHint(); }
/*@QLabel_v_minimumSizeHint*/ void* b_minimumSizeHint() { return new QSize(QLabel::minimumSizeHint()); }
/*@QLabel_v_sizeHint*/ QSize sizeHint() const override { if(auto k=h.get(12)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QLabel::sizeHint(); }
/*@QLabel_v_sizeHint*/ void* b_sizeHint() { return new QSize(QLabel::sizeHint()); }
/*@QLabel_v_hideEvent*/ void hideEvent(QHideEvent *a0) override { if(auto k=h.get(10)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLabel::hideEvent(a0); }
/*@QLabel_v_hideEvent*/ void b_hideEvent(void*a0) { QLabel::hideEvent((QHideEvent*)a0); }
/*@QLabel_v_showEvent*/ void showEvent(QShowEvent *a0) override { if(auto k=h.get(5)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLabel::showEvent(a0); }
/*@QLabel_v_showEvent*/ void b_showEvent(void*a0) { QLabel::showEvent((QShowEvent*)a0); }
/*@QLabel_v_dropEvent*/ void dropEvent(QDropEvent *a0) override { if(auto k=h.get(17)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLabel::dropEvent(a0); }
/*@QLabel_v_dropEvent*/ void b_dropEvent(void*a0) { QLabel::dropEvent((QDropEvent*)a0); }
/*@QLabel_v_dragLeaveEvent*/ void dragLeaveEvent(QDragLeaveEvent *a0) override { if(auto k=h.get(16)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLabel::dragLeaveEvent(a0); }
/*@QLabel_v_dragLeaveEvent*/ void b_dragLeaveEvent(void*a0) { QLabel::dragLeaveEvent((QDragLeaveEvent*)a0); }
/*@QLabel_v_dragMoveEvent*/ void dragMoveEvent(QDragMoveEvent *a0) override { if(auto k=h.get(15)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLabel::dragMoveEvent(a0); }
/*@QLabel_v_dragMoveEvent*/ void b_dragMoveEvent(void*a0) { QLabel::dragMoveEvent((QDragMoveEvent*)a0); }
/*@QLabel_v_dragEnterEvent*/ void dragEnterEvent(QDragEnterEvent *a0) override { if(auto k=h.get(14)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLabel::dragEnterEvent(a0); }
/*@QLabel_v_dragEnterEvent*/ void b_dragEnterEvent(void*a0) { QLabel::dragEnterEvent((QDragEnterEvent*)a0); }
/*@QLabel_v_closeEvent*/ void closeEvent(QCloseEvent *a0) override { if(auto k=h.get(4)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLabel::closeEvent(a0); }
/*@QLabel_v_closeEvent*/ void b_closeEvent(void*a0) { QLabel::closeEvent((QCloseEvent*)a0); }
/*@QLabel_v_resizeEvent*/ void resizeEvent(QResizeEvent *a0) override { if(auto k=h.get(3)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLabel::resizeEvent(a0); }
/*@QLabel_v_resizeEvent*/ void b_resizeEvent(void*a0) { QLabel::resizeEvent((QResizeEvent*)a0); }
/*@QLabel_v_moveEvent*/ void moveEvent(QMoveEvent *a0) override { if(auto k=h.get(29)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLabel::moveEvent(a0); }
/*@QLabel_v_moveEvent*/ void b_moveEvent(void*a0) { QLabel::moveEvent((QMoveEvent*)a0); }
/*@QLabel_v_leaveEvent*/ void leaveEvent(QEvent *a0) override { if(auto k=h.get(19)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLabel::leaveEvent(a0); }
/*@QLabel_v_leaveEvent*/ void b_leaveEvent(void*a0) { QLabel::leaveEvent((QEvent*)a0); }
/*@QLabel_v_enterEvent*/ void enterEvent(QEnterEvent *a0) override { if(auto k=h.get(18)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLabel::enterEvent(a0); }
/*@QLabel_v_enterEvent*/ void b_enterEvent(void*a0) { QLabel::enterEvent((QEnterEvent*)a0); }
/*@QLabel_v_wheelEvent*/ void wheelEvent(QWheelEvent *a0) override { if(auto k=h.get(11)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLabel::wheelEvent(a0); }
/*@QLabel_v_wheelEvent*/ void b_wheelEvent(void*a0) { QLabel::wheelEvent((QWheelEvent*)a0); }
/*@QLabel_v_mouseDoubleClickEvent*/ void mouseDoubleClickEvent(QMouseEvent *a0) override { if(auto k=h.get(23)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLabel::mouseDoubleClickEvent(a0); }
/*@QLabel_v_mouseDoubleClickEvent*/ void b_mouseDoubleClickEvent(void*a0) { QLabel::mouseDoubleClickEvent((QMouseEvent*)a0); }
/*@QLabel_v_eventFilter*/ bool eventFilter(QObject *a0, QEvent *a1) override { if(auto k=h.get(0)) { unsigned long long a[]={enc(a0), enc(a1)}; auto r=k->call(a,2); (void)r; return r!=0;  } return QLabel::eventFilter(a0, a1); }
/*@QLabel_v_eventFilter*/ int b_eventFilter(void*a0, void*a1) { return QLabel::eventFilter((QObject*)a0, (QEvent*)a1)?1:0; }
};
class L_QLineEdit : public QLineEdit { public: using QLineEdit::QLineEdit; Hooks h;
/*@QLineEdit_v_event*/ bool event(QEvent *a0) override { if(auto k=h.get(25)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r; return r!=0;  } return QLineEdit::event(a0); }
/*@QLineEdit_v_event*/ int b_event(void*a0) { return QLineEdit::event((QEvent*)a0)?1:0; }
/*@QLineEdit_v_contextMenuEvent*/ void contextMenuEvent(QContextMenuEvent *a0) override { if(auto k=h.get(6)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLineEdit::contextMenuEvent(a0); }
/*@QLineEdit_v_contextMenuEvent*/ void b_contextMenuEvent(void*a0) { QLineEdit::contextMenuEvent((QContextMenuEvent*)a0); }
/*@QLineEdit_v_changeEvent*/ void changeEvent(QEvent *a0) override { if(auto k=h.get(30)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLineEdit::changeEvent(a0); }
/*@QLineEdit_v_changeEvent*/ void b_changeEvent(void*a0) { QLineEdit::changeEvent((QEvent*)a0); }
/*@QLineEdit_v_dropEvent*/ void dropEvent(QDropEvent *a0) override { if(auto k=h.get(17)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLineEdit::dropEvent(a0); }
/*@QLineEdit_v_dropEvent*/ void b_dropEvent(void*a0) { QLineEdit::dropEvent((QDropEvent*)a0); }
/*@QLineEdit_v_dragLeaveEvent*/ void dragLeaveEvent(QDragLeaveEvent *a0) override { if(auto k=h.get(16)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLineEdit::dragLeaveEvent(a0); }
/*@QLineEdit_v_dragLeaveEvent*/ void b_dragLeaveEvent(void*a0) { QLineEdit::dragLeaveEvent((QDragLeaveEvent*)a0); }
/*@QLineEdit_v_dragMoveEvent*/ void dragMoveEvent(QDragMoveEvent *a0) override { if(auto k=h.get(15)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLineEdit::dragMoveEvent(a0); }
/*@QLineEdit_v_dragMoveEvent*/ void b_dragMoveEvent(void*a0) { QLineEdit::dragMoveEvent((QDragMoveEvent*)a0); }
/*@QLineEdit_v_dragEnterEvent*/ void dragEnterEvent(QDragEnterEvent *a0) override { if(auto k=h.get(14)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLineEdit::dragEnterEvent(a0); }
/*@QLineEdit_v_dragEnterEvent*/ void b_dragEnterEvent(void*a0) { QLineEdit::dragEnterEvent((QDragEnterEvent*)a0); }
/*@QLineEdit_v_paintEvent*/ void paintEvent(QPaintEvent *a0) override { if(auto k=h.get(8)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLineEdit::paintEvent(a0); }
/*@QLineEdit_v_paintEvent*/ void b_paintEvent(void*a0) { QLineEdit::paintEvent((QPaintEvent*)a0); }
/*@QLineEdit_v_keyPressEvent*/ void keyPressEvent(QKeyEvent *a0) override { if(auto k=h.get(21)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLineEdit::keyPressEvent(a0); }
/*@QLineEdit_v_keyPressEvent*/ void b_keyPressEvent(void*a0) { QLineEdit::keyPressEvent((QKeyEvent*)a0); }
/*@QLineEdit_v_mouseDoubleClickEvent*/ void mouseDoubleClickEvent(QMouseEvent *a0) override { if(auto k=h.get(23)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLineEdit::mouseDoubleClickEvent(a0); }
/*@QLineEdit_v_mouseDoubleClickEvent*/ void b_mouseDoubleClickEvent(void*a0) { QLineEdit::mouseDoubleClickEvent((QMouseEvent*)a0); }
/*@QLineEdit_v_mouseReleaseEvent*/ void mouseReleaseEvent(QMouseEvent *a0) override { if(auto k=h.get(22)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLineEdit::mouseReleaseEvent(a0); }
/*@QLineEdit_v_mouseReleaseEvent*/ void b_mouseReleaseEvent(void*a0) { QLineEdit::mouseReleaseEvent((QMouseEvent*)a0); }
/*@QLineEdit_v_mouseMoveEvent*/ void mouseMoveEvent(QMouseEvent *a0) override { if(auto k=h.get(9)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLineEdit::mouseMoveEvent(a0); }
/*@QLineEdit_v_mouseMoveEvent*/ void b_mouseMoveEvent(void*a0) { QLineEdit::mouseMoveEvent((QMouseEvent*)a0); }
/*@QLineEdit_v_mousePressEvent*/ void mousePressEvent(QMouseEvent *a0) override { if(auto k=h.get(20)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLineEdit::mousePressEvent(a0); }
/*@QLineEdit_v_mousePressEvent*/ void b_mousePressEvent(void*a0) { QLineEdit::mousePressEvent((QMouseEvent*)a0); }
/*@QLineEdit_v_minimumSizeHint*/ QSize minimumSizeHint() const override { if(auto k=h.get(13)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QLineEdit::minimumSizeHint(); }
/*@QLineEdit_v_minimumSizeHint*/ void* b_minimumSizeHint() { return new QSize(QLineEdit::minimumSizeHint()); }
/*@QLineEdit_v_sizeHint*/ QSize sizeHint() const override { if(auto k=h.get(12)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QLineEdit::sizeHint(); }
/*@QLineEdit_v_sizeHint*/ void* b_sizeHint() { return new QSize(QLineEdit::sizeHint()); }
/*@QLineEdit_v_hideEvent*/ void hideEvent(QHideEvent *a0) override { if(auto k=h.get(10)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLineEdit::hideEvent(a0); }
/*@QLineEdit_v_hideEvent*/ void b_hideEvent(void*a0) { QLineEdit::hideEvent((QHideEvent*)a0); }
/*@QLineEdit_v_showEvent*/ void showEvent(QShowEvent *a0) override { if(auto k=h.get(5)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLineEdit::showEvent(a0); }
/*@QLineEdit_v_showEvent*/ void b_showEvent(void*a0) { QLineEdit::showEvent((QShowEvent*)a0); }
/*@QLineEdit_v_closeEvent*/ void closeEvent(QCloseEvent *a0) override { if(auto k=h.get(4)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLineEdit::closeEvent(a0); }
/*@QLineEdit_v_closeEvent*/ void b_closeEvent(void*a0) { QLineEdit::closeEvent((QCloseEvent*)a0); }
/*@QLineEdit_v_resizeEvent*/ void resizeEvent(QResizeEvent *a0) override { if(auto k=h.get(3)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLineEdit::resizeEvent(a0); }
/*@QLineEdit_v_resizeEvent*/ void b_resizeEvent(void*a0) { QLineEdit::resizeEvent((QResizeEvent*)a0); }
/*@QLineEdit_v_moveEvent*/ void moveEvent(QMoveEvent *a0) override { if(auto k=h.get(29)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLineEdit::moveEvent(a0); }
/*@QLineEdit_v_moveEvent*/ void b_moveEvent(void*a0) { QLineEdit::moveEvent((QMoveEvent*)a0); }
/*@QLineEdit_v_leaveEvent*/ void leaveEvent(QEvent *a0) override { if(auto k=h.get(19)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLineEdit::leaveEvent(a0); }
/*@QLineEdit_v_leaveEvent*/ void b_leaveEvent(void*a0) { QLineEdit::leaveEvent((QEvent*)a0); }
/*@QLineEdit_v_enterEvent*/ void enterEvent(QEnterEvent *a0) override { if(auto k=h.get(18)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLineEdit::enterEvent(a0); }
/*@QLineEdit_v_enterEvent*/ void b_enterEvent(void*a0) { QLineEdit::enterEvent((QEnterEvent*)a0); }
/*@QLineEdit_v_wheelEvent*/ void wheelEvent(QWheelEvent *a0) override { if(auto k=h.get(11)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QLineEdit::wheelEvent(a0); }
/*@QLineEdit_v_wheelEvent*/ void b_wheelEvent(void*a0) { QLineEdit::wheelEvent((QWheelEvent*)a0); }
/*@QLineEdit_v_eventFilter*/ bool eventFilter(QObject *a0, QEvent *a1) override { if(auto k=h.get(0)) { unsigned long long a[]={enc(a0), enc(a1)}; auto r=k->call(a,2); (void)r; return r!=0;  } return QLineEdit::eventFilter(a0, a1); }
/*@QLineEdit_v_eventFilter*/ int b_eventFilter(void*a0, void*a1) { return QLineEdit::eventFilter((QObject*)a0, (QEvent*)a1)?1:0; }
};
class L_QListWidget : public QListWidget { public: using QListWidget::QListWidget; Hooks h;
/*@QListWidget_v_dropEvent*/ void dropEvent(QDropEvent *a0) override { if(auto k=h.get(17)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QListWidget::dropEvent(a0); }
/*@QListWidget_v_dropEvent*/ void b_dropEvent(void*a0) { QListWidget::dropEvent((QDropEvent*)a0); }
/*@QListWidget_v_event*/ bool event(QEvent *a0) override { if(auto k=h.get(25)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r; return r!=0;  } return QListWidget::event(a0); }
/*@QListWidget_v_event*/ int b_event(void*a0) { return QListWidget::event((QEvent*)a0)?1:0; }
/*@QListWidget_v_paintEvent*/ void paintEvent(QPaintEvent *a0) override { if(auto k=h.get(8)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QListWidget::paintEvent(a0); }
/*@QListWidget_v_paintEvent*/ void b_paintEvent(void*a0) { QListWidget::paintEvent((QPaintEvent*)a0); }
/*@QListWidget_v_wheelEvent*/ void wheelEvent(QWheelEvent *a0) override { if(auto k=h.get(11)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QListWidget::wheelEvent(a0); }
/*@QListWidget_v_wheelEvent*/ void b_wheelEvent(void*a0) { QListWidget::wheelEvent((QWheelEvent*)a0); }
/*@QListWidget_v_dragLeaveEvent*/ void dragLeaveEvent(QDragLeaveEvent *a0) override { if(auto k=h.get(16)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QListWidget::dragLeaveEvent(a0); }
/*@QListWidget_v_dragLeaveEvent*/ void b_dragLeaveEvent(void*a0) { QListWidget::dragLeaveEvent((QDragLeaveEvent*)a0); }
/*@QListWidget_v_dragMoveEvent*/ void dragMoveEvent(QDragMoveEvent *a0) override { if(auto k=h.get(15)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QListWidget::dragMoveEvent(a0); }
/*@QListWidget_v_dragMoveEvent*/ void b_dragMoveEvent(void*a0) { QListWidget::dragMoveEvent((QDragMoveEvent*)a0); }
/*@QListWidget_v_resizeEvent*/ void resizeEvent(QResizeEvent *a0) override { if(auto k=h.get(3)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QListWidget::resizeEvent(a0); }
/*@QListWidget_v_resizeEvent*/ void b_resizeEvent(void*a0) { QListWidget::resizeEvent((QResizeEvent*)a0); }
/*@QListWidget_v_mouseReleaseEvent*/ void mouseReleaseEvent(QMouseEvent *a0) override { if(auto k=h.get(22)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QListWidget::mouseReleaseEvent(a0); }
/*@QListWidget_v_mouseReleaseEvent*/ void b_mouseReleaseEvent(void*a0) { QListWidget::mouseReleaseEvent((QMouseEvent*)a0); }
/*@QListWidget_v_mouseMoveEvent*/ void mouseMoveEvent(QMouseEvent *a0) override { if(auto k=h.get(9)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QListWidget::mouseMoveEvent(a0); }
/*@QListWidget_v_mouseMoveEvent*/ void b_mouseMoveEvent(void*a0) { QListWidget::mouseMoveEvent((QMouseEvent*)a0); }
/*@QListWidget_v_eventFilter*/ bool eventFilter(QObject *a0, QEvent *a1) override { if(auto k=h.get(0)) { unsigned long long a[]={enc(a0), enc(a1)}; auto r=k->call(a,2); (void)r; return r!=0;  } return QListWidget::eventFilter(a0, a1); }
/*@QListWidget_v_eventFilter*/ int b_eventFilter(void*a0, void*a1) { return QListWidget::eventFilter((QObject*)a0, (QEvent*)a1)?1:0; }
/*@QListWidget_v_keyPressEvent*/ void keyPressEvent(QKeyEvent *a0) override { if(auto k=h.get(21)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QListWidget::keyPressEvent(a0); }
/*@QListWidget_v_keyPressEvent*/ void b_keyPressEvent(void*a0) { QListWidget::keyPressEvent((QKeyEvent*)a0); }
/*@QListWidget_v_dragEnterEvent*/ void dragEnterEvent(QDragEnterEvent *a0) override { if(auto k=h.get(14)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QListWidget::dragEnterEvent(a0); }
/*@QListWidget_v_dragEnterEvent*/ void b_dragEnterEvent(void*a0) { QListWidget::dragEnterEvent((QDragEnterEvent*)a0); }
/*@QListWidget_v_mouseDoubleClickEvent*/ void mouseDoubleClickEvent(QMouseEvent *a0) override { if(auto k=h.get(23)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QListWidget::mouseDoubleClickEvent(a0); }
/*@QListWidget_v_mouseDoubleClickEvent*/ void b_mouseDoubleClickEvent(void*a0) { QListWidget::mouseDoubleClickEvent((QMouseEvent*)a0); }
/*@QListWidget_v_mousePressEvent*/ void mousePressEvent(QMouseEvent *a0) override { if(auto k=h.get(20)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QListWidget::mousePressEvent(a0); }
/*@QListWidget_v_mousePressEvent*/ void b_mousePressEvent(void*a0) { QListWidget::mousePressEvent((QMouseEvent*)a0); }
/*@QListWidget_v_contextMenuEvent*/ void contextMenuEvent(QContextMenuEvent *a0) override { if(auto k=h.get(6)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QListWidget::contextMenuEvent(a0); }
/*@QListWidget_v_contextMenuEvent*/ void b_contextMenuEvent(void*a0) { QListWidget::contextMenuEvent((QContextMenuEvent*)a0); }
/*@QListWidget_v_sizeHint*/ QSize sizeHint() const override { if(auto k=h.get(12)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QListWidget::sizeHint(); }
/*@QListWidget_v_sizeHint*/ void* b_sizeHint() { return new QSize(QListWidget::sizeHint()); }
/*@QListWidget_v_minimumSizeHint*/ QSize minimumSizeHint() const override { if(auto k=h.get(13)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QListWidget::minimumSizeHint(); }
/*@QListWidget_v_minimumSizeHint*/ void* b_minimumSizeHint() { return new QSize(QListWidget::minimumSizeHint()); }
/*@QListWidget_v_changeEvent*/ void changeEvent(QEvent *a0) override { if(auto k=h.get(30)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QListWidget::changeEvent(a0); }
/*@QListWidget_v_changeEvent*/ void b_changeEvent(void*a0) { QListWidget::changeEvent((QEvent*)a0); }
/*@QListWidget_v_hideEvent*/ void hideEvent(QHideEvent *a0) override { if(auto k=h.get(10)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QListWidget::hideEvent(a0); }
/*@QListWidget_v_hideEvent*/ void b_hideEvent(void*a0) { QListWidget::hideEvent((QHideEvent*)a0); }
/*@QListWidget_v_showEvent*/ void showEvent(QShowEvent *a0) override { if(auto k=h.get(5)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QListWidget::showEvent(a0); }
/*@QListWidget_v_showEvent*/ void b_showEvent(void*a0) { QListWidget::showEvent((QShowEvent*)a0); }
/*@QListWidget_v_closeEvent*/ void closeEvent(QCloseEvent *a0) override { if(auto k=h.get(4)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QListWidget::closeEvent(a0); }
/*@QListWidget_v_closeEvent*/ void b_closeEvent(void*a0) { QListWidget::closeEvent((QCloseEvent*)a0); }
/*@QListWidget_v_moveEvent*/ void moveEvent(QMoveEvent *a0) override { if(auto k=h.get(29)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QListWidget::moveEvent(a0); }
/*@QListWidget_v_moveEvent*/ void b_moveEvent(void*a0) { QListWidget::moveEvent((QMoveEvent*)a0); }
/*@QListWidget_v_leaveEvent*/ void leaveEvent(QEvent *a0) override { if(auto k=h.get(19)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QListWidget::leaveEvent(a0); }
/*@QListWidget_v_leaveEvent*/ void b_leaveEvent(void*a0) { QListWidget::leaveEvent((QEvent*)a0); }
/*@QListWidget_v_enterEvent*/ void enterEvent(QEnterEvent *a0) override { if(auto k=h.get(18)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QListWidget::enterEvent(a0); }
/*@QListWidget_v_enterEvent*/ void b_enterEvent(void*a0) { QListWidget::enterEvent((QEnterEvent*)a0); }
};
class L_QMainWindow : public QMainWindow { public: using QMainWindow::QMainWindow; Hooks h;
/*@QMainWindow_v_event*/ bool event(QEvent *a0) override { if(auto k=h.get(25)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r; return r!=0;  } return QMainWindow::event(a0); }
/*@QMainWindow_v_event*/ int b_event(void*a0) { return QMainWindow::event((QEvent*)a0)?1:0; }
/*@QMainWindow_v_contextMenuEvent*/ void contextMenuEvent(QContextMenuEvent *a0) override { if(auto k=h.get(6)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMainWindow::contextMenuEvent(a0); }
/*@QMainWindow_v_contextMenuEvent*/ void b_contextMenuEvent(void*a0) { QMainWindow::contextMenuEvent((QContextMenuEvent*)a0); }
/*@QMainWindow_v_changeEvent*/ void changeEvent(QEvent *a0) override { if(auto k=h.get(30)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMainWindow::changeEvent(a0); }
/*@QMainWindow_v_changeEvent*/ void b_changeEvent(void*a0) { QMainWindow::changeEvent((QEvent*)a0); }
/*@QMainWindow_v_hideEvent*/ void hideEvent(QHideEvent *a0) override { if(auto k=h.get(10)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMainWindow::hideEvent(a0); }
/*@QMainWindow_v_hideEvent*/ void b_hideEvent(void*a0) { QMainWindow::hideEvent((QHideEvent*)a0); }
/*@QMainWindow_v_showEvent*/ void showEvent(QShowEvent *a0) override { if(auto k=h.get(5)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMainWindow::showEvent(a0); }
/*@QMainWindow_v_showEvent*/ void b_showEvent(void*a0) { QMainWindow::showEvent((QShowEvent*)a0); }
/*@QMainWindow_v_dropEvent*/ void dropEvent(QDropEvent *a0) override { if(auto k=h.get(17)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMainWindow::dropEvent(a0); }
/*@QMainWindow_v_dropEvent*/ void b_dropEvent(void*a0) { QMainWindow::dropEvent((QDropEvent*)a0); }
/*@QMainWindow_v_dragLeaveEvent*/ void dragLeaveEvent(QDragLeaveEvent *a0) override { if(auto k=h.get(16)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMainWindow::dragLeaveEvent(a0); }
/*@QMainWindow_v_dragLeaveEvent*/ void b_dragLeaveEvent(void*a0) { QMainWindow::dragLeaveEvent((QDragLeaveEvent*)a0); }
/*@QMainWindow_v_dragMoveEvent*/ void dragMoveEvent(QDragMoveEvent *a0) override { if(auto k=h.get(15)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMainWindow::dragMoveEvent(a0); }
/*@QMainWindow_v_dragMoveEvent*/ void b_dragMoveEvent(void*a0) { QMainWindow::dragMoveEvent((QDragMoveEvent*)a0); }
/*@QMainWindow_v_dragEnterEvent*/ void dragEnterEvent(QDragEnterEvent *a0) override { if(auto k=h.get(14)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMainWindow::dragEnterEvent(a0); }
/*@QMainWindow_v_dragEnterEvent*/ void b_dragEnterEvent(void*a0) { QMainWindow::dragEnterEvent((QDragEnterEvent*)a0); }
/*@QMainWindow_v_closeEvent*/ void closeEvent(QCloseEvent *a0) override { if(auto k=h.get(4)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMainWindow::closeEvent(a0); }
/*@QMainWindow_v_closeEvent*/ void b_closeEvent(void*a0) { QMainWindow::closeEvent((QCloseEvent*)a0); }
/*@QMainWindow_v_resizeEvent*/ void resizeEvent(QResizeEvent *a0) override { if(auto k=h.get(3)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMainWindow::resizeEvent(a0); }
/*@QMainWindow_v_resizeEvent*/ void b_resizeEvent(void*a0) { QMainWindow::resizeEvent((QResizeEvent*)a0); }
/*@QMainWindow_v_moveEvent*/ void moveEvent(QMoveEvent *a0) override { if(auto k=h.get(29)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMainWindow::moveEvent(a0); }
/*@QMainWindow_v_moveEvent*/ void b_moveEvent(void*a0) { QMainWindow::moveEvent((QMoveEvent*)a0); }
/*@QMainWindow_v_paintEvent*/ void paintEvent(QPaintEvent *a0) override { if(auto k=h.get(8)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMainWindow::paintEvent(a0); }
/*@QMainWindow_v_paintEvent*/ void b_paintEvent(void*a0) { QMainWindow::paintEvent((QPaintEvent*)a0); }
/*@QMainWindow_v_leaveEvent*/ void leaveEvent(QEvent *a0) override { if(auto k=h.get(19)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMainWindow::leaveEvent(a0); }
/*@QMainWindow_v_leaveEvent*/ void b_leaveEvent(void*a0) { QMainWindow::leaveEvent((QEvent*)a0); }
/*@QMainWindow_v_enterEvent*/ void enterEvent(QEnterEvent *a0) override { if(auto k=h.get(18)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMainWindow::enterEvent(a0); }
/*@QMainWindow_v_enterEvent*/ void b_enterEvent(void*a0) { QMainWindow::enterEvent((QEnterEvent*)a0); }
/*@QMainWindow_v_keyPressEvent*/ void keyPressEvent(QKeyEvent *a0) override { if(auto k=h.get(21)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMainWindow::keyPressEvent(a0); }
/*@QMainWindow_v_keyPressEvent*/ void b_keyPressEvent(void*a0) { QMainWindow::keyPressEvent((QKeyEvent*)a0); }
/*@QMainWindow_v_wheelEvent*/ void wheelEvent(QWheelEvent *a0) override { if(auto k=h.get(11)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMainWindow::wheelEvent(a0); }
/*@QMainWindow_v_wheelEvent*/ void b_wheelEvent(void*a0) { QMainWindow::wheelEvent((QWheelEvent*)a0); }
/*@QMainWindow_v_mouseMoveEvent*/ void mouseMoveEvent(QMouseEvent *a0) override { if(auto k=h.get(9)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMainWindow::mouseMoveEvent(a0); }
/*@QMainWindow_v_mouseMoveEvent*/ void b_mouseMoveEvent(void*a0) { QMainWindow::mouseMoveEvent((QMouseEvent*)a0); }
/*@QMainWindow_v_mouseDoubleClickEvent*/ void mouseDoubleClickEvent(QMouseEvent *a0) override { if(auto k=h.get(23)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMainWindow::mouseDoubleClickEvent(a0); }
/*@QMainWindow_v_mouseDoubleClickEvent*/ void b_mouseDoubleClickEvent(void*a0) { QMainWindow::mouseDoubleClickEvent((QMouseEvent*)a0); }
/*@QMainWindow_v_mouseReleaseEvent*/ void mouseReleaseEvent(QMouseEvent *a0) override { if(auto k=h.get(22)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMainWindow::mouseReleaseEvent(a0); }
/*@QMainWindow_v_mouseReleaseEvent*/ void b_mouseReleaseEvent(void*a0) { QMainWindow::mouseReleaseEvent((QMouseEvent*)a0); }
/*@QMainWindow_v_mousePressEvent*/ void mousePressEvent(QMouseEvent *a0) override { if(auto k=h.get(20)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMainWindow::mousePressEvent(a0); }
/*@QMainWindow_v_mousePressEvent*/ void b_mousePressEvent(void*a0) { QMainWindow::mousePressEvent((QMouseEvent*)a0); }
/*@QMainWindow_v_minimumSizeHint*/ QSize minimumSizeHint() const override { if(auto k=h.get(13)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QMainWindow::minimumSizeHint(); }
/*@QMainWindow_v_minimumSizeHint*/ void* b_minimumSizeHint() { return new QSize(QMainWindow::minimumSizeHint()); }
/*@QMainWindow_v_sizeHint*/ QSize sizeHint() const override { if(auto k=h.get(12)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QMainWindow::sizeHint(); }
/*@QMainWindow_v_sizeHint*/ void* b_sizeHint() { return new QSize(QMainWindow::sizeHint()); }
/*@QMainWindow_v_eventFilter*/ bool eventFilter(QObject *a0, QEvent *a1) override { if(auto k=h.get(0)) { unsigned long long a[]={enc(a0), enc(a1)}; auto r=k->call(a,2); (void)r; return r!=0;  } return QMainWindow::eventFilter(a0, a1); }
/*@QMainWindow_v_eventFilter*/ int b_eventFilter(void*a0, void*a1) { return QMainWindow::eventFilter((QObject*)a0, (QEvent*)a1)?1:0; }
};
class L_QMenu : public QMenu { public: using QMenu::QMenu; Hooks h;
/*@QMenu_v_event*/ bool event(QEvent *a0) override { if(auto k=h.get(25)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r; return r!=0;  } return QMenu::event(a0); }
/*@QMenu_v_event*/ int b_event(void*a0) { return QMenu::event((QEvent*)a0)?1:0; }
/*@QMenu_v_paintEvent*/ void paintEvent(QPaintEvent *a0) override { if(auto k=h.get(8)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMenu::paintEvent(a0); }
/*@QMenu_v_paintEvent*/ void b_paintEvent(void*a0) { QMenu::paintEvent((QPaintEvent*)a0); }
/*@QMenu_v_hideEvent*/ void hideEvent(QHideEvent *a0) override { if(auto k=h.get(10)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMenu::hideEvent(a0); }
/*@QMenu_v_hideEvent*/ void b_hideEvent(void*a0) { QMenu::hideEvent((QHideEvent*)a0); }
/*@QMenu_v_leaveEvent*/ void leaveEvent(QEvent *a0) override { if(auto k=h.get(19)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMenu::leaveEvent(a0); }
/*@QMenu_v_leaveEvent*/ void b_leaveEvent(void*a0) { QMenu::leaveEvent((QEvent*)a0); }
/*@QMenu_v_enterEvent*/ void enterEvent(QEnterEvent *a0) override { if(auto k=h.get(18)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMenu::enterEvent(a0); }
/*@QMenu_v_enterEvent*/ void b_enterEvent(void*a0) { QMenu::enterEvent((QEnterEvent*)a0); }
/*@QMenu_v_wheelEvent*/ void wheelEvent(QWheelEvent *a0) override { if(auto k=h.get(11)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMenu::wheelEvent(a0); }
/*@QMenu_v_wheelEvent*/ void b_wheelEvent(void*a0) { QMenu::wheelEvent((QWheelEvent*)a0); }
/*@QMenu_v_mouseMoveEvent*/ void mouseMoveEvent(QMouseEvent *a0) override { if(auto k=h.get(9)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMenu::mouseMoveEvent(a0); }
/*@QMenu_v_mouseMoveEvent*/ void b_mouseMoveEvent(void*a0) { QMenu::mouseMoveEvent((QMouseEvent*)a0); }
/*@QMenu_v_mousePressEvent*/ void mousePressEvent(QMouseEvent *a0) override { if(auto k=h.get(20)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMenu::mousePressEvent(a0); }
/*@QMenu_v_mousePressEvent*/ void b_mousePressEvent(void*a0) { QMenu::mousePressEvent((QMouseEvent*)a0); }
/*@QMenu_v_mouseReleaseEvent*/ void mouseReleaseEvent(QMouseEvent *a0) override { if(auto k=h.get(22)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMenu::mouseReleaseEvent(a0); }
/*@QMenu_v_mouseReleaseEvent*/ void b_mouseReleaseEvent(void*a0) { QMenu::mouseReleaseEvent((QMouseEvent*)a0); }
/*@QMenu_v_keyPressEvent*/ void keyPressEvent(QKeyEvent *a0) override { if(auto k=h.get(21)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMenu::keyPressEvent(a0); }
/*@QMenu_v_keyPressEvent*/ void b_keyPressEvent(void*a0) { QMenu::keyPressEvent((QKeyEvent*)a0); }
/*@QMenu_v_changeEvent*/ void changeEvent(QEvent *a0) override { if(auto k=h.get(30)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMenu::changeEvent(a0); }
/*@QMenu_v_changeEvent*/ void b_changeEvent(void*a0) { QMenu::changeEvent((QEvent*)a0); }
/*@QMenu_v_sizeHint*/ QSize sizeHint() const override { if(auto k=h.get(12)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QMenu::sizeHint(); }
/*@QMenu_v_sizeHint*/ void* b_sizeHint() { return new QSize(QMenu::sizeHint()); }
/*@QMenu_v_showEvent*/ void showEvent(QShowEvent *a0) override { if(auto k=h.get(5)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMenu::showEvent(a0); }
/*@QMenu_v_showEvent*/ void b_showEvent(void*a0) { QMenu::showEvent((QShowEvent*)a0); }
/*@QMenu_v_dropEvent*/ void dropEvent(QDropEvent *a0) override { if(auto k=h.get(17)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMenu::dropEvent(a0); }
/*@QMenu_v_dropEvent*/ void b_dropEvent(void*a0) { QMenu::dropEvent((QDropEvent*)a0); }
/*@QMenu_v_dragLeaveEvent*/ void dragLeaveEvent(QDragLeaveEvent *a0) override { if(auto k=h.get(16)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMenu::dragLeaveEvent(a0); }
/*@QMenu_v_dragLeaveEvent*/ void b_dragLeaveEvent(void*a0) { QMenu::dragLeaveEvent((QDragLeaveEvent*)a0); }
/*@QMenu_v_dragMoveEvent*/ void dragMoveEvent(QDragMoveEvent *a0) override { if(auto k=h.get(15)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMenu::dragMoveEvent(a0); }
/*@QMenu_v_dragMoveEvent*/ void b_dragMoveEvent(void*a0) { QMenu::dragMoveEvent((QDragMoveEvent*)a0); }
/*@QMenu_v_dragEnterEvent*/ void dragEnterEvent(QDragEnterEvent *a0) override { if(auto k=h.get(14)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMenu::dragEnterEvent(a0); }
/*@QMenu_v_dragEnterEvent*/ void b_dragEnterEvent(void*a0) { QMenu::dragEnterEvent((QDragEnterEvent*)a0); }
/*@QMenu_v_contextMenuEvent*/ void contextMenuEvent(QContextMenuEvent *a0) override { if(auto k=h.get(6)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMenu::contextMenuEvent(a0); }
/*@QMenu_v_contextMenuEvent*/ void b_contextMenuEvent(void*a0) { QMenu::contextMenuEvent((QContextMenuEvent*)a0); }
/*@QMenu_v_closeEvent*/ void closeEvent(QCloseEvent *a0) override { if(auto k=h.get(4)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMenu::closeEvent(a0); }
/*@QMenu_v_closeEvent*/ void b_closeEvent(void*a0) { QMenu::closeEvent((QCloseEvent*)a0); }
/*@QMenu_v_resizeEvent*/ void resizeEvent(QResizeEvent *a0) override { if(auto k=h.get(3)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMenu::resizeEvent(a0); }
/*@QMenu_v_resizeEvent*/ void b_resizeEvent(void*a0) { QMenu::resizeEvent((QResizeEvent*)a0); }
/*@QMenu_v_moveEvent*/ void moveEvent(QMoveEvent *a0) override { if(auto k=h.get(29)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMenu::moveEvent(a0); }
/*@QMenu_v_moveEvent*/ void b_moveEvent(void*a0) { QMenu::moveEvent((QMoveEvent*)a0); }
/*@QMenu_v_mouseDoubleClickEvent*/ void mouseDoubleClickEvent(QMouseEvent *a0) override { if(auto k=h.get(23)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QMenu::mouseDoubleClickEvent(a0); }
/*@QMenu_v_mouseDoubleClickEvent*/ void b_mouseDoubleClickEvent(void*a0) { QMenu::mouseDoubleClickEvent((QMouseEvent*)a0); }
/*@QMenu_v_minimumSizeHint*/ QSize minimumSizeHint() const override { if(auto k=h.get(13)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QMenu::minimumSizeHint(); }
/*@QMenu_v_minimumSizeHint*/ void* b_minimumSizeHint() { return new QSize(QMenu::minimumSizeHint()); }
/*@QMenu_v_eventFilter*/ bool eventFilter(QObject *a0, QEvent *a1) override { if(auto k=h.get(0)) { unsigned long long a[]={enc(a0), enc(a1)}; auto r=k->call(a,2); (void)r; return r!=0;  } return QMenu::eventFilter(a0, a1); }
/*@QMenu_v_eventFilter*/ int b_eventFilter(void*a0, void*a1) { return QMenu::eventFilter((QObject*)a0, (QEvent*)a1)?1:0; }
};
class L_QPlainTextEdit : public QPlainTextEdit { public: using QPlainTextEdit::QPlainTextEdit; Hooks h;
/*@QPlainTextEdit_v_wheelEvent*/ void wheelEvent(QWheelEvent *a0) override { if(auto k=h.get(11)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPlainTextEdit::wheelEvent(a0); }
/*@QPlainTextEdit_v_wheelEvent*/ void b_wheelEvent(void*a0) { QPlainTextEdit::wheelEvent((QWheelEvent*)a0); }
/*@QPlainTextEdit_v_changeEvent*/ void changeEvent(QEvent *a0) override { if(auto k=h.get(30)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPlainTextEdit::changeEvent(a0); }
/*@QPlainTextEdit_v_changeEvent*/ void b_changeEvent(void*a0) { QPlainTextEdit::changeEvent((QEvent*)a0); }
/*@QPlainTextEdit_v_showEvent*/ void showEvent(QShowEvent *a0) override { if(auto k=h.get(5)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPlainTextEdit::showEvent(a0); }
/*@QPlainTextEdit_v_showEvent*/ void b_showEvent(void*a0) { QPlainTextEdit::showEvent((QShowEvent*)a0); }
/*@QPlainTextEdit_v_dropEvent*/ void dropEvent(QDropEvent *a0) override { if(auto k=h.get(17)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPlainTextEdit::dropEvent(a0); }
/*@QPlainTextEdit_v_dropEvent*/ void b_dropEvent(void*a0) { QPlainTextEdit::dropEvent((QDropEvent*)a0); }
/*@QPlainTextEdit_v_dragMoveEvent*/ void dragMoveEvent(QDragMoveEvent *a0) override { if(auto k=h.get(15)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPlainTextEdit::dragMoveEvent(a0); }
/*@QPlainTextEdit_v_dragMoveEvent*/ void b_dragMoveEvent(void*a0) { QPlainTextEdit::dragMoveEvent((QDragMoveEvent*)a0); }
/*@QPlainTextEdit_v_dragLeaveEvent*/ void dragLeaveEvent(QDragLeaveEvent *a0) override { if(auto k=h.get(16)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPlainTextEdit::dragLeaveEvent(a0); }
/*@QPlainTextEdit_v_dragLeaveEvent*/ void b_dragLeaveEvent(void*a0) { QPlainTextEdit::dragLeaveEvent((QDragLeaveEvent*)a0); }
/*@QPlainTextEdit_v_dragEnterEvent*/ void dragEnterEvent(QDragEnterEvent *a0) override { if(auto k=h.get(14)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPlainTextEdit::dragEnterEvent(a0); }
/*@QPlainTextEdit_v_dragEnterEvent*/ void b_dragEnterEvent(void*a0) { QPlainTextEdit::dragEnterEvent((QDragEnterEvent*)a0); }
/*@QPlainTextEdit_v_contextMenuEvent*/ void contextMenuEvent(QContextMenuEvent *a0) override { if(auto k=h.get(6)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPlainTextEdit::contextMenuEvent(a0); }
/*@QPlainTextEdit_v_contextMenuEvent*/ void b_contextMenuEvent(void*a0) { QPlainTextEdit::contextMenuEvent((QContextMenuEvent*)a0); }
/*@QPlainTextEdit_v_mouseDoubleClickEvent*/ void mouseDoubleClickEvent(QMouseEvent *a0) override { if(auto k=h.get(23)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPlainTextEdit::mouseDoubleClickEvent(a0); }
/*@QPlainTextEdit_v_mouseDoubleClickEvent*/ void b_mouseDoubleClickEvent(void*a0) { QPlainTextEdit::mouseDoubleClickEvent((QMouseEvent*)a0); }
/*@QPlainTextEdit_v_mouseReleaseEvent*/ void mouseReleaseEvent(QMouseEvent *a0) override { if(auto k=h.get(22)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPlainTextEdit::mouseReleaseEvent(a0); }
/*@QPlainTextEdit_v_mouseReleaseEvent*/ void b_mouseReleaseEvent(void*a0) { QPlainTextEdit::mouseReleaseEvent((QMouseEvent*)a0); }
/*@QPlainTextEdit_v_mouseMoveEvent*/ void mouseMoveEvent(QMouseEvent *a0) override { if(auto k=h.get(9)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPlainTextEdit::mouseMoveEvent(a0); }
/*@QPlainTextEdit_v_mouseMoveEvent*/ void b_mouseMoveEvent(void*a0) { QPlainTextEdit::mouseMoveEvent((QMouseEvent*)a0); }
/*@QPlainTextEdit_v_mousePressEvent*/ void mousePressEvent(QMouseEvent *a0) override { if(auto k=h.get(20)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPlainTextEdit::mousePressEvent(a0); }
/*@QPlainTextEdit_v_mousePressEvent*/ void b_mousePressEvent(void*a0) { QPlainTextEdit::mousePressEvent((QMouseEvent*)a0); }
/*@QPlainTextEdit_v_paintEvent*/ void paintEvent(QPaintEvent *a0) override { if(auto k=h.get(8)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPlainTextEdit::paintEvent(a0); }
/*@QPlainTextEdit_v_paintEvent*/ void b_paintEvent(void*a0) { QPlainTextEdit::paintEvent((QPaintEvent*)a0); }
/*@QPlainTextEdit_v_resizeEvent*/ void resizeEvent(QResizeEvent *a0) override { if(auto k=h.get(3)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPlainTextEdit::resizeEvent(a0); }
/*@QPlainTextEdit_v_resizeEvent*/ void b_resizeEvent(void*a0) { QPlainTextEdit::resizeEvent((QResizeEvent*)a0); }
/*@QPlainTextEdit_v_keyPressEvent*/ void keyPressEvent(QKeyEvent *a0) override { if(auto k=h.get(21)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPlainTextEdit::keyPressEvent(a0); }
/*@QPlainTextEdit_v_keyPressEvent*/ void b_keyPressEvent(void*a0) { QPlainTextEdit::keyPressEvent((QKeyEvent*)a0); }
/*@QPlainTextEdit_v_event*/ bool event(QEvent *a0) override { if(auto k=h.get(25)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r; return r!=0;  } return QPlainTextEdit::event(a0); }
/*@QPlainTextEdit_v_event*/ int b_event(void*a0) { return QPlainTextEdit::event((QEvent*)a0)?1:0; }
/*@QPlainTextEdit_v_eventFilter*/ bool eventFilter(QObject *a0, QEvent *a1) override { if(auto k=h.get(0)) { unsigned long long a[]={enc(a0), enc(a1)}; auto r=k->call(a,2); (void)r; return r!=0;  } return QPlainTextEdit::eventFilter(a0, a1); }
/*@QPlainTextEdit_v_eventFilter*/ int b_eventFilter(void*a0, void*a1) { return QPlainTextEdit::eventFilter((QObject*)a0, (QEvent*)a1)?1:0; }
/*@QPlainTextEdit_v_sizeHint*/ QSize sizeHint() const override { if(auto k=h.get(12)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QPlainTextEdit::sizeHint(); }
/*@QPlainTextEdit_v_sizeHint*/ void* b_sizeHint() { return new QSize(QPlainTextEdit::sizeHint()); }
/*@QPlainTextEdit_v_minimumSizeHint*/ QSize minimumSizeHint() const override { if(auto k=h.get(13)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QPlainTextEdit::minimumSizeHint(); }
/*@QPlainTextEdit_v_minimumSizeHint*/ void* b_minimumSizeHint() { return new QSize(QPlainTextEdit::minimumSizeHint()); }
/*@QPlainTextEdit_v_hideEvent*/ void hideEvent(QHideEvent *a0) override { if(auto k=h.get(10)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPlainTextEdit::hideEvent(a0); }
/*@QPlainTextEdit_v_hideEvent*/ void b_hideEvent(void*a0) { QPlainTextEdit::hideEvent((QHideEvent*)a0); }
/*@QPlainTextEdit_v_closeEvent*/ void closeEvent(QCloseEvent *a0) override { if(auto k=h.get(4)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPlainTextEdit::closeEvent(a0); }
/*@QPlainTextEdit_v_closeEvent*/ void b_closeEvent(void*a0) { QPlainTextEdit::closeEvent((QCloseEvent*)a0); }
/*@QPlainTextEdit_v_moveEvent*/ void moveEvent(QMoveEvent *a0) override { if(auto k=h.get(29)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPlainTextEdit::moveEvent(a0); }
/*@QPlainTextEdit_v_moveEvent*/ void b_moveEvent(void*a0) { QPlainTextEdit::moveEvent((QMoveEvent*)a0); }
/*@QPlainTextEdit_v_leaveEvent*/ void leaveEvent(QEvent *a0) override { if(auto k=h.get(19)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPlainTextEdit::leaveEvent(a0); }
/*@QPlainTextEdit_v_leaveEvent*/ void b_leaveEvent(void*a0) { QPlainTextEdit::leaveEvent((QEvent*)a0); }
/*@QPlainTextEdit_v_enterEvent*/ void enterEvent(QEnterEvent *a0) override { if(auto k=h.get(18)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QPlainTextEdit::enterEvent(a0); }
/*@QPlainTextEdit_v_enterEvent*/ void b_enterEvent(void*a0) { QPlainTextEdit::enterEvent((QEnterEvent*)a0); }
};
class L_QScrollArea : public QScrollArea { public: using QScrollArea::QScrollArea; Hooks h;
/*@QScrollArea_v_resizeEvent*/ void resizeEvent(QResizeEvent *a0) override { if(auto k=h.get(3)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QScrollArea::resizeEvent(a0); }
/*@QScrollArea_v_resizeEvent*/ void b_resizeEvent(void*a0) { QScrollArea::resizeEvent((QResizeEvent*)a0); }
/*@QScrollArea_v_eventFilter*/ bool eventFilter(QObject *a0, QEvent *a1) override { if(auto k=h.get(0)) { unsigned long long a[]={enc(a0), enc(a1)}; auto r=k->call(a,2); (void)r; return r!=0;  } return QScrollArea::eventFilter(a0, a1); }
/*@QScrollArea_v_eventFilter*/ int b_eventFilter(void*a0, void*a1) { return QScrollArea::eventFilter((QObject*)a0, (QEvent*)a1)?1:0; }
/*@QScrollArea_v_event*/ bool event(QEvent *a0) override { if(auto k=h.get(25)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r; return r!=0;  } return QScrollArea::event(a0); }
/*@QScrollArea_v_event*/ int b_event(void*a0) { return QScrollArea::event((QEvent*)a0)?1:0; }
/*@QScrollArea_v_sizeHint*/ QSize sizeHint() const override { if(auto k=h.get(12)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QScrollArea::sizeHint(); }
/*@QScrollArea_v_sizeHint*/ void* b_sizeHint() { return new QSize(QScrollArea::sizeHint()); }
/*@QScrollArea_v_keyPressEvent*/ void keyPressEvent(QKeyEvent *a0) override { if(auto k=h.get(21)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QScrollArea::keyPressEvent(a0); }
/*@QScrollArea_v_keyPressEvent*/ void b_keyPressEvent(void*a0) { QScrollArea::keyPressEvent((QKeyEvent*)a0); }
/*@QScrollArea_v_dropEvent*/ void dropEvent(QDropEvent *a0) override { if(auto k=h.get(17)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QScrollArea::dropEvent(a0); }
/*@QScrollArea_v_dropEvent*/ void b_dropEvent(void*a0) { QScrollArea::dropEvent((QDropEvent*)a0); }
/*@QScrollArea_v_dragLeaveEvent*/ void dragLeaveEvent(QDragLeaveEvent *a0) override { if(auto k=h.get(16)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QScrollArea::dragLeaveEvent(a0); }
/*@QScrollArea_v_dragLeaveEvent*/ void b_dragLeaveEvent(void*a0) { QScrollArea::dragLeaveEvent((QDragLeaveEvent*)a0); }
/*@QScrollArea_v_dragMoveEvent*/ void dragMoveEvent(QDragMoveEvent *a0) override { if(auto k=h.get(15)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QScrollArea::dragMoveEvent(a0); }
/*@QScrollArea_v_dragMoveEvent*/ void b_dragMoveEvent(void*a0) { QScrollArea::dragMoveEvent((QDragMoveEvent*)a0); }
/*@QScrollArea_v_dragEnterEvent*/ void dragEnterEvent(QDragEnterEvent *a0) override { if(auto k=h.get(14)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QScrollArea::dragEnterEvent(a0); }
/*@QScrollArea_v_dragEnterEvent*/ void b_dragEnterEvent(void*a0) { QScrollArea::dragEnterEvent((QDragEnterEvent*)a0); }
/*@QScrollArea_v_contextMenuEvent*/ void contextMenuEvent(QContextMenuEvent *a0) override { if(auto k=h.get(6)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QScrollArea::contextMenuEvent(a0); }
/*@QScrollArea_v_contextMenuEvent*/ void b_contextMenuEvent(void*a0) { QScrollArea::contextMenuEvent((QContextMenuEvent*)a0); }
/*@QScrollArea_v_wheelEvent*/ void wheelEvent(QWheelEvent *a0) override { if(auto k=h.get(11)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QScrollArea::wheelEvent(a0); }
/*@QScrollArea_v_wheelEvent*/ void b_wheelEvent(void*a0) { QScrollArea::wheelEvent((QWheelEvent*)a0); }
/*@QScrollArea_v_mouseMoveEvent*/ void mouseMoveEvent(QMouseEvent *a0) override { if(auto k=h.get(9)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QScrollArea::mouseMoveEvent(a0); }
/*@QScrollArea_v_mouseMoveEvent*/ void b_mouseMoveEvent(void*a0) { QScrollArea::mouseMoveEvent((QMouseEvent*)a0); }
/*@QScrollArea_v_mouseDoubleClickEvent*/ void mouseDoubleClickEvent(QMouseEvent *a0) override { if(auto k=h.get(23)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QScrollArea::mouseDoubleClickEvent(a0); }
/*@QScrollArea_v_mouseDoubleClickEvent*/ void b_mouseDoubleClickEvent(void*a0) { QScrollArea::mouseDoubleClickEvent((QMouseEvent*)a0); }
/*@QScrollArea_v_mouseReleaseEvent*/ void mouseReleaseEvent(QMouseEvent *a0) override { if(auto k=h.get(22)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QScrollArea::mouseReleaseEvent(a0); }
/*@QScrollArea_v_mouseReleaseEvent*/ void b_mouseReleaseEvent(void*a0) { QScrollArea::mouseReleaseEvent((QMouseEvent*)a0); }
/*@QScrollArea_v_mousePressEvent*/ void mousePressEvent(QMouseEvent *a0) override { if(auto k=h.get(20)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QScrollArea::mousePressEvent(a0); }
/*@QScrollArea_v_mousePressEvent*/ void b_mousePressEvent(void*a0) { QScrollArea::mousePressEvent((QMouseEvent*)a0); }
/*@QScrollArea_v_paintEvent*/ void paintEvent(QPaintEvent *a0) override { if(auto k=h.get(8)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QScrollArea::paintEvent(a0); }
/*@QScrollArea_v_paintEvent*/ void b_paintEvent(void*a0) { QScrollArea::paintEvent((QPaintEvent*)a0); }
/*@QScrollArea_v_minimumSizeHint*/ QSize minimumSizeHint() const override { if(auto k=h.get(13)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QScrollArea::minimumSizeHint(); }
/*@QScrollArea_v_minimumSizeHint*/ void* b_minimumSizeHint() { return new QSize(QScrollArea::minimumSizeHint()); }
/*@QScrollArea_v_changeEvent*/ void changeEvent(QEvent *a0) override { if(auto k=h.get(30)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QScrollArea::changeEvent(a0); }
/*@QScrollArea_v_changeEvent*/ void b_changeEvent(void*a0) { QScrollArea::changeEvent((QEvent*)a0); }
/*@QScrollArea_v_hideEvent*/ void hideEvent(QHideEvent *a0) override { if(auto k=h.get(10)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QScrollArea::hideEvent(a0); }
/*@QScrollArea_v_hideEvent*/ void b_hideEvent(void*a0) { QScrollArea::hideEvent((QHideEvent*)a0); }
/*@QScrollArea_v_showEvent*/ void showEvent(QShowEvent *a0) override { if(auto k=h.get(5)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QScrollArea::showEvent(a0); }
/*@QScrollArea_v_showEvent*/ void b_showEvent(void*a0) { QScrollArea::showEvent((QShowEvent*)a0); }
/*@QScrollArea_v_closeEvent*/ void closeEvent(QCloseEvent *a0) override { if(auto k=h.get(4)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QScrollArea::closeEvent(a0); }
/*@QScrollArea_v_closeEvent*/ void b_closeEvent(void*a0) { QScrollArea::closeEvent((QCloseEvent*)a0); }
/*@QScrollArea_v_moveEvent*/ void moveEvent(QMoveEvent *a0) override { if(auto k=h.get(29)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QScrollArea::moveEvent(a0); }
/*@QScrollArea_v_moveEvent*/ void b_moveEvent(void*a0) { QScrollArea::moveEvent((QMoveEvent*)a0); }
/*@QScrollArea_v_leaveEvent*/ void leaveEvent(QEvent *a0) override { if(auto k=h.get(19)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QScrollArea::leaveEvent(a0); }
/*@QScrollArea_v_leaveEvent*/ void b_leaveEvent(void*a0) { QScrollArea::leaveEvent((QEvent*)a0); }
/*@QScrollArea_v_enterEvent*/ void enterEvent(QEnterEvent *a0) override { if(auto k=h.get(18)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QScrollArea::enterEvent(a0); }
/*@QScrollArea_v_enterEvent*/ void b_enterEvent(void*a0) { QScrollArea::enterEvent((QEnterEvent*)a0); }
};
class L_QSplitter : public QSplitter { public: using QSplitter::QSplitter; Hooks h;
/*@QSplitter_v_changeEvent*/ void changeEvent(QEvent *a0) override { if(auto k=h.get(30)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitter::changeEvent(a0); }
/*@QSplitter_v_changeEvent*/ void b_changeEvent(void*a0) { QSplitter::changeEvent((QEvent*)a0); }
/*@QSplitter_v_resizeEvent*/ void resizeEvent(QResizeEvent *a0) override { if(auto k=h.get(3)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitter::resizeEvent(a0); }
/*@QSplitter_v_resizeEvent*/ void b_resizeEvent(void*a0) { QSplitter::resizeEvent((QResizeEvent*)a0); }
/*@QSplitter_v_event*/ bool event(QEvent *a0) override { if(auto k=h.get(25)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r; return r!=0;  } return QSplitter::event(a0); }
/*@QSplitter_v_event*/ int b_event(void*a0) { return QSplitter::event((QEvent*)a0)?1:0; }
/*@QSplitter_v_createHandle*/ QSplitterHandle* createHandle() override { if(auto k=h.get(24)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; return (QSplitterHandle*)r;  } return QSplitter::createHandle(); }
/*@QSplitter_v_createHandle*/ void* b_createHandle() { return reg((QObject*)(QSplitter::createHandle())); }
/*@QSplitter_v_minimumSizeHint*/ QSize minimumSizeHint() const override { if(auto k=h.get(13)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QSplitter::minimumSizeHint(); }
/*@QSplitter_v_minimumSizeHint*/ void* b_minimumSizeHint() { return new QSize(QSplitter::minimumSizeHint()); }
/*@QSplitter_v_sizeHint*/ QSize sizeHint() const override { if(auto k=h.get(12)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QSplitter::sizeHint(); }
/*@QSplitter_v_sizeHint*/ void* b_sizeHint() { return new QSize(QSplitter::sizeHint()); }
/*@QSplitter_v_paintEvent*/ void paintEvent(QPaintEvent *a0) override { if(auto k=h.get(8)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitter::paintEvent(a0); }
/*@QSplitter_v_paintEvent*/ void b_paintEvent(void*a0) { QSplitter::paintEvent((QPaintEvent*)a0); }
/*@QSplitter_v_hideEvent*/ void hideEvent(QHideEvent *a0) override { if(auto k=h.get(10)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitter::hideEvent(a0); }
/*@QSplitter_v_hideEvent*/ void b_hideEvent(void*a0) { QSplitter::hideEvent((QHideEvent*)a0); }
/*@QSplitter_v_showEvent*/ void showEvent(QShowEvent *a0) override { if(auto k=h.get(5)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitter::showEvent(a0); }
/*@QSplitter_v_showEvent*/ void b_showEvent(void*a0) { QSplitter::showEvent((QShowEvent*)a0); }
/*@QSplitter_v_dropEvent*/ void dropEvent(QDropEvent *a0) override { if(auto k=h.get(17)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitter::dropEvent(a0); }
/*@QSplitter_v_dropEvent*/ void b_dropEvent(void*a0) { QSplitter::dropEvent((QDropEvent*)a0); }
/*@QSplitter_v_dragLeaveEvent*/ void dragLeaveEvent(QDragLeaveEvent *a0) override { if(auto k=h.get(16)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitter::dragLeaveEvent(a0); }
/*@QSplitter_v_dragLeaveEvent*/ void b_dragLeaveEvent(void*a0) { QSplitter::dragLeaveEvent((QDragLeaveEvent*)a0); }
/*@QSplitter_v_dragMoveEvent*/ void dragMoveEvent(QDragMoveEvent *a0) override { if(auto k=h.get(15)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitter::dragMoveEvent(a0); }
/*@QSplitter_v_dragMoveEvent*/ void b_dragMoveEvent(void*a0) { QSplitter::dragMoveEvent((QDragMoveEvent*)a0); }
/*@QSplitter_v_dragEnterEvent*/ void dragEnterEvent(QDragEnterEvent *a0) override { if(auto k=h.get(14)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitter::dragEnterEvent(a0); }
/*@QSplitter_v_dragEnterEvent*/ void b_dragEnterEvent(void*a0) { QSplitter::dragEnterEvent((QDragEnterEvent*)a0); }
/*@QSplitter_v_contextMenuEvent*/ void contextMenuEvent(QContextMenuEvent *a0) override { if(auto k=h.get(6)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitter::contextMenuEvent(a0); }
/*@QSplitter_v_contextMenuEvent*/ void b_contextMenuEvent(void*a0) { QSplitter::contextMenuEvent((QContextMenuEvent*)a0); }
/*@QSplitter_v_closeEvent*/ void closeEvent(QCloseEvent *a0) override { if(auto k=h.get(4)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitter::closeEvent(a0); }
/*@QSplitter_v_closeEvent*/ void b_closeEvent(void*a0) { QSplitter::closeEvent((QCloseEvent*)a0); }
/*@QSplitter_v_moveEvent*/ void moveEvent(QMoveEvent *a0) override { if(auto k=h.get(29)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitter::moveEvent(a0); }
/*@QSplitter_v_moveEvent*/ void b_moveEvent(void*a0) { QSplitter::moveEvent((QMoveEvent*)a0); }
/*@QSplitter_v_leaveEvent*/ void leaveEvent(QEvent *a0) override { if(auto k=h.get(19)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitter::leaveEvent(a0); }
/*@QSplitter_v_leaveEvent*/ void b_leaveEvent(void*a0) { QSplitter::leaveEvent((QEvent*)a0); }
/*@QSplitter_v_enterEvent*/ void enterEvent(QEnterEvent *a0) override { if(auto k=h.get(18)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitter::enterEvent(a0); }
/*@QSplitter_v_enterEvent*/ void b_enterEvent(void*a0) { QSplitter::enterEvent((QEnterEvent*)a0); }
/*@QSplitter_v_keyPressEvent*/ void keyPressEvent(QKeyEvent *a0) override { if(auto k=h.get(21)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitter::keyPressEvent(a0); }
/*@QSplitter_v_keyPressEvent*/ void b_keyPressEvent(void*a0) { QSplitter::keyPressEvent((QKeyEvent*)a0); }
/*@QSplitter_v_wheelEvent*/ void wheelEvent(QWheelEvent *a0) override { if(auto k=h.get(11)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitter::wheelEvent(a0); }
/*@QSplitter_v_wheelEvent*/ void b_wheelEvent(void*a0) { QSplitter::wheelEvent((QWheelEvent*)a0); }
/*@QSplitter_v_mouseMoveEvent*/ void mouseMoveEvent(QMouseEvent *a0) override { if(auto k=h.get(9)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitter::mouseMoveEvent(a0); }
/*@QSplitter_v_mouseMoveEvent*/ void b_mouseMoveEvent(void*a0) { QSplitter::mouseMoveEvent((QMouseEvent*)a0); }
/*@QSplitter_v_mouseDoubleClickEvent*/ void mouseDoubleClickEvent(QMouseEvent *a0) override { if(auto k=h.get(23)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitter::mouseDoubleClickEvent(a0); }
/*@QSplitter_v_mouseDoubleClickEvent*/ void b_mouseDoubleClickEvent(void*a0) { QSplitter::mouseDoubleClickEvent((QMouseEvent*)a0); }
/*@QSplitter_v_mouseReleaseEvent*/ void mouseReleaseEvent(QMouseEvent *a0) override { if(auto k=h.get(22)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitter::mouseReleaseEvent(a0); }
/*@QSplitter_v_mouseReleaseEvent*/ void b_mouseReleaseEvent(void*a0) { QSplitter::mouseReleaseEvent((QMouseEvent*)a0); }
/*@QSplitter_v_mousePressEvent*/ void mousePressEvent(QMouseEvent *a0) override { if(auto k=h.get(20)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitter::mousePressEvent(a0); }
/*@QSplitter_v_mousePressEvent*/ void b_mousePressEvent(void*a0) { QSplitter::mousePressEvent((QMouseEvent*)a0); }
/*@QSplitter_v_eventFilter*/ bool eventFilter(QObject *a0, QEvent *a1) override { if(auto k=h.get(0)) { unsigned long long a[]={enc(a0), enc(a1)}; auto r=k->call(a,2); (void)r; return r!=0;  } return QSplitter::eventFilter(a0, a1); }
/*@QSplitter_v_eventFilter*/ int b_eventFilter(void*a0, void*a1) { return QSplitter::eventFilter((QObject*)a0, (QEvent*)a1)?1:0; }
};
class L_QSplitterHandle : public QSplitterHandle { public: using QSplitterHandle::QSplitterHandle; Hooks h;
/*@QSplitterHandle_v_resizeEvent*/ void resizeEvent(QResizeEvent *a0) override { if(auto k=h.get(3)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitterHandle::resizeEvent(a0); }
/*@QSplitterHandle_v_resizeEvent*/ void b_resizeEvent(void*a0) { QSplitterHandle::resizeEvent((QResizeEvent*)a0); }
/*@QSplitterHandle_v_event*/ bool event(QEvent *a0) override { if(auto k=h.get(25)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r; return r!=0;  } return QSplitterHandle::event(a0); }
/*@QSplitterHandle_v_event*/ int b_event(void*a0) { return QSplitterHandle::event((QEvent*)a0)?1:0; }
/*@QSplitterHandle_v_mouseReleaseEvent*/ void mouseReleaseEvent(QMouseEvent *a0) override { if(auto k=h.get(22)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitterHandle::mouseReleaseEvent(a0); }
/*@QSplitterHandle_v_mouseReleaseEvent*/ void b_mouseReleaseEvent(void*a0) { QSplitterHandle::mouseReleaseEvent((QMouseEvent*)a0); }
/*@QSplitterHandle_v_mousePressEvent*/ void mousePressEvent(QMouseEvent *a0) override { if(auto k=h.get(20)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitterHandle::mousePressEvent(a0); }
/*@QSplitterHandle_v_mousePressEvent*/ void b_mousePressEvent(void*a0) { QSplitterHandle::mousePressEvent((QMouseEvent*)a0); }
/*@QSplitterHandle_v_mouseMoveEvent*/ void mouseMoveEvent(QMouseEvent *a0) override { if(auto k=h.get(9)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitterHandle::mouseMoveEvent(a0); }
/*@QSplitterHandle_v_mouseMoveEvent*/ void b_mouseMoveEvent(void*a0) { QSplitterHandle::mouseMoveEvent((QMouseEvent*)a0); }
/*@QSplitterHandle_v_paintEvent*/ void paintEvent(QPaintEvent *a0) override { if(auto k=h.get(8)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitterHandle::paintEvent(a0); }
/*@QSplitterHandle_v_paintEvent*/ void b_paintEvent(void*a0) { QSplitterHandle::paintEvent((QPaintEvent*)a0); }
/*@QSplitterHandle_v_sizeHint*/ QSize sizeHint() const override { if(auto k=h.get(12)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QSplitterHandle::sizeHint(); }
/*@QSplitterHandle_v_sizeHint*/ void* b_sizeHint() { return new QSize(QSplitterHandle::sizeHint()); }
/*@QSplitterHandle_v_changeEvent*/ void changeEvent(QEvent *a0) override { if(auto k=h.get(30)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitterHandle::changeEvent(a0); }
/*@QSplitterHandle_v_changeEvent*/ void b_changeEvent(void*a0) { QSplitterHandle::changeEvent((QEvent*)a0); }
/*@QSplitterHandle_v_hideEvent*/ void hideEvent(QHideEvent *a0) override { if(auto k=h.get(10)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitterHandle::hideEvent(a0); }
/*@QSplitterHandle_v_hideEvent*/ void b_hideEvent(void*a0) { QSplitterHandle::hideEvent((QHideEvent*)a0); }
/*@QSplitterHandle_v_showEvent*/ void showEvent(QShowEvent *a0) override { if(auto k=h.get(5)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitterHandle::showEvent(a0); }
/*@QSplitterHandle_v_showEvent*/ void b_showEvent(void*a0) { QSplitterHandle::showEvent((QShowEvent*)a0); }
/*@QSplitterHandle_v_dropEvent*/ void dropEvent(QDropEvent *a0) override { if(auto k=h.get(17)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitterHandle::dropEvent(a0); }
/*@QSplitterHandle_v_dropEvent*/ void b_dropEvent(void*a0) { QSplitterHandle::dropEvent((QDropEvent*)a0); }
/*@QSplitterHandle_v_dragLeaveEvent*/ void dragLeaveEvent(QDragLeaveEvent *a0) override { if(auto k=h.get(16)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitterHandle::dragLeaveEvent(a0); }
/*@QSplitterHandle_v_dragLeaveEvent*/ void b_dragLeaveEvent(void*a0) { QSplitterHandle::dragLeaveEvent((QDragLeaveEvent*)a0); }
/*@QSplitterHandle_v_dragMoveEvent*/ void dragMoveEvent(QDragMoveEvent *a0) override { if(auto k=h.get(15)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitterHandle::dragMoveEvent(a0); }
/*@QSplitterHandle_v_dragMoveEvent*/ void b_dragMoveEvent(void*a0) { QSplitterHandle::dragMoveEvent((QDragMoveEvent*)a0); }
/*@QSplitterHandle_v_dragEnterEvent*/ void dragEnterEvent(QDragEnterEvent *a0) override { if(auto k=h.get(14)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitterHandle::dragEnterEvent(a0); }
/*@QSplitterHandle_v_dragEnterEvent*/ void b_dragEnterEvent(void*a0) { QSplitterHandle::dragEnterEvent((QDragEnterEvent*)a0); }
/*@QSplitterHandle_v_contextMenuEvent*/ void contextMenuEvent(QContextMenuEvent *a0) override { if(auto k=h.get(6)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitterHandle::contextMenuEvent(a0); }
/*@QSplitterHandle_v_contextMenuEvent*/ void b_contextMenuEvent(void*a0) { QSplitterHandle::contextMenuEvent((QContextMenuEvent*)a0); }
/*@QSplitterHandle_v_closeEvent*/ void closeEvent(QCloseEvent *a0) override { if(auto k=h.get(4)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitterHandle::closeEvent(a0); }
/*@QSplitterHandle_v_closeEvent*/ void b_closeEvent(void*a0) { QSplitterHandle::closeEvent((QCloseEvent*)a0); }
/*@QSplitterHandle_v_moveEvent*/ void moveEvent(QMoveEvent *a0) override { if(auto k=h.get(29)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitterHandle::moveEvent(a0); }
/*@QSplitterHandle_v_moveEvent*/ void b_moveEvent(void*a0) { QSplitterHandle::moveEvent((QMoveEvent*)a0); }
/*@QSplitterHandle_v_leaveEvent*/ void leaveEvent(QEvent *a0) override { if(auto k=h.get(19)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitterHandle::leaveEvent(a0); }
/*@QSplitterHandle_v_leaveEvent*/ void b_leaveEvent(void*a0) { QSplitterHandle::leaveEvent((QEvent*)a0); }
/*@QSplitterHandle_v_enterEvent*/ void enterEvent(QEnterEvent *a0) override { if(auto k=h.get(18)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitterHandle::enterEvent(a0); }
/*@QSplitterHandle_v_enterEvent*/ void b_enterEvent(void*a0) { QSplitterHandle::enterEvent((QEnterEvent*)a0); }
/*@QSplitterHandle_v_keyPressEvent*/ void keyPressEvent(QKeyEvent *a0) override { if(auto k=h.get(21)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitterHandle::keyPressEvent(a0); }
/*@QSplitterHandle_v_keyPressEvent*/ void b_keyPressEvent(void*a0) { QSplitterHandle::keyPressEvent((QKeyEvent*)a0); }
/*@QSplitterHandle_v_wheelEvent*/ void wheelEvent(QWheelEvent *a0) override { if(auto k=h.get(11)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitterHandle::wheelEvent(a0); }
/*@QSplitterHandle_v_wheelEvent*/ void b_wheelEvent(void*a0) { QSplitterHandle::wheelEvent((QWheelEvent*)a0); }
/*@QSplitterHandle_v_mouseDoubleClickEvent*/ void mouseDoubleClickEvent(QMouseEvent *a0) override { if(auto k=h.get(23)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QSplitterHandle::mouseDoubleClickEvent(a0); }
/*@QSplitterHandle_v_mouseDoubleClickEvent*/ void b_mouseDoubleClickEvent(void*a0) { QSplitterHandle::mouseDoubleClickEvent((QMouseEvent*)a0); }
/*@QSplitterHandle_v_minimumSizeHint*/ QSize minimumSizeHint() const override { if(auto k=h.get(13)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QSplitterHandle::minimumSizeHint(); }
/*@QSplitterHandle_v_minimumSizeHint*/ void* b_minimumSizeHint() { return new QSize(QSplitterHandle::minimumSizeHint()); }
/*@QSplitterHandle_v_eventFilter*/ bool eventFilter(QObject *a0, QEvent *a1) override { if(auto k=h.get(0)) { unsigned long long a[]={enc(a0), enc(a1)}; auto r=k->call(a,2); (void)r; return r!=0;  } return QSplitterHandle::eventFilter(a0, a1); }
/*@QSplitterHandle_v_eventFilter*/ int b_eventFilter(void*a0, void*a1) { return QSplitterHandle::eventFilter((QObject*)a0, (QEvent*)a1)?1:0; }
};
class L_QStackedWidget : public QStackedWidget { public: using QStackedWidget::QStackedWidget; Hooks h;
/*@QStackedWidget_v_event*/ bool event(QEvent *a0) override { if(auto k=h.get(25)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r; return r!=0;  } return QStackedWidget::event(a0); }
/*@QStackedWidget_v_event*/ int b_event(void*a0) { return QStackedWidget::event((QEvent*)a0)?1:0; }
/*@QStackedWidget_v_changeEvent*/ void changeEvent(QEvent *a0) override { if(auto k=h.get(30)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QStackedWidget::changeEvent(a0); }
/*@QStackedWidget_v_changeEvent*/ void b_changeEvent(void*a0) { QStackedWidget::changeEvent((QEvent*)a0); }
/*@QStackedWidget_v_paintEvent*/ void paintEvent(QPaintEvent *a0) override { if(auto k=h.get(8)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QStackedWidget::paintEvent(a0); }
/*@QStackedWidget_v_paintEvent*/ void b_paintEvent(void*a0) { QStackedWidget::paintEvent((QPaintEvent*)a0); }
/*@QStackedWidget_v_sizeHint*/ QSize sizeHint() const override { if(auto k=h.get(12)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QStackedWidget::sizeHint(); }
/*@QStackedWidget_v_sizeHint*/ void* b_sizeHint() { return new QSize(QStackedWidget::sizeHint()); }
/*@QStackedWidget_v_hideEvent*/ void hideEvent(QHideEvent *a0) override { if(auto k=h.get(10)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QStackedWidget::hideEvent(a0); }
/*@QStackedWidget_v_hideEvent*/ void b_hideEvent(void*a0) { QStackedWidget::hideEvent((QHideEvent*)a0); }
/*@QStackedWidget_v_showEvent*/ void showEvent(QShowEvent *a0) override { if(auto k=h.get(5)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QStackedWidget::showEvent(a0); }
/*@QStackedWidget_v_showEvent*/ void b_showEvent(void*a0) { QStackedWidget::showEvent((QShowEvent*)a0); }
/*@QStackedWidget_v_dropEvent*/ void dropEvent(QDropEvent *a0) override { if(auto k=h.get(17)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QStackedWidget::dropEvent(a0); }
/*@QStackedWidget_v_dropEvent*/ void b_dropEvent(void*a0) { QStackedWidget::dropEvent((QDropEvent*)a0); }
/*@QStackedWidget_v_dragLeaveEvent*/ void dragLeaveEvent(QDragLeaveEvent *a0) override { if(auto k=h.get(16)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QStackedWidget::dragLeaveEvent(a0); }
/*@QStackedWidget_v_dragLeaveEvent*/ void b_dragLeaveEvent(void*a0) { QStackedWidget::dragLeaveEvent((QDragLeaveEvent*)a0); }
/*@QStackedWidget_v_dragMoveEvent*/ void dragMoveEvent(QDragMoveEvent *a0) override { if(auto k=h.get(15)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QStackedWidget::dragMoveEvent(a0); }
/*@QStackedWidget_v_dragMoveEvent*/ void b_dragMoveEvent(void*a0) { QStackedWidget::dragMoveEvent((QDragMoveEvent*)a0); }
/*@QStackedWidget_v_dragEnterEvent*/ void dragEnterEvent(QDragEnterEvent *a0) override { if(auto k=h.get(14)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QStackedWidget::dragEnterEvent(a0); }
/*@QStackedWidget_v_dragEnterEvent*/ void b_dragEnterEvent(void*a0) { QStackedWidget::dragEnterEvent((QDragEnterEvent*)a0); }
/*@QStackedWidget_v_contextMenuEvent*/ void contextMenuEvent(QContextMenuEvent *a0) override { if(auto k=h.get(6)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QStackedWidget::contextMenuEvent(a0); }
/*@QStackedWidget_v_contextMenuEvent*/ void b_contextMenuEvent(void*a0) { QStackedWidget::contextMenuEvent((QContextMenuEvent*)a0); }
/*@QStackedWidget_v_closeEvent*/ void closeEvent(QCloseEvent *a0) override { if(auto k=h.get(4)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QStackedWidget::closeEvent(a0); }
/*@QStackedWidget_v_closeEvent*/ void b_closeEvent(void*a0) { QStackedWidget::closeEvent((QCloseEvent*)a0); }
/*@QStackedWidget_v_resizeEvent*/ void resizeEvent(QResizeEvent *a0) override { if(auto k=h.get(3)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QStackedWidget::resizeEvent(a0); }
/*@QStackedWidget_v_resizeEvent*/ void b_resizeEvent(void*a0) { QStackedWidget::resizeEvent((QResizeEvent*)a0); }
/*@QStackedWidget_v_moveEvent*/ void moveEvent(QMoveEvent *a0) override { if(auto k=h.get(29)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QStackedWidget::moveEvent(a0); }
/*@QStackedWidget_v_moveEvent*/ void b_moveEvent(void*a0) { QStackedWidget::moveEvent((QMoveEvent*)a0); }
/*@QStackedWidget_v_leaveEvent*/ void leaveEvent(QEvent *a0) override { if(auto k=h.get(19)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QStackedWidget::leaveEvent(a0); }
/*@QStackedWidget_v_leaveEvent*/ void b_leaveEvent(void*a0) { QStackedWidget::leaveEvent((QEvent*)a0); }
/*@QStackedWidget_v_enterEvent*/ void enterEvent(QEnterEvent *a0) override { if(auto k=h.get(18)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QStackedWidget::enterEvent(a0); }
/*@QStackedWidget_v_enterEvent*/ void b_enterEvent(void*a0) { QStackedWidget::enterEvent((QEnterEvent*)a0); }
/*@QStackedWidget_v_keyPressEvent*/ void keyPressEvent(QKeyEvent *a0) override { if(auto k=h.get(21)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QStackedWidget::keyPressEvent(a0); }
/*@QStackedWidget_v_keyPressEvent*/ void b_keyPressEvent(void*a0) { QStackedWidget::keyPressEvent((QKeyEvent*)a0); }
/*@QStackedWidget_v_wheelEvent*/ void wheelEvent(QWheelEvent *a0) override { if(auto k=h.get(11)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QStackedWidget::wheelEvent(a0); }
/*@QStackedWidget_v_wheelEvent*/ void b_wheelEvent(void*a0) { QStackedWidget::wheelEvent((QWheelEvent*)a0); }
/*@QStackedWidget_v_mouseMoveEvent*/ void mouseMoveEvent(QMouseEvent *a0) override { if(auto k=h.get(9)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QStackedWidget::mouseMoveEvent(a0); }
/*@QStackedWidget_v_mouseMoveEvent*/ void b_mouseMoveEvent(void*a0) { QStackedWidget::mouseMoveEvent((QMouseEvent*)a0); }
/*@QStackedWidget_v_mouseDoubleClickEvent*/ void mouseDoubleClickEvent(QMouseEvent *a0) override { if(auto k=h.get(23)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QStackedWidget::mouseDoubleClickEvent(a0); }
/*@QStackedWidget_v_mouseDoubleClickEvent*/ void b_mouseDoubleClickEvent(void*a0) { QStackedWidget::mouseDoubleClickEvent((QMouseEvent*)a0); }
/*@QStackedWidget_v_mouseReleaseEvent*/ void mouseReleaseEvent(QMouseEvent *a0) override { if(auto k=h.get(22)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QStackedWidget::mouseReleaseEvent(a0); }
/*@QStackedWidget_v_mouseReleaseEvent*/ void b_mouseReleaseEvent(void*a0) { QStackedWidget::mouseReleaseEvent((QMouseEvent*)a0); }
/*@QStackedWidget_v_mousePressEvent*/ void mousePressEvent(QMouseEvent *a0) override { if(auto k=h.get(20)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QStackedWidget::mousePressEvent(a0); }
/*@QStackedWidget_v_mousePressEvent*/ void b_mousePressEvent(void*a0) { QStackedWidget::mousePressEvent((QMouseEvent*)a0); }
/*@QStackedWidget_v_minimumSizeHint*/ QSize minimumSizeHint() const override { if(auto k=h.get(13)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QStackedWidget::minimumSizeHint(); }
/*@QStackedWidget_v_minimumSizeHint*/ void* b_minimumSizeHint() { return new QSize(QStackedWidget::minimumSizeHint()); }
/*@QStackedWidget_v_eventFilter*/ bool eventFilter(QObject *a0, QEvent *a1) override { if(auto k=h.get(0)) { unsigned long long a[]={enc(a0), enc(a1)}; auto r=k->call(a,2); (void)r; return r!=0;  } return QStackedWidget::eventFilter(a0, a1); }
/*@QStackedWidget_v_eventFilter*/ int b_eventFilter(void*a0, void*a1) { return QStackedWidget::eventFilter((QObject*)a0, (QEvent*)a1)?1:0; }
};
class L_QStyledItemDelegate : public QStyledItemDelegate { public: using QStyledItemDelegate::QStyledItemDelegate; Hooks h;
/*@QStyledItemDelegate_v_eventFilter*/ bool eventFilter(QObject *a0, QEvent *a1) override { if(auto k=h.get(0)) { unsigned long long a[]={enc(a0), enc(a1)}; auto r=k->call(a,2); (void)r; return r!=0;  } return QStyledItemDelegate::eventFilter(a0, a1); }
/*@QStyledItemDelegate_v_eventFilter*/ int b_eventFilter(void*a0, void*a1) { return QStyledItemDelegate::eventFilter((QObject*)a0, (QEvent*)a1)?1:0; }
/*@QStyledItemDelegate_v_initStyleOption*/ void initStyleOption(QStyleOptionViewItem *a0, const QModelIndex &a1) const override { if(auto k=h.get(28)) { unsigned long long a[]={enc(a0), enc(a1)}; auto r=k->call(a,2); (void)r;  return; } QStyledItemDelegate::initStyleOption(a0, a1); }
/*@QStyledItemDelegate_v_initStyleOption*/ void b_initStyleOption(void*a0, void*a1) { QStyledItemDelegate::initStyleOption((QStyleOptionViewItem*)a0, *(QModelIndex*)a1); }
/*@QStyledItemDelegate_v_sizeHint*/ QSize sizeHint(const QStyleOptionViewItem &a0, const QModelIndex &a1) const override { if(auto k=h.get(12)) { unsigned long long a[]={enc(a0), enc(a1)}; auto r=k->call(a,2); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QStyledItemDelegate::sizeHint(a0, a1); }
/*@QStyledItemDelegate_v_sizeHint*/ void* b_sizeHint(void*a0, void*a1) { return new QSize(QStyledItemDelegate::sizeHint(*(QStyleOptionViewItem*)a0, *(QModelIndex*)a1)); }
/*@QStyledItemDelegate_v_paint*/ void paint(QPainter *a0, const QStyleOptionViewItem &a1, const QModelIndex &a2) const override { if(auto k=h.get(31)) { unsigned long long a[]={enc(a0), enc(a1), enc(a2)}; auto r=k->call(a,3); (void)r;  return; } QStyledItemDelegate::paint(a0, a1, a2); }
/*@QStyledItemDelegate_v_paint*/ void b_paint(void*a0, void*a1, void*a2) { QStyledItemDelegate::paint((QPainter*)a0, *(QStyleOptionViewItem*)a1, *(QModelIndex*)a2); }
/*@QStyledItemDelegate_v_event*/ bool event(QEvent *a0) override { if(auto k=h.get(25)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r; return r!=0;  } return QStyledItemDelegate::event(a0); }
/*@QStyledItemDelegate_v_event*/ int b_event(void*a0) { return QStyledItemDelegate::event((QEvent*)a0)?1:0; }
};
class L_QTabBar : public QTabBar { public: using QTabBar::QTabBar; Hooks h;
/*@QTabBar_v_minimumTabSizeHint*/ QSize minimumTabSizeHint(int a0) const override { if(auto k=h.get(27)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QTabBar::minimumTabSizeHint(a0); }
/*@QTabBar_v_minimumTabSizeHint*/ void* b_minimumTabSizeHint(long long a0) { return new QSize(QTabBar::minimumTabSizeHint((int)a0)); }
/*@QTabBar_v_wheelEvent*/ void wheelEvent(QWheelEvent *a0) override { if(auto k=h.get(11)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTabBar::wheelEvent(a0); }
/*@QTabBar_v_wheelEvent*/ void b_wheelEvent(void*a0) { QTabBar::wheelEvent((QWheelEvent*)a0); }
/*@QTabBar_v_mouseDoubleClickEvent*/ void mouseDoubleClickEvent(QMouseEvent *a0) override { if(auto k=h.get(23)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTabBar::mouseDoubleClickEvent(a0); }
/*@QTabBar_v_mouseDoubleClickEvent*/ void b_mouseDoubleClickEvent(void*a0) { QTabBar::mouseDoubleClickEvent((QMouseEvent*)a0); }
/*@QTabBar_v_hideEvent*/ void hideEvent(QHideEvent *a0) override { if(auto k=h.get(10)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTabBar::hideEvent(a0); }
/*@QTabBar_v_hideEvent*/ void b_hideEvent(void*a0) { QTabBar::hideEvent((QHideEvent*)a0); }
/*@QTabBar_v_changeEvent*/ void changeEvent(QEvent *a0) override { if(auto k=h.get(30)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTabBar::changeEvent(a0); }
/*@QTabBar_v_changeEvent*/ void b_changeEvent(void*a0) { QTabBar::changeEvent((QEvent*)a0); }
/*@QTabBar_v_keyPressEvent*/ void keyPressEvent(QKeyEvent *a0) override { if(auto k=h.get(21)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTabBar::keyPressEvent(a0); }
/*@QTabBar_v_keyPressEvent*/ void b_keyPressEvent(void*a0) { QTabBar::keyPressEvent((QKeyEvent*)a0); }
/*@QTabBar_v_mouseReleaseEvent*/ void mouseReleaseEvent(QMouseEvent *a0) override { if(auto k=h.get(22)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTabBar::mouseReleaseEvent(a0); }
/*@QTabBar_v_mouseReleaseEvent*/ void b_mouseReleaseEvent(void*a0) { QTabBar::mouseReleaseEvent((QMouseEvent*)a0); }
/*@QTabBar_v_mouseMoveEvent*/ void mouseMoveEvent(QMouseEvent *a0) override { if(auto k=h.get(9)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTabBar::mouseMoveEvent(a0); }
/*@QTabBar_v_mouseMoveEvent*/ void b_mouseMoveEvent(void*a0) { QTabBar::mouseMoveEvent((QMouseEvent*)a0); }
/*@QTabBar_v_mousePressEvent*/ void mousePressEvent(QMouseEvent *a0) override { if(auto k=h.get(20)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTabBar::mousePressEvent(a0); }
/*@QTabBar_v_mousePressEvent*/ void b_mousePressEvent(void*a0) { QTabBar::mousePressEvent((QMouseEvent*)a0); }
/*@QTabBar_v_paintEvent*/ void paintEvent(QPaintEvent *a0) override { if(auto k=h.get(8)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTabBar::paintEvent(a0); }
/*@QTabBar_v_paintEvent*/ void b_paintEvent(void*a0) { QTabBar::paintEvent((QPaintEvent*)a0); }
/*@QTabBar_v_showEvent*/ void showEvent(QShowEvent *a0) override { if(auto k=h.get(5)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTabBar::showEvent(a0); }
/*@QTabBar_v_showEvent*/ void b_showEvent(void*a0) { QTabBar::showEvent((QShowEvent*)a0); }
/*@QTabBar_v_resizeEvent*/ void resizeEvent(QResizeEvent *a0) override { if(auto k=h.get(3)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTabBar::resizeEvent(a0); }
/*@QTabBar_v_resizeEvent*/ void b_resizeEvent(void*a0) { QTabBar::resizeEvent((QResizeEvent*)a0); }
/*@QTabBar_v_event*/ bool event(QEvent *a0) override { if(auto k=h.get(25)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r; return r!=0;  } return QTabBar::event(a0); }
/*@QTabBar_v_event*/ int b_event(void*a0) { return QTabBar::event((QEvent*)a0)?1:0; }
/*@QTabBar_v_tabSizeHint*/ QSize tabSizeHint(int a0) const override { if(auto k=h.get(26)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QTabBar::tabSizeHint(a0); }
/*@QTabBar_v_tabSizeHint*/ void* b_tabSizeHint(long long a0) { return new QSize(QTabBar::tabSizeHint((int)a0)); }
/*@QTabBar_v_minimumSizeHint*/ QSize minimumSizeHint() const override { if(auto k=h.get(13)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QTabBar::minimumSizeHint(); }
/*@QTabBar_v_minimumSizeHint*/ void* b_minimumSizeHint() { return new QSize(QTabBar::minimumSizeHint()); }
/*@QTabBar_v_sizeHint*/ QSize sizeHint() const override { if(auto k=h.get(12)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QTabBar::sizeHint(); }
/*@QTabBar_v_sizeHint*/ void* b_sizeHint() { return new QSize(QTabBar::sizeHint()); }
/*@QTabBar_v_dropEvent*/ void dropEvent(QDropEvent *a0) override { if(auto k=h.get(17)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTabBar::dropEvent(a0); }
/*@QTabBar_v_dropEvent*/ void b_dropEvent(void*a0) { QTabBar::dropEvent((QDropEvent*)a0); }
/*@QTabBar_v_dragLeaveEvent*/ void dragLeaveEvent(QDragLeaveEvent *a0) override { if(auto k=h.get(16)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTabBar::dragLeaveEvent(a0); }
/*@QTabBar_v_dragLeaveEvent*/ void b_dragLeaveEvent(void*a0) { QTabBar::dragLeaveEvent((QDragLeaveEvent*)a0); }
/*@QTabBar_v_dragMoveEvent*/ void dragMoveEvent(QDragMoveEvent *a0) override { if(auto k=h.get(15)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTabBar::dragMoveEvent(a0); }
/*@QTabBar_v_dragMoveEvent*/ void b_dragMoveEvent(void*a0) { QTabBar::dragMoveEvent((QDragMoveEvent*)a0); }
/*@QTabBar_v_dragEnterEvent*/ void dragEnterEvent(QDragEnterEvent *a0) override { if(auto k=h.get(14)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTabBar::dragEnterEvent(a0); }
/*@QTabBar_v_dragEnterEvent*/ void b_dragEnterEvent(void*a0) { QTabBar::dragEnterEvent((QDragEnterEvent*)a0); }
/*@QTabBar_v_contextMenuEvent*/ void contextMenuEvent(QContextMenuEvent *a0) override { if(auto k=h.get(6)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTabBar::contextMenuEvent(a0); }
/*@QTabBar_v_contextMenuEvent*/ void b_contextMenuEvent(void*a0) { QTabBar::contextMenuEvent((QContextMenuEvent*)a0); }
/*@QTabBar_v_closeEvent*/ void closeEvent(QCloseEvent *a0) override { if(auto k=h.get(4)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTabBar::closeEvent(a0); }
/*@QTabBar_v_closeEvent*/ void b_closeEvent(void*a0) { QTabBar::closeEvent((QCloseEvent*)a0); }
/*@QTabBar_v_moveEvent*/ void moveEvent(QMoveEvent *a0) override { if(auto k=h.get(29)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTabBar::moveEvent(a0); }
/*@QTabBar_v_moveEvent*/ void b_moveEvent(void*a0) { QTabBar::moveEvent((QMoveEvent*)a0); }
/*@QTabBar_v_leaveEvent*/ void leaveEvent(QEvent *a0) override { if(auto k=h.get(19)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTabBar::leaveEvent(a0); }
/*@QTabBar_v_leaveEvent*/ void b_leaveEvent(void*a0) { QTabBar::leaveEvent((QEvent*)a0); }
/*@QTabBar_v_enterEvent*/ void enterEvent(QEnterEvent *a0) override { if(auto k=h.get(18)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTabBar::enterEvent(a0); }
/*@QTabBar_v_enterEvent*/ void b_enterEvent(void*a0) { QTabBar::enterEvent((QEnterEvent*)a0); }
/*@QTabBar_v_eventFilter*/ bool eventFilter(QObject *a0, QEvent *a1) override { if(auto k=h.get(0)) { unsigned long long a[]={enc(a0), enc(a1)}; auto r=k->call(a,2); (void)r; return r!=0;  } return QTabBar::eventFilter(a0, a1); }
/*@QTabBar_v_eventFilter*/ int b_eventFilter(void*a0, void*a1) { return QTabBar::eventFilter((QObject*)a0, (QEvent*)a1)?1:0; }
};
class L_QToolButton : public QToolButton { public: using QToolButton::QToolButton; Hooks h;
/*@QToolButton_v_mouseReleaseEvent*/ void mouseReleaseEvent(QMouseEvent *a0) override { if(auto k=h.get(22)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QToolButton::mouseReleaseEvent(a0); }
/*@QToolButton_v_mouseReleaseEvent*/ void b_mouseReleaseEvent(void*a0) { QToolButton::mouseReleaseEvent((QMouseEvent*)a0); }
/*@QToolButton_v_changeEvent*/ void changeEvent(QEvent *a0) override { if(auto k=h.get(30)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QToolButton::changeEvent(a0); }
/*@QToolButton_v_changeEvent*/ void b_changeEvent(void*a0) { QToolButton::changeEvent((QEvent*)a0); }
/*@QToolButton_v_leaveEvent*/ void leaveEvent(QEvent *a0) override { if(auto k=h.get(19)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QToolButton::leaveEvent(a0); }
/*@QToolButton_v_leaveEvent*/ void b_leaveEvent(void*a0) { QToolButton::leaveEvent((QEvent*)a0); }
/*@QToolButton_v_enterEvent*/ void enterEvent(QEnterEvent *a0) override { if(auto k=h.get(18)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QToolButton::enterEvent(a0); }
/*@QToolButton_v_enterEvent*/ void b_enterEvent(void*a0) { QToolButton::enterEvent((QEnterEvent*)a0); }
/*@QToolButton_v_paintEvent*/ void paintEvent(QPaintEvent *a0) override { if(auto k=h.get(8)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QToolButton::paintEvent(a0); }
/*@QToolButton_v_paintEvent*/ void b_paintEvent(void*a0) { QToolButton::paintEvent((QPaintEvent*)a0); }
/*@QToolButton_v_mousePressEvent*/ void mousePressEvent(QMouseEvent *a0) override { if(auto k=h.get(20)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QToolButton::mousePressEvent(a0); }
/*@QToolButton_v_mousePressEvent*/ void b_mousePressEvent(void*a0) { QToolButton::mousePressEvent((QMouseEvent*)a0); }
/*@QToolButton_v_event*/ bool event(QEvent *a0) override { if(auto k=h.get(25)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r; return r!=0;  } return QToolButton::event(a0); }
/*@QToolButton_v_event*/ int b_event(void*a0) { return QToolButton::event((QEvent*)a0)?1:0; }
/*@QToolButton_v_minimumSizeHint*/ QSize minimumSizeHint() const override { if(auto k=h.get(13)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QToolButton::minimumSizeHint(); }
/*@QToolButton_v_minimumSizeHint*/ void* b_minimumSizeHint() { return new QSize(QToolButton::minimumSizeHint()); }
/*@QToolButton_v_sizeHint*/ QSize sizeHint() const override { if(auto k=h.get(12)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QToolButton::sizeHint(); }
/*@QToolButton_v_sizeHint*/ void* b_sizeHint() { return new QSize(QToolButton::sizeHint()); }
/*@QToolButton_v_mouseMoveEvent*/ void mouseMoveEvent(QMouseEvent *a0) override { if(auto k=h.get(9)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QToolButton::mouseMoveEvent(a0); }
/*@QToolButton_v_mouseMoveEvent*/ void b_mouseMoveEvent(void*a0) { QToolButton::mouseMoveEvent((QMouseEvent*)a0); }
/*@QToolButton_v_keyPressEvent*/ void keyPressEvent(QKeyEvent *a0) override { if(auto k=h.get(21)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QToolButton::keyPressEvent(a0); }
/*@QToolButton_v_keyPressEvent*/ void b_keyPressEvent(void*a0) { QToolButton::keyPressEvent((QKeyEvent*)a0); }
/*@QToolButton_v_hideEvent*/ void hideEvent(QHideEvent *a0) override { if(auto k=h.get(10)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QToolButton::hideEvent(a0); }
/*@QToolButton_v_hideEvent*/ void b_hideEvent(void*a0) { QToolButton::hideEvent((QHideEvent*)a0); }
/*@QToolButton_v_showEvent*/ void showEvent(QShowEvent *a0) override { if(auto k=h.get(5)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QToolButton::showEvent(a0); }
/*@QToolButton_v_showEvent*/ void b_showEvent(void*a0) { QToolButton::showEvent((QShowEvent*)a0); }
/*@QToolButton_v_dropEvent*/ void dropEvent(QDropEvent *a0) override { if(auto k=h.get(17)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QToolButton::dropEvent(a0); }
/*@QToolButton_v_dropEvent*/ void b_dropEvent(void*a0) { QToolButton::dropEvent((QDropEvent*)a0); }
/*@QToolButton_v_dragLeaveEvent*/ void dragLeaveEvent(QDragLeaveEvent *a0) override { if(auto k=h.get(16)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QToolButton::dragLeaveEvent(a0); }
/*@QToolButton_v_dragLeaveEvent*/ void b_dragLeaveEvent(void*a0) { QToolButton::dragLeaveEvent((QDragLeaveEvent*)a0); }
/*@QToolButton_v_dragMoveEvent*/ void dragMoveEvent(QDragMoveEvent *a0) override { if(auto k=h.get(15)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QToolButton::dragMoveEvent(a0); }
/*@QToolButton_v_dragMoveEvent*/ void b_dragMoveEvent(void*a0) { QToolButton::dragMoveEvent((QDragMoveEvent*)a0); }
/*@QToolButton_v_dragEnterEvent*/ void dragEnterEvent(QDragEnterEvent *a0) override { if(auto k=h.get(14)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QToolButton::dragEnterEvent(a0); }
/*@QToolButton_v_dragEnterEvent*/ void b_dragEnterEvent(void*a0) { QToolButton::dragEnterEvent((QDragEnterEvent*)a0); }
/*@QToolButton_v_contextMenuEvent*/ void contextMenuEvent(QContextMenuEvent *a0) override { if(auto k=h.get(6)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QToolButton::contextMenuEvent(a0); }
/*@QToolButton_v_contextMenuEvent*/ void b_contextMenuEvent(void*a0) { QToolButton::contextMenuEvent((QContextMenuEvent*)a0); }
/*@QToolButton_v_closeEvent*/ void closeEvent(QCloseEvent *a0) override { if(auto k=h.get(4)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QToolButton::closeEvent(a0); }
/*@QToolButton_v_closeEvent*/ void b_closeEvent(void*a0) { QToolButton::closeEvent((QCloseEvent*)a0); }
/*@QToolButton_v_resizeEvent*/ void resizeEvent(QResizeEvent *a0) override { if(auto k=h.get(3)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QToolButton::resizeEvent(a0); }
/*@QToolButton_v_resizeEvent*/ void b_resizeEvent(void*a0) { QToolButton::resizeEvent((QResizeEvent*)a0); }
/*@QToolButton_v_moveEvent*/ void moveEvent(QMoveEvent *a0) override { if(auto k=h.get(29)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QToolButton::moveEvent(a0); }
/*@QToolButton_v_moveEvent*/ void b_moveEvent(void*a0) { QToolButton::moveEvent((QMoveEvent*)a0); }
/*@QToolButton_v_wheelEvent*/ void wheelEvent(QWheelEvent *a0) override { if(auto k=h.get(11)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QToolButton::wheelEvent(a0); }
/*@QToolButton_v_wheelEvent*/ void b_wheelEvent(void*a0) { QToolButton::wheelEvent((QWheelEvent*)a0); }
/*@QToolButton_v_mouseDoubleClickEvent*/ void mouseDoubleClickEvent(QMouseEvent *a0) override { if(auto k=h.get(23)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QToolButton::mouseDoubleClickEvent(a0); }
/*@QToolButton_v_mouseDoubleClickEvent*/ void b_mouseDoubleClickEvent(void*a0) { QToolButton::mouseDoubleClickEvent((QMouseEvent*)a0); }
/*@QToolButton_v_eventFilter*/ bool eventFilter(QObject *a0, QEvent *a1) override { if(auto k=h.get(0)) { unsigned long long a[]={enc(a0), enc(a1)}; auto r=k->call(a,2); (void)r; return r!=0;  } return QToolButton::eventFilter(a0, a1); }
/*@QToolButton_v_eventFilter*/ int b_eventFilter(void*a0, void*a1) { return QToolButton::eventFilter((QObject*)a0, (QEvent*)a1)?1:0; }
};
class L_QTreeWidget : public QTreeWidget { public: using QTreeWidget::QTreeWidget; Hooks h;
/*@QTreeWidget_v_dropEvent*/ void dropEvent(QDropEvent *a0) override { if(auto k=h.get(17)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTreeWidget::dropEvent(a0); }
/*@QTreeWidget_v_dropEvent*/ void b_dropEvent(void*a0) { QTreeWidget::dropEvent((QDropEvent*)a0); }
/*@QTreeWidget_v_event*/ bool event(QEvent *a0) override { if(auto k=h.get(25)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r; return r!=0;  } return QTreeWidget::event(a0); }
/*@QTreeWidget_v_event*/ int b_event(void*a0) { return QTreeWidget::event((QEvent*)a0)?1:0; }
/*@QTreeWidget_v_dragMoveEvent*/ void dragMoveEvent(QDragMoveEvent *a0) override { if(auto k=h.get(15)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTreeWidget::dragMoveEvent(a0); }
/*@QTreeWidget_v_dragMoveEvent*/ void b_dragMoveEvent(void*a0) { QTreeWidget::dragMoveEvent((QDragMoveEvent*)a0); }
/*@QTreeWidget_v_keyPressEvent*/ void keyPressEvent(QKeyEvent *a0) override { if(auto k=h.get(21)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTreeWidget::keyPressEvent(a0); }
/*@QTreeWidget_v_keyPressEvent*/ void b_keyPressEvent(void*a0) { QTreeWidget::keyPressEvent((QKeyEvent*)a0); }
/*@QTreeWidget_v_mouseDoubleClickEvent*/ void mouseDoubleClickEvent(QMouseEvent *a0) override { if(auto k=h.get(23)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTreeWidget::mouseDoubleClickEvent(a0); }
/*@QTreeWidget_v_mouseDoubleClickEvent*/ void b_mouseDoubleClickEvent(void*a0) { QTreeWidget::mouseDoubleClickEvent((QMouseEvent*)a0); }
/*@QTreeWidget_v_mouseMoveEvent*/ void mouseMoveEvent(QMouseEvent *a0) override { if(auto k=h.get(9)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTreeWidget::mouseMoveEvent(a0); }
/*@QTreeWidget_v_mouseMoveEvent*/ void b_mouseMoveEvent(void*a0) { QTreeWidget::mouseMoveEvent((QMouseEvent*)a0); }
/*@QTreeWidget_v_mousePressEvent*/ void mousePressEvent(QMouseEvent *a0) override { if(auto k=h.get(20)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTreeWidget::mousePressEvent(a0); }
/*@QTreeWidget_v_mousePressEvent*/ void b_mousePressEvent(void*a0) { QTreeWidget::mousePressEvent((QMouseEvent*)a0); }
/*@QTreeWidget_v_mouseReleaseEvent*/ void mouseReleaseEvent(QMouseEvent *a0) override { if(auto k=h.get(22)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTreeWidget::mouseReleaseEvent(a0); }
/*@QTreeWidget_v_mouseReleaseEvent*/ void b_mouseReleaseEvent(void*a0) { QTreeWidget::mouseReleaseEvent((QMouseEvent*)a0); }
/*@QTreeWidget_v_paintEvent*/ void paintEvent(QPaintEvent *a0) override { if(auto k=h.get(8)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTreeWidget::paintEvent(a0); }
/*@QTreeWidget_v_paintEvent*/ void b_paintEvent(void*a0) { QTreeWidget::paintEvent((QPaintEvent*)a0); }
/*@QTreeWidget_v_changeEvent*/ void changeEvent(QEvent *a0) override { if(auto k=h.get(30)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTreeWidget::changeEvent(a0); }
/*@QTreeWidget_v_changeEvent*/ void b_changeEvent(void*a0) { QTreeWidget::changeEvent((QEvent*)a0); }
/*@QTreeWidget_v_eventFilter*/ bool eventFilter(QObject *a0, QEvent *a1) override { if(auto k=h.get(0)) { unsigned long long a[]={enc(a0), enc(a1)}; auto r=k->call(a,2); (void)r; return r!=0;  } return QTreeWidget::eventFilter(a0, a1); }
/*@QTreeWidget_v_eventFilter*/ int b_eventFilter(void*a0, void*a1) { return QTreeWidget::eventFilter((QObject*)a0, (QEvent*)a1)?1:0; }
/*@QTreeWidget_v_resizeEvent*/ void resizeEvent(QResizeEvent *a0) override { if(auto k=h.get(3)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTreeWidget::resizeEvent(a0); }
/*@QTreeWidget_v_resizeEvent*/ void b_resizeEvent(void*a0) { QTreeWidget::resizeEvent((QResizeEvent*)a0); }
/*@QTreeWidget_v_dragLeaveEvent*/ void dragLeaveEvent(QDragLeaveEvent *a0) override { if(auto k=h.get(16)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTreeWidget::dragLeaveEvent(a0); }
/*@QTreeWidget_v_dragLeaveEvent*/ void b_dragLeaveEvent(void*a0) { QTreeWidget::dragLeaveEvent((QDragLeaveEvent*)a0); }
/*@QTreeWidget_v_dragEnterEvent*/ void dragEnterEvent(QDragEnterEvent *a0) override { if(auto k=h.get(14)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTreeWidget::dragEnterEvent(a0); }
/*@QTreeWidget_v_dragEnterEvent*/ void b_dragEnterEvent(void*a0) { QTreeWidget::dragEnterEvent((QDragEnterEvent*)a0); }
/*@QTreeWidget_v_contextMenuEvent*/ void contextMenuEvent(QContextMenuEvent *a0) override { if(auto k=h.get(6)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTreeWidget::contextMenuEvent(a0); }
/*@QTreeWidget_v_contextMenuEvent*/ void b_contextMenuEvent(void*a0) { QTreeWidget::contextMenuEvent((QContextMenuEvent*)a0); }
/*@QTreeWidget_v_wheelEvent*/ void wheelEvent(QWheelEvent *a0) override { if(auto k=h.get(11)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTreeWidget::wheelEvent(a0); }
/*@QTreeWidget_v_wheelEvent*/ void b_wheelEvent(void*a0) { QTreeWidget::wheelEvent((QWheelEvent*)a0); }
/*@QTreeWidget_v_sizeHint*/ QSize sizeHint() const override { if(auto k=h.get(12)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QTreeWidget::sizeHint(); }
/*@QTreeWidget_v_sizeHint*/ void* b_sizeHint() { return new QSize(QTreeWidget::sizeHint()); }
/*@QTreeWidget_v_minimumSizeHint*/ QSize minimumSizeHint() const override { if(auto k=h.get(13)) { unsigned long long a[]={0ull}; auto r=k->call(a,0); (void)r; { auto*p=(QSize*)r; QSize v=*p; delete p; return v; }  } return QTreeWidget::minimumSizeHint(); }
/*@QTreeWidget_v_minimumSizeHint*/ void* b_minimumSizeHint() { return new QSize(QTreeWidget::minimumSizeHint()); }
/*@QTreeWidget_v_hideEvent*/ void hideEvent(QHideEvent *a0) override { if(auto k=h.get(10)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTreeWidget::hideEvent(a0); }
/*@QTreeWidget_v_hideEvent*/ void b_hideEvent(void*a0) { QTreeWidget::hideEvent((QHideEvent*)a0); }
/*@QTreeWidget_v_showEvent*/ void showEvent(QShowEvent *a0) override { if(auto k=h.get(5)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTreeWidget::showEvent(a0); }
/*@QTreeWidget_v_showEvent*/ void b_showEvent(void*a0) { QTreeWidget::showEvent((QShowEvent*)a0); }
/*@QTreeWidget_v_closeEvent*/ void closeEvent(QCloseEvent *a0) override { if(auto k=h.get(4)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTreeWidget::closeEvent(a0); }
/*@QTreeWidget_v_closeEvent*/ void b_closeEvent(void*a0) { QTreeWidget::closeEvent((QCloseEvent*)a0); }
/*@QTreeWidget_v_moveEvent*/ void moveEvent(QMoveEvent *a0) override { if(auto k=h.get(29)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTreeWidget::moveEvent(a0); }
/*@QTreeWidget_v_moveEvent*/ void b_moveEvent(void*a0) { QTreeWidget::moveEvent((QMoveEvent*)a0); }
/*@QTreeWidget_v_leaveEvent*/ void leaveEvent(QEvent *a0) override { if(auto k=h.get(19)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTreeWidget::leaveEvent(a0); }
/*@QTreeWidget_v_leaveEvent*/ void b_leaveEvent(void*a0) { QTreeWidget::leaveEvent((QEvent*)a0); }
/*@QTreeWidget_v_enterEvent*/ void enterEvent(QEnterEvent *a0) override { if(auto k=h.get(18)) { unsigned long long a[]={enc(a0)}; auto r=k->call(a,1); (void)r;  return; } QTreeWidget::enterEvent(a0); }
/*@QTreeWidget_v_enterEvent*/ void b_enterEvent(void*a0) { QTreeWidget::enterEvent((QEnterEvent*)a0); }
};
/*@QWidget_new*/ E void* q_QWidget_new() { return reg(new L_QWidget()); }
/*@QWidget_screen*/ E void* q_QWidget_screen(void*self) { return reg((QObject*)(((QWidget*)self)->screen())); }
/*@QWidget_grab*/ E void* q_QWidget_grab(void*self) { return new QPixmap(((QWidget*)self)->grab()); }
/*@QWidget_graphicsEffect*/ E void* q_QWidget_graphicsEffect(void*self) { return reg((QObject*)(((QWidget*)self)->graphicsEffect())); }
/*@QWidget_parentWidget*/ E void* q_QWidget_parentWidget(void*self) { return reg((QObject*)(((QWidget*)self)->parentWidget())); }
/*@QWidget_height*/ E long long q_QWidget_height(void*self) { return (long long)(((QWidget*)self)->height()); }
/*@QWidget_width*/ E long long q_QWidget_width(void*self) { return (long long)(((QWidget*)self)->width()); }
/*@QWidget_size*/ E void* q_QWidget_size(void*self) { return new QSize(((QWidget*)self)->size()); }
/*@QWidget_geometry*/ E void* q_QWidget_geometry(void*self) { return new QRect(((QWidget*)self)->geometry()); }
/*@QWidget_rect*/ E void* q_QWidget_rect(void*self) { return new QRect(((QWidget*)self)->rect()); }
/*@QWidget_isVisible*/ E int q_QWidget_isVisible(void*self) { return ((QWidget*)self)->isVisible()?1:0; }
/*@QWidget_underMouse*/ E int q_QWidget_underMouse(void*self) { return ((QWidget*)self)->underMouse()?1:0; }
/*@QWidget_fontMetrics*/ E void* q_QWidget_fontMetrics(void*self) { return new QFontMetrics(((QWidget*)self)->fontMetrics()); }
/*@QWidget_font*/ E void* q_QWidget_font(void*self) { return new QFont(((QWidget*)self)->font()); }
/*@QWidget_isEnabled*/ E int q_QWidget_isEnabled(void*self) { return ((QWidget*)self)->isEnabled()?1:0; }
/*@QWidget_windowFlags*/ E long long q_QWidget_windowFlags(void*self) { return (long long)(((QWidget*)self)->windowFlags()); }
/*@QWidget_ensurePolished*/ E void q_QWidget_ensurePolished(void*self) { ((QWidget*)self)->ensurePolished(); }
/*@QWidget_actions*/ E void* q_QWidget_actions(void*self) { return packlist(((QWidget*)self)->actions()); }
/*@QWidget_updateGeometry*/ E void q_QWidget_updateGeometry(void*self) { ((QWidget*)self)->updateGeometry(); }
/*@QWidget_layout*/ E void* q_QWidget_layout(void*self) { return reg((QObject*)(((QWidget*)self)->layout())); }
/*@QWidget_contentsRect*/ E void* q_QWidget_contentsRect(void*self) { return new QRect(((QWidget*)self)->contentsRect()); }
/*@QWidget_sizePolicy*/ E void* q_QWidget_sizePolicy(void*self) { return new QSizePolicy(((QWidget*)self)->sizePolicy()); }
/*@QWidget_minimumSizeHint*/ E void* q_QWidget_minimumSizeHint(void*self) { return new QSize(((QWidget*)self)->minimumSizeHint()); }
/*@QWidget_sizeHint*/ E void* q_QWidget_sizeHint(void*self) { return new QSize(((QWidget*)self)->sizeHint()); }
/*@QWidget_windowState*/ E long long q_QWidget_windowState(void*self) { return (long long)(((QWidget*)self)->windowState()); }
/*@QWidget_isFullScreen*/ E int q_QWidget_isFullScreen(void*self) { return ((QWidget*)self)->isFullScreen()?1:0; }
/*@QWidget_isMaximized*/ E int q_QWidget_isMaximized(void*self) { return ((QWidget*)self)->isMaximized()?1:0; }
/*@QWidget_isMinimized*/ E int q_QWidget_isMinimized(void*self) { return ((QWidget*)self)->isMinimized()?1:0; }
/*@QWidget_adjustSize*/ E void q_QWidget_adjustSize(void*self) { ((QWidget*)self)->adjustSize(); }
/*@QWidget_lower*/ E void q_QWidget_lower(void*self) { ((QWidget*)self)->lower(); }
/*@QWidget_raise_*/ E void q_QWidget_raise_(void*self) { ((QWidget*)self)->raise(); }
/*@QWidget_close*/ E int q_QWidget_close(void*self) { return ((QWidget*)self)->close()?1:0; }
/*@QWidget_showNormal*/ E void q_QWidget_showNormal(void*self) { ((QWidget*)self)->showNormal(); }
/*@QWidget_showFullScreen*/ E void q_QWidget_showFullScreen(void*self) { ((QWidget*)self)->showFullScreen(); }
/*@QWidget_showMaximized*/ E void q_QWidget_showMaximized(void*self) { ((QWidget*)self)->showMaximized(); }
/*@QWidget_showMinimized*/ E void q_QWidget_showMinimized(void*self) { ((QWidget*)self)->showMinimized(); }
/*@QWidget_hide*/ E void q_QWidget_hide(void*self) { ((QWidget*)self)->hide(); }
/*@QWidget_show*/ E void q_QWidget_show(void*self) { ((QWidget*)self)->show(); }
/*@QWidget_update*/ E void q_QWidget_update(void*self) { ((QWidget*)self)->update(); }
/*@QWidget_focusProxy*/ E void* q_QWidget_focusProxy(void*self) { return reg((QObject*)(((QWidget*)self)->focusProxy())); }
/*@QWidget_hasFocus*/ E int q_QWidget_hasFocus(void*self) { return ((QWidget*)self)->hasFocus()?1:0; }
/*@QWidget_activateWindow*/ E void q_QWidget_activateWindow(void*self) { ((QWidget*)self)->activateWindow(); }
/*@QWidget_isActiveWindow*/ E int q_QWidget_isActiveWindow(void*self) { return ((QWidget*)self)->isActiveWindow()?1:0; }
/*@QWidget_setFocus*/ E void q_QWidget_setFocus(void*self) { ((QWidget*)self)->setFocus(); }
/*@QWidget_unsetCursor*/ E void q_QWidget_unsetCursor(void*self) { ((QWidget*)self)->unsetCursor(); }
/*@QWidget_palette*/ E void* q_QWidget_palette(void*self) { return new QPalette(((QWidget*)self)->palette()); }
/*@QWidget_window*/ E void* q_QWidget_window(void*self) { return reg((QObject*)(((QWidget*)self)->window())); }
/*@QWidget_pos*/ E void* q_QWidget_pos(void*self) { return new QPoint(((QWidget*)self)->pos()); }
/*@QWidget_y*/ E long long q_QWidget_y(void*self) { return (long long)(((QWidget*)self)->y()); }
/*@QWidget_x*/ E long long q_QWidget_x(void*self) { return (long long)(((QWidget*)self)->x()); }
/*@QWidget_normalGeometry*/ E void* q_QWidget_normalGeometry(void*self) { return new QRect(((QWidget*)self)->normalGeometry()); }
/*@QWidget_style*/ E void* q_QWidget_style(void*self) { return reg((QObject*)(((QWidget*)self)->style())); }
/*@QWidget_new_Widget*/ E void* q_QWidget_new_Widget(void*a0) { return reg(new L_QWidget((QWidget*)a0)); }
/*@QWidget_setWindowFlag*/ E void q_QWidget_setWindowFlag(void*self, long long a0) { ((QWidget*)self)->setWindowFlag(static_cast<Qt::WindowType>(a0)); }
/*@QWidget_grab_Rect*/ E void* q_QWidget_grab_Rect(void*self, void*a0) { return new QPixmap(((QWidget*)self)->grab(*(QRect*)a0)); }
/*@QWidget_setGraphicsEffect*/ E void q_QWidget_setGraphicsEffect(void*self, void*a0) { ((QWidget*)self)->setGraphicsEffect((QGraphicsEffect*)a0); }
/*@QWidget_render*/ E void q_QWidget_render(void*self, void*a0) { ((QWidget*)self)->render((QPaintDevice*)a0); }
/*@QWidget_render_Painter*/ E void q_QWidget_render_Painter(void*self, void*a0) { ((QWidget*)self)->render((QPainter*)a0); }
/*@QWidget_setStyleSheet*/ E void q_QWidget_setStyleSheet(void*self, const char*a0, size_t n0) { ((QWidget*)self)->setStyleSheet(QString::fromUtf8(a0,n0)); }
/*@QWidget_setAutoFillBackground*/ E void q_QWidget_setAutoFillBackground(void*self, int a0) { ((QWidget*)self)->setAutoFillBackground((a0!=0)); }
/*@QWidget_testAttribute*/ E int q_QWidget_testAttribute(void*self, long long a0) { return ((QWidget*)self)->testAttribute(static_cast<Qt::WidgetAttribute>(a0))?1:0; }
/*@QWidget_setMouseTracking*/ E void q_QWidget_setMouseTracking(void*self, int a0) { ((QWidget*)self)->setMouseTracking((a0!=0)); }
/*@QWidget_isAncestorOf*/ E int q_QWidget_isAncestorOf(void*self, void*a0) { return ((QWidget*)self)->isAncestorOf((QWidget*)a0)?1:0; }
/*@QWidget_setAttribute*/ E void q_QWidget_setAttribute(void*self, long long a0) { ((QWidget*)self)->setAttribute(static_cast<Qt::WidgetAttribute>(a0)); }
/*@QWidget_setWindowFlags*/ E void q_QWidget_setWindowFlags(void*self, long long a0) { ((QWidget*)self)->setWindowFlags(static_cast<Qt::WindowType>(a0)); }
/*@QWidget_addAction*/ E void* q_QWidget_addAction(void*self, const char*a0, size_t n0) { return reg((QObject*)(((QWidget*)self)->addAction(QString::fromUtf8(a0,n0)))); }
/*@QWidget_addAction_Action*/ E void q_QWidget_addAction_Action(void*self, void*a0) { ((QWidget*)self)->addAction((QAction*)a0); }
/*@QWidget_setAcceptDrops*/ E void q_QWidget_setAcceptDrops(void*self, int a0) { ((QWidget*)self)->setAcceptDrops((a0!=0)); }
/*@QWidget_setParent*/ E void q_QWidget_setParent(void*self, void*a0) { ((QWidget*)self)->setParent((QWidget*)a0); }
/*@QWidget_setLayout*/ E void q_QWidget_setLayout(void*self, void*a0) { ((QWidget*)self)->setLayout((QLayout*)a0); }
/*@QWidget_setSizePolicy*/ E void q_QWidget_setSizePolicy(void*self, void*a0) { ((QWidget*)self)->setSizePolicy(*(QSizePolicy*)a0); }
/*@QWidget_setWindowState*/ E void q_QWidget_setWindowState(void*self, long long a0) { ((QWidget*)self)->setWindowState(static_cast<Qt::WindowState>(a0)); }
/*@QWidget_isVisibleTo*/ E int q_QWidget_isVisibleTo(void*self, void*a0) { return ((QWidget*)self)->isVisibleTo((QWidget*)a0)?1:0; }
/*@QWidget_setGeometry*/ E void q_QWidget_setGeometry(void*self, void*a0) { ((QWidget*)self)->setGeometry(*(QRect*)a0); }
/*@QWidget_resize*/ E void q_QWidget_resize(void*self, void*a0) { ((QWidget*)self)->resize(*(QSize*)a0); }
/*@QWidget_move*/ E void q_QWidget_move(void*self, void*a0) { ((QWidget*)self)->move(*(QPoint*)a0); }
/*@QWidget_setVisible*/ E void q_QWidget_setVisible(void*self, int a0) { ((QWidget*)self)->setVisible((a0!=0)); }
/*@QWidget_update_Rect*/ E void q_QWidget_update_Rect(void*self, void*a0) { ((QWidget*)self)->update(*(QRect*)a0); }
/*@QWidget_setContextMenuPolicy*/ E void q_QWidget_setContextMenuPolicy(void*self, long long a0) { ((QWidget*)self)->setContextMenuPolicy(static_cast<Qt::ContextMenuPolicy>(a0)); }
/*@QWidget_setFocusPolicy*/ E void q_QWidget_setFocusPolicy(void*self, long long a0) { ((QWidget*)self)->setFocusPolicy(static_cast<Qt::FocusPolicy>(a0)); }
/*@QWidget_setFocus_FocusReason*/ E void q_QWidget_setFocus_FocusReason(void*self, long long a0) { ((QWidget*)self)->setFocus(static_cast<Qt::FocusReason>(a0)); }
/*@QWidget_setLayoutDirection*/ E void q_QWidget_setLayoutDirection(void*self, long long a0) { ((QWidget*)self)->setLayoutDirection(static_cast<Qt::LayoutDirection>(a0)); }
/*@QWidget_setToolTip*/ E void q_QWidget_setToolTip(void*self, const char*a0, size_t n0) { ((QWidget*)self)->setToolTip(QString::fromUtf8(a0,n0)); }
/*@QWidget_setWindowIcon*/ E void q_QWidget_setWindowIcon(void*self, void*a0) { ((QWidget*)self)->setWindowIcon(*(QIcon*)a0); }
/*@QWidget_setWindowTitle*/ E void q_QWidget_setWindowTitle(void*self, const char*a0, size_t n0) { ((QWidget*)self)->setWindowTitle(QString::fromUtf8(a0,n0)); }
/*@QWidget_setCursor*/ E void q_QWidget_setCursor(void*self, void*a0) { ((QWidget*)self)->setCursor(*(QCursor*)a0); }
/*@QWidget_setFont*/ E void q_QWidget_setFont(void*self, void*a0) { ((QWidget*)self)->setFont(*(QFont*)a0); }
/*@QWidget_mapFromGlobal*/ E void* q_QWidget_mapFromGlobal(void*self, void*a0) { return new QPoint(((QWidget*)self)->mapFromGlobal(*(QPoint*)a0)); }
/*@QWidget_mapFromGlobal_PointF*/ E void* q_QWidget_mapFromGlobal_PointF(void*self, void*a0) { return new QPointF(((QWidget*)self)->mapFromGlobal(*(QPointF*)a0)); }
/*@QWidget_mapToGlobal*/ E void* q_QWidget_mapToGlobal(void*self, void*a0) { return new QPoint(((QWidget*)self)->mapToGlobal(*(QPoint*)a0)); }
/*@QWidget_mapToGlobal_PointF*/ E void* q_QWidget_mapToGlobal_PointF(void*self, void*a0) { return new QPointF(((QWidget*)self)->mapToGlobal(*(QPointF*)a0)); }
/*@QWidget_setFixedHeight*/ E void q_QWidget_setFixedHeight(void*self, long long a0) { ((QWidget*)self)->setFixedHeight((int)a0); }
/*@QWidget_setFixedWidth*/ E void q_QWidget_setFixedWidth(void*self, long long a0) { ((QWidget*)self)->setFixedWidth((int)a0); }
/*@QWidget_setFixedSize*/ E void q_QWidget_setFixedSize(void*self, void*a0) { ((QWidget*)self)->setFixedSize(*(QSize*)a0); }
/*@QWidget_setMaximumHeight*/ E void q_QWidget_setMaximumHeight(void*self, long long a0) { ((QWidget*)self)->setMaximumHeight((int)a0); }
/*@QWidget_setMaximumWidth*/ E void q_QWidget_setMaximumWidth(void*self, long long a0) { ((QWidget*)self)->setMaximumWidth((int)a0); }
/*@QWidget_setMinimumHeight*/ E void q_QWidget_setMinimumHeight(void*self, long long a0) { ((QWidget*)self)->setMinimumHeight((int)a0); }
/*@QWidget_setMinimumWidth*/ E void q_QWidget_setMinimumWidth(void*self, long long a0) { ((QWidget*)self)->setMinimumWidth((int)a0); }
/*@QWidget_setMinimumSize*/ E void q_QWidget_setMinimumSize(void*self, void*a0) { ((QWidget*)self)->setMinimumSize(*(QSize*)a0); }
/*@QWidget_setEnabled*/ E void q_QWidget_setEnabled(void*self, int a0) { ((QWidget*)self)->setEnabled((a0!=0)); }
/*@QWidget_setStyle*/ E void q_QWidget_setStyle(void*self, void*a0) { ((QWidget*)self)->setStyle((QStyle*)a0); }
/*@QWidget_new_Widget_WindowType*/ E void* q_QWidget_new_Widget_WindowType(void*a0, long long a1) { return reg(new L_QWidget((QWidget*)a0, static_cast<Qt::WindowType>(a1))); }
/*@QWidget_setWindowFlag_WindowType_b*/ E void q_QWidget_setWindowFlag_WindowType_b(void*self, long long a0, int a1) { ((QWidget*)self)->setWindowFlag(static_cast<Qt::WindowType>(a0), (a1!=0)); }
/*@QWidget_render_PaintDevice_Point*/ E void q_QWidget_render_PaintDevice_Point(void*self, void*a0, void*a1) { ((QWidget*)self)->render((QPaintDevice*)a0, *(QPoint*)a1); }
/*@QWidget_render_Painter_Point*/ E void q_QWidget_render_Painter_Point(void*self, void*a0, void*a1) { ((QWidget*)self)->render((QPainter*)a0, *(QPoint*)a1); }
/*@QWidget_setAttribute_WidgetAttribute_b*/ E void q_QWidget_setAttribute_WidgetAttribute_b(void*self, long long a0, int a1) { ((QWidget*)self)->setAttribute(static_cast<Qt::WidgetAttribute>(a0), (a1!=0)); }
/*@QWidget_addAction_Icon_s*/ E void* q_QWidget_addAction_Icon_s(void*self, void*a0, const char*a1, size_t n1) { return reg((QObject*)(((QWidget*)self)->addAction(*(QIcon*)a0, QString::fromUtf8(a1,n1)))); }
/*@QWidget_addAction_s_KeySequence*/ E void* q_QWidget_addAction_s_KeySequence(void*self, const char*a0, size_t n0, void*a1) { return reg((QObject*)(((QWidget*)self)->addAction(Str{QByteArray(a0,n0)}, *(QKeySequence*)a1))); }
/*@QWidget_addAction_s_cb*/ E void* q_QWidget_addAction_s_cb(void*self, const char*a0, size_t n0, void*a1, CB f1, DR d1) { return reg((QObject*)(((QWidget*)self)->addAction(QString::fromUtf8(a0,n0), mk0(a1,f1,d1)))); }
/*@QWidget_scroll*/ E void q_QWidget_scroll(void*self, long long a0, long long a1) { ((QWidget*)self)->scroll((int)a0, (int)a1); }
/*@QWidget_setParent_Widget_WindowType*/ E void q_QWidget_setParent_Widget_WindowType(void*self, void*a0, long long a1) { ((QWidget*)self)->setParent((QWidget*)a0, static_cast<Qt::WindowType>(a1)); }
/*@QWidget_setSizePolicy_Policy_Policy*/ E void q_QWidget_setSizePolicy_Policy_Policy(void*self, long long a0, long long a1) { ((QWidget*)self)->setSizePolicy(static_cast<QSizePolicy::Policy>(a0), static_cast<QSizePolicy::Policy>(a1)); }
/*@QWidget_resize_i_i*/ E void q_QWidget_resize_i_i(void*self, long long a0, long long a1) { ((QWidget*)self)->resize((int)a0, (int)a1); }
/*@QWidget_move_i_i*/ E void q_QWidget_move_i_i(void*self, long long a0, long long a1) { ((QWidget*)self)->move((int)a0, (int)a1); }
/*@QWidget_mapFrom*/ E void* q_QWidget_mapFrom(void*self, void*a0, void*a1) { return new QPoint(((QWidget*)self)->mapFrom((QWidget*)a0, *(QPoint*)a1)); }
/*@QWidget_mapFrom_Widget_PointF*/ E void* q_QWidget_mapFrom_Widget_PointF(void*self, void*a0, void*a1) { return new QPointF(((QWidget*)self)->mapFrom((QWidget*)a0, *(QPointF*)a1)); }
/*@QWidget_mapTo*/ E void* q_QWidget_mapTo(void*self, void*a0, void*a1) { return new QPoint(((QWidget*)self)->mapTo((QWidget*)a0, *(QPoint*)a1)); }
/*@QWidget_mapTo_Widget_PointF*/ E void* q_QWidget_mapTo_Widget_PointF(void*self, void*a0, void*a1) { return new QPointF(((QWidget*)self)->mapTo((QWidget*)a0, *(QPointF*)a1)); }
/*@QWidget_setFixedSize_i_i*/ E void q_QWidget_setFixedSize_i_i(void*self, long long a0, long long a1) { ((QWidget*)self)->setFixedSize((int)a0, (int)a1); }
/*@QWidget_setMinimumSize_i_i*/ E void q_QWidget_setMinimumSize_i_i(void*self, long long a0, long long a1) { ((QWidget*)self)->setMinimumSize((int)a0, (int)a1); }
/*@QWidget_addAction_Icon_s_cb*/ E void* q_QWidget_addAction_Icon_s_cb(void*self, void*a0, const char*a1, size_t n1, void*a2, CB f2, DR d2) { return reg((QObject*)(((QWidget*)self)->addAction(*(QIcon*)a0, QString::fromUtf8(a1,n1), mk0(a2,f2,d2)))); }
/*@QWidget_addAction_Icon_s_KeySequence*/ E void* q_QWidget_addAction_Icon_s_KeySequence(void*self, void*a0, const char*a1, size_t n1, void*a2) { return reg((QObject*)(((QWidget*)self)->addAction(*(QIcon*)a0, Str{QByteArray(a1,n1)}, *(QKeySequence*)a2))); }
/*@QWidget_addAction_s_KeySequence_cb*/ E void* q_QWidget_addAction_s_KeySequence_cb(void*self, const char*a0, size_t n0, void*a1, void*a2, CB f2, DR d2) { return reg((QObject*)(((QWidget*)self)->addAction(Str{QByteArray(a0,n0)}, *(QKeySequence*)a1, mk0(a2,f2,d2)))); }
/*@QWidget_scroll_i_i_Rect*/ E void q_QWidget_scroll_i_i_Rect(void*self, long long a0, long long a1, void*a2) { ((QWidget*)self)->scroll((int)a0, (int)a1, *(QRect*)a2); }
/*@QWidget_addAction_Icon_s_KeySequence_cb*/ E void* q_QWidget_addAction_Icon_s_KeySequence_cb(void*self, void*a0, const char*a1, size_t n1, void*a2, void*a3, CB f3, DR d3) { return reg((QObject*)(((QWidget*)self)->addAction(*(QIcon*)a0, Str{QByteArray(a1,n1)}, *(QKeySequence*)a2, mk0(a3,f3,d3)))); }
/*@QWidget_setContentsMargins*/ E void q_QWidget_setContentsMargins(void*self, long long a0, long long a1, long long a2, long long a3) { ((QWidget*)self)->setContentsMargins((int)a0, (int)a1, (int)a2, (int)a3); }
/*@QWidget_setGeometry_i_i_i_i*/ E void q_QWidget_setGeometry_i_i_i_i(void*self, long long a0, long long a1, long long a2, long long a3) { ((QWidget*)self)->setGeometry((int)a0, (int)a1, (int)a2, (int)a3); }
/*@QWidget_update_i_i_i_i*/ E void q_QWidget_update_i_i_i_i(void*self, long long a0, long long a1, long long a2, long long a3) { ((QWidget*)self)->update((int)a0, (int)a1, (int)a2, (int)a3); }
/*@QWidget_on_customContextMenuRequested*/ E void q_QWidget_on_customContextMenuRequested(void*self, void*ctx, void*d, CB f, DR r) { sig(((QWidget*)self), (&QWidget::customContextMenuRequested), ctx, mk1<const QPoint&>(d,f,r)); }
/*@QWidget_v_changeEvent*/ E void q_QWidget_v_changeEvent(void*self, void*a0) { return ((L_QWidget*)self)->b_changeEvent(a0); }
/*@QWidget_v_changeEvent*/ E void q_QWidget_v_changeEvent_set(void*self, void*d, CR f, DR r) { ((L_QWidget*)self)->h.set(30, d, f, r); }
/*@QWidget_v_hideEvent*/ E void q_QWidget_v_hideEvent(void*self, void*a0) { return ((L_QWidget*)self)->b_hideEvent(a0); }
/*@QWidget_v_hideEvent*/ E void q_QWidget_v_hideEvent_set(void*self, void*d, CR f, DR r) { ((L_QWidget*)self)->h.set(10, d, f, r); }
/*@QWidget_v_showEvent*/ E void q_QWidget_v_showEvent(void*self, void*a0) { return ((L_QWidget*)self)->b_showEvent(a0); }
/*@QWidget_v_showEvent*/ E void q_QWidget_v_showEvent_set(void*self, void*d, CR f, DR r) { ((L_QWidget*)self)->h.set(5, d, f, r); }
/*@QWidget_v_dropEvent*/ E void q_QWidget_v_dropEvent(void*self, void*a0) { return ((L_QWidget*)self)->b_dropEvent(a0); }
/*@QWidget_v_dropEvent*/ E void q_QWidget_v_dropEvent_set(void*self, void*d, CR f, DR r) { ((L_QWidget*)self)->h.set(17, d, f, r); }
/*@QWidget_v_dragLeaveEvent*/ E void q_QWidget_v_dragLeaveEvent(void*self, void*a0) { return ((L_QWidget*)self)->b_dragLeaveEvent(a0); }
/*@QWidget_v_dragLeaveEvent*/ E void q_QWidget_v_dragLeaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QWidget*)self)->h.set(16, d, f, r); }
/*@QWidget_v_dragMoveEvent*/ E void q_QWidget_v_dragMoveEvent(void*self, void*a0) { return ((L_QWidget*)self)->b_dragMoveEvent(a0); }
/*@QWidget_v_dragMoveEvent*/ E void q_QWidget_v_dragMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QWidget*)self)->h.set(15, d, f, r); }
/*@QWidget_v_dragEnterEvent*/ E void q_QWidget_v_dragEnterEvent(void*self, void*a0) { return ((L_QWidget*)self)->b_dragEnterEvent(a0); }
/*@QWidget_v_dragEnterEvent*/ E void q_QWidget_v_dragEnterEvent_set(void*self, void*d, CR f, DR r) { ((L_QWidget*)self)->h.set(14, d, f, r); }
/*@QWidget_v_contextMenuEvent*/ E void q_QWidget_v_contextMenuEvent(void*self, void*a0) { return ((L_QWidget*)self)->b_contextMenuEvent(a0); }
/*@QWidget_v_contextMenuEvent*/ E void q_QWidget_v_contextMenuEvent_set(void*self, void*d, CR f, DR r) { ((L_QWidget*)self)->h.set(6, d, f, r); }
/*@QWidget_v_closeEvent*/ E void q_QWidget_v_closeEvent(void*self, void*a0) { return ((L_QWidget*)self)->b_closeEvent(a0); }
/*@QWidget_v_closeEvent*/ E void q_QWidget_v_closeEvent_set(void*self, void*d, CR f, DR r) { ((L_QWidget*)self)->h.set(4, d, f, r); }
/*@QWidget_v_resizeEvent*/ E void q_QWidget_v_resizeEvent(void*self, void*a0) { return ((L_QWidget*)self)->b_resizeEvent(a0); }
/*@QWidget_v_resizeEvent*/ E void q_QWidget_v_resizeEvent_set(void*self, void*d, CR f, DR r) { ((L_QWidget*)self)->h.set(3, d, f, r); }
/*@QWidget_v_moveEvent*/ E void q_QWidget_v_moveEvent(void*self, void*a0) { return ((L_QWidget*)self)->b_moveEvent(a0); }
/*@QWidget_v_moveEvent*/ E void q_QWidget_v_moveEvent_set(void*self, void*d, CR f, DR r) { ((L_QWidget*)self)->h.set(29, d, f, r); }
/*@QWidget_v_paintEvent*/ E void q_QWidget_v_paintEvent(void*self, void*a0) { return ((L_QWidget*)self)->b_paintEvent(a0); }
/*@QWidget_v_paintEvent*/ E void q_QWidget_v_paintEvent_set(void*self, void*d, CR f, DR r) { ((L_QWidget*)self)->h.set(8, d, f, r); }
/*@QWidget_v_leaveEvent*/ E void q_QWidget_v_leaveEvent(void*self, void*a0) { return ((L_QWidget*)self)->b_leaveEvent(a0); }
/*@QWidget_v_leaveEvent*/ E void q_QWidget_v_leaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QWidget*)self)->h.set(19, d, f, r); }
/*@QWidget_v_enterEvent*/ E void q_QWidget_v_enterEvent(void*self, void*a0) { return ((L_QWidget*)self)->b_enterEvent(a0); }
/*@QWidget_v_enterEvent*/ E void q_QWidget_v_enterEvent_set(void*self, void*d, CR f, DR r) { ((L_QWidget*)self)->h.set(18, d, f, r); }
/*@QWidget_v_keyPressEvent*/ E void q_QWidget_v_keyPressEvent(void*self, void*a0) { return ((L_QWidget*)self)->b_keyPressEvent(a0); }
/*@QWidget_v_keyPressEvent*/ E void q_QWidget_v_keyPressEvent_set(void*self, void*d, CR f, DR r) { ((L_QWidget*)self)->h.set(21, d, f, r); }
/*@QWidget_v_wheelEvent*/ E void q_QWidget_v_wheelEvent(void*self, void*a0) { return ((L_QWidget*)self)->b_wheelEvent(a0); }
/*@QWidget_v_wheelEvent*/ E void q_QWidget_v_wheelEvent_set(void*self, void*d, CR f, DR r) { ((L_QWidget*)self)->h.set(11, d, f, r); }
/*@QWidget_v_mouseMoveEvent*/ E void q_QWidget_v_mouseMoveEvent(void*self, void*a0) { return ((L_QWidget*)self)->b_mouseMoveEvent(a0); }
/*@QWidget_v_mouseMoveEvent*/ E void q_QWidget_v_mouseMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QWidget*)self)->h.set(9, d, f, r); }
/*@QWidget_v_mouseDoubleClickEvent*/ E void q_QWidget_v_mouseDoubleClickEvent(void*self, void*a0) { return ((L_QWidget*)self)->b_mouseDoubleClickEvent(a0); }
/*@QWidget_v_mouseDoubleClickEvent*/ E void q_QWidget_v_mouseDoubleClickEvent_set(void*self, void*d, CR f, DR r) { ((L_QWidget*)self)->h.set(23, d, f, r); }
/*@QWidget_v_mouseReleaseEvent*/ E void q_QWidget_v_mouseReleaseEvent(void*self, void*a0) { return ((L_QWidget*)self)->b_mouseReleaseEvent(a0); }
/*@QWidget_v_mouseReleaseEvent*/ E void q_QWidget_v_mouseReleaseEvent_set(void*self, void*d, CR f, DR r) { ((L_QWidget*)self)->h.set(22, d, f, r); }
/*@QWidget_v_mousePressEvent*/ E void q_QWidget_v_mousePressEvent(void*self, void*a0) { return ((L_QWidget*)self)->b_mousePressEvent(a0); }
/*@QWidget_v_mousePressEvent*/ E void q_QWidget_v_mousePressEvent_set(void*self, void*d, CR f, DR r) { ((L_QWidget*)self)->h.set(20, d, f, r); }
/*@QWidget_v_event*/ E int q_QWidget_v_event(void*self, void*a0) { return ((L_QWidget*)self)->b_event(a0); }
/*@QWidget_v_event*/ E void q_QWidget_v_event_set(void*self, void*d, CR f, DR r) { ((L_QWidget*)self)->h.set(25, d, f, r); }
/*@QWidget_v_minimumSizeHint*/ E void* q_QWidget_v_minimumSizeHint(void*self) { return ((L_QWidget*)self)->b_minimumSizeHint(); }
/*@QWidget_v_minimumSizeHint*/ E void q_QWidget_v_minimumSizeHint_set(void*self, void*d, CR f, DR r) { ((L_QWidget*)self)->h.set(13, d, f, r); }
/*@QWidget_v_sizeHint*/ E void* q_QWidget_v_sizeHint(void*self) { return ((L_QWidget*)self)->b_sizeHint(); }
/*@QWidget_v_sizeHint*/ E void q_QWidget_v_sizeHint_set(void*self, void*d, CR f, DR r) { ((L_QWidget*)self)->h.set(12, d, f, r); }
/*@QWidget_v_eventFilter*/ E int q_QWidget_v_eventFilter(void*self, void*a0, void*a1) { return ((L_QWidget*)self)->b_eventFilter(a0, a1); }
/*@QWidget_v_eventFilter*/ E void q_QWidget_v_eventFilter_set(void*self, void*d, CR f, DR r) { ((L_QWidget*)self)->h.set(0, d, f, r); }
/*@QAbstractButton_toggle*/ E void q_QAbstractButton_toggle(void*self) { ((QAbstractButton*)self)->toggle(); }
/*@QAbstractButton_click*/ E void q_QAbstractButton_click(void*self) { ((QAbstractButton*)self)->click(); }
/*@QAbstractButton_group*/ E void* q_QAbstractButton_group(void*self) { return reg((QObject*)(((QAbstractButton*)self)->group())); }
/*@QAbstractButton_isChecked*/ E int q_QAbstractButton_isChecked(void*self) { return ((QAbstractButton*)self)->isChecked()?1:0; }
/*@QAbstractButton_icon*/ E void* q_QAbstractButton_icon(void*self) { return new QIcon(((QAbstractButton*)self)->icon()); }
/*@QAbstractButton_text*/ E void* q_QAbstractButton_text(void*self) { return new QString(((QAbstractButton*)self)->text()); }
/*@QAbstractButton_setChecked*/ E void q_QAbstractButton_setChecked(void*self, int a0) { ((QAbstractButton*)self)->setChecked((a0!=0)); }
/*@QAbstractButton_setIconSize*/ E void q_QAbstractButton_setIconSize(void*self, void*a0) { ((QAbstractButton*)self)->setIconSize(*(QSize*)a0); }
/*@QAbstractButton_setDown*/ E void q_QAbstractButton_setDown(void*self, int a0) { ((QAbstractButton*)self)->setDown((a0!=0)); }
/*@QAbstractButton_setCheckable*/ E void q_QAbstractButton_setCheckable(void*self, int a0) { ((QAbstractButton*)self)->setCheckable((a0!=0)); }
/*@QAbstractButton_setShortcut*/ E void q_QAbstractButton_setShortcut(void*self, void*a0) { ((QAbstractButton*)self)->setShortcut(*(QKeySequence*)a0); }
/*@QAbstractButton_setIcon*/ E void q_QAbstractButton_setIcon(void*self, void*a0) { ((QAbstractButton*)self)->setIcon(*(QIcon*)a0); }
/*@QAbstractButton_setText*/ E void q_QAbstractButton_setText(void*self, const char*a0, size_t n0) { ((QAbstractButton*)self)->setText(QString::fromUtf8(a0,n0)); }
/*@QAbstractButton_on_toggled*/ E void q_QAbstractButton_on_toggled(void*self, void*ctx, void*d, CB f, DR r) { sig(((QAbstractButton*)self), (&QAbstractButton::toggled), ctx, mk1<bool>(d,f,r)); }
/*@QAbstractButton_on_clicked*/ E void q_QAbstractButton_on_clicked(void*self, void*ctx, void*d, CB f, DR r) { sig(((QAbstractButton*)self), (&QAbstractButton::clicked), ctx, mk1<bool>(d,f,r)); }
/*@QAbstractButton_on_pressed*/ E void q_QAbstractButton_on_pressed(void*self, void*ctx, void*d, CB f, DR r) { sig(((QAbstractButton*)self), (&QAbstractButton::pressed), ctx, mk0(d,f,r)); }
/*@QAbstractItemDelegate_sizeHint*/ E void* q_QAbstractItemDelegate_sizeHint(void*self, void*a0, void*a1) { return new QSize(((QAbstractItemDelegate*)self)->sizeHint(*(QStyleOptionViewItem*)a0, *(QModelIndex*)a1)); }
/*@QFrame_new*/ E void* q_QFrame_new() { return reg(new L_QFrame()); }
/*@QFrame_sizeHint*/ E void* q_QFrame_sizeHint(void*self) { return new QSize(((QFrame*)self)->sizeHint()); }
/*@QFrame_new_Widget*/ E void* q_QFrame_new_Widget(void*a0) { return reg(new L_QFrame((QWidget*)a0)); }
/*@QFrame_setFrameShape*/ E void q_QFrame_setFrameShape(void*self, long long a0) { ((QFrame*)self)->setFrameShape(static_cast<QFrame::Shape>(a0)); }
/*@QFrame_new_Widget_WindowType*/ E void* q_QFrame_new_Widget_WindowType(void*a0, long long a1) { return reg(new L_QFrame((QWidget*)a0, static_cast<Qt::WindowType>(a1))); }
/*@QFrame_v_changeEvent*/ E void q_QFrame_v_changeEvent(void*self, void*a0) { return ((L_QFrame*)self)->b_changeEvent(a0); }
/*@QFrame_v_changeEvent*/ E void q_QFrame_v_changeEvent_set(void*self, void*d, CR f, DR r) { ((L_QFrame*)self)->h.set(30, d, f, r); }
/*@QFrame_v_paintEvent*/ E void q_QFrame_v_paintEvent(void*self, void*a0) { return ((L_QFrame*)self)->b_paintEvent(a0); }
/*@QFrame_v_paintEvent*/ E void q_QFrame_v_paintEvent_set(void*self, void*d, CR f, DR r) { ((L_QFrame*)self)->h.set(8, d, f, r); }
/*@QFrame_v_event*/ E int q_QFrame_v_event(void*self, void*a0) { return ((L_QFrame*)self)->b_event(a0); }
/*@QFrame_v_event*/ E void q_QFrame_v_event_set(void*self, void*d, CR f, DR r) { ((L_QFrame*)self)->h.set(25, d, f, r); }
/*@QFrame_v_sizeHint*/ E void* q_QFrame_v_sizeHint(void*self) { return ((L_QFrame*)self)->b_sizeHint(); }
/*@QFrame_v_sizeHint*/ E void q_QFrame_v_sizeHint_set(void*self, void*d, CR f, DR r) { ((L_QFrame*)self)->h.set(12, d, f, r); }
/*@QFrame_v_hideEvent*/ E void q_QFrame_v_hideEvent(void*self, void*a0) { return ((L_QFrame*)self)->b_hideEvent(a0); }
/*@QFrame_v_hideEvent*/ E void q_QFrame_v_hideEvent_set(void*self, void*d, CR f, DR r) { ((L_QFrame*)self)->h.set(10, d, f, r); }
/*@QFrame_v_showEvent*/ E void q_QFrame_v_showEvent(void*self, void*a0) { return ((L_QFrame*)self)->b_showEvent(a0); }
/*@QFrame_v_showEvent*/ E void q_QFrame_v_showEvent_set(void*self, void*d, CR f, DR r) { ((L_QFrame*)self)->h.set(5, d, f, r); }
/*@QFrame_v_dropEvent*/ E void q_QFrame_v_dropEvent(void*self, void*a0) { return ((L_QFrame*)self)->b_dropEvent(a0); }
/*@QFrame_v_dropEvent*/ E void q_QFrame_v_dropEvent_set(void*self, void*d, CR f, DR r) { ((L_QFrame*)self)->h.set(17, d, f, r); }
/*@QFrame_v_dragLeaveEvent*/ E void q_QFrame_v_dragLeaveEvent(void*self, void*a0) { return ((L_QFrame*)self)->b_dragLeaveEvent(a0); }
/*@QFrame_v_dragLeaveEvent*/ E void q_QFrame_v_dragLeaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QFrame*)self)->h.set(16, d, f, r); }
/*@QFrame_v_dragMoveEvent*/ E void q_QFrame_v_dragMoveEvent(void*self, void*a0) { return ((L_QFrame*)self)->b_dragMoveEvent(a0); }
/*@QFrame_v_dragMoveEvent*/ E void q_QFrame_v_dragMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QFrame*)self)->h.set(15, d, f, r); }
/*@QFrame_v_dragEnterEvent*/ E void q_QFrame_v_dragEnterEvent(void*self, void*a0) { return ((L_QFrame*)self)->b_dragEnterEvent(a0); }
/*@QFrame_v_dragEnterEvent*/ E void q_QFrame_v_dragEnterEvent_set(void*self, void*d, CR f, DR r) { ((L_QFrame*)self)->h.set(14, d, f, r); }
/*@QFrame_v_contextMenuEvent*/ E void q_QFrame_v_contextMenuEvent(void*self, void*a0) { return ((L_QFrame*)self)->b_contextMenuEvent(a0); }
/*@QFrame_v_contextMenuEvent*/ E void q_QFrame_v_contextMenuEvent_set(void*self, void*d, CR f, DR r) { ((L_QFrame*)self)->h.set(6, d, f, r); }
/*@QFrame_v_closeEvent*/ E void q_QFrame_v_closeEvent(void*self, void*a0) { return ((L_QFrame*)self)->b_closeEvent(a0); }
/*@QFrame_v_closeEvent*/ E void q_QFrame_v_closeEvent_set(void*self, void*d, CR f, DR r) { ((L_QFrame*)self)->h.set(4, d, f, r); }
/*@QFrame_v_resizeEvent*/ E void q_QFrame_v_resizeEvent(void*self, void*a0) { return ((L_QFrame*)self)->b_resizeEvent(a0); }
/*@QFrame_v_resizeEvent*/ E void q_QFrame_v_resizeEvent_set(void*self, void*d, CR f, DR r) { ((L_QFrame*)self)->h.set(3, d, f, r); }
/*@QFrame_v_moveEvent*/ E void q_QFrame_v_moveEvent(void*self, void*a0) { return ((L_QFrame*)self)->b_moveEvent(a0); }
/*@QFrame_v_moveEvent*/ E void q_QFrame_v_moveEvent_set(void*self, void*d, CR f, DR r) { ((L_QFrame*)self)->h.set(29, d, f, r); }
/*@QFrame_v_leaveEvent*/ E void q_QFrame_v_leaveEvent(void*self, void*a0) { return ((L_QFrame*)self)->b_leaveEvent(a0); }
/*@QFrame_v_leaveEvent*/ E void q_QFrame_v_leaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QFrame*)self)->h.set(19, d, f, r); }
/*@QFrame_v_enterEvent*/ E void q_QFrame_v_enterEvent(void*self, void*a0) { return ((L_QFrame*)self)->b_enterEvent(a0); }
/*@QFrame_v_enterEvent*/ E void q_QFrame_v_enterEvent_set(void*self, void*d, CR f, DR r) { ((L_QFrame*)self)->h.set(18, d, f, r); }
/*@QFrame_v_keyPressEvent*/ E void q_QFrame_v_keyPressEvent(void*self, void*a0) { return ((L_QFrame*)self)->b_keyPressEvent(a0); }
/*@QFrame_v_keyPressEvent*/ E void q_QFrame_v_keyPressEvent_set(void*self, void*d, CR f, DR r) { ((L_QFrame*)self)->h.set(21, d, f, r); }
/*@QFrame_v_wheelEvent*/ E void q_QFrame_v_wheelEvent(void*self, void*a0) { return ((L_QFrame*)self)->b_wheelEvent(a0); }
/*@QFrame_v_wheelEvent*/ E void q_QFrame_v_wheelEvent_set(void*self, void*d, CR f, DR r) { ((L_QFrame*)self)->h.set(11, d, f, r); }
/*@QFrame_v_mouseMoveEvent*/ E void q_QFrame_v_mouseMoveEvent(void*self, void*a0) { return ((L_QFrame*)self)->b_mouseMoveEvent(a0); }
/*@QFrame_v_mouseMoveEvent*/ E void q_QFrame_v_mouseMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QFrame*)self)->h.set(9, d, f, r); }
/*@QFrame_v_mouseDoubleClickEvent*/ E void q_QFrame_v_mouseDoubleClickEvent(void*self, void*a0) { return ((L_QFrame*)self)->b_mouseDoubleClickEvent(a0); }
/*@QFrame_v_mouseDoubleClickEvent*/ E void q_QFrame_v_mouseDoubleClickEvent_set(void*self, void*d, CR f, DR r) { ((L_QFrame*)self)->h.set(23, d, f, r); }
/*@QFrame_v_mouseReleaseEvent*/ E void q_QFrame_v_mouseReleaseEvent(void*self, void*a0) { return ((L_QFrame*)self)->b_mouseReleaseEvent(a0); }
/*@QFrame_v_mouseReleaseEvent*/ E void q_QFrame_v_mouseReleaseEvent_set(void*self, void*d, CR f, DR r) { ((L_QFrame*)self)->h.set(22, d, f, r); }
/*@QFrame_v_mousePressEvent*/ E void q_QFrame_v_mousePressEvent(void*self, void*a0) { return ((L_QFrame*)self)->b_mousePressEvent(a0); }
/*@QFrame_v_mousePressEvent*/ E void q_QFrame_v_mousePressEvent_set(void*self, void*d, CR f, DR r) { ((L_QFrame*)self)->h.set(20, d, f, r); }
/*@QFrame_v_minimumSizeHint*/ E void* q_QFrame_v_minimumSizeHint(void*self) { return ((L_QFrame*)self)->b_minimumSizeHint(); }
/*@QFrame_v_minimumSizeHint*/ E void q_QFrame_v_minimumSizeHint_set(void*self, void*d, CR f, DR r) { ((L_QFrame*)self)->h.set(13, d, f, r); }
/*@QFrame_v_eventFilter*/ E int q_QFrame_v_eventFilter(void*self, void*a0, void*a1) { return ((L_QFrame*)self)->b_eventFilter(a0, a1); }
/*@QFrame_v_eventFilter*/ E void q_QFrame_v_eventFilter_set(void*self, void*d, CR f, DR r) { ((L_QFrame*)self)->h.set(0, d, f, r); }
/*@QAbstractScrollArea_new*/ E void* q_QAbstractScrollArea_new() { return reg(new QAbstractScrollArea()); }
/*@QAbstractScrollArea_sizeHint*/ E void* q_QAbstractScrollArea_sizeHint(void*self) { return new QSize(((QAbstractScrollArea*)self)->sizeHint()); }
/*@QAbstractScrollArea_minimumSizeHint*/ E void* q_QAbstractScrollArea_minimumSizeHint(void*self) { return new QSize(((QAbstractScrollArea*)self)->minimumSizeHint()); }
/*@QAbstractScrollArea_viewport*/ E void* q_QAbstractScrollArea_viewport(void*self) { return reg((QObject*)(((QAbstractScrollArea*)self)->viewport())); }
/*@QAbstractScrollArea_new_Widget*/ E void* q_QAbstractScrollArea_new_Widget(void*a0) { return reg(new QAbstractScrollArea((QWidget*)a0)); }
/*@QAbstractScrollArea_setSizeAdjustPolicy*/ E void q_QAbstractScrollArea_setSizeAdjustPolicy(void*self, long long a0) { ((QAbstractScrollArea*)self)->setSizeAdjustPolicy(static_cast<QAbstractScrollArea::SizeAdjustPolicy>(a0)); }
/*@QAbstractScrollArea_setHorizontalScrollBarPolicy*/ E void q_QAbstractScrollArea_setHorizontalScrollBarPolicy(void*self, long long a0) { ((QAbstractScrollArea*)self)->setHorizontalScrollBarPolicy(static_cast<Qt::ScrollBarPolicy>(a0)); }
/*@QAbstractScrollArea_setVerticalScrollBarPolicy*/ E void q_QAbstractScrollArea_setVerticalScrollBarPolicy(void*self, long long a0) { ((QAbstractScrollArea*)self)->setVerticalScrollBarPolicy(static_cast<Qt::ScrollBarPolicy>(a0)); }
/*@QAbstractItemView_update*/ E void q_QAbstractItemView_update(void*self) { ((QAbstractItemView*)self)->update(); }
/*@QAbstractItemView_clearSelection*/ E void q_QAbstractItemView_clearSelection(void*self) { ((QAbstractItemView*)self)->clearSelection(); }
/*@QAbstractItemView_selectAll*/ E void q_QAbstractItemView_selectAll(void*self) { ((QAbstractItemView*)self)->selectAll(); }
/*@QAbstractItemView_reset*/ E void q_QAbstractItemView_reset(void*self) { ((QAbstractItemView*)self)->reset(); }
/*@QAbstractItemView_currentIndex*/ E void* q_QAbstractItemView_currentIndex(void*self) { return new QModelIndex(((QAbstractItemView*)self)->currentIndex()); }
/*@QAbstractItemView_model*/ E void* q_QAbstractItemView_model(void*self) { return reg((QObject*)(((QAbstractItemView*)self)->model())); }
/*@QAbstractItemView_setDragDropMode*/ E void q_QAbstractItemView_setDragDropMode(void*self, long long a0) { ((QAbstractItemView*)self)->setDragDropMode(static_cast<QAbstractItemView::DragDropMode>(a0)); }
/*@QAbstractItemView_setVerticalScrollMode*/ E void q_QAbstractItemView_setVerticalScrollMode(void*self, long long a0) { ((QAbstractItemView*)self)->setVerticalScrollMode(static_cast<QAbstractItemView::ScrollMode>(a0)); }
/*@QAbstractItemView_update_ModelIndex*/ E void q_QAbstractItemView_update_ModelIndex(void*self, void*a0) { ((QAbstractItemView*)self)->update(*(QModelIndex*)a0); }
/*@QAbstractItemView_setCurrentIndex*/ E void q_QAbstractItemView_setCurrentIndex(void*self, void*a0) { ((QAbstractItemView*)self)->setCurrentIndex(*(QModelIndex*)a0); }
/*@QAbstractItemView_edit*/ E void q_QAbstractItemView_edit(void*self, void*a0) { ((QAbstractItemView*)self)->edit(*(QModelIndex*)a0); }
/*@QAbstractItemView_setTextElideMode*/ E void q_QAbstractItemView_setTextElideMode(void*self, long long a0) { ((QAbstractItemView*)self)->setTextElideMode(static_cast<Qt::TextElideMode>(a0)); }
/*@QAbstractItemView_setIconSize*/ E void q_QAbstractItemView_setIconSize(void*self, void*a0) { ((QAbstractItemView*)self)->setIconSize(*(QSize*)a0); }
/*@QAbstractItemView_setSelectionMode*/ E void q_QAbstractItemView_setSelectionMode(void*self, long long a0) { ((QAbstractItemView*)self)->setSelectionMode(static_cast<QAbstractItemView::SelectionMode>(a0)); }
/*@QAbstractItemView_setItemDelegate*/ E void q_QAbstractItemView_setItemDelegate(void*self, void*a0) { ((QAbstractItemView*)self)->setItemDelegate((QAbstractItemDelegate*)a0); }
/*@QAbstractItemView_on_activated*/ E void q_QAbstractItemView_on_activated(void*self, void*ctx, void*d, CB f, DR r) { sig(((QAbstractItemView*)self), (&QAbstractItemView::activated), ctx, mk1<const QModelIndex&>(d,f,r)); }
/*@QAbstractItemView_on_clicked*/ E void q_QAbstractItemView_on_clicked(void*self, void*ctx, void*d, CB f, DR r) { sig(((QAbstractItemView*)self), (&QAbstractItemView::clicked), ctx, mk1<const QModelIndex&>(d,f,r)); }
/*@QAbstractItemView_on_pressed*/ E void q_QAbstractItemView_on_pressed(void*self, void*ctx, void*d, CB f, DR r) { sig(((QAbstractItemView*)self), (&QAbstractItemView::pressed), ctx, mk1<const QModelIndex&>(d,f,r)); }
/*@QAbstractSlider_value*/ E long long q_QAbstractSlider_value(void*self) { return (long long)(((QAbstractSlider*)self)->value()); }
/*@QAbstractSlider_isSliderDown*/ E int q_QAbstractSlider_isSliderDown(void*self) { return ((QAbstractSlider*)self)->isSliderDown()?1:0; }
/*@QAbstractSlider_maximum*/ E long long q_QAbstractSlider_maximum(void*self) { return (long long)(((QAbstractSlider*)self)->maximum()); }
/*@QAbstractSlider_minimum*/ E long long q_QAbstractSlider_minimum(void*self) { return (long long)(((QAbstractSlider*)self)->minimum()); }
/*@QAbstractSlider_orientation*/ E long long q_QAbstractSlider_orientation(void*self) { return (long long)(((QAbstractSlider*)self)->orientation()); }
/*@QAbstractSlider_setOrientation*/ E void q_QAbstractSlider_setOrientation(void*self, long long a0) { ((QAbstractSlider*)self)->setOrientation(static_cast<Qt::Orientation>(a0)); }
/*@QAbstractSlider_setValue*/ E void q_QAbstractSlider_setValue(void*self, long long a0) { ((QAbstractSlider*)self)->setValue((int)a0); }
/*@QAbstractSlider_triggerAction*/ E void q_QAbstractSlider_triggerAction(void*self, long long a0) { ((QAbstractSlider*)self)->triggerAction(static_cast<QAbstractSlider::SliderAction>(a0)); }
/*@QAbstractSlider_setRange*/ E void q_QAbstractSlider_setRange(void*self, long long a0, long long a1) { ((QAbstractSlider*)self)->setRange((int)a0, (int)a1); }
/*@QAbstractSlider_on_sliderReleased*/ E void q_QAbstractSlider_on_sliderReleased(void*self, void*ctx, void*d, CB f, DR r) { sig(((QAbstractSlider*)self), (&QAbstractSlider::sliderReleased), ctx, mk0(d,f,r)); }
/*@QAbstractSlider_on_sliderMoved*/ E void q_QAbstractSlider_on_sliderMoved(void*self, void*ctx, void*d, CB f, DR r) { sig(((QAbstractSlider*)self), (&QAbstractSlider::sliderMoved), ctx, mk1<int>(d,f,r)); }
/*@QAbstractSlider_on_valueChanged*/ E void q_QAbstractSlider_on_valueChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QAbstractSlider*)self), (&QAbstractSlider::valueChanged), ctx, mk1<int>(d,f,r)); }
/*@QAbstractSpinBox_new*/ E void* q_QAbstractSpinBox_new() { return reg(new QAbstractSpinBox()); }
/*@QAbstractSpinBox_clear*/ E void q_QAbstractSpinBox_clear(void*self) { ((QAbstractSpinBox*)self)->clear(); }
/*@QAbstractSpinBox_selectAll*/ E void q_QAbstractSpinBox_selectAll(void*self) { ((QAbstractSpinBox*)self)->selectAll(); }
/*@QAbstractSpinBox_minimumSizeHint*/ E void* q_QAbstractSpinBox_minimumSizeHint(void*self) { return new QSize(((QAbstractSpinBox*)self)->minimumSizeHint()); }
/*@QAbstractSpinBox_sizeHint*/ E void* q_QAbstractSpinBox_sizeHint(void*self) { return new QSize(((QAbstractSpinBox*)self)->sizeHint()); }
/*@QAbstractSpinBox_alignment*/ E long long q_QAbstractSpinBox_alignment(void*self) { return (long long)(((QAbstractSpinBox*)self)->alignment()); }
/*@QAbstractSpinBox_text*/ E void* q_QAbstractSpinBox_text(void*self) { return new QString(((QAbstractSpinBox*)self)->text()); }
/*@QAbstractSpinBox_new_Widget*/ E void* q_QAbstractSpinBox_new_Widget(void*a0) { return reg(new QAbstractSpinBox((QWidget*)a0)); }
/*@QAbstractSpinBox_setAlignment*/ E void q_QAbstractSpinBox_setAlignment(void*self, long long a0) { ((QAbstractSpinBox*)self)->setAlignment(static_cast<Qt::AlignmentFlag>(a0)); }
/*@QAbstractSpinBox_setReadOnly*/ E void q_QAbstractSpinBox_setReadOnly(void*self, int a0) { ((QAbstractSpinBox*)self)->setReadOnly((a0!=0)); }
/*@QAbstractSpinBox_on_returnPressed*/ E void q_QAbstractSpinBox_on_returnPressed(void*self, void*ctx, void*d, CB f, DR r) { sig(((QAbstractSpinBox*)self), (&QAbstractSpinBox::returnPressed), ctx, mk0(d,f,r)); }
/*@QAbstractSpinBox_on_editingFinished*/ E void q_QAbstractSpinBox_on_editingFinished(void*self, void*ctx, void*d, CB f, DR r) { sig(((QAbstractSpinBox*)self), (&QAbstractSpinBox::editingFinished), ctx, mk0(d,f,r)); }
/*@QApplication_exec*/ E long long q_QApplication_exec() { return (long long)(QApplication::exec()); }
/*@QApplication_startDragDistance*/ E long long q_QApplication_startDragDistance() { return (long long)(QApplication::startDragDistance()); }
/*@QApplication_beep*/ E void q_QApplication_beep() { QApplication::beep(); }
/*@QApplication_activeWindow*/ E void* q_QApplication_activeWindow() { return reg((QObject*)(QApplication::activeWindow())); }
/*@QApplication_activePopupWidget*/ E void* q_QApplication_activePopupWidget() { return reg((QObject*)(QApplication::activePopupWidget())); }
/*@QApplication_topLevelWidgets*/ E void* q_QApplication_topLevelWidgets() { return packlist(QApplication::topLevelWidgets()); }
/*@QApplication_font*/ E void* q_QApplication_font() { return new QFont(QApplication::font()); }
/*@QApplication_palette*/ E void* q_QApplication_palette() { return new QPalette(QApplication::palette()); }
/*@QApplication_style*/ E void* q_QApplication_style() { return reg((QObject*)(QApplication::style())); }
/*@QApplication_setStyleSheet*/ E void q_QApplication_setStyleSheet(void*self, const char*a0, size_t n0) { ((QApplication*)self)->setStyleSheet(QString::fromUtf8(a0,n0)); }
/*@QApplication_setFont*/ E void q_QApplication_setFont(void*a0) { QApplication::setFont(*(QFont*)a0); }
/*@QApplication_font_Widget*/ E void* q_QApplication_font_Widget(void*a0) { return new QFont(QApplication::font((QWidget*)a0)); }
/*@QApplication_font_s*/ E void* q_QApplication_font_s(const char*a0, size_t n0) { return new QFont(QApplication::font(Str{QByteArray(a0,n0)})); }
/*@QApplication_palette_Widget*/ E void* q_QApplication_palette_Widget(void*a0) { return new QPalette(QApplication::palette((QWidget*)a0)); }
/*@QApplication_palette_s*/ E void* q_QApplication_palette_s(const char*a0, size_t n0) { return new QPalette(QApplication::palette(Str{QByteArray(a0,n0)})); }
/*@QApplication_setStyle*/ E void q_QApplication_setStyle(void*a0) { QApplication::setStyle((QStyle*)a0); }
/*@QApplication_setStyle_s*/ E void* q_QApplication_setStyle_s(const char*a0, size_t n0) { return reg((QObject*)(QApplication::setStyle(QString::fromUtf8(a0,n0)))); }
/*@QApplication_notify*/ E int q_QApplication_notify(void*self, void*a0, void*a1) { return ((QApplication*)self)->notify((QObject*)a0, (QEvent*)a1)?1:0; }
/*@QApplication_setFont_Font_s*/ E void q_QApplication_setFont_Font_s(void*a0, const char*a1, size_t n1) { QApplication::setFont(*(QFont*)a0, Str{QByteArray(a1,n1)}); }
/*@QApplication_on_focusChanged*/ E void q_QApplication_on_focusChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QApplication*)self), (&QApplication::focusChanged), ctx, mk2<QWidget*,QWidget*>(d,f,r)); }
/*@QLayoutItem_alignment*/ E long long q_QLayoutItem_alignment(void*self) { return (long long)(((QLayoutItem*)self)->alignment()); }
/*@QLayoutItem_layout*/ E void* q_QLayoutItem_layout(void*self) { return reg((QObject*)(((QLayoutItem*)self)->layout())); }
/*@QLayoutItem_widget*/ E void* q_QLayoutItem_widget(void*self) { return reg((QObject*)(((QLayoutItem*)self)->widget())); }
/*@QLayoutItem_isEmpty*/ E int q_QLayoutItem_isEmpty(void*self) { return ((QLayoutItem*)self)->isEmpty()?1:0; }
/*@QLayoutItem_geometry*/ E void* q_QLayoutItem_geometry(void*self) { return new QRect(((QLayoutItem*)self)->geometry()); }
/*@QLayoutItem_sizeHint*/ E void* q_QLayoutItem_sizeHint(void*self) { return new QSize(((QLayoutItem*)self)->sizeHint()); }
/*@QLayoutItem_setAlignment*/ E void q_QLayoutItem_setAlignment(void*self, long long a0) { ((QLayoutItem*)self)->setAlignment(static_cast<Qt::AlignmentFlag>(a0)); }
/*@QLayoutItem_setGeometry*/ E void q_QLayoutItem_setGeometry(void*self, void*a0) { ((QLayoutItem*)self)->setGeometry(*(QRect*)a0); }
/*@QLayoutItem_delete*/ E void q_QLayoutItem_delete(void*p) { delete (QLayoutItem*)p; }
/*@QLayout_contentsRect*/ E void* q_QLayout_contentsRect(void*self) { return new QRect(((QLayout*)self)->contentsRect()); }
/*@QLayout_isEnabled*/ E int q_QLayout_isEnabled(void*self) { return ((QLayout*)self)->isEnabled()?1:0; }
/*@QLayout_layout*/ E void* q_QLayout_layout(void*self) { return reg((QObject*)(((QLayout*)self)->layout())); }
/*@QLayout_isEmpty*/ E int q_QLayout_isEmpty(void*self) { return ((QLayout*)self)->isEmpty()?1:0; }
/*@QLayout_count*/ E long long q_QLayout_count(void*self) { return (long long)(((QLayout*)self)->count()); }
/*@QLayout_update*/ E void q_QLayout_update(void*self) { ((QLayout*)self)->update(); }
/*@QLayout_activate*/ E int q_QLayout_activate(void*self) { return ((QLayout*)self)->activate()?1:0; }
/*@QLayout_geometry*/ E void* q_QLayout_geometry(void*self) { return new QRect(((QLayout*)self)->geometry()); }
/*@QLayout_parentWidget*/ E void* q_QLayout_parentWidget(void*self) { return reg((QObject*)(((QLayout*)self)->parentWidget())); }
/*@QLayout_setEnabled*/ E void q_QLayout_setEnabled(void*self, int a0) { ((QLayout*)self)->setEnabled((a0!=0)); }
/*@QLayout_indexOf*/ E long long q_QLayout_indexOf(void*self, void*a0) { return (long long)(((QLayout*)self)->indexOf((QWidget*)a0)); }
/*@QLayout_indexOf_LayoutItem*/ E long long q_QLayout_indexOf_LayoutItem(void*self, void*a0) { return (long long)(((QLayout*)self)->indexOf((QLayoutItem*)a0)); }
/*@QLayout_takeAt*/ E void* q_QLayout_takeAt(void*self, long long a0) { return (void*)(((QLayout*)self)->takeAt((int)a0)); }
/*@QLayout_itemAt*/ E void* q_QLayout_itemAt(void*self, long long a0) { return (void*)(((QLayout*)self)->itemAt((int)a0)); }
/*@QLayout_setGeometry*/ E void q_QLayout_setGeometry(void*self, void*a0) { ((QLayout*)self)->setGeometry(*(QRect*)a0); }
/*@QLayout_removeItem*/ E void q_QLayout_removeItem(void*self, void*a0) { ((QLayout*)self)->removeItem((QLayoutItem*)a0); }
/*@QLayout_removeWidget*/ E void q_QLayout_removeWidget(void*self, void*a0) { ((QLayout*)self)->removeWidget((QWidget*)a0); }
/*@QLayout_addItem*/ E void q_QLayout_addItem(void*self, void*a0) { ((QLayout*)self)->addItem((QLayoutItem*)a0); }
/*@QLayout_addWidget*/ E void q_QLayout_addWidget(void*self, void*a0) { ((QLayout*)self)->addWidget((QWidget*)a0); }
/*@QLayout_setAlignment*/ E void q_QLayout_setAlignment(void*self, long long a0) { ((QLayout*)self)->setAlignment(static_cast<Qt::AlignmentFlag>(a0)); }
/*@QLayout_setSpacing*/ E void q_QLayout_setSpacing(void*self, long long a0) { ((QLayout*)self)->setSpacing((int)a0); }
/*@QLayout_setAlignment_Widget_AlignmentFlag*/ E int q_QLayout_setAlignment_Widget_AlignmentFlag(void*self, void*a0, long long a1) { return ((QLayout*)self)->setAlignment((QWidget*)a0, static_cast<Qt::AlignmentFlag>(a1))?1:0; }
/*@QLayout_setAlignment_Layout_AlignmentFlag*/ E int q_QLayout_setAlignment_Layout_AlignmentFlag(void*self, void*a0, long long a1) { return ((QLayout*)self)->setAlignment((QLayout*)a0, static_cast<Qt::AlignmentFlag>(a1))?1:0; }
/*@QLayout_setContentsMargins*/ E void q_QLayout_setContentsMargins(void*self, long long a0, long long a1, long long a2, long long a3) { ((QLayout*)self)->setContentsMargins((int)a0, (int)a1, (int)a2, (int)a3); }
/*@QBoxLayout_count*/ E long long q_QBoxLayout_count(void*self) { return (long long)(((QBoxLayout*)self)->count()); }
/*@QBoxLayout_sizeHint*/ E void* q_QBoxLayout_sizeHint(void*self) { return new QSize(((QBoxLayout*)self)->sizeHint()); }
/*@QBoxLayout_addStretch*/ E void q_QBoxLayout_addStretch(void*self) { ((QBoxLayout*)self)->addStretch(); }
/*@QBoxLayout_new*/ E void* q_QBoxLayout_new(long long a0) { return reg(new QBoxLayout(static_cast<QBoxLayout::Direction>(a0))); }
/*@QBoxLayout_setSpacing*/ E void q_QBoxLayout_setSpacing(void*self, long long a0) { ((QBoxLayout*)self)->setSpacing((int)a0); }
/*@QBoxLayout_setGeometry*/ E void q_QBoxLayout_setGeometry(void*self, void*a0) { ((QBoxLayout*)self)->setGeometry(*(QRect*)a0); }
/*@QBoxLayout_takeAt*/ E void* q_QBoxLayout_takeAt(void*self, long long a0) { return (void*)(((QBoxLayout*)self)->takeAt((int)a0)); }
/*@QBoxLayout_itemAt*/ E void* q_QBoxLayout_itemAt(void*self, long long a0) { return (void*)(((QBoxLayout*)self)->itemAt((int)a0)); }
/*@QBoxLayout_addItem*/ E void q_QBoxLayout_addItem(void*self, void*a0) { ((QBoxLayout*)self)->addItem((QLayoutItem*)a0); }
/*@QBoxLayout_addLayout*/ E void q_QBoxLayout_addLayout(void*self, void*a0) { ((QBoxLayout*)self)->addLayout((QLayout*)a0); }
/*@QBoxLayout_addWidget*/ E void q_QBoxLayout_addWidget(void*self, void*a0) { ((QBoxLayout*)self)->addWidget((QWidget*)a0); }
/*@QBoxLayout_addStretch_i*/ E void q_QBoxLayout_addStretch_i(void*self, long long a0) { ((QBoxLayout*)self)->addStretch((int)a0); }
/*@QBoxLayout_addSpacing*/ E void q_QBoxLayout_addSpacing(void*self, long long a0) { ((QBoxLayout*)self)->addSpacing((int)a0); }
/*@QBoxLayout_new_Direction_Widget*/ E void* q_QBoxLayout_new_Direction_Widget(long long a0, void*a1) { return reg(new QBoxLayout(static_cast<QBoxLayout::Direction>(a0), (QWidget*)a1)); }
/*@QBoxLayout_insertWidget*/ E void q_QBoxLayout_insertWidget(void*self, long long a0, void*a1) { ((QBoxLayout*)self)->insertWidget((int)a0, (QWidget*)a1); }
/*@QBoxLayout_addLayout_Layout_i*/ E void q_QBoxLayout_addLayout_Layout_i(void*self, void*a0, long long a1) { ((QBoxLayout*)self)->addLayout((QLayout*)a0, (int)a1); }
/*@QBoxLayout_addWidget_Widget_i*/ E void q_QBoxLayout_addWidget_Widget_i(void*self, void*a0, long long a1) { ((QBoxLayout*)self)->addWidget((QWidget*)a0, (int)a1); }
/*@QBoxLayout_insertWidget_i_Widget_i*/ E void q_QBoxLayout_insertWidget_i_Widget_i(void*self, long long a0, void*a1, long long a2) { ((QBoxLayout*)self)->insertWidget((int)a0, (QWidget*)a1, (int)a2); }
/*@QBoxLayout_addWidget_Widget_i_AlignmentFlag*/ E void q_QBoxLayout_addWidget_Widget_i_AlignmentFlag(void*self, void*a0, long long a1, long long a2) { ((QBoxLayout*)self)->addWidget((QWidget*)a0, (int)a1, static_cast<Qt::AlignmentFlag>(a2)); }
/*@QBoxLayout_insertWidget_i_Widget_i_AlignmentFlag*/ E void q_QBoxLayout_insertWidget_i_Widget_i_AlignmentFlag(void*self, long long a0, void*a1, long long a2, long long a3) { ((QBoxLayout*)self)->insertWidget((int)a0, (QWidget*)a1, (int)a2, static_cast<Qt::AlignmentFlag>(a3)); }
/*@QHBoxLayout_new*/ E void* q_QHBoxLayout_new() { return reg(new QHBoxLayout()); }
/*@QHBoxLayout_new_Widget*/ E void* q_QHBoxLayout_new_Widget(void*a0) { return reg(new QHBoxLayout((QWidget*)a0)); }
/*@QVBoxLayout_new*/ E void* q_QVBoxLayout_new() { return reg(new QVBoxLayout()); }
/*@QVBoxLayout_new_Widget*/ E void* q_QVBoxLayout_new_Widget(void*a0) { return reg(new QVBoxLayout((QWidget*)a0)); }
/*@QButtonGroup_new*/ E void* q_QButtonGroup_new() { return reg(new QButtonGroup()); }
/*@QButtonGroup_buttons*/ E void* q_QButtonGroup_buttons(void*self) { return packlist(((QButtonGroup*)self)->buttons()); }
/*@QButtonGroup_new_Object*/ E void* q_QButtonGroup_new_Object(void*a0) { return reg(new QButtonGroup((QObject*)a0)); }
/*@QButtonGroup_id*/ E long long q_QButtonGroup_id(void*self, void*a0) { return (long long)(((QButtonGroup*)self)->id((QAbstractButton*)a0)); }
/*@QButtonGroup_button*/ E void* q_QButtonGroup_button(void*self, long long a0) { return reg((QObject*)(((QButtonGroup*)self)->button((int)a0))); }
/*@QButtonGroup_removeButton*/ E void q_QButtonGroup_removeButton(void*self, void*a0) { ((QButtonGroup*)self)->removeButton((QAbstractButton*)a0); }
/*@QButtonGroup_addButton*/ E void q_QButtonGroup_addButton(void*self, void*a0) { ((QButtonGroup*)self)->addButton((QAbstractButton*)a0); }
/*@QButtonGroup_setExclusive*/ E void q_QButtonGroup_setExclusive(void*self, int a0) { ((QButtonGroup*)self)->setExclusive((a0!=0)); }
/*@QButtonGroup_addButton_AbstractButton_i*/ E void q_QButtonGroup_addButton_AbstractButton_i(void*self, void*a0, long long a1) { ((QButtonGroup*)self)->addButton((QAbstractButton*)a0, (int)a1); }
/*@QCheckBox_new*/ E void* q_QCheckBox_new() { return reg(new L_QCheckBox()); }
/*@QCheckBox_minimumSizeHint*/ E void* q_QCheckBox_minimumSizeHint(void*self) { return new QSize(((QCheckBox*)self)->minimumSizeHint()); }
/*@QCheckBox_checkState*/ E long long q_QCheckBox_checkState(void*self) { return (long long)(((QCheckBox*)self)->checkState()); }
/*@QCheckBox_sizeHint*/ E void* q_QCheckBox_sizeHint(void*self) { return new QSize(((QCheckBox*)self)->sizeHint()); }
/*@QCheckBox_new_Widget*/ E void* q_QCheckBox_new_Widget(void*a0) { return reg(new L_QCheckBox((QWidget*)a0)); }
/*@QCheckBox_new_s*/ E void* q_QCheckBox_new_s(const char*a0, size_t n0) { return reg(new L_QCheckBox(QString::fromUtf8(a0,n0))); }
/*@QCheckBox_setCheckState*/ E void q_QCheckBox_setCheckState(void*self, long long a0) { ((QCheckBox*)self)->setCheckState(static_cast<Qt::CheckState>(a0)); }
/*@QCheckBox_new_s_Widget*/ E void* q_QCheckBox_new_s_Widget(const char*a0, size_t n0, void*a1) { return reg(new L_QCheckBox(QString::fromUtf8(a0,n0), (QWidget*)a1)); }
/*@QCheckBox_on_stateChanged*/ E void q_QCheckBox_on_stateChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QCheckBox*)self), (&QCheckBox::stateChanged), ctx, mk1<int>(d,f,r)); }
/*@QCheckBox_v_mouseMoveEvent*/ E void q_QCheckBox_v_mouseMoveEvent(void*self, void*a0) { return ((L_QCheckBox*)self)->b_mouseMoveEvent(a0); }
/*@QCheckBox_v_mouseMoveEvent*/ E void q_QCheckBox_v_mouseMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QCheckBox*)self)->h.set(9, d, f, r); }
/*@QCheckBox_v_paintEvent*/ E void q_QCheckBox_v_paintEvent(void*self, void*a0) { return ((L_QCheckBox*)self)->b_paintEvent(a0); }
/*@QCheckBox_v_paintEvent*/ E void q_QCheckBox_v_paintEvent_set(void*self, void*d, CR f, DR r) { ((L_QCheckBox*)self)->h.set(8, d, f, r); }
/*@QCheckBox_v_event*/ E int q_QCheckBox_v_event(void*self, void*a0) { return ((L_QCheckBox*)self)->b_event(a0); }
/*@QCheckBox_v_event*/ E void q_QCheckBox_v_event_set(void*self, void*d, CR f, DR r) { ((L_QCheckBox*)self)->h.set(25, d, f, r); }
/*@QCheckBox_v_minimumSizeHint*/ E void* q_QCheckBox_v_minimumSizeHint(void*self) { return ((L_QCheckBox*)self)->b_minimumSizeHint(); }
/*@QCheckBox_v_minimumSizeHint*/ E void q_QCheckBox_v_minimumSizeHint_set(void*self, void*d, CR f, DR r) { ((L_QCheckBox*)self)->h.set(13, d, f, r); }
/*@QCheckBox_v_sizeHint*/ E void* q_QCheckBox_v_sizeHint(void*self) { return ((L_QCheckBox*)self)->b_sizeHint(); }
/*@QCheckBox_v_sizeHint*/ E void q_QCheckBox_v_sizeHint_set(void*self, void*d, CR f, DR r) { ((L_QCheckBox*)self)->h.set(12, d, f, r); }
/*@QCheckBox_v_changeEvent*/ E void q_QCheckBox_v_changeEvent(void*self, void*a0) { return ((L_QCheckBox*)self)->b_changeEvent(a0); }
/*@QCheckBox_v_changeEvent*/ E void q_QCheckBox_v_changeEvent_set(void*self, void*d, CR f, DR r) { ((L_QCheckBox*)self)->h.set(30, d, f, r); }
/*@QCheckBox_v_mouseReleaseEvent*/ E void q_QCheckBox_v_mouseReleaseEvent(void*self, void*a0) { return ((L_QCheckBox*)self)->b_mouseReleaseEvent(a0); }
/*@QCheckBox_v_mouseReleaseEvent*/ E void q_QCheckBox_v_mouseReleaseEvent_set(void*self, void*d, CR f, DR r) { ((L_QCheckBox*)self)->h.set(22, d, f, r); }
/*@QCheckBox_v_mousePressEvent*/ E void q_QCheckBox_v_mousePressEvent(void*self, void*a0) { return ((L_QCheckBox*)self)->b_mousePressEvent(a0); }
/*@QCheckBox_v_mousePressEvent*/ E void q_QCheckBox_v_mousePressEvent_set(void*self, void*d, CR f, DR r) { ((L_QCheckBox*)self)->h.set(20, d, f, r); }
/*@QCheckBox_v_keyPressEvent*/ E void q_QCheckBox_v_keyPressEvent(void*self, void*a0) { return ((L_QCheckBox*)self)->b_keyPressEvent(a0); }
/*@QCheckBox_v_keyPressEvent*/ E void q_QCheckBox_v_keyPressEvent_set(void*self, void*d, CR f, DR r) { ((L_QCheckBox*)self)->h.set(21, d, f, r); }
/*@QCheckBox_v_hideEvent*/ E void q_QCheckBox_v_hideEvent(void*self, void*a0) { return ((L_QCheckBox*)self)->b_hideEvent(a0); }
/*@QCheckBox_v_hideEvent*/ E void q_QCheckBox_v_hideEvent_set(void*self, void*d, CR f, DR r) { ((L_QCheckBox*)self)->h.set(10, d, f, r); }
/*@QCheckBox_v_showEvent*/ E void q_QCheckBox_v_showEvent(void*self, void*a0) { return ((L_QCheckBox*)self)->b_showEvent(a0); }
/*@QCheckBox_v_showEvent*/ E void q_QCheckBox_v_showEvent_set(void*self, void*d, CR f, DR r) { ((L_QCheckBox*)self)->h.set(5, d, f, r); }
/*@QCheckBox_v_dropEvent*/ E void q_QCheckBox_v_dropEvent(void*self, void*a0) { return ((L_QCheckBox*)self)->b_dropEvent(a0); }
/*@QCheckBox_v_dropEvent*/ E void q_QCheckBox_v_dropEvent_set(void*self, void*d, CR f, DR r) { ((L_QCheckBox*)self)->h.set(17, d, f, r); }
/*@QCheckBox_v_dragLeaveEvent*/ E void q_QCheckBox_v_dragLeaveEvent(void*self, void*a0) { return ((L_QCheckBox*)self)->b_dragLeaveEvent(a0); }
/*@QCheckBox_v_dragLeaveEvent*/ E void q_QCheckBox_v_dragLeaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QCheckBox*)self)->h.set(16, d, f, r); }
/*@QCheckBox_v_dragMoveEvent*/ E void q_QCheckBox_v_dragMoveEvent(void*self, void*a0) { return ((L_QCheckBox*)self)->b_dragMoveEvent(a0); }
/*@QCheckBox_v_dragMoveEvent*/ E void q_QCheckBox_v_dragMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QCheckBox*)self)->h.set(15, d, f, r); }
/*@QCheckBox_v_dragEnterEvent*/ E void q_QCheckBox_v_dragEnterEvent(void*self, void*a0) { return ((L_QCheckBox*)self)->b_dragEnterEvent(a0); }
/*@QCheckBox_v_dragEnterEvent*/ E void q_QCheckBox_v_dragEnterEvent_set(void*self, void*d, CR f, DR r) { ((L_QCheckBox*)self)->h.set(14, d, f, r); }
/*@QCheckBox_v_contextMenuEvent*/ E void q_QCheckBox_v_contextMenuEvent(void*self, void*a0) { return ((L_QCheckBox*)self)->b_contextMenuEvent(a0); }
/*@QCheckBox_v_contextMenuEvent*/ E void q_QCheckBox_v_contextMenuEvent_set(void*self, void*d, CR f, DR r) { ((L_QCheckBox*)self)->h.set(6, d, f, r); }
/*@QCheckBox_v_closeEvent*/ E void q_QCheckBox_v_closeEvent(void*self, void*a0) { return ((L_QCheckBox*)self)->b_closeEvent(a0); }
/*@QCheckBox_v_closeEvent*/ E void q_QCheckBox_v_closeEvent_set(void*self, void*d, CR f, DR r) { ((L_QCheckBox*)self)->h.set(4, d, f, r); }
/*@QCheckBox_v_resizeEvent*/ E void q_QCheckBox_v_resizeEvent(void*self, void*a0) { return ((L_QCheckBox*)self)->b_resizeEvent(a0); }
/*@QCheckBox_v_resizeEvent*/ E void q_QCheckBox_v_resizeEvent_set(void*self, void*d, CR f, DR r) { ((L_QCheckBox*)self)->h.set(3, d, f, r); }
/*@QCheckBox_v_moveEvent*/ E void q_QCheckBox_v_moveEvent(void*self, void*a0) { return ((L_QCheckBox*)self)->b_moveEvent(a0); }
/*@QCheckBox_v_moveEvent*/ E void q_QCheckBox_v_moveEvent_set(void*self, void*d, CR f, DR r) { ((L_QCheckBox*)self)->h.set(29, d, f, r); }
/*@QCheckBox_v_leaveEvent*/ E void q_QCheckBox_v_leaveEvent(void*self, void*a0) { return ((L_QCheckBox*)self)->b_leaveEvent(a0); }
/*@QCheckBox_v_leaveEvent*/ E void q_QCheckBox_v_leaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QCheckBox*)self)->h.set(19, d, f, r); }
/*@QCheckBox_v_enterEvent*/ E void q_QCheckBox_v_enterEvent(void*self, void*a0) { return ((L_QCheckBox*)self)->b_enterEvent(a0); }
/*@QCheckBox_v_enterEvent*/ E void q_QCheckBox_v_enterEvent_set(void*self, void*d, CR f, DR r) { ((L_QCheckBox*)self)->h.set(18, d, f, r); }
/*@QCheckBox_v_wheelEvent*/ E void q_QCheckBox_v_wheelEvent(void*self, void*a0) { return ((L_QCheckBox*)self)->b_wheelEvent(a0); }
/*@QCheckBox_v_wheelEvent*/ E void q_QCheckBox_v_wheelEvent_set(void*self, void*d, CR f, DR r) { ((L_QCheckBox*)self)->h.set(11, d, f, r); }
/*@QCheckBox_v_mouseDoubleClickEvent*/ E void q_QCheckBox_v_mouseDoubleClickEvent(void*self, void*a0) { return ((L_QCheckBox*)self)->b_mouseDoubleClickEvent(a0); }
/*@QCheckBox_v_mouseDoubleClickEvent*/ E void q_QCheckBox_v_mouseDoubleClickEvent_set(void*self, void*d, CR f, DR r) { ((L_QCheckBox*)self)->h.set(23, d, f, r); }
/*@QCheckBox_v_eventFilter*/ E int q_QCheckBox_v_eventFilter(void*self, void*a0, void*a1) { return ((L_QCheckBox*)self)->b_eventFilter(a0, a1); }
/*@QCheckBox_v_eventFilter*/ E void q_QCheckBox_v_eventFilter_set(void*self, void*d, CR f, DR r) { ((L_QCheckBox*)self)->h.set(0, d, f, r); }
/*@QDialog_new*/ E void* q_QDialog_new() { return reg(new L_QDialog()); }
/*@QDialog_open*/ E void q_QDialog_open(void*self) { ((QDialog*)self)->open(); }
/*@QDialog_reject*/ E void q_QDialog_reject(void*self) { ((QDialog*)self)->reject(); }
/*@QDialog_accept*/ E void q_QDialog_accept(void*self) { ((QDialog*)self)->accept(); }
/*@QDialog_exec*/ E long long q_QDialog_exec(void*self) { return (long long)(((QDialog*)self)->exec()); }
/*@QDialog_minimumSizeHint*/ E void* q_QDialog_minimumSizeHint(void*self) { return new QSize(((QDialog*)self)->minimumSizeHint()); }
/*@QDialog_sizeHint*/ E void* q_QDialog_sizeHint(void*self) { return new QSize(((QDialog*)self)->sizeHint()); }
/*@QDialog_result*/ E long long q_QDialog_result(void*self) { return (long long)(((QDialog*)self)->result()); }
/*@QDialog_new_Widget*/ E void* q_QDialog_new_Widget(void*a0) { return reg(new L_QDialog((QWidget*)a0)); }
/*@QDialog_done*/ E void q_QDialog_done(void*self, long long a0) { ((QDialog*)self)->done((int)a0); }
/*@QDialog_setModal*/ E void q_QDialog_setModal(void*self, int a0) { ((QDialog*)self)->setModal((a0!=0)); }
/*@QDialog_setVisible*/ E void q_QDialog_setVisible(void*self, int a0) { ((QDialog*)self)->setVisible((a0!=0)); }
/*@QDialog_new_Widget_WindowType*/ E void* q_QDialog_new_Widget_WindowType(void*a0, long long a1) { return reg(new L_QDialog((QWidget*)a0, static_cast<Qt::WindowType>(a1))); }
/*@QDialog_on_rejected*/ E void q_QDialog_on_rejected(void*self, void*ctx, void*d, CB f, DR r) { sig(((QDialog*)self), (&QDialog::rejected), ctx, mk0(d,f,r)); }
/*@QDialog_on_finished*/ E void q_QDialog_on_finished(void*self, void*ctx, void*d, CB f, DR r) { sig(((QDialog*)self), (&QDialog::finished), ctx, mk1<int>(d,f,r)); }
/*@QDialog_on_accepted*/ E void q_QDialog_on_accepted(void*self, void*ctx, void*d, CB f, DR r) { sig(((QDialog*)self), (&QDialog::accepted), ctx, mk0(d,f,r)); }
/*@QDialog_v_eventFilter*/ E int q_QDialog_v_eventFilter(void*self, void*a0, void*a1) { return ((L_QDialog*)self)->b_eventFilter(a0, a1); }
/*@QDialog_v_eventFilter*/ E void q_QDialog_v_eventFilter_set(void*self, void*d, CR f, DR r) { ((L_QDialog*)self)->h.set(0, d, f, r); }
/*@QDialog_v_contextMenuEvent*/ E void q_QDialog_v_contextMenuEvent(void*self, void*a0) { return ((L_QDialog*)self)->b_contextMenuEvent(a0); }
/*@QDialog_v_contextMenuEvent*/ E void q_QDialog_v_contextMenuEvent_set(void*self, void*d, CR f, DR r) { ((L_QDialog*)self)->h.set(6, d, f, r); }
/*@QDialog_v_resizeEvent*/ E void q_QDialog_v_resizeEvent(void*self, void*a0) { return ((L_QDialog*)self)->b_resizeEvent(a0); }
/*@QDialog_v_resizeEvent*/ E void q_QDialog_v_resizeEvent_set(void*self, void*d, CR f, DR r) { ((L_QDialog*)self)->h.set(3, d, f, r); }
/*@QDialog_v_showEvent*/ E void q_QDialog_v_showEvent(void*self, void*a0) { return ((L_QDialog*)self)->b_showEvent(a0); }
/*@QDialog_v_showEvent*/ E void q_QDialog_v_showEvent_set(void*self, void*d, CR f, DR r) { ((L_QDialog*)self)->h.set(5, d, f, r); }
/*@QDialog_v_closeEvent*/ E void q_QDialog_v_closeEvent(void*self, void*a0) { return ((L_QDialog*)self)->b_closeEvent(a0); }
/*@QDialog_v_closeEvent*/ E void q_QDialog_v_closeEvent_set(void*self, void*d, CR f, DR r) { ((L_QDialog*)self)->h.set(4, d, f, r); }
/*@QDialog_v_keyPressEvent*/ E void q_QDialog_v_keyPressEvent(void*self, void*a0) { return ((L_QDialog*)self)->b_keyPressEvent(a0); }
/*@QDialog_v_keyPressEvent*/ E void q_QDialog_v_keyPressEvent_set(void*self, void*d, CR f, DR r) { ((L_QDialog*)self)->h.set(21, d, f, r); }
/*@QDialog_v_done*/ E void q_QDialog_v_done(void*self, long long a0) { return ((L_QDialog*)self)->b_done(a0); }
/*@QDialog_v_done*/ E void q_QDialog_v_done_set(void*self, void*d, CR f, DR r) { ((L_QDialog*)self)->h.set(32, d, f, r); }
/*@QDialog_v_minimumSizeHint*/ E void* q_QDialog_v_minimumSizeHint(void*self) { return ((L_QDialog*)self)->b_minimumSizeHint(); }
/*@QDialog_v_minimumSizeHint*/ E void q_QDialog_v_minimumSizeHint_set(void*self, void*d, CR f, DR r) { ((L_QDialog*)self)->h.set(13, d, f, r); }
/*@QDialog_v_sizeHint*/ E void* q_QDialog_v_sizeHint(void*self) { return ((L_QDialog*)self)->b_sizeHint(); }
/*@QDialog_v_sizeHint*/ E void q_QDialog_v_sizeHint_set(void*self, void*d, CR f, DR r) { ((L_QDialog*)self)->h.set(12, d, f, r); }
/*@QDialog_v_changeEvent*/ E void q_QDialog_v_changeEvent(void*self, void*a0) { return ((L_QDialog*)self)->b_changeEvent(a0); }
/*@QDialog_v_changeEvent*/ E void q_QDialog_v_changeEvent_set(void*self, void*d, CR f, DR r) { ((L_QDialog*)self)->h.set(30, d, f, r); }
/*@QDialog_v_hideEvent*/ E void q_QDialog_v_hideEvent(void*self, void*a0) { return ((L_QDialog*)self)->b_hideEvent(a0); }
/*@QDialog_v_hideEvent*/ E void q_QDialog_v_hideEvent_set(void*self, void*d, CR f, DR r) { ((L_QDialog*)self)->h.set(10, d, f, r); }
/*@QDialog_v_dropEvent*/ E void q_QDialog_v_dropEvent(void*self, void*a0) { return ((L_QDialog*)self)->b_dropEvent(a0); }
/*@QDialog_v_dropEvent*/ E void q_QDialog_v_dropEvent_set(void*self, void*d, CR f, DR r) { ((L_QDialog*)self)->h.set(17, d, f, r); }
/*@QDialog_v_dragLeaveEvent*/ E void q_QDialog_v_dragLeaveEvent(void*self, void*a0) { return ((L_QDialog*)self)->b_dragLeaveEvent(a0); }
/*@QDialog_v_dragLeaveEvent*/ E void q_QDialog_v_dragLeaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QDialog*)self)->h.set(16, d, f, r); }
/*@QDialog_v_dragMoveEvent*/ E void q_QDialog_v_dragMoveEvent(void*self, void*a0) { return ((L_QDialog*)self)->b_dragMoveEvent(a0); }
/*@QDialog_v_dragMoveEvent*/ E void q_QDialog_v_dragMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QDialog*)self)->h.set(15, d, f, r); }
/*@QDialog_v_dragEnterEvent*/ E void q_QDialog_v_dragEnterEvent(void*self, void*a0) { return ((L_QDialog*)self)->b_dragEnterEvent(a0); }
/*@QDialog_v_dragEnterEvent*/ E void q_QDialog_v_dragEnterEvent_set(void*self, void*d, CR f, DR r) { ((L_QDialog*)self)->h.set(14, d, f, r); }
/*@QDialog_v_moveEvent*/ E void q_QDialog_v_moveEvent(void*self, void*a0) { return ((L_QDialog*)self)->b_moveEvent(a0); }
/*@QDialog_v_moveEvent*/ E void q_QDialog_v_moveEvent_set(void*self, void*d, CR f, DR r) { ((L_QDialog*)self)->h.set(29, d, f, r); }
/*@QDialog_v_paintEvent*/ E void q_QDialog_v_paintEvent(void*self, void*a0) { return ((L_QDialog*)self)->b_paintEvent(a0); }
/*@QDialog_v_paintEvent*/ E void q_QDialog_v_paintEvent_set(void*self, void*d, CR f, DR r) { ((L_QDialog*)self)->h.set(8, d, f, r); }
/*@QDialog_v_leaveEvent*/ E void q_QDialog_v_leaveEvent(void*self, void*a0) { return ((L_QDialog*)self)->b_leaveEvent(a0); }
/*@QDialog_v_leaveEvent*/ E void q_QDialog_v_leaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QDialog*)self)->h.set(19, d, f, r); }
/*@QDialog_v_enterEvent*/ E void q_QDialog_v_enterEvent(void*self, void*a0) { return ((L_QDialog*)self)->b_enterEvent(a0); }
/*@QDialog_v_enterEvent*/ E void q_QDialog_v_enterEvent_set(void*self, void*d, CR f, DR r) { ((L_QDialog*)self)->h.set(18, d, f, r); }
/*@QDialog_v_wheelEvent*/ E void q_QDialog_v_wheelEvent(void*self, void*a0) { return ((L_QDialog*)self)->b_wheelEvent(a0); }
/*@QDialog_v_wheelEvent*/ E void q_QDialog_v_wheelEvent_set(void*self, void*d, CR f, DR r) { ((L_QDialog*)self)->h.set(11, d, f, r); }
/*@QDialog_v_mouseMoveEvent*/ E void q_QDialog_v_mouseMoveEvent(void*self, void*a0) { return ((L_QDialog*)self)->b_mouseMoveEvent(a0); }
/*@QDialog_v_mouseMoveEvent*/ E void q_QDialog_v_mouseMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QDialog*)self)->h.set(9, d, f, r); }
/*@QDialog_v_mouseDoubleClickEvent*/ E void q_QDialog_v_mouseDoubleClickEvent(void*self, void*a0) { return ((L_QDialog*)self)->b_mouseDoubleClickEvent(a0); }
/*@QDialog_v_mouseDoubleClickEvent*/ E void q_QDialog_v_mouseDoubleClickEvent_set(void*self, void*d, CR f, DR r) { ((L_QDialog*)self)->h.set(23, d, f, r); }
/*@QDialog_v_mouseReleaseEvent*/ E void q_QDialog_v_mouseReleaseEvent(void*self, void*a0) { return ((L_QDialog*)self)->b_mouseReleaseEvent(a0); }
/*@QDialog_v_mouseReleaseEvent*/ E void q_QDialog_v_mouseReleaseEvent_set(void*self, void*d, CR f, DR r) { ((L_QDialog*)self)->h.set(22, d, f, r); }
/*@QDialog_v_mousePressEvent*/ E void q_QDialog_v_mousePressEvent(void*self, void*a0) { return ((L_QDialog*)self)->b_mousePressEvent(a0); }
/*@QDialog_v_mousePressEvent*/ E void q_QDialog_v_mousePressEvent_set(void*self, void*d, CR f, DR r) { ((L_QDialog*)self)->h.set(20, d, f, r); }
/*@QDialog_v_event*/ E int q_QDialog_v_event(void*self, void*a0) { return ((L_QDialog*)self)->b_event(a0); }
/*@QDialog_v_event*/ E void q_QDialog_v_event_set(void*self, void*d, CR f, DR r) { ((L_QDialog*)self)->h.set(25, d, f, r); }
/*@QComboBox_new*/ E void* q_QComboBox_new() { return reg(new L_QComboBox()); }
/*@QComboBox_placeholderText*/ E void* q_QComboBox_placeholderText(void*self) { return new QString(((QComboBox*)self)->placeholderText()); }
/*@QComboBox_currentData*/ E void* q_QComboBox_currentData(void*self) { return new QString(tojson(((QComboBox*)self)->currentData())); }
/*@QComboBox_clear*/ E void q_QComboBox_clear(void*self) { ((QComboBox*)self)->clear(); }
/*@QComboBox_minimumSizeHint*/ E void* q_QComboBox_minimumSizeHint(void*self) { return new QSize(((QComboBox*)self)->minimumSizeHint()); }
/*@QComboBox_sizeHint*/ E void* q_QComboBox_sizeHint(void*self) { return new QSize(((QComboBox*)self)->sizeHint()); }
/*@QComboBox_view*/ E void* q_QComboBox_view(void*self) { return reg((QObject*)(((QComboBox*)self)->view())); }
/*@QComboBox_currentText*/ E void* q_QComboBox_currentText(void*self) { return new QString(((QComboBox*)self)->currentText()); }
/*@QComboBox_currentIndex*/ E long long q_QComboBox_currentIndex(void*self) { return (long long)(((QComboBox*)self)->currentIndex()); }
/*@QComboBox_model*/ E void* q_QComboBox_model(void*self) { return reg((QObject*)(((QComboBox*)self)->model())); }
/*@QComboBox_count*/ E long long q_QComboBox_count(void*self) { return (long long)(((QComboBox*)self)->count()); }
/*@QComboBox_new_Widget*/ E void* q_QComboBox_new_Widget(void*a0) { return reg(new L_QComboBox((QWidget*)a0)); }
/*@QComboBox_setPlaceholderText*/ E void q_QComboBox_setPlaceholderText(void*self, const char*a0, size_t n0) { ((QComboBox*)self)->setPlaceholderText(QString::fromUtf8(a0,n0)); }
/*@QComboBox_currentData_i*/ E void* q_QComboBox_currentData_i(void*self, long long a0) { return new QString(tojson(((QComboBox*)self)->currentData((int)a0))); }
/*@QComboBox_setCurrentText*/ E void q_QComboBox_setCurrentText(void*self, const char*a0, size_t n0) { ((QComboBox*)self)->setCurrentText(QString::fromUtf8(a0,n0)); }
/*@QComboBox_removeItem*/ E void q_QComboBox_removeItem(void*self, long long a0) { ((QComboBox*)self)->removeItem((int)a0); }
/*@QComboBox_addItem*/ E void q_QComboBox_addItem(void*self, const char*a0, size_t n0) { ((QComboBox*)self)->addItem(QString::fromUtf8(a0,n0)); }
/*@QComboBox_addItems*/ E void q_QComboBox_addItems(void*self, const char*a0, size_t n0) { ((QComboBox*)self)->addItems(unlist(a0,n0)); }
/*@QComboBox_setCurrentIndex*/ E void q_QComboBox_setCurrentIndex(void*self, long long a0) { ((QComboBox*)self)->setCurrentIndex((int)a0); }
/*@QComboBox_setItemDelegate*/ E void q_QComboBox_setItemDelegate(void*self, void*a0) { ((QComboBox*)self)->setItemDelegate((QAbstractItemDelegate*)a0); }
/*@QComboBox_setIconSize*/ E void q_QComboBox_setIconSize(void*self, void*a0) { ((QComboBox*)self)->setIconSize(*(QSize*)a0); }
/*@QComboBox_setMinimumContentsLength*/ E void q_QComboBox_setMinimumContentsLength(void*self, long long a0) { ((QComboBox*)self)->setMinimumContentsLength((int)a0); }
/*@QComboBox_setSizeAdjustPolicy*/ E void q_QComboBox_setSizeAdjustPolicy(void*self, long long a0) { ((QComboBox*)self)->setSizeAdjustPolicy(static_cast<QComboBox::SizeAdjustPolicy>(a0)); }
/*@QComboBox_findData*/ E long long q_QComboBox_findData(void*self, const char*a0, size_t n0) { return (long long)(((QComboBox*)self)->findData(fromjson(a0,n0))); }
/*@QComboBox_findText*/ E long long q_QComboBox_findText(void*self, const char*a0, size_t n0) { return (long long)(((QComboBox*)self)->findText(QString::fromUtf8(a0,n0))); }
/*@QComboBox_addItem_s_v*/ E void q_QComboBox_addItem_s_v(void*self, const char*a0, size_t n0, const char*a1, size_t n1) { ((QComboBox*)self)->addItem(QString::fromUtf8(a0,n0), fromjson(a1,n1)); }
/*@QComboBox_addItem_Icon_s*/ E void q_QComboBox_addItem_Icon_s(void*self, void*a0, const char*a1, size_t n1) { ((QComboBox*)self)->addItem(*(QIcon*)a0, QString::fromUtf8(a1,n1)); }
/*@QComboBox_findData_v_i*/ E long long q_QComboBox_findData_v_i(void*self, const char*a0, size_t n0, long long a1) { return (long long)(((QComboBox*)self)->findData(fromjson(a0,n0), (int)a1)); }
/*@QComboBox_findText_s_MatchFlag*/ E long long q_QComboBox_findText_s_MatchFlag(void*self, const char*a0, size_t n0, long long a1) { return (long long)(((QComboBox*)self)->findText(QString::fromUtf8(a0,n0), static_cast<Qt::MatchFlag>(a1))); }
/*@QComboBox_addItem_Icon_s_v*/ E void q_QComboBox_addItem_Icon_s_v(void*self, void*a0, const char*a1, size_t n1, const char*a2, size_t n2) { ((QComboBox*)self)->addItem(*(QIcon*)a0, QString::fromUtf8(a1,n1), fromjson(a2,n2)); }
/*@QComboBox_findData_v_i_MatchFlag*/ E long long q_QComboBox_findData_v_i_MatchFlag(void*self, const char*a0, size_t n0, long long a1, long long a2) { return (long long)(((QComboBox*)self)->findData(fromjson(a0,n0), (int)a1, static_cast<Qt::MatchFlag>(a2))); }
/*@QComboBox_on_currentTextChanged*/ E void q_QComboBox_on_currentTextChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QComboBox*)self), (&QComboBox::currentTextChanged), ctx, mk1<const QString&>(d,f,r)); }
/*@QComboBox_on_currentIndexChanged*/ E void q_QComboBox_on_currentIndexChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QComboBox*)self), (&QComboBox::currentIndexChanged), ctx, mk1<int>(d,f,r)); }
/*@QComboBox_on_activated*/ E void q_QComboBox_on_activated(void*self, void*ctx, void*d, CB f, DR r) { sig(((QComboBox*)self), (&QComboBox::activated), ctx, mk1<int>(d,f,r)); }
/*@QComboBox_v_contextMenuEvent*/ E void q_QComboBox_v_contextMenuEvent(void*self, void*a0) { return ((L_QComboBox*)self)->b_contextMenuEvent(a0); }
/*@QComboBox_v_contextMenuEvent*/ E void q_QComboBox_v_contextMenuEvent_set(void*self, void*d, CR f, DR r) { ((L_QComboBox*)self)->h.set(6, d, f, r); }
/*@QComboBox_v_wheelEvent*/ E void q_QComboBox_v_wheelEvent(void*self, void*a0) { return ((L_QComboBox*)self)->b_wheelEvent(a0); }
/*@QComboBox_v_wheelEvent*/ E void q_QComboBox_v_wheelEvent_set(void*self, void*d, CR f, DR r) { ((L_QComboBox*)self)->h.set(11, d, f, r); }
/*@QComboBox_v_keyPressEvent*/ E void q_QComboBox_v_keyPressEvent(void*self, void*a0) { return ((L_QComboBox*)self)->b_keyPressEvent(a0); }
/*@QComboBox_v_keyPressEvent*/ E void q_QComboBox_v_keyPressEvent_set(void*self, void*d, CR f, DR r) { ((L_QComboBox*)self)->h.set(21, d, f, r); }
/*@QComboBox_v_mouseReleaseEvent*/ E void q_QComboBox_v_mouseReleaseEvent(void*self, void*a0) { return ((L_QComboBox*)self)->b_mouseReleaseEvent(a0); }
/*@QComboBox_v_mouseReleaseEvent*/ E void q_QComboBox_v_mouseReleaseEvent_set(void*self, void*d, CR f, DR r) { ((L_QComboBox*)self)->h.set(22, d, f, r); }
/*@QComboBox_v_mousePressEvent*/ E void q_QComboBox_v_mousePressEvent(void*self, void*a0) { return ((L_QComboBox*)self)->b_mousePressEvent(a0); }
/*@QComboBox_v_mousePressEvent*/ E void q_QComboBox_v_mousePressEvent_set(void*self, void*d, CR f, DR r) { ((L_QComboBox*)self)->h.set(20, d, f, r); }
/*@QComboBox_v_hideEvent*/ E void q_QComboBox_v_hideEvent(void*self, void*a0) { return ((L_QComboBox*)self)->b_hideEvent(a0); }
/*@QComboBox_v_hideEvent*/ E void q_QComboBox_v_hideEvent_set(void*self, void*d, CR f, DR r) { ((L_QComboBox*)self)->h.set(10, d, f, r); }
/*@QComboBox_v_showEvent*/ E void q_QComboBox_v_showEvent(void*self, void*a0) { return ((L_QComboBox*)self)->b_showEvent(a0); }
/*@QComboBox_v_showEvent*/ E void q_QComboBox_v_showEvent_set(void*self, void*d, CR f, DR r) { ((L_QComboBox*)self)->h.set(5, d, f, r); }
/*@QComboBox_v_paintEvent*/ E void q_QComboBox_v_paintEvent(void*self, void*a0) { return ((L_QComboBox*)self)->b_paintEvent(a0); }
/*@QComboBox_v_paintEvent*/ E void q_QComboBox_v_paintEvent_set(void*self, void*d, CR f, DR r) { ((L_QComboBox*)self)->h.set(8, d, f, r); }
/*@QComboBox_v_resizeEvent*/ E void q_QComboBox_v_resizeEvent(void*self, void*a0) { return ((L_QComboBox*)self)->b_resizeEvent(a0); }
/*@QComboBox_v_resizeEvent*/ E void q_QComboBox_v_resizeEvent_set(void*self, void*d, CR f, DR r) { ((L_QComboBox*)self)->h.set(3, d, f, r); }
/*@QComboBox_v_changeEvent*/ E void q_QComboBox_v_changeEvent(void*self, void*a0) { return ((L_QComboBox*)self)->b_changeEvent(a0); }
/*@QComboBox_v_changeEvent*/ E void q_QComboBox_v_changeEvent_set(void*self, void*d, CR f, DR r) { ((L_QComboBox*)self)->h.set(30, d, f, r); }
/*@QComboBox_v_event*/ E int q_QComboBox_v_event(void*self, void*a0) { return ((L_QComboBox*)self)->b_event(a0); }
/*@QComboBox_v_event*/ E void q_QComboBox_v_event_set(void*self, void*d, CR f, DR r) { ((L_QComboBox*)self)->h.set(25, d, f, r); }
/*@QComboBox_v_minimumSizeHint*/ E void* q_QComboBox_v_minimumSizeHint(void*self) { return ((L_QComboBox*)self)->b_minimumSizeHint(); }
/*@QComboBox_v_minimumSizeHint*/ E void q_QComboBox_v_minimumSizeHint_set(void*self, void*d, CR f, DR r) { ((L_QComboBox*)self)->h.set(13, d, f, r); }
/*@QComboBox_v_sizeHint*/ E void* q_QComboBox_v_sizeHint(void*self) { return ((L_QComboBox*)self)->b_sizeHint(); }
/*@QComboBox_v_sizeHint*/ E void q_QComboBox_v_sizeHint_set(void*self, void*d, CR f, DR r) { ((L_QComboBox*)self)->h.set(12, d, f, r); }
/*@QComboBox_v_dropEvent*/ E void q_QComboBox_v_dropEvent(void*self, void*a0) { return ((L_QComboBox*)self)->b_dropEvent(a0); }
/*@QComboBox_v_dropEvent*/ E void q_QComboBox_v_dropEvent_set(void*self, void*d, CR f, DR r) { ((L_QComboBox*)self)->h.set(17, d, f, r); }
/*@QComboBox_v_dragLeaveEvent*/ E void q_QComboBox_v_dragLeaveEvent(void*self, void*a0) { return ((L_QComboBox*)self)->b_dragLeaveEvent(a0); }
/*@QComboBox_v_dragLeaveEvent*/ E void q_QComboBox_v_dragLeaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QComboBox*)self)->h.set(16, d, f, r); }
/*@QComboBox_v_dragMoveEvent*/ E void q_QComboBox_v_dragMoveEvent(void*self, void*a0) { return ((L_QComboBox*)self)->b_dragMoveEvent(a0); }
/*@QComboBox_v_dragMoveEvent*/ E void q_QComboBox_v_dragMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QComboBox*)self)->h.set(15, d, f, r); }
/*@QComboBox_v_dragEnterEvent*/ E void q_QComboBox_v_dragEnterEvent(void*self, void*a0) { return ((L_QComboBox*)self)->b_dragEnterEvent(a0); }
/*@QComboBox_v_dragEnterEvent*/ E void q_QComboBox_v_dragEnterEvent_set(void*self, void*d, CR f, DR r) { ((L_QComboBox*)self)->h.set(14, d, f, r); }
/*@QComboBox_v_closeEvent*/ E void q_QComboBox_v_closeEvent(void*self, void*a0) { return ((L_QComboBox*)self)->b_closeEvent(a0); }
/*@QComboBox_v_closeEvent*/ E void q_QComboBox_v_closeEvent_set(void*self, void*d, CR f, DR r) { ((L_QComboBox*)self)->h.set(4, d, f, r); }
/*@QComboBox_v_moveEvent*/ E void q_QComboBox_v_moveEvent(void*self, void*a0) { return ((L_QComboBox*)self)->b_moveEvent(a0); }
/*@QComboBox_v_moveEvent*/ E void q_QComboBox_v_moveEvent_set(void*self, void*d, CR f, DR r) { ((L_QComboBox*)self)->h.set(29, d, f, r); }
/*@QComboBox_v_leaveEvent*/ E void q_QComboBox_v_leaveEvent(void*self, void*a0) { return ((L_QComboBox*)self)->b_leaveEvent(a0); }
/*@QComboBox_v_leaveEvent*/ E void q_QComboBox_v_leaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QComboBox*)self)->h.set(19, d, f, r); }
/*@QComboBox_v_enterEvent*/ E void q_QComboBox_v_enterEvent(void*self, void*a0) { return ((L_QComboBox*)self)->b_enterEvent(a0); }
/*@QComboBox_v_enterEvent*/ E void q_QComboBox_v_enterEvent_set(void*self, void*d, CR f, DR r) { ((L_QComboBox*)self)->h.set(18, d, f, r); }
/*@QComboBox_v_mouseMoveEvent*/ E void q_QComboBox_v_mouseMoveEvent(void*self, void*a0) { return ((L_QComboBox*)self)->b_mouseMoveEvent(a0); }
/*@QComboBox_v_mouseMoveEvent*/ E void q_QComboBox_v_mouseMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QComboBox*)self)->h.set(9, d, f, r); }
/*@QComboBox_v_mouseDoubleClickEvent*/ E void q_QComboBox_v_mouseDoubleClickEvent(void*self, void*a0) { return ((L_QComboBox*)self)->b_mouseDoubleClickEvent(a0); }
/*@QComboBox_v_mouseDoubleClickEvent*/ E void q_QComboBox_v_mouseDoubleClickEvent_set(void*self, void*d, CR f, DR r) { ((L_QComboBox*)self)->h.set(23, d, f, r); }
/*@QComboBox_v_eventFilter*/ E int q_QComboBox_v_eventFilter(void*self, void*a0, void*a1) { return ((L_QComboBox*)self)->b_eventFilter(a0, a1); }
/*@QComboBox_v_eventFilter*/ E void q_QComboBox_v_eventFilter_set(void*self, void*d, CR f, DR r) { ((L_QComboBox*)self)->h.set(0, d, f, r); }
/*@QPushButton_new*/ E void* q_QPushButton_new() { return reg(new L_QPushButton()); }
/*@QPushButton_menu*/ E void* q_QPushButton_menu(void*self) { return reg((QObject*)(((QPushButton*)self)->menu())); }
/*@QPushButton_minimumSizeHint*/ E void* q_QPushButton_minimumSizeHint(void*self) { return new QSize(((QPushButton*)self)->minimumSizeHint()); }
/*@QPushButton_sizeHint*/ E void* q_QPushButton_sizeHint(void*self) { return new QSize(((QPushButton*)self)->sizeHint()); }
/*@QPushButton_new_Widget*/ E void* q_QPushButton_new_Widget(void*a0) { return reg(new L_QPushButton((QWidget*)a0)); }
/*@QPushButton_new_s*/ E void* q_QPushButton_new_s(const char*a0, size_t n0) { return reg(new L_QPushButton(QString::fromUtf8(a0,n0))); }
/*@QPushButton_setMenu*/ E void q_QPushButton_setMenu(void*self, void*a0) { ((QPushButton*)self)->setMenu((QMenu*)a0); }
/*@QPushButton_new_s_Widget*/ E void* q_QPushButton_new_s_Widget(const char*a0, size_t n0, void*a1) { return reg(new L_QPushButton(QString::fromUtf8(a0,n0), (QWidget*)a1)); }
/*@QPushButton_new_Icon_s*/ E void* q_QPushButton_new_Icon_s(void*a0, const char*a1, size_t n1) { return reg(new L_QPushButton(*(QIcon*)a0, QString::fromUtf8(a1,n1))); }
/*@QPushButton_new_Icon_s_Widget*/ E void* q_QPushButton_new_Icon_s_Widget(void*a0, const char*a1, size_t n1, void*a2) { return reg(new L_QPushButton(*(QIcon*)a0, QString::fromUtf8(a1,n1), (QWidget*)a2)); }
/*@QPushButton_v_mouseMoveEvent*/ E void q_QPushButton_v_mouseMoveEvent(void*self, void*a0) { return ((L_QPushButton*)self)->b_mouseMoveEvent(a0); }
/*@QPushButton_v_mouseMoveEvent*/ E void q_QPushButton_v_mouseMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QPushButton*)self)->h.set(9, d, f, r); }
/*@QPushButton_v_keyPressEvent*/ E void q_QPushButton_v_keyPressEvent(void*self, void*a0) { return ((L_QPushButton*)self)->b_keyPressEvent(a0); }
/*@QPushButton_v_keyPressEvent*/ E void q_QPushButton_v_keyPressEvent_set(void*self, void*d, CR f, DR r) { ((L_QPushButton*)self)->h.set(21, d, f, r); }
/*@QPushButton_v_paintEvent*/ E void q_QPushButton_v_paintEvent(void*self, void*a0) { return ((L_QPushButton*)self)->b_paintEvent(a0); }
/*@QPushButton_v_paintEvent*/ E void q_QPushButton_v_paintEvent_set(void*self, void*d, CR f, DR r) { ((L_QPushButton*)self)->h.set(8, d, f, r); }
/*@QPushButton_v_event*/ E int q_QPushButton_v_event(void*self, void*a0) { return ((L_QPushButton*)self)->b_event(a0); }
/*@QPushButton_v_event*/ E void q_QPushButton_v_event_set(void*self, void*d, CR f, DR r) { ((L_QPushButton*)self)->h.set(25, d, f, r); }
/*@QPushButton_v_minimumSizeHint*/ E void* q_QPushButton_v_minimumSizeHint(void*self) { return ((L_QPushButton*)self)->b_minimumSizeHint(); }
/*@QPushButton_v_minimumSizeHint*/ E void q_QPushButton_v_minimumSizeHint_set(void*self, void*d, CR f, DR r) { ((L_QPushButton*)self)->h.set(13, d, f, r); }
/*@QPushButton_v_sizeHint*/ E void* q_QPushButton_v_sizeHint(void*self) { return ((L_QPushButton*)self)->b_sizeHint(); }
/*@QPushButton_v_sizeHint*/ E void q_QPushButton_v_sizeHint_set(void*self, void*d, CR f, DR r) { ((L_QPushButton*)self)->h.set(12, d, f, r); }
/*@QPushButton_v_changeEvent*/ E void q_QPushButton_v_changeEvent(void*self, void*a0) { return ((L_QPushButton*)self)->b_changeEvent(a0); }
/*@QPushButton_v_changeEvent*/ E void q_QPushButton_v_changeEvent_set(void*self, void*d, CR f, DR r) { ((L_QPushButton*)self)->h.set(30, d, f, r); }
/*@QPushButton_v_mouseReleaseEvent*/ E void q_QPushButton_v_mouseReleaseEvent(void*self, void*a0) { return ((L_QPushButton*)self)->b_mouseReleaseEvent(a0); }
/*@QPushButton_v_mouseReleaseEvent*/ E void q_QPushButton_v_mouseReleaseEvent_set(void*self, void*d, CR f, DR r) { ((L_QPushButton*)self)->h.set(22, d, f, r); }
/*@QPushButton_v_mousePressEvent*/ E void q_QPushButton_v_mousePressEvent(void*self, void*a0) { return ((L_QPushButton*)self)->b_mousePressEvent(a0); }
/*@QPushButton_v_mousePressEvent*/ E void q_QPushButton_v_mousePressEvent_set(void*self, void*d, CR f, DR r) { ((L_QPushButton*)self)->h.set(20, d, f, r); }
/*@QPushButton_v_hideEvent*/ E void q_QPushButton_v_hideEvent(void*self, void*a0) { return ((L_QPushButton*)self)->b_hideEvent(a0); }
/*@QPushButton_v_hideEvent*/ E void q_QPushButton_v_hideEvent_set(void*self, void*d, CR f, DR r) { ((L_QPushButton*)self)->h.set(10, d, f, r); }
/*@QPushButton_v_showEvent*/ E void q_QPushButton_v_showEvent(void*self, void*a0) { return ((L_QPushButton*)self)->b_showEvent(a0); }
/*@QPushButton_v_showEvent*/ E void q_QPushButton_v_showEvent_set(void*self, void*d, CR f, DR r) { ((L_QPushButton*)self)->h.set(5, d, f, r); }
/*@QPushButton_v_dropEvent*/ E void q_QPushButton_v_dropEvent(void*self, void*a0) { return ((L_QPushButton*)self)->b_dropEvent(a0); }
/*@QPushButton_v_dropEvent*/ E void q_QPushButton_v_dropEvent_set(void*self, void*d, CR f, DR r) { ((L_QPushButton*)self)->h.set(17, d, f, r); }
/*@QPushButton_v_dragLeaveEvent*/ E void q_QPushButton_v_dragLeaveEvent(void*self, void*a0) { return ((L_QPushButton*)self)->b_dragLeaveEvent(a0); }
/*@QPushButton_v_dragLeaveEvent*/ E void q_QPushButton_v_dragLeaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QPushButton*)self)->h.set(16, d, f, r); }
/*@QPushButton_v_dragMoveEvent*/ E void q_QPushButton_v_dragMoveEvent(void*self, void*a0) { return ((L_QPushButton*)self)->b_dragMoveEvent(a0); }
/*@QPushButton_v_dragMoveEvent*/ E void q_QPushButton_v_dragMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QPushButton*)self)->h.set(15, d, f, r); }
/*@QPushButton_v_dragEnterEvent*/ E void q_QPushButton_v_dragEnterEvent(void*self, void*a0) { return ((L_QPushButton*)self)->b_dragEnterEvent(a0); }
/*@QPushButton_v_dragEnterEvent*/ E void q_QPushButton_v_dragEnterEvent_set(void*self, void*d, CR f, DR r) { ((L_QPushButton*)self)->h.set(14, d, f, r); }
/*@QPushButton_v_contextMenuEvent*/ E void q_QPushButton_v_contextMenuEvent(void*self, void*a0) { return ((L_QPushButton*)self)->b_contextMenuEvent(a0); }
/*@QPushButton_v_contextMenuEvent*/ E void q_QPushButton_v_contextMenuEvent_set(void*self, void*d, CR f, DR r) { ((L_QPushButton*)self)->h.set(6, d, f, r); }
/*@QPushButton_v_closeEvent*/ E void q_QPushButton_v_closeEvent(void*self, void*a0) { return ((L_QPushButton*)self)->b_closeEvent(a0); }
/*@QPushButton_v_closeEvent*/ E void q_QPushButton_v_closeEvent_set(void*self, void*d, CR f, DR r) { ((L_QPushButton*)self)->h.set(4, d, f, r); }
/*@QPushButton_v_resizeEvent*/ E void q_QPushButton_v_resizeEvent(void*self, void*a0) { return ((L_QPushButton*)self)->b_resizeEvent(a0); }
/*@QPushButton_v_resizeEvent*/ E void q_QPushButton_v_resizeEvent_set(void*self, void*d, CR f, DR r) { ((L_QPushButton*)self)->h.set(3, d, f, r); }
/*@QPushButton_v_moveEvent*/ E void q_QPushButton_v_moveEvent(void*self, void*a0) { return ((L_QPushButton*)self)->b_moveEvent(a0); }
/*@QPushButton_v_moveEvent*/ E void q_QPushButton_v_moveEvent_set(void*self, void*d, CR f, DR r) { ((L_QPushButton*)self)->h.set(29, d, f, r); }
/*@QPushButton_v_leaveEvent*/ E void q_QPushButton_v_leaveEvent(void*self, void*a0) { return ((L_QPushButton*)self)->b_leaveEvent(a0); }
/*@QPushButton_v_leaveEvent*/ E void q_QPushButton_v_leaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QPushButton*)self)->h.set(19, d, f, r); }
/*@QPushButton_v_enterEvent*/ E void q_QPushButton_v_enterEvent(void*self, void*a0) { return ((L_QPushButton*)self)->b_enterEvent(a0); }
/*@QPushButton_v_enterEvent*/ E void q_QPushButton_v_enterEvent_set(void*self, void*d, CR f, DR r) { ((L_QPushButton*)self)->h.set(18, d, f, r); }
/*@QPushButton_v_wheelEvent*/ E void q_QPushButton_v_wheelEvent(void*self, void*a0) { return ((L_QPushButton*)self)->b_wheelEvent(a0); }
/*@QPushButton_v_wheelEvent*/ E void q_QPushButton_v_wheelEvent_set(void*self, void*d, CR f, DR r) { ((L_QPushButton*)self)->h.set(11, d, f, r); }
/*@QPushButton_v_mouseDoubleClickEvent*/ E void q_QPushButton_v_mouseDoubleClickEvent(void*self, void*a0) { return ((L_QPushButton*)self)->b_mouseDoubleClickEvent(a0); }
/*@QPushButton_v_mouseDoubleClickEvent*/ E void q_QPushButton_v_mouseDoubleClickEvent_set(void*self, void*d, CR f, DR r) { ((L_QPushButton*)self)->h.set(23, d, f, r); }
/*@QPushButton_v_eventFilter*/ E int q_QPushButton_v_eventFilter(void*self, void*a0, void*a1) { return ((L_QPushButton*)self)->b_eventFilter(a0, a1); }
/*@QPushButton_v_eventFilter*/ E void q_QPushButton_v_eventFilter_set(void*self, void*d, CR f, DR r) { ((L_QPushButton*)self)->h.set(0, d, f, r); }
/*@QStyle_name*/ E void* q_QStyle_name(void*self) { return new QString(((QStyle*)self)->name()); }
/*@QStyle_unpolish*/ E void q_QStyle_unpolish(void*self, void*a0) { ((QStyle*)self)->unpolish((QWidget*)a0); }
/*@QStyle_unpolish_Application*/ E void q_QStyle_unpolish_Application(void*self, void*a0) { ((QStyle*)self)->unpolish((QApplication*)a0); }
/*@QStyle_polish*/ E void q_QStyle_polish(void*self, void*a0) { ((QStyle*)self)->polish((QWidget*)a0); }
/*@QStyle_polish_Application*/ E void q_QStyle_polish_Application(void*self, void*a0) { ((QStyle*)self)->polish((QApplication*)a0); }
/*@QStyle_subElementRect*/ E void* q_QStyle_subElementRect(void*self, long long a0, void*a1) { return new QRect(((QStyle*)self)->subElementRect(static_cast<QStyle::SubElement>(a0), (QStyleOption*)a1)); }
/*@QStyle_subElementRect_SubElement_StyleOption_Widget*/ E void* q_QStyle_subElementRect_SubElement_StyleOption_Widget(void*self, long long a0, void*a1, void*a2) { return new QRect(((QStyle*)self)->subElementRect(static_cast<QStyle::SubElement>(a0), (QStyleOption*)a1, (QWidget*)a2)); }
/*@QDateTimeEdit_new*/ E void* q_QDateTimeEdit_new() { return reg(new QDateTimeEdit()); }
/*@QDateTimeEdit_clear*/ E void q_QDateTimeEdit_clear(void*self) { ((QDateTimeEdit*)self)->clear(); }
/*@QDateTimeEdit_sizeHint*/ E void* q_QDateTimeEdit_sizeHint(void*self) { return new QSize(((QDateTimeEdit*)self)->sizeHint()); }
/*@QDateTimeEdit_dateTime*/ E void* q_QDateTimeEdit_dateTime(void*self) { return new QDateTime(((QDateTimeEdit*)self)->dateTime()); }
/*@QDateTimeEdit_new_Widget*/ E void* q_QDateTimeEdit_new_Widget(void*a0) { return reg(new QDateTimeEdit((QWidget*)a0)); }
/*@QDateTimeEdit_new_DateTime*/ E void* q_QDateTimeEdit_new_DateTime(void*a0) { return reg(new QDateTimeEdit(*(QDateTime*)a0)); }
/*@QDateTimeEdit_setDateTime*/ E void q_QDateTimeEdit_setDateTime(void*self, void*a0) { ((QDateTimeEdit*)self)->setDateTime(*(QDateTime*)a0); }
/*@QDateTimeEdit_setCalendarPopup*/ E void q_QDateTimeEdit_setCalendarPopup(void*self, int a0) { ((QDateTimeEdit*)self)->setCalendarPopup((a0!=0)); }
/*@QDateTimeEdit_setDisplayFormat*/ E void q_QDateTimeEdit_setDisplayFormat(void*self, const char*a0, size_t n0) { ((QDateTimeEdit*)self)->setDisplayFormat(QString::fromUtf8(a0,n0)); }
/*@QDateTimeEdit_new_DateTime_Widget*/ E void* q_QDateTimeEdit_new_DateTime_Widget(void*a0, void*a1) { return reg(new QDateTimeEdit(*(QDateTime*)a0, (QWidget*)a1)); }
/*@QDateTimeEdit_on_dateTimeChanged*/ E void q_QDateTimeEdit_on_dateTimeChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QDateTimeEdit*)self), (&QDateTimeEdit::dateTimeChanged), ctx, mk1<const QDateTime&>(d,f,r)); }
/*@QDialogButtonBox_new*/ E void* q_QDialogButtonBox_new() { return reg(new QDialogButtonBox()); }
/*@QDialogButtonBox_buttons*/ E void* q_QDialogButtonBox_buttons(void*self) { return packlist(((QDialogButtonBox*)self)->buttons()); }
/*@QDialogButtonBox_clear*/ E void q_QDialogButtonBox_clear(void*self) { ((QDialogButtonBox*)self)->clear(); }
/*@QDialogButtonBox_orientation*/ E long long q_QDialogButtonBox_orientation(void*self) { return (long long)(((QDialogButtonBox*)self)->orientation()); }
/*@QDialogButtonBox_new_Widget*/ E void* q_QDialogButtonBox_new_Widget(void*a0) { return reg(new QDialogButtonBox((QWidget*)a0)); }
/*@QDialogButtonBox_new_Orientation*/ E void* q_QDialogButtonBox_new_Orientation(long long a0) { return reg(new QDialogButtonBox(static_cast<Qt::Orientation>(a0))); }
/*@QDialogButtonBox_new_StandardButton*/ E void* q_QDialogButtonBox_new_StandardButton(long long a0) { return reg(new QDialogButtonBox(static_cast<QDialogButtonBox::StandardButton>(a0))); }
/*@QDialogButtonBox_button*/ E void* q_QDialogButtonBox_button(void*self, long long a0) { return reg((QObject*)(((QDialogButtonBox*)self)->button(static_cast<QDialogButtonBox::StandardButton>(a0)))); }
/*@QDialogButtonBox_removeButton*/ E void q_QDialogButtonBox_removeButton(void*self, void*a0) { ((QDialogButtonBox*)self)->removeButton((QAbstractButton*)a0); }
/*@QDialogButtonBox_addButton*/ E void* q_QDialogButtonBox_addButton(void*self, long long a0) { return reg((QObject*)(((QDialogButtonBox*)self)->addButton(static_cast<QDialogButtonBox::StandardButton>(a0)))); }
/*@QDialogButtonBox_setOrientation*/ E void q_QDialogButtonBox_setOrientation(void*self, long long a0) { ((QDialogButtonBox*)self)->setOrientation(static_cast<Qt::Orientation>(a0)); }
/*@QDialogButtonBox_new_Orientation_Widget*/ E void* q_QDialogButtonBox_new_Orientation_Widget(long long a0, void*a1) { return reg(new QDialogButtonBox(static_cast<Qt::Orientation>(a0), (QWidget*)a1)); }
/*@QDialogButtonBox_new_StandardButton_Widget*/ E void* q_QDialogButtonBox_new_StandardButton_Widget(long long a0, void*a1) { return reg(new QDialogButtonBox(static_cast<QDialogButtonBox::StandardButton>(a0), (QWidget*)a1)); }
/*@QDialogButtonBox_new_StandardButton_Orientation*/ E void* q_QDialogButtonBox_new_StandardButton_Orientation(long long a0, long long a1) { return reg(new QDialogButtonBox(static_cast<QDialogButtonBox::StandardButton>(a0), static_cast<Qt::Orientation>(a1))); }
/*@QDialogButtonBox_addButton_AbstractButton_ButtonRole*/ E void q_QDialogButtonBox_addButton_AbstractButton_ButtonRole(void*self, void*a0, long long a1) { ((QDialogButtonBox*)self)->addButton((QAbstractButton*)a0, static_cast<QDialogButtonBox::ButtonRole>(a1)); }
/*@QDialogButtonBox_addButton_s_ButtonRole*/ E void* q_QDialogButtonBox_addButton_s_ButtonRole(void*self, const char*a0, size_t n0, long long a1) { return reg((QObject*)(((QDialogButtonBox*)self)->addButton(QString::fromUtf8(a0,n0), static_cast<QDialogButtonBox::ButtonRole>(a1)))); }
/*@QDialogButtonBox_new_StandardButton_Orientation_Widget*/ E void* q_QDialogButtonBox_new_StandardButton_Orientation_Widget(long long a0, long long a1, void*a2) { return reg(new QDialogButtonBox(static_cast<QDialogButtonBox::StandardButton>(a0), static_cast<Qt::Orientation>(a1), (QWidget*)a2)); }
/*@QDialogButtonBox_on_rejected*/ E void q_QDialogButtonBox_on_rejected(void*self, void*ctx, void*d, CB f, DR r) { sig(((QDialogButtonBox*)self), (&QDialogButtonBox::rejected), ctx, mk0(d,f,r)); }
/*@QDialogButtonBox_on_clicked*/ E void q_QDialogButtonBox_on_clicked(void*self, void*ctx, void*d, CB f, DR r) { sig(((QDialogButtonBox*)self), (&QDialogButtonBox::clicked), ctx, mk1<QAbstractButton*>(d,f,r)); }
/*@QDialogButtonBox_on_accepted*/ E void q_QDialogButtonBox_on_accepted(void*self, void*ctx, void*d, CB f, DR r) { sig(((QDialogButtonBox*)self), (&QDialogButtonBox::accepted), ctx, mk0(d,f,r)); }
/*@QFileDialog_new*/ E void* q_QFileDialog_new() { return reg(new QFileDialog()); }
/*@QFileDialog_open*/ E void q_QFileDialog_open(void*self) { ((QFileDialog*)self)->open(); }
/*@QFileDialog_getExistingDirectory*/ E void* q_QFileDialog_getExistingDirectory() { return new QString(QFileDialog::getExistingDirectory()); }
/*@QFileDialog_history*/ E void* q_QFileDialog_history(void*self) { return new QString(((QFileDialog*)self)->history().join(QChar(0))); }
/*@QFileDialog_new_Widget*/ E void* q_QFileDialog_new_Widget(void*a0) { return reg(new QFileDialog((QWidget*)a0)); }
/*@QFileDialog_setVisible*/ E void q_QFileDialog_setVisible(void*self, int a0) { ((QFileDialog*)self)->setVisible((a0!=0)); }
/*@QFileDialog_getExistingDirectory_Widget*/ E void* q_QFileDialog_getExistingDirectory_Widget(void*a0) { return new QString(QFileDialog::getExistingDirectory((QWidget*)a0)); }
/*@QFileDialog_setItemDelegate*/ E void q_QFileDialog_setItemDelegate(void*self, void*a0) { ((QFileDialog*)self)->setItemDelegate((QAbstractItemDelegate*)a0); }
/*@QFileDialog_setViewMode*/ E void q_QFileDialog_setViewMode(void*self, long long a0) { ((QFileDialog*)self)->setViewMode(static_cast<QFileDialog::ViewMode>(a0)); }
/*@QFileDialog_new_Widget_WindowType*/ E void* q_QFileDialog_new_Widget_WindowType(void*a0, long long a1) { return reg(new QFileDialog((QWidget*)a0, static_cast<Qt::WindowType>(a1))); }
/*@QFileDialog_new_Widget_s*/ E void* q_QFileDialog_new_Widget_s(void*a0, const char*a1, size_t n1) { return reg(new QFileDialog((QWidget*)a0, QString::fromUtf8(a1,n1))); }
/*@QFileDialog_getExistingDirectory_Widget_s*/ E void* q_QFileDialog_getExistingDirectory_Widget_s(void*a0, const char*a1, size_t n1) { return new QString(QFileDialog::getExistingDirectory((QWidget*)a0, QString::fromUtf8(a1,n1))); }
/*@QFileDialog_new_Widget_s_s*/ E void* q_QFileDialog_new_Widget_s_s(void*a0, const char*a1, size_t n1, const char*a2, size_t n2) { return reg(new QFileDialog((QWidget*)a0, QString::fromUtf8(a1,n1), QString::fromUtf8(a2,n2))); }
/*@QFileDialog_getExistingDirectory_Widget_s_s*/ E void* q_QFileDialog_getExistingDirectory_Widget_s_s(void*a0, const char*a1, size_t n1, const char*a2, size_t n2) { return new QString(QFileDialog::getExistingDirectory((QWidget*)a0, QString::fromUtf8(a1,n1), QString::fromUtf8(a2,n2))); }
/*@QFileDialog_new_Widget_s_s_s*/ E void* q_QFileDialog_new_Widget_s_s_s(void*a0, const char*a1, size_t n1, const char*a2, size_t n2, const char*a3, size_t n3) { return reg(new QFileDialog((QWidget*)a0, QString::fromUtf8(a1,n1), QString::fromUtf8(a2,n2), QString::fromUtf8(a3,n3))); }
/*@QFileDialog_getExistingDirectory_Widget_s_s_Option*/ E void* q_QFileDialog_getExistingDirectory_Widget_s_s_Option(void*a0, const char*a1, size_t n1, const char*a2, size_t n2, long long a3) { return new QString(QFileDialog::getExistingDirectory((QWidget*)a0, QString::fromUtf8(a1,n1), QString::fromUtf8(a2,n2), static_cast<QFileDialog::Option>(a3))); }
/*@QFileDialog_on_currentChanged*/ E void q_QFileDialog_on_currentChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QFileDialog*)self), (&QFileDialog::currentChanged), ctx, mk1<const QString&>(d,f,r)); }
/*@QFileIconProvider_new*/ E void* q_QFileIconProvider_new() { return new QFileIconProvider(); }
/*@QFileIconProvider_icon*/ E void* q_QFileIconProvider_icon(void*self, long long a0) { return new QIcon(((QFileIconProvider*)self)->icon(static_cast<QAbstractFileIconProvider::IconType>(a0))); }
/*@QFileIconProvider_icon_FileInfo*/ E void* q_QFileIconProvider_icon_FileInfo(void*self, void*a0) { return new QIcon(((QFileIconProvider*)self)->icon(*(QFileInfo*)a0)); }
/*@QFileIconProvider_delete*/ E void q_QFileIconProvider_delete(void*p) { delete (QFileIconProvider*)p; }
/*@QGraphicsEffect_update*/ E void q_QGraphicsEffect_update(void*self) { ((QGraphicsEffect*)self)->update(); }
/*@QGraphicsEffect_isEnabled*/ E int q_QGraphicsEffect_isEnabled(void*self) { return ((QGraphicsEffect*)self)->isEnabled()?1:0; }
/*@QGraphicsEffect_setEnabled*/ E void q_QGraphicsEffect_setEnabled(void*self, int a0) { ((QGraphicsEffect*)self)->setEnabled((a0!=0)); }
/*@QGraphicsDropShadowEffect_new*/ E void* q_QGraphicsDropShadowEffect_new() { return reg(new QGraphicsDropShadowEffect()); }
/*@QGraphicsDropShadowEffect_color*/ E void* q_QGraphicsDropShadowEffect_color(void*self) { return new QColor(((QGraphicsDropShadowEffect*)self)->color()); }
/*@QGraphicsDropShadowEffect_new_Object*/ E void* q_QGraphicsDropShadowEffect_new_Object(void*a0) { return reg(new QGraphicsDropShadowEffect((QObject*)a0)); }
/*@QGraphicsDropShadowEffect_setColor*/ E void q_QGraphicsDropShadowEffect_setColor(void*self, void*a0) { ((QGraphicsDropShadowEffect*)self)->setColor(*(QColor*)a0); }
/*@QGraphicsDropShadowEffect_setBlurRadius*/ E void q_QGraphicsDropShadowEffect_setBlurRadius(void*self, double a0) { ((QGraphicsDropShadowEffect*)self)->setBlurRadius(a0); }
/*@QGraphicsDropShadowEffect_setOffset*/ E void q_QGraphicsDropShadowEffect_setOffset(void*self, void*a0) { ((QGraphicsDropShadowEffect*)self)->setOffset(*(QPointF*)a0); }
/*@QGraphicsDropShadowEffect_setOffset_f*/ E void q_QGraphicsDropShadowEffect_setOffset_f(void*self, double a0) { ((QGraphicsDropShadowEffect*)self)->setOffset(a0); }
/*@QGraphicsDropShadowEffect_setOffset_f_f*/ E void q_QGraphicsDropShadowEffect_setOffset_f_f(void*self, double a0, double a1) { ((QGraphicsDropShadowEffect*)self)->setOffset(a0, a1); }
/*@QGraphicsOpacityEffect_new*/ E void* q_QGraphicsOpacityEffect_new() { return reg(new QGraphicsOpacityEffect()); }
/*@QGraphicsOpacityEffect_new_Object*/ E void* q_QGraphicsOpacityEffect_new_Object(void*a0) { return reg(new QGraphicsOpacityEffect((QObject*)a0)); }
/*@QGraphicsOpacityEffect_setOpacity*/ E void q_QGraphicsOpacityEffect_setOpacity(void*self, double a0) { ((QGraphicsOpacityEffect*)self)->setOpacity(a0); }
/*@QGridLayout_new*/ E void* q_QGridLayout_new() { return reg(new QGridLayout()); }
/*@QGridLayout_count*/ E long long q_QGridLayout_count(void*self) { return (long long)(((QGridLayout*)self)->count()); }
/*@QGridLayout_rowCount*/ E long long q_QGridLayout_rowCount(void*self) { return (long long)(((QGridLayout*)self)->rowCount()); }
/*@QGridLayout_sizeHint*/ E void* q_QGridLayout_sizeHint(void*self) { return new QSize(((QGridLayout*)self)->sizeHint()); }
/*@QGridLayout_new_Widget*/ E void* q_QGridLayout_new_Widget(void*a0) { return reg(new QGridLayout((QWidget*)a0)); }
/*@QGridLayout_setSpacing*/ E void q_QGridLayout_setSpacing(void*self, long long a0) { ((QGridLayout*)self)->setSpacing((int)a0); }
/*@QGridLayout_setVerticalSpacing*/ E void q_QGridLayout_setVerticalSpacing(void*self, long long a0) { ((QGridLayout*)self)->setVerticalSpacing((int)a0); }
/*@QGridLayout_setHorizontalSpacing*/ E void q_QGridLayout_setHorizontalSpacing(void*self, long long a0) { ((QGridLayout*)self)->setHorizontalSpacing((int)a0); }
/*@QGridLayout_setGeometry*/ E void q_QGridLayout_setGeometry(void*self, void*a0) { ((QGridLayout*)self)->setGeometry(*(QRect*)a0); }
/*@QGridLayout_takeAt*/ E void* q_QGridLayout_takeAt(void*self, long long a0) { return (void*)(((QGridLayout*)self)->takeAt((int)a0)); }
/*@QGridLayout_itemAt*/ E void* q_QGridLayout_itemAt(void*self, long long a0) { return (void*)(((QGridLayout*)self)->itemAt((int)a0)); }
/*@QGridLayout_addWidget*/ E void q_QGridLayout_addWidget(void*self, void*a0) { ((QGridLayout*)self)->addWidget((QWidget*)a0); }
/*@QGridLayout_setColumnStretch*/ E void q_QGridLayout_setColumnStretch(void*self, long long a0, long long a1) { ((QGridLayout*)self)->setColumnStretch((int)a0, (int)a1); }
/*@QGridLayout_addItem*/ E void q_QGridLayout_addItem(void*self, void*a0, long long a1, long long a2) { ((QGridLayout*)self)->addItem((QLayoutItem*)a0, (int)a1, (int)a2); }
/*@QGridLayout_addLayout*/ E void q_QGridLayout_addLayout(void*self, void*a0, long long a1, long long a2) { ((QGridLayout*)self)->addLayout((QLayout*)a0, (int)a1, (int)a2); }
/*@QGridLayout_addWidget_Widget_i_i*/ E void q_QGridLayout_addWidget_Widget_i_i(void*self, void*a0, long long a1, long long a2) { ((QGridLayout*)self)->addWidget((QWidget*)a0, (int)a1, (int)a2); }
/*@QGridLayout_addItem_LayoutItem_i_i_i*/ E void q_QGridLayout_addItem_LayoutItem_i_i_i(void*self, void*a0, long long a1, long long a2, long long a3) { ((QGridLayout*)self)->addItem((QLayoutItem*)a0, (int)a1, (int)a2, (int)a3); }
/*@QGridLayout_addLayout_Layout_i_i_AlignmentFlag*/ E void q_QGridLayout_addLayout_Layout_i_i_AlignmentFlag(void*self, void*a0, long long a1, long long a2, long long a3) { ((QGridLayout*)self)->addLayout((QLayout*)a0, (int)a1, (int)a2, static_cast<Qt::AlignmentFlag>(a3)); }
/*@QGridLayout_addWidget_Widget_i_i_AlignmentFlag*/ E void q_QGridLayout_addWidget_Widget_i_i_AlignmentFlag(void*self, void*a0, long long a1, long long a2, long long a3) { ((QGridLayout*)self)->addWidget((QWidget*)a0, (int)a1, (int)a2, static_cast<Qt::AlignmentFlag>(a3)); }
/*@QGridLayout_addItem_LayoutItem_i_i_i_i*/ E void q_QGridLayout_addItem_LayoutItem_i_i_i_i(void*self, void*a0, long long a1, long long a2, long long a3, long long a4) { ((QGridLayout*)self)->addItem((QLayoutItem*)a0, (int)a1, (int)a2, (int)a3, (int)a4); }
/*@QGridLayout_addLayout_Layout_i_i_i_i*/ E void q_QGridLayout_addLayout_Layout_i_i_i_i(void*self, void*a0, long long a1, long long a2, long long a3, long long a4) { ((QGridLayout*)self)->addLayout((QLayout*)a0, (int)a1, (int)a2, (int)a3, (int)a4); }
/*@QGridLayout_addWidget_Widget_i_i_i_i*/ E void q_QGridLayout_addWidget_Widget_i_i_i_i(void*self, void*a0, long long a1, long long a2, long long a3, long long a4) { ((QGridLayout*)self)->addWidget((QWidget*)a0, (int)a1, (int)a2, (int)a3, (int)a4); }
/*@QGridLayout_addItem_LayoutItem_i_i_i_i_AlignmentFlag*/ E void q_QGridLayout_addItem_LayoutItem_i_i_i_i_AlignmentFlag(void*self, void*a0, long long a1, long long a2, long long a3, long long a4, long long a5) { ((QGridLayout*)self)->addItem((QLayoutItem*)a0, (int)a1, (int)a2, (int)a3, (int)a4, static_cast<Qt::AlignmentFlag>(a5)); }
/*@QGridLayout_addLayout_Layout_i_i_i_i_AlignmentFlag*/ E void q_QGridLayout_addLayout_Layout_i_i_i_i_AlignmentFlag(void*self, void*a0, long long a1, long long a2, long long a3, long long a4, long long a5) { ((QGridLayout*)self)->addLayout((QLayout*)a0, (int)a1, (int)a2, (int)a3, (int)a4, static_cast<Qt::AlignmentFlag>(a5)); }
/*@QGridLayout_addWidget_Widget_i_i_i_i_AlignmentFlag*/ E void q_QGridLayout_addWidget_Widget_i_i_i_i_AlignmentFlag(void*self, void*a0, long long a1, long long a2, long long a3, long long a4, long long a5) { ((QGridLayout*)self)->addWidget((QWidget*)a0, (int)a1, (int)a2, (int)a3, (int)a4, static_cast<Qt::AlignmentFlag>(a5)); }
/*@QHeaderView_reset*/ E void q_QHeaderView_reset(void*self) { ((QHeaderView*)self)->reset(); }
/*@QHeaderView_count*/ E long long q_QHeaderView_count(void*self) { return (long long)(((QHeaderView*)self)->count()); }
/*@QHeaderView_sizeHint*/ E void* q_QHeaderView_sizeHint(void*self) { return new QSize(((QHeaderView*)self)->sizeHint()); }
/*@QHeaderView_orientation*/ E long long q_QHeaderView_orientation(void*self) { return (long long)(((QHeaderView*)self)->orientation()); }
/*@QHeaderView_new*/ E void* q_QHeaderView_new(long long a0) { return reg(new QHeaderView(static_cast<Qt::Orientation>(a0))); }
/*@QHeaderView_setVisible*/ E void q_QHeaderView_setVisible(void*self, int a0) { ((QHeaderView*)self)->setVisible((a0!=0)); }
/*@QHeaderView_setSectionResizeMode*/ E void q_QHeaderView_setSectionResizeMode(void*self, long long a0) { ((QHeaderView*)self)->setSectionResizeMode(static_cast<QHeaderView::ResizeMode>(a0)); }
/*@QHeaderView_setOffset*/ E void q_QHeaderView_setOffset(void*self, long long a0) { ((QHeaderView*)self)->setOffset((int)a0); }
/*@QHeaderView_setStretchLastSection*/ E void q_QHeaderView_setStretchLastSection(void*self, int a0) { ((QHeaderView*)self)->setStretchLastSection((a0!=0)); }
/*@QHeaderView_new_Orientation_Widget*/ E void* q_QHeaderView_new_Orientation_Widget(long long a0, void*a1) { return reg(new QHeaderView(static_cast<Qt::Orientation>(a0), (QWidget*)a1)); }
/*@QHeaderView_setSectionResizeMode_i_ResizeMode*/ E void q_QHeaderView_setSectionResizeMode_i_ResizeMode(void*self, long long a0, long long a1) { ((QHeaderView*)self)->setSectionResizeMode((int)a0, static_cast<QHeaderView::ResizeMode>(a1)); }
/*@QInputDialog_new*/ E void* q_QInputDialog_new() { return reg(new QInputDialog()); }
/*@QInputDialog_sizeHint*/ E void* q_QInputDialog_sizeHint(void*self) { return new QSize(((QInputDialog*)self)->sizeHint()); }
/*@QInputDialog_minimumSizeHint*/ E void* q_QInputDialog_minimumSizeHint(void*self) { return new QSize(((QInputDialog*)self)->minimumSizeHint()); }
/*@QInputDialog_open*/ E void q_QInputDialog_open(void*self) { ((QInputDialog*)self)->open(); }
/*@QInputDialog_new_Widget*/ E void* q_QInputDialog_new_Widget(void*a0) { return reg(new QInputDialog((QWidget*)a0)); }
/*@QInputDialog_done*/ E void q_QInputDialog_done(void*self, long long a0) { ((QInputDialog*)self)->done((int)a0); }
/*@QInputDialog_setVisible*/ E void q_QInputDialog_setVisible(void*self, int a0) { ((QInputDialog*)self)->setVisible((a0!=0)); }
/*@QInputDialog_new_Widget_WindowType*/ E void* q_QInputDialog_new_Widget_WindowType(void*a0, long long a1) { return reg(new QInputDialog((QWidget*)a0, static_cast<Qt::WindowType>(a1))); }
/*@QLabel_new*/ E void* q_QLabel_new() { return reg(new L_QLabel()); }
/*@QLabel_selectedText*/ E void* q_QLabel_selectedText(void*self) { return new QString(((QLabel*)self)->selectedText()); }
/*@QLabel_clear*/ E void q_QLabel_clear(void*self) { ((QLabel*)self)->clear(); }
/*@QLabel_textInteractionFlags*/ E long long q_QLabel_textInteractionFlags(void*self) { return (long long)(((QLabel*)self)->textInteractionFlags()); }
/*@QLabel_minimumSizeHint*/ E void* q_QLabel_minimumSizeHint(void*self) { return new QSize(((QLabel*)self)->minimumSizeHint()); }
/*@QLabel_sizeHint*/ E void* q_QLabel_sizeHint(void*self) { return new QSize(((QLabel*)self)->sizeHint()); }
/*@QLabel_indent*/ E long long q_QLabel_indent(void*self) { return (long long)(((QLabel*)self)->indent()); }
/*@QLabel_wordWrap*/ E int q_QLabel_wordWrap(void*self) { return ((QLabel*)self)->wordWrap()?1:0; }
/*@QLabel_alignment*/ E long long q_QLabel_alignment(void*self) { return (long long)(((QLabel*)self)->alignment()); }
/*@QLabel_textFormat*/ E long long q_QLabel_textFormat(void*self) { return (long long)(((QLabel*)self)->textFormat()); }
/*@QLabel_pixmap*/ E void* q_QLabel_pixmap(void*self) { return new QPixmap(((QLabel*)self)->pixmap()); }
/*@QLabel_text*/ E void* q_QLabel_text(void*self) { return new QString(((QLabel*)self)->text()); }
/*@QLabel_new_Widget*/ E void* q_QLabel_new_Widget(void*a0) { return reg(new L_QLabel((QWidget*)a0)); }
/*@QLabel_new_s*/ E void* q_QLabel_new_s(const char*a0, size_t n0) { return reg(new L_QLabel(QString::fromUtf8(a0,n0))); }
/*@QLabel_setText*/ E void q_QLabel_setText(void*self, const char*a0, size_t n0) { ((QLabel*)self)->setText(QString::fromUtf8(a0,n0)); }
/*@QLabel_setPixmap*/ E void q_QLabel_setPixmap(void*self, void*a0) { ((QLabel*)self)->setPixmap(*(QPixmap*)a0); }
/*@QLabel_setTextInteractionFlags*/ E void q_QLabel_setTextInteractionFlags(void*self, long long a0) { ((QLabel*)self)->setTextInteractionFlags(static_cast<Qt::TextInteractionFlag>(a0)); }
/*@QLabel_setScaledContents*/ E void q_QLabel_setScaledContents(void*self, int a0) { ((QLabel*)self)->setScaledContents((a0!=0)); }
/*@QLabel_setWordWrap*/ E void q_QLabel_setWordWrap(void*self, int a0) { ((QLabel*)self)->setWordWrap((a0!=0)); }
/*@QLabel_setAlignment*/ E void q_QLabel_setAlignment(void*self, long long a0) { ((QLabel*)self)->setAlignment(static_cast<Qt::AlignmentFlag>(a0)); }
/*@QLabel_setTextFormat*/ E void q_QLabel_setTextFormat(void*self, long long a0) { ((QLabel*)self)->setTextFormat(static_cast<Qt::TextFormat>(a0)); }
/*@QLabel_new_Widget_WindowType*/ E void* q_QLabel_new_Widget_WindowType(void*a0, long long a1) { return reg(new L_QLabel((QWidget*)a0, static_cast<Qt::WindowType>(a1))); }
/*@QLabel_new_s_Widget*/ E void* q_QLabel_new_s_Widget(const char*a0, size_t n0, void*a1) { return reg(new L_QLabel(QString::fromUtf8(a0,n0), (QWidget*)a1)); }
/*@QLabel_new_s_Widget_WindowType*/ E void* q_QLabel_new_s_Widget_WindowType(const char*a0, size_t n0, void*a1, long long a2) { return reg(new L_QLabel(QString::fromUtf8(a0,n0), (QWidget*)a1, static_cast<Qt::WindowType>(a2))); }
/*@QLabel_v_contextMenuEvent*/ E void q_QLabel_v_contextMenuEvent(void*self, void*a0) { return ((L_QLabel*)self)->b_contextMenuEvent(a0); }
/*@QLabel_v_contextMenuEvent*/ E void q_QLabel_v_contextMenuEvent_set(void*self, void*d, CR f, DR r) { ((L_QLabel*)self)->h.set(6, d, f, r); }
/*@QLabel_v_mouseReleaseEvent*/ E void q_QLabel_v_mouseReleaseEvent(void*self, void*a0) { return ((L_QLabel*)self)->b_mouseReleaseEvent(a0); }
/*@QLabel_v_mouseReleaseEvent*/ E void q_QLabel_v_mouseReleaseEvent_set(void*self, void*d, CR f, DR r) { ((L_QLabel*)self)->h.set(22, d, f, r); }
/*@QLabel_v_mouseMoveEvent*/ E void q_QLabel_v_mouseMoveEvent(void*self, void*a0) { return ((L_QLabel*)self)->b_mouseMoveEvent(a0); }
/*@QLabel_v_mouseMoveEvent*/ E void q_QLabel_v_mouseMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QLabel*)self)->h.set(9, d, f, r); }
/*@QLabel_v_mousePressEvent*/ E void q_QLabel_v_mousePressEvent(void*self, void*a0) { return ((L_QLabel*)self)->b_mousePressEvent(a0); }
/*@QLabel_v_mousePressEvent*/ E void q_QLabel_v_mousePressEvent_set(void*self, void*d, CR f, DR r) { ((L_QLabel*)self)->h.set(20, d, f, r); }
/*@QLabel_v_keyPressEvent*/ E void q_QLabel_v_keyPressEvent(void*self, void*a0) { return ((L_QLabel*)self)->b_keyPressEvent(a0); }
/*@QLabel_v_keyPressEvent*/ E void q_QLabel_v_keyPressEvent_set(void*self, void*d, CR f, DR r) { ((L_QLabel*)self)->h.set(21, d, f, r); }
/*@QLabel_v_changeEvent*/ E void q_QLabel_v_changeEvent(void*self, void*a0) { return ((L_QLabel*)self)->b_changeEvent(a0); }
/*@QLabel_v_changeEvent*/ E void q_QLabel_v_changeEvent_set(void*self, void*d, CR f, DR r) { ((L_QLabel*)self)->h.set(30, d, f, r); }
/*@QLabel_v_paintEvent*/ E void q_QLabel_v_paintEvent(void*self, void*a0) { return ((L_QLabel*)self)->b_paintEvent(a0); }
/*@QLabel_v_paintEvent*/ E void q_QLabel_v_paintEvent_set(void*self, void*d, CR f, DR r) { ((L_QLabel*)self)->h.set(8, d, f, r); }
/*@QLabel_v_event*/ E int q_QLabel_v_event(void*self, void*a0) { return ((L_QLabel*)self)->b_event(a0); }
/*@QLabel_v_event*/ E void q_QLabel_v_event_set(void*self, void*d, CR f, DR r) { ((L_QLabel*)self)->h.set(25, d, f, r); }
/*@QLabel_v_minimumSizeHint*/ E void* q_QLabel_v_minimumSizeHint(void*self) { return ((L_QLabel*)self)->b_minimumSizeHint(); }
/*@QLabel_v_minimumSizeHint*/ E void q_QLabel_v_minimumSizeHint_set(void*self, void*d, CR f, DR r) { ((L_QLabel*)self)->h.set(13, d, f, r); }
/*@QLabel_v_sizeHint*/ E void* q_QLabel_v_sizeHint(void*self) { return ((L_QLabel*)self)->b_sizeHint(); }
/*@QLabel_v_sizeHint*/ E void q_QLabel_v_sizeHint_set(void*self, void*d, CR f, DR r) { ((L_QLabel*)self)->h.set(12, d, f, r); }
/*@QLabel_v_hideEvent*/ E void q_QLabel_v_hideEvent(void*self, void*a0) { return ((L_QLabel*)self)->b_hideEvent(a0); }
/*@QLabel_v_hideEvent*/ E void q_QLabel_v_hideEvent_set(void*self, void*d, CR f, DR r) { ((L_QLabel*)self)->h.set(10, d, f, r); }
/*@QLabel_v_showEvent*/ E void q_QLabel_v_showEvent(void*self, void*a0) { return ((L_QLabel*)self)->b_showEvent(a0); }
/*@QLabel_v_showEvent*/ E void q_QLabel_v_showEvent_set(void*self, void*d, CR f, DR r) { ((L_QLabel*)self)->h.set(5, d, f, r); }
/*@QLabel_v_dropEvent*/ E void q_QLabel_v_dropEvent(void*self, void*a0) { return ((L_QLabel*)self)->b_dropEvent(a0); }
/*@QLabel_v_dropEvent*/ E void q_QLabel_v_dropEvent_set(void*self, void*d, CR f, DR r) { ((L_QLabel*)self)->h.set(17, d, f, r); }
/*@QLabel_v_dragLeaveEvent*/ E void q_QLabel_v_dragLeaveEvent(void*self, void*a0) { return ((L_QLabel*)self)->b_dragLeaveEvent(a0); }
/*@QLabel_v_dragLeaveEvent*/ E void q_QLabel_v_dragLeaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QLabel*)self)->h.set(16, d, f, r); }
/*@QLabel_v_dragMoveEvent*/ E void q_QLabel_v_dragMoveEvent(void*self, void*a0) { return ((L_QLabel*)self)->b_dragMoveEvent(a0); }
/*@QLabel_v_dragMoveEvent*/ E void q_QLabel_v_dragMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QLabel*)self)->h.set(15, d, f, r); }
/*@QLabel_v_dragEnterEvent*/ E void q_QLabel_v_dragEnterEvent(void*self, void*a0) { return ((L_QLabel*)self)->b_dragEnterEvent(a0); }
/*@QLabel_v_dragEnterEvent*/ E void q_QLabel_v_dragEnterEvent_set(void*self, void*d, CR f, DR r) { ((L_QLabel*)self)->h.set(14, d, f, r); }
/*@QLabel_v_closeEvent*/ E void q_QLabel_v_closeEvent(void*self, void*a0) { return ((L_QLabel*)self)->b_closeEvent(a0); }
/*@QLabel_v_closeEvent*/ E void q_QLabel_v_closeEvent_set(void*self, void*d, CR f, DR r) { ((L_QLabel*)self)->h.set(4, d, f, r); }
/*@QLabel_v_resizeEvent*/ E void q_QLabel_v_resizeEvent(void*self, void*a0) { return ((L_QLabel*)self)->b_resizeEvent(a0); }
/*@QLabel_v_resizeEvent*/ E void q_QLabel_v_resizeEvent_set(void*self, void*d, CR f, DR r) { ((L_QLabel*)self)->h.set(3, d, f, r); }
/*@QLabel_v_moveEvent*/ E void q_QLabel_v_moveEvent(void*self, void*a0) { return ((L_QLabel*)self)->b_moveEvent(a0); }
/*@QLabel_v_moveEvent*/ E void q_QLabel_v_moveEvent_set(void*self, void*d, CR f, DR r) { ((L_QLabel*)self)->h.set(29, d, f, r); }
/*@QLabel_v_leaveEvent*/ E void q_QLabel_v_leaveEvent(void*self, void*a0) { return ((L_QLabel*)self)->b_leaveEvent(a0); }
/*@QLabel_v_leaveEvent*/ E void q_QLabel_v_leaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QLabel*)self)->h.set(19, d, f, r); }
/*@QLabel_v_enterEvent*/ E void q_QLabel_v_enterEvent(void*self, void*a0) { return ((L_QLabel*)self)->b_enterEvent(a0); }
/*@QLabel_v_enterEvent*/ E void q_QLabel_v_enterEvent_set(void*self, void*d, CR f, DR r) { ((L_QLabel*)self)->h.set(18, d, f, r); }
/*@QLabel_v_wheelEvent*/ E void q_QLabel_v_wheelEvent(void*self, void*a0) { return ((L_QLabel*)self)->b_wheelEvent(a0); }
/*@QLabel_v_wheelEvent*/ E void q_QLabel_v_wheelEvent_set(void*self, void*d, CR f, DR r) { ((L_QLabel*)self)->h.set(11, d, f, r); }
/*@QLabel_v_mouseDoubleClickEvent*/ E void q_QLabel_v_mouseDoubleClickEvent(void*self, void*a0) { return ((L_QLabel*)self)->b_mouseDoubleClickEvent(a0); }
/*@QLabel_v_mouseDoubleClickEvent*/ E void q_QLabel_v_mouseDoubleClickEvent_set(void*self, void*d, CR f, DR r) { ((L_QLabel*)self)->h.set(23, d, f, r); }
/*@QLabel_v_eventFilter*/ E int q_QLabel_v_eventFilter(void*self, void*a0, void*a1) { return ((L_QLabel*)self)->b_eventFilter(a0, a1); }
/*@QLabel_v_eventFilter*/ E void q_QLabel_v_eventFilter_set(void*self, void*d, CR f, DR r) { ((L_QLabel*)self)->h.set(0, d, f, r); }
/*@QLineEdit_new*/ E void* q_QLineEdit_new() { return reg(new L_QLineEdit()); }
/*@QLineEdit_placeholderText*/ E void* q_QLineEdit_placeholderText(void*self) { return new QString(((QLineEdit*)self)->placeholderText()); }
/*@QLineEdit_copy*/ E void q_QLineEdit_copy(void*self) { ((QLineEdit*)self)->copy(); }
/*@QLineEdit_selectAll*/ E void q_QLineEdit_selectAll(void*self) { ((QLineEdit*)self)->selectAll(); }
/*@QLineEdit_clear*/ E void q_QLineEdit_clear(void*self) { ((QLineEdit*)self)->clear(); }
/*@QLineEdit_selectedText*/ E void* q_QLineEdit_selectedText(void*self) { return new QString(((QLineEdit*)self)->selectedText()); }
/*@QLineEdit_isModified*/ E int q_QLineEdit_isModified(void*self) { return ((QLineEdit*)self)->isModified()?1:0; }
/*@QLineEdit_alignment*/ E long long q_QLineEdit_alignment(void*self) { return (long long)(((QLineEdit*)self)->alignment()); }
/*@QLineEdit_minimumSizeHint*/ E void* q_QLineEdit_minimumSizeHint(void*self) { return new QSize(((QLineEdit*)self)->minimumSizeHint()); }
/*@QLineEdit_sizeHint*/ E void* q_QLineEdit_sizeHint(void*self) { return new QSize(((QLineEdit*)self)->sizeHint()); }
/*@QLineEdit_text*/ E void* q_QLineEdit_text(void*self) { return new QString(((QLineEdit*)self)->text()); }
/*@QLineEdit_new_Widget*/ E void* q_QLineEdit_new_Widget(void*a0) { return reg(new L_QLineEdit((QWidget*)a0)); }
/*@QLineEdit_new_s*/ E void* q_QLineEdit_new_s(const char*a0, size_t n0) { return reg(new L_QLineEdit(QString::fromUtf8(a0,n0))); }
/*@QLineEdit_addAction*/ E void q_QLineEdit_addAction(void*self, void*a0) { ((QLineEdit*)self)->addAction((QAction*)a0); }
/*@QLineEdit_setClearButtonEnabled*/ E void q_QLineEdit_setClearButtonEnabled(void*self, int a0) { ((QLineEdit*)self)->setClearButtonEnabled((a0!=0)); }
/*@QLineEdit_setPlaceholderText*/ E void q_QLineEdit_setPlaceholderText(void*self, const char*a0, size_t n0) { ((QLineEdit*)self)->setPlaceholderText(QString::fromUtf8(a0,n0)); }
/*@QLineEdit_insert*/ E void q_QLineEdit_insert(void*self, const char*a0, size_t n0) { ((QLineEdit*)self)->insert(QString::fromUtf8(a0,n0)); }
/*@QLineEdit_setText*/ E void q_QLineEdit_setText(void*self, const char*a0, size_t n0) { ((QLineEdit*)self)->setText(QString::fromUtf8(a0,n0)); }
/*@QLineEdit_setModified*/ E void q_QLineEdit_setModified(void*self, int a0) { ((QLineEdit*)self)->setModified((a0!=0)); }
/*@QLineEdit_end*/ E void q_QLineEdit_end(void*self, int a0) { ((QLineEdit*)self)->end((a0!=0)); }
/*@QLineEdit_home*/ E void q_QLineEdit_home(void*self, int a0) { ((QLineEdit*)self)->home((a0!=0)); }
/*@QLineEdit_setAlignment*/ E void q_QLineEdit_setAlignment(void*self, long long a0) { ((QLineEdit*)self)->setAlignment(static_cast<Qt::AlignmentFlag>(a0)); }
/*@QLineEdit_setReadOnly*/ E void q_QLineEdit_setReadOnly(void*self, int a0) { ((QLineEdit*)self)->setReadOnly((a0!=0)); }
/*@QLineEdit_new_s_Widget*/ E void* q_QLineEdit_new_s_Widget(const char*a0, size_t n0, void*a1) { return reg(new L_QLineEdit(QString::fromUtf8(a0,n0), (QWidget*)a1)); }
/*@QLineEdit_addAction_Action_ActionPosition*/ E void q_QLineEdit_addAction_Action_ActionPosition(void*self, void*a0, long long a1) { ((QLineEdit*)self)->addAction((QAction*)a0, static_cast<QLineEdit::ActionPosition>(a1)); }
/*@QLineEdit_addAction_Icon_ActionPosition*/ E void* q_QLineEdit_addAction_Icon_ActionPosition(void*self, void*a0, long long a1) { return reg((QObject*)(((QLineEdit*)self)->addAction(*(QIcon*)a0, static_cast<QLineEdit::ActionPosition>(a1)))); }
/*@QLineEdit_setTextMargins*/ E void q_QLineEdit_setTextMargins(void*self, long long a0, long long a1, long long a2, long long a3) { ((QLineEdit*)self)->setTextMargins((int)a0, (int)a1, (int)a2, (int)a3); }
/*@QLineEdit_on_editingFinished*/ E void q_QLineEdit_on_editingFinished(void*self, void*ctx, void*d, CB f, DR r) { sig(((QLineEdit*)self), (&QLineEdit::editingFinished), ctx, mk0(d,f,r)); }
/*@QLineEdit_on_returnPressed*/ E void q_QLineEdit_on_returnPressed(void*self, void*ctx, void*d, CB f, DR r) { sig(((QLineEdit*)self), (&QLineEdit::returnPressed), ctx, mk0(d,f,r)); }
/*@QLineEdit_on_textEdited*/ E void q_QLineEdit_on_textEdited(void*self, void*ctx, void*d, CB f, DR r) { sig(((QLineEdit*)self), (&QLineEdit::textEdited), ctx, mk1<const QString&>(d,f,r)); }
/*@QLineEdit_on_textChanged*/ E void q_QLineEdit_on_textChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QLineEdit*)self), (&QLineEdit::textChanged), ctx, mk1<const QString&>(d,f,r)); }
/*@QLineEdit_v_event*/ E int q_QLineEdit_v_event(void*self, void*a0) { return ((L_QLineEdit*)self)->b_event(a0); }
/*@QLineEdit_v_event*/ E void q_QLineEdit_v_event_set(void*self, void*d, CR f, DR r) { ((L_QLineEdit*)self)->h.set(25, d, f, r); }
/*@QLineEdit_v_contextMenuEvent*/ E void q_QLineEdit_v_contextMenuEvent(void*self, void*a0) { return ((L_QLineEdit*)self)->b_contextMenuEvent(a0); }
/*@QLineEdit_v_contextMenuEvent*/ E void q_QLineEdit_v_contextMenuEvent_set(void*self, void*d, CR f, DR r) { ((L_QLineEdit*)self)->h.set(6, d, f, r); }
/*@QLineEdit_v_changeEvent*/ E void q_QLineEdit_v_changeEvent(void*self, void*a0) { return ((L_QLineEdit*)self)->b_changeEvent(a0); }
/*@QLineEdit_v_changeEvent*/ E void q_QLineEdit_v_changeEvent_set(void*self, void*d, CR f, DR r) { ((L_QLineEdit*)self)->h.set(30, d, f, r); }
/*@QLineEdit_v_dropEvent*/ E void q_QLineEdit_v_dropEvent(void*self, void*a0) { return ((L_QLineEdit*)self)->b_dropEvent(a0); }
/*@QLineEdit_v_dropEvent*/ E void q_QLineEdit_v_dropEvent_set(void*self, void*d, CR f, DR r) { ((L_QLineEdit*)self)->h.set(17, d, f, r); }
/*@QLineEdit_v_dragLeaveEvent*/ E void q_QLineEdit_v_dragLeaveEvent(void*self, void*a0) { return ((L_QLineEdit*)self)->b_dragLeaveEvent(a0); }
/*@QLineEdit_v_dragLeaveEvent*/ E void q_QLineEdit_v_dragLeaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QLineEdit*)self)->h.set(16, d, f, r); }
/*@QLineEdit_v_dragMoveEvent*/ E void q_QLineEdit_v_dragMoveEvent(void*self, void*a0) { return ((L_QLineEdit*)self)->b_dragMoveEvent(a0); }
/*@QLineEdit_v_dragMoveEvent*/ E void q_QLineEdit_v_dragMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QLineEdit*)self)->h.set(15, d, f, r); }
/*@QLineEdit_v_dragEnterEvent*/ E void q_QLineEdit_v_dragEnterEvent(void*self, void*a0) { return ((L_QLineEdit*)self)->b_dragEnterEvent(a0); }
/*@QLineEdit_v_dragEnterEvent*/ E void q_QLineEdit_v_dragEnterEvent_set(void*self, void*d, CR f, DR r) { ((L_QLineEdit*)self)->h.set(14, d, f, r); }
/*@QLineEdit_v_paintEvent*/ E void q_QLineEdit_v_paintEvent(void*self, void*a0) { return ((L_QLineEdit*)self)->b_paintEvent(a0); }
/*@QLineEdit_v_paintEvent*/ E void q_QLineEdit_v_paintEvent_set(void*self, void*d, CR f, DR r) { ((L_QLineEdit*)self)->h.set(8, d, f, r); }
/*@QLineEdit_v_keyPressEvent*/ E void q_QLineEdit_v_keyPressEvent(void*self, void*a0) { return ((L_QLineEdit*)self)->b_keyPressEvent(a0); }
/*@QLineEdit_v_keyPressEvent*/ E void q_QLineEdit_v_keyPressEvent_set(void*self, void*d, CR f, DR r) { ((L_QLineEdit*)self)->h.set(21, d, f, r); }
/*@QLineEdit_v_mouseDoubleClickEvent*/ E void q_QLineEdit_v_mouseDoubleClickEvent(void*self, void*a0) { return ((L_QLineEdit*)self)->b_mouseDoubleClickEvent(a0); }
/*@QLineEdit_v_mouseDoubleClickEvent*/ E void q_QLineEdit_v_mouseDoubleClickEvent_set(void*self, void*d, CR f, DR r) { ((L_QLineEdit*)self)->h.set(23, d, f, r); }
/*@QLineEdit_v_mouseReleaseEvent*/ E void q_QLineEdit_v_mouseReleaseEvent(void*self, void*a0) { return ((L_QLineEdit*)self)->b_mouseReleaseEvent(a0); }
/*@QLineEdit_v_mouseReleaseEvent*/ E void q_QLineEdit_v_mouseReleaseEvent_set(void*self, void*d, CR f, DR r) { ((L_QLineEdit*)self)->h.set(22, d, f, r); }
/*@QLineEdit_v_mouseMoveEvent*/ E void q_QLineEdit_v_mouseMoveEvent(void*self, void*a0) { return ((L_QLineEdit*)self)->b_mouseMoveEvent(a0); }
/*@QLineEdit_v_mouseMoveEvent*/ E void q_QLineEdit_v_mouseMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QLineEdit*)self)->h.set(9, d, f, r); }
/*@QLineEdit_v_mousePressEvent*/ E void q_QLineEdit_v_mousePressEvent(void*self, void*a0) { return ((L_QLineEdit*)self)->b_mousePressEvent(a0); }
/*@QLineEdit_v_mousePressEvent*/ E void q_QLineEdit_v_mousePressEvent_set(void*self, void*d, CR f, DR r) { ((L_QLineEdit*)self)->h.set(20, d, f, r); }
/*@QLineEdit_v_minimumSizeHint*/ E void* q_QLineEdit_v_minimumSizeHint(void*self) { return ((L_QLineEdit*)self)->b_minimumSizeHint(); }
/*@QLineEdit_v_minimumSizeHint*/ E void q_QLineEdit_v_minimumSizeHint_set(void*self, void*d, CR f, DR r) { ((L_QLineEdit*)self)->h.set(13, d, f, r); }
/*@QLineEdit_v_sizeHint*/ E void* q_QLineEdit_v_sizeHint(void*self) { return ((L_QLineEdit*)self)->b_sizeHint(); }
/*@QLineEdit_v_sizeHint*/ E void q_QLineEdit_v_sizeHint_set(void*self, void*d, CR f, DR r) { ((L_QLineEdit*)self)->h.set(12, d, f, r); }
/*@QLineEdit_v_hideEvent*/ E void q_QLineEdit_v_hideEvent(void*self, void*a0) { return ((L_QLineEdit*)self)->b_hideEvent(a0); }
/*@QLineEdit_v_hideEvent*/ E void q_QLineEdit_v_hideEvent_set(void*self, void*d, CR f, DR r) { ((L_QLineEdit*)self)->h.set(10, d, f, r); }
/*@QLineEdit_v_showEvent*/ E void q_QLineEdit_v_showEvent(void*self, void*a0) { return ((L_QLineEdit*)self)->b_showEvent(a0); }
/*@QLineEdit_v_showEvent*/ E void q_QLineEdit_v_showEvent_set(void*self, void*d, CR f, DR r) { ((L_QLineEdit*)self)->h.set(5, d, f, r); }
/*@QLineEdit_v_closeEvent*/ E void q_QLineEdit_v_closeEvent(void*self, void*a0) { return ((L_QLineEdit*)self)->b_closeEvent(a0); }
/*@QLineEdit_v_closeEvent*/ E void q_QLineEdit_v_closeEvent_set(void*self, void*d, CR f, DR r) { ((L_QLineEdit*)self)->h.set(4, d, f, r); }
/*@QLineEdit_v_resizeEvent*/ E void q_QLineEdit_v_resizeEvent(void*self, void*a0) { return ((L_QLineEdit*)self)->b_resizeEvent(a0); }
/*@QLineEdit_v_resizeEvent*/ E void q_QLineEdit_v_resizeEvent_set(void*self, void*d, CR f, DR r) { ((L_QLineEdit*)self)->h.set(3, d, f, r); }
/*@QLineEdit_v_moveEvent*/ E void q_QLineEdit_v_moveEvent(void*self, void*a0) { return ((L_QLineEdit*)self)->b_moveEvent(a0); }
/*@QLineEdit_v_moveEvent*/ E void q_QLineEdit_v_moveEvent_set(void*self, void*d, CR f, DR r) { ((L_QLineEdit*)self)->h.set(29, d, f, r); }
/*@QLineEdit_v_leaveEvent*/ E void q_QLineEdit_v_leaveEvent(void*self, void*a0) { return ((L_QLineEdit*)self)->b_leaveEvent(a0); }
/*@QLineEdit_v_leaveEvent*/ E void q_QLineEdit_v_leaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QLineEdit*)self)->h.set(19, d, f, r); }
/*@QLineEdit_v_enterEvent*/ E void q_QLineEdit_v_enterEvent(void*self, void*a0) { return ((L_QLineEdit*)self)->b_enterEvent(a0); }
/*@QLineEdit_v_enterEvent*/ E void q_QLineEdit_v_enterEvent_set(void*self, void*d, CR f, DR r) { ((L_QLineEdit*)self)->h.set(18, d, f, r); }
/*@QLineEdit_v_wheelEvent*/ E void q_QLineEdit_v_wheelEvent(void*self, void*a0) { return ((L_QLineEdit*)self)->b_wheelEvent(a0); }
/*@QLineEdit_v_wheelEvent*/ E void q_QLineEdit_v_wheelEvent_set(void*self, void*d, CR f, DR r) { ((L_QLineEdit*)self)->h.set(11, d, f, r); }
/*@QLineEdit_v_eventFilter*/ E int q_QLineEdit_v_eventFilter(void*self, void*a0, void*a1) { return ((L_QLineEdit*)self)->b_eventFilter(a0, a1); }
/*@QLineEdit_v_eventFilter*/ E void q_QLineEdit_v_eventFilter_set(void*self, void*d, CR f, DR r) { ((L_QLineEdit*)self)->h.set(0, d, f, r); }
/*@QListView_new*/ E void* q_QListView_new() { return reg(new QListView()); }
/*@QListView_wordWrap*/ E int q_QListView_wordWrap(void*self) { return ((QListView*)self)->wordWrap()?1:0; }
/*@QListView_reset*/ E void q_QListView_reset(void*self) { ((QListView*)self)->reset(); }
/*@QListView_gridSize*/ E void* q_QListView_gridSize(void*self) { return new QSize(((QListView*)self)->gridSize()); }
/*@QListView_new_Widget*/ E void* q_QListView_new_Widget(void*a0) { return reg(new QListView((QWidget*)a0)); }
/*@QListView_setWordWrap*/ E void q_QListView_setWordWrap(void*self, int a0) { ((QListView*)self)->setWordWrap((a0!=0)); }
/*@QListView_setUniformItemSizes*/ E void q_QListView_setUniformItemSizes(void*self, int a0) { ((QListView*)self)->setUniformItemSizes((a0!=0)); }
/*@QListView_setViewMode*/ E void q_QListView_setViewMode(void*self, long long a0) { ((QListView*)self)->setViewMode(static_cast<QListView::ViewMode>(a0)); }
/*@QListView_setGridSize*/ E void q_QListView_setGridSize(void*self, void*a0) { ((QListView*)self)->setGridSize(*(QSize*)a0); }
/*@QListView_setSpacing*/ E void q_QListView_setSpacing(void*self, long long a0) { ((QListView*)self)->setSpacing((int)a0); }
/*@QListView_setResizeMode*/ E void q_QListView_setResizeMode(void*self, long long a0) { ((QListView*)self)->setResizeMode(static_cast<QListView::ResizeMode>(a0)); }
/*@QListView_setMovement*/ E void q_QListView_setMovement(void*self, long long a0) { ((QListView*)self)->setMovement(static_cast<QListView::Movement>(a0)); }
/*@QListWidgetItem_new*/ E void* q_QListWidgetItem_new() { return new QListWidgetItem(); }
/*@QListWidgetItem_isSelected*/ E int q_QListWidgetItem_isSelected(void*self) { return ((QListWidgetItem*)self)->isSelected()?1:0; }
/*@QListWidgetItem_type*/ E long long q_QListWidgetItem_type(void*self) { return (long long)(((QListWidgetItem*)self)->type()); }
/*@QListWidgetItem_sizeHint*/ E void* q_QListWidgetItem_sizeHint(void*self) { return new QSize(((QListWidgetItem*)self)->sizeHint()); }
/*@QListWidgetItem_checkState*/ E long long q_QListWidgetItem_checkState(void*self) { return (long long)(((QListWidgetItem*)self)->checkState()); }
/*@QListWidgetItem_font*/ E void* q_QListWidgetItem_font(void*self) { return new QFont(((QListWidgetItem*)self)->font()); }
/*@QListWidgetItem_icon*/ E void* q_QListWidgetItem_icon(void*self) { return new QIcon(((QListWidgetItem*)self)->icon()); }
/*@QListWidgetItem_text*/ E void* q_QListWidgetItem_text(void*self) { return new QString(((QListWidgetItem*)self)->text()); }
/*@QListWidgetItem_flags*/ E long long q_QListWidgetItem_flags(void*self) { return (long long)(((QListWidgetItem*)self)->flags()); }
/*@QListWidgetItem_new_ListWidget*/ E void* q_QListWidgetItem_new_ListWidget(void*a0) { return new QListWidgetItem((QListWidget*)a0); }
/*@QListWidgetItem_new_s*/ E void* q_QListWidgetItem_new_s(const char*a0, size_t n0) { return new QListWidgetItem(QString::fromUtf8(a0,n0)); }
/*@QListWidgetItem_new_ListWidgetItem*/ E void* q_QListWidgetItem_new_ListWidgetItem(void*a0) { return new QListWidgetItem(*(QListWidgetItem*)a0); }
/*@QListWidgetItem_setSelected*/ E void q_QListWidgetItem_setSelected(void*self, int a0) { ((QListWidgetItem*)self)->setSelected((a0!=0)); }
/*@QListWidgetItem_setForeground*/ E void q_QListWidgetItem_setForeground(void*self, void*a0) { ((QListWidgetItem*)self)->setForeground(*(QBrush*)a0); }
/*@QListWidgetItem_setFont*/ E void q_QListWidgetItem_setFont(void*self, void*a0) { ((QListWidgetItem*)self)->setFont(*(QFont*)a0); }
/*@QListWidgetItem_setToolTip*/ E void q_QListWidgetItem_setToolTip(void*self, const char*a0, size_t n0) { ((QListWidgetItem*)self)->setToolTip(QString::fromUtf8(a0,n0)); }
/*@QListWidgetItem_setIcon*/ E void q_QListWidgetItem_setIcon(void*self, void*a0) { ((QListWidgetItem*)self)->setIcon(*(QIcon*)a0); }
/*@QListWidgetItem_setText*/ E void q_QListWidgetItem_setText(void*self, const char*a0, size_t n0) { ((QListWidgetItem*)self)->setText(QString::fromUtf8(a0,n0)); }
/*@QListWidgetItem_setFlags*/ E void q_QListWidgetItem_setFlags(void*self, long long a0) { ((QListWidgetItem*)self)->setFlags(static_cast<Qt::ItemFlag>(a0)); }
/*@QListWidgetItem_data*/ E void* q_QListWidgetItem_data(void*self, long long a0) { return new QString(tojson(((QListWidgetItem*)self)->data((int)a0))); }
/*@QListWidgetItem_setSizeHint*/ E void q_QListWidgetItem_setSizeHint(void*self, void*a0) { ((QListWidgetItem*)self)->setSizeHint(*(QSize*)a0); }
/*@QListWidgetItem_setCheckState*/ E void q_QListWidgetItem_setCheckState(void*self, long long a0) { ((QListWidgetItem*)self)->setCheckState(static_cast<Qt::CheckState>(a0)); }
/*@QListWidgetItem_setTextAlignment*/ E void q_QListWidgetItem_setTextAlignment(void*self, long long a0) { ((QListWidgetItem*)self)->setTextAlignment(static_cast<Qt::AlignmentFlag>(a0)); }
/*@QListWidgetItem_setTextAlignment_i*/ E void q_QListWidgetItem_setTextAlignment_i(void*self, long long a0) { ((QListWidgetItem*)self)->setTextAlignment((int)a0); }
/*@QListWidgetItem_new_ListWidget_i*/ E void* q_QListWidgetItem_new_ListWidget_i(void*a0, long long a1) { return new QListWidgetItem((QListWidget*)a0, (int)a1); }
/*@QListWidgetItem_new_s_ListWidget*/ E void* q_QListWidgetItem_new_s_ListWidget(const char*a0, size_t n0, void*a1) { return new QListWidgetItem(QString::fromUtf8(a0,n0), (QListWidget*)a1); }
/*@QListWidgetItem_new_Icon_s*/ E void* q_QListWidgetItem_new_Icon_s(void*a0, const char*a1, size_t n1) { return new QListWidgetItem(*(QIcon*)a0, QString::fromUtf8(a1,n1)); }
/*@QListWidgetItem_setData*/ E void q_QListWidgetItem_setData(void*self, long long a0, const char*a1, size_t n1) { ((QListWidgetItem*)self)->setData((int)a0, fromjson(a1,n1)); }
/*@QListWidgetItem_new_s_ListWidget_i*/ E void* q_QListWidgetItem_new_s_ListWidget_i(const char*a0, size_t n0, void*a1, long long a2) { return new QListWidgetItem(QString::fromUtf8(a0,n0), (QListWidget*)a1, (int)a2); }
/*@QListWidgetItem_new_Icon_s_ListWidget*/ E void* q_QListWidgetItem_new_Icon_s_ListWidget(void*a0, const char*a1, size_t n1, void*a2) { return new QListWidgetItem(*(QIcon*)a0, QString::fromUtf8(a1,n1), (QListWidget*)a2); }
/*@QListWidgetItem_new_Icon_s_ListWidget_i*/ E void* q_QListWidgetItem_new_Icon_s_ListWidget_i(void*a0, const char*a1, size_t n1, void*a2, long long a3) { return new QListWidgetItem(*(QIcon*)a0, QString::fromUtf8(a1,n1), (QListWidget*)a2, (int)a3); }
/*@QListWidgetItem_delete*/ E void q_QListWidgetItem_delete(void*p) { delete (QListWidgetItem*)p; }
/*@QListWidget_new*/ E void* q_QListWidget_new() { return reg(new L_QListWidget()); }
/*@QListWidget_clear*/ E void q_QListWidget_clear(void*self) { ((QListWidget*)self)->clear(); }
/*@QListWidget_currentRow*/ E long long q_QListWidget_currentRow(void*self) { return (long long)(((QListWidget*)self)->currentRow()); }
/*@QListWidget_currentItem*/ E void* q_QListWidget_currentItem(void*self) { return (void*)(((QListWidget*)self)->currentItem()); }
/*@QListWidget_count*/ E long long q_QListWidget_count(void*self) { return (long long)(((QListWidget*)self)->count()); }
/*@QListWidget_new_Widget*/ E void* q_QListWidget_new_Widget(void*a0) { return reg(new L_QListWidget((QWidget*)a0)); }
/*@QListWidget_itemAt*/ E void* q_QListWidget_itemAt(void*self, void*a0) { return (void*)(((QListWidget*)self)->itemAt(*(QPoint*)a0)); }
/*@QListWidget_setCurrentRow*/ E void q_QListWidget_setCurrentRow(void*self, long long a0) { ((QListWidget*)self)->setCurrentRow((int)a0); }
/*@QListWidget_setCurrentItem*/ E void q_QListWidget_setCurrentItem(void*self, void*a0) { ((QListWidget*)self)->setCurrentItem((QListWidgetItem*)a0); }
/*@QListWidget_takeItem*/ E void* q_QListWidget_takeItem(void*self, long long a0) { return (void*)(((QListWidget*)self)->takeItem((int)a0)); }
/*@QListWidget_addItems*/ E void q_QListWidget_addItems(void*self, const char*a0, size_t n0) { ((QListWidget*)self)->addItems(unlist(a0,n0)); }
/*@QListWidget_addItem*/ E void q_QListWidget_addItem(void*self, void*a0) { ((QListWidget*)self)->addItem((QListWidgetItem*)a0); }
/*@QListWidget_addItem_s*/ E void q_QListWidget_addItem_s(void*self, const char*a0, size_t n0) { ((QListWidget*)self)->addItem(QString::fromUtf8(a0,n0)); }
/*@QListWidget_row*/ E long long q_QListWidget_row(void*self, void*a0) { return (long long)(((QListWidget*)self)->row((QListWidgetItem*)a0)); }
/*@QListWidget_item*/ E void* q_QListWidget_item(void*self, long long a0) { return (void*)(((QListWidget*)self)->item((int)a0)); }
/*@QListWidget_itemAt_i_i*/ E void* q_QListWidget_itemAt_i_i(void*self, long long a0, long long a1) { return (void*)(((QListWidget*)self)->itemAt((int)a0, (int)a1)); }
/*@QListWidget_setCurrentRow_i_SelectionFlag*/ E void q_QListWidget_setCurrentRow_i_SelectionFlag(void*self, long long a0, long long a1) { ((QListWidget*)self)->setCurrentRow((int)a0, static_cast<QItemSelectionModel::SelectionFlag>(a1)); }
/*@QListWidget_setCurrentItem_ListWidgetItem_SelectionFlag*/ E void q_QListWidget_setCurrentItem_ListWidgetItem_SelectionFlag(void*self, void*a0, long long a1) { ((QListWidget*)self)->setCurrentItem((QListWidgetItem*)a0, static_cast<QItemSelectionModel::SelectionFlag>(a1)); }
/*@QListWidget_on_currentRowChanged*/ E void q_QListWidget_on_currentRowChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QListWidget*)self), (&QListWidget::currentRowChanged), ctx, mk1<int>(d,f,r)); }
/*@QListWidget_on_currentTextChanged*/ E void q_QListWidget_on_currentTextChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QListWidget*)self), (&QListWidget::currentTextChanged), ctx, mk1<const QString&>(d,f,r)); }
/*@QListWidget_on_currentItemChanged*/ E void q_QListWidget_on_currentItemChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QListWidget*)self), (&QListWidget::currentItemChanged), ctx, mk2<QListWidgetItem*,QListWidgetItem*>(d,f,r)); }
/*@QListWidget_on_itemActivated*/ E void q_QListWidget_on_itemActivated(void*self, void*ctx, void*d, CB f, DR r) { sig(((QListWidget*)self), (&QListWidget::itemActivated), ctx, mk1<QListWidgetItem*>(d,f,r)); }
/*@QListWidget_on_itemDoubleClicked*/ E void q_QListWidget_on_itemDoubleClicked(void*self, void*ctx, void*d, CB f, DR r) { sig(((QListWidget*)self), (&QListWidget::itemDoubleClicked), ctx, mk1<QListWidgetItem*>(d,f,r)); }
/*@QListWidget_on_itemClicked*/ E void q_QListWidget_on_itemClicked(void*self, void*ctx, void*d, CB f, DR r) { sig(((QListWidget*)self), (&QListWidget::itemClicked), ctx, mk1<QListWidgetItem*>(d,f,r)); }
/*@QListWidget_v_dropEvent*/ E void q_QListWidget_v_dropEvent(void*self, void*a0) { return ((L_QListWidget*)self)->b_dropEvent(a0); }
/*@QListWidget_v_dropEvent*/ E void q_QListWidget_v_dropEvent_set(void*self, void*d, CR f, DR r) { ((L_QListWidget*)self)->h.set(17, d, f, r); }
/*@QListWidget_v_event*/ E int q_QListWidget_v_event(void*self, void*a0) { return ((L_QListWidget*)self)->b_event(a0); }
/*@QListWidget_v_event*/ E void q_QListWidget_v_event_set(void*self, void*d, CR f, DR r) { ((L_QListWidget*)self)->h.set(25, d, f, r); }
/*@QListWidget_v_paintEvent*/ E void q_QListWidget_v_paintEvent(void*self, void*a0) { return ((L_QListWidget*)self)->b_paintEvent(a0); }
/*@QListWidget_v_paintEvent*/ E void q_QListWidget_v_paintEvent_set(void*self, void*d, CR f, DR r) { ((L_QListWidget*)self)->h.set(8, d, f, r); }
/*@QListWidget_v_wheelEvent*/ E void q_QListWidget_v_wheelEvent(void*self, void*a0) { return ((L_QListWidget*)self)->b_wheelEvent(a0); }
/*@QListWidget_v_wheelEvent*/ E void q_QListWidget_v_wheelEvent_set(void*self, void*d, CR f, DR r) { ((L_QListWidget*)self)->h.set(11, d, f, r); }
/*@QListWidget_v_dragLeaveEvent*/ E void q_QListWidget_v_dragLeaveEvent(void*self, void*a0) { return ((L_QListWidget*)self)->b_dragLeaveEvent(a0); }
/*@QListWidget_v_dragLeaveEvent*/ E void q_QListWidget_v_dragLeaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QListWidget*)self)->h.set(16, d, f, r); }
/*@QListWidget_v_dragMoveEvent*/ E void q_QListWidget_v_dragMoveEvent(void*self, void*a0) { return ((L_QListWidget*)self)->b_dragMoveEvent(a0); }
/*@QListWidget_v_dragMoveEvent*/ E void q_QListWidget_v_dragMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QListWidget*)self)->h.set(15, d, f, r); }
/*@QListWidget_v_resizeEvent*/ E void q_QListWidget_v_resizeEvent(void*self, void*a0) { return ((L_QListWidget*)self)->b_resizeEvent(a0); }
/*@QListWidget_v_resizeEvent*/ E void q_QListWidget_v_resizeEvent_set(void*self, void*d, CR f, DR r) { ((L_QListWidget*)self)->h.set(3, d, f, r); }
/*@QListWidget_v_mouseReleaseEvent*/ E void q_QListWidget_v_mouseReleaseEvent(void*self, void*a0) { return ((L_QListWidget*)self)->b_mouseReleaseEvent(a0); }
/*@QListWidget_v_mouseReleaseEvent*/ E void q_QListWidget_v_mouseReleaseEvent_set(void*self, void*d, CR f, DR r) { ((L_QListWidget*)self)->h.set(22, d, f, r); }
/*@QListWidget_v_mouseMoveEvent*/ E void q_QListWidget_v_mouseMoveEvent(void*self, void*a0) { return ((L_QListWidget*)self)->b_mouseMoveEvent(a0); }
/*@QListWidget_v_mouseMoveEvent*/ E void q_QListWidget_v_mouseMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QListWidget*)self)->h.set(9, d, f, r); }
/*@QListWidget_v_eventFilter*/ E int q_QListWidget_v_eventFilter(void*self, void*a0, void*a1) { return ((L_QListWidget*)self)->b_eventFilter(a0, a1); }
/*@QListWidget_v_eventFilter*/ E void q_QListWidget_v_eventFilter_set(void*self, void*d, CR f, DR r) { ((L_QListWidget*)self)->h.set(0, d, f, r); }
/*@QListWidget_v_keyPressEvent*/ E void q_QListWidget_v_keyPressEvent(void*self, void*a0) { return ((L_QListWidget*)self)->b_keyPressEvent(a0); }
/*@QListWidget_v_keyPressEvent*/ E void q_QListWidget_v_keyPressEvent_set(void*self, void*d, CR f, DR r) { ((L_QListWidget*)self)->h.set(21, d, f, r); }
/*@QListWidget_v_dragEnterEvent*/ E void q_QListWidget_v_dragEnterEvent(void*self, void*a0) { return ((L_QListWidget*)self)->b_dragEnterEvent(a0); }
/*@QListWidget_v_dragEnterEvent*/ E void q_QListWidget_v_dragEnterEvent_set(void*self, void*d, CR f, DR r) { ((L_QListWidget*)self)->h.set(14, d, f, r); }
/*@QListWidget_v_mouseDoubleClickEvent*/ E void q_QListWidget_v_mouseDoubleClickEvent(void*self, void*a0) { return ((L_QListWidget*)self)->b_mouseDoubleClickEvent(a0); }
/*@QListWidget_v_mouseDoubleClickEvent*/ E void q_QListWidget_v_mouseDoubleClickEvent_set(void*self, void*d, CR f, DR r) { ((L_QListWidget*)self)->h.set(23, d, f, r); }
/*@QListWidget_v_mousePressEvent*/ E void q_QListWidget_v_mousePressEvent(void*self, void*a0) { return ((L_QListWidget*)self)->b_mousePressEvent(a0); }
/*@QListWidget_v_mousePressEvent*/ E void q_QListWidget_v_mousePressEvent_set(void*self, void*d, CR f, DR r) { ((L_QListWidget*)self)->h.set(20, d, f, r); }
/*@QListWidget_v_contextMenuEvent*/ E void q_QListWidget_v_contextMenuEvent(void*self, void*a0) { return ((L_QListWidget*)self)->b_contextMenuEvent(a0); }
/*@QListWidget_v_contextMenuEvent*/ E void q_QListWidget_v_contextMenuEvent_set(void*self, void*d, CR f, DR r) { ((L_QListWidget*)self)->h.set(6, d, f, r); }
/*@QListWidget_v_sizeHint*/ E void* q_QListWidget_v_sizeHint(void*self) { return ((L_QListWidget*)self)->b_sizeHint(); }
/*@QListWidget_v_sizeHint*/ E void q_QListWidget_v_sizeHint_set(void*self, void*d, CR f, DR r) { ((L_QListWidget*)self)->h.set(12, d, f, r); }
/*@QListWidget_v_minimumSizeHint*/ E void* q_QListWidget_v_minimumSizeHint(void*self) { return ((L_QListWidget*)self)->b_minimumSizeHint(); }
/*@QListWidget_v_minimumSizeHint*/ E void q_QListWidget_v_minimumSizeHint_set(void*self, void*d, CR f, DR r) { ((L_QListWidget*)self)->h.set(13, d, f, r); }
/*@QListWidget_v_changeEvent*/ E void q_QListWidget_v_changeEvent(void*self, void*a0) { return ((L_QListWidget*)self)->b_changeEvent(a0); }
/*@QListWidget_v_changeEvent*/ E void q_QListWidget_v_changeEvent_set(void*self, void*d, CR f, DR r) { ((L_QListWidget*)self)->h.set(30, d, f, r); }
/*@QListWidget_v_hideEvent*/ E void q_QListWidget_v_hideEvent(void*self, void*a0) { return ((L_QListWidget*)self)->b_hideEvent(a0); }
/*@QListWidget_v_hideEvent*/ E void q_QListWidget_v_hideEvent_set(void*self, void*d, CR f, DR r) { ((L_QListWidget*)self)->h.set(10, d, f, r); }
/*@QListWidget_v_showEvent*/ E void q_QListWidget_v_showEvent(void*self, void*a0) { return ((L_QListWidget*)self)->b_showEvent(a0); }
/*@QListWidget_v_showEvent*/ E void q_QListWidget_v_showEvent_set(void*self, void*d, CR f, DR r) { ((L_QListWidget*)self)->h.set(5, d, f, r); }
/*@QListWidget_v_closeEvent*/ E void q_QListWidget_v_closeEvent(void*self, void*a0) { return ((L_QListWidget*)self)->b_closeEvent(a0); }
/*@QListWidget_v_closeEvent*/ E void q_QListWidget_v_closeEvent_set(void*self, void*d, CR f, DR r) { ((L_QListWidget*)self)->h.set(4, d, f, r); }
/*@QListWidget_v_moveEvent*/ E void q_QListWidget_v_moveEvent(void*self, void*a0) { return ((L_QListWidget*)self)->b_moveEvent(a0); }
/*@QListWidget_v_moveEvent*/ E void q_QListWidget_v_moveEvent_set(void*self, void*d, CR f, DR r) { ((L_QListWidget*)self)->h.set(29, d, f, r); }
/*@QListWidget_v_leaveEvent*/ E void q_QListWidget_v_leaveEvent(void*self, void*a0) { return ((L_QListWidget*)self)->b_leaveEvent(a0); }
/*@QListWidget_v_leaveEvent*/ E void q_QListWidget_v_leaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QListWidget*)self)->h.set(19, d, f, r); }
/*@QListWidget_v_enterEvent*/ E void q_QListWidget_v_enterEvent(void*self, void*a0) { return ((L_QListWidget*)self)->b_enterEvent(a0); }
/*@QListWidget_v_enterEvent*/ E void q_QListWidget_v_enterEvent_set(void*self, void*d, CR f, DR r) { ((L_QListWidget*)self)->h.set(18, d, f, r); }
/*@QMainWindow_new*/ E void* q_QMainWindow_new() { return reg(new L_QMainWindow()); }
/*@QMainWindow_centralWidget*/ E void* q_QMainWindow_centralWidget(void*self) { return reg((QObject*)(((QMainWindow*)self)->centralWidget())); }
/*@QMainWindow_new_Widget*/ E void* q_QMainWindow_new_Widget(void*a0) { return reg(new L_QMainWindow((QWidget*)a0)); }
/*@QMainWindow_setCentralWidget*/ E void q_QMainWindow_setCentralWidget(void*self, void*a0) { ((QMainWindow*)self)->setCentralWidget((QWidget*)a0); }
/*@QMainWindow_setToolButtonStyle*/ E void q_QMainWindow_setToolButtonStyle(void*self, long long a0) { ((QMainWindow*)self)->setToolButtonStyle(static_cast<Qt::ToolButtonStyle>(a0)); }
/*@QMainWindow_setIconSize*/ E void q_QMainWindow_setIconSize(void*self, void*a0) { ((QMainWindow*)self)->setIconSize(*(QSize*)a0); }
/*@QMainWindow_new_Widget_WindowType*/ E void* q_QMainWindow_new_Widget_WindowType(void*a0, long long a1) { return reg(new L_QMainWindow((QWidget*)a0, static_cast<Qt::WindowType>(a1))); }
/*@QMainWindow_v_event*/ E int q_QMainWindow_v_event(void*self, void*a0) { return ((L_QMainWindow*)self)->b_event(a0); }
/*@QMainWindow_v_event*/ E void q_QMainWindow_v_event_set(void*self, void*d, CR f, DR r) { ((L_QMainWindow*)self)->h.set(25, d, f, r); }
/*@QMainWindow_v_contextMenuEvent*/ E void q_QMainWindow_v_contextMenuEvent(void*self, void*a0) { return ((L_QMainWindow*)self)->b_contextMenuEvent(a0); }
/*@QMainWindow_v_contextMenuEvent*/ E void q_QMainWindow_v_contextMenuEvent_set(void*self, void*d, CR f, DR r) { ((L_QMainWindow*)self)->h.set(6, d, f, r); }
/*@QMainWindow_v_changeEvent*/ E void q_QMainWindow_v_changeEvent(void*self, void*a0) { return ((L_QMainWindow*)self)->b_changeEvent(a0); }
/*@QMainWindow_v_changeEvent*/ E void q_QMainWindow_v_changeEvent_set(void*self, void*d, CR f, DR r) { ((L_QMainWindow*)self)->h.set(30, d, f, r); }
/*@QMainWindow_v_hideEvent*/ E void q_QMainWindow_v_hideEvent(void*self, void*a0) { return ((L_QMainWindow*)self)->b_hideEvent(a0); }
/*@QMainWindow_v_hideEvent*/ E void q_QMainWindow_v_hideEvent_set(void*self, void*d, CR f, DR r) { ((L_QMainWindow*)self)->h.set(10, d, f, r); }
/*@QMainWindow_v_showEvent*/ E void q_QMainWindow_v_showEvent(void*self, void*a0) { return ((L_QMainWindow*)self)->b_showEvent(a0); }
/*@QMainWindow_v_showEvent*/ E void q_QMainWindow_v_showEvent_set(void*self, void*d, CR f, DR r) { ((L_QMainWindow*)self)->h.set(5, d, f, r); }
/*@QMainWindow_v_dropEvent*/ E void q_QMainWindow_v_dropEvent(void*self, void*a0) { return ((L_QMainWindow*)self)->b_dropEvent(a0); }
/*@QMainWindow_v_dropEvent*/ E void q_QMainWindow_v_dropEvent_set(void*self, void*d, CR f, DR r) { ((L_QMainWindow*)self)->h.set(17, d, f, r); }
/*@QMainWindow_v_dragLeaveEvent*/ E void q_QMainWindow_v_dragLeaveEvent(void*self, void*a0) { return ((L_QMainWindow*)self)->b_dragLeaveEvent(a0); }
/*@QMainWindow_v_dragLeaveEvent*/ E void q_QMainWindow_v_dragLeaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QMainWindow*)self)->h.set(16, d, f, r); }
/*@QMainWindow_v_dragMoveEvent*/ E void q_QMainWindow_v_dragMoveEvent(void*self, void*a0) { return ((L_QMainWindow*)self)->b_dragMoveEvent(a0); }
/*@QMainWindow_v_dragMoveEvent*/ E void q_QMainWindow_v_dragMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QMainWindow*)self)->h.set(15, d, f, r); }
/*@QMainWindow_v_dragEnterEvent*/ E void q_QMainWindow_v_dragEnterEvent(void*self, void*a0) { return ((L_QMainWindow*)self)->b_dragEnterEvent(a0); }
/*@QMainWindow_v_dragEnterEvent*/ E void q_QMainWindow_v_dragEnterEvent_set(void*self, void*d, CR f, DR r) { ((L_QMainWindow*)self)->h.set(14, d, f, r); }
/*@QMainWindow_v_closeEvent*/ E void q_QMainWindow_v_closeEvent(void*self, void*a0) { return ((L_QMainWindow*)self)->b_closeEvent(a0); }
/*@QMainWindow_v_closeEvent*/ E void q_QMainWindow_v_closeEvent_set(void*self, void*d, CR f, DR r) { ((L_QMainWindow*)self)->h.set(4, d, f, r); }
/*@QMainWindow_v_resizeEvent*/ E void q_QMainWindow_v_resizeEvent(void*self, void*a0) { return ((L_QMainWindow*)self)->b_resizeEvent(a0); }
/*@QMainWindow_v_resizeEvent*/ E void q_QMainWindow_v_resizeEvent_set(void*self, void*d, CR f, DR r) { ((L_QMainWindow*)self)->h.set(3, d, f, r); }
/*@QMainWindow_v_moveEvent*/ E void q_QMainWindow_v_moveEvent(void*self, void*a0) { return ((L_QMainWindow*)self)->b_moveEvent(a0); }
/*@QMainWindow_v_moveEvent*/ E void q_QMainWindow_v_moveEvent_set(void*self, void*d, CR f, DR r) { ((L_QMainWindow*)self)->h.set(29, d, f, r); }
/*@QMainWindow_v_paintEvent*/ E void q_QMainWindow_v_paintEvent(void*self, void*a0) { return ((L_QMainWindow*)self)->b_paintEvent(a0); }
/*@QMainWindow_v_paintEvent*/ E void q_QMainWindow_v_paintEvent_set(void*self, void*d, CR f, DR r) { ((L_QMainWindow*)self)->h.set(8, d, f, r); }
/*@QMainWindow_v_leaveEvent*/ E void q_QMainWindow_v_leaveEvent(void*self, void*a0) { return ((L_QMainWindow*)self)->b_leaveEvent(a0); }
/*@QMainWindow_v_leaveEvent*/ E void q_QMainWindow_v_leaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QMainWindow*)self)->h.set(19, d, f, r); }
/*@QMainWindow_v_enterEvent*/ E void q_QMainWindow_v_enterEvent(void*self, void*a0) { return ((L_QMainWindow*)self)->b_enterEvent(a0); }
/*@QMainWindow_v_enterEvent*/ E void q_QMainWindow_v_enterEvent_set(void*self, void*d, CR f, DR r) { ((L_QMainWindow*)self)->h.set(18, d, f, r); }
/*@QMainWindow_v_keyPressEvent*/ E void q_QMainWindow_v_keyPressEvent(void*self, void*a0) { return ((L_QMainWindow*)self)->b_keyPressEvent(a0); }
/*@QMainWindow_v_keyPressEvent*/ E void q_QMainWindow_v_keyPressEvent_set(void*self, void*d, CR f, DR r) { ((L_QMainWindow*)self)->h.set(21, d, f, r); }
/*@QMainWindow_v_wheelEvent*/ E void q_QMainWindow_v_wheelEvent(void*self, void*a0) { return ((L_QMainWindow*)self)->b_wheelEvent(a0); }
/*@QMainWindow_v_wheelEvent*/ E void q_QMainWindow_v_wheelEvent_set(void*self, void*d, CR f, DR r) { ((L_QMainWindow*)self)->h.set(11, d, f, r); }
/*@QMainWindow_v_mouseMoveEvent*/ E void q_QMainWindow_v_mouseMoveEvent(void*self, void*a0) { return ((L_QMainWindow*)self)->b_mouseMoveEvent(a0); }
/*@QMainWindow_v_mouseMoveEvent*/ E void q_QMainWindow_v_mouseMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QMainWindow*)self)->h.set(9, d, f, r); }
/*@QMainWindow_v_mouseDoubleClickEvent*/ E void q_QMainWindow_v_mouseDoubleClickEvent(void*self, void*a0) { return ((L_QMainWindow*)self)->b_mouseDoubleClickEvent(a0); }
/*@QMainWindow_v_mouseDoubleClickEvent*/ E void q_QMainWindow_v_mouseDoubleClickEvent_set(void*self, void*d, CR f, DR r) { ((L_QMainWindow*)self)->h.set(23, d, f, r); }
/*@QMainWindow_v_mouseReleaseEvent*/ E void q_QMainWindow_v_mouseReleaseEvent(void*self, void*a0) { return ((L_QMainWindow*)self)->b_mouseReleaseEvent(a0); }
/*@QMainWindow_v_mouseReleaseEvent*/ E void q_QMainWindow_v_mouseReleaseEvent_set(void*self, void*d, CR f, DR r) { ((L_QMainWindow*)self)->h.set(22, d, f, r); }
/*@QMainWindow_v_mousePressEvent*/ E void q_QMainWindow_v_mousePressEvent(void*self, void*a0) { return ((L_QMainWindow*)self)->b_mousePressEvent(a0); }
/*@QMainWindow_v_mousePressEvent*/ E void q_QMainWindow_v_mousePressEvent_set(void*self, void*d, CR f, DR r) { ((L_QMainWindow*)self)->h.set(20, d, f, r); }
/*@QMainWindow_v_minimumSizeHint*/ E void* q_QMainWindow_v_minimumSizeHint(void*self) { return ((L_QMainWindow*)self)->b_minimumSizeHint(); }
/*@QMainWindow_v_minimumSizeHint*/ E void q_QMainWindow_v_minimumSizeHint_set(void*self, void*d, CR f, DR r) { ((L_QMainWindow*)self)->h.set(13, d, f, r); }
/*@QMainWindow_v_sizeHint*/ E void* q_QMainWindow_v_sizeHint(void*self) { return ((L_QMainWindow*)self)->b_sizeHint(); }
/*@QMainWindow_v_sizeHint*/ E void q_QMainWindow_v_sizeHint_set(void*self, void*d, CR f, DR r) { ((L_QMainWindow*)self)->h.set(12, d, f, r); }
/*@QMainWindow_v_eventFilter*/ E int q_QMainWindow_v_eventFilter(void*self, void*a0, void*a1) { return ((L_QMainWindow*)self)->b_eventFilter(a0, a1); }
/*@QMainWindow_v_eventFilter*/ E void q_QMainWindow_v_eventFilter_set(void*self, void*d, CR f, DR r) { ((L_QMainWindow*)self)->h.set(0, d, f, r); }
/*@QMenu_new*/ E void* q_QMenu_new() { return reg(new L_QMenu()); }
/*@QMenu_isEmpty*/ E int q_QMenu_isEmpty(void*self) { return ((QMenu*)self)->isEmpty()?1:0; }
/*@QMenu_icon*/ E void* q_QMenu_icon(void*self) { return new QIcon(((QMenu*)self)->icon()); }
/*@QMenu_title*/ E void* q_QMenu_title(void*self) { return new QString(((QMenu*)self)->title()); }
/*@QMenu_menuAction*/ E void* q_QMenu_menuAction(void*self) { return reg((QObject*)(((QMenu*)self)->menuAction())); }
/*@QMenu_sizeHint*/ E void* q_QMenu_sizeHint(void*self) { return new QSize(((QMenu*)self)->sizeHint()); }
/*@QMenu_exec*/ E void* q_QMenu_exec(void*self) { return reg((QObject*)(((QMenu*)self)->exec())); }
/*@QMenu_clear*/ E void q_QMenu_clear(void*self) { ((QMenu*)self)->clear(); }
/*@QMenu_addSeparator*/ E void* q_QMenu_addSeparator(void*self) { return reg((QObject*)(((QMenu*)self)->addSeparator())); }
/*@QMenu_new_Widget*/ E void* q_QMenu_new_Widget(void*a0) { return reg(new L_QMenu((QWidget*)a0)); }
/*@QMenu_new_s*/ E void* q_QMenu_new_s(const char*a0, size_t n0) { return reg(new L_QMenu(QString::fromUtf8(a0,n0))); }
/*@QMenu_setIcon*/ E void q_QMenu_setIcon(void*self, void*a0) { ((QMenu*)self)->setIcon(*(QIcon*)a0); }
/*@QMenu_exec_Point*/ E void* q_QMenu_exec_Point(void*self, void*a0) { return reg((QObject*)(((QMenu*)self)->exec(*(QPoint*)a0))); }
/*@QMenu_popup*/ E void q_QMenu_popup(void*self, void*a0) { ((QMenu*)self)->popup(*(QPoint*)a0); }
/*@QMenu_addMenu*/ E void* q_QMenu_addMenu(void*self, void*a0) { return reg((QObject*)(((QMenu*)self)->addMenu((QMenu*)a0))); }
/*@QMenu_addMenu_s*/ E void* q_QMenu_addMenu_s(void*self, const char*a0, size_t n0) { return reg((QObject*)(((QMenu*)self)->addMenu(QString::fromUtf8(a0,n0)))); }
/*@QMenu_new_s_Widget*/ E void* q_QMenu_new_s_Widget(const char*a0, size_t n0, void*a1) { return reg(new L_QMenu(QString::fromUtf8(a0,n0), (QWidget*)a1)); }
/*@QMenu_exec_Point_Action*/ E void* q_QMenu_exec_Point_Action(void*self, void*a0, void*a1) { return reg((QObject*)(((QMenu*)self)->exec(*(QPoint*)a0, (QAction*)a1))); }
/*@QMenu_popup_Point_Action*/ E void q_QMenu_popup_Point_Action(void*self, void*a0, void*a1) { ((QMenu*)self)->popup(*(QPoint*)a0, (QAction*)a1); }
/*@QMenu_addMenu_Icon_s*/ E void* q_QMenu_addMenu_Icon_s(void*self, void*a0, const char*a1, size_t n1) { return reg((QObject*)(((QMenu*)self)->addMenu(*(QIcon*)a0, QString::fromUtf8(a1,n1)))); }
/*@QMenu_on_triggered*/ E void q_QMenu_on_triggered(void*self, void*ctx, void*d, CB f, DR r) { sig(((QMenu*)self), (&QMenu::triggered), ctx, mk1<QAction*>(d,f,r)); }
/*@QMenu_on_aboutToShow*/ E void q_QMenu_on_aboutToShow(void*self, void*ctx, void*d, CB f, DR r) { sig(((QMenu*)self), (&QMenu::aboutToShow), ctx, mk0(d,f,r)); }
/*@QMenu_on_aboutToHide*/ E void q_QMenu_on_aboutToHide(void*self, void*ctx, void*d, CB f, DR r) { sig(((QMenu*)self), (&QMenu::aboutToHide), ctx, mk0(d,f,r)); }
/*@QMenu_v_event*/ E int q_QMenu_v_event(void*self, void*a0) { return ((L_QMenu*)self)->b_event(a0); }
/*@QMenu_v_event*/ E void q_QMenu_v_event_set(void*self, void*d, CR f, DR r) { ((L_QMenu*)self)->h.set(25, d, f, r); }
/*@QMenu_v_paintEvent*/ E void q_QMenu_v_paintEvent(void*self, void*a0) { return ((L_QMenu*)self)->b_paintEvent(a0); }
/*@QMenu_v_paintEvent*/ E void q_QMenu_v_paintEvent_set(void*self, void*d, CR f, DR r) { ((L_QMenu*)self)->h.set(8, d, f, r); }
/*@QMenu_v_hideEvent*/ E void q_QMenu_v_hideEvent(void*self, void*a0) { return ((L_QMenu*)self)->b_hideEvent(a0); }
/*@QMenu_v_hideEvent*/ E void q_QMenu_v_hideEvent_set(void*self, void*d, CR f, DR r) { ((L_QMenu*)self)->h.set(10, d, f, r); }
/*@QMenu_v_leaveEvent*/ E void q_QMenu_v_leaveEvent(void*self, void*a0) { return ((L_QMenu*)self)->b_leaveEvent(a0); }
/*@QMenu_v_leaveEvent*/ E void q_QMenu_v_leaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QMenu*)self)->h.set(19, d, f, r); }
/*@QMenu_v_enterEvent*/ E void q_QMenu_v_enterEvent(void*self, void*a0) { return ((L_QMenu*)self)->b_enterEvent(a0); }
/*@QMenu_v_enterEvent*/ E void q_QMenu_v_enterEvent_set(void*self, void*d, CR f, DR r) { ((L_QMenu*)self)->h.set(18, d, f, r); }
/*@QMenu_v_wheelEvent*/ E void q_QMenu_v_wheelEvent(void*self, void*a0) { return ((L_QMenu*)self)->b_wheelEvent(a0); }
/*@QMenu_v_wheelEvent*/ E void q_QMenu_v_wheelEvent_set(void*self, void*d, CR f, DR r) { ((L_QMenu*)self)->h.set(11, d, f, r); }
/*@QMenu_v_mouseMoveEvent*/ E void q_QMenu_v_mouseMoveEvent(void*self, void*a0) { return ((L_QMenu*)self)->b_mouseMoveEvent(a0); }
/*@QMenu_v_mouseMoveEvent*/ E void q_QMenu_v_mouseMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QMenu*)self)->h.set(9, d, f, r); }
/*@QMenu_v_mousePressEvent*/ E void q_QMenu_v_mousePressEvent(void*self, void*a0) { return ((L_QMenu*)self)->b_mousePressEvent(a0); }
/*@QMenu_v_mousePressEvent*/ E void q_QMenu_v_mousePressEvent_set(void*self, void*d, CR f, DR r) { ((L_QMenu*)self)->h.set(20, d, f, r); }
/*@QMenu_v_mouseReleaseEvent*/ E void q_QMenu_v_mouseReleaseEvent(void*self, void*a0) { return ((L_QMenu*)self)->b_mouseReleaseEvent(a0); }
/*@QMenu_v_mouseReleaseEvent*/ E void q_QMenu_v_mouseReleaseEvent_set(void*self, void*d, CR f, DR r) { ((L_QMenu*)self)->h.set(22, d, f, r); }
/*@QMenu_v_keyPressEvent*/ E void q_QMenu_v_keyPressEvent(void*self, void*a0) { return ((L_QMenu*)self)->b_keyPressEvent(a0); }
/*@QMenu_v_keyPressEvent*/ E void q_QMenu_v_keyPressEvent_set(void*self, void*d, CR f, DR r) { ((L_QMenu*)self)->h.set(21, d, f, r); }
/*@QMenu_v_changeEvent*/ E void q_QMenu_v_changeEvent(void*self, void*a0) { return ((L_QMenu*)self)->b_changeEvent(a0); }
/*@QMenu_v_changeEvent*/ E void q_QMenu_v_changeEvent_set(void*self, void*d, CR f, DR r) { ((L_QMenu*)self)->h.set(30, d, f, r); }
/*@QMenu_v_sizeHint*/ E void* q_QMenu_v_sizeHint(void*self) { return ((L_QMenu*)self)->b_sizeHint(); }
/*@QMenu_v_sizeHint*/ E void q_QMenu_v_sizeHint_set(void*self, void*d, CR f, DR r) { ((L_QMenu*)self)->h.set(12, d, f, r); }
/*@QMenu_v_showEvent*/ E void q_QMenu_v_showEvent(void*self, void*a0) { return ((L_QMenu*)self)->b_showEvent(a0); }
/*@QMenu_v_showEvent*/ E void q_QMenu_v_showEvent_set(void*self, void*d, CR f, DR r) { ((L_QMenu*)self)->h.set(5, d, f, r); }
/*@QMenu_v_dropEvent*/ E void q_QMenu_v_dropEvent(void*self, void*a0) { return ((L_QMenu*)self)->b_dropEvent(a0); }
/*@QMenu_v_dropEvent*/ E void q_QMenu_v_dropEvent_set(void*self, void*d, CR f, DR r) { ((L_QMenu*)self)->h.set(17, d, f, r); }
/*@QMenu_v_dragLeaveEvent*/ E void q_QMenu_v_dragLeaveEvent(void*self, void*a0) { return ((L_QMenu*)self)->b_dragLeaveEvent(a0); }
/*@QMenu_v_dragLeaveEvent*/ E void q_QMenu_v_dragLeaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QMenu*)self)->h.set(16, d, f, r); }
/*@QMenu_v_dragMoveEvent*/ E void q_QMenu_v_dragMoveEvent(void*self, void*a0) { return ((L_QMenu*)self)->b_dragMoveEvent(a0); }
/*@QMenu_v_dragMoveEvent*/ E void q_QMenu_v_dragMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QMenu*)self)->h.set(15, d, f, r); }
/*@QMenu_v_dragEnterEvent*/ E void q_QMenu_v_dragEnterEvent(void*self, void*a0) { return ((L_QMenu*)self)->b_dragEnterEvent(a0); }
/*@QMenu_v_dragEnterEvent*/ E void q_QMenu_v_dragEnterEvent_set(void*self, void*d, CR f, DR r) { ((L_QMenu*)self)->h.set(14, d, f, r); }
/*@QMenu_v_contextMenuEvent*/ E void q_QMenu_v_contextMenuEvent(void*self, void*a0) { return ((L_QMenu*)self)->b_contextMenuEvent(a0); }
/*@QMenu_v_contextMenuEvent*/ E void q_QMenu_v_contextMenuEvent_set(void*self, void*d, CR f, DR r) { ((L_QMenu*)self)->h.set(6, d, f, r); }
/*@QMenu_v_closeEvent*/ E void q_QMenu_v_closeEvent(void*self, void*a0) { return ((L_QMenu*)self)->b_closeEvent(a0); }
/*@QMenu_v_closeEvent*/ E void q_QMenu_v_closeEvent_set(void*self, void*d, CR f, DR r) { ((L_QMenu*)self)->h.set(4, d, f, r); }
/*@QMenu_v_resizeEvent*/ E void q_QMenu_v_resizeEvent(void*self, void*a0) { return ((L_QMenu*)self)->b_resizeEvent(a0); }
/*@QMenu_v_resizeEvent*/ E void q_QMenu_v_resizeEvent_set(void*self, void*d, CR f, DR r) { ((L_QMenu*)self)->h.set(3, d, f, r); }
/*@QMenu_v_moveEvent*/ E void q_QMenu_v_moveEvent(void*self, void*a0) { return ((L_QMenu*)self)->b_moveEvent(a0); }
/*@QMenu_v_moveEvent*/ E void q_QMenu_v_moveEvent_set(void*self, void*d, CR f, DR r) { ((L_QMenu*)self)->h.set(29, d, f, r); }
/*@QMenu_v_mouseDoubleClickEvent*/ E void q_QMenu_v_mouseDoubleClickEvent(void*self, void*a0) { return ((L_QMenu*)self)->b_mouseDoubleClickEvent(a0); }
/*@QMenu_v_mouseDoubleClickEvent*/ E void q_QMenu_v_mouseDoubleClickEvent_set(void*self, void*d, CR f, DR r) { ((L_QMenu*)self)->h.set(23, d, f, r); }
/*@QMenu_v_minimumSizeHint*/ E void* q_QMenu_v_minimumSizeHint(void*self) { return ((L_QMenu*)self)->b_minimumSizeHint(); }
/*@QMenu_v_minimumSizeHint*/ E void q_QMenu_v_minimumSizeHint_set(void*self, void*d, CR f, DR r) { ((L_QMenu*)self)->h.set(13, d, f, r); }
/*@QMenu_v_eventFilter*/ E int q_QMenu_v_eventFilter(void*self, void*a0, void*a1) { return ((L_QMenu*)self)->b_eventFilter(a0, a1); }
/*@QMenu_v_eventFilter*/ E void q_QMenu_v_eventFilter_set(void*self, void*d, CR f, DR r) { ((L_QMenu*)self)->h.set(0, d, f, r); }
/*@QMessageBox_new*/ E void* q_QMessageBox_new() { return reg(new QMessageBox()); }
/*@QMessageBox_textInteractionFlags*/ E long long q_QMessageBox_textInteractionFlags(void*self) { return (long long)(((QMessageBox*)self)->textInteractionFlags()); }
/*@QMessageBox_buttons*/ E void* q_QMessageBox_buttons(void*self) { return packlist(((QMessageBox*)self)->buttons()); }
/*@QMessageBox_open*/ E void q_QMessageBox_open(void*self) { ((QMessageBox*)self)->open(); }
/*@QMessageBox_clickedButton*/ E void* q_QMessageBox_clickedButton(void*self) { return reg((QObject*)(((QMessageBox*)self)->clickedButton())); }
/*@QMessageBox_textFormat*/ E long long q_QMessageBox_textFormat(void*self) { return (long long)(((QMessageBox*)self)->textFormat()); }
/*@QMessageBox_icon*/ E long long q_QMessageBox_icon(void*self) { return (long long)(((QMessageBox*)self)->icon()); }
/*@QMessageBox_text*/ E void* q_QMessageBox_text(void*self) { return new QString(((QMessageBox*)self)->text()); }
/*@QMessageBox_new_Widget*/ E void* q_QMessageBox_new_Widget(void*a0) { return reg(new QMessageBox((QWidget*)a0)); }
/*@QMessageBox_setTextInteractionFlags*/ E void q_QMessageBox_setTextInteractionFlags(void*self, long long a0) { ((QMessageBox*)self)->setTextInteractionFlags(static_cast<Qt::TextInteractionFlag>(a0)); }
/*@QMessageBox_setWindowTitle*/ E void q_QMessageBox_setWindowTitle(void*self, const char*a0, size_t n0) { ((QMessageBox*)self)->setWindowTitle(QString::fromUtf8(a0,n0)); }
/*@QMessageBox_button*/ E void* q_QMessageBox_button(void*self, long long a0) { return reg((QObject*)(((QMessageBox*)self)->button(static_cast<QMessageBox::StandardButton>(a0)))); }
/*@QMessageBox_removeButton*/ E void q_QMessageBox_removeButton(void*self, void*a0) { ((QMessageBox*)self)->removeButton((QAbstractButton*)a0); }
/*@QMessageBox_addButton*/ E void* q_QMessageBox_addButton(void*self, long long a0) { return reg((QObject*)(((QMessageBox*)self)->addButton(static_cast<QMessageBox::StandardButton>(a0)))); }
/*@QMessageBox_setTextFormat*/ E void q_QMessageBox_setTextFormat(void*self, long long a0) { ((QMessageBox*)self)->setTextFormat(static_cast<Qt::TextFormat>(a0)); }
/*@QMessageBox_setIcon*/ E void q_QMessageBox_setIcon(void*self, long long a0) { ((QMessageBox*)self)->setIcon(static_cast<QMessageBox::Icon>(a0)); }
/*@QMessageBox_setText*/ E void q_QMessageBox_setText(void*self, const char*a0, size_t n0) { ((QMessageBox*)self)->setText(QString::fromUtf8(a0,n0)); }
/*@QMessageBox_addButton_AbstractButton_ButtonRole*/ E void q_QMessageBox_addButton_AbstractButton_ButtonRole(void*self, void*a0, long long a1) { ((QMessageBox*)self)->addButton((QAbstractButton*)a0, static_cast<QMessageBox::ButtonRole>(a1)); }
/*@QMessageBox_addButton_s_ButtonRole*/ E void* q_QMessageBox_addButton_s_ButtonRole(void*self, const char*a0, size_t n0, long long a1) { return reg((QObject*)(((QMessageBox*)self)->addButton(QString::fromUtf8(a0,n0), static_cast<QMessageBox::ButtonRole>(a1)))); }
/*@QMessageBox_new_Icon_s_s*/ E void* q_QMessageBox_new_Icon_s_s(long long a0, const char*a1, size_t n1, const char*a2, size_t n2) { return reg(new QMessageBox(static_cast<QMessageBox::Icon>(a0), QString::fromUtf8(a1,n1), QString::fromUtf8(a2,n2))); }
/*@QMessageBox_about*/ E void q_QMessageBox_about(void*a0, const char*a1, size_t n1, const char*a2, size_t n2) { QMessageBox::about((QWidget*)a0, QString::fromUtf8(a1,n1), QString::fromUtf8(a2,n2)); }
/*@QMessageBox_warning*/ E long long q_QMessageBox_warning(void*a0, const char*a1, size_t n1, const char*a2, size_t n2) { return (long long)(QMessageBox::warning((QWidget*)a0, QString::fromUtf8(a1,n1), QString::fromUtf8(a2,n2))); }
/*@QMessageBox_question*/ E long long q_QMessageBox_question(void*a0, const char*a1, size_t n1, const char*a2, size_t n2) { return (long long)(QMessageBox::question((QWidget*)a0, QString::fromUtf8(a1,n1), QString::fromUtf8(a2,n2))); }
/*@QMessageBox_information*/ E long long q_QMessageBox_information(void*a0, const char*a1, size_t n1, const char*a2, size_t n2) { return (long long)(QMessageBox::information((QWidget*)a0, QString::fromUtf8(a1,n1), QString::fromUtf8(a2,n2))); }
/*@QMessageBox_new_Icon_s_s_StandardButton*/ E void* q_QMessageBox_new_Icon_s_s_StandardButton(long long a0, const char*a1, size_t n1, const char*a2, size_t n2, long long a3) { return reg(new QMessageBox(static_cast<QMessageBox::Icon>(a0), QString::fromUtf8(a1,n1), QString::fromUtf8(a2,n2), static_cast<QMessageBox::StandardButton>(a3))); }
/*@QMessageBox_warning_Widget_s_s_StandardButton*/ E long long q_QMessageBox_warning_Widget_s_s_StandardButton(void*a0, const char*a1, size_t n1, const char*a2, size_t n2, long long a3) { return (long long)(QMessageBox::warning((QWidget*)a0, QString::fromUtf8(a1,n1), QString::fromUtf8(a2,n2), static_cast<QMessageBox::StandardButton>(a3))); }
/*@QMessageBox_question_Widget_s_s_StandardButton*/ E long long q_QMessageBox_question_Widget_s_s_StandardButton(void*a0, const char*a1, size_t n1, const char*a2, size_t n2, long long a3) { return (long long)(QMessageBox::question((QWidget*)a0, QString::fromUtf8(a1,n1), QString::fromUtf8(a2,n2), static_cast<QMessageBox::StandardButton>(a3))); }
/*@QMessageBox_information_Widget_s_s_StandardButton*/ E long long q_QMessageBox_information_Widget_s_s_StandardButton(void*a0, const char*a1, size_t n1, const char*a2, size_t n2, long long a3) { return (long long)(QMessageBox::information((QWidget*)a0, QString::fromUtf8(a1,n1), QString::fromUtf8(a2,n2), static_cast<QMessageBox::StandardButton>(a3))); }
/*@QMessageBox_new_Icon_s_s_StandardButton_Widget*/ E void* q_QMessageBox_new_Icon_s_s_StandardButton_Widget(long long a0, const char*a1, size_t n1, const char*a2, size_t n2, long long a3, void*a4) { return reg(new QMessageBox(static_cast<QMessageBox::Icon>(a0), QString::fromUtf8(a1,n1), QString::fromUtf8(a2,n2), static_cast<QMessageBox::StandardButton>(a3), (QWidget*)a4)); }
/*@QMessageBox_warning_Widget_s_s_StandardButton_StandardButton*/ E long long q_QMessageBox_warning_Widget_s_s_StandardButton_StandardButton(void*a0, const char*a1, size_t n1, const char*a2, size_t n2, long long a3, long long a4) { return (long long)(QMessageBox::warning((QWidget*)a0, QString::fromUtf8(a1,n1), QString::fromUtf8(a2,n2), static_cast<QMessageBox::StandardButton>(a3), static_cast<QMessageBox::StandardButton>(a4))); }
/*@QMessageBox_question_Widget_s_s_StandardButton_StandardButton*/ E long long q_QMessageBox_question_Widget_s_s_StandardButton_StandardButton(void*a0, const char*a1, size_t n1, const char*a2, size_t n2, long long a3, long long a4) { return (long long)(QMessageBox::question((QWidget*)a0, QString::fromUtf8(a1,n1), QString::fromUtf8(a2,n2), static_cast<QMessageBox::StandardButton>(a3), static_cast<QMessageBox::StandardButton>(a4))); }
/*@QMessageBox_information_Widget_s_s_StandardButton_StandardButton*/ E long long q_QMessageBox_information_Widget_s_s_StandardButton_StandardButton(void*a0, const char*a1, size_t n1, const char*a2, size_t n2, long long a3, long long a4) { return (long long)(QMessageBox::information((QWidget*)a0, QString::fromUtf8(a1,n1), QString::fromUtf8(a2,n2), static_cast<QMessageBox::StandardButton>(a3), static_cast<QMessageBox::StandardButton>(a4))); }
/*@QMessageBox_new_Icon_s_s_StandardButton_Widget_WindowType*/ E void* q_QMessageBox_new_Icon_s_s_StandardButton_Widget_WindowType(long long a0, const char*a1, size_t n1, const char*a2, size_t n2, long long a3, void*a4, long long a5) { return reg(new QMessageBox(static_cast<QMessageBox::Icon>(a0), QString::fromUtf8(a1,n1), QString::fromUtf8(a2,n2), static_cast<QMessageBox::StandardButton>(a3), (QWidget*)a4, static_cast<Qt::WindowType>(a5))); }
/*@QPlainTextEdit_new*/ E void* q_QPlainTextEdit_new() { return reg(new L_QPlainTextEdit()); }
/*@QPlainTextEdit_placeholderText*/ E void* q_QPlainTextEdit_placeholderText(void*self) { return new QString(((QPlainTextEdit*)self)->placeholderText()); }
/*@QPlainTextEdit_selectAll*/ E void q_QPlainTextEdit_selectAll(void*self) { ((QPlainTextEdit*)self)->selectAll(); }
/*@QPlainTextEdit_clear*/ E void q_QPlainTextEdit_clear(void*self) { ((QPlainTextEdit*)self)->clear(); }
/*@QPlainTextEdit_copy*/ E void q_QPlainTextEdit_copy(void*self) { ((QPlainTextEdit*)self)->copy(); }
/*@QPlainTextEdit_toPlainText*/ E void* q_QPlainTextEdit_toPlainText(void*self) { return new QString(((QPlainTextEdit*)self)->toPlainText()); }
/*@QPlainTextEdit_textInteractionFlags*/ E long long q_QPlainTextEdit_textInteractionFlags(void*self) { return (long long)(((QPlainTextEdit*)self)->textInteractionFlags()); }
/*@QPlainTextEdit_new_Widget*/ E void* q_QPlainTextEdit_new_Widget(void*a0) { return reg(new L_QPlainTextEdit((QWidget*)a0)); }
/*@QPlainTextEdit_new_s*/ E void* q_QPlainTextEdit_new_s(const char*a0, size_t n0) { return reg(new L_QPlainTextEdit(QString::fromUtf8(a0,n0))); }
/*@QPlainTextEdit_setPlaceholderText*/ E void q_QPlainTextEdit_setPlaceholderText(void*self, const char*a0, size_t n0) { ((QPlainTextEdit*)self)->setPlaceholderText(QString::fromUtf8(a0,n0)); }
/*@QPlainTextEdit_setPlainText*/ E void q_QPlainTextEdit_setPlainText(void*self, const char*a0, size_t n0) { ((QPlainTextEdit*)self)->setPlainText(QString::fromUtf8(a0,n0)); }
/*@QPlainTextEdit_print*/ E void q_QPlainTextEdit_print(void*self, void*a0) { ((QPlainTextEdit*)self)->print((QPagedPaintDevice*)a0); }
/*@QPlainTextEdit_find*/ E int q_QPlainTextEdit_find(void*self, const char*a0, size_t n0) { return ((QPlainTextEdit*)self)->find(QString::fromUtf8(a0,n0))?1:0; }
/*@QPlainTextEdit_setTextInteractionFlags*/ E void q_QPlainTextEdit_setTextInteractionFlags(void*self, long long a0) { ((QPlainTextEdit*)self)->setTextInteractionFlags(static_cast<Qt::TextInteractionFlag>(a0)); }
/*@QPlainTextEdit_setReadOnly*/ E void q_QPlainTextEdit_setReadOnly(void*self, int a0) { ((QPlainTextEdit*)self)->setReadOnly((a0!=0)); }
/*@QPlainTextEdit_new_s_Widget*/ E void* q_QPlainTextEdit_new_s_Widget(const char*a0, size_t n0, void*a1) { return reg(new L_QPlainTextEdit(QString::fromUtf8(a0,n0), (QWidget*)a1)); }
/*@QPlainTextEdit_find_s_FindFlag*/ E int q_QPlainTextEdit_find_s_FindFlag(void*self, const char*a0, size_t n0, long long a1) { return ((QPlainTextEdit*)self)->find(QString::fromUtf8(a0,n0), static_cast<QTextDocument::FindFlag>(a1))?1:0; }
/*@QPlainTextEdit_on_textChanged*/ E void q_QPlainTextEdit_on_textChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QPlainTextEdit*)self), (&QPlainTextEdit::textChanged), ctx, mk0(d,f,r)); }
/*@QPlainTextEdit_v_wheelEvent*/ E void q_QPlainTextEdit_v_wheelEvent(void*self, void*a0) { return ((L_QPlainTextEdit*)self)->b_wheelEvent(a0); }
/*@QPlainTextEdit_v_wheelEvent*/ E void q_QPlainTextEdit_v_wheelEvent_set(void*self, void*d, CR f, DR r) { ((L_QPlainTextEdit*)self)->h.set(11, d, f, r); }
/*@QPlainTextEdit_v_changeEvent*/ E void q_QPlainTextEdit_v_changeEvent(void*self, void*a0) { return ((L_QPlainTextEdit*)self)->b_changeEvent(a0); }
/*@QPlainTextEdit_v_changeEvent*/ E void q_QPlainTextEdit_v_changeEvent_set(void*self, void*d, CR f, DR r) { ((L_QPlainTextEdit*)self)->h.set(30, d, f, r); }
/*@QPlainTextEdit_v_showEvent*/ E void q_QPlainTextEdit_v_showEvent(void*self, void*a0) { return ((L_QPlainTextEdit*)self)->b_showEvent(a0); }
/*@QPlainTextEdit_v_showEvent*/ E void q_QPlainTextEdit_v_showEvent_set(void*self, void*d, CR f, DR r) { ((L_QPlainTextEdit*)self)->h.set(5, d, f, r); }
/*@QPlainTextEdit_v_dropEvent*/ E void q_QPlainTextEdit_v_dropEvent(void*self, void*a0) { return ((L_QPlainTextEdit*)self)->b_dropEvent(a0); }
/*@QPlainTextEdit_v_dropEvent*/ E void q_QPlainTextEdit_v_dropEvent_set(void*self, void*d, CR f, DR r) { ((L_QPlainTextEdit*)self)->h.set(17, d, f, r); }
/*@QPlainTextEdit_v_dragMoveEvent*/ E void q_QPlainTextEdit_v_dragMoveEvent(void*self, void*a0) { return ((L_QPlainTextEdit*)self)->b_dragMoveEvent(a0); }
/*@QPlainTextEdit_v_dragMoveEvent*/ E void q_QPlainTextEdit_v_dragMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QPlainTextEdit*)self)->h.set(15, d, f, r); }
/*@QPlainTextEdit_v_dragLeaveEvent*/ E void q_QPlainTextEdit_v_dragLeaveEvent(void*self, void*a0) { return ((L_QPlainTextEdit*)self)->b_dragLeaveEvent(a0); }
/*@QPlainTextEdit_v_dragLeaveEvent*/ E void q_QPlainTextEdit_v_dragLeaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QPlainTextEdit*)self)->h.set(16, d, f, r); }
/*@QPlainTextEdit_v_dragEnterEvent*/ E void q_QPlainTextEdit_v_dragEnterEvent(void*self, void*a0) { return ((L_QPlainTextEdit*)self)->b_dragEnterEvent(a0); }
/*@QPlainTextEdit_v_dragEnterEvent*/ E void q_QPlainTextEdit_v_dragEnterEvent_set(void*self, void*d, CR f, DR r) { ((L_QPlainTextEdit*)self)->h.set(14, d, f, r); }
/*@QPlainTextEdit_v_contextMenuEvent*/ E void q_QPlainTextEdit_v_contextMenuEvent(void*self, void*a0) { return ((L_QPlainTextEdit*)self)->b_contextMenuEvent(a0); }
/*@QPlainTextEdit_v_contextMenuEvent*/ E void q_QPlainTextEdit_v_contextMenuEvent_set(void*self, void*d, CR f, DR r) { ((L_QPlainTextEdit*)self)->h.set(6, d, f, r); }
/*@QPlainTextEdit_v_mouseDoubleClickEvent*/ E void q_QPlainTextEdit_v_mouseDoubleClickEvent(void*self, void*a0) { return ((L_QPlainTextEdit*)self)->b_mouseDoubleClickEvent(a0); }
/*@QPlainTextEdit_v_mouseDoubleClickEvent*/ E void q_QPlainTextEdit_v_mouseDoubleClickEvent_set(void*self, void*d, CR f, DR r) { ((L_QPlainTextEdit*)self)->h.set(23, d, f, r); }
/*@QPlainTextEdit_v_mouseReleaseEvent*/ E void q_QPlainTextEdit_v_mouseReleaseEvent(void*self, void*a0) { return ((L_QPlainTextEdit*)self)->b_mouseReleaseEvent(a0); }
/*@QPlainTextEdit_v_mouseReleaseEvent*/ E void q_QPlainTextEdit_v_mouseReleaseEvent_set(void*self, void*d, CR f, DR r) { ((L_QPlainTextEdit*)self)->h.set(22, d, f, r); }
/*@QPlainTextEdit_v_mouseMoveEvent*/ E void q_QPlainTextEdit_v_mouseMoveEvent(void*self, void*a0) { return ((L_QPlainTextEdit*)self)->b_mouseMoveEvent(a0); }
/*@QPlainTextEdit_v_mouseMoveEvent*/ E void q_QPlainTextEdit_v_mouseMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QPlainTextEdit*)self)->h.set(9, d, f, r); }
/*@QPlainTextEdit_v_mousePressEvent*/ E void q_QPlainTextEdit_v_mousePressEvent(void*self, void*a0) { return ((L_QPlainTextEdit*)self)->b_mousePressEvent(a0); }
/*@QPlainTextEdit_v_mousePressEvent*/ E void q_QPlainTextEdit_v_mousePressEvent_set(void*self, void*d, CR f, DR r) { ((L_QPlainTextEdit*)self)->h.set(20, d, f, r); }
/*@QPlainTextEdit_v_paintEvent*/ E void q_QPlainTextEdit_v_paintEvent(void*self, void*a0) { return ((L_QPlainTextEdit*)self)->b_paintEvent(a0); }
/*@QPlainTextEdit_v_paintEvent*/ E void q_QPlainTextEdit_v_paintEvent_set(void*self, void*d, CR f, DR r) { ((L_QPlainTextEdit*)self)->h.set(8, d, f, r); }
/*@QPlainTextEdit_v_resizeEvent*/ E void q_QPlainTextEdit_v_resizeEvent(void*self, void*a0) { return ((L_QPlainTextEdit*)self)->b_resizeEvent(a0); }
/*@QPlainTextEdit_v_resizeEvent*/ E void q_QPlainTextEdit_v_resizeEvent_set(void*self, void*d, CR f, DR r) { ((L_QPlainTextEdit*)self)->h.set(3, d, f, r); }
/*@QPlainTextEdit_v_keyPressEvent*/ E void q_QPlainTextEdit_v_keyPressEvent(void*self, void*a0) { return ((L_QPlainTextEdit*)self)->b_keyPressEvent(a0); }
/*@QPlainTextEdit_v_keyPressEvent*/ E void q_QPlainTextEdit_v_keyPressEvent_set(void*self, void*d, CR f, DR r) { ((L_QPlainTextEdit*)self)->h.set(21, d, f, r); }
/*@QPlainTextEdit_v_event*/ E int q_QPlainTextEdit_v_event(void*self, void*a0) { return ((L_QPlainTextEdit*)self)->b_event(a0); }
/*@QPlainTextEdit_v_event*/ E void q_QPlainTextEdit_v_event_set(void*self, void*d, CR f, DR r) { ((L_QPlainTextEdit*)self)->h.set(25, d, f, r); }
/*@QPlainTextEdit_v_eventFilter*/ E int q_QPlainTextEdit_v_eventFilter(void*self, void*a0, void*a1) { return ((L_QPlainTextEdit*)self)->b_eventFilter(a0, a1); }
/*@QPlainTextEdit_v_eventFilter*/ E void q_QPlainTextEdit_v_eventFilter_set(void*self, void*d, CR f, DR r) { ((L_QPlainTextEdit*)self)->h.set(0, d, f, r); }
/*@QPlainTextEdit_v_sizeHint*/ E void* q_QPlainTextEdit_v_sizeHint(void*self) { return ((L_QPlainTextEdit*)self)->b_sizeHint(); }
/*@QPlainTextEdit_v_sizeHint*/ E void q_QPlainTextEdit_v_sizeHint_set(void*self, void*d, CR f, DR r) { ((L_QPlainTextEdit*)self)->h.set(12, d, f, r); }
/*@QPlainTextEdit_v_minimumSizeHint*/ E void* q_QPlainTextEdit_v_minimumSizeHint(void*self) { return ((L_QPlainTextEdit*)self)->b_minimumSizeHint(); }
/*@QPlainTextEdit_v_minimumSizeHint*/ E void q_QPlainTextEdit_v_minimumSizeHint_set(void*self, void*d, CR f, DR r) { ((L_QPlainTextEdit*)self)->h.set(13, d, f, r); }
/*@QPlainTextEdit_v_hideEvent*/ E void q_QPlainTextEdit_v_hideEvent(void*self, void*a0) { return ((L_QPlainTextEdit*)self)->b_hideEvent(a0); }
/*@QPlainTextEdit_v_hideEvent*/ E void q_QPlainTextEdit_v_hideEvent_set(void*self, void*d, CR f, DR r) { ((L_QPlainTextEdit*)self)->h.set(10, d, f, r); }
/*@QPlainTextEdit_v_closeEvent*/ E void q_QPlainTextEdit_v_closeEvent(void*self, void*a0) { return ((L_QPlainTextEdit*)self)->b_closeEvent(a0); }
/*@QPlainTextEdit_v_closeEvent*/ E void q_QPlainTextEdit_v_closeEvent_set(void*self, void*d, CR f, DR r) { ((L_QPlainTextEdit*)self)->h.set(4, d, f, r); }
/*@QPlainTextEdit_v_moveEvent*/ E void q_QPlainTextEdit_v_moveEvent(void*self, void*a0) { return ((L_QPlainTextEdit*)self)->b_moveEvent(a0); }
/*@QPlainTextEdit_v_moveEvent*/ E void q_QPlainTextEdit_v_moveEvent_set(void*self, void*d, CR f, DR r) { ((L_QPlainTextEdit*)self)->h.set(29, d, f, r); }
/*@QPlainTextEdit_v_leaveEvent*/ E void q_QPlainTextEdit_v_leaveEvent(void*self, void*a0) { return ((L_QPlainTextEdit*)self)->b_leaveEvent(a0); }
/*@QPlainTextEdit_v_leaveEvent*/ E void q_QPlainTextEdit_v_leaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QPlainTextEdit*)self)->h.set(19, d, f, r); }
/*@QPlainTextEdit_v_enterEvent*/ E void q_QPlainTextEdit_v_enterEvent(void*self, void*a0) { return ((L_QPlainTextEdit*)self)->b_enterEvent(a0); }
/*@QPlainTextEdit_v_enterEvent*/ E void q_QPlainTextEdit_v_enterEvent_set(void*self, void*d, CR f, DR r) { ((L_QPlainTextEdit*)self)->h.set(18, d, f, r); }
/*@QProgressBar_new*/ E void* q_QProgressBar_new() { return reg(new QProgressBar()); }
/*@QProgressBar_reset*/ E void q_QProgressBar_reset(void*self) { ((QProgressBar*)self)->reset(); }
/*@QProgressBar_format*/ E void* q_QProgressBar_format(void*self) { return new QString(((QProgressBar*)self)->format()); }
/*@QProgressBar_orientation*/ E long long q_QProgressBar_orientation(void*self) { return (long long)(((QProgressBar*)self)->orientation()); }
/*@QProgressBar_minimumSizeHint*/ E void* q_QProgressBar_minimumSizeHint(void*self) { return new QSize(((QProgressBar*)self)->minimumSizeHint()); }
/*@QProgressBar_sizeHint*/ E void* q_QProgressBar_sizeHint(void*self) { return new QSize(((QProgressBar*)self)->sizeHint()); }
/*@QProgressBar_alignment*/ E long long q_QProgressBar_alignment(void*self) { return (long long)(((QProgressBar*)self)->alignment()); }
/*@QProgressBar_text*/ E void* q_QProgressBar_text(void*self) { return new QString(((QProgressBar*)self)->text()); }
/*@QProgressBar_value*/ E long long q_QProgressBar_value(void*self) { return (long long)(((QProgressBar*)self)->value()); }
/*@QProgressBar_maximum*/ E long long q_QProgressBar_maximum(void*self) { return (long long)(((QProgressBar*)self)->maximum()); }
/*@QProgressBar_minimum*/ E long long q_QProgressBar_minimum(void*self) { return (long long)(((QProgressBar*)self)->minimum()); }
/*@QProgressBar_new_Widget*/ E void* q_QProgressBar_new_Widget(void*a0) { return reg(new QProgressBar((QWidget*)a0)); }
/*@QProgressBar_setOrientation*/ E void q_QProgressBar_setOrientation(void*self, long long a0) { ((QProgressBar*)self)->setOrientation(static_cast<Qt::Orientation>(a0)); }
/*@QProgressBar_setValue*/ E void q_QProgressBar_setValue(void*self, long long a0) { ((QProgressBar*)self)->setValue((int)a0); }
/*@QProgressBar_setAlignment*/ E void q_QProgressBar_setAlignment(void*self, long long a0) { ((QProgressBar*)self)->setAlignment(static_cast<Qt::AlignmentFlag>(a0)); }
/*@QProgressBar_setTextVisible*/ E void q_QProgressBar_setTextVisible(void*self, int a0) { ((QProgressBar*)self)->setTextVisible((a0!=0)); }
/*@QProgressBar_setRange*/ E void q_QProgressBar_setRange(void*self, long long a0, long long a1) { ((QProgressBar*)self)->setRange((int)a0, (int)a1); }
/*@QProgressBar_on_valueChanged*/ E void q_QProgressBar_on_valueChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QProgressBar*)self), (&QProgressBar::valueChanged), ctx, mk1<int>(d,f,r)); }
/*@QRadioButton_new*/ E void* q_QRadioButton_new() { return reg(new QRadioButton()); }
/*@QRadioButton_minimumSizeHint*/ E void* q_QRadioButton_minimumSizeHint(void*self) { return new QSize(((QRadioButton*)self)->minimumSizeHint()); }
/*@QRadioButton_sizeHint*/ E void* q_QRadioButton_sizeHint(void*self) { return new QSize(((QRadioButton*)self)->sizeHint()); }
/*@QRadioButton_new_Widget*/ E void* q_QRadioButton_new_Widget(void*a0) { return reg(new QRadioButton((QWidget*)a0)); }
/*@QRadioButton_new_s*/ E void* q_QRadioButton_new_s(const char*a0, size_t n0) { return reg(new QRadioButton(QString::fromUtf8(a0,n0))); }
/*@QRadioButton_new_s_Widget*/ E void* q_QRadioButton_new_s_Widget(const char*a0, size_t n0, void*a1) { return reg(new QRadioButton(QString::fromUtf8(a0,n0), (QWidget*)a1)); }
/*@QScrollArea_new*/ E void* q_QScrollArea_new() { return reg(new L_QScrollArea()); }
/*@QScrollArea_sizeHint*/ E void* q_QScrollArea_sizeHint(void*self) { return new QSize(((QScrollArea*)self)->sizeHint()); }
/*@QScrollArea_alignment*/ E long long q_QScrollArea_alignment(void*self) { return (long long)(((QScrollArea*)self)->alignment()); }
/*@QScrollArea_takeWidget*/ E void* q_QScrollArea_takeWidget(void*self) { return reg((QObject*)(((QScrollArea*)self)->takeWidget())); }
/*@QScrollArea_widget*/ E void* q_QScrollArea_widget(void*self) { return reg((QObject*)(((QScrollArea*)self)->widget())); }
/*@QScrollArea_new_Widget*/ E void* q_QScrollArea_new_Widget(void*a0) { return reg(new L_QScrollArea((QWidget*)a0)); }
/*@QScrollArea_setAlignment*/ E void q_QScrollArea_setAlignment(void*self, long long a0) { ((QScrollArea*)self)->setAlignment(static_cast<Qt::AlignmentFlag>(a0)); }
/*@QScrollArea_setWidgetResizable*/ E void q_QScrollArea_setWidgetResizable(void*self, int a0) { ((QScrollArea*)self)->setWidgetResizable((a0!=0)); }
/*@QScrollArea_setWidget*/ E void q_QScrollArea_setWidget(void*self, void*a0) { ((QScrollArea*)self)->setWidget((QWidget*)a0); }
/*@QScrollArea_v_resizeEvent*/ E void q_QScrollArea_v_resizeEvent(void*self, void*a0) { return ((L_QScrollArea*)self)->b_resizeEvent(a0); }
/*@QScrollArea_v_resizeEvent*/ E void q_QScrollArea_v_resizeEvent_set(void*self, void*d, CR f, DR r) { ((L_QScrollArea*)self)->h.set(3, d, f, r); }
/*@QScrollArea_v_eventFilter*/ E int q_QScrollArea_v_eventFilter(void*self, void*a0, void*a1) { return ((L_QScrollArea*)self)->b_eventFilter(a0, a1); }
/*@QScrollArea_v_eventFilter*/ E void q_QScrollArea_v_eventFilter_set(void*self, void*d, CR f, DR r) { ((L_QScrollArea*)self)->h.set(0, d, f, r); }
/*@QScrollArea_v_event*/ E int q_QScrollArea_v_event(void*self, void*a0) { return ((L_QScrollArea*)self)->b_event(a0); }
/*@QScrollArea_v_event*/ E void q_QScrollArea_v_event_set(void*self, void*d, CR f, DR r) { ((L_QScrollArea*)self)->h.set(25, d, f, r); }
/*@QScrollArea_v_sizeHint*/ E void* q_QScrollArea_v_sizeHint(void*self) { return ((L_QScrollArea*)self)->b_sizeHint(); }
/*@QScrollArea_v_sizeHint*/ E void q_QScrollArea_v_sizeHint_set(void*self, void*d, CR f, DR r) { ((L_QScrollArea*)self)->h.set(12, d, f, r); }
/*@QScrollArea_v_keyPressEvent*/ E void q_QScrollArea_v_keyPressEvent(void*self, void*a0) { return ((L_QScrollArea*)self)->b_keyPressEvent(a0); }
/*@QScrollArea_v_keyPressEvent*/ E void q_QScrollArea_v_keyPressEvent_set(void*self, void*d, CR f, DR r) { ((L_QScrollArea*)self)->h.set(21, d, f, r); }
/*@QScrollArea_v_dropEvent*/ E void q_QScrollArea_v_dropEvent(void*self, void*a0) { return ((L_QScrollArea*)self)->b_dropEvent(a0); }
/*@QScrollArea_v_dropEvent*/ E void q_QScrollArea_v_dropEvent_set(void*self, void*d, CR f, DR r) { ((L_QScrollArea*)self)->h.set(17, d, f, r); }
/*@QScrollArea_v_dragLeaveEvent*/ E void q_QScrollArea_v_dragLeaveEvent(void*self, void*a0) { return ((L_QScrollArea*)self)->b_dragLeaveEvent(a0); }
/*@QScrollArea_v_dragLeaveEvent*/ E void q_QScrollArea_v_dragLeaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QScrollArea*)self)->h.set(16, d, f, r); }
/*@QScrollArea_v_dragMoveEvent*/ E void q_QScrollArea_v_dragMoveEvent(void*self, void*a0) { return ((L_QScrollArea*)self)->b_dragMoveEvent(a0); }
/*@QScrollArea_v_dragMoveEvent*/ E void q_QScrollArea_v_dragMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QScrollArea*)self)->h.set(15, d, f, r); }
/*@QScrollArea_v_dragEnterEvent*/ E void q_QScrollArea_v_dragEnterEvent(void*self, void*a0) { return ((L_QScrollArea*)self)->b_dragEnterEvent(a0); }
/*@QScrollArea_v_dragEnterEvent*/ E void q_QScrollArea_v_dragEnterEvent_set(void*self, void*d, CR f, DR r) { ((L_QScrollArea*)self)->h.set(14, d, f, r); }
/*@QScrollArea_v_contextMenuEvent*/ E void q_QScrollArea_v_contextMenuEvent(void*self, void*a0) { return ((L_QScrollArea*)self)->b_contextMenuEvent(a0); }
/*@QScrollArea_v_contextMenuEvent*/ E void q_QScrollArea_v_contextMenuEvent_set(void*self, void*d, CR f, DR r) { ((L_QScrollArea*)self)->h.set(6, d, f, r); }
/*@QScrollArea_v_wheelEvent*/ E void q_QScrollArea_v_wheelEvent(void*self, void*a0) { return ((L_QScrollArea*)self)->b_wheelEvent(a0); }
/*@QScrollArea_v_wheelEvent*/ E void q_QScrollArea_v_wheelEvent_set(void*self, void*d, CR f, DR r) { ((L_QScrollArea*)self)->h.set(11, d, f, r); }
/*@QScrollArea_v_mouseMoveEvent*/ E void q_QScrollArea_v_mouseMoveEvent(void*self, void*a0) { return ((L_QScrollArea*)self)->b_mouseMoveEvent(a0); }
/*@QScrollArea_v_mouseMoveEvent*/ E void q_QScrollArea_v_mouseMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QScrollArea*)self)->h.set(9, d, f, r); }
/*@QScrollArea_v_mouseDoubleClickEvent*/ E void q_QScrollArea_v_mouseDoubleClickEvent(void*self, void*a0) { return ((L_QScrollArea*)self)->b_mouseDoubleClickEvent(a0); }
/*@QScrollArea_v_mouseDoubleClickEvent*/ E void q_QScrollArea_v_mouseDoubleClickEvent_set(void*self, void*d, CR f, DR r) { ((L_QScrollArea*)self)->h.set(23, d, f, r); }
/*@QScrollArea_v_mouseReleaseEvent*/ E void q_QScrollArea_v_mouseReleaseEvent(void*self, void*a0) { return ((L_QScrollArea*)self)->b_mouseReleaseEvent(a0); }
/*@QScrollArea_v_mouseReleaseEvent*/ E void q_QScrollArea_v_mouseReleaseEvent_set(void*self, void*d, CR f, DR r) { ((L_QScrollArea*)self)->h.set(22, d, f, r); }
/*@QScrollArea_v_mousePressEvent*/ E void q_QScrollArea_v_mousePressEvent(void*self, void*a0) { return ((L_QScrollArea*)self)->b_mousePressEvent(a0); }
/*@QScrollArea_v_mousePressEvent*/ E void q_QScrollArea_v_mousePressEvent_set(void*self, void*d, CR f, DR r) { ((L_QScrollArea*)self)->h.set(20, d, f, r); }
/*@QScrollArea_v_paintEvent*/ E void q_QScrollArea_v_paintEvent(void*self, void*a0) { return ((L_QScrollArea*)self)->b_paintEvent(a0); }
/*@QScrollArea_v_paintEvent*/ E void q_QScrollArea_v_paintEvent_set(void*self, void*d, CR f, DR r) { ((L_QScrollArea*)self)->h.set(8, d, f, r); }
/*@QScrollArea_v_minimumSizeHint*/ E void* q_QScrollArea_v_minimumSizeHint(void*self) { return ((L_QScrollArea*)self)->b_minimumSizeHint(); }
/*@QScrollArea_v_minimumSizeHint*/ E void q_QScrollArea_v_minimumSizeHint_set(void*self, void*d, CR f, DR r) { ((L_QScrollArea*)self)->h.set(13, d, f, r); }
/*@QScrollArea_v_changeEvent*/ E void q_QScrollArea_v_changeEvent(void*self, void*a0) { return ((L_QScrollArea*)self)->b_changeEvent(a0); }
/*@QScrollArea_v_changeEvent*/ E void q_QScrollArea_v_changeEvent_set(void*self, void*d, CR f, DR r) { ((L_QScrollArea*)self)->h.set(30, d, f, r); }
/*@QScrollArea_v_hideEvent*/ E void q_QScrollArea_v_hideEvent(void*self, void*a0) { return ((L_QScrollArea*)self)->b_hideEvent(a0); }
/*@QScrollArea_v_hideEvent*/ E void q_QScrollArea_v_hideEvent_set(void*self, void*d, CR f, DR r) { ((L_QScrollArea*)self)->h.set(10, d, f, r); }
/*@QScrollArea_v_showEvent*/ E void q_QScrollArea_v_showEvent(void*self, void*a0) { return ((L_QScrollArea*)self)->b_showEvent(a0); }
/*@QScrollArea_v_showEvent*/ E void q_QScrollArea_v_showEvent_set(void*self, void*d, CR f, DR r) { ((L_QScrollArea*)self)->h.set(5, d, f, r); }
/*@QScrollArea_v_closeEvent*/ E void q_QScrollArea_v_closeEvent(void*self, void*a0) { return ((L_QScrollArea*)self)->b_closeEvent(a0); }
/*@QScrollArea_v_closeEvent*/ E void q_QScrollArea_v_closeEvent_set(void*self, void*d, CR f, DR r) { ((L_QScrollArea*)self)->h.set(4, d, f, r); }
/*@QScrollArea_v_moveEvent*/ E void q_QScrollArea_v_moveEvent(void*self, void*a0) { return ((L_QScrollArea*)self)->b_moveEvent(a0); }
/*@QScrollArea_v_moveEvent*/ E void q_QScrollArea_v_moveEvent_set(void*self, void*d, CR f, DR r) { ((L_QScrollArea*)self)->h.set(29, d, f, r); }
/*@QScrollArea_v_leaveEvent*/ E void q_QScrollArea_v_leaveEvent(void*self, void*a0) { return ((L_QScrollArea*)self)->b_leaveEvent(a0); }
/*@QScrollArea_v_leaveEvent*/ E void q_QScrollArea_v_leaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QScrollArea*)self)->h.set(19, d, f, r); }
/*@QScrollArea_v_enterEvent*/ E void q_QScrollArea_v_enterEvent(void*self, void*a0) { return ((L_QScrollArea*)self)->b_enterEvent(a0); }
/*@QScrollArea_v_enterEvent*/ E void q_QScrollArea_v_enterEvent_set(void*self, void*d, CR f, DR r) { ((L_QScrollArea*)self)->h.set(18, d, f, r); }
/*@QSizeGrip_sizeHint*/ E void* q_QSizeGrip_sizeHint(void*self) { return new QSize(((QSizeGrip*)self)->sizeHint()); }
/*@QSizeGrip_new*/ E void* q_QSizeGrip_new(void*a0) { return reg(new QSizeGrip((QWidget*)a0)); }
/*@QSizeGrip_setVisible*/ E void q_QSizeGrip_setVisible(void*self, int a0) { ((QSizeGrip*)self)->setVisible((a0!=0)); }
/*@QSizePolicy_new*/ E void* q_QSizePolicy_new() { return new QSizePolicy(); }
/*@QSizePolicy_new_SizePolicy*/ E void* q_QSizePolicy_new_SizePolicy(void*a0) { return new QSizePolicy(*(QSizePolicy*)a0); }
/*@QSizePolicy_setRetainSizeWhenHidden*/ E void q_QSizePolicy_setRetainSizeWhenHidden(void*self, int a0) { ((QSizePolicy*)self)->setRetainSizeWhenHidden((a0!=0)); }
/*@QSizePolicy_new_Policy_Policy*/ E void* q_QSizePolicy_new_Policy_Policy(long long a0, long long a1) { return new QSizePolicy(static_cast<QSizePolicy::Policy>(a0), static_cast<QSizePolicy::Policy>(a1)); }
/*@QSizePolicy_new_Policy_Policy_ControlType*/ E void* q_QSizePolicy_new_Policy_Policy_ControlType(long long a0, long long a1, long long a2) { return new QSizePolicy(static_cast<QSizePolicy::Policy>(a0), static_cast<QSizePolicy::Policy>(a1), static_cast<QSizePolicy::ControlType>(a2)); }
/*@QSizePolicy_clone*/ E void* q_QSizePolicy_clone(void*p) { return new QSizePolicy(*(QSizePolicy*)p); }
/*@QSizePolicy_drop*/ E void q_QSizePolicy_drop(void*p) { delete (QSizePolicy*)p; }
/*@QSlider_new*/ E void* q_QSlider_new() { return reg(new QSlider()); }
/*@QSlider_minimumSizeHint*/ E void* q_QSlider_minimumSizeHint(void*self) { return new QSize(((QSlider*)self)->minimumSizeHint()); }
/*@QSlider_sizeHint*/ E void* q_QSlider_sizeHint(void*self) { return new QSize(((QSlider*)self)->sizeHint()); }
/*@QSlider_new_Widget*/ E void* q_QSlider_new_Widget(void*a0) { return reg(new QSlider((QWidget*)a0)); }
/*@QSlider_new_Orientation*/ E void* q_QSlider_new_Orientation(long long a0) { return reg(new QSlider(static_cast<Qt::Orientation>(a0))); }
/*@QSlider_new_Orientation_Widget*/ E void* q_QSlider_new_Orientation_Widget(long long a0, void*a1) { return reg(new QSlider(static_cast<Qt::Orientation>(a0), (QWidget*)a1)); }
/*@QSplitter_new*/ E void* q_QSplitter_new() { return reg(new L_QSplitter()); }
/*@QSplitter_count*/ E long long q_QSplitter_count(void*self) { return (long long)(((QSplitter*)self)->count()); }
/*@QSplitter_handleWidth*/ E long long q_QSplitter_handleWidth(void*self) { return (long long)(((QSplitter*)self)->handleWidth()); }
/*@QSplitter_minimumSizeHint*/ E void* q_QSplitter_minimumSizeHint(void*self) { return new QSize(((QSplitter*)self)->minimumSizeHint()); }
/*@QSplitter_sizeHint*/ E void* q_QSplitter_sizeHint(void*self) { return new QSize(((QSplitter*)self)->sizeHint()); }
/*@QSplitter_refresh*/ E void q_QSplitter_refresh(void*self) { ((QSplitter*)self)->refresh(); }
/*@QSplitter_orientation*/ E long long q_QSplitter_orientation(void*self) { return (long long)(((QSplitter*)self)->orientation()); }
/*@QSplitter_new_Widget*/ E void* q_QSplitter_new_Widget(void*a0) { return reg(new L_QSplitter((QWidget*)a0)); }
/*@QSplitter_new_Orientation*/ E void* q_QSplitter_new_Orientation(long long a0) { return reg(new L_QSplitter(static_cast<Qt::Orientation>(a0))); }
/*@QSplitter_widget*/ E void* q_QSplitter_widget(void*self, long long a0) { return reg((QObject*)(((QSplitter*)self)->widget((int)a0))); }
/*@QSplitter_indexOf*/ E long long q_QSplitter_indexOf(void*self, void*a0) { return (long long)(((QSplitter*)self)->indexOf((QWidget*)a0)); }
/*@QSplitter_setHandleWidth*/ E void q_QSplitter_setHandleWidth(void*self, long long a0) { ((QSplitter*)self)->setHandleWidth((int)a0); }
/*@QSplitter_setChildrenCollapsible*/ E void q_QSplitter_setChildrenCollapsible(void*self, int a0) { ((QSplitter*)self)->setChildrenCollapsible((a0!=0)); }
/*@QSplitter_setOrientation*/ E void q_QSplitter_setOrientation(void*self, long long a0) { ((QSplitter*)self)->setOrientation(static_cast<Qt::Orientation>(a0)); }
/*@QSplitter_addWidget*/ E void q_QSplitter_addWidget(void*self, void*a0) { ((QSplitter*)self)->addWidget((QWidget*)a0); }
/*@QSplitter_new_Orientation_Widget*/ E void* q_QSplitter_new_Orientation_Widget(long long a0, void*a1) { return reg(new L_QSplitter(static_cast<Qt::Orientation>(a0), (QWidget*)a1)); }
/*@QSplitter_insertWidget*/ E void q_QSplitter_insertWidget(void*self, long long a0, void*a1) { ((QSplitter*)self)->insertWidget((int)a0, (QWidget*)a1); }
/*@QSplitter_v_changeEvent*/ E void q_QSplitter_v_changeEvent(void*self, void*a0) { return ((L_QSplitter*)self)->b_changeEvent(a0); }
/*@QSplitter_v_changeEvent*/ E void q_QSplitter_v_changeEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitter*)self)->h.set(30, d, f, r); }
/*@QSplitter_v_resizeEvent*/ E void q_QSplitter_v_resizeEvent(void*self, void*a0) { return ((L_QSplitter*)self)->b_resizeEvent(a0); }
/*@QSplitter_v_resizeEvent*/ E void q_QSplitter_v_resizeEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitter*)self)->h.set(3, d, f, r); }
/*@QSplitter_v_event*/ E int q_QSplitter_v_event(void*self, void*a0) { return ((L_QSplitter*)self)->b_event(a0); }
/*@QSplitter_v_event*/ E void q_QSplitter_v_event_set(void*self, void*d, CR f, DR r) { ((L_QSplitter*)self)->h.set(25, d, f, r); }
/*@QSplitter_v_createHandle*/ E void* q_QSplitter_v_createHandle(void*self) { return ((L_QSplitter*)self)->b_createHandle(); }
/*@QSplitter_v_createHandle*/ E void q_QSplitter_v_createHandle_set(void*self, void*d, CR f, DR r) { ((L_QSplitter*)self)->h.set(24, d, f, r); }
/*@QSplitter_v_minimumSizeHint*/ E void* q_QSplitter_v_minimumSizeHint(void*self) { return ((L_QSplitter*)self)->b_minimumSizeHint(); }
/*@QSplitter_v_minimumSizeHint*/ E void q_QSplitter_v_minimumSizeHint_set(void*self, void*d, CR f, DR r) { ((L_QSplitter*)self)->h.set(13, d, f, r); }
/*@QSplitter_v_sizeHint*/ E void* q_QSplitter_v_sizeHint(void*self) { return ((L_QSplitter*)self)->b_sizeHint(); }
/*@QSplitter_v_sizeHint*/ E void q_QSplitter_v_sizeHint_set(void*self, void*d, CR f, DR r) { ((L_QSplitter*)self)->h.set(12, d, f, r); }
/*@QSplitter_v_paintEvent*/ E void q_QSplitter_v_paintEvent(void*self, void*a0) { return ((L_QSplitter*)self)->b_paintEvent(a0); }
/*@QSplitter_v_paintEvent*/ E void q_QSplitter_v_paintEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitter*)self)->h.set(8, d, f, r); }
/*@QSplitter_v_hideEvent*/ E void q_QSplitter_v_hideEvent(void*self, void*a0) { return ((L_QSplitter*)self)->b_hideEvent(a0); }
/*@QSplitter_v_hideEvent*/ E void q_QSplitter_v_hideEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitter*)self)->h.set(10, d, f, r); }
/*@QSplitter_v_showEvent*/ E void q_QSplitter_v_showEvent(void*self, void*a0) { return ((L_QSplitter*)self)->b_showEvent(a0); }
/*@QSplitter_v_showEvent*/ E void q_QSplitter_v_showEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitter*)self)->h.set(5, d, f, r); }
/*@QSplitter_v_dropEvent*/ E void q_QSplitter_v_dropEvent(void*self, void*a0) { return ((L_QSplitter*)self)->b_dropEvent(a0); }
/*@QSplitter_v_dropEvent*/ E void q_QSplitter_v_dropEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitter*)self)->h.set(17, d, f, r); }
/*@QSplitter_v_dragLeaveEvent*/ E void q_QSplitter_v_dragLeaveEvent(void*self, void*a0) { return ((L_QSplitter*)self)->b_dragLeaveEvent(a0); }
/*@QSplitter_v_dragLeaveEvent*/ E void q_QSplitter_v_dragLeaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitter*)self)->h.set(16, d, f, r); }
/*@QSplitter_v_dragMoveEvent*/ E void q_QSplitter_v_dragMoveEvent(void*self, void*a0) { return ((L_QSplitter*)self)->b_dragMoveEvent(a0); }
/*@QSplitter_v_dragMoveEvent*/ E void q_QSplitter_v_dragMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitter*)self)->h.set(15, d, f, r); }
/*@QSplitter_v_dragEnterEvent*/ E void q_QSplitter_v_dragEnterEvent(void*self, void*a0) { return ((L_QSplitter*)self)->b_dragEnterEvent(a0); }
/*@QSplitter_v_dragEnterEvent*/ E void q_QSplitter_v_dragEnterEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitter*)self)->h.set(14, d, f, r); }
/*@QSplitter_v_contextMenuEvent*/ E void q_QSplitter_v_contextMenuEvent(void*self, void*a0) { return ((L_QSplitter*)self)->b_contextMenuEvent(a0); }
/*@QSplitter_v_contextMenuEvent*/ E void q_QSplitter_v_contextMenuEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitter*)self)->h.set(6, d, f, r); }
/*@QSplitter_v_closeEvent*/ E void q_QSplitter_v_closeEvent(void*self, void*a0) { return ((L_QSplitter*)self)->b_closeEvent(a0); }
/*@QSplitter_v_closeEvent*/ E void q_QSplitter_v_closeEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitter*)self)->h.set(4, d, f, r); }
/*@QSplitter_v_moveEvent*/ E void q_QSplitter_v_moveEvent(void*self, void*a0) { return ((L_QSplitter*)self)->b_moveEvent(a0); }
/*@QSplitter_v_moveEvent*/ E void q_QSplitter_v_moveEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitter*)self)->h.set(29, d, f, r); }
/*@QSplitter_v_leaveEvent*/ E void q_QSplitter_v_leaveEvent(void*self, void*a0) { return ((L_QSplitter*)self)->b_leaveEvent(a0); }
/*@QSplitter_v_leaveEvent*/ E void q_QSplitter_v_leaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitter*)self)->h.set(19, d, f, r); }
/*@QSplitter_v_enterEvent*/ E void q_QSplitter_v_enterEvent(void*self, void*a0) { return ((L_QSplitter*)self)->b_enterEvent(a0); }
/*@QSplitter_v_enterEvent*/ E void q_QSplitter_v_enterEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitter*)self)->h.set(18, d, f, r); }
/*@QSplitter_v_keyPressEvent*/ E void q_QSplitter_v_keyPressEvent(void*self, void*a0) { return ((L_QSplitter*)self)->b_keyPressEvent(a0); }
/*@QSplitter_v_keyPressEvent*/ E void q_QSplitter_v_keyPressEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitter*)self)->h.set(21, d, f, r); }
/*@QSplitter_v_wheelEvent*/ E void q_QSplitter_v_wheelEvent(void*self, void*a0) { return ((L_QSplitter*)self)->b_wheelEvent(a0); }
/*@QSplitter_v_wheelEvent*/ E void q_QSplitter_v_wheelEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitter*)self)->h.set(11, d, f, r); }
/*@QSplitter_v_mouseMoveEvent*/ E void q_QSplitter_v_mouseMoveEvent(void*self, void*a0) { return ((L_QSplitter*)self)->b_mouseMoveEvent(a0); }
/*@QSplitter_v_mouseMoveEvent*/ E void q_QSplitter_v_mouseMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitter*)self)->h.set(9, d, f, r); }
/*@QSplitter_v_mouseDoubleClickEvent*/ E void q_QSplitter_v_mouseDoubleClickEvent(void*self, void*a0) { return ((L_QSplitter*)self)->b_mouseDoubleClickEvent(a0); }
/*@QSplitter_v_mouseDoubleClickEvent*/ E void q_QSplitter_v_mouseDoubleClickEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitter*)self)->h.set(23, d, f, r); }
/*@QSplitter_v_mouseReleaseEvent*/ E void q_QSplitter_v_mouseReleaseEvent(void*self, void*a0) { return ((L_QSplitter*)self)->b_mouseReleaseEvent(a0); }
/*@QSplitter_v_mouseReleaseEvent*/ E void q_QSplitter_v_mouseReleaseEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitter*)self)->h.set(22, d, f, r); }
/*@QSplitter_v_mousePressEvent*/ E void q_QSplitter_v_mousePressEvent(void*self, void*a0) { return ((L_QSplitter*)self)->b_mousePressEvent(a0); }
/*@QSplitter_v_mousePressEvent*/ E void q_QSplitter_v_mousePressEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitter*)self)->h.set(20, d, f, r); }
/*@QSplitter_v_eventFilter*/ E int q_QSplitter_v_eventFilter(void*self, void*a0, void*a1) { return ((L_QSplitter*)self)->b_eventFilter(a0, a1); }
/*@QSplitter_v_eventFilter*/ E void q_QSplitter_v_eventFilter_set(void*self, void*d, CR f, DR r) { ((L_QSplitter*)self)->h.set(0, d, f, r); }
/*@QSplitterHandle_sizeHint*/ E void* q_QSplitterHandle_sizeHint(void*self) { return new QSize(((QSplitterHandle*)self)->sizeHint()); }
/*@QSplitterHandle_splitter*/ E void* q_QSplitterHandle_splitter(void*self) { return reg((QObject*)(((QSplitterHandle*)self)->splitter())); }
/*@QSplitterHandle_orientation*/ E long long q_QSplitterHandle_orientation(void*self) { return (long long)(((QSplitterHandle*)self)->orientation()); }
/*@QSplitterHandle_setOrientation*/ E void q_QSplitterHandle_setOrientation(void*self, long long a0) { ((QSplitterHandle*)self)->setOrientation(static_cast<Qt::Orientation>(a0)); }
/*@QSplitterHandle_new*/ E void* q_QSplitterHandle_new(long long a0, void*a1) { return reg(new L_QSplitterHandle(static_cast<Qt::Orientation>(a0), (QSplitter*)a1)); }
/*@QSplitterHandle_v_resizeEvent*/ E void q_QSplitterHandle_v_resizeEvent(void*self, void*a0) { return ((L_QSplitterHandle*)self)->b_resizeEvent(a0); }
/*@QSplitterHandle_v_resizeEvent*/ E void q_QSplitterHandle_v_resizeEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitterHandle*)self)->h.set(3, d, f, r); }
/*@QSplitterHandle_v_event*/ E int q_QSplitterHandle_v_event(void*self, void*a0) { return ((L_QSplitterHandle*)self)->b_event(a0); }
/*@QSplitterHandle_v_event*/ E void q_QSplitterHandle_v_event_set(void*self, void*d, CR f, DR r) { ((L_QSplitterHandle*)self)->h.set(25, d, f, r); }
/*@QSplitterHandle_v_mouseReleaseEvent*/ E void q_QSplitterHandle_v_mouseReleaseEvent(void*self, void*a0) { return ((L_QSplitterHandle*)self)->b_mouseReleaseEvent(a0); }
/*@QSplitterHandle_v_mouseReleaseEvent*/ E void q_QSplitterHandle_v_mouseReleaseEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitterHandle*)self)->h.set(22, d, f, r); }
/*@QSplitterHandle_v_mousePressEvent*/ E void q_QSplitterHandle_v_mousePressEvent(void*self, void*a0) { return ((L_QSplitterHandle*)self)->b_mousePressEvent(a0); }
/*@QSplitterHandle_v_mousePressEvent*/ E void q_QSplitterHandle_v_mousePressEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitterHandle*)self)->h.set(20, d, f, r); }
/*@QSplitterHandle_v_mouseMoveEvent*/ E void q_QSplitterHandle_v_mouseMoveEvent(void*self, void*a0) { return ((L_QSplitterHandle*)self)->b_mouseMoveEvent(a0); }
/*@QSplitterHandle_v_mouseMoveEvent*/ E void q_QSplitterHandle_v_mouseMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitterHandle*)self)->h.set(9, d, f, r); }
/*@QSplitterHandle_v_paintEvent*/ E void q_QSplitterHandle_v_paintEvent(void*self, void*a0) { return ((L_QSplitterHandle*)self)->b_paintEvent(a0); }
/*@QSplitterHandle_v_paintEvent*/ E void q_QSplitterHandle_v_paintEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitterHandle*)self)->h.set(8, d, f, r); }
/*@QSplitterHandle_v_sizeHint*/ E void* q_QSplitterHandle_v_sizeHint(void*self) { return ((L_QSplitterHandle*)self)->b_sizeHint(); }
/*@QSplitterHandle_v_sizeHint*/ E void q_QSplitterHandle_v_sizeHint_set(void*self, void*d, CR f, DR r) { ((L_QSplitterHandle*)self)->h.set(12, d, f, r); }
/*@QSplitterHandle_v_changeEvent*/ E void q_QSplitterHandle_v_changeEvent(void*self, void*a0) { return ((L_QSplitterHandle*)self)->b_changeEvent(a0); }
/*@QSplitterHandle_v_changeEvent*/ E void q_QSplitterHandle_v_changeEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitterHandle*)self)->h.set(30, d, f, r); }
/*@QSplitterHandle_v_hideEvent*/ E void q_QSplitterHandle_v_hideEvent(void*self, void*a0) { return ((L_QSplitterHandle*)self)->b_hideEvent(a0); }
/*@QSplitterHandle_v_hideEvent*/ E void q_QSplitterHandle_v_hideEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitterHandle*)self)->h.set(10, d, f, r); }
/*@QSplitterHandle_v_showEvent*/ E void q_QSplitterHandle_v_showEvent(void*self, void*a0) { return ((L_QSplitterHandle*)self)->b_showEvent(a0); }
/*@QSplitterHandle_v_showEvent*/ E void q_QSplitterHandle_v_showEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitterHandle*)self)->h.set(5, d, f, r); }
/*@QSplitterHandle_v_dropEvent*/ E void q_QSplitterHandle_v_dropEvent(void*self, void*a0) { return ((L_QSplitterHandle*)self)->b_dropEvent(a0); }
/*@QSplitterHandle_v_dropEvent*/ E void q_QSplitterHandle_v_dropEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitterHandle*)self)->h.set(17, d, f, r); }
/*@QSplitterHandle_v_dragLeaveEvent*/ E void q_QSplitterHandle_v_dragLeaveEvent(void*self, void*a0) { return ((L_QSplitterHandle*)self)->b_dragLeaveEvent(a0); }
/*@QSplitterHandle_v_dragLeaveEvent*/ E void q_QSplitterHandle_v_dragLeaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitterHandle*)self)->h.set(16, d, f, r); }
/*@QSplitterHandle_v_dragMoveEvent*/ E void q_QSplitterHandle_v_dragMoveEvent(void*self, void*a0) { return ((L_QSplitterHandle*)self)->b_dragMoveEvent(a0); }
/*@QSplitterHandle_v_dragMoveEvent*/ E void q_QSplitterHandle_v_dragMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitterHandle*)self)->h.set(15, d, f, r); }
/*@QSplitterHandle_v_dragEnterEvent*/ E void q_QSplitterHandle_v_dragEnterEvent(void*self, void*a0) { return ((L_QSplitterHandle*)self)->b_dragEnterEvent(a0); }
/*@QSplitterHandle_v_dragEnterEvent*/ E void q_QSplitterHandle_v_dragEnterEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitterHandle*)self)->h.set(14, d, f, r); }
/*@QSplitterHandle_v_contextMenuEvent*/ E void q_QSplitterHandle_v_contextMenuEvent(void*self, void*a0) { return ((L_QSplitterHandle*)self)->b_contextMenuEvent(a0); }
/*@QSplitterHandle_v_contextMenuEvent*/ E void q_QSplitterHandle_v_contextMenuEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitterHandle*)self)->h.set(6, d, f, r); }
/*@QSplitterHandle_v_closeEvent*/ E void q_QSplitterHandle_v_closeEvent(void*self, void*a0) { return ((L_QSplitterHandle*)self)->b_closeEvent(a0); }
/*@QSplitterHandle_v_closeEvent*/ E void q_QSplitterHandle_v_closeEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitterHandle*)self)->h.set(4, d, f, r); }
/*@QSplitterHandle_v_moveEvent*/ E void q_QSplitterHandle_v_moveEvent(void*self, void*a0) { return ((L_QSplitterHandle*)self)->b_moveEvent(a0); }
/*@QSplitterHandle_v_moveEvent*/ E void q_QSplitterHandle_v_moveEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitterHandle*)self)->h.set(29, d, f, r); }
/*@QSplitterHandle_v_leaveEvent*/ E void q_QSplitterHandle_v_leaveEvent(void*self, void*a0) { return ((L_QSplitterHandle*)self)->b_leaveEvent(a0); }
/*@QSplitterHandle_v_leaveEvent*/ E void q_QSplitterHandle_v_leaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitterHandle*)self)->h.set(19, d, f, r); }
/*@QSplitterHandle_v_enterEvent*/ E void q_QSplitterHandle_v_enterEvent(void*self, void*a0) { return ((L_QSplitterHandle*)self)->b_enterEvent(a0); }
/*@QSplitterHandle_v_enterEvent*/ E void q_QSplitterHandle_v_enterEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitterHandle*)self)->h.set(18, d, f, r); }
/*@QSplitterHandle_v_keyPressEvent*/ E void q_QSplitterHandle_v_keyPressEvent(void*self, void*a0) { return ((L_QSplitterHandle*)self)->b_keyPressEvent(a0); }
/*@QSplitterHandle_v_keyPressEvent*/ E void q_QSplitterHandle_v_keyPressEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitterHandle*)self)->h.set(21, d, f, r); }
/*@QSplitterHandle_v_wheelEvent*/ E void q_QSplitterHandle_v_wheelEvent(void*self, void*a0) { return ((L_QSplitterHandle*)self)->b_wheelEvent(a0); }
/*@QSplitterHandle_v_wheelEvent*/ E void q_QSplitterHandle_v_wheelEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitterHandle*)self)->h.set(11, d, f, r); }
/*@QSplitterHandle_v_mouseDoubleClickEvent*/ E void q_QSplitterHandle_v_mouseDoubleClickEvent(void*self, void*a0) { return ((L_QSplitterHandle*)self)->b_mouseDoubleClickEvent(a0); }
/*@QSplitterHandle_v_mouseDoubleClickEvent*/ E void q_QSplitterHandle_v_mouseDoubleClickEvent_set(void*self, void*d, CR f, DR r) { ((L_QSplitterHandle*)self)->h.set(23, d, f, r); }
/*@QSplitterHandle_v_minimumSizeHint*/ E void* q_QSplitterHandle_v_minimumSizeHint(void*self) { return ((L_QSplitterHandle*)self)->b_minimumSizeHint(); }
/*@QSplitterHandle_v_minimumSizeHint*/ E void q_QSplitterHandle_v_minimumSizeHint_set(void*self, void*d, CR f, DR r) { ((L_QSplitterHandle*)self)->h.set(13, d, f, r); }
/*@QSplitterHandle_v_eventFilter*/ E int q_QSplitterHandle_v_eventFilter(void*self, void*a0, void*a1) { return ((L_QSplitterHandle*)self)->b_eventFilter(a0, a1); }
/*@QSplitterHandle_v_eventFilter*/ E void q_QSplitterHandle_v_eventFilter_set(void*self, void*d, CR f, DR r) { ((L_QSplitterHandle*)self)->h.set(0, d, f, r); }
/*@QStackedWidget_new*/ E void* q_QStackedWidget_new() { return reg(new L_QStackedWidget()); }
/*@QStackedWidget_count*/ E long long q_QStackedWidget_count(void*self) { return (long long)(((QStackedWidget*)self)->count()); }
/*@QStackedWidget_currentIndex*/ E long long q_QStackedWidget_currentIndex(void*self) { return (long long)(((QStackedWidget*)self)->currentIndex()); }
/*@QStackedWidget_currentWidget*/ E void* q_QStackedWidget_currentWidget(void*self) { return reg((QObject*)(((QStackedWidget*)self)->currentWidget())); }
/*@QStackedWidget_new_Widget*/ E void* q_QStackedWidget_new_Widget(void*a0) { return reg(new L_QStackedWidget((QWidget*)a0)); }
/*@QStackedWidget_setCurrentWidget*/ E void q_QStackedWidget_setCurrentWidget(void*self, void*a0) { ((QStackedWidget*)self)->setCurrentWidget((QWidget*)a0); }
/*@QStackedWidget_setCurrentIndex*/ E void q_QStackedWidget_setCurrentIndex(void*self, long long a0) { ((QStackedWidget*)self)->setCurrentIndex((int)a0); }
/*@QStackedWidget_widget*/ E void* q_QStackedWidget_widget(void*self, long long a0) { return reg((QObject*)(((QStackedWidget*)self)->widget((int)a0))); }
/*@QStackedWidget_indexOf*/ E long long q_QStackedWidget_indexOf(void*self, void*a0) { return (long long)(((QStackedWidget*)self)->indexOf((QWidget*)a0)); }
/*@QStackedWidget_removeWidget*/ E void q_QStackedWidget_removeWidget(void*self, void*a0) { ((QStackedWidget*)self)->removeWidget((QWidget*)a0); }
/*@QStackedWidget_addWidget*/ E long long q_QStackedWidget_addWidget(void*self, void*a0) { return (long long)(((QStackedWidget*)self)->addWidget((QWidget*)a0)); }
/*@QStackedWidget_insertWidget*/ E long long q_QStackedWidget_insertWidget(void*self, long long a0, void*a1) { return (long long)(((QStackedWidget*)self)->insertWidget((int)a0, (QWidget*)a1)); }
/*@QStackedWidget_on_currentChanged*/ E void q_QStackedWidget_on_currentChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QStackedWidget*)self), (&QStackedWidget::currentChanged), ctx, mk1<int>(d,f,r)); }
/*@QStackedWidget_v_event*/ E int q_QStackedWidget_v_event(void*self, void*a0) { return ((L_QStackedWidget*)self)->b_event(a0); }
/*@QStackedWidget_v_event*/ E void q_QStackedWidget_v_event_set(void*self, void*d, CR f, DR r) { ((L_QStackedWidget*)self)->h.set(25, d, f, r); }
/*@QStackedWidget_v_changeEvent*/ E void q_QStackedWidget_v_changeEvent(void*self, void*a0) { return ((L_QStackedWidget*)self)->b_changeEvent(a0); }
/*@QStackedWidget_v_changeEvent*/ E void q_QStackedWidget_v_changeEvent_set(void*self, void*d, CR f, DR r) { ((L_QStackedWidget*)self)->h.set(30, d, f, r); }
/*@QStackedWidget_v_paintEvent*/ E void q_QStackedWidget_v_paintEvent(void*self, void*a0) { return ((L_QStackedWidget*)self)->b_paintEvent(a0); }
/*@QStackedWidget_v_paintEvent*/ E void q_QStackedWidget_v_paintEvent_set(void*self, void*d, CR f, DR r) { ((L_QStackedWidget*)self)->h.set(8, d, f, r); }
/*@QStackedWidget_v_sizeHint*/ E void* q_QStackedWidget_v_sizeHint(void*self) { return ((L_QStackedWidget*)self)->b_sizeHint(); }
/*@QStackedWidget_v_sizeHint*/ E void q_QStackedWidget_v_sizeHint_set(void*self, void*d, CR f, DR r) { ((L_QStackedWidget*)self)->h.set(12, d, f, r); }
/*@QStackedWidget_v_hideEvent*/ E void q_QStackedWidget_v_hideEvent(void*self, void*a0) { return ((L_QStackedWidget*)self)->b_hideEvent(a0); }
/*@QStackedWidget_v_hideEvent*/ E void q_QStackedWidget_v_hideEvent_set(void*self, void*d, CR f, DR r) { ((L_QStackedWidget*)self)->h.set(10, d, f, r); }
/*@QStackedWidget_v_showEvent*/ E void q_QStackedWidget_v_showEvent(void*self, void*a0) { return ((L_QStackedWidget*)self)->b_showEvent(a0); }
/*@QStackedWidget_v_showEvent*/ E void q_QStackedWidget_v_showEvent_set(void*self, void*d, CR f, DR r) { ((L_QStackedWidget*)self)->h.set(5, d, f, r); }
/*@QStackedWidget_v_dropEvent*/ E void q_QStackedWidget_v_dropEvent(void*self, void*a0) { return ((L_QStackedWidget*)self)->b_dropEvent(a0); }
/*@QStackedWidget_v_dropEvent*/ E void q_QStackedWidget_v_dropEvent_set(void*self, void*d, CR f, DR r) { ((L_QStackedWidget*)self)->h.set(17, d, f, r); }
/*@QStackedWidget_v_dragLeaveEvent*/ E void q_QStackedWidget_v_dragLeaveEvent(void*self, void*a0) { return ((L_QStackedWidget*)self)->b_dragLeaveEvent(a0); }
/*@QStackedWidget_v_dragLeaveEvent*/ E void q_QStackedWidget_v_dragLeaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QStackedWidget*)self)->h.set(16, d, f, r); }
/*@QStackedWidget_v_dragMoveEvent*/ E void q_QStackedWidget_v_dragMoveEvent(void*self, void*a0) { return ((L_QStackedWidget*)self)->b_dragMoveEvent(a0); }
/*@QStackedWidget_v_dragMoveEvent*/ E void q_QStackedWidget_v_dragMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QStackedWidget*)self)->h.set(15, d, f, r); }
/*@QStackedWidget_v_dragEnterEvent*/ E void q_QStackedWidget_v_dragEnterEvent(void*self, void*a0) { return ((L_QStackedWidget*)self)->b_dragEnterEvent(a0); }
/*@QStackedWidget_v_dragEnterEvent*/ E void q_QStackedWidget_v_dragEnterEvent_set(void*self, void*d, CR f, DR r) { ((L_QStackedWidget*)self)->h.set(14, d, f, r); }
/*@QStackedWidget_v_contextMenuEvent*/ E void q_QStackedWidget_v_contextMenuEvent(void*self, void*a0) { return ((L_QStackedWidget*)self)->b_contextMenuEvent(a0); }
/*@QStackedWidget_v_contextMenuEvent*/ E void q_QStackedWidget_v_contextMenuEvent_set(void*self, void*d, CR f, DR r) { ((L_QStackedWidget*)self)->h.set(6, d, f, r); }
/*@QStackedWidget_v_closeEvent*/ E void q_QStackedWidget_v_closeEvent(void*self, void*a0) { return ((L_QStackedWidget*)self)->b_closeEvent(a0); }
/*@QStackedWidget_v_closeEvent*/ E void q_QStackedWidget_v_closeEvent_set(void*self, void*d, CR f, DR r) { ((L_QStackedWidget*)self)->h.set(4, d, f, r); }
/*@QStackedWidget_v_resizeEvent*/ E void q_QStackedWidget_v_resizeEvent(void*self, void*a0) { return ((L_QStackedWidget*)self)->b_resizeEvent(a0); }
/*@QStackedWidget_v_resizeEvent*/ E void q_QStackedWidget_v_resizeEvent_set(void*self, void*d, CR f, DR r) { ((L_QStackedWidget*)self)->h.set(3, d, f, r); }
/*@QStackedWidget_v_moveEvent*/ E void q_QStackedWidget_v_moveEvent(void*self, void*a0) { return ((L_QStackedWidget*)self)->b_moveEvent(a0); }
/*@QStackedWidget_v_moveEvent*/ E void q_QStackedWidget_v_moveEvent_set(void*self, void*d, CR f, DR r) { ((L_QStackedWidget*)self)->h.set(29, d, f, r); }
/*@QStackedWidget_v_leaveEvent*/ E void q_QStackedWidget_v_leaveEvent(void*self, void*a0) { return ((L_QStackedWidget*)self)->b_leaveEvent(a0); }
/*@QStackedWidget_v_leaveEvent*/ E void q_QStackedWidget_v_leaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QStackedWidget*)self)->h.set(19, d, f, r); }
/*@QStackedWidget_v_enterEvent*/ E void q_QStackedWidget_v_enterEvent(void*self, void*a0) { return ((L_QStackedWidget*)self)->b_enterEvent(a0); }
/*@QStackedWidget_v_enterEvent*/ E void q_QStackedWidget_v_enterEvent_set(void*self, void*d, CR f, DR r) { ((L_QStackedWidget*)self)->h.set(18, d, f, r); }
/*@QStackedWidget_v_keyPressEvent*/ E void q_QStackedWidget_v_keyPressEvent(void*self, void*a0) { return ((L_QStackedWidget*)self)->b_keyPressEvent(a0); }
/*@QStackedWidget_v_keyPressEvent*/ E void q_QStackedWidget_v_keyPressEvent_set(void*self, void*d, CR f, DR r) { ((L_QStackedWidget*)self)->h.set(21, d, f, r); }
/*@QStackedWidget_v_wheelEvent*/ E void q_QStackedWidget_v_wheelEvent(void*self, void*a0) { return ((L_QStackedWidget*)self)->b_wheelEvent(a0); }
/*@QStackedWidget_v_wheelEvent*/ E void q_QStackedWidget_v_wheelEvent_set(void*self, void*d, CR f, DR r) { ((L_QStackedWidget*)self)->h.set(11, d, f, r); }
/*@QStackedWidget_v_mouseMoveEvent*/ E void q_QStackedWidget_v_mouseMoveEvent(void*self, void*a0) { return ((L_QStackedWidget*)self)->b_mouseMoveEvent(a0); }
/*@QStackedWidget_v_mouseMoveEvent*/ E void q_QStackedWidget_v_mouseMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QStackedWidget*)self)->h.set(9, d, f, r); }
/*@QStackedWidget_v_mouseDoubleClickEvent*/ E void q_QStackedWidget_v_mouseDoubleClickEvent(void*self, void*a0) { return ((L_QStackedWidget*)self)->b_mouseDoubleClickEvent(a0); }
/*@QStackedWidget_v_mouseDoubleClickEvent*/ E void q_QStackedWidget_v_mouseDoubleClickEvent_set(void*self, void*d, CR f, DR r) { ((L_QStackedWidget*)self)->h.set(23, d, f, r); }
/*@QStackedWidget_v_mouseReleaseEvent*/ E void q_QStackedWidget_v_mouseReleaseEvent(void*self, void*a0) { return ((L_QStackedWidget*)self)->b_mouseReleaseEvent(a0); }
/*@QStackedWidget_v_mouseReleaseEvent*/ E void q_QStackedWidget_v_mouseReleaseEvent_set(void*self, void*d, CR f, DR r) { ((L_QStackedWidget*)self)->h.set(22, d, f, r); }
/*@QStackedWidget_v_mousePressEvent*/ E void q_QStackedWidget_v_mousePressEvent(void*self, void*a0) { return ((L_QStackedWidget*)self)->b_mousePressEvent(a0); }
/*@QStackedWidget_v_mousePressEvent*/ E void q_QStackedWidget_v_mousePressEvent_set(void*self, void*d, CR f, DR r) { ((L_QStackedWidget*)self)->h.set(20, d, f, r); }
/*@QStackedWidget_v_minimumSizeHint*/ E void* q_QStackedWidget_v_minimumSizeHint(void*self) { return ((L_QStackedWidget*)self)->b_minimumSizeHint(); }
/*@QStackedWidget_v_minimumSizeHint*/ E void q_QStackedWidget_v_minimumSizeHint_set(void*self, void*d, CR f, DR r) { ((L_QStackedWidget*)self)->h.set(13, d, f, r); }
/*@QStackedWidget_v_eventFilter*/ E int q_QStackedWidget_v_eventFilter(void*self, void*a0, void*a1) { return ((L_QStackedWidget*)self)->b_eventFilter(a0, a1); }
/*@QStackedWidget_v_eventFilter*/ E void q_QStackedWidget_v_eventFilter_set(void*self, void*d, CR f, DR r) { ((L_QStackedWidget*)self)->h.set(0, d, f, r); }
/*@QStyledItemDelegate_new*/ E void* q_QStyledItemDelegate_new() { return reg(new L_QStyledItemDelegate()); }
/*@QStyledItemDelegate_new_Object*/ E void* q_QStyledItemDelegate_new_Object(void*a0) { return reg(new L_QStyledItemDelegate((QObject*)a0)); }
/*@QStyledItemDelegate_sizeHint*/ E void* q_QStyledItemDelegate_sizeHint(void*self, void*a0, void*a1) { return new QSize(((QStyledItemDelegate*)self)->sizeHint(*(QStyleOptionViewItem*)a0, *(QModelIndex*)a1)); }
/*@QStyledItemDelegate_v_eventFilter*/ E int q_QStyledItemDelegate_v_eventFilter(void*self, void*a0, void*a1) { return ((L_QStyledItemDelegate*)self)->b_eventFilter(a0, a1); }
/*@QStyledItemDelegate_v_eventFilter*/ E void q_QStyledItemDelegate_v_eventFilter_set(void*self, void*d, CR f, DR r) { ((L_QStyledItemDelegate*)self)->h.set(0, d, f, r); }
/*@QStyledItemDelegate_v_initStyleOption*/ E void q_QStyledItemDelegate_v_initStyleOption(void*self, void*a0, void*a1) { return ((L_QStyledItemDelegate*)self)->b_initStyleOption(a0, a1); }
/*@QStyledItemDelegate_v_initStyleOption*/ E void q_QStyledItemDelegate_v_initStyleOption_set(void*self, void*d, CR f, DR r) { ((L_QStyledItemDelegate*)self)->h.set(28, d, f, r); }
/*@QStyledItemDelegate_v_sizeHint*/ E void* q_QStyledItemDelegate_v_sizeHint(void*self, void*a0, void*a1) { return ((L_QStyledItemDelegate*)self)->b_sizeHint(a0, a1); }
/*@QStyledItemDelegate_v_sizeHint*/ E void q_QStyledItemDelegate_v_sizeHint_set(void*self, void*d, CR f, DR r) { ((L_QStyledItemDelegate*)self)->h.set(12, d, f, r); }
/*@QStyledItemDelegate_v_paint*/ E void q_QStyledItemDelegate_v_paint(void*self, void*a0, void*a1, void*a2) { return ((L_QStyledItemDelegate*)self)->b_paint(a0, a1, a2); }
/*@QStyledItemDelegate_v_paint*/ E void q_QStyledItemDelegate_v_paint_set(void*self, void*d, CR f, DR r) { ((L_QStyledItemDelegate*)self)->h.set(31, d, f, r); }
/*@QStyledItemDelegate_v_event*/ E int q_QStyledItemDelegate_v_event(void*self, void*a0) { return ((L_QStyledItemDelegate*)self)->b_event(a0); }
/*@QStyledItemDelegate_v_event*/ E void q_QStyledItemDelegate_v_event_set(void*self, void*d, CR f, DR r) { ((L_QStyledItemDelegate*)self)->h.set(25, d, f, r); }
/*@QStyleOption_new*/ E void* q_QStyleOption_new() { return new QStyleOption(); }
/*@QStyleOption_new_i*/ E void* q_QStyleOption_new_i(long long a0) { return new QStyleOption((int)a0); }
/*@QStyleOption_new_StyleOption*/ E void* q_QStyleOption_new_StyleOption(void*a0) { return new QStyleOption(*(QStyleOption*)a0); }
/*@QStyleOption_new_i_i*/ E void* q_QStyleOption_new_i_i(long long a0, long long a1) { return new QStyleOption((int)a0, (int)a1); }
/*@QStyleOption_delete*/ E void q_QStyleOption_delete(void*p) { delete (QStyleOption*)p; }
/*@QStyleOptionViewItem_new*/ E void* q_QStyleOptionViewItem_new() { return new QStyleOptionViewItem(); }
/*@QStyleOptionViewItem_new_StyleOptionViewItem*/ E void* q_QStyleOptionViewItem_new_StyleOptionViewItem(void*a0) { return new QStyleOptionViewItem(*(QStyleOptionViewItem*)a0); }
/*@QStyleOptionViewItem_delete*/ E void q_QStyleOptionViewItem_delete(void*p) { delete (QStyleOptionViewItem*)p; }
/*@QSystemTrayIcon_new*/ E void* q_QSystemTrayIcon_new() { return reg(new QSystemTrayIcon()); }
/*@QSystemTrayIcon_show*/ E void q_QSystemTrayIcon_show(void*self) { ((QSystemTrayIcon*)self)->show(); }
/*@QSystemTrayIcon_hide*/ E void q_QSystemTrayIcon_hide(void*self) { ((QSystemTrayIcon*)self)->hide(); }
/*@QSystemTrayIcon_isVisible*/ E int q_QSystemTrayIcon_isVisible(void*self) { return ((QSystemTrayIcon*)self)->isVisible()?1:0; }
/*@QSystemTrayIcon_icon*/ E void* q_QSystemTrayIcon_icon(void*self) { return new QIcon(((QSystemTrayIcon*)self)->icon()); }
/*@QSystemTrayIcon_geometry*/ E void* q_QSystemTrayIcon_geometry(void*self) { return new QRect(((QSystemTrayIcon*)self)->geometry()); }
/*@QSystemTrayIcon_new_Object*/ E void* q_QSystemTrayIcon_new_Object(void*a0) { return reg(new QSystemTrayIcon((QObject*)a0)); }
/*@QSystemTrayIcon_new_Icon*/ E void* q_QSystemTrayIcon_new_Icon(void*a0) { return reg(new QSystemTrayIcon(*(QIcon*)a0)); }
/*@QSystemTrayIcon_setVisible*/ E void q_QSystemTrayIcon_setVisible(void*self, int a0) { ((QSystemTrayIcon*)self)->setVisible((a0!=0)); }
/*@QSystemTrayIcon_setToolTip*/ E void q_QSystemTrayIcon_setToolTip(void*self, const char*a0, size_t n0) { ((QSystemTrayIcon*)self)->setToolTip(QString::fromUtf8(a0,n0)); }
/*@QSystemTrayIcon_setIcon*/ E void q_QSystemTrayIcon_setIcon(void*self, void*a0) { ((QSystemTrayIcon*)self)->setIcon(*(QIcon*)a0); }
/*@QSystemTrayIcon_new_Icon_Object*/ E void* q_QSystemTrayIcon_new_Icon_Object(void*a0, void*a1) { return reg(new QSystemTrayIcon(*(QIcon*)a0, (QObject*)a1)); }
/*@QSystemTrayIcon_showMessage*/ E void q_QSystemTrayIcon_showMessage(void*self, const char*a0, size_t n0, const char*a1, size_t n1) { ((QSystemTrayIcon*)self)->showMessage(QString::fromUtf8(a0,n0), QString::fromUtf8(a1,n1)); }
/*@QSystemTrayIcon_showMessage_s_s_MessageIcon*/ E void q_QSystemTrayIcon_showMessage_s_s_MessageIcon(void*self, const char*a0, size_t n0, const char*a1, size_t n1, long long a2) { ((QSystemTrayIcon*)self)->showMessage(QString::fromUtf8(a0,n0), QString::fromUtf8(a1,n1), static_cast<QSystemTrayIcon::MessageIcon>(a2)); }
/*@QSystemTrayIcon_showMessage_s_s_Icon*/ E void q_QSystemTrayIcon_showMessage_s_s_Icon(void*self, const char*a0, size_t n0, const char*a1, size_t n1, void*a2) { ((QSystemTrayIcon*)self)->showMessage(QString::fromUtf8(a0,n0), QString::fromUtf8(a1,n1), *(QIcon*)a2); }
/*@QSystemTrayIcon_showMessage_s_s_MessageIcon_i*/ E void q_QSystemTrayIcon_showMessage_s_s_MessageIcon_i(void*self, const char*a0, size_t n0, const char*a1, size_t n1, long long a2, long long a3) { ((QSystemTrayIcon*)self)->showMessage(QString::fromUtf8(a0,n0), QString::fromUtf8(a1,n1), static_cast<QSystemTrayIcon::MessageIcon>(a2), (int)a3); }
/*@QSystemTrayIcon_showMessage_s_s_Icon_i*/ E void q_QSystemTrayIcon_showMessage_s_s_Icon_i(void*self, const char*a0, size_t n0, const char*a1, size_t n1, void*a2, long long a3) { ((QSystemTrayIcon*)self)->showMessage(QString::fromUtf8(a0,n0), QString::fromUtf8(a1,n1), *(QIcon*)a2, (int)a3); }
/*@QSystemTrayIcon_on_messageClicked*/ E void q_QSystemTrayIcon_on_messageClicked(void*self, void*ctx, void*d, CB f, DR r) { sig(((QSystemTrayIcon*)self), (&QSystemTrayIcon::messageClicked), ctx, mk0(d,f,r)); }
/*@QSystemTrayIcon_on_activated*/ E void q_QSystemTrayIcon_on_activated(void*self, void*ctx, void*d, CB f, DR r) { sig(((QSystemTrayIcon*)self), (&QSystemTrayIcon::activated), ctx, mk1<QSystemTrayIcon::ActivationReason>(d,f,r)); }
/*@QTabBar_new*/ E void* q_QTabBar_new() { return reg(new L_QTabBar()); }
/*@QTabBar_minimumSizeHint*/ E void* q_QTabBar_minimumSizeHint(void*self) { return new QSize(((QTabBar*)self)->minimumSizeHint()); }
/*@QTabBar_sizeHint*/ E void* q_QTabBar_sizeHint(void*self) { return new QSize(((QTabBar*)self)->sizeHint()); }
/*@QTabBar_count*/ E long long q_QTabBar_count(void*self) { return (long long)(((QTabBar*)self)->count()); }
/*@QTabBar_currentIndex*/ E long long q_QTabBar_currentIndex(void*self) { return (long long)(((QTabBar*)self)->currentIndex()); }
/*@QTabBar_new_Widget*/ E void* q_QTabBar_new_Widget(void*a0) { return reg(new L_QTabBar((QWidget*)a0)); }
/*@QTabBar_isTabVisible*/ E int q_QTabBar_isTabVisible(void*self, long long a0) { return ((QTabBar*)self)->isTabVisible((int)a0)?1:0; }
/*@QTabBar_setMovable*/ E void q_QTabBar_setMovable(void*self, int a0) { ((QTabBar*)self)->setMovable((a0!=0)); }
/*@QTabBar_setExpanding*/ E void q_QTabBar_setExpanding(void*self, int a0) { ((QTabBar*)self)->setExpanding((a0!=0)); }
/*@QTabBar_setCurrentIndex*/ E void q_QTabBar_setCurrentIndex(void*self, long long a0) { ((QTabBar*)self)->setCurrentIndex((int)a0); }
/*@QTabBar_setElideMode*/ E void q_QTabBar_setElideMode(void*self, long long a0) { ((QTabBar*)self)->setElideMode(static_cast<Qt::TextElideMode>(a0)); }
/*@QTabBar_setIconSize*/ E void q_QTabBar_setIconSize(void*self, void*a0) { ((QTabBar*)self)->setIconSize(*(QSize*)a0); }
/*@QTabBar_setDrawBase*/ E void q_QTabBar_setDrawBase(void*self, int a0) { ((QTabBar*)self)->setDrawBase((a0!=0)); }
/*@QTabBar_tabRect*/ E void* q_QTabBar_tabRect(void*self, long long a0) { return new QRect(((QTabBar*)self)->tabRect((int)a0)); }
/*@QTabBar_tabAt*/ E long long q_QTabBar_tabAt(void*self, void*a0) { return (long long)(((QTabBar*)self)->tabAt(*(QPoint*)a0)); }
/*@QTabBar_tabToolTip*/ E void* q_QTabBar_tabToolTip(void*self, long long a0) { return new QString(((QTabBar*)self)->tabToolTip((int)a0)); }
/*@QTabBar_tabText*/ E void* q_QTabBar_tabText(void*self, long long a0) { return new QString(((QTabBar*)self)->tabText((int)a0)); }
/*@QTabBar_removeTab*/ E void q_QTabBar_removeTab(void*self, long long a0) { ((QTabBar*)self)->removeTab((int)a0); }
/*@QTabBar_addTab*/ E long long q_QTabBar_addTab(void*self, const char*a0, size_t n0) { return (long long)(((QTabBar*)self)->addTab(QString::fromUtf8(a0,n0))); }
/*@QTabBar_setTabVisible*/ E void q_QTabBar_setTabVisible(void*self, long long a0, int a1) { ((QTabBar*)self)->setTabVisible((int)a0, (a1!=0)); }
/*@QTabBar_tabButton*/ E void* q_QTabBar_tabButton(void*self, long long a0, long long a1) { return reg((QObject*)(((QTabBar*)self)->tabButton((int)a0, static_cast<QTabBar::ButtonPosition>(a1)))); }
/*@QTabBar_moveTab*/ E void q_QTabBar_moveTab(void*self, long long a0, long long a1) { ((QTabBar*)self)->moveTab((int)a0, (int)a1); }
/*@QTabBar_setTabToolTip*/ E void q_QTabBar_setTabToolTip(void*self, long long a0, const char*a1, size_t n1) { ((QTabBar*)self)->setTabToolTip((int)a0, QString::fromUtf8(a1,n1)); }
/*@QTabBar_setTabIcon*/ E void q_QTabBar_setTabIcon(void*self, long long a0, void*a1) { ((QTabBar*)self)->setTabIcon((int)a0, *(QIcon*)a1); }
/*@QTabBar_setTabText*/ E void q_QTabBar_setTabText(void*self, long long a0, const char*a1, size_t n1) { ((QTabBar*)self)->setTabText((int)a0, QString::fromUtf8(a1,n1)); }
/*@QTabBar_addTab_Icon_s*/ E long long q_QTabBar_addTab_Icon_s(void*self, void*a0, const char*a1, size_t n1) { return (long long)(((QTabBar*)self)->addTab(*(QIcon*)a0, QString::fromUtf8(a1,n1))); }
/*@QTabBar_setTabButton*/ E void q_QTabBar_setTabButton(void*self, long long a0, long long a1, void*a2) { ((QTabBar*)self)->setTabButton((int)a0, static_cast<QTabBar::ButtonPosition>(a1), (QWidget*)a2); }
/*@QTabBar_on_tabMoved*/ E void q_QTabBar_on_tabMoved(void*self, void*ctx, void*d, CB f, DR r) { sig(((QTabBar*)self), (&QTabBar::tabMoved), ctx, mk2<int,int>(d,f,r)); }
/*@QTabBar_on_currentChanged*/ E void q_QTabBar_on_currentChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QTabBar*)self), (&QTabBar::currentChanged), ctx, mk1<int>(d,f,r)); }
/*@QTabBar_v_minimumTabSizeHint*/ E void* q_QTabBar_v_minimumTabSizeHint(void*self, long long a0) { return ((L_QTabBar*)self)->b_minimumTabSizeHint(a0); }
/*@QTabBar_v_minimumTabSizeHint*/ E void q_QTabBar_v_minimumTabSizeHint_set(void*self, void*d, CR f, DR r) { ((L_QTabBar*)self)->h.set(27, d, f, r); }
/*@QTabBar_v_wheelEvent*/ E void q_QTabBar_v_wheelEvent(void*self, void*a0) { return ((L_QTabBar*)self)->b_wheelEvent(a0); }
/*@QTabBar_v_wheelEvent*/ E void q_QTabBar_v_wheelEvent_set(void*self, void*d, CR f, DR r) { ((L_QTabBar*)self)->h.set(11, d, f, r); }
/*@QTabBar_v_mouseDoubleClickEvent*/ E void q_QTabBar_v_mouseDoubleClickEvent(void*self, void*a0) { return ((L_QTabBar*)self)->b_mouseDoubleClickEvent(a0); }
/*@QTabBar_v_mouseDoubleClickEvent*/ E void q_QTabBar_v_mouseDoubleClickEvent_set(void*self, void*d, CR f, DR r) { ((L_QTabBar*)self)->h.set(23, d, f, r); }
/*@QTabBar_v_hideEvent*/ E void q_QTabBar_v_hideEvent(void*self, void*a0) { return ((L_QTabBar*)self)->b_hideEvent(a0); }
/*@QTabBar_v_hideEvent*/ E void q_QTabBar_v_hideEvent_set(void*self, void*d, CR f, DR r) { ((L_QTabBar*)self)->h.set(10, d, f, r); }
/*@QTabBar_v_changeEvent*/ E void q_QTabBar_v_changeEvent(void*self, void*a0) { return ((L_QTabBar*)self)->b_changeEvent(a0); }
/*@QTabBar_v_changeEvent*/ E void q_QTabBar_v_changeEvent_set(void*self, void*d, CR f, DR r) { ((L_QTabBar*)self)->h.set(30, d, f, r); }
/*@QTabBar_v_keyPressEvent*/ E void q_QTabBar_v_keyPressEvent(void*self, void*a0) { return ((L_QTabBar*)self)->b_keyPressEvent(a0); }
/*@QTabBar_v_keyPressEvent*/ E void q_QTabBar_v_keyPressEvent_set(void*self, void*d, CR f, DR r) { ((L_QTabBar*)self)->h.set(21, d, f, r); }
/*@QTabBar_v_mouseReleaseEvent*/ E void q_QTabBar_v_mouseReleaseEvent(void*self, void*a0) { return ((L_QTabBar*)self)->b_mouseReleaseEvent(a0); }
/*@QTabBar_v_mouseReleaseEvent*/ E void q_QTabBar_v_mouseReleaseEvent_set(void*self, void*d, CR f, DR r) { ((L_QTabBar*)self)->h.set(22, d, f, r); }
/*@QTabBar_v_mouseMoveEvent*/ E void q_QTabBar_v_mouseMoveEvent(void*self, void*a0) { return ((L_QTabBar*)self)->b_mouseMoveEvent(a0); }
/*@QTabBar_v_mouseMoveEvent*/ E void q_QTabBar_v_mouseMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QTabBar*)self)->h.set(9, d, f, r); }
/*@QTabBar_v_mousePressEvent*/ E void q_QTabBar_v_mousePressEvent(void*self, void*a0) { return ((L_QTabBar*)self)->b_mousePressEvent(a0); }
/*@QTabBar_v_mousePressEvent*/ E void q_QTabBar_v_mousePressEvent_set(void*self, void*d, CR f, DR r) { ((L_QTabBar*)self)->h.set(20, d, f, r); }
/*@QTabBar_v_paintEvent*/ E void q_QTabBar_v_paintEvent(void*self, void*a0) { return ((L_QTabBar*)self)->b_paintEvent(a0); }
/*@QTabBar_v_paintEvent*/ E void q_QTabBar_v_paintEvent_set(void*self, void*d, CR f, DR r) { ((L_QTabBar*)self)->h.set(8, d, f, r); }
/*@QTabBar_v_showEvent*/ E void q_QTabBar_v_showEvent(void*self, void*a0) { return ((L_QTabBar*)self)->b_showEvent(a0); }
/*@QTabBar_v_showEvent*/ E void q_QTabBar_v_showEvent_set(void*self, void*d, CR f, DR r) { ((L_QTabBar*)self)->h.set(5, d, f, r); }
/*@QTabBar_v_resizeEvent*/ E void q_QTabBar_v_resizeEvent(void*self, void*a0) { return ((L_QTabBar*)self)->b_resizeEvent(a0); }
/*@QTabBar_v_resizeEvent*/ E void q_QTabBar_v_resizeEvent_set(void*self, void*d, CR f, DR r) { ((L_QTabBar*)self)->h.set(3, d, f, r); }
/*@QTabBar_v_event*/ E int q_QTabBar_v_event(void*self, void*a0) { return ((L_QTabBar*)self)->b_event(a0); }
/*@QTabBar_v_event*/ E void q_QTabBar_v_event_set(void*self, void*d, CR f, DR r) { ((L_QTabBar*)self)->h.set(25, d, f, r); }
/*@QTabBar_v_tabSizeHint*/ E void* q_QTabBar_v_tabSizeHint(void*self, long long a0) { return ((L_QTabBar*)self)->b_tabSizeHint(a0); }
/*@QTabBar_v_tabSizeHint*/ E void q_QTabBar_v_tabSizeHint_set(void*self, void*d, CR f, DR r) { ((L_QTabBar*)self)->h.set(26, d, f, r); }
/*@QTabBar_v_minimumSizeHint*/ E void* q_QTabBar_v_minimumSizeHint(void*self) { return ((L_QTabBar*)self)->b_minimumSizeHint(); }
/*@QTabBar_v_minimumSizeHint*/ E void q_QTabBar_v_minimumSizeHint_set(void*self, void*d, CR f, DR r) { ((L_QTabBar*)self)->h.set(13, d, f, r); }
/*@QTabBar_v_sizeHint*/ E void* q_QTabBar_v_sizeHint(void*self) { return ((L_QTabBar*)self)->b_sizeHint(); }
/*@QTabBar_v_sizeHint*/ E void q_QTabBar_v_sizeHint_set(void*self, void*d, CR f, DR r) { ((L_QTabBar*)self)->h.set(12, d, f, r); }
/*@QTabBar_v_dropEvent*/ E void q_QTabBar_v_dropEvent(void*self, void*a0) { return ((L_QTabBar*)self)->b_dropEvent(a0); }
/*@QTabBar_v_dropEvent*/ E void q_QTabBar_v_dropEvent_set(void*self, void*d, CR f, DR r) { ((L_QTabBar*)self)->h.set(17, d, f, r); }
/*@QTabBar_v_dragLeaveEvent*/ E void q_QTabBar_v_dragLeaveEvent(void*self, void*a0) { return ((L_QTabBar*)self)->b_dragLeaveEvent(a0); }
/*@QTabBar_v_dragLeaveEvent*/ E void q_QTabBar_v_dragLeaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QTabBar*)self)->h.set(16, d, f, r); }
/*@QTabBar_v_dragMoveEvent*/ E void q_QTabBar_v_dragMoveEvent(void*self, void*a0) { return ((L_QTabBar*)self)->b_dragMoveEvent(a0); }
/*@QTabBar_v_dragMoveEvent*/ E void q_QTabBar_v_dragMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QTabBar*)self)->h.set(15, d, f, r); }
/*@QTabBar_v_dragEnterEvent*/ E void q_QTabBar_v_dragEnterEvent(void*self, void*a0) { return ((L_QTabBar*)self)->b_dragEnterEvent(a0); }
/*@QTabBar_v_dragEnterEvent*/ E void q_QTabBar_v_dragEnterEvent_set(void*self, void*d, CR f, DR r) { ((L_QTabBar*)self)->h.set(14, d, f, r); }
/*@QTabBar_v_contextMenuEvent*/ E void q_QTabBar_v_contextMenuEvent(void*self, void*a0) { return ((L_QTabBar*)self)->b_contextMenuEvent(a0); }
/*@QTabBar_v_contextMenuEvent*/ E void q_QTabBar_v_contextMenuEvent_set(void*self, void*d, CR f, DR r) { ((L_QTabBar*)self)->h.set(6, d, f, r); }
/*@QTabBar_v_closeEvent*/ E void q_QTabBar_v_closeEvent(void*self, void*a0) { return ((L_QTabBar*)self)->b_closeEvent(a0); }
/*@QTabBar_v_closeEvent*/ E void q_QTabBar_v_closeEvent_set(void*self, void*d, CR f, DR r) { ((L_QTabBar*)self)->h.set(4, d, f, r); }
/*@QTabBar_v_moveEvent*/ E void q_QTabBar_v_moveEvent(void*self, void*a0) { return ((L_QTabBar*)self)->b_moveEvent(a0); }
/*@QTabBar_v_moveEvent*/ E void q_QTabBar_v_moveEvent_set(void*self, void*d, CR f, DR r) { ((L_QTabBar*)self)->h.set(29, d, f, r); }
/*@QTabBar_v_leaveEvent*/ E void q_QTabBar_v_leaveEvent(void*self, void*a0) { return ((L_QTabBar*)self)->b_leaveEvent(a0); }
/*@QTabBar_v_leaveEvent*/ E void q_QTabBar_v_leaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QTabBar*)self)->h.set(19, d, f, r); }
/*@QTabBar_v_enterEvent*/ E void q_QTabBar_v_enterEvent(void*self, void*a0) { return ((L_QTabBar*)self)->b_enterEvent(a0); }
/*@QTabBar_v_enterEvent*/ E void q_QTabBar_v_enterEvent_set(void*self, void*d, CR f, DR r) { ((L_QTabBar*)self)->h.set(18, d, f, r); }
/*@QTabBar_v_eventFilter*/ E int q_QTabBar_v_eventFilter(void*self, void*a0, void*a1) { return ((L_QTabBar*)self)->b_eventFilter(a0, a1); }
/*@QTabBar_v_eventFilter*/ E void q_QTabBar_v_eventFilter_set(void*self, void*d, CR f, DR r) { ((L_QTabBar*)self)->h.set(0, d, f, r); }
/*@QToolButton_new*/ E void* q_QToolButton_new() { return reg(new L_QToolButton()); }
/*@QToolButton_menu*/ E void* q_QToolButton_menu(void*self) { return reg((QObject*)(((QToolButton*)self)->menu())); }
/*@QToolButton_minimumSizeHint*/ E void* q_QToolButton_minimumSizeHint(void*self) { return new QSize(((QToolButton*)self)->minimumSizeHint()); }
/*@QToolButton_sizeHint*/ E void* q_QToolButton_sizeHint(void*self) { return new QSize(((QToolButton*)self)->sizeHint()); }
/*@QToolButton_new_Widget*/ E void* q_QToolButton_new_Widget(void*a0) { return reg(new L_QToolButton((QWidget*)a0)); }
/*@QToolButton_setToolButtonStyle*/ E void q_QToolButton_setToolButtonStyle(void*self, long long a0) { ((QToolButton*)self)->setToolButtonStyle(static_cast<Qt::ToolButtonStyle>(a0)); }
/*@QToolButton_setPopupMode*/ E void q_QToolButton_setPopupMode(void*self, long long a0) { ((QToolButton*)self)->setPopupMode(static_cast<QToolButton::ToolButtonPopupMode>(a0)); }
/*@QToolButton_setMenu*/ E void q_QToolButton_setMenu(void*self, void*a0) { ((QToolButton*)self)->setMenu((QMenu*)a0); }
/*@QToolButton_on_triggered*/ E void q_QToolButton_on_triggered(void*self, void*ctx, void*d, CB f, DR r) { sig(((QToolButton*)self), (&QToolButton::triggered), ctx, mk1<QAction*>(d,f,r)); }
/*@QToolButton_v_mouseReleaseEvent*/ E void q_QToolButton_v_mouseReleaseEvent(void*self, void*a0) { return ((L_QToolButton*)self)->b_mouseReleaseEvent(a0); }
/*@QToolButton_v_mouseReleaseEvent*/ E void q_QToolButton_v_mouseReleaseEvent_set(void*self, void*d, CR f, DR r) { ((L_QToolButton*)self)->h.set(22, d, f, r); }
/*@QToolButton_v_changeEvent*/ E void q_QToolButton_v_changeEvent(void*self, void*a0) { return ((L_QToolButton*)self)->b_changeEvent(a0); }
/*@QToolButton_v_changeEvent*/ E void q_QToolButton_v_changeEvent_set(void*self, void*d, CR f, DR r) { ((L_QToolButton*)self)->h.set(30, d, f, r); }
/*@QToolButton_v_leaveEvent*/ E void q_QToolButton_v_leaveEvent(void*self, void*a0) { return ((L_QToolButton*)self)->b_leaveEvent(a0); }
/*@QToolButton_v_leaveEvent*/ E void q_QToolButton_v_leaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QToolButton*)self)->h.set(19, d, f, r); }
/*@QToolButton_v_enterEvent*/ E void q_QToolButton_v_enterEvent(void*self, void*a0) { return ((L_QToolButton*)self)->b_enterEvent(a0); }
/*@QToolButton_v_enterEvent*/ E void q_QToolButton_v_enterEvent_set(void*self, void*d, CR f, DR r) { ((L_QToolButton*)self)->h.set(18, d, f, r); }
/*@QToolButton_v_paintEvent*/ E void q_QToolButton_v_paintEvent(void*self, void*a0) { return ((L_QToolButton*)self)->b_paintEvent(a0); }
/*@QToolButton_v_paintEvent*/ E void q_QToolButton_v_paintEvent_set(void*self, void*d, CR f, DR r) { ((L_QToolButton*)self)->h.set(8, d, f, r); }
/*@QToolButton_v_mousePressEvent*/ E void q_QToolButton_v_mousePressEvent(void*self, void*a0) { return ((L_QToolButton*)self)->b_mousePressEvent(a0); }
/*@QToolButton_v_mousePressEvent*/ E void q_QToolButton_v_mousePressEvent_set(void*self, void*d, CR f, DR r) { ((L_QToolButton*)self)->h.set(20, d, f, r); }
/*@QToolButton_v_event*/ E int q_QToolButton_v_event(void*self, void*a0) { return ((L_QToolButton*)self)->b_event(a0); }
/*@QToolButton_v_event*/ E void q_QToolButton_v_event_set(void*self, void*d, CR f, DR r) { ((L_QToolButton*)self)->h.set(25, d, f, r); }
/*@QToolButton_v_minimumSizeHint*/ E void* q_QToolButton_v_minimumSizeHint(void*self) { return ((L_QToolButton*)self)->b_minimumSizeHint(); }
/*@QToolButton_v_minimumSizeHint*/ E void q_QToolButton_v_minimumSizeHint_set(void*self, void*d, CR f, DR r) { ((L_QToolButton*)self)->h.set(13, d, f, r); }
/*@QToolButton_v_sizeHint*/ E void* q_QToolButton_v_sizeHint(void*self) { return ((L_QToolButton*)self)->b_sizeHint(); }
/*@QToolButton_v_sizeHint*/ E void q_QToolButton_v_sizeHint_set(void*self, void*d, CR f, DR r) { ((L_QToolButton*)self)->h.set(12, d, f, r); }
/*@QToolButton_v_mouseMoveEvent*/ E void q_QToolButton_v_mouseMoveEvent(void*self, void*a0) { return ((L_QToolButton*)self)->b_mouseMoveEvent(a0); }
/*@QToolButton_v_mouseMoveEvent*/ E void q_QToolButton_v_mouseMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QToolButton*)self)->h.set(9, d, f, r); }
/*@QToolButton_v_keyPressEvent*/ E void q_QToolButton_v_keyPressEvent(void*self, void*a0) { return ((L_QToolButton*)self)->b_keyPressEvent(a0); }
/*@QToolButton_v_keyPressEvent*/ E void q_QToolButton_v_keyPressEvent_set(void*self, void*d, CR f, DR r) { ((L_QToolButton*)self)->h.set(21, d, f, r); }
/*@QToolButton_v_hideEvent*/ E void q_QToolButton_v_hideEvent(void*self, void*a0) { return ((L_QToolButton*)self)->b_hideEvent(a0); }
/*@QToolButton_v_hideEvent*/ E void q_QToolButton_v_hideEvent_set(void*self, void*d, CR f, DR r) { ((L_QToolButton*)self)->h.set(10, d, f, r); }
/*@QToolButton_v_showEvent*/ E void q_QToolButton_v_showEvent(void*self, void*a0) { return ((L_QToolButton*)self)->b_showEvent(a0); }
/*@QToolButton_v_showEvent*/ E void q_QToolButton_v_showEvent_set(void*self, void*d, CR f, DR r) { ((L_QToolButton*)self)->h.set(5, d, f, r); }
/*@QToolButton_v_dropEvent*/ E void q_QToolButton_v_dropEvent(void*self, void*a0) { return ((L_QToolButton*)self)->b_dropEvent(a0); }
/*@QToolButton_v_dropEvent*/ E void q_QToolButton_v_dropEvent_set(void*self, void*d, CR f, DR r) { ((L_QToolButton*)self)->h.set(17, d, f, r); }
/*@QToolButton_v_dragLeaveEvent*/ E void q_QToolButton_v_dragLeaveEvent(void*self, void*a0) { return ((L_QToolButton*)self)->b_dragLeaveEvent(a0); }
/*@QToolButton_v_dragLeaveEvent*/ E void q_QToolButton_v_dragLeaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QToolButton*)self)->h.set(16, d, f, r); }
/*@QToolButton_v_dragMoveEvent*/ E void q_QToolButton_v_dragMoveEvent(void*self, void*a0) { return ((L_QToolButton*)self)->b_dragMoveEvent(a0); }
/*@QToolButton_v_dragMoveEvent*/ E void q_QToolButton_v_dragMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QToolButton*)self)->h.set(15, d, f, r); }
/*@QToolButton_v_dragEnterEvent*/ E void q_QToolButton_v_dragEnterEvent(void*self, void*a0) { return ((L_QToolButton*)self)->b_dragEnterEvent(a0); }
/*@QToolButton_v_dragEnterEvent*/ E void q_QToolButton_v_dragEnterEvent_set(void*self, void*d, CR f, DR r) { ((L_QToolButton*)self)->h.set(14, d, f, r); }
/*@QToolButton_v_contextMenuEvent*/ E void q_QToolButton_v_contextMenuEvent(void*self, void*a0) { return ((L_QToolButton*)self)->b_contextMenuEvent(a0); }
/*@QToolButton_v_contextMenuEvent*/ E void q_QToolButton_v_contextMenuEvent_set(void*self, void*d, CR f, DR r) { ((L_QToolButton*)self)->h.set(6, d, f, r); }
/*@QToolButton_v_closeEvent*/ E void q_QToolButton_v_closeEvent(void*self, void*a0) { return ((L_QToolButton*)self)->b_closeEvent(a0); }
/*@QToolButton_v_closeEvent*/ E void q_QToolButton_v_closeEvent_set(void*self, void*d, CR f, DR r) { ((L_QToolButton*)self)->h.set(4, d, f, r); }
/*@QToolButton_v_resizeEvent*/ E void q_QToolButton_v_resizeEvent(void*self, void*a0) { return ((L_QToolButton*)self)->b_resizeEvent(a0); }
/*@QToolButton_v_resizeEvent*/ E void q_QToolButton_v_resizeEvent_set(void*self, void*d, CR f, DR r) { ((L_QToolButton*)self)->h.set(3, d, f, r); }
/*@QToolButton_v_moveEvent*/ E void q_QToolButton_v_moveEvent(void*self, void*a0) { return ((L_QToolButton*)self)->b_moveEvent(a0); }
/*@QToolButton_v_moveEvent*/ E void q_QToolButton_v_moveEvent_set(void*self, void*d, CR f, DR r) { ((L_QToolButton*)self)->h.set(29, d, f, r); }
/*@QToolButton_v_wheelEvent*/ E void q_QToolButton_v_wheelEvent(void*self, void*a0) { return ((L_QToolButton*)self)->b_wheelEvent(a0); }
/*@QToolButton_v_wheelEvent*/ E void q_QToolButton_v_wheelEvent_set(void*self, void*d, CR f, DR r) { ((L_QToolButton*)self)->h.set(11, d, f, r); }
/*@QToolButton_v_mouseDoubleClickEvent*/ E void q_QToolButton_v_mouseDoubleClickEvent(void*self, void*a0) { return ((L_QToolButton*)self)->b_mouseDoubleClickEvent(a0); }
/*@QToolButton_v_mouseDoubleClickEvent*/ E void q_QToolButton_v_mouseDoubleClickEvent_set(void*self, void*d, CR f, DR r) { ((L_QToolButton*)self)->h.set(23, d, f, r); }
/*@QToolButton_v_eventFilter*/ E int q_QToolButton_v_eventFilter(void*self, void*a0, void*a1) { return ((L_QToolButton*)self)->b_eventFilter(a0, a1); }
/*@QToolButton_v_eventFilter*/ E void q_QToolButton_v_eventFilter_set(void*self, void*d, CR f, DR r) { ((L_QToolButton*)self)->h.set(0, d, f, r); }
/*@QToolTip_text*/ E void* q_QToolTip_text() { return new QString(QToolTip::text()); }
/*@QToolTip_isVisible*/ E int q_QToolTip_isVisible() { return QToolTip::isVisible()?1:0; }
/*@QToolTip_font*/ E void* q_QToolTip_font() { return new QFont(QToolTip::font()); }
/*@QToolTip_palette*/ E void* q_QToolTip_palette() { return new QPalette(QToolTip::palette()); }
/*@QToolTip_new*/ E void* q_QToolTip_new(void*a0) { return new QToolTip(*(QToolTip*)a0); }
/*@QToolTip_setFont*/ E void q_QToolTip_setFont(void*a0) { QToolTip::setFont(*(QFont*)a0); }
/*@QToolTip_showText*/ E void q_QToolTip_showText(void*a0, const char*a1, size_t n1) { QToolTip::showText(*(QPoint*)a0, QString::fromUtf8(a1,n1)); }
/*@QToolTip_showText_Point_s_Widget*/ E void q_QToolTip_showText_Point_s_Widget(void*a0, const char*a1, size_t n1, void*a2) { QToolTip::showText(*(QPoint*)a0, QString::fromUtf8(a1,n1), (QWidget*)a2); }
/*@QToolTip_showText_Point_s_Widget_Rect*/ E void q_QToolTip_showText_Point_s_Widget_Rect(void*a0, const char*a1, size_t n1, void*a2, void*a3) { QToolTip::showText(*(QPoint*)a0, QString::fromUtf8(a1,n1), (QWidget*)a2, *(QRect*)a3); }
/*@QToolTip_showText_Point_s_Widget_Rect_i*/ E void q_QToolTip_showText_Point_s_Widget_Rect_i(void*a0, const char*a1, size_t n1, void*a2, void*a3, long long a4) { QToolTip::showText(*(QPoint*)a0, QString::fromUtf8(a1,n1), (QWidget*)a2, *(QRect*)a3, (int)a4); }
/*@QToolTip_clone*/ E void* q_QToolTip_clone(void*p) { return new QToolTip(*(QToolTip*)p); }
/*@QToolTip_drop*/ E void q_QToolTip_drop(void*p) { delete (QToolTip*)p; }
/*@QTreeView_new*/ E void* q_QTreeView_new() { return reg(new QTreeView()); }
/*@QTreeView_wordWrap*/ E int q_QTreeView_wordWrap(void*self) { return ((QTreeView*)self)->wordWrap()?1:0; }
/*@QTreeView_selectAll*/ E void q_QTreeView_selectAll(void*self) { ((QTreeView*)self)->selectAll(); }
/*@QTreeView_reset*/ E void q_QTreeView_reset(void*self) { ((QTreeView*)self)->reset(); }
/*@QTreeView_header*/ E void* q_QTreeView_header(void*self) { return reg((QObject*)(((QTreeView*)self)->header())); }
/*@QTreeView_new_Widget*/ E void* q_QTreeView_new_Widget(void*a0) { return reg(new QTreeView((QWidget*)a0)); }
/*@QTreeView_setHeaderHidden*/ E void q_QTreeView_setHeaderHidden(void*self, int a0) { ((QTreeView*)self)->setHeaderHidden((a0!=0)); }
/*@QTreeView_setWordWrap*/ E void q_QTreeView_setWordWrap(void*self, int a0) { ((QTreeView*)self)->setWordWrap((a0!=0)); }
/*@QTreeView_setRootIsDecorated*/ E void q_QTreeView_setRootIsDecorated(void*self, int a0) { ((QTreeView*)self)->setRootIsDecorated((a0!=0)); }
/*@QTreeView_setIndentation*/ E void q_QTreeView_setIndentation(void*self, long long a0) { ((QTreeView*)self)->setIndentation((int)a0); }
/*@QTreeView_setHeader*/ E void q_QTreeView_setHeader(void*self, void*a0) { ((QTreeView*)self)->setHeader((QHeaderView*)a0); }
/*@QTreeView_dataChanged*/ E void q_QTreeView_dataChanged(void*self, void*a0, void*a1) { ((QTreeView*)self)->dataChanged(*(QModelIndex*)a0, *(QModelIndex*)a1); }
/*@QTreeView_setExpanded*/ E void q_QTreeView_setExpanded(void*self, void*a0, int a1) { ((QTreeView*)self)->setExpanded(*(QModelIndex*)a0, (a1!=0)); }
/*@QTreeView_on_collapsed*/ E void q_QTreeView_on_collapsed(void*self, void*ctx, void*d, CB f, DR r) { sig(((QTreeView*)self), (&QTreeView::collapsed), ctx, mk1<const QModelIndex&>(d,f,r)); }
/*@QTreeWidgetItem_new*/ E void* q_QTreeWidgetItem_new() { return new QTreeWidgetItem(); }
/*@QTreeWidgetItem_isSelected*/ E int q_QTreeWidgetItem_isSelected(void*self) { return ((QTreeWidgetItem*)self)->isSelected()?1:0; }
/*@QTreeWidgetItem_type*/ E long long q_QTreeWidgetItem_type(void*self) { return (long long)(((QTreeWidgetItem*)self)->type()); }
/*@QTreeWidgetItem_childCount*/ E long long q_QTreeWidgetItem_childCount(void*self) { return (long long)(((QTreeWidgetItem*)self)->childCount()); }
/*@QTreeWidgetItem_parent*/ E void* q_QTreeWidgetItem_parent(void*self) { return (void*)(((QTreeWidgetItem*)self)->parent()); }
/*@QTreeWidgetItem_flags*/ E long long q_QTreeWidgetItem_flags(void*self) { return (long long)(((QTreeWidgetItem*)self)->flags()); }
/*@QTreeWidgetItem_new_TreeWidgetItem*/ E void* q_QTreeWidgetItem_new_TreeWidgetItem(void*a0) { return new QTreeWidgetItem((QTreeWidgetItem*)a0); }
/*@QTreeWidgetItem_new_TreeWidget*/ E void* q_QTreeWidgetItem_new_TreeWidget(void*a0) { return new QTreeWidgetItem((QTreeWidget*)a0); }
/*@QTreeWidgetItem_new_ss*/ E void* q_QTreeWidgetItem_new_ss(const char*a0, size_t n0) { return new QTreeWidgetItem(unlist(a0,n0)); }
/*@QTreeWidgetItem_new_i*/ E void* q_QTreeWidgetItem_new_i(long long a0) { return new QTreeWidgetItem((int)a0); }
/*@QTreeWidgetItem_setExpanded*/ E void q_QTreeWidgetItem_setExpanded(void*self, int a0) { ((QTreeWidgetItem*)self)->setExpanded((a0!=0)); }
/*@QTreeWidgetItem_setSelected*/ E void q_QTreeWidgetItem_setSelected(void*self, int a0) { ((QTreeWidgetItem*)self)->setSelected((a0!=0)); }
/*@QTreeWidgetItem_sizeHint*/ E void* q_QTreeWidgetItem_sizeHint(void*self, long long a0) { return new QSize(((QTreeWidgetItem*)self)->sizeHint((int)a0)); }
/*@QTreeWidgetItem_setFlags*/ E void q_QTreeWidgetItem_setFlags(void*self, long long a0) { ((QTreeWidgetItem*)self)->setFlags(static_cast<Qt::ItemFlag>(a0)); }
/*@QTreeWidgetItem_addChild*/ E void q_QTreeWidgetItem_addChild(void*self, void*a0) { ((QTreeWidgetItem*)self)->addChild((QTreeWidgetItem*)a0); }
/*@QTreeWidgetItem_checkState*/ E long long q_QTreeWidgetItem_checkState(void*self, long long a0) { return (long long)(((QTreeWidgetItem*)self)->checkState((int)a0)); }
/*@QTreeWidgetItem_font*/ E void* q_QTreeWidgetItem_font(void*self, long long a0) { return new QFont(((QTreeWidgetItem*)self)->font((int)a0)); }
/*@QTreeWidgetItem_icon*/ E void* q_QTreeWidgetItem_icon(void*self, long long a0) { return new QIcon(((QTreeWidgetItem*)self)->icon((int)a0)); }
/*@QTreeWidgetItem_text*/ E void* q_QTreeWidgetItem_text(void*self, long long a0) { return new QString(((QTreeWidgetItem*)self)->text((int)a0)); }
/*@QTreeWidgetItem_new_TreeWidgetItem_TreeWidgetItem*/ E void* q_QTreeWidgetItem_new_TreeWidgetItem_TreeWidgetItem(void*a0, void*a1) { return new QTreeWidgetItem((QTreeWidgetItem*)a0, (QTreeWidgetItem*)a1); }
/*@QTreeWidgetItem_new_TreeWidgetItem_ss*/ E void* q_QTreeWidgetItem_new_TreeWidgetItem_ss(void*a0, const char*a1, size_t n1) { return new QTreeWidgetItem((QTreeWidgetItem*)a0, unlist(a1,n1)); }
/*@QTreeWidgetItem_new_TreeWidgetItem_i*/ E void* q_QTreeWidgetItem_new_TreeWidgetItem_i(void*a0, long long a1) { return new QTreeWidgetItem((QTreeWidgetItem*)a0, (int)a1); }
/*@QTreeWidgetItem_new_TreeWidget_TreeWidgetItem*/ E void* q_QTreeWidgetItem_new_TreeWidget_TreeWidgetItem(void*a0, void*a1) { return new QTreeWidgetItem((QTreeWidget*)a0, (QTreeWidgetItem*)a1); }
/*@QTreeWidgetItem_new_TreeWidget_ss*/ E void* q_QTreeWidgetItem_new_TreeWidget_ss(void*a0, const char*a1, size_t n1) { return new QTreeWidgetItem((QTreeWidget*)a0, unlist(a1,n1)); }
/*@QTreeWidgetItem_new_TreeWidget_i*/ E void* q_QTreeWidgetItem_new_TreeWidget_i(void*a0, long long a1) { return new QTreeWidgetItem((QTreeWidget*)a0, (int)a1); }
/*@QTreeWidgetItem_new_ss_i*/ E void* q_QTreeWidgetItem_new_ss_i(const char*a0, size_t n0, long long a1) { return new QTreeWidgetItem(unlist(a0,n0), (int)a1); }
/*@QTreeWidgetItem_setForeground*/ E void q_QTreeWidgetItem_setForeground(void*self, long long a0, void*a1) { ((QTreeWidgetItem*)self)->setForeground((int)a0, *(QBrush*)a1); }
/*@QTreeWidgetItem_setSizeHint*/ E void q_QTreeWidgetItem_setSizeHint(void*self, long long a0, void*a1) { ((QTreeWidgetItem*)self)->setSizeHint((int)a0, *(QSize*)a1); }
/*@QTreeWidgetItem_setFont*/ E void q_QTreeWidgetItem_setFont(void*self, long long a0, void*a1) { ((QTreeWidgetItem*)self)->setFont((int)a0, *(QFont*)a1); }
/*@QTreeWidgetItem_setToolTip*/ E void q_QTreeWidgetItem_setToolTip(void*self, long long a0, const char*a1, size_t n1) { ((QTreeWidgetItem*)self)->setToolTip((int)a0, QString::fromUtf8(a1,n1)); }
/*@QTreeWidgetItem_setIcon*/ E void q_QTreeWidgetItem_setIcon(void*self, long long a0, void*a1) { ((QTreeWidgetItem*)self)->setIcon((int)a0, *(QIcon*)a1); }
/*@QTreeWidgetItem_setText*/ E void q_QTreeWidgetItem_setText(void*self, long long a0, const char*a1, size_t n1) { ((QTreeWidgetItem*)self)->setText((int)a0, QString::fromUtf8(a1,n1)); }
/*@QTreeWidgetItem_data*/ E void* q_QTreeWidgetItem_data(void*self, long long a0, long long a1) { return new QString(tojson(((QTreeWidgetItem*)self)->data((int)a0, (int)a1))); }
/*@QTreeWidgetItem_setCheckState*/ E void q_QTreeWidgetItem_setCheckState(void*self, long long a0, long long a1) { ((QTreeWidgetItem*)self)->setCheckState((int)a0, static_cast<Qt::CheckState>(a1)); }
/*@QTreeWidgetItem_setTextAlignment*/ E void q_QTreeWidgetItem_setTextAlignment(void*self, long long a0, long long a1) { ((QTreeWidgetItem*)self)->setTextAlignment((int)a0, static_cast<Qt::AlignmentFlag>(a1)); }
/*@QTreeWidgetItem_setTextAlignment_i_i*/ E void q_QTreeWidgetItem_setTextAlignment_i_i(void*self, long long a0, long long a1) { ((QTreeWidgetItem*)self)->setTextAlignment((int)a0, (int)a1); }
/*@QTreeWidgetItem_new_TreeWidgetItem_TreeWidgetItem_i*/ E void* q_QTreeWidgetItem_new_TreeWidgetItem_TreeWidgetItem_i(void*a0, void*a1, long long a2) { return new QTreeWidgetItem((QTreeWidgetItem*)a0, (QTreeWidgetItem*)a1, (int)a2); }
/*@QTreeWidgetItem_new_TreeWidgetItem_ss_i*/ E void* q_QTreeWidgetItem_new_TreeWidgetItem_ss_i(void*a0, const char*a1, size_t n1, long long a2) { return new QTreeWidgetItem((QTreeWidgetItem*)a0, unlist(a1,n1), (int)a2); }
/*@QTreeWidgetItem_new_TreeWidget_TreeWidgetItem_i*/ E void* q_QTreeWidgetItem_new_TreeWidget_TreeWidgetItem_i(void*a0, void*a1, long long a2) { return new QTreeWidgetItem((QTreeWidget*)a0, (QTreeWidgetItem*)a1, (int)a2); }
/*@QTreeWidgetItem_new_TreeWidget_ss_i*/ E void* q_QTreeWidgetItem_new_TreeWidget_ss_i(void*a0, const char*a1, size_t n1, long long a2) { return new QTreeWidgetItem((QTreeWidget*)a0, unlist(a1,n1), (int)a2); }
/*@QTreeWidgetItem_setData*/ E void q_QTreeWidgetItem_setData(void*self, long long a0, long long a1, const char*a2, size_t n2) { ((QTreeWidgetItem*)self)->setData((int)a0, (int)a1, fromjson(a2,n2)); }
/*@QTreeWidgetItem_delete*/ E void q_QTreeWidgetItem_delete(void*p) { delete (QTreeWidgetItem*)p; }
/*@QTreeWidget_new*/ E void* q_QTreeWidget_new() { return reg(new L_QTreeWidget()); }
/*@QTreeWidget_invisibleRootItem*/ E void* q_QTreeWidget_invisibleRootItem(void*self) { return (void*)(((QTreeWidget*)self)->invisibleRootItem()); }
/*@QTreeWidget_clear*/ E void q_QTreeWidget_clear(void*self) { ((QTreeWidget*)self)->clear(); }
/*@QTreeWidget_currentItem*/ E void* q_QTreeWidget_currentItem(void*self) { return (void*)(((QTreeWidget*)self)->currentItem()); }
/*@QTreeWidget_new_Widget*/ E void* q_QTreeWidget_new_Widget(void*a0) { return reg(new L_QTreeWidget((QWidget*)a0)); }
/*@QTreeWidget_itemAt*/ E void* q_QTreeWidget_itemAt(void*self, void*a0) { return (void*)(((QTreeWidget*)self)->itemAt(*(QPoint*)a0)); }
/*@QTreeWidget_setCurrentItem*/ E void q_QTreeWidget_setCurrentItem(void*self, void*a0) { ((QTreeWidget*)self)->setCurrentItem((QTreeWidgetItem*)a0); }
/*@QTreeWidget_setHeaderLabels*/ E void q_QTreeWidget_setHeaderLabels(void*self, const char*a0, size_t n0) { ((QTreeWidget*)self)->setHeaderLabels(unlist(a0,n0)); }
/*@QTreeWidget_indexOfTopLevelItem*/ E long long q_QTreeWidget_indexOfTopLevelItem(void*self, void*a0) { return (long long)(((QTreeWidget*)self)->indexOfTopLevelItem((QTreeWidgetItem*)a0)); }
/*@QTreeWidget_addTopLevelItem*/ E void q_QTreeWidget_addTopLevelItem(void*self, void*a0) { ((QTreeWidget*)self)->addTopLevelItem((QTreeWidgetItem*)a0); }
/*@QTreeWidget_itemAt_i_i*/ E void* q_QTreeWidget_itemAt_i_i(void*self, long long a0, long long a1) { return (void*)(((QTreeWidget*)self)->itemAt((int)a0, (int)a1)); }
/*@QTreeWidget_setCurrentItem_TreeWidgetItem_i*/ E void q_QTreeWidget_setCurrentItem_TreeWidgetItem_i(void*self, void*a0, long long a1) { ((QTreeWidget*)self)->setCurrentItem((QTreeWidgetItem*)a0, (int)a1); }
/*@QTreeWidget_setCurrentItem_TreeWidgetItem_i_SelectionFlag*/ E void q_QTreeWidget_setCurrentItem_TreeWidgetItem_i_SelectionFlag(void*self, void*a0, long long a1, long long a2) { ((QTreeWidget*)self)->setCurrentItem((QTreeWidgetItem*)a0, (int)a1, static_cast<QItemSelectionModel::SelectionFlag>(a2)); }
/*@QTreeWidget_on_currentItemChanged*/ E void q_QTreeWidget_on_currentItemChanged(void*self, void*ctx, void*d, CB f, DR r) { sig(((QTreeWidget*)self), (&QTreeWidget::currentItemChanged), ctx, mk2<QTreeWidgetItem*,QTreeWidgetItem*>(d,f,r)); }
/*@QTreeWidget_on_itemCollapsed*/ E void q_QTreeWidget_on_itemCollapsed(void*self, void*ctx, void*d, CB f, DR r) { sig(((QTreeWidget*)self), (&QTreeWidget::itemCollapsed), ctx, mk1<QTreeWidgetItem*>(d,f,r)); }
/*@QTreeWidget_on_itemExpanded*/ E void q_QTreeWidget_on_itemExpanded(void*self, void*ctx, void*d, CB f, DR r) { sig(((QTreeWidget*)self), (&QTreeWidget::itemExpanded), ctx, mk1<QTreeWidgetItem*>(d,f,r)); }
/*@QTreeWidget_on_itemActivated*/ E void q_QTreeWidget_on_itemActivated(void*self, void*ctx, void*d, CB f, DR r) { sig(((QTreeWidget*)self), (&QTreeWidget::itemActivated), ctx, mk2<QTreeWidgetItem*,int>(d,f,r)); }
/*@QTreeWidget_on_itemDoubleClicked*/ E void q_QTreeWidget_on_itemDoubleClicked(void*self, void*ctx, void*d, CB f, DR r) { sig(((QTreeWidget*)self), (&QTreeWidget::itemDoubleClicked), ctx, mk2<QTreeWidgetItem*,int>(d,f,r)); }
/*@QTreeWidget_on_itemClicked*/ E void q_QTreeWidget_on_itemClicked(void*self, void*ctx, void*d, CB f, DR r) { sig(((QTreeWidget*)self), (&QTreeWidget::itemClicked), ctx, mk2<QTreeWidgetItem*,int>(d,f,r)); }
/*@QTreeWidget_v_dropEvent*/ E void q_QTreeWidget_v_dropEvent(void*self, void*a0) { return ((L_QTreeWidget*)self)->b_dropEvent(a0); }
/*@QTreeWidget_v_dropEvent*/ E void q_QTreeWidget_v_dropEvent_set(void*self, void*d, CR f, DR r) { ((L_QTreeWidget*)self)->h.set(17, d, f, r); }
/*@QTreeWidget_v_event*/ E int q_QTreeWidget_v_event(void*self, void*a0) { return ((L_QTreeWidget*)self)->b_event(a0); }
/*@QTreeWidget_v_event*/ E void q_QTreeWidget_v_event_set(void*self, void*d, CR f, DR r) { ((L_QTreeWidget*)self)->h.set(25, d, f, r); }
/*@QTreeWidget_v_dragMoveEvent*/ E void q_QTreeWidget_v_dragMoveEvent(void*self, void*a0) { return ((L_QTreeWidget*)self)->b_dragMoveEvent(a0); }
/*@QTreeWidget_v_dragMoveEvent*/ E void q_QTreeWidget_v_dragMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QTreeWidget*)self)->h.set(15, d, f, r); }
/*@QTreeWidget_v_keyPressEvent*/ E void q_QTreeWidget_v_keyPressEvent(void*self, void*a0) { return ((L_QTreeWidget*)self)->b_keyPressEvent(a0); }
/*@QTreeWidget_v_keyPressEvent*/ E void q_QTreeWidget_v_keyPressEvent_set(void*self, void*d, CR f, DR r) { ((L_QTreeWidget*)self)->h.set(21, d, f, r); }
/*@QTreeWidget_v_mouseDoubleClickEvent*/ E void q_QTreeWidget_v_mouseDoubleClickEvent(void*self, void*a0) { return ((L_QTreeWidget*)self)->b_mouseDoubleClickEvent(a0); }
/*@QTreeWidget_v_mouseDoubleClickEvent*/ E void q_QTreeWidget_v_mouseDoubleClickEvent_set(void*self, void*d, CR f, DR r) { ((L_QTreeWidget*)self)->h.set(23, d, f, r); }
/*@QTreeWidget_v_mouseMoveEvent*/ E void q_QTreeWidget_v_mouseMoveEvent(void*self, void*a0) { return ((L_QTreeWidget*)self)->b_mouseMoveEvent(a0); }
/*@QTreeWidget_v_mouseMoveEvent*/ E void q_QTreeWidget_v_mouseMoveEvent_set(void*self, void*d, CR f, DR r) { ((L_QTreeWidget*)self)->h.set(9, d, f, r); }
/*@QTreeWidget_v_mousePressEvent*/ E void q_QTreeWidget_v_mousePressEvent(void*self, void*a0) { return ((L_QTreeWidget*)self)->b_mousePressEvent(a0); }
/*@QTreeWidget_v_mousePressEvent*/ E void q_QTreeWidget_v_mousePressEvent_set(void*self, void*d, CR f, DR r) { ((L_QTreeWidget*)self)->h.set(20, d, f, r); }
/*@QTreeWidget_v_mouseReleaseEvent*/ E void q_QTreeWidget_v_mouseReleaseEvent(void*self, void*a0) { return ((L_QTreeWidget*)self)->b_mouseReleaseEvent(a0); }
/*@QTreeWidget_v_mouseReleaseEvent*/ E void q_QTreeWidget_v_mouseReleaseEvent_set(void*self, void*d, CR f, DR r) { ((L_QTreeWidget*)self)->h.set(22, d, f, r); }
/*@QTreeWidget_v_paintEvent*/ E void q_QTreeWidget_v_paintEvent(void*self, void*a0) { return ((L_QTreeWidget*)self)->b_paintEvent(a0); }
/*@QTreeWidget_v_paintEvent*/ E void q_QTreeWidget_v_paintEvent_set(void*self, void*d, CR f, DR r) { ((L_QTreeWidget*)self)->h.set(8, d, f, r); }
/*@QTreeWidget_v_changeEvent*/ E void q_QTreeWidget_v_changeEvent(void*self, void*a0) { return ((L_QTreeWidget*)self)->b_changeEvent(a0); }
/*@QTreeWidget_v_changeEvent*/ E void q_QTreeWidget_v_changeEvent_set(void*self, void*d, CR f, DR r) { ((L_QTreeWidget*)self)->h.set(30, d, f, r); }
/*@QTreeWidget_v_eventFilter*/ E int q_QTreeWidget_v_eventFilter(void*self, void*a0, void*a1) { return ((L_QTreeWidget*)self)->b_eventFilter(a0, a1); }
/*@QTreeWidget_v_eventFilter*/ E void q_QTreeWidget_v_eventFilter_set(void*self, void*d, CR f, DR r) { ((L_QTreeWidget*)self)->h.set(0, d, f, r); }
/*@QTreeWidget_v_resizeEvent*/ E void q_QTreeWidget_v_resizeEvent(void*self, void*a0) { return ((L_QTreeWidget*)self)->b_resizeEvent(a0); }
/*@QTreeWidget_v_resizeEvent*/ E void q_QTreeWidget_v_resizeEvent_set(void*self, void*d, CR f, DR r) { ((L_QTreeWidget*)self)->h.set(3, d, f, r); }
/*@QTreeWidget_v_dragLeaveEvent*/ E void q_QTreeWidget_v_dragLeaveEvent(void*self, void*a0) { return ((L_QTreeWidget*)self)->b_dragLeaveEvent(a0); }
/*@QTreeWidget_v_dragLeaveEvent*/ E void q_QTreeWidget_v_dragLeaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QTreeWidget*)self)->h.set(16, d, f, r); }
/*@QTreeWidget_v_dragEnterEvent*/ E void q_QTreeWidget_v_dragEnterEvent(void*self, void*a0) { return ((L_QTreeWidget*)self)->b_dragEnterEvent(a0); }
/*@QTreeWidget_v_dragEnterEvent*/ E void q_QTreeWidget_v_dragEnterEvent_set(void*self, void*d, CR f, DR r) { ((L_QTreeWidget*)self)->h.set(14, d, f, r); }
/*@QTreeWidget_v_contextMenuEvent*/ E void q_QTreeWidget_v_contextMenuEvent(void*self, void*a0) { return ((L_QTreeWidget*)self)->b_contextMenuEvent(a0); }
/*@QTreeWidget_v_contextMenuEvent*/ E void q_QTreeWidget_v_contextMenuEvent_set(void*self, void*d, CR f, DR r) { ((L_QTreeWidget*)self)->h.set(6, d, f, r); }
/*@QTreeWidget_v_wheelEvent*/ E void q_QTreeWidget_v_wheelEvent(void*self, void*a0) { return ((L_QTreeWidget*)self)->b_wheelEvent(a0); }
/*@QTreeWidget_v_wheelEvent*/ E void q_QTreeWidget_v_wheelEvent_set(void*self, void*d, CR f, DR r) { ((L_QTreeWidget*)self)->h.set(11, d, f, r); }
/*@QTreeWidget_v_sizeHint*/ E void* q_QTreeWidget_v_sizeHint(void*self) { return ((L_QTreeWidget*)self)->b_sizeHint(); }
/*@QTreeWidget_v_sizeHint*/ E void q_QTreeWidget_v_sizeHint_set(void*self, void*d, CR f, DR r) { ((L_QTreeWidget*)self)->h.set(12, d, f, r); }
/*@QTreeWidget_v_minimumSizeHint*/ E void* q_QTreeWidget_v_minimumSizeHint(void*self) { return ((L_QTreeWidget*)self)->b_minimumSizeHint(); }
/*@QTreeWidget_v_minimumSizeHint*/ E void q_QTreeWidget_v_minimumSizeHint_set(void*self, void*d, CR f, DR r) { ((L_QTreeWidget*)self)->h.set(13, d, f, r); }
/*@QTreeWidget_v_hideEvent*/ E void q_QTreeWidget_v_hideEvent(void*self, void*a0) { return ((L_QTreeWidget*)self)->b_hideEvent(a0); }
/*@QTreeWidget_v_hideEvent*/ E void q_QTreeWidget_v_hideEvent_set(void*self, void*d, CR f, DR r) { ((L_QTreeWidget*)self)->h.set(10, d, f, r); }
/*@QTreeWidget_v_showEvent*/ E void q_QTreeWidget_v_showEvent(void*self, void*a0) { return ((L_QTreeWidget*)self)->b_showEvent(a0); }
/*@QTreeWidget_v_showEvent*/ E void q_QTreeWidget_v_showEvent_set(void*self, void*d, CR f, DR r) { ((L_QTreeWidget*)self)->h.set(5, d, f, r); }
/*@QTreeWidget_v_closeEvent*/ E void q_QTreeWidget_v_closeEvent(void*self, void*a0) { return ((L_QTreeWidget*)self)->b_closeEvent(a0); }
/*@QTreeWidget_v_closeEvent*/ E void q_QTreeWidget_v_closeEvent_set(void*self, void*d, CR f, DR r) { ((L_QTreeWidget*)self)->h.set(4, d, f, r); }
/*@QTreeWidget_v_moveEvent*/ E void q_QTreeWidget_v_moveEvent(void*self, void*a0) { return ((L_QTreeWidget*)self)->b_moveEvent(a0); }
/*@QTreeWidget_v_moveEvent*/ E void q_QTreeWidget_v_moveEvent_set(void*self, void*d, CR f, DR r) { ((L_QTreeWidget*)self)->h.set(29, d, f, r); }
/*@QTreeWidget_v_leaveEvent*/ E void q_QTreeWidget_v_leaveEvent(void*self, void*a0) { return ((L_QTreeWidget*)self)->b_leaveEvent(a0); }
/*@QTreeWidget_v_leaveEvent*/ E void q_QTreeWidget_v_leaveEvent_set(void*self, void*d, CR f, DR r) { ((L_QTreeWidget*)self)->h.set(19, d, f, r); }
/*@QTreeWidget_v_enterEvent*/ E void q_QTreeWidget_v_enterEvent(void*self, void*a0) { return ((L_QTreeWidget*)self)->b_enterEvent(a0); }
/*@QTreeWidget_v_enterEvent*/ E void q_QTreeWidget_v_enterEvent_set(void*self, void*d, CR f, DR r) { ((L_QTreeWidget*)self)->h.set(18, d, f, r); }
/*@QWidgetAction_new*/ E void* q_QWidgetAction_new(void*a0) { return reg(new QWidgetAction((QObject*)a0)); }
/*@QWidgetAction_setDefaultWidget*/ E void q_QWidgetAction_setDefaultWidget(void*self, void*a0) { ((QWidgetAction*)self)->setDefaultWidget((QWidget*)a0); }
