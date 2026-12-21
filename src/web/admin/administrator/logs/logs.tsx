import { useEffect, useState } from "react";

import { refusalOf } from "../../api.js";
import { knows, say } from "../../words.js";
import "./logs.css";

// The server's log (logs.feature), as the site's journal keeps it: the newest
// entries, each one line that is pressed to open the rest of what it carried,
// narrowed by a severity and a box to look text up in. Nothing removes an
// entry: the journal keeps what it keeps. A log that cannot be read is said to
// be so by its refusal, LogEntries.Unreadable, which is not the same as one
// with nothing in it.
//
// The narrowing is a form sent by GET, so the address carries it and the page
// is the same one however it is reached: opened from a link an administrator
// was sent, or returned to.

const severities = ["Trace", "Debug", "Info", "Warn", "Error", "Fatal"];

interface Entry {
  readonly id: string;
  readonly writtenAt: string;
  readonly severity: string;
  readonly message: string;
  readonly details: unknown;
}

// What the address narrows to. A severity the log does not write in is taken
// as Warn, the same as no severity at all, as a hand-written address may carry
// one. Warn and not Trace because an administrator comes to the log for what
// went wrong; Trace is one choice away.
const narrowedBy = (): { severity: string; text: string } => {
  const asked = new URLSearchParams(window.location.search);
  const severity = asked.get("severity") ?? "";
  return {
    severity: severities.includes(severity) ? severity : "Warn",
    text: asked.get("text") ?? "",
  };
};

export const Logs = (): React.JSX.Element => {
  const [narrowed] = useState(narrowedBy);
  const [entries, setEntries] = useState<readonly Entry[] | undefined>();
  const [refused, setRefused] = useState<string | undefined>();

  useEffect(() => {
    let current = true;
    const asking = new URLSearchParams({
      severity: narrowed.severity,
      text: narrowed.text,
    });
    void fetch(`/api/site/logs?${asking.toString()}`, {
      headers: { accept: "application/json" },
    })
      .then(async (response) => {
        if (response.ok) {
          const body = (await response.json()) as { entries: Entry[] };
          if (current) setEntries(body.entries);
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
      <form className="log-narrowing" method="get">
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
      ) : entries === undefined ? null : entries.length === 0 ? (
        <p data-none="">{say("admin.logs.none")}</p>
      ) : (
        <ul className="log-entries">
          {entries.map((entry) => (
            <li key={entry.id}>
              <details className="log-entry">
                <summary>
                  <span
                    className="log-entry-severity"
                    data-severity={entry.severity}
                  >
                    {entry.severity}
                  </span>
                  <time
                    className="log-entry-written"
                    dateTime={entry.writtenAt}
                  >
                    {entry.writtenAt}
                  </time>
                  <span className="log-entry-message">{entry.message}</span>
                </summary>
                <pre className="log-entry-details">
                  {JSON.stringify(entry.details, null, 2)}
                </pre>
              </details>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
};
