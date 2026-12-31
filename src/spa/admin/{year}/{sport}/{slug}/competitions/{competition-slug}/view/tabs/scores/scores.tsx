import { useState } from "react";

import { ModalDialog } from "../../../../../../../../shared/dialogs/ModalDialog.js";
import { standardHelp } from "../../../../../../../../shared/help/helpAddress.js";
import { knows, say } from "../../../../../../../../shared/words.js";
import {
  noOption,
  optionFace,
} from "../../../../../../../../shared/forms/optionFace.js";
import { ScoreDialog } from "../../modal-dialogs/score/score.js";
import { idInAddress, refusalOf } from "../../../../../../../../shared/api.js";
import "../../../../../../../../shared/lists/listed.css";
import "./scores.css";
import { useOneAtATime } from "../../../../../../../../shared/useOneAtATime.js";
import { useListed } from "../../../../../../../../shared/lists/useListed.js";
import { Pencil } from "../../../../../../../../shared/icons/Pencil.js";
import { TrashCan } from "../../../../../../../../shared/icons/TrashCan.js";

// A competition's Scores tab (scores_tab.feature): Add Score above the games
// in use, in the order they were entered, a table with a row to each, saying
// its number, the winner and their score, then the loser and theirs, and
// offering Edit, and Archive where it
// can be archived; after them the archived, struck through, offering Restore.
// Whatever is pressed, and whenever the dialog adds or corrects a game, the
// list is asked for again. In a knockout whose draw is not filled, Add Score
// says why scores cannot be added rather than opening the dialog.
//
// A test's page lists its scores here too, set out by team rather than by who
// won (view.feature beneath the test): a table headed by the first team's
// short name, "v" and the second's, each score a row with the first team's
// player, both scores the first team's player's first, then the second team's
// player, and Up and Down after what else it offers, to list them as they
// were played.

interface Props {
  /** The tournament's id. */
  readonly tournament: string;
  /** The competition's id. */
  readonly competition: string;
  /**
   * A knockout's draw has to be filled before any game can be added, and a
   * test's players are its teams'.
   */
  readonly kind: "block" | "knockout" | "swiss" | "test";
  /** Whether it is played as Advantage Golf Croquet (ScoreDialog). */
  readonly advantage: boolean;
  /** A test's two teams, which its scores are set out by. */
  readonly teams?: readonly [TeamSide, TeamSide] | undefined;
}

/** One of a test's teams, as its scores are set out by. */
export interface TeamSide {
  readonly id: string;
  readonly shortName: string;
}

/** A game as the API lists it. */
interface Listed {
  readonly id: string;
  readonly winner: string;
  readonly winnerId: string;
  readonly winnerScore: string;
  readonly loser: string;
  readonly loserId: string;
  readonly loserScore: string;
  /** In an Advantage competition, what it was entered as. */
  readonly winnerHoops?: number;
  readonly winnerTarget?: number;
  readonly loserHoops?: number;
  readonly loserTarget?: number;
  /** Whether the winner was declared by a "w". */
  readonly winnerWon?: boolean;
  readonly archived: boolean;
  readonly archivable: boolean;
  readonly withdrawn: boolean;
  readonly withdrawable: boolean;
  /** In a test, the team each player plays for, by its id. */
  readonly winnerTeam?: string;
  readonly loserTeam?: string;
}

// Whether the knockout `competition` has as many players and byes as its draw
// has places, counted as the knockout counts them: a withdrawn player keeps
// their place, so they count, and a bye fills one. Asked when Add Score is
// pressed, so that a place filled since the tab was opened is counted. Where
// either answer does not come, it is left to the knockout to refuse.
const drawFilled = async (
  tournament: string,
  competition: string,
): Promise<boolean> => {
  const ofTournament = `/api/site/tournaments/${idInAddress(tournament)}`;
  const asked = async <T,>(path: string): Promise<T | undefined> =>
    fetch(path, { headers: { accept: "application/json" } })
      .then(async (response) =>
        response.ok ? ((await response.json()) as T) : undefined,
      )
      .catch(() => undefined);
  const [competitions, players] = await Promise.all([
    asked<{
      competitions: { readonly id: string; readonly places?: number }[];
    }>(`${ofTournament}/competitions`),
    asked<{ players: unknown[] }>(
      `${ofTournament}/competitions/${idInAddress(competition)}/players`,
    ),
  ]);
  const places = competitions?.competitions.find(
    ({ id }) => id === competition,
  )?.places;
  if (places === undefined || players === undefined) return true;
  return players.players.length === places;
};

