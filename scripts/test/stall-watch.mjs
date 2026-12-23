// A Cucumber formatter that prints nothing and watches for a run that has
// stopped. Once, with a worker gone from under it, a run sat for twenty minutes
// at its last scenario, idle, and said nothing: Cucumber waits for a worker that
// will never answer, and a person watching a progress bar that is not moving
// cannot tell that from a slow one.
//
// When no scenario has finished for the limit, it says which scenarios were
// still running and fails the run, so that the stall is a failure with a name
// on it. The limit between scenarios is ten minutes, which no scenario here
// comes near (a step is given three minutes at the most), or
// CUCUMBER_STALL_MINUTES. Before the first scenario has started it is twenty,
// or CUCUMBER_START_STALL_MINUTES, since that is the run loading.
//
// The watch begins with the run and not with its first scenario. It began there
// once, so that loading was not counted against a run, and a run that hung
// before it reached a first scenario then sat for two hours and twenty minutes
// with nothing to say.
import { Formatter } from "@cucumber/cucumber";
import { clearInterval, setInterval } from "node:timers";
import { startMinutes, stallMinutes } from "./stall-limit.mjs";

export default class StallWatch extends Formatter {
  constructor(options) {
    super(options);
    // Read when a run begins and not when this module is loaded, so that the
    // limits in force are the settings' of that run.
    const betweenScenarios = stallMinutes() * 60_000;
    let limit = startMinutes() * 60_000;
    const pickles = new Map();
    const testCases = new Map();
    const running = new Map();
    let lastProgress = Date.now();
    let started = false;

    const check = () => {
      if (Date.now() - lastProgress < limit) return;
      clearInterval(timer);
      const names = [...running.values()].map(
        ({ uri, name }) => `  ${name} # ${uri}`,
      );
      console.error(
        `\nNo scenario has finished for ${limit / 60_000} minutes, so the run is stopped as stalled.\n` +
          `Still running:\n${names.join("\n") || "  (none started)"}`,
      );
      process.exit(1);
    };

    // Checked often enough to name a stall soon after it begins, and never
    // less often than the shortest limit is long.
    const timer = setInterval(
      check,
      Math.min(15_000, betweenScenarios / 2, limit / 2),
    );
    // Not a reason for the process to stay alive once the run is done.
    timer.unref();

    options.eventBroadcaster.on("envelope", (envelope) => {
      if (envelope.pickle !== undefined) {
        pickles.set(envelope.pickle.id, envelope.pickle);
      } else if (envelope.testCase !== undefined) {
        testCases.set(envelope.testCase.id, envelope.testCase.pickleId);
      } else if (envelope.testCaseStarted !== undefined) {
        const { id, testCaseId } = envelope.testCaseStarted;
        const pickle = pickles.get(testCases.get(testCaseId));
        running.set(id, { name: pickle?.name, uri: pickle?.uri });
        // The first scenario starting is the run having loaded: it is progress,
        // and from here the shorter limit between scenarios is the one in force.
        if (!started) {
          started = true;
          limit = betweenScenarios;
          lastProgress = Date.now();
        }
      } else if (envelope.testCaseFinished !== undefined) {
        running.delete(envelope.testCaseFinished.testCaseStartedId);
        lastProgress = Date.now();
      } else if (envelope.testRunFinished !== undefined) {
        clearInterval(timer);
      }
    });
  }
}
