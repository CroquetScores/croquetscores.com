import { useEffect, useRef, useState } from "react";

import {
  Field,
  type Refusal,
} from "../../../../../../../../shared/forms/Field.js";
import { ModalDialog } from "../../../../../../../../shared/dialogs/ModalDialog.js";
import { teamsHelp } from "../../../../../../../../shared/help/helpAddress.js";
import { knows, say } from "../../../../../../../../shared/words.js";
import {
  Mark,
  useFollowingWhileChanged,
  useMatching,
  useTie,
  useWorldRankingOffers,
} from "../../../../../WorldRankingPlayers.js";
import { idInAddress } from "../../../../../../../../shared/api.js";
import { DialogProblems } from "../../../../../../../../shared/dialogs/DialogProblems.js";
import { DialogStatus } from "../../../../../../../../shared/dialogs/DialogStatus.js";

// The team player dialog (team_player.feature), over a team's page: the player
// dialog of a Standard tournament without its Representing and its Flag, since
// a player in a team represents their team and the team flies the flag. It
// asks for a name the same way, so that a manager who has used one has used
// the other: Add keeps it open and empties it for the next, Save closes it. A
// name as a bye is refused beneath the name as any other broken rule is, since
// a test has no byes to point the reader to. It asks for the world ranking
// name as the player dialog does, in a tournament of a sport with world
// rankings alone: following the name while a player is added, following it
// while one is changed by the same rule and the same code as that, and sent as
// the name when left empty; and it offers the world ranking players, ties the
// one chosen and marks the world ranking name as that does
// (WorldRankingPlayers.tsx). Opened by a world ranking officer who does not
// manage the tournament, only the world ranking name can be changed, and Save
// changes that alone.

/** A player as they are, when one is being changed. */
export interface TeamPlayerAsTheyAre {
  readonly id: string;
  readonly name: string;
  readonly worldRankingName: string | undefined;
  /** The world ranking player their world ranking name is tied to, if any. */
  readonly worldRankingPlayerId?: string | undefined;
}

interface Props {
  /** The tournament's id. */
  readonly tournament: string;
  /** The team's id, which the player is added to and no other. */
  readonly team: string;
  /** Nothing when adding, and the player when changing one. */
  readonly player?: TeamPlayerAsTheyAre | undefined;
  /**
   * The tournament's sport, by its code, where it has world rankings, for
   * which it asks. Nothing where it has none.
   */
  readonly worldRankingSport: string | undefined;
  /** Whether only the world ranking name may be changed, as a world ranking officer's. */
  readonly onlyWorldRankingName?: boolean | undefined;
  /** Once a player is kept, so that the list says so. */
  readonly kept: () => void;
  readonly close: () => void;
}

// Whether a refusal is about the name, or the world ranking name. One about
// neither is said above them.
const aboutTheName = (code: string): boolean =>
  code.startsWith("PersonName.") ||
  code === "Team.PlayerNameTaken" ||
  code === "TeamPlayer.NamedBye";

const aboutTheWorldRankingName = (code: string): boolean =>
  code.startsWith("WorldRankingName.");

