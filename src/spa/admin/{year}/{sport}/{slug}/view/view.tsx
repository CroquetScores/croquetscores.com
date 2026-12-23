import { useEffect, useState } from "react";

import { go } from "../../../../shared/navigation.js";
import { TabControl } from "../../../../shared/tabs/TabControl.js";
import { HeldPage } from "../HeldPage.js";
import { TournamentSections } from "../TournamentSections.js";
import { say } from "../../../../shared/words.js";
import { CompetitionsTab } from "./tabs/competitions/competitions.js";
import { ManagersTab } from "./tabs/managers/managers.js";
import { NotesTab } from "./tabs/notes/notes.js";
import { PlayersTab } from "./tabs/players/players.js";
import { RankingsTab } from "./tabs/rankings/rankings.js";
import { ScorersTab } from "./tabs/scorers/scorers.js";
import { TeamsTab } from "./tabs/teams/teams.js";
import { TestsTab } from "./tabs/tests/tests.js";
import { refusalOf } from "../../../../shared/api.js";
import { RefusedPage } from "../RefusedPage.js";
import { Pencil } from "../../../../shared/icons/Pencil.js";
import { TrashCan } from "../../../../shared/icons/TrashCan.js";
import { DeleteTournamentDialog } from "./modal-dialogs/delete/delete.js";
import {
  standardHelp,
  teamsHelp,
} from "../../../../shared/help/helpAddress.js";

// A tournament's page (view.feature): headed by its name, with what there is
// to run in six tabs beneath it, and the section bar leading to its
// competitions' pages above (tournament_sections.feature). The tabs are parts
// of the one page
// rather than pages of their own, so they have no addresses: the page opens on
// the first the reader is offered, and choosing another leaves the address as
// it was. A manager is offered all six, where the tournament counts towards
// the world rankings, and one fewer where it does not, since only one that
// counts has a rankings file (rankings_tab.feature). A scorer is offered the
// Competitions tab alone. A tournament played by teams has teams and tests where a Standard
// one has players and competitions, so its tabs are Teams, Tests, Notes,
// Managers, Scorers and Rankings, and a scorer is offered Tests alone. Each tab says
// what it holds in a feature of its own.

interface Props {
  /** Where the tournament was asked for, as "2026/ac/spring-open". */
  readonly address: string;
}

/** What the page knows of the tournament, as the API answers it. */
interface Found {
  readonly id: string;
  readonly name: string;
  readonly address: string;
  /** The reader's part in it, which is what the page offers them. */
  readonly part: "manager" | "scorer" | "rankingOfficer";
  /** Whether the reader may change its players' world ranking names. */
  readonly mayChangeWorldRankingNames: boolean;
  /** Whether the reader may write to its managers, from the Managers tab. */
  readonly mayWriteToManagers: boolean;
  /** Whether it is played by teams, which gives it other tabs. */
  readonly playedByTeams: boolean;
  /** Its sport, by its code, where it has world rankings, for its players' dialog. */
  readonly worldRankingSport?: string | undefined;
  /** The most hoops a game of its sport is played to unless a competition says otherwise. */
  readonly usualMaximumHoops: number;
  /** Its sport, by its code, which says which kind of rankings file it has. */
  readonly sport: string;
  /** Whether it counts towards the world rankings, and so has a file. */
  readonly countsTowardsWorldRankings: boolean;
  /** Whether the reader may delete it, telling its managers: an administrator. */
  readonly mayDelete: boolean;
}

type Asked =
  | { readonly is: "asking" }
  | { readonly is: "refused"; readonly code: string }
  | { readonly is: "found"; readonly tournament: Found };

const standardTabs = [
  "players",
  "competitions",
  "notes",
  "managers",
  "scorers",
  "rankings",
] as const;
const teamTabs = [
  "teams",
  "tests",
  "notes",
  "managers",
  "scorers",
  "rankings",
] as const;
type Tab = (typeof standardTabs)[number] | (typeof teamTabs)[number];

