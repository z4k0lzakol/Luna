"""Test oceny płynności (tests/perf/frames.py) – bez emulatora. Uruchomienie: python -I tests/perf/test_frames.py"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import frames  # noqa: E402

def log(build, raster, n=110):
    return "\n".join(f"12-03 I flutter : LUNAPERF n={n} jank=4 p50=7.0 p90=12.5 maxBuild={build * 2} maxRaster={raster * 2} p90Build={build} p90Raster={raster}" for _ in range(6))


rows = frames.parse(log(2.1, 20.0))
assert len(rows) == 6 and rows[0][0] == 110 and rows[0][6:] == (2.1, 20.0)
assert not frames.judge(rows, 8, 60)[1]
assert len(frames.judge(frames.parse(log(12.0, 20.0)), 8, 60)[1]) == 1      # cięższy kod Luny
assert len(frames.judge(frames.parse(log(2.1, 90.0)), 8, 60)[1]) == 1       # cięższe rysowanie
one = frames.parse(log(2.1, 20.0)) + frames.parse(log(80.0, 900.0).split("\n")[0])
assert not frames.judge(one, 8, 60)[1], "jedno przycięcie maszyny to jeszcze nie pogorszenie"
assert frames.parse("bez pomiarów") == []
print("ok frames.py")
