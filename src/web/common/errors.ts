// Errors map in one place, so no route decides for itself what a failure looks
// like to a caller.
import type {
  FastifyError,
  FastifyInstance,
  FastifyReply,
  FastifyRequest,
} from "fastify";
import { randomUUID } from "node:crypto";

import { DatabaseBusy } from "../../application/common/DatabaseBusy.js";
import { DatabaseUnreachable } from "../../application/common/DatabaseUnreachable.js";
import { RequestInvalid } from "../../application/common/ValidationBehaviour.js";
import { DatabaseAccessRefused } from "../../application/common/DatabaseAccess.js";
import { ApiKeyOperationRefused } from "../../application/operations/accounts/apiKeyOperations.js";
import { RoleOperationRefused } from "../../application/operations/accounts/roleOperations.js";
import { EmergencyAccessRefused } from "../../application/operations/emergency/AskForEmergencyAccessHandler.js";
import { TournamentOperationRefused } from "../../application/operations/tournaments/tournamentOperations.js";
import { LogEntriesRefused } from "../../application/operations/logs/LogEntriesHandler.js";
import { WorldRankingPlayersRefused } from "../../application/operations/world-rankings/WorldRankingPlayersMatchingHandler.js";
import { ManagerNoteRefused } from "../../domain/aggregates/tournaments/manager-notes/ManagerNote.js";
import { CompetitionRefused } from "../../domain/aggregates/tournaments/competitions/Competition.js";
import { TournamentRefused } from "../../domain/aggregates/tournaments/Tournament.js";
import { ValidationError } from "../../domain/common/validation/ValidationError.js";
import { apiError } from "./apiError.js";
import type { Assets } from "./assets.js";
import { speakingOf } from "./language.js";
import { siteNameOf, websiteOf } from "./site.js";
import { escape } from "./escape.js";
import { render } from "./layout.js";
import { themeOf } from "./theme.js";
import type { DatabaseOutage } from "./databaseOutage.js";
import type { ErrorReport } from "./errorReport.js";
import { hasPassword, readerKnown, signedIn } from "./reader.js";

// The API answers JSON and the public pages answer HTML, including when they
// fail. A browser should not be handed a JSON body for a page it asked for.
const wantsJson = (request: FastifyRequest): boolean =>
  request.url.startsWith("/api/");

// The public API's errors have one shape, whatever failed (errors.feature for
// /api/v1), where the website's own interface keeps the one it has. Said in
// one place so that no failure is shaped by the route that happened to meet it.
const publicApi = (request: FastifyRequest): boolean =>
  /^\/api\/v1(?:[/?]|$)/.test(request.url);

// An error page is still a page of this site, so it wears the same shell and
// speaks the reader's language. Its words are named by what they are for, and
// said here, so nothing outside the catalogue reaches the reader.
const page = (
  assets: Assets,
  request: FastifyRequest,
  heading: string,
  detail?: string,
  fill?: Readonly<Record<string, string>>,
  more = "",
): string => {
  const speaking = speakingOf(request);
  const title = speaking.say(heading);
  return render(assets, {
    title,
    theme: themeOf(request),
    signedIn: signedIn(request),
    hasPassword: hasPassword(request),
    readerKnown: readerKnown(request),
    speaking,
    siteName: siteNameOf(request),
    tryWebsite: websiteOf(request).isTry,
    path: request.url,
    body: `          <h1>${escape(title)}</h1>${
      detail === undefined
        ? ""
        : `\n          <p>${escape(speaking.say(detail, fill))}</p>`
    }${more}
          <p><a href="/">${escape(speaking.say("errors.backHome", { siteName: siteNameOf(request) }))}</a></p>`,
  });
};

// An error page is drawn from the reader's cookies and the languages their
// browser asks for, exactly as every other page is, and the shell it wears
// carries whether the reader is signed in. So it is sent with what every other
// page is sent with: a cache between the site and its readers that kept one
// would hand the next reader a page saying they are somebody.
const sendPage = (
  reply: FastifyReply,
  assets: Assets,
  request: FastifyRequest,
  heading: string,
  detail?: string,
  fill?: Readonly<Record<string, string>>,
  more?: string,
): FastifyReply =>
  reply
    .header("cache-control", "private, no-cache")
    .header("vary", "Cookie, Accept-Language")
    .type("text/html; charset=utf-8")
    .send(page(assets, request, heading, detail, fill, more));

// An API failure is kept by nobody, the caller included. The API answers to a
// bearer token or the session cookie, so a failure can be about whoever asked,
// and unlike a page there is no going back to it: a program that wants to know
// again asks again. So there is nothing to keep it for, which is why this is
// no-store rather than the pages' private, no-cache and a vary to go with it.
const sendJson = (reply: FastifyReply, body: unknown): FastifyReply =>
  reply.header("cache-control", "no-store").send(body);

