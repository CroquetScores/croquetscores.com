@browser @postgres
Feature: The competitions tab of a tournament's page

  The Competitions tab is where a manager sees a tournament's competitions,
  puts them in order, archives the ones they no longer want and restores the
  ones they do (`view.feature`). It lists them as the tournament orders them
  (`competitions_of_tournament.feature`).

  The competitions in use come first, in the tournament's order. Each says its
  name and its kind — a block, a knockout or a Swiss — and offers Edit, View,
  Up, Down and Archive. The archived ones come after them, under a heading of
  their own, since they are out of the way rather than gone. Each says its
  name and its kind, and offers Restore alone: an archived competition can
  only be restored (`archive_competition.feature`).

  A competition's name and View both lead to its own page, beneath the
  tournament's, at /admin/{year}/{sport}/{slug}/competitions/{competition slug}
  (`view.feature` under `competitions/{competition-slug}`).

  Up and Down are shown as arrows pointing up and down, and are named "Up" and
  "Down" for a reader who cannot see them. They come last of what a row offers,
  so that they are in the same place on every row.

  Up and Down move a competition one place among those in use, putting it just
  before the one above it or just after the one below
  (`move_competition.feature`). The first is not offered Up and the last is not
  offered Down, since there is nowhere for it to go, so a single competition
  is offered neither. Archive moves a competition to the archived ones, last,
  and Restore puts it back among those in use, after those that stayed there
  (`archive_competition.feature`, `restore_competition.feature`). None of the
  three asks first: each is undone by pressing the other way, and a question
  before something that can be put back is a question the reader learns to
  press through. Whatever is pressed, the list is asked for again, so that it
  says what the competitions are now rather than what was pressed.

  Moving a competition several places with Up and Down is a press for each
  place, each made once the list says what the last one did, so a competition in use can also be dragged into another place
  among those in use, with a mouse or a finger, by a handle at the start of
  its row, as a competition's player can (`{competition_slug}/view/tabs/players/`).
  Letting go puts it in the place of the row it was let go on, in one move,
  made as Up and Down are made (`move_competition.feature`), and the list is
  asked for again. Only the handle drags, since the rest of a row is pressed
  for what it offers and, on a phone, swiped to scroll the page. A drag let
  go where it began, or given up with Escape, moves nothing, and none asks
  first, since it is undone by dragging back. The archived competitions are
  not places to be put in, so a competition dragged past the last of those
  in use is put last of them. The handle is offered where Up and Down are,
  on every row of those in use, the first and the last included, and not on
  a lone competition, which has nowhere to go.

  A scorer sees the tab too, as the one tab they are offered (`view.feature`),
  to find the competition whose scores they are entering. They are shown the
  competitions in use alone, in the tournament's order, each with its name,
  its kind and View, and nothing else, and none can be dragged: putting
  competitions in order, archiving and restoring them are the managers' to do,
  and an archived competition has no scores to enter
  (`competitions_of_tournament.feature`). So a scorer's tab has no archived
  competitions and no heading for them.

  Every competition in use is offered Archive, whether or not it has games,
  which are kept with it and come back when it is restored
  (`archive_competition.feature`).

  A competition is added in the competition dialog, from Add Competition
  above the list, where a long list does not push it off a phone's screen
  (`modal_dialogs/competition/`). Whenever the dialog adds one, the list is asked for
  again, so that it says what the competitions are now. A competition in use
  is changed in the same dialog, from Edit, which comes before View so that
  what is done to a competition is offered ahead of going to it; whenever the
  dialog keeps a change, the list is asked for again too. Adding and changing
  are the managers' to do, as putting in order and archiving are, so a scorer
  is offered neither Add Competition nor Edit.

  The tab has no address of its own (`view.feature`), so a scenario opens the
  tournament's page and chooses the tab, which is what opening the
  competitions of a tournament does.

  Background:
    Given a viewport 375 pixels wide
    And a browser that runs scripts
    And a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, with the password "correct horse battery staple"
    And the reader has signed in as "organiser@example.com" with the password "correct horse battery staple"
    And "organiser@example.com" has created the tournament "Spring Open"
    And the tournament "Spring Open" starts on "2026-10-03"
    And the tournament "Spring Open" is for the sport "ac"

  Rule: The competitions in use are listed in the tournament's order

    Scenario: A competition is listed
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      When the competitions of "Spring Open" are opened
      Then the competition "Block A" is listed

    Scenario: The competitions are in the tournament's order
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And "organiser@example.com" has moved the competition "Block B" in "Spring Open" up
      When the competitions of "Spring Open" are opened
      Then the first competition listed is "Block B"

    Scenario Outline: A competition says its kind
      Given "organiser@example.com" has added the <kind> "Final Stage" to "Spring Open"
      When the competitions of "Spring Open" are opened
      Then the competition "Final Stage" is said to be a "<said>"

      Examples:
        | kind     | said     |
        | block    | Block    |
        | knockout | Knockout |
        | Swiss    | Swiss    |

    Scenario: A tournament with no competitions says so
      When the competitions of "Spring Open" are opened
      Then the tab says there are no competitions

  Rule: Add Competition opens the competition dialog

    Scenario: The tab offers Add Competition
      When the competitions of "Spring Open" are opened
      Then the tab offers "Add Competition"

    Scenario: Add Competition is above the competitions
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      When the competitions of "Spring Open" are opened
      Then "Add Competition" is above the competitions

    Scenario: Add Competition opens the dialog to add a competition
      Given the competitions of "Spring Open" are open
      When "Add Competition" is pressed
      Then the competition dialog is titled "Add Competition"

    Scenario: A competition added in the dialog is listed
      Given the competitions of "Spring Open" are open
      And "Add Competition" is pressed
      And "Block A" is typed as the "Name"
      When "Add" is pressed
      Then the competition "Block A" is listed

    Scenario: A competition added in the dialog no longer leaves the tab saying there are none
      Given the competitions of "Spring Open" are open
      And "Add Competition" is pressed
      And "Block A" is typed as the "Name"
      When "Add" is pressed
      Then the tab does not say there are no competitions

    Scenario: A competition added in the dialog is listed last
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      And "Add Competition" is pressed
      And "Block B" is typed as the "Name"
      When "Add" is pressed
      Then the competition "Block B" is listed after "Block A"

  Rule: The archived competitions are listed after those in use

    Scenario: An archived competition is listed among the archived
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has archived the competition "Block A" in "Spring Open"
      When the competitions of "Spring Open" are opened
      Then the competition "Block A (1)" is listed among the archived

    Scenario: An archived competition is not listed among those in use
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has archived the competition "Block A" in "Spring Open"
      When the competitions of "Spring Open" are opened
      Then the competition "Block A (1)" is not listed among those in use

    Scenario: The archived competitions come after those in use
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And "organiser@example.com" has archived the competition "Block A" in "Spring Open"
      When the competitions of "Spring Open" are opened
      Then the competition "Block A (1)" is listed after "Block B"

    Scenario: The archived competitions are under a heading of their own
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has archived the competition "Block A" in "Spring Open"
      When the competitions of "Spring Open" are opened
      Then the archived competitions are headed "Archived competitions"

    Scenario: No heading for the archived is shown where none is archived
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      When the competitions of "Spring Open" are opened
      Then no heading for the archived competitions is shown

    Scenario: An archived competition says its kind
      Given "organiser@example.com" has added the knockout "Final Stage" to "Spring Open"
      And "organiser@example.com" has archived the competition "Final Stage" in "Spring Open"
      When the competitions of "Spring Open" are opened
      Then the competition "Final Stage (1)" is said to be a "Knockout"

  Rule: What a competition offers is what it can have done to it

    Scenario Outline: A competition in use offers what can be done to it
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And "organiser@example.com" has added the block "Block C" to "Spring Open"
      When the competitions of "Spring Open" are opened
      Then the competition "Block B" offers "<option>"

      Examples:
        | option  |
        | Edit    |
        | View    |
        | Up      |
        | Down    |
        | Archive |

    Scenario: Edit comes before View
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      When the competitions of "Spring Open" are opened
      Then "Edit" on the competition "Block A" comes before "View"

    Scenario: A competition in use does not offer to restore it
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      When the competitions of "Spring Open" are opened
      Then the competition "Block A" does not offer "Restore"

    Scenario: The first competition does not offer Up
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      When the competitions of "Spring Open" are opened
      Then the competition "Block A" does not offer "Up"

    Scenario: The last competition does not offer Down
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      When the competitions of "Spring Open" are opened
      Then the competition "Block B" does not offer "Down"

    Scenario: The last in use does not offer Down though an archived one comes after it
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And "organiser@example.com" has archived the competition "Block B" in "Spring Open"
      When the competitions of "Spring Open" are opened
      Then the competition "Block A" does not offer "Down"

    Scenario: An archived competition offers to restore it
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has archived the competition "Block A" in "Spring Open"
      When the competitions of "Spring Open" are opened
      Then the competition "Block A (1)" offers "Restore"

    Scenario Outline: An archived competition offers nothing else
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And "organiser@example.com" has added the block "Block C" to "Spring Open"
      And "organiser@example.com" has archived the competition "Block B" in "Spring Open"
      When the competitions of "Spring Open" are opened
      Then the competition "Block B (1)" does not offer "<option>"

      Examples:
        | option  |
        | Edit    |
        | View    |
        | Up      |
        | Down    |
        | Archive |

  Rule: A competition's name and View lead to its page

    Scenario: The name of a competition leads to its page
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      When the competitions of "Spring Open" are opened
      Then the name of the competition "Block A" leads to "/admin/2026/ac/spring-open/competitions/block-a"

    Scenario: View leads to the competition's page
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      When the competitions of "Spring Open" are opened
      Then "View" on the competition "Block A" leads to "/admin/2026/ac/spring-open/competitions/block-a"

    Scenario: The name of an archived competition leads to its page
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has archived the competition "Block A" in "Spring Open"
      When the competitions of "Spring Open" are opened
      Then the name of the competition "Block A (1)" leads to "/admin/2026/ac/spring-open/competitions/block-a"

  Rule: Up and Down move a competition a place

    Scenario: Up moves a competition before the one above it
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And the competitions of "Spring Open" are open
      When "Up" is pressed on the competition "Block B"
      Then the first competition listed is "Block B"

    Scenario: Down moves a competition after the one below it
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And the competitions of "Spring Open" are open
      When "Down" is pressed on the competition "Block A"
      Then the first competition listed is "Block B"

    Scenario: A competition moved is kept in its new place
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And the competitions of "Spring Open" are open
      And "Up" is pressed on the competition "Block B"
      When the competitions of "Spring Open" are opened
      Then the first competition listed is "Block B"

    Scenario: A competition moved to the top no longer offers Up
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And the competitions of "Spring Open" are open
      When "Up" is pressed on the competition "Block B"
      Then the competition "Block B" does not offer "Up"

  Rule: A competition dragged is put in the place it is let go in

    Background:
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And "organiser@example.com" has added the block "Block C" to "Spring Open"

    Scenario: A competition dragged up comes where it was let go
      Given the competitions of "Spring Open" are open
      When the competition "Block C" is dragged into the place of the first competition listed
      Then the first competition listed is "Block C"

    Scenario: A competition dragged down comes where it was let go
      Given the competitions of "Spring Open" are open
      When the competition "Block A" is dragged into the place of the third competition listed
      Then the third competition listed is "Block A"

    Scenario: The competitions passed over keep their order
      Given the competitions of "Spring Open" are open
      When the competition "Block C" is dragged into the place of the first competition listed
      Then the second competition listed is "Block A"

    Scenario: A competition dragged with a finger comes where it was let go
      Given the competitions of "Spring Open" are open
      When a finger drags the competition "Block C" into the place of the first competition listed
      Then the first competition listed is "Block C"

    Scenario: A competition dragged is kept in its new place
      Given the competitions of "Spring Open" are open
      And the competition "Block C" is dragged into the place of the first competition listed
      When the competitions of "Spring Open" are opened
      Then the first competition listed is "Block C"

    Scenario: A competition let go where it began stays there
      Given the competitions of "Spring Open" are open
      When the competition "Block A" is dragged into the place of the first competition listed
      Then the first competition listed is "Block A"

    Scenario: A drag given up with Escape moves nothing
      Given the competitions of "Spring Open" are open
      And the competition "Block B" is held in the place of the first competition listed
      When Escape is pressed
      And the competition is let go
      Then the first competition listed is "Block A"

    Scenario: Dragging does not ask first
      Given the competitions of "Spring Open" are open
      When the competition "Block B" is dragged into the place of the first competition listed
      Then no modal dialog is open

  Rule: The archived competitions are not places to be dragged into

    The tab lists the archived competitions after those in use, whatever
    their order, and the place a competition is put in counts those in use
    alone (`move_competition.feature`). Block B is archived before Block C
    and Block D are added, so that by order it lies between Block A and them.

    Background:
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And "organiser@example.com" has archived the competition "Block B" in "Spring Open"
      And "organiser@example.com" has added the block "Block C" to "Spring Open"
      And "organiser@example.com" has added the block "Block D" to "Spring Open"

    Scenario: A competition dragged past an archived one comes where it was let go
      Given the competitions of "Spring Open" are open
      When the competition "Block D" is dragged into the place of the first competition listed
      Then the first competition listed is "Block D"

    Scenario: A competition dragged down past an archived one comes after the one let go on
      Given the competitions of "Spring Open" are open
      When the competition "Block A" is dragged into the place of the second competition listed
      Then the second competition listed is "Block A"

    Scenario: A competition dragged onto the archived competitions is put last of those in use
      Given the competitions of "Spring Open" are open
      When the competition "Block A" is dragged onto the archived competitions
      Then the third competition listed is "Block A"

    Scenario: A competition dragged onto the archived competitions is not archived
      Given the competitions of "Spring Open" are open
      When the competition "Block A" is dragged onto the archived competitions
      Then the competition "Block A" is not listed among the archived

  Rule: Only a competition that can be moved can be dragged

    Scenario Outline: The first and the last of those in use can be dragged
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      When the competitions of "Spring Open" are opened
      Then the competition "<competition>" can be dragged

      Examples:
        | competition |
        | Block A     |
        | Block B     |

    Scenario: An archived competition cannot be dragged
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And "organiser@example.com" has added the block "Block C" to "Spring Open"
      And "organiser@example.com" has archived the competition "Block B" in "Spring Open"
      When the competitions of "Spring Open" are opened
      Then the competition "Block B (1)" cannot be dragged

    Scenario: A lone competition cannot be dragged
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      When the competitions of "Spring Open" are opened
      Then the competition "Block A" cannot be dragged

  Rule: Dragging is for a pointer, and Up and Down are for the keyboard

    As on a competition's Players tab (`{competition_slug}/view/tabs/players/`),
    dragging is a quicker way to do what Up and Down already do, and they
    stay as the way of doing it without dragging that WCAG 2.2 asks of
    anything dragged (2.5.7, Dragging Movements). So the handle is not read
    out, nor reached from the keyboard, and says what it does to a reader who
    points at it, in the reader's language.

    Background:
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has added the block "Block B" to "Spring Open"

    Scenario: The handle is not read out
      When the competitions of "Spring Open" are opened
      Then the handle to drag the competition "Block A" is hidden from a reader who cannot see it

    Scenario: The handle is not reached from the keyboard
      When the competitions of "Spring Open" are opened
      Then the handle to drag the competition "Block A" cannot be reached from the keyboard

    Scenario: The handle says what it does to a reader who points at it
      When the competitions of "Spring Open" are opened
      Then the handle to drag the competition "Block A" says "Drag to put this competition in another place" when pointed at

  Rule: Archive and Restore move a competition between those in use and the archived

    Scenario: Archiving a competition lists it among the archived
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      When "Archive" is pressed on the competition "Block A"
      Then the competition "Block A (1)" is listed among the archived

    Scenario: A competition archived from the tab is kept archived
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      And "Archive" is pressed on the competition "Block A"
      When the competitions of "Spring Open" are opened
      Then the competition "Block A (1)" is listed among the archived

    Scenario: Restoring a competition lists it among those in use
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has archived the competition "Block A" in "Spring Open"
      And the competitions of "Spring Open" are open
      When "Restore" is pressed on the competition "Block A (1)"
      Then the competition "Block A (1)" is not listed among the archived

    Scenario: A restored competition comes after those that stayed in use
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And "organiser@example.com" has archived the competition "Block A" in "Spring Open"
      And the competitions of "Spring Open" are open
      When "Restore" is pressed on the competition "Block A (1)"
      Then the competition "Block A (1)" is listed after "Block B"

    Scenario: A competition restored from the tab is kept restored
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has archived the competition "Block A" in "Spring Open"
      And the competitions of "Spring Open" are open
      And "Restore" is pressed on the competition "Block A (1)"
      When the competitions of "Spring Open" are opened
      Then the competition "Block A (1)" is not listed among the archived

  Rule: An archive the tournament refuses is said above the list

    A knockout whose losers another in use takes is not archived until that one
    is (`archive_competition.feature`), and the tab says why by the refusal's
    code, in the reader's language, rather than leaving the list as it was.

    Background:
      Given the knockout is to have a draw of 8 places
      And "organiser@example.com" has added the knockout "Main Event" to "Spring Open"
      And "organiser@example.com" has added the losers knockout "Plate" to "Spring Open" for the losers of the first round of "Main Event"
      And the competitions of "Spring Open" are open

    Scenario: The refusal is said
      When "Archive" is pressed on the competition "Main Event"
      Then the competitions tab says it was refused with "Tournament.KnockoutHasLosersKnockoutsInUse"

    Scenario: The knockout stays in use
      When "Archive" is pressed on the competition "Main Event"
      Then the competitions tab says it was refused with "Tournament.KnockoutHasLosersKnockoutsInUse"
      And the competition "Main Event" is not listed among the archived

    Scenario: Archiving the losers knockout first is not refused
      Given "Archive" is pressed on the competition "Plate"
      When "Archive" is pressed on the competition "Main Event"
      Then the competition "Main Event (1)" is listed among the archived

  Rule: Nothing more is done to a competition until the list says what was done

    A button pressed twice by a hand too quick for the site would ask twice.
    Two requests to archive that reach the site together are both decided
    before either is kept, so one is refused and the manager is told the
    competition cannot be kept as it is, though it has been archived. Up
    pressed twice by mistake moves a competition two places. So a press is
    passed over while the one before it is still being answered, and until
    the list has been asked for again, since until then it offers what could
    be done before. A drag already waits for the same.

    The buttons look as they did and keep the keyboard's place, since most
    answers come before a change could be seen.

    Background:
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And "organiser@example.com" has added the block "Block C" to "Spring Open"
      And the competitions of "Spring Open" are open

    Scenario: Archive pressed twice asks once
      When "Archive" is pressed twice at once on the competition "Block A"
      Then the competition "Block A (1)" is listed among the archived
      And the site was asked to do 1 thing to a competition

    Scenario: Archive pressed twice is not said to be refused
      When "Archive" is pressed twice at once on the competition "Block A"
      Then the competition "Block A (1)" is listed among the archived
      And the competitions tab says nothing was refused

    Scenario: Up pressed twice moves a competition one place
      When "Up" is pressed twice at once on the competition "Block C"
      Then the second competition listed is "Block C"
      And the site was asked to do 1 thing to a competition

    Scenario: Another competition's button is passed over too
      Given the answer to the next thing done to a competition is held back
      And "Archive" is pressed on the competition "Block A"
      When "Archive" is pressed on the competition "Block B"
      And the answer held back is let through
      Then the competition "Block A (1)" is listed among the archived
      And the site was asked to do 1 thing to a competition

    Scenario: A button works again once the list says what was done
      Given "Archive" is pressed on the competition "Block A"
      And the competition "Block A (1)" is listed among the archived
      When "Archive" is pressed on the competition "Block B"
      Then the competition "Block B (1)" is listed among the archived

    Scenario: A button works again after a request that never arrived
      Given the next thing done to a competition never reaches the site
      And "Archive" is pressed on the competition "Block A"
      And the list of competitions has been asked for again
      When "Archive" is pressed on the competition "Block A"
      Then the competition "Block A (1)" is listed among the archived

  Rule: A scorer sees the competitions in use, and can only view them

    Scenario: A scorer is shown a competition in use
      Given "other@example.com" has an account, confirmed, with the password "another horse battery staple"
      And "organiser@example.com" has made "other@example.com" a scorer of "Spring Open"
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the reader has signed in as "other@example.com" with the password "another horse battery staple"
      When the competitions of "Spring Open" are opened
      Then the competition "Block A" is listed

    Scenario: A scorer is shown the competitions in the tournament's order
      Given "other@example.com" has an account, confirmed, with the password "another horse battery staple"
      And "organiser@example.com" has made "other@example.com" a scorer of "Spring Open"
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And "organiser@example.com" has moved the competition "Block B" in "Spring Open" up
      And the reader has signed in as "other@example.com" with the password "another horse battery staple"
      When the competitions of "Spring Open" are opened
      Then the first competition listed is "Block B"

    Scenario: A scorer is not shown an archived competition
      Given "other@example.com" has an account, confirmed, with the password "another horse battery staple"
      And "organiser@example.com" has made "other@example.com" a scorer of "Spring Open"
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And "organiser@example.com" has archived the competition "Block A" in "Spring Open"
      And the reader has signed in as "other@example.com" with the password "another horse battery staple"
      When the competitions of "Spring Open" are opened
      Then the competition "Block A (1)" is not listed

    Scenario: A scorer is shown no heading for the archived
      Given "other@example.com" has an account, confirmed, with the password "another horse battery staple"
      And "organiser@example.com" has made "other@example.com" a scorer of "Spring Open"
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And "organiser@example.com" has archived the competition "Block A" in "Spring Open"
      And the reader has signed in as "other@example.com" with the password "another horse battery staple"
      When the competitions of "Spring Open" are opened
      Then no heading for the archived competitions is shown

    Scenario: A scorer with every competition archived is told there are none
      Given "other@example.com" has an account, confirmed, with the password "another horse battery staple"
      And "organiser@example.com" has made "other@example.com" a scorer of "Spring Open"
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has archived the competition "Block A" in "Spring Open"
      And the reader has signed in as "other@example.com" with the password "another horse battery staple"
      When the competitions of "Spring Open" are opened
      Then the tab says there are no competitions

    Scenario: A scorer is offered View
      Given "other@example.com" has an account, confirmed, with the password "another horse battery staple"
      And "organiser@example.com" has made "other@example.com" a scorer of "Spring Open"
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the reader has signed in as "other@example.com" with the password "another horse battery staple"
      When the competitions of "Spring Open" are opened
      Then the competition "Block A" offers "View"

    Scenario Outline: A scorer is offered nothing a manager does to a competition
      Given "other@example.com" has an account, confirmed, with the password "another horse battery staple"
      And "organiser@example.com" has made "other@example.com" a scorer of "Spring Open"
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And "organiser@example.com" has added the block "Block C" to "Spring Open"
      And the reader has signed in as "other@example.com" with the password "another horse battery staple"
      When the competitions of "Spring Open" are opened
      Then the competition "Block B" does not offer "<option>"

      Examples:
        | option  |
        | Edit    |
        | Up      |
        | Down    |
        | Archive |

    Scenario: A scorer cannot drag a competition
      Given "other@example.com" has an account, confirmed, with the password "another horse battery staple"
      And "organiser@example.com" has made "other@example.com" a scorer of "Spring Open"
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And the reader has signed in as "other@example.com" with the password "another horse battery staple"
      When the competitions of "Spring Open" are opened
      Then the competition "Block A" cannot be dragged

    Scenario: A scorer is not offered Add Competition
      Given "other@example.com" has an account, confirmed, with the password "another horse battery staple"
      And "organiser@example.com" has made "other@example.com" a scorer of "Spring Open"
      And the reader has signed in as "other@example.com" with the password "another horse battery staple"
      When the competitions of "Spring Open" are opened
      Then the tab does not offer "Add Competition"

    Scenario: The name of a competition leads a scorer to its page
      Given "other@example.com" has an account, confirmed, with the password "another horse battery staple"
      And "organiser@example.com" has made "other@example.com" a scorer of "Spring Open"
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the reader has signed in as "other@example.com" with the password "another horse battery staple"
      When the competitions of "Spring Open" are opened
      Then the name of the competition "Block A" leads to "/admin/2026/ac/spring-open/competitions/block-a"

  Rule: Every word the tab says is in the reader's language

    The test locale shows it (`language.feature`). A competition's name is what
    its manager called it, and is nobody's language.

    Scenario: The competitions in use are in the reader's language
      Given a browser that asks for "en-XA"
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has added the knockout "Final Stage" to "Spring Open"
      When the competitions of "Spring Open" are opened
      Then every word in the tab but the competitions' names is in the test locale

    Scenario: The archived competitions are in the reader's language
      Given a browser that asks for "en-XA"
      And "organiser@example.com" has added the Swiss "Swiss A" to "Spring Open"
      And "organiser@example.com" has archived the competition "Swiss A" in "Spring Open"
      When the competitions of "Spring Open" are opened
      Then every word in the tab but the competitions' names is in the test locale

    Scenario: A scorer's tab is in the reader's language
      Given a browser that asks for "en-XA"
      And "other@example.com" has an account, confirmed, with the password "another horse battery staple"
      And "organiser@example.com" has made "other@example.com" a scorer of "Spring Open"
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the reader has signed in as "other@example.com" with the password "another horse battery staple"
      When the competitions of "Spring Open" are opened
      Then every word in the tab but the competitions' names is in the test locale

    Scenario: A tournament with no competitions says so in the reader's language
      Given a browser that asks for "en-XA"
      When the competitions of "Spring Open" are opened
      Then every word in the tab but the competitions' names is in the test locale

    Scenario: What the handle to drag a competition by says is in the reader's language
      Given a browser that asks for "en-XA"
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      When the competitions of "Spring Open" are opened
      Then what the handle to drag the competition "Block A" says when pointed at is in the test locale

  Rule: The tab is laid out for a phone first

    Scenario Outline: What a competition offers can be pressed with a thumb
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And "organiser@example.com" has added the block "Block C" to "Spring Open"
      When the competitions of "Spring Open" are opened
      Then "<option>" on the competition "Block B" is at least 44 pixels tall

      Examples:
        | option  |
        | View    |
        | Up      |
        | Down    |
        | Archive |

    Scenario: Add Competition can be pressed with a thumb
      When the competitions of "Spring Open" are opened
      Then the button "Add Competition" is at least 44 pixels tall

    Scenario: The name of a competition can be pressed with a thumb
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      When the competitions of "Spring Open" are opened
      Then the name of the competition "Block A" is at least 44 pixels tall

    Scenario: The handle to drag a competition by can be held with a thumb
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      When the competitions of "Spring Open" are opened
      Then the handle to drag the competition "Block A" is at least 44 pixels tall

    Scenario: A long name wraps rather than widening the page
      Given "organiser@example.com" has added the block "The Very Long Named Invitational Block Of The Season" to "Spring Open"
      When the competitions of "Spring Open" are opened
      Then the page is no wider than the window
