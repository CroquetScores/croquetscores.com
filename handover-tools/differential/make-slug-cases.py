"""Random names from characters across the whole of Unicode, as hex lines for both sides.

    python3 handover-tools/differential/make-slug-cases.py WORKDIR [HOW_MANY]
"""
import json, os, random, sys

work = sys.argv[1]
how_many = int(sys.argv[2]) if len(sys.argv) > 2 else 30000
os.makedirs(work, exist_ok=True)
random.seed(11)
ranges = [(0x20, 0x7e), (0xa0, 0x24f), (0x250, 0x36f), (0x370, 0x52f), (0x530, 0x58f), (0x590, 0x6ff), (0x700, 0x9ff),
          (0xa00, 0xdff), (0xe00, 0x10ff), (0x1100, 0x11ff), (0x1e00, 0x1fff), (0x2000, 0x2bff), (0x2c00, 0x2dff),
          (0x3000, 0x33ff), (0x3400, 0x4dbf), (0x4e00, 0x9fff), (0xa000, 0xa4cf), (0xa640, 0xa7ff), (0xac00, 0xd7a3),
          (0xf900, 0xfaff), (0xfb00, 0xfdff), (0xfe00, 0xfeff), (0xff00, 0xffef), (0x10000, 0x1007f),
          (0x1d400, 0x1d7ff), (0x1f000, 0x1faff), (0x20000, 0x2a6df)]

def character():
    low, high = random.choice(ranges)
    while True:
        code = random.randint(low, high)
        if not 0xd800 <= code <= 0xdfff:
            return chr(code)

names = ["".join(character() if random.random() < 0.8 else random.choice(" -_.,!—·")
                 for _ in range(random.randint(1, 10))) for _ in range(how_many)]
open(f"{work}/cases.hex", "w").write("".join("x" + n.encode("utf-8").hex() + "\n" for n in names))
json.dump(names, open(f"{work}/cases.json", "w"))
print(len(names), "names in", work)
