// What the pages that list a website's tournaments share: the home page's two
// lists (home.ts) and a year's (year.ts). Each list is a table of the
// tournaments' dates, flags and names that can be sorted by its dates or its
// names; every list on a page is narrowed together by a country, a region of
// it and a sport, which a tournament's flag narrows to its own country; and
// the years there are tournaments in are the secondary navigation.
//
// None of it needs scripting. A column is sorted by a link and the lists
// narrowed by a form sent with GET, so that everything the reader chose is in
// the page's address: it can be linked to, it is there when the page is opened
// again, and going back undoes it.
import { createHash } from "node:crypto";
import type { FastifyReply, FastifyRequest } from "fastify";

import { TournamentOperationRefused } from "../../application/operations/tournaments/tournamentOperations.js";
import type {
  FilterChosen,
  TournamentOfWebsite,
} from "../../application/operations/tournaments/tournamentsOfWebsite.js";
import { Countries } from "../../domain/aggregates/tournaments/value-objects/Countries.js";
import type { Country } from "../../domain/aggregates/tournaments/value-objects/Country.js";
import { sportsOffered } from "../../domain/aggregates/tournaments/value-objects/sports.js";
import { ValidationError } from "../../domain/common/validation/ValidationError.js";
import type { Assets } from "../common/assets.js";
import { inCountryGroups } from "../common/countryOrder.js";
import { dated, datedWithYear, dayWritten } from "../common/dates.js";

// Dates that run from one month into another, as "29 Oct-03 Dec", are the only
// ones too long for the narrow column a phone gives them. They may be broken
// before the hyphen that joins the two ends, and nowhere else, so that each
// end stays whole and the second line begins with the hyphen that says it is
// the other end. The dates of one month, "19-21 Nov", have no space before
// their hyphen and are left whole, which is how the column comes to be as
// wide as they are and no wider (assets/site.css).
const datesBroken = (written: string): string => {
  const hyphen = written.indexOf("-");
  if (hyphen < 0 || !written.slice(0, hyphen).includes(" "))
    return `<span class="date-part">${escape(written)}</span>`;
  return `<span class="date-part">${escape(written.slice(0, hyphen))}</span><wbr><span class="date-part">${escape(written.slice(hyphen))}</span>`;
};

// The dates of a row, broken as `datesBroken` does where they may be, and with
// the year as a part of its own where the list says which year is this one, so
// that a phone can leave it out or put it beneath. The text is the same as
// `datedWithYear` makes in either case.
const datesOf = (
  listing: { readonly withYear?: boolean; readonly thisYear?: string },
  tournament: { readonly starts: string; readonly finishes: string },
  language: string,
): string => {
  const { starts, finishes } = tournament;
  if (listing.withYear !== true) {
    return datesBroken(dated(starts, finishes, language));
  }
  const { thisYear } = listing;
  if (thisYear === undefined) {
    return datesBroken(datedWithYear(starts, finishes, language));
  }
  const year = (said: string): string =>
    `<span class="date-year${said === thisYear ? " date-year-current" : ""}"> ${escape(said)}</span>`;
  const startYear = starts.slice(0, 4);
  const finishYear = finishes.slice(0, 4);
  if (startYear === finishYear) {
    return `${datesBroken(dated(starts, finishes, language))}${year(startYear)}`;
  }
  return `<span class="date-part">${escape(dayWritten(starts, language))}</span>${year(startYear)}<wbr><span class="date-part">-${escape(dayWritten(finishes, language))}</span>${year(finishYear)}`;
};
import { escape } from "../common/escape.js";
import type { Speaking } from "../common/language.js";
import { render, type Shell } from "../common/layout.js";
import {
  asksToRememberFilter,
  filterList,
  isRegionOf,
  rememberedFilterOf,
  rememberFilter,
} from "../common/rememberedFilter.js";
import {
  forget,
  keep,
  rememberedOf,
  settleWhatWasPressed,
  type Sortable,
} from "../common/rememberedSorting.js";
import { siteNameOf, websiteOf } from "../common/site.js";

// Sorting ------------------------------------------------------------------------

// The flags' column is not among them: a flag says what it is, so its column
// has no heading to press.
export type Column = "date" | "name";
export type Order = "up" | "down";

export interface Sorting {
  readonly column: Column;
  readonly order: Order;
}

const columns: readonly Column[] = ["date", "name"];

export const columnWords: Readonly<Record<Column, string>> = {
  date: "tournamentList.column.date",
  name: "tournamentList.column.name",
};

// Written into the address as the column and which way, as "name-up".
export const sortingWritten = ({ column, order }: Sorting): string =>
  `${column}-${order}`;

