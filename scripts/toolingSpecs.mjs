// Where the specs Cucumber for JavaScript carries out are: those of the
// repository's own tooling, the scripts that run the scenarios and the guard
// Claude Code runs before an edit. Every other feature under specs/ is the
// site's and is carried out by cargo. They are named by folder rather than
// told apart by what their steps are written in, because specs/infrastructure
// holds both, the tooling's beside those of the site's infrastructure, and a
// folder is what Cucumber's settings, the runner and test:changed can all be
// given alike.
//
// Said once, here, so that the three never disagree about which feature is
// whose: one that thought a feature of the site's was Cucumber's would hand it
// to a run that has no steps for it.
export const toolingFolders = [
  "specs/infrastructure/claude/",
  "specs/infrastructure/scripts/",
];

// Given a path from the root of the repository, with forward slashes.
export const isToolingFeature = (fromRoot) =>
  toolingFolders.some((folder) => fromRoot.startsWith(folder));

// What the runner and test:changed say to do with a feature of the site's they
// leave out: run it with cargo, one target at a time, as AI.md §6 says, and not
// with npm test, which is every feature there is.
export const howToRunSiteFeatures =
  "Run each with cargo in src/, as AI.md §6 says: cargo test --locked --test <its target>, or for one of specs/domain, specs/infrastructure or specs/web, cargo test --locked --test domain, --test infrastructure or --test web, or for one of specs/application, --test application or --test application_over_postgres, whichever carries it out, then -- --input <the feature file>";
