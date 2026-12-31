import { useEffect, useRef, useState } from "react";

import { ModalDialog } from "../../../../../../../../shared/dialogs/ModalDialog.js";
import { standardHelp } from "../../../../../../../../shared/help/helpAddress.js";
import { knows, say } from "../../../../../../../../shared/words.js";
import { AddPlayersDialog } from "../../modal-dialogs/add-players/add-players.js";
import { CarryForwardDialog } from "../../modal-dialogs/carry-forward/carry-forward.js";
import {
  noOption,
  optionFace,
} from "../../../../../../../../shared/forms/optionFace.js";
import { idInAddress } from "../../../../../../../../shared/api.js";
import { aboutPlayer } from "../../../../../../../../shared/people/aboutPlayer.js";
import { useOneAtATime } from "../../../../../../../../shared/useOneAtATime.js";
import { useDragToPlace } from "../../../../../../../../shared/lists/useDragToPlace.js";
import "../../../../../../../../shared/lists/listed.css";

// A competition's Players tab ({competition_slug}/view/tabs/players/): a drop-down
// of the tournament's players not in the competition, with Add Player, above
// the players playing in the competition's order, each offering Carry
// Forward, Remove, Withdraw, Up and Down, and after them the withdrawn,
// offering Unwithdraw. Carry Forward opens its own dialog, in a block or a
// Swiss, which have standings for it to count in. Add Several, offered where
// there are two or more to choose from, opens a dialog to tick them in and
// enter them in one go.
// Remove and Withdraw ask first. A player Add Player cannot enter is said
// beneath the drop-down, by the refusal's code, until another is chosen. A
// knockout offers Bye first, however many are added, and a bye is listed as
// Bye, offering Up, Down and Remove. Once a knockout has a game its draw is
// fixed, so nobody is added, moved or removed. A player or bye playing, where
// Up and Down are offered, can also be dragged by a handle at the start of
// their row into another place, in one move. Whatever is done, the list is
// asked for again.

interface Props {
  /** The tournament's id. */
  readonly tournament: string;
  /** The competition's id. */
  readonly competition: string;
  readonly kind: "block" | "knockout" | "swiss";
  /** Whether it is played as Advantage Golf Croquet (CarryForwardDialog). */
  readonly advantage: boolean;
  /**
   * Whether the players are set by hand. A losers knockout's are not: they are
   * put there as the matches they lost are decided, so the tab only shows them.
   */
  readonly canSetPlayers: boolean;
}

/** A flag as the API says it is seen. */
interface Seen {
  readonly code: string;
  readonly name: string;
  readonly image: string;
}

/** A competition's player as the API lists them. */
interface Listed {
  readonly id: string;
  readonly name: string;
  readonly representing: string | undefined;
  readonly handicap: string | undefined;
  readonly flag: Seen | undefined;
  readonly tournamentPlayer: string;
  readonly withdrawn: boolean;
  /** Whether they have a game in use, which keeps them from being removed. */
  readonly hasGamesInUse: boolean;
  /** Whether this is a knockout's bye, which is nobody. */
  readonly bye: boolean;
  /** Where they come in the competition, which is what names a bye. */
  readonly order: number;
  /** What they carry forward, nothing in a count they carry nothing in. */
  readonly carryForward: Readonly<Record<string, number | undefined>>;
}

/** One of the tournament's players, as the tournament lists them. */
interface OfTheTournament {
  readonly id: string;
  readonly name: string;
  readonly archived: boolean;
}

type Action =
  "carryForward" | "up" | "down" | "withdraw" | "unwithdraw" | "remove";

// The tournament player a bye is entered as: every digit 0.
const BYE = "tournament-player/00000000-0000-0000-0000-000000000000";

const asked = async <T,>(at: string, field: string): Promise<T[] | undefined> =>
  fetch(at, { headers: { accept: "application/json" } })
    .then(async (response) =>
      response.ok
        ? ((await response.json()) as Record<string, T[]>)[field]
        : undefined,
    )
    .catch(() => undefined);

