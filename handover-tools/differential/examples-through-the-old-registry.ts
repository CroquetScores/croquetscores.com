import { readFileSync, readdirSync } from "node:fs";
import { strict as assert } from "node:assert";
import { EventRegistry } from "../../src/domain/common/EventRegistry.ts";
import { nameAccountEvents } from "../../src/domain/aggregates/accounts/events/accountEvents.ts";
import { nameTournamentEvents } from "../../src/domain/aggregates/tournaments/events/tournamentEvents.ts";
import { nameCompetitionEvents } from "../../src/domain/aggregates/tournaments/competitions/events/competitionEvents.ts";
import { nameCommentaryEvents } from "../../src/domain/aggregates/tournaments/commentaries/events/commentaryEvents.ts";
import { nameManagerNoteEvents } from "../../src/domain/aggregates/tournaments/manager-notes/events/managerNoteEvents.ts";

const registry = nameManagerNoteEvents(nameCommentaryEvents(nameCompetitionEvents(nameTournamentEvents(nameAccountEvents(new EventRegistry())))));
const folder = `${process.cwd()}/specs/rust/domain/events/examples`;
const names = registry.names();
let same = 0; const different: string[] = [];
for (const name of names) {
  const kept = JSON.parse(readFileSync(`${folder}/${name}.json`, "utf8"));
  // the registry reads what was kept, and the old site writes it down again
  try {
    const event = registry.readBack({ name, data: kept });
    const written = JSON.parse(JSON.stringify(registry.writeDown(event).data));
    assert.deepEqual(written, kept);
    same++;
  } catch (failure) { different.push(`${name}: ${String(failure).split("\n")[0]}`); }
}
console.log(names.length, "kinds; same:", same, "; different:", different);
console.log("files:", readdirSync(folder).length);
