// Runs every feature of the site's but those of specs/web in shards side by
// side, for npm run test:without-web and npm test (test-without-web.feature).
//
//   npm run test:without-web
//   npm run test:without-web -- --shards 3
//
// The features of specs/domain, specs/infrastructure and specs/web-units are
// carried out by a test target each, domain, infrastructure and web_units, and
// those of specs/application by two, application and application_over_postgres
// (docs/SETUP.md §8), and cargo runs them one after another. They are built once by
// cargo and then shared out among shards as CI's are, the runners that carry
// out a share each to every shard and the others in the order of their names
// to each shard in turn, and each shard runs its targets' programs itself, in
// their crates' folders as cargo would: asked to, every cargo but one would
// wait on the lock of the build.
//
// TEST_WITHOUT_WEB_TARGETS names a JSON file listing the targets in place of building
// them, each with the command that runs it, which is how the feature's
// scenarios run this with stand-ins.
import { spawnSync } from "node:child_process";
import {
  appendFileSync,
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

const shards = shardsFrom(process.argv.slice(2), "test:without-web");
const workspace = join(root, "src");

// Every test target but the runner of specs/web, as cargo built it: its name,
// its crate, its crate's folder and the command that runs it.
const built = () => {
  const metadata = spawnSync(
    "cargo",
    ["metadata", "--no-deps", "--format-version", "1", "--locked"],
    { cwd: workspace, encoding: "utf8", maxBuffer: 1 << 28 },
  );
  if (metadata.status !== 0) refuse("cargo metadata failed.");
  const crateOf = new Map(
    JSON.parse(metadata.stdout).packages.map((crate) => [
      crate.manifest_path,
      crate.name,
    ]),
  );
  // The build's own messages go to the terminal as cargo writes them, and what
  // it built is read from the JSON it writes beside them.
  const build = spawnSync(
    "cargo",
    [
      "test",
      "--locked",
      "--workspace",
      "--exclude",
      "croquetscores-web-specs",
      "--no-run",
      "--message-format=json-render-diagnostics",
    ],
    {
      cwd: workspace,
      encoding: "utf8",
      maxBuffer: 1 << 28,
      stdio: ["ignore", "pipe", "inherit"],
    },
  );
  if (build.status !== 0) refuse("The site's features did not build.");
  return build.stdout
    .split("\n")
    .filter((line) => line.startsWith("{"))
    .map((line) => JSON.parse(line))
    .filter(
      (message) =>
        message.reason === "compiler-artifact" &&
        message.executable &&
        message.target.kind.includes("test"),
    )
    .map((message) => ({
      name: message.target.name,
      crate: crateOf.get(message.manifest_path),
      folder: dirname(message.manifest_path),
      command: [message.executable],
    }));
};

const standIns = process.env.TEST_WITHOUT_WEB_TARGETS;
const targets = (
  standIns === undefined ? built() : JSON.parse(readFileSync(standIns, "utf8"))
).sort((one, other) =>
  // By the code of each character, as CI's shards sort them with LC_ALL=C.
  one.name < other.name ? -1 : one.name > other.name ? 1 : 0,
);

// The targets every shard runs, each told its share with --shard, rather than
// given to one shard whole: the runners over Postgres, that of
// specs/application's features, a quarter of an hour of them
// (application.feature), that of specs/infrastructure's
// (infrastructure.feature), and that of specs/web-units' (web_units.feature).
// CI's shards share them out too.
const sharedOut = new Set([
  "application_over_postgres",
  "infrastructure",
  "web_units",
]);
const whole = targets.filter((target) => !sharedOut.has(target.name));
const split = targets.filter((target) => sharedOut.has(target.name));

// The command that runs a target, or a share of one, again on its own, in src/.
const alone = ({ target, share }) =>
  `cargo test --locked -p ${target.crate} --test ${target.name}${share === undefined ? "" : ` -- --shard ${share}`}`;

const { folder: shardsFolder, each } = shardFolders(
  "without-web-shards",
  shards,
);

const started = Date.now();
console.log(
  `Running ${targets.length} targets of the site's features in ${shards} shard${shards === 1 ? "" : "s"}, each saying what it says in ${said(shardsFolder)}/<shard>/output.txt`,
);

const runShard = async (index) => {
  const share = `${index}/${shards}`;
  const output = join(each[index - 1], "output.txt");
  // Its share of each target shared out first, as the longest, and then its
  // own targets.
  const mine = [
    ...split.map((target) => ({ target, share })),
    ...whole
      .filter((_, at) => at % shards === index - 1)
      .map((target) => ({ target })),
  ];
  const failed = [];
  for (const run of mine) {
    const { target } = run;
    appendFileSync(output, `\n==> ${target.name} (${target.crate})\n`);
    const [command, ...args] = target.command;
    const told = run.share === undefined ? [] : ["--shard", run.share];
    if (
      !(await runTo(output, command, [...args, ...told], {
        cwd: target.folder,
      }))
    ) {
      failed.push(run);
    }
  }
  console.log(
    `Shard ${share} ${failed.length === 0 ? "passed" : "failed"} in ${taken(Date.now() - started)}: ${mine.length} target${mine.length === 1 ? "" : "s"}, ${failed.length} failed`,
  );
  return failed;
};

const failed = (
  await Promise.all(Array.from({ length: shards }, (_, at) => runShard(at + 1)))
).flat();

// Every shard's failures together, each as the command that runs it again.
const kept = join(reports, "without-web-failed.txt");
mkdirSync(reports, { recursive: true });
writeFileSync(kept, failed.map((run) => `${alone(run)}\n`).join(""));

if (failed.length > 0) {
  console.log(
    `\n${failed.length} target${failed.length === 1 ? "" : "s"} failed, kept in ${said(kept)}. To run one again on its own, in src/:`,
  );
  for (const run of failed) console.log(`  ${alone(run)}`);
  console.log(
    `\nWhat each said is in its shard's output.txt in ${said(shardsFolder)}, after a line that names it.`,
  );
}

console.log(
  `\nThe site's features but specs/web in ${taken(Date.now() - started)}: ${failed.length === 0 ? "passed" : "FAILED"}`,
);
process.exit(failed.length === 0 ? 0 : 1);
