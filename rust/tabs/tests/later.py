# Wzorcowe terminy later_due z luna.py (dla strefy tego komputera).   python later.py > later.txt
import ast, os, random
from datetime import datetime, timedelta
src = open(os.path.join(os.path.dirname(__file__), "..", "..", "..", "luna.py"), encoding="utf-8").read()
exec(next(ast.get_source_segment(src, f) for f in ast.parse(src).body if isinstance(f, ast.FunctionDef) and f.name == "later_due"))
R = random.Random(5)
for i in range(400):
    t = R.randrange(1700000000, 1830000000) + R.choice([0, .25, .5]) if i > 40 else datetime(2026, [3, 10, 12][i % 3], [28, 24, 31][i % 3] + (0 if i % 3 == 2 else i % 2), [0, 1, 2, 7, 18, 19, 23][i % 7], [0, 49, 50, 51][i % 4], i % 2 * 59).timestamp()
    print(t, *(int(d.timestamp()) if d else "-" for d in (later_due(k, datetime.fromtimestamp(t)) for k in ("hour", "evening", "morning", "week", "never"))))
