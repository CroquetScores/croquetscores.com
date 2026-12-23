// Runs every feature of specs/web in shards side by side, for npm run test:web
// and npm test (test-web.feature).
//
//   npm run test:web
//   npm run test:web -- --shards 3
//
// The runner of specs/web runs one scenario at a time, since its scenarios
// share one site, so a run of all of them left every core but one waiting. It
// is started once to each share instead, told it with --shard as CI's shards
// are, each with a site, a database and a browser of its own: half as many
// shards as cores, since each is three processes and not one, and no more
// than four (scripts/test/shards.mjs).
//
// Each shard writes what it says and its reports to a folder of its own, so
// that none writes over another's web-failed.txt, and what they say is not
// printed as they say it, since several at once would be read as none.
//
// TEST_WEB_RUNNER names a script to run with Node in place of the runner,
// given what the runner would be given, which is how the feature's scenarios
// run this without a site.
import { spawnSync } from "node:child_process";
import {
  cpSync,
  existsSync,
  mkdirSync,
  readFileSync,
  writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";

import {
  refuse,
  reports,
  root,
  runTo,
  said,
  shardFolders,
  shardsFrom,
  taken,
} from "./shards.mjs";

const shards = shardsFrom(process.argv.slice(2), "test:web");

// The runner, or the scenario's stand-in for it.
const standIn = process.env.TEST_WEB_RUNNER;
const runner =
  standIn === undefined
    ? {
        command: "cargo",
        arguments: ["test", "--locked", "--test", "web", "--"],
        folder: join(root, "src"),
      }
    : { command: process.execPath, arguments: [standIn], folder: root };

// Built once before the shards start, and not by each of them at once, where
// all but one would only wait on cargo's lock and then find it built. Said as it
// builds, since a build that fails says why here.
// The site's programs are built as each shard's runner builds them
// (specs/web/support/running/site.rs), so that the shards find nothing left to build.
if (standIn === undefined) {
  const builds = [
    ["test", "--locked", "--test", "web", "--no-run"],
    [
      "build",
      "--locked",
      "--bins",
      "--package",
      "croquetscores-web",
      "--package",
      "croquetscores-infrastructure",
    ],
  ];
  for (const build of builds) {
    const { status } = spawnSync("cargo", build, {
      cwd: runner.folder,
      stdio: "inherit",
    });
    if (status !== 0) refuse(`cargo ${build.join(" ")} failed.`);
  }
}

const { folder: shardsFolder, each } = shardFolders("web-shards", shards);

const started = Date.now();
console.log(
  `Running specs/web in ${shards} shard${shards === 1 ? "" : "s"}, each saying what it says in ${said(shardsFolder)}/<shard>/output.txt`,
);

const runShard = async (index) => {
  const share = `${index}/${shards}`;
  const folder = each[index - 1];
  const output = join(folder, "output.txt");
  const passed = await runTo(
    output,
    runner.command,
    [...runner.arguments, "--shard", share],
    {
      cwd: runner.folder,
      env: { ...process.env, CUCUMBER_REPORTS_FOLDER: folder },
    },
  );
  const text = existsSync(output) ? readFileSync(output, "utf8") : "";
  // The runner's own count, as "8541 scenarios (8534 passed, 7 failed)".
  const counted = [...text.matchAll(/^\d+ scenarios? \(.*\)$/gm)].at(-1)?.[0];
  console.log(
    `Shard ${share} ${passed ? "passed" : "failed"} in ${taken(Date.now() - started)}${counted === undefined ? "" : `: ${counted}`}`,
  );
  const failedFile = join(folder, "web-failed.txt");
  const failed = existsSync(failedFile)
    ? readFileSync(failedFile, "utf8").split("\n").filter(Boolean)
    : [];
  return { share, passed, failed, output };
};

const results = await Promise.all(
  Array.from({ length: shards }, (_, at) => runShard(at + 1)),
);

// Every shard's failures together, kept as one run would have kept them.
const failed = results.flatMap((result) => result.failed);
mkdirSync(reports, { recursive: true });
writeFileSync(
  join(reports, "web-failed.txt"),
  failed.map((line) => `${line}\n`).join(""),
);

// What each shard's sites were asked, gathered where croquetscores-check-routes
// reads it, each file under the name its run gave it, which no other shares.
const routeHits = join(reports, "route-hits");
for (const result of results) {
  const kept = join(dirname(result.output), "route-hits");
  if (existsSync(kept)) cpSync(kept, routeHits, { recursive: true });
}

// A shard that failed and named no scenario failed some other way, such as its
// site not starting, which only what it said can tell.
const unnamed = results.filter(
  (result) => !result.passed && result.failed.length === 0,
);
for (const result of unnamed) {
  console.error(
    `Shard ${result.share} failed without naming a scenario. What it said is in ${said(result.output)}`,
  );
}

if (failed.length > 0) {
  console.log(
    `\n${failed.length} scenario${failed.length === 1 ? "" : "s"} failed, kept in ${said(join(reports, "web-failed.txt"))}:`,
  );
  for (const line of failed) console.log(`  ${line}`);
  console.log(
    `\nThe command that runs each again on its own is at the end of its shard's output.txt in ${said(shardsFolder)}.`,
  );
}

const passed = results.every((result) => result.passed);
console.log(
  `\nspecs/web in ${taken(Date.now() - started)}: ${passed ? "passed" : "FAILED"}`,
);
process.exit(passed ? 0 : 1);
