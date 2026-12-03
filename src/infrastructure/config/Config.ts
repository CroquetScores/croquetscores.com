// Settings are read once, here, and handed out as a typed object. Nothing else
// in the repository touches process.env: a second reader is a second answer.
import {
  googlesOwnEndpoints,
  type GoogleEndpoints,
} from "../identity/GoogleOpenIdConnect.js";
import {
  defaultWaitMilliseconds,
  worldRankingAddresses,
} from "../services/WorldRankingWebsite.js";
import { existsSync, statSync } from "node:fs";
import { isIP } from "node:net";

import { EmailAddress } from "../../domain/aggregates/accounts/value-objects/EmailAddress.js";
import type { SmtpSettings } from "../email/SmtpEmailSender.js";
import { defaultConnectionLimit } from "../database/pool.js";

/** What reCAPTCHA needs: the key the page shows, and the one only the site has. */
export interface RecaptchaKeys {
  readonly siteKey: string;
  readonly secretKey: string;
}

export interface OAuthCredentials {
  readonly clientId: string;
  readonly clientSecret: string;
}

export interface Config {
  readonly port: number;
  readonly databaseUrl: string;
  // How many connections the site may hold to its database at once. Ten is the
  // driver's own, and is soon all of them when a program scans the public
  // pages; what is enough depends on how many the database accepts, which only
  // whoever set the site up knows (`DATABASE_CONNECTION_LIMIT`).
  readonly databaseConnectionLimit: number;
  // How many pages one address may ask for in a minute before the rest are
  // refused (`PAGE_REQUESTS_A_MINUTE`, pageRateLimit.feature).
  readonly pageRequestsAMinute: number;
  readonly sessionCookieSecret: string;
  readonly tokenSigningKey: string;
  // The site's key, which each account's own key is encrypted with, and the
  // key an email address is hashed with to find its account. The first is
  // changed by npm run db:change-site-key, which re-encrypts what it kept; set
  // to another any other way, it leaves what it kept unreadable. The second is
  // never changed: the hash it made is kept in the event that registered each
  // account, which is never rewritten, so a new one would find no account by
  // its address.
  readonly accountEncryptionKey: string;
  readonly accountEmailAddressHashKey: string;
  // The administrator: who the site's emails are sent from, by the name they
  // are signed off with, and who is told when a service the site needs cannot
  // be reached, or a backup has run. Always there, an address that goes nowhere
  // on a development machine (Config.feature).
  // What the site is called, and which website a request is for, are not
  // settings: one server answers for every website, and each request says
  // which it is for by the host it was addressed to (Website.ts).
  readonly administratorEmailAddress: string;
  readonly administratorEmailFromName: string;
  // The people who hold the site's passwords, whom the page for taking the
  // site over writes to (AskForEmergencyAccess.feature). A setting and not
  // written in the code, because the code is public and these are not meant to
  // be. Empty on a machine that names nobody, where the page says it has
  // nobody to ask.
  readonly emergencyContactEmailAddresses: readonly string[];
  // How many minutes the site waits between emailing the administrator that
  // it cannot reach its database. It is counted in the running site's own
  // memory, there being nowhere else to count it when the database is the
  // thing that is down.
  readonly databaseUnreachableEmailIntervalMinutes: number;
  // The least severe line the site writes to its log. Warn unless told
  // otherwise, since the log is read for what went wrong and a line for every
  // request buried it; the specs that read what the site says of a request
  // tell it info.
  readonly logLevel: LogLevel;
  // Where the switch that turns the site's database access off for maintenance
  // is kept, which is a file because the database cannot say whether it may be
  // asked (FileDatabaseAccess.feature). Relative to where the site is run.
  readonly databaseAccessFile: string;
  // What forwards requests to the site, if anything: the proxies whose word
  // for where a request came from is believed, each an address or a range.
  // Empty on a machine nothing sits in front of, which is development and
  // which is why it is optional. What is done with it is trustedProxy.ts.
  readonly trustedProxies: readonly string[];
  // Absent until somebody pastes real credentials in. The sign-in routes that
  // need them refuse to register rather than half-working at runtime.
  readonly google: OAuthCredentials | undefined;
  readonly facebook: OAuthCredentials | undefined;
  // What the register page guards itself with. Absent in development, where
  // there are no keys to give: the page then asks nobody and takes every
  // reader for a person, which is what it did before there was a check at all.
  // It belongs on the deployment checklist beside TRUSTED_PROXY, because a
  // production site without it has an open form that emails whoever it is told
  // to.
  readonly recaptcha: RecaptchaKeys | undefined;
  // The mail server the site's emails are handed to. Absent in development,
  // where an email is written to a file instead and nothing leaves the machine.
  readonly smtp: SmtpSettings | undefined;
  // The salt the old site added to every password before hashing it. Absent
  // until whoever runs the site sets it, and optional, because the site runs
  // without it: only checking a password against a hash imported from the old
  // site needs it, and without it those match nothing and importing is refused.
  readonly oldSitePasswordSalt: string | undefined;
  // Whether search engines are asked to index the site. False unless the
  // setting says so, because a site found before it was meant to be is
  // noticed by nobody, and one that is hard to find is noticed at once.
  readonly searchEnginesWelcome: boolean;
  // Whether croquetscores.com offers Advantage Golf Croquet. False unless the
  // setting says so, since it is a major change to how a competition is scored
  // and ranked, and is first tried where anything entered may be removed. A try
  // website and development offer it whatever this says, and Gateball Scores
  // never does (advantageGolfCroquet.feature).
  readonly advantageGolfCroquet: boolean;
  // The website's database, which only the backup reads, from the
  // administrator's own computer (backupCli.feature). Absent everywhere else.
  readonly websiteDatabaseUrl: string | undefined;
  // The folder the backup writes a file to each time it is run
  // (backupCli.feature). It is where the administrator keeps them, and so is
  // not made if it is not there.
  readonly databaseBackupFolder: string | undefined;
  // pg_dump, as the backup runs it, where the computer does not find it by the
  // name pg_dump: the copy that comes with pgAdmin is not on the path.
  readonly pgDumpPath: string | undefined;
  /**
   * What a call to the test control must carry, where the site has one
   * (src/web/testControl.ts). Only a site over a database the specs made is
   * let have it, so that it cannot be set over a real one.
   */
  readonly testControlToken: string | undefined;
  /**
   * The version the specs say the site is, where it has the test control: a
   * number, or null for none. Left out, it is what the build wrote down.
   */
  readonly testSiteVersion: number | null | undefined;
  /**
   * Where the pages of the help that are searched are read from, where the site
   * has the test control, in place of the help the build wrote. Left out, it is
   * what the build wrote. It is for scenarios that need pages of their own to
   * be found, which the help as it is written cannot give them.
   */
  readonly testHelpSearchDirectory: string | undefined;
  /**
   * Where the pages of the help are read from, where the site has the test
   * control, in place of the help the build wrote. Left out, it is what the
   * build wrote. It is for scenarios that need a page of the help that is not
   * written, such as one that borrows the bookmarks of the first page.
   */
  readonly testHelpDirectory: string | undefined;
  /**
   * Where the emails the site sends are written, where the site has the test
   * control and sends none by SMTP, in place of the repository's own folder
   * for them. Left out, it is that folder. It is for scenarios that read what
   * was sent, which is told nowhere else.
   */
  readonly testEmailFolder: string | undefined;
  /**
   * What a caller with no key may ask of the apps' API in a day, where the site
   * has the test control. Left out, it is the usual allowance. The minute's
   * allowance stops a caller long before a day's, so the day's can only be seen
   * held to by a site told a smaller one.
   */
  readonly testRequestsADayWithNoKey: number | undefined;
  /** Where the world rankings keep each sport's list: their own site unless told. */
  readonly worldRankingAddresses: Readonly<Record<"ac" | "gc", string>>;
  /** How long a list is waited for, in milliseconds. */
  readonly worldRankingWaitMilliseconds: number;
  /**
   * Where Google answers: its own, and another's only for a site that has the
   * test control, which the specs stand in Google's place for. A deployment
   * cannot point sign-in somewhere else.
   */
  readonly googleEndpoints: GoogleEndpoints;
}

