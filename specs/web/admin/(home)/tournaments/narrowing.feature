@browser @postgres
Feature: The admin's list is narrowed by country, region and sport, and by the days tournaments start

  One of the features this folder splits its rules among. Why they are as
  they are, and what they stand on, is said in `the_list.feature`, beside it.

  Background:
    Given a viewport 375 pixels wide
    And a browser that runs scripts
    And the reader's clock says "2026-09-26"
    And a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, with the password "correct horse battery staple"
    And the reader has signed in as "organiser@example.com" with the password "correct horse battery staple"

  Rule: The list is narrowed by country, region and sport, to those the reader can see

    The home page narrows its lists by a country, a region of it and a sport
    (`home.feature`), and so does this one. What is offered to choose from is
    only what the list in front of the reader holds: the countries, regions
    and sports of the tournaments listed for the year chosen, and so, for a
    world ranking officer, of the tournaments of the sports it looks after,
    and for a manager or a scorer, of the tournaments it has a part in. A
    reader is never offered a choice that would list nothing, and never
    learns from the filter that a tournament they cannot see is there.

    Regions belong to a country, so a region is offered once a country has
    been chosen, and then only the regions of that country the list holds. A
    country that is not divided into regions offers none.

    A choice is made as it is chosen, with no button to press, since this
    page runs scripts as it is. It is kept in the address, as the year is
    (`/admin/2026?country=nz`), so that it can be linked to and the browser's
    back button undoes it. The choices belong to the year they were offered
    from, so choosing another year clears them: a country offered in 2026 may
    be nowhere in 2025. A choice in the address that is not offered is
    ignored rather than refused, as an unreadable sorting is on the home page.

    Background:
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-10-10"
      And the tournament "Spring Open" is played in the country "nz"
      And the tournament "Spring Open" is played in the region "can"
      And the tournament "Spring Open" is for the sport "ac"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" starts on "2026-10-17"
      And the tournament "Autumn Open" is played in the country "nz"
      And the tournament "Autumn Open" is played in the region "auc"
      And the tournament "Autumn Open" is for the sport "gc"
      And "organiser@example.com" has created the tournament "Summer Open"
      And the tournament "Summer Open" starts on "2026-10-24"
      And the tournament "Summer Open" is played in the country "au"
      And the tournament "Summer Open" is played in the region "vic"
      And the tournament "Summer Open" is for the sport "ac"

    Scenario: A reader who is not an officer is not offered the toggles
      When the admin is opened
      Then the toggle "Manager/Scorer" is not offered

    Scenario: Nothing is filtered by to begin with
      When the admin is opened
      Then the tournament "Spring Open" is listed
      And the tournament "Autumn Open" is listed
      And the tournament "Summer Open" is listed

    Scenario: A country the list holds is offered
      When the admin is opened
      Then the filter offers "New Zealand" as a country

    Scenario Outline: The countries the list holds are offered in groups, the ones most played in first
      Given "organiser@example.com" has created the tournament "Winter Open"
      And the tournament "Winter Open" starts on "2026-10-31"
      And the tournament "Winter Open" is played in the country "jp"
      When the admin is opened
      Then the <which> country in the filter is "<country>"

      Examples:
        | which  | country     |
        | first  | Australia   |
        | second | New Zealand |
        | third  | Japan       |

    Scenario: A line is drawn between the groups the list holds
      Given "organiser@example.com" has created the tournament "Winter Open"
      And the tournament "Winter Open" starts on "2026-10-31"
      And the tournament "Winter Open" is played in the country "jp"
      When the admin is opened
      Then the filter's country list has 1 line drawn in it

    Scenario: A country the list does not hold is not offered
      When the admin is opened
      Then the filter does not offer "Japan" as a country

    Scenario: A country held only by a tournament of another year is not offered
      Given "organiser@example.com" has created the tournament "Winter Open"
      And the tournament "Winter Open" starts on "2025-06-07"
      And the tournament "Winter Open" is played in the country "jp"
      When the admin is opened
      Then the filter does not offer "Japan" as a country

    Scenario: A country held only by a tournament the reader has no part in is not offered
      Given "other@example.com" has an account, confirmed
      And "other@example.com" has created the tournament "Cherry Open"
      And the tournament "Cherry Open" starts on "2026-10-31"
      And the tournament "Cherry Open" is played in the country "jp"
      When the admin is opened
      Then the filter does not offer "Japan" as a country

    Scenario: A country chosen lists its tournaments
      Given the admin is open
      When "New Zealand" is chosen as the country
      Then the tournament "Spring Open" is listed

    Scenario: A country chosen does not list another country's tournaments
      Given the admin is open
      When "New Zealand" is chosen as the country
      Then the tournament "Summer Open" is not listed

    Scenario: No region is offered until a country has been chosen
      When the admin is opened
      Then the filter offers no region

    Scenario: A region of the country chosen that the list holds is offered
      Given the admin is open
      When "New Zealand" is chosen as the country
      Then the filter offers "Canterbury" as a region

    Scenario: A region of the country chosen that the list does not hold is not offered
      Given the admin is open
      When "New Zealand" is chosen as the country
      Then the filter does not offer "Otago" as a region

    Scenario: A region of another country is not offered
      Given the admin is open
      When "New Zealand" is chosen as the country
      Then the filter does not offer "Victoria" as a region

    Scenario: A region chosen lists its tournaments
      Given the admin is open
      And "New Zealand" is chosen as the country
      When "Canterbury" is chosen as the region
      Then the tournament "Spring Open" is listed

    Scenario: A region chosen does not list another region's tournaments
      Given the admin is open
      And "New Zealand" is chosen as the country
      When "Canterbury" is chosen as the region
      Then the tournament "Autumn Open" is not listed

    Scenario: A region chosen is dropped when another country is chosen
      Given the admin is open
      And "New Zealand" is chosen as the country
      And "Canterbury" is chosen as the region
      When "Australia" is chosen as the country
      Then the tournament "Summer Open" is listed

    Scenario: A tournament recorded in one of Spain's provinces offers the province's community
      Given "organiser@example.com" has created the tournament "Winter Open"
      And the tournament "Winter Open" starts on "2026-10-31"
      And the tournament "Winter Open" is played in the country "es"
      And the tournament "Winter Open" is played in the region "sev"
      And the admin is open
      When "Spain" is chosen as the country
      Then the filter offers "Andalusia" as a region

    Scenario: A tournament recorded in one of Spain's provinces does not offer the province
      Given "organiser@example.com" has created the tournament "Winter Open"
      And the tournament "Winter Open" starts on "2026-10-31"
      And the tournament "Winter Open" is played in the country "es"
      And the tournament "Winter Open" is played in the region "sev"
      And the admin is open
      When "Spain" is chosen as the country
      Then the filter does not offer "Seville" as a region

    Scenario: A community chosen lists a tournament recorded in one of its provinces
      Given "organiser@example.com" has created the tournament "Winter Open"
      And the tournament "Winter Open" starts on "2026-10-31"
      And the tournament "Winter Open" is played in the country "es"
      And the tournament "Winter Open" is played in the region "sev"
      And the admin is open
      And "Spain" is chosen as the country
      When "Andalusia" is chosen as the region
      Then the tournament "Winter Open" is listed

    Scenario: A sport the list holds is offered
      When the admin is opened
      Then the filter offers "Golf Croquet" as a sport

    Scenario: A sport the list does not hold is not offered
      When the admin is opened
      Then the filter does not offer "Ricochet" as a sport

    Scenario: A sport chosen lists its tournaments
      Given the admin is open
      When "Golf Croquet" is chosen as the sport
      Then the tournament "Autumn Open" is listed

    Scenario: A sport chosen does not list another sport's tournaments
      Given the admin is open
      When "Golf Croquet" is chosen as the sport
      Then the tournament "Spring Open" is not listed

    Scenario: A country and a sport chosen together narrow by both
      Given the admin is open
      And "New Zealand" is chosen as the country
      When "Association Croquet" is chosen as the sport
      Then the tournament "Autumn Open" is not listed

    Scenario: A country and a sport chosen together still list what matches both
      Given the admin is open
      And "New Zealand" is chosen as the country
      When "Association Croquet" is chosen as the sport
      Then the tournament "Spring Open" is listed

    Scenario: An archived tournament is narrowed as any other is
      Given "organiser@example.com" has archived the tournament "Summer Open"
      And the admin is open
      When "New Zealand" is chosen as the country
      Then the tournament "Summer Open" is not listed

    Scenario: A filter that lists nothing says so
      Given the admin is open
      And "Australia" is chosen as the country
      When "Golf Croquet" is chosen as the sport
      Then the list says no tournament matches

    Scenario: What was chosen is in the address
      Given the admin for 2026 is open
      When "New Zealand" is chosen as the country
      Then the address is "/admin/2026?country=nz"

    Scenario: A filter in the address is chosen when the admin is opened at it
      When the admin is opened at "/admin/2026?country=nz"
      Then the country chosen is "New Zealand"

    Scenario: A filter in the address narrows the list
      When the admin is opened at "/admin/2026?country=nz"
      Then the tournament "Summer Open" is not listed

    Scenario: A country in the address that is not offered is ignored
      When the admin is opened at "/admin/2026?country=jp"
      Then the tournament "Summer Open" is listed

    Scenario: The browser's back button undoes a choice
      Given the admin is open
      And "New Zealand" is chosen as the country
      When the browser goes back
      Then the tournament "Summer Open" is listed

    Scenario: Choosing another year clears the choices
      Given "organiser@example.com" has created the tournament "Winter Open"
      And the tournament "Winter Open" starts on "2025-06-07"
      And the tournament "Winter Open" is played in the country "au"
      And the admin is open
      And "New Zealand" is chosen as the country
      When the year 2025 is chosen
      Then the tournament "Winter Open" is listed

    Scenario: A year with no tournaments offers no filter
      When the admin for 2020 is opened
      Then no filter is offered

    Scenario: The filter says its words in the reader's language
      Given a browser that asks for "en-XA"
      When the admin is opened
      Then every word in the filter is in the test locale

    Scenario: The days are as tall as the lists
      When the admin is opened
      Then the filter's From is as tall as its country

    Scenario: The filter is no wider than a phone
      When the admin is opened
      Then the page is no wider than the window

  Rule: The list is narrowed to the tournaments starting from one day to another

    The public pages have From and To before their Filter button and open a
    page of the tournaments in the days chosen (`tournaments_in_days.feature`).
    This list has no button, since a choice is made as it is chosen, and no
    page to open, since it is already of the reader's own tournaments, so
    From and To narrow the list where it is. They are beside the country, the
    region and the sport, and are kept in the address as they are
    (`/admin/2026?from=2026-10-01&to=2026-10-31`).

    Both days are chosen or neither: with one alone the list is not narrowed
    by days, since the reader is part way through choosing. Both days are
    included, and it is the day a tournament starts that is compared. The list
    is still of one year, so days outside the year chosen list nothing. A first
    day after the last lists nothing, and says so as a filter that lists
    nothing does, rather than being refused, since nothing here is a mistake
    the reader can be told off for as they go.

    Background:
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-10-10"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" starts on "2026-10-24"

    Scenario: Days are not chosen to begin with
      When the admin is opened
      Then the tournament "Spring Open" is listed
      And the tournament "Autumn Open" is listed

    Scenario: A tournament starting inside the days is listed
      Given the admin is open
      And "2026-10-01" is chosen as From
      When "2026-10-15" is chosen as To
      Then the tournament "Spring Open" is listed

    Scenario: A tournament starting after the days is not listed
      Given the admin is open
      And "2026-10-01" is chosen as From
      When "2026-10-15" is chosen as To
      Then the tournament "Autumn Open" is not listed

    Scenario: A tournament starting on the first day is listed
      Given the admin is open
      And "2026-10-10" is chosen as From
      When "2026-10-12" is chosen as To
      Then the tournament "Spring Open" is listed

    Scenario: A tournament starting on the last day is listed
      Given the admin is open
      And "2026-10-01" is chosen as From
      When "2026-10-10" is chosen as To
      Then the tournament "Spring Open" is listed

    Scenario: One day alone does not narrow the list
      Given the admin is open
      When "2026-10-15" is chosen as From
      Then the tournament "Spring Open" is listed

    Scenario: A first day after the last lists nothing
      Given the admin is open
      And "2026-10-20" is chosen as From
      When "2026-10-15" is chosen as To
      Then the list says no tournament matches

    Scenario: The days are in the address
      Given the admin for 2026 is open
      And "2026-10-01" is chosen as From
      When "2026-10-15" is chosen as To
      Then the address is "/admin/2026?from=2026-10-01&to=2026-10-15"

    Scenario: Days in the address are chosen when the admin is opened at it
      When the admin is opened at "/admin/2026?from=2026-10-01&to=2026-10-15"
      Then "2026-10-01" is From

    Scenario: Days in the address narrow the list
      When the admin is opened at "/admin/2026?from=2026-10-01&to=2026-10-15"
      Then the tournament "Autumn Open" is not listed

    Scenario: Days that are not days in the address are ignored
      When the admin is opened at "/admin/2026?from=soon&to=later"
      Then the tournament "Autumn Open" is listed

    Scenario: Choosing another year clears the days
      Given "organiser@example.com" has created the tournament "Winter Open"
      And the tournament "Winter Open" starts on "2025-06-07"
      And the admin for 2026 is open
      And "2026-10-01" is chosen as From
      And "2026-10-15" is chosen as To
      When the year 2025 is chosen
      Then "" is From
