@postgres
Feature: Adding a player to a tournament

  A manager of the tournament can add a player to it, and the account they are
  signed in to is who added them. The tournament is named by its id; one there
  is not is refused as `AddPlayer.NoSuchTournament`. The player is given a new
  id, and the answer is that id. Only the tournament's managers can: anybody
  else, a scorer among them, is refused with `Tournament.NotAManager`
  (`domain/tournaments/tournament/only_managers.feature`).

  The player's name, what they represent, their handicap, the flag they fly
  and their world ranking name are asked their own rules on the way in, and a request that
  breaks one is refused with `Request.Invalid` and the first rule it breaks.
  What the tournament asks of a player — that no other has their name,
  archived or not, however it is capitalised — is the tournament's to refuse
  (`domain/tournaments/tournament/add_player`).

  A player may be added tied to the world ranking player their world ranking
  name was chosen as, by the site's id for them, so that two players of one
  name are told apart; the tie is the tournament's to keep, and is not looked
  up, so it has no rules of its own here.

  A forgotten account adds nobody, and is refused with `Account.Forgotten`.

  These scenarios add the player "Sam Someone", representing nothing and
  flying no flag, unless they say otherwise. They run against Postgres, with
  the application's event store and read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"

  Rule: A sound player is added and kept

    Scenario: The player is one of the tournament's players
      When the reader signed in to the account for "organiser@example.com" adds the player
      Then "Sam Someone" is one of the tournament's players

    Scenario: The answer is the player's id
      When the reader signed in to the account for "organiser@example.com" adds the player
      Then it is answered with the id of the tournament's player "Sam Someone"

    Scenario: The player is called what they were added called
      Given the player's name is to be "Alex Another"
      When the reader signed in to the account for "organiser@example.com" adds the player
      Then the player added is called "Alex Another"

    Scenario: The player represents what they were added representing
      Given the player is to represent "Canterbury Croquet Club"
      When the reader signed in to the account for "organiser@example.com" adds the player
      Then the player added represents "Canterbury Croquet Club"

    Scenario: The player flies the flag they were added flying
      Given the player is to fly the flag "nz"
      When the reader signed in to the account for "organiser@example.com" adds the player
      Then the player added flies the flag "nz"

    Scenario: The player has the handicap they were added with
      Given the player is to have the handicap "4"
      When the reader signed in to the account for "organiser@example.com" adds the player
      Then the player added has the handicap "4"

    Scenario: The player has the world ranking name they were added with
      Given the player is to have the world ranking name "Samuel Someone"
      When the reader signed in to the account for "organiser@example.com" adds the player
      Then the player added has the world ranking name "Samuel Someone"

    Scenario: The player is tied to the world ranking player they were added with
      Given the player is to be tied to the world ranking player whose id is "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      When the reader signed in to the account for "organiser@example.com" adds the player
      Then the player added is tied to the world ranking player whose id is "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"

    Scenario: Adding the player is recorded as done by whoever asked
      When the reader signed in to the account for "organiser@example.com" adds the player
      Then the last thing the tournament recorded was caused by the account for "organiser@example.com"

  Rule: Each value must break none of its own rules

    Scenario Outline: A value that breaks a rule is refused for it
      Given the player's name is to be "<name>"
      And the player is to fly the flag "<flag>"
      When the reader signed in to the account for "organiser@example.com" adds the player
      Then it is refused with "Request.Invalid"
      And the first rule broken is "<code>"

      Examples:
        | name        | flag | code                             |
        |             | nz   | PersonName.Missing               |
        | Sa          | nz   | PersonName.TooShort              |
        | Sam Someone | zz   | TournamentPlayer.NoSuchFlag      |
        | Bye         | nz   | TournamentPlayer.NamedBye        |
        | — ! —       | nz   | TournamentPlayer.NoLetterOrDigit |

    Scenario: A world ranking name that breaks a rule is refused for it
      Given the player is to have the world ranking name "Sa"
      When the reader signed in to the account for "organiser@example.com" adds the player
      Then it is refused with "Request.Invalid"
      And the first rule broken is "WorldRankingName.TooShort"

    Scenario: A player who breaks a rule is not added
      Given the player's name is to be "Sa"
      When the reader signed in to the account for "organiser@example.com" adds the player
      Then the tournament has no players

    Scenario: A player who breaks a rule records nothing
      Given the player's name is to be "Sa"
      When the reader signed in to the account for "organiser@example.com" adds the player
      Then nothing more is recorded of the tournament

  Rule: What the tournament asks of its players is the tournament's to refuse

    Scenario: A name another player has is refused as the tournament refuses it
      Given "organiser@example.com" has added the player "Sam Someone"
      And the player's name is to be "SAM SOMEONE"
      When the reader signed in to the account for "organiser@example.com" adds the player
      Then it is refused with "Tournament.PlayerNameTaken"

    Scenario: Adding a player to a tournament played by teams is refused as the tournament refuses it
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      When the reader signed in to the account for "organiser@example.com" adds the player
      Then it is refused with "Tournament.PlayedByTeams"

    Scenario: Adding a player to an archived tournament is refused as the tournament refuses it
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the reader signed in to the account for "organiser@example.com" adds the player
      Then it is refused with "Tournament.Archived"

  Rule: Only a tournament there is can have a player added

    Scenario: Adding a player to a tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" adds the player
      Then it is refused with "AddPlayer.NoSuchTournament"

    Scenario: A tournament written as no tournament's id is refused
      Given the tournament asked about is written as "tournament/nothing"
      When the reader signed in to the account for "organiser@example.com" adds the player
      Then it is refused with "Id.Malformed"

    Scenario: An account written as no account's id is refused
      When the reader signed in to the account written as "account/nothing" adds the player
      Then it is refused with "Id.Malformed"

  Rule: Only a manager of the tournament can ask for this

    Scenario: A reader who does not manage the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" adds the player
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" adds the player
      Then it is refused with "Tournament.NotAManager"

  Rule: A forgotten account adds nobody

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account adds the player
      Then it is refused with "Account.Forgotten"