// Anything that is not a sorting this page would write is taken as no sorting
// at all rather than refused: sorting is a convenience, and an address that
// says something odd about it still says what the reader came for.
export const sortingRead = (
  written: string | undefined,
): Sorting | undefined => {
  const [column, order] = (written ?? "").split("-");
  return columns.includes(column as Column) &&
    (order === "up" || order === "down")
    ? { column: column as Column, order }
    : undefined;
};

// Pressing the column sorted by turns it round, and any other sorts by it from
// the smallest up.
export const pressed = (column: Column, now: Sorting | undefined): Sorting =>
  now?.column === column
    ? { column, order: now.order === "up" ? "down" : "up" }
    : { column, order: "up" };

// The rows of `listed` sorted by `sorting`, rows alike in it keeping the order
// they were listed in, which a stable sort leaves them in. What a row is
// sorted by is read through `keys`, so that the lists of competitions, which
// are sorted by their tournament's days, are sorted as these are.
export const sorted = <T>(
  listed: readonly T[],
  sorting: Sorting | undefined,
  speaking: Speaking,
  keys: (row: T) => { readonly starts: string; readonly name: string },
): readonly T[] => {
  if (sorting === undefined) return listed;
  const byName = new Intl.Collator(speaking.language.tag);
  const compare: Readonly<Record<Column, (one: T, other: T) => number>> = {
    // A day is written as the year, the month and the day, so its writing
    // sorts as the day does.
    date: (one, other) => {
      const [first, second] = [keys(one).starts, keys(other).starts];
      return first < second ? -1 : first > second ? 1 : 0;
    },
    name: (one, other) => byName.compare(keys(one).name, keys(other).name),
  };
  const by = compare[sorting.column];
  return [...listed].sort((one, other) =>
    sorting.order === "up" ? by(one, other) : by(other, one),
  );
};

// What the reader asked for -----------------------------------------------------

/**
 * What the reader asked of a page: what they narrowed its lists by, and how
 * each of its lists is sorted, by the name the list's sorting is kept under in
 * the page's address.
 */
export interface Asked {
  readonly path: string;
  /**
   * Whether the reader chooses the sport, or the page has one of its own, as
   * a sport's page in a year has, and offers none to choose.
   */
  readonly offersSport: boolean;
  readonly chose: FilterChosen;
  /**
   * What of that the address itself says. Links to other lists and pages are
   * made from this and not from what was chosen, so that a filter the device
   * remembers is not copied into every address it leads to, where it would
   * outlast the reader's changing it.
   */
  readonly inAddress: FilterChosen;
  readonly sorting: Readonly<Record<string, string | undefined>>;
  /**
   * How each list was last sorted on the reader's device, which sorts it where
   * the address says nothing it can use.
   */
  readonly remembered: Readonly<Record<string, string | undefined>>;
  /**
   * What else the page's address carries and every link on it keeps, such as
   * the days a page of tournaments is of. Nothing, for the pages that have
   * none.
   */
  readonly carried: Readonly<Record<string, string>>;
}

// Each as the address gives it: an empty one is a choice left at "any", which
// is how the form sends it, and one given twice is taken as it was first given.
const oneOf = (query: unknown, name: string): string | undefined => {
  const given = (query as Record<string, unknown> | undefined)?.[name];
  const first = Array.isArray(given) ? (given[0] as unknown) : given;
  return typeof first === "string" && first !== "" ? first : undefined;
};

// Whether the address says anything of what it is filtered by. An empty
// choice is "any", which is not recorded anywhere and so says nothing: a
// reader who chose "any" has had what was remembered of it forgotten, and an
// address that carries an empty choice is not one that asks for the
// remembered filter to be set aside.
const saysOfFilter = (query: unknown, offersSport: boolean): boolean =>
  ["country", "region", ...(offersSport ? ["sport"] : [])].some(
    (name) => oneOf(query, name) !== undefined,
  );

/**
 * What `request` asked of the page at `path`, whose lists keep their sorting
 * under `tables`. A region is kept only where it is one of the country chosen.
 * One left chosen when another country was chosen is still the old country's,
 * since the form offered the old country's regions until it was sent, so it is
 * dropped rather than refused.
 *
 * Where the address says nothing of the filter, it is the one the device
 * remembers (see `settledWhenPressed`).
 */
