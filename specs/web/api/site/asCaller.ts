// What the features of the website's own interface share in asking it: a plain
// request as the caller makes it, with the session they hold and the key they
// chose to send, either, both or neither, from the website the specs serve.
import { strict as assert } from "node:assert";

import type { WebWorld } from "../../support/world.js";
import { answered, asked, bearer, sceneOf } from "../v1/apiOfApps.js";

export const askedAsCaller = async (
  world: WebWorld,
  path: string,
): Promise<void> => {
  const { session, sends } = sceneOf(world);
  await asked(world, path, {
    "x-forwarded-host": "croquetscores.com",
    ...(session === undefined ? {} : { cookie: `session=${session}` }),
    ...(sends === undefined ? {} : bearer(sends)),
  });
};

/** A list the answer holds, by the name it is held under. */
export const listOf = (world: WebWorld, name: string): readonly unknown[] => {
  const found = answered(world).body[name];
  assert.ok(Array.isArray(found), `The answer held no ${name}.`);
  return found as readonly unknown[];
};