// What the specs say the version is: a whole number, "none", or nothing said.
// Anything else stops the site starting, as every other setting not understood
// does, since a number that is not one would be passed on as the version.
const testVersionOf = (
  written: string | undefined,
  problems: string[],
): number | null | undefined => {
  const said = written?.trim();
  if (said === undefined || said === "") return undefined;
  if (said === "none") return null;
  // Digits and nothing else: Number() would take "0x10" for 16, "1e2" for 100
  // and "1.0" for 1, none of which is a whole number as it is written.
  if (!/^\d+$/u.test(said)) {
    problems.push(
      `TEST_SITE_VERSION must be a whole number or "none", not ${JSON.stringify(said)}.`,
    );
    return undefined;
  }
  return Number(said);
};

// A folder the specs say, which has to be one, so that a name mistyped stops the
// site starting and says which setting it was, rather than a site with an empty
// help or its emails written somewhere nobody looks. A folder emails are written
// in need not be there yet: it is made when the first is sent.
const testFolderOf = (
  setting: string,
  written: string | undefined,
  problems: string[],
  options: { readonly mayBeMissing?: boolean } = {},
): string | undefined => {
  const said = written?.trim();
  if (said === undefined || said === "") return undefined;
  const there = existsSync(said);
  if (there ? !statSync(said).isDirectory() : options.mayBeMissing !== true) {
    problems.push(
      `${setting} must be a folder${there ? "" : " that is there"}, not ${JSON.stringify(said)}.`,
    );
    return undefined;
  }
  return said;
};

