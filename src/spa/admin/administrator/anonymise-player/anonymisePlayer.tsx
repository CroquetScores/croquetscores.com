import { useEffect, useRef, useState } from "react";

import { Field } from "../../shared/forms/Field.js";
import { ModalDialog } from "../../shared/dialogs/ModalDialog.js";
import { refusalOf } from "../../shared/api.js";
import { useOneAtATime } from "../../shared/useOneAtATime.js";
import { knows, say } from "../../shared/words.js";
import "./anonymisePlayer.css";

// The page where an administrator anonymises the players a person asked to
// have their name taken off (anonymise_player.feature). The site does not
// decide who is the same person, so every tournament's player a search finds
// is listed on its own, and the administrator ticks the ones who are them.
// After them come the commentaries and notes that say what was searched for,
// wherever they were written, ticked to have it taken out of them. Beneath
// them all is every anonymising done before, newest first, so that the site
// can say who asked, when, and how it was checked.

interface Found {
  readonly tournamentId: string;
  readonly teamId: string | null;
  readonly playerId: string;
  readonly name: string;
  readonly tournament: string;
  readonly website: string;
  readonly starts: string;
  readonly team: string | null;
  readonly archived: boolean;
  /** The side of a pair the search found, which alone is anonymised. */
  readonly side: "first" | "second" | null;
  readonly pair: boolean;
  /** The name of that side, which is what comes off. */
  readonly comesOff: string | null;
}

/** A commentary or a manager's note that says what was searched for. */
interface Written {
  readonly kind: "commentary" | "note";
  readonly id: string;
  readonly tournamentId: string;
  readonly title: string;
  readonly tournament: string;
  readonly website: string;
  readonly starts: string;
}

interface Search {
  readonly players: readonly Found[];
  readonly more: boolean;
  readonly writing: readonly Written[];
  readonly moreWriting: boolean;
}

/** An anonymising done before (anonymisings_done.feature). */
interface Before {
  readonly id: string;
  readonly doneAt: string;
  /** Nothing where the administrator's account has since been forgotten. */
  readonly doneBy: string | null;
  readonly players: number;
  readonly writing: number;
  /** A copy of the email that asked, which names the person who asked. */
  readonly comment: string;
}

// What was anonymised and what the name was taken out of, as the page says
// once it is done.
interface Done {
  readonly players: number;
  readonly writing: number;
}

