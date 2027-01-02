@browser @postgres
Feature: A new tournament is created in the admin

  /admin/tournaments/new is where a reader creates a tournament, having
  pressed "New Tournament" above their list (`admin/(home)/tournaments/`). It asks
  for everything a tournament begins with, as creating one says it
  (`create.feature`): its name, when it starts and finishes, the sport and
  the format it is played in, the country and the region it is played in, any
  subtitle, whether it is national and whether it is international. How its
  competitions are played and counted is each competition's to say, in the
  dialog that adds it (`modal_dialogs/competition/`).

  What it asks is what the website being read offers. The sports and formats
  are the ones its site offers, in the order the site gives them, since a
  tournament in any other would be refused (`create_tournament.feature`). A
  region is asked for only where the country chosen is divided into regions:
  one that is not is its own one region, and there is nothing to choose. A
  region asked for need not be chosen, since a tournament need be in no
  region (`create.feature`). For
  the same reason Gateball Scores asks for neither a sport nor a format:
  gateball is the only sport its site offers and Standard the only format, and
  every tournament created there is a Standard tournament of gateball.

  What can be decided for the reader is decided, so that a tournament of the
  ordinary kind is a name and a country away: the first sport the site offers
  and the Standard format are chosen to begin with, it is neither national nor
  international, and it starts and finishes in the month it is now.
  National and international are asked separately, and cannot both be
  true: a tournament said to be both is refused (`create.feature`). So the
  form never lets them be ticked together, rather than letting the reader
  tick both and then telling them it cannot be done. Ticking one unticks the
  other. Both can be false: a tournament that is neither national nor
  international, which is most of them, has neither ticked.

  Whoever creates it is its first manager, and is taken to it in the admin,
  where the tournament is run from. What the site refuses is said beside the
  field it is about, by the refusal's code, and nothing is kept; what was
  typed stays typed, so that it can be put right rather than typed again.

  The form is a dialog, as every form that is a page's purpose is
  (`docs/STYLE.md`): its title, its fields, and the one button that does what it
  is for, with no button to cancel. Its words are in the reader's language, as
  the rest of the admin's are (`admin.feature`), and so are the sports, the
  formats and the countries it offers, which the site names in the reader's
  language as it offers them.

  The admin draws the form itself, so every scenario here runs scripts, and
  it is read on a phone's width, as the rest of the admin is.

  Background:
    Given a viewport 375 pixels wide
    And a browser that runs scripts
    And the reader's clock reads "2026-09-26T10:00:00Z"
    And a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, with the password "correct horse battery staple"
    And the reader has signed in as "organiser@example.com" with the password "correct horse battery staple"

  Rule: Only a reader signed in sees the form

    Scenario: A reader not signed in is sent to sign in first
      Given the reader has signed out
      When the new tournament page is opened
      Then the sign in page is shown

    Scenario: A reader who signs in from there is brought back to the form
      Given the reader has signed out
      And the new tournament page is open
      When the reader signs in as "organiser@example.com" with the password "correct horse battery staple"
      Then the address is "/admin/tournaments/new"

  Rule: The form asks for what a tournament begins with

    Scenario Outline: The form asks for each thing a tournament begins with
      When the new tournament page is opened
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
      When the new tournament page is opened
      Then the dialog is titled "New Tournament"

    Scenario: The form's one button creates the tournament
      When the new tournament page is opened
      Then the form's button is "Create Tournament"

    Scenario: The form offers no way to cancel
      When the new tournament page is opened
      Then the form has 1 button

  Rule: The reader is taken to the first field

    Scenario: The name is where the reader is taken
      When the new tournament page is opened
      Then "Name" has the focus

  Rule: The name suggests the names of tournaments the website already has

    A tournament is often one of a series, run again each year under nearly the
    same name, and by a different organiser as often as the same one, so the
    name is offered back as it was last typed rather than typed again. The names
    offered are those of every tournament on the website being read, in every
    year, whoever runs it: they are on its public pages already. A tournament
    on the other website is not offered, since the two sites keep their own. A
    name is offered once however many tournaments have it.

    A suggestion is not only a name that begins with what was typed. A name is
    offered where every word typed is somewhere in it, whatever order and
    whatever case, so "CNSW Bronze" finds "CNSW AC Bronze Medal", which is
    what a reader who remembers some of the words and not the rest is after.
    Choosing a suggestion puts its name in the field, to be changed like
    anything else typed there: the form is also the one a tournament is changed
    with (`edit.feature`), where the tournament's own name is not offered back
    to it.

    Scenario: A name that has every word typed is suggested
      Given "organiser@example.com" has created the tournament "CNSW AC Bronze Medal"
      And the new tournament page is open
      When "CNSW Bronze" is typed as the "Name"
      Then the name "CNSW AC Bronze Medal" is suggested

    Scenario: The words may be typed in any case
      Given "organiser@example.com" has created the tournament "CNSW AC Bronze Medal"
      And the new tournament page is open
      When "bronze cnsw" is typed as the "Name"
      Then the name "CNSW AC Bronze Medal" is suggested

    Scenario: A name that lacks a word typed is not suggested
      Given "organiser@example.com" has created the tournament "CNSW AC Bronze Medal"
      And the new tournament page is open
      When "CNSW Silver" is typed as the "Name"
      Then the name "CNSW AC Bronze Medal" is not suggested

    Scenario: Nothing is suggested before anything is typed
      Given "organiser@example.com" has created the tournament "CNSW AC Bronze Medal"
      When the new tournament page is opened
      Then no name is suggested

    Scenario: A tournament the reader has no part in is suggested
      Given "other@example.com" has an account, confirmed, with the password "correct horse battery staple"
      And "other@example.com" has created the tournament "CNSW AC Bronze Medal"
      And the new tournament page is open
      When "Bronze" is typed as the "Name"
      Then the name "CNSW AC Bronze Medal" is suggested

    Scenario: A tournament of an earlier year is suggested
      Given "organiser@example.com" has created the tournament "CNSW AC Bronze Medal"
      And the tournament "CNSW AC Bronze Medal" starts on "2019-06-06"
      And the new tournament page is open
      When "Bronze" is typed as the "Name"
      Then the name "CNSW AC Bronze Medal" is suggested

    Scenario: A tournament of the other website is not suggested
      Given "organiser@example.com" has created the tournament "CNSW AC Bronze Medal" on the website "gateballscores.com"
      And the new tournament page is open
      When "Bronze" is typed as the "Name"
      Then no name is suggested

    Scenario: A name held by several tournaments is suggested once
      Given "organiser@example.com" has created the tournament "CNSW AC Bronze Medal" starting at "2024-06-06T00:00:00Z" in the sport "ac"
      And "organiser@example.com" has created the tournament "CNSW AC Bronze Medal" starting at "2025-06-06T00:00:00Z" in the sport "ac"
      And the new tournament page is open
      When "Bronze" is typed as the "Name"
      Then 1 name is suggested

    Scenario: Choosing a suggestion puts its name in the field
      Given "organiser@example.com" has created the tournament "CNSW AC Bronze Medal"
      And the new tournament page is open
      And "CNSW Bronze" is typed as the "Name"
      When the name "CNSW AC Bronze Medal" is chosen
      Then "Name" says "CNSW AC Bronze Medal"

    Scenario: A tournament being changed is not offered its own name
      Given "organiser@example.com" has created the tournament "CNSW AC Bronze Medal"
      And "organiser@example.com" has created the tournament "CNSW AC Bronze Medal Plate"
      And the page to edit "CNSW AC Bronze Medal" is open
      When "Bronze" is typed as the "Name"
      Then the name "CNSW AC Bronze Medal" is not suggested
      And the name "CNSW AC Bronze Medal Plate" is suggested

  Rule: The sports and formats are the ones the website offers

    Scenario Outline: Croquet Scores offers its sports in its order
      When the new tournament page is opened
      Then the <which> sport offered is "<sport>"

      Examples:
        | which  | sport               |
        | first  | Association Croquet |
        | second | Golf Croquet        |
        | third  | American 6 Wicket   |
        | fourth | Ricochet            |

    Scenario: Croquet Scores offers no other sport
      When the new tournament page is opened
      Then 4 sports are offered

    Scenario: Gateball Scores asks for no sport
      Given a site served as "gateballscores.com"
      And the reader has signed in as "organiser@example.com" with the password "correct horse battery staple"
      When the new tournament page is opened
      Then the form does not ask for "Sport"

    Scenario: A tournament created on Gateball Scores is a tournament of gateball
      Given a site served as "gateballscores.com"
      And the reader has signed in as "organiser@example.com" with the password "correct horse battery staple"
      And the new tournament page is open
      And "Spring Open" is typed as the "Name"
      And "2026-10-03" is typed as the "Starts"
      And "2026-10-05" is typed as the "Finishes"
      And the country "Fiji" is chosen
      When "Create Tournament" is pressed
      Then the address is "/admin/2026/gb/spring-open"

    Scenario Outline: Croquet Scores offers its formats in its order
      When the new tournament page is opened
      Then the <which> format offered is "<format>"

      Examples:
        | which  | format                       |
        | first  | Standard                     |
        | second | Teams                        |
        | third  | Eire Cup                     |
        | fourth | Interstate Shield            |
        | fifth  | GC World Team Championship   |

    Scenario: Gateball Scores asks for no format
      Given a site served as "gateballscores.com"
      And the reader has signed in as "organiser@example.com" with the password "correct horse battery staple"
      When the new tournament page is opened
      Then the form does not ask for "Format"

    Scenario: A gateball tournament is created in the Standard format
      Given a site served as "gateballscores.com"
      And the reader has signed in as "organiser@example.com" with the password "correct horse battery staple"
      And the new tournament page is open
      And "Spring Open" is typed as the "Name"
      And "2026-10-03" is typed as the "Starts"
      And "2026-10-05" is typed as the "Finishes"
      And the country "Fiji" is chosen
      When "Create Tournament" is pressed
      Then the tournament "Spring Open" is kept in the format "Standard"

  Rule: The countries are offered in groups, the ones most played in first

    The groups and their order are `country_order.feature`'s. A line is drawn
    between them.

    Scenario Outline: The countries most played in are offered first
      When the new tournament page is opened
      Then the <which> country in the form is "<country>"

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
      When the new tournament page is opened
      Then the form's country list has 2 lines drawn in it

  Rule: The options of a list are white on #3b3b3b in the dark theme

    A browser draws the options of a list as it chooses unless it is told how,
    and in the dark theme some drew them in the ink on a light ground: words
    nobody could read (issue 456). In dark every list's options are white on
    #3b3b3b. In light they are the ink on the panel, as they were.

    Scenario: The options of the country list are white on #3b3b3b in dark
      Given a machine that prefers dark
      When the new tournament page is opened
      Then the options of the form's country list are "rgb(255, 255, 255)" on "rgb(59, 59, 59)"

    Scenario: The options of the country list are the ink on the panel in light
      Given a machine that prefers light
      When the new tournament page is opened
      Then the options of the form's country list are "rgb(22, 24, 28)" on "rgb(255, 255, 255)"

  Rule: A region is asked for only where the country has regions

    Scenario: A country with regions asks for one
      Given the new tournament page is open
      When the country "Australia" is chosen
      Then the form asks for "Region"

    Scenario: The regions offered are the country's
      Given the new tournament page is open
      When the country "Australia" is chosen
      Then the region "Victoria" is offered

    Scenario: The regions offered for Spain are its autonomous communities
      Given the new tournament page is open
      When the country "Spain" is chosen
      Then the region "Andalusia" is offered

    Scenario: The provinces of Spain are not offered
      Given the new tournament page is open
      When the country "Spain" is chosen
      Then the region "Seville" is not offered

    Scenario: Catalonia is offered as a region of Spain
      Given the new tournament page is open
      When the country "Spain" is chosen
      Then the region "Catalonia" is offered

    Scenario: A country that is its own one region asks for none
      Given the new tournament page is open
      When the country "Fiji" is chosen
      Then the form does not ask for "Region"

    Scenario: Nothing asks for a region before a country is chosen
      When the new tournament page is opened
      Then the form does not ask for "Region"

    Scenario: No region is chosen to begin with
      Given the new tournament page is open
      When the country "Australia" is chosen
      Then no region is chosen

    Scenario: A tournament with no region chosen is kept in no region
      Given the new tournament page is open
      And "Spring Open" is typed as the "Name"
      And "2026-10-03" is typed as the "Starts"
      And "2026-10-05" is typed as the "Finishes"
      And the country "Australia" is chosen
      When "Create Tournament" is pressed
      Then the tournament "Spring Open" is kept in no region

  Rule: What can be decided for the reader is decided to begin with

    Scenario: The first sport the site offers is chosen to begin with
      When the new tournament page is opened
      Then the sport chosen is "Association Croquet"

    Scenario: The Standard format is chosen to begin with
      When the new tournament page is opened
      Then the format chosen is "Standard"

    Scenario: A new tournament is not national to begin with
      When the new tournament page is opened
      Then "National‑level event" is not ticked

    Scenario: A new tournament is not international to begin with
      When the new tournament page is opened
      Then "International‑level event" is not ticked

    Scenario: Nothing else is filled in to begin with
      When the new tournament page is opened
      Then "Name" is empty

  Rule: The dates begin in the month it is now

    Most tournaments are added in the month they are played in, or close to it,
    so the form begins there rather than at nothing. A date has to be a whole
    date, and the first of the month is the one day that is certain to be in
    it. The month is the reader's own, by their own clock, since it is the
    month they are in that they are adding a tournament for: by the server's
    clock a reader early on the first of a month, in a time zone ahead of the
    server's, would be offered the month before.

    A tournament that finishes where it starts is a one day event, which is the
    least a tournament can be, so the finish begins as the start and keeps
    that company until the reader says otherwise: moving the start moves the
    finish with it, and once the reader has chosen a finish it is theirs. The
    other way would leave a reader who moves the start to the tenth being
    refused for a finish on the first, which they never typed.

    A finish the reader empties is one they have chosen not to have, not one
    they have chosen, so it follows the start again: a finish left empty would
    be refused, which is no more than the reader typing the date they emptied.
    A tournament being changed keeps the finish it has whatever is done to it.

    Emptying the start is not moving it: the reader is about to type another,
    and a finish that went with it would be one more field to type again. So
    the finish stays, and follows the start once there is one. This form is
    the one a tournament is changed with as well, and there the finish is the
    tournament's own from the start (`edit.feature`).

    Scenario: The start is the first of the month it is now
      Given the reader's clock reads "2026-11-04T10:00:00Z"
      When the new tournament page is opened
      Then "Starts" says "2026-11-01"

    Scenario: The start is the first of a month with two digits
      Given the reader's clock reads "2026-12-15T10:00:00Z"
      When the new tournament page is opened
      Then "Starts" says "2026-12-01"

    Scenario: The start is the first of the month it is in the year after
      Given the reader's clock reads "2027-01-15T10:00:00Z"
      When the new tournament page is opened
      Then "Starts" says "2027-01-01"

    Scenario: The start follows the reader's clock
      Given the reader's clock reads "2027-02-20T10:00:00Z"
      When the new tournament page is opened
      Then "Starts" says "2027-02-01"

    Scenario: The server's clock is not the one the start is taken from
      Given the server's clock reads "2026-10-31T10:00:00Z"
      And the reader's clock reads "2026-11-04T10:00:00Z"
      When the new tournament page is opened
      Then "Starts" says "2026-11-01"

    Scenario: The finish is the start to begin with
      Given the reader's clock reads "2026-11-04T10:00:00Z"
      When the new tournament page is opened
      Then "Finishes" says "2026-11-01"

    Scenario: Moving the start moves the finish with it
      Given the reader's clock reads "2026-11-04T10:00:00Z"
      And the server's clock reads "2026-11-04T10:00:00Z"
      And the new tournament page is open
      When "2026-11-10" is typed as the "Starts"
      Then "Finishes" says "2026-11-10"

    Scenario: A finish the reader has chosen stays where it is when the start moves
      Given the reader's clock reads "2026-11-04T10:00:00Z"
      And the server's clock reads "2026-11-04T10:00:00Z"
      And the new tournament page is open
      And "2026-11-12" is typed as the "Finishes"
      When "2026-11-10" is typed as the "Starts"
      Then "Finishes" says "2026-11-12"

    Scenario: A finish the reader emptied follows the start again
      Given the reader's clock reads "2026-11-04T10:00:00Z"
      And the new tournament page is open
      And "2026-11-12" is typed as the "Finishes"
      And "" is typed as the "Finishes"
      When "2026-11-10" is typed as the "Starts"
      Then "Finishes" says "2026-11-10"

    Scenario: Emptying the start leaves the finish where it was
      Given the reader's clock reads "2026-11-04T10:00:00Z"
      And the new tournament page is open
      When "" is typed as the "Starts"
      Then "Finishes" says "2026-11-01"

    Scenario: A start typed again after being emptied moves the finish with it
      Given the reader's clock reads "2026-11-04T10:00:00Z"
      And the new tournament page is open
      And "" is typed as the "Starts"
      When "2026-11-10" is typed as the "Starts"
      Then "Finishes" says "2026-11-10"

    Scenario: A tournament is a name and a country away
      Given the reader's clock reads "2026-11-04T10:00:00Z"
      And the server's clock reads "2026-11-04T10:00:00Z"
      And the new tournament page is open
      And "Spring Open" is typed as the "Name"
      And the country "Fiji" is chosen
      When "Create Tournament" is pressed
      Then the address is "/admin/2026/ac/spring-open"

  Rule: Drawing a level test is asked about only where the format is played by teams

    Only a tournament played by teams has tests, and saying a Standard one
    draws them is refused (`create.feature`), so the form asks only once a
    format played by teams is chosen, ticked to begin with only for the GC
    World Team Championship, which has always drawn them.

    Scenario: The Standard format is not asked about level tests
      When the new tournament page is opened
      Then the form does not ask for "Level tests are drawn"

    Scenario: A format played by teams is asked about level tests
      Given the new tournament page is open
      When the format "Teams" is chosen
      Then the form asks for "Level tests are drawn"

    Scenario: Teams does not draw level tests to begin with
      Given the new tournament page is open
      When the format "Teams" is chosen
      Then "Level tests are drawn" is not ticked

    Scenario: The GC World Team Championship draws level tests to begin with
      Given the new tournament page is open
      When the format "GC World Team Championship" is chosen
      Then "Level tests are drawn" is ticked

    Scenario: A tournament said to draw level tests is created drawing them
      Given the new tournament page is open
      And "Spring Shield" is typed as the "Name"
      And "2026-10-03" is typed as the "Starts"
      And "2026-10-05" is typed as the "Finishes"
      And the format "Teams" is chosen
      And the country "Fiji" is chosen
      And the reader ticks "Level tests are drawn"
      When "Create Tournament" is pressed
      Then the tournament "Spring Shield" is kept drawing a level test

  Rule: The two levels are set apart as optional

    A reader took "National‑level event" for a choice they had to make, because
    it and "International‑level event" were the only things asked of them below
    the subtitle (issue 627). They are enclosed together under a label that
    says an event need be neither.

    Scenario: The national level is enclosed under "Optional"
      When the new tournament page is opened
      Then "National‑level event" is in the group "Optional"

    Scenario: The international level is enclosed under "Optional"
      When the new tournament page is opened
      Then "International‑level event" is in the group "Optional"

    Scenario: The subtitle is not enclosed under "Optional"
      When the new tournament page is opened
      Then "Subtitle" is not in the group "Optional"

  Rule: A tournament may be national, international or neither, but never both

    Scenario: A tournament can be national
      Given the new tournament page is open
      When the reader ticks "National‑level event"
      Then "National‑level event" is ticked

    Scenario: A tournament can be international
      Given the new tournament page is open
      When the reader ticks "International‑level event"
      Then "International‑level event" is ticked

    Scenario: Ticking national unticks international
      Given the new tournament page is open
      And the reader ticks "International‑level event"
      When the reader ticks "National‑level event"
      Then "International‑level event" is not ticked

    Scenario: Ticking international unticks national
      Given the new tournament page is open
      And the reader ticks "National‑level event"
      When the reader ticks "International‑level event"
      Then "National‑level event" is not ticked

    Scenario: Unticking one leaves the other unticked
      Given the new tournament page is open
      And the reader ticks "National‑level event"
      When the reader unticks "National‑level event"
      Then "International‑level event" is not ticked

    Scenario: A tournament that is neither is created as neither
      Given the new tournament page is open
      And "Spring Open" is typed as the "Name"
      And "2026-10-03" is typed as the "Starts"
      And "2026-10-05" is typed as the "Finishes"
      And the country "Fiji" is chosen
      When "Create Tournament" is pressed
      Then the tournament "Spring Open" is kept as not national
      And the tournament "Spring Open" is kept as not international

  Rule: Creating a tournament takes the reader to it

    Scenario: The reader is taken to the tournament they created
      Given the new tournament page is open
      And "Spring Open" is typed as the "Name"
      And "2026-10-03" is typed as the "Starts"
      And "2026-10-05" is typed as the "Finishes"
      And the country "Australia" is chosen
      And the region "Victoria" is chosen
      When "Create Tournament" is pressed
      Then the address is "/admin/2026/ac/spring-open"

    Scenario: The tournament created is listed as one the reader manages
      Given the new tournament page is open
      And "Spring Open" is typed as the "Name"
      And "2026-10-03" is typed as the "Starts"
      And "2026-10-05" is typed as the "Finishes"
      And the country "Australia" is chosen
      And the region "Victoria" is chosen
      And "Create Tournament" is pressed
      When the admin is opened
      Then the tournament "Spring Open" offers "Manage"

    Scenario: A tournament in a country that is its own one region is created
      Given the new tournament page is open
      And "Fiji Open" is typed as the "Name"
      And "2026-10-03" is typed as the "Starts"
      And "2026-10-05" is typed as the "Finishes"
      And the country "Fiji" is chosen
      When "Create Tournament" is pressed
      Then the address is "/admin/2026/ac/fiji-open"

    Scenario: The tournament is played in the sport chosen
      Given the new tournament page is open
      And "Spring Open" is typed as the "Name"
      And "2026-10-03" is typed as the "Starts"
      And "2026-10-05" is typed as the "Finishes"
      And the sport "Golf Croquet" is chosen
      And the country "Fiji" is chosen
      When "Create Tournament" is pressed
      Then the address is "/admin/2026/gc/spring-open"

  Rule: A name that suggests a test is asked about before the tournament is made

    Somebody learning the site often makes a tournament on the real website
    that was only ever a test, and it is then kept and listed for everybody to
    see. The try website is where a reader is sent to make one, since what is
    entered there may be removed at any time (`layout.feature`). So a new
    tournament named with the word "test", "testing", "trial", "fake" or
    "dummy" is not made at once: a modal dialog says so, links to the try
    website, and asks whether to save it here all the same. The words are
    looked for as whole words in any capitals, so "Contest Open" is left alone,
    and only in English, which is what somebody learning the site types.

    Saving it makes the tournament as if nothing had been asked. Cancelling,
    or Escape, makes nothing and leaves the form as it was typed, so that the
    name can be changed. Nothing is asked on a try website, where a test is
    what is wanted, nor of a tournament being changed (`edit.feature`), since
    somebody who has been through a name once chose it.

    Scenario Outline: A tournament named <name> is asked about
      Given the new tournament page is open
      And "<name>" is typed as the "Name"
      And "2026-10-03" is typed as the "Starts"
      And "2026-10-05" is typed as the "Finishes"
      And the country "Fiji" is chosen
      When the form is sent as it is
      Then the modal dialog titled "Is this a test?" is open

      Examples:
        | name             |
        | Test Open        |
        | Testing Cup      |
        | Spring Trial     |
        | Fake Open        |
        | My dummy event   |
        | Spring TEST Open |
        | Open (test)      |

    Scenario Outline: A tournament named <name> is not asked about
      Given the new tournament page is open
      And "<name>" is typed as the "Name"
      And "2026-10-03" is typed as the "Starts"
      And "2026-10-05" is typed as the "Finishes"
      And the country "Fiji" is chosen
      When "Create Tournament" is pressed
      Then the address is "<address>"

      Examples:
        | name         | address                     |
        | Spring Open  | /admin/2026/ac/spring-open  |
        | Contest Open | /admin/2026/ac/contest-open |
        | Attest Cup   | /admin/2026/ac/attest-cup   |
        | Trialist Cup | /admin/2026/ac/trialist-cup |

    Scenario: Asking makes no tournament
      Given the new tournament page is open
      And "Test Open" is typed as the "Name"
      And "2026-10-03" is typed as the "Starts"
      And "2026-10-05" is typed as the "Finishes"
      And the country "Fiji" is chosen
      And the form is sent as it is
      When the admin is opened
      Then the list says there are no tournaments

    Scenario: The dialog says what the try website is for
      Given the new tournament page is open
      And "Test Open" is typed as the "Name"
      When the form is sent as it is
      Then the modal dialog links to "https://try.croquetscores.com"

    Scenario: The link opens in another tab, so that what was typed stays
      Given the new tournament page is open
      And "Test Open" is typed as the "Name"
      When the form is sent as it is
      Then the modal dialog's link opens in another tab

    Scenario: The dialog offers to save, and Cancel
      Given the new tournament page is open
      And "Test Open" is typed as the "Name"
      When the form is sent as it is
      Then the modal dialog's first button is "Save This Tournament"
      And the modal dialog's second button is "Cancel"

    Scenario: Saving makes the tournament
      Given the new tournament page is open
      And "Test Open" is typed as the "Name"
      And "2026-10-03" is typed as the "Starts"
      And "2026-10-05" is typed as the "Finishes"
      And the country "Fiji" is chosen
      And the form is sent as it is
      When "Save This Tournament" is pressed in the modal dialog
      Then the address is "/admin/2026/ac/test-open"

    Scenario: Cancelling makes no tournament
      Given the new tournament page is open
      And "Test Open" is typed as the "Name"
      And "2026-10-03" is typed as the "Starts"
      And "2026-10-05" is typed as the "Finishes"
      And the country "Fiji" is chosen
      And the form is sent as it is
      And "Cancel" is pressed in the modal dialog
      When the admin is opened
      Then the list says there are no tournaments

    Scenario: Cancelling leaves the form as it was typed
      Given the new tournament page is open
      And "Test Open" is typed as the "Name"
      And the form is sent as it is
      When "Cancel" is pressed in the modal dialog
      Then "Name" says "Test Open"

    Scenario: Escape does what Cancel does
      Given the new tournament page is open
      And "Test Open" is typed as the "Name"
      And the form is sent as it is
      When Escape is pressed
      Then no modal dialog is open

    Scenario: Nothing is asked on a try website
      Given a site served as "try.croquetscores.com"
      And the new tournament page is open
      And "Test Open" is typed as the "Name"
      And "2026-10-03" is typed as the "Starts"
      And "2026-10-05" is typed as the "Finishes"
      And the country "Fiji" is chosen
      When "Create Tournament" is pressed
      Then the address is "/admin/2026/ac/test-open"

    Scenario: The dialog is in the reader's language
      Given a browser that asks for "en-XA"
      And the new tournament page is open
      And "Test Open" is typed as the name in the form
      When the form is sent as it is
      Then every word in the question about a test is in the test locale

  Rule: What is refused is said beside the field it is about

    Scenario Outline: A value that breaks a rule is refused beside its field
      Given the new tournament page is open
      And "<name>" is typed as the "Name"
      And "<starts>" is typed as the "Starts"
      And "<finishes>" is typed as the "Finishes"
      And the country "Fiji" is chosen
      When "Create Tournament" is pressed
      Then "<field>" is refused with "<code>"

      Examples:
        | name        | starts     | finishes   | field    | code                             |
        |             | 2026-10-03 | 2026-10-05 | Name     | TournamentName.Missing           |
        | spring open | 2026-10-03 | 2026-10-05 | Name     | TournamentName.AllLowerCase      |
        | Spring Open |            | 2026-10-05 | Starts   | ReadOnlyDate.Unreadable          |
        | Spring Open | 2026-10-03 |            | Finishes | ReadOnlyDate.Unreadable          |
        | Spring Open | 2026-10-05 | 2026-10-03 | Finishes | Tournament.FinishesBeforeStarts  |

    Scenario: A start in the year after next is refused beside the start
      Given the server's clock reads "2026-09-17T09:00:00Z"
      And the new tournament page is open
      And "Spring Open" is typed as the "Name"
      And "2028-01-01" is typed as the "Starts"
      And "2028-01-02" is typed as the "Finishes"
      And the country "Fiji" is chosen
      When "Create Tournament" is pressed
      Then "Starts" is refused with "Tournament.StartsAfterNextYear"

    Scenario: A finish in the year after next is refused beside the finish
      Given the server's clock reads "2026-09-17T09:00:00Z"
      And the new tournament page is open
      And "Spring Open" is typed as the "Name"
      And "2027-12-31" is typed as the "Starts"
      And "2028-01-01" is typed as the "Finishes"
      And the country "Fiji" is chosen
      When "Create Tournament" is pressed
      Then "Finishes" is refused with "Tournament.FinishesAfterNextYear"

    Scenario: A tournament with no country is refused beside the country
      Given the new tournament page is open
      And "Spring Open" is typed as the "Name"
      And "2026-10-03" is typed as the "Starts"
      And "2026-10-05" is typed as the "Finishes"
      When "Create Tournament" is pressed
      Then "Country" is refused with "CreateTournament.NoSuchCountry"

    Scenario: A subtitle longer than a subtitle may be is refused beside it
      Given the new tournament page is open
      And "Spring Open" is typed as the "Name"
      And "2026-10-03" is typed as the "Starts"
      And "2026-10-05" is typed as the "Finishes"
      And the country "Fiji" is chosen
      And 2001 characters are typed as the "Subtitle"
      When "Create Tournament" is pressed
      Then "Subtitle" is refused with "TournamentSubtitle.TooLong"

    Scenario: A refused form keeps what was typed
      Given the new tournament page is open
      And "spring open" is typed as the "Name"
      And "2026-10-03" is typed as the "Starts"
      And "2026-10-05" is typed as the "Finishes"
      And the country "Fiji" is chosen
      When "Create Tournament" is pressed
      Then "Name" still says "spring open"

    Scenario: A refused form stays where it is
      Given the new tournament page is open
      And "spring open" is typed as the "Name"
      And "2026-10-03" is typed as the "Starts"
      And "2026-10-05" is typed as the "Finishes"
      And the country "Fiji" is chosen
      When "Create Tournament" is pressed
      Then the address is "/admin/tournaments/new"

    Scenario: A refused tournament is not kept
      Given the new tournament page is open
      And "spring open" is typed as the "Name"
      And "2026-10-03" is typed as the "Starts"
      And "2026-10-05" is typed as the "Finishes"
      And the country "Fiji" is chosen
      And "Create Tournament" is pressed
      When the admin is opened
      Then the list says there are no tournaments

  Rule: Every word the form says is in the reader's language

    The test locale shows it (`language.feature`). The sports, the formats and
    the countries are among the form's words: each is in a catalogue by its
    code, and the API names them in the reader's language as it offers them,
    so the form shows what it is given. English takes their names from the
    tournament's own, rather than writing each out a second time to drift.

    The countries are listed in order of their names as the reader's language
    has them, since that is the order a reader looks for one in: Germany comes
    after Argentina in English, and before it in Spanish, as Alemania.

    The regions are the one thing on the form left as they are. There are
    hundreds of them, most already named in their own country's language, and
    they are named as they were first recorded, so that what was recorded
    still reads as it did.

    Scenario: The form is in the reader's language
      Given a browser that asks for "en-XA"
      When the new tournament page is opened
      Then every word in the form is in the test locale

    Scenario: A refused form is in the reader's language
      Given a browser that asks for "en-XA"
      And the new tournament page is open
      When the form is sent as it is
      Then the form says what it refused
      And every word in the form is in the test locale

    Scenario: The countries are in order of their names in the reader's language
      Given a browser that asks for "es"
      When the new tournament page is opened
      Then the country "Alemania" is offered before the country "Argentina"

    Scenario: The countries are in order of their names in English
      Given a browser that asks for "en"
      When the new tournament page is opened
      Then the country "Austria" is offered before the country "Germany"

  Rule: The form is laid out for a phone first

    What is read together is side by side, on a phone as much as anywhere:
    when a tournament starts and when it finishes, its format and its sport,
    and its country and the region of it. Where only one of a pair is asked
    for, it has the row to itself.

    Scenario: The start and the finish are on one row
      When the new tournament page is opened
      Then "Starts" and "Finishes" are on the same row

    Scenario: The start comes before the finish
      When the new tournament page is opened
      Then "Starts" is to the left of "Finishes"

    Scenario: The format and the sport are on one row
      When the new tournament page is opened
      Then "Format" and "Sport" are on the same row

    Scenario: The format comes before the sport
      When the new tournament page is opened
      Then "Format" is to the left of "Sport"

    Scenario: The country and its region are on one row
      Given the new tournament page is open
      When the country "Australia" is chosen
      Then "Country" and "Region" are on the same row

    Scenario: The country comes before its region
      Given the new tournament page is open
      When the country "Australia" is chosen
      Then "Country" is to the left of "Region"

    Scenario: The form is no wider than the window
      When the new tournament page is opened
      Then the page is no wider than the window

    Scenario: The button can be pressed with a thumb
      When the new tournament page is opened
      Then "Create Tournament" is at least 44 pixels tall

  Rule: A help icon in the title bar leads to the help for creating a tournament

    The icon is drawn as a dialog's is (`players.feature`), in the title bar,
    and opens the help in another tab so that what was typed is kept. A
    tournament played by teams has a guide of its own, so which guide it leads
    to follows the format chosen.

    Scenario: The help icon is called Help
      When the new tournament page is opened
      Then the page has a help icon called "Help"

    Scenario: The help icon is in the title bar
      When the new tournament page is opened
      Then the page's help icon is level with the page's title

    Scenario: The help icon opens another tab
      When the new tournament page is opened
      Then the page's help icon opens another tab

    Scenario: The help icon leads to the guide for a Standard tournament
      When the new tournament page is opened
      Then the page's help icon leads to "/help/tournament-managers/standard-tournament/creating-a-tournament"

    Scenario: The help icon leads to the guide for a tournament played by teams once that format is chosen
      Given the new tournament page is open
      When the format "Teams" is chosen
      Then the page's help icon leads to "/help/tournament-managers/teams-tournament/creating-a-tournament"