// A whole number of requests above none, or nothing said. Anything else stops
// the site starting, as every other setting not understood does.
const testRequestsADayOf = (
  written: string | undefined,
  problems: string[],
): number | undefined => {
  const said = written?.trim();
  if (said === undefined || said === "") return undefined;
  if (!/^\d+$/u.test(said) || Number(said) < 1) {
    problems.push(
      `TEST_API_REQUESTS_A_DAY_WITH_NO_KEY must be a whole number above none, not ${JSON.stringify(said)}.`,
    );
    return undefined;
  }
  return Number(said);
};

/**
 * What the specs name every database they make, so that a site can tell one
 * from a real one by its name alone.
 */
export const scratchDatabasePrefix = "zzz_delete_me_spec_";

/** Whether `databaseUrl` names a database the specs made. */
export const isScratchDatabase = (databaseUrl: string): boolean => {
  try {
    const name = decodeURIComponent(new URL(databaseUrl).pathname.slice(1));
    return name.startsWith(scratchDatabasePrefix);
  } catch {
    return false;
  }
};

export class ConfigError extends Error {
  constructor(problems: readonly string[]) {
    super(
      `Configuration is unusable. ${problems.join(" ")} ` +
        `Run "npm run dev:setup" for a development .env, or set these in the environment.`,
    );
    this.name = "ConfigError";
  }
}

const optional = (
  env: NodeJS.ProcessEnv,
  idKey: string,
  secretKey: string,
): OAuthCredentials | undefined => {
  const clientId = env[idKey]?.trim() ?? "";
  const clientSecret = env[secretKey]?.trim() ?? "";
  if (clientId === "" || clientSecret === "") return undefined;
  return { clientId, clientSecret };
};

// Written as a host, but a whole address is what people reach for, so one is
// accepted and reduced to its host and port.
// Both or neither: a site key with no secret cannot judge anybody, and a
// secret with no site key has nothing to judge.
const recaptchaKeys = (env: NodeJS.ProcessEnv): RecaptchaKeys | undefined => {
  const siteKey = env["RECAPTCHA_SITE_KEY"]?.trim() ?? "";
  const secretKey = env["RECAPTCHA_SECRET_KEY"]?.trim() ?? "";
  if (siteKey === "" || secretKey === "") return undefined;
  return { siteKey, secretKey };
};

// An address, or a range written as an address and how many of its leading
// bits are fixed: 10.0.0.0/8, 2001:db8::/32. The names some libraries take for
// well-known ranges — loopback, linklocal — are not accepted, because a
// deployment's proxy has an address and a name would only ever be a way of
// trusting more than was meant.
//
// A range has to fix at least one bit. /0 is every address there is, which is
// the answer this setting exists to make impossible: it would believe a
// forwarded address from whatever could reach the site, and so from everybody.
// Fastify refuses it too, so accepting it here would only move the refusal to
// where it is a startup crash naming no setting.
const addressOrRange = (named: string): boolean => {
  const [address, prefix, ...rest] = named.split("/");
  if (address === undefined || rest.length > 0) return false;

  const family = isIP(address);
  if (family === 0) return false;
  if (prefix === undefined) return true;
  if (!/^[0-9]{1,3}$/.test(prefix)) return false;
  const bits = Number(prefix);
  return bits >= 1 && bits <= (family === 4 ? 32 : 128);
};

