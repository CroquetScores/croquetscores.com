@postgres
Feature: The name the world rankings know a team's player by, through the website's own interface

  A manager or a world ranking officer changes the name the world rankings
  know a team's player by. A tournament, a team and a player are named in the
  address by the part of their ids after the slash. A tournament's teams and
  their players are listed and corrected, and a test corrected, through the
  API (`api/v1/teams_corrected`).

  Each is asked of the website's own interface, which knows the reader by the
  session their browser holds and by nothing else: a key does not stand in for
  the session. A reader who is not signed in is told so.

  No browser is needed: these scenarios send plain requests.

  Background:
    Given a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, called "Ollie Organiser"
    And "scorer@example.com" has an account, confirmed, called "Sue Scorer"
    And "reader@example.com" has an account, confirmed, called "Rae Reader"
    And the tournament is to be played in the format "Interstate Shield"
    And "organiser@example.com" has created the tournament "Spring Tests"
    And "organiser@example.com" has made "scorer@example.com" a scorer of "Spring Tests"
    And the team is to be known for short as "AUS"
    And "organiser@example.com" has added the team "Australia" to "Spring Tests"
    And the team is to be known for short as "ENG"
    And "organiser@example.com" has added the team "England" to "Spring Tests"
    And "organiser@example.com" has added the player "Sam Someone" to the team "Australia" of "Spring Tests"
    And "organiser@example.com" has added the player "Alex Another" to the team "Australia" of "Spring Tests"
    And "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"

  Rule: A manager or a world ranking officer changes the name the world rankings know a team's player by

    That name alone is changed, and nothing else about the player, tied to
    the world ranking player sent with it, as a tournament's player's is
    (`tournament_players.feature`).

    Scenario: A manager changes it
      Given the caller is signed in as "organiser@example.com"
      And the world ranking name to set for a team's player is "Samuel Someone"
      When the world ranking name of the team's player "Sam Someone" of "Australia" in "Spring Tests" is changed
      Then the website accepts it

    Scenario: The world ranking name is tied to the world ranking player sent with it
      Given the association croquet players include "Samuel Someone"
      And the caller is signed in as "organiser@example.com"
      And the world ranking name to set for a team's player is "Samuel Someone"
      And the world ranking player to tie it to is "Samuel Someone"
      When the world ranking name of the team's player "Sam Someone" of "Australia" in "Spring Tests" is changed
      Then the player "Sam Someone" of the team "Australia" of "Spring Tests" is tied to the world ranking player "Samuel Someone"

    Scenario: The new name is listed afterwards
      Given the caller is signed in as "organiser@example.com"
      And the world ranking name to set for a team's player is "Samuel Someone"
      And the world ranking name of the team's player "Sam Someone" of "Australia" in "Spring Tests" is changed
      When the players of the team "Australia" of "Spring Tests" are asked for
      Then the team's player "Sam Someone" listed is known to the world rankings as "Samuel Someone"

    Scenario: A world ranking officer with no part in the tournament changes it
      Given "reader@example.com" has been given the role "AC World Ranking Officer"
      And the caller is signed in as "reader@example.com"
      And the world ranking name to set for a team's player is "Samuel Someone"
      When the world ranking name of the team's player "Sam Someone" of "Australia" in "Spring Tests" is changed
      Then the website accepts it

    Scenario: A name that is too short is refused
      Given the caller is signed in as "organiser@example.com"
      And the world ranking name to set for a team's player is "S"
      When the world ranking name of the team's player "Sam Someone" of "Australia" in "Spring Tests" is changed
      Then the website names the broken rule "WorldRankingName.TooShort"

    Scenario: A scorer may not change it
      Given the caller is signed in as "scorer@example.com"
      And the world ranking name to set for a team's player is "Samuel Someone"
      When the world ranking name of the team's player "Sam Someone" of "Australia" in "Spring Tests" is changed
      Then the website refuses it with "Tournament.NotAManagerOrRankingOfficer"

    Scenario: A reader with no part in the tournament may not change it
      Given the caller is signed in as "reader@example.com"
      And the world ranking name to set for a team's player is "Samuel Someone"
      When the world ranking name of the team's player "Sam Someone" of "Australia" in "Spring Tests" is changed
      Then the website refuses it with "Tournament.NotAManagerOrRankingOfficer"

    Scenario: A reader who is not signed in is told so
      Given the world ranking name to set for a team's player is "Samuel Someone"
      When the world ranking name of the team's player "Sam Someone" of "Australia" in "Spring Tests" is changed
      Then the website says the reader is not signed in

    Scenario: A key does not stand in for the session
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      And the world ranking name to set for a team's player is "Samuel Someone"
      When the world ranking name of the team's player "Sam Someone" of "Australia" in "Spring Tests" is changed
      Then the website says the reader is not signed in
