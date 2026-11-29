"""Compare what the old site said (ts.out) with what the port said (rust.out), case by case.

    python3 handover-tools/differential/compare.py WORKDIR

Lines are compared by their first word (accept or refuse), and for ids and slugs
by the whole line, since there the code of the refusal and the slug itself matter.
Prints how many agree and the first differences, with the label of the case where
there is a labels.json.
"""
import json, os, re, sys

work = sys.argv[1]
ts = [re.sub(r"ValidationError: ", "", l) for l in open(f"{work}/ts.out").read().split("\n")[:-1]]
rs = open(f"{work}/rust.out").read().split("\n")[:-1]
assert len(ts) == len(rs), (len(ts), len(rs))
labels = json.load(open(f"{work}/labels.json")) if os.path.exists(f"{work}/labels.json") else None
whole_line = not labels
differ = [i for i in range(len(ts)) if (ts[i] != rs[i] if whole_line else ts[i].split()[0] != rs[i].split()[0])]
print(f"{len(ts)} cases | agree: {len(ts) - len(differ)} | differ: {len(differ)}")
from collections import Counter
if labels:
    for (label, a, b), n in sorted(Counter((labels[i], ts[i].split()[0], rs[i].split()[0]) for i in differ).items())[:40]:
        print(f"{n:5d}  {label}  [old site: {a}, port: {b}]")
else:
    for i in differ[:20]:
        print(i, "old site:", ts[i][:60], "| port:", rs[i][:60])
