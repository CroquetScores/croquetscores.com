"""Writings of an account id, well and badly formed, as hex lines for both sides.

    python3 handover-tools/differential/make-id-cases.py WORKDIR
"""
import json, os, random, sys, uuid

work = sys.argv[1]
os.makedirs(work, exist_ok=True)
random.seed(7)
cases = set()
for _ in range(40):
    g = str(uuid.UUID(int=random.getrandbits(128), version=4))
    for c in (f"account/{g}", f"account/{g.upper()}", f"account/{g}\n", f"account/{g} ", f" account/{g}",
              f"account/{g[:-1]}", f"account/{g}0", f"account/{g.replace('-', '')}", f"account/{g.replace('-', '_')}",
              f"account/{g[:8]}–{g[9:]}", f"account/{g[:-1]}٠", f"account/{g[:-1]}ａ",
              f"Account/{g}", f"accounts/{g}", f"account{g}", f"tournament/{g}", g, f"account/{g}/x", f"account//{g}"):
        cases.add(c)
cases |= {"", "account", "account/", "/", "account/ ", "account/\u0000", "account/" + "0" * 36}
cases = sorted(cases)
open(f"{work}/cases.hex", "w").write("".join("x" + c.encode().hex() + "\n" for c in cases))
json.dump(cases, open(f"{work}/cases.json", "w"))
print(len(cases), "writings in", work)