// Blank is a site with nothing in front of it, which believes nobody. Anything
// else has to name proxies: a misspelling left to mean nothing would leave a
// deployment counting every reader as its proxy, and the first anybody would
// know of it is readers told to try again later for something none of them had
// done.
const readTrustedProxies = (
  env: NodeJS.ProcessEnv,
  problems: string[],
): readonly string[] => {
  const raw = env["TRUSTED_PROXY"]?.trim() ?? "";
  if (raw === "") return [];

  const named = raw
    .split(",")
    .map((one) => one.trim())
    .filter((one) => one !== "");
  if (named.length === 0) {
    problems.push("TRUSTED_PROXY names no proxy.");
    return [];
  }

  const wrong = named.filter((one) => !addressOrRange(one));
  if (wrong.length > 0) {
    problems.push(
      `TRUSTED_PROXY must be IP addresses or ranges such as "10.0.0.0/8", ` +
        `separated by commas, not ${wrong.map((one) => JSON.stringify(one)).join(", ")}.`,
    );
  }
  return named;
};

// Yes or no and nothing else, because a misspelling left to mean one of them
// would have to mean the one that lets the site be found, or else a site that
// was meant to be would never be.
const readSearchEnginesWelcome = (
  env: NodeJS.ProcessEnv,
  problems: string[],
): boolean => {
  const key = "SEARCH_ENGINES_WELCOME";
  const raw = env[key]?.trim().toLowerCase() ?? "";
  if (raw === "" || raw === "false") return false;
  if (raw === "true") return true;
  problems.push(
    `${key} must be true or false, not ${JSON.stringify(env[key]?.trim())}.`,
  );
  return false;
};

// Yes or no and nothing else, for the same reason as the setting above: a
// misspelling left to mean one of them would have to mean the one that offers
// a major change before it was meant to be, or else one that was meant to be
// offered would quietly never be.
const readAdvantageGolfCroquet = (
  env: NodeJS.ProcessEnv,
  problems: string[],
): boolean => {
  const key = "ADVANTAGE_GOLF_CROQUET";
  const raw = env[key]?.trim().toLowerCase() ?? "";
  if (raw === "" || raw === "false") return false;
  if (raw === "true") return true;
  problems.push(
    `${key} must be true or false, not ${JSON.stringify(env[key]?.trim())}.`,
  );
  return false;
};

// All four or none. Set in part, the site would quietly write its emails to
// files on a machine meant to send them, and nobody would be told; so a
// part-set server stops the site starting instead.
const readSmtp = (
  env: NodeJS.ProcessEnv,
  problems: string[],
): SmtpSettings | undefined => {
  const keys = ["SMTP_HOST", "SMTP_PORT", "SMTP_USER_NAME", "SMTP_PASSWORD"];
  const given = keys.filter((key) => (env[key]?.trim() ?? "") !== "");
  if (given.length === 0) return undefined;
  if (given.length < keys.length) {
    problems.push(
      `${keys.filter((key) => !given.includes(key)).join(", ")} must be set when ${given.join(", ")} is, or none of them.`,
    );
    return undefined;
  }
  const raw = env["SMTP_PORT"]!.trim();
  const port = Number(raw);
  if (!/^\d+$/.test(raw) || port < 1 || port > 65535) {
    problems.push(
      `SMTP_PORT must be a whole number between 1 and 65535, not ${JSON.stringify(raw)}.`,
    );
    return undefined;
  }
  return {
    host: env["SMTP_HOST"]!.trim(),
    port,
    userName: env["SMTP_USER_NAME"]!.trim(),
    // Not trimmed: a password may end in a space.
    password: env["SMTP_PASSWORD"]!,
  };
};

const defaultPort = 3000;

// A blank value is what .env holds for a key nobody has filled in, so it means
// absent rather than zero. Left to Number(), "" is 0, which binds an arbitrary
// port and leaves a process that looks healthy and answers nothing.
const readPort = (env: NodeJS.ProcessEnv, problems: string[]): number => {
  const raw = env["PORT"]?.trim() ?? "";
  if (raw === "") return defaultPort;

  const port = Number(raw);
  if (!Number.isInteger(port) || port < 1 || port > 65535) {
    problems.push(
      `PORT must be a whole number between 1 and 65535, not ${JSON.stringify(raw)}.`,
    );
    return defaultPort;
  }
  return port;
};

const defaultDatabaseUnreachableEmailIntervalMinutes = 30;

