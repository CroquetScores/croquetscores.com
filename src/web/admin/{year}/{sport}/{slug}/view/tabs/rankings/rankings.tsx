import { useEffect, useState } from "react";
import { say } from "../../../../../../words.js";
import "../../../../../../listed.css";
import "./rankings.css";

/** A competition the rankings file leaves out, and why, as the API answers it. */
interface LeftOut {
  /** Its id, since two competitions may be called the same. */
  readonly id: string;
  /** What its manager called it. */
  readonly name: string;
  /** Why it does not count towards the world rankings. */
  readonly why: "handicap" | "drawsAllowed" | "advantage" | "saidNotTo";
}

// The Rankings tab (rankings_tab.feature). It begins with which competitions
// the file leaves out and why, since that is what may need doing something
// about: the file leaves them out without a word and a world ranking officer
// is not shown the Competitions tab where whether each counts is ticked. It is
// asked for each time the tab opens, from the tournament's page, rather than
// taken from what the page was answered when it loaded, since a manager may
// have added or changed a competition in the Competitions tab since. Each is
// a row of the list every tab lists in, its reason following its name on the
// same line, so that the two are read together and a long one wraps on a
// phone after the other. Where it cannot be asked, nothing is said of it
// rather than something that may not be true.
//
// Then what the file the world rankings are sent is, to a manager and not to
// an officer with no part in the tournament, since it tells managers they need
// do nothing, which is the officer's own work. Then a link to the file, and
// for Golf Croquet a second, to the file with the day of each game, which its
// officer asked for. A link rather than a button, since it goes to an address
// and changes nothing. It is the same address for anybody (rankings.feature),
// so the links are drawn without asking the server.
export const RankingsTab = ({
  address,
  sport,
  officer,
}: {
  /** Where the tournament is found, as "2026/ac/spring-open". */
  readonly address: string;
  /** Its sport's code, as "ac". */
  readonly sport: string;
  /** Whether the reader is a world ranking officer with no other part in it. */
  readonly officer: boolean;
}): React.JSX.Element => {
  const [leftOut, setLeftOut] = useState<
    readonly LeftOut[] | "asking" | "unknown"
  >("asking");

  useEffect(() => {
    let current = true;
    void fetch(`/api/site/tournaments/at/${address}/page`, {
      headers: { accept: "application/json" },
    })
      .then(async (response) => {
        if (!response.ok) throw new Error(String(response.status));
        const answer = (await response.json()) as {
          readonly leftOutOfWorldRankings: readonly LeftOut[];
        };
        if (current) setLeftOut(answer.leftOutOfWorldRankings);
      })
      .catch(() => {
        if (current) setLeftOut("unknown");
      });
    return () => {
      current = false;
    };
  }, [address]);

  return (
    <section className="stack" aria-busy={leftOut === "asking"}>
      {typeof leftOut === "string" ? null : leftOut.length === 0 ? (
        <p>{say("admin.rankings.allIncluded")}</p>
      ) : (
        <div className="rankings-left-out">
          <p id="rankings-left-out">{say("admin.rankings.notIncluded")}</p>
          <ul className="listed" aria-labelledby="rankings-left-out">
            {leftOut.map((competition) => (
              <li className="listed-item" key={competition.id}>
                <span>
                  <span className="rankings-left-out-name">
                    {competition.name}
                  </span>{" "}
                  <span className="rankings-left-out-why">
                    {say(`admin.rankings.why.${competition.why}`)}
                  </span>
                </span>
              </li>
            ))}
          </ul>
        </div>
      )}
      {officer ? null : (
        <p className="rankings-kind">{say("admin.rankings.file")}</p>
      )}
      <p>
        <a className="button" href={`/${address}/rankings`}>
          {say("admin.rankings.download")}
        </a>
      </p>
      {sport === "gc" ? (
        <p>
          <a className="button" href={`/${address}/rankings2`}>
            {say("admin.rankings.downloadWithGameDate")}
          </a>
        </p>
      ) : null}
    </section>
  );
};
