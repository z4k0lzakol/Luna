"""Ocena płynności Luny na telefonie z dziennika wersji pomiarowej (LUNA_PERF).

Wersja pomiarowa co 2 s wypisuje w logcat linię:
    LUNAPERF n=118 jank=3 p50=6.1 p90=11.8 maxBuild=4.2 maxRaster=9.7
(n – klatki, jank – klatki dłuższe niż 16,7 ms, p50/p90 – czas klatki w ms, maxBuild/maxRaster – najdłuższa budowa / rysowanie).

Użycie:  python tests/perf/frames.py logcat.txt [--summary plik.md]
Kończy się kodem 1, gdy płynność spadła poniżej progów (FRAMES_MAX_JANK, FRAMES_MAX_P90, FRAMES_MAX_BUILD).
Emulator w CI rysuje programowo, więc progi są łagodne – mają wyłapać wyraźne pogorszenie, nie pojedyncze klatki.
"""
import os
import re
import statistics
import sys

LINE = re.compile(r"LUNAPERF n=(\d+) jank=(\d+) p50=([\d.]+) p90=([\d.]+) maxBuild=([\d.]+) maxRaster=([\d.]+)")


def parse(text):
    return [tuple(float(x) for x in m.groups()) for m in LINE.finditer(text)]


def judge(rows, max_jank=None, max_p90=None, max_build=None):
    max_jank = float(os.environ.get("FRAMES_MAX_JANK", 0.35)) if max_jank is None else max_jank
    max_p90 = float(os.environ.get("FRAMES_MAX_P90", 45)) if max_p90 is None else max_p90
    max_build = float(os.environ.get("FRAMES_MAX_BUILD", 40)) if max_build is None else max_build
    frames = sum(r[0] for r in rows)
    jank = sum(r[1] for r in rows)
    p90 = statistics.median(r[3] for r in rows)
    # budowa klatki (kod Darta) – mało zależna od programowego rysowania emulatora; mediana z okien 2-sekundowych
    build = statistics.median(r[4] for r in rows)
    stats = {"okna": len(rows), "klatki": int(frames), "spóźnione": f"{jank / frames:.0%}",
             "p90 (mediana)": f"{p90:.1f} ms", "budowa (mediana maks.)": f"{build:.1f} ms"}
    problems = []
    if jank / frames > max_jank:
        problems.append(f"spóźnione klatki {jank / frames:.0%} > {max_jank:.0%}")
    if p90 > max_p90:
        problems.append(f"p90 {p90:.1f} ms > {max_p90} ms")
    if build > max_build:
        problems.append(f"budowa klatki {build:.1f} ms > {max_build} ms")
    return stats, problems


def main(argv):
    if not argv:
        print(__doc__)
        return 2
    text = open(argv[0], encoding="utf-8", errors="replace").read()
    rows = [r for r in parse(text) if r[0] >= 10]   # okna z animacją / przewijaniem, nie bezczynność
    if len(rows) < 3:
        print("Za mało pomiarów LUNAPERF w dzienniku – czy to wersja z --dart-define=LUNA_PERF=true?")
        return 1
    stats, problems = judge(rows)
    report = ["| Pomiar | Wartość |", "|---|---|"] + [f"| {k} | {v} |" for k, v in stats.items()]
    report.append("")
    report.append("**Wynik:** " + ("płynnie" if not problems else "pogorszenie – " + "; ".join(problems)))
    print("\n".join(report))
    if "--summary" in argv:
        with open(argv[argv.index("--summary") + 1], "a", encoding="utf-8") as f:
            f.write("## Płynność Luny na telefonie\n\n" + "\n".join(report) + "\n")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