export const askedOf = (
  request: FastifyRequest,
  path: string,
  page: string,
  tables: readonly string[],
  {
    offersSport = true,
    carries = [],
  }: {
    readonly offersSport?: boolean;
    readonly carries?: readonly string[];
  } = {},
): Asked => {
  const chosenByAddress = saysOfFilter(request.query, offersSport);
  const { country, region, sport } = chosenByAddress
    ? {
        country: oneOf(request.query, "country"),
        region: oneOf(request.query, "region"),
        sport: oneOf(request.query, "sport"),
      }
    : rememberedFilterOf(request);
  const kept =
    region !== undefined &&
    country !== undefined &&
    isRegionOf(country, region);
  const chose = {
    country,
    region: kept ? region : undefined,
    sport: offersSport ? sport : undefined,
  };
  return {
    path,
    offersSport,
    chose,
    inAddress: chosenByAddress ? chose : {},
    sorting: Object.fromEntries(
      tables.map((table) => [table, oneOf(request.query, table)]),
    ),
    remembered: rememberedOf(request, page),
    carried: Object.fromEntries(
      carries.flatMap((name) => {
        const value = oneOf(request.query, name);
        return value === undefined ? [] : [[name, value]];
      }),
    ),
  };
};

/** Where the tournaments from one day to another are listed. */
export const daysPath = "/tournaments";

/**
 * Sends a reader who chose days on a page whose lists are of something else
 * to the page of the tournaments in them, with the filter they chose and
 * `sport`, which a sport's page has as its own. A form can only be sent to one
 * place, so the page it is sent to decides where the reader goes, and it works
 * with no scripting. Nothing is sent where no day was chosen, and the page goes
 * on to be drawn. A From alone is sent as both days. A To alone is sent as it
 * is, for the page it leads to to refuse as the filter refuses it, rather than
 * this page saying it in its own words.
 */
export const sendToDaysChosen = (
  request: FastifyRequest,
  reply: FastifyReply,
  sport?: string,
): FastifyReply | undefined => {
  const from = oneOf(request.query, "from");
  const to = oneOf(request.query, "to");
  if (from === undefined && to === undefined) return undefined;
  const chose: FilterChosen = {
    country: oneOf(request.query, "country"),
    region: oneOf(request.query, "region"),
    sport: sport ?? oneOf(request.query, "sport"),
  };
  const carried: Record<string, string> = {};
  if (from !== undefined) carried.from = from;
  // A From with no To is taken as that one day, since the day the reader chose
  // is the best guess at the last one. A To with no From is left for the page
  // to refuse: it says nothing of where to begin.
  const last = to ?? from;
  if (last !== undefined) carried.to = last;
  return reply.redirect(addressOf(daysPath, chose, {}, carried), 303);
};

/**
 * Remembers a sorting the reader pressed, or forgets one they put back, and
 * sends them on to the page without it. Nothing is sent where they did
 * neither, and the page goes on to be drawn. See rememberedSorting.ts.
 */
export const settledWhenPressed = (
  request: FastifyRequest,
  reply: FastifyReply,
  page: string,
  tables: readonly string[],
  { offersSport = true }: { readonly offersSport?: boolean } = {},
): FastifyReply | undefined => {
  if (asksToRememberFilter(request))
    rememberFilter(
      request,
      reply,
      {
        country: oneOf(request.query, "country"),
        region: oneOf(request.query, "region"),
        sport: oneOf(request.query, "sport"),
      },
      // A sport's page has none to choose, and its form says nothing of one,
      // so what was remembered of the sport is not forgotten by it.
      { keepsSport: !offersSport },
    );
  return settleWhatWasPressed(
    request,
    reply,
    page,
    tables.map((table): Sortable => ({
      name: table,
      parameters: [table],
      writtenIn: (asked) => {
        const written = oneOf(asked, table);
        const sorting = sortingRead(written);
        return sorting === undefined ? undefined : sortingWritten(sorting);
      },
    })),
  );
};

// The address of the page at `path` with `chose` and `sorting` said of it.
const addressOf = (
  path: string,
  chose: FilterChosen,
  sorting: Readonly<Record<string, string | undefined>>,
  carried: Readonly<Record<string, string>> = {},
): string => {
  const said = new URLSearchParams();
  const each: [string, string | undefined][] = [
    ["country", chose.country],
    ["region", chose.region],
    ["sport", chose.sport],
    ...Object.entries(carried),
    ...Object.entries(sorting),
  ];
  for (const [name, value] of each) {
    if (value !== undefined) said.set(name, value);
  }
  const query = said.toString();
  return query === "" ? path : `${path}?${query}`;
};

// The page's address with the sorting `changed` and the filter `chose` said
// of it, and everything else as asked.
const addressWith = (
  asked: Asked,
  changed: Readonly<Record<string, string>>,
  chose: FilterChosen = asked.inAddress,
): string =>
  addressOf(asked.path, chose, { ...asked.sorting, ...changed }, asked.carried);

