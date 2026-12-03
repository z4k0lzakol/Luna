"""Test oceny płynności (tests/perf/frames.py) – bez emulatora. Uruchomienie: python -I tests/perf/test_frames.py"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import frames  # noqa: E402

SMOOTH = "\n".join(f"12-03 I flutter : LUNAPERF n=110 jank=4 p50=7.0 p90=12.5 maxBuild=3.1 maxRaster=10.2" for _ in range(6))
JANKY = "\n".join(f"12-03 I flutter : LUNAPERF n=40 jank=30 p50=38.0 p90=80.0 maxBuild=55.0 maxRaster=60.0" for _ in range(6))

rows = frames.parse(SMOOTH)
assert len(rows) == 6 and rows[0][0] == 110
stats, problems = frames.judge(rows, 0.35, 45, 40)
assert not problems, problems
stats, problems = frames.judge(frames.parse(JANKY), 0.35, 45, 40)
assert len(problems) == 3, problems
assert frames.parse("bez pomiarów") == []
print("ok frames.py")
