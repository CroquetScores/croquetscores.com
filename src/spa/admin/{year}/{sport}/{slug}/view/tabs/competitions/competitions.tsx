import { useLayoutEffect, useRef, useState } from "react";

import { useAdvantageOffered } from "../../../../../../shared/lists/useAdvantageOffered.js";
import { knows, say } from "../../../../../../shared/words.js";
import { DialogProblems } from "../../../../../../shared/dialogs/DialogProblems.js";
import {
  CompetitionDialog,
  type CompetitionAsItIs,
} from "../../modal-dialogs/competition/competition.js";
import {
  noOption,
  optionFace,
} from "../../../../../../shared/forms/optionFace.js";
import { idInAddress } from "../../../../../../shared/api.js";
import "../../../../../../shared/lists/listed.css";
import { sectionsChanged } from "../../../sectionsChanged.js";
import { useListed } from "../../../../../../shared/lists/useListed.js";
import { useDragToPlace } from "../../../../../../shared/lists/useDragToPlace.js";
import { Pencil } from "../../../../../../shared/icons/Pencil.js";

// The Competitions tab (competitions_tab.feature): the competitions in use in
// the tournament's order, each offering Edit, View, Archive, Up and Down, and
// after them the archived ones, offering Restore alone. Add Competition and
// Edit open the competition dialog. A competition in use, where Up and Down
// are offered, can also be dragged by a handle at the start of its row into
// another place among those in use, in one move. Whatever is done, and
// whenever the dialog keeps a competition, the list is asked for again, so
// that it says what the competitions are now rather than what was done.

interface Props {
  /** The tournament's id. */
  readonly tournament: string;
  /** Where the tournament is found, as "2026/ac/spring-open". */
  readonly address: string;
  /** Whether its sport has world rankings, which a competition may count towards. */
  readonly ranked: boolean;
  /** The most hoops a game of the sport is played to unless one says otherwise. */
  readonly usualMaximumHoops: number;
  /** Whether its sport is golf croquet, which Advantage is a rule of. */
  readonly golfCroquet: boolean;
  /**
   * The reader's part in the tournament. A scorer is shown the competitions in
   * use alone, as the API answers them, and can only view them: adding them,
   * putting them in order, archiving and restoring them are the managers' to
   * do.
   */
  readonly part: "manager" | "scorer";
}

/** A competition as the API lists it, with its shape. */
type Listed = CompetitionAsItIs & {
  readonly slug: string;
  readonly archived: boolean;
};