// The page of the help for each tab. Managers and scorers share a page, and
// the rankings and notes pages are the same in name for both kinds of
// tournament, though each kind has a guide of its own.
const helpPageOf: Readonly<Record<Tab, string>> = {
  players: "players",
  competitions: "competitions",
  teams: "teams",
  tests: "tests",
  notes: "notes",
  managers: "managers-and-scorers",
  scorers: "managers-and-scorers",
  rankings: "rankings",
};

// What a reader is offered: every tab to a manager, and the competitions
// alone to a scorer, since scores are entered in a tournament's competitions
// and the rest is the managers' to change. A world ranking officer is offered
// the players besides, whose world ranking names it may change: after the
// competitions where it scores, and where it has no part, with the managers it
// may write to after them, and the rankings last. The page opens on the first.
const offeredTo = ({
  part,
  playedByTeams,
  mayChangeWorldRankingNames,
  mayWriteToManagers,
  countsTowardsWorldRankings,
}: Pick<
  Found,
  | "part"
  | "playedByTeams"
  | "mayChangeWorldRankingNames"
  | "mayWriteToManagers"
  | "countsTowardsWorldRankings"
>): readonly Tab[] => {
  if (part === "manager") {
    // The rankings file is only for a tournament that counts, so a manager of
    // one that does not is offered no tab to say so.
    return (playedByTeams ? teamTabs : standardTabs).filter(
      (tab) => tab !== "rankings" || countsTowardsWorldRankings,
    );
  }
  const players: readonly Tab[] = mayChangeWorldRankingNames
    ? [playedByTeams ? "teams" : "players"]
    : [];
  // The managers besides, to write to them, and to read and not change them
  // (managers_tab.feature): the one tab of the managers' an officer has,
  // whether or not it scores.
  const managers: readonly Tab[] = mayWriteToManagers ? ["managers"] : [];
  // The rankings last, for an officer, who takes the games from the file for
  // the world rankings. Asked by the same thing as the players are, since an
  // officer is the one who may change their world ranking names.
  const rankings: readonly Tab[] =
    mayChangeWorldRankingNames && countsTowardsWorldRankings
      ? ["rankings"]
      : [];
  if (part === "rankingOfficer") return [...players, ...managers, ...rankings];
  return [
    playedByTeams ? "tests" : "competitions",
    ...players,
    ...managers,
    ...rankings,
  ];
};

// The part a reader has in the competitions and tests, which a world ranking
// officer with no part in the tournament is never offered.
const partInCompetitions = (part: Found["part"]): "manager" | "scorer" =>
  part === "manager" ? "manager" : "scorer";

