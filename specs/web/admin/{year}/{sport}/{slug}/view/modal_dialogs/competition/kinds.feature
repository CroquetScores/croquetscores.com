@browser @postgres
Feature: What a competition asks depends on its kind

  One of the features this folder splits its rules among. Why they are as
  they are, and what they stand on, is said in `adding.feature`, beside it.

  Background:
    Given a viewport 375 pixels wide
    And a browser that runs scripts
    And a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, with the password "correct horse battery staple"
    And the reader has signed in as "organiser@example.com" with the password "correct horse battery staple"
    And "organiser@example.com" has created the tournament "Spring Open"
    And the competitions of "Spring Open" are open

  Rule: A knockout offers to add a losers knockout

    A knockout, beneath its best-ofs, offers Add Losers Knockout, whether it is
    being added or changed. It opens the dialog the Losers tab opens
    (`losers_tab.feature`) over this one, for the losers of one of the
    knockout's rounds. It is not offered for a block or a Swiss, nor for a
    knockout with only a final.

    Changing a knockout, the losers knockout is added as soon as the dialog's
    Add is pressed, and this dialog stays open. Adding one, the knockout does
    not exist yet to take losers from, so the losers knockout is kept in the
    dialog, listed beneath the button with a Remove, and added with the
    knockout when it is added, as one change: if either is refused, neither is
    added. A losers knockout is kept for a round of the draw, so choosing other
    places moves it with its round and drops it with a round taken away.

    Background:
      Given the knockout is to have a draw of 8 places
      And "organiser@example.com" has added the knockout "Main Event" to "Spring Open"
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open

    Scenario: Changing a knockout offers Add Losers Knockout
      When "Edit" is pressed on the competition "Main Event"
      Then the competition dialog offers "Add Losers Knockout"

    Scenario: Adding a knockout offers Add Losers Knockout
      When "Add Competition" is pressed
      And the kind "Knockout" is chosen
      Then the competition dialog offers "Add Losers Knockout"

    Scenario: Adding a block does not offer it
      When "Add Competition" is pressed
      Then the competition dialog does not offer "Add Losers Knockout"

    Scenario: Choosing 2 places does not offer it
      Given "Add Competition" is pressed
      And the kind "Knockout" is chosen
      When 2 places are chosen
      Then the competition dialog does not offer "Add Losers Knockout"

    Scenario: Changing a block does not offer it
      When "Edit" is pressed on the competition "Block A"
      Then the competition dialog does not offer "Add Losers Knockout"

    Scenario: Changing a knockout of only a final does not offer it
      Given the knockout is to have a draw of 2 places
      And "organiser@example.com" has added the knockout "Final Only" to "Spring Open"
      And the competitions of "Spring Open" are open
      When "Edit" is pressed on the competition "Final Only"
      Then the competition dialog does not offer "Add Losers Knockout"

    Scenario: It opens the dialog that adds a losers knockout
      Given "Edit" is pressed on the competition "Main Event"
      When "Add Losers Knockout" is pressed in the competition dialog
      Then the dialog open over the competition dialog is titled "Add Losers Knockout"

    Scenario: Add adds the losers knockout of the knockout being changed
      Given "Edit" is pressed on the competition "Main Event"
      And "Add Losers Knockout" is pressed in the competition dialog
      And "Plate" is typed in the losers dialog
      When "Add" is pressed in the losers dialog
      Then the knockout "Plate" of "Spring Open" takes the losers of the first round of "Main Event"

    Scenario: Adding it leaves the competition dialog open
      Given "Edit" is pressed on the competition "Main Event"
      And "Add Losers Knockout" is pressed in the competition dialog
      And "Plate" is typed in the losers dialog
      When "Add" is pressed in the losers dialog
      Then the competition dialog is the only dialog open

    Scenario: Cancel adds nothing and leaves the competition dialog open
      Given "Edit" is pressed on the competition "Main Event"
      And "Add Losers Knockout" is pressed in the competition dialog
      When "Cancel" is pressed in the losers dialog
      Then the competition dialog is the only dialog open

  Rule: A losers knockout's places are not changed by hand

    A losers knockout has as many places as the round it takes losers from has
    matches (`add_losers_knockout.feature`), so the dialog that changes one
    shows its places but does not let them be chosen.

    Scenario: The places of a losers knockout are not chosen
      Given the knockout is to have a draw of 8 places
      And "organiser@example.com" has added the knockout "Main Event" to "Spring Open"
      And "organiser@example.com" has added the losers knockout "Plate" to "Spring Open" for the losers of the first round of "Main Event"
      And the competitions of "Spring Open" are open
      When "Edit" is pressed on the competition "Plate"
      Then the places cannot be chosen

    Scenario: The places of a knockout are chosen
      Given the knockout is to have a draw of 8 places
      And "organiser@example.com" has added the knockout "Main Event" to "Spring Open"
      And the competitions of "Spring Open" are open
      When "Edit" is pressed on the competition "Main Event"
      Then the places can be chosen

  Rule: A losers knockout asked for while adding a knockout is added with it

    Background:
      Given "Add Competition" is pressed
      And the kind "Knockout" is chosen
      And 8 places are chosen
      And "Main Event" is typed as the "Name"
      And "Add Losers Knockout" is pressed in the competition dialog
      And "Plate" is typed in the losers dialog

    Scenario: Add keeps it in the dialog, listed
      When "Add" is pressed in the losers dialog
      Then the competition dialog lists the losers knockout "Plate"

    Scenario: Nothing is added until the knockout is
      When "Add" is pressed in the losers dialog
      Then "Spring Open" has no competitions

    Scenario: Cancel keeps nothing
      When "Cancel" is pressed in the losers dialog
      Then the competition dialog does not list the losers knockout "Plate"

    Scenario: Add adds the knockout with it
      Given "Add" is pressed in the losers dialog
      When "Add" is pressed
      Then the knockout "Plate" of "Spring Open" takes the losers of the first round of "Main Event"

    Scenario: Add adds the one for the round that was chosen
      Given "Semis (2 losers)" is chosen as the round of the losers knockout asked for
      And "Add" is pressed in the losers dialog
      When "Add" is pressed
      Then the knockout "Plate" of "Spring Open" has 2 places

    Scenario: A losers knockout added is no longer listed in the dialog
      Given "Add" is pressed in the losers dialog
      When "Add" is pressed
      Then the competition dialog does not list the losers knockout "Plate"

    Scenario: Remove takes it out of the dialog
      Given "Add" is pressed in the losers dialog
      When "Remove" is pressed on the losers knockout "Plate"
      Then the competition dialog does not list the losers knockout "Plate"

    Scenario: One removed is not added
      Given "Add" is pressed in the losers dialog
      And "Remove" is pressed on the losers knockout "Plate"
      When "Add" is pressed
      Then "Spring Open" has the competition "Main Event"
      And the tournament "Spring Open" has only the competition "Main Event"

    Scenario: A round taken away by choosing fewer places takes it away
      Given "Add" is pressed in the losers dialog
      When 4 places are chosen
      Then the competition dialog does not list the losers knockout "Plate"

    Scenario: A round kept is the same round with fewer places
      Given "Semis (2 losers)" is chosen as the round of the losers knockout asked for
      And "Add" is pressed in the losers dialog
      When 4 places are chosen
      Then the competition dialog lists the losers knockout "Plate" for "Semis (2 losers)"

    Scenario: A losers knockout the tournament refuses leaves the knockout unadded
      Given "Main Event" is typed in the losers dialog
      And "Add" is pressed in the losers dialog
      When "Add" is pressed
      Then "Name" is refused with "Tournament.CompetitionNameTaken"
      And "Spring Open" has no competitions

  Rule: A block asks how many rounds it is played in

    A block is a round robin that may be played more than once, each pair of
    its players meeting in as many matches as there are rounds. The dialog asks
    for them under "Rounds", as a choice of one, two or three, by the names they
    are spoken of, beginning on a single round robin. More are hardly ever
    wanted, so are not offered. A Swiss and a knockout do not ask.

    A block may be played in more than three rounds (`rounds.feature`), and one
    may already be, or be made so by an app. Changing such a block offers the
    same three, with none of them chosen, since any of them would be a number
    that is not the block's. It keeps its own rounds unless one of the three is
    chosen, so that saving a new name does not change them.

    Scenario: A block asks for the rounds it is played in
      Given "Add Competition" is pressed
      When the kind "Block" is chosen
      Then the competition dialog asks for "Rounds"

    Scenario: A block begins on a single round robin
      Given "Add Competition" is pressed
      When the kind "Block" is chosen
      Then the rounds chosen are "Single Round Robin"

    Scenario Outline: The round robins are offered in the order of their rounds
      Given "Add Competition" is pressed
      When the kind "Block" is chosen
      Then choice <place> of the rounds is "<rounds>"

      Examples:
        | place | rounds             |
        | 1     | Single Round Robin |
        | 2     | Double Round Robin |
        | 3     | Triple Round Robin |

    Scenario: No other number of rounds is offered
      Given "Add Competition" is pressed
      When the kind "Block" is chosen
      Then 3 choices of rounds are offered

    Scenario Outline: A Swiss and a knockout do not ask for rounds
      Given "Add Competition" is pressed
      When the kind "<kind>" is chosen
      Then the competition dialog does not ask for "Rounds"

      Examples:
        | kind     |
        | Swiss    |
        | Knockout |

    Scenario Outline: A block added is played in the rounds that were chosen
      Given "Add Competition" is pressed
      And "Block A" is typed as the "Name"
      And the rounds "<rounds>" are chosen
      When "Add" is pressed
      Then the competition "Block A" of "Spring Open" is played in <number> rounds

      Examples:
        | rounds             | number |
        | Double Round Robin | 2      |
        | Triple Round Robin | 3      |

    Scenario: A block added is played in 1 round when nothing else is chosen
      Given "Add Competition" is pressed
      And "Block A" is typed as the "Name"
      When "Add" is pressed
      Then the competition "Block A" of "Spring Open" is played in 1 round

    Scenario: Adding leaves the rounds as they were
      Given "Add Competition" is pressed
      And "Block A" is typed as the "Name"
      And the rounds "Double Round Robin" are chosen
      When "Add" is pressed
      Then the rounds chosen are "Double Round Robin"

    Scenario: A block's rounds begin as the block's
      Given the block is to be played in 2 rounds
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      When "Edit" is pressed on the competition "Block A"
      Then the rounds chosen are "Double Round Robin"

    Scenario: A block's rounds changed are kept
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      And "Edit" is pressed on the competition "Block A"
      And the rounds "Triple Round Robin" are chosen
      When "Save" is pressed
      Then the competition "Block A" of "Spring Open" is played in 3 rounds

    Scenario: A block of more than three rounds begins with none chosen
      Given the block is to be played in 4 rounds
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      When "Edit" is pressed on the competition "Block A"
      Then no rounds are chosen

    Scenario: A block of more than three rounds is offered only the three
      Given the block is to be played in 4 rounds
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      When "Edit" is pressed on the competition "Block A"
      Then 3 choices of rounds are offered

    Scenario: A block of more than three rounds keeps them when its name is changed
      Given the block is to be played in 4 rounds
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      And "Edit" is pressed on the competition "Block A"
      And "Block B" is typed as the "Name"
      When "Save" is pressed
      Then the competition "Block B" of "Spring Open" is played in 4 rounds

    Scenario: A block of more than three rounds is played in the rounds chosen instead
      Given the block is to be played in 4 rounds
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      And "Edit" is pressed on the competition "Block A"
      And the rounds "Triple Round Robin" are chosen
      When "Save" is pressed
      Then the competition "Block A" of "Spring Open" is played in 3 rounds

  Rule: A block asks how its players level on matches won are told apart

    A block's players level on the share of matches they have won are told
    apart by its tie break (`tie_break.feature`), which differs from one
    tournament's regulations to another's. The dialog asks for it under "Tie
    Breaks", as a choice of the three there are, beginning on net games then
    net hoops then who beat who, which is how blocks were told apart before
    this could be said. A Swiss and a knockout do not ask.

    It comes after how the competition is played and counted, directly above
    "Maximum hoops", so that the boxes to tick are together and what follows
    them is the two things a block is told besides.

    In an Advantage competition (`advantage.feature`) net hoops are net SF%,
    the percentage points a player made less those made against them, so the
    first choice reads net games then net SF% then who beat who while the
    competition is ticked as Advantage, and net hoops otherwise. It is the one
    tie break, so what is kept is the same either way.

    Scenario: The tie breaks come directly above the most hoops
      Given "Add Competition" is pressed
      When the kind "Block" is chosen
      Then the field after "Tie Breaks" in the competition dialog is "Maximum hoops"

    Scenario: The tie breaks come after how the competition is played and counted
      Given "Add Competition" is pressed
      When the kind "Block" is chosen
      Then the field after "Counts toward world rankings" in the competition dialog is "Tie Breaks"

    Scenario: A block asks for the tie break
      Given "Add Competition" is pressed
      When the kind "Block" is chosen
      Then the competition dialog asks for "Tie Breaks"

    Scenario: A block begins on net games then net hoops then who beat who
      Given "Add Competition" is pressed
      When the kind "Block" is chosen
      Then the tie break chosen is "Net games then net hoops then who beat who"

    Scenario Outline: The tie breaks are offered
      Given "Add Competition" is pressed
      When the kind "Block" is chosen
      Then the tie break "<tie break>" is offered

      Examples:
        | tie break                                  |
        | Net games then net hoops then who beat who |
        | Who beat who                               |
        | Other                                      |

    Scenario: A block played as Advantage begins on net games then net SF% then who beat who
      Given the site is told Advantage Golf Croquet is offered
      And the tournament "Spring Open" is for the sport "gc"
      And the competitions of "Spring Open" are open
      And "Add Competition" is pressed
      And the kind "Block" is chosen
      When the reader ticks "Advantage Golf Croquet"
      Then the tie break chosen is "Net games then net SF% then who beat who"

    Scenario: A block played as Advantage is not offered net hoops
      Given the site is told Advantage Golf Croquet is offered
      And the tournament "Spring Open" is for the sport "gc"
      And the competitions of "Spring Open" are open
      And "Add Competition" is pressed
      And the kind "Block" is chosen
      When the reader ticks "Advantage Golf Croquet"
      Then the tie break "Net games then net hoops then who beat who" is not offered

    Scenario: A block no longer played as Advantage is offered net hoops again
      Given the site is told Advantage Golf Croquet is offered
      And the tournament "Spring Open" is for the sport "gc"
      And the competitions of "Spring Open" are open
      And "Add Competition" is pressed
      And the kind "Block" is chosen
      And the reader ticks "Advantage Golf Croquet"
      When the reader unticks "Advantage Golf Croquet"
      Then the tie break chosen is "Net games then net hoops then who beat who"

    Scenario: A block added as Advantage goes by the same tie break
      Given the site is told Advantage Golf Croquet is offered
      And the tournament "Spring Open" is for the sport "gc"
      And the competitions of "Spring Open" are open
      And "Add Competition" is pressed
      And the kind "Block" is chosen
      And "Block A" is typed as the "Name"
      And the reader ticks "Advantage Golf Croquet"
      When "Add" is pressed
      Then the competition "Block A" of "Spring Open" goes by the tie break "net-games-net-hoops-who-beat-who"

    Scenario: A block changed that is Advantage begins on net games then net SF% then who beat who
      Given the site is told Advantage Golf Croquet is offered
      And the tournament "Spring Open" is for the sport "gc"
      And the competition is to be played as Advantage
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      When "Edit" is pressed on the competition "Block A"
      Then the tie break chosen is "Net games then net SF% then who beat who"

    Scenario: The tie breaks of an Advantage block are in the reader's language
      Given a browser that asks for "en-XA"
      And the site is told Advantage Golf Croquet is offered
      And the tournament "Spring Open" is for the sport "gc"
      And the competitions of "Spring Open" are open
      And the way to add a competition is pressed
      When the box for Advantage is ticked
      Then every word in the competition dialog is in the test locale

    Scenario Outline: A Swiss and a knockout do not ask for the tie break
      Given "Add Competition" is pressed
      When the kind "<kind>" is chosen
      Then the competition dialog does not ask for "Tie Breaks"

      Examples:
        | kind     |
        | Swiss    |
        | Knockout |

    Scenario: A block added goes by net games then net hoops then who beat who when nothing else is chosen
      Given "Add Competition" is pressed
      And "Block A" is typed as the "Name"
      When "Add" is pressed
      Then the competition "Block A" of "Spring Open" goes by the tie break "net-games-net-hoops-who-beat-who"

    Scenario: A block added goes by the tie break that was chosen
      Given "Add Competition" is pressed
      And "Block A" is typed as the "Name"
      And the tie break "Who beat who" is chosen
      When "Add" is pressed
      Then the competition "Block A" of "Spring Open" goes by the tie break "who-beat-who"

    Scenario: A block's tie break begins as the block's
      Given the block is to go by the tie break "other"
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      When "Edit" is pressed on the competition "Block A"
      Then the tie break chosen is "Other"

    Scenario: A block's tie break changed is kept
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      And "Edit" is pressed on the competition "Block A"
      And the tie break "Who beat who" is chosen
      When "Save" is pressed
      Then the competition "Block A" of "Spring Open" goes by the tie break "who-beat-who"

  Rule: A block and a Swiss ask what each match is the best of

    Scenario Outline: A block and a Swiss ask for their name and what each match is the best of
      Given "Add Competition" is pressed
      When the kind "<kind>" is chosen
      Then the competition dialog asks for "<field>"

      Examples:
        | kind  | field   |
        | Block | Name    |
        | Block | Best of |
        | Swiss | Name    |
        | Swiss | Best of |

    Scenario Outline: A block and a Swiss begin on the best of 1
      Given "Add Competition" is pressed
      When the kind "<kind>" is chosen
      Then "Best of" says "1"

      Examples:
        | kind  |
        | Block |
        | Swiss |

    Scenario Outline: A block and a Swiss do not ask for places or rounds
      Given "Add Competition" is pressed
      When the kind "<kind>" is chosen
      Then the competition dialog does not ask for "<field>"

      Examples:
        | kind  | field   |
        | Block | Places  |
        | Block | Final   |
        | Swiss | Places  |
        | Swiss | Final   |

  Rule: A knockout asks for its places and what each round is the best of

    Scenario Outline: A knockout asks for its name and its places
      Given "Add Competition" is pressed
      When the kind "Knockout" is chosen
      Then the competition dialog asks for "<field>"

      Examples:
        | field  |
        | Name   |
        | Places |

    Scenario: A knockout does not ask what each match is the best of
      Given "Add Competition" is pressed
      When the kind "Knockout" is chosen
      Then the competition dialog does not ask for "Best of"

    Scenario: A knockout begins on 8 places
      Given "Add Competition" is pressed
      When the kind "Knockout" is chosen
      Then the places chosen are 8

    Scenario Outline: The places offered are those that halve to a final
      Given "Add Competition" is pressed
      When the kind "Knockout" is chosen
      Then <places> places are offered

      Examples:
        | places |
        | 2      |
        | 4      |
        | 8      |
        | 16     |
        | 32     |
        | 64     |
        | 128    |

    Scenario: No other number of places is offered
      Given "Add Competition" is pressed
      When the kind "Knockout" is chosen
      Then 7 numbers of places are offered

    Scenario Outline: A knockout of 8 places asks for its three rounds
      Given "Add Competition" is pressed
      When the kind "Knockout" is chosen
      Then the competition dialog asks for "<round>"

      Examples:
        | round    |
        | Quarters |
        | Semis    |
        | Final    |

    Scenario: A knockout of 8 places asks for no numbered round
      Given "Add Competition" is pressed
      When the kind "Knockout" is chosen
      Then the competition dialog does not ask for "Round 1"

    Scenario Outline: The rounds are asked for in the order they are played
      Given "Add Competition" is pressed
      And the kind "Knockout" is chosen
      When <places> places are chosen
      Then round <round> is asked for as "<name>"

      Examples:
        | places | round | name     |
        | 2      | 1     | Final    |
        | 4      | 1     | Semis    |
        | 4      | 2     | Final    |
        | 32     | 1     | Round 1  |
        | 32     | 2     | Round 2  |
        | 32     | 3     | Quarters |
        | 32     | 4     | Semis    |
        | 32     | 5     | Final    |
        | 128    | 4     | Round 4  |
        | 128    | 5     | Quarters |

    Scenario: The rounds are asked for together under "Best ofs"
      Given "Add Competition" is pressed
      When the kind "Knockout" is chosen
      Then the rounds are asked for under "Best ofs"

    Scenario: Each round begins on the best of 1
      Given "Add Competition" is pressed
      When the kind "Knockout" is chosen
      Then "Final" says "1"

    Scenario: Choosing more places adds a round at the start
      Given "Add Competition" is pressed
      And the kind "Knockout" is chosen
      When 16 places are chosen
      Then round 1 is asked for as "Round 1"

    Scenario: A round added begins on the best of 1
      Given "Add Competition" is pressed
      And the kind "Knockout" is chosen
      And "3" is typed as the "Quarters"
      When 16 places are chosen
      Then "Round 1" says "1"

    Scenario: Choosing fewer places takes a round away from the start
      Given "Add Competition" is pressed
      And the kind "Knockout" is chosen
      When 4 places are chosen
      Then the competition dialog does not ask for "Quarters"

    Scenario: The rounds kept keep what was typed in them
      Given "Add Competition" is pressed
      And the kind "Knockout" is chosen
      And "3" is typed as the "Semis"
      When 4 places are chosen
      Then "Semis" says "3"

    Scenario: What was typed for the final is still the final's
      Given "Add Competition" is pressed
      And the kind "Knockout" is chosen
      And "3" is typed as the "Final"
      When 16 places are chosen
      Then "Final" says "3"
