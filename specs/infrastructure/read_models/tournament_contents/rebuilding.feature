@postgres
Feature: What a tournament holds is projected once, and rebuilt from the events alone

  One of the features this folder splits its rules among. Why they are as
  they are, and what they stand on, is said in `players.feature`, beside it.

  Background:
    Given the tournament contents read model
    And a tournament "Spring Open" to start on "2026-10-03"
    And "Spring Open" is created by the account for "organiser@example.com"

  Rule: Projecting the same events again changes nothing

    Scenario: A player projected twice is one player
      Given the player "Sam Someone" is added to "Spring Open"
      When its events are projected again
      And the players of "Spring Open" are read back
      Then 1 player is held

    Scenario: A player archived and projected twice is still archived
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Sam Someone" is archived
      When its events are projected again
      And the players of "Spring Open" are read back
      Then the player "Sam Someone" is held as archived

    Scenario: A competition projected twice is one competition
      Given a block called "Block A" is added to "Spring Open"
      When its events are projected again
      And "Spring Open" is read for an app
      Then the competitions read are "Block A"

  Rule: The read model is rebuilt from the events alone

    Scenario: A tournament's players rebuilt are kept as they were
      Given the player "Sam Someone" is to have the handicap "5"
      And the player "Sam Someone" is added to "Spring Open"
      And the player "Alex Another" is added to "Spring Open"
      And the player "Alex Another" is archived
      When the read model is rebuilt from the events
      And the players of "Spring Open" are read back
      Then it is rebuilt without failing
      And 2 players are held
      And the player "Sam Someone" is held with the handicap "5"
      And the player "Alex Another" is held as archived

    Scenario: A rebuild forgets what the events do not say
      Given the player "Sam Someone" is added to "Spring Open"
      And a player is kept of "Spring Open" that no event says
      When the read model is rebuilt from the events
      And the players of "Spring Open" are read back
      Then it is rebuilt without failing
      And 1 player is held

    Scenario: A tournament's contents rebuilt are read as they were
      Given the player "Sam Someone" is to have the handicap "5"
      And the player "Sam Someone" is added to "Spring Open"
      And the player "Alex Another" is added to "Spring Open"
      And the player "Alex Another" is archived
      And a block called "Block A" is added to "Spring Open"
      And a block called "Block B" is added to "Spring Open"
      And the block "Block B" is moved up in "Spring Open"
      When the read model is rebuilt from the events
      And "Spring Open" is read for an app
      Then it is rebuilt without failing
      And the players read are "Sam Someone"
      And the player "Sam Someone" is read with the handicap "5"
      And the competitions read are "Block B" and "Block A"

    Scenario: A tournament's players rebuilt are read in the order they were moved to
      Given the player "Sam Someone" is added to "Spring Open"
      And the player "Alex Another" is added to "Spring Open"
      And the player "Alex Another" is moved up
      When the read model is rebuilt from the events
      And "Spring Open" is read for an app
      Then it is rebuilt without failing
      And the players read are "Alex Another" and "Sam Someone"

    Scenario: A tournament played by teams rebuilt is read as it was
      Given "Spring Open" is played by teams
      And the team "Australia" is added to "Spring Open" with the short name "AUS"
      And the team "England" is added to "Spring Open" with the short name "ENG"
      And the player "Pat Player" is added to the team "Australia" of "Spring Open"
      And the test between "Australia" and "England" is added to "Spring Open"
      And the team "England" of "Spring Open" is given the short name "EN"
      When the read model is rebuilt from the events
      And "Spring Open" is read for an app
      Then it is rebuilt without failing
      And the teams read are "Australia" and "England"
      And the team "Australia" is read with the players "Pat Player"
      And the competitions read are "AUS v EN"

    Scenario: A rebuild with the competitions' streams first is read as it was
      Given a block called "Block A" is added to "Spring Open"
      And the competitions' streams are to be rebuilt before the tournament's
      When the read model is rebuilt from the events
      And "Spring Open" is read for an app
      Then it is rebuilt without failing
      And the competitions read are "Block A"