/**
 * `path` with what the reader narrowed by, for a link that moves to another
 * page of the same lists: a year's tournaments, say, from the home page, or
 * another year's from this one. The filter is what the reader is looking at, so
 * it goes with them. The sorting does not, since the lists of one page are not
 * the lists of another and a name kept for one means nothing to the next. It is
 * given the filter and not what else a page asked, so that something a page
 * comes to carry is not taken to another by accident.
 */
export const keepingFilter = (chose: FilterChosen, path: string): string =>
  addressOf(path, chose, {});

// A table ---------------------------------------------------------------------------

export const ariaSort: Readonly<Record<Order, string>> = {
  up: "ascending",
  down: "descending",
};

// Drawn as words would be, rather than as a picture, so that it takes the
// colour of the heading it is in. Hidden from a screen reader, which is told
// by aria-sort instead.
export const arrows: Readonly<Record<Order, string>> = { up: "↑", down: "↓" };

/** One of a page's lists, and what it is headed and says. */
export interface Listing {
  /** The name its sorting is kept under in the page's address. */
  readonly table: string;
  /** Its heading, already in the reader's language. */
  readonly heading: string;
  /** What it says when there is nothing in it, already in the reader's language. */
  readonly none: string;
  readonly listed: readonly TournamentOfWebsite[];
  /**
   * What it is sorted by when the reader has said nothing, or nothing where it
   * is in an order no column shows.
   */
  readonly sortedAtFirst: Sorting | undefined;
  /** Whether each row's dates say their year, for a list over more than one. */
  readonly withYear?: boolean;
  /**
   * This year, by the server's clock, for a list whose dates say their year:
   * on a phone a year that is this one is left out and any other is put
   * beneath the dates (assets/site.css), so the year each says is marked as
   * this one or not. Without it every year is said beside the dates, as it
   * always was.
   */
  readonly thisYear?: string;
  /** Anything said beneath the table, already escaped. */
  readonly after?: string;
  /**
   * What its heading's id begins with, where the page holds more than one list
   * under the same name and an id may be on a page only once.
   */
  readonly idStart?: string;
  /**
   * Whether the list is in the order it was given and is not one to sort, as
   * the tournaments a reader visited are, latest first. It has no column
   * headings to press and no way back to a usual order.
   */
  readonly unsorted?: boolean;
  /**
   * The id of what already names it, where the page does and the list is not
   * to head itself with a second heading, as a month's table is not.
   */
  readonly namedBy?: string;
}

