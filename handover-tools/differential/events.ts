import { readFileSync, writeFileSync } from "node:fs";
import { EventRegistry } from "../../src/domain/common/EventRegistry.ts";
import { nameAccountEvents } from "../../src/domain/aggregates/accounts/events/accountEvents.ts";
import { nameTournamentEvents } from "../../src/domain/aggregates/tournaments/events/tournamentEvents.ts";
import { nameCompetitionEvents } from "../../src/domain/aggregates/tournaments/competitions/events/competitionEvents.ts";
import { nameCommentaryEvents } from "../../src/domain/aggregates/tournaments/commentaries/events/commentaryEvents.ts";
import { nameManagerNoteEvents } from "../../src/domain/aggregates/tournaments/manager-notes/events/managerNoteEvents.ts";
const registry = nameManagerNoteEvents(nameCommentaryEvents(nameCompetitionEvents(nameTournamentEvents(nameAccountEvents(new EventRegistry())))));
const dir = process.argv[2]!;
const out: string[] = [];
for (const line of readFileSync(`${dir}/cases.jsonl`, "utf8").split("\n").filter(Boolean)) {
  const { name, data } = JSON.parse(line);
  try { registry.readBack({ name, data }); out.push("accept"); } catch { out.push("refuse"); }
}
writeFileSync(`${dir}/ts.out`, out.join("\n") + "\n");
console.log(out.length, "decided by the old site");
