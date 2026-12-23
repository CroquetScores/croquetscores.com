import { useEffect, useState } from "react";
import { datedWithYear } from "../../../../../../shared/dates.js";
import { say } from "../../../../../../shared/words.js";
import "../../../../../../shared/lists/listed.css";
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

/** A world ranking name the site changed to follow the rankings, as the API answers it. */
interface Renamed {
  /** What the player is called now. */
  readonly player: string;
  /** What their team is called now, for a player in a team. */
  readonly team?: string;
  /** Their world ranking name before. */
  readonly from: string;
  /** Their world ranking name after. */
  readonly to: string;
  /** When it was made, as "2026-12-14T09:00:00.000Z". */
  readonly at: string;
}

/** What the tab is answered with, from the tournament's page. */
interface Answered {
  readonly leftOut: readonly LeftOut[];
  readonly renames: readonly Renamed[];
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
//
// Beneath the links, the world ranking names the site changed to follow the
// rankings, newest first, so that a reader who finds one changed can tell it
// was not a manager. They come with the competitions left out, from the same
// answer, and nothing is said of them where there are none, not even the words
// that would head them. Each is a row as a competition left out is: the player
// as they are called now, their team where they play in one, the names before
// and after in one phrase of the language's, so that each language orders
// them as it must, and the day. The day is the moment's own in UTC, read off
// its writing as the admin's other days are, so that every reader is told the
// same day, and the browser names its month.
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
  const [answered, setAnswered] = useState<Answered | "asking" | "unknown">(
    "asking",
  );

  useEffect(() => {
    let current = true;
    void fetch(`/api/site/tournaments/at/${address}/page`, {
      headers: { accept: "application/json" },
    })
      .then(async (response) => {
        if (!response.ok) throw new Error(String(response.status));
        const answer = (await response.json()) as {
          readonly leftOutOfWorldRankings: readonly LeftOut[];
          // Left out by a server not yet deployed with them, while the admin
          // it is answering already has been.
          readonly worldRankingRenames?: readonly Renamed[];
        };
        if (current) {
          setAnswered({
            leftOut: answer.leftOutOfWorldRankings,
            renames: answer.worldRankingRenames ?? [],
          });
        }
      })
      .catch(() => {
        if (current) setAnswered("unknown");
      });
    return () => {
      current = false;
    };
  }, [address]);

  const leftOut = typeof answered === "string" ? null : answered.leftOut;
  const renames = typeof answered === "string" ? [] : answered.renames;
  const language = document.documentElement.lang || "en";

  return (
    <section className="stack" aria-busy={answered === "asking"}>
      {leftOut === null ? null : leftOut.length === 0 ? (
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
      {renames.length === 0 ? null : (
        <div className="rankings-renames">
          <p id="rankings-renames">{say("admin.rankings.renames")}</p>
          <ul className="listed" aria-labelledby="rankings-renames">
            {renames.map((renamed, index) => {
              const day = renamed.at.slice(0, 10);
              return (
                // Nothing else tells two changes apart: one player's name
                // can change twice, at one moment or another.
                <li className="listed-item" key={index}>
                  <span>
                    <span className="rankings-rename-player">
                      {renamed.player}
                    </span>{" "}
                    {renamed.team === undefined ? null : (
                      <>
                        <span className="rankings-rename-team">
                          {say("admin.rankings.renamedInTeam", {
                            team: renamed.team,
                          })}
                        </span>{" "}
                      </>
                    )}
                    <span className="rankings-rename-names">
                      {say("admin.rankings.renamed", {
                        from: renamed.from,
                        to: renamed.to,
                      })}
                    </span>{" "}
                    <time className="rankings-rename-day" dateTime={day}>
                      {datedWithYear(day, day, language)}
                    </time>
                  </span>
                </li>
              );
            })}
          </ul>
        </div>
      )}
    </section>
  );
};
