@postgres
Feature: Changing what a tournament's Swiss is

  A Swiss is corrected as a block is (`update_block.feature`): by a manager of
  the tournament, and the account the reader is signed in to is who corrected
  it. Only the tournament's managers can: anybody else, a scorer among them,
  is refused with `Tournament.NotAManager`.

  An update says the Swiss's name and what each of its matches is the best of
  again, each asked its own rules on the way in, and a request that breaks one
  is refused with `Request.Invalid` and the first rule it breaks. The Swiss
  keeps its slug and its order, and an update that changes nothing records
  nothing. An update may say how the Swiss is played and counted, and a Swiss
  with any game kept is not switched to or from Advantage, which the
  application asks its games, as it does for a block. What else the
  tournament asks of a Swiss updated is the tournament's to refuse
  (`domain/tournaments/tournament/update_swiss/update_swiss.feature`).

  The tournament and the Swiss are named by their ids. A tournament there is
  not is refused as `UpdateSwiss.NoSuchTournament`, a competition it does not
  have with `Tournament.NoSuchCompetition`, one that is not a Swiss with
  `Tournament.NotASwiss`, and an id written as no id could be with the id's
  own code. A forgotten account changes nothing, and is refused with
  `Account.Forgotten`.

  This says again only enough of what updating a block says to show that it
  holds for a Swiss. An update says the Swiss again as it is, but for what the
  scenario says it changes. Adding players, entering them and their games are
  not yet operations of their own, so the scenarios make them as the
  tournament's manager would. They run against Postgres, with the
  application's event store and read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has added the Swiss "Swiss"

  Rule: A sound update is kept

    Scenario: The Swiss is called what it was updated to
      Given the update calls the competition "Swiss Stage"
      When the reader signed in to the account for "organiser@example.com" updates the Swiss "Swiss"
      Then the tournament's competition "Swiss Stage" is a Swiss

    Scenario: The Swiss keeps its slug
      Given the update calls the competition "Swiss Stage"
      When the reader signed in to the account for "organiser@example.com" updates the Swiss "Swiss"
      Then the tournament's competition "Swiss Stage" has the slug "swiss"

    Scenario: The Swiss keeps its place among the tournament's competitions
      Given "organiser@example.com" has added the block "Block B"
      And the update calls the competition "Swiss Stage"
      When the reader signed in to the account for "organiser@example.com" updates the Swiss "Swiss"
      Then the tournament's last competition is "Block B"

    Scenario: The Swiss is the best of what it was updated to
      Given the update makes the competition the best of 3
      When the reader signed in to the account for "organiser@example.com" updates the Swiss "Swiss"
      Then the tournament's competition "Swiss" is the best of 3

    Scenario: Updating the Swiss is recorded as done by whoever asked
      Given the update calls the competition "Swiss Stage"
      When the reader signed in to the account for "organiser@example.com" updates the Swiss "Swiss"
      Then the last thing the tournament recorded was caused by the account for "organiser@example.com"

    Scenario: Updating the Swiss is recorded as happening when it was asked for
      Given the update calls the competition "Swiss Stage"
      When the reader signed in to the account for "organiser@example.com" updates the Swiss "Swiss"
      Then the last thing the tournament recorded happened at "2026-09-26T10:00:00.000Z"

    Scenario: Updating the Swiss is the one thing recorded
      Given the update calls the competition "Swiss Stage"
      When the reader signed in to the account for "organiser@example.com" updates the Swiss "Swiss"
      Then one thing more is recorded of the tournament

    Scenario: An update that changes nothing records nothing
      When the reader signed in to the account for "organiser@example.com" updates the Swiss "Swiss"
      Then nothing more is recorded of the tournament

    Scenario: A Swiss updated to be played under handicap is
      Given the update says the competition is played under handicap
      When the reader signed in to the account for "organiser@example.com" updates the Swiss "Swiss"
      Then the tournament's competition "Swiss" is played under handicap

    Scenario: An update that says no rules leaves the Swiss played as it was
      Given the update says the competition is played under handicap
      And "organiser@example.com" has updated the Swiss "Swiss"
      And the update calls the competition "Swiss Stage"
      When the reader signed in to the account for "organiser@example.com" updates the Swiss "Swiss"
      Then the tournament's competition "Swiss Stage" is played under handicap

  Rule: Each value must break none of its own rules

    Scenario: A name that breaks a rule is refused for it
      Given the update calls the competition "???"
      When the reader signed in to the account for "organiser@example.com" updates the Swiss "Swiss"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "CompetitionName.NoLetterOrDigit"

    Scenario: A best-of that could not be one is refused for it
      Given the update makes the competition the best of 0
      When the reader signed in to the account for "organiser@example.com" updates the Swiss "Swiss"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "BestOf.TooSmall"

    Scenario: The rule a best-of breaks is about what each match is the best of
      Given the update makes the competition the best of 0
      When the reader signed in to the account for "organiser@example.com" updates the Swiss "Swiss"
      Then the first rule broken is "BestOf.TooSmall"
      And that rule is about what each match is the best of

    Scenario: An update that breaks a rule changes nothing
      Given the update makes the competition the best of 0
      When the reader signed in to the account for "organiser@example.com" updates the Swiss "Swiss"
      Then nothing more is recorded of the tournament

  Rule: What the tournament asks is the tournament's to refuse

    Scenario: Updating a block as a Swiss is refused as the tournament refuses it
      Given "organiser@example.com" has added the block "Block A"
      When the reader signed in to the account for "organiser@example.com" updates the Swiss "Block A"
      Then it is refused with "Tournament.NotASwiss"

    Scenario: A name another competition has is refused as the tournament refuses it
      Given "organiser@example.com" has added the block "Block A"
      And the update calls the competition "block a"
      When the reader signed in to the account for "organiser@example.com" updates the Swiss "Swiss"
      Then it is refused with "Tournament.CompetitionNameTaken"

    Scenario: Updating an archived Swiss is refused as the tournament refuses it
      Given the competition is archived
      And the competition asked about is the one looked at
      When the reader signed in to the account for "organiser@example.com" updates the Swiss "Swiss"
      Then it is refused with "Tournament.CompetitionArchived"

    Scenario: Updating a Swiss of an archived tournament is refused as the tournament refuses it
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the reader signed in to the account for "organiser@example.com" updates the Swiss "Swiss"
      Then it is refused with "Tournament.Archived"

    Scenario: Updating a competition the tournament does not have is refused as the tournament refuses it
      Given the competition asked about is one the tournament does not have
      When the reader signed in to the account for "organiser@example.com" updates the Swiss "Swiss"
      Then it is refused with "Tournament.NoSuchCompetition"

    Scenario: An update refused changes nothing
      Given "organiser@example.com" has archived the tournament "Spring Open"
      And the update calls the competition "Swiss Stage"
      When the reader signed in to the account for "organiser@example.com" updates the Swiss "Swiss"
      Then the tournament's competition "Swiss" is a Swiss

  Rule: Only a tournament there is, and a competition written as one, can be asked about

    Scenario: Updating a Swiss in a tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" updates the Swiss "Swiss"
      Then it is refused with "UpdateSwiss.NoSuchTournament"

    Scenario: A tournament written as no tournament's id is refused
      Given the tournament asked about is written as "tournament/nothing"
      When the reader signed in to the account for "organiser@example.com" updates the Swiss "Swiss"
      Then it is refused with "Id.Malformed"

    Scenario: A competition written as no competition's id is refused
      Given the competition asked about is written as "competition/nothing"
      When the reader signed in to the account for "organiser@example.com" updates the Swiss "Swiss"
      Then it is refused with "Id.Malformed"

  Rule: Only a manager of the tournament can ask for this

    Scenario: A reader who does not manage the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" updates the Swiss "Swiss"
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" updates the Swiss "Swiss"
      Then it is refused with "Tournament.NotAManager"

    Scenario: An account written as no account's id is refused
      When the reader signed in to the account written as "account/nothing" updates the Swiss "Swiss"
      Then it is refused with "Id.Malformed"

  Rule: A forgotten account changes nothing

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account updates the Swiss "Swiss"
      Then it is refused with "Account.Forgotten"

  Rule: A Swiss with any game kept is not switched to or from Advantage

    Background:
      Given the sport "gc"
      And "organiser@example.com" has created the tournament "Spring Golf"
      And "organiser@example.com" has added the Swiss "Swiss"
      And the tournament has the player "Sam Someone"
      And the tournament has the player "Alex Another"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition

    Scenario: A Swiss with a game is not switched to Advantage
      Given "Sam Someone" has beaten "Alex Another" in the competition
      And the update says the competition is Advantage
      When the reader signed in to the account for "organiser@example.com" updates the Swiss "Swiss"
      Then it is refused with "Tournament.AdvantageHasGames"

    Scenario: A Swiss with no game is switched to Advantage
      Given the update says the competition is Advantage
      When the reader signed in to the account for "organiser@example.com" updates the Swiss "Swiss"
      Then the tournament's competition "Swiss" is Advantage

    Scenario: A Swiss with a game is not switched from Advantage
      Given the update says the competition is Advantage
      And "organiser@example.com" has updated the Swiss "Swiss"
      And "Sam Someone" has beaten "Alex Another" in the competition
      And the update says the competition is not Advantage
      When the reader signed in to the account for "organiser@example.com" updates the Swiss "Swiss"
      Then it is refused with "Tournament.AdvantageHasGames"

    Scenario: A Swiss with a game is updated where the update says no rules
      Given "Sam Someone" has beaten "Alex Another" in the competition
      And the update calls the competition "Swiss Stage"
      When the reader signed in to the account for "organiser@example.com" updates the Swiss "Swiss"
      Then the tournament's competition "Swiss Stage" is a Swiss
