// What each worker's sites were asked, kept in a file when the worker ends, so
// that croquetscores-check-routes (npm run test:routes) can say which of the
// site's routes no scenario reached. The requests are read from the site's log, which already
// says each one, so that nothing is added to the site for it and a site written
// another way need only log each request as this one does.
//
// A file to each worker, named so that two never meet: the workers of a run and
// the shards of a pull request's run each write their own, and what they have
// kept is put together by whoever reads the folder. Only the method and the
// address are kept, without what follows a question mark, which is a reader's
// and is what the check does not need.
import { AfterAll } from "@cucumber/cucumber";
import { randomBytes } from "node:crypto";
import { mkdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

import { loggedSince } from "./site.js";

// Beside the other reports, which are not kept in the repository, wherever
// scripts/cucumber.mjs was told to put them.
const folder = resolve(
  import.meta.dirname,
  "..",
  "..",
  "..",
  process.env.CUCUMBER_REPORTS_FOLDER ?? "reports",
  "route-hits",
);

const asked = (): [string, string][] => {
  const seen = new Set<string>();
  for (const line of loggedSince(0)) {
    let said: unknown;
    try {
      said = JSON.parse(line);
    } catch {
      // Not a line the site wrote as a record: something it printed.
      continue;
    }
    const request = (said as { req?: { method?: unknown; url?: unknown } }).req;
    if (
      typeof request?.method === "string" &&
      typeof request.url === "string"
    ) {
      seen.add(
        JSON.stringify([request.method, request.url.split("?")[0] ?? ""]),
      );
    }
  }
  return [...seen].map((each) => JSON.parse(each) as [string, string]);
};

AfterAll(() => {
  const requests = asked();
  // A worker that was given no scenario of the site's has nothing to say, and
  // saying it would read as a run that reached nothing.
  if (requests.length === 0) return;
  mkdirSync(folder, { recursive: true });
  writeFileSync(
    join(
      folder,
      `${String(process.pid)}-${randomBytes(4).toString("hex")}.json`,
    ),
    JSON.stringify(requests),
  );
});
