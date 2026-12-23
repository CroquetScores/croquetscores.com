@browser @postgres
Feature: The home page's lists are narrowed by country, region and sport

  One of the features this folder splits its rules among. Why they are as
  they are, and what they stand on, is said in `the_lists.feature`, beside it.

  Background:
    Given a viewport 1200 pixels wide
    And a site served as "croquetscores.com"
    And the server's clock reads "2026-10-02T10:00:00Z"
    And "organiser@example.com" has an account, confirmed

  Rule: Both lists are narrowed by country, region and sport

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

    Scenario: Nothing is filtered by to begin with
      When the home page is opened
      Then 3 upcoming tournaments are listed

    Scenario: A country chosen lists its tournaments
      Given the home page is open
      And "New Zealand" is chosen as the country
      When "Filter" is pressed
      Then "Spring Open" is in the upcoming tournaments

    Scenario: A country chosen does not list another country's tournaments
      Given the home page is open
      And "New Zealand" is chosen as the country
      When "Filter" is pressed
      Then "Summer Open" is not in the upcoming tournaments

    Scenario: A region chosen does not list another region's tournaments
      Given the home page is open
      And "New Zealand" is chosen as the country
      And "Filter" is pressed
      And "Canterbury" is chosen as the region
      When "Filter" is pressed
      Then "Autumn Open" is not in the upcoming tournaments

    Scenario: A region chosen lists its tournaments
      Given the home page is open
      And "New Zealand" is chosen as the country
      And "Filter" is pressed
      And "Canterbury" is chosen as the region
      When "Filter" is pressed
      Then "Spring Open" is in the upcoming tournaments

    Scenario: A community chosen lists a tournament recorded in one of its provinces
      Given "organiser@example.com" has created the tournament "Winter Open"
      And the tournament "Winter Open" starts on "2026-10-31"
      And the tournament "Winter Open" is played in the country "es"
      And the tournament "Winter Open" is played in the region "sev"
      And the home page is open
      And "Spain" is chosen as the country
      And "Filter" is pressed
      And "Andalusia" is chosen as the region
      When "Filter" is pressed
      Then "Winter Open" is in the upcoming tournaments

    Scenario: A sport chosen does not list another sport's tournaments
      Given the home page is open
      And "Golf Croquet" is chosen as the sport
      When "Filter" is pressed
      Then "Spring Open" is not in the upcoming tournaments

    Scenario: A sport chosen lists its tournaments
      Given the home page is open
      And "Golf Croquet" is chosen as the sport
      When "Filter" is pressed
      Then "Autumn Open" is in the upcoming tournaments

    Scenario: A country and a sport chosen together narrow by both
      Given the home page is open
      And "New Zealand" is chosen as the country
      And "Association Croquet" is chosen as the sport
      When "Filter" is pressed
      Then 1 upcoming tournament is listed

    Scenario: The recent results are narrowed as well
      Given "organiser@example.com" has added the player "Sam Someone" to "Summer Open"
      And "organiser@example.com" has added the player "Alex Another" to "Summer Open"
      And "organiser@example.com" has added the block "Block A" to "Summer Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Summer Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Summer Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Summer Open"
      And the home page is open
      And "New Zealand" is chosen as the country
      When "Filter" is pressed
      Then "Summer Open" is not in the recent results

    Scenario: What was chosen is still chosen
      Given the home page is open
      And "New Zealand" is chosen as the country
      When "Filter" is pressed
      Then the country chosen is "New Zealand"

    Scenario: A filter chosen stays chosen when the page is opened again at its address
      Given the home page is open
      And "New Zealand" is chosen as the country
      And "Filter" is pressed
      When the page is opened again at its address
      Then "Summer Open" is not in the upcoming tournaments

    Scenario: Sorting keeps the filter
      Given the home page is open
      And "New Zealand" is chosen as the country
      And "Filter" is pressed
      When the column "Name" of the upcoming tournaments is pressed
      Then "Summer Open" is not in the upcoming tournaments

    Scenario: Filtering keeps the sorting
      Given the home page is open
      And the column "Name" of the upcoming tournaments is pressed
      And "New Zealand" is chosen as the country
      When "Filter" is pressed
      Then the first of the upcoming tournaments is "Autumn Open"

    Scenario: The countries offered are in the reader's language
      Given a browser that asks for "es"
      When the home page is opened
      Then "Nueva Zelanda" is offered as a country

    Scenario: The sports offered are the website's
      When the home page is opened
      Then "Golf Croquet" is offered as a sport

    Scenario: A sport another website plays is not offered
      When the home page is opened
      Then "Gateball" is not offered as a sport

  Rule: What the reader narrowed the lists by is remembered

    The filter is remembered when the reader sends the form or presses a flag
    on this website, and not when they follow a link that happens to say a
    country, which a bookmark or an email may. Nor is it remembered when an
    address asks for it from outside the website, as a link on another site,
    a bookmark or an address typed in can: what a reader is shown of
    tournaments is theirs to set, and another site is not to set it for them.
    The page is still drawn as that address says, for that visit. Choosing "any" in a field records nothing for
    it, so it forgets what was remembered of that field, and choosing "any" in
    every field forgets the filter altogether.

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

    Scenario: The country chosen is there when the home page is opened again
      Given the home page is open
      And "New Zealand" is chosen as the country
      And "Filter" is pressed
      When the home page is opened
      Then the country chosen is "New Zealand"

    Scenario: The country remembered narrows the lists
      Given the home page is open
      And "New Zealand" is chosen as the country
      And "Filter" is pressed
      When the home page is opened
      Then "Summer Open" is not in the upcoming tournaments

    Scenario: The region chosen is there when the home page is opened again
      Given the home page is open
      And "New Zealand" is chosen as the country
      And "Filter" is pressed
      And "Canterbury" is chosen as the region
      And "Filter" is pressed
      When the home page is opened
      Then the region chosen is "Canterbury"

    Scenario: The sport chosen is there when the home page is opened again
      Given the home page is open
      And "Golf Croquet" is chosen as the sport
      And "Filter" is pressed
      When the home page is opened
      Then the sport chosen is "Golf Croquet"

    Scenario: A flag pressed is remembered
      Given the home page is open
      And the flag of "Summer Open" in the upcoming tournaments is pressed
      When the home page is opened
      Then the country chosen is "Australia"

    Scenario: A link that says a country is not remembered
      Given the home page is opened for the country "au"
      When the home page is opened
      Then the country chosen is "Any country"

    Scenario: A flag pressed forgets the region remembered
      Given the home page is open
      And "New Zealand" is chosen as the country
      And "Filter" is pressed
      And "Canterbury" is chosen as the region
      And "Filter" is pressed
      And the flag of "Spring Open" in the upcoming tournaments is pressed
      When the home page is opened
      Then the region chosen is "Any region"

    Scenario: A country remembered that there is not is left out
      Given the device remembers "xx" as the country
      When the home page is opened
      Then 3 upcoming tournaments are listed

    Scenario: A sport remembered that the website does not offer is left out
      Given the device remembers "gb" as the sport
      When the home page is opened
      Then 3 upcoming tournaments are listed

    Scenario: An address that asks to be remembered, from outside the website, is not
      Given the home page is opened asking to remember the country "au"
      When the home page is opened
      Then the country chosen is "Any country"

    Scenario: An address that asks to be remembered, from outside the website, still narrows its page
      When the home page is opened asking to remember the country "au"
      Then the country chosen is "Australia"

    Scenario: Sorting does not write the filter remembered into the address
      Given the home page is open
      And "New Zealand" is chosen as the country
      And "Filter" is pressed
      And the home page is opened
      When the column "Name" of the upcoming tournaments is pressed
      Then the address is "/?upcoming=name-up"

    Scenario: A year does not take the filter remembered in its address
      Given the home page is open
      And "New Zealand" is chosen as the country
      And "Filter" is pressed
      And the home page is opened
      And "organiser@example.com" has created the tournament "Winter Open"
      And the tournament "Winter Open" starts on "2024-10-03"
      And the home page is opened
      When the year 2024 is pressed
      Then the address is "/2024"

    Scenario: Sending the filter leaves the sorting remembered as it was
      Given the home page is open
      And the column "Name" of the upcoming tournaments is pressed
      And "New Zealand" is chosen as the country
      And "Filter" is pressed
      When the home page is opened
      Then the first of the upcoming tournaments is "Autumn Open"

    Scenario: A filter in the address is shown in place of the one remembered
      Given the home page is open
      And "New Zealand" is chosen as the country
      And "Filter" is pressed
      When the home page is opened for the country "au"
      Then the country chosen is "Australia"

    Scenario: A filter in the address does not replace the one remembered
      Given the home page is open
      And "New Zealand" is chosen as the country
      And "Filter" is pressed
      And the home page is opened for the country "au"
      When the home page is opened
      Then the country chosen is "New Zealand"

    Scenario: Choosing any sport forgets the sport and keeps the country
      Given the home page is open
      And "New Zealand" is chosen as the country
      And "Golf Croquet" is chosen as the sport
      And "Filter" is pressed
      And "Any sport" is chosen as the sport
      And "Filter" is pressed
      When the home page is opened
      Then the country chosen is "New Zealand"

    Scenario: Choosing any sport is not remembered as a sport
      Given the home page is open
      And "New Zealand" is chosen as the country
      And "Golf Croquet" is chosen as the sport
      And "Filter" is pressed
      And "Any sport" is chosen as the sport
      And "Filter" is pressed
      When the home page is opened
      Then the sport chosen is "Any sport"

    Scenario: Choosing any of everything forgets what was remembered
      Given the home page is open
      And "New Zealand" is chosen as the country
      And "Filter" is pressed
      And "Any country" is chosen as the country
      And "Filter" is pressed
      When the home page is opened
      Then the country chosen is "Any country"

    Scenario: A year's page is narrowed by what the home page remembered
      Given the home page is open
      And "New Zealand" is chosen as the country
      And "Filter" is pressed
      When the page for 2026 is opened
      Then "Summer Open" is not in the year's tournaments

  Rule: The countries are offered in groups, the ones most played in first

    The groups and their order are `country_order.feature`'s. A line is drawn
    between them.

    Scenario Outline: The countries most played in are offered first
      When the home page is opened
      Then the <which> country offered is "<country>"

      Examples:
        | which  | country       |
        | first  | Australia     |
        | second | Egypt         |
        | third  | England       |
        | fourth | New Zealand   |
        | fifth  | Spain         |
        | sixth  | United States |
        | seventh| Austria       |

    Scenario: A line is drawn between the three groups
      When the home page is opened
      Then the country list has 2 lines drawn in it

  Rule: A long list of countries opens at a height that fits the window

    A drop-down list too tall for the room above and the room below its field
    is shut by Chrome as soon as it is opened, so a reader sees it flicker
    and nothing more. With every country on offer, the list is always that
    tall. It is given a height of its own, and scrolls inside it. It stays a
    plain drop-down list, so a browser that cannot draw it so keeps its own.

    Background:
      Given the home page is open

    Scenario: The country list opens no taller than 20 rem
      When the country list is opened
      Then the country list is no taller than 20 rem

    Scenario: The country list is still a drop-down list
      Then the country is chosen from a drop-down list

    Scenario: The country list opens at the same height in dark
      Given a machine that prefers dark
      When the country list is opened
      Then the country list is no taller than 20 rem

  Rule: Pressing a flag narrows the lists to its country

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

    Scenario: A flag pressed lists its country's tournaments
      Given the home page is open
      When the flag of "Spring Open" in the upcoming tournaments is pressed
      Then "Autumn Open" is in the upcoming tournaments

    Scenario: A flag pressed does not list another country's tournaments
      Given the home page is open
      When the flag of "Spring Open" in the upcoming tournaments is pressed
      Then "Summer Open" is not in the upcoming tournaments

    Scenario: A flag pressed chooses its country in the filter
      Given the home page is open
      When the flag of "Spring Open" in the upcoming tournaments is pressed
      Then the country chosen is "New Zealand"

    Scenario: A flag pressed stays on the home page
      Given the home page is open
      When the flag of "Spring Open" in the upcoming tournaments is pressed
      Then the address is "/"

    Scenario: A flag pressed narrows the recent results as well
      Given "organiser@example.com" has added the player "Sam Someone" to "Summer Open"
      And "organiser@example.com" has added the player "Alex Another" to "Summer Open"
      And "organiser@example.com" has added the block "Block A" to "Summer Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Summer Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Summer Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Summer Open"
      And the home page is open
      When the flag of "Spring Open" in the upcoming tournaments is pressed
      Then "Summer Open" is not in the recent results

    Scenario: A flag pressed keeps the sorting
      Given the home page is open
      And the column "Name" of the upcoming tournaments is pressed
      When the flag of "Spring Open" in the upcoming tournaments is pressed
      Then the first of the upcoming tournaments is "Autumn Open"

    Scenario: A flag pressed keeps the sport chosen
      Given the home page is open
      And "Association Croquet" is chosen as the sport
      And "Filter" is pressed
      When the flag of "Spring Open" in the upcoming tournaments is pressed
      Then "Autumn Open" is not in the upcoming tournaments

    Scenario: A flag pressed drops a region chosen
      Given the home page is open
      And "New Zealand" is chosen as the country
      And "Filter" is pressed
      And "Canterbury" is chosen as the region
      And "Filter" is pressed
      When the flag of "Spring Open" in the upcoming tournaments is pressed
      Then "Autumn Open" is in the upcoming tournaments

  Rule: A region is offered once a country divided into regions is chosen

    Scenario: No region is offered before a country is chosen
      When the home page is opened
      Then no region is offered

    Scenario: The regions of the country chosen are offered
      Given the home page is open
      And "New Zealand" is chosen as the country
      When "Filter" is pressed
      Then "Canterbury" is offered as a region

    Scenario: The regions of another country are not offered
      Given the home page is open
      And "New Zealand" is chosen as the country
      When "Filter" is pressed
      Then "Victoria" is not offered as a region

    Scenario: Spain offers its autonomous communities
      Given the home page is open
      And "Spain" is chosen as the country
      When "Filter" is pressed
      Then "Andalusia" is offered as a region

    Scenario: Spain does not offer its provinces
      Given the home page is open
      And "Spain" is chosen as the country
      When "Filter" is pressed
      Then "Seville" is not offered as a region

    Scenario: A link that says one of Spain's provinces has the province's community chosen
      When the page at "/?country=es&region=sev" is opened
      Then the region chosen is "Andalusia"

    Scenario: A country not divided into regions offers no region
      Given the home page is open
      And "Malta" is chosen as the country
      When "Filter" is pressed
      Then no region is offered

    Scenario: The regions of a country chosen are offered before the form is sent
      Given scripting is switched on
      And the home page is open
      When "New Zealand" is chosen as the country
      Then "Canterbury" is soon offered as a region

    Scenario: The regions of the country left are taken away when another is chosen
      Given scripting is switched on
      And the home page is open
      And "New Zealand" is chosen as the country
      And "Canterbury" is soon offered as a region
      When "Malta" is chosen as the country
      Then no region is soon offered

    Scenario: A region left chosen when another country is chosen is dropped
      Given "organiser@example.com" has created the tournament "Summer Open"
      And the tournament "Summer Open" starts on "2026-10-24"
      And the tournament "Summer Open" is played in the country "au"
      And the tournament "Summer Open" is played in the region "vic"
      And the home page is open
      And "New Zealand" is chosen as the country
      And "Filter" is pressed
      And "Canterbury" is chosen as the region
      And "Filter" is pressed
      And "Australia" is chosen as the country
      When "Filter" is pressed
      Then "Summer Open" is in the upcoming tournaments

  Rule: A region chosen with few tournaments to show says why

    Tournaments from before November 2026 have no region, so a region narrows
    a list to far fewer than the reader may expect, and the page says so rather
    than leaving them to think tournaments are missing.

    Scenario: A region chosen with fewer than 20 tournaments shows the notice
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-10-10"
      And the tournament "Spring Open" is played in the country "nz"
      And the tournament "Spring Open" is played in the region "can"
      And the home page is open
      And "New Zealand" is chosen as the country
      And "Filter" is pressed
      And "Canterbury" is chosen as the region
      When "Filter" is pressed
      Then the notice about tournaments before November 2026 is shown

    Scenario: A country chosen without a region shows no notice
      Given the home page is open
      And "New Zealand" is chosen as the country
      When "Filter" is pressed
      Then the notice about tournaments before November 2026 is not shown

  Rule: Every field of the filter is as tall as a thumb, and as tall as the others

    The country, the region, the sport and the two days are chosen from side by
    side, so a field a few pixels shorter than its neighbour looks like a
    mistake. Each is at least 44 pixels tall, as anything meant to be pressed
    is (`docs/STYLE.md`), and they are all the same height.

    Scenario: The country list is as tall as a thumb
      Given the home page is open
      Then the filter's country is at least 44 pixels tall

    Scenario: From is as tall as the country list
      Given the home page is open
      Then the filter's From is as tall as its country

    Scenario: To is as tall as the country list
      Given the home page is open
      Then the filter's To is as tall as its country

    Scenario: The sport list is as tall as the country list
      Given the home page is open
      Then the filter's sport is as tall as its country

  Rule: A filter that cannot be is the reader's mistake

    Scenario: A country there is not is refused
      When the home page is opened for the country "xx"
      Then the page is refused with "RecentResults.NoSuchCountry"

    Scenario: A sport the website does not offer is refused
      When the home page is opened for the sport "gb"
      Then the page is refused with "TournamentFilter.SportNotOffered"
