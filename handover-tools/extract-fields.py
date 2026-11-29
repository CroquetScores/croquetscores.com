import re, json, sys
files=[
 "src/domain/aggregates/accounts/events/accountEvents.ts",
 "src/domain/aggregates/tournaments/events/tournamentEvents.ts",
 "src/domain/aggregates/tournaments/competitions/events/competitionEvents.ts",
 "src/domain/aggregates/tournaments/commentaries/events/commentaryEvents.ts",
 "src/domain/aggregates/tournaments/manager-notes/events/managerNoteEvents.ts",
]
helpers={"text":"text","optionalText":"optional text","number":"number","optionalNumber":"optional number",
         "whole":"number","yesOrNo":"yes/no","texts":"texts","numbers":"numbers"}
special={"role":("role","text"),"tieBreakCode":("tieBreak","text"),"maximumHoops":("maximumHoops","number|null|absent"),"advantage":("advantage","optional yes/no")}
# the shared tournament() reader
tournament=[("name","text"),("starts","text"),("finishes","text"),("format","text"),("sport","text"),("country","text"),
            ("region","optional text"),("subtitle","optional text"),("levelTestsDrawn","optional yes/no (absent = no)"),
            ("national","yes/no"),("international","yes/no"),("address","text")]
out=[]
for f in files:
    s=open(f).read()
    i=s.index("registry")  # the naming function
    body=s[s.index("export const name"):]
    blocks=re.split(r'\n\s*\.name\(', "\n"+body)[1:]
    for b in blocks:
        m=re.match(r'\s*([A-Za-z]+),\s*"([a-z0-9-]+)"',b)
        cls,name=m.group(1),m.group(2)
        fields=[]
        for h,t in helpers.items():
            for fm in re.finditer(r'\b'+h+r'\(said, "([A-Za-z]+)"\)',b):
                fields.append((fm.group(1),t))
        for sp,(fn,t) in special.items():
            if re.search(r'\b'+sp+r'\(said\)',b): fields.append((fn,t))
        if re.search(r'\btournament\(said\)',b): fields+=tournament
        for fm in re.finditer(r'said\["([A-Za-z]+)"\]',b):
            if fm.group(1) not in [x for x,_ in fields]:
                fields.append((fm.group(1),"DIRECT"))
        for fm in re.finditer(r'said\["([A-Za-z]+)"\]\s*===\s*undefined',b):
            for i,(fn,t) in enumerate(fields):
                if fn==fm.group(1) and not t.startswith("optional") and not t.startswith("number|null"):
                    fields[i]=(fn,"optional "+t)
        # keep order of first appearance, drop dups
        seen=set(); uniq=[]
        for x in fields:
            if x[0] in seen: continue
            seen.add(x[0]); uniq.append(x)
        out.append({"class":cls,"name":name,"file":f,"fields":uniq})
json.dump(out,open('handover-tools/fields.json','w'),indent=1)
print(len(out),"kinds")
from collections import Counter
c=Counter(t for k in out for _,t in k["fields"])
print(c)
print("kinds with no fields besides createdBy/occurredAt:",[k["name"] for k in out if not k["fields"]])
print("DIRECT:",[(k["name"],f) for k in out for f,t in k["fields"] if t=="DIRECT"])
names={f for k in out for f,_ in k["fields"]}
print(len(names),"distinct field names")
