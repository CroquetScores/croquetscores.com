import { useEffect, useId, useState } from "react";

import { say } from "../../../words.js";
import "../../../nameSuggestions.css";
import "./worldRankingPlayers.css";

// What the player dialogs show of the world ranking players as a name is
// typed (player.feature, team_player.feature): the players the typing may be
// the start of, offered beneath the field each with their country, and beside
// the world ranking name a tick where the world rankings know it and a question
// mark where they do not. Written once for both dialogs, so that the two cannot
// come to differ.

/** A world ranking player offered, as the API answers them. */
export interface Offer {
  /** The site's own, which tells apart two players of one name and country. */
  readonly id: string;
  readonly name: string;
  /** Their country, named in the reader's language, where the site knows it. */
  readonly country: string | null;
}

/** What a name typed may be, as the API answers it. */
export interface Matching {
  readonly players: readonly Offer[];
  readonly known: boolean;
}

// What each name is being asked, while it is asked, so that the world
// ranking name following the name asks nothing the name is already asking.
// Let go of once it is answered, so that a name asked again later is asked of
// the players kept then, after an import, rather than of those kept when the
// page was opened.
const asking = new Map<string, Promise<Matching>>();

const ask = (sport: string, typed: string): Promise<Matching> => {
  const key = `${sport}\n${typed}`;
  const underway = asking.get(key);
  if (underway !== undefined) return underway;
  const answer = fetch(
    `/api/site/world-rankings/${sport}/players?typed=${encodeURIComponent(typed)}`,
    { headers: { accept: "application/json" } },
  ).then(async (response) => {
    if (!response.ok) throw new Error(`Answered ${response.status}.`);
    return (await response.json()) as Matching;
  });
  asking.set(key, answer);
  answer.then(
    () => asking.delete(key),
    () => asking.delete(key),
  );
  return answer;
};

// How long typing must pause before what was typed is asked, so that a name
// typed at speed is asked once or twice rather than once a letter.
const PAUSE_MILLISECONDS = 150;

/**
 * What `typed` may be among the world ranking players of `sport`: the answer
 * for what was typed last, kept while what is typed now is asked, so that the
 * offers and the mark do not blink out with every letter. Nothing until the
 * first answer, nothing where nothing is typed, and nothing where the sport
 * has no world rankings.
 */
export const useMatching = (
  sport: string | undefined,
  typed: string,
): Matching | undefined => {
  const [answer, setAnswer] = useState<
    { readonly sport: string; readonly matching: Matching } | undefined
  >();
  useEffect(() => {
    if (sport === undefined || typed.trim() === "") return;
    let current = true;
    const paused = setTimeout(() => {
      ask(sport, typed).then(
        (matching) => {
          if (current) setAnswer({ sport, matching });
        },
        // Nothing is offered, and nothing marked, where nothing could be
        // asked: both are only advice, and the field takes whatever is typed.
        () => undefined,
      );
    }, PAUSE_MILLISECONDS);
    return () => {
      current = false;
      clearTimeout(paused);
    };
  }, [sport, typed]);
  if (
    sport === undefined ||
    typed.trim() === "" ||
    answer === undefined ||
    answer.sport !== sport
  ) {
    return undefined;
  }
  return answer.matching;
};

/** The names offered beneath the field whose `list` is `id`. */
export const Offers = ({
  id,
  names,
}: {
  readonly id: string;
  readonly names: readonly string[] | undefined;
}): React.JSX.Element => (
  <datalist id={id}>
    {(names ?? []).map((name) => (
      <option key={name} value={name} />
    ))}
  </datalist>
);

/**
 * The attributes and handlers to spread on a field that offers the world
 * ranking players, and the list to draw beside it, inside the same box.
 * `put` is told the name of the player chosen, and is what typing it would
 * have done, so that a name chosen is followed as a name typed is.
 */
