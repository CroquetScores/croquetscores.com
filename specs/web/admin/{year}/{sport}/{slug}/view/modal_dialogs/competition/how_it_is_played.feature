@browser @postgres
Feature: A competition asks how it is played and counted, and the most hoops a game in it is played to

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

  Rule: A competition asks how it is played and counted

    Scenario Outline: The dialog asks for each
      Given "Add Competition" is pressed
      Then the competition dialog asks for "<field>"

      Examples:
        | field                        |
        | Played with handicaps        |
        | Allows drawn results         |
        | Counts toward world rankings |

    Scenario: A new competition is not played with handicaps to begin with
      When "Add Competition" is pressed
      Then "Played with handicaps" is not ticked

    Scenario: A new competition does not allow drawn results to begin with
      When "Add Competition" is pressed
      Then "Allows drawn results" is not ticked

    Scenario: A new competition counts towards the world rankings to begin with
      When "Add Competition" is pressed
      Then "Counts toward world rankings" is ticked

    Scenario: Golf Croquet is asked about the world rankings
      Given the tournament "Spring Open" is for the sport "gc"
      And the competitions of "Spring Open" are open
      When "Add Competition" is pressed
      Then the competition dialog asks for "Counts toward world rankings"

    Scenario Outline: A sport without world rankings is not asked about them
      Given the tournament "Spring Open" is for the sport "<sport>"
      And the competitions of "Spring Open" are open
      When "Add Competition" is pressed
      Then the competition dialog does not ask for "Counts toward world rankings"

      Examples:
        | sport |
        | a6w   |
        | rc    |

    Scenario: A competition played with handicaps is not asked about the world rankings
      Given "Add Competition" is pressed
      When the reader ticks "Played with handicaps"
      Then the competition dialog does not ask for "Counts toward world rankings"

    Scenario: A competition allowing drawn results is not asked about the world rankings
      Given "Add Competition" is pressed
      When the reader ticks "Allows drawn results"
      Then the competition dialog does not ask for "Counts toward world rankings"

    Scenario: A competition added played with handicaps is kept so
      Given "Add Competition" is pressed
      And "Main Event" is typed as the "Name"
      And the reader ticks "Played with handicaps"
      When "Add" is pressed
      Then the competition "Main Event" of "Spring Open" is played under handicap

    Scenario: A competition added allowing drawn results is kept so
      Given "Add Competition" is pressed
      And "Main Event" is typed as the "Name"
      And the reader ticks "Allows drawn results"
      When "Add" is pressed
      Then the competition "Main Event" of "Spring Open" allows drawn results

    Scenario: A competition added counting towards the world rankings is kept so
      Given "Add Competition" is pressed
      And "Main Event" is typed as the "Name"
      When "Add" is pressed
      Then the competition "Main Event" of "Spring Open" counts towards the world rankings

    Scenario: A competition added not counting towards the world rankings is kept so
      Given "Add Competition" is pressed
      And "Main Event" is typed as the "Name"
      And the reader unticks "Counts toward world rankings"
      When "Add" is pressed
      Then the competition "Main Event" of "Spring Open" does not count towards the world rankings

    Scenario: A competition changed begins as it is played
      Given the competition is to be played under handicap
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      When "Edit" is pressed on the competition "Block A"
      Then "Played with handicaps" is ticked

    Scenario: A competition said not to count is changed still not counting
      Given the competition is said not to count towards the world rankings
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      When "Edit" is pressed on the competition "Block A"
      Then "Counts toward world rankings" is not ticked

    # It did not count because of the handicaps, and not because anybody chose
    # that it should not, so once they are taken off it counts as one added would.
    Scenario: A competition no longer played with handicaps begins counting
      Given the competition is to be played under handicap
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      And "Edit" is pressed on the competition "Block A"
      When the reader unticks "Played with handicaps"
      Then "Counts toward world rankings" is ticked

    Scenario: A competition no longer allowing drawn results begins counting
      Given the competition is to allow drawn results
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      And "Edit" is pressed on the competition "Block A"
      When the reader unticks "Allows drawn results"
      Then "Counts toward world rankings" is ticked

    Scenario: A competition changed to allow drawn results is kept so
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      And "Edit" is pressed on the competition "Block A"
      And the reader ticks "Allows drawn results"
      When "Save" is pressed
      Then the competition "Block A" of "Spring Open" allows drawn results

  Rule: A competition in Golf Croquet asks whether it is played as Advantage Golf Croquet

    Scenario: The dialog asks for it in Golf Croquet where it is offered
      Given the site is told Advantage Golf Croquet is offered
      And the tournament "Spring Open" is for the sport "gc"
      And the competitions of "Spring Open" are open
      When "Add Competition" is pressed
      Then the competition dialog asks for "Advantage Golf Croquet"

    Scenario: The dialog does not ask for it where it is not offered
      Given the tournament "Spring Open" is for the sport "gc"
      And the competitions of "Spring Open" are open
      When "Add Competition" is pressed
      Then the competition dialog does not ask for "Advantage Golf Croquet"

    Scenario: The dialog asks for it on a try website whatever the site is told
      Given a site served as "try.croquetscores.com"
      And "organiser@example.com" has created the tournament "Practice Open" on the website "try.croquetscores.com"
      And the tournament "Practice Open" is for the sport "gc"
      And the competitions of "Practice Open" are open
      When "Add Competition" is pressed
      Then the competition dialog asks for "Advantage Golf Croquet"

    Scenario Outline: The dialog does not ask for it in another sport
      Given the site is told Advantage Golf Croquet is offered
      And the tournament "Spring Open" is for the sport "<sport>"
      And the competitions of "Spring Open" are open
      When "Add Competition" is pressed
      Then the competition dialog does not ask for "Advantage Golf Croquet"

      Examples:
        | sport |
        | ac    |
        | a6w   |
        | rc    |

    Scenario: The choice comes above whether it is played with handicaps
      Given the site is told Advantage Golf Croquet is offered
      And the tournament "Spring Open" is for the sport "gc"
      And the competitions of "Spring Open" are open
      When "Add Competition" is pressed
      Then the field after "Advantage Golf Croquet" in the competition dialog is "Played with handicaps"

    Scenario: A competition played as Advantage is not asked whether it is played with handicaps
      Given the site is told Advantage Golf Croquet is offered
      And the tournament "Spring Open" is for the sport "gc"
      And the competitions of "Spring Open" are open
      And "Add Competition" is pressed
      When the reader ticks "Advantage Golf Croquet"
      Then the competition dialog does not ask for "Played with handicaps"

    Scenario: A competition played with handicaps is not asked whether it is Advantage
      Given the site is told Advantage Golf Croquet is offered
      And the tournament "Spring Open" is for the sport "gc"
      And the competitions of "Spring Open" are open
      And "Add Competition" is pressed
      When the reader ticks "Played with handicaps"
      Then the competition dialog does not ask for "Advantage Golf Croquet"

    Scenario: A competition no longer Advantage is asked whether it is played with handicaps
      Given the site is told Advantage Golf Croquet is offered
      And the tournament "Spring Open" is for the sport "gc"
      And the competitions of "Spring Open" are open
      And "Add Competition" is pressed
      And the reader ticks "Advantage Golf Croquet"
      When the reader unticks "Advantage Golf Croquet"
      Then the competition dialog asks for "Played with handicaps"

    Scenario: A competition no longer played with handicaps is asked whether it is Advantage
      Given the site is told Advantage Golf Croquet is offered
      And the tournament "Spring Open" is for the sport "gc"
      And the competitions of "Spring Open" are open
      And "Add Competition" is pressed
      And the reader ticks "Played with handicaps"
      When the reader unticks "Played with handicaps"
      Then the competition dialog asks for "Advantage Golf Croquet"

    Scenario: A competition changed that is played with handicaps is not asked whether it is Advantage
      Given the site is told Advantage Golf Croquet is offered
      And the tournament "Spring Open" is for the sport "gc"
      And the competition is to be played under handicap
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      When "Edit" is pressed on the competition "Block A"
      Then the competition dialog does not ask for "Advantage Golf Croquet"

    Scenario: A competition changed that is Advantage is not asked whether it is played with handicaps
      Given the site is told Advantage Golf Croquet is offered
      And the tournament "Spring Open" is for the sport "gc"
      And the competition is to be played as Advantage
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      When "Edit" is pressed on the competition "Block A"
      Then the competition dialog does not ask for "Played with handicaps"

    Scenario: A new competition is not played as Advantage to begin with
      Given the site is told Advantage Golf Croquet is offered
      And the tournament "Spring Open" is for the sport "gc"
      And the competitions of "Spring Open" are open
      When "Add Competition" is pressed
      Then "Advantage Golf Croquet" is not ticked

    Scenario: A competition played as Advantage is not asked about the world rankings
      Given the site is told Advantage Golf Croquet is offered
      And the tournament "Spring Open" is for the sport "gc"
      And the competitions of "Spring Open" are open
      And "Add Competition" is pressed
      When the reader ticks "Advantage Golf Croquet"
      Then the competition dialog does not ask for "Counts toward world rankings"

    Scenario: A competition added as Advantage is kept so
      Given the site is told Advantage Golf Croquet is offered
      And the tournament "Spring Open" is for the sport "gc"
      And the competitions of "Spring Open" are open
      And "Add Competition" is pressed
      And "Main Event" is typed as the "Name"
      And the reader ticks "Advantage Golf Croquet"
      When "Add" is pressed
      Then the competition "Main Event" of "Spring Open" is Advantage

    Scenario: A competition added not as Advantage is kept so
      Given the site is told Advantage Golf Croquet is offered
      And the tournament "Spring Open" is for the sport "gc"
      And the competitions of "Spring Open" are open
      And "Add Competition" is pressed
      And "Main Event" is typed as the "Name"
      When "Add" is pressed
      Then the competition "Main Event" of "Spring Open" is not Advantage

    Scenario: A competition changed begins as it is played
      Given the site is told Advantage Golf Croquet is offered
      And the tournament "Spring Open" is for the sport "gc"
      And the competition is to be played as Advantage
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      When "Edit" is pressed on the competition "Block A"
      Then "Advantage Golf Croquet" is ticked

    Scenario: A competition changed to Advantage is kept so
      Given the site is told Advantage Golf Croquet is offered
      And the tournament "Spring Open" is for the sport "gc"
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      And "Edit" is pressed on the competition "Block A"
      And the reader ticks "Advantage Golf Croquet"
      When "Save" is pressed
      Then the competition "Block A" of "Spring Open" is Advantage

    Scenario: A competition changed from Advantage is kept so
      Given the site is told Advantage Golf Croquet is offered
      And the tournament "Spring Open" is for the sport "gc"
      And the competition is to be played as Advantage
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      And "Edit" is pressed on the competition "Block A"
      And the reader unticks "Advantage Golf Croquet"
      When "Save" is pressed
      Then the competition "Block A" of "Spring Open" is not Advantage

    # It did not count because it was Advantage, and not because anybody chose
    # that it should not, so once it is not it counts as one added would.
    Scenario: A competition no longer Advantage begins counting
      Given the site is told Advantage Golf Croquet is offered
      And the tournament "Spring Open" is for the sport "gc"
      And the competition is to be played as Advantage
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      And "Edit" is pressed on the competition "Block A"
      When the reader unticks "Advantage Golf Croquet"
      Then "Counts toward world rankings" is ticked

    Scenario: A competition that is Advantage is asked, ticked, where it is no longer offered
      Given the site is told Advantage Golf Croquet is offered
      And the tournament "Spring Open" is for the sport "gc"
      And the competition is to be played as Advantage
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the site is no longer told Advantage Golf Croquet is offered
      And the competitions of "Spring Open" are open
      When "Edit" is pressed on the competition "Block A"
      Then "Advantage Golf Croquet" is ticked

    Scenario: A competition that is Advantage is renamed where it is no longer offered
      Given the site is told Advantage Golf Croquet is offered
      And the tournament "Spring Open" is for the sport "gc"
      And the competition is to be played as Advantage
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the site is no longer told Advantage Golf Croquet is offered
      And the competitions of "Spring Open" are open
      And "Edit" is pressed on the competition "Block A"
      And "Block One" is typed as the "Name"
      When "Save" is pressed
      Then the competition "Block One" of "Spring Open" is Advantage

  Rule: A competition asks the most hoops a game in it is played to

    Scenario: The dialog asks for the most hoops
      When "Add Competition" is pressed
      Then the competition dialog asks for "Maximum hoops"

    Scenario: A new competition begins on 26 hoops
      When "Add Competition" is pressed
      Then "Maximum hoops" says "26"

    Scenario: A new competition in Golf Croquet begins on 13 hoops
      Given the tournament "Spring Open" is for the sport "gc"
      And the competitions of "Spring Open" are open
      When "Add Competition" is pressed
      Then "Maximum hoops" says "13"

    Scenario: A competition added with the most hoops typed is kept so
      Given "Add Competition" is pressed
      And "Short Block" is typed as the "Name"
      And "14" is typed as the "Maximum hoops"
      When "Add" is pressed
      Then the competition "Short Block" of "Spring Open" has a maximum of 14 hoops

    Scenario: A competition added with the most hoops emptied has none
      Given "Add Competition" is pressed
      And "Open Block" is typed as the "Name"
      And "" is typed as the "Maximum hoops"
      When "Add" is pressed
      Then the competition "Open Block" of "Spring Open" has no maximum number of hoops

    Scenario: A most that is not a whole number of at least one is refused beside it
      Given "Add Competition" is pressed
      And "Short Block" is typed as the "Name"
      And "0" is typed as the "Maximum hoops"
      When "Add" is pressed
      Then "Maximum hoops" is refused with "Tournament.MaximumHoopsInvalid"

    Scenario: A competition changed begins on its most hoops
      Given the competition is said to have a maximum of 14 hoops
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      When "Edit" is pressed on the competition "Block A"
      Then "Maximum hoops" says "14"

    Scenario: A competition with no most begins with the field empty
      Given the competition is said to have no maximum number of hoops
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      When "Edit" is pressed on the competition "Block A"
      Then "Maximum hoops" is empty

    Scenario: A competition changed to another most is kept so
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competitions of "Spring Open" are open
      And "Edit" is pressed on the competition "Block A"
      And "18" is typed as the "Maximum hoops"
      When "Save" is pressed
      Then the competition "Block A" of "Spring Open" has a maximum of 18 hoops
