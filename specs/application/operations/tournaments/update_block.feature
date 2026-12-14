@postgres
Feature: Changing what a tournament's block is

  A manager of the tournament corrects one of its blocks, and the account the
  reader is signed in to is who corrected it. Only the tournament's managers
  can: anybody else, a scorer among them, is refused with
  `Tournament.NotAManager`.

  An update says the block's name, what each of its matches is the best of
  and the rounds it is played in again, each asked its own rules on the way
  in, and a request that breaks one is refused with `Request.Invalid` and the
  first rule it breaks. It may say the tie break the block goes by, asked its
  own rule as well, and says none to leave the block going by what it went
  by. The block keeps its slug and its order. An update that changes nothing
  records nothing. What else the tournament asks of a block updated, a name
  no other competition has among it, is the tournament's to refuse
  (`domain/tournaments/tournament/update_block/update_block.feature`).

  An update may say how the block is played and counted. A block with any
  game kept, an archived one among them since it can be restored, is not
  switched to or from Advantage, since a game of one is kept as a scoring
  fraction and a game of the other as the points typed. Whether it has any is
  not the tournament's to know, so the application asks its games
  (`games.feature`), and only where the update says the rules, since only
  then can it switch.

  The tournament and the block are named by their ids. A tournament there is
  not is refused as `UpdateBlock.NoSuchTournament`, a competition it does not
  have with `Tournament.NoSuchCompetition`, one that is not a block with
  `Tournament.NotABlock`, and an id written as no id could be with the id's
  own code. A forgotten account changes nothing, and is refused with
  `Account.Forgotten`.

  The block a scenario updates is the one it names. An update says the block
  again as it is, but for what the scenario says it changes, and what it says
  is said of that update alone. Adding players,
  entering them and their games are not yet operations of their own, so the
  scenarios make them as the tournament's manager would. They run against
  Postgres, with the application's event store and read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has added the block "Block A"

  Rule: A sound update is kept

    Scenario: The block is called what it was updated to
      Given the update calls the competition "Block One"
      When the reader signed in to the account for "organiser@example.com" updates the block "Block A"
      Then the tournament's competition "Block One" is a block

    Scenario: The block keeps its slug
      Given the update calls the competition "Block One"
      When the reader signed in to the account for "organiser@example.com" updates the block "Block A"
      Then the tournament's competition "Block One" has the slug "block-a"

    Scenario: The block keeps its place among the tournament's competitions
      Given "organiser@example.com" has added the block "Block B"
      And the update calls the competition "Block One"
      When the reader signed in to the account for "organiser@example.com" updates the block "Block A"
      Then the tournament's last competition is "Block B"

    Scenario: The block is the best of what it was updated to
      Given the update makes the competition the best of 3
      When the reader signed in to the account for "organiser@example.com" updates the block "Block A"
      Then the tournament's competition "Block A" is the best of 3

    Scenario: The block is played in the rounds it was updated to
      Given the update makes the block played in 3 rounds
      When the reader signed in to the account for "organiser@example.com" updates the block "Block A"
      Then the tournament's competition "Block A" is played in 3 rounds

    Scenario: Updating the block is recorded as done by whoever asked
      Given the update calls the competition "Block One"
      When the reader signed in to the account for "organiser@example.com" updates the block "Block A"
      Then the last thing the tournament recorded was caused by the account for "organiser@example.com"

    Scenario: Updating the block is recorded as happening when it was asked for
      Given the update calls the competition "Block One"
      When the reader signed in to the account for "organiser@example.com" updates the block "Block A"
      Then the last thing the tournament recorded happened at "2026-09-26T10:00:00.000Z"

    Scenario: Updating the block is the one thing recorded
      Given the update calls the competition "Block One"
      When the reader signed in to the account for "organiser@example.com" updates the block "Block A"
      Then one thing more is recorded of the tournament

    Scenario: An update that changes nothing records nothing
      When the reader signed in to the account for "organiser@example.com" updates the block "Block A"
      Then nothing more is recorded of the tournament

  Rule: How the block tells apart players level on matches won is kept

    Scenario: The block goes by the tie break it was updated to
      Given the update makes the block go by the tie break "who-beat-who"
      When the reader signed in to the account for "organiser@example.com" updates the block "Block A"
      Then the tournament's competition "Block A" goes by the tie break "who-beat-who"

    Scenario: An update that says no tie break leaves the block going by what it went by
      Given the update makes the block go by the tie break "who-beat-who"
      And "organiser@example.com" has updated the block "Block A"
      And the update calls the competition "Block One"
      When the reader signed in to the account for "organiser@example.com" updates the block "Block A"
      Then the tournament's competition "Block One" goes by the tie break "who-beat-who"

  Rule: How the block is played and counted is kept where the update says it

    Scenario: A block updated to be played under handicap is
      Given the update says the competition is played under handicap
      When the reader signed in to the account for "organiser@example.com" updates the block "Block A"
      Then the tournament's competition "Block A" is played under handicap

    Scenario: An update that says no rules leaves the block played as it was
      Given the update says the competition is played under handicap
      And "organiser@example.com" has updated the block "Block A"
      And the update calls the competition "Block One"
      When the reader signed in to the account for "organiser@example.com" updates the block "Block A"
      Then the tournament's competition "Block One" is played under handicap

  Rule: Each value must break none of its own rules

    Scenario: A name that breaks a rule is refused for it
      Given the update calls the competition "???"
      When the reader signed in to the account for "organiser@example.com" updates the block "Block A"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "CompetitionName.NoLetterOrDigit"

    Scenario: The rule a name breaks is about the name
      Given the update calls the competition "???"
      When the reader signed in to the account for "organiser@example.com" updates the block "Block A"
      Then the first rule broken is "CompetitionName.NoLetterOrDigit"
      And that rule is about the competition's name

    Scenario: A best-of that could not be one is refused for it
      Given the update makes the competition the best of 0
      When the reader signed in to the account for "organiser@example.com" updates the block "Block A"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "BestOf.TooSmall"

    Scenario: A number of rounds that could not be one is refused for it
      Given the update makes the block played in 0 rounds
      When the reader signed in to the account for "organiser@example.com" updates the block "Block A"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "Rounds.TooSmall"

    Scenario: A tie break that is none of them is refused for it
      Given the update makes the block go by the tie break "net-hoops"
      When the reader signed in to the account for "organiser@example.com" updates the block "Block A"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "TieBreak.Unknown"

    Scenario: An update that breaks a rule changes nothing
      Given the update makes the competition the best of 0
      When the reader signed in to the account for "organiser@example.com" updates the block "Block A"
      Then nothing more is recorded of the tournament

  Rule: What the tournament asks is the tournament's to refuse

    Scenario: A name another competition has is refused as the tournament refuses it
      Given "organiser@example.com" has added the block "Block B"
      And the update calls the competition "block b"
      When the reader signed in to the account for "organiser@example.com" updates the block "Block A"
      Then it is refused with "Tournament.CompetitionNameTaken"

    Scenario: Updating a knockout as a block is refused as the tournament refuses it
      Given the tournament has the knockout "Main Event"
      When the reader signed in to the account for "organiser@example.com" updates the block "Main Event"
      Then it is refused with "Tournament.NotABlock"

    Scenario: Updating an archived block is refused as the tournament refuses it
      Given the competition is archived
      And the competition asked about is the one looked at
      When the reader signed in to the account for "organiser@example.com" updates the block "Block A"
      Then it is refused with "Tournament.CompetitionArchived"

    Scenario: Updating a block of an archived tournament is refused as the tournament refuses it
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the reader signed in to the account for "organiser@example.com" updates the block "Block A"
      Then it is refused with "Tournament.Archived"

    Scenario: Updating a competition the tournament does not have is refused as the tournament refuses it
      Given the competition asked about is one the tournament does not have
      When the reader signed in to the account for "organiser@example.com" updates the block "Block A"
      Then it is refused with "Tournament.NoSuchCompetition"

    Scenario: An update refused changes nothing
      Given "organiser@example.com" has archived the tournament "Spring Open"
      And the update calls the competition "Block One"
      When the reader signed in to the account for "organiser@example.com" updates the block "Block A"
      Then the tournament's competition "Block A" is a block

  Rule: Only a tournament there is, and a competition written as one, can be asked about

    Scenario: Updating a block in a tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" updates the block "Block A"
      Then it is refused with "UpdateBlock.NoSuchTournament"

    Scenario: A tournament written as no tournament's id is refused
      Given the tournament asked about is written as "tournament/nothing"
      When the reader signed in to the account for "organiser@example.com" updates the block "Block A"
      Then it is refused with "Id.Malformed"

    Scenario: A competition written as no competition's id is refused
      Given the competition asked about is written as "competition/nothing"
      When the reader signed in to the account for "organiser@example.com" updates the block "Block A"
      Then it is refused with "Id.Malformed"

  Rule: Only a manager of the tournament can ask for this

    Scenario: A reader who does not manage the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" updates the block "Block A"
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" updates the block "Block A"
      Then it is refused with "Tournament.NotAManager"

    Scenario: An account written as no account's id is refused
      When the reader signed in to the account written as "account/nothing" updates the block "Block A"
      Then it is refused with "Id.Malformed"

  Rule: A forgotten account changes nothing

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account updates the block "Block A"
      Then it is refused with "Account.Forgotten"

  Rule: A block with any game kept is not switched to or from Advantage

    Background:
      Given the sport "gc"
      And "organiser@example.com" has created the tournament "Spring Golf"
      And "organiser@example.com" has added the block "Block A"
      And the tournament has the player "Sam Someone"
      And the tournament has the player "Alex Another"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition

    Scenario: A block with a game is not switched to Advantage
      Given "Sam Someone" has beaten "Alex Another" in the competition
      And the update says the competition is Advantage
      When the reader signed in to the account for "organiser@example.com" updates the block "Block A"
      Then it is refused with "Tournament.AdvantageHasGames"

    Scenario: A block whose only game is archived is not switched to Advantage
      Given "Sam Someone" has beaten "Alex Another" in the competition
      And the last game is archived
      And the update says the competition is Advantage
      When the reader signed in to the account for "organiser@example.com" updates the block "Block A"
      Then it is refused with "Tournament.AdvantageHasGames"

    Scenario: A block with no game is switched to Advantage
      Given the update says the competition is Advantage
      When the reader signed in to the account for "organiser@example.com" updates the block "Block A"
      Then the tournament's competition "Block A" is Advantage

    Scenario: A block with a game is updated where the update says no rules
      Given "Sam Someone" has beaten "Alex Another" in the competition
      And the update calls the competition "Block One"
      When the reader signed in to the account for "organiser@example.com" updates the block "Block A"
      Then the tournament's competition "Block One" is a block
