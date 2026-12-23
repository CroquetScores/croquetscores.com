import { useEffect, useState } from "react";

import { refusalOf } from "../../shared/api.js";
import { knows, say } from "../../shared/words.js";
import "./logs.css";

// The server's log (logs.feature), as the site's journal keeps it: the newest
// entries, each of them pressed to open the rest of what it carried,
// narrowed by a range of time, a severity and a box to look text up in. Nothing
// removes an entry: the journal keeps what it keeps. A log that cannot be read
// is said to be so by its refusal, LogEntries.Unreadable, which is not the same
// as one with nothing in it.
//
// The narrowing is a form sent by GET, so the address carries it and the page
// is the same one however it is reached: opened from a link an administrator
// was sent, or returned to. A request's id is such a link too, and so are the
// links to the older and newer pages, 1,000 entries to a page, which the admin
// opens in place (navigation.ts), so the narrowing is read again whenever the
// address changes, as it is when the back button changes it.

const severities = ["Trace", "Debug", "Info", "Warn", "Error", "Fatal"];

interface Entry {
  readonly id: string;
  readonly writtenAt: string;
  readonly severity: string;
  readonly message: string;
  readonly details: unknown;
}

// Where a moment is shown as it is read: Sydney's clock, which moves between
// AEDT and AEST with the season, to the second, with the date, as the log goes
// back 90 days. Written year first, as the parts are put together below.
const sydney = new Intl.DateTimeFormat("en-AU", {
  timeZone: "Australia/Sydney",
  year: "numeric",
  month: "2-digit",
  day: "2-digit",
  hour: "2-digit",
  minute: "2-digit",
  second: "2-digit",
  hourCycle: "h23",
});

// A moment that cannot be read is shown as it was sent, rather than failing the
// whole list.
const inSydney = (moment: string): string => {
  const date = new Date(moment);
  if (Number.isNaN(date.getTime())) return moment;
  const parts = Object.fromEntries(
    sydney.formatToParts(date).map(({ type, value }) => [type, value]),
  );
  return `${parts.year}-${parts.month}-${parts.day} ${parts.hour}:${parts.minute}:${parts.second}`;
};

// A moment as the boxes hold it, on the same clock: "2026-12-21T17:13".
const entered = (moment: number): string =>
  inSydney(new Date(moment).toISOString()).slice(0, 16).replace(" ", "T");

// Read as though it were UTC only to find a day no month has, which is moved on
// to another and so is not written back the same. What moment it is, on
// Sydney's clock, is the application's to say (log_entries.feature).
const isDateAndTime = (written: string): boolean => {
  if (!/^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}$/.test(written)) return false;
  const date = new Date(`${written}Z`);
  return (
    !Number.isNaN(date.getTime()) && date.toISOString().startsWith(written)
  );
};

// The last moment the boxes take: a year of more than four digits is a slip,
// which the browser then says rather than sending.
const latest = "9999-12-30T23:59";

const day = 24 * 60 * 60 * 1000;

const asObject = (value: unknown): Record<string, unknown> | undefined =>
  typeof value === "object" && value !== null && !Array.isArray(value)
    ? (value as Record<string, unknown>)
    : undefined;

// The request a line was written for: its own reqId, where it is one of the
// request's lines, or the one among what a failure carried, which the site
// writes under details.
const requestOf = (entry: Entry): string | undefined => {
  const line = asObject(entry.details);
  const named = line?.reqId ?? asObject(line?.details)?.reqId;
  return typeof named === "string" && named !== "" ? named : undefined;
};

// What a line carried, as JSON, but for its line breaks, which are shown as they
// are and not as the \n JSON writes them as, since what a failure said over
// several lines is hard to read as one. That makes it no longer quite JSON,
// which nothing reads it as. Each backslash is taken with the character after
// it, so that one that was itself written out, as in C:\\names, is not taken for
// the start of a line break. A mail server ends its lines with \r\n, which is
// one line break and not a \r and then one.
const shown = (details: unknown): string =>
  JSON.stringify(details, null, 2).replace(/\\(r\\n|.)/g, (written, after) =>
    after === "n" || after === "r\\n" ? "\n" : written,
  );

interface Narrowed {
  readonly from: string;
  readonly to: string;
  readonly severity: string;
  readonly text: string;
  // The id of the entry the page is the entries before, or after, where it is
  // not the newest.
  readonly before: string;
  readonly after: string;
}

// What the address narrows to, and where the page starts. A severity the log
// does not write in is taken as Warn, the same as no severity at all, as a
// hand-written address may carry one. Warn and not Trace because an
// administrator comes to the log for what went wrong; Trace is one choice
// away. Without both ends of a range the last 24 hours are taken, and not the
// one end kept, since a range nobody asked for is easier to see as the usual one
// than as half of another.
const narrowedBy = (): Narrowed => {
  const asked = new URLSearchParams(window.location.search);
  const severity = asked.get("severity") ?? "";
  const from = asked.get("from") ?? "";
  const to = asked.get("to") ?? "";
  const now = Date.now();
  return {
    ...(isDateAndTime(from) && isDateAndTime(to)
      ? { from, to }
      : { from: entered(now - day), to: entered(now) }),
    severity: severities.includes(severity) ? severity : "Warn",
    text: asked.get("text") ?? "",
    before: asked.get("before") ?? "",
    after: asked.get("after") ?? "",
  };
};

// Where the page is, narrowed as `asked` says. A colon is left as it is, as it
// may be in a search, so that an address that is sent to somebody can be read.
const at = (asked: Record<string, string>): string =>
  `/admin/administrator/logs?${new URLSearchParams(asked)
    .toString()
    .replaceAll("%3A", ":")}`;