/** `listing`, as a table of its tournaments under its heading. */
export const table = (
  listing: Listing,
  asked: Asked,
  speaking: Speaking,
  assets: Assets,
): string => {
  const { say } = speaking;
  // What the address says, then what the device remembers, then the order the
  // list begins in.
  const unsorted = listing.unsorted === true;
  const remembered = unsorted
    ? undefined
    : sortingRead(asked.remembered[listing.table]);
  const sorting = unsorted
    ? undefined
    : (sortingRead(asked.sorting[listing.table]) ??
      remembered ??
      listing.sortedAtFirst);
  const heading = (column: Column): string => {
    // Said in words and not pressed, since the list is in the order it was
    // given. The headings are still drawn, as they are what the columns'
    // widths and colours are set on.
    if (unsorted) {
      return `                <th scope="col">${escape(say(columnWords[column]))}</th>`;
    }
    const marked = sorting?.column === column ? sorting.order : undefined;
    // "keep" is what tells the server the reader pressed it, and not that a
    // link to the page was followed (rememberedSorting.ts).
    const href = addressWith(asked, {
      [listing.table]: sortingWritten(pressed(column, sorting)),
      [keep]: listing.table,
    });
    return `                <th scope="col"${marked === undefined ? "" : ` aria-sort="${ariaSort[marked]}"`}><a href="${escape(href)}">${
      marked === undefined
        ? ""
        : `<span class="sort-arrow" aria-hidden="true">${arrows[marked]}</span>`
    }${escape(say(columnWords[column]))}</a></th>`;
  };
  // The sports' column after the dates and the flags' after that, with nothing
  // over either, and then the names.
  const headings = [
    heading("date"),
    `                <td class="tournament-sport"></td>`,
    `                <td class="tournament-flag"></td>`,
    heading("name"),
  ].join("\n");
  // A flag leads to the page narrowed to its country, keeping how each list is
  // sorted and the sport chosen. A region chosen is dropped, since the flag is
  // the whole country's. It is named by what pressing it does, and the
  // picture in it by nothing, so that a screen reader says it once.
  const flagOf = (tournament: TournamentOfWebsite): string => {
    const flag = Countries.thereAre.find(tournament.country)?.flag;
    if (flag === undefined) return "";
    const narrowed = addressWith(
      asked,
      { [keep]: filterList },
      { ...asked.chose, country: tournament.country, region: undefined },
    );
    const only = say("tournamentList.onlyIn", {
      country: say(`country.${tournament.country}`),
    });
    return `<a href="${escape(narrowed)}" aria-label="${escape(only)}"><img src="${escape(assets.url(`images/${flag.relativePath}`))}" alt="" /></a>`;
  };
  const rows = sorted(listing.listed, sorting, speaking, (row) => row)
    .map(
      (
        tournament,
      ) => `                <tr${tournament.national || tournament.international ? " data-bold" : ""}>
                  <td class="tournament-dates">${datesOf(listing, tournament, speaking.language.tag)}</td>
                  <td class="tournament-sport"><span class="sport-code sport-${escape(tournament.sport)}">${escape(tournament.sport.toUpperCase())}</span></td>
                  <td class="tournament-flag">${flagOf(tournament)}</td>
                  <td><a class="tournament-name" href="/${escape(tournament.address)}">${escape(tournament.name)}</a></td>
                </tr>`,
    )
    .join("\n");
  const id = `${listing.idStart ?? listing.table}-heading`;
  return `          <section class="tournament-list" data-list="${escape(listing.table)}" aria-labelledby="${escape(listing.namedBy ?? id)}">${
    listing.namedBy === undefined
      ? `
            <h2 id="${id}">${escape(listing.heading)}</h2>`
      : ""
  }
            <table>
              <thead>
                <tr>
${headings}
                </tr>
              </thead>${
                rows === ""
                  ? ""
                  : `
              <tbody>
${rows}
              </tbody>`
              }
            </table>${rowsScript}${
              remembered === undefined
                ? ""
                : `
            <p class="tournament-list-usual"><a href="${escape(addressWith(asked, { [forget]: listing.table }))}">${escape(say("tournamentList.usualOrder"))}</a></p>`
            }${
              listing.listed.length === 0
                ? `
            <p class="tournament-list-none">${escape(listing.none)}</p>`
                : ""
            }${listing.after ?? ""}
          </section>`;
};

// A press on a row beyond its link follows the name's link, in every browser.
// The name's link reaching over the whole row did that without scripting, but
// Safari does not make a row the box a link reaches over, and the link reached
// over the page: header and all (home.feature). So the link reaches over its own
// cell, and this does the rest. A press on a link is left to the link, and so
// is one that ends a selection of words, which is not a press to go anywhere.
const rowsScript = `
            <script>
              (function () {
                var list = document.currentScript.parentElement;
                list.classList.add("tournament-list-pressable");
                list.addEventListener("click", function (event) {
                  var row = event.target.closest("tbody tr");
                  if (row === null || event.target.closest("a") !== null) return;
                  if (String(window.getSelection()) !== "") return;
                  var link = row.querySelector(".tournament-name");
                  if (link !== null) link.click();
                });
              })();
            </script>`;

// The filter --------------------------------------------------------------------------

// Groups are told apart by a line, which a browser draws in its list.
const options = (
  groups: readonly (readonly {
    readonly value: string;
    readonly words: string;
  }[])[],
  any: string,
  chosen: string | undefined,
): string =>
  [
    `                <option value="">${escape(any)}</option>`,
    ...groups.flatMap((choices, at) => [
      ...(at === 0 ? [] : ["                <hr>"]),
      ...choices.map(
        ({ value, words }) =>
          `                <option value="${escape(value)}"${value === chosen ? " selected" : ""}>${escape(words)}</option>`,
      ),
    ]),
  ].join("\n");

// A country that is not divided into regions is its own one region, coded as
// the country is, and offers nothing to narrow it further by.
const isDivided = (country: Country): boolean =>
  country.regions.length > 1 || country.regions[0]?.code !== country.code;

// Labelled by a label of its own rather than one wrapped round it, which would
// name the list by what it has chosen as well as by what it is.
const field = (
  name: string,
  label: string,
  choices: string,
): string => `            <span class="tournament-filter-field">
              <label for="filter-${name}">${escape(label)}</label>
              <select id="filter-${name}" name="${name}">
${choices}
              </select>
            </span>`;

// A day to choose, in the control a browser draws for one, which sends it as
// the year, the month and the day that the page's address says it in.
const dayField = (
  name: string,
  label: string,
  day: string | undefined,
): string =>
  `            <span class="tournament-filter-field">
              <label for="filter-${name}">${escape(label)}</label>
              <input id="filter-${name}" name="${name}" type="date" value="${escape(day ?? "")}" />
            </span>`;