// A failure said as the request asked for it said: in the public API's shape
// where it is that API's, and otherwise as the website's interface says it.
const sendFailure = (
  request: FastifyRequest,
  reply: FastifyReply,
  said: {
    readonly code: string;
    readonly message: string;
    readonly field?: string | undefined;
  },
  site: unknown,
  // What the public API says as well, where it has more to say than its one
  // shape holds: every rule a request broke, as the website's pages need to
  // say each beside its field, and as an app wants to show all at once.
  alsoInPublicApi: object = {},
): FastifyReply =>
  sendJson(
    reply,
    publicApi(request)
      ? { ...apiError(said.code, said.message, said.field), ...alsoInPublicApi }
      : site,
  );

// How long a program is told to wait before asking again. A guess at how
// long it takes a database to come back from a restart, said in seconds as
// Retry-After wants it; nothing waits on it being right.
const retryAfterSeconds = "30";

/**
 * Put on an error with a status by a route that knows the failure is usually a
 * program scanning the site and nothing to look at, as Google's way back with no
 * cookie is (google.ts), so that it is logged as information and not as a
 * warning. A symbol rather than a property with a name, so that it cannot be
 * misspelt without the compiler saying so, and so that the log, which writes an
 * error's named properties, does not write it.
 */
export const loggedAsInformation = Symbol("logged as information");

