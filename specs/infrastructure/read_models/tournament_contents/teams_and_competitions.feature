@postgres
Feature: A tournament's teams, competitions and tests are kept as the tournament says them

  One of the features this folder splits its rules among. Why they are as
  they are, and what they stand on, is said in `players.feature`, beside it.

  Background:
    Given the tournament contents read model
    And a tournament "Spring Open" to start on "2026-10-03"
    And "Spring Open" is created by the account for "organiser@example.com"

  Rule: A team and its players are kept as the tournament says them

    Background:
      Given "Spring Open" is played by teams

    Scenario: A team added is kept
      Given the team "Australia" is added to "Spring Open" with the short name "AUS"
      When "Spring Open" is read for an app
      Then the teams read are "Australia"

    Scenario: A team is kept with its short name
      Given the team "Australia" is added to "Spring Open" with the short name "AUS"
      When "Spring Open" is read for an app
      Then the team "Australia" is read with the short name "AUS"

    Scenario: A team renamed is kept under the new name
      Given the team "Australia" is added to "Spring Open" with the short name "AUS"
      And the team "Australia" of "Spring Open" is renamed "Aussies"
      When "Spring Open" is read for an app
      Then the teams read are "Aussies"

    Scenario: A team given a short name keeps it
      Given the team "Australia" is added to "Spring Open" with the short name "AUS"
      And the team "Australia" of "Spring Open" is given the short name "AU"
      When "Spring Open" is read for an app
      Then the team "Australia" is read with the short name "AU"

    Scenario: A team archived is not read
      Given the team "Australia" is added to "Spring Open" with the short name "AUS"
      And the team "England" is added to "Spring Open" with the short name "ENG"
      And the team "Australia" of "Spring Open" is archived
      When "Spring Open" is read for an app
      Then the teams read are "England"

    Scenario: A team restored is read again
      Given the team "Australia" is added to "Spring Open" with the short name "AUS"
      And the team "Australia" of "Spring Open" is archived
      And the team "Australia" of "Spring Open" is restored
      When "Spring Open" is read for an app
      Then the teams read are "Australia"

    Scenario: The teams are read in the tournament's order
      Given the team "Australia" is added to "Spring Open" with the short name "AUS"
      And the team "England" is added to "Spring Open" with the short name "ENG"
      When "Spring Open" is read for an app
      Then the teams read are "Australia" and "England"

    Scenario: A team moved is read in its new place
      Given the team "Australia" is added to "Spring Open" with the short name "AUS"
      And the team "England" is added to "Spring Open" with the short name "ENG"
      And the team "England" of "Spring Open" is moved up
      When "Spring Open" is read for an app
      Then the teams read are "England" and "Australia"

    Scenario: A team added with an order that is not whole is refused
      When the team "Australia" is added to "Spring Open" with its order written as 15000.5
      Then projecting it is refused

    Scenario: A team added with an order written with nothing after the point is kept
      Given the team "Australia" is added to "Spring Open" with its order written as 15000.0
      When "Spring Open" is read for an app
      Then the teams read are "Australia"

    Scenario: A player of a team is kept
      Given the team "Australia" is added to "Spring Open" with the short name "AUS"
      And the player "Pat Player" is added to the team "Australia" of "Spring Open"
      When "Spring Open" is read for an app
      Then the team "Australia" is read with the players "Pat Player"

    Scenario: A player of a team is kept with the world ranking name they are known by
      Given the team "Australia" is added to "Spring Open" with the short name "AUS"
      And the player "Pat Player" is added to the team "Australia" of "Spring Open"
      When "Spring Open" is read for an app
      Then the player "Pat Player" of the team "Australia" is read with the world ranking name "Pat Player"

    Scenario: A player of a team renamed is kept under the new name
      Given the team "Australia" is added to "Spring Open" with the short name "AUS"
      And the player "Pat Player" is added to the team "Australia" of "Spring Open"
      And the player "Pat Player" of the team "Australia" of "Spring Open" is renamed "Patrick Player"
      When "Spring Open" is read for an app
      Then the team "Australia" is read with the players "Patrick Player"

    Scenario: A player of a team archived is not read
      Given the team "Australia" is added to "Spring Open" with the short name "AUS"
      And the player "Pat Player" is added to the team "Australia" of "Spring Open"
      And the player "Pat Player" of the team "Australia" of "Spring Open" is archived
      When "Spring Open" is read for an app
      Then the team "Australia" is read with no players

    Scenario: A player of a team restored is read again
      Given the team "Australia" is added to "Spring Open" with the short name "AUS"
      And the player "Pat Player" is added to the team "Australia" of "Spring Open"
      And the player "Pat Player" of the team "Australia" of "Spring Open" is archived
      And the player "Pat Player" of the team "Australia" of "Spring Open" is restored
      When "Spring Open" is read for an app
      Then the team "Australia" is read with the players "Pat Player"

    Scenario: The players of a team are read by name
      Given the team "Australia" is added to "Spring Open" with the short name "AUS"
      And the player "Sam Someone" is added to the team "Australia" of "Spring Open"
      And the player "Alex Another" is added to the team "Australia" of "Spring Open"
      When "Spring Open" is read for an app
      Then the team "Australia" is read with the players "Alex Another" and "Sam Someone"

  Rule: A competition is kept as the tournament says it

    Scenario: A block is kept with its name and kind
      Given a block called "Block A" is added to "Spring Open"
      When "Spring Open" is read for an app
      Then the competition "Block A" is read as a block

    Scenario: A Swiss is kept as a Swiss
      Given a Swiss called "Swiss A" is added to "Spring Open"
      When "Spring Open" is read for an app
      Then the competition "Swiss A" is read as a swiss

    Scenario: A knockout is kept as a knockout
      Given a knockout called "Knockout A" is added to "Spring Open"
      When "Spring Open" is read for an app
      Then the competition "Knockout A" is read as a knockout

    Scenario: A competition is kept where its page is found
      Given a block called "Block A" is added to "Spring Open"
      When "Spring Open" is read for an app
      Then the competition "Block A" is read at the address "2026/ac/spring-open/competitions/block-a"

    Scenario: A block renamed is kept under the new name
      Given a block called "Block A" is added to "Spring Open"
      And the block "Block A" of "Spring Open" is renamed "Block Z"
      When "Spring Open" is read for an app
      Then the competitions read are "Block Z"

    Scenario: A renamed competition is still found where it was
      Given a block called "Block A" is added to "Spring Open"
      And the block "Block A" of "Spring Open" is renamed "Block Z"
      When "Spring Open" is read for an app
      Then the competition "Block Z" is read at the address "2026/ac/spring-open/competitions/block-a"

    Scenario: The competitions are read in the tournament's order
      Given a block called "Block A" is added to "Spring Open"
      And a block called "Block B" is added to "Spring Open"
      When "Spring Open" is read for an app
      Then the competitions read are "Block A" and "Block B"

    Scenario: A competition moved is read in its new place
      Given a block called "Block A" is added to "Spring Open"
      And a block called "Block B" is added to "Spring Open"
      And the block "Block B" is moved up in "Spring Open"
      When "Spring Open" is read for an app
      Then the competitions read are "Block B" and "Block A"

    Scenario: A competition archived is not read
      Given a block called "Block A" is added to "Spring Open"
      And a block called "Block B" is added to "Spring Open"
      And the block "Block A" is archived in "Spring Open"
      When "Spring Open" is read for an app
      Then the competitions read are "Block B"

    Scenario: A competition restored is read again, as it was named when it was archived
      Given a block called "Block A" is added to "Spring Open"
      And the block "Block A" is archived in "Spring Open"
      And the block "Block A" is restored in "Spring Open"
      When "Spring Open" is read for an app
      Then the competitions read are "Block A (1)"

    Scenario: A competition archived is given a number after its name so that the name can be used again
      Given a block called "Block A" is added to "Spring Open"
      And the block "Block A" is archived in "Spring Open"
      And a block called "Block A" is added again to "Spring Open"
      When "Spring Open" is read for an app
      Then the competitions read are "Block A"

    Scenario: A competition of another tournament is not read
      Given a tournament "Autumn Open" to start on "2026-11-03"
      And "Autumn Open" is created by the account for "organiser@example.com"
      And a block called "Block A" is added to "Autumn Open"
      When "Spring Open" is read for an app
      Then no competitions are read

  Rule: A test is called by its two teams' short names

    Background:
      Given "Spring Open" is played by teams
      And the team "Australia" is added to "Spring Open" with the short name "AUS"
      And the team "England" is added to "Spring Open" with the short name "ENG"

    Scenario: A test is kept as a test
      Given the test between "Australia" and "England" is added to "Spring Open"
      When "Spring Open" is read for an app
      Then the competition "AUS v ENG" is read as a test

    Scenario: A test is kept where its page is found
      Given the test between "Australia" and "England" is added to "Spring Open"
      When "Spring Open" is read for an app
      Then the competition "AUS v ENG" is read at the address "2026/ac/spring-open/tests/aus-v-eng"

    Scenario: A test is called another name when a team is
      Given the test between "Australia" and "England" is added to "Spring Open"
      And the team "England" of "Spring Open" is given the short name "EN"
      When "Spring Open" is read for an app
      Then the competitions read are "AUS v EN"

    Scenario: A test archived is not called another name when a team is
      Given the test between "Australia" and "England" is added to "Spring Open"
      And the test "AUS v ENG" is archived in "Spring Open"
      And the team "England" of "Spring Open" is given the short name "EN"
      And the test "AUS v ENG" is restored in "Spring Open"
      When "Spring Open" is read for an app
      Then the competitions read are "AUS v ENG (1)"

  Rule: What is read is of the tournament asked for

    Scenario: A tournament there is not is not read
      When a tournament there is not is read for an app
      Then no tournament is read

    Scenario: A tournament archived is not read
      Given "Spring Open" is archived
      When "Spring Open" is read for an app
      Then no tournament is read

    Scenario: A tournament on another website is not read
      When "Spring Open" is read for an app on the website "gateballscores.com"
      Then no tournament is read

    Scenario: A competition is read of its own tournament
      Given a block called "Block A" is added to "Spring Open"
      When the competition "Block A" of "Spring Open" is read for an app
      Then the competition is found

    Scenario: A competition archived is not found
      Given a block called "Block A" is added to "Spring Open"
      And the block "Block A" is archived in "Spring Open"
      When the competition "Block A" of "Spring Open" is read for an app
      Then no competition is found

    Scenario: A competition of another tournament is not found
      Given a tournament "Autumn Open" to start on "2026-11-03"
      And "Autumn Open" is created by the account for "organiser@example.com"
      And a block called "Block A" is added to "Autumn Open"
      When the competition "Block A" of "Autumn Open" is read for an app as one of "Spring Open"
      Then no competition is found

    Scenario: A competition of a tournament there is not is not found
      When a competition of a tournament there is not is read for an app
      Then no tournament is found
