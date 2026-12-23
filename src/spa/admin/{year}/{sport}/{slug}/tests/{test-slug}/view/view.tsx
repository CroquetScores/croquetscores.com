import { useEffect, useState } from "react";

import { go } from "../../../../../../shared/navigation.js";
import { say } from "../../../../../../shared/words.js";
import { ScoresTab } from "../../../competitions/{competition-slug}/view/tabs/scores/scores.js";
import { HeldPage } from "../../../HeldPage.js";
import { TournamentSections } from "../../../TournamentSections.js";
import { TestPlayed } from "../../../view/tabs/tests/tests.js";
import { idInAddress, refusalOf } from "../../../../../../shared/api.js";
import "../../../teams/{team-slug}/view/view.css";
import { RefusedPage } from "../../../RefusedPage.js";

// A test's page (view.feature beneath the test): headed by its teams' names,
// as "Australia v England", and beneath that how it is played, as the Tests
// tab writes it, so that a reader who has come to the wrong test sees so at
// once. A test has no players entered in it, so its scores are the one thing
// it shows, and it has no tabs: the scores are listed as a competition's
// Scores tab lists them, set out by team. Managers and scorers see the same
// page. Its tournament's section bar is above, with the test marked.

interface Props {
  /** Where its tournament was asked for, as "2026/ac/spring-tests". */
  readonly address: string;
  /** Where it was asked for beneath its tournament. */
  readonly slug: string;
}

/** What the page knows of the test, as the API answers its page. */
interface Found {
  readonly id: string;
  readonly tournament: string;
  readonly name: string;
  readonly kind: string;
  readonly tournamentAddress: string;
  readonly slug: string;
  /** Whether it is played as Advantage Golf Croquet. */
  readonly advantage: boolean;
}

/** The test as its tournament lists it, with what the heading says of it. */
interface Listed {
  readonly id: string;
  readonly teams: readonly {
    readonly id: string;
    readonly name: string;
    readonly shortName: string;
  }[];
  readonly expectedMatches: number;
  readonly bestOf: number;
}

type Asked =
  | { readonly is: "asking" }
  | { readonly is: "refused"; readonly code: string }
  | { readonly is: "found"; readonly test: Found; readonly listed: Listed };

export const ViewTest = ({ address, slug }: Props): React.JSX.Element => {
  const [asked, setAsked] = useState<Asked>({ is: "asking" });

  useEffect(() => {
    const refused = (code: string): void => {
      setAsked({ is: "refused", code });
    };
    void (async () => {
      // Found as a competition's page is, since a test is one of its
      // tournament's competitions, and refused the same way.
      const response = await fetch(
        `/api/site/tournaments/at/${address}/competitions/${slug}/page`,
        { headers: { accept: "application/json" } },
      );
      if (!response.ok) {
        refused(await refusalOf(response));
        return;
      }
      const answer = (await response.json()) as Found;
      // Any other competition is not a test, and there is no test here.
      if (answer.kind !== "test") {
        refused("Tournament.NoSuchCompetition");
        return;
      }
      // An address the tournament has moved on from sends the reader to the
      // test where it is now.
      if (answer.tournamentAddress !== address) {
        go(
          `/admin/${answer.tournamentAddress}/tests/${answer.slug}`,
          "replace",
        );
        return;
      }
      const all = await fetch(
        `/api/site/tournaments/${idInAddress(answer.tournament)}/competitions`,
        { headers: { accept: "application/json" } },
      );
      const listed = all.ok
        ? ((await all.json()) as { competitions: Listed[] }).competitions.find(
            ({ id }) => id === answer.id,
          )
        : undefined;
      if (listed === undefined) {
        refused("Unknown");
        return;
      }
      setAsked({ is: "found", test: answer, listed });
    })().catch(() => {
      refused("Unknown");
    });
  }, [address, slug]);

  if (asked.is === "asking") return <HeldPage />;

  if (asked.is === "refused") {
    return (
      <RefusedPage
        heading={say("admin.title")}
        code={asked.code}
        otherwise="admin.testView.otherwise"
      />
    );
  }

  const { test, listed } = asked;
  const [first, second] = listed.teams;
  return (
    <>
      <TournamentSections
        tournament={test.tournament}
        address={test.tournamentAddress}
        reading={{ competition: test.slug }}
      />
      <main id="content">
        <div className="page">
          <div className="panel stack">
            {/* By its teams' names, where the section bar and the Tests tab
                call it by their short names. */}
            <h1>
              {first?.name} {say("admin.test.versus")} {second?.name}
            </h1>
            <p className="page-about">
              <TestPlayed
                expectedMatches={listed.expectedMatches}
                bestOf={listed.bestOf}
              />
            </p>
            <div id="page-list">
              <ScoresTab
                tournament={test.tournament}
                competition={test.id}
                kind="test"
                advantage={test.advantage}
                teams={
                  first === undefined || second === undefined
                    ? undefined
                    : [first, second]
                }
              />
            </div>
          </div>
        </div>
      </main>
    </>
  );
};