// A string written into a script. JSON.stringify leaves "</script>" and "<!--"
// as they are, and either would end the script early, so every "<" is written
// as its escape, which a script reads as the same character.
const inScript = (words: string): string =>
  JSON.stringify(words).replaceAll("<", "\\u003c");

// Makes the region list follow the country as it is chosen, so that a reader
// is not made to send the form to see the regions of the country. The form
// still works without it, sending the country and offering the regions on the
// page that comes back, so this is only a shortcut and nothing depends on it.
// The regions are fetched from the countries the public API lists, once and on
// the first choice, rather than written into every page, since they run to
// hundreds. Built with the DOM and never as markup, since a region is a name
// somebody typed.
const regionsFollowCountry = (label: string, anyRegion: string): string => `
          <script>
            (function () {
              var country = document.getElementById("filter-country");
              if (!country || !window.fetch) return;
              var known = null;
              var show = function (regions) {
                var old = document.getElementById("filter-region");
                if (old) old.parentNode.remove();
                if (!regions) return;
                var span = document.createElement("span");
                span.className = "tournament-filter-field";
                var words = document.createElement("label");
                words.htmlFor = "filter-region";
                words.textContent = ${inScript(label)};
                var select = document.createElement("select");
                select.id = "filter-region";
                select.name = "region";
                var any = document.createElement("option");
                any.value = "";
                any.textContent = ${inScript(anyRegion)};
                select.appendChild(any);
                regions.forEach(function (region) {
                  var option = document.createElement("option");
                  option.value = region.code;
                  option.textContent = region.name;
                  select.appendChild(option);
                });
                span.appendChild(words);
                span.appendChild(select);
                country.parentNode.parentNode.insertBefore(span, country.parentNode.nextSibling);
              };
              country.addEventListener("change", function () {
                var code = country.value;
                // The old regions are the old country's, so they go at once.
                show(null);
                // The notice is about the region chosen, which has just gone.
                var notice = document.querySelector(".tournament-filter-notice");
                if (notice) notice.remove();
                if (!code) return;
                var load = known
                  ? Promise.resolve(known)
                  : fetch("/api/v1/countries")
                      .then(function (response) { return response.json(); })
                      .then(function (said) { known = said.countries; return known; });
                load.then(function (countries) {
                  // Another country may have been chosen while this loaded.
                  if (country.value !== code) return;
                  var chosen = countries.filter(function (each) { return each.code === code; })[0];
                  if (chosen && (chosen.regions.length > 1 || (chosen.regions[0] && chosen.regions[0].code !== code))) {
                    show(chosen.regions);
                  }
                }).catch(function () {});
              });
            })();
          </script>`;

// Tells the browser that To may not be before From, so that it stops the form
// where the reader is and says so beside To, in its own words and the reader's
// language. Without it the form is sent and the page of the days refuses it
// (TournamentFilter.FirstDayAfterLastDay), so that much is only a shortcut.
// The earliest To is set as either day is changed, and not written into the
// page or set as it opens: days nobody has touched are the ones the page was
// opened with, which were let through already, and a From that an address said
// and that is not a day would be an earliest day that is not one.
const toFollowsFrom = `
          <script>
            (function () {
              var from = document.getElementById("filter-from");
              var to = document.getElementById("filter-to");
              if (!from || !to) return;
              from.form.addEventListener("input", function () {
                to.min = from.value;
              });
              // A From with no To is that one day. The pages whose lists are
              // of something else say so themselves as they send the reader on
              // (sendToDaysChosen); the page of the days is sent its own form
              // and cannot tell it from an address, which it refuses, so there
              // only this can.
              from.form.addEventListener("submit", function () {
                if (from.value && !to.value) to.value = from.value;
              });
            })();
          </script>`;

// Tournaments were given regions from November 2026, so a region chosen
// leaves out every earlier one. Below this many shown, the reader is more
// likely to be missing tournaments than to have found the few there are.
const FEW_TO_SHOW = 20;

// Tournaments were given regions from this year, in November, and the
// notice's words say so in every language (tournamentList.filter.noRegionsBefore
// in src/web/languages), so moving the date means changing them as well.
const REGIONS_BEGAN_IN_YEAR = 2026;

// The years whose pages say so when a region is chosen: the year regions began
// and the one after, as the page's owner asked, where a reader is likeliest to
// be looking for a tournament that was added before them. Their lists are not
// counted, since they are made of months and not rows, so the notice is shown
// on them whenever a region is chosen, and never on another year's, where it
// would only mislead.
export const shownOnYearPage = (year: number): number =>
  year === REGIONS_BEGAN_IN_YEAR || year === REGIONS_BEGAN_IN_YEAR + 1
    ? 0
    : Number.POSITIVE_INFINITY;

