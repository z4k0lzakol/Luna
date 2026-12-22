use luna_qt::*;
fn main() {
    let a = app_new(&std::env::args().collect::<Vec<_>>());
    let w = QWidget::new(); w.resize_i_i(1000, 700); w.setStyleSheet("background:#0d0d0d;color:#eee");
    let l = QVBoxLayout::new_Widget(&w); let t = QLabel::new_s("Luna w Rust"); l.addWidget(&t);
    let v = QWebEngineView::new(); l.addWidget_Widget_i(&v, 1);
    let page = v.page(); let c = QWidget::new_Widget(&w); c.setFixedHeight(40); l.addWidget(&c);
    c.set_paintEvent(move |_| { let p = QPainter::new_PaintDevice(&*c); p.setPen(&QColor::new_s("#7aa2ff")); p.polyline(&[(5., 30.), (50., 5.), (95., 30.)]); p.end(); });
    v.on_loadFinished(move |ok| { t.setText(&format!("wczytano: {ok}, {}", page.title()));
        page.runJavaScript_s_cb("({a:navigator.userAgent,n:[1,2.5,'ż']})", move |r| { println!("JS {r}"); QTimer::singleShot(800, move || { println!("zrzut {}", w.grab().png().len()); std::fs::write("proba.png", w.grab().png()).unwrap(); QCoreApplication::quit(); }); }); });
    v.load(&QUrl::new_s("https://example.com/")); w.show(); let _ = a; QApplication::exec();
}
