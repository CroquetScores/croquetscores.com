// The first thing npm run dev says, run by predev before anything is built:
// that the builds to come can take a while. cargo says nothing while it builds,
// so without it all that is on the screen for minutes is npm's line naming the
// script, and it looks as if it has stopped (dev-warning.feature).
console.log(
  "Building the help, the version and the site. The first time, and after a change to the Rust code, this can take a few minutes, with nothing on the screen while cargo works.",
);
