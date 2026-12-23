@browser @postgres
Feature: A competition is added to a tournament in a modal dialog

  A manager adds the competitions to a tournament from its Competitions tab,
  by pressing "Add Competition" (`competitions_tab.feature`). It opens the
  competition dialog over the page. It asks for what a competition is: its
  name, its kind, and the shape its kind has (`add_block.feature`,
  `add_knockout.feature`, `add_swiss.feature`).

  It is a modal dialog, as the player dialog is (`player.feature`): it sits
  over the page it was opened from, nothing outside it can be pressed or
  reached by the keyboard while it is open, it has no address, and it has a
  Cancel button, which Escape does as well. Cancelling keeps nothing that was
  not already kept, and the reader is back on Add Competition.

  A competition in use is changed in the same dialog, from Edit on the
  competition (`competitions_tab.feature`), so that adding and changing
  cannot come to ask different things. Opened from Edit, it is titled "Edit
  Competition", its button is Save, and it begins on what the competition is:
  its kind, its name and its shape. A block, a knockout or a Swiss is made
  another kind by choosing it and saying the new shape, as when adding, until
  a game is kept in it (`change_competition_kind.feature`). Whether it has one
  is not known beforehand: a change refused for it is said above the fields
  on Save, as `Tournament.CompetitionHasGames`. A losers knockout takes its
  players and places from another knockout, so its kind is not offered, as its
  places are not. Save keeps the change and closes the dialog, since a
  competition is changed one at a time, and the reader is back on the Edit
  they pressed.

  A knockout that has a game has players placed in its draw, and a change to
  its places would move them, so it is refused with
  `Tournament.KnockoutPlayerHasGames`. That is about the draw as a whole
  rather than any one field, so it is said above the fields.

  The kind is a block, a knockout or a Swiss, and the dialog begins on a
  block, which most competitions are. A block and a Swiss ask what each match
  is the best of, and begin on 1. A knockout asks how many places its draw has
  and what each round is the best of. The places are offered as the numbers a
  draw can have, 2, 4, 8, 16, 32, 64 and 128, since any other number could
  not halve round by round to a final, and the dialog begins on 8. A draw has
  as many rounds as it takes to halve its places to one, so the dialog asks
  what each is the best of, together under "Best ofs" and in the order they
  are played. The last three are named as a draw's rounds are spoken of,
  "Quarters", "Semis" and "Final", and any before them by their number,
  "Round 1" first. There are as many as the places chosen need: choosing
  other places takes rounds away from the start of the draw or adds them
  there, each added one beginning on 1, and the rounds kept keep what was
  typed in them, so that what was typed for the final is still the final's.
  Only what the kind chosen asks for is shown.

  Competitions are added a few at a time, and those added together are
  mostly alike, "Block A", "Block B" and "Block C", so Add does not close the
  dialog. It adds the competition, tells the reader in words that it was
  added, and empties the name for the next, with the reader back in it. The
  kind and its shape are left as they were, so that the next one alike is its
  name alone. A screen reader is told as well, since nothing else on the
  dialog changes where the reader is.

  What is refused is said beneath the field it is about, by the refusal's
  code, and what was typed stays typed so that it can be put right: a name
  missing or too long, a name another of the tournament's competitions
  already has, however it is capitalised, a best-of that is not a whole
  number of at least one, and a round of a knockout that is the best of an
  even number, since a match of a knockout has to have a winner
  (`knockout_draw.feature`). A refusal about no one field is said above the
  fields. Nothing refused is kept, and the dialog stays open.

  Every kind asks how it is played and counted, after its shape: "Played with
  handicaps", "Allows drawn results" and "Counts toward world rankings"
  (`competition_rules.feature`). A new competition is not played with handicaps
  and does not allow drawn results, and counts towards the world rankings
  unless the reader says it does not, as adding one has it. Counting is asked
  only where it can be: in Association Croquet or Golf Croquet, for a
  competition neither played with handicaps nor allowing drawn results. A
  competition being changed begins as it is, and a test is asked the same in
  its own dialog (`test.feature`).

  A competition in Golf Croquet is asked whether it is played as "Advantage
  Golf Croquet" (`advantage.feature`), above "Played with handicaps", where
  the website offers it (`advantage_golf_croquet.feature`). What the website
  offers is asked of the site, not worked out here, so that the choice is
  there only where a request that makes it would be answered (the API's
  `advantage.feature`). A competition that already is Advantage is asked,
  ticked, wherever it is, so that it can be seen and switched off, and so
  that changing anything else about it says what it is, as the dialog says
  its other rules: otherwise a manager could not so much as rename a
  competition on a site that stopped offering Advantage. It is not asked
  about the world rankings, since it cannot count towards them, as one played
  with handicaps is not.

  The two are mutually exclusive (`advantage.feature`), so a competition
  ticked as Advantage is not asked whether it is played with handicaps, and
  one ticked as played with handicaps is not asked whether it is Advantage,
  as one that cannot count is not asked about the world rankings. Unticking
  the one asks the other again. A competition cannot be both when the dialog
  is opened on it, since the tournament would not have kept it.

  Switching a competition to or from Advantage is refused once any score is
  kept in it, an archived one among them, with
  `Tournament.AdvantageHasGames`. That is about the competition as a whole
  rather than any one field, so it is said above the fields.

  Every kind asks the most hoops a game in it is played to, "Maximum hoops",
  after how it is played and counted (`maximum_hoops.feature`). It begins on
  the usual for the sport, 26, or 13 in Golf Croquet, and a competition being
  changed begins on its own. It is a whole number of at least one, and
  emptied it says there is no most, which is different from the usual, so an
  empty field is sent as none and not left unsaid. A test is asked the same
  in its own dialog (`test.feature`).

  The admin draws the dialog itself, so every scenario here runs scripts, and
  it is read on a phone's width, as the rest of the admin is.

  Background:
    Given a viewport 375 pixels wide
    And a browser that runs scripts
    And a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, with the password "correct horse battery staple"
    And the reader has signed in as "organiser@example.com" with the password "correct horse battery staple"
    And "organiser@example.com" has created the tournament "Spring Open"
    And the competitions of "Spring Open" are open

  Rule: Add Competition opens the dialog to add a competition

    Scenario: Add Competition opens the competition dialog
      When "Add Competition" is pressed
      Then the competition dialog is open

    Scenario: The dialog is titled for what it does
      When "Add Competition" is pressed
      Then the competition dialog is titled "Add Competition"

    Scenario: The dialog adds with Add
      When "Add Competition" is pressed
      Then the competition dialog's first button is "Add"

    Scenario: The name begins empty
      When "Add Competition" is pressed
      Then "Name" is empty

    Scenario: The dialog begins on a block
      When "Add Competition" is pressed
      Then the kind chosen is "Block"

    Scenario Outline: The kind is offered as a block, a knockout or a Swiss
      When "Add Competition" is pressed
      Then the kind "<kind>" is offered

      Examples:
        | kind     |
        | Block    |
        | Knockout |
        | Swiss    |

  Rule: The dialog sits over the page, and nothing outside it can be reached

    Scenario: Opening the dialog leaves the address as it was
      When "Add Competition" is pressed
      Then the address is "/admin/2026/ac/spring-open"

    Scenario: The dialog is announced as a modal dialog
      When "Add Competition" is pressed
      Then the competition dialog is announced as a modal dialog

    Scenario: The dialog is named by its title
      When "Add Competition" is pressed
      Then the competition dialog is named "Add Competition"

    Scenario: The reader is put in the name when the dialog opens
      When "Add Competition" is pressed
      Then "Name" has the focus

    Scenario: Nothing outside the dialog can be pressed
      Given "Add Competition" is pressed
      When the site's name in the header is pressed
      Then the competition dialog is open

    Scenario: The keyboard does not leave the dialog going forward
      Given "Add Competition" is pressed
      When Tab is pressed until the focus comes round again
      Then the focus never left the competition dialog

    Scenario: The keyboard does not leave the dialog going back
      Given "Add Competition" is pressed
      When Shift and Tab are pressed until the focus comes round again
      Then the focus never left the competition dialog

  Rule: Cancel closes the dialog and keeps nothing

    Scenario: The dialog has a Cancel button
      When "Add Competition" is pressed
      Then the competition dialog's second button is "Cancel"

    Scenario: Cancel closes the dialog
      Given "Add Competition" is pressed
      When "Cancel" is pressed
      Then the competition dialog is not open

    Scenario: Escape closes the dialog
      Given "Add Competition" is pressed
      When Escape is pressed
      Then the competition dialog is not open

    Scenario: Cancelling adds nothing
      Given "Add Competition" is pressed
      And "Block A" is typed as the "Name"
      When "Cancel" is pressed
      Then "Spring Open" has no competitions

    Scenario: Cancelling keeps the competitions already added
      Given "Add Competition" is pressed
      And "Block A" is typed as the "Name"
      And "Add" is pressed
      When "Cancel" is pressed
      Then "Spring Open" has the competition "Block A"

    Scenario: The reader is back on Add Competition once the dialog is cancelled
      Given "Add Competition" is pressed
      When "Cancel" is pressed
      Then "Add Competition" has the focus

  Rule: Add adds the competition as it was asked for

    Scenario Outline: The competition added is of the kind chosen
      Given "Add Competition" is pressed
      And "Main Event" is typed as the "Name"
      And the kind "<kind>" is chosen
      When "Add" is pressed
      Then the competition "Main Event" of "Spring Open" is a <kind added>

      Examples:
        | kind     | kind added |
        | Block    | block      |
        | Knockout | knockout   |
        | Swiss    | Swiss      |

    Scenario Outline: A block or a Swiss added is the best of what was typed
      Given "Add Competition" is pressed
      And "Main Event" is typed as the "Name"
      And the kind "<kind>" is chosen
      And "3" is typed as the "Best of"
      When "Add" is pressed
      Then each match of the competition "Main Event" of "Spring Open" is the best of 3

      Examples:
        | kind  |
        | Block |
        | Swiss |

    Scenario: A knockout added has the places chosen
      Given "Add Competition" is pressed
      And "Main Event" is typed as the "Name"
      And the kind "Knockout" is chosen
      And 16 places are chosen
      When "Add" is pressed
      Then the knockout "Main Event" of "Spring Open" has 16 places

    Scenario: A knockout added has each round the best of what was typed
      Given "Add Competition" is pressed
      And "Main Event" is typed as the "Name"
      And the kind "Knockout" is chosen
      And 4 places are chosen
      And "3" is typed as the "Final"
      When "Add" is pressed
      Then the second round of the knockout "Main Event" of "Spring Open" is the best of 3

    Scenario: A round left alone is the best of 1
      Given "Add Competition" is pressed
      And "Main Event" is typed as the "Name"
      And the kind "Knockout" is chosen
      And 4 places are chosen
      And "3" is typed as the "Final"
      When "Add" is pressed
      Then the first round of the knockout "Main Event" of "Spring Open" is the best of 1

    Scenario: The competition added is listed on the tab
      Given "Add Competition" is pressed
      And "Block A" is typed as the "Name"
      When "Add" is pressed
      Then the competition "Block A" is listed

  Rule: Add leaves the dialog open, ready for the next alike

    Scenario: Adding leaves the dialog open
      Given "Add Competition" is pressed
      And "Block A" is typed as the "Name"
      When "Add" is pressed
      Then the competition dialog is open

    Scenario: Adding says what was added
      Given "Add Competition" is pressed
      And "Block A" is typed as the "Name"
      When "Add" is pressed
      Then the competition dialog says "Block A" was added

    Scenario: What was added is told to a screen reader
      Given "Add Competition" is pressed
      And "Block A" is typed as the "Name"
      When "Add" is pressed
      Then what the competition dialog says about what was added is announced

    Scenario: Adding empties the name
      Given "Add Competition" is pressed
      And "Block A" is typed as the "Name"
      When "Add" is pressed
      Then "Name" is empty

    Scenario: Adding puts the reader back in the name
      Given "Add Competition" is pressed
      And "Block A" is typed as the "Name"
      When "Add" is pressed
      Then "Name" has the focus

    Scenario: Adding leaves the kind as it was
      Given "Add Competition" is pressed
      And "Main Event" is typed as the "Name"
      And the kind "Swiss" is chosen
      When "Add" is pressed
      Then the kind chosen is "Swiss"

    Scenario: Adding leaves what each match is the best of as it was
      Given "Add Competition" is pressed
      And "Block A" is typed as the "Name"
      And "3" is typed as the "Best of"
      When "Add" is pressed
      Then "Best of" says "3"

    Scenario: Adding leaves the places as they were
      Given "Add Competition" is pressed
      And "Main Event" is typed as the "Name"
      And the kind "Knockout" is chosen
      And 16 places are chosen
      When "Add" is pressed
      Then the places chosen are 16

    Scenario: Adding leaves each round as it was
      Given "Add Competition" is pressed
      And "Main Event" is typed as the "Name"
      And the kind "Knockout" is chosen
      And "3" is typed as the "Final"
      When "Add" is pressed
      Then "Final" says "3"

    Scenario: A second competition is added after the first
      Given "Add Competition" is pressed
      And "Block A" is typed as the "Name"
      And "Add" is pressed
      And "Block B" is typed as the "Name"
      When "Add" is pressed
      Then "Spring Open" has the competition "Block B"

    Scenario: The second competition added is the one said to be added
      Given "Add Competition" is pressed
      And "Block A" is typed as the "Name"
      And "Add" is pressed
      And "Block B" is typed as the "Name"
      When "Add" is pressed
      Then the competition dialog says "Block B" was added

    Scenario: What was added is no longer said once the next name is typed
      Given "Add Competition" is pressed
      And "Block A" is typed as the "Name"
      And "Add" is pressed
      When "Block B" is typed as the "Name"
      Then the competition dialog says nothing was added

  Rule: What is refused is said beside the field it is about

    Scenario: A missing name is refused beside the name
      Given "Add Competition" is pressed
      When "Add" is pressed
      Then "Name" is refused with "CompetitionName.Missing"

    Scenario: A name too long is refused beside the name
      Given "Add Competition" is pressed
      And a name of 255 characters is typed as the "Name"
      When "Add" is pressed
      Then "Name" is refused with "CompetitionName.TooLong"

    Scenario: A name another competition has is refused beside the name
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "Add Competition" is pressed
      And "BLOCK A" is typed as the "Name"
      When "Add" is pressed
      Then "Name" is refused with "Tournament.CompetitionNameTaken"

    Scenario Outline: A best-of that is not a whole number of at least one is refused beside it
      Given "Add Competition" is pressed
      And "Block A" is typed as the "Name"
      And "<best of>" is typed as the "Best of"
      When "Add" is pressed
      Then "Best of" is refused with "<code>"

      Examples:
        | best of | code            |
        | 0       | BestOf.TooSmall |
        | 1.5     | BestOf.NotWhole |

    Scenario: A round of a knockout the best of an even number is refused beside it
      Given "Add Competition" is pressed
      And "Main Event" is typed as the "Name"
      And the kind "Knockout" is chosen
      And "2" is typed as the "Semis"
      When "Add" is pressed
      Then "Semis" is refused with "KnockoutDraw.EvenBestOf"

    Scenario: A refused competition is not added
      Given "Add Competition" is pressed
      And "Block A" is typed as the "Name"
      And "0" is typed as the "Best of"
      When "Add" is pressed
      Then "Spring Open" has no competitions

    Scenario: A refused dialog stays open
      Given "Add Competition" is pressed
      When "Add" is pressed
      Then the competition dialog is open

    Scenario: A refused dialog keeps what was typed
      Given "Add Competition" is pressed
      And "Block A" is typed as the "Name"
      And "0" is typed as the "Best of"
      When "Add" is pressed
      Then "Name" says "Block A"

    Scenario: A refused dialog says nothing was added
      Given "Add Competition" is pressed
      When "Add" is pressed
      Then the competition dialog says nothing was added

    Scenario: The reader is taken to the field refused
      Given "Add Competition" is pressed
      And "Block A" is typed as the "Name"
      And "0" is typed as the "Best of"
      When "Add" is pressed
      Then "Best of" has the focus
