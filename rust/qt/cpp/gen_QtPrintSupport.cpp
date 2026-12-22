// Wygenerowane przez gen.py – nie edytować.
#include "most.h"

/*@QAbstractPrintDialog_new*/ E void* q_QAbstractPrintDialog_new(void*a0) { return reg(new QAbstractPrintDialog((QPrinter*)a0)); }
/*@QAbstractPrintDialog_new_Printer_Widget*/ E void* q_QAbstractPrintDialog_new_Printer_Widget(void*a0, void*a1) { return reg(new QAbstractPrintDialog((QPrinter*)a0, (QWidget*)a1)); }
/*@QPrintDialog_new*/ E void* q_QPrintDialog_new() { return reg(new QPrintDialog()); }
/*@QPrintDialog_open*/ E void q_QPrintDialog_open(void*self) { ((QPrintDialog*)self)->open(); }
/*@QPrintDialog_exec*/ E long long q_QPrintDialog_exec(void*self) { return (long long)(((QPrintDialog*)self)->exec()); }
/*@QPrintDialog_new_Printer*/ E void* q_QPrintDialog_new_Printer(void*a0) { return reg(new QPrintDialog((QPrinter*)a0)); }
/*@QPrintDialog_new_Widget*/ E void* q_QPrintDialog_new_Widget(void*a0) { return reg(new QPrintDialog((QWidget*)a0)); }
/*@QPrintDialog_setVisible*/ E void q_QPrintDialog_setVisible(void*self, int a0) { ((QPrintDialog*)self)->setVisible((a0!=0)); }
/*@QPrintDialog_done*/ E void q_QPrintDialog_done(void*self, long long a0) { ((QPrintDialog*)self)->done((int)a0); }
/*@QPrintDialog_new_Printer_Widget*/ E void* q_QPrintDialog_new_Printer_Widget(void*a0, void*a1) { return reg(new QPrintDialog((QPrinter*)a0, (QWidget*)a1)); }
/*@QPrinter_new*/ E void* q_QPrinter_new() { return new QPrinter(); }
/*@QPrinter_abort*/ E int q_QPrinter_abort(void*self) { return ((QPrinter*)self)->abort()?1:0; }
/*@QPrinter_isValid*/ E int q_QPrinter_isValid(void*self) { return ((QPrinter*)self)->isValid()?1:0; }
/*@QPrinter_new_PrinterMode*/ E void* q_QPrinter_new_PrinterMode(long long a0) { return new QPrinter(static_cast<QPrinter::PrinterMode>(a0)); }
/*@QPrinter_delete*/ E void q_QPrinter_delete(void*p) { delete (QPrinter*)p; }
