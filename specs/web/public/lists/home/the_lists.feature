@browser @postgres
Feature: The home page lists recent results and upcoming tournaments

  The home page is where a reader starts, and what they are nearly always
  after is a tournament being played now or about to be. So it lists two
  things: the recent results, which are the tournaments a game has been added
  to in the last seven days, the most recently played first
  (`recent_results.feature`); and the upcoming tournaments, which are those
  started in the last two days and not yet finished, or starting within sixty
  days from today, the soonest started first (`upcoming_tournaments.feature`).
  Beneath the upcoming tournaments is the way to every tournament in the years
  they start in, for a reader after one further off or long finished.

  Above the filter is a list, which only a reader who has opened a tournament
  lately has: the tournaments their device visited, latest first
  (`visited_tournaments.feature`). It is not narrowed by the filter, nor
  sorted, since the order it is in is what it is for. A note beside it says
  the filter does not apply to it.

  Each list is a table of up to four columns: the tournament's dates, on a
  tablet or wider the code of its sport, the flag of the country it is played
  in, and its name. The dates are said as the admin
  says them (`tournaments.feature`), the month once where both days are in
  it. The flag is named for a reader who cannot see it by what pressing it
  does, "Only tournaments in New Zealand", with the country it is the flag of
  named in the reader's language. The flags' column has no heading, since a
  flag says what it is, and so it is not sorted by. Nor does the sport's, which
  is the sport's code in capitals on a colour of its own, and which a phone
  leaves out because the room there is wanted for the names. A tablet is
  `40rem` wide, as it is for the navigation (`navigation.feature`). The same
  column is in a year's list (`year.feature`) and a sport's in a year
  (`year_sport.feature`).

  A row leads to the tournament's page, at its year, its sport and its
  name, wherever on the row it is pressed but its flag, since a row is read
  as one thing. The name is a link in its own right, so that a reader moving
  by keyboard or listening is offered one way into each tournament rather
  than two. The tournament's public page does not exist yet, so the row leads
  to an address that answers `404` until the feature that provides it lands.

  A flag is a link of its own, to the lists narrowed to its country, which is
  the quickest way for a reader to see what else is being played there. It
  narrows both lists, as choosing the country in the filter does, and keeps
  how each is sorted and the sport chosen. A region chosen is dropped, since
  the flag is the whole country's.

  A column heading sorts its table by that column. A column the table is not
  sorted by sorts from the smallest up — the earliest dates, A to Z — and
  pressing the column the table is sorted by turns it round. An arrow before the heading
  points up or down to say which way the table is sorted, and the column says
  so in words for a reader who is listening rather than looking. The
  upcoming tournaments begin sorted by date, soonest first, so their dates
  begin marked as sorted from the earliest. The recent results begin in the
  order they were played, which no column shows, so none of their columns
  begins marked. Rows alike in the column sorted by keep the order the list
  began in, so that the order does not change from one visit to the next.

  The two tables are sorted apart from one another, since a reader sorting
  one has said nothing about the other.

  Both lists can be narrowed to a country, to a region of it, and to a sport
  (`tournament_filter.feature`), together, since a reader looking for
  tournaments near them is looking for both kinds. Regions belong to a
  country, so a region is offered once a country has been chosen, and then
  only that country's, and not at all for a country that is not divided into
  regions. The sports offered are the website's.

  The public pages work with no scripting (`navigation.feature`), and so does
  this one. Sorting is by links and narrowing is by a form, so what was
  chosen is in the page's address: it can be linked to, it survives the page
  being opened again, and the browser's back button undoes it. A region left
  chosen when another country is chosen is dropped rather than refused, since
  the regions offered are still the old country's until the form has been
  sent. With scripting, the regions follow the country as it is chosen,
  without the form being sent. Anything else that cannot be a filter is the reader's mistake, and is
  refused as one (`errors.feature`).

  What a reader narrowed the lists by is remembered on their device, so that
  a reader who only ever follows the tournaments of their own country is not
  made to choose it on every visit. The year is not: it is a page of its own,
  chosen by the secondary navigation, and a reader looking at one year has
  said nothing about the next. A filter in the page's address is what the
  reader asked for just now, and is shown in place of the one remembered. The
  same filter is remembered for a year's page (`year.feature`) and a sport's
  (`year_sport.feature`), since it says where the reader plays and not which
  page they were on.

  The secondary navigation is the years there are tournaments in, newest
  first (`tournament_years.feature`), each leading to that year's page, which
  lists its tournaments (`year.feature`). They are fitted to the window as
  the admin's years are (`tournaments.feature`):
  as many of the newest as fit on one row are tabs, and the rest are in a
  drop-down list at the end of the row, named "Earlier years". With no
  scripting the drop-down list is a disclosure of links rather than a list
  to choose from. The home page is not a year, so no year is marked.

  The upcoming tournaments are beneath the recent results at every width,
  since each table now has up to four columns and the room across the page
  is wanted for them. The
  column headings are in the colours of the secondary navigation, every other
  row is on a colour of its own so that a row is followed across, and there
  are no lines between cells (`docs/LAYOUT.md`).

  Where a scenario says nothing else, a tournament is for the sport "ac" and
  is played in the region "can" of the country "nz".

  Background:
    Given a viewport 1200 pixels wide
    And a site served as "croquetscores.com"
    And the server's clock reads "2026-10-02T10:00:00Z"
    And "organiser@example.com" has an account, confirmed

  Rule: The home page is two lists, for anybody

    Scenario: The recent results are headed
      When the home page is opened
      Then the content has the heading "Recent Results"

    Scenario: The upcoming tournaments are headed
      When the home page is opened
      Then the content has the heading "Upcoming Tournaments"

    Scenario: The recent results are first
      When the home page is opened
      Then "Recent Results" comes before "Upcoming Tournaments"

    Scenario: A reader not signed in is shown the lists
      Given nobody is signed in
      And "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-10-10"
      When the home page is opened
      Then "Spring Open" is in the upcoming tournaments

  Rule: The recent results are the tournaments played in the last seven days

    Background:
      Given the server's clock reads "2026-09-19T10:00:00Z"
      And "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-09-20"
      And the tournament "Spring Open" finishes on "2026-10-04"
      And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And "organiser@example.com" has added the player "Alex Another" to "Spring Open"
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"

    Scenario: A tournament played yesterday is in the recent results
      Given the server's clock reads "2026-10-01T10:00:00Z"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And the server's clock reads "2026-10-02T10:00:00Z"
      When the home page is opened
      Then "Spring Open" is in the recent results

    Scenario: A tournament last played more than seven days ago is not in the recent results
      Given the server's clock reads "2026-09-24T10:00:00Z"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And the server's clock reads "2026-10-02T10:00:00Z"
      When the home page is opened
      Then "Spring Open" is not in the recent results

    Scenario: A tournament whose recent game is archived is not in the recent results
      Given the server's clock reads "2026-10-01T10:00:00Z"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And "organiser@example.com" has archived the score of "Sam Someone" beating "Alex Another" in "Block A" of "Spring Open"
      And the server's clock reads "2026-10-02T10:00:00Z"
      When the home page is opened
      Then "Spring Open" is not in the recent results

    Scenario: An archived tournament is not in the recent results
      Given the server's clock reads "2026-10-01T10:00:00Z"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And "organiser@example.com" has archived the tournament "Spring Open"
      And the server's clock reads "2026-10-02T10:00:00Z"
      When the home page is opened
      Then "Spring Open" is not in the recent results

    Scenario: The tournament played most recently is first
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" starts on "2026-09-28"
      And "organiser@example.com" has added the player "Sam Someone" to "Autumn Open"
      And "organiser@example.com" has added the player "Alex Another" to "Autumn Open"
      And "organiser@example.com" has added the block "Block A" to "Autumn Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Autumn Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Autumn Open"
      And the server's clock reads "2026-09-30T10:00:00Z"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Autumn Open"
      And the server's clock reads "2026-10-01T10:00:00Z"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And the server's clock reads "2026-10-02T10:00:00Z"
      When the home page is opened
      Then the first of the recent results is "Spring Open"
      And the second of the recent results is "Autumn Open"

    Scenario: A tournament on another website is not in the recent results
      Given a site served as "gateballscores.com"
      And the server's clock reads "2026-10-01T10:00:00Z"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And the server's clock reads "2026-10-02T10:00:00Z"
      When the home page is opened
      Then "Spring Open" is not in the recent results

  Rule: The upcoming tournaments are those that started in the last two days and have not finished, and those starting within sixty days from today

    Scenario: A tournament starting today is in the upcoming tournaments
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-10-02"
      When the home page is opened
      Then "Spring Open" is in the upcoming tournaments

    Scenario: A tournament starting sixty days from today is in the upcoming tournaments
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-12-01"
      When the home page is opened
      Then "Spring Open" is in the upcoming tournaments

    Scenario: A tournament starting sixty-one days from today is not in the upcoming tournaments
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-12-02"
      When the home page is opened
      Then "Spring Open" is not in the upcoming tournaments

    Scenario: A tournament that started yesterday and finishes later is in the upcoming tournaments
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-10-01"
      And the tournament "Spring Open" finishes on "2026-10-04"
      When the home page is opened
      Then "Spring Open" is in the upcoming tournaments

    Scenario: A tournament that started two days ago and finishes later is in the upcoming tournaments
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-09-30"
      And the tournament "Spring Open" finishes on "2026-10-04"
      When the home page is opened
      Then "Spring Open" is in the upcoming tournaments

    Scenario: A tournament that started three days ago and finishes later is not in the upcoming tournaments
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-09-29"
      And the tournament "Spring Open" finishes on "2026-10-04"
      When the home page is opened
      Then "Spring Open" is not in the upcoming tournaments

    Scenario: A tournament that finished yesterday is not in the upcoming tournaments
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-09-29"
      And the tournament "Spring Open" finishes on "2026-10-01"
      When the home page is opened
      Then "Spring Open" is not in the upcoming tournaments

    Scenario: An archived tournament is not in the upcoming tournaments
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-10-10"
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the home page is opened
      Then "Spring Open" is not in the upcoming tournaments

    Scenario: The tournament starting soonest is first
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-11-07"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" starts on "2026-10-10"
      When the home page is opened
      Then the first of the upcoming tournaments is "Autumn Open"
      And the second of the upcoming tournaments is "Spring Open"

    Scenario: A tournament on another website is not in the upcoming tournaments
      Given "organiser@example.com" has created the tournament "Spring Open" on the website "gateballscores.com"
      And the tournament "Spring Open" starts on "2026-10-10"
      When the home page is opened
      Then "Spring Open" is not in the upcoming tournaments

  Rule: A list with nothing in it says so

    Scenario: No recent results says so
      When the home page is opened
      Then the recent results say there are none

    Scenario: No upcoming tournaments says so
      When the home page is opened
      Then the upcoming tournaments say there are none

    Scenario: A list with something in it does not say there is nothing
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-10-10"
      When the home page is opened
      Then the upcoming tournaments do not say there are none

  Rule: Each row says when, what and where

    Background:
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-10-10"
      And the tournament "Spring Open" finishes on "2026-10-12"
      And the tournament "Spring Open" is played in the country "nz"
      And the tournament "Spring Open" is played in the region "can"

    Scenario Outline: The columns are the dates, the sport, the country and the name
      When the home page is opened
      Then the <place> column of the <list> is "<column>"

      Examples:
        | list                 | place | column |
        | recent results       | first | Date   |
        | recent results       | fourth | Name   |
        | upcoming tournaments | first | Date   |
        | upcoming tournaments | fourth | Name   |

    Scenario Outline: The country's column has no heading
      When the home page is opened
      Then the third column of the <list> has no heading

      Examples:
        | list                 |
        | recent results       |
        | upcoming tournaments |

    Scenario Outline: On a phone the country's column is left out
      Given a viewport 375 pixels wide
      And "organiser@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" starts on "2026-09-30"
      And the tournament "Autumn Open" finishes on "2026-10-01"
      And "organiser@example.com" has added the player "Sam Someone" to "Autumn Open"
      And "organiser@example.com" has added the player "Alex Another" to "Autumn Open"
      And "organiser@example.com" has added the block "Block A" to "Autumn Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Autumn Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Autumn Open"
      And the server's clock reads "2026-10-01T10:00:00Z"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Autumn Open"
      And the server's clock reads "2026-10-02T10:00:00Z"
      When the home page is opened
      Then the country's column of the <list> is not shown

      Examples:
        | list                 |
        | recent results       |
        | upcoming tournaments |

    Scenario Outline: On a wide screen the country's column is shown
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" starts on "2026-09-30"
      And the tournament "Autumn Open" finishes on "2026-10-01"
      And "organiser@example.com" has added the player "Sam Someone" to "Autumn Open"
      And "organiser@example.com" has added the player "Alex Another" to "Autumn Open"
      And "organiser@example.com" has added the block "Block A" to "Autumn Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Autumn Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Autumn Open"
      And the server's clock reads "2026-10-01T10:00:00Z"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Autumn Open"
      And the server's clock reads "2026-10-02T10:00:00Z"
      When the home page is opened
      Then the country's column of the <list> is shown

      Examples:
        | list                 |
        | recent results       |
        | upcoming tournaments |

    Scenario: A tournament is dated from its start to its finish
      When the home page is opened
      Then "Spring Open" is dated "10-12 Oct" in the upcoming tournaments

    Scenario: A tournament over the end of a month says both months
      Given the tournament "Spring Open" starts on "2026-10-30"
      And the tournament "Spring Open" finishes on "2026-11-02"
      When the home page is opened
      Then "Spring Open" is dated "30 Oct-02 Nov" in the upcoming tournaments

    Scenario: The country is shown as its flag
      When the home page is opened
      Then "Spring Open" shows the flag of "nz" in the upcoming tournaments

    Scenario: The flag is named for a screen reader by what pressing it does
      When the home page is opened
      Then the flag of "Spring Open" in the upcoming tournaments is named "Only tournaments in New Zealand"

    Scenario: The month is named in the reader's language
      Given a browser that asks for "es"
      When the home page is opened
      Then "Spring Open" is dated "10-12 oct" in the upcoming tournaments

    Scenario: The flag is named in the reader's language
      Given a browser that asks for "es"
      When the home page is opened
      Then the flag of "Spring Open" in the upcoming tournaments is named "Solo torneos de Nueva Zelanda"

  Rule: A national or international tournament is bold along its whole row among the upcoming tournaments

    A reader scanning either of the home page's lists is mostly after the
    tournaments that matter beyond one club, so the row of a national or an
    international tournament is set in bold, every column of it, and an
    ordinary tournament's is not. The two are told apart by what the
    tournament's organiser ticked (`new.feature`), and not by its name.

    Background:
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-10-10"
      And the tournament "Spring Open" finishes on "2026-10-12"

    Scenario: A national tournament's row is bold
      Given the tournament "Spring Open" is national
      When the home page is opened
      Then "Spring Open" is bold in the upcoming tournaments

    Scenario: An international tournament's row is bold
      Given the tournament "Spring Open" is international
      When the home page is opened
      Then "Spring Open" is bold in the upcoming tournaments

    Scenario: A tournament that is neither is not bold
      When the home page is opened
      Then "Spring Open" is not bold in the upcoming tournaments

  Rule: A national or international tournament is bold along its whole row among the recent results

    The same as among the upcoming tournaments, above: the two lists are drawn
    alike.

    Background:
      Given the server's clock reads "2026-09-19T10:00:00Z"
      And "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-09-20"
      And the tournament "Spring Open" finishes on "2026-10-04"
      And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And "organiser@example.com" has added the player "Alex Another" to "Spring Open"
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"

    Scenario: A national tournament's row is bold
      Given the tournament "Spring Open" is national
      And the server's clock reads "2026-10-01T10:00:00Z"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And the server's clock reads "2026-10-02T10:00:00Z"
      When the home page is opened
      Then "Spring Open" is bold in the recent results

    Scenario: An international tournament's row is bold
      Given the tournament "Spring Open" is international
      And the server's clock reads "2026-10-01T10:00:00Z"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And the server's clock reads "2026-10-02T10:00:00Z"
      When the home page is opened
      Then "Spring Open" is bold in the recent results

    Scenario: A tournament that is neither is not bold
      Given the server's clock reads "2026-10-01T10:00:00Z"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And the server's clock reads "2026-10-02T10:00:00Z"
      When the home page is opened
      Then "Spring Open" is not bold in the recent results

  Rule: A tablet or wider shows each tournament's sport

    Background:
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-10-10"
      And the tournament "Spring Open" finishes on "2026-10-12"

    Scenario: The sport is shown as its code in capitals
      Given a viewport 768 pixels wide
      And the tournament "Spring Open" is for the sport "gc"
      When the home page is opened
      Then "Spring Open" shows the sport "GC" in the upcoming tournaments

    Scenario: The sport is shown at the narrowest a tablet is
      Given a viewport 640 pixels wide
      When the home page is opened
      Then "Spring Open" shows the sport "AC" in the upcoming tournaments

    Scenario: The sport is shown in the recent results as well
      Given a viewport 768 pixels wide
      And the tournament "Spring Open" starts on "2026-09-30"
      And the tournament "Spring Open" finishes on "2026-10-01"
      And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And "organiser@example.com" has added the player "Alex Another" to "Spring Open"
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And the server's clock reads "2026-10-01T10:00:00Z"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And the server's clock reads "2026-10-02T10:00:00Z"
      When the home page is opened
      Then "Spring Open" shows the sport "AC" in the recent results

    Scenario Outline: Each sport is on a colour of its own
      Given a viewport 768 pixels wide
      And the tournament "Spring Open" is for the sport "<sport>"
      When the home page is opened
      Then "Spring Open" shows its sport on <colour> in the upcoming tournaments

      Examples:
        | sport | colour |
        | ac    | green  |
        | gc    | blue   |
        | a6w   | orange |
        | rc    | purple |

    Scenario: Gateball is on teal, on the website that offers it
      Given a viewport 768 pixels wide
      And a site served as "gateballscores.com"
      And "organiser@example.com" has created the tournament "Gateball Open" on the website "gateballscores.com"
      And the tournament "Gateball Open" starts on "2026-10-10"
      And the tournament "Gateball Open" finishes on "2026-10-12"
      When the home page is opened
      Then "Gateball Open" shows its sport on teal in the upcoming tournaments

    Scenario: The sport is left out on a phone
      Given a viewport 375 pixels wide
      When the home page is opened
      Then "Spring Open" does not show its sport in the upcoming tournaments

    Scenario: The sport's column has no heading to press
      Given a viewport 768 pixels wide
      When the home page is opened
      Then the second column of the upcoming tournaments is ""

  Rule: Pressing anywhere on a row but its flag leads to the tournament

    The name is a link that reaches over its own cell, which is all that a
    browser without scripting is given: a link made to reach over the whole
    row reached over the whole page in Safari, on a Mac, an iPhone and an iPad,
    which does not make a table row the box it reaches over, and no test of
    which browser it is has stayed right. So with scripting a press anywhere
    on the row that is not on a link follows the name's link, the same in every
    browser, and without it only the name leads there (`src/assets/site.css`).

    Background:
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-10-10"
      And the tournament "Spring Open" is for the sport "gc"

    Scenario Outline: Each part of a row leads to the tournament
      Given scripting is switched on
      And the home page is open
      When the <part> of "Spring Open" in the upcoming tournaments is pressed
      Then the address is "/2026/gc/spring-open"

      Examples:
        | part |
        | date |
        | name |

    Scenario: Without scripting the name leads to the tournament
      Given the home page is open
      When the name of "Spring Open" in the upcoming tournaments is pressed
      Then the address is "/2026/gc/spring-open"

    Scenario: The name is a link
      When the home page is opened
      Then the name of "Spring Open" in the upcoming tournaments is a link

    Scenario: The row offers a link to the tournament and one to its country
      When the home page is opened
      Then the row of "Spring Open" in the upcoming tournaments holds 2 links

    Scenario: A row of the recent results leads to the tournament
      Given "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And "organiser@example.com" has added the player "Alex Another" to "Spring Open"
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And scripting is switched on
      And the home page is open
      When the date of "Spring Open" in the recent results is pressed
      Then the address is "/2026/gc/spring-open"

    Scenario: A row can be pressed with a thumb
      Given a viewport 375 pixels wide
      When the home page is opened
      Then the row of "Spring Open" in the upcoming tournaments is at least 44 pixels tall