/**
 * The form that narrows every list on the page, sent back to the page. With
 * a region chosen and fewer than twenty tournaments shown across the page's
 * lists, it is followed by a note on why there are so few.
 */
export const filter = (
  request: FastifyRequest,
  asked: Asked,
  speaking: Speaking,
  shown: number,
): string => {
  const { say } = speaking;
  const countries = inCountryGroups(
    Countries.thereAre.all.map((country) => ({
      code: country.code,
      name: say(`country.${country.code}`),
    })),
    speaking.language.tag,
  ).map((group) =>
    group.map(({ code, name }) => ({ value: code, words: name })),
  );
  const country =
    asked.chose.country === undefined
      ? undefined
      : Countries.thereAre.find(asked.chose.country);
  const sports = sportsOffered[websiteOf(request).site].map((sport) => ({
    value: sport.code,
    words: say(`sport.${sport.code}`),
  }));
  // Kept as the reader left them, since what sorts a table is not what the form
  // is about.
  const sortings = Object.entries(asked.sorting)
    .filter(([, written]) => written !== undefined)
    .map(
      ([table, written]) =>
        `            <input type="hidden" name="${escape(table)}" value="${escape(written ?? "")}" />`,
    );
  return `          <form class="tournament-filter" method="get" action="${escape(asked.path)}">
${[
  ...sortings,
  `            <input type="hidden" name="${keep}" value="${filterList}" />`,
  field(
    "country",
    say("tournamentList.filter.country"),
    options(
      countries,
      say("tournamentList.filter.anyCountry"),
      asked.chose.country,
    ),
  ),
  ...(country === undefined || !isDivided(country)
    ? []
    : [
        field(
          "region",
          say("tournamentList.filter.region"),
          options(
            [
              country.regions.map((region) => ({
                value: region.code,
                words: region.name,
              })),
            ],
            say("tournamentList.filter.anyRegion"),
            asked.chose.region,
          ),
        ),
      ]),
  ...(asked.offersSport
    ? [
        field(
          "sport",
          say("tournamentList.filter.sport"),
          options(
            [sports],
            say("tournamentList.filter.anySport"),
            asked.chose.sport,
          ),
        ),
      ]
    : []),
].join("\n")}
            ${dayField("from", say("tournamentList.filter.from"), asked.carried.from).trimStart()}
            ${dayField("to", say("tournamentList.filter.to"), asked.carried.to).trimStart()}
            <button type="submit">${escape(say("tournamentList.filter.submit"))}</button>
          </form>${regionsFollowCountry(
            say("tournamentList.filter.region"),
            say("tournamentList.filter.anyRegion"),
          )}${toFollowsFrom}${
            asked.chose.region !== undefined && shown < FEW_TO_SHOW
              ? `
          <p class="notice tournament-filter-notice">${escape(say("tournamentList.filter.noRegionsBefore"))}</p>`
              : ""
          }`;
};

// The years ----------------------------------------------------------------------------

// What the years are fitted to the window by, with no scripting to measure
// anything: every tab is as wide as every other, since every year is four
// digits, and so is the drop-down list, so how many fit beside it is known
// from the width of the bar alone. The site's stylesheet shows the newest
// alone, and these rules show each further one once the bar is wide enough
// for it and the drop-down list, and all of them once it is wide enough for
// them without. Written here rather than in the stylesheet because the last
// rule depends on how many years there are. In rem, as the stylesheet sizes
// each tab, and with a tenth of one spare, since the bar's own inset is a
// pixel more than a whole number of them.
const TAB = 4.75;
const GAP = 0.5;
const EARLIER = 12;
const INSETS = 2 * 1.5 + 0.1;

const rem = (count: number): string =>
  `${String(Math.round(count * 100) / 100)}rem`;

/** The rules that fit `count` years to the window, for the page's styles. */
export const yearsFitted = (count: number): string => {
  const rules: string[] = [];
  for (let at = 2; at < count; at++) {
    rules.push(`      @container years (min-width: ${rem(at * (TAB + GAP) + EARLIER + INSETS)}) {
        .years-fitted .year-tab:nth-child(${String(at)}) { display: flex; }
        .years-fitted .years-earlier-list li:nth-child(${String(at)}) { display: none; }
      }`);
  }
  rules.push(`      @container years (min-width: ${rem(count * TAB + (count - 1) * GAP + INSETS)}) {
        .years-fitted .year-tab { display: flex; }
        .years-fitted .years-earlier { display: none; }
      }`);
  return rules.join("\n");
};

