import { useEffect, useState } from "react";

import { refusalOf } from "../../shared/api.js";
import { knows, say } from "../../shared/words.js";
import "./countries.css";

// The tournaments played in a country the world rankings' list of their sport
// does not name (countries.feature): a row for each, the country and the
// tournament, whose name leads to its page, in the order the API sends them,
// which is by country, then the day they started, then name.

interface TournamentInUnlistedCountry {
  readonly name: string;
  readonly country: string;
  readonly countryName: string;
  readonly address: string;
}

export const Countries = (): React.JSX.Element => {
  const [tournaments, setTournaments] = useState<
    readonly TournamentInUnlistedCountry[] | undefined
  >();
  const [refused, setRefused] = useState<string | undefined>();

  useEffect(() => {
    let current = true;
    void fetch("/api/site/countries", {
      headers: { accept: "application/json" },
    })
      .then(async (response) => {
        if (response.ok) {
          const body = (await response.json()) as {
            tournaments: TournamentInUnlistedCountry[];
          };
          if (current) setTournaments(body.tournaments);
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
  }, []);

  return (
    <div className="stack" aria-busy={tournaments === undefined && !refused}>
      <h1>{say("admin.countries.title")}</h1>
      {refused !== undefined ? (
        <p className="refused" data-refused={refused}>
          {say(knows(refused) ? refused : "admin.countries.otherwise")}
        </p>
      ) : tournaments === undefined ? null : tournaments.length === 0 ? (
        <p data-none="">{say("admin.countries.none")}</p>
      ) : (
        <ul className="countries">
          {tournaments.map((tournament) => (
            <li key={tournament.address} className="country-tournament-row">
              <span className="country-name">{tournament.countryName}</span>
              <a className="country-tournament" href={`/${tournament.address}`}>
                {tournament.name}
              </a>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
};