// Blank means nobody has filled it in, so the default, and not none: a minute
// count of zero would email the administrator for every request that failed.
// Anything that is not a whole number of minutes stops the site starting
// rather than quietly meaning the default, since whoever wrote "5m" wanted
// five.
// Where Google answers when the specs stand another in its place: one address,
// at which the stand-in answers everywhere Google does.
const testGoogleEndpoints = (
  address: string | undefined,
  problems: string[],
): GoogleEndpoints => {
  const written = address?.trim() ?? "";
  // Without a slash at the end, which the paths added below would double.
  const at = written.replace(/\/+$/u, "");
  if (at === "") {
    // Nothing said is Google's own, but slashes alone are something said that
    // names nowhere: taken for nothing they would send the specs to the real
    // Google when they meant the stand-in.
    if (written !== "") {
      problems.push(
        `TEST_GOOGLE_ADDRESS must be an address, not ${JSON.stringify(written)}.`,
      );
    }
    return googlesOwnEndpoints;
  }
  return {
    issuers: [at],
    authorization: `${at}/authorize`,
    token: `${at}/token`,
    keys: `${at}/keys`,
  };
};

const isWebAddress = (written: string): boolean => {
  try {
    return ["http:", "https:"].includes(new URL(written).protocol);
  } catch {
    return false;
  }
};

// Where the lists are, which a deployment is told only where it must not ask
// the rankings' own site (the specs stand another in its place): both or
// neither.
const readWorldRankingAddresses = (
  env: NodeJS.ProcessEnv,
  problems: string[],
): Readonly<Record<"ac" | "gc", string>> => {
  const ac = env["WORLD_RANKING_AC_ADDRESS"]?.trim() ?? "";
  const gc = env["WORLD_RANKING_GC_ADDRESS"]?.trim() ?? "";
  if (ac === "" && gc === "") return worldRankingAddresses;
  // A list is fetched from it, so what is not an address stops the site
  // starting and not the import, long after, with nothing said about which
  // setting it was.
  for (const [key, written] of [
    ["WORLD_RANKING_AC_ADDRESS", ac],
    ["WORLD_RANKING_GC_ADDRESS", gc],
  ] as const) {
    if (written !== "" && !isWebAddress(written)) {
      problems.push(
        `${key} must be a web address, not ${JSON.stringify(written)}.`,
      );
    }
  }
  if (ac === "")
    problems.push(
      "WORLD_RANKING_AC_ADDRESS is needed with WORLD_RANKING_GC_ADDRESS.",
    );
  if (gc === "")
    problems.push(
      "WORLD_RANKING_GC_ADDRESS is needed with WORLD_RANKING_AC_ADDRESS.",
    );
  return { ac, gc };
};

const logLevels = ["trace", "debug", "info", "warn", "error", "fatal"] as const;
export type LogLevel = (typeof logLevels)[number];

// Capitals are let through, since a level is written either way, and anything
// that is not one is refused and not read as the nearest, because a site
// left logging nothing for a misspelling would be silent about what went wrong.
const readLogLevel = (env: NodeJS.ProcessEnv, problems: string[]): LogLevel => {
  const raw = (env["LOG_LEVEL"]?.trim() ?? "").toLowerCase();
  if (raw === "") return "warn";
  const found = logLevels.find((level) => level === raw);
  if (found === undefined) {
    problems.push(
      `LOG_LEVEL must be one of ${logLevels.join(", ")}, not ${JSON.stringify(env["LOG_LEVEL"]?.trim())}.`,
    );
    return "warn";
  }
  return found;
};

const readWorldRankingWait = (
  env: NodeJS.ProcessEnv,
  problems: string[],
): number => {
  const key = "WORLD_RANKING_WAIT_MILLISECONDS";
  const raw = env[key]?.trim() ?? "";
  if (raw === "") return defaultWaitMilliseconds;
  const milliseconds = Number(raw);
  if (
    !/^\d+$/.test(raw) ||
    !Number.isSafeInteger(milliseconds) ||
    milliseconds < 1
  ) {
    problems.push(
      `${key} must be a whole number of milliseconds, one or more, not ${JSON.stringify(raw)}.`,
    );
    return defaultWaitMilliseconds;
  }
  return milliseconds;
};

const defaultPageRequestsAMinute = 120;

