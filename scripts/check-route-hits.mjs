// "npm run test:routes" after a run of specs/web. Names every route the site
// registers that no scenario of the run asked, and fails where there is one,
// so that a route added without a scenario is found by the pull request that
// adds it. Run under tsx, as the package script does, since the site is
// TypeScript.
//
// The routes are the site's own, got by building it and listening to Fastify
// as each is registered, so that the several ways a route is registered (a
// call for one method, a list of methods, a catch-all) are all seen and none
// is looked for in the text of the code. The routes asked are the requests the
// run's sites logged, which specs/web/support/routeHits.ts keeps a file of for
// each worker. Each request is matched to the route Fastify's own router would
// have chosen, so that /:year/:sport and /players/:slug are told apart as the
// site tells them.
//
// A route that was asked is not a route that was asserted: a page that is
// loaded on the way to another counts. What this finds is the route that no
// scenario so much as reached, which is the one nobody was looking at.
//
// What is knowingly not asked is in scripts/routes-not-asked.txt, each with
// its reason. One that is asked after all, or is no longer a route, is
// reported too, so that the list does not outlive what it excused.
import dc from "node:diagnostics_channel";
import { randomBytes } from "node:crypto";
import { existsSync, readFileSync, readdirSync, statSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import FindMyWay from "find-my-way";

const root = dirname(dirname(fileURLToPath(import.meta.url)));

// Where the workers wrote what they were asked, or whatever is named: folders
// of such files, or files, so that the shards of a run in CI can be put
// together by naming each.
const given = process.argv.slice(2);
// Where scripts/cucumber.mjs was told to put the reports, as the run was.
const places =
  given.length > 0
    ? given
    : [
        join(
          resolve(root, process.env.CUCUMBER_REPORTS_FOLDER ?? "reports"),
          "route-hits",
        ),
      ];

const hitFiles = places.flatMap((place) => {
  if (!existsSync(place)) return [];
  return statSync(place).isDirectory()
    ? readdirSync(place, { recursive: true })
        .map((name) => join(place, String(name)))
        .filter((file) => file.endsWith(".json") && statSync(file).isFile())
    : [place];
});
if (hitFiles.length === 0) {
  console.error(
    `No record of requests was found in ${places.join(", ")}. Run the scenarios of specs/web first (npm run test:browser and npm run test:nobrowser keep one for each worker).`,
  );
  process.exit(2);
}

// ---- The site's routes

const routes = [];
dc.subscribe("fastify.initialization", (message) => {
  message.fastify.addHook("onRoute", (route) => {
    for (const method of [route.method].flat()) {
      routes.push({ method, url: route.url });
    }
  });
});

const secret = () => randomBytes(32).toString("base64");
// What the site must be told to be built, none of which it reads at that
// moment: the database is not asked for anything until a request is. Google,
// Facebook and reCAPTCHA are given so that the routes they add are there to be
// asked about.
Object.assign(process.env, {
  DATABASE_URL: "postgres://nobody@127.0.0.1:1/routes",
  PORT: "3999",
  LOG_LEVEL: "error",
  SESSION_COOKIE_SECRET: secret(),
  TOKEN_SIGNING_KEY: secret(),
  ACCOUNT_ENCRYPTION_KEY: secret(),
  ACCOUNT_EMAIL_ADDRESS_HASH_KEY: secret(),
  ADMINISTRATOR_EMAIL_ADDRESS: "administrator@example.com",
  ADMINISTRATOR_EMAIL_FROM_NAME: "The administrator",
  DATABASE_ACCESS_FILE: join(root, "reports", ".route-check-database-access"),
  GOOGLE_CLIENT_ID: "x",
  GOOGLE_CLIENT_SECRET: "x",
  FACEBOOK_APP_ID: "x",
  FACEBOOK_APP_SECRET: "x",
  RECAPTCHA_SITE_KEY: "x",
  RECAPTCHA_SECRET_KEY: "x",
});
for (const name of [
  "SMTP_HOST",
  "SMTP_PORT",
  "SMTP_USER_NAME",
  "SMTP_PASSWORD",
]) {
  process.env[name] = "";
}
delete process.env["TEST_CONTROL_TOKEN"];

const { loadConfig } = await import("../src/infrastructure/config/Config.js");
const { buildApplication } = await import("../src/web/server.js");
const application = await buildApplication(loadConfig(), {
  logger: false,
  sendsTheEmailQueue: false,
});
await application.server.ready();
await application.server.close();
await application.pool.end();

// ---- Which route a request is for

// The built files of the admin are a route each, named by a hash that changes
// with every build, and whatever Vite emits there (a script, a stylesheet, a
// chunk loaded later, a font) is named so, so they are one route here.
const builtFile = /^\/admin\/assets\/[^/]+$/;
const nameOf = (method, url) =>
  `${method === "HEAD" ? "GET" : method} ${builtFile.test(url) ? "/admin/assets/<built file>" : url}`;

// Not the routes of the scenarios' own control, which the site has only when it
// is given a token and which no deployment has.
const ours = routes.filter((route) => !route.url.startsWith("/__test"));

const router = FindMyWay({ caseSensitive: true, maxParamLength: 100 });
for (const route of ours) {
  try {
    router.on(route.method, route.url, () => {}, route);
  } catch {
    // The same method and address registered twice is one route.
  }
}

const asked = new Set();
for (const file of hitFiles) {
  for (const [method, path] of JSON.parse(readFileSync(file, "utf8"))) {
    const found = router.find(method, path);
    if (found?.store !== undefined) {
      asked.add(nameOf(found.store.method, found.store.url));
    }
  }
}

const everyRoute = [
  ...new Set(ours.map((route) => nameOf(route.method, route.url))),
]
  .filter((name) => !name.startsWith("HEAD "))
  .sort();

// ---- What is knowingly not asked

const knownFile = join(root, "scripts", "routes-not-asked.txt");
const known = new Map(
  readFileSync(knownFile, "utf8")
    .split(/\r?\n/)
    .filter((line) => line.trim() !== "" && !line.startsWith("#"))
    .map((line) => {
      const [route = "", ...why] = line.split(" -- ");
      return [route.trim(), why.join(" -- ").trim()];
    }),
);

const notAsked = everyRoute.filter((name) => !asked.has(name));
const unexcused = notAsked.filter((name) => !known.has(name));
const staleExcuses = [...known.keys()].filter(
  (name) => !everyRoute.includes(name) || asked.has(name),
);

console.log(
  `${everyRoute.length} routes, ${everyRoute.length - notAsked.length} asked by the run, ${notAsked.length - unexcused.length} knowingly not asked, ${unexcused.length} not asked and not excused.`,
);
if (unexcused.length > 0) {
  console.error(
    "\nNo scenario asked these routes. Write one, or say why not in scripts/routes-not-asked.txt:",
  );
  for (const name of unexcused) console.error(`  ${name}`);
}
if (staleExcuses.length > 0) {
  console.error(
    "\nThese are excused in scripts/routes-not-asked.txt and are asked, or are no route; take them off:",
  );
  for (const name of staleExcuses) console.error(`  ${name}`);
}
process.exit(unexcused.length + staleExcuses.length > 0 ? 1 : 0);
