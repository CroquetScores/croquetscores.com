// Runs npm audit over package-lock.json and says whether the run may go on:
// it fails on an advisory of high or critical severity that is not written
// down in npm-audit-ignore.json as not reaching the site.
// specs/infrastructure/scripts/npm-audit.feature says why the whole lock file
// is checked, and why at that severity.
//
// npm audit has no list of its own of what to leave out (its configuration
// can only raise or lower the severity), so this reads one. Each entry is
// { "advisory": "GHSA-...", "reason": "..." }: the advisory's GitHub id, as
// the address npm gives for it ends in, and why it does not reach the site.
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const failing = new Set(["high", "critical"]);

// The GitHub id of an advisory, which npm gives only as the end of its address.
// npm's numeric id is not used, since it is npm's alone and is not what the
// advisory is known by anywhere a reader would look it up.
const idOf = (advisory) => advisory.url.split("/").pop();

// The advisories in what npm audit --json said, once each. A package's entry
// names in "via" the advisories against it, as objects, and the packages it is
// vulnerable through, as names, which are entries of their own and are not
// followed here.
const advisoriesIn = (report) => {
  const found = new Map();
  for (const vulnerability of Object.values(report.vulnerabilities ?? {})) {
    for (const via of vulnerability.via) {
      if (typeof via === "object" && !found.has(idOf(via))) {
        found.set(idOf(via), via);
      }
    }
  }
  return found;
};

// What the audit says and whether it passes, given what npm audit --json said
// and the entries of npm-audit-ignore.json. Apart from running npm, so that the
// scenarios can give it any answer npm might.
export const judge = (report, ignored) => {
  if (report.error) {
    return {
      passes: false,
      said: [
        `npm audit could not be run: ${report.error.summary ?? ""} ${report.error.detail ?? ""}`.trim(),
      ],
    };
  }
  const said = [];
  let passes = true;
  const found = advisoriesIn(report);
  const reasons = new Map(
    ignored.map((entry) => [entry.advisory, entry.reason]),
  );
  for (const [id, advisory] of found) {
    const line = `${id} (${advisory.severity}) in ${advisory.name}: ${advisory.title} ${advisory.url}`;
    const reason = reasons.get(id);
    if (reasons.has(id)) {
      said.push(`${line}\n  Ignored: ${reason}`);
    } else if (failing.has(advisory.severity)) {
      said.push(`${line}\n  Fails the run.`);
      passes = false;
    } else {
      said.push(`${line}\n  Reported, below high severity.`);
    }
  }
  for (const [id, reason] of reasons) {
    if (!reason?.trim()) {
      said.push(`${id} is ignored without a reason.`);
      passes = false;
    }
    if (!found.has(id)) {
      said.push(`${id} is ignored, and npm audit no longer reports it.`);
      passes = false;
    }
  }
  if (found.size === 0 && said.length === 0)
    said.push("npm audit found no advisories.");
  return { passes, said };
};

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  // The repository's root, wherever this is started from, since the lock file
  // npm audit reads and the ignore list are both there.
  const root = dirname(dirname(fileURLToPath(import.meta.url)));
  // npm audit ends in failure when it finds anything at all, which is not this
  // script's judgement of it, so how it ended is not looked at: what it said is.
  // shell is for Windows, where npm is a batch file that cannot be run without one.
  const run = spawnSync("npm", ["audit", "--json"], {
    cwd: root,
    encoding: "utf8",
    shell: process.platform === "win32",
  });
  let report;
  try {
    report = JSON.parse(run.stdout);
  } catch {
    report = {
      error: {
        summary: `${run.stdout}${run.stderr}`.trim() || "it said nothing",
      },
    };
  }
  const ignored = JSON.parse(
    readFileSync(join(root, "npm-audit-ignore.json"), "utf8"),
  );
  const { passes, said } = judge(report, ignored);
  console.log(said.join("\n"));
  process.exit(passes ? 0 : 1);
}