export const useWorldRankingOffers = ({
  matching,
  put,
}: {
  readonly matching: Matching | undefined;
  readonly put: (name: string) => void;
}): {
  readonly input: React.InputHTMLAttributes<HTMLInputElement>;
  readonly list: React.ReactNode;
} => {
  // Whether the offers are shown and which the keys are on. They are shown as
  // the reader types in the field, and not when it is opened or when another
  // field fills it, and put away by choosing one, leaving the field or Escape.
  const [offering, setOffering] = useState(false);
  const [active, setActive] = useState(-1);
  const listId = useId();
  const offers = offering ? (matching?.players ?? []) : [];
  // The answer shown is kept while the next is asked, so the list can change
  // under the keys: a place past its end is no place at all.
  const current = active < offers.length ? active : -1;

  // The player the keys are on stays in view, as a list that scrolls is for.
  useEffect(() => {
    if (current >= 0) {
      document
        .getElementById(`${listId}-${String(current)}`)
        ?.scrollIntoView({ block: "nearest" });
    }
  }, [current, listId]);

  const away = (): void => {
    setOffering(false);
    setActive(-1);
  };
  const choose = (offer: Offer): void => {
    put(offer.name);
    away();
  };

  return {
    input: {
      role: "combobox",
      "aria-expanded": offers.length > 0,
      "aria-controls": offers.length > 0 ? listId : undefined,
      "aria-autocomplete": "list",
      "aria-activedescendant":
        current >= 0 ? `${listId}-${String(current)}` : undefined,
      onChange: (event) => {
        put(event.target.value);
        setOffering(true);
        setActive(-1);
      },
      onBlur: away,
      onKeyDown: (event) => {
        // Not the Enter that ends a composition in an input method, which
        // confirms what was composed and is not a choice.
        if (offers.length === 0 || event.nativeEvent.isComposing) return;
        const chosen = offers[current];
        if (event.key === "ArrowDown") {
          event.preventDefault();
          setActive(Math.min(current + 1, offers.length - 1));
        } else if (event.key === "ArrowUp") {
          event.preventDefault();
          setActive(Math.max(current - 1, -1));
        } else if (event.key === "Enter" && chosen !== undefined) {
          // Choosing is not sending the dialog: only where the keys are on a
          // player to choose.
          event.preventDefault();
          choose(chosen);
        } else if (event.key === "Escape") {
          // Put the list away and no more: Escape is also what closes the
          // dialog the field is in.
          event.preventDefault();
          event.stopPropagation();
          away();
        }
      },
    },
    // Drawn by the page rather than as a list the browser draws, since a
    // browser's list shows a country beside a name in some browsers and not in
    // others, and two players of one name are told apart by nothing else. The
    // mouse press does not take the focus from the field, which would put the
    // list away before the click that chooses reached it.
    list:
      offers.length > 0 ? (
        <ul id={listId} role="listbox" className="name-suggestions">
          {offers.map((offer, place) => (
            <li
              key={offer.id}
              id={`${listId}-${String(place)}`}
              role="option"
              aria-selected={place === current}
              // Read as the name and the country, with the pause between them
              // that the two spans drawn side by side do not give.
              aria-label={
                offer.country === null
                  ? offer.name
                  : `${offer.name}, ${offer.country}`
              }
              data-name={offer.name}
              data-country={offer.country ?? undefined}
              onMouseDown={(event) => {
                event.preventDefault();
              }}
              onClick={() => {
                choose(offer);
              }}
            >
              <span>{offer.name}</span>
              {offer.country === null ? null : (
                <span className="world-ranking-country">{offer.country}</span>
              )}
            </li>
          ))}
        </ul>
      ) : null,
  };
};

/**
 * A tick where the world rankings know the name, and a question mark that
 * says why where they do not, or nothing before anything is typed. Said in
 * words to whoever cannot see it, and on hovering over it to whoever can.
 */
export const Mark = ({
  matching,
}: {
  readonly matching: Matching | undefined;
}): React.JSX.Element | null => {
  if (matching === undefined) return null;
  const words = say(
    matching.known
      ? "admin.player.worldRankingKnown"
      : "admin.player.worldRankingQuestioned",
  );
  return (
    <span
      className="world-ranking-mark"
      data-mark={matching.known ? "ticked" : "questioned"}
      role="img"
      aria-label={words}
      title={words}
    >
      {matching.known ? "✓" : "?"}
    </span>
  );
};