export const ScoresTab = ({
  tournament,
  competition,
  kind,
  advantage,
  teams,
}: Props): React.JSX.Element => {
  const [acting, setActing] = useState(false);
  // Whether a knockout's draw is being asked about, for Add Score. Apart from
  // `acting`, so that its answer is not taken for the end of something else
  // being done.
  const [askingDraw, setAskingDraw] = useState(false);
  const [adding, setAdding] = useState(false);
  // Why Add Score did not open the dialog, said until OK is pressed.
  const [unfilled, setUnfilled] = useState(false);
  // What was refused of what was last pressed, by its code: a game whose
  // player has been archived since is not restored until they are. The game
  // it is said beneath where it is a game's own, as a refused Restore is, and
  // above the list where it is not.
  const [refused, setRefused] = useState<
    { readonly code: string; readonly game?: string } | undefined
  >();
  // The game Edit was pressed on, which the dialog corrects.
  const [correcting, setCorrecting] = useState<Listed | undefined>();
  const at = `/api/site/tournaments/${idInAddress(tournament)}/competitions/${idInAddress(competition)}/games`;

  const { listed, asking, answered, askAgain } = useListed<Listed>(at, "games");

  const settled = !acting && answered === asking;
  const { begin } = useOneAtATime(settled);

  // None asks first: each is undone by another, and nothing is lost.
  const act = async (
    game: Listed,
    action: "archive" | "restore" | "withdraw" | "unwithdraw" | "up" | "down",
  ): Promise<void> => {
    if (!begin()) return;
    setActing(true);
    setRefused(undefined);
    // Said beneath a score the reader pressed Restore on, since a long list
    // would put the refusal away from it, and above the list otherwise.
    const placed = (code: string) =>
      action === "restore" ? { code, game: game.id } : { code };
    try {
      const response = await fetch(
        `${at.replace("/api/site/", "/api/v1/")}/${idInAddress(game.id)}/${action}`,
        {
          method: "POST",
        },
      );
      if (!response.ok) {
        setRefused(placed(await refusalOf(response)));
      }
    } catch {
      setRefused(placed("Unknown"));
    } finally {
      askAgain();
      setActing(false);
    }
  };

  const inUse = listed?.filter(({ archived }) => !archived) ?? [];
  const archived = listed?.filter((game) => game.archived) ?? [];

  const archivedSaid = (game: Listed): React.JSX.Element | null =>
    game.archived ? (
      <span className="visually-hidden">
        {say("admin.scores.archivedSaid")}
      </span>
    ) : null;

  // Said in words as well, since a line through a score is not read out.
  const withdrawnSaid = (game: Listed): React.JSX.Element | null =>
    game.withdrawn ? (
      <span className="visually-hidden" data-said="withdrawn">
        {say("admin.scores.withdrawnSaid")}
      </span>
    ) : null;

  // Whether the refusal is said beneath a score that is in the list. One whose
  // score is not, because the list has changed since, is said above it
  // rather than not at all.
  const shownBeneath =
    refused?.game !== undefined &&
    (listed ?? []).some((game) => game.id === refused.game);

  // Beneath the game that could not be restored, by its code.
  const refusedBeneath = (game: Listed): React.JSX.Element | null =>
    shownBeneath && refused?.game === game.id ? (
      <p
        className="listed-score-refused"
        role="alert"
        data-refused={refused.code}
      >
        {say(knows(refused.code) ? refused.code : "admin.scores.otherwise")}
      </p>
    ) : null;

  // Each game's number, found once for the list rather than by a search for
  // every row.
  const numbers = new Map(
    (listed ?? []).map((game, at) => [game.id, at + 1] as const),
  );

  // A score is a row of a table, so that it is told to a reader who cannot
  // see as one: the game's number, the winner, their score, the loser, their
  // score, and what can be done with it, and between the winner's score and
  // the loser the word that joins them, in a cell of its own so that it is not
  // read as part of the score. There are no column headings, since each cell
  // says what it is.
  const row = (game: Listed): React.JSX.Element => (
    <tr
      key={game.id}
      className="listed-item"
      data-archived={game.archived ? "" : undefined}
      data-withdrawn={game.withdrawn ? "" : undefined}
    >
      <td className="score-number">{numbers.get(game.id)}</td>
      <td>
        <span className="score-winner">{game.winner}</span>
      </td>
      <td>
        <span className="score-winner-score">{game.winnerScore}</span>
      </td>
      <td className="score-between">{say("admin.score.beat")}</td>
      <td>
        <span className="score-loser">{game.loser}</span>
      </td>
      <td>
        <span className="score-loser-score">{game.loserScore}</span>
      </td>
      <td>
        {archivedSaid(game)}
        {withdrawnSaid(game)}
        {options(game)}
        {refusedBeneath(game)}
      </td>
    </tr>
  );

  const gameTable = (
    games: readonly Listed[],
    listing: "in-use" | "archived",
  ): React.JSX.Element => (
    // Within a box of its own, which scrolls across where the table is wider
    // than the screen, since nothing in it wraps.
    <div className="scores-box">
      <table className="game-scores">
        <tbody data-listed={listing}>{games.map(row)}</tbody>
      </table>
    </div>
  );

  // A test's score from the first team's side, whoever won: the first team's
  // player, both scores theirs first, then the second team's player. Each part
  // keeps its winner's or loser's class, so that it is read as either is.
  const testRow = (game: Listed, first: TeamSide): React.JSX.Element => {
    const firstWon = game.winnerTeam === first.id;
    const [left, right] = firstWon
      ? (["winner", "loser"] as const)
      : (["loser", "winner"] as const);
    return (
      <tr
        key={game.id}
        className="listed-item"
        data-archived={game.archived ? "" : undefined}
      >
        <td className={`score-player score-${left}`}>{game[left]}</td>
        <td className="listed-score">
          <span className={`score-${left}-score`}>{game[`${left}Score`]}</span>
          {" - "}
          <span className={`score-${right}-score`}>
            {game[`${right}Score`]}
          </span>
        </td>
        <td className={`score-player score-${right}`}>{game[right]}</td>
        <td>
          {archivedSaid(game)}
          {options(game)}
          {refusedBeneath(game)}
        </td>
      </tr>
    );
  };

  const testTable = (
    games: readonly Listed[],
    listing: "in-use" | "archived",
    [first, second]: readonly [TeamSide, TeamSide],
  ): React.JSX.Element => (
    // Within a box of its own, which scrolls across where the table is wider
    // than the screen, since nothing in it wraps.
    <div className="scores-box">
      <table className="test-scores">
        <thead>
          <tr>
            <th scope="col" className="test-team">
              {first.shortName}
            </th>
            <th scope="col">{say("admin.test.versus")}</th>
            <th scope="col" className="test-team">
              {second.shortName}
            </th>
            {/* What each score offers, which needs no heading to be read. */}
            <td />
          </tr>
        </thead>
        <tbody data-listed={listing}>
          {games.map((game) => testRow(game, first))}
        </tbody>
      </table>
    </div>
  );

  const options = (game: Listed): React.JSX.Element => (
    <span className="listed-options">
      {/* Every game in use, first, as Edit is on every list in the admin:
            its scores can always be corrected, and its players where it could
            be archived, which the dialog is told. An archived game is
            restored before it is corrected. */}
      {game.archived ? null : (
        <button
          type="button"
          className="button"
          data-action="edit"
          title={say("admin.hover.scores.edit")}
          aria-label={say("admin.scores.edit")}
          onClick={() => {
            setCorrecting(game);
          }}
        >
          <Pencil />
        </button>
      )}
      {game.archived ? (
        <button
          type="button"
          className="button"
          title={say("admin.hover.scores.restore")}
          onClick={() => void act(game, "restore")}
        >
          {say("admin.scores.restore")}
        </button>
      ) : game.archivable ? (
        <button
          type="button"
          className="button"
          title={say("admin.hover.scores.archive")}
          aria-label={say("admin.scores.archive")}
          onClick={() => void act(game, "archive")}
        >
          <TrashCan />
        </button>
      ) : inUse.some(({ archivable }) => archivable) ? (
        // Its room, where other games offer Archive, so that what is beside
        // it lines up with theirs (optionFace.tsx).
        noOption("archive", say("admin.scores.archive"))
      ) : null}
      {/* A block's or a Swiss's score, after Archive, as the Players tab
            offers Withdraw: one played but not to count, which a withdrawn
            score is offered back from. Only a block or a Swiss answers either,
            so every score in use there offers one of the two. */}
      {game.archived ? null : game.withdrawn ? (
        <button
          type="button"
          className="button"
          title={say("admin.hover.scores.unwithdraw")}
          onClick={() => void act(game, "unwithdraw")}
        >
          {say("admin.scores.unwithdraw")}
        </button>
      ) : game.withdrawable ? (
        <button
          type="button"
          className="button"
          title={say("admin.hover.scores.withdraw")}
          onClick={() => void act(game, "withdraw")}
        >
          {say("admin.scores.withdraw")}
        </button>
      ) : null}
      {/* A test's scores, last and drawn as arrows, as a list's Up and Down
          are, so that the scores can be listed as they were played. Nowhere
          to go is nothing to press, but its room is kept. */}
      {teams === undefined || game.archived || inUse.length < 2
        ? null
        : (["up", "down"] as const).map((direction) => {
            const place = inUse.indexOf(game);
            const offered =
              direction === "up" ? place > 0 : place < inUse.length - 1;
            const words = say(`admin.scores.${direction}`);
            return offered ? (
              <button
                key={direction}
                type="button"
                className="button"
                data-action={direction}
                onClick={() => void act(game, direction)}
                {...optionFace(
                  direction,
                  words,
                  say(`admin.hover.scores.${direction}`),
                )}
              />
            ) : (
              noOption(direction, words)
            );
          })}
    </span>
  );

  return (
    <section className="stack scores-tab" aria-busy={!settled || askingDraw}>
      {/* Above the list rather than beneath it, where a long one would push
          it off a phone's screen. */}
      <p>
        <button
          type="button"
          className="button"
          title={say("admin.hover.scores.add")}
          onClick={() => {
            if (kind !== "knockout") {
              setAdding(true);
              return;
            }
            setAskingDraw(true);
            void drawFilled(tournament, competition).then((filled) => {
              setAskingDraw(false);
              if (filled) setAdding(true);
              else setUnfilled(true);
            });
          }}
        >
          {say("admin.scores.add")}
        </button>
      </p>
      {refused === undefined || shownBeneath ? null : (
        <p className="listed-refused" data-refused={refused.code}>
          {say(knows(refused.code) ? refused.code : "admin.scores.otherwise")}
        </p>
      )}
      {listed === undefined ? null : listed.length === 0 ? (
        <p className="listed-none">{say("admin.scores.none")}</p>
      ) : (
        <>
          {inUse.length > 0
            ? teams === undefined
              ? gameTable(inUse, "in-use")
              : testTable(inUse, "in-use", teams)
            : null}
          {archived.length > 0 ? (
            <>
              <h2 className="listed-archived-heading">
                {say("admin.scores.archived")}
              </h2>
              {teams === undefined
                ? gameTable(archived, "archived")
                : testTable(archived, "archived", teams)}
            </>
          ) : null}
        </>
      )}
      {unfilled ? (
        // The knockout's own words for refusing a game, since this is that
        // refusal said before anything is typed that it would throw away.
        <ModalDialog
          help={standardHelp("scores", "draw-filled-first")}
          title={say("admin.scores.drawNotFilledTitle")}
          action={say("admin.modal.ok")}
          hover={say("admin.hover.modal.ok")}
          act={() => {
            setUnfilled(false);
          }}
          cancel={() => {
            setUnfilled(false);
          }}
          alone
        >
          <p>{say("Competition.DrawNotFilled")}</p>
        </ModalDialog>
      ) : null}
      {adding || correcting !== undefined ? (
        <ScoreDialog
          tournament={tournament}
          competition={competition}
          inATest={kind === "test"}
          advantage={advantage}
          correcting={correcting}
          kept={askAgain}
          close={() => {
            setAdding(false);
            setCorrecting(undefined);
          }}
        />
      ) : null}
    </section>
  );
};
