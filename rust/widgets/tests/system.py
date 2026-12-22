# Odczyt systemu: ta sama chwila w oryginale i w Rust (examples/system.rs).   python system.py PLIK_EXE   (USERPROFILE/HOME → katalog tymczasowy)
import json, os, subprocess, sys, time
exe = sys.argv[1]; sys.argv = ["luna.py"]; assert "Temp" in os.path.expanduser("~"); sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
import luna
luna.read_system(); p = subprocess.Popen([exe, str(os.getpid())], stdout=subprocess.PIPE, encoding="utf-8"); time.sleep(.8); cpu, ram, bat, plug = luna.read_system(); mem = luna.proc_memory(os.getpid()); kids = sorted(luna.child_pids(os.getpid())); r = json.loads(p.communicate(timeout=60)[0])
print("python", dict(cpu=cpu, ram=ram, bat=bat, plug=plug, power=luna.power_status(), has_battery=luna.has_battery(), mem=mem, brak=luna.proc_memory(4000000000), dzieci_ok=p.pid in kids)); print("rust  ", r)
zle = [n for n, ok in dict(ram=abs(ram - r["ram"]) < 2, bat=bat == r["bat"], plug=plug == r["plugged"], power=list(luna.power_status()) == r["power"], has_battery=luna.has_battery() == r["has_battery"], mem=abs(mem - r["mem"]) < 0.03 * mem, brak=luna.proc_memory(4000000000) == r["brak"], dzieci=kids == r["dzieci"] and r["ja"] in kids, cpu=0 <= r["cpu"] <= 100, smtc=r["smtc"]["po_wyrejestrowaniu"] == 0).items() if not ok]
print("ZGODNE" if not zle else f"RÓŻNE: {zle}"); sys.stdout.flush(); os._exit(bool(zle))
