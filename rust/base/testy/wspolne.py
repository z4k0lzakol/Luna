# Wspólne dla testów porównawczych: luna.py w tymczasowym katalogu domowym, bez sieci i bez okien.
import os, sys
ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))


def luna(home, *argv):
    for k in ("USERPROFILE", "HOME", "LOCALAPPDATA", "APPDATA"): os.environ[k] = home
    os.environ.setdefault("QT_QPA_PLATFORM", "offscreen"); sys.dont_write_bytecode = True
    sys.path.insert(0, ROOT); sys.argv = ["luna.py", *argv]
    import luna as m
    assert str(m.BASE_HOME) == home, "to nie jest katalog testowy"
    no = lambda *a, **k: None
    m.adblock.AdBlock = no; m.Vault = no; m.DownloadManager = no; m.sync_touch = no
    return m
