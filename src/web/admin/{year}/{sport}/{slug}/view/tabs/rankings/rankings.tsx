import { useEffect, useState } from "react";
import { say } from "../../../../../../words.js";
import "../../../../../../listed.css";

/** A competition the rankings file leaves out, and why, as the API answers it. */
interface LeftOut {
  /** Its id, since two competitions may be called the same. */
  readonly id: string;
  /** What its manager called it. */
  readonly name: string;
  /** Why it does not count towards the world rankings. */
  readonly why: "handicap" | "drawsAllowed" | "advantage" | "saidNotTo";
}

// The Rankings tab (rankings_tab.feature): what the file the world rankings
// are sent is, and a link to it, and for Golf Croquet a second, to the file
// with the day of each game, which its officer asked for. A link rather than a
// button, since it goes to an address and changes nothing. It is the same address for anybody
// (rankings.feature), so the links are drawn without asking the server.
//
// Beneath the links it says which competitions the file leaves out and why,
// since the file leaves them out without a word and a world ranking officer
// is not shown the Competitions tab where whether each counts is ticked. It is
// asked for each time the tab opens, from the tournament's page, rather than
// taken from what the page was answered when it loaded, since a manager may
// have added or changed a competition in the Competitions tab since. Each is
// a row of the list every tab lists in, its name and its reason beneath it,
// so that a long name and a long reason each wrap on a phone rather than run
// together. Where it cannot be asked, nothing is said of it rather than
// something that may not be true.
export const RankingsTab = ({
  address,
  sport,
}: {
  /** Where the tournament is found, as "2026/ac/spring-open". */
  readonly address: string;
  /** Its sport's code, as "ac". */
  readonly sport: string;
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
      <p className="rankings-kind">{say("admin.rankings.file")}</p>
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
      {typeof leftOut === "string" ? null : leftOut.length === 0 ? (
        <p>{say("admin.rankings.allIncluded")}</p>
      ) : (
        <>
          <p id="rankings-left-out">{say("admin.rankings.notIncluded")}</p>
          <ul className="listed" aria-labelledby="rankings-left-out">
            {leftOut.map((competition) => (
              <li className="listed-item" key={competition.id}>
                <span className="listed-name">{competition.name}</span>
                <span className="listed-about">
                  {say(`admin.rankings.why.${competition.why}`)}
                </span>
              </li>
            ))}
          </ul>
        </>
      )}
    </section>
  );
};
