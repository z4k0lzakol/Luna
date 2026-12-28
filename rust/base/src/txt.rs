//! Wygenerowane przez teksty.py z luna.py – nie edytować.
#![allow(non_snake_case)]
use luna_core::V;
macro_rules! dane { ($($(#[$m:meta])* pub fn $n:ident() = $s:expr;)*) => { $($(#[$m])* pub fn $n() -> V { thread_local! { static D: V = V::parse($s).unwrap(); } D.with(|d| d.clone()) })* } }
pub const VERSION: &str = r#"1.1.5"#;
pub const RELEASES_API: &str = r#"https://api.github.com/repos/z4k0lzakol/Luna/releases/latest"#;
pub const RELEASES_URL: &str = r#"https://github.com/z4k0lzakol/Luna/releases/latest"#;
pub const SERIF: &str = r#""Playfair Display","Playfair","Georgia","Times New Roman",serif"#;
pub const HOME_TAB: &str = r#"Nowa karta"#;
pub const PAGE_GAP: &str = r#"#0d0d0d"#;
pub const PANE_LINE: &str = r#"#222222"#;
pub const STYLE: &str = r#"
* { font-family: "Inter","Segoe UI","Roboto","Noto Sans",sans-serif; }
QMainWindow, QWidget, QDialog { background:#111111; color:#ececec; }
QLabel { background:transparent; }
QStackedWidget { background:transparent; }
QWidget#clear, QWidget#bgframe, QWidget#qt_scrollarea_viewport { background:transparent; }
QFrame#wf { background:transparent; border:0; }
QCheckBox, QSlider, QProgressBar { background:transparent; }
QScrollArea#sb { background:transparent; border:0; }
QToolTip { background:#1c1c1c; color:#ececec; border:1px solid #333333; padding:5px 8px; }
QPushButton#gbtn { background:#ffffff; color:#1f1f1f; border-radius:18px; padding:8px 18px 8px 12px; font-weight:600; }
QPushButton#gbtn:hover { background:#e9e9e9; }
QToolButton#acct { border-radius:17px; }
QFrame#sugg_popup { background:transparent; border:0; }
QFrame#sugg_card { background:#18181b; border:1px solid #2e2e33; border-radius:14px; }
QListWidget#sugg_list { background:transparent; border:0; }
QFrame#acc { background:#161618; border:1px solid #26262a; border-radius:16px; }
QPushButton#spotbtn { background:#1db954; color:#08140c; border-radius:18px; padding:8px 18px; font-weight:700; }
QPushButton#spotbtn:hover { background:#25d366; }
QPushButton#discbtn { background:#5865f2; color:#ffffff; border-radius:18px; padding:8px 18px; font-weight:700; }
QPushButton#discbtn:hover { background:#6b77f5; }
QToolButton#rail { background:#151515; border:1px solid #242424; border-radius:9px; }
QToolButton#rail:hover { background:#1f1f1f; border:1px solid #3a3a3a; }
QLabel#badge { background:#ececec; color:#111111; border-radius:8px; padding:0 6px; font-size:10px; font-weight:700; }
QLabel#shieldbadge { background:#ececec; color:#111111; border-radius:8px; padding:0 5px; font-size:10px; font-weight:800; }
QLabel#cover { background:#1c1c1c; border-radius:12px; }
QLineEdit#glassin { background:#1b1b1b; border:1px solid #2d2d2d; border-radius:10px; padding:7px 10px; color:#e6e6e6; }
QLineEdit#glassin:focus { border:1px solid #4a4a4a; }
QPlainTextEdit#note { background:#1b1b1b; border:1px solid #2d2d2d; border-radius:12px;
                      padding:8px; color:#ececec; selection-background-color:#555555; }
QPlainTextEdit#note:focus { border:1px solid #4a4a4a; }
QPushButton#clipitem, QPushButton#newsitem, QPushButton#mailitem { background:#1a1a1a; border:1px solid #242424; border-radius:10px;
                      padding:7px 10px; text-align:left; color:#dedede; font-size:12px; }
QPushButton#clipitem:hover, QPushButton#newsitem:hover, QPushButton#mailitem:hover { background:#222222; border:1px solid #333333; color:#ffffff; }
QComboBox { background:#1b1b1b; border:1px solid #2d2d2d; border-radius:10px;
            padding:5px 10px; color:#ececec; }
QComboBox::drop-down { border:0; width:22px; }
QComboBox::down-arrow { image:url("%CHEV%"); width:10px; height:10px; }
QComboBox QAbstractItemView { background:#191919; border:1px solid #2a2a2a; selection-background-color:#2a2a2a; outline:0; color:#ececec; }
QDateTimeEdit { background:#1b1b1b; border:1px solid #2d2d2d; border-radius:10px; padding:5px 10px; min-height:18px; color:#ececec; selection-background-color:#555555; }
QDateTimeEdit:focus { border:1px solid #4a4a4a; }
QDateTimeEdit::drop-down { border:0; width:22px; }
QDateTimeEdit::down-arrow { image:url("%CHEV%"); width:10px; height:10px; }
QDateTimeEdit::up-button, QDateTimeEdit::down-button { border:0; width:0; }
QSlider::groove:horizontal { height:4px; background:#2a2a2a; border-radius:2px; }
QSlider::sub-page:horizontal { background:#ececec; border-radius:2px; }
QSlider::handle:horizontal { background:#ececec; width:12px; height:12px; margin:-4px 0; border-radius:6px; }
QProgressBar { background:#242424; border:0; border-radius:3px; }
QProgressBar::chunk { background:#ececec; border-radius:3px; }
QCheckBox#switch::indicator { width:36px; height:20px; }
QCheckBox#switch::indicator:unchecked { image:url("%SWOFF%"); }
QCheckBox#switch::indicator:checked { image:url("%SWON%"); }
QCheckBox#todo { spacing:8px; color:#e6e6e6; }
QCheckBox#todo::indicator { width:20px; height:20px; }
QCheckBox#todo::indicator:unchecked { image:url("%CKOFF%"); }
QCheckBox#todo::indicator:checked { image:url("%CKON%"); }
QDialog#settings { background:#121212; border:1px solid #262626; }
QWidget#setHead { background:#101010; border-bottom:1px solid #1c1c1c; }
QFrame#dlgpanel { background:#0c0c0c; border:1px solid #1f1f1f; border-radius:12px; }
QFrame#optcard { background:#161616; border:1px solid #242424; border-radius:12px; }
QFrame#optcard:hover { border:1px solid #333333; }
QLabel#tileicon { background:#1f1f1f; border-radius:10px; }
QLabel#emptyicon { background:#161616; border:1px solid #262626; border-radius:28px; }
QLabel#seclabel { color:#7d7d7d; font-size:11px; font-weight:600; letter-spacing:1px; }
QLabel#menusec { color:#7d7d7d; font-size:11px; font-weight:700; letter-spacing:1.3px; padding:12px 10px 4px 6px; }
QFrame#menusearchrow { background:#1b1b1b; border:1px solid #2d2d2d; border-radius:12px; margin:0px 0px 6px 0px; }
QFrame#menudl { background:#161616; border:1px solid #262626; border-radius:12px; margin:2px 0px 2px 0px; }
QFrame#menudl:hover { background:#1a1a1a; border:1px solid #3a3a3a; }
QFrame#menusearchrow:hover { border:1px solid #4a4a4a; background:#1e1e1e; }
QSizeGrip { background:transparent; width:16px; height:16px; }
QRadioButton { background:transparent; spacing:8px; }
QRadioButton::indicator { width:12px; height:12px; border-radius:8px; border:2px solid #5a5a5a; background:transparent; }
QRadioButton::indicator:hover { border:2px solid #8a8a8a; }
QRadioButton::indicator:checked { border:4px solid #ececec; background:#111111; width:8px; height:8px; }
QToolButton#splitbtn[on="true"] { background:#2e2e2e; border-radius:6px; }
QFrame#navcol { background:#0e0e0e; border:none; border-right:1px solid #1c1c1c; }
QListWidget#nav { background:transparent; border:none; padding:0; }
QListWidget#nav::item { padding:9px 10px; border-radius:10px; color:#9a9a9a; margin:2px 0; border:1px solid transparent; }
QListWidget#nav::item:selected { background:#1f1f1f; color:#f2f2f2; font-weight:600; border:1px solid #3a3a3a; }
QListWidget#nav::item:hover:!selected { background:#171717; color:#ffffff; }
QFrame#palette { background:#121212; border:1px solid #262626; border-radius:16px; }
QLineEdit#palin { background:#1b1b1b; border:1px solid #2d2d2d; border-radius:20px; padding:0 16px; min-height:40px;
                  max-height:40px; font-size:15px; color:#e6e6e6; }
QLineEdit#palin:focus { border:1px solid #4a4a4a; }
QListWidget#pallist { background:transparent; border:0; outline:0; color:#d6d6d6; font-size:13px; }
QListWidget#pallist::item { padding:9px 10px; border-radius:10px; margin:1px 0; }
QListWidget#pallist::item:hover { background:#181818; color:#ffffff; }
QListWidget#pallist::item:selected { background:#1f1f1f; color:#ffffff; }
QToolButton#focuspill { background:#1b1b1b; border:1px solid #2d2d2d; border-radius:13px; padding:3px 12px 3px 9px;
                        color:#d6d6d6; font-size:12px; min-height:20px; }
QToolButton#focuspill:hover { background:#222222; border:1px solid #3a3a3a; color:#ffffff; }
QListWidget#thumbgrid { background:transparent; border:0; outline:0; color:#cfcfcf; font-size:12px; }
QListWidget#thumbgrid::item { border-radius:12px; padding:6px; border:1px solid transparent; }
QListWidget#thumbgrid::item:hover { background:#181818; border:1px solid #262626; }
QListWidget#thumbgrid::item:selected { background:#1f1f1f; border:1px solid #3a3a3a; color:#ffffff; }
QListWidget#wlist { background:rgba(255,255,255,0.03); border:1px solid #232323; border-radius:12px; padding:6px; }
QListWidget#wlist::item { padding:9px 8px; border-radius:8px; }
QListWidget#wlist::item:selected { background:#2a2a2a; color:#ffffff; }
QListWidget#wlist::indicator { width:20px; height:20px; }
QListWidget#wlist::indicator:unchecked { image:url("%CKOFF%"); }
QListWidget#wlist::indicator:checked { image:url("%CKON%"); }
QWidget#assistant { background:#101010; border-left:1px solid #222222; }
QScrollArea#chat { border:0; background:transparent; }
QFrame#bub_user { background:#ececec; border-radius:16px; }
QFrame#bub_user QLabel { color:#111111; }
QFrame#bub_ai { background:#1a1a1a; border:1px solid #262626; border-radius:16px; }
QPlainTextEdit#ai_input { background:#171717; border:1px solid #2a2a2a; border-radius:16px;
                          padding:8px 10px; color:#ececec; }
QPlainTextEdit#ai_input:focus { border:1px solid #666; }
QToolButton#send { background:#ececec; border-radius:20px; }
QToolButton#send:hover { background:#ffffff; }
QToolButton#more { font-size:20px; color:#bbbbbb; border-radius:15px; }
QToolButton#chip:checked { background:#1f1f1f; color:#f2f2f2; border:1px solid #3a3a3a; }
QPushButton#sugg { background:#1a1a1a; border:1px solid #2a2a2a; border-radius:14px;
                   padding:10px 14px; text-align:left; color:#cfcfcf; }
QPushButton#sugg:hover { background:#232323; color:#fff; }
QWidget#aihead { background:#101010; border-left:1px solid #222222; }
QToolButton#aitile { background:#161616; color:#b0b0b0; border:1px solid #242424; border-radius:12px; padding:6px 0px 5px 0px; font-size:11px; font-weight:500; }
QToolButton#aitile:hover { background:#1f1f1f; color:#ffffff; border:1px solid #3a3a3a; }
QToolButton#aitile:checked { background:#232323; color:#ffffff; border:1px solid #5a5a5a; }
QToolButton#aitile:focus { border:1px solid #8c8c8c; }
QToolButton#aihbtn { background:#161616; border:1px solid #242424; border-radius:11px; }
QToolButton#aihbtn:hover, QToolButton#aihbtn:focus, QToolButton#aihbtn:open { background:#1f1f1f; border:1px solid #3a3a3a; }
QToolButton#aibtn { background:transparent; border-radius:8px; }
QToolButton#aibtn:hover, QToolButton#aibtn:focus { background:#262626; }
QPushButton#aiact { background:transparent; color:#cfcfcf; border:1px solid #2c2c2c; border-radius:13px;
                    padding:6px 12px; font-size:12px; }
QPushButton#ailink { background:transparent; border:none; color:#8a8a8a; padding:7px 14px; }
QPushButton#ailink:hover, QPushButton#ailink:focus { color:#ffffff; }
QPushButton#aiact:hover { background:#1c1c1c; color:#ffffff; border-color:#3a3a3a; }
QFrame#aictx { background:#161616; border:1px solid #242424; border-radius:12px; }
QFrame#aictx QLabel { color:#a8a8a8; font-size:12px; }
QFrame#airow { background:transparent; border:0; }
QFrame#airow[lift="true"] { background:#1c1c1c; border:1px solid #3a3a3a; border-radius:12px; }
QToolButton#aigrip { background:transparent; border-radius:8px; }
QToolButton#aigrip:hover, QToolButton#aigrip:focus { background:#232323; }
QLabel#aibadge { background:#1a1d3d; color:#cdd3f7; border:1px solid #3d4384; border-radius:9px; padding:1px 8px; font-size:11px; font-weight:600; }
QLabel#aiok { color:#aeb8f5; font-size:12px; }
QLabel#aiwarn { color:#e8b7a0; font-size:12px; }
QWidget#lunachat { background:qlineargradient(x1:0,y1:0,x2:0,y2:1,stop:0 #101010,stop:0.14 #14152b,stop:0.5 #101118,stop:1 #101010); }
QTextBrowser#aitext { background:transparent; border:0; color:#e3e4ee; font-size:14px; selection-background-color:#4a4fb0; selection-color:#ffffff; }
QLabel#luhello { color:#c3c7e2; font-size:15px; }
QLabel#luname { color:#d8dcf0; font-size:12px; font-weight:600; }
QLabel#lusub { color:#8f93b8; font-size:12px; }
QLabel#luline { color:#a4a8cc; font-size:12px; }
QLabel#lubad { color:#d9a08a; font-size:12px; }
QLabel#lucardt { color:#dfe1f2; font-size:13px; }
QLabel#lufoot { color:#74789c; font-size:11px; }
QFrame#luuser { background:#30347a; border-radius:16px; }
QFrame#luuser QTextBrowser { color:#f4f5ff; }
QFrame#luuser QLabel#lusub { color:#b4b9ee; }
QFrame#lucard { background:#17182a; border:1px solid #34386a; border-radius:14px; }
QFrame#luerr { background:#231916; border:1px solid #57382c; border-radius:14px; }
QFrame#lubox { background:#161619; border:1px solid #2c2d3a; border-radius:18px; }
QPlainTextEdit#luedit { background:transparent; border:0; color:#eceefa; font-size:14px; padding:0; }
QToolButton#lusend { background:#5b5fc7; border-radius:17px; }
QToolButton#lusend:hover { background:#7074e0; }
QToolButton#lusend:disabled { background:#24252f; }
QToolButton#luattach { background:transparent; color:#b1b5d2; border:1px solid #2f303d; border-radius:13px; padding:4px 4px 4px 7px; font-size:12px; }
QToolButton#luattach:hover { background:#232430; color:#e8eaff; }
QToolButton#luattach:checked { background:#30347a; color:#f0f1ff; border-color:#4a4fb0; }
QToolButton#luattach:disabled { color:#62647a; border-color:#25262f; }
QToolButton#lubtn { background:transparent; border-radius:8px; }
QToolButton#lubtn:hover, QToolButton#lubtn:focus { background:#1e2140; }
QToolButton#lunew { background:transparent; color:#a9aed0; border-radius:8px; padding:4px 8px; font-size:11px; }
QToolButton#lunew:hover, QToolButton#lunew:focus { background:#1e2140; color:#ffffff; }
QPushButton#lusugg { background:#17171c; border:1px solid #2a2b36; border-radius:14px; padding:10px 14px; text-align:left; color:#cdd1ea; font-size:13px; }
QPushButton#lusugg:hover, QPushButton#lusugg:focus { background:#1e1f2e; color:#ffffff; border-color:#4a4fb0; }
QPushButton#lumain { background:#5b5fc7; color:#ffffff; border:0; border-radius:12px; padding:7px 14px; font-size:12px; font-weight:600; }
QPushButton#lumain:hover, QPushButton#lumain:focus { background:#7074e0; }
QPushButton#luquiet { background:transparent; color:#c3c7e2; border:1px solid #3a3f74; border-radius:12px; padding:6px 13px; font-size:12px; }
QPushButton#luquiet:hover, QPushButton#luquiet:focus { background:#1f2346; color:#ffffff; }
QScrollArea#chatlist { background:transparent; border:0; }
QToolButton#aipick { background:transparent; color:#9a9a9a; border-radius:14px; padding:5px 11px 5px 6px;
                     font-size:12px; font-weight:600; }
QToolButton#aipick:hover { background:#1f1f1f; color:#ffffff; }
QToolButton#aipick:checked { background:#ececec; color:#111111; }
QWidget#frame { background:#0a0a0a; border:1px solid #242424; }
QWidget#strip { background:#0c0c0c; }
QToolButton#winclose:hover { background:#b3352c; }
QWidget#tool { background:#151515; border-bottom:1px solid #1f1f1f; }
QTabBar { background:transparent; }
QTabBar::tab { background:transparent; color:#a8a8a8; height:32px; padding:0 2px 0 12px; margin:1px 3px;
               border-radius:10px; max-width:206px; font-size:13px; }
QTabBar::tab:hover:!selected { background:#161616; color:#d4d4d4; }
QTabBar::tab:selected { background:#1d1d1d; color:#f0f0f0; }
QToolButton { background:transparent; border:0; border-radius:18px; padding:0; }
QToolButton:hover { background:#1f1f1f; }
QToolButton::menu-indicator { image:none; width:0; }
QToolButton#tabclose { border-radius:9px; padding:0; margin:0; }
QToolButton#tabclose:hover { background:rgba(128,128,128,0.38); }
QToolButton#chip { background:transparent; color:#a8a8a8; border:1px solid #2c2c2c; border-radius:14px; padding:4px 12px;
                   font-size:12px; font-weight:500; }
QToolButton#chip:hover { background:#1a1a1a; color:#fff; }
QToolButton#engine { background:#1d1d1d; color:#dcdcdc; border:1px solid #2d2d2d; border-radius:15px;
                     padding:4px 24px 4px 5px; font-size:12px; font-weight:600; }
QToolButton#addrok { background:transparent; color:#efe9d8; border:1px solid #6e6a60; border-radius:13px; padding:3px 11px 3px 8px; font-size:12px; font-weight:500; }
QToolButton#addrok:hover { background:#24231f; color:#ffffff; border-color:#a39d8e; }
QToolButton#addrchip { background:#1d1d1d; color:#e6e6e6; border:1px solid #3a3a3a; border-radius:13px; padding:3px 11px 3px 8px; font-size:12px; font-weight:500; }
QToolButton#addrchip:hover { background:#292929; color:#ffffff; border-color:#545454; }
QToolButton#engine:hover { background:#272727; color:#ffffff; border-color:#3c3c3c; }
QToolButton#engine:open { background:#2e2e2e; border-color:#4a4a4a; }
QToolButton#engine::menu-indicator { image:url("%CHEV%"); width:10px; height:10px;
                                     subcontrol-origin:padding; subcontrol-position:center right; right:9px; }
QPushButton { background:#232323; color:#ececec; border:0; border-radius:10px; padding:8px 16px; }
QPushButton:hover { background:#2f2f2f; }
QPushButton#round { border-radius:17px; padding:0; font-size:17px; }
QLineEdit { background:#191919; border:1px solid #2a2a2a; border-radius:12px;
            padding:9px 12px; color:#ececec; selection-background-color:#555; }
QLineEdit:focus { border:1px solid #666; }
QLineEdit#addr { background:#0e0e0e; border:1px solid #262626; border-radius:16px; padding:0 10px; min-height:32px; max-height:32px; font-size:14px; color:#cfcfcf; }
QLineEdit#addr:focus { border:1px solid #4a4a4a; }
QLineEdit#search { border-radius:24px; padding:0 18px; font-size:16px; background:#1b1b1b; border:1px solid #2d2d2d; color:#e6e6e6; }
QLineEdit#search:focus { border:1px solid #4a4a4a; }
QLineEdit#privsearch { border-radius:24px; padding:0 18px; font-size:16px; background:#17111f; border:1px solid #3b2d54; color:#ececec; }
QLineEdit#privsearch:focus { border:1px solid #7a62a8; }
QLabel#privtitle { font-size:30px; font-weight:300; color:#ececec; }
QLabel#privsub { font-size:14px; color:#a99dbd; }
QLabel#homeclock { font-size:86px; font-weight:300; color:#f1f1f1; letter-spacing:-3px; }
QToolButton#moonpick { background:transparent; border:1px solid #2a2a2a; border-radius:12px; padding:7px 7px 9px 7px; color:#a9a9a9; font-size:13px; }
QToolButton#moonpick:hover { border-color:#4a4a4a; color:#e6e6e6; }
QToolButton#moonpick:checked { border-color:#e6e6e6; color:#f4f4f4; background:#1a1a1a; }
QToolButton#moonpick:focus { border-color:#8c8c8c; }
QLabel#homedate { font-size:16px; color:#8f8f8f; }
QLabel#homecap { font-size:15px; color:#7d7d7d; }
QLabel#brand { font-family:"Playfair Display","Playfair","Georgia","Times New Roman",serif; font-size:26px; font-weight:600; color:#f4f4f4; }
QLabel#headline { font-family:"Playfair Display","Playfair","Georgia","Times New Roman",serif; font-size:30px; color:#d6d6d6; }
QLabel#ai_empty { font-family:"Playfair Display","Playfair","Georgia","Times New Roman",serif; font-size:26px; color:#d6d6d6; }
QLabel#bignum { font-size:44px; font-weight:300; color:#f1f1f1; letter-spacing:-1px; }
QFrame#card { background:qlineargradient(x1:0,y1:0,x2:0,y2:1,stop:0 #1a1a1a,stop:1 #131313);
              border:1px solid #262626; border-radius:20px; }
QLabel#cap { color:#7d7d7d; font-size:11px; font-weight:700; letter-spacing:1.3px; }
QFrame#sep { background:#252525; border:0; min-height:1px; max-height:1px; }
QLabel#clock { font-size:42px; font-weight:300; color:#f1f1f1; letter-spacing:-1px; }
QLabel#temp { font-size:40px; font-weight:300; color:#f1f1f1; letter-spacing:-1px; }
QLabel#grlabel { color:#a2a2a2; font-size:13px; font-weight:600; }
QToolButton#morebtn { background:transparent; border:none; border-radius:9px; color:#b5b5b5; padding:8px 12px 8px 8px; font-size:13px; }
QToolButton#morebtn:hover, QToolButton#morebtn:focus { background:#1b1b1b; color:#ffffff; }
QLabel#muted2 { color:#9a9a9a; font-size:13px; }
QLabel#h3 { font-size:14px; font-weight:600; }
QLabel#h1 { font-size:17px; font-weight:600; }
QLabel#h2 { font-size:17px; font-weight:600; margin-top:6px; }
QLabel#muted { color:#7f7f7f; font-size:12px; }
QListWidget { border:0; background:transparent; outline:0; }
QListWidget::item { padding:6px; border-radius:10px; }
QListWidget::item:hover { background:#1a1a1a; }
QListWidget#grid { color:#9a9a9a; font-size:12px; font-weight:400; }
QListWidget#grid::item { padding:2px; border-radius:16px; }
QListWidget#grid::item:hover { background:transparent; color:#f0f0f0; }
QListWidget#grid::item:selected { background:transparent; }
QListWidget#grid::item:selected { background:#1a1a1a; color:#fff; }
QListWidget#recent::item { background:#181818; padding:8px; border-radius:12px; }
QListWidget#recent::item:hover { background:#222222; }
QMenu { background:#151515; border:1px solid #262626; border-radius:8px; padding:4px; }
QMenu::item { padding:7px 20px 7px 8px; border-radius:6px; } QMenu::item:selected { background:#222222; }
QMenu::icon { padding-left:8px; }
QScrollBar:vertical { background:transparent; width:8px; }
QScrollBar::handle:vertical { background:#2e2e2e; border-radius:4px; min-height:30px; }
QScrollBar::add-line:vertical, QScrollBar::sub-line:vertical { height:0; }

QWidget#tabpanel { background:rgba(10,10,10,0.92); border-right:1px solid #1d1d1d; }
QWidget#tabpanelpop { background:#121212; }
QFrame#tabpop { background:#121212; border:1px solid #2c2c2c; }
QToolButton#logo { background:transparent; border-radius:8px; padding:0; }
QToolButton#logo:hover { background:#1f1f1f; }
QLabel#privchip { background:#2b1f3d; color:#d9c7ff; border-radius:10px; font-size:11px; font-weight:600; }
QMenu#burger { background:#121212; border:1px solid #262626; border-radius:16px; padding:10px; min-width:348px; menu-scrollable:1; }
QMenu#burger::item { padding:8px 14px 8px 10px; border-radius:8px; color:#e6e6e6; }
QMenu#burger::item:selected { background:#1f1f1f; color:#ffffff; }
QMenu#burger::separator { height:1px; background:#222222; margin:6px 8px; }
QMenu#lunasub { background:#121212; border:1px solid #262626; border-radius:14px; padding:8px; }
QMenu#lunasub::item { padding:6px 24px 6px 10px; border-radius:8px; color:#e6e6e6; }
QMenu#lunasub::item:selected { background:#1f1f1f; color:#ffffff; }
QMenu#lunasub::separator { height:1px; background:#222222; margin:6px 8px; }
QToolButton#menutile { background:#1a1a1a; border:1px solid #262626; border-radius:12px; color:#bdbdbd;
                       font-size:11px; padding:8px 2px 6px 2px; }
QToolButton#menutile:hover { background:#222222; border:1px solid #3a3a3a; color:#ffffff; }
QToolButton#menutile:checked { background:#232323; border:1px solid #5a5a5a; color:#ffffff; }
QToolButton#menutile:disabled { color:#555555; background:#151515; border:1px solid #1e1e1e; }
QMenu::separator { height:1px; background:#2a2a2a; margin:6px 6px; }
QWidget#menurow { background:transparent; }
QPushButton#menufoot { background:#1a1a1a; border:1px solid #262626; border-radius:10px; color:#dcdcdc; padding:8px 10px; }
QPushButton#menufoot:hover { background:#222222; border:1px solid #3a3a3a; color:#ffffff; }
QWidget#menurow QLabel { color:#e6e6e6; }
QToolButton#menuchip { background:transparent; color:#cfcfcf; border-radius:6px; padding:4px 8px; }
QToolButton#menuchip:hover { background:#2a2a2a; color:#ffffff; }
QToolButton#menuchip:checked { background:#3a4a6b; color:#ffffff; }
QFrame#vsep { background:#2f2f2f; }
QFrame#mcard { background:#181818; border:1px solid #262626; border-radius:14px; }
QFrame#mcard:hover { border:1px solid #3a3a3a; }
QLabel#micon { background:#232323; border-radius:10px; }
QFrame#mrow { background:#1d1d1d; border-radius:10px; }
QListWidget#histlist { background:transparent; border:none; outline:0; }
QListWidget#histlist::item { border-radius:8px; padding:2px 6px; color:#dcdcdc; }
QListWidget#histlist::item:hover { background:#1f1f1f; }
QListWidget#histlist::item:selected { background:#2b2b2b; color:#ffffff; }
QTreeWidget#vtabs { background:transparent; border:none; color:#c9c9c9; outline:0; font-size:13px; show-decoration-selected:0; }
QTreeWidget#vtabs::item { height:30px; border-radius:8px; padding-left:2px; }
QTreeWidget#vtabs::item:hover { background:#1c1c1c; color:#ffffff; }
QTreeWidget#vtabs::item:selected { background:#1f1f1f; color:#f2f2f2; }
QTreeWidget#vtabs::item:selected { border-top-left-radius:0; border-bottom-left-radius:0; }
QTreeWidget#vtabs::branch:selected { background:#1f1f1f; border-top-left-radius:8px; border-bottom-left-radius:8px; }   /* zaznaczona jest zawsze karta (bez strzałki), więc pigułka obejmuje też margines */
QFrame#notice { background:#1b1b1b; border-bottom:1px solid #2a2a2a; }
QPushButton#primary { background:#ececec; color:#111111; font-weight:600; }
QPushButton#primary:hover { background:#ffffff; }
QPushButton:disabled { color:#5c5c5c; }
QPushButton#primary:disabled { background:#2a2a2a; color:#6a6a6a; }
QSplitter#split { background:#0d0d0d; }
QFrame#splitside { background:#141414; border:1px solid #222222; border-radius:12px; }
QFrame#splitside[active="true"] { border:1px solid #4a4a4a; }
QWidget#splithead { background:transparent; }
QLabel#splittitle { color:#6f6f6f; font-size:12px; }
QFrame#splitside[active="true"] QLabel#splittitle { color:#e6e6e6; }
QToolButton#splitbtn { background:transparent; border-radius:6px; padding:0; }
QToolButton#splitbtn:hover { background:#232323; }
QLineEdit#splitaddr { background:#1a1a1a; border:1px solid #2a2a2a; border-radius:16px; padding:6px 14px; color:#dcdcdc; }
QLineEdit#splitaddr:focus { border:1px solid #4a4a4a; }
QListWidget#splitlist { background:transparent; border:none; outline:0; color:#c9c9c9; }
QListWidget#splitlist::item { border-radius:8px; padding:6px 8px; }
QListWidget#splitlist::item:hover { background:#1c1c1c; color:#ffffff; }
"#;
pub const _FF: &str = r#"Gecko/20100101 Firefox/158.0"#;
pub const FIREFOX_UA: &str = r#"Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:158.0) Gecko/20100101 Firefox/158.0"#;
pub const DICT_URL: &str = r#"https://redirector.gvt1.com/edgedl/chrome/dict/"#;
pub const PW_JS: &str = r#"(function(){
 if (window.__lunaPw) return; window.__lunaPw = 1; var K = "%K%", last = 0;
 function grab(root){
   var now = Date.now(); if (now - last < 800) return;
   root = root || document;
   var pws = [].slice.call(root.querySelectorAll('input[type=password]')).filter(function(p){return p.value;});
   var inputs = [].slice.call(root.querySelectorAll('input'));
   function isUser(x){var t=(x.type||'text').toLowerCase(); return (t=='text'||t=='email'||t=='tel') && x.value;}
   if (!pws.length) {   // logowanie dwuetapowe (np. Google): najpierw tylko login
     var u0 = inputs.filter(isUser)[0];
     if (u0 && /mail|user|login|identifier|konto/i.test((u0.name||'')+(u0.id||'')+(u0.autocomplete||'')+(u0.type||'')))
       console.log(K + JSON.stringify({u:u0.value, p:''}));
     return;
   }
   // zmiana hasła (stare, nowe, powtórzone): zapisujemy nowe
   var np = pws.length >= 3 ? pws[1] : (pws.length === 2 && pws[0].value !== pws[1].value ? pws[1] : pws[0]);
   last = now; var pw = pws[0], idx = inputs.indexOf(pw), user = '';
   for (var i = idx - 1; i >= 0; i--) if (isUser(inputs[i])) { user = inputs[i].value; break; }
   if (!user) { var u = document.querySelector('input[autocomplete=username],input[type=email]'); if (u) user = u.value || ''; }
   console.log(K + JSON.stringify({u:user, p:np.value, n:pws.length}));
 }
 document.addEventListener('submit', function(e){ grab(e.target); }, true);
 document.addEventListener('click', function(e){
   var b = e.target.closest && e.target.closest('button,input[type=submit],[role=button]');
   if (b) setTimeout(function(){ grab(b.form || null); }, 0); }, true);
 document.addEventListener('keydown', function(e){
   if (e.key === 'Enter' && e.target && e.target.tagName === 'INPUT') grab(e.target.form || null); }, true);
})();"#;
/// Działa w świecie strony, więc nie zna klucza sesji: token oddaje zdarzeniem o losowej nazwie skryptowi `DDG_IN_JS`.
pub const DDG_JS: &str = r#"(function(){
 if (!/(^|\.)duckduckgo\.com$/.test(location.hostname) || window.__lunaDdg) return; window.__lunaDdg = 1; var D = document, C = CustomEvent;
 function seen(url, auth){ if (auth && /quack\.duckduckgo\.com\/api\/email\/addresses/.test(String(url)) && /^Bearer /i.test(auth))
   D.dispatchEvent(new C("%E%d", {detail: auth.slice(7)})); }
 var f = window.fetch; if (f) window.fetch = function(input, init){
   try { var h = (init && init.headers) || (input && input.headers), a = '';
     if (h) a = h.get ? h.get('Authorization') : (h.Authorization || h.authorization || '');
     seen(input && input.url || input, a); } catch (e) {}
   return f.apply(this, arguments); };
 var o = XMLHttpRequest.prototype.open, s = XMLHttpRequest.prototype.setRequestHeader;
 XMLHttpRequest.prototype.open = function(m, u){ this.__lunaU = u; return o.apply(this, arguments); };
 XMLHttpRequest.prototype.setRequestHeader = function(k, v){
   if (/^authorization$/i.test(k)) seen(this.__lunaU, v); return s.apply(this, arguments); };
})();"#;
pub const FILL_JS: &str = r#"(function(u, p){
 var pw = [].slice.call(document.querySelectorAll('input[type=password]')).filter(function(x){return x.offsetParent !== null;})[0];
 function set(el, v){ if (!el || v === null) return; el.focus(); el.value = v;
   el.dispatchEvent(new Event('input', {bubbles:true})); el.dispatchEvent(new Event('change', {bubbles:true})); }
 var inputs = [].slice.call(document.querySelectorAll('input')), user = null;
 if (pw) { for (var i = inputs.indexOf(pw) - 1; i >= 0; i--) { var t = (inputs[i].type||'text').toLowerCase();
   if ((t=='text'||t=='email'||t=='tel') && inputs[i].offsetParent !== null) { user = inputs[i]; break; } } }
 if (!user) user = document.querySelector('input[autocomplete=username],input[type=email]');
 if (u !== null) set(user, u); if (p !== null && pw) set(pw, p);
 return !!pw || !!user;
})(%U%, %P%)"#;
pub const GEN_FILL_JS: &str = r#"(function(p){
 var all = [].slice.call(document.querySelectorAll('input[type=password]')).filter(function(x){return x.offsetParent !== null;});
 all.forEach(function(el){ el.focus(); el.value = p;
   el.dispatchEvent(new Event('input', {bubbles:true})); el.dispatchEvent(new Event('change', {bubbles:true})); });
 return all.length;
})(%P%)"#;
pub const EMAIL_FILL_JS: &str = r#"(function(v){
 var a = document.activeElement, el = (a && a.tagName === 'INPUT' && /email|text/.test(a.type||'text')) ? a :
   document.querySelector('input[type=email],input[autocomplete=email],input[name*=mail i]');
 if (!el) return false; el.focus(); el.value = v;
 el.dispatchEvent(new Event('input', {bubbles:true})); el.dispatchEvent(new Event('change', {bubbles:true})); return true;
})(%V%)"#;
pub const ERROR_PAGE_CSS: &str = r#":root{color-scheme:dark}
html,body{margin:0;height:100%;background:#111111;color:#ececec;font-family:"Inter","Segoe UI","Roboto","Noto Sans",sans-serif}
body{display:flex;align-items:center;justify-content:center}
.w{max-width:500px;padding:32px;text-align:center;animation:in .22s ease-out}
@keyframes in{from{opacity:0;transform:translateY(6px)}to{opacity:1;transform:none}}
.i{width:64px;height:64px;margin:0 auto 22px;border-radius:32px;background:#161616;border:1px solid #262626;
display:flex;align-items:center;justify-content:center;color:#c9c9c9}
.i svg{width:28px;height:28px}
h1{font-family:"Playfair Display","Playfair","Georgia","Times New Roman",serif;font-weight:500;font-size:28px;margin:0 0 12px}
p{margin:0 auto;color:#9a9a9a;font-size:14.5px;line-height:1.65}
.d{margin-top:14px;color:#5f5f5f;font-size:12px;word-break:break-all}
.b{margin-top:26px;display:flex;gap:10px;justify-content:center}
button{font:inherit;font-size:14px;font-weight:600;border-radius:18px;padding:9px 20px;cursor:pointer;border:1px solid #2d2d2d;
background:#1b1b1b;color:#ececec;transition:background .15s}
button:hover{background:#232323}
button.p{background:#ececec;color:#111111;border-color:#ececec}
button.p:hover{background:#ffffff}
button:focus-visible{outline:2px solid #6a6a6a;outline-offset:2px}"#;
pub const SCROLL_SYNC_JS: &str = r#"(function(){
const K = %K%;
if (window.__lunaSS) { window.__lunaSS.on = true; return; }
const st = window.__lunaSS = {on: true, lock: 0, raf: 0};
const el = () => document.scrollingElement || document.documentElement;
addEventListener('scroll', () => {
  if (!st.on || Date.now() - st.lock < 150 || st.raf) return;
  st.raf = requestAnimationFrame(() => { st.raf = 0; const e = el(), m = e.scrollHeight - innerHeight;
    console.log(K + 'scroll:' + (m > 0 ? e.scrollTop / m : 0).toFixed(5)); });
}, {passive: true});
st.set = r => { st.lock = Date.now(); const e = el(); e.scrollTop = Math.round(r * (e.scrollHeight - innerHeight)); };
})();"#;
pub const SCROLL_SYNC_OFF_JS: &str = r#"window.__lunaSS && (window.__lunaSS.on = false);"#;
pub const WIDGET_MIME: &str = r#"application/x-luna-widget"#;
pub const TAB_MIME: &str = r#"application/x-luna-tab"#;
pub const SOUND_VER: &str = r#"3"#;
pub const TAB_JS_INFO: &str = r#"(function(){var m=navigator.mediaSession&&navigator.mediaSession.metadata;var e=[].slice.call(document.querySelectorAll('video,audio'));return JSON.stringify({t:m?m.title:'',a:m?m.artist:'',playing:e.some(function(x){return !x.paused&&!x.ended;}),n:e.length});})()"#;
pub const TAB_JS_TOGGLE: &str = r#"(function(){var e=[].slice.call(document.querySelectorAll('video,audio'));var p=e.filter(function(x){return !x.paused&&!x.ended;});if(p.length){p.forEach(function(x){x.pause();});}else if(e.length){e[0].play();}})()"#;
pub const SECRET_CLIP_MS: i64 = 300000;
pub const ROW_SUB: i64 = 257;
pub const ROW_SIDE: i64 = 258;
pub const ROW_HEAD: i64 = 259;
pub const ROW_PROG: i64 = 260;
pub const ROW_INDENT: i64 = 261;
pub const SHOT_FIXED_JS: &str = r#"(function(on){ // ukrycie pływających nagłówków przy sklejaniu całej strony (od drugiego kadru)
  if (on) { window.__lunaFixed = [];
    for (const e of document.querySelectorAll('body *')) { const p = getComputedStyle(e).position;
      if (p === 'fixed' || p === 'sticky') { window.__lunaFixed.push([e, e.style.visibility]); e.style.visibility = 'hidden'; } } }
  else { for (const [e, v] of (window.__lunaFixed || [])) e.style.visibility = v; window.__lunaFixed = []; }
})(%ON%)"#;
pub const PIP_FIND_JS: &str = r#"(function(){ // największy film na stronie: pauza w karcie, zaznaczenie (do wznowienia), czas i adres
  const vs = [...document.querySelectorAll('video')].filter(v => v.readyState > 0 || v.currentSrc)
    .sort((a, b) => b.clientWidth * b.clientHeight - a.clientWidth * a.clientHeight);
  const v = vs[0]; if (!v) return null;
  const t = v.currentTime || 0; v.pause(); v.setAttribute('data-luna-pip', '1');
  return JSON.stringify({t: t, url: location.href, title: document.title});
})()"#;
pub const PIP_FIT_JS: &str = r#"(function(t){ // okienko: sam film na czarnym tle, od zadanego momentu
  let n = 0;
  const go = () => {
    const v = [...document.querySelectorAll('video')].sort((a, b) => b.clientWidth * b.clientHeight - a.clientWidth * a.clientHeight)[0];
    if (!v) { if (++n < 40) setTimeout(go, 400); return; }
    for (let e = v.parentElement; e; e = e.parentElement)
      for (const p of ['transform', 'filter', 'contain', 'perspective']) e.style.setProperty(p, 'none', 'important');
    v.style.cssText += ';position:fixed!important;inset:0!important;width:100vw!important;height:100vh!important;' +
      'max-width:none!important;max-height:none!important;z-index:2147483647!important;background:#000!important;object-fit:contain!important';
    const ov = document.createElement('div'); ov.style.cssText = 'position:fixed;inset:0;background:#000;z-index:2147483646';
    document.body.appendChild(ov); document.documentElement.style.overflow = 'hidden';
    if (t > 0 && Math.abs(v.currentTime - t) > 2) v.currentTime = t;
    v.play().catch(() => {}); window.__lunaV = v;
  };
  go();
})(%T%)"#;
pub const PIP_YT_HTML: &str = r#"<!doctype html><html><body style="margin:0;background:#000;overflow:hidden">
<iframe id="f" src="https://www.youtube.com/embed/%ID%?start=%T%&autoplay=1&enablejsapi=1&origin=https://luna.local"
 style="border:0;width:100vw;height:100vh" allow="autoplay; encrypted-media; fullscreen"></iframe>
<script>window.__t = -1;
addEventListener('message', e => { try { const d = JSON.parse(e.data); if (d.info && typeof d.info.currentTime === 'number') window.__t = d.info.currentTime; } catch (_) {} });
const f = document.getElementById('f');
f.addEventListener('load', () => { const s = () => f.contentWindow.postMessage(JSON.stringify({event: 'listening', id: 1, channel: 'widget'}), '*'); s(); setInterval(s, 2000); });
</script></body></html>"#;
pub const TR_COLLECT: &str = r#"(function(){
var S=window.__ltr||(window.__ltr={nodes:[],orig:[]});
var skip={SCRIPT:1,STYLE:1,NOSCRIPT:1,CODE:1,PRE:1,TEXTAREA:1,KBD:1,SAMP:1,VAR:1,svg:1,SVG:1,MATH:1,IFRAME:1,INPUT:1,SELECT:1,OPTION:1};
var out=[],start=S.nodes.length,root=document.body;if(!root)return JSON.stringify({start:start,texts:[]});
var tw=document.createTreeWalker(root,NodeFilter.SHOW_TEXT,{acceptNode:function(n){
 var v=n.nodeValue;if(n.__lt||!v||v.length>4000||!/[A-Za-zÀ-ɏͰ-ӿ぀-ヿ一-鿿가-힯]/.test(v))return 2;
 for(var p=n.parentElement;p;p=p.parentElement){if(skip[p.tagName]||p.isContentEditable||p.getAttribute('translate')==='no'||(p.classList&&p.classList.contains('notranslate')))return 2;}
 return 1;}});
var n;while((n=tw.nextNode())&&out.length<2500){n.__lt=1;S.nodes.push(n);S.orig.push(n.nodeValue);out.push(n.nodeValue);}
return JSON.stringify({start:start,texts:out});})()"#;
pub const TR_APPLY: &str = r#"(function(d){var S=window.__ltr;if(!S)return;for(var i=0;i<d.t.length;i++){var n=S.nodes[d.s+i];if(n&&typeof d.t[i]==='string'&&n.nodeValue===S.orig[d.s+i])n.nodeValue=d.t[i];}})(%s)"#;
pub const TR_RESTORE: &str = r#"(function(){var S=window.__ltr;if(!S)return;for(var i=0;i<S.nodes.length;i++){var n=S.nodes[i];if(n){n.nodeValue=S.orig[i];n.__lt=0;}}window.__ltr=null;})()"#;
pub const TR_URL: &str = r#"https://translate.googleapis.com/translate_a/t?client=gtx&sl=auto&tl=%s"#;
pub const HL_CAPTURE: &str = r#"var LHL=window.__lhl||(window.__lhl={});
LHL.nodes=function(){var a=[];if(!document.body)return a;var w=document.createTreeWalker(document.body,NodeFilter.SHOW_TEXT,{acceptNode:function(n){var p=n.parentElement;if(!p)return 2;var t=p.tagName;return(t==='SCRIPT'||t==='STYLE'||t==='NOSCRIPT'||t==='TEXTAREA')?2:1}});var n;while(n=w.nextNode())a.push(n);return a};
LHL.wrap=function(r,id,color,note){var root=r.commonAncestorContainer;if(root.nodeType===3)root=root.parentNode;var nodes=[],it=document.createTreeWalker(root,NodeFilter.SHOW_TEXT),n;while(n=it.nextNode()){if(r.intersectsNode(n))nodes.push(n)}
 var sc=r.startContainer,so=r.startOffset,ec=r.endContainer,eo=r.endOffset;
 nodes.forEach(function(t){var s=(t===sc)?so:0,e=(t===ec)?eo:t.nodeValue.length;if(e<=s||!t.nodeValue.slice(s,e).length)return;var mid=t;if(s>0)mid=t.splitText(s);if(e-s<mid.nodeValue.length)mid.splitText(e-s);
  var m=document.createElement('mark');m.setAttribute('data-lhl',id);m.style.cssText='background:'+color+'!important;color:#111!important;border-radius:2px;padding:0;cursor:'+(note?'help':'auto');if(note)m.title=note;mid.parentNode.insertBefore(m,mid);m.appendChild(mid);});};
LHL.find=function(h){var nodes=LHL.nodes(),full='',idx=[];nodes.forEach(function(n){idx.push(full.length);full+=n.nodeValue});var pos=-1,from=0,best=-1;
 while((pos=full.indexOf(h.text,from))>=0){if(best<0)best=pos;if((h.prefix&&full.slice(Math.max(0,pos-h.prefix.length),pos)===h.prefix)||(h.suffix&&full.slice(pos+h.text.length,pos+h.text.length+h.suffix.length)===h.suffix)){best=pos;break}from=pos+1}
 if(best<0)return null;var a=best,b=best+h.text.length,r=document.createRange(),ok1=false,ok2=false;
 for(var i=0;i<nodes.length;i++){var st=idx[i],ln=nodes[i].nodeValue.length;if(!ok1&&a<st+ln){r.setStart(nodes[i],a-st);ok1=true}if(ok1&&b<=st+ln){r.setEnd(nodes[i],b-st);ok2=true;break}}return ok1&&ok2?r:null};
(function(color,note){var s=getSelection();if(!s||s.isCollapsed||!s.rangeCount)return '';var r=s.getRangeAt(0);
var nodes=LHL.nodes(),full='',a=-1,b=-1;for(var i=0;i<nodes.length;i++){var n=nodes[i];if(n===r.startContainer)a=full.length+r.startOffset;if(n===r.endContainer)b=full.length+r.endOffset;full+=n.nodeValue}
var text=(a>=0&&b>a)?full.slice(a,b):s.toString();if(!text.trim())return '';var id='h'+Date.now().toString(36)+Math.random().toString(36).slice(2,6);
var res={id:id,text:text,prefix:a>=0?full.slice(Math.max(0,a-40),a):'',suffix:b>=0?full.slice(b,b+40):''};LHL.wrap(r,id,color,note);s.removeAllRanges();return JSON.stringify(res)})(%s,%s)"#;
pub const HL_APPLY: &str = r#"var LHL=window.__lhl||(window.__lhl={});
LHL.nodes=function(){var a=[];if(!document.body)return a;var w=document.createTreeWalker(document.body,NodeFilter.SHOW_TEXT,{acceptNode:function(n){var p=n.parentElement;if(!p)return 2;var t=p.tagName;return(t==='SCRIPT'||t==='STYLE'||t==='NOSCRIPT'||t==='TEXTAREA')?2:1}});var n;while(n=w.nextNode())a.push(n);return a};
LHL.wrap=function(r,id,color,note){var root=r.commonAncestorContainer;if(root.nodeType===3)root=root.parentNode;var nodes=[],it=document.createTreeWalker(root,NodeFilter.SHOW_TEXT),n;while(n=it.nextNode()){if(r.intersectsNode(n))nodes.push(n)}
 var sc=r.startContainer,so=r.startOffset,ec=r.endContainer,eo=r.endOffset;
 nodes.forEach(function(t){var s=(t===sc)?so:0,e=(t===ec)?eo:t.nodeValue.length;if(e<=s||!t.nodeValue.slice(s,e).length)return;var mid=t;if(s>0)mid=t.splitText(s);if(e-s<mid.nodeValue.length)mid.splitText(e-s);
  var m=document.createElement('mark');m.setAttribute('data-lhl',id);m.style.cssText='background:'+color+'!important;color:#111!important;border-radius:2px;padding:0;cursor:'+(note?'help':'auto');if(note)m.title=note;mid.parentNode.insertBefore(m,mid);m.appendChild(mid);});};
LHL.find=function(h){var nodes=LHL.nodes(),full='',idx=[];nodes.forEach(function(n){idx.push(full.length);full+=n.nodeValue});var pos=-1,from=0,best=-1;
 while((pos=full.indexOf(h.text,from))>=0){if(best<0)best=pos;if((h.prefix&&full.slice(Math.max(0,pos-h.prefix.length),pos)===h.prefix)||(h.suffix&&full.slice(pos+h.text.length,pos+h.text.length+h.suffix.length)===h.suffix)){best=pos;break}from=pos+1}
 if(best<0)return null;var a=best,b=best+h.text.length,r=document.createRange(),ok1=false,ok2=false;
 for(var i=0;i<nodes.length;i++){var st=idx[i],ln=nodes[i].nodeValue.length;if(!ok1&&a<st+ln){r.setStart(nodes[i],a-st);ok1=true}if(ok1&&b<=st+ln){r.setEnd(nodes[i],b-st);ok2=true;break}}return ok1&&ok2?r:null};
(function(items){var n=0;items.forEach(function(h){if(document.querySelector('mark[data-lhl="'+h.id+'"]')){n++;return}var r=LHL.find(h);if(r){LHL.wrap(r,h.id,h.color,h.note);n++}});return n})(%s)"#;
pub const HL_REMOVE: &str = r#"(function(id){document.querySelectorAll('mark[data-lhl="'+id+'"]').forEach(function(m){var p=m.parentNode;while(m.firstChild)p.insertBefore(m.firstChild,m);p.removeChild(m);p.normalize()})})(%s)"#;
pub const HL_HOVER: &str = r#"(function(){var m=document.querySelectorAll('mark[data-lhl]:hover');return m.length?m[m.length-1].getAttribute('data-lhl'):''})()"#;
pub const ADDR_JS: &str = r#"(function(A,fill){var el=document.activeElement;var root=(el&&el.form)||document;
var map=[['email',/e-?mail/],['tel',/(^|\W)tel|phone|telefon|kom[oó]rk|mobile/],['postal',/postal|zip|kod.?poczt|post.?code/],
['city',/city|locality|address-level2|miasto|miejscowo|town/],['country',/country|kraj|pa[nń]stw/],['first',/given|first|fname|imi[eę](?!.*nazw)/],
['last',/family|last|lname|surname|nazwisk/],['line2',/address-line2|addr(ess)?.?2|lokal|mieszkani|apartment/],
['company',/organi[sz]ation|company|firma/],['street',/street|address-line1|addr(ess)?.?1|ulica|adres|address/]];
var n=0,kinds={};function seen(i,r){ // pole niewidoczne dla człowieka (przezroczyste, poza stroną, w zwiniętym pudełku) nie dostaje danych – strona nie wyłudzi telefonu ani e-maila
if(r.width<5||r.height<5||r.right+scrollX<=0||r.bottom+scrollY<=0||(i.checkVisibility&&!i.checkVisibility({opacityProperty:true,visibilityProperty:true})))return false;
for(var p=i.parentElement;p&&p!==document.body;p=p.parentElement){var q=p.getBoundingClientRect();if((q.width<5||q.height<5)&&getComputedStyle(p).overflow!=='visible')return false}return true}
root.querySelectorAll('input,select,textarea').forEach(function(i){var t=(i.type||'').toLowerCase();if(t==='hidden'||t==='password'||t==='checkbox'||t==='radio'||t==='submit'||i.disabled||i.readOnly)return;
var r=i.getBoundingClientRect();if(!r.width||!r.height||(i.tagName!=='SELECT'&&!seen(i,r)))return;var lab='';if(i.id){var l=document.querySelector('label[for="'+CSS.escape(i.id)+'"]');if(l)lab=l.textContent}if(!lab&&i.closest('label'))lab=i.closest('label').textContent;
var ac=(i.getAttribute('autocomplete')||'').toLowerCase().replace(/^(shipping|billing|section-\S+)\s+/g,'');var key=(ac+' '+(i.name||'')+' '+(i.id||'')+' '+(i.placeholder||'')+' '+(i.getAttribute('aria-label')||'')+' '+lab).toLowerCase();
var k=null;if(ac==='name')k='full';for(var j=0;!k&&j<map.length;j++){if(map[j][1].test(ac))k=map[j][0]}for(var j=0;!k&&j<map.length;j++){if(map[j][1].test(key))k=map[j][0]}
if(!k)return;kinds[k]=1;if(!fill||A[k]==null||A[k]==='')return;var v=String(A[k]);
if(i.tagName==='SELECT'){var o=Array.prototype.find.call(i.options,function(o){return o.value.toLowerCase()===v.toLowerCase()||o.text.trim().toLowerCase()===v.toLowerCase()});if(!o)return;i.value=o.value}
else{var d=Object.getOwnPropertyDescriptor(i.tagName==='TEXTAREA'?HTMLTextAreaElement.prototype:HTMLInputElement.prototype,'value');d.set.call(i,v)}
i.dispatchEvent(new Event('input',{bubbles:true}));i.dispatchEvent(new Event('change',{bubbles:true}));n++});
return JSON.stringify({filled:n,address:!!(kinds.street&&(kinds.postal||kinds.city)),kinds:Object.keys(kinds)})})(%s,%s)"#;
pub const FORM_JS: &str = r#"(function(){if(window.__lunaForm)return;window.__lunaForm=1;var K="%K%form:",top_=window===window.top,dirty=false,last='';
var cmap=[['cvc',/cc-csc|cvc|cvv|csc|security.?code|kod.?(zabezp|bezpiecz)/],['number',/cc-number|card.?(number|num|no)\b|cardnumber|ccnum|numer.?karty|nr.?karty/],
['month',/cc-exp-month|(exp|wa[zż]n).*(month|mies)|card.?month|\bmm\b(?!.*\b(yy|rr))/],['year',/cc-exp-year|(exp|wa[zż]n).*(year|rok)|card.?year/],
['exp',/cc-exp|expir|exp.?date|data.?wa[zż]|wa[zż]na|wa[zż]no|\bmm\s*\/\s*(yy|rr)/],['name',/cc-name|card.?holder|name.?on.?card|(posiadacz|w[lł]a[sś]ciciel|imi[eę]).*kart/]];
function lab(i){var t='';if(i.id){var l=document.querySelector('label[for="'+CSS.escape(i.id)+'"]');if(l)t=l.textContent}if(!t&&i.closest('label'))t=i.closest('label').textContent;return t.trim().replace(/\s+/g,' ')}
function ac(i){return (i.getAttribute('autocomplete')||'').toLowerCase().replace(/^(section-\S+\s+)?((shipping|billing)\s+)?/,'')}
function key(i){return (ac(i)+' '+(i.name||'')+' '+(i.id||'')+' '+(i.placeholder||'')+' '+(i.getAttribute('aria-label')||'')+' '+lab(i)).toLowerCase()}
function shown(i){var r=i.getBoundingClientRect();return r.width>0&&r.height>0&&!i.disabled}
function kind(i,m){var a=ac(i),k=key(i),j;if(a&&a!=='on'&&a!=='off')for(j=0;j<m.length;j++)if(m[j][1].test(a))return m[j][0];for(j=0;j<m.length;j++)if(m[j][1].test(k))return m[j][0];return null}
function fields(root){return [].slice.call(root.querySelectorAll('input,select')).filter(function(i){return !/^(hidden|checkbox|radio|submit|button|reset|image|file|range|color|search)$/.test((i.type||'').toLowerCase())&&shown(i)})}
function cards(root){var o={};fields(root).forEach(function(i){var k=kind(i,cmap);if(k&&!o[k])o[k]=i});return o.number&&(o.exp||o.month||o.cvc||ac(o.number)==='cc-number')?o:null}
var map=[['email',/e-?mail/],['tel',/(^|\W)tel|phone|telefon|kom[oó]rk|mobile/],['postal',/postal|zip|kod.?poczt|post.?code/],
['city',/city|locality|address-level2|miasto|miejscowo|town/],['country',/country|kraj|pa[nń]stw/],['first',/given|first|fname|imi[eę](?!.*nazw)/],
['last',/family|last|lname|surname|nazwisk/],['line2',/address-line2|addr(ess)?.?2|lokal|mieszkani|apartment/],
['company',/organi[sz]ation|company|firma/],['street',/street|address-line1|addr(ess)?.?1|ulica|adres|address/]];

var SKIP=/otp|one-time|jednoraz|captcha|kod.?(sms|weryf|autor)|verif|\bpin\b|pesel|iban|passw|has[lł]o|search|szuk|query|(^|\s)q(\s|$)/;
function say(d){console.log(K+JSON.stringify(d))}
function val(i){return i.tagName==='SELECT'?((i.selectedOptions[0]||{}).text||'').trim():String(i.value||'').trim()}
function plain(root){return fields(root).filter(function(i){return i.type!=='password'&&(i.name||i.id)&&ac(i)!=='off'&&!SKIP.test(key(i))&&!kind(i,cmap)})}
function card(root){var c=cards(root);if(!c)return false;var n=c.number.value.replace(/\D/g,''),m='',y='',e;
if(c.exp){e=c.exp.value.match(/\d+/g)||[];if(c.exp.type==='month'){y=e[0]||'';m=e[1]||''}else if(e.length===1){m=e[0].slice(0,2);y=e[0].slice(2)}else{m=e[0]||'';y=e[1]||''}}
if(c.month)m=(c.month.value.match(/\d+/)||val(c.month).match(/\d+/)||[''])[0];if(c.year)y=(c.year.value.match(/\d+/)||val(c.year).match(/\d+/)||[''])[0];
if(n.length>11)say({k:'card',number:n,month:m,year:y,name:c.name?c.name.value.trim():''});return true}
function addr(root){var a={},n=0;fields(root).forEach(function(i){if(i.type==='password'||kind(i,cmap))return;var k=ac(i)==='name'?'full':kind(i,map),v=val(i);if(k&&v&&!a[k]){a[k]=v;n++}});
if(!a.street||!(a.postal||a.city))return false;a.k='addr';say(a);return true}
function form(f){if(f.querySelector('input[type=password]'))return;var o=plain(f).filter(function(i){return val(i)}).slice(0,30).map(function(i){return {n:i.name||i.id,l:(lab(i)||i.getAttribute('aria-label')||i.placeholder||i.name||i.id).slice(0,60),v:val(i).slice(0,300)}});
if(o.length>1)say({k:'form',f:o})}
function grab(f,sent){if(!dirty)return;var root=f||document;if(card(root)||!top_)return;if(!addr(root)&&f&&sent)form(f)}
document.addEventListener('input',function(e){if(e.isTrusted)dirty=true},true);
document.addEventListener('submit',function(e){if(e.target&&e.target.querySelectorAll)grab(e.target,true)},true);
document.addEventListener('click',function(e){var b=e.isTrusted&&e.target.closest&&e.target.closest('button,input[type=submit],[role=button]');if(b&&dirty)setTimeout(function(){grab(b.form||null,false)},0)},true);
document.addEventListener('focusin',function(e){var i=e.target;if(!e.isTrusted||!i||!/^(INPUT|SELECT)$/.test(i.tagName))return;var root=i.form||document,c=cards(root);
if(c&&(i===c.number||i===c.exp||i===c.month||i===c.year||i===c.name)){window.__lunaCard=1;if(last!=='card'&&!c.number.value&&isSecureContext){last='card';say({k:'focus',t:'card'})}return}
if(top_&&i.form){var n=plain(i.form).filter(function(x){return x.tagName==='SELECT'||!x.value}).map(function(x){return x.name||x.id}),s=n.join('\n');if(n.length>1&&last!==s){last=s;say({k:'focus',t:'form',n:n.slice(0,60)})}}},true);
})();"#;
pub const CARD_FILL_JS: &str = r#"(function(A){if(!isSecureContext||(window!==window.top&&!window.__lunaCard))return 0;
var cmap=[['cvc',/cc-csc|cvc|cvv|csc|security.?code|kod.?(zabezp|bezpiecz)/],['number',/cc-number|card.?(number|num|no)\b|cardnumber|ccnum|numer.?karty|nr.?karty/],
['month',/cc-exp-month|(exp|wa[zż]n).*(month|mies)|card.?month|\bmm\b(?!.*\b(yy|rr))/],['year',/cc-exp-year|(exp|wa[zż]n).*(year|rok)|card.?year/],
['exp',/cc-exp|expir|exp.?date|data.?wa[zż]|wa[zż]na|wa[zż]no|\bmm\s*\/\s*(yy|rr)/],['name',/cc-name|card.?holder|name.?on.?card|(posiadacz|w[lł]a[sś]ciciel|imi[eę]).*kart/]];
function lab(i){var t='';if(i.id){var l=document.querySelector('label[for="'+CSS.escape(i.id)+'"]');if(l)t=l.textContent}if(!t&&i.closest('label'))t=i.closest('label').textContent;return t.trim().replace(/\s+/g,' ')}
function ac(i){return (i.getAttribute('autocomplete')||'').toLowerCase().replace(/^(section-\S+\s+)?((shipping|billing)\s+)?/,'')}
function key(i){return (ac(i)+' '+(i.name||'')+' '+(i.id||'')+' '+(i.placeholder||'')+' '+(i.getAttribute('aria-label')||'')+' '+lab(i)).toLowerCase()}
function shown(i){var r=i.getBoundingClientRect();return r.width>0&&r.height>0&&!i.disabled}
function kind(i,m){var a=ac(i),k=key(i),j;if(a&&a!=='on'&&a!=='off')for(j=0;j<m.length;j++)if(m[j][1].test(a))return m[j][0];for(j=0;j<m.length;j++)if(m[j][1].test(k))return m[j][0];return null}
function fields(root){return [].slice.call(root.querySelectorAll('input,select')).filter(function(i){return !/^(hidden|checkbox|radio|submit|button|reset|image|file|range|color|search)$/.test((i.type||'').toLowerCase())&&shown(i)})}
function cards(root){var o={};fields(root).forEach(function(i){var k=kind(i,cmap);if(k&&!o[k])o[k]=i});return o.number&&(o.exp||o.month||o.cvc||ac(o.number)==='cc-number')?o:null}
function put(i,v){var s=i.tagName==='SELECT';if(s){var n=parseInt(v,10),o=[].slice.call(i.options),w=String(v).toLowerCase(),h=o.filter(function(o){return o.value.toLowerCase()===w||o.text.trim().toLowerCase()===w})[0]||
(/^\d+$/.test(v)?o.filter(function(o){var a=parseInt(o.value,10),b=parseInt(o.text,10);return a===n||b===n||(n>99&&(a===+String(n).slice(-2)||b===+String(n).slice(-2)))})[0]:null);if(!h)return 0;i.value=h.value}
else Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set.call(i,v);
i.dispatchEvent(new Event('input',{bubbles:true}));i.dispatchEvent(new Event('change',{bubbles:true}));return 1}
var el=document.activeElement,c=cards((el&&el.form)||document)||cards(document);if(!c)return 0;var n=put(c.number,A.number),y2=A.year.slice(-2);
if(c.exp){var h=key(c.exp),four=/yyyy|rrrr/.test(h);n+=put(c.exp,c.exp.type==='month'?A.year+'-'+A.month:A.month+'/'+(four?A.year:y2))}
if(c.month)n+=put(c.month,A.month);if(c.year)n+=put(c.year,c.year.tagName!=='SELECT'&&(c.year.maxLength===2||/\b(yy|rr)\b/.test(key(c.year)))?y2:A.year);
if(c.name&&A.name)n+=put(c.name,A.name);return n})(%s)"#;
pub const FORM_FILL_JS: &str = r#"(function(F){function put(i,v){var s=i.tagName==='SELECT';if(s){var n=parseInt(v,10),o=[].slice.call(i.options),w=String(v).toLowerCase(),h=o.filter(function(o){return o.value.toLowerCase()===w||o.text.trim().toLowerCase()===w})[0]||
(/^\d+$/.test(v)?o.filter(function(o){var a=parseInt(o.value,10),b=parseInt(o.text,10);return a===n||b===n||(n>99&&(a===+String(n).slice(-2)||b===+String(n).slice(-2)))})[0]:null);if(!h)return 0;i.value=h.value}
else Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set.call(i,v);
i.dispatchEvent(new Event('input',{bubbles:true}));i.dispatchEvent(new Event('change',{bubbles:true}));return 1}
var n=0,e=document.activeElement,r=(e&&e.form)||document;
F.forEach(function(f){var i=[].slice.call(r.querySelectorAll('input,select')).filter(function(i){return (i.name||i.id)===f.n&&!/^(hidden|password|file|checkbox|radio|submit)$/.test(i.type)})[0];
if(i&&(i.tagName==='SELECT'||!i.value))n+=put(i,f.v)});return n})(%s)"#;
pub const SB_JS: &str = r#"(function(segs,vid,key){var S=window.__lsb||(window.__lsb={});S.segs=segs;S.vid=vid;if(S.on)return;S.on=true;S.last=0;
document.addEventListener('timeupdate',function(e){var v=e.target;if(!(v instanceof HTMLMediaElement)||!S.segs.length)return;
var cur=new URLSearchParams(location.search).get('v')||(location.pathname.match(/\/(?:shorts|live)\/([\w-]{11})/)||[])[1];
if(cur!==S.vid)return;var t=v.currentTime;for(var i=0;i<S.segs.length;i++){var s=S.segs[i];if(t>=s[0]&&t<s[1]-0.4){
if(Date.now()-S.last<800)return;S.last=Date.now();v.currentTime=s[1];console.log(key+'sb:'+JSON.stringify({c:s[2],d:Math.round(s[1]-t)}));return}}},true)})(%s,%s,%s)"#;
pub const HOME_FOLDER: &str = r#"Ekran główny Luny"#;
pub const SPEED_JS: &str = r#"(function(r){var n=0;document.querySelectorAll('video,audio').forEach(function(v){v.playbackRate=r;n++});return n})(%s)"#;
pub const OTP_FILL_JS: &str = r#"(function(code,fill){var c=[].slice.call(document.querySelectorAll('input')).filter(function(i){
var t=(i.type||'').toLowerCase();if(t==='hidden'||t==='password'||t==='checkbox'||t==='radio'||i.disabled||i.readOnly)return false;var r=i.getBoundingClientRect();if(!r.width||!r.height)return false;
var ac=(i.getAttribute('autocomplete')||'').toLowerCase();var k=(i.name+' '+i.id+' '+(i.placeholder||'')+' '+(i.getAttribute('aria-label')||'')).toLowerCase();
return ac==='one-time-code'||/otp|totp|2fa|mfa|one.?time|verification.?code|auth.?code|security.?code|kod.?(weryf|jednoraz|uwierz|sms|z.?aplik)|(^|\s)code(\s|$)/.test(k)});
if(!c.length)return 0;if(!fill)return c.length;var i=c[0];var d=Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value');d.set.call(i,code);
i.dispatchEvent(new Event('input',{bubbles:true}));i.dispatchEvent(new Event('change',{bubbles:true}));i.focus();return 1})(%s,%s)"#;
pub const PICK_JS: &str = r#"(function(x,y,up){var L=window.__lpick||(window.__lpick={});var el=(x===null)?L.el:document.elementFromPoint(x,y);if(!el)return '';
for(var i=0;i<up&&el.parentElement&&el.parentElement!==document.body&&el.parentElement!==document.documentElement;i++)el=el.parentElement;L.el=el;
function okc(c){return /^[a-zA-Z][\w-]{1,40}$/.test(c)&&!/\d{4,}/.test(c)&&!/^(css|sc|jsx|svelte|ng)-/.test(c)}
function part(e){if(e.id&&/^[a-zA-Z][\w-]{1,40}$/.test(e.id)&&!/\d{3,}/.test(e.id))return '#'+CSS.escape(e.id);var s=e.tagName.toLowerCase();
var c=[].filter.call(e.classList,okc).slice(0,3);if(c.length)s+='.'+c.map(function(z){return CSS.escape(z)}).join('.');return s}
function sel(e){var path=[],n=e;for(var i=0;i<5&&n&&n.nodeType===1&&n!==document.body&&n!==document.documentElement;i++){var p=part(n);path.unshift(p);
var s=path.join(' > ');try{var m=document.querySelectorAll(s);if(m.length===1&&m[0]===e)return s}catch(z){}if(p[0]==='#')break;n=n.parentElement}
var s=path.join(' > ');try{var m=document.querySelectorAll(s);if(m.length<=4)return s}catch(z){}var t=e,k=1;while((t=t.previousElementSibling))if(t.tagName===e.tagName)k++;
path[path.length-1]+=':nth-of-type('+k+')';return path.join(' > ')}
var o=L.ov||(L.ov=document.createElement('div'));o.style.cssText='position:fixed;z-index:2147483647;pointer-events:none;background:rgba(255,92,92,.22);outline:2px solid #ff5c5c;border-radius:3px';
var r=el.getBoundingClientRect();o.style.left=r.left+'px';o.style.top=r.top+'px';o.style.width=r.width+'px';o.style.height=r.height+'px';(document.body||document.documentElement).appendChild(o);
var s=sel(el),n=1;try{n=document.querySelectorAll(s).length}catch(z){}return JSON.stringify({sel:s,w:Math.round(r.width),h:Math.round(r.height),n:n})})(%s,%d)"#;
pub const PICK_CANCEL_JS: &str = r#"(function(){var L=window.__lpick;if(L&&L.ov&&L.ov.parentNode)L.ov.parentNode.removeChild(L.ov)})()"#;
pub const PICK_HIDE_JS: &str = r#"(function(s){try{document.querySelectorAll(s).forEach(function(e){e.style.setProperty('display','none','important')})}catch(z){}
var L=window.__lpick;if(L&&L.ov&&L.ov.parentNode)L.ov.parentNode.removeChild(L.ov)})(%s)"#;
pub const PEEK_JS: &str = r#"document.addEventListener('click',function(e){if(!e.shiftKey||e.button!==0||e.ctrlKey||e.altKey||e.metaKey)return;
var a=e.target&&e.target.closest&&e.target.closest('a[href]');if(!a||!/^https?:/.test(a.href))return;e.preventDefault();e.stopImmediatePropagation();
console.log('%K%peek:'+a.href)},true);"#;
pub const PRIVATE: &str = r#"__prywatne__"#;
pub const PRIVACY_URL: &str = r#"https://z4k0lzakol.github.io/Luna/privacy.html"#;
pub const TERMS_URL: &str = r#"https://z4k0lzakol.github.io/Luna/regulamin.html"#;
pub const LICENSES_URL: &str = r#"https://z4k0lzakol.github.io/Luna/licencje.html"#;
pub const READER_JS: &str = r#"(function(){
const K = %K%, P = %P%, ID = '__luna_reader';
const say = o => console.log(K + 'reader:' + JSON.stringify(o));
const old = document.getElementById(ID);
if (old && old.__close) { old.__close(); return 'off'; }
const BAD = /comment|share|social|related|promo|advert|sponsor|sidebar|newsletter|subscribe|cookie|consent|footer|navbar|nav-|menu|banner|popup|modal|breadcrumb|recommend|outbrain|taboola|paywall|toolbar/i;
const tl = e => ((e.innerText || e.textContent || '').replace(/\s+/g, ' ').trim()).length;
const cls = e => (e.id || '') + ' ' + (typeof e.className === 'string' ? e.className : '');
function pick() {
  const ab = document.querySelector('[itemprop="articleBody"]');
  if (ab && tl(ab) > 400) return ab;
  const arts = [...document.querySelectorAll('article')].filter(a => tl(a) > 400);
  if (arts.length === 1) return arts[0];
  const sc = new Map();
  for (const p of document.querySelectorAll('p, pre, blockquote')) {
    const t = (p.innerText || '').trim(); if (t.length < 60) continue;
    const s = 1 + Math.min(3, Math.floor(t.length / 100)) + (t.split(',').length - 1) * 0.3;
    let e = p.parentElement, k = 1;
    for (let d = 0; e && d < 3; d++, e = e.parentElement) {
      sc.set(e, (sc.get(e) || 0) + s * k * (BAD.test(cls(e)) ? 0.2 : 1)); k = d === 0 ? 0.5 : 0.33;
    }
  }
  let best = null, bs = 0;
  for (const [e, s] of sc) {
    const links = [...e.querySelectorAll('a')].reduce((n, a) => n + (a.innerText || '').length, 0);
    const v = s * (1 - Math.min(0.9, links / (tl(e) || 1)));
    if (v > bs) { bs = v; best = e; }
  }
  if (bs <= 8) {
    if (arts[0]) return arts[0];
    // stare strony bez <p> (tekst rozdzielony <br>): element z największą ilością własnego tekstu
    let top = null, tn = 0;
    for (const e of document.querySelectorAll('td, div, font, section, main, center, span')) {
      let n = 0;
      for (const ch of e.childNodes) if (ch.nodeType === 3) n += ch.textContent.trim().length;
      if (n > tn) { tn = n; top = e; }
    }
    return tn > 1000 ? top : null;
  }
  // treść podzielona na sekcje (np. dokumentacja): idziemy w górę, dopóki rodzic dokłada akapitów, a nie linków
  const ptext = e => [...e.querySelectorAll('p, pre, blockquote, li')].reduce((n, p) => n + (p.innerText || '').length, 0);
  const ldens = e => [...e.querySelectorAll('a')].reduce((n, a) => n + (a.innerText || '').length, 0) / (tl(e) || 1);
  let pb = ptext(best);
  for (let up = best.parentElement; up && up !== document.body && up !== document.documentElement; up = up.parentElement) {
    const pu = ptext(up);
    if (pu < pb * 1.25 || ldens(up) > 0.35 || BAD.test(cls(up))) break;
    best = up; pb = pu;
  }
  return best;
}
const src = pick();
if (!src) { say({state: 'none'}); return 'none'; }
const all = src.querySelectorAll('*');
if (all.length < 30000) for (const e of all) {      // ukryte elementy i leniwe obrazki – zaznaczamy na oryginale
  const cs = getComputedStyle(e);
  if (cs.display === 'none' || cs.visibility === 'hidden') e.setAttribute('data-luna-x', '1');
  else if (e.tagName === 'IMG') e.setAttribute('data-luna-src', e.currentSrc || e.src || e.dataset.src || e.dataset.lazySrc || '');
}
const c = src.cloneNode(true);
for (const e of all) { e.removeAttribute('data-luna-x'); e.removeAttribute('data-luna-src'); }
c.querySelectorAll('[data-luna-x],script,style,noscript,iframe,form,button,input,select,textarea,nav,aside,footer,object,embed,canvas,dialog,[role="navigation"],[role="complementary"],[aria-hidden="true"]').forEach(e => e.remove());
c.querySelectorAll('*').forEach(e => { if (BAD.test(cls(e)) && (e.textContent || '').length < 1500) e.remove(); });
c.querySelectorAll('svg').forEach(e => { if (!e.closest('figure')) e.remove(); });
const KEEP = {A: ['href'], IMG: ['alt'], TD: ['colspan', 'rowspan'], TH: ['colspan', 'rowspan']};
for (const e of [c, ...c.querySelectorAll('*')]) {
  const s = e.getAttribute('data-luna-src'), h = e.getAttribute('href');
  for (const a of [...e.attributes]) if (!(KEEP[e.tagName] || []).includes(a.name)) e.removeAttribute(a.name);
  if (e.tagName === 'IMG') { if (s) e.setAttribute('src', s); else e.remove(); }
  if (e.tagName === 'A' && h) { try { e.setAttribute('href', new URL(h, location.href).href); } catch (_) {} e.setAttribute('target', '_blank'); }
}
c.querySelectorAll('div, span, section, p').forEach(e => { if (!e.textContent.trim() && !e.querySelector('img, video, picture')) e.remove(); });
const meta = n => (document.querySelector(`meta[property="${n}"], meta[name="${n}"]`) || {}).content || '';
let title = (meta('og:title') || document.title || '').trim();
for (const h of document.querySelectorAll('h1')) {   // nagłówek strony zamiast tytułu z dopiskiem („– Wikipedia, wolna…”)
  const t = (h.textContent || '').replace(/\[[^\]]*\]/g, '').replace(/\s+/g, ' ').trim();   // bez „[edytuj]”
  if (t.length > 2 && t.length < 200 && (!title || title.includes(t))) { title = t; break; }
}
const h1 = c.querySelector('h1');
if (h1 && title && (title.includes(h1.textContent.trim()) || h1.textContent.trim().includes(title))) h1.remove();
const words = (c.textContent.match(/\S+/g) || []).length;
const site = meta('og:site_name') || location.hostname.replace(/^www\./, '');
const author = meta('author');

