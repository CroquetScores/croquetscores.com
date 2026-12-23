@postgres
Feature: Adding a block to a tournament

  A manager of the tournament adds a block to it, and the account the reader
  is signed in to is who added it. The block is given a new id, and the answer
  is that id. Only the tournament's managers can: anybody else, a scorer among
  them, is refused with `Tournament.NotAManager`.

  The block's name, what each of its matches is the best of, the rounds it is
  played in and the tie break it goes by are asked their own rules on the way
  in, and a request that breaks one is refused with `Request.Invalid` and the
  first rule it breaks. What the tournament asks of a competition, a name no
  other has, a slug unlike every other's and an order above the rest, is the
  tournament's
  (`domain/tournaments/tournament/add_block/add_block.feature`).

  How the block is played and counted is asked as well: whether it is played
  under handicap, allows drawn results and counts towards the world rankings
  (`domain/tournaments/tournament/competition_rules/competition_rules.feature`).
  What is not said is the tournament's to decide. What the tournament refuses
  of those together is the tournament's to refuse, and so is said here as it
  refuses. A tie break not said is the one a block goes by unless told
  otherwise.

  The tournament is named by its id: one there is not is refused as
  `AddBlock.NoSuchTournament`, and one written as no id could be with the id's
  own code. A forgotten account adds nothing, and is refused with
  `Account.Forgotten`.

  The block is the best of 1 and played in 1 round, unless the scenario says
  otherwise. The scenarios run against Postgres, with the application's event
  store and read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"

  Rule: A sound block is added and kept

    Scenario: The block is one of the tournament's competitions
      When the reader signed in to the account for "organiser@example.com" adds the block "Block A"
      Then the tournament's competition "Block A" is a block

    Scenario: The block is the best of what it was added as
      Given the block is to be the best of 3
      When the reader signed in to the account for "organiser@example.com" adds the block "Block A"
      Then the tournament's competition "Block A" is the best of 3

    Scenario: The block is played in the rounds it was added as
      Given the block is to be played in 2 rounds
      When the reader signed in to the account for "organiser@example.com" adds the block "Block A"
      Then the tournament's competition "Block A" is played in 2 rounds

    Scenario: The answer is the block's id
      When the reader signed in to the account for "organiser@example.com" adds the block "Block A"
      Then it is answered with the id of the tournament's competition "Block A"

    Scenario: The block is given its slug by the tournament
      When the reader signed in to the account for "organiser@example.com" adds the block "Block A"
      Then the tournament's competition "Block A" has the slug "block-a"

    Scenario: A block whose name makes another's slug is given one of its own
      Given "organiser@example.com" has added the block "Block A"
      When the reader signed in to the account for "organiser@example.com" adds the block "Block-A"
      Then the tournament's competition "Block-A" has the slug "block-a-01"

    Scenario: A block added comes after the tournament's other competitions
      Given "organiser@example.com" has added the block "Block B"
      When the reader signed in to the account for "organiser@example.com" adds the block "Block A"
      Then the tournament's last competition is "Block A"

    Scenario: A block added is not archived
      When the reader signed in to the account for "organiser@example.com" adds the block "Block A"
      Then the tournament's competition "Block A" is not archived

    Scenario: Adding the block is recorded as done by whoever asked
      When the reader signed in to the account for "organiser@example.com" adds the block "Block A"
      Then the last thing the tournament recorded was caused by the account for "organiser@example.com"

    Scenario: Adding the block is recorded as happening when it was asked for
      When the reader signed in to the account for "organiser@example.com" adds the block "Block A"
      Then the last thing the tournament recorded happened at "2026-09-26T10:00:00.000Z"

    Scenario: Adding the block is the one thing recorded
      When the reader signed in to the account for "organiser@example.com" adds the block "Block A"
      Then one thing more is recorded of the tournament

  Rule: How the block is played and counted is kept

    Scenario: A block asked to be played under handicap is
      Given the competition is to be played under handicap
      When the reader signed in to the account for "organiser@example.com" adds the block "Block A"
      Then the tournament's competition "Block A" is played under handicap

    Scenario: A block played under handicap and asked nothing more does not count towards the world rankings
      Given the competition is to be played under handicap
      When the reader signed in to the account for "organiser@example.com" adds the block "Block A"
      Then the tournament's competition "Block A" does not count towards the world rankings

    Scenario: A block asked nothing is not played under handicap
      When the reader signed in to the account for "organiser@example.com" adds the block "Block A"
      Then the tournament's competition "Block A" is not played under handicap

    Scenario: A block asked to allow drawn results does
      Given the competition is to allow drawn results
      When the reader signed in to the account for "organiser@example.com" adds the block "Block A"
      Then the tournament's competition "Block A" allows drawn results

    Scenario: A block asked nothing does not allow drawn results
      When the reader signed in to the account for "organiser@example.com" adds the block "Block A"
      Then the tournament's competition "Block A" does not allow drawn results

    Scenario: A block asked nothing counts towards the world rankings
      When the reader signed in to the account for "organiser@example.com" adds the block "Block A"
      Then the tournament's competition "Block A" counts towards the world rankings

    Scenario: A block asked not to count towards the world rankings does not
      Given the competition is said not to count towards the world rankings
      When the reader signed in to the account for "organiser@example.com" adds the block "Block A"
      Then the tournament's competition "Block A" does not count towards the world rankings

    Scenario: A block played under handicap asked to count towards the world rankings is refused as the tournament refuses it
      Given the competition is to be played under handicap
      And the competition is said to count towards the world rankings
      When the reader signed in to the account for "organiser@example.com" adds the block "Block A"
      Then it is refused with "Tournament.HandicapInWorldRankings"

  Rule: How the block tells apart players level on matches won is kept

    Scenario: A block asked nothing goes by net games then net hoops then who beat who
      When the reader signed in to the account for "organiser@example.com" adds the block "Block A"
      Then the tournament's competition "Block A" goes by the tie break "net-games-net-hoops-who-beat-who"

    Scenario Outline: A block asked for a tie break goes by it
      Given the block is to go by the tie break "<code>"
      When the reader signed in to the account for "organiser@example.com" adds the block "Block A"
      Then the tournament's competition "Block A" goes by the tie break "<code>"

      Examples:
        | code                             |
        | net-games-net-hoops-who-beat-who |
        | who-beat-who                     |
        | other                            |

  Rule: Each value must break none of its own rules

    Scenario Outline: A name that breaks a rule is refused for it
      When the reader signed in to the account for "organiser@example.com" adds the block "<name>"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "<code>"

      Examples:
        | name | code                            |
        |      | CompetitionName.Missing         |
        | ???  | CompetitionName.NoLetterOrDigit |

    Scenario: The rule a name breaks is about the name
      When the reader signed in to the account for "organiser@example.com" adds the block "???"
      Then the first rule broken is "CompetitionName.NoLetterOrDigit"
      And that rule is about the competition's name

    Scenario: A best-of that could not be one is refused for it
      Given the block is to be the best of 0
      When the reader signed in to the account for "organiser@example.com" adds the block "Block A"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "BestOf.TooSmall"

    Scenario: The rule a best-of breaks is about what each match is the best of
      Given the block is to be the best of 0
      When the reader signed in to the account for "organiser@example.com" adds the block "Block A"
      Then the first rule broken is "BestOf.TooSmall"
      And that rule is about what each match is the best of

    Scenario: A number of rounds that could not be one is refused for it
      Given the block is to be played in 0 rounds
      When the reader signed in to the account for "organiser@example.com" adds the block "Block A"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "Rounds.TooSmall"

    Scenario: The rule a number of rounds breaks is about the rounds
      Given the block is to be played in 0 rounds
      When the reader signed in to the account for "organiser@example.com" adds the block "Block A"
      Then the first rule broken is "Rounds.TooSmall"
      And that rule is about the rounds

    Scenario: A tie break that is none of them is refused for it
      Given the block is to go by the tie break "net-hoops"
      When the reader signed in to the account for "organiser@example.com" adds the block "Block A"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "TieBreak.Unknown"

    Scenario: The rule a tie break breaks is about the tie break
      Given the block is to go by the tie break "net-hoops"
      When the reader signed in to the account for "organiser@example.com" adds the block "Block A"
      Then the first rule broken is "TieBreak.Unknown"
      And that rule is about the tie break

    Scenario: Every rule broken is named
      Given the block is to be the best of 0
      And the block is to be played in 0 rounds
      When the reader signed in to the account for "organiser@example.com" adds the block "???"
      Then the first rule broken is "CompetitionName.NoLetterOrDigit"
      And the next rule broken is "BestOf.TooSmall"
      And the next rule broken is "Rounds.TooSmall"

    Scenario: A block that breaks a rule is not added
      Given the block is to be the best of 0
      When the reader signed in to the account for "organiser@example.com" adds the block "Block A"
      Then the tournament has no competitions

  Rule: What the tournament asks of its competitions is the tournament's to refuse

    Scenario: A name another competition has is refused as the tournament refuses it
      Given "organiser@example.com" has added the block "Block A"
      When the reader signed in to the account for "organiser@example.com" adds the block "block a"
      Then it is refused with "Tournament.CompetitionNameTaken"

    Scenario: Adding a block to a tournament played by teams is refused as the tournament refuses it
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      When the reader signed in to the account for "organiser@example.com" adds the block "Block A"
      Then it is refused with "Tournament.PlayedByTeams"

    Scenario: Adding a block to an archived tournament is refused as the tournament refuses it
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the reader signed in to the account for "organiser@example.com" adds the block "Block A"
      Then it is refused with "Tournament.Archived"

    Scenario: A block refused is not added
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the reader signed in to the account for "organiser@example.com" adds the block "Block A"
      Then the tournament has no competitions

  Rule: Only a tournament there is, named by its id, can have a block added

    Scenario: Adding a block to a tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" adds the block "Block A"
      Then it is refused with "AddBlock.NoSuchTournament"

    Scenario: A tournament written as no tournament's id is refused
      Given the tournament asked about is written as "tournament/nothing"
      When the reader signed in to the account for "organiser@example.com" adds the block "Block A"
      Then it is refused with "Id.Malformed"

  Rule: Only a manager of the tournament can ask for this

    Scenario: A reader who does not manage the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" adds the block "Block A"
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" adds the block "Block A"
      Then it is refused with "Tournament.NotAManager"

    Scenario: An account written as no account's id is refused
      When the reader signed in to the account written as "account/nothing" adds the block "Block A"
      Then it is refused with "Id.Malformed"

  Rule: A forgotten account adds nothing

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account adds the block "Block A"
      Then it is refused with "Account.Forgotten"