export const CompetitionPlayersTab = ({
  tournament,
  competition,
  kind,
  advantage,
  canSetPlayers,
}: Props): React.JSX.Element => {
  const [listed, setListed] = useState<readonly Listed[] | undefined>();
  const [offered, setOffered] = useState<readonly OfTheTournament[]>([]);
  const [played, setPlayed] = useState(false);
  const [chosen, setChosen] = useState("");
  // Counted up to ask again, once something has been done.
  const [asking, setAsking] = useState(0);
  const [answered, setAnswered] = useState<number | undefined>();
  const [acting, setActing] = useState(false);
  // Why the player chosen was not entered, in the reader's language, until
  // another is chosen: it was about that one.
  const [refused, setRefused] = useState<
    readonly { readonly code: string; readonly words: string }[]
  >([]);
  // The player a manager is asked about before they are removed or withdrawn.
  const [confirming, setConfirming] = useState<
    | { readonly player: Listed; readonly action: "remove" | "withdraw" }
    | undefined
  >();
  // The player whose carry forward is being changed, in its dialog.
  const [carrying, setCarrying] = useState<Listed | undefined>();
  // Whether the dialog to tick several players to add is open.
  const [addingSeveral, setAddingSeveral] = useState(false);
  const choice = useRef<HTMLSelectElement>(null);
  const playingList = useRef<HTMLUListElement>(null);
  const ofTournament = `/api/site/tournaments/${idInAddress(tournament)}`;
  const at = `${ofTournament}/competitions/${idInAddress(competition)}`;
  const v1 = at.replace("/api/site/", "/api/v1/");

  useEffect(() => {
    let current = true;
    void Promise.all([
      asked<Listed>(`${at}/players`, "players"),
      asked<OfTheTournament>(`${ofTournament}/players`, "players"),
      // Only a knockout's draw is fixed by its games.
      kind === "knockout"
        ? asked<{ readonly archived: boolean }>(`${at}/games`, "games")
        : Promise.resolve([]),
    ]).then(([players, ofTheTournament, games]) => {
      if (!current) return;
      const canBeAdded = (ofTheTournament ?? []).filter(
        (player) =>
          !player.archived &&
          !(players ?? []).some(
            ({ tournamentPlayer }) => tournamentPlayer === player.id,
          ),
      );
      setListed(players);
      setOffered(canBeAdded);
      // Only a game in use fixes the draw: an archived one counts for nothing.
      setPlayed((games ?? []).some(({ archived }) => !archived));
      // Whoever is chosen stays chosen where they can still be added, since
      // the next can be chosen before this has come back.
      setChosen((now) =>
        (now === BYE && kind === "knockout") ||
        canBeAdded.some(({ id }) => id === now)
          ? now
          : "",
      );
      setAnswered(asking);
    });
    return () => {
      current = false;
    };
  }, [at, ofTournament, kind, asking]);

  const settled = !acting && answered === asking;
  const { free, begin } = useOneAtATime(settled);

  const done = async (sending: () => Promise<unknown>): Promise<void> => {
    if (!begin()) return;
    setActing(true);
    // Asked again whether or not it was done, since the list is to say who
    // the players are now.
    try {
      await sending();
    } catch {
      // A request that never arrived is said by the list asked for again.
    } finally {
      setAsking((count) => count + 1);
      setActing(false);
    }
  };

  // Every bye has the same id, so a bye is named by its order as well.
  const act = (player: Listed, action: Action): Promise<void> =>
    done(() =>
      fetch(
        `${v1}/players/${idInAddress(player.id)}/${action}${
          player.bye ? `?order=${String(player.order)}` : ""
        }`,
        { method: "POST" },
      ),
    );

  // Put in the place of whoever was let go on, counted among every entry in
  // the competition's order, the withdrawn included, as the API counts it: a
  // withdrawn player keeps their place in a knockout's draw, so a place among
  // those playing alone would name somebody else. The list is redrawn in the
  // order let go in at once, rather than jumping back while it is asked for
  // again; what comes back is what the competition says, refused or not.
  const putInPlace = (from: number, to: number): void => {
    if (listed === undefined) return;
    const moving = playing[from];
    const there = playing[to];
    if (moving === undefined || there === undefined) return;
    // Not redrawn in an order that is not going to be asked for, where
    // something was pressed while they were being dragged.
    if (!free()) return;
    const place = listed.indexOf(there) + 1;
    const others = listed.filter((each) => each !== moving);
    const put = others.indexOf(there) + (to > from ? 1 : 0);
    setListed([...others.slice(0, put), moving, ...others.slice(put)]);
    void done(() =>
      fetch(
        `${v1}/players/${idInAddress(moving.id)}/move?place=${String(place)}${
          moving.bye ? `&order=${String(moving.order)}` : ""
        }`,
        { method: "POST" },
      ),
    );
  };

  const nameOf = (player: Listed): string =>
    player.bye ? say("admin.competitionPlayers.bye") : player.name;

  // A refusal by its code, in its own words or in the words for any.
  const refusal = (code: string) => ({
    code,
    words: say(knows(code) ? code : "admin.competitionPlayers.otherwise"),
  });

  const add = (): Promise<void> =>
    done(async () => {
      const response = await fetch(
        `/api/v1/tournaments/${idInAddress(tournament)}/competitions/${idInAddress(competition)}/players`,
        {
          method: "POST",
          headers: {
            accept: "application/json",
            "content-type": "application/json",
          },
          body: JSON.stringify({ player: idInAddress(chosen) }),
        },
      );
      if (response.ok) {
        // Nobody, now that they have been entered, unless another has been
        // chosen since.
        setChosen((now) => (now === chosen ? "" : now));
        setRefused([]);
        // Back to the drop-down, so that the next can be chosen and added
        // from the keyboard without going back up to find it. It stays drawn
        // while the list is asked for again, so it can be given the focus
        // now rather than once the list has come back.
        choice.current?.focus();
        return;
      }
      const answer = (await response.json().catch(() => ({}))) as {
        code?: string;
        error?: string;
        broken?: { code: string }[];
      };
      // Whoever was refused, though another has been chosen since, or why would
      // be read as being about the other.
      setChosen(chosen);
      setRefused(
        answer.broken?.map(({ code }) => refusal(code)) ?? [
          refusal(answer.code ?? answer.error ?? "Unknown"),
        ],
      );
    });

  // A knockout's players are its draw, fixed once it has a game.
  const fixed = (kind === "knockout" && played) || !canSetPlayers;
  const playing = listed?.filter(({ withdrawn }) => !withdrawn) ?? [];
  const withdrawn = listed?.filter((player) => player.withdrawn) ?? [];

  const button = (player: Listed, action: Action): React.JSX.Element => (
    <button
      key={action}
      type="button"
      className="button"
      data-action={action}
      onClick={() => {
        if (action === "carryForward") {
          setCarrying(player);
        } else if (action === "remove" || action === "withdraw") {
          // Not asked while something else is being done, as nothing is done
          // then: a bye is named by its order, which may be about to change.
          if (free()) setConfirming({ player, action });
        } else {
          void act(player, action);
        }
      }}
      {...optionFace(
        action,
        say(`admin.competitionPlayers.${action}`),
        say(`admin.hover.competitionPlayers.${action}`),
      )}
    />
  );

  // A button where `offered`, and its room where not, so that what comes after
  // it lines up with the rows that do offer it (optionFace.tsx).
  const buttonOrRoom = (
    offered: boolean,
    player: Listed,
    action: Action,
  ): React.JSX.Element =>
    offered
      ? button(player, action)
      : noOption(action, say(`admin.competitionPlayers.${action}`));
  // Room is kept only for what some row offers: a gap no row fills would be
  // space and nothing else. A fixed draw removes and moves nobody, a lone
  // player moves nowhere, and a list of byes withdraws nobody.
  const removable = (player: Listed): boolean =>
    !fixed && !player.hasGamesInUse;
  const anyRemove = playing.some(removable);
  const anyWithdraw = canSetPlayers && playing.some(({ bye }) => !bye);
  const anyMove = !fixed && playing.length > 1;
  const drag = useDragToPlace(
    playingList,
    playing.map(({ id, order }) => `${id}@${String(order)}`).join(" "),
    settled,
    putInPlace,
  );
  // A knockout is decided by its draw, so has no standings to carry anything
  // forward into, and a bye, which is only ever in one, is nobody.
  const anyCarryForward = kind !== "knockout";

  // `place` is the row's among those playing, where it can be dragged.
  const row = (
    player: Listed,
    options: React.JSX.Element[],
    place?: number,
  ) => (
    <li
      // A bye's id is every bye's, so its order tells it apart.
      key={`${player.id}@${String(player.order)}`}
      className="listed-item"
      data-withdrawn={player.withdrawn ? "" : undefined}
      data-bye={player.bye ? "" : undefined}
      data-dragging={
        place !== undefined && drag.dragging(place) ? "" : undefined
      }
      style={place === undefined ? undefined : drag.style(place)}
    >
      <span className="listed-who">
        {place === undefined ? null : (
          // Up and Down are the way for a keyboard and a screen reader, and
          // stay, so the handle is neither read out nor a stop of the
          // keyboard's: one that did nothing from it would lead nowhere.
          <span
            className="listed-handle"
            aria-hidden="true"
            title={say("admin.hover.competitionPlayers.drag")}
            {...drag.handle(place)}
          >
            ⠿
          </span>
        )}
        <span className="listed-name">{nameOf(player)}</span>
        <span className="listed-about">{aboutPlayer(player)}</span>
        {player.flag === undefined ? null : (
          <img
            className="listed-flag"
            src={player.flag.image}
            alt={player.flag.name}
            data-flag={player.flag.code}
          />
        )}
      </span>
      <span className="listed-options">{options}</span>
    </li>
  );

  return (
    <section className="stack competition-players-tab" aria-busy={!settled}>
      {canSetPlayers ? null : (
        <p className="listed-all">{say("admin.losers.readOnly")}</p>
      )}
      {listed === undefined || fixed ? null : offered.length > 0 ||
        kind === "knockout" ? (
        // Above the list rather than beneath it, where a long one would push
        // it off a phone's screen.
        <p className="listed-adding">
          <select
            ref={choice}
            className="listed-choice"
            aria-label={say("admin.competitionPlayers.choose")}
            // Tied to what is said beneath it, so that a screen reader reads
            // why with the drop-down rather than leaving it to be found.
            {...(refused.length > 0
              ? {
                  "aria-describedby": "competition-players-refused",
                  "aria-invalid": true,
                }
              : {})}
            value={chosen}
            onChange={(event) => {
              setChosen(event.target.value);
              setRefused([]);
            }}
          >
            <option value="">{say("admin.competitionPlayers.nobody")}</option>
            {/* First, since a knockout's draw is filled with them, and as
                often as it is wanted. */}
            {kind === "knockout" ? (
              <option value={BYE}>{say("admin.competitionPlayers.bye")}</option>
            ) : null}
            {offered.map((player) => (
              <option key={player.id} value={player.id}>
                {player.name}
              </option>
            ))}
          </select>
          <button
            type="button"
            className="button"
            title={say("admin.hover.competitionPlayers.add")}
            onClick={() => {
              if (chosen !== "") void add();
            }}
          >
            {say("admin.competitionPlayers.add")}
          </button>
          {/* A second player to choose from is what makes it several. */}
          {offered.length > 1 ? (
            <button
              type="button"
              className="button"
              data-action="addSeveral"
              title={say("admin.hover.competitionPlayers.addSeveral")}
              onClick={() => {
                setAddingSeveral(true);
              }}
            >
              {say("admin.competitionPlayers.addSeveral")}
            </button>
          ) : null}
        </p>
      ) : (
        <p className="listed-all">{say("admin.competitionPlayers.all")}</p>
      )}
      {/* Beneath the drop-down it is about, and gone once another is chosen. */}
      {refused.length > 0 && listed !== undefined && !fixed ? (
        <p
          className="field-message"
          id="competition-players-refused"
          data-refused={refused.map(({ code }) => code).join(" ")}
        >
          {refused.map(({ code, words }) => (
            <span key={code}>{words}</span>
          ))}
        </p>
      ) : null}
      {listed === undefined ? null : listed.length === 0 ? (
        <p className="listed-none">{say("admin.competitionPlayers.none")}</p>
      ) : (
        <>
          {playing.length > 0 ? (
            <ul className="listed" data-listed="playing" ref={playingList}>
              {playing.map((player, place) =>
                row(
                  player,
                  [
                    // First, so that it is in the same place on every row,
                    // whether or not the player can still be removed.
                    ...(anyCarryForward
                      ? [buttonOrRoom(!player.bye, player, "carryForward")]
                      : []),
                    ...(anyRemove
                      ? [buttonOrRoom(removable(player), player, "remove")]
                      : []),
                    // A bye plays nothing to withdraw from.
                    ...(anyWithdraw
                      ? [buttonOrRoom(!player.bye, player, "withdraw")]
                      : []),
                    // Last, where they are in the same place on every row.
                    // Nowhere to go is nothing to press.
                    ...(anyMove
                      ? [
                          buttonOrRoom(place > 0, player, "up"),
                          buttonOrRoom(
                            place < playing.length - 1,
                            player,
                            "down",
                          ),
                        ]
                      : []),
                  ],
                  // Dragged where Up and Down are offered, and on every row,
                  // the first and last too, so it is in the same place on each.
                  anyMove ? place : undefined,
                ),
              )}
            </ul>
          ) : null}
          {withdrawn.length > 0 ? (
            <>
              <h2 className="listed-archived-heading">
                {say("admin.competitionPlayers.withdrawn")}
              </h2>
              <ul className="listed" data-listed="withdrawn">
                {withdrawn.map((player) =>
                  row(
                    player,
                    canSetPlayers ? [button(player, "unwithdraw")] : [],
                  ),
                )}
              </ul>
            </>
          ) : null}
        </>
      )}
      {addingSeveral ? (
        <AddPlayersDialog
          tournament={tournament}
          competition={competition}
          offered={offered}
          changed={() => {
            setAsking((count) => count + 1);
          }}
          close={() => {
            setAddingSeveral(false);
          }}
        />
      ) : null}
      {carrying === undefined ? null : (
        <CarryForwardDialog
          tournament={tournament}
          competition={competition}
          advantage={advantage}
          player={carrying}
          kept={() => {
            setAsking((count) => count + 1);
          }}
          close={() => {
            setCarrying(undefined);
          }}
        />
      )}
      {confirming === undefined ? null : (
        <ModalDialog
          help={standardHelp(
            "entering-players-in-a-competition",
            confirming.action === "remove"
              ? "removing-a-player"
              : "withdrawing-a-player",
          )}
          title={say(`admin.competitionPlayers.${confirming.action}Title`)}
          action={say(`admin.competitionPlayers.${confirming.action}`)}
          hover={say(`admin.hover.competitionPlayers.${confirming.action}`)}
          act={() => {
            const { player, action } = confirming;
            setConfirming(undefined);
            void act(player, action);
          }}
          cancel={() => {
            setConfirming(undefined);
          }}
        >
          <p>
            {say(`admin.competitionPlayers.${confirming.action}Question`, {
              name: nameOf(confirming.player),
            })}
          </p>
        </ModalDialog>
      )}
    </section>
  );
};
