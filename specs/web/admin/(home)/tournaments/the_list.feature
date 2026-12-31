@browser @postgres
Feature: The admin lists the reader's tournaments

  The admin's front door is a list of the tournaments the reader has a part
  in: those they manage and those they score. It is where a manager goes to
  get at a tournament they are running and a scorer goes to get at the scores
  they are entering, so it shows nobody else's, even where they are public.
  Only a reader who is signed in has tournaments to list, so one who is not is
  sent to sign in first, and brought back once they have, as every page of an
  account's own is (`profile.feature`).

  The list is of the website it is read on. A reader on Gateball Scores is
  there for gateball, and a tournament they run on Croquet Scores is found by
  going there.

  A reader cannot both manage and score a tournament: a manager is not made a
  scorer, and a scorer made a manager stops being one (`add_scorer.feature`,
  `add_manager.feature`). So each row offers what one part allows, never a mix
  of both. What a manager does to a tournament and what a scorer does are
  both done from the tournament's own page in the admin, so Manage and Scores
  go where its name does, and Edit goes to the page that edits it.

  The list is of one year at a time, because a club that has run the same
  tournaments for years would otherwise be scrolling past every one of them to
  find this season's. It starts at this year, by the reader's own clock, since
  that is the year a reader is nearly always after. A year chosen is in the
  address, /admin/2025, so that it can be linked to and the browser's back
  button goes back to the year before. The admin's front door, /admin/, stays
  where it is and lists this year. A tournament belongs to the year it starts
  in, which is also the year in its address, so one that runs over the new
  year is found where its address says it is.

  A reader whose account administers the site may do to every tournament
  what its managers may (`administrators.feature`), so the list is of every
  tournament on the website, each offering what a manager is offered, and the
  years are those any tournament on the website is in.

  The years to choose from are in the secondary navigation, and are the years
  the reader has a tournament in on this website, newest first. Finding them
  from each tournament's events would mean reading every tournament there is,
  so they are kept by a projection as tournaments are created and changed,
  along with the list itself (`read_models/tournaments_by_account.feature`).

  Every word the list says is in the reader's language, as the rest of the
  admin's is (`admin.feature`), and so are the dates, whose months the browser
  names in the language the page is in.

  The admin draws the list itself, so every scenario here runs scripts. It is
  laid out for a phone first, and so the scenarios are read on a phone's
  width.

  Background:
    Given a viewport 375 pixels wide
    And a browser that runs scripts
    And the reader's clock says "2026-09-26"
    And a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, with the password "correct horse battery staple"
    And the reader has signed in as "organiser@example.com" with the password "correct horse battery staple"

  Rule: Only a reader signed in sees the list

    Scenario: A reader not signed in is sent to sign in first
      Given the reader has signed out
      When the admin is opened
      Then the sign in page is shown

    Scenario: A reader not signed in is sent to sign in first from any year
      Given the reader has signed out
      When the admin for 2025 is opened
      Then the sign in page is shown

    Scenario: A reader who signs in from there is brought back to the year they asked for
      Given the reader has signed out
      And the admin for 2025 is open
      When the reader signs in as "organiser@example.com" with the password "correct horse battery staple"
      Then the address is "/admin/2025"

  Rule: A new tournament is started from above the list

    Any reader who is signed in can create a tournament, and becomes its first
    manager (`create_tournament.feature`), so every one of them is offered to,
    whatever year is chosen and whether or not it has tournaments in it. It is
    above the tournaments rather than beneath them, where a long list would
    push it off a phone's screen.

    Scenario: The list offers a new tournament
      When the admin is opened
      Then the list offers "New Tournament"

    Scenario: A new tournament is offered above the tournaments
      Given "organiser@example.com" has created the tournament "Spring Open"
      When the admin is opened
      Then "New Tournament" is above the tournaments

    Scenario: A new tournament is offered in a year with no tournaments
      When the admin for 2025 is opened
      Then the list offers "New Tournament"

    Scenario: A new tournament is offered to a reader who only scores
      Given "other@example.com" has an account, confirmed
      And "other@example.com" has created the tournament "Autumn Open"
      And "other@example.com" has made "organiser@example.com" a scorer of "Autumn Open"
      When the admin is opened
      Then the list offers "New Tournament"

    Scenario: A new tournament is started on a page of its own
      Given the admin is open
      When "New Tournament" is pressed
      Then the address is "/admin/tournaments/new"

    Scenario: A new tournament can be asked for with a thumb
      When the admin is opened
      Then "New Tournament" is at least 44 pixels tall

  Rule: The list is of the tournaments the reader manages or scores

    Scenario: A tournament the reader manages is listed
      Given "organiser@example.com" has created the tournament "Spring Open"
      When the admin is opened
      Then the tournament "Spring Open" is listed

    Scenario: A tournament the reader scores is listed
      Given "other@example.com" has an account, confirmed
      And "other@example.com" has created the tournament "Autumn Open"
      And "other@example.com" has made "organiser@example.com" a scorer of "Autumn Open"
      When the admin is opened
      Then the tournament "Autumn Open" is listed

    Scenario: A tournament the reader has no part in is not listed
      Given "other@example.com" has an account, confirmed
      And "other@example.com" has created the tournament "Autumn Open"
      When the admin is opened
      Then the tournament "Autumn Open" is not listed

    Scenario: A tournament the reader has archived is listed
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the admin is opened
      Then the tournament "Spring Open" is listed

  Rule: A national or international tournament is bold along its whole row

    A reader scanning the admin's list is mostly after the tournaments that matter beyond
    one club, so the row of a national or an international tournament is set
    in bold, every column of it, and an ordinary tournament's is not. The two
    are told apart by what the tournament's organiser ticked
    (`new.feature`), and not by its name.

    Scenario: A national tournament's row is bold
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" is national
      When the admin is opened
      Then the tournament "Spring Open" is listed in bold

    Scenario: An international tournament's row is bold
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" is international
      When the admin is opened
      Then the tournament "Spring Open" is listed in bold

    Scenario: A tournament that is neither is not bold
      Given "organiser@example.com" has created the tournament "Spring Open"
      When the admin is opened
      Then the tournament "Spring Open" is not listed in bold

    Scenario: A national tournament's buttons keep their own weight
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" is national
      When the admin is opened
      Then the buttons of the tournament "Spring Open" are not bold

  Rule: The list is of the website it is read on

    Scenario: A tournament on this website is listed
      Given "organiser@example.com" has created the tournament "Spring Open" on the website "croquetscores.com"
      When the admin is opened
      Then the tournament "Spring Open" is listed

    Scenario: A tournament on another website is not listed
      Given "organiser@example.com" has created the tournament "Spring Open" on the website "gateballscores.com"
      When the admin is opened
      Then the tournament "Spring Open" is not listed

  Rule: The newest tournament comes first, and archived ones come last

    Tournaments that start on the same day are listed by name, so that the
    order does not change from one visit to the next.

    Scenario: The tournament that starts latest is first
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-03-07"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" starts on "2026-10-03"
      When the admin is opened
      Then the first tournament is "Autumn Open"
      And the second tournament is "Spring Open"

    Scenario: Tournaments that start on the same day are listed by name
      Given "organiser@example.com" has created the tournament "Bowl"
      And the tournament "Bowl" starts on "2026-10-03"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" starts on "2026-10-03"
      When the admin is opened
      Then the first tournament is "Autumn Open"
      And the second tournament is "Bowl"

    Scenario: An archived tournament comes after one that starts before it
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-03-07"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" starts on "2026-10-03"
      And "organiser@example.com" has archived the tournament "Autumn Open"
      When the admin is opened
      Then the first tournament is "Spring Open"
      And the second tournament is "Autumn Open"

    Scenario: Archived tournaments are in the same order among themselves
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-03-07"
      And "organiser@example.com" has archived the tournament "Spring Open"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" starts on "2026-10-03"
      And "organiser@example.com" has archived the tournament "Autumn Open"
      When the admin is opened
      Then the first tournament is "Autumn Open"
      And the second tournament is "Spring Open"

  Rule: Each tournament is dated by the days it runs

    The month is said once where both days are in it, so that the dates take
    as little of a phone's width as they can. A tournament of one day is dated
    by that day alone.

    Scenario Outline: A tournament is dated from its start to its finish
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "<starts>"
      And the tournament "Spring Open" finishes on "<finishes>"
      And the admin is open
      When the year <year> is chosen
      Then the tournament "Spring Open" is dated "<dated>"

      Examples:
        | starts     | finishes   | year | dated         |
        | 2026-10-03 | 2026-10-05 | 2026 | 03-05 Oct     |
        | 2026-09-29 | 2026-10-02 | 2026 | 29 Sep-02 Oct |
        | 2025-12-30 | 2026-01-02 | 2025 | 30 Dec-02 Jan |
        | 2026-10-03 | 2026-10-03 | 2026 | 03 Oct        |

    Scenario: An archived tournament is dated as any other is
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-10-03"
      And the tournament "Spring Open" finishes on "2026-10-05"
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the admin is opened
      Then the tournament "Spring Open" is dated "03-05 Oct"

    Scenario: The month is named in the reader's language
      Given a browser that asks for "es"
      And "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-10-03"
      And the tournament "Spring Open" finishes on "2026-10-05"
      When the admin is opened
      Then the tournament "Spring Open" is dated "03-05 oct"

  Rule: A tournament's name leads to it

    Scenario: The name of a tournament leads to it in the admin
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-10-03"
      And the tournament "Spring Open" is for the sport "ac"
      And the admin is open
      When the name "Spring Open" is pressed
      Then the address is "/admin/2026/ac/spring-open"

    Scenario: The name of an archived tournament leads to it in the admin
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-10-03"
      And the tournament "Spring Open" is for the sport "ac"
      And "organiser@example.com" has archived the tournament "Spring Open"
      And the admin is open
      When the name "Spring Open" is pressed
      Then the address is "/admin/2026/ac/spring-open"

    Scenario: The name of a tournament the reader scores leads to it in the admin
      Given "other@example.com" has an account, confirmed
      And "other@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" starts on "2026-10-03"
      And the tournament "Autumn Open" is for the sport "ac"
      And "other@example.com" has made "organiser@example.com" a scorer of "Autumn Open"
      And the admin is open
      When the name "Autumn Open" is pressed
      Then the address is "/admin/2026/ac/autumn-open"

  Rule: What a tournament offers is what the reader's part in it allows

    Scenario Outline: A tournament the reader manages offers what a manager does
      Given "organiser@example.com" has created the tournament "Spring Open"
      When the admin is opened
      Then the tournament "Spring Open" offers "<option>"

      Examples:
        | option  |
        | Manage  |
        | Edit    |
        | Archive |

    Scenario: A tournament the reader manages does not offer scores
      Given "organiser@example.com" has created the tournament "Spring Open"
      When the admin is opened
      Then the tournament "Spring Open" does not offer "Scores"

    Scenario: A tournament the reader scores offers scores
      Given "other@example.com" has an account, confirmed
      And "other@example.com" has created the tournament "Autumn Open"
      And "other@example.com" has made "organiser@example.com" a scorer of "Autumn Open"
      When the admin is opened
      Then the tournament "Autumn Open" offers "Scores"

    Scenario Outline: A tournament the reader scores offers nothing a manager is offered
      Given "other@example.com" has an account, confirmed
      And "other@example.com" has created the tournament "Autumn Open"
      And "other@example.com" has made "organiser@example.com" a scorer of "Autumn Open"
      When the admin is opened
      Then the tournament "Autumn Open" does not offer "<option>"

      Examples:
        | option  |
        | Manage  |
        | Edit    |
        | Archive |

  Rule: Manage and Scores lead to the tournament, and Edit to editing it

    Scenario: Manage leads to the tournament in the admin
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-10-03"
      And the tournament "Spring Open" is for the sport "ac"
      And the admin is open
      When "Manage" is pressed for the tournament "Spring Open"
      Then the address is "/admin/2026/ac/spring-open"

    Scenario: Edit leads to editing the tournament in the admin
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-10-03"
      And the tournament "Spring Open" is for the sport "ac"
      And the admin is open
      When "Edit" is pressed for the tournament "Spring Open"
      Then the address is "/admin/2026/ac/spring-open/edit"

    Scenario: Scores leads to the tournament in the admin
      Given "other@example.com" has an account, confirmed
      And "other@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" starts on "2026-10-03"
      And the tournament "Autumn Open" is for the sport "ac"
      And "other@example.com" has made "organiser@example.com" a scorer of "Autumn Open"
      And the admin is open
      When "Scores" is pressed for the tournament "Autumn Open"
      Then the address is "/admin/2026/ac/autumn-open"

  Rule: An archived tournament is struck through, and offers only to restore it

    An archived tournament is set aside rather than gone (`archive.feature`),
    so it is still listed, but struck through so that it is not mistaken for
    one being run. A line through a name is not read out, so the row says in
    words that it is archived as well, for a reader who is listening rather
    than looking. Nothing is done with an archived tournament until it is
    restored, so restoring it is all a manager is offered, and a scorer is
    offered nothing.

    Scenario: An archived tournament is struck through
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the admin is opened
      Then the tournament "Spring Open" is struck through

    Scenario: A tournament that is not archived is not struck through
      Given "organiser@example.com" has created the tournament "Spring Open"
      When the admin is opened
      Then the tournament "Spring Open" is not struck through

    Scenario: An archived tournament is said to be archived to a screen reader
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the admin is opened
      Then the tournament "Spring Open" is announced as archived

    Scenario: A tournament that is not archived is not said to be archived
      Given "organiser@example.com" has created the tournament "Spring Open"
      When the admin is opened
      Then the tournament "Spring Open" is not announced as archived

    Scenario: An archived tournament the reader manages offers to restore it
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the admin is opened
      Then the tournament "Spring Open" offers "Restore"

    Scenario Outline: An archived tournament the reader manages offers nothing else
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the admin is opened
      Then the tournament "Spring Open" does not offer "<option>"

      Examples:
        | option  |
        | Manage  |
        | Edit    |
        | Archive |
        | Scores  |

    Scenario: A tournament that is not archived does not offer to restore it
      Given "organiser@example.com" has created the tournament "Spring Open"
      When the admin is opened
      Then the tournament "Spring Open" does not offer "Restore"

    Scenario Outline: An archived tournament the reader scores offers nothing
      Given "other@example.com" has an account, confirmed
      And "other@example.com" has created the tournament "Autumn Open"
      And "other@example.com" has made "organiser@example.com" a scorer of "Autumn Open"
      And "other@example.com" has archived the tournament "Autumn Open"
      When the admin is opened
      Then the tournament "Autumn Open" does not offer "<option>"

      Examples:
        | option  |
        | Scores  |
        | Restore |

  Rule: A tournament is archived and restored from the list

    Archiving is undone by restoring, and restoring by archiving, so neither
    asks the reader to confirm: a question before something that can be put
    back in one press is a question the reader learns to press through.

    Scenario: Archiving a tournament strikes it through
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the admin is open
      When "Archive" is pressed for the tournament "Spring Open"
      Then the tournament "Spring Open" is struck through

    Scenario: Archiving a tournament moves it after the others
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-03-07"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" starts on "2026-10-03"
      And the admin is open
      When "Archive" is pressed for the tournament "Autumn Open"
      Then the first tournament is "Spring Open"
      And the second tournament is "Autumn Open"

    Scenario: A tournament archived from the list is kept archived
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the admin is open
      And "Archive" is pressed for the tournament "Spring Open"
      When the admin is opened
      Then the tournament "Spring Open" is struck through

    Scenario: Restoring a tournament takes the line through it away
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has archived the tournament "Spring Open"
      And the admin is open
      When "Restore" is pressed for the tournament "Spring Open"
      Then the tournament "Spring Open" is not struck through

    Scenario: Restoring a tournament puts it back in its place
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-03-07"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" starts on "2026-10-03"
      And "organiser@example.com" has archived the tournament "Autumn Open"
      And the admin is open
      When "Restore" is pressed for the tournament "Autumn Open"
      Then the first tournament is "Autumn Open"
      And the second tournament is "Spring Open"

    Scenario: A tournament restored from the list is kept restored
      Given "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has archived the tournament "Spring Open"
      And the admin is open
      And "Restore" is pressed for the tournament "Spring Open"
      When the admin is opened
      Then the tournament "Spring Open" is not struck through

  Rule: Nothing more is done to a tournament until the list says what was done

    A press is passed over while the one before it is being done, as it is for
    a competition (`competitions_tab.feature`), so that a button pressed twice
    by mistake asks once.

    Background:
      Given "organiser@example.com" has created the tournament "Spring Open"
      And the admin is open

    Scenario: Archive pressed twice asks once
      When "Archive" is pressed twice at once for the tournament "Spring Open"
      Then the tournament "Spring Open" is struck through
      And the site was asked for one change

    Scenario: A button works again once the list says what was done
      Given "Archive" is pressed for the tournament "Spring Open"
      When "Restore" is pressed for the tournament "Spring Open"
      Then the tournament "Spring Open" is not struck through