export const registerErrorMapping = (
  server: FastifyInstance,
  assets: Assets,
  databaseOutage: DatabaseOutage,
  errorReport: ErrorReport,
  administrator: string,
): void => {
  // An address holding a null character is not there. The database refuses any
  // text holding one, so a route that looked such an address up failed as the
  // server failing, and no page of the site has one in its address. Said here,
  // before any route runs, so that no route has to remember to. Before the body
  // is read rather than as the request arrives, since the page that says
  // nothing is there is drawn with what the hooks that run as it arrives tell
  // of it, such as which website it is on; none of them looks up the address.
  // The escape is looked for rather than the character, since an address can
  // carry it only escaped: the request line is refused before it gets here
  // otherwise. An address no route matched is already on its way to the
  // not-found handler, which runs this hook too, and which Fastify will not let
  // hand on to itself: it would answer with its own bare page instead.
  server.addHook("preParsing", async (request, reply) => {
    if (request.is404) return;
    if (request.url.includes("%00")) return reply.callNotFound();
  });

  server.setNotFoundHandler((request, reply) => {
    if (wantsJson(request)) {
      return sendFailure(
        request,
        reply.code(404),
        {
          code: "Route.NotFound",
          message: "There is nothing at that address.",
        },
        { error: "NotFound" },
      );
    }
    return sendPage(reply.code(404), assets, request, "errors.notFound");
  });

  server.setErrorHandler(async (error: FastifyError, request, reply) => {
    // Every connection busy is the site being asked for more than it holds
    // connections for, and the database is there. A warning with how the pool
    // stood, and no email to the administrator: it is for whoever reads the
    // log to see whether the limit is too low or something is holding them.
    if (error instanceof DatabaseBusy) {
      request.log.warn(
        { code: error.code, ...error.standing },
        "Every connection to the database was in use.",
      );
      reply.header("retry-after", retryAfterSeconds);
      if (wantsJson(request)) {
        return sendFailure(
          request,
          reply.code(503),
          {
            code: error.code,
            message: "The site cannot answer just now. Try again shortly.",
          },
          { error: error.code },
        );
      }
      return sendPage(
        reply.code(503),
        assets,
        request,
        "errors.unavailable",
        "errors.unavailableDetail",
      );
    }
    // The database being out of reach is the site being unable to answer, and
    // is said as that: not the caller's mistake, and not the server having
    // been built wrongly, which is what falling through would say. It is
    // answered the same for a page and for the API, with what to do about it,
    // and without where the database is, which is for the log.
    if (error instanceof DatabaseUnreachable) {
      request.log.error(
        { err: error, code: error.code },
        "The database could not be reached.",
      );
      databaseOutage.tell(request);
      reply.header("retry-after", retryAfterSeconds);
      if (wantsJson(request)) {
        return sendFailure(
          request,
          reply.code(503),
          {
            code: error.code,
            message: "The site cannot answer just now. Try again shortly.",
          },
          { error: error.code },
        );
      }
      return sendPage(
        reply.code(503),
        assets,
        request,
        "errors.unavailable",
        "errors.unavailableDetail",
      );
    }

    // A request that broke its rules is the caller's mistake, not the server's,
    // and is neither answered nor logged as the server failing. The caller is
    // owed every rule it broke, by code, so that it can say so to whoever typed
    // it. A form does not get here: it shows itself again (form.ts). What gets
    // here is the API, and a page that has no form to show.
    //
    // The mediator's other refusals — a request nobody handles, one through the
    // wrong door — are mistakes in how the application was put together, which
    // the caller could have done nothing about, so they fall through to be the
    // server's own failure below.
    if (error instanceof RequestInvalid) {
      request.log.info({ broken: error.broken }, "Request refused");
      if (wantsJson(request)) {
        return sendFailure(
          request,
          reply.code(422),
          {
            code: error.broken[0]?.code ?? error.code,
            message: "The request broke a rule.",
            field: error.broken[0]?.fields[0],
          },
          { error: error.code, broken: error.broken },
          { broken: error.broken },
        );
      }
      return sendPage(
        reply.code(422),
        assets,
        request,
        "errors.refused",
        "errors.refusedDetail",
      );
    }

    // A tournament's refusal is as much the caller's to hear as a broken rule:
    // a tournament that finishes before it starts, a reader who no longer
    // manages it. The API passes on its code, which is the contract, for the
    // caller to say in its own words. A page has no form here to show again,
    // so it falls through to what it did before.
    //
    // Named kind by kind rather than as any refusal, because most refusals are
    // not the caller's: the mediator's, the event store's and the database's
    // are the server failing, and must reach the log as that below.
    //
    // So is a competition's refusal, and a note's, which refuses what is asked
    // of it once it is deleted, and a rule the thing asked for broke once
    // what it needed of the tournament was known — a game with a tie and no
    // mark saying who won, a player who has withdrawn — which the score
    // dialog says beside the field it is about.
    //
    // So is a refusal to give, take or list a role, which the accounts page
    // says beneath the field it is about, and a refusal to find world ranking
    // players of a sport that has none, and to read the error of a document the
    // import kept none against, and the minutes or words database access is
    // asked to be turned off with when they are not allowed.
    if (
      (error instanceof TournamentRefused ||
        error instanceof TournamentOperationRefused ||
        error instanceof RoleOperationRefused ||
        error instanceof ApiKeyOperationRefused ||
        error instanceof EmergencyAccessRefused ||
        error instanceof DatabaseAccessRefused ||
        error instanceof WorldRankingPlayersRefused ||
        error instanceof LogEntriesRefused ||
        error instanceof CompetitionRefused ||
        error instanceof ManagerNoteRefused ||
        error instanceof ValidationError) &&
      wantsJson(request)
    ) {
      request.log.info({ code: error.code }, "Request refused");
      return sendFailure(
        request,
        reply.code(422),
        { code: error.code, message: error.message },
        { error: error.code },
      );
    }

    // A status on the error means something chose it — a route, or Fastify
    // rejecting the request itself — and its message was written to be read,
    // by a program. The API passes it on. A page does not: the message is in
    // English whatever the reader's language, so a page says the catalogue's
    // words for a request that could not be dealt with instead.
    if (typeof error.statusCode === "number") {
      // Fastify refusing to read a body is the caller's mistake, as a broken
      // rule is, and a warning is for what somebody should look at. Programs
      // that scan the site send a few dozen of these in minutes, which buried
      // the warnings worth reading. Named by the code's prefix rather than by
      // each kind, so that a refusal Fastify adds later is quiet as well. That
      // takes in a body too large and a type it does not read, which are as
      // much the caller's to put right.
      if (error.code?.startsWith("FST_ERR_CTP_")) {
        request.log.info({ code: error.code }, "Request could not be read");
      } else if (loggedAsInformation in error) {
        // The whole error is still written, so that its code is there for
        // whoever goes looking.
        request.log.info({ err: error }, "Request failed");
      } else {
        request.log.warn({ err: error }, "Request failed");
      }
      if (wantsJson(request)) {
        return sendFailure(
          request,
          reply.code(error.statusCode),
          { code: error.code ?? "Error", message: error.message },
          { error: error.code ?? "Error", message: error.message },
        );
      }
      return sendPage(
        reply.code(error.statusCode),
        assets,
        request,
        "errors.sorry",
        "errors.sorryDetail",
      );
    }

    // Everything else is ours and stays ours. The correlation id goes to the
    // log with the cause, and to the caller without it.
    const correlationId = randomUUID();
    request.log.error({ err: error, correlationId }, "Unhandled error");
    errorReport.tell(request, correlationId);
    if (wantsJson(request)) {
      return publicApi(request)
        ? sendJson(reply.code(500), {
            ...apiError(
              "Internal",
              "The site failed. Give the reference to its administrator.",
            ),
            correlationId,
          })
        : sendJson(reply.code(500), { error: "Internal", correlationId });
    }
    // The administrator has been told and the log has the cause. What the
    // reader can add is what neither can hold: what they were doing. The
    // message is a link and not a form because the site has nowhere to keep a
    // reply and the reader's own mail program already knows who they are.
    const speaking = speakingOf(request);
    const subject = speaking.say("errors.messageSubject", {
      reference: correlationId,
      siteName: siteNameOf(request),
    });
    const body = speaking.say("errors.messageBody");
    const message = `mailto:${administrator}?subject=${encodeURIComponent(subject)}&body=${encodeURIComponent(body)}`;
    return sendPage(
      reply.code(500),
      assets,
      request,
      "errors.failed",
      "errors.reference",
      { reference: correlationId },
      `
          <p>${escape(speaking.say("errors.recorded"))}</p>
          <p><a href="${escape(message)}">${escape(speaking.say("errors.message"))}</a></p>`,
    );
  });
};