export const AnonymisePlayer = (): React.JSX.Element => {
  const [typed, setTyped] = useState("");
  const [found, setFound] = useState<Search | undefined>();
  // What was searched for when what is listed was found, which is the name
  // taken out of the writing ticked: not what is typed now, which may have
  // been changed since.
  const [searched, setSearched] = useState("");
  // The players ticked, by their ids, which are each player's own in every
  // tournament there is.
  const [ticked, setTicked] = useState<ReadonlySet<string>>(new Set());
  // The commentaries and notes ticked, by their ids.
  const [tickedWriting, setTickedWriting] = useState<ReadonlySet<string>>(
    new Set(),
  );
  const [refused, setRefused] = useState<string | undefined>();
  const [searching, setSearching] = useState(false);
  const [asking, setAsking] = useState(false);
  const [acting, setActing] = useState(false);
  const { free, begin } = useOneAtATime(!acting);
  const [anonymised, setAnonymised] = useState<Done | undefined>();
  // The administrator's comment, a copy of the email that asked, which is
  // about the players ticked when it was written and no others: forgotten once
  // they are anonymised or the dialog is cancelled, but kept when the site
  // refuses, so that a long email is not pasted again.
  const [comment, setComment] = useState("");
  // The anonymisings done before, or nothing until they have been read, and
  // whatever refused reading them.
  const [before, setBefore] = useState<readonly Before[] | undefined>();
  const [beforeRefused, setBeforeRefused] = useState<string | undefined>();

  // Which reading of the list is the latest, so that an earlier one answered
  // late, such as the one made as the page opened answering after the one
  // made after Yes, does not put back a list without what was just done.
  const latestRead = useRef(0);

  const readBefore = async (): Promise<void> => {
    latestRead.current += 1;
    const reading = latestRead.current;
    const stillLatest = (): boolean => reading === latestRead.current;
    try {
      const response = await fetch("/api/site/anonymisings", {
        headers: { accept: "application/json" },
      });
      if (response.ok) {
        const read = (await response.json()) as {
          readonly anonymisings: readonly Before[];
        };
        if (!stillLatest()) return;
        setBefore(read.anonymisings);
        setBeforeRefused(undefined);
      } else {
        const refusal = await refusalOf(response);
        if (stillLatest()) setBeforeRefused(refusal);
      }
    } catch {
      if (stillLatest()) setBeforeRefused("Unknown");
    }
  };

  // Read once the page is open, before any search, since it is about what was
  // done and not about who is found.
  useEffect(() => {
    void readBefore();
  }, []);

  // What an earlier search listed is not what was searched for now, so a
  // search refused lists nobody, and nobody stays ticked to be anonymised.
  const forget = (): void => {
    setFound(undefined);
    setTicked(new Set());
    setTickedWriting(new Set());
  };

  // Nobody ticked after a search, so that nobody is anonymised who was not
  // chosen from what is listed now.
  const search = async (text: string): Promise<void> => {
    setSearching(true);
    setRefused(undefined);
    try {
      const response = await fetch(
        `/api/site/players-to-anonymise?${new URLSearchParams({ search: text }).toString()}`,
        { headers: { accept: "application/json" } },
      );
      if (response.ok) {
        setFound((await response.json()) as Search);
        setSearched(text);
        setTicked(new Set());
        setTickedWriting(new Set());
      } else {
        forget();
        setRefused(await refusalOf(response));
      }
    } catch {
      forget();
      setRefused("Unknown");
    } finally {
      setSearching(false);
    }
  };

  const anonymise = async (
    chosen: readonly Found[],
    writing: readonly Written[],
  ): Promise<void> => {
    if (!begin()) return;
    setActing(true);
    setRefused(undefined);
    try {
      const response = await fetch("/api/site/players/anonymise", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          players: chosen.map((player) => ({
            tournament: player.tournamentId,
            team: player.teamId,
            player: player.playerId,
            side: player.side,
          })),
          writing: writing.map((written) => ({
            kind: written.kind,
            id: written.id,
          })),
          name: searched,
          comment,
        }),
      });
      if (response.ok) {
        setAnonymised({ players: chosen.length, writing: writing.length });
        setComment("");
        // Searched again for what was, so that those anonymised and what the
        // name was taken out of are listed no more, and the anonymisings read
        // again, so that this one is listed first.
        await Promise.all([search(searched), readBefore()]);
      } else {
        setRefused(await refusalOf(response));
      }
    } catch {
      setRefused("Unknown");
    } finally {
      setAsking(false);
      setActing(false);
    }
  };

  const listed = found?.players ?? [];
  const chosen = listed.filter((player) => ticked.has(player.playerId));
  const written = found?.writing ?? [];
  const chosenWriting = written.filter((one) => tickedWriting.has(one.id));
  const everyTicked =
    listed.length + written.length > 0 &&
    chosen.length === listed.length &&
    chosenWriting.length === written.length;

  const tick = (player: Found, on: boolean): void => {
    setTicked((had) => {
      const now = new Set(had);
      if (on) now.add(player.playerId);
      else now.delete(player.playerId);
      return now;
    });
  };

  const tickWriting = (one: Written, on: boolean): void => {
    setTickedWriting((had) => {
      const now = new Set(had);
      if (on) now.add(one.id);
      else now.delete(one.id);
      return now;
    });
  };

  return (
    <div className="stack anonymise-player" aria-busy={searching || acting}>
      <h1>{say("admin.anonymisePlayer.title")}</h1>
      <p className="anonymise-warning" data-warning="">
        {say("admin.anonymisePlayer.warning")}
      </p>
      <form
        className="anonymise-search"
        onSubmit={(event) => {
          event.preventDefault();
          setAnonymised(undefined);
          void search(typed);
        }}
      >
        <label>
          {say("admin.anonymisePlayer.name")}
          <input
            type="search"
            name="search"
            value={typed}
            autoComplete="off"
            onChange={(event) => {
              setTyped(event.target.value);
            }}
          />
        </label>
        <button
          className="button button-submit"
          type="submit"
          title={say("admin.hover.anonymisePlayer.search")}
        >
          {say("admin.anonymisePlayer.search")}
        </button>
      </form>
      {anonymised === undefined || anonymised.players === 0 ? null : (
        <p role="status" data-anonymised={anonymised.players}>
          {say(
            anonymised.players === 1
              ? "admin.anonymisePlayer.doneOne"
              : "admin.anonymisePlayer.done",
            { count: String(anonymised.players) },
          )}
        </p>
      )}
      {anonymised === undefined || anonymised.writing === 0 ? null : (
        <p role="status" data-taken-out={anonymised.writing}>
          {say(
            anonymised.writing === 1
              ? "admin.anonymisePlayer.takenOutOne"
              : "admin.anonymisePlayer.takenOut",
            { count: String(anonymised.writing) },
          )}
        </p>
      )}
      {refused === undefined ? null : (
        <p className="refused" data-refused={refused}>
          {say(knows(refused) ? refused : "admin.anonymisePlayer.otherwise")}
        </p>
      )}
      {found === undefined ? null : (
        <>
          {listed.length === 0 ? (
            <p data-none="">{say("admin.anonymisePlayer.none")}</p>
          ) : null}
          {found.more ? (
            <p data-more="">{say("admin.anonymisePlayer.more")}</p>
          ) : null}
          {found.moreWriting ? (
            <p data-more-writing="">
              {say("admin.anonymisePlayer.moreWriting")}
            </p>
          ) : null}
          {listed.length + written.length === 0 ? null : (
            <label className="anonymise-choice anonymise-all">
              <input
                type="checkbox"
                name="select-all"
                checked={everyTicked}
                onChange={(event) => {
                  setTicked(
                    event.target.checked
                      ? new Set(listed.map((player) => player.playerId))
                      : new Set(),
                  );
                  setTickedWriting(
                    event.target.checked
                      ? new Set(written.map((one) => one.id))
                      : new Set(),
                  );
                }}
              />
              {say("admin.anonymisePlayer.selectAll")}
            </label>
          )}
          {listed.length === 0 ? null : (
            <ul className="anonymise-found">
              {listed.map((player) => (
                <li key={player.playerId}>
                  <label className="anonymise-choice" data-player={player.name}>
                    <input
                      type="checkbox"
                      checked={ticked.has(player.playerId)}
                      onChange={(event) => {
                        tick(player, event.target.checked);
                      }}
                    />
                    <span className="anonymise-about">
                      <span data-name="">{player.name}</span>
                      <span data-tournament="">{player.tournament}</span>
                      <time data-starts="" dateTime={player.starts}>
                        {player.starts}
                      </time>
                      <span data-website="">{player.website}</span>
                      {player.team === null ? null : (
                        <span data-team={player.team}>
                          {say("admin.anonymisePlayer.team", {
                            team: player.team,
                          })}
                        </span>
                      )}
                      {player.comesOff === null ? null : (
                        <span data-comes-off={player.comesOff}>
                          {say("admin.anonymisePlayer.comesOff", {
                            name: player.comesOff,
                          })}
                        </span>
                      )}
                      {player.pair && player.comesOff === null ? (
                        <span data-whole="">
                          {say("admin.anonymisePlayer.wholePair")}
                        </span>
                      ) : null}
                      {player.archived ? (
                        <span data-archived="">
                          {say("admin.anonymisePlayer.archived")}
                        </span>
                      ) : null}
                    </span>
                  </label>
                </li>
              ))}
            </ul>
          )}
          {written.length === 0 ? null : (
            <ul className="anonymise-writing">
              {written.map((one) => (
                <li key={one.id}>
                  <label className="anonymise-choice" data-writing={one.title}>
                    <input
                      type="checkbox"
                      checked={tickedWriting.has(one.id)}
                      onChange={(event) => {
                        tickWriting(one, event.target.checked);
                      }}
                    />
                    <span className="anonymise-about">
                      <span data-name="">{one.title}</span>
                      <span data-kind={one.kind}>
                        {say(
                          one.kind === "commentary"
                            ? "admin.anonymisePlayer.commentaryOf"
                            : "admin.anonymisePlayer.noteOf",
                        )}{" "}
                        <span data-tournament="">{one.tournament}</span>
                      </span>
                      <time data-starts="" dateTime={one.starts}>
                        {one.starts}
                      </time>
                      <span data-website="">{one.website}</span>
                    </span>
                  </label>
                </li>
              ))}
            </ul>
          )}
          {listed.length + written.length === 0 ? null : (
            <p>
              <button
                type="button"
                className="button anonymise-button"
                title={say("admin.hover.anonymisePlayer.anonymise")}
                disabled={chosen.length + chosenWriting.length === 0}
                onClick={() => {
                  // Not while the last are being anonymised, whose answer
                  // closes the dialog, whoever it was asking about.
                  if (free()) setAsking(true);
                }}
              >
                {say("admin.anonymisePlayer.anonymise")}
              </button>
            </p>
          )}
        </>
      )}
      {asking ? (
        <ModalDialog
          title={say("admin.anonymisePlayer.dialogTitle")}
          action={say("admin.anonymisePlayer.yes")}
          hover={say("admin.hover.anonymisePlayer.yes")}
          busy={acting}
          ready={comment.trim() !== ""}
          act={() => void anonymise(chosen, chosenWriting)}
          cancel={() => {
            setComment("");
            setAsking(false);
          }}
        >
          {chosen.length === 0 ? null : (
            <p data-count={chosen.length}>
              {say(
                chosen.length === 1
                  ? "admin.anonymisePlayer.confirmOne"
                  : "admin.anonymisePlayer.confirm",
                { count: String(chosen.length) },
              )}
            </p>
          )}
          {chosenWriting.length === 0 ? null : (
            <p
              data-taken-from={chosenWriting.length}
              data-taken-name={searched}
            >
              {say(
                chosenWriting.length === 1
                  ? "admin.anonymisePlayer.takeOutOne"
                  : "admin.anonymisePlayer.takeOut",
                {
                  count: String(chosenWriting.length),
                  name: searched,
                },
              )}
            </p>
          )}
          <Field
            name="comment"
            label={say("admin.anonymisePlayer.comment")}
            explanation={say("admin.anonymisePlayer.commentExplanation")}
            refused={undefined}
          >
            {(tied) => (
              <textarea
                {...tied}
                name="comment"
                placeholder=" "
                rows={8}
                value={comment}
                onChange={(event) => {
                  setComment(event.target.value);
                }}
              />
            )}
          </Field>
        </ModalDialog>
      ) : null}
      <section className="stack anonymised-before" data-before="">
        <h2>{say("admin.anonymisePlayer.before")}</h2>
        {beforeRefused === undefined ? null : (
          <p className="refused" data-before-refused={beforeRefused}>
            {say(
              knows(beforeRefused)
                ? beforeRefused
                : "admin.anonymisePlayer.otherwise",
            )}
          </p>
        )}
        {before?.length === 0 ? (
          <p data-none-before="">{say("admin.anonymisePlayer.noneBefore")}</p>
        ) : null}
        {before === undefined || before.length === 0 ? null : (
          <ul className="anonymised-list">
            {before.map((done) => (
              <li key={done.id} data-anonymising={done.id}>
                <p className="anonymise-about">
                  <time data-done-at="" dateTime={done.doneAt}>
                    {new Date(done.doneAt).toLocaleString(undefined, {
                      dateStyle: "long",
                      timeStyle: "short",
                    })}
                  </time>
                  <span data-done-by={done.doneBy ?? ""}>
                    {done.doneBy === null
                      ? say("admin.anonymisePlayer.doneByForgotten")
                      : say("admin.anonymisePlayer.doneBy", {
                          name: done.doneBy,
                        })}
                  </span>
                  <span data-players={done.players}>
                    {say(
                      done.players === 1
                        ? "admin.anonymisePlayer.playersOne"
                        : "admin.anonymisePlayer.players",
                      { count: String(done.players) },
                    )}
                  </span>
                  {done.writing === 0 ? null : (
                    <span data-writing-count={done.writing}>
                      {say(
                        done.writing === 1
                          ? "admin.anonymisePlayer.writingOne"
                          : "admin.anonymisePlayer.writing",
                        { count: String(done.writing) },
                      )}
                    </span>
                  )}
                </p>
                <pre className="anonymised-comment" data-comment="">
                  {done.comment}
                </pre>
              </li>
            ))}
          </ul>
        )}
      </section>
    </div>
  );
};
