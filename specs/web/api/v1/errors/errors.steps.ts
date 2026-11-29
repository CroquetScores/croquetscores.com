// What the API says when it has nothing to give (errors.feature). Refusals of a
// request are asked of the routes that make them, in their own features.
import { When } from "@cucumber/cucumber";
import { request as httpRequest } from "node:http";

import type { WebWorld } from "../../../support/world.js";
import { asked, bearer, keyMade, sceneOf, type Answer } from "../apiOfApps.js";

When("the API is asked for its own address", async function (this: WebWorld) {
  await asked(this, "/api/v1", bearer(keyMade(this)));
});

When(
  "the API is asked for an address there is nothing at",
  async function (this: WebWorld) {
    await asked(this, "/api/v1/nothing-here", bearer(keyMade(this)));
  },
);

// Sent by Node's own client and not by fetch, which will not send a TRACE: what
// the site answers is what is asked about, whatever method asks it.
When(
  "the API is asked by {string} for an address there is nothing at",
  async function (this: WebWorld, method: string) {
    const answer = await new Promise<Answer>((resolve, reject) => {
      const request = httpRequest(
        `${this.baseUrl!}/api/v1/nothing-here`,
        {
          method,
          headers: {
            ...bearer(keyMade(this)),
            ...(method === "QUERY" ? { "content-type": "text/plain" } : {}),
          },
        },
        (response) => {
          const parts: Buffer[] = [];
          response.on("data", (part: Buffer) => parts.push(part));
          response.on("end", () => {
            const text = Buffer.concat(parts).toString("utf8");
            // What is not JSON is said as it was, so that a scenario that
            // meets it fails there and does not wait for an answer that has
            // already come.
            try {
              resolve({
                status: response.statusCode ?? 0,
                headers: new Headers(
                  Object.entries(response.headers).flatMap(([name, value]) =>
                    value === undefined ? [] : [[name, String(value)] as const],
                  ),
                ),
                body:
                  text === ""
                    ? {}
                    : (JSON.parse(text) as Record<string, unknown>),
              });
            } catch {
              reject(
                new Error(
                  `${method} was answered ${String(response.statusCode)} with what is not JSON: ${text}`,
                ),
              );
            }
          });
        },
      );
      request.on("error", reject);
      request.end();
    });
    sceneOf(this).answer = answer;
  },
);

When(
  "the API is asked for a tournament whose id has a slash in it",
  async function (this: WebWorld) {
    // %2F is a slash that is part of the segment and not between two.
    await asked(
      this,
      "/api/v1/tournaments/spring%2Fopen/permissions",
      bearer(keyMade(this)),
    );
  },
);
