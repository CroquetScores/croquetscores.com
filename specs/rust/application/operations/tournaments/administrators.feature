@postgres
Feature: An administrator runs any tournament as its managers do

  An account that administers the site can do anything a tournament's
  managers can, to every tournament, without being made one of its managers
  (`domain/tournaments/tournament/only_managers.feature`). Whatever asks is
  told who is asking by the account it is asked by, which asks as an
  administrator while it holds the Administrator role
  (`domain/accounts/account/asker/asker.feature`), so what a manager may ask,
  an administrator may: changing the tournament, which is recorded as theirs;
  being answered what only a manager is, and what only a manager or a scorer
  is; and adding a game's score. An administrator is not among the managers
  answered, since being let through makes nobody a manager. Once the role is
  taken away, the account is refused as anybody with no part in the
  tournament is.

  The managers of a tournament are answered to an administrator twice over,
  since an administrator may also write to them
  (`managers_of_tournament.feature`); what these scenarios show is that the
  account asks as an administrator at all.

  Each operation's own feature says what it does; these scenarios say only
  that an administrator who is neither a manager nor a scorer of the
  tournament is let through each of them. They run against Postgres, with the
  application's event store and read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"
    And "admin@example.com" has an account, confirmed
    And "admin@example.com" has been given the role "Administrator"

  Rule: An administrator changes any tournament

    Scenario: An administrator archives a tournament they do not manage
      When the reader signed in to the account for "admin@example.com" archives the tournament
      Then the tournament is archived

    Scenario: What an administrator changes is recorded as theirs
      When the reader signed in to the account for "admin@example.com" archives the tournament
      Then the last thing the tournament recorded was caused by the account for "admin@example.com"

  Rule: An administrator is answered what only a manager is

    Scenario: An administrator is answered the managers of a tournament
      When the reader signed in to the account for "admin@example.com" lists the managers of the tournament
      Then 1 manager is answered

    Scenario: An administrator is not among the managers answered
      When the reader signed in to the account for "admin@example.com" lists the managers of the tournament
      Then the account for "admin@example.com" is not answered as a manager

  Rule: An administrator is answered what only a manager or a scorer is

    Scenario: An administrator is answered the games of a competition
      Given "organiser@example.com" has added the block "Block A"
      When the reader signed in to the account for "admin@example.com" lists the games of "Block A"
      Then no games are answered

    Scenario: An administrator is answered the players of a competition
      Given "organiser@example.com" has added the block "Block A"
      When the reader signed in to the account for "admin@example.com" lists the players of "Block A"
      Then no players of the competition are answered

    Scenario: An administrator is answered the players of a test
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has added the team "Australia"
      And "organiser@example.com" has added the team "England"
      And "organiser@example.com" has added the test
      When the reader signed in to the account for "admin@example.com" lists the players of the test "AUS v ENG"
      Then the first team of the test answered is "Australia"

  Rule: An administrator adds a game's score as a scorer can

    Scenario: An administrator adds a game
      Given "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has added the player "Alex Another"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A"
      When the reader signed in to the account for "admin@example.com" adds the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Block A"
      Then the competition "Block A" has the game of "Sam Someone" beating "Alex Another" 26 to 17

  Rule: Only an account holding the role is let through

    Background:
      Given "admin@example.com" has had the role "Administrator" taken away

    Scenario: An account the role was taken from is refused a change
      When the reader signed in to the account for "admin@example.com" archives the tournament
      Then it is refused with "Tournament.NotAManager"

    Scenario: An account the role was taken from is refused what only a manager is answered
      When the reader signed in to the account for "admin@example.com" lists the managers of the tournament
      Then it is refused with "Tournament.NotAManager"

    Scenario: An account the role was taken from is refused a game
      Given "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has added the player "Alex Another"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A"
      When the reader signed in to the account for "admin@example.com" adds the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Block A"
      Then it is refused with "Tournament.NotAManagerOrScorer"
