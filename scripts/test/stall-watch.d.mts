import type { EventEmitter } from "node:events";

// What the specs see of scripts/test/stall-watch.mjs, which is not TypeScript.
// Only what the watch reads of the options Cucumber gives a formatter is named.
export default class StallWatch {
  constructor(options: {
    readonly eventBroadcaster: EventEmitter;
    readonly parsedArgvOptions: Record<string, unknown>;
  });
}