const host = document.createElement('div'); host.id = ID;
host.style.cssText = 'all:initial !important;position:fixed !important;inset:0 !important;z-index:2147483647 !important;';
const root = host.attachShadow({mode: 'closed'});
const css = `
.wrap{position:fixed;inset:0;overflow:auto;background:#0b0b0b;color:#d4d4d4;font-size:var(--s);line-height:1.72;font-family:var(--f);
  scrollbar-color:#333 transparent;outline:none;-webkit-font-smoothing:antialiased}
.doc{max-width:var(--w);margin:0 auto;padding:76px 28px 140px;box-sizing:border-box}
.meta{color:#7c7c7c;font:13px/1.5 'Segoe UI',system-ui,sans-serif;margin:0 0 14px;letter-spacing:.02em}
h1.t{font-size:1.85em;line-height:1.22;color:#f2f2f2;margin:0 0 30px;font-weight:700}
.body h1,.body h2,.body h3,.body h4,.body h5{color:#ececec;line-height:1.3;margin:1.6em 0 .6em}
.body h1{font-size:1.5em}.body h2{font-size:1.3em}.body h3{font-size:1.12em}
.body p{margin:0 0 1.1em}
.body a{color:#8ab4ff;text-decoration:none;border-bottom:1px solid rgba(138,180,255,.3)}
.body a:hover{border-bottom-color:#8ab4ff}
.body img,.body video,.body picture{max-width:100%;height:auto;border-radius:10px;display:block;margin:1.3em auto}
.body figure{margin:1.4em 0}.body figcaption{color:#8a8a8a;font-size:.8em;text-align:center;margin-top:-.6em}
.body blockquote{border-left:3px solid #343434;margin:1.3em 0;padding:.1em 0 .1em 1.1em;color:#bcbcbc}
.body pre,.body code{font-family:'Cascadia Mono',Consolas,monospace;font-size:.84em;background:#161616;border-radius:6px}
.body code{padding:.1em .35em}.body pre{padding:14px 16px;overflow:auto}.body pre code{padding:0;background:none}
.body table{border-collapse:collapse;width:100%;font-size:.88em;margin:1.2em 0}
.body td,.body th{border:1px solid #262626;padding:6px 9px;text-align:left}
.body ul,.body ol{padding-left:1.4em}.body li{margin:.3em 0}.body hr{border:none;border-top:1px solid #262626;margin:2em 0}
.bar{position:fixed;top:14px;right:22px;display:flex;gap:2px;background:rgba(20,20,20,.94);border:1px solid #262626;border-radius:12px;padding:4px}
.bar button{all:unset;width:32px;height:32px;display:grid;place-items:center;border-radius:8px;cursor:pointer;color:#b8b8b8}
.bar button:hover{background:#262626;color:#fff}
.bar svg{width:18px;height:18px;stroke:currentColor;fill:none;stroke-width:1.8;stroke-linecap:round;stroke-linejoin:round}
.sep{width:1px;background:#2a2a2a;margin:6px 3px}`;
try { const sh = new CSSStyleSheet(); sh.replaceSync(css); root.adoptedStyleSheets = [sh]; }
catch (_) { const st = document.createElement('style'); st.textContent = css; root.appendChild(st); }
const el = (tag, cl, txt) => { const e = document.createElement(tag); if (cl) e.className = cl; if (txt) e.textContent = txt; return e; };
const wrap = el('div', 'wrap'); wrap.tabIndex = -1;
const bar = el('div', 'bar'), doc = el('article', 'doc');
const prefs = {size: +P.size || 19, serif: P.serif !== false, width: +P.width || 720};
const apply = () => {
  wrap.style.setProperty('--s', prefs.size + 'px'); wrap.style.setProperty('--w', prefs.width + 'px');
  wrap.style.setProperty('--f', prefs.serif ? "Georgia,'Times New Roman',serif" : "'Segoe UI',system-ui,sans-serif");
};
const btn = (d, tip, fn) => {
  const b = el('button'); b.title = tip;
  const s = document.createElementNS('http://www.w3.org/2000/svg', 'svg'); s.setAttribute('viewBox', '0 0 24 24');
  const p = document.createElementNS('http://www.w3.org/2000/svg', 'path'); p.setAttribute('d', d); s.appendChild(p); b.appendChild(s);
  b.addEventListener('click', ev => { ev.stopPropagation(); fn(); }); bar.appendChild(b);
};
const save = () => { apply(); say({state: 'on', prefs}); };
btn('M3 18 8 7l5 11M5 14h6M16 12h5', 'Mniejsza czcionka', () => { prefs.size = Math.max(14, prefs.size - 1); save(); });
btn('M3 18 8 7l5 11M5 14h6M16 12h5M18.5 9.5v5', 'Większa czcionka', () => { prefs.size = Math.min(30, prefs.size + 1); save(); });
btn('M5 7V5h14v2M12 5v14M9 19h6', 'Czcionka szeryfowa / bezszeryfowa', () => { prefs.serif = !prefs.serif; save(); });
btn('M4 12h16M7 9l-3 3 3 3M17 9l3 3-3 3', 'Szerokość tekstu', () => {
  const W = [600, 720, 880, 1040]; prefs.width = W[(W.indexOf(prefs.width) + 1) % W.length] || 720; save(); });