/**
 * The years as the secondary navigation, the newest first, with `chosen`
 * marked where it is among them. Every year is a tab, and in the drop-down
 * list as well, and the page's rules show each in one or the other, so the
 * year chosen is marked in both. With no scripting the drop-down list is a
 * disclosure of links rather than a list to choose from, which needs a script
 * to go anywhere. Each leads to the year's page, or to wherever `leadsTo`
 * says, as a sport's page leads to the sport's page in each year.
 */
export const yearsBar = (
  years: readonly number[],
  speaking: Speaking,
  chosen?: number,
  leadsTo: (year: number) => string = (year) => `/${String(year)}`,
): string => {
  const { say } = speaking;
  const links = years.map(
    (year) =>
      `<a href="${escape(leadsTo(year))}"${year === chosen ? ' aria-current="page"' : ""}>${String(year)}</a>`,
  );
  return `
    <nav class="site-sections years" aria-label="${escape(say("years.label"))}">
      <div class="page">
        <div class="years-row years-fitted">
          <ul>
${links.map((link) => `            <li class="year-tab">${link}</li>`).join("\n")}
            <li class="years-earlier">
              <details class="years-earlier-list">
                <summary>${escape(say("years.earlier"))}</summary>
                <ul>
${links.map((link) => `                  <li>${link}</li>`).join("\n")}
                </ul>
              </details>
            </li>
          </ul>
        </div>
      </div>
    </nav>`;
};

/** The years as the page's shell carries them, or nothing where there are none. */
export const yearsOf = (
  years: readonly number[],
  speaking: Speaking,
  chosen?: number,
  leadsTo?: (year: number) => string,
): Pick<Shell, "secondary" | "styles"> =>
  years.length === 0
    ? {}
    : {
        secondary: yearsBar(years, speaking, chosen, leadsTo),
        styles: yearsFitted(years.length),
      };

// Sending the page -------------------------------------------------------------------

/**
 * The code a filter that cannot be was refused with, or nothing where
 * `failure` is not that: a filter that cannot be is the reader's mistake, as a
 * request that breaks its rules is (errors.ts).
 */
export const refusedWith = (failure: unknown): string | undefined =>
  failure instanceof TournamentOperationRefused ||
  failure instanceof ValidationError
    ? (failure as { code: string }).code
    : undefined;

// A page is drawn from the reader's cookies and the languages their browser
// asks for, so it is sent with what every other page is sent with: a cache
// that kept one would hand the next reader a page saying they are somebody.
export const asAPage = (reply: FastifyReply): FastifyReply =>
  reply
    .header("cache-control", "private, no-cache")
    .header("vary", "Cookie, Accept-Language");

/**
 * The page saying the reader's filter was refused with `code`, in the reader's
 * language, with the code for whatever reads the page rather than looks at it.
 */
export const sendRefused = (
  reply: FastifyReply,
  request: FastifyRequest,
  assets: Assets,
  shell: Omit<Shell, "body">,
  code: string,
): FastifyReply => {
  const { say } = shell.speaking;
  request.log.info({ code }, "Request refused");
  return asAPage(reply.code(422))
    .type("text/html; charset=utf-8")
    .send(
      render(assets, {
        ...shell,
        body: `          <h1>${escape(say("errors.refused"))}</h1>
          <p class="page-refused" data-refused="${escape(code)}">${escape(say("errors.refusedDetail"))}</p>
          <p><a href="/">${escape(say("errors.backHome", { siteName: siteNameOf(request) }))}</a></p>`,
      }),
    );
};

// An If-None-Match may carry several tags, and a weak validator's W/ prefix
// says only how the tag was derived, not which entity it names.
const matches = (header: string | undefined, etag: string): boolean =>
  header !== undefined &&
  header
    .split(",")
    .map((candidate) => candidate.trim().replace(/^W\//, ""))
    .some((candidate) => candidate === "*" || candidate === etag);

/** `html`, tagged by what it is so that a page unchanged is not sent again. */
export const sendPage = (
  reply: FastifyReply,
  request: FastifyRequest,
  html: string,
): FastifyReply => {
  const etag = `"${createHash("sha256").update(html).digest("base64url").slice(0, 27)}"`;
  asAPage(reply).header("etag", etag);
  // Without this the ETag costs a hash on every request and saves nothing:
  // Fastify does no conditional-request handling of its own.
  if (matches(request.headers["if-none-match"], etag)) {
    return reply.code(304).send();
  }
  return reply.type("text/html; charset=utf-8").send(html);
};
