@postgres
Feature: Changing a tournament player's world ranking name alone

  An account that holds the world ranking officer's role for a tournament's
  sport may change the world ranking name of any player in it, and nothing
  else about them, whether or not it has a part in the tournament; so may the
  tournament's managers
  (`domain/tournaments/tournament/change_world_ranking_name/change_world_ranking_name.feature`).
  The account the reader is signed in to is who changed it. Anybody else, a
  scorer among them, is refused with `Tournament.NotAManagerOrRankingOfficer`.

  The tournament and the player are named by their ids; a tournament there is
  not is refused as `ChangePlayerWorldRankingName.NoSuchTournament`, and a
  player it does not have as `Tournament.NoSuchPlayer`. The world ranking name
  is asked its own rules on the way in, and one that breaks one is refused
  with `Request.Invalid` and the first rule it breaks. A forgotten account
  changes nothing, and is refused with `Account.Forgotten`.

  The change ties the player to the world ranking player it gives, and to
  nobody where it gives none, as an update does (`update_player.feature`).

  These scenarios change the world ranking name of the player last added to
  "Samuel Someone", unless they say otherwise. They run against Postgres, with
  the application's event store and read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has added the player "Sam Someone"
    And "ranker@example.com" has an account, confirmed
    And "ranker@example.com" has been given the role "AC World Ranking Officer"

  Rule: A world ranking officer or a manager changes it

    Scenario: A world ranking officer changes a player's world ranking name
      When the reader signed in to the account for "ranker@example.com" changes the player's world ranking name
      Then the player added has the world ranking name "Samuel Someone"

    Scenario: What a world ranking officer changes is recorded as theirs
      When the reader signed in to the account for "ranker@example.com" changes the player's world ranking name
      Then the last thing the tournament recorded was caused by the account for "ranker@example.com"

    Scenario: A manager changes a player's world ranking name
      When the reader signed in to the account for "organiser@example.com" changes the player's world ranking name
      Then the player added has the world ranking name "Samuel Someone"

    Scenario: The change ties the player to the world ranking player it gives
      Given the change ties the player to the world ranking player whose id is "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      When the reader signed in to the account for "ranker@example.com" changes the player's world ranking name
      Then the player added is tied to the world ranking player whose id is "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"

    Scenario: What the change is recorded as happening at is when it was asked for
      When the reader signed in to the account for "ranker@example.com" changes the player's world ranking name
      Then the last thing the tournament recorded happened at "2026-09-26T10:00:00.000Z"

    Scenario: The player is still called what they were
      Given "organiser@example.com" has added the player "Alex Another"
      When the reader signed in to the account for "ranker@example.com" changes the player's world ranking name
      Then the player added is called "Alex Another"

    Scenario: The player still represents what they did
      Given the player is to represent "Canterbury Croquet Club"
      And "organiser@example.com" has added the player "Alex Another"
      When the reader signed in to the account for "ranker@example.com" changes the player's world ranking name
      Then the player added represents "Canterbury Croquet Club"

    Scenario: The player still has the handicap they had
      Given the player is to have the handicap "4"
      And "organiser@example.com" has added the player "Alex Another"
      When the reader signed in to the account for "ranker@example.com" changes the player's world ranking name
      Then the player added has the handicap "4"

    Scenario: The player still flies the flag they did
      Given the player is to fly the flag "nz"
      And "organiser@example.com" has added the player "Alex Another"
      When the reader signed in to the account for "ranker@example.com" changes the player's world ranking name
      Then the player added flies the flag "nz"

    Scenario: A blank world ranking name leaves the player known by their name
      Given the world ranking name is to be "Samuel Someone"
      And the reader signed in to the account for "ranker@example.com" has changed the player's world ranking name
      And the world ranking name is to be ""
      When the reader signed in to the account for "ranker@example.com" changes the player's world ranking name
      Then the player added has the world ranking name "Sam Someone"

    Scenario: Changing it to what it is records nothing
      Given the world ranking name is to be "Sam Someone"
      When the reader signed in to the account for "ranker@example.com" changes the player's world ranking name
      Then nothing more is recorded of the tournament

  Rule: Nobody else changes it

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" changes the player's world ranking name
      Then it is refused with "Tournament.NotAManagerOrRankingOfficer"

    Scenario: An account the role was taken from is refused
      Given "ranker@example.com" has had the role "AC World Ranking Officer" taken away
      When the reader signed in to the account for "ranker@example.com" changes the player's world ranking name
      Then it is refused with "Tournament.NotAManagerOrRankingOfficer"

    Scenario: A world ranking officer of another sport is refused
      Given "golfer@example.com" has an account, confirmed
      And "golfer@example.com" has been given the role "GC World Ranking Officer"
      When the reader signed in to the account for "golfer@example.com" changes the player's world ranking name
      Then it is refused with "Tournament.NotAManagerOrRankingOfficer"

  Rule: The world ranking name must break none of its own rules

    Scenario: A world ranking name that breaks a rule is refused for it
      Given the world ranking name is to be "Sa"
      When the reader signed in to the account for "ranker@example.com" changes the player's world ranking name
      Then it is refused with "Request.Invalid"
      And the first rule broken is "WorldRankingName.TooShort"

    Scenario: A world ranking name that breaks a rule changes nothing
      Given the world ranking name is to be "Sa"
      When the reader signed in to the account for "ranker@example.com" changes the player's world ranking name
      Then nothing more is recorded of the tournament

  Rule: What the tournament asks is the tournament's to refuse

    Scenario: An archived tournament is refused
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the reader signed in to the account for "ranker@example.com" changes the player's world ranking name
      Then it is refused with "Tournament.Archived"

    Scenario: A sport with no world rankings is refused
      Given the tournament has been moved to the sport "rc"
      When the reader signed in to the account for "organiser@example.com" changes the player's world ranking name
      Then it is refused with "Tournament.NoWorldRankings"

    Scenario: A player the tournament does not have is refused
      Given the player asked about is one there is not
      When the reader signed in to the account for "ranker@example.com" changes the player's world ranking name
      Then it is refused with "Tournament.NoSuchPlayer"

  Rule: Only a tournament there is, and a player written as one, can be asked about

    Scenario: A tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "ranker@example.com" changes the player's world ranking name
      Then it is refused with "ChangePlayerWorldRankingName.NoSuchTournament"

    Scenario: A tournament written as no tournament's id is refused
      Given the tournament asked about is written as "tournament/nothing"
      When the reader signed in to the account for "ranker@example.com" changes the player's world ranking name
      Then it is refused with "Id.Malformed"

    Scenario: A player written as no player's id is refused
      Given the player asked about is written as "tournament-player/nothing"
      When the reader signed in to the account for "ranker@example.com" changes the player's world ranking name
      Then it is refused with "Id.Malformed"

    Scenario: An account written as no account's id is refused
      When the reader signed in to the account written as "account/nothing" changes the player's world ranking name
      Then it is refused with "Id.Malformed"

  Rule: A forgotten account changes nothing

    Scenario: A forgotten account is refused
      Given the account for "ranker@example.com" is taken hold of
      And the account for "ranker@example.com" has been forgotten
      When the reader signed in to that account changes the player's world ranking name
      Then it is refused with "Account.Forgotten"
