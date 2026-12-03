// How often an address may ask for pages (pageRateLimit.feature).
//
// Every public page is drawn from the database, so a program that opens them
// faster than a reader could holds every connection the site has, and the
// readers who come in the meantime are told the site is busy. Counting pages
// by address and refusing the ones past the allowance keeps the site for them.
//
// Kept here and not by the rate limit plugin the API and the help search use:
// the plugin counts by the machine's clock, and what is being specified is
// that the count starts again when a minute is over, which the scenarios can
// only say by moving the site's clock. A fixed minute is what it is too, and
// is what the plugin does.
//
// Counted in this process, as the site's other limits are (helpSearch.ts). A
// second copy of the site would count for itself, which is accepted while
// there is one.
import type { FastifyInstance, FastifyRequest } from "fastify";

import { loggedAsInformation } from "./errors.js";
import { assetsPath } from "./assets.js";
import { readerOf } from "./reader.js";
import { ipAddressOf } from "./trustedProxy.js";

const aMinute = 60 * 1000;

// More addresses than a site has readers in a minute, so that the count cannot
// grow without end under a program that makes its addresses up.
const addressesCounted = 100_000;

// What is served is not a page of its own: the files a page is made of, which
// a page asks for several of at once, and what the API and the test control
// answer, each of which has its own limit or none.
const notPages: readonly string[] = [
  assetsPath,
  "/admin/assets/",
  "/api/",
  "/__test/",
];

const isAPage = (request: FastifyRequest): boolean => {
  if (request.method !== "GET" && request.method !== "HEAD") return false;
  const path = request.url.split("?")[0] ?? "";
  return !notPages.some((prefix) => path.startsWith(prefix));
};

interface Count {
  readonly startedAt: number;
  asked: number;
}

/**
 * Refuses a page asked for by an address that has already asked for
 * `requestsAMinute` in the minute since it began, with 429 and how long to
 * wait. A reader who is signed in is not counted: the site knows who they are,
 * and an address shared by a club or a school is not made to stand for all of
 * them.
 */
export const registerPageLimit = (
  server: FastifyInstance,
  requestsAMinute: number,
  clock: () => Date,
): void => {
  const counts = new Map<string, Count>();

  // Counts are kept in the order their minutes began, since one that ends is
  // taken out and put back at the end when its address is next counted. So the
  // ones that have ended are all at the front, and clearing stops at the first
  // that has not: a program making up addresses is not made to cost the site a
  // walk through every one it has made.
  const makeRoom = (now: number): void => {
    for (const [address, count] of counts) {
      if (count.startedAt + aMinute > now) break;
      counts.delete(address);
    }
    // Still full: every address is within its minute. The first goes, which
    // is the one nearest to being forgotten anyway.
    if (counts.size >= addressesCounted) {
      const oldest = counts.keys().next().value;
      if (oldest !== undefined) counts.delete(oldest);
    }
  };

  server.addHook("onRequest", (request, reply, done) => {
    if (!isAPage(request) || readerOf(request) !== undefined) {
      done();
      return;
    }
    const now = clock().getTime();
    const address = ipAddressOf(request);
    let count = counts.get(address);
    if (count === undefined || count.startedAt + aMinute <= now) {
      if (counts.size >= addressesCounted) makeRoom(now);
      count = { startedAt: now, asked: 0 };
      // Taken out first, so that it goes to the end and not where it was.
      counts.delete(address);
      counts.set(address, count);
    }
    count.asked += 1;
    if (count.asked <= requestsAMinute) {
      done();
      return;
    }
    const wait = Math.max(
      1,
      Math.ceil((count.startedAt + aMinute - now) / 1000),
    );
    reply.header("retry-after", String(wait));
    done(
      Object.assign(new Error(`Too many requests. Try again in ${wait}s.`), {
        statusCode: 429,
        code: "RateLimit.PagesPerMinute",
        // An address that has used its allowance is nothing to look at.
        [loggedAsInformation]: true,
      }),
    );
  });
};