export const ViewTournament = ({ address }: Props): React.JSX.Element => {
  const [asked, setAsked] = useState<Asked>({ is: "asking" });
  const [chosen, setChosen] = useState<Tab>("players");
  const [deleting, setDeleting] = useState(false);
  // Said once the managers are told and the tournament is left where it is.
  const [told, setTold] = useState(false);

  useEffect(() => {
    // Asked as the page that edits it asks, and refused the same way: only a
    // manager runs a tournament, and an archived one can only be restored.
    void fetch(`/api/site/tournaments/at/${address}/page`, {
      headers: { accept: "application/json" },
    })
      .then(async (response) => {
        if (!response.ok) {
          setAsked({ is: "refused", code: await refusalOf(response) });
          return;
        }
        const answer = (await response.json()) as Found;
        // An address the tournament has moved on from sends the reader to
        // where it is now.
        if (answer.address !== address) {
          go(`/admin/${answer.address}`, "replace");
          return;
        }
        setAsked({ is: "found", tournament: answer });
        setChosen(offeredTo(answer)[0] ?? "competitions");
      })
      .catch(() => {
        setAsked({ is: "refused", code: "Unknown" });
      });
  }, [address]);

  if (asked.is === "asking") return <HeldPage />;

  if (asked.is === "refused") {
    return (
      <RefusedPage
        heading={say("admin.title")}
        code={asked.code}
        otherwise="admin.view.otherwise"
      />
    );
  }

  return (
    <>
      <TournamentSections
        tournament={asked.tournament.id}
        address={asked.tournament.address}
        reading="tournament"
      />
      <main id="content">
        <div className="page">
          <div className="panel stack">
            <div className="page-heading">
              <h1>{asked.tournament.name}</h1>
              {/* A manager's, as editing the tournament is: a scorer has no
                  tournament to edit (view.feature). */}
              {asked.tournament.part === "manager" ? (
                <a
                  className="button"
                  href={`/admin/${asked.tournament.address}/edit`}
                  title={say("admin.hover.tournaments.edit")}
                  aria-label={say("admin.tournaments.edit")}
                >
                  <Pencil />
                </a>
              ) : null}
              {/* An administrator's, after Edit: it tells the managers the
                  tournament is gone, and archives it if asked. */}
              {asked.tournament.mayDelete ? (
                <button
                  type="button"
                  className="button"
                  title={say("admin.hover.deleteTournament.open")}
                  aria-label={say("admin.deleteTournament.open")}
                  onClick={() => {
                    setTold(false);
                    setDeleting(true);
                  }}
                >
                  <TrashCan />
                </button>
              ) : null}
            </div>
            {told ? (
              <p className="dialog-status" role="status">
                {say("admin.deleteTournament.told")}
              </p>
            ) : null}
            <TabControl
              tabs={offeredTo(asked.tournament)}
              chosen={chosen}
              choose={setChosen}
              wordsFor={(tab) => say(`admin.view.${tab}`)}
              label={say("admin.view.tabs")}
              helpFor={(tab) =>
                (asked.tournament.playedByTeams ? teamsHelp : standardHelp)(
                  helpPageOf[tab],
                )
              }
            >
              {chosen === "players" ? (
                <PlayersTab
                  tournament={asked.tournament.id}
                  worldRankingSport={asked.tournament.worldRankingSport}
                  manages={asked.tournament.part === "manager"}
                />
              ) : null}
              {chosen === "competitions" ? (
                <CompetitionsTab
                  tournament={asked.tournament.id}
                  ranked={asked.tournament.worldRankingSport !== undefined}
                  usualMaximumHoops={asked.tournament.usualMaximumHoops}
                  golfCroquet={asked.tournament.sport === "gc"}
                  address={asked.tournament.address}
                  part={partInCompetitions(asked.tournament.part)}
                />
              ) : null}
              {chosen === "teams" ? (
                <TeamsTab
                  tournament={asked.tournament.id}
                  address={asked.tournament.address}
                  manages={asked.tournament.part === "manager"}
                />
              ) : null}
              {chosen === "tests" ? (
                <TestsTab
                  tournament={asked.tournament.id}
                  ranked={asked.tournament.worldRankingSport !== undefined}
                  usualMaximumHoops={asked.tournament.usualMaximumHoops}
                  golfCroquet={asked.tournament.sport === "gc"}
                  address={asked.tournament.address}
                  part={partInCompetitions(asked.tournament.part)}
                  toTeams={() => {
                    setChosen("teams");
                  }}
                />
              ) : null}
              {chosen === "notes" ? (
                <NotesTab
                  tournament={asked.tournament.id}
                  playedByTeams={asked.tournament.playedByTeams}
                />
              ) : null}
              {chosen === "managers" ? (
                <ManagersTab
                  tournament={asked.tournament.id}
                  playedByTeams={asked.tournament.playedByTeams}
                />
              ) : null}
              {chosen === "scorers" ? (
                <ScorersTab
                  tournament={asked.tournament.id}
                  playedByTeams={asked.tournament.playedByTeams}
                />
              ) : null}
              {chosen === "rankings" ? (
                <RankingsTab
                  address={asked.tournament.address}
                  sport={asked.tournament.sport}
                  officer={asked.tournament.part === "rankingOfficer"}
                />
              ) : null}
            </TabControl>
          </div>
        </div>
      </main>
      {deleting ? (
        <DeleteTournamentDialog
          tournament={asked.tournament.id}
          name={asked.tournament.name}
          told={() => {
            setDeleting(false);
            setTold(true);
          }}
          archived={() => {
            // Archived, the page is refused to everybody, so the reader is
            // taken to the list, where the tournament is no longer.
            go("/admin/");
          }}
          close={() => {
            setDeleting(false);
          }}
        />
      ) : null}
    </>
  );
};