const readPageRequestsAMinute = (
  env: NodeJS.ProcessEnv,
  problems: string[],
): number => {
  const key = "PAGE_REQUESTS_A_MINUTE";
  const raw = env[key]?.trim() ?? "";
  if (raw === "") return defaultPageRequestsAMinute;
  const allowance = Number(raw);
  if (!/^\d+$/.test(raw) || !Number.isSafeInteger(allowance) || allowance < 1) {
    problems.push(
      `${key} must be a whole number of pages, one or more, not ${JSON.stringify(raw)}.`,
    );
    return defaultPageRequestsAMinute;
  }
  return allowance;
};

const readDatabaseConnectionLimit = (
  env: NodeJS.ProcessEnv,
  problems: string[],
): number => {
  const key = "DATABASE_CONNECTION_LIMIT";
  const raw = env[key]?.trim() ?? "";
  if (raw === "") return defaultConnectionLimit;
  const limit = Number(raw);
  if (!/^\d+$/.test(raw) || !Number.isSafeInteger(limit) || limit < 1) {
    problems.push(
      `${key} must be a whole number of connections, one or more, not ${JSON.stringify(raw)}.`,
    );
    return defaultConnectionLimit;
  }
  return limit;
};

const readDatabaseUnreachableEmailIntervalMinutes = (
  env: NodeJS.ProcessEnv,
  problems: string[],
): number => {
  const key = "DATABASE_UNREACHABLE_EMAIL_INTERVAL_MINUTES";
  const raw = env[key]?.trim() ?? "";
  if (raw === "") return defaultDatabaseUnreachableEmailIntervalMinutes;

  const minutes = Number(raw);
  if (!/^\d+$/.test(raw) || !Number.isSafeInteger(minutes) || minutes < 1) {
    problems.push(
      `${key} must be a whole number of minutes, one or more, not ${JSON.stringify(raw)}.`,
    );
    return defaultDatabaseUnreachableEmailIntervalMinutes;
  }
  return minutes;
};

// The addresses in EMERGENCY_CONTACT_EMAIL_ADDRESSES, separated by commas.
// One that is not an address stops the site starting: a mistyped one would be
// an emergency asked of nobody, and nobody would know until it was needed.
const readEmergencyContacts = (
  env: NodeJS.ProcessEnv,
  problems: string[],
): string[] => {
  const key = "EMERGENCY_CONTACT_EMAIL_ADDRESSES";
  const addresses: string[] = [];
  for (const said of (env[key] ?? "").split(",")) {
    const typed = said.trim();
    if (typed === "") continue;
    try {
      const address = EmailAddress.from(typed).toString();
      // Named twice is asked once: the same person would be emailed twice.
      if (
        !addresses.some((had) => had.toLowerCase() === address.toLowerCase())
      ) {
        addresses.push(address);
      }
    } catch {
      problems.push(`${key} has something that is not an email address.`);
      return [];
    }
  }
  return addresses;
};