bar.appendChild(el('div', 'sep'));
btn('M6 6l12 12M18 6 6 18', 'Zamknij tryb czytania (Esc)', () => close());
const m = [site, author, words ? Math.max(1, Math.round(words / 200)) + ' min czytania' : ''].filter(Boolean).join('  ·  ');
doc.appendChild(el('div', 'meta', m)); if (title) doc.appendChild(el('h1', 't', title));
const body = el('div', 'body'); body.appendChild(c); doc.appendChild(body);
wrap.appendChild(doc); root.appendChild(wrap); root.appendChild(bar);
const de = document.documentElement, bd = document.body, ov = [de.style.overflow, bd ? bd.style.overflow : ''];
const key = ev => { if (ev.key === 'Escape') { ev.preventDefault(); ev.stopPropagation(); close(); } };
function close() {
  window.removeEventListener('keydown', key, true); host.remove();
  de.style.overflow = ov[0]; if (bd) bd.style.overflow = ov[1]; say({state: 'off'});
}
host.__close = close; apply();
de.appendChild(host); de.style.overflow = 'hidden'; if (bd) bd.style.overflow = 'hidden';
window.addEventListener('keydown', key, true); wrap.focus({preventScroll: true});
say({state: 'on'});
return 'on';
})()"#;
pub const PAGE_TEXT_JS: &str = r#"(function(){var m=document.querySelector('article')||document.querySelector('main,[role=main]')||document.body;
var t=(m&&m.innerText||'').replace(/\n{3,}/g,'\n\n').trim();if(t.length<400&&document.body)t=document.body.innerText.replace(/\n{3,}/g,'\n\n').trim();
return JSON.stringify({title:document.title,url:location.href,text:t.slice(0,%d)})})()"#;
pub const CHAT_INPUT_JS: &str = r#"(function(){var c=[].slice.call(document.querySelectorAll('textarea,[contenteditable="true"],[contenteditable=""]')).filter(function(e){
var r=e.getBoundingClientRect();return r.width>80&&r.height>10&&getComputedStyle(e).visibility!=='hidden'&&!e.disabled});
if(!c.length)return false;c.sort(function(a,b){return b.getBoundingClientRect().bottom-a.getBoundingClientRect().bottom});var e=c[0];e.focus();
try{if(e.tagName==='TEXTAREA'){e.setSelectionRange(e.value.length,e.value.length)}else{var s=getSelection(),r=document.createRange();r.selectNodeContents(e);r.collapse(false);s.removeAllRanges();s.addRange(r)}}catch(x){}
return true})()"#;
pub const INSTALL_KEY: &str = r#"Software\Microsoft\Windows\CurrentVersion\Uninstall\{6F1B9C2E-3D4A-4E8B-9C7D-2A5E1F0B8C31}_is1"#;
pub const MSIX_APP_ID: &str = r#"Luna"#;
pub const PROGID: &str = r#"LunaHTML"#;
pub const BROWSER_KEY: &str = r#"Software\Clients\StartMenuInternet\Luna"#;
dane! {
    /// Dane `FONT_URLS` z luna.py.
    pub fn FONT_URLS() = r#"{"Inter.ttf": "https://raw.githubusercontent.com/google/fonts/main/ofl/inter/Inter%5Bopsz%2Cwght%5D.ttf", "PlayfairDisplay.ttf": "https://raw.githubusercontent.com/google/fonts/main/ofl/playfairdisplay/PlayfairDisplay%5Bwght%5D.ttf"}"#;
    /// Dane `ENGINES` z luna.py.
    pub fn ENGINES() = r#"{"Brave": "https://search.brave.com/search?q=", "Google": "https://www.google.com/search?q=", "DuckDuckGo": "https://duckduckgo.com/?q=", "Bing": "https://www.bing.com/search?q=", "Startpage": "https://www.startpage.com/sp/search?query=", "Ecosia": "https://www.ecosia.org/search?q=", "Qwant": "https://www.qwant.com/?q=", "Yahoo": "https://search.yahoo.com/search?p=", "Yandex": "https://yandex.com/search/?text=", "Perplexity": "https://www.perplexity.ai/search?q="}"#;
    /// Dane `CURRENT` z luna.py.
    pub fn CURRENT() = r#"["Brave"]"#;
    /// Dane `PROVIDERS` z luna.py.
    pub fn PROVIDERS() = r#"{"ChatGPT": "https://chatgpt.com", "Claude": "https://claude.ai/new", "Gemini": "https://gemini.google.com/app", "DeepSeek": "https://chat.deepseek.com"}"#;
    /// Dane `CAPTIONS` z luna.py.
    pub fn CAPTIONS() = r#"["Twoje ulubione strony – jak <u>aplikacje</u> na telefonie.", "Wszystko, czego potrzebujesz, w <u>jednym</u> miejscu.", "Mniej kart, więcej <u>spokoju</u>.", "Szybko, lekko i <u>po Twojemu</u>.", "Cisza w sieci. Tylko to, co <u>ważne</u>.", "Jedno kliknięcie dzieli Cię od <u>celu</u>.", "Niech seria <u>trwa</u>. Jeszcze jeden dzień.", "ChatGPT, Claude, Gemini i DeepSeek – <u>pod ręką</u>."]"#;
    /// Dane `DEFAULTS` z luna.py.
    pub fn DEFAULTS() = r#"[{"name": "Google", "url": "https://www.google.com"}, {"name": "YouTube", "url": "https://www.youtube.com"}, {"name": "Wikipedia", "url": "https://pl.wikipedia.org"}]"#;
    /// Dane `CATALOG` z luna.py.
    pub fn CATALOG() = r#"[["Google", "https://www.google.com"], ["YouTube", "https://www.youtube.com"], ["Gmail", "https://mail.google.com"], ["Mapy Google", "https://maps.google.com"], ["Wikipedia", "https://pl.wikipedia.org"], ["GitHub", "https://github.com"], ["Facebook", "https://www.facebook.com"], ["Instagram", "https://www.instagram.com"], ["X", "https://x.com"], ["Reddit", "https://www.reddit.com"], ["Netflix", "https://www.netflix.com"], ["Spotify", "https://open.spotify.com"], ["Allegro", "https://allegro.pl"], ["OLX", "https://www.olx.pl"], ["Onet", "https://www.onet.pl"], ["WP", "https://www.wp.pl"], ["ChatGPT", "https://chatgpt.com"], ["Claude", "https://claude.ai"]]"#;
    /// Dane `APPS` z luna.py.
    pub fn APPS() = r#"{"youtube": ["YouTube", "https://www.youtube.com/", "https://www.youtube.com/results?search_query={q}", "https://www.youtube.com/@{u}", "https://www.youtube.com/hashtag/{t}"], "ytmusic": ["YouTube Music", "https://music.youtube.com/", "https://music.youtube.com/search?q={q}", "", ""], "spotify": ["Spotify", "https://open.spotify.com/", "https://open.spotify.com/search/{p}", "", ""], "tiktok": ["TikTok", "https://www.tiktok.com/", "https://www.tiktok.com/search?q={q}", "https://www.tiktok.com/@{u}", "https://www.tiktok.com/tag/{t}"], "facebook": ["Facebook", "https://www.facebook.com/", "https://www.facebook.com/search/top?q={q}", "https://www.facebook.com/{u}", "https://www.facebook.com/hashtag/{t}"], "instagram": ["Instagram", "https://www.instagram.com/", "https://www.instagram.com/explore/search/keyword/?q={q}", "https://www.instagram.com/{u}/", "https://www.instagram.com/explore/tags/{t}/"], "x": ["X", "https://x.com/", "https://x.com/search?q={q}", "https://x.com/{u}", "https://x.com/hashtag/{t}"], "reddit": ["Reddit", "https://www.reddit.com/", "https://www.reddit.com/search/?q={q}", "https://www.reddit.com/user/{u}/", ""], "twitch": ["Twitch", "https://www.twitch.tv/", "https://www.twitch.tv/search?term={q}", "https://www.twitch.tv/{u}", ""], "soundcloud": ["SoundCloud", "https://soundcloud.com/", "https://soundcloud.com/search?q={q}", "https://soundcloud.com/{u}", ""], "pinterest": ["Pinterest", "https://www.pinterest.com/", "https://www.pinterest.com/search/pins/?q={q}", "", ""], "netflix": ["Netflix", "https://www.netflix.com/", "https://www.netflix.com/search?q={q}", "", ""], "linkedin": ["LinkedIn", "https://www.linkedin.com/", "https://www.linkedin.com/search/results/all/?keywords={q}", "", ""]}"#;
    /// Dane `APP_KEYWORDS` z luna.py.
    pub fn APP_KEYWORDS() = r#"{"yt": "youtube", "youtube": "youtube", "ytm": "ytmusic", "sp": "spotify", "spotify": "spotify", "tt": "tiktok", "tiktok": "tiktok", "fb": "facebook", "facebook": "facebook", "ig": "instagram", "insta": "instagram", "instagram": "instagram", "tw": "x", "twitter": "x", "rd": "reddit", "reddit": "reddit", "twitch": "twitch", "soundcloud": "soundcloud", "pinterest": "pinterest", "nf": "netflix", "netflix": "netflix", "linkedin": "linkedin"}"#;
    /// Dane `FOCUS` z luna.py.
    pub fn FOCUS() = r#"{"until": 0.0, "held": 0}"#;
    /// Dane `GOOGLE_SIGNIN_HOSTS` z luna.py.
    pub fn GOOGLE_SIGNIN_HOSTS() = r#"["accounts.google.com"]"#;
    /// Dane `BFCACHE` z luna.py.
    pub fn BFCACHE() = r#"{"on": false}"#;
    /// Dane `DICTS` z luna.py.
    pub fn DICTS() = r#"{"pl-PL": "pl-pl-3-0.bdic", "en-US": "en-us-10-1.bdic"}"#;
    /// Dane `SPELL` z luna.py.
    pub fn SPELL() = r#"{"on": true, "busy": false}"#;
    /// Dane `CONTAINER_COLORS` z luna.py.
    pub fn CONTAINER_COLORS() = r##"["#5b9bff", "#3ddc84", "#f0b232", "#ff5c5c", "#c77dff", "#2ec4b6"]"##;
    /// Dane `TRACKERS` z luna.py.
    pub fn TRACKERS() = r#"["2mdn.net", "adform.com", "adform.net", "adnxs.com", "adocean.pl", "adroll.com", "ads-twitter.com", "ads.linkedin.com", "ads.yahoo.com", "adsafeprotected.com", "adservice.google.com", "adsrvr.org", "amazon-adsystem.com", "analytics.tiktok.com", "bat.bing.com", "bidswitch.net", "casalemedia.com", "clarity.ms", "connect.facebook.net", "criteo.com", "criteo.net", "doubleclick.net", "doubleverify.com", "fullstory.com", "gemius.pl", "google-analytics.com", "googleadservices.com", "googlesyndication.com", "googletagmanager.com", "googletagservices.com", "hit.gemius.pl", "hotjar.com", "indexww.com", "lijit.com", "mc.yandex.ru", "media.net", "mgid.com", "mixpanel.com", "moatads.com", "mouseflow.com", "openx.net", "outbrain.com", "pagead2.googlesyndication.com", "pubmatic.com", "quantserve.com", "rubiconproject.com", "scorecardresearch.com", "segment.com", "segment.io", "sharethrough.com", "smartadserver.com", "sovrn.com", "static.ads-twitter.com", "taboola.com", "teads.tv", "yandex.ru/metrika", "yieldmo.com", "zemanta.com"]"#;
    /// Dane `DARK` z luna.py.
    pub fn DARK() = r#"{"on": false, "except": []}"#;
    /// Dane `ERROR_ICONS` z luna.py.
    pub fn ERROR_ICONS() = r#"{"offline": "<path d=\"M2 8.8a15 15 0 0 1 4.3-2.7\"/><path d=\"M10.4 5.1A15 15 0 0 1 22 8.8\"/><path d=\"M5 12.6a10 10 0 0 1 3.5-2.2\"/><path d=\"M15.3 10.3a10 10 0 0 1 3.7 2.3\"/><path d=\"M8.5 16.2a5 5 0 0 1 7 0\"/><path d=\"M12 20h.01\"/><path d=\"M3 3l18 18\"/>", "search": "<circle cx=\"11\" cy=\"11\" r=\"7\"/><path d=\"m20 20-3.8-3.8\"/><path d=\"M9.3 9.2a1.8 1.8 0 1 1 2.5 1.7c-.5.2-.8.6-.8 1.1\"/><path d=\"M11 14.2h.01\"/>", "plug": "<path d=\"M9 2v5\"/><path d=\"M15 2v5\"/><path d=\"M6 7h12v4a6 6 0 0 1-12 0z\"/><path d=\"M12 17v5\"/>", "clock": "<circle cx=\"12\" cy=\"12\" r=\"9\"/><path d=\"M12 7v5l3.2 2\"/>", "lock": "<rect x=\"5\" y=\"11\" width=\"14\" height=\"10\" rx=\"2\"/><path d=\"M8 11V7a4 4 0 0 1 8 0v4\"/><path d=\"M12 15v2.5\"/>", "shield": "<path d=\"M12 3 5 6v5c0 4.5 3 8.3 7 10 4-1.7 7-5.5 7-10V6z\"/><path d=\"m9.5 9.5 5 5\"/><path d=\"m14.5 9.5-5 5\"/>", "alert": "<circle cx=\"12\" cy=\"12\" r=\"9\"/><path d=\"M12 7.5V13\"/><path d=\"M12 16.5h.01\"/>", "crash": "<path d=\"M6 3h8l4 4v14H6z\"/><path d=\"M14 3v4h4\"/><path d=\"m9.5 12.5 5 5\"/><path d=\"m14.5 12.5-5 5\"/>"}"#;
    /// Dane `PERM_TEXT` z luna.py.
    pub fn PERM_TEXT() = r#"{"MediaAudioCapture": "mikrofonu", "MediaVideoCapture": "kamery", "MediaAudioVideoCapture": "kamery i mikrofonu", "DesktopVideoCapture": "udostępniania ekranu", "DesktopAudioVideoCapture": "udostępniania ekranu z dźwiękiem", "Notifications": "wysyłania powiadomień", "Geolocation": "Twojej lokalizacji", "ClipboardReadWrite": "schowka", "MouseLock": "przechwycenia kursora myszy", "LocalFontsAccess": "czcionek zainstalowanych w systemie"}"#;
    /// Dane `FROZEN` z luna.py.
    pub fn FROZEN() = r#"[false]"#;
    /// Dane `WMO` z luna.py.
    pub fn WMO() = r#"{"0": ["Bezchmurnie", "sun"], "1": ["Głównie słonecznie", "sun"], "2": ["Częściowe zachmurzenie", "partly"], "3": ["Pochmurno", "cloud"], "45": ["Mgła", "fog"], "48": ["Mgła szronowa", "fog"], "51": ["Lekka mżawka", "rain"], "53": ["Mżawka", "rain"], "55": ["Gęsta mżawka", "rain"], "56": ["Marznąca mżawka", "rain"], "57": ["Marznąca mżawka", "rain"], "61": ["Lekki deszcz", "rain"], "63": ["Deszcz", "rain"], "65": ["Silny deszcz", "rain"], "66": ["Marznący deszcz", "rain"], "67": ["Marznący deszcz", "rain"], "71": ["Lekki śnieg", "snow"], "73": ["Śnieg", "snow"], "75": ["Silny śnieg", "snow"], "77": ["Ziarna śniegu", "snow"], "80": ["Przelotny deszcz", "rain"], "81": ["Przelotny deszcz", "rain"], "82": ["Ulewa", "rain"], "85": ["Przelotny śnieg", "snow"], "86": ["Przelotny śnieg", "snow"], "95": ["Burza", "storm"], "96": ["Burza z gradem", "storm"], "99": ["Burza z gradem", "storm"]}"#;
    /// Dane `LEVELS` z luna.py.
    pub fn LEVELS() = r##"["#242424", "#444444", "#737373", "#aeaeae", "#ececec"]"##;
    /// Dane `WIDGETS` z luna.py.
    pub fn WIDGETS() = r#"{"streak": ["Seria", "left", 0, true, null], "todo": ["Zadania", "left", 1, true, null], "notes": ["Notatnik", "left", 2, false, null], "pomodoro": ["Pomodoro", "left", 3, false, null], "calc": ["Kalkulator", "left", 4, false, null], "translate": ["Tłumacz", "left", 5, false, null], "clipboard": ["Schowek", "left", 6, false, null], "clock": ["Zegar", "right", 0, true, null], "weather": ["Pogoda", "right", 1, true, null], "markets": ["Rynki", "right", 2, true, "markets"], "currency": ["Przelicznik walut", "right", 3, false, "markets"], "audio": ["Odtwarzacz audio", "right", 7, false, null], "system": ["Monitor zasobów", "right", 8, false, null], "rss": ["Wiadomości (RSS)", "right", 9, false, null], "parcels": ["Paczki", "right", 12, false, null], "countdown": ["Odliczanie", "left", 7, false, null], "ping": ["Ping", "right", 13, false, null], "pwqr": ["Hasła i kody QR", "left", 8, false, null], "picker": ["Próbnik kolorów", "left", 9, false, null], "convert": ["Konwerter jednostek i czasu", "left", 10, false, null], "textstat": ["Licznik znaków i słów", "left", 11, false, null]}"#;
    /// Dane `FEATURES` z luna.py.
    pub fn FEATURES() = r#"{"markets": ["Panele giełdowe i walutowe", "Rynki (akcje, krypto) i przelicznik walut. Wyłączone: brak zapytań o notowania.", true], "left": ["Lewy panel boczny", "Pokazuje widgety przypisane do lewej strony.", true], "right": ["Prawy panel boczny", "Pokazuje widgety przypisane do prawej strony.", true], "everywhere": ["Panele także na stronach WWW", "Domyślnie panele są widoczne tylko na ekranie głównym.", false], "suggest": ["Podpowiedzi wyszukiwania", "Lista pod paskiem adresu: historia, kafelki i otwarte karty (lokalnie, bez sieci).", true], "suggest_inline": ["Dopełnianie adresów", "Po pierwszych literach dopisuje adres strony, którą często otwierasz.", true], "suggest_net": ["Podpowiedzi z sieci", "Wysyła wpisywany tekst do wybranej wyszukiwarki po propozycje (nigdy w oknie prywatnym). Wyłącz dla pełnej prywatności.", true], "dark_pages": ["Ciemny tryb stron", "Jasne strony wyświetlają się w ciemnych kolorach, jak reszta Luny (strony z własnym ciemnym motywem zostają bez zmian). Wyjątki ustawisz dla pojedynczych stron w menu lub w Wyglądzie.", false], "vertical_tabs": ["Panel kart przypięty po lewej", "Lista kart z grupami na stałe po lewej stronie zamiast paska kart u góry. Wyłączone: lista kart i grup otwiera się przyciskiem na pasku narzędzi.", false], "workspaces": ["Przestrzenie robocze", "Ikona przestrzeni na pasku kart (np. Praca, Zakupy, Hobby) – lista rozwija się po kliknięciu. Wyłączone: ikona znika, a wszystkie karty są widoczne razem.", true], "restore_tabs": ["Przywracanie kart", "Po uruchomieniu wracają karty, grupy, przestrzenie i kontenery (strony wczytują się dopiero po wejściu na kartę).", true], "sleep_tabs": ["Usypianie nieaktywnych kart", "Karty nieużywane przez dłuższy czas zwalniają pamięć RAM i nie zużywają baterii (nie dotyczy kart odtwarzających dźwięk).", true], "battery_saver": ["Oszczędzanie baterii", "Gdy laptop działa na baterii: nieużywane karty usypiają się po 5 minutach, a filmy w kartach w tle zatrzymują się. Na komputerze bez baterii opcja jest ukryta.", true], "adblock": ["Blokada reklam i śledzenia", "Wbudowany bloker (bez wtyczek): listy uBlock Origin, EasyList i polskie filtry – reklamy, śledzenie, wyskakujące okna i komunikaty „wyłącz AdBlocka”. Działa niewidocznie dla stron.", true], "passwords": ["Menedżer haseł", "Proponuje zapis haseł po zalogowaniu i sam wypełnia formularze. Hasła są szyfrowane na tym komputerze.", true], "autofill": ["Karty, adresy i formularze", "Pyta, czy zapisać kartę, adres albo formularz wpisany na stronie, i proponuje ich wypełnienie. Dane są szyfrowane na tym komputerze, a kod CVC nigdy nie jest zapisywany.", true], "shortcuts": ["Skróty klawiszowe i gesty myszy", "Ctrl+T/W/R/Tab, F5, środkowy przycisk myszy na kartach.", true], "ui_sounds": ["Dźwięki interfejsu", "Ciche dźwięki przy przeciąganiu kart, podziale ekranu, wysuwaniu paneli, widgetach, odhaczaniu zadań, blokadzie reklam i kliknięciach przycisków. Głośność: Ustawienia → Wygląd.", true], "animations": ["Animacje interfejsu", "Płynne wysuwanie paneli, rozsuwanie podziału ekranu i pojawianie się elementów. Wyłączone: wszystko zmienia się od razu, bez ruchu.", true], "window_animations": ["Animacje okien", "Płynne otwieranie i zamykanie okien, przejścia między stronami ustawień i ruch przełączników. Działa, gdy animacje interfejsu są włączone.", true], "app_keywords": ["Skróty aplikacji w pasku adresu", "Wpisz „yt koncert”, „sp lofi” albo „ig #morze”, żeby od razu szukać w aplikacji. Wyłączone: takie wpisy trafiają do zwykłej wyszukiwarki.", true], "tab_preview": ["Podgląd karty po najechaniu", "Po najechaniu myszą na kartę pokazuje się jej miniatura i adres.", true], "link_peek": ["Podgląd linku (Shift+klik)", "Shift+klik na linku otwiera podgląd strony bez nowej karty. Wyłączone: Shift+klik otwiera link w nowej karcie.", true], "tab_drag_split": ["Dzielenie ekranu przeciąganiem karty", "Karta wyciągnięta z paska i upuszczona na stronę dzieli ekran. Wyłączone: podział tylko z menu albo skrótem Ctrl+\\.", true], "sidebars_start_hidden": ["Panele z widgetami schowane na starcie", "Po uruchomieniu panele boczne są zwinięte – wysuwa je przycisk widgetów albo uchwyt przy krawędzi. Wyłączone: zostają tak, jak je zostawisz.", true], "login_guard": ["Ochrona przed fałszywymi stronami logowania", "Ostrzega, gdy strona udaje serwis, na który się logujesz (np. podróbka banku).", true], "otp_offer": ["Podpowiadanie kodów 2FA", "Gdy strona prosi o kod weryfikacyjny, a w sejfie jest klucz tej witryny, Luna proponuje jego wpisanie.", true], "whats_new": ["Okno „Co nowego” po aktualizacji", "Po aktualizacji Luna raz pokazuje listę zmian.", true], "focus_pomodoro": ["Pomodoro włącza tryb skupienia", "Start pracy w widgecie Pomodoro chowa karty, panele i powiadomienia komunikatorów do końca odliczania.", true], "later_tabs": ["Karty na później", "Kartę można odłożyć (menu karty albo upuszczenie na logo Luny) – zniknie z paska i wróci z przypomnieniem wieczorem, jutro rano albo za godzinę.", true], "page_notes": ["Notatki do stron", "Krótka notatka przypięta do strony pokazuje się przy każdej wizycie.", true], "history_thumbs": ["Miniatury stron w historii", "Historia (Ctrl+H) pokazuje małe zrzuty odwiedzonych stron. Zrzuty zostają tylko na tym komputerze i znikają razem z historią. Nie w oknach prywatnych.", true], "privacy_report": ["Tygodniowy raport prywatności", "Raz w tygodniu, na ekranie głównym, krótkie podsumowanie: ile reklam i elementów śledzących zablokowano.", true], "assistant": ["Asystent AI", "Panel z ChatGPT, Claude, Gemini i DeepSeek (Ctrl+J).", true], "instant_back": ["Błyskawiczne „Wstecz”", "Strony, z których przechodzisz dalej, zostają w pamięci, więc powrót jest natychmiastowy – kosztem ok. 50–100 MB RAM za każdą. Wyłączone: „Wstecz” wczytuje stronę ponownie (szybko, z pamięci podręcznej na dysku), a Luna zużywa mniej pamięci.", false], "translate_offer": ["Propozycja tłumaczenia stron", "Gdy strona jest w innym języku (dowolnym), Luna proponuje tłumaczenie na wybrany język – domyślnie polski (Ctrl+Shift+L). Tekst strony trafia do Tłumacza Google dopiero po kliknięciu.", true], "sponsorblock": ["YouTube: pomijanie sponsorowanych wstawek", "Automatycznie przeskakuje fragmenty sponsorowane, autopromocję i prośby o subskrypcję – według otwartej bazy SponsorBlock (sponsor.ajay.app, licencja CC BY-NC-SA 4.0). Wysyłane są tylko 4 znaki skrótu identyfikatora filmu.", true], "updates": ["Sprawdzanie aktualizacji", "Po starcie i co 12 godzin Luna sprawdza w tle, czy na GitHubie jest nowa wersja, i proponuje aktualizację jednym kliknięciem.", true], "auto_update": ["Automatyczne aktualizacje", "Zainstalowana Luna (Windows, macOS i Linux) sama pobiera nową wersję w tle, sprawdza sumę kontrolną (na Windows także podpis cyfrowy), a instaluje ją przy zamknięciu albo od razu po kliknięciu – bez ręcznego pobierania instalatora. Karty, hasła i ustawienia zostają.", true], "webapps": ["Panel aplikacji", "Komunikatory (WhatsApp, Messenger, Telegram…) i dowolne strony w panelu z boku – przycisk na górnym pasku (Ctrl+Shift+K). Wyłączony: żadna z tych stron nie działa w tle.", true], "shelf": ["Półka", "Schowek z boku okna: przeciągnij obraz, zaznaczony tekst, link albo plik, a potem wyjmij go na innej stronie. Wszystko zostaje na tym komputerze.", true], "watch": ["Obserwowanie fragmentów stron", "Kliknij prawym przyciskiem cenę, termin albo ocenę i wybierz „Obserwuj ten fragment”. Luna wczytuje tę stronę w tle co kilka godzin i daje znać, gdy coś się zmieni. Działa, dopóki Luna jest uruchomiona.", true], "year": ["Rok w Lunie", "Podsumowanie roku i miesięcy: pokaz slajdów i plakat z Księżycami. Luna liczy tylko dni, minuty, godziny, domeny oraz liczbę stron, wyszukiwań i pobrań – wyłącznie na tym komputerze. Wyczyszczenie historii usuwa też nazwy stron z podsumowania.", true], "your_night": ["Twoja noc", "Księżyc z wybranego dnia, na przykład urodzin: jego faza, oświetlona część tarczy i plakat do zapisania. Otwierasz go z menu Luny.", true], "curtain": ["Kurtyna", "Gdy udostępniasz ekran, Luna chowa pozostałe karty, powiadomienia, panele i podpowiedzi z historii. Po spotkaniu wszystko wraca samo. Przy osobnych programach, na przykład Zoomie, włączysz ją skrótem Ctrl+Alt+K.", true], "consent": ["Ciasteczka bez pytania", "Luna sama odmawia zgody na reklamy i śledzenie w okienkach, które rozpoznaje. Nigdy nie klika zgody, a nierozpoznane okienko zostawia bez zmian.", true], "live_tiles": ["Żywe kafelki", "Kawałek dowolnej strony przypięty do ekranu głównego. Odświeża się tylko wtedy, gdy widać ekran główny.", true], "recall": ["Szukanie w treści stron", "Luna zapamiętuje tekst czytanych stron, żeby znaleźć je później po kilku słowach. Tekst zostaje zaszyfrowany na tym komputerze i znika razem z historią. Okna prywatne, banki, poczta i strony z logowaniem są pomijane.", false], "text_rescue": ["Ratunek tekstu", "Dłuższy tekst wpisany na stronie nie przepada po odświeżeniu, błędzie albo wygaśnięciu sesji – Luna proponuje jego przywrócenie. Tekst jest zaszyfrowany na tym komputerze i po 24 godzinach znika. Hasła, dane kart i okna prywatne są pomijane.", true], "spellcheck": ["Sprawdzanie pisowni", "Podkreśla błędy w polach tekstowych (polski i angielski); podpowiedzi pod prawym przyciskiem myszy. Słowniki (ok. 4 MB) pobierają się raz przy pierwszym uruchomieniu.", true], "calm": ["Spokojny ekran", "Po kilku minutach bez ruchu ekran główny przygasa, a zza horyzontu wschodzi Księżyc w dzisiejszej fazie. Zostaje godzina, data i najbliższe zadanie. Nie włącza się, gdy coś gra.", true], "night_light": ["Nocne światło", "Po zachodzie słońca kolory stron stopniowo robią się cieplejsze i łagodniejsze dla oczu, a rano wracają do zwykłych.", false], "page_map": ["Mapa strony", "Na długich stronach przy prawej krawędzi widać nagłówki, Twoje zakreślenia i trafienia wyszukiwania. Kliknięcie przenosi w to miejsce.", true], "mixer": ["Mikser", "Osobna głośność każdej karty w jednym oknie. Gdy zaczynasz rozmowę, pozostałe karty same przycichają.", true], "board": ["Tablica", "Miejsce na jeden temat: obrazy, cytaty, linki i notatki z różnych stron ułożone obok siebie. Każdy wycinek pamięta, skąd pochodzi. Wszystko zostaje na tym komputerze.", true], "trail": ["Szlak", "Rysuje drogę między stronami jako gwiazdozbiór. Gdy cofniesz się i pójdziesz innym linkiem, poprzednia odnoga zostaje. Szlak znika po zamknięciu Luny i nie obejmuje okien prywatnych.", false], "tide": ["Przypływ", "Dzienny limit czasu dla wybranych stron. Woda powoli podnosi się od dołu, a po przekroczeniu limitu zasłania stronę.", false]}"#;
    /// Dane `GLASS_ALPHA` z luna.py.
    pub fn GLASS_ALPHA() = r#"[168]"#;
    /// Dane `DEFAULT_WATCH` z luna.py.
    pub fn DEFAULT_WATCH() = r#"[{"k": "crypto", "id": "bitcoin", "label": "BTC", "name": "Bitcoin"}, {"k": "crypto", "id": "ethereum", "label": "ETH", "name": "Ethereum"}, {"k": "stock", "id": "AAPL", "label": "AAPL", "name": "Apple"}, {"k": "stock", "id": "NVDA", "label": "NVDA", "name": "NVIDIA"}, {"k": "stock", "id": "TSLA", "label": "TSLA", "name": "Tesla"}]"#;
    /// Dane `CUR_SYMBOLS` z luna.py.
    pub fn CUR_SYMBOLS() = r#"{"USD": "$", "PLN": "zł ", "EUR": "€", "GBP": "£"}"#;
    /// Dane `APP_NAMES` z luna.py.
    pub fn APP_NAMES() = r#"{"msedge": "Edge", "chrome": "Chrome", "firefox": "Firefox", "308046b0af4a39cb": "Firefox", "brave": "Brave", "opera": "Opera", "zunemusic": "Odtwarzacz multimediów", "microsoft.zunemusic": "Odtwarzacz multimediów", "vlc": "VLC", "spotify": "Spotify", "python": "Luna", "pythonw": "Luna", "luna": "Luna"}"#;
    /// Dane `RSS_FEEDS` z luna.py.
    pub fn RSS_FEEDS() = r#"[["BBC World", "https://feeds.bbci.co.uk/news/world/rss.xml"], ["Hacker News", "https://hnrss.org/frontpage"], ["TVN24", "https://tvn24.pl/najnowsze.xml"], ["Niebezpiecznik", "https://feeds.feedburner.com/niebezpiecznik/"]]"#;
    /// Dane `_QR_ECC` z luna.py.
    pub fn _QR_ECC() = r#"[-1, 10, 16, 26, 18, 24, 16, 18, 22, 22, 26, 30, 22, 22, 24, 24, 28, 28, 26, 26, 26, 26, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28]"#;
    /// Dane `_QR_BLOCKS` z luna.py.
    pub fn _QR_BLOCKS() = r#"[-1, 1, 1, 1, 2, 2, 4, 4, 4, 5, 5, 5, 8, 9, 9, 10, 10, 11, 13, 14, 16, 17, 17, 18, 20, 21, 23, 25, 26, 28, 29, 31, 33, 35, 37, 38, 40, 43, 45, 47, 49]"#;
    /// Dane `UNITS` z luna.py.
    pub fn UNITS() = r#"{"Długość": {"mm": 0.001, "cm": 0.01, "m": 1, "km": 1000, "cal": 0.0254, "stopa": 0.3048, "jard": 0.9144, "mila": 1609.344}, "Masa": {"g": 0.001, "dag": 0.01, "kg": 1, "t": 1000, "uncja": 0.028349523, "funt": 0.45359237}, "Objętość": {"ml": 0.001, "l": 1, "m³": 1000, "łyżeczka": 0.005, "szklanka": 0.25, "galon (US)": 3.785411784}, "Prędkość": {"km/h": 0.2777777777777778, "m/s": 1, "mph": 0.44704, "węzeł": 0.514444}, "Dane": {"B": 1, "KB": 1000.0, "MB": 1000000.0, "GB": 1000000000.0, "TB": 1000000000000.0, "KiB": 1024, "MiB": 1048576, "GiB": 1073741824}, "Temperatura": {"°C": null, "°F": null, "K": null}}"#;
    /// Dane `ZONES` z luna.py.
    pub fn ZONES() = r#"[["Warszawa", "Europe/Warsaw"], ["Londyn", "Europe/London"], ["Nowy Jork", "America/New_York"], ["Los Angeles", "America/Los_Angeles"], ["Tokio", "Asia/Tokyo"], ["Pekin", "Asia/Shanghai"], ["Dubaj", "Asia/Dubai"], ["Sydney", "Australia/Sydney"], ["Moskwa", "Europe/Moscow"], ["Kijów", "Europe/Kyiv"], ["UTC", "UTC"]]"#;
    /// Dane `WIDGET_INFO` z luna.py.
    pub fn WIDGET_INFO() = r#"{"streak": ["history", "Produktywność", "Seria dni z rzędu i kalendarz aktywności jak na GitHubie."], "todo": ["select", "Produktywność", "Prosta lista zadań do odhaczania."], "notes": ["app", "Produktywność", "Szybkie notatki zapisywane automatycznie."], "pomodoro": ["timer", "Produktywność", "Minutnik pracy w blokach 25 / 5 minut."], "countdown": ["timer", "Produktywność", "Odliczanie dni, godzin i minut do wybranej daty."], "calc": ["app", "Narzędzia", "Kalkulator – działania wpisywane jak tekst."], "translate": ["swap", "Narzędzia", "Tłumacz tekstu (MyMemory)."], "clipboard": ["copy", "Narzędzia", "Historia skopiowanych tekstów (tylko w pamięci, bez haseł)."], "convert": ["ruler", "Narzędzia", "Jednostki (długość, masa, temperatura…) i strefy czasowe – bez internetu."], "textstat": ["text", "Narzędzia", "Liczba znaków, słów, zdań i szacowany czas czytania."], "pwqr": ["qr", "Narzędzia", "Silne hasła i kod QR z adresu aktywnej karty."], "picker": ["droplet", "Narzędzia", "Kolor dowolnego piksela z ekranu – HEX, RGB, HSL."], "clock": ["history", "Informacje", "Godzina i data."], "weather": ["zoom", "Informacje", "Pogoda teraz i prognoza na 5 dni."], "markets": ["share", "Informacje", "Kryptowaluty i akcje z wykresami."], "currency": ["swap", "Informacje", "Przelicznik walut: PLN, USD, EUR, GBP, BTC."], "rss": ["bookmark", "Informacje", "Nagłówki z wybranych kanałów RSS."], "parcels": ["package", "Informacje", "Śledzenie przesyłek – InPost od razu w widgecie, DPD, DHL, Poczta Polska i inni."], "ping": ["signal", "System", "Opóźnienie sieci (ms do 8.8.8.8) i stabilność połączenia."], "system": ["tools", "System", "Użycie procesora, pamięci i baterii."], "audio": ["play", "Multimedia", "Spotify i inne odtwarzacze (sterowanie przez Windows), dźwięk z kart, pliki."]}"#;
    /// Dane `SECRET_CLIP` z luna.py.
    pub fn SECRET_CLIP() = r#"[""]"#;
    /// Dane `SUGGEST_URLS` z luna.py.
    pub fn SUGGEST_URLS() = r#"{"Google": "https://suggestqueries.google.com/complete/search?client=chrome&q=", "DuckDuckGo": "https://duckduckgo.com/ac/?type=list&q=", "Brave": "https://search.brave.com/api/suggest?q=", "Bing": "https://api.bing.com/osjson.aspx?query=", "Ecosia": "https://ac.ecosia.org/autocomplete?type=list&q=", "Startpage": "https://www.startpage.com/osuggestions?q=", "Qwant": "https://api.qwant.com/v3/suggest?q=", "Yahoo": "https://search.yahoo.com/sugg/gossip/gossip-us-ura/?output=fxjson&command=", "Yandex": "https://suggest.yandex.com/suggest-ff.cgi?part="}"#;
    /// Dane `LANGS` z luna.py.
    pub fn LANGS() = r#"{"af": "afrikaans", "sq": "albański", "am": "amharski", "en": "angielski", "ar": "arabski", "az": "azerski", "eu": "baskijski", "be": "białoruski", "bn": "bengalski", "my": "birmański", "bs": "bośniacki", "bg": "bułgarski", "ceb": "cebuański", "zh-CN": "chiński (uproszczony)", "zh-TW": "chiński (tradycyjny)", "hr": "chorwacki", "cs": "czeski", "da": "duński", "eo": "esperanto", "et": "estoński", "tl": "filipiński", "fi": "fiński", "fr": "francuski", "fy": "fryzyjski", "gl": "galicyjski", "el": "grecki", "ka": "gruziński", "gu": "gudżarati", "ha": "hausa", "haw": "hawajski", "iw": "hebrajski", "hi": "hindi", "es": "hiszpański", "hmn": "hmong", "ig": "igbo", "id": "indonezyjski", "ga": "irlandzki", "is": "islandzki", "ja": "japoński", "jv": "jawajski", "yi": "jidysz", "yo": "joruba", "kn": "kannada", "ca": "kataloński", "kk": "kazachski", "km": "khmerski", "rw": "kinyarwanda", "ky": "kirgiski", "ko": "koreański", "co": "korsykański", "ht": "kreolski haitański", "ku": "kurdyjski", "lo": "laotański", "la": "łaciński", "lt": "litewski", "lb": "luksemburski", "lv": "łotewski", "mk": "macedoński", "mg": "malgaski", "ml": "malajalam", "ms": "malajski", "mt": "maltański", "mi": "maoryski", "mr": "marathi", "mn": "mongolski", "ne": "nepalski", "nl": "niderlandzki", "de": "niemiecki", "ny": "njandża", "no": "norweski", "or": "orija", "hy": "ormiański", "ps": "paszto", "pa": "pendżabski", "fa": "perski", "pl": "polski", "pt": "portugalski", "ru": "rosyjski", "ro": "rumuński", "sm": "samoański", "sr": "serbski", "sn": "shona", "sd": "sindhi", "sk": "słowacki", "sl": "słoweński", "so": "somalijski", "st": "sotho", "sw": "suahili", "su": "sundajski", "si": "syngaleski", "gd": "szkocki gaelicki", "sv": "szwedzki", "tg": "tadżycki", "th": "tajski", "ta": "tamilski", "tt": "tatarski", "te": "telugu", "tr": "turecki", "tk": "turkmeński", "ug": "ujgurski", "uk": "ukraiński", "ur": "urdu", "uz": "uzbecki", "cy": "walijski", "hu": "węgierski", "vi": "wietnamski", "it": "włoski", "xh": "xhosa", "zu": "zulu"}"#;
    /// Dane `_LANG_ALIAS` z luna.py.
    pub fn _LANG_ALIAS() = r#"{"he": "iw", "zh": "zh-CN", "zh-hans": "zh-CN", "zh-hant": "zh-TW", "zh-hk": "zh-TW", "nb": "no", "nn": "no", "fil": "tl", "jw": "jv", "mni": "", "zh-cn": "zh-CN", "zh-tw": "zh-TW"}"#;
    /// Dane `HL_COLORS` z luna.py.
    pub fn HL_COLORS() = r##"[["Żółty", "#fff176"], ["Zielony", "#a5d6a7"], ["Różowy", "#f8bbd0"], ["Niebieski", "#90caf9"]]"##;
    /// Dane `AUTOPLAY_HOSTS` z luna.py.
    pub fn AUTOPLAY_HOSTS() = r#"["youtube.com", "youtube-nocookie.com"]"#;
    /// Dane `ADDR_FIELDS` z luna.py.
    pub fn ADDR_FIELDS() = r#"[["first", "Imię"], ["last", "Nazwisko"], ["company", "Firma"], ["street", "Ulica i numer"], ["line2", "Lokal / dodatkowe"], ["postal", "Kod pocztowy"], ["city", "Miejscowość"], ["country", "Kraj"], ["tel", "Telefon"], ["email", "E-mail"]]"#;
    /// Dane `SB_CATS` z luna.py.
    pub fn SB_CATS() = r#"{"sponsor": "fragment sponsorowany", "selfpromo": "autopromocję", "interaction": "prośbę o subskrypcję"}"#;
    /// Dane `CHROMIUM_BROWSERS` z luna.py.
    pub fn CHROMIUM_BROWSERS() = r#"[["Brave", ["BraveSoftware", "Brave-Browser"]], ["Chrome", ["Google", "Chrome"]], ["Edge", ["Microsoft", "Edge"]], ["Vivaldi", ["Vivaldi"]], ["Opera", []]]"#;
    /// Dane `LOGIN_DOMAINS` z luna.py.
    pub fn LOGIN_DOMAINS() = r#"["aliorbank.pl", "allegro.pl", "amazon.com", "amazon.pl", "apple.com", "bankmillennium.pl", "blik.com", "bnpparibas.pl", "bosbank.pl", "citibank.pl", "credit-agricole.pl", "discord.com", "dropbox.com", "epuap.gov.pl", "facebook.com", "github.com", "gmail.com", "google.com", "gov.pl", "icloud.com", "ing.pl", "ingbank.pl", "inpost.pl", "instagram.com", "interia.pl", "ipko.pl", "linkedin.com", "live.com", "mbank.pl", "microsoft.com", "mojeid.pl", "nestbank.pl", "netflix.com", "o2.pl", "office.com", "olx.pl", "onet.pl", "outlook.com", "paypal.com", "payu.pl", "pekao.com.pl", "pekao24.pl", "pkobp.pl", "poczta-polska.pl", "podatki.gov.pl", "przelewy24.pl", "revolut.com", "santander.pl", "steamcommunity.com", "steampowered.com", "twitter.com", "velobank.pl", "wp.pl", "x.com", "youtube.com", "zus.pl"]"#;
    /// Dane `_CONFUSABLE` z luna.py.
    pub fn _CONFUSABLE() = r#"{"1072": "a", "1077": "e", "1086": "o", "1088": "p", "1089": "c", "1091": "y", "1093": "x", "1110": "i", "1112": "j", "1109": "s", "1281": "d", "609": "g", "1231": "l", "959": "o", "945": "a", "957": "v", "961": "p", "953": "i", "954": "k", "1090": "t", "1084": "m", "1085": "h", "1074": "b", "322": "l"}"#;
    /// Dane `_PHISH_WORDS` z luna.py.
    pub fn _PHISH_WORDS() = r#"["account", "auth", "bank", "bezpieczne", "konto", "login", "logowanie", "online", "pay", "platnosc", "pomoc", "secure", "security", "signin", "support", "update", "verify", "weryfikacja", "zaloguj"]"#;
    /// Dane `SYNC_SETTINGS` z luna.py.
    pub fn SYNC_SETTINGS() = r#"["features", "engine", "translate_target", "zoom_sites", "shield_allow", "shield_exc", "adblock_user", "adblock_lists", "dark_except", "workspaces", "containers", "toolbar_pins", "webapps", "phish_trust", "translate_never", "reader", "sleep_after"]"#;
    /// Dane `LINK_FEATS` z luna.py.
    pub fn LINK_FEATS() = r#"[["open", "Strony z innych urządzeń", "„Wyślij na urządzenie” na telefonie albo innym komputerze otwiera stronę w nowej karcie tutaj.", true], ["tabs", "Moje karty widoczne na innych urządzeniach", "Sparowane urządzenia widzą listę otwartych tu kart (menu → Karty z innych urządzeń).", true], ["sync", "Synchronizacja w sieci domowej", "Zakładki, kafelki, zakreślenia, „Do przeczytania”, adresy i ustawienia – gdy urządzenia są w tej samej sieci Wi-Fi. Działa też bez folderu w chmurze.", true], ["passwords", "Hasła w synchronizacji", "Zapisane hasła trafiają na sparowane urządzenia (połączenie szyfrowane, tylko w sieci domowej).", false], ["clip", "Wspólny schowek", "Tekst skopiowany tutaj można wkleić na sparowanym urządzeniu i odwrotnie. Uwaga: dotyczy każdego skopiowanego tekstu.", false], ["files", "Pliki od sparowanych urządzeń", "Zdjęcia, filmy i dokumenty bez utraty jakości – trafiają do Pobrane/Luna.", true], ["files_auto", "Przyjmuj pliki od sparowanych bez pytania", "Bez tego Luna za każdym razem pyta „Przyjmij / Odrzuć”.", false], ["files_unpaired", "Pliki od innych urządzeń w tej sieci", "Jak LocalSend: każda Luna w Twojej sieci może zaproponować pliki – zawsze z pytaniem.", false], ["remote", "Pilot z telefonu", "Telefon steruje filmami i muzyką w aktywnej karcie: pauza, przewijanie, głośność, przełączanie kart.", true], ["notify", "Powiadomienia z innych urządzeń", "Krótkie komunikaty od sparowanych urządzeń (np. „Pobieranie skończone”).", true], ["notify_send", "Wysyłaj powiadomienia na telefon", "Koniec pobierania, koniec Pomodoro i zmiany w paczkach trafiają na sparowane telefony.", false]]"#;
    /// Dane `LINK_LABEL` z luna.py.
    pub fn LINK_LABEL() = r#"{"desktop": "komputer", "phone": "telefon", "tablet": "tablet"}"#;
    /// Dane `TOUR` z luna.py.
    pub fn TOUR() = r#"[["welcome", "WITAJ", "Luna", "Przeglądarka przejrzysta jak gwieździste niebo – lekka, ciemna i spokojna. Pokażemy Ci w minutę, co gdzie jest.", []], ["home", "EKRAN GŁÓWNY", "Wszystko zaczyna się tutaj", "Zegar, wyszukiwarka i Twoje aplikacje jako kafelki. Kafelek „+” dodaje nową aplikację, prawy przycisk na kafelku – edycja albo usunięcie.", ["Ctrl+T", "Ctrl+L"]], ["split", "KARTY I PODZIAŁ EKRANU", "Każda karta na swojej orbicie", "Chwyć kartę i przeciągnij ją w dół, na stronę – upuść na połowę ekranu. Trzecią stronę dodasz tak samo albo przyciskiem „+” w nagłówku strony.", ["Ctrl+\\", "Ctrl+Shift+T"]], ["toolbar", "PASEK", "Najważniejsze pod ręką", "Tarcza pokazuje, ile reklam i trackerów zablokowała na stronie. Obok: podział ekranu, asystent AI i widgety. Inne ikony przypniesz w menu Luny → Luna i dodatki → Ikony na pasku.", ["Ctrl+J"]], ["panels", "PANELE BOCZNE", "Widgety z obu stron", "Pogoda, zadania, notatki, paczki, rynki i więcej. Wysuń je przyciskiem widgetów albo uchwytem przy krawędzi okna. Nowe dodasz w Rynku Widgetów.", ["Ctrl+Shift+E"]], ["ai", "ASYSTENT I KOMUNIKATORY", "AI, które zna otwartą stronę", "ChatGPT, Claude, Gemini i DeepSeek w panelu obok strony – podsumuj ją albo zapytaj o nią w menu „…”. Przełącznik u góry otwiera komunikatory.", ["Ctrl+J", "Ctrl+Shift+K"]], ["menu", "MENU LUNY", "Każde polecenie w jednym miejscu", "Kafelki z najczęstszymi akcjami, historia, zakładki, hasła, narzędzia strony i ustawienia. Albo po prostu wpisz, czego szukasz.", ["Ctrl+K", "Ctrl+,"]], ["privacy", "PRYWATNOŚĆ I AKTUALIZACJE", "Twoje światło w ciemności sieci", "Bez kont i własnych serwerów, z blokadą śledzenia – bez śladów, jak blask księżyca na wodzie. Luna sama zmienia fazy: pobiera nowe wersje i instaluje je przy zamknięciu. Dźwięki wyciszysz w menu.", []]]"#;
    /// Dane `PROFILE_COLORS` z luna.py.
    pub fn PROFILE_COLORS() = r##"["#7aa2ff", "#3ddc84", "#f0b232", "#ff7a9a", "#b48cff", "#4dd0e1", "#ff9f5a"]"##;
    /// Dane `LATER_WHEN` z luna.py.
    pub fn LATER_WHEN() = r#"[["hour", "Za godzinę"], ["evening", "Dziś wieczorem (19:00)"], ["morning", "Jutro rano (8:00)"], ["week", "W przyszły poniedziałek (8:00)"], ["never", "Bez przypomnienia"]]"#;
    /// Dane `TOOL_ITEMS` z luna.py.
    pub fn TOOL_ITEMS() = r#"[["home", "Ekran główny"], ["shield", "Blokada reklam i śledzenia"], ["key", "Hasła i aliasy"], ["split", "Podział ekranu"], ["reader", "Tryb czytania"], ["star", "Dodaj do ekranu głównego"], ["ai", "Asystent AI"], ["apps", "Panel aplikacji (komunikatory)"], ["widgets", "Widgety (panele boczne)"], ["gear", "Ustawienia"]]"#;
    /// Dane `TOOL_DEFAULT` z luna.py.
    pub fn TOOL_DEFAULT() = r#"["shield", "split", "ai", "widgets"]"#;
    /// Dane `ZOOMS` z luna.py.
    pub fn ZOOMS() = r#"[0.25, 0.33, 0.5, 0.67, 0.75, 0.8, 0.9, 1.0, 1.1, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0, 4.0, 5.0]"#;
    /// Dane `WEBAPPS_DEFAULT` z luna.py.
    pub fn WEBAPPS_DEFAULT() = r#"[["WhatsApp", "https://web.whatsapp.com/"], ["Messenger", "https://www.facebook.com/messages/"], ["Telegram", "https://web.telegram.org/a/"], ["Instagram", "https://www.instagram.com/direct/inbox/"], ["Discord", "https://discord.com/channels/@me"]]"#;
    /// Dane `WEBAPPS_ADDED` z luna.py.
    pub fn WEBAPPS_ADDED() = r#"["Discord"]"#;
    /// Dane `AI_PROMPTS` z luna.py.
    pub fn AI_PROMPTS() = r#"{"summary": "Podsumuj po polsku najważniejsze informacje z poniższej strony: maksymalnie 8 krótkich punktów, a na końcu jedno zdanie, czy warto przeczytać całość.\n\nStrona: {title}\n{url}\n\n{text}", "ask": "Poniżej jest treść strony, którą czytam. Odpowiadaj na moje pytania na jej podstawie, po polsku.\n\nStrona: {title}\n{url}\n\n{text}\n\nMoje pytanie: ", "compare": "Porównaj po polsku poniższe strony (np. produkty, oferty albo artykuły): najważniejsze podobieństwa, różnice (najlepiej w tabeli) i co polecasz – z krótkim uzasadnieniem.\n\n{pages}", "explain": "Wyjaśnij prosto, po polsku, ten fragment ze strony „{title}” ({url}):\n\n„{text}”"}"#;
}
