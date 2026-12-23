"""Ocena płynności Luny na telefonie z dziennika wersji pomiarowej (LUNA_PERF).

Wersja pomiarowa co 2 s wypisuje w logcat linię:
    LUNAPERF n=118 jank=3 p50=6.1 p90=11.8 maxBuild=4.2 maxRaster=9.7 p90Build=2.1 p90Raster=7.9
(n – klatki, jank – klatki dłuższe niż 16,7 ms, p50/p90 – czas klatki w ms, Build – budowa klatki, Raster – jej rysowanie).

Użycie:  python tests/perf/frames.py logcat.txt [--summary plik.md]
Kończy się kodem 1, gdy płynność spadła poniżej progów (FRAMES_MAX_BUILD, FRAMES_MAX_RASTER).
Emulator w CI nie ma karty graficznej i rysuje procesorem, więc niemal każda klatka jest tam „spóźniona” – także w pustej aplikacji.
Dlatego oceniane są osobno: budowa klatki (kod Luny, prawie niezależna od emulatora) i rysowanie na małym ekranie (za ciężkie efekty);
czas całej klatki jest tylko informacją.
"""
import os
import re
import statistics
import sys

LINE = re.compile(r"LUNAPERF n=(\d+) jank=(\d+) p50=([\d.]+) p90=([\d.]+) maxBuild=([\d.]+) maxRaster=([\d.]+) p90Build=([\d.]+) p90Raster=([\d.]+)")


def parse(text):
    return [tuple(float(x) for x in m.groups()) for m in LINE.finditer(text)]


def judge(rows, max_build=None, max_raster=None):
    max_build = float(os.environ.get("FRAMES_MAX_BUILD", 8)) if max_build is None else max_build
    max_raster = float(os.environ.get("FRAMES_MAX_RASTER", 160)) if max_raster is None else max_raster
    frames = sum(r[0] for r in rows)
    build = statistics.median(r[6] for r in rows)   # mediana z okien 2-sekundowych: pojedyncze przycięcie maszyny nie psuje wyniku
    raster = statistics.median(r[7] for r in rows)
    stats = {"okna": len(rows), "klatki": int(frames), "budowa klatki, p90": f"{build:.1f} ms (próg {max_build:g})",
             "rysowanie klatki, p90": f"{raster:.1f} ms (próg {max_raster:g})", "cała klatka, p90 (informacja)": f"{statistics.median(r[3] for r in rows):.1f} ms",
             "najdłuższa budowa (informacja)": f"{max(r[4] for r in rows):.1f} ms"}
    problems = []
    if build > max_build:
        problems.append(f"budowa klatki {build:.1f} ms > {max_build:g} ms")
    if raster > max_raster:
        problems.append(f"rysowanie klatki {raster:.1f} ms > {max_raster:g} ms")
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