export const loadConfig = (env: NodeJS.ProcessEnv = process.env): Config => {
  const problems: string[] = [];

  const required = [
    "ADMINISTRATOR_EMAIL_ADDRESS",
    "DATABASE_URL",
    "SESSION_COOKIE_SECRET",
    "TOKEN_SIGNING_KEY",
    "ACCOUNT_ENCRYPTION_KEY",
    "ACCOUNT_EMAIL_ADDRESS_HASH_KEY",
    "ADMINISTRATOR_EMAIL_FROM_NAME",
  ];
  const missing = required.filter((key) => (env[key]?.trim() ?? "") === "");
  if (missing.length > 0) problems.push(`Missing: ${missing.join(", ")}.`);

  // Every problem at once. Fixing one thing only to be told about the next is
  // a worse morning than being told about both.
  const port = readPort(env, problems);
  const trustedProxies = readTrustedProxies(env, problems);
  const searchEnginesWelcome = readSearchEnginesWelcome(env, problems);
  const advantageGolfCroquet = readAdvantageGolfCroquet(env, problems);
  const smtp = readSmtp(env, problems);
  const emergencyContactEmailAddresses = readEmergencyContacts(env, problems);
  const worldRankingAddresses = readWorldRankingAddresses(env, problems);
  const worldRankingWaitMilliseconds = readWorldRankingWait(env, problems);
  const databaseConnectionLimit = readDatabaseConnectionLimit(env, problems);
  const pageRequestsAMinute = readPageRequestsAMinute(env, problems);
  const logLevel = readLogLevel(env, problems);
  const databaseUnreachableEmailIntervalMinutes =
    readDatabaseUnreachableEmailIntervalMinutes(env, problems);
  // Refused rather than ignored: a token left in the settings of a real site
  // would otherwise be a way into it that nobody was watching for.
  const testControlToken = env["TEST_CONTROL_TOKEN"]?.trim() || undefined;
  if (
    testControlToken !== undefined &&
    !isScratchDatabase(env["DATABASE_URL"] ?? "")
  ) {
    problems.push(
      `TEST_CONTROL_TOKEN is only for a database the specs made, whose name begins ${scratchDatabasePrefix}.`,
    );
  }
  // Read before the problems are counted, so that one it finds is among them.
  const testSiteVersion =
    testControlToken === undefined
      ? undefined
      : testVersionOf(env["TEST_SITE_VERSION"], problems);
  const testRequestsADayWithNoKey =
    testControlToken === undefined
      ? undefined
      : testRequestsADayOf(
          env["TEST_API_REQUESTS_A_DAY_WITH_NO_KEY"],
          problems,
        );
  const testHelpSearchDirectory =
    testControlToken === undefined
      ? undefined
      : testFolderOf(
          "TEST_HELP_SEARCH_DIRECTORY",
          env["TEST_HELP_SEARCH_DIRECTORY"],
          problems,
        );
  const testHelpDirectory =
    testControlToken === undefined
      ? undefined
      : testFolderOf(
          "TEST_HELP_DIRECTORY",
          env["TEST_HELP_DIRECTORY"],
          problems,
        );
  const testEmailFolder =
    testControlToken === undefined
      ? undefined
      : testFolderOf("TEST_EMAIL_FOLDER", env["TEST_EMAIL_FOLDER"], problems, {
          mayBeMissing: true,
        });
  const googleEndpoints =
    testControlToken === undefined
      ? googlesOwnEndpoints
      : testGoogleEndpoints(env["TEST_GOOGLE_ADDRESS"], problems);
  if (problems.length > 0) throw new ConfigError(problems);

  return {
    port,
    databaseUrl: env["DATABASE_URL"]!,
    databaseConnectionLimit,
    pageRequestsAMinute,
    sessionCookieSecret: env["SESSION_COOKIE_SECRET"]!,
    tokenSigningKey: env["TOKEN_SIGNING_KEY"]!,
    accountEncryptionKey: env["ACCOUNT_ENCRYPTION_KEY"]!,
    accountEmailAddressHashKey: env["ACCOUNT_EMAIL_ADDRESS_HASH_KEY"]!,
    administratorEmailFromName: env["ADMINISTRATOR_EMAIL_FROM_NAME"]!.trim(),
    administratorEmailAddress: env["ADMINISTRATOR_EMAIL_ADDRESS"]!.trim(),
    emergencyContactEmailAddresses,
    databaseUnreachableEmailIntervalMinutes,
    logLevel,
    databaseAccessFile:
      env["DATABASE_ACCESS_FILE"]?.trim() || ".database-access",
    trustedProxies,
    recaptcha: recaptchaKeys(env),
    smtp,
    google: optional(env, "GOOGLE_CLIENT_ID", "GOOGLE_CLIENT_SECRET"),
    facebook: optional(env, "FACEBOOK_APP_ID", "FACEBOOK_APP_SECRET"),
    oldSitePasswordSalt: env["OLD_SITE_PASSWORD_SALT"]?.trim() || undefined,
    searchEnginesWelcome,
    advantageGolfCroquet,
    websiteDatabaseUrl: env["WEBSITE_DATABASE_URL"]?.trim() || undefined,
    databaseBackupFolder: env["DATABASE_BACKUP_FOLDER"]?.trim() || undefined,
    pgDumpPath: env["PG_DUMP_PATH"]?.trim() || undefined,
    testControlToken,
    worldRankingAddresses,
    worldRankingWaitMilliseconds,
    googleEndpoints,
    testSiteVersion:
      testControlToken === undefined ? undefined : testSiteVersion,
    testHelpSearchDirectory,
    testHelpDirectory,
    testRequestsADayWithNoKey,
    testEmailFolder,
  };
};

// Development convenience only. In every other environment the variables are
// already in the environment and there is no file to read.
export const loadEnvFile = (path = ".env"): void => {
  if (existsSync(path)) process.loadEnvFile(path);
};