export const TeamPlayerDialog = ({
  tournament,
  team,
  player,
  worldRankingSport,
  onlyWorldRankingName = false,
  kept,
  close,
}: Props): React.JSX.Element => {
  const asksWorldRankingName = worldRankingSport !== undefined;
  const [name, setName] = useState(player?.name ?? "");
  const [worldRankingName, setWorldRankingName] = useState(
    player?.worldRankingName ?? "",
  );
  const [refused, setRefused] = useState<readonly Refusal[]>([]);
  // Who was last added, said until the next name is typed.
  const [added, setAdded] = useState<string | undefined>();
  const [sending, setSending] = useState(false);
  const nameField = useRef<HTMLInputElement>(null);
  const worldRankingNameField = useRef<HTMLInputElement>(null);
  const at = `/api/site/tournaments/${idInAddress(tournament)}/teams/${idInAddress(team)}/players`;
  // Nothing is offered for a name that cannot be changed, as a world ranking
  // officer's cannot, so nothing is asked for it.
  const offeredForName = useMatching(
    onlyWorldRankingName ? undefined : worldRankingSport,
    name,
  );
  const offeredForWorldRankingName = useMatching(
    worldRankingSport,
    worldRankingName,
  );
  // What will be kept as the world ranking name, which is what is marked.
  const markedFor = useMatching(
    worldRankingSport,
    worldRankingName.trim() === "" ? name : worldRankingName,
  );

  // What typing a name does, and choosing one of the world ranking players
  // offered for it, which is the same as typing their name.
  const typeName = (typed: string): void => {
    // Followed while a player is added, until it says something of its own.
    if (
      player === undefined &&
      (worldRankingName === "" || worldRankingName === name)
    ) {
      setWorldRankingName(typed);
    }
    setName(typed);
    // Who was added is no longer the news once the next is typed.
    setAdded(undefined);
  };
  const offeringForName = useWorldRankingOffers({
    matching: offeredForName,
    put: typeName,
  });
  // While a player is changed, by the player dialog's rule
  // (WorldRankingPlayers.tsx).
  const following = useFollowingWhileChanged({
    sport: worldRankingSport,
    opened: player,
    name,
    worldRankingName,
    setWorldRankingName,
  });
  const tie = useTie(player);
  const offeringForWorldRankingName = useWorldRankingOffers({
    matching: offeredForWorldRankingName,
    put: (typed, chosen) => {
      setWorldRankingName(typed);
      tie.chosen(chosen);
      following.typedIn();
    },
  });

  const refusal = (code: string): Refusal => ({
    code,
    words: say(knows(code) ? code : "admin.player.otherwise"),
  });

  const send = async (): Promise<void> => {
    if (sending) return;
    setSending(true);
    try {
      const worldRankingNameSent =
        worldRankingName.trim() === "" ? name : worldRankingName;
      const response = await fetch(
        player === undefined
          ? at.replace("/api/site/", "/api/v1/")
          : onlyWorldRankingName
            ? `${at}/${idInAddress(player.id)}/world-ranking-name`
            : `${at.replace("/api/site/", "/api/v1/")}/${idInAddress(player.id)}/correct`,
        {
          method:
            player === undefined || !onlyWorldRankingName ? "POST" : "PUT",
          headers: {
            accept: "application/json",
            "content-type": "application/json",
          },
          body: JSON.stringify(
            onlyWorldRankingName
              ? {
                  worldRankingName: worldRankingNameSent,
                  worldRankingPlayerId: tie.of(worldRankingName),
                }
              : {
                  name,
                  // Asked for only where the sport has world rankings;
                  // elsewhere a player keeps whatever they had, as none was
                  // asked of them.
                  worldRankingName: asksWorldRankingName
                    ? worldRankingNameSent
                    : (player?.worldRankingName ?? ""),
                  // Left out where it is not asked for, as the player dialog
                  // leaves it out.
                  worldRankingPlayerId: asksWorldRankingName
                    ? tie.of(worldRankingName)
                    : undefined,
                },
          ),
        },
      );
      if (response.ok) {
        setRefused([]);
        kept();
        if (player !== undefined) {
          close();
          return;
        }
        // Emptied for the next, with the reader back in the name.
        setAdded(name.trim());
        setName("");
        setWorldRankingName("");
        tie.chosen(undefined);
        nameField.current?.focus();
      } else {
        const answer = (await response.json()) as {
          code?: string;
          error?: string;
          broken?: { code: string }[];
        };
        setAdded(undefined);
        setRefused(
          answer.broken?.map(({ code }) => refusal(code)) ?? [
            refusal(answer.code ?? answer.error ?? "Unknown"),
          ],
        );
      }
    } catch {
      setRefused([refusal("Unknown")]);
    }
    setSending(false);
  };

  // The reader is taken to the name where it was refused, as every refused
  // form takes them.
  useEffect(() => {
    if (refused.some(({ code }) => aboutTheName(code))) {
      nameField.current?.focus();
    } else if (refused.some(({ code }) => aboutTheWorldRankingName(code))) {
      worldRankingNameField.current?.focus();
    }
  }, [refused]);

  const above = refused.filter(
    ({ code }) => !aboutTheName(code) && !aboutTheWorldRankingName(code),
  );

  return (
    <ModalDialog
      help={teamsHelp(
        "team-players",
        player === undefined ? "adding-a-player" : "correcting-a-player",
      )}
      title={say(
        player === undefined
          ? "admin.player.addTitle"
          : "admin.player.editTitle",
      )}
      action={say(
        player === undefined ? "admin.player.add" : "admin.player.save",
      )}
      hover={
        player === undefined
          ? say("admin.hover.dialog.player.add")
          : say("admin.hover.dialog.player.save")
      }
      act={() => void send()}
      cancel={close}
      busy={sending}
    >
      <DialogStatus>
        {added === undefined
          ? null
          : say("admin.player.added", { name: added })}
      </DialogStatus>
      <DialogProblems refused={above} />
      <Field
        name="name"
        label={say("admin.player.name")}
        refused={refused.filter(({ code }) => aboutTheName(code))}
      >
        {(tied) => (
          <>
            <input
              {...tied}
              ref={nameField}
              disabled={onlyWorldRankingName}
              type="text"
              placeholder=" "
              autoComplete="off"
              {...(asksWorldRankingName
                ? offeringForName.input
                : {
                    onChange: (event: React.ChangeEvent<HTMLInputElement>) => {
                      typeName(event.target.value);
                    },
                  })}
              value={name}
            />
            {asksWorldRankingName ? offeringForName.list : null}
          </>
        )}
      </Field>
      {asksWorldRankingName ? (
        <Field
          name="worldRankingName"
          label={say("admin.player.worldRankingName")}
          refused={refused.filter(({ code }) => aboutTheWorldRankingName(code))}
          mark={
            markedFor === undefined ? undefined : <Mark matching={markedFor} />
          }
        >
          {(tied) => (
            <>
              <input
                {...tied}
                ref={worldRankingNameField}
                type="text"
                placeholder=" "
                autoComplete="off"
                {...offeringForWorldRankingName.input}
                value={worldRankingName}
              />
              {offeringForWorldRankingName.list}
            </>
          )}
        </Field>
      ) : null}
    </ModalDialog>
  );
};
