@browser @postgres
Feature: A tournament is changed in the admin

  /admin/{year}/{sport}/{slug}/edit is where a manager changes what a
  tournament is, having pressed Edit on it in their list
  (`admin/(home)/tournaments/`). It is the form that creates a tournament
  (`new.feature`), asking the same things, offering what the website offers,
  and held to the same rules: a choice with nothing to choose is not asked
  for, a tournament is never both national and international, and fields read
  together are side by side. The same form draws both, so those rules are
  specified once, there, and this says what changing a tournament adds to
  them.

  It begins as the tournament is, rather than empty, since a change is made
  to what is there. Updating says everything again (`update.feature`), so
  what the reader leaves alone is said again as it was, and is kept. It is
  sent to the interface for apps, which changes a tournament for whoever is
  signed in as it does for a key (`tournament_details.feature`), so that the
  website and apps change one in the same way. What the form does not ask,
  it says is nothing, as it did when it sent the change to the website's own
  interface: level tests are asked about only where the format draws them,
  and a tournament moved to a format that does not draws none.

  Only a manager can change a tournament, and a scorer or anybody else is
  told they cannot rather than shown a form they could not use. An archived
  tournament can only be restored, so it is not offered for changing either,
  and the reader is told why.

  A tournament keeps its address when its name is corrected, so that a link
  somebody has already sent still finds it. It moves only when the year it
  starts or its sport does (`update.feature`), so saving takes the reader to
  the tournament wherever it is found now. Every address a tournament has been
  found at is kept, and changing it at an address it has moved on from is
  changing it where it is now: the reader is sent there.

  Every word the page says is in the reader's language, as the form's are when
  it creates a tournament (`new.feature`), and so is what it says in place of
  the form.

  Background:
    Given a viewport 375 pixels wide
    And a browser that runs scripts
    And the reader's clock says "2026-09-26"
    And a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, with the password "correct horse battery staple"
    And the reader has signed in as "organiser@example.com" with the password "correct horse battery staple"
    And "organiser@example.com" has created the tournament "Spring Open"
    And the tournament "Spring Open" starts on "2026-10-03"
    And the tournament "Spring Open" finishes on "2026-10-05"
    And the tournament "Spring Open" is for the sport "ac"

  Rule: Only a reader signed in sees the form

    Scenario: A reader not signed in is sent to sign in first
      Given the reader has signed out
      When the page to edit "Spring Open" is opened
      Then the sign in page is shown

    Scenario: A reader who signs in from there is brought back to the form
      Given the reader has signed out
      And the page to edit "Spring Open" is open
      When the reader signs in as "organiser@example.com" with the password "correct horse battery staple"
      Then the address is "/admin/2026/ac/spring-open/edit"

  Rule: It is the form that creates a tournament

    Scenario Outline: The form asks for each thing a tournament is
      When the page to edit "Spring Open" is opened
      Then the form asks for "<field>"

      Examples:
        | field                        |
        | Name                         |
        | Starts                       |
        | Finishes                     |
        | Sport                        |
        | Format                       |
        | Country                      |
        | Subtitle                     |
        | National‑level event         |
        | International‑level event    |

    Scenario: The form is titled for what it does
      When the page to edit "Spring Open" is opened
      Then the dialog is titled "Edit Tournament"

    Scenario: The form's one button updates the tournament
      When the page to edit "Spring Open" is opened
      Then the form's button is "Update Tournament"

    Scenario: The form offers no way to cancel
      When the page to edit "Spring Open" is opened
      Then the form has 1 button

    Scenario: Ticking national unticks international here too
      Given the page to edit "Spring Open" is open
      And the reader ticks "International‑level event"
      When the reader ticks "National‑level event"
      Then "International‑level event" is not ticked

    Scenario: The start and the finish are on one row here too
      When the page to edit "Spring Open" is opened
      Then "Starts" and "Finishes" are on the same row

  Rule: The form begins as the tournament is

    Scenario: The name is the tournament's
      When the page to edit "Spring Open" is opened
      Then "Name" still says "Spring Open"

    Scenario: The start is the tournament's
      When the page to edit "Spring Open" is opened
      Then "Starts" still says "2026-10-03"

    Scenario: The finish is the tournament's
      When the page to edit "Spring Open" is opened
      Then "Finishes" still says "2026-10-05"

    Scenario: The sport is the tournament's
      Given the tournament "Spring Open" is for the sport "gc"
      When the page to edit "Spring Open" is opened
      Then the sport chosen is "Golf Croquet"

    Scenario: The country is the tournament's
      When the page to edit "Spring Open" is opened
      Then the country chosen is "Australia"

    Scenario: The region is the tournament's
      When the page to edit "Spring Open" is opened
      Then the region chosen is "Victoria"

    Scenario: A tournament in no region has no region chosen
      Given the tournament "Spring Open" is in no region
      When the page to edit "Spring Open" is opened
      Then no region is chosen

    Scenario: A tournament recorded in one of Spain's provinces has the province's community chosen
      Given the tournament "Spring Open" is played in the country "es"
      And the tournament "Spring Open" is played in the region "sev"
      When the page to edit "Spring Open" is opened
      Then the region chosen is "Andalusia"

    Scenario: A national tournament is ticked as one
      Given the tournament "Spring Open" is national
      When the page to edit "Spring Open" is opened
      Then "National‑level event" is ticked

    Scenario: A tournament played by teams drawing level tests is ticked as one
      Given the tournament "Spring Open" is played in the format "Teams"
      And the tournament "Spring Open" draws a level test
      When the page to edit "Spring Open" is opened
      Then "Level tests are drawn" is ticked

    Scenario: The subtitle is the tournament's
      Given the tournament "Spring Open" has the subtitle "Lawns open at nine."
      When the page to edit "Spring Open" is opened
      Then "Subtitle" still says "Lawns open at nine."

    Scenario: Moving the start leaves the finish where the tournament has it
      Given the page to edit "Spring Open" is open
      When "2026-10-04" is typed as the "Starts"
      Then "Finishes" says "2026-10-05"

    Scenario: A finish emptied while changing a tournament stays empty when the start moves
      Given the page to edit "Spring Open" is open
      And "" is typed as the "Finishes"
      When "2026-10-04" is typed as the "Starts"
      Then "Finishes" is empty

  Rule: Saving keeps the change and takes the reader to the tournament

    Scenario: A renamed tournament keeps its address
      Given the page to edit "Spring Open" is open
      And "Spring Open Championship" is typed as the "Name"
      When "Update Tournament" is pressed
      Then the address is "/admin/2026/ac/spring-open"

    Scenario: A renamed tournament is listed by its new name
      Given the page to edit "Spring Open" is open
      And "Spring Open Championship" is typed as the "Name"
      And "Update Tournament" is pressed
      When the admin is opened
      Then the tournament "Spring Open Championship" is listed

    Scenario: A tournament moved to another sport is found in it
      Given the page to edit "Spring Open" is open
      And the sport "Golf Croquet" is chosen
      When "Update Tournament" is pressed
      Then the address is "/admin/2026/gc/spring-open"

    Scenario: A tournament moved to another year is found in it
      Given the page to edit "Spring Open" is open
      And "2027-03-06" is typed as the "Starts"
      And "2027-03-07" is typed as the "Finishes"
      When "Update Tournament" is pressed
      Then the address is "/admin/2027/ac/spring-open"

    Scenario: A tournament recorded in one of Spain's provinces is saved in the province's community
      Given the tournament "Spring Open" is played in the country "es"
      And the tournament "Spring Open" is played in the region "sev"
      And the page to edit "Spring Open" is open
      And "Spring Open Championship" is typed as the "Name"
      When "Update Tournament" is pressed
      Then the tournament "Spring Open Championship" is kept in the region "and"

    Scenario: A tournament whose region is taken away is kept in no region
      Given the page to edit "Spring Open" is open
      And none is chosen for the region
      When "Update Tournament" is pressed
      Then the tournament "Spring Open" is kept in no region

    Scenario: A tournament renamed with the word test is not asked about
      Given the page to edit "Spring Open" is open
      And "Spring Open Test" is typed as the "Name"
      When "Update Tournament" is pressed
      Then the address is "/admin/2026/ac/spring-open"

    Scenario: A tournament moved out of a format that draws level tests draws none
      Given the tournament "Spring Open" is played in the format "Teams"
      And the tournament "Spring Open" draws a level test
      And the page to edit "Spring Open" is open
      And the format "Standard" is chosen
      When "Update Tournament" is pressed
      Then the tournament "Spring Open" is kept drawing no level tests

    Scenario: What is left alone is kept as it was
      Given the tournament "Spring Open" has the subtitle "Lawns open at nine."
      And the page to edit "Spring Open" is open
      And "Spring Open Championship" is typed as the "Name"
      When "Update Tournament" is pressed
      Then the tournament "Spring Open Championship" is kept with the subtitle "Lawns open at nine."

  Rule: What is refused is said beside the field it is about

    Scenario Outline: A value that breaks a rule is refused beside its field
      Given the page to edit "Spring Open" is open
      And "<name>" is typed as the "Name"
      And "<starts>" is typed as the "Starts"
      And "<finishes>" is typed as the "Finishes"
      When "Update Tournament" is pressed
      Then "<field>" is refused with "<code>"

      Examples:
        | name        | starts     | finishes   | field    | code                            |
        |             | 2026-10-03 | 2026-10-05 | Name     | TournamentName.Missing          |
        | spring open | 2026-10-03 | 2026-10-05 | Name     | TournamentName.AllLowerCase     |
        | Spring Open | 2026-10-05 | 2026-10-03 | Finishes | Tournament.FinishesBeforeStarts |

    Scenario: A start in the year after next is refused beside the start
      Given the server's clock reads "2026-09-17T09:00:00Z"
      And the page to edit "Spring Open" is open
      And "2028-01-01" is typed as the "Starts"
      And "2028-01-02" is typed as the "Finishes"
      When "Update Tournament" is pressed
      Then "Starts" is refused with "Tournament.StartsAfterNextYear"

    Scenario: A finish in the year after next is refused beside the finish
      Given the server's clock reads "2026-09-17T09:00:00Z"
      And the page to edit "Spring Open" is open
      And "2027-12-31" is typed as the "Starts"
      And "2028-01-01" is typed as the "Finishes"
      When "Update Tournament" is pressed
      Then "Finishes" is refused with "Tournament.FinishesAfterNextYear"

    Scenario: A refused form keeps what was typed
      Given the page to edit "Spring Open" is open
      And "spring open" is typed as the "Name"
      When "Update Tournament" is pressed
      Then "Name" still says "spring open"

    Scenario: A refused change is not kept
      Given the page to edit "Spring Open" is open
      And "spring open" is typed as the "Name"
      And "Update Tournament" is pressed
      When the admin is opened
      Then the tournament "Spring Open" is listed

  Rule: Only a manager changes a tournament

    A scorer enters scores and changes nothing else, and anybody with no part
    in a tournament changes nothing of it (`only_managers.feature`). Either is
    told so, by the refusal's code, in place of the form.

    Scenario: A scorer is told they cannot change the tournament
      Given "other@example.com" has an account, confirmed, with the password "another horse battery staple"
      And "organiser@example.com" has made "other@example.com" a scorer of "Spring Open"
      And the reader has signed in as "other@example.com" with the password "another horse battery staple"
      When the page to edit "Spring Open" is opened
      Then the page is refused with "Tournament.NotAManager"

    Scenario: A scorer is shown no form
      Given "other@example.com" has an account, confirmed, with the password "another horse battery staple"
      And "organiser@example.com" has made "other@example.com" a scorer of "Spring Open"
      And the reader has signed in as "other@example.com" with the password "another horse battery staple"
      When the page to edit "Spring Open" is opened
      Then the form does not ask for "Name"

    Scenario: A reader with no part in the tournament is told they cannot change it
      Given "other@example.com" has an account, confirmed, with the password "another horse battery staple"
      And the reader has signed in as "other@example.com" with the password "another horse battery staple"
      When the page to edit "Spring Open" is opened
      Then the page is refused with "Tournament.NotAManager"

    Scenario: A manager other than its creator can change it
      Given "other@example.com" has an account, confirmed, with the password "another horse battery staple"
      And "organiser@example.com" has made "other@example.com" a manager of "Spring Open"
      And the reader has signed in as "other@example.com" with the password "another horse battery staple"
      When the page to edit "Spring Open" is opened
      Then "Name" still says "Spring Open"

  Rule: An archived tournament is not offered for changing

    Scenario: An archived tournament says it cannot be changed
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the page to edit "Spring Open" is opened
      Then the page is refused with "Tournament.Archived"

    Scenario: An archived tournament is shown no form
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the page to edit "Spring Open" is opened
      Then the form does not ask for "Name"

  Rule: Only a tournament there is can be changed

    Scenario: An address no tournament has been found at says so
      When the page at "/admin/2026/ac/no-such-open/edit" is opened
      Then the page is refused with "UpdateTournament.NoSuchTournament"

  Rule: Every word the page says is in the reader's language

    The test locale shows it (`language.feature`). What the tournament is, it
    is by what its manager typed, which is nobody's language and is in the
    fields rather than among the page's words; the subtitle is the exception,
    being words in a box, and is left out with the regions, which are left as
    they were recorded (`new.feature`). Each refusal is looked at, since each
    says something of its own in place of the form.

    Scenario: The form begun as the tournament is is in the reader's language
      Given a browser that asks for "en-XA"
      And the tournament "Spring Open" has the subtitle "Lawns open at nine."
      When the page to edit "Spring Open" is opened
      Then every word in the form but the subtitle and the regions is in the test locale

    Scenario: An archived tournament is refused in the reader's language
      Given a browser that asks for "en-XA"
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the page to edit "Spring Open" is opened
      Then every word in the admin's content is in the test locale

    Scenario: A scorer is refused in the reader's language
      Given a browser that asks for "en-XA"
      And "other@example.com" has an account, confirmed, with the password "another horse battery staple"
      And "organiser@example.com" has made "other@example.com" a scorer of "Spring Open"
      And the reader has signed in as "other@example.com" with the password "another horse battery staple"
      When the page to edit "Spring Open" is opened
      Then every word in the admin's content is in the test locale

    Scenario: An address no tournament has been found at is refused in the reader's language
      Given a browser that asks for "en-XA"
      When the page at "/admin/2026/ac/no-such-open/edit" is opened
      Then every word in the admin's content is in the test locale

  Rule: An address the tournament has moved on from sends the reader to where it is

    Scenario: The old address of a tournament moved to another sport leads to it
      Given "organiser@example.com" has moved the tournament "Spring Open" to the sport "gc"
      When the page at "/admin/2026/ac/spring-open/edit" is opened
      Then the address is "/admin/2026/gc/spring-open/edit"

  Rule: An administrator changes any tournament as a manager does

    Scenario: An administrator is given the form
      Given "other@example.com" has an account, confirmed, with the password "another horse battery staple"
      And "other@example.com" has been given the role "Administrator"
      And the reader has signed in as "other@example.com" with the password "another horse battery staple"
      When the page to edit "Spring Open" is opened
      Then "Name" still says "Spring Open"

  Rule: A help icon in the title bar leads to the help for changing a tournament

    The icon is the one the form has when it creates a tournament
    (`new.feature`), and leads to the guide for the kind of tournament being
    changed.

    Scenario: The help icon leads to the guide for a Standard tournament
      When the page to edit "Spring Open" is opened
      Then the page's help icon leads to "/help/tournament-managers/standard-tournament/changing-and-archiving"

    Scenario: The help icon leads to the guide for a tournament played by teams
      Given the tournament "Spring Open" is played in the format "Teams"
      When the page to edit "Spring Open" is opened
      Then the page's help icon leads to "/help/tournament-managers/teams-tournament/changing-and-archiving"

    Scenario: The help icon is in the title bar
      When the page to edit "Spring Open" is opened
      Then the page's help icon is level with the page's title
