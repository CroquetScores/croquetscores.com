"""Every field of every kind of event, changed several ways, as cases for both sides.

    python3 handover-tools/differential/make-events-cases.py WORKDIR

Needs handover-tools/fields.json and the examples under specs/rust/domain/events/.
Writes WORKDIR/cases.jsonl (one {"name", "data"} to a line), labels.json and names.json.
"""
import copy, json, os, sys

work = sys.argv[1]
os.makedirs(work, exist_ok=True)
fields = json.load(open("handover-tools/fields.json"))
folder = "specs/rust/domain/events/examples/"
variants = {"number": 7, "string": "x", "true": True, "list of text": ["a"],
            "list of number": [1], "object": {}, "null": None}
extra = {
    "occurredAt": {"no fraction": "2026-01-01T00:00:00Z", "date only": "2026-01-01",
                   "offset": "2026-01-01T00:00:00.000+00:00", "no such day": "2026-02-30T00:00:00.000Z",
                   "leap day": "2024-02-29T00:00:00.000Z"},
    "createdBy": {"capitals": "account/00000000-0000-4000-8000-00000000000A", "empty id": "account/",
                  "other kind": "tournament/00000000-0000-4000-8000-000000000001"},
    "role": {"known": "gc-world-ranking-officer", "unknown": "Administrator"},
    "tieBreak": {"known": "who-beat-who", "unknown": "Other"},
    "direction": {"known": "down", "unknown": "UP"},
}
cases, names, labels = [], [], []

def add(name, data, label):
    cases.append({"name": name, "data": data}); names.append(name); labels.append(label)

for kind in fields:
    base = json.load(open(folder + kind["name"] + ".json"))
    add(kind["name"], base, "base")
    for field in ["createdBy", "occurredAt"] + [f for f, _ in kind["fields"]]:
        changed = copy.deepcopy(base); del changed[field]; add(kind["name"], changed, f"{field}: missing")
        for label, value in variants.items():
            changed = copy.deepcopy(base); changed[field] = value; add(kind["name"], changed, f"{field}: {label}")
        for label, value in extra.get(field, {}).items():
            changed = copy.deepcopy(base); changed[field] = value; add(kind["name"], changed, f"{field}: {label}")
    changed = copy.deepcopy(base); changed["extraKey"] = 1; add(kind["name"], changed, "extra key")
    add(kind["name"], list(base.values()), "whole: list of its values")
for label, value in {"null": None, "number": 7, "string": "x", "empty list": []}.items():
    add("tournament-created", value, f"whole: {label}")

open(f"{work}/cases.jsonl", "w").write("".join(json.dumps({"name": c["name"], "data": c["data"]}) + "\n" for c in cases))
json.dump(labels, open(f"{work}/labels.json", "w")); json.dump(names, open(f"{work}/names.json", "w"))
print(len(cases), "cases in", work)
