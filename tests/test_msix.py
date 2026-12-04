"""Pakiet MSIX dla Sklepu Microsoft: manifest i ikony (bez Windows SDK – samo pakowanie sprawdza CI wydania).

python -I tests/test_msix.py
"""
import importlib.util
import os
import sys
import tempfile
import xml.dom.minidom

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(HERE)
spec = importlib.util.spec_from_file_location("build_msix", os.path.join(REPO, "packaging", "msix", "build_msix.py"))
bm = importlib.util.module_from_spec(spec); spec.loader.exec_module(bm)
fails = []


def check(name, cond, detail=""):
    print(("ok   " if cond else "FAIL ") + name, "" if cond else detail)
    if not cond:
        fails.append(name)


check("version 1.0.18 -> 1.0.18.0", bm.msix_version("1.0.18") == "1.0.18.0")
check("version 2.3.4-beta -> 2.3.4.0", bm.msix_version("2.3.4") == "2.3.4.0")
m = bm.manifest("12345Kasper.Luna", "CN=ABCD-1234", "Kasper & Co", "1.0.18.0", "Luna Web Browser")
doc = xml.dom.minidom.parseString(m.encode("utf-8"))
ident = doc.getElementsByTagName("Identity")[0]
check("identity filled", ident.getAttribute("Name") == "12345Kasper.Luna" and ident.getAttribute("Publisher") == "CN=ABCD-1234"
      and ident.getAttribute("Version") == "1.0.18.0")
check("display name = reserved Store name", doc.getElementsByTagName("DisplayName")[0].firstChild.data == "Luna Web Browser"
      and doc.getElementsByTagName("uap:VisualElements")[0].getAttribute("DisplayName") == "Luna Web Browser")
check("publisher name escaped", doc.getElementsByTagName("PublisherDisplayName")[0].firstChild.data == "Kasper & Co")
apps = doc.getElementsByTagName("Application")
check("one full-trust app with id Luna", len(apps) == 1 and apps[0].getAttribute("Id") == "Luna"
      and apps[0].getAttribute("EntryPoint") == "Windows.FullTrustApplication" and apps[0].getAttribute("Executable") == "Luna.exe")
protos = sorted(p.getAttribute("Name") for p in doc.getElementsByTagName("uap3:Protocol"))
check("http and https registered (default browser)", protos == ["http", "https"], protos)
check("execution alias luna.exe", "Alias=\"luna.exe\"" in m)
check("runFullTrust declared", "rescap:Capability Name=\"runFullTrust\"" in m)
check("app id matches luna.py", "MSIX_APP_ID = \"Luna\"" in open(os.path.join(REPO, "luna.py"), encoding="utf-8").read())

out = tempfile.mkdtemp(prefix="luna_msix_")
sys.argv = ["build_msix.py", "--version", "1.0.18", "--manifest-only", "--out", out]
bm.main()
stage = os.path.join(out, "pakiet")
from PIL import Image
sizes = {n: Image.open(os.path.join(stage, "Assets", n)).size for n, *_ in bm.ASSETS}
check("all assets at required sizes", all(sizes[n] == (w, h) for n, w, h, _ in bm.ASSETS), sizes)
refs = [a for a in ("StoreLogo.png", "Square44x44Logo.png", "Square150x150Logo.png", "Wide310x150Logo.png", "LargeTile.png")
        if "Assets\\" + a in open(os.path.join(stage, "AppxManifest.xml"), encoding="utf-8").read()]
check("manifest references existing assets", len(refs) == 5, refs)
test_ident = xml.dom.minidom.parse(os.path.join(stage, "AppxManifest.xml")).getElementsByTagName("Identity")[0]
check("without Store identity: test package", test_ident.getAttribute("Name") == bm.TEST_NAME)

print("\n" + ("WSZYSTKO OK" if not fails else f"BŁĘDY: {fails}"))
sys.exit(1 if fails else 0)
