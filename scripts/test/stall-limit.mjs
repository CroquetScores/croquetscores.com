// How long a run may go without a scenario finishing before it is called
// stalled, in minutes, as the settings give it: CUCUMBER_STALL_MINUTES or ten.
//
// A limit that is not a finite number above zero would be passed over as one:
// "10m" is NaN and "" is 0, and either makes the first check after the first
// scenario call the run stalled with nothing said about why, and Infinity never
// calls it so. It is refused instead, naming the setting. It is a module of its
// own so that scripts/test/run-cucumber.mjs can ask before it starts a run,
// where the refusal is the whole of what is printed, and not only when Cucumber
// loads the formatter, where it comes wrapped in the loader's own trace.
// Read from the settings each time it is asked, and not once when this module
// is loaded, so that a limit changed between runs is the one that is used.
const minutesFrom = (setting, fallback) => {
  const written = process.env[setting];
  const minutes = Number(written ?? fallback);
  if (!(Number.isFinite(minutes) && minutes > 0)) {
    throw new Error(
      `${setting} must be a number of minutes above zero, not ${JSON.stringify(written)}.`,
    );
  }
  return minutes;
};

export const stallMinutes = () => minutesFrom("CUCUMBER_STALL_MINUTES", 10);

// How long a run may take to get its first scenario started, in minutes:
// CUCUMBER_START_STALL_MINUTES or twenty. Longer than the limit between
// scenarios because it is the time a run spends loading, and a runner is slower
// at that than a scenario is at anything. It is not counted from the first
// scenario, as the limit between them is, because a run that never gets so far
// is the one that went two hours and twenty minutes unnoticed.
export const startMinutes = () =>
  minutesFrom("CUCUMBER_START_STALL_MINUTES", 20);
