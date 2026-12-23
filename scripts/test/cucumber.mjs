// Cucumber's settings, one profile to each kind of run. Cucumber finds a
// configuration file in the project's root unless it is told otherwise, so
// every script that runs it says --config scripts/test/cucumber.mjs. The paths
// and the loader below are still from the root, where it is run.
//
// JavaScript rather than JSON so that what every profile shares is written
// once. A support folder added to one copy of the import list and missed in
// another would load the steps for some runs and not others, and the scenarios
// would fail in one script for a reason nowhere in the code.
//
// The specs Cucumber for JavaScript carries out are those of the repository's
// own tooling (scripts/test/tooling-specs.mjs says where). Every other feature
// under specs/ is the site's, and cargo carries it out.
import { toolingFolders } from "./tooling-specs.mjs";

const tooling = {
  import: [
    ...toolingFolders.map((folder) => `${folder}**/*.steps.ts`),
    "specs/tooling/support/**/*.ts",
  ],
  // Registered in each worker thread, which does not inherit the tsx the main
  // thread was started with. scripts/test/cucumber-loader.mjs says why it is
  // needed.
  loader: ["./scripts/test/cucumber-loader.mjs"],
  // Six is the cores of the machine this is worked on, and CI asks for its own
  // number on the command line, which overrides this one.
  parallel: 6,
  formatOptions: {
    snippetInterface: "async-await",
  },
};

// Each profile writes its reports under its own name, so running one script
// does not overwrite what another last reported. The summary is how long the
// run took as a whole, which the progress bar prints and then scrolls away.
// They go in reports/ unless CUCUMBER_REPORTS_FOLDER names another, which a
// run started inside another run is given so as not to write over its reports.
const folder = process.env.CUCUMBER_REPORTS_FOLDER ?? "reports";
// Each target is quoted because Cucumber splits a format at its colons, and on
// Windows an absolute folder starts with a drive letter and a colon.
const reports = (name) => [
  "progress-bar",
  `html:"${folder}/${name}.html"`,
  `summary:"${folder}/${name}-summary.txt"`,
  // Fails a run that has stopped, naming what it stopped on. Sent to a file
  // because it writes nothing, and a formatter given standard output has it to
  // itself, which left the progress bar with none.
  `./scripts/test/stall-watch.mjs:"${folder}/stall-watch.txt"`,
];

// Every feature of the tooling, for npm run test:tooling.
export default {
  ...tooling,
  paths: toolingFolders.map((folder) => `${folder}**/*.feature`),
  format: reports("cucumber"),
};

// No paths: scripts/test/test-changed.mjs names the features to run.
export const changed = {
  ...tooling,
  format: reports("cucumber-changed"),
};