export const CompetitionsTab = ({
  tournament,
  address,
  part,
  ranked,
  usualMaximumHoops,
  golfCroquet,
}: Props): React.JSX.Element => {
  const advantageOffered = useAdvantageOffered();
  const [acting, setActing] = useState(false);
  // What was refused of the last thing pressed, said above the list until the
  // next is, since the list asked for again would otherwise look as though
  // nothing was pressed.
  const [refusedCode, setRefusedCode] = useState<string | undefined>();
  const [adding, setAdding] = useState(false);
  const [editing, setEditing] = useState<Listed | undefined>();
  const at = `/api/site/tournaments/${idInAddress(tournament)}/competitions`;

  const { listed, asking, answered, askAgain, redraw } = useListed<Listed>(
    at,
    "competitions",
  );
  const inUseList = useRef<HTMLUListElement>(null);

  // Whether something pressed is still being done, until the list says what was
  // done. A ref beside `acting`, since a second press can come before the first
  // has been drawn, and would find `acting` as it was.
  const underway = useRef(false);
  const settled = !acting && answered === asking;
  // As the tab is drawn settled and not after, so that it never looks ready
  // for a press it would pass over.
  useLayoutEffect(() => {
    if (settled) underway.current = false;
  }, [settled]);

  // `action` is the last segment of the address, with what it says after it.
  const act = async (competition: Listed, action: string): Promise<void> => {
    // Nor while the list is asked for again for any other reason, as when the
    // dialog has kept a competition.
    if (underway.current || !settled) return;
    underway.current = true;
    setActing(true);
    // Asked again whether or not it was done, since the list is to say what
    // the competitions are now.
    setRefusedCode(undefined);
    try {
      const response = await fetch(
        `/api/v1/tournaments/${idInAddress(tournament)}/competitions/${idInAddress(competition.id)}/${action}`,
        { method: "POST" },
      );
      if (!response.ok) {
        const answer = (await response.json().catch(() => ({}))) as {
          code?: string;
          error?: string;
        };
        setRefusedCode(answer.code ?? answer.error ?? "Unknown");
      }
    } catch {
      // A request that never arrived is said by the list asked for again.
    } finally {
      askAgain();
      sectionsChanged();
      setActing(false);
    }
  };

  const inUse = listed?.filter(({ archived }) => !archived) ?? [];
  const archived = listed?.filter((competition) => competition.archived) ?? [];

  // Put in the place of the one let go on, counted among those in use, as the
  // API counts it: the archived are listed after them whatever their order,
  // so are no place to be put in. The list is redrawn in the order let go in
  // at once, rather than jumping back while it is asked for again; what comes
  // back is what the tournament says, refused or not.
  const putInPlace = (from: number, to: number): void => {
    const moving = inUse[from];
    if (moving === undefined || to < 0 || to >= inUse.length) return;
    // Not redrawn in an order that is not going to be asked for, where
    // something was pressed while it was being dragged.
    if (underway.current || !settled) return;
    const others = inUse.filter((each) => each !== moving);
    redraw([...others.slice(0, to), moving, ...others.slice(to), ...archived]);
    void act(moving, `move?place=${String(to + 1)}`);
  };
  // Dragged where Up and Down are offered, and on every row of those in use,
  // the first and last too, so that the handle is in the same place on each.
  const anyMove = part === "manager" && inUse.length > 1;
  const drag = useDragToPlace(
    inUseList,
    inUse.map(({ id }) => id).join(" "),
    settled,
    putInPlace,
  );
  const pageOf = (competition: Listed): string =>
    `/admin/${address}/competitions/${competition.slug}`;

  // `place` is the row's among those in use, where it can be dragged.
  const row = (
    competition: Listed,
    options: React.JSX.Element[],
    place?: number,
  ): React.JSX.Element => (
    <li
      key={competition.id}
      className="listed-item"
      data-archived={competition.archived ? "" : undefined}
      data-dragging={
        place !== undefined && drag.dragging(place) ? "" : undefined
      }
      style={place === undefined ? undefined : drag.style(place)}
    >
      {place === undefined ? (
        <a className="listed-name" href={pageOf(competition)}>
          {competition.name}
        </a>
      ) : (
        <span className="listed-who">
          {/* Up and Down are the way for a keyboard and a screen reader, and
              stay, so the handle is neither read out nor a stop of the
              keyboard's: one that did nothing from it would lead nowhere. */}
          <span
            className="listed-handle"
            aria-hidden="true"
            title={say("admin.hover.competitions.drag")}
            {...drag.handle(place)}
          >
            ⠿
          </span>
          <a className="listed-name" href={pageOf(competition)}>
            {competition.name}
          </a>
        </span>
      )}
      <span className="listed-about">
        {say(`admin.competitions.${competition.kind}`)}
      </span>
      <span className="listed-options">{options}</span>
    </li>
  );

  const button = (
    competition: Listed,
    action: "up" | "down" | "archive" | "restore",
  ): React.JSX.Element => (
    <button
      key={action}
      type="button"
      className="button"
      onClick={() => void act(competition, action)}
      {...optionFace(
        action,
        say(`admin.competitions.${action}`),
        say(`admin.hover.competitions.${action}`),
      )}
    />
  );

  return (
    <section className="stack competitions-tab" aria-busy={!settled}>
      {/* Above the list rather than beneath it, where a long one would push
          it off a phone's screen. */}
      {part === "manager" ? (
        <p>
          <button
            type="button"
            className="button"
            title={say("admin.hover.competitions.add")}
            onClick={() => {
              setAdding(true);
            }}
          >
            {say("admin.competitions.add")}
          </button>
        </p>
      ) : null}
      <DialogProblems
        refused={
          refusedCode === undefined
            ? []
            : [
                {
                  code: refusedCode,
                  words: say(
                    knows(refusedCode)
                      ? refusedCode
                      : "admin.competition.otherwise",
                  ),
                },
              ]
        }
      />
      {listed === undefined ? null : listed.length === 0 ? (
        <p className="listed-none">{say("admin.competitions.none")}</p>
      ) : (
        <>
          <ul className="listed" data-listed="in-use" ref={inUseList}>
            {inUse.map((competition, place) =>
              row(
                competition,
                [
                  // Before View, so that what is done to a competition is
                  // offered ahead of going to it.
                  ...(part === "manager"
                    ? [
                        <button
                          key="edit"
                          type="button"
                          className="button"
                          title={say("admin.hover.competitions.edit")}
                          aria-label={say("admin.competitions.edit")}
                          onClick={() => {
                            setEditing(competition);
                          }}
                        >
                          <Pencil />
                        </button>,
                      ]
                    : []),
                  <a
                    key="view"
                    className="button"
                    href={pageOf(competition)}
                    title={say("admin.hover.competitions.view")}
                  >
                    {say("admin.competitions.view")}
                  </a>,
                  ...(part === "manager"
                    ? [
                        button(competition, "archive"),
                        // Last, where they are in the same place on every row.
                        // Nowhere to go is nothing to press, but its room is
                        // kept, so the rest lines up (optionFace.tsx); a lone
                        // competition has nothing to line up with.
                        ...(inUse.length < 2
                          ? []
                          : [
                              place > 0
                                ? button(competition, "up")
                                : noOption("up", say("admin.competitions.up")),
                              place < inUse.length - 1
                                ? button(competition, "down")
                                : noOption(
                                    "down",
                                    say("admin.competitions.down"),
                                  ),
                            ]),
                      ]
                    : []),
                ],
                anyMove ? place : undefined,
              ),
            )}
          </ul>
          {archived.length > 0 ? (
            <>
              <h2 className="listed-archived-heading">
                {say("admin.competitions.archived")}
              </h2>
              <ul className="listed" data-listed="archived">
                {archived.map((competition) =>
                  row(competition, [button(competition, "restore")]),
                )}
              </ul>
            </>
          ) : null}
        </>
      )}
      {adding || editing !== undefined ? (
        <CompetitionDialog
          tournament={tournament}
          ranked={ranked}
          usualMaximumHoops={usualMaximumHoops}
          advantageOffered={golfCroquet && advantageOffered}
          competition={editing}
          kept={() => {
            askAgain();
            sectionsChanged();
          }}
          close={() => {
            setAdding(false);
            setEditing(undefined);
          }}
        />
      ) : null}
    </section>
  );
};