// The page narrowed to one request, from Trace, so that every line of it is
// shown whatever the page was narrowed to before. The range is kept, as the line
// it is pressed on is in it.
const narrowedTo = (narrowed: Narrowed, request: string): string =>
  at({
    from: narrowed.from,
    to: narrowed.to,
    severity: "Trace",
    text: request,
  });

// The page narrowed as `narrowed` is, from before or after an entry where
// `from` says, and the newest where it says nothing.
const pageOf = (
  narrowed: Narrowed,
  from: { before: string } | { after: string } | object = {},
): string =>
  at({
    from: narrowed.from,
    to: narrowed.to,
    severity: narrowed.severity,
    text: narrowed.text,
    ...from,
  });

interface Page {
  readonly entries: readonly Entry[];
  readonly older: boolean;
  readonly newer: boolean;
}

export const Logs = (): React.JSX.Element => {
  const [narrowed, setNarrowed] = useState(narrowedBy);
  const [page, setPage] = useState<Page | undefined>();
  const entries = page?.entries;
  // The entries the pages either side start from.
  const newest = entries?.[0];
  const oldest = entries?.at(-1);
  const [refused, setRefused] = useState<string | undefined>();

  useEffect(() => {
    const moved = (): void => {
      setNarrowed(narrowedBy());
    };
    window.addEventListener("popstate", moved);
    return () => {
      window.removeEventListener("popstate", moved);
    };
  }, []);

  useEffect(() => {
    let current = true;
    setPage(undefined);
    setRefused(undefined);
    const asking = new URLSearchParams({
      from: narrowed.from,
      to: narrowed.to,
      severity: narrowed.severity,
      text: narrowed.text,
    });
    if (narrowed.before !== "") asking.set("before", narrowed.before);
    else if (narrowed.after !== "") asking.set("after", narrowed.after);
    void fetch(`/api/site/logs?${asking.toString()}`, {
      headers: { accept: "application/json" },
    })
      .then(async (response) => {
        if (response.ok) {
          const body = (await response.json()) as Page;
          if (current) setPage(body);
        } else {
          const code = await refusalOf(response);
          if (current) setRefused(code);
        }
      })
      .catch(() => {
        if (current) setRefused("Unknown");
      });
    return () => {
      current = false;
    };
  }, [narrowed]);

  return (
    <div className="stack" aria-busy={entries === undefined && !refused}>
      <h1>{say("admin.logs.title")}</h1>
      <form
        key={`${narrowed.from} ${narrowed.to} ${narrowed.severity} ${narrowed.text}`}
        className="log-narrowing"
        method="get"
      >
        <label>
          {say("admin.logs.from")}
          <input
            type="datetime-local"
            name="from"
            defaultValue={narrowed.from}
            max={latest}
            required
          />
        </label>
        <label>
          {say("admin.logs.to")}
          <input
            type="datetime-local"
            name="to"
            defaultValue={narrowed.to}
            max={latest}
            required
          />
        </label>
        <label>
          {say("admin.logs.severity")}
          <select name="severity" defaultValue={narrowed.severity}>
            {severities.map((severity) => (
              <option key={severity} value={severity}>
                {severity}
              </option>
            ))}
          </select>
        </label>
        <label>
          {say("admin.logs.text")}
          <input
            type="search"
            name="text"
            defaultValue={narrowed.text}
            autoComplete="off"
          />
        </label>
        <button
          className="button button-submit"
          type="submit"
          title={say("admin.hover.logs.show")}
        >
          {say("admin.logs.show")}
        </button>
      </form>
      {refused !== undefined ? (
        <p className="refused" data-refused={refused}>
          {say(knows(refused) ? refused : "admin.logs.otherwise")}
        </p>
      ) : entries === undefined ? (
        <p className="log-reading">
          <span className="log-reading-wheel" aria-hidden="true" />
          {say("admin.logs.reading")}
        </p>
      ) : entries.length === 0 ? (
        <p data-none="">{say("admin.logs.none")}</p>
      ) : (
        <ul className="log-entries">
          {entries.map((entry) => {
            const request = requestOf(entry);
            return (
              <li key={entry.id}>
                <details className="log-entry" data-severity={entry.severity}>
                  <summary>
                    <span className="log-entry-severity">{entry.severity}</span>
                    <time
                      className="log-entry-written"
                      dateTime={entry.writtenAt}
                    >
                      {inSydney(entry.writtenAt)}
                    </time>
                    <span className="log-entry-request">
                      {request === undefined ? null : (
                        <a href={narrowedTo(narrowed, request)}>{request}</a>
                      )}
                    </span>
                    <span className="log-entry-message">{entry.message}</span>
                  </summary>
                  <pre className="log-entry-details">
                    {shown(entry.details)}
                  </pre>
                </details>
              </li>
            );
          })}
        </ul>
      )}
      {page === undefined ? null : (
        <nav className="log-pages">
          {page.newer && newest !== undefined ? (
            <a
              className="log-newer"
              href={pageOf(narrowed, { after: newest.id })}
            >
              {say("admin.logs.newer")}
            </a>
          ) : null}
          {page.older && oldest !== undefined ? (
            <a
              className="log-older"
              href={pageOf(narrowed, { before: oldest.id })}
            >
              {say("admin.logs.older")}
            </a>
          ) : null}
          {narrowed.before !== "" || narrowed.after !== "" ? (
            <a className="log-newest" href={pageOf(narrowed)}>
              {say("admin.logs.newest")}
            </a>
          ) : null}
        </nav>
      )}
    </div>
  );
};
